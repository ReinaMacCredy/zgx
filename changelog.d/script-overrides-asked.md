---
section: changed
---
- **Breaking: a script replaces the app's modules only where its host lets it** (zgx-script): `ui.override` from a script beside the root is an error unless the host names the module for that script, `Script::file(name, path).overrides(["@app/components/card"])`, or `"overrides": ["@app/components/card"]` beside its `path` in zgx.json's `scripts`; one from `scripts_in`'s folder replaces none. A replacement runs in the root script's VM, so `ScriptHost::calling_script()` names the root script for it, and any script could pass for the app in a host's rule by replacing one of its modules. A script refused is left out and the error reported, the app's own module showing.
