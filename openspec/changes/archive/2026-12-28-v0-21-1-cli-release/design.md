## Context

The Ubuntu run of the v0.21.1 candidate exposed an ordering dependency in an integration test. The CLI can diagnose a malformed glob and exit before the parent writes the first byte of Markdown.

## Goals / Non-Goals

Keep the file and standard input contracts independently testable. Preserve the production behavior, publishing permissions and coverage thresholds.

## Decisions

Run the malformed glob case with closed input. Reserve the pipe helper for commands with `--stdin` and retain strict write error handling. Check both streams and the status. Ignoring broken pipes in the helper would hide regressions in commands that actually consume input.

## Risks / Trade-offs

A new commit invalidates the earlier local results. Rebuild the Apple Silicon packages on the signed head, submit the receipt to the draft PR and verify the hashes again after publication. The Marketplace credentials and Zed submission remain tracked in issue #181.
