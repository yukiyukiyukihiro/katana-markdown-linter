## Context

The development bootstrap and the release script installed cargo-llvm-cov separately.

## Decisions

Keep the pinned version in a single just recipe. Check its use in both paths and preserve full coverage of lines and functions with default and all features. Keep the compiler and the TypeScript version used by ESLint separate until their supported versions overlap.

## Verification

Run the release preflight, verify the signed PR head, collect the Apple Silicon evidence and check each distribution after the automatic release.
