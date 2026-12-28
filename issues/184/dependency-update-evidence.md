# KML coverage and correctness follow-up

upstream release: All 16 direct Rust dependencies are current. Tokio 1.55.1
now enables signal handling for the remote MCP feature, which brings in
signal-hook-registry 1.4.9. The lockfile picks up thiserror and thiserror-impl
2.0.27. Axum 0.8.9 requires matchit 0.8.4.

api migration note: The remote HTTP server handles termination signals
inside its transport adapter. The public Rust API is unchanged.

verification evidence: The cargo upgrade and cargo update dry runs showed
no further compatible updates. The locked all-feature dependency tree
confirmed the paths through Tokio, Axum and rmcp. The verification suite
covers default and all-feature workspace tests, real MCP requests,
termination, and independent coverage checks for each configuration.
