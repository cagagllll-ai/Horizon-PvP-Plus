# Compatibility audit — Horizon Android

**Target commit:** `f1a105d2745a866fe287a8159738c0a20421f772`  
**Source:** https://github.com/GoyDevv/Horizon-Android/tree/f1a105d2745a866fe287a8159738c0a20421f772

## Findings

### 1. There are multiple distinct mod systems

Do not treat these formats as interchangeable:

- **Native mixin bundles:** Rust helpers plus `horizon-mixin.toml`, applied to Horizon's Rust source during the launcher's native build. These run with native-code privileges and require the trust/build flow. See `docs/native-mods.md` and `crates/cargo-horizon-mod/template/native/`.
- **Client/server code mods using `horizon-mod-sdk`:** Rust `cdylib` crates compiled to `wasm32-unknown-unknown`; `cargo horizon-mod build` turns them into a WebAssembly component loaded by the game. See `crates/horizon-mod-sdk/src/lib.rs`.
- **Content mods:** Data/assets packages with no code. The template manifest explicitly labels this API 0.2 content-only. See `crates/cargo-horizon-mod/template/content/horizon-mod.toml`.

For a player-facing HUD, the existing official FPS and Keystrokes implementations are the most relevant starting point: they use `horizon-mod-sdk`, not native mixin bundles.

### 2. Existing official HUD implementations are directly relevant

At the target commit:

- `mods/official/fps-overlay/src/lib.rs` implements an FPS overlay using `horizon_mod_sdk::render`, `storage`, and `ui`. It requests a frame/tick callback and draws only when the displayed text changes.
- `mods/official/keystrokes/src/lib.rs` implements movement-key state, mouse buttons, CPS, and jump display. It uses `input::mapping`, `input::clicks_per_second`, render shapes, settings widgets, and persistent storage.
- Their manifests are `mods/official/fps-overlay/horizon-mod.toml` and `mods/official/keystrokes/horizon-mod.toml`. The latter declares `render`, `input`, `ui`, and `storage` capabilities; render/input/ui are marked experimental in that manifest.

These are reference implementations, not proof that every feature is supported identically on every Horizon build. Build and device validation remain required.

### 3. Native mixin template exists inside Horizon source

The template is at `crates/cargo-horizon-mod/template/native/`:

- `horizon-mixin.toml` defines the mod identity and API path.
- `lib.rs` demonstrates the trait-mod `Hooks` interface.
- `api.toml` declares a dependency on Horizon's source crate.

This is distinct from the `horizon-mod-sdk` Wasm path. Do not start from this template for a HUD unless the required HUD interface is unavailable through the SDK and a source hook is demonstrably necessary.

### 4. Initial implementation recommendation

Build a **client-side SDK mod** first, not a native mixin bundle. This is the lowest-risk route for a configurable visual HUD and matches Horizon's own FPS/Keystrokes code.

Proposed sequence:
1. Create a minimal mod crate and manifest using the same structure as the official FPS overlay.
2. Verify it builds as a WebAssembly component with the target Horizon toolchain.
3. Add a small configurable crosshair or combine/refine existing HUD components only after checking the SDK's render and input APIs.
4. Add layout, scale, color and visibility settings with persistent storage.
5. Test installation and runtime behavior on the user's actual Android build.

Do not reimplement FPS or Keystrokes blindly: Horizon already ships official examples/features that may already be installable in the user's version. Determine whether the user wants a unified replacement/combined HUD or an add-on that coexists with them.

### 5. Compatibility caveat

The user's reported installed build ID matches the target source commit. The audit is pinned to that exact commit rather than the moving `android` branch. Confirm the launcher build and toolchain can still fetch/build that commit before promising a working artifact.

## Verified source files

- `crates/horizon-mod-sdk/src/lib.rs`
- `mods/official/fps-overlay/src/lib.rs`
- `mods/official/fps-overlay/horizon-mod.toml`
- `mods/official/keystrokes/src/lib.rs`
- `mods/official/keystrokes/horizon-mod.toml`
- `crates/cargo-horizon-mod/template/native/horizon-mixin.toml`
- `crates/cargo-horizon-mod/template/native/lib.rs`
- `crates/cargo-horizon-mod/template/native/api.toml`
- `crates/cargo-horizon-mod/template/content/horizon-mod.toml`
- `docs/native-mods.md`
