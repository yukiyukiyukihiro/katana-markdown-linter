## Purpose

Repeated read-only checks reuse previous results in the same process while keeping diagnostics and fixes consistent with a complete check.

## Requirements

### Requirement: A session SHALL reuse only exact checks in memory

A session SHALL compare the document and effective settings on a hash match and run a complete check on a miss.

#### Scenario: A document is unchanged

- **WHEN** the hash, text, effective options and scope all match a retained entry
- **THEN** the session returns independent copies of the previous diagnostics and fixes

#### Scenario: Text, configuration or scope changes

- **WHEN** a lookup misses or only the hash matches
- **THEN** every applicable rule evaluates the entire document
- **AND** a failed evaluation does not create an entry

#### Scenario: A document closes or the process exits

- **WHEN** the language server receives a document close
- **THEN** the server clears the document's diagnostics and evicts its cached results
- **AND** no entries survive a process restart
