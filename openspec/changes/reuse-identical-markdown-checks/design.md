## Decisions

Use a process-local randomized hash to locate candidates. Compare the original
input, scope and effective options including properties before returning a
copy. Cache successful checks only. Keep up to 128 entries with an estimated
8 MiB payload budget. Share entries between workers and keep the mutex outside
rule evaluation. Closing a document evicts its path. CLI batches may share
results in the same directory under the same effective rules.

## Limits

A changed fence, reference definition or heading may affect distant lines.
Every miss uses the full evaluator. No diagnostics are serialized to disk.
New processes have no access to prior entries. File writes, formatting and
remote multi-user requests remain independent. The initial copy costs time.
Rules that acquire new external dependencies must include them in their
inputs or bypass reuse.
