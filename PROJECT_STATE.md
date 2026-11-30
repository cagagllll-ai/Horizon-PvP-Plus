# Horizon PvP+ — Project State

## Product
A unified, modular client-side enhancement suite for Horizon Android. The uploaded Glasswurst screenshot is a visual reference only; use original Horizon PvP+ branding and do not copy its assets or cheat functionality.

Design: `CLIENT_DESIGN.md`. GUI feasibility: `docs/GUI_FEASIBILITY.md`.

## Target
- User-reported app: Horizon Android `1.0.1-dev.119`.
- Reported source commit: `f1a105d2745a866fe287a8159738c0a20421f772`.
- Upstream fork: `GoyDevv/Horizon-Android`.
- Project repo: `cagagllll-ai/Horizon-PvP-Plus`, branch `main`.

## Architecture
- Current code mods use native trait mods / mixin bundles built into the game by Horizon's launcher. The old `horizon-mod-sdk` WASM route is legacy and no longer runs.
- Native API 111 exposes a mod-owned standalone screen, GUI batch drawing, screen mouse input, scroll, keys and character input. The prototype uses screen render, mouse and key hooks; Android touch is routed into pointer/mouse events. See `docs/GUI_FEASIBILITY.md`.
- The native prototype lives in `native/horizon_pvp_plus/`, uses the target fork/commit as its `horizon-client` dependency, and opens from `/horizonpvp`. The pinned Horizon source documents native bundle distribution as `.hnmod`; `.hmod` is primarily the content-mod format. The user's Mods-page `.hmod HTTPS link` field is not confirmed to accept `.hnmod`; use the documented native import flow.
- GitHub Actions runs `cargo fmt --check`, metadata validation, `cargo check` and crate tests, plus a separate source `.hnmod` packager. The latest run passed and uploaded an artifact. This is not the launcher's full Android native build or on-device validation.
- Native mods are privileged code with the player's rights and always on in the resulting game build. Explicit trust is required. Do not install/build/trust on the user's instance without approval.

## Prototype status
- [x] Native trait-mod bundle structure created from the pinned source's `--template native` template contract.
- [ ] Command hook opens the mod-owned screen on device; user reported `/horizonpvp` returns `Unknown or incomplete command`.
- [x] Render hook draws the initial dark glass panel and category/module list.
- [x] Mouse hook handles category and module selection.
- [x] Register `/horizonpvp` and add a close control.
- [x] Add a 15-entry planned module catalog across all seven categories.
- [x] Source contains command registration/handling hooks and an in-panel close control; runtime command registration is not verified and failed in the user's test.
- [x] Expand the planned module catalog across all seven categories (15 entries; all explicitly inactive).
- [ ] Confirm `NativeScreenView.rect` coordinate semantics on-device.
- [x] Base native screen prototype passed `cargo check` at commit `d782ad38ba623fb194b4922542fa705cdcbe2e6c`.
- [x] Latest native API CI run passed formatting, metadata validation, `cargo check` and crate tests at audit HEAD `575d4fe6b049f2af429680d779319d00a2edf77c`.
- [ ] Test on device: opening, drawing, taps, scroll, keyboard/IME and Escape/back. The first user test failed at command recognition; no menu render/touch test has passed.
- [x] Add `horizon-native.json` with the exact Horizon, Minecraft and Android build-service horizon-mixins pins.
- [x] Add a source `.hnmod` packager and a GitHub Actions workflow that uploads the archive as a downloadable artifact.
- [x] Package workflow succeeded and uploaded `horizon-pvp-plus-hnmod`; artifact is a source archive, not a compiled Android game library.
- [x] Confirm the pinned official Android source documents Import/Open `.hnmod` → Compile → HTTPS build service → SHA-256-verified library → next-start swap, without replacing the APK.
- [ ] Verify the installed app UI presents the Compile action after import.
- [x] Add global Right Ctrl key-down toggle using pinned API 111 `Hooks::key`; runtime behavior still requires device validation.
- [x] Fix silent command screen-open failure handling: failed open returns `Flow::Continue`; hook dispatch/runtime diagnostics remain unverified.
- [ ] Replace remaining placeholder UI entries with real supported modules; persistent profiles are not implemented.

## Product scope
Visual/HUD, accessibility, performance diagnostics and legitimate QoL. No aim assist, automated attacks/clicking, reach modification, trigger bots, packet manipulation or anti-cheat bypasses.

## Engineering rules
1. Pin all work to the target commit until compatibility is rechecked.
2. Never invent hook contracts, helpers, manifest fields or build commands.
3. Never use the legacy WASM API as a production path.
4. Do not patch or redistribute the Horizon APK.
5. Native code requires explicit user trust; do not imply consent or install without approval.
6. Mark unimplemented features as planned; no feature is done before build and device testing.
7. Preserve unrelated files.
