## Why

A test for invalid file patterns writes to a pipe that the CLI never reads. On Ubuntu a fast process exit can turn the intended error result into a broken pipe in the test itself. The v0.21.1 release also needs evidence for the first arm64-only macOS distribution.

## What Changes

- Check malformed file patterns with closed standard input and require the error on stderr.
- Keep real pipe writes for commands that explicitly request standard input.
- Synchronize the package versions and verify the signed release and all supported binaries.

## Capabilities

### Modified Capabilities

- `cli-contract` specifies the error result for a malformed file pattern without standard input.

## Impact

The affected files are CLI integration tests, release metadata, usage examples and release evidence. The production API and the separate editor publication requirements remain unchanged.
