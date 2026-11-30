# Horizon PvP+ — launcher installation path

**Evidence source:** the user's Horizon Android Mods-page screenshot and the pinned Horizon source documentation at `GoyDevv/Horizon-Android` commit `f1a105d2745a866fe287a8159738c0a20421f772`.

## What the user's launcher visibly supports

The Mods page shows:
- Search field with the prompt "Search mods or paste .hmod HTTPS link..."
- An **Open folder** action
- An **Import file** action
- Browseable Horizon built-in mods

This confirms a content-mod browsing/import workflow. It does not, by itself, prove that the same HTTPS field accepts native `.hnmod` packages.

## Native mods are a different package type

The pinned Horizon docs distinguish:
- `.hmod`: content package (data/assets; no native code by itself)
- `.hnmod`: native Rust/horizon-mixins bundle

The pinned docs also describe installing a native mod from a GitHub repository/release through the launcher's **Add from GitHub** flow. A GitHub release asset for a native mod is `.hnmod`; a release containing only a content `.hmod` is not the native code install path.

A native source folder can also be installed/built through the launcher's native-build workflow. The documented CLI includes:
```sh
horizon-launcher native-build [FOLDER] --instance NAME --trust-native-code
```
The exact launcher UI/CLI exposed by the user's installed Android build must be verified before giving step-by-step install instructions.

## Safety and version checks

Native mods execute with the game's privileges. The launcher presents a trust notice and requires the player to explicitly approve the native build. An assistant must never supply or imply that approval.

Before any installation:
1. Confirm the installed Horizon build ID/source revision, not just the short version label.
2. Review the complete native source and its dependencies.
3. Build against the exact compatible Horizon revision.
4. Verify the output package type and checksum.
5. Have the user explicitly approve the launcher's native-code trust warning.

## Current project status

Horizon PvP+ is still source code. No verified `.hnmod` release asset or Android-installable package has been produced. Do not ask the user to paste a guessed URL or import a source folder as if it were a finished package.

## Next engineering steps

1. Verify the current native bundle template and package contract at the pinned source.
2. Make CI build the actual `.hnmod` bundle using the same native bundle rules as Horizon.
3. Inspect the generated archive structure and run the equivalent package validation.
4. Publish a versioned GitHub Release only after successful build and source review.
5. Guide the user to the launcher's native-mod/GitHub install flow after confirming it exists in their installed build.
