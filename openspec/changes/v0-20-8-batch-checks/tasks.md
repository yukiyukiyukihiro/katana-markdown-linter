## 1. Implementation and verification

- [x] 1.1 Keep batch checks deterministic across nested configurations and file errors. Preserve sequential writes.
- [x] 1.2 Verify the reference, table and encoded path fixes against the upstream oracle and reviewed examples.
- [x] 1.3 Compare the 80-file check with the previous implementation and pass the strict performance gate.
- [x] 1.4 Refresh dependencies, align distribution metadata and pass the v0.20.8 release checks.

## 2. Publication

- [ ] 2.1 Complete draft and self review, reconcile feedback, verify CI and merge verified commits.
- [ ] 2.2 Verify release assets, registry publication, wrappers, formulas and MCP metadata.

## Local verification

Six alternating pairs of runs on the same 80 files reduced the median
from 5.805 ms to 3.704 ms. The strict benchmark passed all 20 cases.
Eight combinations of CLI flags and output formats matched the previous
build byte for byte, including errors and exit status.

The default suite passed 660 tests and the all-feature suite passed 675.
The upstream drift test passed separately against markdownlint 92992da.
All 39 new live comparisons matched markdownlint 0.42.2. Two renderers
confirmed unchanged HTML for the 71 edited CommonMark examples under the
targeted configuration. Both configurations stabilized on all 652 examples.
The 272 reviewed documents matched and dogfood found no diagnostics in
63 files. Overall line coverage was 91.82%, with 778 uncovered lines in
the blocking check against a limit of 881.

Review added a regression case for URLs with intraword underscores. MD054
now reports repeated URL labels independently of automatic edit safety.
The release checks passed, including package installation. The VS Code
extension activated with the v0.20.8 CLI in a separate short-path profile.

## 品質評価スコア

| 項目 | 最大 | 現在 |
| --- | --- | --- |
| 実装と回帰 | 40 | 40 |
| リリース前検証 | 30 | 30 |
| レビュー、CI と公開 | 30 | 0 |
| 合計 | 100 | 70 |
