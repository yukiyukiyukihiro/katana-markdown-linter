# KatanA Markdown Linter for Visual Studio Code

KatanA Markdown Linter provides Markdown diagnostics, formatting, and safe
quick fixes through the `kml` language server.

## Requirements

- Visual Studio Code 1.150.0 or newer
- The `kml` executable available on `PATH`, or configured with
  `kml.executablePath`

## Configuration

Set `kml.executablePath` when `kml` is not available on `PATH`. The extension
starts the language server when a Markdown file is opened and watches
`.markdownlint.json` and `.markdownlint.jsonc` configuration files.

## License

MIT. See the [project license](https://github.com/yukiyukiyukihiro/katana-markdown-linter/blob/master/LICENSE).
