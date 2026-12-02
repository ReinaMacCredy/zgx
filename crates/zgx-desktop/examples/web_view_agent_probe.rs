//! What an app needs to drive a page for an agent, on a real web view
//! (WKWebView on macOS): the page's script dialogs answered by the app.
//!
//! `ZGX_OFFSCREEN=1 cargo run -p zgx-desktop --example web_view_agent_probe`
//! opens two pages served by the app: `probe://top/`, whose dialogs the app
//! answers, printing `DIALOG <kind> <message> [<default>] <origin>` for
//! each, and `probe://plain/`, with no handler, whose dialogs go to the
//! window's own (off-screen, dismissed at once). It prints `PAGE <json>`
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
        _ => Err(format!("no step {step}")),
    }
}
const STEPS: [&str; 2] = ["top", "plain"];

fn page(runtime: &zgx::reactive::Runtime) -> WebView {
    let pages = SchemeHandler::new("probe", |_request, responder| {
        responder.respond(SchemeResponse {
            status: 200,
            headers: vec![("content-type".into(), "text/html; charset=utf-8".into())],
            body: PAGE.as_bytes().to_vec(),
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
            let (top, plain) = (page(&cx.ui.runtime), page(&cx.ui.runtime));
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
            let heard = [&top, &plain].map(|web| {
                let (window, fail, done) = (cx.window.clone(), failure.clone(), done.clone());
                web.on_event(move |event| {
                    let WebViewEvent::Message { body, .. } = event else {
                        return;
                    };
                    println!("PAGE {body}");
                    let value: serde_json::Value = serde_json::from_str(body).unwrap_or_default();
                    let step = value["step"].as_str().unwrap_or_default().to_string();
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
                    .child(web_view(&top).w(400.).h(300.))
                    .child(web_view(&plain).w(400.).h(300.)),
            );
        })?;
    if failed.get() {
        std::process::exit(1);
    }
    Ok(())
}
