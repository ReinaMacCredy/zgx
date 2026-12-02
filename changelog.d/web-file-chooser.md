---
section: added
---
- **An app chooses the files for a page's file inputs** (zgx, zgx-script): `WebView::set_file_chooser` (Luau `on_choose_files`) gets each `<input type=file>`'s request (several files, or a folder) and answers with paths or a cancel, now or later, in place of the window's file dialog, which still asks the person without a handler. Luau's `f:choose` takes only files the user picked or a folder the script holds, with the Files grant. macOS and Linux, whose hosts ask `WebView::choose_files`.
