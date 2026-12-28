#!/usr/bin/env bash
set -euo pipefail

version="$(awk -F '"' '/^version = / { print $2; exit }' Cargo.toml)"
exec python3 scripts/release/editor_publication.py gate "$version"
