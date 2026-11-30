# Claude instructions — Horizon PvP+

Read `PROJECT_STATE.md`, `CLIENT_DESIGN.md`, `docs/COMPATIBILITY_AUDIT.md`, and `docs/GUI_FEASIBILITY.md` first.

## Product
Build Horizon PvP+ as one unified, modular client-side enhancement suite for Horizon Android. The Glasswurst screenshot is a design reference only. Use original branding and assets; do not copy its name/logo or cheat functionality.

## Critical technical correction
Target commit: `GoyDevv/Horizon-Android` at `f1a105d2745a866fe287a8159738c0a20421f772`.

Do NOT use the old `horizon-mod-sdk` WASM examples as the production path. The target commit's `docs/api/mod-files.md` calls `mod.wasm` legacy and says it no longer runs. Current code mods are native mixin bundles built into the game by Horizon's launcher. Native code requires explicit user trust and is always on in the resulting game.

## First assignment
1. Inspect native template, `native-hooks.json`, native `Hooks` contracts, launcher native-build flow and exact target commit.
2. Prove a minimal native bundle can be built for the target commit. Do not create or trust/install it on the user's instance without explicit user confirmation.
3. Prove how a standalone client settings screen can be opened, rendered, clicked/touched, scrolled, text-edited, closed and return focus to gameplay.
4. Do not confuse the `screen` hooks for mod block-container screens with a general client settings screen.
5. Write exact evidence and constraints to `docs/GUI_FEASIBILITY.md` and update project state.
6. Only after these proofs, implement the unified shell.

## Design
Glass-like translucent panel, rounded cards, subtle violet/blue/cyan accents, left categories, searchable module list, selected settings pane, responsive touch-first layout. Categories: Combat, Movement, Player, Render, World, Misc, Client. Placeholder modules must be visibly marked planned.

## Scope exclusions
No aim assist, auto-clicker, automated attacks, reach modification, trigger bots, packet manipulation, anti-cheat bypasses or other server-authoritative gameplay manipulation.

## Engineering
- Never invent hooks, APIs, helper methods, manifest fields or build commands.
- Prefer documented stable native hook points where sufficient; otherwise show source evidence for any raw hook.
- Do not patch or redistribute the Horizon APK.
- Check third-party licenses before reusing code/assets.
- Make small reviewable commits with build/test commands and honest results.
- Do not claim success without actual command output/device validation.
- Preserve unrelated files and never overwrite user data.
