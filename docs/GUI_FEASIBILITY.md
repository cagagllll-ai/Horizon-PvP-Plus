# GUI feasibility — Horizon PvP+

## Desired design
A centered glass-style settings panel with category navigation, searchable module list, selected-module settings, and compact HUD widgets. See `CLIENT_DESIGN.md`.

## Current finding
The old `horizon-mod-sdk` WIT UI API provides game-laid-out stacked text/button/list widgets and HUD shapes, but `docs/api/mod-files.md` says `mod.wasm` is legacy and no longer runs. The current native system has named hooks for HUD, GUI render post, screens, screen input, keys and mouse events.

The native `screen` / `screen_draw` / `screen_click` hooks are documented for **mod block-container screens**, not a general-purpose client settings screen. `gui_render_post` receives a mutable GUI batch but no pointer coordinates. The global key hook receives a key name and pressed state, but not pointer coordinates. Therefore these facts alone do not yet prove that a standalone interactive settings overlay can be created.

## Required proof before implementation
Inspect the target commit's native hook contracts and the launcher's screen lifecycle. Demonstrate:
1. How a mod opens a new standalone client screen while in-world.
2. How Android touch/mouse coordinates are obtained for that screen.
3. How click, drag, scroll, text input and back/Escape are routed and consumed.
4. How the screen draws custom shapes/text with the desired glass treatment.
5. How it returns to gameplay without leaving input captured.

Do not implement a fake clickable UI with controls that cannot receive events. If no supported path exists, report the limitation and propose the smallest version-pinned native integration.

## First technical milestone
A minimal native bundle pinned to the target Horizon commit that logs/announces its load and safely demonstrates one supported client HUD drawing hook. This validates the native build pipeline before the larger GUI work. No APK modifications.
