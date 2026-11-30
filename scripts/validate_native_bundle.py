#!/usr/bin/env python3
"""Static checks for the Horizon PvP+ native source bundle.

This does not build the game or create an .hnmod. The launcher remains the
authority for native compilation, trust and installation.
"""
from __future__ import annotations

import json
import pathlib
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parents[1]
BUNDLE = ROOT / "native" / "horizon_pvp_plus"
EXPECTED_ID = "horizon_pvp_plus"
EXPECTED_HORIZON = "f1a105d2745a866fe287a8159738c0a20421f772"
EXPECTED_API_PATH = "api"
EXPECTED_MIXINS = "1e758beab4f00b7ab82183f5b4a7ec4f42599a98"
EXPECTED_GAME = "26.3"
EXPECTED_HOOKS_API = 111


def fail(message: str) -> None:
    print(f"ERROR: {message}", file=sys.stderr)
    raise SystemExit(1)


def read_toml(path: pathlib.Path) -> dict:
    if not path.is_file():
        fail(f"missing required file: {path.relative_to(ROOT)}")
    try:
        return tomllib.loads(path.read_text(encoding="utf-8"))
    except (tomllib.TOMLDecodeError, OSError) as exc:
        fail(f"invalid TOML in {path.relative_to(ROOT)}: {exc}")


def main() -> None:
    native_manifest_path = BUNDLE / "horizon-native.json"
    if not native_manifest_path.is_file():
        fail("missing required file: native/horizon_pvp_plus/horizon-native.json")
    try:
        native_manifest = json.loads(native_manifest_path.read_text(encoding="utf-8"))
    except (json.JSONDecodeError, OSError) as exc:
        fail(f"invalid horizon-native.json: {exc}")
    if native_manifest.get("schema") != 1 or native_manifest.get("id") != EXPECTED_ID:
        fail("horizon-native.json has an invalid schema or id")
    native_version = native_manifest.get("version")
    if not isinstance(native_version, str) or not native_version:
        fail("horizon-native.json version must be a non-empty string")
    if native_manifest.get("game") != EXPECTED_GAME:
        fail("horizon-native.json game does not match the target Minecraft version")
    if native_manifest.get("horizon") != EXPECTED_HORIZON:
        fail("horizon-native.json horizon pin does not match the project target")
    if native_manifest.get("mixins") != EXPECTED_MIXINS:
        fail("horizon-native.json mixins pin does not match the Android build script")
    if native_manifest.get("hooks") != EXPECTED_HOOKS_API:
        fail(f"horizon-native.json must declare hooks API {EXPECTED_HOOKS_API}")

    mixin_path = BUNDLE / "horizon-mixin.toml"
    api_manifest_path = BUNDLE / EXPECTED_API_PATH / "Cargo.toml"
    source_path = BUNDLE / EXPECTED_API_PATH / "src" / "lib.rs"

    mixin = read_toml(mixin_path)
    api_manifest = read_toml(api_manifest_path)

    mod = mixin.get("mod", {})
    compatibility = mixin.get("compatibility", {})
    api = mixin.get("api", {})

    if mod.get("id") != EXPECTED_ID:
        fail(f"mod.id must be {EXPECTED_ID!r}")
    if mod.get("version") != native_version:
        fail("horizon-native.json version does not match the mixin manifest")
    if package_version := api_manifest.get("package", {}).get("version"):
        if package_version != native_version:
            fail("Cargo crate version does not match the native bundle version")
    if not mod.get("version"):
        fail("mod.version must be non-empty")
    if compatibility.get("horizon_revision") != EXPECTED_HORIZON:
        fail("horizon_revision does not match the pinned project target")
    if api.get("path") != EXPECTED_API_PATH:
        fail(f"api.path must be {EXPECTED_API_PATH!r}")

    package = api_manifest.get("package", {})
    if package.get("name") != f"mod-{EXPECTED_ID}":
        fail(f"API crate package.name must be 'mod-{EXPECTED_ID}'")
    if package.get("edition") != "2024":
        fail("API crate must use Rust edition 2024")

    dependency = api_manifest.get("dependencies", {}).get("horizon-client")
    if not isinstance(dependency, dict):
        fail("horizon-client must be a git dependency table")
    if dependency.get("git") != "https://github.com/GoyDevv/Horizon-Android":
        fail("horizon-client git URL does not match the pinned fork")
    if dependency.get("rev") != EXPECTED_HORIZON:
        fail("horizon-client rev does not match horizon_revision")

    if not source_path.is_file():
        fail("missing native API source: api/src/lib.rs")
    source = source_path.read_text(encoding="utf-8")
    required = (
        "pub fn hooks()",
        "impl Hooks for HorizonPvpPlus",
        "mod_screen_open",
        "screen_render_post",
        "screen_mouse_button_pressed_pre",
        "screen_key_pressed_pre",
    )
    for marker in required:
        if marker not in source:
            fail(f"native API source is missing required implementation marker: {marker}")

    print("Native bundle source validation passed.")
    print("Pinned Horizon revision:", EXPECTED_HORIZON)
    print("Mod ID:", EXPECTED_ID)
    print("Minecraft:", EXPECTED_GAME)
    print("horizon-mixins:", EXPECTED_MIXINS)
    print("NOTE: this is static validation, not an .hnmod build or Android test.")


if __name__ == "__main__":
    main()
