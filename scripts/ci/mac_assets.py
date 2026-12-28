#!/usr/bin/env python3
"""arm64 macOS向けリリースアーカイブをビルドして検証する。"""

from __future__ import annotations

import argparse
import hashlib
import re
import platform
import subprocess
import sys
from pathlib import Path


TARGET = "aarch64-apple-darwin"
BINARIES = ("kml", "kml-mcp", "kml-mcp-remote")
SHA256 = re.compile(r"^[0-9a-f]{64}$")


def expected_files(version: str) -> tuple[str, ...]:
    if not re.fullmatch(r"v[0-9]+\.[0-9]+\.[0-9]+", version):
        raise ValueError("version must be a non-empty v-prefixed path-safe value")
    archives = tuple(f"{name}-{version}-{TARGET}.tar.gz" for name in BINARIES)
    return tuple(item for archive in archives for item in (archive, f"{archive}.sha256"))


def _regular_file(path: Path) -> None:
    if path.is_symlink() or not path.is_file():
        raise ValueError(f"expected a regular file: {path}")


def _verify_checksum(archive: Path, checksum: Path) -> None:
    fields = checksum.read_text(encoding="utf-8").split()
    if len(fields) != 2 or fields[1] != archive.name or not SHA256.fullmatch(fields[0]):
        raise ValueError(f"invalid checksum file: {checksum}")
    actual = hashlib.sha256(archive.read_bytes()).hexdigest()
    if actual != fields[0]:
        raise ValueError(f"checksum mismatch: {archive}")


def manifest(directory: Path, version: str) -> dict[str, str]:
    """arm64アーカイブ3つとchecksumのハッシュを返す。"""
    if directory.is_symlink() or not directory.is_dir():
        raise ValueError(f"expected an archive directory: {directory}")
    filenames = expected_files(version)
    paths = {name: directory / name for name in filenames}
    for path in paths.values():
        _regular_file(path)
    for name in BINARIES:
        archive = paths[f"{name}-{version}-{TARGET}.tar.gz"]
        _verify_checksum(archive, paths[f"{archive.name}.sha256"])
    return {name: hashlib.sha256(paths[name].read_bytes()).hexdigest() for name in filenames}


def build(version: str) -> dict[str, str]:
    """arm64 macOSバイナリをすべてpackageしてsmoke検査する。"""
    expected_files(version)
    if sys.platform != "darwin" or platform.machine() != "arm64":
        raise ValueError("Apple Silicon required")
    root = Path(__file__).resolve().parents[2]
    tool = root / "scripts" / "release" / "binary_artifacts.py"
    for executable in BINARIES:
        command = [
            sys.executable,
            str(tool),
            "package",
            "--version",
            version,
            "--target",
            TARGET,
            "--executable",
            executable,
        ]
        subprocess.run(command, cwd=root, check=True)
        subprocess.run(
            [
                sys.executable,
                str(tool),
                "smoke",
                "--version",
                version,
                "--target",
                TARGET,
                "--executable",
                executable,
            ],
            cwd=root,
            check=True,
        )
    return manifest(root / "target" / "binary", version)


def main() -> None:
    parser = argparse.ArgumentParser()
    subparsers = parser.add_subparsers(dest="command", required=True)
    build_parser = subparsers.add_parser("build")
    build_parser.add_argument("version")
    args = parser.parse_args()
    if args.command == "build":
        result = build(args.version)
        print(f"Validated {len(result)} macOS arm64 release assets")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        raise SystemExit(str(error)) from error
