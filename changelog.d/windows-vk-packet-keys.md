---
section: fixed
---
- **A character injected on Windows is a key press with its character** (zgx-desktop, vendored winit): `SendInput`'s `VK_PACKET` keys (UniKey, AutoHotkey, other input tools) came as `Unidentified`, so zgx dispatched no `KeyDown` for them, only their text; an app moving focus on a typed letter (type to focus) never heard it. Their press is now `Character` with what they type, and their release the same key.
