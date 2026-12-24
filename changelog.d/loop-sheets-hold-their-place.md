---
section: fixed
---
- **A loop played from a sheet looks as it did ticking** (zgx-gpu, zgx-script, macOS): a loop whose shader is still compiling waits for it, where its sheet held the box without it for as long as it played; it goes on from where it had ticked to, where it started over; and a box moved by whole pixels keeps its sheet, where what rounding left of the move drew it again (up to 45 ms each on the main thread). The latest sheets are kept past their loops, up to 8 MB, so a figure swapped for another and back is drawn once.
