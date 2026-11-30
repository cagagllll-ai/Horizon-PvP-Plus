# Legacy SDK UI notes — not a production route

**Pinned source:** `GoyDevv/Horizon-Android` commit `f1a105d2745a866fe287a8159738c0a20421f772`.

The old `horizon-mod-sdk` contains a Rust/WebAssembly UI API with stacked text, item, list and button widgets, plus HUD drawing. Its WIT describes a game-owned layout with no custom widget positioning or styling.

However, the target commit's `docs/api/mod-files.md` explicitly labels `mod.wasm` as a legacy format that no longer runs. The presence of SDK source and old FPS/Keystrokes examples in the repository does not make them a supported route for a new client.

**Do not build Horizon PvP+ on this SDK or ship a WASM mod.** The supported code-mod path is native mixin bundles built by Horizon's launcher. See:

- `docs/COMPATIBILITY_AUDIT.md` for the corrected mod-system decision.
- `docs/GUI_FEASIBILITY.md` for the unresolved standalone screen and touch-input questions.
- Upstream `docs/api/mod-files.md` and `docs/native-mods.md` at the pinned commit.

This file is retained as historical research only.