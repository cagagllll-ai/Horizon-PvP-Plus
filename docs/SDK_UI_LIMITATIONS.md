# Horizon SDK UI feasibility notes

**Pinned source:** `GoyDevv/Horizon-Android` commit `f1a105d2745a866fe287a8159738c0a20421f772`.

## What the SDK can do

The target `crates/horizon-mod-sdk/wit/horizon.wit` defines:

- `ui::open_screen`: opens a mod-owned screen with a title and up to 64 widgets.
- `ui::set_settings`: fills a page under Options > Mods.
- UI widgets: text, item, list and button.
- `ui-events::select`: reports a selected list row or button click.
- `render::set-hud` and `render::set-corner`: draw shapes in HUD layers/corners.
- `render::set-hud` supports fill, quad, sprite, item and text shapes, but those are HUD shapes, not a general interactive screen canvas.
- `input::mapping` and `input::clicks_per_second`: read movement/click mapping state and CPS.

## Important design limitation

The SDK explicitly says its UI widgets use the game's own menu layout and appearance: a mod supplies widget contents, not their position or visual styling. The UI WIT only offers text, item, list and button widgets. It does not expose a custom layout tree, text input/search widget, sliders, switches, tabs, arbitrary screen rendering, or pointer/touch callbacks.

Therefore the exact Glasswurst-like three-column translucent client window cannot be implemented through the documented SDK UI alone. We must not pretend otherwise.

## Safe implementation path

1. Build a functional, game-native menu prototype using supported SDK widgets, with a category list, module list, selected module, and enable/disable action.
2. Use the SDK's supported HUD renderer for actual overlay widgets.
3. Separately investigate a native mixin screen implementation only if we want the full custom glass UI. Native mixins modify and rebuild Horizon source, are privileged, and require exact hook evidence and the launcher trust/build process. This is a separate higher-risk engineering milestone.
4. Do not patch the APK, invent custom UI hooks, or claim the glass UI is complete until a supported native screen route is proven and device-tested.

## Source references

- `crates/horizon-mod-sdk/wit/horizon.wit` — `ui`, `ui-events`, `render`, `input` interfaces.
- `crates/horizon-mod-sdk/src/lib.rs` — Rust `Mod` trait and exported event callbacks.
- `mods/official/fps-overlay/src/lib.rs` — official render and settings example.
- `mods/official/keystrokes/src/lib.rs` — official input/render/settings example.
- `crates/horizon-mod-sdk/examples/coords-hud/src/lib.rs` — official game-read and HUD example.
- `docs/mods.md` — mod install and build overview.
- `docs/native-mods.md` — native mixin trust, build and version pinning.
