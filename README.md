# Horizon PvP+

A unified, modular client-side enhancement suite for Horizon Android. The visual direction uses the user's Glasswurst screenshot as a design reference only; Horizon PvP+ uses original branding and excludes cheat automation.

## Current status

**In-game test candidate / not a finished client release.** The latest GitHub Actions run passed Rust formatting, bundle metadata validation, `cargo check`, crate tests, source `.hnmod` packaging and artifact upload. The artifact is a source bundle; Horizon's Android build service must still compile it, and the screen has not yet been tested on-device.

## Target compatibility

- Reported Horizon Android version: `1.0.1-dev.119`
- Reported upstream commit: `f1a105d2745a866fe287a8159738c0a20421f772`
- Source: [GoyDevv/Horizon-Android](https://github.com/GoyDevv/Horizon-Android)

The target's current documented code-mod system is native Rust trait mods. Legacy WASM mods are not a supported production route.

## Prototype

Path: `native/horizon_pvp_plus/`

- Contains source hooks intended to open the mod-owned screen through `/horizonpvp`; the user's first device test returned `Unknown or incomplete command`, so runtime opening is currently broken/unverified.
- Right Ctrl is the intended toggle but is not yet implemented in the current source.
- Draws a dark glass-style UI with categories, module list and selected-module details.
- Handles category and module selection clicks.
- Module toggles are placeholders; no gameplay/HUD feature is claimed complete.

## Validation

See [GitHub Actions](https://github.com/cagagllll-ai/Horizon-PvP-Plus/actions) and [the compatibility audit](docs/COMPATIBILITY_AUDIT.md).

The compile workflow checks the native API crate against the pinned Horizon source. A passing Linux check is necessary but does not prove the launcher can build the bundle or that Android touch works.

## Safety

Native mods are privileged code running with the game's rights and are always on in the resulting game build. Review all source and explicitly approve native-code trust before building/installing. No APK patching, automated attacks, aim assistance, reach changes, packet manipulation or anti-cheat bypasses.

## Project documents

- [Client design](CLIENT_DESIGN.md)
- [Module catalog and implementation order](docs/MODULE_CATALOG.md)
- [Compatibility audit](docs/COMPATIBILITY_AUDIT.md)
- [Standalone screen feasibility](docs/GUI_FEASIBILITY.md)
- [Android device acceptance test](docs/DEVICE_TEST_PLAN.md)
- [Claude development instructions](CLAUDE.md)

## Roadmap

1. Pass native API compile check.
2. Verify launcher build/package workflow.
3. Test standalone screen on Android.
4. Finish responsive shell, search, settings controls and persistence.
5. Implement and device-test legitimate visual/HUD modules.
