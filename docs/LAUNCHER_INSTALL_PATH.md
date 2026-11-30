# Horizon PvP+ Android installation path

## Verified from the user's launcher

The user's Horizon Android 1.0.1 Mods page screenshot shows:
- Import file
- Open folder
- Search field text: "Search mods or paste .hmod HTTPS link..."

The .hmod URL field is not the native-mod installation control. Use Import file for the native .hnmod source bundle.

## Official Android native-mod workflow (pinned Horizon source)

The pinned source's docs/horizon-native-mods.md describes this Android flow:

1. Import/open an .hnmod in Horizon. It is stored in horizon-native-mods/.
2. The mod appears on the Mods page with a Compile button.
3. After the player reviews and accepts the native-code warning, Horizon sends the bundle to its HTTPS build service.
4. The service compiles the Android game library, returns it with a SHA-256 digest, and Horizon verifies it.
5. The selected library is used on the next start. The original APK is not replaced.

The build service performs the Rust/NDK build; the phone does not compile the game locally. This flow is documented in docs/horizon-native-mods.md at the pinned Horizon revision.

## Native trust

Native mods run with the game's privileges. Only the user can approve the native-code trust warning. Never automate or imply approval.

## Project package contract

- Package type: .hnmod (native source bundle).
- Root manifest: horizon-native.json.
- Native source path: mixins/horizon_pvp_plus/.
- The source folder contains horizon-mixin.toml and the Rust API crate.
- Android compilation is performed by Horizon's build service, not by this GitHub package workflow.

## Compatibility pins

- Horizon: f1a105d2745a866fe287a8159738c0a20421f772.
- Minecraft: 26.3.
- horizon-mixins: 1e758beab4f00b7ab82183f5b4a7ec4f42599a98 (from the pinned Android native build script).

## Current status

The repository can produce a source .hnmod archive. That archive is not yet a successful Android game build. Import it only after the package workflow passes and the user has reviewed the source. After import, the user must personally decide whether to trust and compile it.
