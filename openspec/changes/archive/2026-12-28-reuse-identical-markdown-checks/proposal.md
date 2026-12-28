## Why

Repeated checks of unchanged Markdown spend time rebuilding identical diagnostics.
The user requested in-memory reuse with full validation on a miss.

## What Changes

- Provide a bounded Rust session and use it for the LSP, local MCP and read-only CLI batches.
- Keep failure handling, rendering and writes independent of cached results.

## Capabilities

### New Capabilities

- `lint-session` provides exact input reuse and full checks on misses.

## Impact

Rust applications may retain a session across calls. New CLI processes start empty.
