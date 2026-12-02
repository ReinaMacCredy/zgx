---
section: added
---
- **An app answers a page's script dialogs** (zgx, zgx-desktop, zgx-script): `WebView::set_dialog_handler` (Luau `on_dialog`) gets each `alert`, `confirm` and `prompt` with its message, a prompt's default text and the asking frame's origin, and answers OK (with a prompt's text) or Cancel, now or later, while the page's script waits. Without a handler the window's own dialog shows, as before. macOS.
