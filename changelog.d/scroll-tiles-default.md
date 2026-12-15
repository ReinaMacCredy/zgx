---
section: changed
---
- **Live scrolls on macOS present through tiles again** (zgx-gpu): a wheel, trackpad or fling scroll no longer draws into `CAMetalLayer` drawables unless `ZGX_SCROLL_DRAWABLES=1` asks for them, as upstream zgx 28a82713c has it. Tiles show each frame about 12 ms sooner (input to present 13.5 ms against 25.8 on an M5 at 120 Hz).
