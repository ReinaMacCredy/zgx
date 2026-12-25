---
section: fixed
---
- **A frame recorded with wgpu right after one drawn with Metal directly no longer has its vertices rewritten before the GPU reads them** (zgx-gpu, macOS): waiting for the direct frame marked every buffer written so far as free, that frame's too, not yet submitted, and the next frame wrote over it.
