## 1. Markdown correctness

- [x] 1.1 Preserve visible text, reference targets and titles across checks and fixes.
- [x] 1.2 Handle container fences, code, headings, HTML and escaped table delimiters.
- [x] 1.3 Test repeatability on all 652 CommonMark examples and compare all 272 reviewed documents with expected output.

## 2. Release verification

- [x] 2.1 Check dependencies and synchronize v0.20.7 metadata.
- [x] 2.2 Run the release gates, all features, coverage, dogfood and strict performance checks.
- [x] 2.3 Resolve draft review findings, verify CI and merge the signed release commits.
- [x] 2.4 Verify the tag, public packages, registry entry and release assets.

## Verification results

The final release candidate passed 637 default tests and 652 all-feature tests.
The normally ignored upstream check passed against markdownlint at
`92992da`. Dogfood found no diagnostics in 62 documents. Overall line
coverage reached 91.59%. The coverage gate counted 782 uncovered lines
against a limit of 881.

All 20 performance cases passed the 1.40 limit using the same benchmark
binary and the standard user temporary directory. Two earlier runs exceeded
the limit in the small-file formatter, with one also exceeding it in the
rule catalog. The final maximum median ratio was 1.394.

## Publication

[PR #176](https://github.com/yukiyukiyukihiro/katana-markdown-linter/pull/176)
fixed MD031 handling of lazy continuation lines inside block quotes during
review. All four required checks passed. The signed tag for
[v0.20.7](https://github.com/yukiyukiyukihiro/katana-markdown-linter/releases/tag/v0.20.7)
points to merge commit `56b41e0`.

The [release workflow](https://github.com/yukiyukiyukihiro/katana-markdown-linter/actions/runs/52120297255)
published 30 assets. All asset digests and 14 checksum files matched.
The MCP Registry entry matched the published bundle. After npm finished
processing the package, `release-verify` confirmed version 0.20.7 on
crates.io, npm and PyPI, tested the CLI and MCP wrappers, and matched both
Homebrew formulas. VS Code and Zed marketplace publication remains deferred.

## Follow-up

Extend upstream comparisons to reference rules MD052 through MD054 and
table rule MD060. Test local links with query strings and encoded paths.

## 品質評価スコア

| 項目 | 最大 | 現在 |
| --- | --- | --- |
| 実装と回帰 | 40 | 40 |
| リリース前検証 | 30 | 30 |
| レビュー、CI と公開 | 30 | 30 |
| 合計 | 100 | 100 |
