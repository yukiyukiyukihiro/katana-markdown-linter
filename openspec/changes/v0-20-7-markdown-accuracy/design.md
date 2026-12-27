## Context

A rule that searches raw lines can mistake an example for a definition. Deleting that line can remove visible text, or change which destination a reader follows.

## Goals / Non-Goals

- Preserve visible content and the first effective reference destination.
- Keep checks and fixes consistent across entry points and repeated runs.
- Leave new style policies and changes to CLI or editor protocols out of this patch.

## Decisions

- Use parsed block boundaries and original source ranges for reference edits. A line pattern alone cannot distinguish paragraphs, code, HTML and definitions.
- Compare labels using Unicode case folding and normalized whitespace. Retain original spelling in source edits.
- Count only structural table pipes. Use the header width when aligning short rows.
- Exercise a second fix pass and compare bytes. A clean diagnostic count alone cannot detect lost text.

## Risks / Trade-offs

- Container offsets and multibyte labels can desynchronize byte ranges. Regression cases cover nested constructs and non-ASCII text.
- A stable result can still be wrong. Independently reviewed expected output supplements repeatability checks.
