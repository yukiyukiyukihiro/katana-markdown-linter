# KatanA Markdown Linter for Zed

This directory contains the Zed extension for the KatanA Markdown Linter.
It registers `kml` as a language server for Zed's built-in Markdown language.
The extension does not provide a grammar or replace Zed's native Markdown
language support.

## Local development

Install the `wasm32-wasip2` Rust target, then run the extension checks from the
repository root:

```sh
rustup target add wasm32-wasip2
just VERSION=v0.21.2 zed-extension-check
```

To install the extension without publishing it, open Zed's command palette and
run `zed: install dev extension`, then select this directory.

The extension uses `kml` from the user's PATH by default. A project can select a
specific executable with the `lsp.kml.binary.path` setting in `.zed/settings.json`.
