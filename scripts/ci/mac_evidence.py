"""Collect on Apple Silicon and verify the exact tested inputs in Actions."""
import argparse
import json
from pathlib import Path
import shutil
import tempfile
import time

import mac_assets
import mac_checks
from mac_receipt import (OWNER, REPO, api, call, checkout, confirmed, encode, local,
                         require, validate)

ROOT = Path("tmp/mac-evidence")
DIST = Path("target/binary")


def collect(number):
    target = local(number)
    ROOT.mkdir(parents=True, exist_ok=True)
    require(ROOT.resolve() == Path.cwd() / ROOT, "unexpected evidence directory")
    directory = Path(tempfile.mkdtemp(dir=ROOT, prefix=target["head"][:12] + "-"))
    data = {"target": target, "started": int(time.time())}
    data["checks"] = mac_checks.collect(directory)
    data["assets"] = mac_assets.build(target["version"])
    output = directory / "assets"
    output.mkdir()
    for name in data["assets"]:
        shutil.copyfile(DIST / name, output / name)
    require(mac_assets.manifest(output, target["version"]) == data["assets"], "assets changed")
    data["finished"] = int(time.time())
    validate(data, target, data["finished"], directory)
    require(local(number) == target, "source changed during measurement")
    path = directory / "receipt.json"
    path.write_text(json.dumps(data, indent=2) + "\n")
    print("Receipt", path)


def release_info(tag):
    pages = api("releases?per_page=100", "--paginate", "--slurp")
    matches = [r for page in pages for r in page if r["tag_name"] == tag]
    require(len(matches) <= 1, "ambiguous release")
    return matches[0] if matches else None


def created_draft(tag):
    for delay in (0, 1, 2):
        if delay:
            time.sleep(delay)
        info = release_info(tag)
        if info is not None:
            return info
    raise ValueError("new release draft not visible after creation")


def stage(data, directory, branch):
    target = data["target"]
    tag = target["version"]
    require(branch == f"release/{tag}", "release branch and package version differ")
    call("just", f"VERSION={tag}", "release-target-check")
    info = release_info(tag)
    if info is None:
        call("gh", "release", "create", tag, "--repo", REPO, "--draft", "--target",
             target["head"], "--title", tag, "--notes", "Staging verified Apple Silicon artifacts.")
        info = created_draft(tag)
    require(info and info["draft"] is True and info["author"]["id"] == OWNER,
            "expected a maintainer release draft")
    require(info["target_commitish"] == target["head"], "draft targets another revision")
    require({a["name"] for a in info["assets"]} <= set(data["assets"]), "unexpected draft assets")
    call("gh", "release", "upload", tag, "--repo", REPO, "--clobber",
         *(str(directory / name) for name in data["assets"]))
    remote = {a["name"]: a["digest"] for a in release_info(tag)["assets"]}
    require(remote == {k: "sha256:" + v for k, v in data["assets"].items()}, "upload mismatch")


def submit(path):
    data = json.loads(path.read_bytes())
    number = data["target"]["pr"]
    target = local(number)
    validate(data, target, int(time.time()), path.parent)
    assets = path.parent / "assets"
    require(mac_assets.manifest(assets, target["version"]) == data["assets"], "stale packages")
    require(json.loads(call("gh", "api", "--hostname", "github.com", "user"))["id"] == OWNER,
            "repository owner required")
    branch = api(f"pulls/{number}")["head"]["ref"]
    if branch.startswith("release/v"):
        stage(data, assets, branch)
    require(local(number) == target, "changed PR")
    body = json.dumps({"body": encode(data)})
    api(f"issues/{number}/comments", "--method", "POST", "--input", "-", data=body)
    require(confirmed(target) == data, "evidence not available")


def verify(mode, tag):
    target = checkout()
    data = confirmed(target)
    print("Verified macOS arm64 coverage", data["checks"]["coverage"])
    if mode == "verify":
        return
    require(tag == target["version"], "release version mismatch")
    if mode == "download":
        info = release_info(tag)
        require(info and not info["prerelease"], "missing release draft")
        if info["draft"]:
            require(info["target_commitish"] == target["head"] and info["author"]["id"] == OWNER,
                    "wrong draft")
        DIST.mkdir(exist_ok=True, parents=True)
        call("gh", "release", "download", tag, "--repo", REPO, "--dir", str(DIST),
             "--pattern", "*-aarch64-apple-darwin.tar.gz*")
    require(mac_assets.manifest(DIST, tag) == data["assets"], "unverified Apple Silicon artifacts")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("mode", choices=["collect", "submit", "verify", "download", "verify-assets"])
    parser.add_argument("value", nargs="?")
    args = parser.parse_args()
    if args.mode == "collect":
        collect(int(args.value))
    elif args.mode == "submit":
        submit(Path(args.value))
    else:
        verify(args.mode, args.value)
