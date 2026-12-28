## ADDED Requirements

### Requirement: Preserve link meaning and table alignment

The linter SHALL resolve links in body context and only offer conversions that preserve their destination, title and image status. Local file checks SHALL decode path escapes once after separating the query and fragment.

#### Scenario: Metadata and body share a label

- **WHEN** YAML front matter and the document body contain the same reference label
- **THEN** reference checks and fixes use the first definition in the body

#### Scenario: Encoded path with query

- **WHEN** a relative file link contains an encoded space or hash followed by a query or fragment
- **THEN** local file checks look up the decoded path and retain the source range for a missing target

#### Scenario: Alignment constraints

- **WHEN** delimiter alignment is requested for a table
- **THEN** a suggested edit preserves column alignment markers and passes the same table style check on the next run
