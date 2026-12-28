## Context

Directory discovery already sorts and deduplicates paths. Configuration validation precedes linting and writes. The release includes the previously verified Markdown accuracy changes.

## Decisions

Resolve configurations within the command session. Limit concurrent reads and evaluations to four for sufficiently large check batches. If a worker cannot start, the calling thread checks its assigned files. Merge results in path order irrespective of worker completion order. Keep writing commands sequential. Use parsed source ranges and decline lossy edits.

## Verification and risks

Compare mixed directories, errors, explicit settings and repeated output with individual checks. Compare the existing 80-file benchmark with the pre-change build on identical inputs. Limit extra memory to a bounded number of active documents. Keep the existing strict limits, upstream fixtures, dogfood and publishing checks.
