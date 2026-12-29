## ADDED Requirements

### Requirement: Development and release checks SHALL install the same coverage tool

The local development bootstrap and the release coverage script SHALL invoke a single version-pinned coverage installer.

#### Scenario: Updating the coverage tool

- **WHEN** the pinned version in the shared installation recipe changes
- **THEN** both the development bootstrap and release coverage checks use the updated version
- **AND** both default and all-feature checks still require complete line and function coverage
