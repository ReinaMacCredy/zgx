---
section: performance
---
- **A long page of scroll views no longer holds the main thread for its accessibility tree** (zgx-desktop): a whole walk asked of every scroll view whether each node was in it, climbing to the root each time, so its cost grew with the two multiplied. Each node now looks up once, no further than the nearest scroll content. With 200 scroll views and 3,000 nodes that part takes 0.3 ms (20 ms before) and the whole update 3 ms (24 ms).
