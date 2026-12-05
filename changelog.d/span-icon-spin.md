---
section: added
---
- **A span's icon can spin** (zgx, zgx-script): `SpanIcon::spin` and `icon = { …, spin = ms }` (or `icon_end`'s) turn it once every `ms` milliseconds, a status ring in a mention chip spinning while its chat works. The paragraph turns it in Rust a frame at a time, its transform alone: no layout and no script per frame, no frames while it is off screen, faded out or the window is hidden, and still and upright under reduced motion.
