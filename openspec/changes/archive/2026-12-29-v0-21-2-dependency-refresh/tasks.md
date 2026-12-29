## 1. Dependency refresh for #189

- [x] 1.1 Synchronize the Rust, editor and workflow dependencies and test the shared installer.
- [x] 1.2 Synchronize v0.21.2 package, editor and documentation metadata.
- [x] 1.3 Run strict specification checks and the release preflight.
- [x] 1.4 Verify the reviewed release and published artifacts.

## Verification

The target check accepted the patch after v0.21.1. See issues/189/dependency-update-evidence.md for dependency decisions.

## Local release verification

The strict change validation and the full v0.21.2 release check passed
with katana-ast-lint 0.7.1. Default and all-feature test runs passed 876
and 925 tests respectively. Each left one opt-in test ignored.
Line and function coverage remained 100% in both configurations.
The packaged VS Code extension passed diagnostics, safe fix, formatting
and settings reload with a long macOS temporary directory. Zed, package
verification, installation and configuration initialization passed.

## Published core release

[PR #190](https://github.com/yukiyukiyukihiro/katana-markdown-linter/pull/190)
passed review and [preflight](https://github.com/yukiyukiyukihiro/katana-markdown-linter/actions/runs/52523778408).
The [release workflow](https://github.com/yukiyukiyukihiro/katana-markdown-linter/actions/runs/52525588355)
published the signed [v0.21.2 release](https://github.com/yukiyukiyukihiro/katana-markdown-linter/releases/tag/v0.21.2)
from commit `69e6d6db7a8cfd0c69e972c749e34f91c4e53325`.

The release verifier passed for crates.io, npm, PyPI, both Homebrew formulae,
the installed wrappers and the MCP tools. All 24 downloaded assets matched
their published digests. Checks also covered 11 checksum files, the six
Apple Silicon receipt entries and the MCP Registry bundle digest.

The score below covers the core release. Editor stores are tracked separately.
The [VS Code publication](https://github.com/yukiyukiyukihiro/katana-markdown-linter/actions/runs/52528875590)
reported an expired publishing token. The [Zed registration](https://github.com/zed-industries/extensions/pull/8809)
targets v0.21.1 and does not establish publication of v0.21.2.

## 品質評価スコア

| 項目 | 最大 | 現在 |
| --- | --- | --- |
| 版と依存関係 | 10 | 10 |
| 公開前検査 | 30 | 30 |
| 入力回帰 | 20 | 20 |
| 署名とレビューとCI | 20 | 20 |
| 公開と配布検証 | 20 | 20 |
| 合計 | 100 | 100 |
