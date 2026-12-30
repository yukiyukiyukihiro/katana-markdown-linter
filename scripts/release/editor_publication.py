"""Gate explicit editor publication and record independent registry outcomes."""

import json
import os
import sys
import tomllib
from datetime import datetime, timezone
from pathlib import Path

from editor_registries import VSCODE_URL, ZED_URL, verify_zed_pr, vscode_published, zed_published

CAPABILITY = Path("openspec/changes/archive/2026-05-08-v0-19-0-editor-capability-completion/tasks.md")
DOGFOOD = Path("docs/release-readiness/v0.19.0-editor-capability-completion.md")
PR_URL = "ZED_EXTENSION_PUBLICATION_PR_URL"
CHANNELS = {"vscode": VSCODE_URL, "zed": ZED_URL}


def flags(env):
    result = {}
    for channel in CHANNELS:
        name = f"PUBLISH_{channel.upper()}_EXTENSION"
        raw = env.get(name, "false")
        if raw not in ("true", "false"):
            raise ValueError(f"{name} must be true or false")
        result[channel] = raw == "true"
    return result


def require_evidence(tasks, evidence):
    for item in ("4.3", "4.5", "D1", "D2", "D3"):
        if f"- [x] {item} " not in tasks or "- [ ]" in tasks:
            raise ValueError(f"Incomplete editor capability checklist: {CAPABILITY}")
    for marker in ("diagnostics", "formatting", "quick fixes", "Config Change Cases",
                   "0 false-positives or config-gaps", "cli_lsp_contract --locked`: PASS"):
        if marker not in evidence:
            raise ValueError(f"Missing editor dogfood evidence ({marker}): {DOGFOOD}")


def validate_metadata(version):
    package = json.loads(Path("editors/vscode/package.json").read_text(encoding="utf-8"))
    if (package["publisher"], package["name"], package["version"]) != (
        "HiroyukiFuruno", "vscode-katana-markdown-linter", version
    ):
        raise ValueError("VS Code publisher, name or version does not match the release")
    zed = tomllib.loads(Path("editors/zed/extension.toml").read_text(encoding="utf-8"))
    if (zed["id"], zed["version"]) != ("katana-markdown-linter", version):
        raise ValueError("Zed extension ID or version does not match the release")
    if not any("Hiroyuki Furuno" in author for author in zed["authors"]):
        raise ValueError("Zed author does not match the release")


def gate(version, env):
    enabled = flags(env)
    validate_metadata(version)
    require_evidence(CAPABILITY.read_text(encoding="utf-8"), DOGFOOD.read_text(encoding="utf-8"))
    if enabled["vscode"]:
        workflow = "yukiyukiyukihiro/katana-markdown-linter/.github/workflows/editor-publication.yml@refs/heads/master"
        if (env.get("GITHUB_ACTIONS") != "true" or env.get("GITHUB_EVENT_NAME") != "workflow_dispatch"
                or env.get("GITHUB_WORKFLOW_REF") != workflow):
            raise ValueError("VS Code publication requires a manual editor-publication.yml dispatch on master")
    if enabled["zed"]:
        verify_zed_pr(env.get(PR_URL, ""), version)
    for name, active in enabled.items():
        print(f"{name} extension publish {'enabled' if active else 'deferred'}.")


def check_target(version, checks):
    for channel, check in checks.items():
        if check(version):
            raise ValueError(f"{channel} {version} is already published")
        print(f"{channel} {version} is not published")


def verify(version, env, checks, destination, allow_deferred=False):
    enabled = flags(env)
    report = {}
    command = (f"python3 scripts/release/editor_publication.py channel v{version}"
               if allow_deferred else f"just VERSION=v{version} release-verify")
    for name, url in CHANNELS.items():
        row = {"version": version, "url": url, "state": "deferred",
               "command": command, "enabled": enabled[name]}
        if enabled[name]:
            try:
                if name == "zed":
                    row["pr"] = env.get(PR_URL, "")
                    verify_zed_pr(row["pr"], version)
                if not checks[name](version):
                    raise ValueError(f"{name} {version} is not visible in the registry")
                row["state"] = "published"
            except (OSError, RuntimeError, ValueError) as error:
                row.update(state="failed", error=str(error))
                print(error, file=sys.stderr)
        row["checked_at"] = datetime.now(timezone.utc).isoformat()
        report[name] = row
        print(f"{name}_extension_status={row['state']}")
    destination.parent.mkdir(exist_ok=True, parents=True)
    destination.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    if any(row["state"] == "failed" for row in report.values()):
        raise ValueError("Editor verification failed. Inspect the publication evidence.")
    if not allow_deferred and any(enabled.values()) and not all(enabled.values()):
        raise ValueError("Partial editor publication. Both registries must be verified together.")


def main(action, version):
    version = version.removeprefix("v")
    checks = {"vscode": vscode_published, "zed": zed_published}
    if action == "gate":
        gate(version, os.environ)
    elif action == "target":
        check_target(version, checks)
    elif action == "vscode-target":
        check_target(version, {"vscode": vscode_published})
    elif action in ("verify", "channel"):
        filename = "channel.json" if action == "channel" else "editors.json"
        destination = Path("target/release-verify") / f"v{version}" / filename
        verify(version, os.environ, checks, destination, allow_deferred=action == "channel")
    else:
        raise ValueError("Unknown editor publication action")


if __name__ == "__main__":
    try:
        main(*sys.argv[1:])
    except (OSError, ValueError, RuntimeError, KeyError) as exc:
        sys.exit(f"Editor publication check failed: {exc}")
