"""Strict publication checks for the VS Code and Zed editor registries."""

from __future__ import annotations

import json
import re
import subprocess
import tomllib
from urllib.error import HTTPError, URLError
from urllib.parse import urlsplit
from urllib.request import Request, urlopen

VSCODE_URL = "https://marketplace.visualstudio.com/_apis/public/gallery/extensionquery"
ZED_URL = "https://raw.githubusercontent.com/zed-industries/extensions/main/extensions.toml"
_VSCODE_ID = "HiroyukiFuruno.vscode-katana-markdown-linter"
_ZED_NAME = "katana-markdown-linter"
_ZED_REPO = "zed-industries/extensions"


class RegistryError(RuntimeError):
    """The registry response was unavailable or could not prove publication."""


def _json_request(url: str, payload: dict) -> dict:
    request = Request(
        url,
        data=json.dumps(payload).encode(),
        headers={
            "Accept": "application/json;api-version=3.0-preview.1",
            "Content-Type": "application/json",
            "User-Agent": "katana-markdown-linter-release-check",
        },
    )
    try:
        with urlopen(request, timeout=30) as response:
            if response.status != 200:
                raise RegistryError(f"VS Code Marketplace returned HTTP {response.status}")
            value = json.load(response)
    except (HTTPError, URLError, TimeoutError, OSError) as error:
        raise RegistryError(f"VS Code Marketplace request failed: {error}") from error
    if not isinstance(value, dict):
        raise RegistryError("VS Code Marketplace returned a non-object response")
    return value


def parse_vscode_versions(payload: dict, extension_id: str = _VSCODE_ID) -> set[str]:
    """Extract every advertised version, rejecting incomplete responses."""
    results = payload.get("results")
    if not isinstance(results, list) or len(results) != 1:
        raise ValueError("Marketplace response must contain one result")
    if not isinstance(results[0], dict):
        raise ValueError("Missing Marketplace query result")
    extensions = results[0].get("extensions")
    if not isinstance(extensions, list):
        raise ValueError("Marketplace result has no extensions list")
    matching = [item for item in extensions if (_extension_id(item) or "").casefold() == extension_id.casefold()]
    if extensions and len(matching) != len(extensions):
        raise ValueError("Unexpected extension in exact Marketplace query")
    if not matching:
        return set()
    if len(matching) != 1 or not isinstance(matching[0].get("versions"), list):
        raise ValueError("Marketplace extension has no complete version history")
    history = matching[0]["versions"]
    if not all(isinstance(item, dict) and isinstance(item.get("version"), str) for item in history):
        raise ValueError("Malformed version entry")
    versions = {item["version"] for item in history}
    if not versions or any(not isinstance(version, str) or not version for version in versions):
        raise ValueError("Marketplace version history is invalid")
    return versions


def _extension_id(item: object) -> str | None:
    if not isinstance(item, dict):
        return None
    publisher = item.get("publisher")
    publisher_name = publisher.get("publisherName") if isinstance(publisher, dict) else publisher
    name = item.get("extensionName")
    return f"{publisher_name}.{name}" if isinstance(publisher_name, str) and isinstance(name, str) else None


def vscode_published(version: str) -> bool:
    """Return whether the exact version is in the Marketplace history."""
    if not isinstance(version, str) or not version:
        raise ValueError("version must be a non-empty string")
    payload = {
        "filters": [{"criteria": [{"filterType": 7, "value": _VSCODE_ID}]}],
        "flags": 1,
        "pageNumber": 1,
        "pageSize": 100,
    }
    return version in parse_vscode_versions(_json_request(VSCODE_URL, payload))


def parse_zed_registry(text: str, name: str = _ZED_NAME) -> dict[str, str]:
    registry = tomllib.loads(text)
    if not registry:
        raise ValueError("Empty Zed registry")
    if name not in registry:
        return {}
    entry = registry[name]
    if not isinstance(entry, dict) or not all(isinstance(entry.get(k), str) and entry[k]
                                              for k in ("submodule", "version")):
        raise ValueError(f"Zed registry entry for {name} is incomplete")
    if name == _ZED_NAME and (entry["submodule"] != f"extensions/{name}" or entry.get("path") != "editors/zed"):
        raise ValueError("Zed extension ID is registered to an unexpected source")
    return entry


def _zed_registry() -> str:
    request = Request(ZED_URL, headers={"User-Agent": "katana-markdown-linter-release-check"})
    try:
        with urlopen(request, timeout=30) as response:
            if response.status != 200:
                raise RegistryError(f"Zed registry returned HTTP {response.status}")
            return response.read().decode("utf-8")
    except (HTTPError, URLError, TimeoutError, OSError, UnicodeError) as error:
        raise RegistryError(f"Zed registry request failed: {error}") from error


def zed_published(version: str) -> bool:
    """Return whether main registry has the exact version and source layout."""
    if not isinstance(version, str) or not version:
        raise ValueError("version must be a non-empty string")
    entry = parse_zed_registry(_zed_registry())
    return entry.get("version") == version


def _gh_api(endpoint: str, paginate: bool = False) -> object:
    command = ["gh", "api"]
    if paginate:
        command += ["--paginate", "--slurp"]
    command.append(endpoint)
    result = subprocess.run(command, capture_output=True, text=True, check=False)
    if result.returncode:
        raise RegistryError(f"gh api failed: {result.stderr.strip()}")
    try:
        return json.loads(result.stdout)
    except json.JSONDecodeError as error:
        raise RegistryError("gh api returned invalid JSON") from error


def _flatten_pages(value: object) -> list[dict]:
    pages = value if isinstance(value, list) else [value]
    rows = [row for page in pages for row in (page if isinstance(page, list) else [page])]
    if not rows or any(not isinstance(row, dict) for row in rows):
        raise RegistryError("gh api returned no file records")
    return rows


def _pr_number(url: str) -> int:
    parsed = urlsplit(url)
    match = re.fullmatch(r"/zed-industries/extensions/pull/([1-9][0-9]*)/?", parsed.path)
    if parsed.scheme != "https" or parsed.netloc != "github.com" or not match or parsed.query or parsed.fragment:
        raise ValueError("PR URL must be an official zed-industries/extensions URL")
    return int(match.group(1))


def verify_zed_pr(url: str, version: str) -> None:
    """Require a merged registry PR whose merge commit proves this publication."""
    number = _pr_number(url)
    if not isinstance(version, str) or not version:
        raise ValueError("version must be a non-empty string")
    pr = _gh_api(f"repos/{_ZED_REPO}/pulls/{number}")
    if not isinstance(pr, dict) or pr.get("base", {}).get("repo", {}).get("full_name") != _ZED_REPO:
        raise RegistryError("PR base repository is not zed-industries/extensions")
    sha = pr.get("merge_commit_sha")
    if pr.get("merged_at") is None or not isinstance(sha, str) or not sha:
        raise RegistryError("PR is not merged")
    files = _flatten_pages(_gh_api(f"repos/{_ZED_REPO}/pulls/{number}/files?per_page=100", paginate=True))
    paths = {item.get("filename") for item in files}
    if "extensions.toml" not in paths or "extensions/katana-markdown-linter" not in paths:
        raise RegistryError("merged PR does not modify registry metadata and extension submodule")
    gitlink = _gh_api(f"repos/{_ZED_REPO}/contents/extensions/{_ZED_NAME}?ref={sha}")
    source = "https://github.com/yukiyukiyukihiro/katana-markdown-linter"
    if not isinstance(gitlink, dict) or gitlink.get("submodule_git_url") not in (source, source + ".git"):
        raise RegistryError("Zed submodule does not reference the release repository")
    tag = subprocess.run(["git", "rev-parse", "--verify", f"refs/tags/v{version}^{{commit}}"],
                         capture_output=True, text=True, check=False)
    if tag.returncode or gitlink.get("sha") != tag.stdout.strip():
        raise RegistryError("Zed submodule commit differs from the local release tag")
    commit = _gh_api(f"repos/{_ZED_REPO}/commits/{sha}")
    commit_paths = {item.get("filename") for item in commit.get("files", [])} if isinstance(commit, dict) else set()
    if not {"extensions.toml", "extensions/katana-markdown-linter"}.issubset(commit_paths):
        raise RegistryError("merge commit does not contain the required publication changes")
    raw_url = f"https://raw.githubusercontent.com/{_ZED_REPO}/{sha}/extensions.toml"
    request = Request(raw_url, headers={"User-Agent": "katana-markdown-linter-release-check"})
    try:
        with urlopen(request, timeout=30) as response:
            content = response.read().decode("utf-8")
    except (HTTPError, URLError, TimeoutError, OSError, UnicodeError) as error:
        raise RegistryError(f"could not read merged extensions.toml: {error}") from error
    if parse_zed_registry(content).get("version") != version:
        raise RegistryError("merge commit extensions.toml does not publish the requested version")
