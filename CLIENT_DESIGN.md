# Horizon PvP+ — Unified Client Design

## Product direction
Horizon PvP+ is a unified, modular client-side enhancement suite for Horizon Android, bringing compatible visual and quality-of-life features into one client and one settings experience.

The uploaded Glasswurst screenshot is a **visual design reference only**. Do not copy its name, logo, branding, text or proprietary assets. Create original Horizon PvP+ branding.

This is not a new Minecraft launcher or a port of the pictured client. It must be implemented through Horizon's supported native-mod system.

## Visual direction
- Large centered translucent glass-style settings panel over gameplay.
- Rounded panels, soft depth and restrained violet/blue/cyan accents.
- Category navigation, searchable module list, selected module settings.
- Original Horizon PvP+ header, version and close control.
- Compact in-game overlays: FPS/diagnostics, coordinates/direction, keystrokes/CPS, enabled modules and potion effects where supported.
- Responsive, touch-first layout; gameplay remains visible.
- Dark theme first; configurable opacity, scale, position and visibility where technically supported.

## Categories
These are organizational groups, not promises every feature is already supported:
1. **Combat** — crosshair, hit confirmation, CPS and visual target information where supported.
2. **Movement** — keystrokes and sprint/sneak indicators.
3. **Player** — armor, health and potion HUD where supported.
4. **Render** — visual effects, entity hitbox visualization where supported and fair-play appropriate.
5. **World** — coordinates, direction/compass and environment information where supported.
6. **Misc** — utilities and convenience widgets.
7. **Client** — global settings, profiles, theme, module management and about/version.

## Fair-play exclusions
Do not implement aim assistance, auto-clicking, automated attacks, reach or attack-speed changes, trigger bots, packet manipulation, anti-cheat bypasses or other server-authoritative gameplay manipulation. Focus on client-side HUD, accessibility, visual customization, performance diagnostics and legitimate QoL.

## Architecture
- Use Horizon's **native mod bundle** system (`.hnmod`). `.hmod` is the content-mod format; a combined native/content `.hmod` is supported only by launcher/game versions that explicitly implement it. The user's Mods-page `.hmod HTTPS link` field is not assumed to install native `.hnmod` bundles. See `docs/LAUNCHER_INSTALL_PATH.md`.
- Native mods are built into the game by Horizon's launcher and require explicit trust. They are not ordinary standalone WASM plugins.
- Do not use the legacy `horizon-mod-sdk` WASM examples as a production route; the target commit's mod-file docs say legacy `mod.wasm` no longer runs.
- Use named native hook points where possible, pinned to the user's target Horizon commit.
- First prove how to open and own a standalone client settings screen, draw it, receive touch/mouse events, handle keyboard/back input and return focus to gameplay.
- Do not confuse block-container screen hooks with a general client menu.
- Shared module registry, settings persistence, design tokens and reusable controls.
- No feature is functional until built and tested on the user's actual Horizon build.

## Delivery phases
1. **Native feasibility:** validate target commit, native bundle build/trust flow and standalone screen lifecycle/input.
2. **Client shell:** original settings window, categories, module registry, search, module rows, settings panel and responsive mobile behavior.
3. **First modules:** crosshair, keystrokes/CPS, FPS and coordinates/direction where supported.
4. **Further modules:** player HUD, visual indicators, accessibility and performance diagnostics.
5. **Profiles and polish:** persistence, presets, UI customization and compatibility checks.

## First-shell acceptance criteria
- Original Horizon PvP+ branding and visual language.
- Data-driven categories/modules, not hard-coded separate screens.
- Search and module settings are functional.
- Touch-friendly Android layout.
- Unsupported/planned modules are clearly labelled.
- No copied Glasswurst assets or excluded cheat features.
