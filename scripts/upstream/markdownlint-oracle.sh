#!/usr/bin/env sh
set -eu

if [ "$#" -eq 0 ]; then
  set -- tests/fixtures/upstream-golden-corpus
fi

if [ -n "${KML_MARKDOWNLINT_ORACLE_CMD:-}" ]; then
  # shellcheck disable=SC2086
  $KML_MARKDOWNLINT_ORACLE_CMD "$@"
  exit
fi

version="$(node -p 'require("./tests/fixtures/upstream-golden-baseline.json").oracle_version')"
scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
npm install --prefix "$scratch" --ignore-scripts --no-audit --no-fund "markdownlint@$version"
node scripts/upstream/verify-oracle.mjs "$scratch"
