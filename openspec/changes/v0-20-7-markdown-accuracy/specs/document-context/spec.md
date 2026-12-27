## ADDED Requirements

### Requirement: Preserve Markdown content across context-sensitive fixes

The linter SHALL distinguish link reference definitions from visible text, preserve the first effective destination and retain the original content of unrelated blocks.

#### Scenario: Definition-like text in a paragraph or literal block

- **WHEN** a paragraph, code block or raw HTML block contains a line that resembles a duplicate definition
- **THEN** checking does not count it as a duplicate and fixing preserves that line

#### Scenario: Equivalent labels with multiple destinations

- **WHEN** multiple definitions have equivalent labels after Unicode case folding and whitespace normalization
- **THEN** reference checking uses the first destination and duplicate removal preserves its title

### Requirement: Stable fixes at block boundaries

The formatter SHALL preserve container membership, protected content and table cell data when adjusting spacing or alignment.

#### Scenario: Nested fences

- **WHEN** blank lines around a fenced block inside a container are fixed twice
- **THEN** the second pass leaves the first pass unchanged and the fence remains in its container

#### Scenario: Short rows and escaped delimiters

- **WHEN** a table has a short row and an escaped pipe inside a cell
- **THEN** alignment uses the header column count and retains the literal pipe in its cell
