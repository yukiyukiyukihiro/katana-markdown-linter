"""Run and validate the complete arm64 macOS quality gate."""

from __future__ import annotations

import hashlib
import os
import platform
import re
import subprocess
from pathlib import Path


STAGES = (
    ("docs-gate-tests", "rtk proxy python3 scripts/hooks/test-docs-gate.py -q"),
    ("file-length-gate", "rtk proxy just file-length-gate"),
    ("cargo-check", "rtk proxy cargo check --workspace --locked"),
    ("fmt-check", "rtk proxy just fmt-check"),
    ("lint", "rtk proxy just lint"),
    ("ast-lint", "rtk proxy just ast-lint"),
    ("issue-driven-hook-contract-check", "rtk proxy just issue-driven-hook-contract-check"),
    ("cargo-test", "rtk proxy cargo test --workspace --locked"),
    ("dogfood", "rtk proxy just dogfood"),
    ("public-confidence", "rtk proxy just public-confidence"),
    ("coverage-blocking", "rtk proxy just coverage-blocking"),
)
_TOTAL = re.compile(r"^\s*TOTAL\s+(.+)$", re.MULTILINE)


def _digest(path: Path) -> dict:
    data = path.read_bytes()
    return {"size": len(data), "sha256": hashlib.sha256(data).hexdigest()}


def _coverage(text: str) -> dict:
    parts = text.split("Running workspace tests with llvm-cov (")[1:]
    if [p.splitlines()[0] for p in parts] != ["default)", "all-features)"]:
        raise ValueError("expected separate default and all-features profiles")
    metrics = {}
    for part in parts:
        rows = _TOTAL.findall(part)
        if len(rows) != 1:
            raise ValueError("missing or duplicate LLVM totals")
        values = rows[0].split()
        metrics[part.split(")")[0]] = {
            key: {"total": int(values[pos]), "missed": int(values[pos + 1])}
            for key, pos in (("regions", 0), ("functions", 3), ("lines", 6))
        }
    return metrics


def collect(directory: Path) -> dict:
    """Run every macOS gate and return portable evidence under *directory*."""
    directory = Path(directory)
    directory.mkdir(parents=True, exist_ok=True)
    if platform.system() != "Darwin" or platform.machine() != "arm64":
        raise RuntimeError("mac_checks requires Darwin arm64")
    rust = subprocess.run(["rtk", "proxy", "rustc", "-vV"], text=True, capture_output=True, check=True)
    host = next((line.split(" ", 1)[1] for line in rust.stdout.splitlines() if line.startswith("host: ")), "")
    if host != "aarch64-apple-darwin":
        raise RuntimeError(f"unexpected rustc host: {host!r}")
    report = {"schema": 1, "system": "Darwin", "machine": "arm64", "rust_host": host,
              "rustc": rust.stdout.splitlines()[0], "macos": platform.mac_ver()[0], "steps": []}
    env = dict(os.environ, CARGO_TERM_COLOR="never", DOGFOOD_REPORT=str(directory / "dogfood.json"),
               PUBLIC_CONFIDENCE_REPORT=str(directory / "public.json"))
    for index, (name, command) in enumerate(STAGES, 1):
        log = directory / f"{index:02d}-{name}.log"
        print(name, log, flush=True)
        with log.open("wb") as output:
            status = subprocess.run(command.split(), stdout=output, stderr=subprocess.STDOUT, env=env)
        status.check_returncode()
        report["steps"].append({"name": name, "command": command, "exit": status.returncode, **_digest(log)})
        if name == "cargo-test":
            report["passed"] = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", log.read_text()))
        if name == "coverage-blocking":
            report["coverage"] = _coverage(log.read_text())
    validate(report, directory)
    return report


def positive(n):
    return type(n) is int and n > 0


def validate(report: dict, directory: Path | None = None) -> None:
    if type(report.get("schema")) is not int or report["schema"] != 1:
        raise ValueError("invalid schema")
    if (report.get("system"), report.get("machine"), report.get("rust_host")) != (
            "Darwin", "arm64", "aarch64-apple-darwin"):
        raise ValueError("expected Apple Silicon")
    if not report["rustc"].startswith("rustc ") or not report["macos"] or not positive(report["passed"]):
        raise ValueError("missing environment or test count")
    for index, ((name, command), step) in enumerate(zip(STAGES, report["steps"], strict=True), 1):
        if step.get("name") != name or step.get("command") != command:
            raise ValueError("missing or reordered check")
        if type(step["exit"]) is not int or step["exit"] != 0 or not positive(step["size"]):
            raise ValueError(f"failed check: {name}")
        if not re.fullmatch("[0-9a-f]{64}", step["sha256"]):
            raise ValueError("invalid digest")
        if directory is not None:
            log = directory / f"{index:02d}-{name}.log"
            if _digest(log) != {k: step[k] for k in ("size", "sha256")}:
                raise ValueError("log changed")
    for suite in ("default", "all-features"):
        for name in ("lines", "functions", "regions"):
            metric = report["coverage"][suite][name]
            missed = metric["missed"]
            if not positive(metric["total"]) or type(missed) is not int or not 0 <= missed <= metric["total"]:
                raise ValueError("invalid coverage counts")
            if name != "regions" and missed:
                raise ValueError(f"uncovered {name} in {suite}")
