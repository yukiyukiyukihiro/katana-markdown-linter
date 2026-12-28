## ADDED Requirements

### Requirement: Deterministic batch checks

The CLI SHALL retain the same ordered file reports, error ordering and exit status for a batch regardless of scheduling. The number of concurrent checks SHALL be bounded. Fixes SHALL remain sequential.

#### Scenario: Independent files under different configurations

- **WHEN** a batch includes documents with distinct effective configurations and unreadable inputs
- **THEN** each document uses its own effective configuration and the CLI reports valid files and filesystem errors in their original sorted order

#### Scenario: Invalid configuration before writing

- **WHEN** a batch contains a blocking configuration error
- **THEN** the CLI reports it before applying changes to any file
