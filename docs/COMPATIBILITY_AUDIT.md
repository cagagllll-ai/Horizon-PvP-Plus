# Compatibility audit — Horizon Android

**Target:** `GoyDevv/Horizon-Android` commit `f1a105d2745a866fe287a8159738c0a20421f772`  
**User-reported app build:** Horizon Android `1.0.1-dev.119`

## Correct implementation route

The target commit documents native Rust trait mods as the supported code-mod route. Legacy `mod.wasm` mods no longer run. A native bundle is a folder with `horizon-mixin.toml` and an `[api]` Rust crate exporting `hooks() -> Box<dyn Hooks>`; the launcher builds it into the game. Native mods run with the player's rights and require explicit trust.

## Verified standalone screen support (native hook API 111)

The target source documents all of the following:

- `Host::mod_screen_open(mod_id)`, `mod_screen_close(mod_id)`, and `mod_screen()`.
- A mod-owned screen is identified in screen hooks by `NativeScreenView.id == "mod"`; use `host.mod_screen()` to check which mod owns it.
- `Hooks::screen_render_post` receives a mutable `HudBatch` and `NativeScreenView`.
- `Hooks::screen_mouse_button_pressed_pre` and release hooks receive the screen, GLFW button and modifiers. Return `Flow::Cancel` to consume the event.
- Scroll, key and character input hooks are also present.
- `Host::fill`, `Host::quad` and `Host::text` draw into the GUI batch in GUI pixels.
- Android touch handling routes pointer movement and touch taps through window cursor/mouse events in `crates/horizon-client/src/game/android_input.rs`. Drag/scroll/IME behavior still requires device validation.

Relevant source files at the pinned commit:
- `docs/native-mods.md`
- `docs/api/mod-files.md`
- `crates/cargo-horizon-mod/template/native/horizon-mixin.toml`
- `crates/cargo-horizon-mod/template/native/api.toml`
- `crates/cargo-horizon-mod/template/native/lib.rs`
- `crates/horizon-client/src/mod_api.rs`
- `crates/horizon-client/src/mod_api/generated.rs`
- `crates/horizon-client/src/mod_api/generated_host.rs`
- `crates/horizon-client/src/game/android_input.rs`

## Current prototype

The project contains a native trait-mod bundle at `native/horizon_pvp_plus/`. It is pinned to the reported Horizon source commit, registers a `/horizonpvp` command, draws a prototype glass panel, and handles category/module selection clicks.

This is not yet a verified installable release. The module toggles are placeholders. The first CI compile attempt failed because the Ubuntu runner lacked ALSA development headers; the workflow was updated to install `pkg-config` and `libasound2-dev`. The subsequent run is the authoritative compile check; inspect its logs before claiming code compiles.

## Build and trust constraints

- The target's documented template is `cargo horizon-mod new <path> --template native --horizon <commit>`.
- The template's bundle structure is the source of truth; do not invent extra manifest fields.
- The native build/trust flow is launcher-specific. Verify the user's installed launcher version and the exact command before asking them to build.
- Native code is privileged and always on in the resulting game build. The user must review and explicitly approve trust before any build/install step that grants native code.
- Do not patch or redistribute the Horizon APK.

## Scope

Focus on visual/HUD, accessibility, performance diagnostics and legitimate client-side QoL. Exclude aim assistance, automated attacks/clicking, reach changes, trigger bots, packet manipulation and anti-cheat bypasses.

## Remaining proof points

1. CI compilation against the pinned Horizon commit.
2. Confirm actual installed app build matches the target commit.
3. Build the bundle through the installed launcher's documented workflow.
4. Test open/draw/click/close on Android.
5. Test scroll, keyboard/IME and Android back/Escape.
6. Implement actual feature modules only after their source hooks and runtime behavior are verified.
