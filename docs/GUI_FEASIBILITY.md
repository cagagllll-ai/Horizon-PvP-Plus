# GUI feasibility — Horizon PvP+

**Pinned target:** `GoyDevv/Horizon-Android` commit `f1a105d2745a866fe287a8159738c0a20421f772`.

## Finding: a standalone native client screen is supported

The target commit's generated native API exposes the following documented interfaces:

- `Host::mod_screen_open(mod_id)`, `mod_screen_close(mod_id)`, and `mod_screen()` (API 111). This opens a mod-owned screen over the world, without pausing single-player, and Escape closes it.
- `Hooks::screen_render_post(host, event)` receives a mutable `HudBatch` and `NativeScreenView`. The view exposes screen id, rectangle, mouse position and partial tick.
- `Hooks::screen_mouse_button_pressed_pre` / `released_pre` receive the open screen, button and modifiers; returning `Flow::Cancel` consumes the event.
- `Hooks::screen_mouse_scrolled_pre`, `screen_key_pressed_pre`, and `screen_char_typed_pre` provide scroll, key and text-entry events, also cancellable.
- The host exposes `fill(batch, rect, argb)`, `quad(batch, points, argb)`, and `text(batch, text, at, rgb, shadow)` for custom GUI drawing.
- The API docs explicitly say the mod draws its screen in `native_screen_render_post` and handles clicks, scroll, keys and typing there.

These contracts support a real custom screen rather than the legacy WASM menu. The prototype now handles Escape with `screen_key_pressed_pre` (API 104, included in pinned API 111) and consumes the key before vanilla can act on it. They are native privileged code, not a sandboxed SDK.

## Android touch evidence

At the pinned source, `crates/horizon-client/src/game/android_input.rs` routes Android touch through the window event handler. The touch gesture path synthesizes `CursorMoved` and left `MouseInput` events for taps, while the direct-pointer path also synthesizes mouse input. Therefore a mod screen's normal mouse hooks can receive Android taps, and `NativeScreenView.mouse` supplies GUI-pixel pointer coordinates. Drag/scroll and keyboard/IME behavior still need an on-device proof test; do not claim those fully work until tested.

## Implementation implications

1. Build the shell as one native mixin bundle pinned to the target Horizon commit and requiring native hook API 111.
2. Use `mod_screen_open("horizon_pvp_plus")` to open it; use the screen id check before drawing or consuming input.
3. Draw the glass-style surface with the documented GUI batch fill/quad/text helpers.
4. Handle taps via mouse button hooks; handle scroll, Escape/back, keyboard and text via their respective hooks.
5. Keep module state/settings in the mod's own persistent storage mechanism only after its exact supported API is verified.
6. Keep feature toggles honest: a switch can be shown as planned until the corresponding feature is implemented and tested.

## Important safety and distribution constraints

Horizon documents native mods as privileged native code with the player's rights. They are always on in the built game; there is no per-mod runtime switch. First install shows a trust notice, and native builds are subject to a warning. A native bundle must not be built, trusted, installed or distributed on the user's instance without their explicit approval.

The pinned native API and launcher build path must be verified against the user's installed build before packaging. The screen feature is source-supported, but a successful build and real Android touch test remain outstanding.

## Source references

- `crates/horizon-client/src/mod_api/generated_host.rs`: API 111 screen open/close/current-screen methods; GUI fill/quad/text.
- `crates/horizon-client/src/mod_api/generated.rs`: screen render and input hook contracts/events.
- `crates/horizon-client/src/mod_api.rs`: `NativeScreenView` and native GUI types.
- `crates/horizon-client/src/game/android_input.rs`: Android touch to pointer/mouse event routing.
- `docs/native-mods.md`: native bundle trust, hook API compatibility and launcher build flow.
