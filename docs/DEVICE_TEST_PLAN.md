# Android device acceptance test

**User-reported launcher:** Horizon Android 1.0.1 (home screen short label)  
**Earlier reported detailed build:** 1.0.1-dev.119  
**Target source commit currently pinned in project:** f1a105d2745a866fe287a8159738c0a20421f772

Do not perform the native trust/build/install step until the user has reviewed the complete source and explicitly approved it. Native mods run with the game's privileges.

## Before testing

- Confirm the installed Horizon app's exact build ID/source revision in Settings/About. The home screen's short "1.0.1" label is not enough.
- Confirm the installed Minecraft version and selected instance/profile.
- Back up the current instance/worlds.
- Do not overwrite or patch the original APK.
- Verify the native bundle is built for the exact compatible Horizon revision.

## Installation route

The user's Mods page visibly exposes **Open folder**, **Import file**, and a search field whose placeholder specifically says `.hmod HTTPS link`. Do not assume this URL field installs native `.hnmod` bundles.

The pinned Horizon source distinguishes content `.hmod` packages from native `.hnmod` bundles and documents a separate native mod installation/build path, including Add from GitHub and the explicit native-code trust warning. Confirm the actual installed Android launcher exposes that route before asking the user to install anything. See `docs/LAUNCHER_INSTALL_PATH.md`.

## Shell checks

1. Launch Horizon and enter a local test world.
2. Open chat and enter `/horizonpvp`.
3. Confirm the overlay appears above the world without freezing or closing the world.
4. Confirm the original Horizon PvP+ title, category rail, module list and settings pane are visible.
5. Tap each category and confirm the selected category changes.
6. Tap module rows and confirm the selected module details update.
7. Confirm every module says planned/inactive; no fake toggles should imply an unfinished feature works.
8. Tap the header close control and confirm the menu closes.
9. Reopen it and press Escape; confirm the native key hook closes it cleanly. Test Android system back separately because its routing may differ.
10. Confirm normal gameplay input resumes after closing.

## Android touch and layout checks

- Test portrait and landscape if the app supports both.
- Test smallest UI scale and default UI scale.
- Confirm all controls remain within the screen and are large enough to tap.
- Test taps near panel edges and ensure the game does not receive clicks underneath the menu.
- Test rapid taps, held touch, drag and scroll; record any event that leaks through or gets stuck.
- Test keyboard/IME only after search is implemented.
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
- Minecraft version and instance/profile
- Screen orientation and UI scale
- Pass/fail for open, draw, category tap, module tap, close button, Escape/back
- Pass/fail for touch, drag, scroll and keyboard
- Any crash log or screenshot

A successful Linux `cargo check` is not a substitute for this device test.
