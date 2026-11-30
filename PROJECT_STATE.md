# Horizon PvP+ — Project State

## Product direction
Horizon PvP+ is a unified, modular client-side enhancement suite for Horizon Android, combining compatible visual and quality-of-life modules under one original interface. The uploaded Glasswurst image is a visual design reference only; do not copy its name, logo, branding, assets or cheat functionality.

See `CLIENT_DESIGN.md` for the design system, categories, scope exclusions and delivery phases.

## Verified target
- User-reported Horizon Android version: `1.0.1-dev.119`.
- Reported build ID / source commit: `f1a105d2745a866fe287a8159738c0a20421f772`.
- Upstream: `GoyDevv/Horizon-Android`.
- Project repository: `cagagllll-ai/Horizon-PvP-Plus`, branch `main`.

## Architecture findings
- Horizon has distinct content-mod, Rust/WebAssembly SDK mod, and native mixin systems. They are not interchangeable.
- The SDK crate documents Rust `cdylib` mods compiled to `wasm32-unknown-unknown` and packaged with `cargo horizon-mod build`.
- Official FPS overlay and Keystrokes examples exist in the target source and are useful references.
- A unified client shell should use the supported SDK where possible. Native mixins require specific source evidence and should not be the default.
- See `docs/COMPATIBILITY_AUDIT.md`.

## Fair-play scope
Visual, HUD, accessibility, performance diagnostics and legitimate quality-of-life features only. No aim assist, automated attacks/clicking, reach modification, trigger bots, packet manipulation or anti-cheat bypasses.

## Development rules
1. Pin API research to the target commit until compatibility is rechecked.
2. Never invent hooks, manifest fields, APIs or build commands.
3. Do not copy Java Fabric/Forge JARs or assume Sodium can be loaded.
4. Do not copy third-party client branding/assets; check licenses before reusing code/assets.
5. Mark unsupported or unimplemented modules as planned rather than functional.
6. No feature is complete until it compiles and is tested on the user's actual Horizon build.
7. Preserve existing user data and unrelated repository content.

## Current milestones
- [x] Repository write access verified.
- [x] Target Horizon source commit identified.
- [x] Mod-system compatibility audit written.
- [x] Unified-client product/design direction documented.
- [ ] Inspect target SDK UI/render/input capabilities and official module examples in detail.
- [ ] Implement a responsive client-shell prototype.
- [ ] Implement first supported functional HUD modules.
- [ ] Build and test on device.
