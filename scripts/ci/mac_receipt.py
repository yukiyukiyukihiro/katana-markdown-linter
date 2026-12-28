"""Bind one maintainer's measured Apple Silicon results to the tested PR tree."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import time
import tomllib

import mac_assets
import mac_checks

REPO = "yukiyukiyukihiro/katana-markdown-linter"
OWNER = 58550284
MARK = "<!-- kml-macos-arm64-v1 -->"
MAX_AGE = 7 * 86400


def require(ok, message):
    if not ok:
        raise ValueError(message)


def call(*args, data=None):
    prefix = [] if os.getenv("GITHUB_ACTIONS") == "true" else ["rtk", "proxy"]
    return subprocess.check_output(prefix + list(args), text=True, input=data).strip()


def api(resource, *args, data=None):
    return json.loads(call("gh", "api", "--hostname", "github.com", f"repos/{REPO}/{resource}",
                           *args, data=data))


def git(*args):
    return call("git", *args)


def version():
    return "v" + tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]


def binding(number, base, head, tree):
    return dict(repo=REPO, pr=number, base=base, head=head, tree=tree, version=version(),
                lock=hashlib.sha256(Path("Cargo.lock").read_bytes()).hexdigest())


def context(pr, revision, tree, parents, merged):
    require(pr["base"]["repo"]["full_name"] == REPO and pr["base"]["ref"] == "master",
            "unexpected base")
    require(pr["head"]["repo"]["full_name"] == REPO, "unexpected source repository")
    base, head = pr["base"]["sha"], pr["head"]["sha"]
    require(parents == [base, head], "checkout does not merge the tested head and base")
    if merged:
        require(pr["merged_at"] and pr["merge_commit_sha"] == revision, "wrong merge")
    return binding(pr["number"], base, head, tree)


def checkout():
    revision = git("rev-parse", "HEAD")
    require(os.environ["GITHUB_REPOSITORY"] == REPO and os.environ["GITHUB_SHA"] == revision,
            "unexpected checkout")
    event = json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_bytes())
    merged = os.environ["GITHUB_EVENT_NAME"] != "pull_request" or event["action"] == "closed"
    if not merged:
        pr = event["pull_request"]
    else:
        matches = [p for p in api(f"commits/{revision}/pulls") if p["merge_commit_sha"] == revision]
        require(len(matches) == 1, "expected one merged release or CI pull request")
        pr = matches[0]
    tree = git("rev-parse", "HEAD^{tree}")
    target = context(pr, revision, tree, git("show", "-s", "--format=%P").split(), merged)
    commit = api(f"commits/{target['head']}")["commit"]
    require(commit["tree"]["sha"] == tree and commit["verification"]["verified"] is True,
            "unsigned head or merge changed the tested tree")
    return target


def local(number):
    require(not git("status", "--porcelain", "--untracked-files=all"), "dirty checkout")
    pr = api(f"pulls/{number}")
    require(pr["state"] == "open" and pr["draft"] and pr["head"]["ref"] == git("branch", "--show-current"),
            "expected the current branch of an open Draft PR")
    head = git("rev-parse", "HEAD")
    base = api("git/ref/heads/master")["object"]["sha"]
    require(git("merge-base", base, head) == base and git("log", "-1", "--format=%G?") in ("G", "U"),
            "sync master and sign the tested commit first")
    require(pr["base"]["sha"] == base and pr["base"]["ref"] == "master" and
            pr["head"]["repo"]["full_name"] == REPO, "wrong PR source")
    if pr["head"]["sha"] != head:
        require(not pr["head"]["ref"].startswith("release/v") and
                git("merge-base", pr["head"]["sha"], head) == pr["head"]["sha"],
                "push the release revision or sync the PR head first")
    return binding(number, base, head, git("rev-parse", "HEAD^{tree}"))


def encode(data):
    return MARK + "\n```json\n" + json.dumps(data, sort_keys=True, separators=(",", ":")) + "\n```"


def validate(data, target, now, directory=None):
    require(data["target"] == target, "evidence for another source tree")
    start, end = data["started"], data["finished"]
    require(type(start) is int and type(end) is int and now - MAX_AGE <= start <= end <= now + 60,
            "expired or future evidence")
    mac_checks.validate(data["checks"], directory)
    expected = set(mac_assets.expected_files(target["version"]))
    require(set(data["assets"]) == expected and
            all(re.fullmatch("[0-9a-f]{64}", digest) for digest in data["assets"].values()),
            "incomplete asset manifest")


def choose(entries, target, now):
    for entry in reversed(entries):
        author = entry["user"]
        body = entry.get("body") or ""
        if author["id"] != OWNER or author["type"] != "User" or not body.startswith(MARK + "\n"):
            continue
        data = json.loads(body.splitlines()[2])
        if data["target"]["head"] != target["head"]:
            continue
        require(body == encode(data), "noncanonical receipt")
        validate(data, target, now)
        return entry, data
    raise ValueError("Missing owner evidence. Run just macos-submit on the Draft, then rerun this check.")


def confirmed(target):
    pages = api(f"issues/{target['pr']}/comments?per_page=100", "--paginate", "--slurp")
    entry, data = choose([e for page in pages for e in page], target, int(time.time()))
    latest = api(f"issues/comments/{entry['id']}")
    require(latest["body"] == entry["body"] and latest["user"]["id"] == OWNER, "changed evidence")
    print("Verified:", latest["html_url"], target["head"], target["tree"])
    return data
