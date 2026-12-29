## 1. Dependency refresh for #189

- [x] 1.1 Synchronize the Rust, editor and workflow dependencies and test the shared installer.
- [x] 1.2 Synchronize v0.21.2 package, editor and documentation metadata.
- [x] 1.3 Run strict specification checks and the release preflight.
- [ ] 1.4 Verify the reviewed release and published artifacts.

## Verification

The target check accepted the patch after v0.21.1. See issues/189/dependency-update-evidence.md for dependency decisions.

## Local release verification

The strict change validation and the full v0.21.2 release check passed
with katana-ast-lint 0.7.1. Default and all-feature test runs passed 876
and 925 tests respectively. Each left one opt-in test ignored.
Line and function coverage remained 100% in both configurations.
The packaged VS Code extension passed diagnostics, safe fix, formatting
and settings reload with a long macOS temporary directory. Zed, package
verification, installation and configuration initialization passed.
