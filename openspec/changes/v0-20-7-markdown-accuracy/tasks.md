## 1. Markdown correctness

- [x] 1.1 Preserve visible text, reference targets and titles across checks and fixes.
- [x] 1.2 Handle container fences, code, headings, HTML and escaped table delimiters.
- [x] 1.3 Test repeatability on all 652 CommonMark examples and compare all 272 reviewed documents with expected output.

## 2. Release verification

- [x] 2.1 Check dependencies and synchronize v0.20.7 metadata.
- [x] 2.2 Run the release gates, all features, coverage, dogfood and strict performance checks.
- [ ] 2.3 Resolve draft review findings, verify CI and merge the signed release commits.
- [ ] 2.4 Verify the tag, public packages, registry entry and release assets.

## Verification results

The release candidate passed 636 default tests and 651 all-feature tests.
The normally ignored upstream check passed against markdownlint at
`92992da`. Dogfood found no diagnostics in 62 documents. The coverage
gate counted 781 uncovered lines against a limit of 881.

All 20 performance cases passed the 1.40 limit using the same benchmark
binary and the standard user temporary directory. Two earlier runs exceeded
the limit in the small-file formatter, with one also exceeding it in the
rule catalog. The final maximum median ratio was 1.373.

## Follow-up

Extend upstream comparisons to reference rules MD052 through MD054 and
table rule MD060. Test local links with query strings and encoded paths.

## 品質評価スコア

| 項目 | 最大 | 現在 |
| --- | --- | --- |
| 実装と回帰 | 40 | 40 |
| リリース前検証 | 30 | 30 |
| レビュー、CI と公開 | 30 | 0 |
| 合計 | 100 | 70 |
