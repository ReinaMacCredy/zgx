---
section: performance
---
- **Animations that follow each other keep every refresh** (zgx-desktop, macOS): the display link runs on for 50 ms after the last frame an animation asked for. It stopped as soon as none did, also between two frames of one, and started again within a few milliseconds, which gives no tick for the next refresh: text streaming in with a fade lost one at most words.
