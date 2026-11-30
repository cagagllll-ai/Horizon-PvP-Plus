# Horizon PvP+ native prototype

This is the first native trait-mod prototype for the unified Horizon PvP+ client.

## Target compatibility
- Horizon source: `GoyDevv/Horizon-Android`
- Pinned commit: `f1a105d2745a866fe287a8159738c0a20421f772`
- Native standalone-screen hook API: 111
- Mod id: `horizon_pvp_plus`

## What is implemented in this prototype
- A client command hook that opens a mod-owned screen when the player enters `/horizonpvp`.
- A screen render hook that draws an original dark glass-style panel, categories, module list and a settings preview.
- A command registration hook for `/horizonpvp` and a close control in the header.
- A mouse hook that consumes clicks while the mod-owned screen is open and selects categories/modules.
- A 15-entry planned module catalog spanning Combat, Movement, Player, Render, World, Misc and Client; every entry is marked inactive.

## Not implemented yet
- The module switches are only UI placeholders. They do not activate gameplay/HUD features.
- No persistent settings, search field, slider controls, scrolling list, draggable window, or touch-specific validation yet.
- The screen layout assumes `NativeScreenView.rect` is [x, y, width, height]; confirm this from the exact target implementation and adjust if needed.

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
