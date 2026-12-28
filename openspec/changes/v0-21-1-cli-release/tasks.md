## 1. Release preparation

- [x] 1.1 Align the package versions, lockfiles and distribution examples. Check dependency constraints.
- [x] 1.2 Run the full local release check, both coverage profiles, upstream comparisons, editor tests and strict benchmarks.
- [x] 1.3 Reproduce the early-exit pipe failure and verify the malformed glob with closed input. Run the workspace tests.

## 2. Publication

- [ ] 2.1 Recheck the signed draft head on Apple Silicon and verify the six staged files. Complete review, required CI and merge.
- [ ] 2.2 Verify the signed tag, all 24 assets, checksums, public registries, wrappers and Homebrew formulae.

## Evidence

The initial v0.21.1 candidate passed local release checks. The Ubuntu job
[161668968886](https://github.com/yukiyukiyukihiro/katana-markdown-linter/actions/runs/52277411539/job/161668968886)
failed during the write to a closed pipe. The child had already reported
the malformed range. The editor publication tasks remain in
[issue #181](https://github.com/yukiyukiyukihiro/katana-markdown-linter/issues/181).

All six stdin integration tests passed after the fix. In 100 runs with
closed standard input, the malformed pattern always produced exit code 2,
empty stdout and a glob diagnostic on stderr. The locked workspace suite passed.

## 品質評価スコア

| 項目 | 最大 | 現在 |
| --- | --- | --- |
| 版と依存関係 | 10 | 10 |
| 公開前検査 | 30 | 30 |
| 入力回帰 | 20 | 20 |
| 署名とレビューとCI | 20 | 0 |
| 公開と配布検証 | 20 | 0 |
| 合計 | 100 | 60 |
