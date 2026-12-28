## Implementation and verification

- [x] 1.1 Keep a bounded in-memory session, verify text and options, and reuse successful results.
- [x] 1.2 Integrate read-only CLI batches, local MCP and the language server without caching writes.
- [x] 2.1 Compare fresh and cached diagnostics and fixes for initial, repeated, edited and reconfigured inputs.
- [x] 2.2 Cover hash collisions, concurrent use, failures, oversized entries and eviction.
- [x] 2.3 Exercise LSP close and reopen through the CLI and confirm the release benchmark results.

## Evidence

The seven-round release benchmark used 64 distinct documents. Median times
were 383 microseconds for fresh checks, 459 for the initial session pass,
68 for repeat checks and 76 after one edit. Diagnostics and fixes matched
fresh evaluation in every round. These numbers measure same-process reuse.

Two configurations each produced identical output when comparing 652
CommonMark examples checked separately with a batch containing two copies
of every example. Both second fix passes made zero changes. The strict
benchmark suite passed, including 4.243 ms for 80 small files.
