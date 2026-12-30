# Tasks

## 目標

- `v0-19-0-editor-capability-completion` 完了後に、VS Code / Zed Marketplace 公開だけを扱う。
- 公開前提、公開実行、公開後 verification を同じ release evidence に紐づける。
- editor 機能不足や dogfood 未完了を、この change 内で隠して公開しない。

## 0. Definition of Ready

- [x] 0.1 `v0-19-0-editor-capability-completion` が完了していることを確認する
- [x] 0.2 final editor dogfood evidence が diagnostics / formatting / safe fixes / config changes を含むことを確認する
- [x] 0.3 release-blocking finding が 0 件であることを確認する
- [x] 0.4 VS Code の発行者・拡張名・信頼設定の対象を確認する
- [x] 0.5 Zed upstream registry PR の作成・merge 手順を確認する
- [x] 0.6 CI/CD variable contract を読み、追加の env / secret / workflow input を自己判断で増やさないことを確認する

## 0x. Follow-up from v0.19.0 (Maintenance & Hardening)

- [x] 0x.1 `src/lsp/server.rs`: `is_config_file` の suffix 一致をファイル名完全一致（または正規化）へ修正する
- [x] 0x.2 `src/lsp/mod.rs`: `uri_path` を `url::Url::to_file_path` 相当へ寄せ、Windows ドライブレター等のマルチプラットフォーム対応を強化する
- [x] 0x.3 `src/rules/markdown/rules/list_indent.rs`: 手書きの `MarkdownDiagnostic` 生成を `RuleHelpers` 利用へ戻し、message format と range 計算を他 rule と整合させる

## 1. Release gate

- [x] 1.1 `release-target-check` が VS Code Marketplace の既存 version を検出することを固定する
- [x] 1.2 `release-target-check` が Zed extension registry の既存 version を検出することを固定する
- [x] 1.3 editor capability evidence がない場合に publish gate が fail-fast するようにする
- [x] 1.4 `just release-check` と release workflow の editor publication gate を一致させる

## 2. VS Code publication

- [x] 2.1 `workflow_dispatch` に `publish_vscode_extension` input を追加し、`PUBLISH_VSCODE_EXTENSION` へだけ mapping する
- [x] 2.2 Marketplace の認証を master の専用ジョブに限定し、公開を伴わない認証検査を用意する
- [x] 2.3 検査済み VSIX の SHA-256 を照合し、公開には `vsce publish --oidc` のみを使う
- [x] 2.4 VS Code Marketplace の配布版を取得し、対象版の内容と一致することを確認する
- [x] 2.5 認証・発行者・パッケージのエラー時の対処を runbook に反映する

## 3. Zed publication

- [x] 3.1 `zed-industries/extensions` への PR 手順を runbook に固定する
- [x] 3.2 `workflow_dispatch` に `publish_zed_extension` と `zed_extension_publication_pr_url` input を追加し、`PUBLISH_ZED_EXTENSION` / `ZED_EXTENSION_PUBLICATION_PR_URL` へだけ mapping する
- [x] 3.3 `ZED_EXTENSION_PUBLICATION_PR_URL` の URL format と repo を検証する
- [ ] 3.4 PR が merged であることを `gh pr view` または GitHub API で確認する
- [ ] 3.5 Zed registry 側の published state を release verification に記録する
- [x] 3.6 `ZED_EXTENSION_TOKEN` などの独自 secret を追加しない

## 4. Release verification

- [x] 4.1 `release-verify` が editor publication flags に応じて `published` / `deferred` / `failed` を記録する
- [x] 4.2 VS Code / Zed の片方だけ公開された partial state を失敗として扱う
- [x] 4.3 evidence に target version、registry URL、verification command、確認日時を残す
- [x] 4.4 公開失敗時の retry / next version 判断を runbook に記録する
- [x] 4.5 release PR merge 経由では editor publication を自動実行せず、明示 input がない場合は `deferred` として扱う

## 5. 検証

- [x] 5.1 `just release-check`
- [ ] 5.2 `PUBLISH_VSCODE_EXTENSION=true PUBLISH_ZED_EXTENSION=true ZED_EXTENSION_PUBLICATION_PR_URL=<url> just VERSION=v0.21.2 release-verify`
- [x] 5.3 `just ast-lint`
- [x] 5.4 `scripts/openspec validate v0-21-0-editor-marketplace-publication --strict`

## Definition of Done

- [x] D1 editor capability evidence と final dogfood evidence が公開前提として検証されている
- [ ] D2 VS Code Marketplace と Zed extension registry の公開状態が release verification で確認できる
- [x] D3 partial publish が成功扱いにならない
- [x] D4 公開手順と失敗時対応が runbook と release evidence に残っている

## Release evidence

- [Issue #181](https://github.com/yukiyukiyukihiro/katana-markdown-linter/issues/181) tracks this release and the independent in-memory check work.
- [Editor validation](../../../docs/release-readiness/v0.21.0-editor-validation.md) records the VSIX and adapter checks. The [runbook](../../../docs/release-runbook.md#editor-publication-and-recovery) covers dispatch, failure handling and verification.
- Both Marketplace history and the Zed registry were checked before release. Neither listed the target. The repository secret was present. The first manual dispatch identified an expired credential.
- Local release preflight passed on macOS. The locked all-feature suite passed 688 tests. The upstream drift check passed separately at 92992da. All 39 live markdownlint 0.42.2 examples matched.
- Overall line coverage was 91.84%. The blocking check counted 786 uncovered lines against an 881-line limit. The editor and release script suite includes 43 Python tests. All 272 document answers matched. Dogfood found no diagnostics in 58 files.
- The single-channel job verifies only the requested registry. Combined verification rejects a partial publication. The [Zed submission](../../../docs/release-readiness/zed-registration.md) requires the maintainer to perform the editor test and submit the change personally.

## Publication

- [PR #182](https://github.com/yukiyukiyukihiro/katana-markdown-linter/pull/182) merged after review with no unresolved findings. [Preflight](https://github.com/yukiyukiyukihiro/katana-markdown-linter/actions/runs/52221671754), [PR CI](https://github.com/yukiyukiyukihiro/katana-markdown-linter/actions/runs/52221671794) and [master CI](https://github.com/yukiyukiyukihiro/katana-markdown-linter/actions/runs/52222793747) passed.
- The [release run](https://github.com/yukiyukiyukihiro/katana-markdown-linter/actions/runs/52222793943) published [v0.21.0](https://github.com/yukiyukiyukihiro/katana-markdown-linter/releases/tag/v0.21.0). The tag signature is verified. The release and tag point to `caa953951a4960573c41065bafbd3c7c11d3f622`. All 30 asset digests and 14 checksum files matched.
- On 2026-12-28 UTC, `just VERSION=v0.21.0 release-target-check` and `just VERSION=v0.21.0 release-verify` passed with editor flags off. The tests retrieved [crates.io](https://crates.io/crates/katana-markdown-linter/0.21.0), [npm](https://www.npmjs.com/package/katana-markdown-linter/v/0.21.0), [PyPI](https://pypi.org/project/katana-markdown-linter/0.21.0/) and both Homebrew formulae. The published [MCP Registry metadata](https://registry.modelcontextprotocol.io/v0.1/servers/io.github.yukiyukiyukihiro%2Fkml/versions/0.21.0) identified the same bundle digest as GitHub.
- The [VS Code dispatch](https://github.com/yukiyukiyukihiro/katana-markdown-linter/actions/runs/52226027363) passed the packaged extension tests, then failed during upload because the token had expired. Verification at 04:43:36 UTC reported no matching version.
- Zed registration requires the maintainer's manual Zed test and submission. Verify both registries before archiving this change.

## v0.21.1 editor verification

The [signed release](https://github.com/yukiyukiyukihiro/katana-markdown-linter/releases/tag/v0.21.1)
at `4ad3f95a32dae6f198bde3e048651ef8f62653ad` was the initial Zed submission target.
The v0.21.0 results above describe the earlier release.

The two VSIX builds had identical contents across all 417 entries.
VS Code executed diagnostics, quick fixes, formatting and configuration
reload against the packaged extension. Both Rust profiles reached 100%
line and function coverage. The Marketplace publisher ID is `HiroyukiFuruno`.

Zed 1.33.0 loaded the development extension from the six files under
`editors/zed` at the tag. On Apple Silicon, an explicit executable path
without arguments started `kml` with no arguments and disconnected.
With `arguments: ["lsp"]` and a workspace reload, Zed displayed the MD018
quick fix. The saved heading and formatted document matched the output
of the downloaded CLI byte for byte. Both passed a second lint check.
The [registration guide](../../../docs/release-readiness/zed-registration.md)
covers the separate maintainer test, submission and upstream review.

## v0.21.2 editor verification

The [Marketplace extension](https://marketplace.visualstudio.com/items?itemName=HiroyukiFuruno.vscode-katana-markdown-linter)
was published directly on 2026-12-29 UTC. The downloaded VSIX matched all 417
entries of the tested package. Its SHA-256 was
`b368d180e2b498c20c8a922e76109796fbc2bdf6b7c70f259dc02abc93d01291`.
A fresh profile passed diagnostics, fixes, formatting and configuration reload.
[Issue #192](https://github.com/yukiyukiyukihiro/katana-markdown-linter/issues/192)
tracks the switch to Trusted Publishing. The [Zed registration](https://github.com/zed-industries/extensions/pull/8809)
still requires upstream approval and registry verification.

## 品質評価スコア

| 項目 | 最大 | 現在 |
| --- | --- | --- |
| 実装と回帰 | 40 | 40 |
| リリース前検証 | 30 | 30 |
| レビュー、CI と本体公開 | 10 | 10 |
| VS Code 公開 | 10 | 10 |
| Zed 公開と両ストア検証 | 10 | 0 |
| 合計 | 100 | 90 |
