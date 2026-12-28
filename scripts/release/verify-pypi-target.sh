#!/usr/bin/env bash
set -euo pipefail

requested="${1:-}"
scripts/release/verify-version.sh "$requested"
version="$(python3 -c 'import tomllib; print(tomllib.load(open("wrappers/python/pyproject.toml", "rb"))["project"]["version"])')"
tag="v${version}"
repo="yukiyukiyukihiro/katana-markdown-linter"
scripts/release/verify-tag-verified.sh "$tag" "$repo"

remote_tag="$(gh api "repos/$repo/git/ref/tags/$tag" --jq '.object.sha')"
test "$remote_tag" = "$(git rev-parse "refs/tags/$tag")"
release_target="$(gh release view "$tag" --repo "$repo" --json isDraft,isPrerelease,targetCommitish \
  --jq 'select(.isDraft == false and .isPrerelease == false) | .targetCommitish')"
test "$release_target" = "$(git rev-parse "refs/tags/$tag^{}")"
git diff --exit-code "refs/tags/$tag" -- wrappers/python

status="$(curl -sS --max-time 30 -o /dev/null -w '%{http_code}' \
  "https://pypi.org/pypi/katana-markdown-linter/$version/json")"
if [[ "$status" != 404 ]]; then
  echo "PyPI must report a missing version for $tag, received HTTP $status" >&2
  exit 1
fi
echo "Verified $tag at $release_target and confirmed PyPI returned HTTP 404."
