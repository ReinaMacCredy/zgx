---
section: performance
---
- **A spinner, a turned chevron or a fade no longer sends the accessibility tree round the whole window** (zgx, zgx-desktop): what composites otherwise has only what it holds looked at, and lists scroll as one transform while something else in the window is turned. On a 6,300 node chat, an update for a turning mark takes 4 µs (2.5 ms before), for a scroll 0.3 ms (2.9 ms), and a whole walk 40% less.
