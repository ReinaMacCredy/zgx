---
section: added
---
- **An app runs script in the iframe that messaged it** (zgx, zgx-desktop, zgx-script): each page message names its frame (`WebViewEvent::Message::frame`, Luau `on_message`'s fourth argument), the same number until the frame navigates (an iframe's own number, per message, where zgx-desktop's `private-api` is off), and `WebView::evaluate_js_in_frame` (Luau `web:eval_in(frame, js, reply)`) evaluates there, a cross-origin iframe too, in the app's world when isolated. Luau's `isolated` scripts may run in every frame (`{ source = …, all_frames = true }`), and `window.zgx` is there in every frame of the app's world. macOS; elsewhere the frame is 0 and the evaluation says it can't.
