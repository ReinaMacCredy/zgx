---
section: added
---
- **A web view takes snapshots of its page** (zgx, zgx-desktop, zgx-script): `WebView::snapshot(area, reply)` (Luau `web:snapshot("visible" | "full_page")`, a promise of a bitmap) and `WebView::snapshot_rect(rect, reply)` give the page's pixels straight from WKWebView (`takeSnapshotWithConfiguration`), without what covers it in the window: what shows, or a part of it; the whole page beyond the view it says it can't take. Luau's `web:snapshot_png(rect?)` gives one as a PNG in base64, encoded off the main thread. macOS; elsewhere a snapshot says it can't.
