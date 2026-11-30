# Android device acceptance test

**Target app reported by user:** Horizon Android 1.0.1-dev.119  
**Target source commit:** `f1a105d2745a866fe287a8159738c0a20421f772`

Do not perform the native trust/build/install step until the user has reviewed the source and explicitly approved it. Native mods run with the game's privileges.

## Before testing

- Confirm the installed Horizon app and launcher still match the target build/commit.
- Build through the installed launcher's own documented native-mod workflow.
- Keep a backup of the current instance/worlds.
- Do not overwrite or patch the original APK.
- Install only the reviewed Horizon PvP+ bundle.

## Shell checks

1. Launch Horizon and enter a local test world.
2. Open chat and enter `/horizonpvp`.
3. Confirm the overlay appears above the world without freezing or closing the world.
4. Confirm the original Horizon PvP+ title, category rail, module list and settings pane are visible.
5. Tap each category and confirm the selected category changes.
6. Tap module rows and confirm the selected module details update.
7. Confirm every module says planned/inactive; no fake toggles should imply an unfinished feature works.
8. Tap the header close control and confirm the menu closes.
9. Reopen it and press Escape / Android back; confirm it closes cleanly.
10. Confirm normal gameplay input resumes after closing.

## Android touch and layout checks

- Test portrait and landscape if the app supports both.
- Test smallest UI scale and default UI scale.
- Confirm all controls remain within the screen and are large enough to tap.
- Test taps near panel edges and ensure the game does not receive clicks underneath the menu.
- Test rapid taps, held touch, drag and scroll; record any event that leaks through or gets stuck.
- Test opening the keyboard if/when search is implemented; verify IME text entry and back dismissal.
- Confirm the menu does not cover or break the game's pause, inventory or system dialogs.

## Stability checks

- Open and close the menu 10 times.
- Change categories/modules repeatedly.
- Leave the menu open for 2 minutes.
- Exit and re-enter the world.
- Check crash logs if the game closes or hangs.

## Report template

Record:
- Horizon version/build ID and source commit
- Android version and device
- Screen orientation and UI scale
- Pass/fail for open, draw, category tap, module tap, close button, Escape/back
- Pass/fail for touch, drag, scroll and keyboard
- Any crash log or screenshot

A successful Linux `cargo check` is not a substitute for this device test.
