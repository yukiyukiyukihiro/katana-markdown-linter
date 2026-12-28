# ============================================================
# VS Code Extension
# ============================================================

vscode-extension-install:
    cd editors/vscode && npm ci

vscode-extension-compile: vscode-extension-install
    cd editors/vscode && npm run compile

vscode-extension-lint: vscode-extension-install
    cd editors/vscode && npm run lint

# Run VS Code extension smoke tests
vscode-extension-test: vscode-extension-package
    cargo build --locked --bin kml --target-dir target
    node scripts/release/verify-vscode-extension.js editors/vscode target/vscode/katana-markdown-linter.vsix --test-extension

# Verify extension package metadata and artifacts
vscode-extension-verify: vscode-extension-compile
    node scripts/release/verify-vscode-extension.js editors/vscode

# Build and validate the installable VSIX without publishing it.
vscode-extension-package: vscode-extension-compile
    mkdir -p target/vscode
    cd editors/vscode && npx --no-install @vscode/vsce package --out ../../target/vscode/katana-markdown-linter.vsix
    node scripts/release/verify-vscode-extension.js editors/vscode target/vscode/katana-markdown-linter.vsix

# Full extension quality check
vscode-extension-check: vscode-extension-compile vscode-extension-lint vscode-extension-verify vscode-extension-test
