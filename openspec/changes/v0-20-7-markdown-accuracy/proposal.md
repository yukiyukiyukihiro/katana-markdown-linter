## Why

Lines that resemble link definitions can belong to visible paragraphs or HTML. Treating them as duplicates can delete text or attach a title to the wrong URL.

## What Changes

- Share definition ranges, code boundaries and table boundaries across checks and fixes.
- Preserve source text when resolving escapes, duplicate labels, short table rows and nested fences.
- Verify repeated fixes on the CommonMark examples and independently reviewed documents.

## Capabilities

### Modified Capabilities

- `document-context` will distinguish reference definitions from visible text and retain container boundaries.

## Impact

The shared Rust engine serves the CLI, formatter, editors and MCP. The published configuration schema and command interfaces remain unchanged.
