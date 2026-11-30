# Claude instructions — Horizon PvP+

## Mandatory reading before any code changes

Read these files in this order:
1. docs/CLAUDE_AUDIT_HANDOFF.md — latest detailed audit, confirmed bugs, diagnostics and exact implementation order.
2. PROJECT_STATE.md
3. CLIENT_DESIGN.md
4. docs/MODULE_CATALOG.md
5. docs/COMPATIBILITY_AUDIT.md
6. docs/GUI_FEASIBILITY.md
7. docs/DEVICE_TEST_PLAN.md
8. docs/LAUNCHER_INSTALL_PATH.md
9. native/horizon_pvp_plus/README.md

## Current verified reality

- Product: Horizon PvP+, a unified native client-side enhancement suite for Horizon Android.
- Target Horizon source: GoyDevv/Horizon-Android at f1a105d2745a866fe287a8159738c0a20421f772.
- Native bundle: native/horizon_pvp_plus/, mod ID horizon_pvp_plus, hook API requirement 111.
- Current code is a menu prototype only. The 15 catalog entries are planned/inactive placeholders, not functional modules.
- The user reported that /horizonpvp returns Minecraft's red "Unknown or incomplete command" error. This is a real runtime failure; do not describe the command/menu as working.
- Current lib.rs has commands and command callbacks, but no global Hooks::key implementation. Pinned API 111 already supports global Hooks::key; Right Ctrl is key.keyboard.right.control. Implement it; do not upgrade to API 121 without a verified reason.
- Current command handler ignores the bool from host.mod_screen_open and always cancels the command. Fix the silent-failure path.
- The Installed-mods row marked ACTIVE does not prove the selected game instance is running a compiled native build. Verify the Native build row, build inventory, selected instance and compile result.
- CI success proves only what its steps actually run. It does not prove native Android compilation, runtime hook dispatch or device behavior.
- Latest audited repository HEAD at audit time: 575d4fe6b049f2af429680d779319d00a2edf77c. Re-check HEAD before work; do not overwrite newer commits.

## Immediate assignment — follow this order

### 1. Establish runtime diagnosis
- Inspect the pinned Horizon source at the exact commit above.
- Verify the native bundle layout and manifest against docs/api/mod-files.md and docs/horizon-native-mods.md.
- Add safe diagnostics for mod hook load, command registration, command dispatch and screen-open success using only documented APIs.
- Determine whether the user's current selected instance is a native build containing horizon_pvp_plus. Do not infer this from ACTIVE.
- Do not ask the user to build/trust native code without source review and explicit approval.

### 2. Fix menu opening and Right Ctrl
- Implement Hooks::key from pinned API 111.
- Match only event.key == "key.keyboard.right.control" and event.pressed == true.
- Toggle this mod's screen: close if host.mod_screen() == Some(MOD_ID); otherwise attempt host.mod_screen_open(MOD_ID) and inspect its bool result.
- The global key hook is not cancellable; investigate possible existing Right Ctrl game mapping conflicts. Never claim the key is consumed.
- Repair command handling so mod_screen_open failure is not silently swallowed.
- Prove commands and command hooks are dispatched. The command event is supplied without the slash.
- Preserve Escape and header-X close behavior.

### 3. Add regression tests and validator coverage
- Test exact Right Ctrl name, key-down vs key-up, open/close toggle, failed open, and unrelated keys.
- Test command registration and command matching, including argument behavior.
- Add post-package archive checks for exact manifest and mixins/horizon_pvp_plus/ paths.
- Make the package workflow run when the validator changes.
- Replace source-marker checks with pure helper tests or robust structural checks where possible.

### 4. Repair UI shell
- Centralize drawing layout and hit-testing in pure helpers.
- Test small portrait, landscape, low UI scale and narrow bounds.
- Clamp all pane/body sizes; prevent negative height and overflow.
- Add module-list scrolling and proper touch/back handling.
- Search/settings/persistence only after verifying exact supported API.

### 5. Implement modules separately
- Verify each data source/hook in the pinned source before implementation.
- Begin with low-risk read-only diagnostics (FPS, coordinates), then local input features (keystrokes/CPS) if supported.
- Each module needs tests, CI, and actual device validation before status changes from planned.
- Never fake module toggles or claim Sodium-level optimization without a verified engine-level route.

## Product and safety constraints

- Use original Horizon PvP+ branding; the Glasswurst image is design reference only.
- Use native trait mods, not the legacy WASM SDK.
- .hnmod is a source bundle; Horizon's build service compiles the Android game library.
- Native mods run with the game's privileges. User must review source and explicitly approve native trust.
- Never patch or redistribute the Horizon APK.
- No aim assist, auto-clicker, automated attacks, reach modification, trigger bots, packet manipulation, anti-cheat bypasses or other server-authoritative gameplay manipulation.
- Use only APIs and dependencies verified in the pinned Horizon source.
- Make small reviewable commits, preserve unrelated changes, and report exact tests/results honestly.
- A passing Linux cargo check is not proof of Android runtime success.
