# Horizon PvP+ — Project State

## Current revision
- **v0.1.4 · Revision 7 — Search Fix**. Every published build revision increments the artifact filename suffix (`_revN`) and visible Mods-list title. Bump the native bundle, mixin and Cargo versions when the semantic version changes; keep the revision suffix separate. Include a short revision codename in the visible title and changelog.

## Platform limits found 2026-12-01 (source analysis, not device-tested)
See `docs/design/README.md`. At the pinned commit the Android build does not compile or run an imported `.hnmod`'s Rust code; a compiled build would lack `mod_screen*` and `camera`; touch taps skip mod mouse hooks. These override the "supports" statements below. The delivery route awaits the owner's decision. Issue #2 mockups are in `docs/design/`; no revision 8 has been built.

## Product
A unified, modular client-side enhancement suite for Horizon Android. Use original Horizon PvP+ branding; the supplied discontinued-client image is a design reference only.

Design: `CLIENT_DESIGN.md`. GUI feasibility: `docs/GUI_FEASIBILITY.md`.

## Target
- User-reported launcher: Horizon Android `1.0.1-dev.119` (confirm exact installed build before runtime assumptions).
- Horizon source pin: `GoyDevv/Horizon-Android@f1a105d2745a866fe287a8159738c0a20421f772`.
- Native hook API requirement: 111.
- Project repository: `cagagllll-ai/Horizon-PvP-Plus`, branch `main`.
- Latest reviewed native source commit: `0fcb4f5` (menu input and mobile layout adjustments); version metadata updated in the following commits.

## Architecture
- Supported implementation is a native Rust trait mod / mixin bundle built by Horizon. The legacy `horizon-mod-sdk` WASM route is not the production path.
- Native bundle is `.hnmod`, distinct from `.hmod`. Import/open the `.hnmod` through the documented native-mod flow; Horizon compiles it into the selected game build. Do not patch or replace the APK.
- Native mods are privileged code with the game's rights and require explicit user trust. Never build/trust/install without the user reviewing and approving the source.
- The API 111 trait declares the mod-owned screen, screen input, key events and HUD drawing. The pinned client does not implement the mod-screen methods, and synthetic touch input skips the screen mouse hooks (`docs/design/README.md`).

## Implemented in source (not yet device-verified)
- Mod-owned glass-style screen with seven categories, 15 catalog entries, category/module selection, header-X close and Escape close.
- `/horizonpvp` command registration and command handler. If opening the screen fails, the command returns `Flow::Continue` rather than being silently consumed.
- Right Ctrl key-down open/close toggle via API 111 `Hooks::key`; key tuple order corrected to `[name, label, default]` after discovering the prior source reversed the label and default. This global callback is not cancellable; do not claim the key is consumed.
- Keystrokes HUD for W/A/S/D/Space using local input events.
- LMB/RMB pressed-state indicators and rolling one-second CPS counts.
- Optional rolling one-second FPS counter.
- Optional coordinates HUD and eight-way direction compass based on the client camera snapshot; both have Client Settings toggles.
- Interactive Client Settings page: keystrokes, mouse buttons, CPS, FPS, Performance Mode and HUD position controls.
- Performance Mode skips this mod's decorative glow/reflection work only. It does not change Minecraft's renderer, shader workload or guarantee 70 FPS.

## Still planned / unverified
- The remaining catalog entries (custom crosshair, hit feedback, sprint/sneak, armor, potion, hitboxes, damage indicators, ping and profiles) are not implemented gameplay/HUD modules. Their menu entries remain placeholders.
- Module search uses the screen character hook and keyboard Backspace/Enter; module-list scrolling uses the screen scroll hook. Search supports an in-menu touch QWERTY keyboard, plus physical keyboard input. No persistent profiles. The menu window has a session-only header drag offset.
- The earlier user test showed `Unknown or incomplete command` for `/horizonpvp`. It is not yet proven whether the cause was a missing/incorrect native build selection or hook registration/dispatch.
- Need to verify the launcher's Native build status for the selected instance, successful Compile result, and that the selected instance contains `horizon_pvp_plus`.
- Need on-device tests for Right Ctrl, command registration, screen render/taps, Escape/back, rotation, HUD alignment, keyboard/IME and sustained performance.
- Do not infer that a Mods row marked ACTIVE means the selected game instance is running the compiled native build.

## Revision history
- `v0.1.4 Revision 7 — Search Fix`: retains the Mouse Buttons module and direct detail toggles; fixes case-insensitive search helper behavior and removes a test-only warning. Touch QWERTY search, scroll-wheel navigation and mobile Client Settings remain included. Package/API validation is pending.
- `v0.1.3 Revision 1 — Keybind & Settings`: corrected key tuple order, interactive client settings, HUD alignment correction and revisioned bundle name. Requires fresh Horizon native compile and device verification.
- `v0.1.1 — Touch Access`: version bump across package metadata and visible Mods title; includes the touch-launch settings action. Requires a fresh Horizon native compile and device verification.

## Verification
- Native API check run [46498347830](https://github.com/cagagllll-ai/Horizon-PvP-Plus/actions/runs/46498347830) passed Rust formatting, native bundle metadata validation, `cargo check`, and crate tests.
- Source packaging run [46498347905](https://github.com/cagagllll-ai/Horizon-PvP-Plus/actions/runs/46498347905) passed and uploaded `horizon-pvp-plus-hnmod`.
- The package artifact is a source bundle, not a compiled Android library.
- CI does not prove Horizon's Android build service succeeded, the native build is selected, hooks dispatch at runtime, or the mod works on the user's phone.

## Product scope
Visual/HUD, accessibility, performance diagnostics and legitimate client-side QoL only. No aim assist, automated attacks/clicking, reach modification, trigger bots, packet manipulation or anti-cheat bypasses.

## Engineering rules
1. Keep the Horizon source/API pin unless compatibility is explicitly rechecked.
2. Never invent hook contracts, helpers, manifest fields or build commands.
3. Never use the legacy WASM API as a production path.
4. Never patch or redistribute the Horizon APK.
5. Native code requires explicit user review and trust approval.
6. Mark unimplemented features as planned; distinguish source implementation from device verification.
7. Preserve unrelated files and report exact tests/results honestly.
