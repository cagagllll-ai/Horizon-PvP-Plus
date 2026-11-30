# Horizon PvP+ — Unified Client Design

## Product direction

Horizon PvP+ is a unified, modular **client-side enhancement suite** for Horizon Android. It brings multiple independent, compatible quality-of-life and visual modules into one client, with one consistent settings interface.

The uploaded Glasswurst screenshot is a **visual design reference only**. Do not copy its name, logo, branding, text, proprietary assets, or its cheat functionality. Create original Horizon PvP+ branding and original UI assets.

This is not a new Minecraft launcher and not a port of the pictured client. It is a unified mod/client experience built for the user's Horizon environment.

## Visual direction from the reference

- Large centered translucent glass-style settings window over live gameplay.
- Rounded panels, soft shadows, subtle blur/translucency, restrained violet/blue/cyan accents.
- Three-column desktop/tablet layout: category navigation on the left, module list in the center, selected module settings on the right.
- Header with original Horizon PvP+ identity, version, game version and close control.
- Left navigation with category icons and module counts.
- Search field for finding modules.
- Each module row has an icon, name, short description, enable/disable switch, and settings shortcut where applicable.
- Selected module panel uses tabs only when there are genuinely distinct settings groups.
- Compact in-game overlays around the edges: FPS/ping/coordinates/direction, keystrokes/CPS, enabled-modules list, potion effects, and a small client status indicator.
- Responsive layout: on narrow/mobile screens, collapse the three columns into navigable screens or tabs; controls must remain touch-friendly.
- Keep gameplay visible and avoid excessive visual obstruction. Provide opacity, scale, position and visibility controls for HUD widgets.
- Support dark theme first; theme customization can come later.

## Proposed navigation categories

These are organizational groups, not promises that every feature is already supported:

1. **Combat** — visual-only combat information and feedback: crosshair, hit confirmation, CPS, target information where exposed by supported APIs, damage indicators where supported.
2. **Movement** — keystrokes, sprint/sneak state indicators, movement HUD.
3. **Player** — armor, health and potion-effect displays where supported.
4. **Render** — visual settings, entity hitbox visualization where supported and fair-play appropriate, particles and visual clarity options.
5. **World** — coordinates, direction/compass, biome or environment information where supported.
6. **Misc** — small utilities and optional convenience widgets.
7. **Client** — global settings, profiles, UI scale, theme, module management and about/version information.

## Fair-play and scope exclusions

The screenshot includes features such as aim assist, auto clicker, reach modification and trigger bot. These are **not part of Horizon PvP+**. Do not implement or propose:
- aim assistance or automated targeting;
- auto-clicking or automated attacks;
- reach or attack-speed changes;
- trigger bots;
- packet manipulation, anti-cheat bypasses or server-authoritative gameplay manipulation.

Horizon PvP+ should focus on client-side HUD, accessibility, visual customization, performance diagnostics and legitimate quality-of-life features.

## Architecture principles

- One client shell and module registry; modules are independent, discoverable and individually configurable.
- A shared settings/persistence layer, with per-module defaults and safe migrations.
- Shared UI components and design tokens; avoid each module implementing its own settings screen.
- Keep the module API aligned with the exact Horizon SDK/build that is actually supported.
- Prefer the documented Horizon Rust/WebAssembly SDK for HUD features where its APIs suffice. Use native mixins only when a required capability cannot be implemented through the supported SDK and source evidence justifies it.
- Do not claim that a category or feature works until its API support, build and in-game behavior are verified.
- Do not bundle unrelated third-party mods or assets without checking licenses and compatibility. Reimplement compatible features using documented APIs where needed.

## Delivery phases

1. **Shell prototype:** original Horizon PvP+ window, category navigation, module registry, search, module rows, settings panel, responsive/mobile navigation.
2. **First functional modules:** custom crosshair, keystrokes/CPS, FPS and coordinates/direction where the target SDK exposes them.
3. **Player and visual modules:** armor/potion HUD, hit feedback, visual indicators and other supported features.
4. **Profiles and polish:** persistent settings, presets, performance profiling, UI customization and compatibility checks.

## Acceptance criteria for the first shell

- Uses original Horizon PvP+ name and branding.
- Matches the visual language described above without copying Glasswurst assets.
- Categories and module list are data-driven, not hard-coded as separate screens.
- Search filters the module list.
- Module switches and settings controls are functional in the prototype.
- Mobile/touch layout is usable.
- No cheat features from the reference are included.
- Clearly labels placeholder modules as planned/not yet implemented.
