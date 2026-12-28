## Implementation and verification

- [x] 1.1 Keep a bounded in-memory session, verify text and options, and reuse successful results.
- [x] 1.2 Integrate read-only CLI batches, local MCP and the language server without caching writes.
- [x] 2.1 Compare fresh and cached diagnostics and fixes for initial, repeated, edited and reconfigured inputs.
- [x] 2.2 Cover hash collisions, concurrent use, failures, oversized entries and eviction.
- [x] 2.3 Exercise LSP close and reopen through the CLI and confirm the release benchmark results.

## Evidence

The seven-round release benchmark used 64 distinct documents. Median times
were 383 microseconds for fresh checks, 459 for the initial session pass,
68 for repeat checks and 76 after one edit. Diagnostics and fixes matched
fresh evaluation in every round. These numbers measure same-process reuse.

Two configurations each produced identical output when comparing 652
CommonMark examples checked separately with a batch containing two copies
of every example. Both second fix passes made zero changes. The strict
benchmark suite passed, including 4.243 ms for 80 small files.

## Publication

[PR #182](https://github.com/yukiyukiyukihiro/katana-markdown-linter/pull/182)
merged into master after review and four successful checks.
[Release v0.21.0](https://github.com/yukiyukiyukihiro/katana-markdown-linter/releases/tag/v0.21.0)
contains the session implementation. Both the signed tag and GitHub Release
point to caa953951a4960573c41065bafbd3c7c11d3f622. Core package verification
passed. The independent editor registrations are tracked separately.

## 品質評価スコア

| 項目 | 最大 | 現在 |
| --- | --- | --- |
| 実装と回帰 | 40 | 40 |
| リリース前検証 | 30 | 30 |
| レビュー、CI と本体公開 | 30 | 30 |
| 合計 | 100 | 100 |
