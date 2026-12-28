"""Local logs are checked before submission. The portable summary is checked in CI."""
from pathlib import Path
import tempfile
import unittest
from scripts.ci import mac_checks as checks


def totals():
    return "\n".join(
        f"Running workspace tests with llvm-cov ({suite})\n"
        "TOTAL 100 9 91.00% 80 0 100.00% 95 0 100.00% 0 0 -"
        for suite in ("default", "all-features")
    )


def report(folder=None):
    steps = []
    for index, (name, command) in enumerate(checks.STAGES, 1):
        digest = {"size": 50, "sha256": "a" * 64}
        if folder:
            log = folder / f"{index:02d}-{name}.log"
            log.write_text(name)
            digest = checks._digest(log)
        steps.append({"name": name, "command": command, "exit": 0, **digest})
    return {"schema": 1, "machine": "arm64", "system": "Darwin", "macos": "27.2",
            "rust_host": "aarch64-apple-darwin", "rustc": "rustc 1.99", "passed": 9,
            "steps": steps, "coverage": checks._coverage(totals())}


class LocalTests(unittest.TestCase):
    def test_source_log_must_match_receipt(self):
        with tempfile.TemporaryDirectory() as temp:
            directory = Path(temp)
            data = report(directory)
            checks.validate(data, directory)
            (directory / "01-docs-gate-tests.log").write_text("changed")
            with self.assertRaises(ValueError):
                checks.validate(data, directory)
        checks.validate(data)

    def test_requires_each_exact_command(self):
        for field, value in (("name", "other"), ("command", "rtk proxy true"), ("exit", False),
                             ("exit", 1), ("sha256", "bad"), ("size", 0)):
            data = report()
            data["steps"][0][field] = value
            with self.assertRaises(ValueError):
                checks.validate(data)
        data = report()
        data["steps"].pop()
        with self.assertRaises(ValueError):
            checks.validate(data)

    def test_real_llvm_column_order_and_missed_regions(self):
        data = report()
        suite = data["coverage"]["default"]
        self.assertEqual(suite["lines"], {"total": 95, "missed": 0})
        self.assertEqual(suite["functions"], {"total": 80, "missed": 0})
        self.assertEqual(suite["regions"], {"total": 100, "missed": 9})
        checks.validate(data)
        for features in ("default", "all-features"):
            for kind in ("lines", "functions"):
                invalid = report()
                invalid["coverage"][features][kind]["missed"] = 1
                with self.assertRaises(ValueError):
                    checks.validate(invalid)

    def test_rejects_unknown_suites_and_unmeasured_profiles(self):
        for text in ["", totals().split("Running workspace")[1], totals().replace("TOTAL", "other"),
                     totals() + "\nTOTAL 100 0 100.00%", totals().replace("default", "all-features")]:
            with self.assertRaises(ValueError):
                checks._coverage(text)
        for field, value in [("machine", "x86_64"), ("passed", 0), ("passed", True), ("system", "Linux")]:
            with self.assertRaises(ValueError):
                checks.validate(dict(report(), **{field: value}))
