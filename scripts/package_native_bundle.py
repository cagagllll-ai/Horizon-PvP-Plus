#!/usr/bin/env python3
"""Package Horizon PvP+ source as a native .hnmod archive."""
from __future__ import annotations
import json
import pathlib
import zipfile

ROOT = pathlib.Path(__file__).resolve().parents[1]
SOURCE = ROOT / "native" / "horizon_pvp_plus"
OUTPUT = ROOT / "dist" / "Horizon-PvP-Plus_v0.1.3_rev1.hnmod"
BUNDLE_ID = "horizon_pvp_plus"
ALLOWED_SUFFIXES = {".rs", ".toml"}
ALLOWED_NAMES = {"README", "README.md", "LICENSE", "LICENSE.md", "NOTICE", "NOTICE.md", ".gitignore"}

def main() -> None:
    manifest_path = SOURCE / "horizon-native.json"
    if not manifest_path.is_file() or not (SOURCE / "horizon-mixin.toml").is_file():
        raise SystemExit("Missing native or mixin manifest")
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    if manifest.get("id") != BUNDLE_ID or manifest.get("schema") != 1:
        raise SystemExit("Invalid native bundle manifest")
    files = []
    for path in SOURCE.rglob("*"):
        if not path.is_file() or path.name == "horizon-native.json":
            continue
        relative = path.relative_to(SOURCE)
        if path.suffix not in ALLOWED_SUFFIXES and path.name not in ALLOWED_NAMES:
            raise SystemExit(f"Unsupported bundle file: {relative}")
        if relative.parts and relative.parts[0] == "target":
            raise SystemExit("Build output cannot be included")
        archive_path = pathlib.PurePosixPath("mixins", BUNDLE_ID, *relative.parts)
        files.append((path, archive_path))
    expected = f"mixins/{BUNDLE_ID}/horizon-mixin.toml"
    if not any(str(archive_path) == expected for _, archive_path in files):
        raise SystemExit("Missing mixin manifest")
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(OUTPUT, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
        archive.writestr("horizon-native.json", json.dumps(manifest, indent=2) + "\n")
        for source_path, archive_path in sorted(files, key=lambda item: str(item[1])):
            archive.write(source_path, str(archive_path))
    with zipfile.ZipFile(OUTPUT) as archive:
        bad = archive.testzip()
        if bad:
            raise SystemExit(f"Corrupt archive entry: {bad}")
    print(f"Packaged {len(files) + 1} files: {OUTPUT}")
    print("Source bundle only; Horizon's Android build service must compile it.")

if __name__ == "__main__":
    main()
