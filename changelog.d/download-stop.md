---
section: changed
---
- **A script stops a download it saves with no dialog** (zgx, zgx-script, zgx-desktop): `d.size` is the length the server gave before the download is answered (nil when it gave none), and `on_progress` returning `false` from `d:save_temp` stops the download, removes its partial file and ends it as cancelled (`on_finish(false, "cancelled")`, the promise nil). A host's `DownloadStatusFn` now answers whether the download goes on, `DownloadRequest::with_size` gives the length, and `DownloadResponder::save_to_until` hears the answer ([native](docs/reference/native.md)).
