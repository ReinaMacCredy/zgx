---
section: added
---
- **`text::set_font_smoothing(Some(true))` thickens text on Windows and Linux too** (zgx-text, zgx-gpu): it dilated glyph outlines as macOS's font smoothing does on macOS only, and did nothing elsewhere. Now an app can turn it on anywhere, for fuller stems than swash's outlines alone, which at 1x read thin and broken on a dark ground; where it is on, a 1x glyph's coverage is no longer firmed as well (both at once drew light text a third heavier than either). `None` still leaves Windows and Linux as they were. Rich text drawn already takes the new weight at the next frame too; it kept the old one on macOS as well.
