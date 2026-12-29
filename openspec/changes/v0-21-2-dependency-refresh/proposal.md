## Why

Issue #189 covers the dependency refresh. Coverage runs could use different tool versions in development and release jobs.

## What Changes

Update the MCP library, editor dependencies, CI actions and release metadata for v0.21.2. Use one coverage installer for local and release checks.

## Capabilities

### Modified Capabilities

- release-cicd: keep the coverage installer consistent across environments.

## Impact

CLI checks, output and public APIs retain their existing behavior. Publishing the CLI leaves marketplace submissions under their existing approval process.
