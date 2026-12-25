---
section: performance
---
- **A window's picture is shrunk in half the time** (zgx-desktop, macOS): `element:snapshot` of a wide pane sums whole rows at once before each cell's columns. The pixels are the same; a 2396 by 1628 pane to 300 wide takes 1.2 ms for that step, 2.3 before.
