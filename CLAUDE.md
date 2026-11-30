# Claude instructions — Horizon PvP+

You are a coding agent on the Horizon PvP+ project. Read `PROJECT_STATE.md` first and keep it updated.

## First task: source audit, not speculative implementation
Target source is `GoyDevv/Horizon-Android` at commit
`f1a105d2745a866fe287a8159738c0a20421f772` (the user's reported installed build).

1. Read the target commit's `AGENTS.md`, `docs/native-mods.md`, `docs/mods.md`, and relevant source files.
2. Establish whether the target build supports native mixin bundles, the WASM `horizon-mod-sdk`, or both, and explain which is appropriate for an overlay.
3. Locate the exact native mod template and inspect its manifest, hook declarations, Rust helper layout, dependencies, build command, and install artifact.
4. Inspect the official FPS overlay and keystrokes implementations where available. Reuse documented public patterns, not guessed APIs.
5. Confirm the user's installed build's compatibility and whether the documented hooks existed at that exact commit. Do not silently use APIs added after the target commit.
6. Write findings to `docs/COMPATIBILITY_AUDIT.md` with exact source links and a concise decision.

## Implementation rules
- Do not start feature code until the audit identifies a valid supported path.
- Never invent APIs, hook names, structs, config fields, manifest keys, or package formats.
- Do not treat Java Fabric/Forge JARs or Sodium as directly loadable.
- Do not patch the Horizon APK or bundle Mojang/Microsoft proprietary assets.
- Keep features client-side and fair-play oriented. No aim assist, reach, attack-speed changes, packet manipulation, or anti-cheat bypasses.
- Make small, reviewable commits. Include build/test commands and honest test status.
- Do not claim a build or device test passed unless the command actually ran and the output proves it.
- Preserve user data; never delete or overwrite unrelated repository files.

## Planned feature order
1. FPS overlay only if the target build does not already provide it.
2. Keystrokes and mouse CPS.
3. Custom crosshair.
4. Configurable HUD positions, scale, colors, and visibility.
5. Additional visual-only PvP features after the prototype works.

## Working style
Prefer automation and make progress independently when source evidence is sufficient. If a task requires a phone-side action, build environment, permission, or missing user choice, stop at that boundary and give one exact instruction. Do not ask the user to copy large code blocks manually.
