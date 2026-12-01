# Horizon PvP+ native prototype

**Current release: v0.1.4 · Revision 7 — Search Fix**

**Bundle filename:** `Horizon-PvP-Plus_v0.1.4_rev7.hnmod`

This is the first native trait-mod prototype for the unified Horizon PvP+ client.

## Target compatibility
- Horizon source: `GoyDevv/Horizon-Android`
- Pinned commit: `f1a105d2745a866fe287a8159738c0a20421f772`
- Native standalone-screen hook API: 111
- Mod id: `horizon_pvp_plus`

## Revision 7 (v0.1.4) — Search Fix
- Corrected native key tuple order to `[name, label, default]`; the previous release reversed the label and default key. Right Ctrl is now the actual default value.
- Added HUD position presets: Top Left, Top Center and Top Right.
- Split LMB and RMB into independent pressed-state tiles with independent CPS counts.
- Added Shift and Ctrl key indicators.
- Added drag-to-reposition for the client window (position applies on release).
- Added an interactive Client Settings panel with toggles for keystrokes, mouse buttons, CPS, FPS, Performance Mode, coordinates and compass, plus HUD position cycling.
- Added a searchable module list with keyboard input, Backspace and clear control, plus wheel scrolling for long module lists.
- Added a built-in touch QWERTY keyboard (letter keys, delete and clear) so Android users can search without opening the system keyboard.
- Improved virtual-keyboard hitboxes so taps outside the keyboard dismiss it instead of being swallowed.
- Added a dedicated Mouse Buttons module and enable/disable controls directly on implemented module detail panels.
- Made module filtering case-insensitive and removed a release-only unused test helper.
- Corrected Top Center placement to center the complete HUD panel.
- Made the Client Settings panel use a compact two-column mobile layout with tighter row spacing and matching touch hitboxes.
- Allowed non-left mouse input and clicks outside custom controls to pass through to the underlying screen instead of swallowing them.
- Rebuilt the keystrokes overlay as a larger glass panel with aligned W/A/S/D keycaps and a separate bottom row for SPACE, SHIFT and CTRL.
- Bumped native bundle, mixin and crate versions to `0.1.4`.

## Implemented in source (device verification still required)
- Native mod-owned screen with original dark glass-style panel, category navigation, module catalog and inactive-state detail pane.
- Open/close command route for `/horizonpvp`; failed screen-open attempts fall through rather than being silently consumed.
- Global Right Ctrl key-down toggle using the pinned API 111 key hook. The hook is not cancellable; it does not suppress any vanilla key mapping.
- Escape and header-X close paths.
- Keystrokes HUD (W/A/S/D/Space/Shift/Ctrl) driven by local input events.
- Independent LMB/RMB pressed-state indicators and rolling one-second CPS counters, plus a dedicated Mouse Buttons module.
- Optional rolling one-second FPS counter.
- Optional coordinates HUD and eight-way direction compass from the client camera snapshot; both have Client Settings toggles and module-detail switches.
- HUD corner, visibility and Performance Mode settings. Performance Mode skips this mod's decorative glow/reflection work only; it does not change Minecraft's renderer, shader workload, or guarantee higher game FPS.
- The 16 catalog entries include six source-implemented HUD modules; the rest remain planned/inactive.

## Not implemented / not verified
- The remaining catalog entries beyond the six source-implemented HUD modules are UI placeholders, not working modules.
- No ping, armor, potion, hitbox, damage-indicator or custom-crosshair feature yet.
- No persistent profile system yet. The built-in touch QWERTY keyboard handles module search. The menu window can be dragged by its header, but its offset is session-only.
- Android screen open, touch, rotation, Escape/back and Right Ctrl behavior still require testing on the exact installed Horizon build. CI is not device validation.

## Native-code warning
Horizon native mods are privileged native code and are always enabled in the resulting game build. Do not build, trust, install, or distribute this bundle on a user's instance without their explicit approval. Review the entire source before trusting it.

## Build
The target Horizon source documents the native template command:
```sh
cargo horizon-mod new <path> --template native --horizon f1a105d2745a866fe287a8159738c0a20421f772
```
The template emitted by the pinned source uses a git dependency on `horizon-rust/horizon`; this project intentionally points `horizon-client` at the exact reported fork/commit above. The launcher-side native build command documented by the pinned template is:
```sh
horizon-launcher native-build <path> --instance <instance> --trust-native-code
```
Do not run the trust/build command until the user has reviewed and approved the native code.
