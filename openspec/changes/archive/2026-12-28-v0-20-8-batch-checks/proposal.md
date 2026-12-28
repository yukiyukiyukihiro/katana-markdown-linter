## Why

Small documentation projects spend most of each CLI invocation processing separate files in sequence. Link and table conversions can also misinterpret protected text.

## What Changes

- Bound concurrent read-only checks and preserve report order.
- Protect YAML and reference destinations, honor link style settings, align table delimiters and resolve encoded local paths.
- Expand the deterministic and live markdownlint comparisons.

## Capabilities

### Modified Capabilities

- `cli-contract` covers batch report equivalence.
- `document-context` covers references, paths and table edits.

## Impact

CLI internals, Markdown rules, compatibility fixtures and distribution metadata change. Public Rust signatures and command options remain stable.
