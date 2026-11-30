# Compatibility audit — Horizon Android

**Target:** `GoyDevv/Horizon-Android` commit `f1a105d2745a866fe287a8159738c0a20421f772`  
**User-reported app build:** Horizon Android `1.0.1-dev.119`

## Important correction

The earlier draft of this audit incorrectly treated the Rust/WebAssembly `horizon-mod-sdk` examples as the supported implementation route. The target commit's current documentation explicitly says legacy `mod.wasm` mods do not run any more. The SDK source remains in the tree, and old FPS/Keystrokes examples remain workspace members, but they must not be used as the basis for a new working client without evidence that the installed runtime still loads them.

The current supported code-mod path documented by this commit is **native mods**: a `.hnmod` bundle (or a combined native/content `.hmod` on supported launchers), built into the game by Horizon's launcher. These are native code, require the user's explicit trust, and are always on once built into that game.

## Verified source evidence

- `docs/api/mod-files.md`: `mod.wasm` is described as a legacy WebAssembly mod and is refused in a file with native code; the supported code format is `horizon-native.json` plus `mixins/<id>/`.
- `docs/native-mods.md`: native mods are Rust mixin bundles, built for a specific Horizon commit; documents native hook points, render hooks, UI hooks, build/trust workflow, and the stable hook API.
- `crates/cargo-horizon-mod/src/main.rs`: `cargo horizon-mod new --template native --horizon <commit>` creates the native trait-mod template; its output directs the user to `horizon-launcher native-build <folder> --instance <instance> --trust-native-code`.
- `crates/cargo-horizon-mod/template/native/horizon-mixin.toml` and `api/src/lib.rs`: minimal native trait-mod bundle structure.
- `native-hooks.json`: named hooks include `frame`, `hud`, `screen`, `screen_draw`, `screen_click`, `gui_render_post`, mouse/key events and `health_hud`.
- `crates/horizon-client/src/mod_api/generated.rs`: `Hooks` trait contracts and event structures.
- `crates/horizon-client/src/game/native_hooks.rs`: HUD and GUI hook dispatch locations.
- `crates/horizon-client-render/src/gfx/native_render.rs`: renderer-level hooks.

## What this means for the unified client

### Feasible with documented native hooks
- Draw HUD panels and custom shapes through the `hud` hook and Host drawing helpers.
- Read keyboard and mouse button events through the `key` hook.
- Use `frame`/tick hooks for client-side updates.
- Use `health_hud` to replace health/armor/food/air rows, subject to its exact contract.
- Use screen hooks for supported existing screen contexts and render hooks for supported rendering work.
- Store module settings in the documented native config directory, using a project-owned config file.

### Still requires a proof of concept
The Glasswurst-style **free-standing, interactive, three-column client menu** is not proven by the basic SDK examples. The legacy WASM UI API only exposes stacked text/button/list widgets and the legacy runtime is documented as no longer running those mods. Native hook contracts include GUI rendering and screen events, but the exact way to create a new standalone screen, receive pointer coordinates/touch input, and own focus must be demonstrated from source before committing to that architecture.

Do not mistake the block-container `screen` / `screen_draw` hooks for a general-purpose client settings screen: their documented contract is for a mod block's container screen.

## Recommended engineering decision

1. Use a **native mod bundle** as the implementation target, pinned to the user's reported Horizon commit.
2. First build a minimal, harmless native proof of concept using the supported template and launcher workflow. Do not yet add a large module framework.
3. Separately prove the menu lifecycle: open/close, draw, touch/mouse coordinates, click routing, keyboard focus and Android back/Escape behavior.
4. If the hooks cannot provide a standalone screen, decide whether a small, explicitly version-pinned native integration is feasible. Do not promise an SDK-only glass menu.
5. Once the shell path is proven, add a data-driven module registry and independent module settings. Start with visual/HUD modules.

## Compatibility and safety
- The target commit is the user's reported build ID; re-check the actual app's commit and launcher before building.
- Native code runs with the player's rights and requires a trust/build confirmation. Never trigger or imply that the user has trusted native code without their explicit consent.
- No APK patching or redistribution.
- No aim assist, auto-clicking, automated attacks, reach changes, trigger bots, packet manipulation or anti-cheat bypasses.
- No feature is complete until it builds and is tested on the user's device.
