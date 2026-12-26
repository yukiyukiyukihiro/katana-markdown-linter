"""One publication identity for source metadata and the rendered MCP bundle."""

import os
from collections.abc import Mapping

REPOSITORY = "yukiyukiyukihiro/katana-markdown-linter"
REPOSITORY_ID = "1218222437"
REPOSITORY_URL = f"https://github.com/{REPOSITORY}"
SERVER = f"io.github.{REPOSITORY.split('/')[0]}/kml"


def bundle_url(version: str) -> str:
    return f"{REPOSITORY_URL}/releases/download/v{version}/katana-markdown-linter-{version}.mcpb"


def publisher_violations(env: Mapping[str, str]) -> list[str]:
    errors = []
    if env.get("GITHUB_REPOSITORY") != REPOSITORY:
        errors.append(f"GITHUB_REPOSITORY must be {REPOSITORY} for GitHub OIDC publication")
    if env.get("GITHUB_REPOSITORY_ID") != REPOSITORY_ID:
        errors.append(f"GITHUB_REPOSITORY_ID must be {REPOSITORY_ID}")
    return errors


def identity_violations(payload: Mapping[str, object]) -> list[str]:
    errors = []
    if payload.get("name") != SERVER:
        errors.append(f"server.json name must be {SERVER} for GitHub OIDC publication")
    repository = payload.get("repository")
    if not isinstance(repository, dict):
        errors.append("server.json repository must be an object")
        return errors

    expected = {"url": REPOSITORY_URL, "source": "github", "id": REPOSITORY_ID}
    for field, value in expected.items():
        if repository.get(field) != value:
            errors.append(f"server.json repository.{field} must be {value}")
    return errors


if __name__ == "__main__":
    violations = publisher_violations(os.environ)
    if violations:
        raise SystemExit("\n".join(violations))
