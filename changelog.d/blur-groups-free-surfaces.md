---
section: fixed
---
- **A window with a backdrop blur gives back the surfaces it stops presenting through** (zgx-gpu): the blur's kept bind groups held every surface (and every layer's view) they had read until the window came to rest, so one that kept drawing, through wgpu, held one more window-sized IOSurface each time it went in and out of the display's full rate: 19 MB each at 3004 by 1682.
