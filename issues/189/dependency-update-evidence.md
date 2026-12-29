# Dependency refresh for v0.21.2

upstream release: The MCP library moves to rmcp 3.17.1. Cargo locks
cover the CLI and Zed. The CLI uses katana-ast-lint 0.7.1 from crates.io. The VS Code workspace uses typescript-eslint
8.79.0. The pinned coverage installer selects cargo-llvm-cov 0.9.4.

api migration note: The existing MCP interface is unchanged. The extension
build uses TypeScript 7.1.2. The ESLint parser requires TypeScript below
6.1 and uses 6.0.3. No editor publishing flags change.

verification evidence: The Rust checks, workflow contract tests, Zed
unit tests and Wasm build passed on the dependency changes. The VS Code
extension compiled and passed ESLint after npm ci. The release target
check accepted v0.21.2 after v0.21.1.
