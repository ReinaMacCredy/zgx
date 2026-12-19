//! What an app needs to drive a page for an agent, on a real web view
//! (WKWebView on macOS): the page's script dialogs answered by the app, its
//! file input given a file by the app, a script run in a cross-origin
//! iframe, in the app's own world, and snapshots of the page's pixels.
//!
//! `ZGX_OFFSCREEN=1 cargo run -p zgx-desktop --example web_view_agent_probe`
//! opens pages the app serves (`probe://<step>/`), one per step:
//!
//! - `top`: its dialogs answered by the app, `DIALOG <kind> <message>
//!   [<default>] <origin>` printed for each;
//! - `plain`: no handler, its dialogs the window's own (off-screen,
//!   dismissed at once);
//! - `files`: its file input clicked and answered with a file the app
//!   wrote, `FILES <multiple> <folder>` printed;
//! - `frames`: an iframe from `probe://other/`, which says hello twice from
//!   the app's world; the app evaluates there by the frame it named,
//!   `FRAME …` printed;
//! - `snapshots`: once `plain` (blue, a red square at (100, 100)) is done,
//!   what it shows and a 50 × 40 part inside the square, `SNAPSHOT <what> <w>x<h> <r,g,b,a at (5, 5)>` printed.
//!
//! It prints `PAGE <json>` for each message, then `AGENT_DONE` and exits
//! (non-zero, after `AGENT_FAIL <why>`, when a check fails or nothing came
//! in time).
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};
use zgx::{
    compose::prelude::*,
    web_view::{
        DialogKind, SchemeHandler, SchemeResponse, UserScript, WebView, WebViewEvent,
        WebViewOptions, web_view,
    },
};
use zgx_desktop::{Application, WindowOptions};

const DIALOGS: &str = r#"<!doctype html><meta charset="utf-8"><title>probe</title>
<body style="margin:0;background:#0000ff">
<div style="position:absolute;left:100px;top:100px;width:60px;height:60px;background:#ff0000"></div>
<script>
addEventListener("load", () => {
  const name = prompt("Name?", "Ada");
  const sure = confirm("Sure?");
  alert("Hi");
  window.zgx.postMessage({ step: location.host, name, sure });
});
</script>"#;
const FILES: &str = r#"<!doctype html><meta charset="utf-8"><title>files</title>
<body style="margin:0;background:#00ff00"><input id="f" type="file" multiple>
<script>
const input = document.getElementById("f");
input.addEventListener("change", async () => {
  const files = [...input.files];
  const texts = await Promise.all(files.map((f) => f.text()));
  window.zgx.postMessage({ step: "files", names: files.map((f) => f.name), texts });
});
addEventListener("load", () => window.zgx.postMessage({ step: "files-ready" }));
</script>"#;
const FRAMES: &str = r#"<!doctype html><meta charset="utf-8"><title>frames</title>
<body style="margin:0"><script>window.pageSecret = 1</script>
<iframe src="probe://other/" style="border:0;width:200px;height:100px"></iframe>"#;
const OTHER: &str = r#"<!doctype html><meta charset="utf-8"><title>other</title>
<body style="margin:0;background:#ff00ff"><script>window.pageSecret = 2</script>"#;
/// The app's world in every frame of `frames`: a marker the page can't see,
/// and a hello as the document loads and again once it has.
const HELLO: &str = r#"window.appMarker = location.host;
const hello = () => window.zgx.postMessage({ step: "hello", host: location.host });
addEventListener("DOMContentLoaded", hello);
addEventListener("load", hello);"#;

/// What each step's result must say.
fn check(step: &str, value: &serde_json::Value) -> Result<(), String> {
    let expect = |ok: bool, what: &str| if ok { Ok(()) } else { Err(what.to_string()) };
    match step {
        "top" => expect(
            value["name"] == "Ada!" && value["sure"] == false,
            "the app's answers: a prompt \"Ada!\", a confirm cancelled",
        ),
        "plain" => expect(
            value["name"].is_null() && value["sure"] == false,
            "the window's own dialogs, dismissed off-screen",
        ),
        "files" => expect(
            value["names"][0] == "zgx-agent-probe.txt" && value["texts"][0] == "from the app",
            "the app's file, read by the page",
        ),
        "frames" => expect(
            value["same"] == true
                && value["result"]["origin"] == "probe://other"
                && value["result"]["page"] == "undefined"
                && value["result"]["marker"] == "other"
                && value["stale"].is_string(),
            "one frame number for both hellos, the iframe's origin, the app's world, \
             and an error for a frame not kept",
        ),
        "moved" => expect(
            value["new"] != value["old"]
                && value["stale"].is_string()
                && value["origin"] == "probe://third",
            "a new number once the iframe shows another origin, and none for the old one",
        ),
        "snapshots" => expect(
            value["visible"]["pixel"] == "0,0,255,255"
                && value["visible"]["width"].as_u64() >= Some(200)
                && value["part"]["pixel"] == "255,0,0,255"
                && value["part"]["width"].as_u64() >= Some(50)
                && value["part"]["width"].as_u64() < value["visible"]["width"].as_u64()
                && value["whole"].is_string(),
            "the page's blue, a part over its red square at (100, 100), and no whole page",
        ),
        _ => Err(format!("no step {step}")),
    }
}
const STEPS: [&str; 6] = ["top", "plain", "files", "frames", "moved", "snapshots"];

/// A snapshot as the probe checks it: its size and its pixel at (5, 5).
fn shot(result: &zgx::web_view::SnapshotResult) -> serde_json::Value {
    match result {
        Ok(image) => {
            let at = ((5 * image.width() + 5) * 4) as usize;
            let p = &image.pixels()[at..at + 4];
            serde_json::json!({
                "width": image.width(),
                "height": image.height(),
                "pixel": format!("{},{},{},{}", p[0], p[1], p[2], p[3]),
            })
        }
        Err(error) => serde_json::Value::String(error.clone()),
    }
}

fn page(runtime: &zgx::reactive::Runtime, isolated: Option<Vec<UserScript>>) -> WebView {
    let pages = SchemeHandler::new("probe", |request, responder| {
        let host = request
            .url
            .trim_start_matches("probe://")
            .trim_end_matches('/');
        let body = match host {
            "files" => FILES,
            "frames" => FRAMES,
            "other" | "third" => OTHER,
            _ => DIALOGS,
        };
        responder.respond(SchemeResponse {
            status: 200,
            headers: vec![("content-type".into(), "text/html; charset=utf-8".into())],
            body: body.as_bytes().to_vec(),
        });
    });
    WebView::new(
        runtime,
        WebViewOptions {
            schemes: vec![pages],
            isolated,
            ..Default::default()
        },
    )
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let failed = Rc::new(Cell::new(false));
    let failure = failed.clone();
    Application::new()
        .window(WindowOptions {
            title: "zgx agent probe".into(),
            width: 800.,
            height: 300.,
            ..Default::default()
        })
        .run(move |cx| {
            let runtime = &cx.ui.runtime;
            let (top, plain, files) = (
                page(runtime, None),
                page(runtime, None),
                page(runtime, None),
            );
            let frames = page(
                runtime,
                Some(vec![UserScript {
                    source: HELLO.into(),
                    main_frame_only: false,
                }]),
            );
            // Each step's result, checked; the window closes after the last.
            let done = Rc::new(RefCell::new(Vec::new()));
            let finish: Rc<dyn Fn(&str, &serde_json::Value)> = {
                let (window, fail) = (cx.window.clone(), failure.clone());
                Rc::new(move |step: &str, value: &serde_json::Value| {
                    if let Err(why) = check(step, value) {
                        println!("AGENT_FAIL {step}: {why} ({value})");
                        fail.set(true);
                        window.close();
                        return;
                    }
                    done.borrow_mut().push(step.to_string());
                    if STEPS
                        .iter()
                        .all(|step| done.borrow().iter().any(|s| s == step))
                    {
                        println!("AGENT_DONE");
                        window.close();
                    }
                })
            };
            let given = std::env::temp_dir().join("zgx-agent-probe.txt");
            std::fs::write(&given, "from the app").expect("a file to give");
            files.set_file_chooser(move |request, responder| {
                println!("FILES {} {}", request.multiple, request.folder);
                responder.choose(vec![given.clone()]);
            });
            // An alert is answered later, from the event loop, as an agent would.
            let held = Rc::new(RefCell::new(Vec::new()));
            top.set_dialog_handler(move |request, responder| {
                println!(
                    "DIALOG {:?} {} [{}] {}",
                    request.kind, request.message, request.default_text, request.origin
                );
                match request.kind {
                    DialogKind::Prompt => responder.ok(format!("{}!", request.default_text)),
                    DialogKind::Confirm => responder.cancel(),
                    _ => {
                        held.borrow_mut().push(responder);
                        let held = held.clone();
                        zgx::native_view::post(move || {
                            for responder in held.borrow_mut().drain(..) {
                                responder.ok("");
                            }
                        });
                    }
                }
            });
            // The iframe's hellos: its frame number each time, then a script
            // run there by that number, and by one never kept.
            let hellos = Rc::new(RefCell::new(Vec::new()));
            // The iframe's number before it moves to another origin.
            let moved = Rc::new(Cell::new(None::<u64>));
            let heard = [&top, &plain, &files, &frames].map(|web| {
                let (finish, hellos, moved) = (finish.clone(), hellos.clone(), moved.clone());
                let page = web.downgrade();
                web.on_event(move |event| {
                    let WebViewEvent::Message {
                        body,
                        origin,
                        main_frame,
                        frame,
                    } = event
                    else {
                        return;
                    };
                    println!("PAGE {body} from {origin} main={main_frame} frame={frame}");
                    let value: serde_json::Value = serde_json::from_str(body).unwrap_or_default();
                    let (Some(web), Some(step)) = (page.upgrade(), value["step"].as_str()) else {
                        return;
                    };
                    match step {
                        "files-ready" => web.run_js("document.getElementById('f').click()"),
                        "hello" if !main_frame && value["host"] == "third" => {
                            let Some(old) = moved.take() else { return };
                            let (new, finish) = (*frame, finish.clone());
                            let stale = Rc::new(RefCell::new(serde_json::Value::Null));
                            let kept = stale.clone();
                            web.evaluate_js_in_frame(old, "1", move |result| {
                                *kept.borrow_mut() = match result {
                                    Ok(value) => serde_json::Value::String(format!("ran: {value}")),
                                    Err(error) => serde_json::Value::String(error),
                                };
                            });
                            web.evaluate_js_in_frame(new, "location.origin", move |result| {
                                let origin: serde_json::Value = result
                                    .ok()
                                    .and_then(|json| serde_json::from_str(&json).ok())
                                    .unwrap_or_default();
                                println!("MOVED {old} {new} {origin} stale {}", stale.borrow());
                                let value = serde_json::json!({
                                    "old": old,
                                    "new": new,
                                    "origin": origin,
                                    "stale": stale.borrow().clone(),
                                });
                                finish("moved", &value);
                            });
                        }
                        "hello" if !main_frame => {
                            hellos.borrow_mut().push(*frame);
                            if hellos.borrow().len() < 2 {
                                return;
                            }
                            let (first, last) = (hellos.borrow()[0], hellos.borrow()[1]);
                            let stale = Rc::new(RefCell::new(serde_json::Value::Null));
                            let kept = stale.clone();
                            web.evaluate_js_in_frame(last + 1000, "1", move |result| {
                                *kept.borrow_mut() = match result {
                                    Ok(value) => serde_json::Value::String(format!("ran: {value}")),
                                    Err(error) => serde_json::Value::String(error),
                                };
                            });
                            let (finish, moving, navigate) =
                                (finish.clone(), moved.clone(), web.clone());
                            web.evaluate_js_in_frame(
                                last,
                                "({ origin: location.origin, page: typeof window.pageSecret, \
                                 marker: window.appMarker })",
                                move |result| {
                                    println!(
                                        "FRAME {first} {last} {result:?} stale {}",
                                        stale.borrow()
                                    );
                                    let result: serde_json::Value = result
                                        .ok()
                                        .and_then(|json| serde_json::from_str(&json).ok())
                                        .unwrap_or_default();
                                    let value = serde_json::json!({
                                        "same": first == last,
                                        "result": result,
                                        "stale": stale.borrow().clone(),
                                    });
                                    finish("frames", &value);
                                    moving.set(Some(last));
                                    navigate.evaluate_js_in_frame(
                                        last,
                                        "location.href = 'probe://third/'; 1",
                                        |_| {},
                                    );
                                },
                            );
                        }
                        "hello" => {}
                        "plain" => {
                            finish("plain", &value);
                            let shots = Rc::new(RefCell::new(serde_json::Map::new()));
                            let snapped = |name: &'static str| {
                                let (shots, finish) = (shots.clone(), finish.clone());
                                move |result: zgx::web_view::SnapshotResult| {
                                    let taken = shot(&result);
                                    println!("SNAPSHOT {name} {taken}");
                                    shots.borrow_mut().insert(name.into(), taken);
                                    if shots.borrow().len() == 3 {
                                        finish("snapshots", &shots.borrow().clone().into());
                                    }
                                }
                            };
                            web.snapshot(zgx::web_view::SnapshotArea::Visible, snapped("visible"));
                            web.snapshot(zgx::web_view::SnapshotArea::FullPage, snapped("whole"));
                            let part = zgx::scene::Rect {
                                x: 100.,
                                y: 100.,
                                width: 50.,
                                height: 40.,
                            };
                            web.snapshot_rect(part, snapped("part"));
                        }
                        step => finish(step, &value),
                    }
                })
            });
            top.load_url("probe://top/");
            plain.load_url("probe://plain/");
            files.load_url("probe://files/");
            frames.load_url("probe://frames/");
            let (window, fail) = (cx.window.clone(), failure.clone());
            cx.tasks.spawn(async move {
                let _heard = heard;
                zgx::timer::sleep(Duration::from_secs(30)).await;
                println!("AGENT_FAIL nothing came in time");
                fail.set(true);
                window.close();
            });
            cx.render(
                row()
                    .child(web_view(&top).w(200.).h(300.))
                    .child(web_view(&plain).w(200.).h(300.))
                    .child(web_view(&files).w(200.).h(300.))
                    .child(web_view(&frames).w(200.).h(300.)),
            );
        })?;
    if failed.get() {
        std::process::exit(1);
    }
    Ok(())
}
