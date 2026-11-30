# Horizon PvP+ — Project State

## Product
A unified, modular client-side enhancement suite for Horizon Android. The uploaded Glasswurst screenshot is a visual reference only; use original Horizon PvP+ branding and do not copy its assets or cheat functionality.

Design: `CLIENT_DESIGN.md`. GUI feasibility: `docs/GUI_FEASIBILITY.md`.

## Target
- User-reported app: Horizon Android `1.0.1-dev.119`.
- Reported source commit: `f1a105d2745a866fe287a8159738c0a20421f772`.
- Upstream: `GoyDevv/Horizon-Android`.
- Project repo: `cagagllll-ai/Horizon-PvP-Plus`, branch `main`.

## Corrected architecture
- Current code mods are native mixin bundles built into the game by Horizon's launcher. Do not use the old `horizon-mod-sdk` WASM route; the target docs call `mod.wasm` legacy and no longer runnable.
- The target native API 111 exposes a mod-owned standalone screen, GUI batch drawing, mouse/touch-routed input, scroll, keys and text input. See `docs/GUI_FEASIBILITY.md`.
- Native mods are privileged code with the player's rights and always on in the built game. Explicit user trust is required.
- The standalone screen is supported by source contracts, but no Horizon PvP+ native bundle has yet been built or tested on-device.

## Product scope
Visual/HUD, accessibility, performance diagnostics and legitimate QoL. No aim assist, automated attacks/clicking, reach modification, trigger bots, packet manipulation or anti-cheat bypasses.

## Engineering rules
1. Pin all work to the target commit until compatibility is rechecked.
2. Never invent hook contracts, helpers, manifest fields or build commands.
3. Never confuse mod block-container screen hooks with the API 111 standalone mod screen.
4. Do not use the legacy WASM API as a production path.
5. Do not patch or redistribute the Horizon APK.
6. Native code requires explicit user trust; do not imply consent or install without approval.
7. Mark unimplemented features as planned; no feature is done before build and device testing.
8. Preserve unrelated repository files.

## Milestones
- [x] Repository write access verified.
- [x] Target source commit identified.
- [x] Unified-client design documented.
- [x] Corrected mod-system audit.
- [x] Source evidence found for standalone screen, GUI drawing, and Android tap routing.
- [ ] Verify native bundle build/install workflow against the installed launcher.
- [ ] Implement native client shell and module registry.
- [ ] Add functional HUD modules.
- [ ] Build and test on device, including touch, scroll, keyboard and Escape.
