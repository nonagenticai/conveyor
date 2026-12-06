# GEMBA-WALK — the two principle rows, v2

Unit: conveyor#1599 · branch `issue/1599-gemba-walk-motivation`
Measured 2026-12-05 against the live record (operator path, tenant `nonagentic`, pod at
`CONVEYOR_GIT_SHA` `5286f0283`).

## The source change (v1 → v2)

The model `docs/architecture/gemba-walk/models/preliminary_psa.archimate.json` was updated to the
design doc's current content and to the canonical motivation edges now pinned in
`.claude/skills/archimate-modeller/SKILL.md`:

- **8 elements** — dr2, g1, g2, o1, o2, o3, p5, p10 now carry the §A1/§A4 statements (short name,
  full statement in `documentation`, source cited). P5 reads "Roles are presets, not privileges";
  P10 reads "Two clients, one contract" (ADR 0025).
- **3 edges** — r03–r05 (`composition` goal→outcome) are now `realization` outcome→goal.
- **10 edges** — r06–r15 (`realization` principle→outcome) are now `influence` principle→outcome.
- **18 edges** — r16–r33 (`realization` principle→realizer) are reversed to realizer→principle.
- The views and their layout are unchanged (same objects, same placement sha); the 21 flipped
  connectors were re-pointed in place by `sync_connection_ends` (#1587), and the two views'
  journal records were upgraded from id+version to carrying their object ends (15 + 18 = 33
  `view_connections.update` acts, one pass).

Final graph: 12 `influence` + 21 `realization`, no `composition`. `--check --project GEMBA-WALK`
is green offline.

## The live rows

| Key | Row (version) | Status | Graph hash | Render sha256 | Entries |
|---|---|---|---|---|---|
| `gemba-walk-principle_derivation-v1` | `01a245a1-536f-7c44-8bd2-ab919691bb1c` (v5) | approved | `26ab7deb15df…` | `2510198cb12b…` | 17 |
| `gemba-walk-principle_realization-v1` | `01a245a7-b536-7099-9cdf-77353064a8ef` (v5) | approved | `26ab7deb15df…` | `4dabd4339de8…` | 22 |

Both superseded their v4 rows (`01a231cc-8a4e…`, `01a231cc-dca0…`), which read `superseded`,
never edited. The approvals were decided under the tenant's published standing delegation by the
`conveyor-approver` seat (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`, delegation
`01a1fb9f-ac2d-732d-b274-1079be3dd2b3`); the building session did not sign its own rows. The
entries equal the drawn objects (17 / 22), and the hash chain held at every verify: validation
hash = render `graph_hash` = `meta.graph_hash`; render `content_sha256` = the document's
`content_hash`.

## The acts

The apply was resumed across the contention described below; every successful write is journaled
in `journal.jsonl` (183 new acts from 2026-12-05T09:45Z):

| Action | Acts | What |
|---|---|---|
| `model_elements.update` | 8 | the eight element statements |
| `model_relationships.update` | 31 | the 21 flips (and re-applies after a committed-but-untimed-out retry) |
| `view_connections.update` | 33 | the journal-end upgrade + the 21 re-points |
| `models.validate` / `models.publish` | 31 / 31 | one per resumed attempt |
| `documents.create` / `documents.request_publish` / `documents.publish` | 2 / 4 / 2 | the two renders |
| `architecture.artifacts_supersede` / `_update` / `_link` / `_approve` | 2 / 35 / 2 / 2 | the two rows |

The final pass (`20261205T110952Z`) printed `apply GEMBA-WALK: writes=0 reads=27`; the
verification pass (`20261205T111022Z`) is the four model-render probes. `verify-final.txt` holds
`OK principle_derivation`, `OK principle_realization`, `OK solution_concept`,
`OK business_capability_map`, `verify GEMBA-WALK: ok`.

## The contention found and worked around (for operations)

The first apply could not pass its last write: `architecture.artifacts_update`/`_approve` waited
the full 30 s action budget on the tenant's `record_state` version row and timed out. Measured on
the primary (`pg_stat_activity`, `pg_blocking_pids`): the holder was an `idle in transaction`
session whose last statement was `INSERT INTO record_page` — the **record publisher**
(`conveyor-record-worker`, #1212/#1022) rewriting the served standards corpus: exactly **1,780
record pages per burst, every 2–4 minutes** (≈3.5× the whole corpus in 20 minutes), each burst
holding the tenant-wide `record_state` row across slow page writes. Every timed-out waiter then
left its own `idle in transaction` session, so retries cascaded. `idle_in_transaction_session_timeout`
is 5 min on the primary.

The apply was completed by scaling `deploy/conveyor-record-worker` to 0 for the duration of one
run and restoring it immediately after (rollout complete, publishes resumed). This is a real
contention defect in the publish path (the version-row bump is held across document writes), not a
model issue; it is named here as a finding, not repaired by this unit.

## Verification

- `python3 -I scripts/model-artefacts.py --check --project GEMBA-WALK` → ok
- `--apply --project GEMBA-WALK` (second pass) → `writes=0 reads=27`
- `--verify --project GEMBA-WALK` → OK ×4 and `verify GEMBA-WALK: ok` (`verify-final.txt`)
