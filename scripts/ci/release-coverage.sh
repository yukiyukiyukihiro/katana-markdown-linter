#!/usr/bin/env bash
set -euo pipefail

# 手動公開でも署名タグを作る前に対象コミットを再検証する。
rustup component add llvm-tools-preview
just install-coverage-tool
just coverage-blocking
