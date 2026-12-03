---
section: added
---
- **A script's download says where it ends up** (zgx, zgx-desktop, zgx-script): `DownloadRequest::final_url` (Luau `d.final_url`) is the URL of the response being saved, after redirects, on macOS and Linux; Windows and hosts that can't tell give `url`.
