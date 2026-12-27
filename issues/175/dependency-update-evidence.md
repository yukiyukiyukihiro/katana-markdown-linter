# KML v0.20.7 dependency evidence

upstream release: Cargo reports all 15 root and both Zed direct dependencies
at the latest stable versions. Both lockfiles resolve the latest compatible
versions. Axum 0.8.9 pins matchit to 0.8.4. All nine GitHub Actions pins
match their latest releases or the tracked branch. The VS Code lockfile
updates fast-deep-equal to 3.1.5 and minimatch to 11.0.28.

api migration note: Reference matching uses unicase 2.10.0, already resolved
by the Markdown parser. Public APIs are unchanged. The VS Code extension
builds with TypeScript 7.1.2. Its ESLint parser requires TypeScript below
6.1, so the separate parser dependency remains at 6.0.3.

verification evidence: Both Cargo updates resolved no further changes.
A clean npm install succeeded. The version gate verified all distribution
metadata against v0.20.7 and confirmed v0.20.6 as the previous release.
