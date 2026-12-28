"""Regression tests for the arm64-only macOS distribution policy."""

import argparse
import importlib.util
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch


ROOT = Path(__file__).resolve().parents[1]


def load_release_module(name: str):
    path = ROOT / "scripts" / "release" / f"{name}.py"
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


class ArmTargetTests(unittest.TestCase):
    def test_darwin_intel_is_rejected_but_arm64_is_detected(self):
        roles = load_release_module("binary_roles")
        with patch.object(roles.platform, "system", return_value="Darwin"), patch.object(
            roles.platform, "machine", return_value="x86_64"
        ), self.assertRaises(SystemExit):
            roles.detect_target()
        with patch.object(roles.platform, "system", return_value="Darwin"), patch.object(
            roles.platform, "machine", return_value="arm64"
        ):
            self.assertEqual(roles.detect_target(), "aarch64-apple-darwin")

    def test_homebrew_generation_ignores_legacy_intel_asset(self):
        formula = load_release_module("homebrew_formula")
        with tempfile.TemporaryDirectory() as temp:
            dist = Path(temp)
            for target in ("x86_64-unknown-linux-gnu", "aarch64-apple-darwin", "x86_64-apple-darwin"):
                archive = dist / f"kml-v1.2.3-{target}.tar.gz"
                archive.write_bytes(b"asset")
                (dist / f"{archive.name}.sha256").write_text("abc\n", encoding="utf-8")
            output = dist / "kml.rb"
            args = argparse.Namespace(
                version="v1.2.3", formula_name="kml", repo="example/kml",
                dist_dir=str(dist), output=str(output)
            )
            formula.HomebrewFormulaTool(args).generate()
            content = output.read_text(encoding="utf-8")
            self.assertIn("aarch64-apple-darwin", content)
            self.assertNotIn("x86_64-apple-darwin", content)

    def test_formula_checks_use_the_same_archive_directory_as_generation(self):
        result = subprocess.run(
            ["just", "--dry-run", "VERSION=v1.2.3", "BINARY_DIST_DIR=target/other-archives",
             "homebrew-formula-check"],
            cwd=ROOT, text=True, capture_output=True, check=True,
        )
        steps = [line for line in (result.stdout + result.stderr).splitlines()
                 if "homebrew_formula.py" in line]
        self.assertEqual(len(steps), 4)
        for step in steps:
            self.assertIn('--dist-dir "target/other-archives"', step)

    def test_python_and_npm_reject_intel_macos(self):
        sys.path.insert(0, str(ROOT / "wrappers" / "python" / "src"))
        try:
            from katana_markdown_linter.installer import KmlInstaller

            with patch("katana_markdown_linter.installer.platform.system", return_value="Darwin"), patch(
                "katana_markdown_linter.installer.platform.machine", return_value="x86_64"
            ), self.assertRaises(SystemExit):
                KmlInstaller()
        finally:
            sys.path.pop(0)
        script = (
            "const {KmlInstaller}=require('./wrappers/npm/lib/installer');"
            "Object.defineProperty(process,'platform',{value:'darwin'});"
            "Object.defineProperty(process,'arch',{value:'x64'});"
            "try { new KmlInstaller(); process.exit(1); }"
            "catch (error) { if (!error.message.includes('darwin/x64')) process.exit(2); }"
        )
        result = subprocess.run(["node", "-e", script], cwd=ROOT, capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)


if __name__ == "__main__":
    unittest.main()
