# Claude task: finish the Horizon PvP+ visual design

**Priority:** High  
**Target:** Horizon PvP+ v0.1.4, next revision after rev7  
**Repository:** https://github.com/cagagllll-ai/Horizon-PvP-Plus

## Assignment

Act as the UI/UX designer and Rust implementation owner for the Minecraft Bedrock Android native mod menu. The current menu has repeatedly failed to look visibly different to the user. Do not merely describe a design or produce a detached concept: inspect the current source, create a concrete visual design, implement it in the actual native menu, and provide evidence of what changed.

## First deliverable: visual design before code

Create a high-fidelity mockup image (PNG) of the actual in-game menu at a phone-sized landscape resolution, plus a HUD mockup showing the keyboard and mouse indicators. Commit both under `docs/design/`. Do not use a generic desktop gaming dashboard. The mockup must be legible at mobile scale and must match the components that can actually be drawn through the pinned Horizon API.

Visual direction:
- Premium translucent glass / frosted-glass panel, dark navy-indigo tinted glass.
- Subtle cyan/blue-violet edge glow; slow, restrained glow impression, no excessive neon.
- Clear hierarchy, generous spacing, rounded corners, restrained shadows.
- Pressed controls visibly brighten/ compress; enabled controls have a clear state.
- Text and controls must remain readable over Minecraft gameplay.
- Make it feel like a polished PvP utility client, not a web admin panel.

## Menu layout

Design and implement:
1. Compact left navigation rail: HUD, Combat, Visuals, Performance, Profiles, Settings.
2. Searchable module list with visible selection state.
3. Detail panel with a real enable/disable switch and module-specific controls where supported.
4. Header with Horizon PvP+ branding, visible semantic version and revision, close/minimize affordance only if the API supports it.
5. Mobile-friendly layout that scales to small landscape screens without clipped labels or unreachable controls.
6. Draggable menu only if pointer handling supports it reliably; constrain it to screen bounds.
7. Search must work with both physical keyboard and touch keyboard. Touch keyboard should not obscure the search field or essential controls.

## HUD design requirements

The HUD must be a separate, clean composition:
- Keystrokes: distinct W above A/S/D, plus SPACE, SHIFT and CTRL where available. Correct labels, key-down visual state, and compact spacing.
- Mouse: LMB and RMB shown as separate buttons, with both able to appear pressed simultaneously. Do not model them as mutually exclusive.
- CPS: independent left/right counters.
- Optional FPS, coordinates and compass modules only where real data is available.
- HUD placement options exactly: Top Center, Top Left, Top Right. Do not offer unsupported positions.
- Placement selector must visibly show the selected anchor and the actual HUD preview should update accordingly.

## Keybind

- Right Ctrl toggles the menu.
- Verify the exact key identifier and callback behavior against the pinned Horizon API revision in this repository.
- Show the binding in Settings. Do not claim it works unless source/API contract supports it.
- Avoid conflicting with text entry: while search is focused, do not toggle the menu on Right Ctrl if the API can distinguish that state.

## Implementation constraints

- Read `CLAUDE.md`, `PROJECT_STATE.md`, `docs/native-mods.md`, `docs/MODULE_CATALOG.md`, and the current native source before changing anything.
- Preserve the pinned Horizon Android commit and pinned hooks API unless you document and justify a required compatibility change.
- Use only APIs present in the pinned source. Do not invent host methods or renderer capabilities.
- Do not claim global FPS boosts or shader optimization if the API cannot control Minecraft's renderer.
- Keep modules marked as planned/inactive unless their behavior is implemented and testable.
- Add or update tests for layout bounds, keybind matching, module selection, independent simultaneous mouse buttons, and HUD anchor selection wherever practical.
- Run formatter, metadata validation, cargo check, crate tests, and package workflow. Fix all failures before declaring done.
- Increment the build revision in the artifact filename and visible title. Do not overwrite a prior revision's artifact.
- Update README, PROJECT_STATE, MODULE_CATALOG and this task with exact changes and limitations.

## Required completion evidence

Do not close this task with prose alone. Commit:
1. `docs/design/menu-landscape.png` — full menu mockup.
2. `docs/design/hud-overlay.png` — HUD mockup.
3. Actual native source implementation matching the mockups.
4. A concise change log with file paths and revision name.
5. Passing CI links and package artifact link.
6. A list of any features that remain unavailable due to pinned API limitations.

The mockups must correspond to the implemented UI. If a visual element cannot be implemented with the pinned API, remove it from the mockup or explain the limitation; do not present a fake feature as delivered.

## Acceptance criteria

- The new revision has an unmistakably different, polished visual design from the old menu.
- The committed screenshots show the exact implemented layout, not an aspirational concept.
- Right Ctrl, module toggles, search, HUD anchors and simultaneous LMB+RMB behavior have code-level verification.
- CI passes and package is produced.
- No false claims of device verification. Device testing remains a separate acceptance stage.

## Status (2026-12-01)

- Delivered: mockups, renderer, and the limitations report in [design/README.md](design/README.md).
- Not delivered: native implementation, new tests, revision 8, CI run and artifact. No device testing.
- Blocked on the owner's choice of delivery route, for the reasons in the report.
