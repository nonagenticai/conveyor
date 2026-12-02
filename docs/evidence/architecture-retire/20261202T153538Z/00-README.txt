# Unit 1c — the 8 legacy null-type diagram rows retired

Issue: conveyor#1303
Action: architecture.artifacts_retire (merged #1243 / PR #1247; deployed 2026-12-02T10:01:29Z)
Operator path: kubectl -n conveyor exec -i -c conveyor deploy/conveyor -- conveyor admin action invoke --tenant nonagentic
Executed: 2026-12-02 (the row versions read live before each call; `_version` is the internal-step If-Match)

Files
  01-before-<project>.json        the live architecture.artifacts_list before (4 projects)
  02-retire-<project>-<key>.txt   one act per row: the input, stdout, the exit
  03-after-<project>.json         the live list after
  04-refusal-retired-*.txt        a second retire on a retired row: 409, no write
  05-verify.txt                   the before/after comparison and verdict

Verdict: PASS — 8 rows superseded with superseded_by_id to their approved typed
replacements; approved counts 22->20 (DESIGN-PUBLISH), 14->12 (S02, T1, T11);
no other status change and no row added.

Note: DESIGN-PUBLISH's business_capability_map legacy row carries a stale
meta.artifact_key ("requirements_catalog"); its title, kind and typed replacement
are the business capability map.
