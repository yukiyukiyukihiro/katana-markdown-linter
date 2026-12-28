#!/usr/bin/env bash
set -euo pipefail

# 手動公開でも署名タグを作る前に対象コミットを再検証する。
rustup component add llvm-tools-preview
cargo install --locked cargo-llvm-cov --version 0.9.1
just coverage-blocking
