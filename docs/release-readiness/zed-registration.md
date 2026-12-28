# Zed Extension Registration Readiness

This guide records the information a maintainer needs to submit the KatanA
Markdown Linter extension to the official Zed registry. The maintainer must
perform the submission, write the PR text, and respond to review personally.
Zed's [AI policy](https://github.com/zed-industries/extensions/blob/main/AI_POLICY.md)
and [contribution guide](https://github.com/zed-industries/extensions/blob/main/CONTRIBUTING.md)
apply to the submission.

## Official references

- [Publishing overview](https://zed.dev/docs/extensions/publishing/overview)
- [Publishing guide](https://zed.dev/docs/extensions/publishing/publishing-guide)
- [Publishing prerequisites](https://zed.dev/docs/extensions/publishing/prerequisites)
- [Developing extensions](https://zed.dev/docs/extensions/developing-extensions)
- [Zed extensions repository](https://github.com/zed-industries/extensions)
- [Official extensions.toml](https://github.com/zed-industries/extensions/blob/main/extensions.toml)
- [General issue template](https://github.com/zed-industries/extensions/blob/main/.github/ISSUE_TEMPLATE/2_other_request.yml)

The official guide requires a public HTTPS submodule, one extension per PR,
an entry in the top-level `extensions.toml`, and a version matching the
extension manifest. A merged PR is what causes the registry packaging step.

## KatanA registration facts

Before submission, verify that the public release is available and that the
checked-out commit matches the signed tag. Use the following values.

| Field | Value |
| --- | --- |
| Extension ID | `katana-markdown-linter` |
| Version | `0.21.1` |
| Release revision | Commit referenced by the verified [v0.21.1 tag](https://github.com/yukiyukiyukihiro/katana-markdown-linter/releases/tag/v0.21.1) |
| Public repository | <https://github.com/yukiyukiyukihiro/katana-markdown-linter> |
| Repository subdirectory | `editors/zed` |
| Zed registry submodule | `extensions/katana-markdown-linter` |
| Registry `path` | `editors/zed` |
| Extension manifest | `editors/zed/extension.toml` |
| Language server command | `kml lsp` |

The repository manifest currently declares ID `katana-markdown-linter`, version
`0.21.1`, and the public repository URL. Its Markdown language server is named
`kml` and launches the `kml` executable with the `lsp` argument.

When selecting a specific executable, include both the path and the
language server argument in the project's `.zed/settings.json`. Zed 1.33.0
launches the binary without arguments when only the path is set. Reload
the workspace after changing these settings.

~~~json
{
  "lsp": {
    "kml": {
      "binary": {
        "path": "/absolute/path/to/kml",
        "arguments": ["lsp"]
      }
    }
  }
}
~~~

## Independent submission procedure

1. Read the official prerequisites, contribution guide, and AI policy. Confirm
   that the public repository, accepted license, English user-facing text, and
   extension metadata are ready.
2. Before submitting, install the checkout as a Zed dev extension using Zed's
   `zed: install dev extension` action and select `editors/zed`. This is the
   official local-development flow. It does not publish anything.
3. Start Zed manually at the exact commit that will be submitted for
   `v0.21.1`. Open Markdown files and exercise diagnostics, formatting, and safe
   fixes through the `kml lsp` integration. Record the observed result and any
   issue for the maintainer's review notes.
4. Run the repository's unit and CLI checks, including the `kml lsp` command,
   against that same commit. Compare the editor behavior with the CLI result.
5. Following the official publishing guide, prepare a personal submission to
   `zed-industries/extensions` that adds the HTTPS submodule at
   `extensions/katana-markdown-linter` and adds the matching top-level
   `extensions.toml` entry with `path = "editors/zed"` and `version = "0.21.1"`.
   Use the official issue template only when the maintainers' process requires
   an issue. Write the submission in your own words.
6. After maintainers merge the PR, verify the published registry entry and
   repeat the manual Zed startup test using the merged `v0.21.1` commit. Keep
   the merge commit, registry entry, verification date, and test result as
   release evidence.

No step in this guide grants permission for an agent to submit, comment, or
approve on behalf of a maintainer. Publication remains subject to Zed's review
and acceptance.
