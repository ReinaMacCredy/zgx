---
section: performance
---
- **A window's accessibility tree leaves out what is hidden in one pass** (zgx-desktop): a whole walk tested every node against every `aria-hidden` one, climbing to the root each time, so a page of a few hundred hidden icons cost it most of its time. Each node now climbs once, looking its ancestors up in a set. In a chat showing 160 cards, each with hidden marks, an update a reader's client asks for while it scrolls went from 110 ms to 5 ms.
