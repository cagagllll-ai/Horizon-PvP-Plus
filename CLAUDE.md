# Claude instructions — Horizon PvP+

Read `PROJECT_STATE.md`, `CLIENT_DESIGN.md`, `docs/COMPATIBILITY_AUDIT.md`, and `docs/GUI_FEASIBILITY.md` before coding.

## Product
Build Horizon PvP+ as one unified, modular client-side enhancement suite for Horizon Android. The Glasswurst screenshot is a design reference only. Use original branding and assets; do not copy its name/logo or cheat functionality.

## Target and architecture
- Target: `GoyDevv/Horizon-Android` commit `f1a105d2745a866fe287a8159738c0a20421f772`.
- Use Horizon's native mixin bundle system. The old `horizon-mod-sdk` WASM route is legacy and must not be used.
- The pinned native API 111 supports a mod-owned screen: `Host::mod_screen_open/close/mod_screen`, `Hooks::screen_render_post`, mouse press/release, scroll, key and char input hooks. GUI drawing helpers include `fill`, `quad` and `text`.
- Android touch is routed to pointer/mouse events in `crates/horizon-client/src/game/android_input.rs`; validate taps, drag, scroll and IME on the actual device.
- Native mods are privileged and always on in the built game. Do not build, trust, install or distribute on the user's instance without explicit approval.

## First assignment
1. Inspect native template/build workflow and exact source contracts before writing implementation.
2. Create a minimal native bundle that opens a mod-owned screen, draws a simple panel and handles one safe tap.
3. Include exact target hook API requirement (111) and correct compatibility pin from the template/schema; do not invent fields.
4. Add a clear README with build/install/trust steps and the risks of native code.
5. Only then implement the glass-style responsive shell and data-driven module registry.
6. Do not claim build or touch success without actual output/device testing.

## Design
Glass-like translucent panel, rounded cards, subtle violet/blue/cyan accents, left categories, searchable module list, selected settings pane, responsive touch-first layout. Categories: Combat, Movement, Player, Render, World, Misc, Client. Planned modules must be labeled planned/unavailable.

## Scope exclusions
No aim assist, auto-clicker, automated attacks, reach modification, trigger bots, packet manipulation, anti-cheat bypasses or other server-authoritative gameplay manipulation.

## Engineering
- Never invent hooks, APIs, helper methods, manifest fields or build commands.
- Prefer documented stable native hook points; if raw injections are necessary, cite exact source lines/contracts.
- Do not patch or redistribute the Horizon APK.
- Check third-party licenses before reusing code/assets.
- Make small reviewable commits with build/test commands and honest results.
- Preserve unrelated files and never overwrite user data.
