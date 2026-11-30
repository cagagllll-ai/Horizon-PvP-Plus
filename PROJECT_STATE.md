# Horizon PvP+ — Project State

## Goal
Build Horizon PvP+, a mobile-first PvP enhancement project for the user's Horizon Android installation. Priorities: low overhead, configurable HUD, readable visuals, and no gameplay advantage that changes server-authoritative combat.

## Verified environment
- Target application: Horizon Android.
- User-reported installed build: 1.0.1-dev.119, build ID `f1a105d2745a866fe287a8159738c0a20421f772`.
- The build ID resolves to a commit in `GoyDevv/Horizon-Android`, branch `android`.
- That upstream repository is a Rust workspace and documents native mods as mixin bundles built with `horizon-mixins`.
- The upstream documentation distinguishes sandboxed content mods from native code mods. A content package is not interchangeable with a native code mod.
- The upstream tree contains a Rust `horizon-mod-sdk` and official examples including FPS overlay and keystrokes. The SDK package describes WebAssembly components; do not assume it is the native-mod API.
- Repository access for this project: `cagagllll-ai/Horizon-PvP-Plus`, default branch `main`. GitHub currently reports push permission for the connected account.

## Critical engineering rules
1. Treat the exact installed commit above as the initial compatibility target. Re-check it before choosing APIs.
2. Do not copy Java Fabric/Forge mods or assume Sodium can be loaded. Reimplement features using Horizon-supported interfaces.
3. Do not confuse `.hmod` content packages, WASM mods, and native mixin bundles. Identify the correct package format and launcher install flow from source docs before implementation.
4. Never invent Rust structs, hooks, callbacks, manifest fields, or build commands. Cite exact upstream source paths and line ranges/sections in development notes.
5. Keep the first prototype small and reversible. Do not patch or redistribute the Horizon APK.
6. Do not claim a feature works until it compiles and is tested in the user's actual Horizon build.
7. No network cheats, reach changes, attack-speed changes, aim assistance, packet manipulation, or bypasses. Keep the project client-side and fair-play oriented.

## Initial milestone
Audit the exact target commit and supported native-mod template/API. Then produce a minimal proof of concept for one low-risk overlay feature. Candidate order:
1. FPS display (if not already available in the installed build)
2. Keystrokes / mouse CPS
3. Custom crosshair
4. Configurable HUD layout and visibility toggles

Only after the first build is validated should we add hitboxes, target information, damage indicators, particles, or rendering changes.

## Current status
- [x] Repository write permission verified by GitHub repository metadata.
- [x] Target Horizon commit identified.
- [x] Upstream architecture and mod-type distinction inspected.
- [ ] Confirm the exact native mod template and build/install workflow for the target commit.
- [ ] Create a minimal prototype.
- [ ] Compile and test on the target Android installation.

## Links
- Project repository: https://github.com/cagagllll-ai/Horizon-PvP-Plus
- Target Horizon source: https://github.com/GoyDevv/Horizon-Android
- Target commit: https://github.com/GoyDevv/Horizon-Android/commit/f1a105d2745a866fe287a8159738c0a20421f772
- Native-mod documentation: https://github.com/GoyDevv/Horizon-Android/blob/android/docs/native-mods.md
- Mod documentation: https://github.com/GoyDevv/Horizon-Android/blob/android/docs/mods.md
