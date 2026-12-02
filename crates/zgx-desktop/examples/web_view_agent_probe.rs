//! What an app needs to drive a page for an agent, on a real web view
//! (WKWebView on macOS): the page's script dialogs answered by the app, and
//! its file input given a file by the app.
//!
//! `ZGX_OFFSCREEN=1 cargo run -p zgx-desktop --example web_view_agent_probe`
//! opens two pages served by the app: `probe://top/`, whose dialogs the app
//! answers, printing `DIALOG <kind> <message> [<default>] <origin>` for
//! each, and `probe://plain/`, with no handler, whose dialogs go to the
//! window's own (off-screen, dismissed at once); and `probe://files/`,
//! whose file input the app clicks and answers with a file it wrote,
//! printing `FILES <multiple> <folder>`. It prints `PAGE <json>`
//! for what each page heard back, then `AGENT_DONE` and exits (non-zero,
//! after `AGENT_FAIL <why>`, when a check fails or nothing came in time).
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};
use zgx::{
    compose::prelude::*,
    web_view::{
        DialogKind, SchemeHandler, SchemeResponse, WebView, WebViewEvent, WebViewOptions, web_view,
    },
};
use zgx_desktop::{Application, WindowOptions};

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

const PAGE: &str = r#"<!doctype html><meta charset="utf-8"><title>probe</title>
<body style="margin:0;background:#0000ff">
<script>
addEventListener("load", () => {
  const name = prompt("Name?", "Ada");
  const sure = confirm("Sure?");
  alert("Hi");
  window.zgx.postMessage({ step: location.host, name, sure });
});
</script>"#;

/// What each step's message must say.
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
        _ => Err(format!("no step {step}")),
    }
}
const STEPS: [&str; 3] = ["top", "plain", "files"];

fn page(runtime: &zgx::reactive::Runtime) -> WebView {
    let pages = SchemeHandler::new("probe", |request, responder| {
        let body = if request.url.starts_with("probe://files/") {
            FILES
        } else {
            PAGE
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
            let (top, plain, files) = (
                page(&cx.ui.runtime),
                page(&cx.ui.runtime),
                page(&cx.ui.runtime),
            );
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
            let done = Rc::new(RefCell::new(Vec::new()));
            let heard = [&top, &plain, &files].map(|web| {
                let (window, fail, done) = (cx.window.clone(), failure.clone(), done.clone());
                let page = web.downgrade();
                web.on_event(move |event| {
                    let WebViewEvent::Message { body, .. } = event else {
                        return;
                    };
                    println!("PAGE {body}");
                    let value: serde_json::Value = serde_json::from_str(body).unwrap_or_default();
                    let step = value["step"].as_str().unwrap_or_default().to_string();
                    if step == "files-ready" {
                        if let Some(web) = page.upgrade() {
                            web.run_js("document.getElementById('f').click()");
                        }
                        return;
                    }
                    if let Err(why) = check(&step, &value) {
                        println!("AGENT_FAIL {step}: {why}");
                        fail.set(true);
                        window.close();
                        return;
                    }
                    done.borrow_mut().push(step);
                    if STEPS
                        .iter()
                        .all(|step| done.borrow().iter().any(|s| s == step))
                    {
                        println!("AGENT_DONE");
                        window.close();
                    }
                })
            });
            top.load_url("probe://top/");
            plain.load_url("probe://plain/");
            files.load_url("probe://files/");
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
                    .child(web_view(&top).w(260.).h(300.))
                    .child(web_view(&plain).w(260.).h(300.))
                    .child(web_view(&files).w(260.).h(300.)),
            );
        })?;
    if failed.get() {
        std::process::exit(1);
    }
    Ok(())
}
