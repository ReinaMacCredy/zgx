---
section: fixed
---
- **A hidden child takes no gap in a row's least width** (zgx): the least size a row or column shrinks to, and the one it is sized by beside an absolute child, counted hidden children, their size and a `gap` each, so a row with a hidden `ui.show` came out one gap too wide. A child laid out in its place (`display_contents`) counted as one item: a gap for an empty one, too little for one holding several. It now counts what the layout does.
