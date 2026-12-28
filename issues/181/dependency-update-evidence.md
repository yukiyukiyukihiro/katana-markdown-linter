# KML v0.21.0 dependency evidence

upstream release: All 16 direct Rust dependencies including url 2.5.9 and
both Zed dependencies are current. Both lockfiles take syn 3.0.12. The main
crate takes thiserror 2.0.26. Axum still pins matchit 0.8.4. The Python build
uses setuptools 84.2.1. The npm wrapper has no runtime dependencies.

api migration note: File URI conversion stays inside the LSP adapter.
LintSession is an additive API. VS Code packaging uses @vscode/vsce 4.1.1
and enforces a VS Code engine minimum matching the 1.150.0 type definitions.
The TypeScript compiler is 7.1.2. ESLint's parser needs TypeScript 6.0.3.
The packaging tool uses the same minimatch 11.0.28 as the runtime and
linters to resolve the two development dependency audit findings.

verification evidence: cargo upgrade and cargo update dry runs confirmed
current direct versions and zero further compatible lockfile changes.
npm ci and npm audit passed with zero findings. The extension was packaged,
extracted and checked for a local language client dependency. Zed passed its
native unit test and release build for wasm32-wasip2.

The implementation length gate covers the changed workflow in the index and
on CI. Two pre-existing workflow files remain over 200 lines, release.yml
(647) and release-preflight.yml (210). Neither was edited for this release.
