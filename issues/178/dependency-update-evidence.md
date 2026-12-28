# KML v0.20.8 dependency evidence

upstream release: The 15 root dependencies and both Zed dependencies are
current. The root lockfile updates proc-macro2 to 1.0.113, syn to 3.0.11
and tokio to 1.55.1. Zed also takes flate2 1.2.0 and its dependencies.
The workflows pin install-action v2.91.11. The other eight action pins
match their releases or tracked branch.

api migration note: The public Rust signatures and CLI options are unchanged.
Axum 0.8.9 requires matchit 0.8.4. The extension compiles with TypeScript
7.1.2 and retains TypeScript 6.0.3 for the ESLint parser, which requires
a version below 6.1.

verification evidence: Both Cargo dry runs resolved zero additional updates.
The VS Code clean install succeeded and setuptools 84.2.1 was current.
The release target check verified all v0.20.8 distribution metadata and
confirmed the previous stable release was v0.20.7.
