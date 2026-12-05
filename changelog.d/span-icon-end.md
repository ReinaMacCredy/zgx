---
section: added
---
- **A span can carry an icon after its text** (zgx, zgx-script): `TextSpan::icon_end` and `ui.span { icon_end = { … } }` take what `icon` does and draw it `gap` after the text, inside the span's padding and background, kept on the text's line and left out of what is copied: a status dot after a mention's name. A span may have both.
