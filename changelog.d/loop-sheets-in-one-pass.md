---
section: performance
---
- **A loop's sheet is drawn in one pass** (zgx-gpu, macOS): each of its cells was a submission of its own, and every few of them the main thread waited for the GPU to finish, 9 to 25 ms in one frame for a sheet of 28 to 51 cells. Now under 1 ms.
