## 1. Release preparation

- [x] 1.1 Align the package versions, lockfiles and distribution examples. Check dependency constraints.
- [x] 1.2 Run the full local release check, both coverage profiles, upstream comparisons, editor tests and strict benchmarks.
- [x] 1.3 Reproduce the early-exit pipe failure and verify the malformed glob with closed input. Run the workspace tests.

## 2. Publication

- [x] 2.1 Recheck the signed draft head on Apple Silicon and verify the six staged files. Complete review, required CI and merge.
- [x] 2.2 Verify the signed tag, all 24 assets, checksums, public registries, wrappers and Homebrew formulae.

## Evidence

The initial v0.21.1 candidate passed local release checks. The Ubuntu job
[161668968886](https://github.com/yukiyukiyukihiro/katana-markdown-linter/actions/runs/52277411539/job/161668968886)
failed during the write to a closed pipe. The child had already reported
the malformed range. The editor publication tasks remain in
[issue #181](https://github.com/yukiyukiyukihiro/katana-markdown-linter/issues/181).

All six stdin integration tests passed after the fix. In 100 runs with
closed standard input, the malformed pattern always produced exit code 2,
empty stdout and a glob diagnostic on stderr. The locked workspace suite passed.

## Published v0.21.1

[PR #186](https://github.com/yukiyukiyukihiro/katana-markdown-linter/pull/186) merged two verified
commits after review. [CI](https://github.com/yukiyukiyukihiro/katana-markdown-linter/actions/runs/52278432986)
and [preflight](https://github.com/yukiyukiyukihiro/katana-markdown-linter/actions/runs/52278432927)
passed. The [merged tree](https://github.com/yukiyukiyukihiro/katana-markdown-linter/actions/runs/52280173615)
matched the [Apple Silicon measurements](https://github.com/yukiyukiyukihiro/katana-markdown-linter/pull/186#issuecomment-8147717158).
The default suite passed 876 tests and the all-feature suite passed 925.
Both reached 100% Rust line and function coverage. Region coverage was
99.04% and 98.91% respectively. The upstream comparison ran separately.
Dogfood reported no diagnostics in 59 files. All 272 document answers matched.

The [release workflow](https://github.com/yukiyukiyukihiro/katana-markdown-linter/actions/runs/52280173578)
published the [signed release](https://github.com/yukiyukiyukihiro/katana-markdown-linter/releases/tag/v0.21.1)
at `4ad3f95a32dae6f198bde3e048651ef8f62653ad`. The nested publisher
selected an incorrect container before uploading anything to PyPI.
[PR #187](https://github.com/yukiyukiyukihiro/katana-markdown-linter/pull/187) restored direct invocation.
The [PyPI-only run](https://github.com/yukiyukiyukihiro/katana-markdown-linter/actions/runs/52284901783)
published the unchanged wrapper. No other package was republished.

On 2026-12-28 UTC, `just VERSION=v0.21.1 release-target-check` and
`just VERSION=v0.21.1 release-verify` passed with editor flags off. All
24 asset digests, 11 checksums and six Apple Silicon files matched.
The published arm64 executable also passed the closed-input glob case.
Both Homebrew formulae and the [crates.io](https://crates.io/crates/katana-markdown-linter/0.21.1),
[npm](https://www.npmjs.com/package/katana-markdown-linter/v/0.21.1) and
[PyPI](https://pypi.org/project/katana-markdown-linter/0.21.1/) packages
were verified. Both wrappers reported 0.21.1. The [MCP Registry](https://registry.modelcontextprotocol.io/v0.1/servers/io.github.yukiyukiyukihiro%2Fkml/versions/0.21.1)
listed the released bundle's SHA-256 digest. Editor listings remain
separately tracked under [#181](https://github.com/yukiyukiyukihiro/katana-markdown-linter/issues/181).

## 品質評価スコア

| 項目 | 最大 | 現在 |
| --- | --- | --- |
| 版と依存関係 | 10 | 10 |
| 公開前検査 | 30 | 30 |
| 入力回帰 | 20 | 20 |
| 署名とレビューとCI | 20 | 20 |
| 公開と配布検証 | 20 | 20 |
| 合計 | 100 | 100 |
