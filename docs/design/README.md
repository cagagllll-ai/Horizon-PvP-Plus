# Visual design and platform limits (Issue #2)

Status on 2026-12-01: **mockups delivered, native implementation not started.** No native source changed, no revision 8 was built, and nothing was tested on a device. Issue #2's acceptance criteria are not met. The reason is below, and the next step needs the project owner's decision.

## Mockups

All images are design mockups, not screenshots.

| File | Shows |
|---|---|
| [menu-landscape.png](menu-landscape.png) | Menu: category rail, search, module list, detail panel, HUD position selector and preview |
| [menu-search-landscape.png](menu-search-landscape.png) | Search focused with the touch keyboard below the field |
| [hud-overlay.png](hud-overlay.png) | HUD with LMB and RMB pressed together, at Top left, Top center and Top right |
| [menu-sandbox-landscape.png](menu-sandbox-landscape.png) | The most a sandboxed `.hmod` menu is expected to show (see "Alternative route") |

Reproduce them with `scripts/render_design_mockups.py` (instructions in its header).

### Design notes

- Canvas: 600 x 270 GUI pixels, a 2400 x 1080 phone at GUI scale 4. A phone with another GUI scale needs its own layout check.
- Menu: 568 x 246 panel at (16, 12); 86 px category rail; 184 px module column; detail panel in the remaining width.
- HUD: 76 x 108 column at the side anchors. Top center uses a 156 x 80 wide layout so it stays above the crosshair.
- Colours: ink `#0C1124` at 90% alpha, cyan `#5CE1FF` to violet `#8B7CFF` for edges and enabled or pressed states.
- Enabled controls use the gradient and the word "On". Planned modules show "Planned" and have no switch.
- Drawing uses `Host::fill` (rectangles with alpha) and `Host::text`. Rounded corners, gradients and glow are many small fills. There is no background blur.
- The large headings are not a `Host::text` option. A native mod would have to scale the vertices that call appends to `HudBatch.vertices` (a public field). This is untested. If it fails, headings use normal size.
- The mockup font (Tiny5) stands in for the game's font, so text widths will differ.
- Dragging and a minimize button are left out. The close button is drawn, but touch cannot reach it (finding 4).

## Findings at the pinned source

Pin: `GoyDevv/Horizon-Android@f1a105d2745a866fe287a8159738c0a20421f772` (tag `v1.0.1`). These come from reading that source. Finding 2 also ran two of Horizon's parsing functions on the revision 7 bundle. Paths are under `crates/horizon-client/src/`. The exact commit of the installed `1.0.1-dev.119` app is unconfirmed.

### 1. The Rust code in an imported `.hnmod` is not compiled or run

- `compile_profile_blocking` (`game/native_builds.rs:280`) has no caller.
- `offer_compile` is empty, the build row is removed, and `poll_native_builds` returns immediately (`game/native_builds.rs:628-695`).
- No code assigns the launcher's `Page::Compiler`.
- The launcher's build action (`android/catalog.rs:2491`) calls `build_native_mods_payload` (`jar_transpiler.rs:2906`), which writes `build.json` and `bundles.bin`, not the `libhorizon_android.so` that a native start loads.
- The shipped app installs an empty trait-mod list (`android_main.rs:202`).

A source comment says `.hnmod` mods compile in real time and run through `android_bundled.rs`. That file reads their text; it does not execute it.

### 2. What the phone is expected to show instead

`game/android_bundled.rs` reads the bundle's text and switches on features built into Horizon. For revision 7, Horizon's own functions return the title "Horizon PvP+ v0.1.4 — Search Fix Rev 7" and the features `hud_overlay` and `keystrokes`.

Expected result, **not confirmed on a device**:

- The Mods list shows the new title, so the mod looks updated.
- The visuals come from Horizon's built-in code, a single text line such as `[·] [·] [·] [·] • LMB: 0 CPS | RMB: 0 CPS`, whatever this repository's drawing code says.
- The mod's settings page shows only `Corner`, `Show LMB / RMB buttons` and `Show CPS counter`.
- The default command is `/horizon_pvp_plus`, which may explain `Unknown or incomplete command` for `/horizonpvp`.

This is the likely reason the menu never looked different.

### 3. A compiled build would still fail at the menu

The client implements 90 of the 127 `Host` methods. The rest keep a default that calls `unimplemented!`. Missing methods that matter here: `mod_screen`, `mod_screen_open`, `mod_screen_close`, `camera`, `quad`.

Revision 7 calls the screen methods from Right Ctrl, `/horizonpvp`, and its screen key, click and scroll hooks (which run on any screen). It calls `camera` when Coordinates or Compass is enabled. In a compiled build each of these is expected to panic. No panic handler was found around hook calls, so a crash is likely.

CI did not catch this because `cargo check` and the crate tests never run against the game's host.

### 4. Touch taps do not reach mod mouse hooks

Menu taps become synthetic pointer events (`game/pad_menu.rs:349`), and the screen mouse and scroll hooks are skipped for synthetic input (`game.rs:17243`, `game.rs:17407`). A custom menu drawn by a native mod could not be tapped.

## Features unavailable at this pin

| Feature | Reason |
|---|---|
| Custom native menu (including Right Ctrl and the command opening it) | Findings 1 and 3 |
| Tapping menu controls, touch keyboard, dragging | Finding 4; `screen_mouse_dragged_pre` is never dispatched |
| Coordinates and compass | `Host::camera` is unimplemented and the `camera_pose` hook has no caller. Marked "Planned" in the mockups |
| Keystrokes from the touch joystick | By code reading, that path does not call `Hooks::key`. Physical keyboards do |
| Background blur | Not offered by the drawing calls used |

Right Ctrl's identifier, `key.keyboard.right.control`, matches the pinned key table (`crates/horizon-client-input/src/keybinds.rs:254`). That verifies the name only. The key cannot open this menu while finding 3 stands.

In a compiled build, the pieces a HUD needs are present: the `hud` and `frame` hooks, `fill`, `text`, settings, and `key` for physical keys. In-game mouse buttons, including the touch input path, are forwarded to `key` (`game/android_input.rs:554`). Finding 1 still keeps all of it off the phone.

## Alternative route: sandboxed `.hmod` (not verified)

The pinned client still contains the WebAssembly mod runtime and loads imported `.hmod` files.

- Expected to allow: the HUD design (shapes, text, four corners), held-key state, CPS and player position.
- Menu: only the game's ordinary buttons and text, not the glass design.
- Risks: the same text scan also reads `.hmod` files and may shadow the real mod; upstream's build tool no longer builds code `.hmod` files; a later Horizon release may remove the runtime; no load has been tested.
- It reverses this project's "no legacy WASM" rule, so it needs the owner's approval.

## Decision needed

1. **Sandboxed HUD:** the best chance of seeing the new HUD on the phone now, with a plain menu. Start with a minimal load test.
2. **Stay native:** implement this design for a fixed or later Horizon and report findings 1, 3 and 4 to its developer. The phone does not change until Horizon does.
3. **Both:** option 1 now, and report the findings upstream.
