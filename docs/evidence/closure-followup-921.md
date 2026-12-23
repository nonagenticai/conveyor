# Closure follow-up — #921 deploy-completion evidence for migration 98

Deploy-completion evidence for closed issue **#921** ("fix(db): migration 98 must not validate
0083's legacy impact constraint"), recorded by **#3365**. The original merge-sha pod record was
never committed and is no longer available; this record states that explicitly and records the
oldest available live observation and its basis, plus the latest recorded live observation, as
the #3365 acceptance allows.

## Source issue and merge

| Fact | Value | Source |
|---|---|---|
| Issue | #921 "fix(db): migration 98 must not validate 0083's legacy impact constraint" (closed) | GitHub issue record |
| PR | #922, head `dee7d2954335ece864d5f485932ea6738d99012d` | PR #922 |
| Merged | 2026-11-28T09:08:16Z, merge commit `4775b3312d05990e17539daa5b5595839663a5e5` | PR #922 `mergedAt` / `mergeCommit` |
| Fixed migration | `migrations/0098_register_links_shape.sql` — drops `project_register_item_change_impact`, normalises `links`, re-adds the constraint `NOT VALID` with 0083's expression | migration file |
| Legacy constraint | `migrations/0083_change_impact_keys.sql` — `project_register_item_change_impact` `NOT VALID` | migration file |
| Ledger / coverage | `crates/store/src/migrate.rs`; `crates/store/tests/register_links.rs` | repo files |

## Historical merge-sha deploy-completion record

The #921 Definition of done line "The deploy completes: the `migrate` init container succeeds,
the pod is ready, the deployed sha is the merge" is unchecked, and PR #922's P1.4 evidence row
reads `post-merge (the deployment gate)` with no result recorded. No deploy-completion evidence
was recorded on #921 or PR #922, and the original merge-sha pod record is **no longer available**.
This record therefore does not claim a direct observation of the merge-sha pod.

## Oldest available live observation (2026-11-28)

Committed evidence `docs/evidence/2026-11-28-p31-yield.md` ("P3.1 — the yield after #900,
measured at one deployed revision (2026-11-28)") records the oldest available live observation of
a deploy carrying the #921/#922 fix:

| Item | Observed value | Basis |
|---|---|---|
| Deployed `CONVEYOR_GIT_SHA` | `e6c36e664ad071a144491b8537be162efd4cd8e0` | read with `printenv` on both `deploy/conveyor` and `deploy/conveyor-worker`, not taken from the manifest |
| Relation to #921 merge | the #922 migration repair `4775b3312` is an ancestor of `e6c36e664` (the file states this; local git `merge-base --is-ancestor 4775b3312 e6c36e664` exits 0) | the file and git history |
| Deployed image | `ghcr.io/nonagenticai/conveyor:latest@sha256:31f94da4…` | file's deployed-revision table |
| Schema / migration 0098 | `_sqlx_migrations` max `110`, `107` applied; `project_register_item_change_impact` `convalidated = f`; "migration 98 applied, the 0083 constraint is back `NOT VALID` with its 0083 expression, and 99–110 ran clean for the first time on the live database" | file's deployed-revision table and text |
| Pods / readiness | `conveyor` `2/2`, `conveyor-worker` `1/1` — no `Init:CrashLoopBackOff` | file's deployed-revision table |
| Measured | 2026-11-28 | file title and section date |

This observation shows the deploy completed with the pods ready and migration 0098 applied
successful; it is the oldest available observation (a descendant of the merge sha, not the merge
sha itself), and its basis is the committed `2026-11-28-p31-yield.md` record.

## Latest recorded live observation (2026-12-22)

Recorded in #3365's Current state from the closure audit v3 measurement of 2026-12-22:

| Item | Observed value | Basis |
|---|---|---|
| `migrate` init container | `Completed/0` (exit 0) on the conveyor pods | closure audit measurement 2026-12-22, recorded in #3365 |
| Pods / readiness | `conveyor` `2/2` ready, `conveyor-worker` `1/1` ready | same |
| Deployed image | `ghcr.io/nonagenticai/conveyor:latest@sha256:4f9f9ca9…` | same |

This is the current image, not the #921 merge image; it is recorded as the newest available live
observation, not as the historical merge deploy.

## Migration 0098 applied successful

`docs/evidence/2026-11-28-p31-yield.md` records the live schema at max `110`, `107` applied,
with `project_register_item_change_impact` `convalidated = f` and the explicit statement that
migration 98 applied and 99–110 ran clean on the live database. The fixed migration
`migrations/0098_register_links_shape.sql` and the legacy constraint in
`migrations/0083_change_impact_keys.sql` are present in the tree, with the register-links
migration coverage in `crates/store/tests/register_links.rs`.

## Status

`@verify=CF-921.1` — met under #3365's explicit allowance: the historical merge-sha pod record
is stated to be no longer available, and the oldest available live observation (2026-11-28,
`e6c36e664`, descendant of merge `4775b3312`) is recorded with its basis, together with the
latest live observation (2026-12-22) showing the `migrate` init container `Completed/0` and the
pods ready, the deployed image/git sha, and migration 0098 recorded applied successful.
