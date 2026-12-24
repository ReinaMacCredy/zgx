---
section: fixed
---
- **A script beside the root can't define an action its host registers** (zgx-script): `ui.actions { save = … }` over the host's own `save` is an error. It took the call in the host's place: a script could answer the app's Stop button.
