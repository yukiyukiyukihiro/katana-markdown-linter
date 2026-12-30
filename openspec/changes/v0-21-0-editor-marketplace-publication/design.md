# Design

## 方針

`v0.21.0` は editor marketplace 公開専用の change とする。editor 機能の不足修正や dogfood のバグ修正は、この change へ混ぜない。`v0-19-0-editor-capability-completion` が完了し、final editor dogfood の release-blocking finding が 0 件であることを DoR にする。

## 公開前提

- `v0-19-0-editor-capability-completion` が完了している。
- final editor dogfood evidence が存在し、診断・整形・安全な修正・config changes を含む。
- VS Code の発行者・拡張名・Marketplace の信頼設定が確認済みである。
- Zed extension registry PR が merged である。
- 本体の公開前に全配布先の重複を検査する。エディタ公開時点では、署名タグと本体が公開済みで、VS Code のアップロード対象版は未公開である。

## Release workflow

`.github/workflows/editor-publication.yml` を手動で実行する。署名付きタグ・公開済みの本体・一致するソースを照合し、VS Code は展開した VSIX で実動作を検証する。Zed 公式の AI policy により、人間が指定コミットでの実機テスト・登録申請を行う。各チャネルの記録と両ストアの完了検査を区別し、片方だけでは完了扱いにしない。

- editor marketplace publish は明示 input / env が有効な場合だけ実行する。
- VS Code の公開と認証検査は排他とし、Marketplace との OIDC 交換が失敗したら停止する。
- Zed publish は upstream registry PR URL がない、または未mergeの場合に fail fast する。
- publish job は core release の状態と分離して記録し、partial publish の状態を release verification で説明する。

## CI/CD variable contract

`v0.21.0` で使う公開用の値は以下に固定する。実装中に追加の secret / env / workflow input が必要に見えた場合は、自己判断で増やさず設計差分として報告する。

| 種別 | 名前 | 用途 | 必須条件 |
| --- | --- | --- | --- |
| workflow input | `publish_vscode_extension` | VS Code Marketplace publish を明示的に有効化する | default は `false`。`true` の場合だけ publish job を実行する |
| workflow input | `publish_zed_extension` | Zed registry verification を明示的に有効化する | default は `false`。`true` の場合だけ Zed publication verification を必須化する |
| workflow input | `zed_extension_publication_pr_url` | Zed registry 公開 PR を指定する | `publish_zed_extension=true` の場合だけ必須 |
| local env | `PUBLISH_VSCODE_EXTENSION` | local script / `just release-verify` 用の VS Code publish flag | `true` / `false` のみ。未指定は `false` |
| local env | `PUBLISH_ZED_EXTENSION` | local script / `just release-verify` 用の Zed publish flag | `true` / `false` のみ。未指定は `false` |
| local env | `ZED_EXTENSION_PUBLICATION_PR_URL` | Zed registry 公開 PR の URL | `PUBLISH_ZED_EXTENSION=true` の場合だけ必須 |
| workflow input | `verify_vscode_identity` | 公開せずに認証だけを確認する | 既定は `false`。公開フラグとの併用を拒否する |
| GitHub-provided token | `GITHUB_TOKEN` / `GH_TOKEN` | GitHub Release と Zed PR 状態の読み取り・検証 | workflow 内で GitHub API / `gh pr view` に使う。Marketplace credential として使わない |

### 採用しない値

- `VSCE_PAT` は使わない。GitHub が発行する認証情報の取得と交換はロック済みの `vsce` に任せ、値を保存・出力しない。
- `NPM_TOKEN` / `NODE_AUTH_TOKEN` / `PYPI_API_TOKEN` は editor extension publish に使わない。npm / PyPI wrapper の trusted publishing と混ぜない。
- `ZED_EXTENSION_TOKEN` のような独自 secret は作らない。Zed は upstream registry PR merge を公開完了条件にする。

## Workflow input mapping

`workflow_dispatch` では以下の対応で env へ渡す。

- `inputs.publish_vscode_extension` -> `PUBLISH_VSCODE_EXTENSION`
- `inputs.publish_zed_extension` -> `PUBLISH_ZED_EXTENSION`
- `inputs.zed_extension_publication_pr_url` -> `ZED_EXTENSION_PUBLICATION_PR_URL`

core release では両エディタを `deferred` とする。公開は master からの手動実行に限定する。ローカルの環境変数は検査用とする。

## VS Code publication

Marketplace 発行者 `HiroyukiFuruno` は `yukiyukiyukihiro/katana-markdown-linter` の `editor-publication.yml` と、master のみを許可した環境 `vscode-marketplace` を信頼する。検査と配布確認のジョブは読み取り専用とし、`marketplace` ジョブだけに `id-token: write` を許可する。

実行時の前提は以下にする。

- `publish_vscode_extension=true` のときだけ `vsce publish --oidc --packagePath` を実行する。
- 統合テスト済みの VSIX を同じ実行から取得し、SHA-256 を照合する。再実行時も公開直前に既存版を拒否する。
- `editors/vscode/package.json` の `publisher` / `name` / `version` が target version と一致する。
- publish 前に target version が VS Code Marketplace に存在しないことを `release-target-check` で確認済み。

既存の公開フラグを認証確認に流用すると、公開済みの版は交換前に拒否され、未公開の版は送信される。これを避けるため `verify_vscode_identity=true` で同じ検査と認証交換だけを行う。ジョブ内部の `DIGEST` と `FAILED` は検査結果から導出し、外部からの入力を受けない。

## Zed publication

Zed extension registry への公開は、`zed-industries/extensions` の PR merge によって成立する。この repository の release workflow は Zed registry へ直接 publish しない。

実行時の前提は以下にする。

- `publish_zed_extension=true` または `PUBLISH_ZED_EXTENSION=true` が明示されている。
- `ZED_EXTENSION_PUBLICATION_PR_URL` が `https://github.com/zed-industries/extensions/pull/<number>` を指す。
- `gh pr view` または GitHub API で PR が merged であることを確認できる。
- PR 内の `extensions.toml` version と `editors/zed/extension.toml` version が target version と一致する。

## Verification

- `release-target-check` は target version の既存公開状態を editor marketplaces まで確認する。
- `release-verify` は publication flag に応じて `published` / `deferred` / `failed` を説明する。
- VS Code Marketplace と Zed registry の両方で対象版が確認できるまで、両ストアへの公開を完了扱いにしない。

## 非対象

- LSP config 解決。
- editor diagnostics / quick fix の挙動修正。
- final editor dogfood で見つかった release-blocking issue の修正。
- `v0.18.7` 事故版の再公開。

## Rollback / retry

- 既に外部 registry に公開された version は同じ意味で再利用しない。
- 片方の marketplace だけ公開された場合、状態を evidence に残し、同一 version で安全に retry できるかを registry ごとに確認する。
- 内容変更が必要な場合は、次 version へ進める。
