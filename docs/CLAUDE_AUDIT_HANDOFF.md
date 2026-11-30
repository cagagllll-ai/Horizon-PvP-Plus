# Horizon PvP+ — full source audit and Claude handoff

## Follow-up implementation after the original audit

The original findings below describe the source as it existed at audited HEAD `575d4fe6b049f2af429680d779319d00a2edf77c`. They are historical and must not be mistaken for current source status.

Current source commit: `4dabc3d28dfce998dfb2b98ed6ffc9cbb1474134`.

Completed in follow-up commits:
- Restored the mod-owned screen renderer after a regression removed its drawing method.
- Added the API 111 global Right Ctrl key-down toggle and a regression test for exact key-name/key-down matching.
- Changed command handling to return `Flow::Continue` if `mod_screen_open` fails, instead of silently consuming the command.
- Added source implementations for optional FPS HUD, keystrokes, mouse pressed indicators and rolling CPS.
- Added a Performance Mode setting that skips this mod's decorative HUD glow/reflection only; it does not optimize the Minecraft renderer or guarantee shader FPS.
- Updated README, project state, module catalog and Claude instructions to distinguish implemented HUD source from inactive placeholders.

Verification:
- Native API check run [46498347830](https://github.com/cagagllll-ai/Horizon-PvP-Plus/actions/runs/46498347830): passed formatting, metadata validation, `cargo check`, and crate tests.
- Source package run [46498347905](https://github.com/cagagllll-ai/Horizon-PvP-Plus/actions/runs/46498347905): passed and uploaded `horizon-pvp-plus-hnmod`.
- These checks do not prove Android launcher compilation, native-build selection, hook dispatch or device behavior. The user's earlier unknown-command report remains unresolved until tested on the correctly selected native build.

Remaining acceptance work is device-side verification and implementing further modules. Do not describe the client as fully feature-complete: most of the 15 catalog entries remain placeholders.

---

Audit date: 2026-12-01  
Repository: `cagagllll-ai/Horizon-PvP-Plus`, branch `main`  
Audited HEAD: `575d4fe6b049f2af429680d779319d00a2edf77c`  
Pinned Horizon source: `GoyDevv/Horizon-Android@f1a105d2745a866fe287a8159738c0a20421f772`  
User-reported launcher: Horizon Android 1.0.1 (previously reported detailed build 1.0.1-dev.119; exact installed revision remains unconfirmed).

## Executive finding

The repository is a native Rust **menu prototype**, not a working PvP client yet. CI success proves source formatting, static metadata checks, Rust compilation/tests and source archive packaging only. It does not prove that the launcher compiled the mod, that the active game instance uses the compiled native build, or that any hook ran on the user's device.

The user supplied an in-game screenshot showing repeated red Minecraft errors:
`Unknown or incomplete command` for `/horizonpvp`.
That is direct evidence that the command did not get claimed by the native mod in that session. It does **not**, by itself, distinguish a missing native build from a runtime hook/registration bug.

## Confirmed findings

### P0 — Runtime installation/build selection is not proven

- The Horizon Installed-mods screenshot shows `horizon_pvp_plus` with an ACTIVE state, but that is not proof the currently launched game is the native-built instance containing the mod.
- Horizon's pinned `docs/horizon-native-mods.md` describes: import `.hnmod` -> Compile -> service returns a SHA-256-verified native library -> library is selected on the next start. It also documents fallback to the APK build if a native build closes twice before its first frame.
- We have no screenshot/log proving Compile succeeded, the correct instance was selected, or the selected version is a native build containing `horizon_pvp_plus`.
- First diagnostic: in Horizon's Installed/Mods page inspect the **Native build of [selected instance]** row and status (Not built / Needs rebuild / Up to date); inspect the compile result and selected instance/version. Do not tell the user ACTIVE alone means loaded.
- If the native build is not Up to date, build it only after the user reviews and explicitly approves the privileged native source/trust warning. Then select/launch that native build. If the native build crashed twice, inspect the launcher reason and use the documented no-native fallback only for diagnosis.

### P1 — Right Ctrl is not implemented in the current source

- The pinned API 111 has a global `Hooks::key(&mut Host, &mut KeyEvent)` callback.
- Its event has `key: &str` and `pressed: bool`; repeated presses are excluded. It receives keyboard keys on any screen. The exact Horizon key name for Right Ctrl is `key.keyboard.right.control`.
- The current `lib.rs` imports no `KeyEvent` and has no `fn key` implementation. Therefore the intended Right Ctrl menu toggle is definitely absent from the current source.
- Implement only on key-down (`pressed == true`). If this mod's screen is already open, call `mod_screen_close(MOD_ID)`; otherwise attempt `mod_screen_open(MOD_ID)`. Check the returned bool. The screen-open API refuses when no active world/window exists or another screen/prompt is open.
- Important: `Hooks::key` is documented as an after-input callback, not cancellable. Check for possible conflict with existing Right Ctrl game mapping (e.g. sprint) and do not claim the key is consumed. Do not move to API 121 just for this; API 111 already has the needed key callback.
- The callback also sees keys on other screens. Avoid stealing input; rely on the open API's documented refusal and only toggle on the exact physical key name.

### P1 — Command handler silently hides screen-open failure

Current code:
```rust
if event.command.trim() == "horizonpvp" {
    let _ = host.mod_screen_open(MOD_ID);
    Flow::Cancel
}
```
- `Host::mod_screen_open` returns bool.
- The current code discards it and returns `Flow::Cancel` even when the screen cannot open. This creates a silent no-op if the hook is reached while an incompatible screen/world state is active.
- Change it to branch on the result. On success consume the command; on failure provide a concise diagnostic using a documented Host feedback/chat method verified in the pinned API, or return `Flow::Continue` so the failure is not silently swallowed.
- Parse the command exactly as Horizon supplies it: without slash. Decide whether arguments should be rejected or ignored; test both exact command and command-with-arguments.
- The screenshot's "Unknown or incomplete command" suggests the command hook was not reached/claimed in that session, so do not present this fix alone as the explanation. First prove the native mod is in the active native build and the hook is dispatched.

### P1 — CI does not test the critical runtime contract

The validator currently checks only string markers:
- `pub fn hooks()`
- `impl Hooks for HorizonPvpPlus`
- `mod_screen_open`
- `screen_render_post`
- `screen_mouse_button_pressed_pre`
- `screen_key_pressed_pre`

It does not require or test:
- `fn key` / Right Ctrl handling
- `fn commands` and `fn command` as a paired command route
- checking the bool returned by `mod_screen_open`
- expected close/toggle state behavior
- actual archive contents and exact paths
- a successful launcher build or device hook dispatch.

Replace fragile source-string-only validation with unit-testable pure functions and tests where possible. Static checks may remain as a small metadata guard, not as proof of runtime correctness.

### P1 — Current command route is not device-verified

Pinned Horizon source confirms:
- `Hooks::commands` appends a client's native command name to the chat command tree.
- `Hooks::command` receives a typed/clicked command without the leading slash and can claim it with `Flow::Cancel`.
- Horizon's chat code dispatches native client commands before sending/executing them as server/vanilla commands.
- `chat_tree_for` asks native mods for their command names when a connection's command tree is built.

The source code currently implements both hooks, and the command name string appears consistent. The user's red unknown-command message proves this path did not successfully claim the command in that game session. Investigate:
1. Was the correct native-built instance launched?
2. Did the native build's `native-mods.json` include this mod ID/version?
3. Did the mod's hook factory load and register?
4. Was `commands` called and did it append the name?
5. Was `command` dispatched on chat submit?
6. Does the user's installed launcher/game source actually match the pinned commit/API?
Add safe, explicit diagnostics (mod initialization/load, command-list callback, command callback, screen-open result) using only the pinned documented logging/feedback API. Do not guess an API.

## UI/layout issues and incomplete behavior

### P2 — UI is incomplete by design
- The 15 module entries are catalog labels, not implementations.
- The details pane always says `PLANNED — NOT ACTIVE`; this is honest and must remain so.
- No functional module switches, search, settings controls, profiles, persistent settings, or module state management.
- No module-list scrolling hook is implemented. Current list has only 2–3 entries per category, but future growth will overflow.
- No settings pane interaction exists.

### P2 — Responsive layout needs robust bounds tests
- Current panel width/height are clamped to at least 1 px, but child navigation/list widths remain fixed at 90/142 and 125/226 px.
- For very narrow or short GUI rectangles, child panes/text can overflow the panel; `body_h = panel_h - 74.0` can become negative.
- Add pure layout computation with explicit minimum supported size, clamp body dimensions to nonnegative, and test narrow portrait, wide landscape, tiny GUI scale and extreme aspect ratios.
- `NativeScreenView.rect` is treated as [x, y, width, height]. Verify this against the pinned implementation and test device coordinate scaling; do not rely on assumptions.
- Drawing and hit-test geometry is duplicated in render and mouse callbacks. Move to one pure layout/hit-test model so visual bounds and clickable bounds cannot drift.

### P2 — Input and navigation edge cases
- Only Escape is handled inside the custom screen; Android system Back is not verified.
- No module-list scroll handling.
- Current mouse callback consumes all non-left mouse buttons while this mod screen is open; verify intentional behavior and document it.
- Current mouse callback consumes all clicks on the mod screen, including outside the panel. This prevents click-through but needs device testing.
- Rapid taps, touch drag, pointer coordinates, IME and screen rotation are untested.
- The close request is deferred through a global atomic flag and processed in `frame`; test close behavior, world changes and repeated open/close. Consider per-instance state if lifecycle proves it necessary.

### P2 — Global mutable state is minimal but not yet lifecycle-tested
- Category and selected-module state use process-wide atomics.
- State is not explicitly reset when opening, closing, changing worlds, or changing instances. Decide whether persistence across reopen/world is desired and test it.
- `SELECTED_MODULE` uses `usize::MAX` as a sentinel. Prefer an explicit safe selection type or prove every category has entries and keep the invariant test.

## Packaging, workflows and repository hygiene

### Verified
- Current `main` HEAD is `575d4fe6b049f2af429680d779319d00a2edf77c`.
- Native API check run `46460456377` succeeded on that HEAD.
- Package workflow run `46460450285` succeeded on `b69583ac2a5ec8b6fbe799ebcbe45001e7c9a613`.
- The package artifact is a source `.hnmod`, not a compiled Android library.
- `horizon-native.json` currently declares `hooks: 111`, matching the screen API requirement.
- Bundle root and `mixins/horizon_pvp_plus/` structure match the pinned native-mod package contract.

### Improvements
- Package workflow path filters do not include `scripts/validate_native_bundle.py`; validator-only edits will not trigger packaging. Add the validator path to its push/PR filters.
- The package script validates ZIP CRC with `testzip`, but does not independently assert all required archive paths, duplicate names, safe path components, and exact manifest consistency after writing. Add post-package assertions/tests.
- The validator's required hook marker list must include the command hooks and global key hook, but prefer AST-aware or test-based validation instead of fragile substring matching.
- Keep CI least-privilege permissions and never add native trust or deployment secrets.
- Do not claim a GitHub Actions package job equals a successful Android compile.

## Exact Claude implementation order

### Phase A — Stop the false-positive release loop
1. Read this audit and all existing project docs before editing.
2. Inspect pinned source at the exact commit, not latest main or unrelated Horizon forks.
3. Confirm the actual Android native build state from the user's next screenshot/report; do not assume ACTIVE means loaded.
4. Add diagnostic hooks/logs with APIs verified in the pinned source.
5. Add tests/validator coverage for command and key callbacks.

### Phase B — Repair menu access
1. Implement global Right Ctrl toggle using API 111 `Hooks::key` and exact key string `key.keyboard.right.control`.
2. Check key-down only; do not toggle on release.
3. Check whether the mod screen is already open; close it if so.
4. Otherwise call `mod_screen_open`, inspect bool result and report failure safely.
5. Repair command failure handling and instrument command registration/dispatch.
6. Test command with and without slash at the actual callback boundary; confirm chat command tree lists it.
7. Preserve Escape and header-X close paths.
8. Do not require API 121 unless a documented requirement is found.

### Phase C — Strengthen UI shell
1. Centralize layout and hit testing into pure helpers.
2. Add unit tests for dimensions and click targets.
3. Clamp panel/body dimensions and make portrait/landscape layouts fit.
4. Implement module-list scrolling and proper touch/back behavior.
5. Add search and settings controls only after shell input is stable.
6. Keep planned modules visibly inactive.

### Phase D — Implement actual modules one by one
For each module:
1. Find the exact supported API/hook in the pinned Horizon source.
2. Document data source, thread/context, client-only/server-only constraints, and performance cost.
3. Implement the smallest read-only feature.
4. Add unit tests for pure logic and guard against unavailable data.
5. Build/test on CI.
6. Device-test on the user's exact Horizon build.
7. Only then mark the module implemented/verified.

Start with low-risk diagnostics such as FPS and coordinates, then local input features such as keystrokes/CPS if supported. Armor/potion/entity data and world rendering require separate API feasibility checks. Do not promise Sodium-level renderer optimizations through ordinary mod hooks.

## Required acceptance criteria before another user test build

- [ ] Exact installed Horizon build/source revision recorded.
- [ ] Native build row says Up to date for the selected instance.
- [ ] Native build's mod inventory includes `horizon_pvp_plus` and expected version.
- [ ] Mod load diagnostic observed.
- [ ] Command registration diagnostic observed.
- [ ] `/horizonpvp` opens the screen in a world.
- [ ] Failed screen-open attempt is not silently swallowed.
- [ ] Right Ctrl opens and closes the menu on key-down only.
- [ ] Escape and header close work.
- [ ] No menu opens over title screen, chat, inventory, dialogs or other screens.
- [ ] UI layout and touch targets pass portrait/landscape tests.
- [ ] CI validates required callbacks and archive contract.
- [ ] Release notes clearly state which features are real and which remain planned.

## Safety and scope
Native code is privileged and runs with the game's rights. Never ask the user to trust/build/install a new bundle without explaining that risk and obtaining their explicit approval. Never patch the APK. Keep the fair-play exclusions in `CLIENT_DESIGN.md`: no aim assist, automated attacks/clicking, reach changes, trigger bots, packet manipulation or anti-cheat bypasses.
