//! A page kept awake runs on in a covered window (macOS,
//! `WebView::keep_awake`): a window of this app's own covers the probe's,
//! which mounts two pages meanwhile. Each `RATE <step> <timers> <frames>` is
//! what the first page ran a second (of 20 timers and 60 frames) once:
//!
//! - `covered`: covered, nothing kept awake;
//! - `awake`: kept awake while covered;
//! - `idle`: still, after `--seconds` (60) in which nothing in the window
//!   changed, past where WebKit counts its pages idle;
//! - `asleep`: let go while covered.
//!
//! `MADE <step> <bool>` says whether the page mounted at that step, covered,
//! was made within two seconds. `COVERED_DONE` ends it.
//! `scripts/macos_covered_page_probe.py` runs it and checks the lines.
use std::time::Duration;
use zgx::{
    compose::prelude::*,
    web_view::{WebView, WebViewOptions},
};
use zgx_desktop::{Application, WindowOptions};

const PAGE: &str = r#"<!doctype html><script>t=0;f=0;setInterval(()=>t++,50);(function a(){f++;requestAnimationFrame(a)})()</script>"#;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip_while(|arg| arg != "--seconds");
    let still = args.nth(1).and_then(|n| n.parse().ok()).unwrap_or(60);
    Application::new()
        .window(WindowOptions {
            title: "Covered page".into(),
            width: 420.,
            height: 300.,
            ..Default::default()
        })
        .run(move |cx| {
            let shown = cx.ui.signal(1_usize);
            let pages: Vec<WebView> = (0..3)
                .map(|_| {
                    let web = WebView::new(&cx.ui.runtime, WebViewOptions::default());
                    web.load_html(PAGE, None);
                    web
                })
                .collect();
            let (count, all) = (shown.clone(), pages.clone());
            cx.render(row().w_full().h_full().child(keyed(
                move || (0..count.get()).collect(),
                move |i, _| web_view(&all[i]).w(120.).h(200.),
            )));
            let window = cx.window.clone();
            cx.tasks.spawn(async move {
                pause(2000).await;
                let Some(cover) = cover::raise() else {
                    println!("NO_WINDOW");
                    window.close();
                    return;
                };
                pause(1500).await;
                rate("covered", &pages[0]).await;
                shown.set(2);
                pause(2000).await;
                println!("MADE covered {}", pages[1].is_attached());
                pages[0].keep_awake(true);
                pause(2000).await;
                println!("MADE awake {}", pages[1].is_attached());
                rate("awake", &pages[0]).await;
                pause(still * 1000).await;
                rate("idle", &pages[0]).await;
                pages[0].keep_awake(false);
                pause(1500).await;
                rate("asleep", &pages[0]).await;
                shown.set(3);
                pause(2000).await;
                println!("MADE asleep {}", pages[2].is_attached());
                cover::drop(cover);
                pause(2000).await;
                println!("MADE shown {}", pages[2].is_attached());
                println!("COVERED_DONE");
                window.close();
            });
        })
}

async fn pause(ms: u64) {
    zgx::timer::sleep(Duration::from_millis(ms)).await;
}

async fn counts(web: &WebView) -> (f64, f64) {
    let (tx, rx) = std::sync::mpsc::channel();
    web.evaluate_js("[t, f]", move |result| {
        let _ = tx.send(result);
    });
    loop {
        if let Ok(result) = rx.try_recv() {
            let read: Vec<f64> = result
                .ok()
                .and_then(|json| serde_json::from_str(&json).ok())
                .unwrap_or_default();
            return (
                read.first().copied().unwrap_or(-1.),
                read.get(1).copied().unwrap_or(-1.),
            );
        }
        pause(10).await;
    }
}

async fn rate(step: &str, web: &WebView) {
    let before = counts(web).await;
    let at = std::time::Instant::now();
    pause(5000).await;
    let after = counts(web).await;
    let seconds = at.elapsed().as_secs_f64();
    println!(
        "RATE {step} {:.1} {:.1}",
        (after.0 - before.0) / seconds,
        (after.1 - before.1) / seconds
    );
}

#[cfg(target_os = "macos")]
mod cover {
    use objc2::{MainThreadMarker, MainThreadOnly, rc::Retained};
    use objc2_app_kit::{
        NSApplication, NSBackingStoreType, NSColor, NSFloatingWindowLevel, NSWindow,
        NSWindowStyleMask,
    };

    /// An opaque window over all of the probe's and 20 points round it.
    pub fn raise() -> Option<Retained<NSWindow>> {
        let mtm = MainThreadMarker::new()?;
        let under = NSApplication::sharedApplication(mtm)
            .windows()
            .iter()
            .find(|window| window.isVisible() && window.title().to_string() == "Covered page")?;
        let mut frame = under.frame();
        frame.origin.x -= 20.;
        frame.origin.y -= 20.;
        frame.size.width += 40.;
        frame.size.height += 40.;
        // SAFETY: a plain window on the main thread, not released as it
        // closes: the caller holds it.
        let cover = unsafe {
            let cover = NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(mtm),
                frame,
                NSWindowStyleMask::Borderless,
                NSBackingStoreType::Buffered,
                false,
            );
            cover.setReleasedWhenClosed(false);
            cover
        };
        cover.setOpaque(true);
        cover.setBackgroundColor(Some(&NSColor::darkGrayColor()));
        cover.setIgnoresMouseEvents(true);
        cover.setLevel(NSFloatingWindowLevel);
        cover.orderFrontRegardless();
        Some(cover)
    }
    pub fn drop(cover: Retained<NSWindow>) {
        cover.orderOut(None);
    }
}
#[cfg(not(target_os = "macos"))]
mod cover {
    pub fn raise() -> Option<()> {
        None
    }
    pub fn drop(_: ()) {}
}
