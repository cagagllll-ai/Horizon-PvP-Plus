# Claude instructions — Horizon PvP+

## Mandatory reading before any code changes

Read these files in this order:
1. docs/CLAUDE_AUDIT_HANDOFF.md — original audit plus follow-up implementation status.
2. PROJECT_STATE.md
3. CLIENT_DESIGN.md
4. docs/MODULE_CATALOG.md
5. docs/COMPATIBILITY_AUDIT.md
6. docs/GUI_FEASIBILITY.md
7. docs/DEVICE_TEST_PLAN.md
8. docs/LAUNCHER_INSTALL_PATH.md
9. native/horizon_pvp_plus/README.md

## Current verified reality (2026-12-01)

- **Read docs/design/README.md first.** Source analysis at the pin shows the Android build does not compile or run an imported `.hnmod`'s Rust code, the client lacks the mod-screen and camera host methods, and touch taps skip mod mouse hooks. Where bullets below say the screen, command, toggle, coordinates or compass are implemented, that means source only; they cannot work at this pin.
- Product: Horizon PvP+, a unified native client-side enhancement suite for Horizon Android.
- Target Horizon source: GoyDevv/Horizon-Android at `f1a105d2745a866fe287a8159738c0a20421f772`.
- Native bundle: `native/horizon_pvp_plus/`, mod ID `horizon_pvp_plus`, hook API requirement 111.
- Latest source commit: `888b7e64da1007e7b2b0f7e9d3eac0d0433e1efb` (v0.1.4 revision 7, case-insensitive module search helper).
- The source includes a mod-owned glass-style screen, category/module navigation, Escape/X close, a `/horizonpvp` command route, and a Right Ctrl key-down toggle using API 111 `Hooks::key`.
- The user previously reported `/horizonpvp` as "Unknown or incomplete command". That runtime issue is not proven resolved until the correct compiled native build is selected and the hook is tested on-device.
- Source-implemented HUD features: keystrokes (W/A/S/D/Space), local LMB/RMB pressed indicators, rolling one-second CPS, and an optional rolling one-second FPS counter.
- Settings include HUD corner, keystrokes visibility, mouse/CPS visibility, FPS visibility and Performance Mode. Performance Mode skips this mod's glow/reflection decoration only; it does not alter Minecraft's renderer or guarantee a 70 FPS shader target.
- The remaining catalog entries are placeholders and must remain labelled planned/inactive. Do not claim armor, potion, coordinates, ping, crosshair, hitboxes, damage indicators, profiles or other listed features are implemented.
- Command handling returns `Flow::Continue` when the screen cannot be opened instead of silently consuming the command.
- The Right Ctrl hook is global and not cancellable. Do not claim it consumes the key or cannot conflict with vanilla key mappings.
- Latest native API CI run `46498347830` passed formatting, metadata validation, `cargo check`, and crate tests.
- Latest revision 7 package run `46578611862` passed and uploaded artifact `Horizon-PvP-Plus_v0.1.4_rev7` (artifact ID `15453054370`). API validation run `46578611839` is in progress.
- CI proves source compilation/tests and archive packaging only. It does not prove Horizon's Android build service succeeded, that the active game instance contains the native library, or that hooks/UI work on the user's device.
- The user's previously reported launcher build was Horizon Android `1.0.1-dev.119`; confirm the actual installed build before relying on runtime behavior.

## Current revision: `v0.1.4 Revision 7 — Search Fix`. Bundle filename: `Horizon-PvP-Plus_v0.1.4_rev7.hnmod`.
- Fixed screen-click handling so non-left buttons and unhandled clicks are not swallowed by the custom UI.
- Added a compact mobile Client Settings layout and moved the settings controls into the available main column; hid overlapping inactive Client catalog rows on narrow screens.
- Added opt-in coordinates and eight-way direction compass HUD modules using the pinned API's client camera snapshot, with settings toggles.
- Increased the keystrokes HUD panel to 132x110 GUI units and aligned W/A/S/D with SPACE/SHIFT/CTRL on a separate bottom row.
- Revision 7 includes the dedicated Mouse Buttons module, direct detail toggles, built-in touch QWERTY search and scroll-wheel navigation. Module search matching is case-insensitive; the Right Ctrl helper is test-only. Package and API validation for revision 7 are pending. Do not treat the source bundle as a compiled Android library. This package is a source bundle, not a compiled Android library.

## Remaining work — do not redo completed items

1. Help the user review/import the `.hnmod`, accept native-code trust only after explicit approval, compile it through Horizon, and verify the Native build row for the selected instance.
2. Test menu opening via Right Ctrl and `/horizonpvp`, screen rendering, touch selection, Escape/back, rotation and HUD on the actual device.
3. Diagnose the command-registration/runtime issue if it persists. Distinguish missing native build/instance selection from hook registration/dispatch.
4. Test the search field with a physical keyboard and confirm whether Android touch gestures dispatch the screen-scroll hook; API 111 has no documented soft-keyboard invocation helper.
5. Implement additional modules one by one only after verifying the exact pinned API source and adding tests.
6. Keep all unimplemented entries marked planned. Do not invent APIs, persistent storage, or renderer controls.

## Product and safety constraints

- Use original Horizon PvP+ branding; the Glasswurst image is design reference only.
- Use native trait mods, not the legacy WASM SDK.
- `.hnmod` is a source bundle; Horizon's build service compiles the Android game library.
- Native mods are privileged code running with the game's privileges. The user must review the source and explicitly approve native trust before building/installing.
- Never patch or redistribute the Horizon APK.
- No aim assist, auto-clicker, automated attacks, reach modification, trigger bots, packet manipulation, anti-cheat bypasses or other server-authoritative gameplay manipulation.
- Use only APIs and dependencies verified in the pinned Horizon source.
- Make small reviewable commits, preserve unrelated changes, and report exact tests/results honestly.
- A passing Linux cargo check is not proof of Android runtime success.
