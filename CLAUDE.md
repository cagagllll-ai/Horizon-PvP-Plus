# Claude instructions — Horizon PvP+

Read `PROJECT_STATE.md`, `docs/COMPATIBILITY_AUDIT.md`, and `CLIENT_DESIGN.md` before changing code.

## Product
Build Horizon PvP+ as one unified, modular client-side enhancement suite for Horizon Android. The uploaded Glasswurst screenshot is a design reference only. Do not copy its branding, logo, text, assets, or cheat functionality. Use original Horizon PvP+ branding.

## First task
Design and implement the client shell described in `CLIENT_DESIGN.md`, but first inspect the target Horizon SDK's actual UI/render APIs and official FPS/Keystrokes implementations. Establish whether the SDK can render the proposed full-screen settings interface and overlays. If not, document the limitation and propose the smallest supported alternative before implementing.

## Required shell
- Category navigation, module search, module list with enable/disable switches, selected-module settings panel.
- Categories: Combat, Movement, Player, Render, World, Misc, Client.
- Glass-like translucent panels, rounded corners, subtle violet/blue/cyan accents, soft depth, dark theme.
- Responsive touch-first mobile layout; collapse the desktop three-column layout appropriately on narrow screens.
- Data-driven module registry and shared settings/persistence patterns.
- Placeholder modules must be clearly marked planned/unavailable, never represented as working.

## Allowed scope
Client-side HUD, visual customization, accessibility, performance diagnostics and legitimate quality-of-life features.

## Excluded
No aim assist, auto-clicker, automated attacks, reach modification, trigger bots, packet manipulation, anti-cheat bypasses, or other server-authoritative gameplay manipulation.

## Engineering rules
- Target commit: `GoyDevv/Horizon-Android` at `f1a105d2745a866fe287a8159738c0a20421f772`.
- Do not invent APIs, hooks, manifest fields, package formats or build commands.
- Do not assume a Java Fabric/Forge JAR or Sodium can load in Horizon.
- Prefer supported `horizon-mod-sdk` interfaces for HUD/client features. Use native mixins only when source evidence proves necessary.
- Do not patch or redistribute the Horizon APK.
- Check third-party code and asset licenses before reuse.
- Make small reviewable commits. Include build/test commands and honest results.
- Never claim a feature works without successful build and device validation.
- Do not overwrite unrelated files or ask the user to copy large code blocks manually.
