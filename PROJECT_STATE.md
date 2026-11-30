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
- **Use native mods**: current code mods are native mixin bundles (`.hnmod`, or combined native/content `.hmod` on supported launchers), built into the game by Horizon's launcher.
- The old Rust/WebAssembly `horizon-mod-sdk` and official FPS/Keystrokes examples remain in the source tree, but `docs/api/mod-files.md` labels `mod.wasm` legacy and says it no longer runs. Do not base a new client on it.
- Native mod bundles require explicit trust and are always on in the built game.
- See `docs/COMPATIBILITY_AUDIT.md` for source evidence and `docs/GUI_FEASIBILITY.md` for the menu proof required.

## Product scope
Visual/HUD, accessibility, performance diagnostics and legitimate QoL. No aim assist, automated attacks/clicking, reach modification, trigger bots, packet manipulation or anti-cheat bypasses.

## Engineering rules
1. Pin all work to the target commit until compatibility is rechecked.
2. Never invent hook contracts, helpers, manifest fields or build commands.
3. Never assume a block-container screen hook is a standalone client menu.
4. Do not use the legacy WASM API as a production path.
5. Do not patch or redistribute the Horizon APK.
6. Native code requires explicit user trust; do not imply consent.
7. Mark unimplemented features as planned; no feature is done before build and device testing.
8. Preserve unrelated repository files.

## Milestones
- [x] Repository write access verified.
- [x] Target source commit identified.
- [x] Unified-client design documented.
- [x] Corrected mod-system audit.
- [ ] Prove native build/install workflow on the target launcher.
- [ ] Prove standalone settings screen lifecycle and touch/input routing.
- [ ] Implement client shell and module registry.
- [ ] Add functional HUD modules.
- [ ] Build and test on device.
