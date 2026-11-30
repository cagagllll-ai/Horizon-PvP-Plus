# Claude instructions — Horizon PvP+

Read `PROJECT_STATE.md`, `CLIENT_DESIGN.md`, `docs/MODULE_CATALOG.md`, `docs/COMPATIBILITY_AUDIT.md`, `docs/GUI_FEASIBILITY.md`, `docs/DEVICE_TEST_PLAN.md`, and `native/horizon_pvp_plus/README.md` before coding.

## Product
Build Horizon PvP+ as one unified, modular client-side enhancement suite for Horizon Android. The Glasswurst screenshot is a design reference only. Use original branding and assets; do not copy its name/logo or cheat functionality.

## Target and architecture
- Target: `GoyDevv/Horizon-Android` commit `f1a105d2745a866fe287a8159738c0a20421f772`.
- Use the target's native trait-mod API, not the legacy WASM SDK.
- The native prototype is in `native/horizon_pvp_plus/`. It opens via `/horizonpvp` and currently draws a prototype glass panel with categories and a module list.
- The pinned API 111 supports mod-owned screens, render, mouse, scroll, key and character hooks.
- Native code is privileged and always on in the resulting game. Never trust/install/build it on the user's instance without explicit approval.

## Packaging correction
- Horizon distinguishes content `.hmod` packages from native Rust bundles `.hnmod`. The user's Mods page screenshot shows a `.hmod HTTPS link` field; do not assume it accepts `.hnmod`.
- The pinned Horizon source documents a separate native install/build route, including Add from GitHub and an explicit native-code trust warning. See `docs/LAUNCHER_INSTALL_PATH.md`.
- The current CI only checks the API crate (`cargo fmt`, `cargo check`, `cargo test`). It does not yet build/package/validate a distributable `.hnmod`.

## Immediate assignment
1. Inspect the native prototype files and the exact pinned source contracts.
2. Check the GitHub Actions result for `native-api-check.yml`. Fix any compile errors until the API crate passes.
3. Verify the pinned template's actual bundle folder layout and the exact `.hnmod` archive contract. Add a separate CI job to validate the native bundle/package without bypassing user trust. Never trigger a native build on the user's instance.
4. Verify `NativeScreenView.rect` semantics and fix the responsive layout and hit-testing accordingly.
5. Add unit-testable pure layout/hit-test helpers where possible.
6. Add scroll handling for the module list and safe close/back behavior; avoid consuming unrelated screens.
7. Add a searchable module registry and persistent settings only after verifying the supported config/storage API in the pinned source.
8. Keep all feature modules marked planned until actually implemented and device-tested.

## Design
Glass-like translucent panel, rounded cards, subtle violet/blue/cyan accents, left categories, searchable module list, selected settings pane, responsive touch-first layout. Categories: Combat, Movement, Player, Render, World, Misc, Client.

## Scope exclusions
No aim assist, auto-clicker, automated attacks, reach modification, trigger bots, packet manipulation, anti-cheat bypasses or other server-authoritative gameplay manipulation.

## Engineering
- Never invent hooks, APIs, helper methods, manifest fields or build commands.
- Use only dependencies present in the pinned Horizon Cargo.lock.
- Do not patch or redistribute the Horizon APK.
- Check third-party licenses before reusing code/assets.
- Make small reviewable commits with build/test commands and honest results.
- Preserve unrelated files and never overwrite user data.
