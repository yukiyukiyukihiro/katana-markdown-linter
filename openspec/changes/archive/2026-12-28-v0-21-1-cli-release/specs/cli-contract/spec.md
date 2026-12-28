## ADDED Requirements

### Requirement: Formatting SHALL report malformed file patterns without reading standard input

When a file pattern is invalid and the caller has not supplied `--stdin`, the formatter SHALL report the pattern error on standard error and return exit code 2.

#### Scenario: Malformed range with closed standard input

- **WHEN** the caller runs `kml fmt "["` with standard input closed
- **THEN** the process exits with code 2 and standard error identifies a glob error
- **AND** standard output is empty
