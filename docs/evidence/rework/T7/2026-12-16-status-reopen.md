# T7 — status reconciled to the measured acceptance (2026-12-16)

Unit #2907, P1/P2/P3. The live row is `closed` only when P1 (the executable acceptance manifest
green on fresh evidence) and P2 (every published output's gate, commit, owner and body) pass;
otherwise the row is reopened or held open with the remaining gaps recorded.

## P1 — executable capability acceptance

- `acceptance/programme/T7.toml` now binds `T7-ops-gate` (`kind="command"`, in `gate_checks`):
  `python3 -I scripts/check-t7-ops-gate.py --self-test` → `t7-ops-gate: 3 clauses and 11 tests
  are mapped and bound`, exit 0. The script maps every clause of the declared T7 gate to named
  tests in `crates/actions/tests/{ops,ops_write,ops_host,destructive_gate}.rs` and
  `crates/api/tests/ops_incident.rs`, proves the registry declares `ops.incident`, `ops.triage`,
  `ops.mitigate`, `ops.postmortem`, `ops.resolve` and the four `effect = "destructive"` verbs
  (`ops.restart`, `ops.scale`, `ops.rollback`, `ops.flag_flip`), and checks the live-proof
  steps in `scripts/ops-live-proof.sh`.
- The Phase-G review delegation gap was repaired through the governed contract reissue chain
  (see `2026-12-16-review-repair.md`): delivery contract
  `01a27ff6-51d2-739e-a567-cbc31aab3464` (live v2) supersedes
  `01a23ac3-af34-78d0-8231-aa4c1307f33c`, approved by board decision
  `01a27ff6-90b7-7e05-9232-daa5dc11b148` under the published delegation
  `01a2757d-d272-74c5-ba5e-0c063c799f5b`; review `01a27ff7-cf06-7977-a57b-f2817604d413`
  (compliant) cites that published delegation.
- Fresh live snapshot after the repair and the reopen (deployed pod binary, `git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T17:09:45Z):
  `python3 scripts/verify-project.py --project T7 --snapshot docs/design/data --evidence-dir
  docs/evidence/rework` → **red, 19 checks, 3 failures** (`docs/evidence/rework/T7.json`):
  `T7-ops-gate` passes (exit 0, 3 clauses and 11 tests mapped and bound), and the two
  newly-due active-only conformance checks fail after the reopen:
  - `T7-artefact-standard` (P1) — `1 mandatory artefact package(s) open: std-safe-epic-t7:T7`:
    every in-flight project owes an epic (§8.2, #1950) and T7 has no published epic document;
    this package is not due while the project is closed and became due when the row was
    reopened.
  - `T7-rework` (P1) — `2 unresolved P0/P1 package(s): std-safe-epic-t7:T7 (P1),
    seed_live_drift:T7 (P1)`: `seed_live_drift:T7` records `seed status 'closed' != live status
    'active'`; the seed register is a shared input outside this unit, so the drift is recorded
    rather than edited.
  - `gate` (P0) — aggregates the two red gate checks.

## P2 — output provenance (red, shared mechanism pending)

- 36 T7 outputs in the published index (`docs/design/docs/outputs.js`): 36 carry a recorded gate
  and owner `georgiedekker`; 0 render `Gate unrecorded`; 0 placeholder/TODO bodies; 0 thin
  bodies (the two 62-word pages are rendered-SVG figures, not placeholders).
- All 36 carry `provenance.commit = null` (pages show
  `data-provenance-commit="unrecorded"`) pending the shared output-provenance mechanism
  (#2918 / batch branch); 13 of 36 titles are retrospective bulk authoring (2026-11-27/29).
- `node docs/design/scripts/check-outputs.cjs` → `2169 page(s) and the index agree`, exit 0.

## P3 — live status (reopened, read-back verified)

Before the action the live row was `closed` at version 15 (`meta.viability = "rework"`).
Because P2 does not pass, `projects.reopen` was invoked through `scripts/programme-record.py`
with the reason, decision reference `01a2757d-d272-74c5-ba5e-0c063c799f5b`, cost and scope
recorded on `meta`; it exited 0 and read the row back:

- `status`: `active` (version 16, previously `closed` at version 15)
- `meta.reopen_reason`: the measured P2 gap (36 T7 outputs carry `provenance.commit=null`;
  13 retrospective outputs) with the P1 capability check and review repair noted
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2907); no scope or delivery change`
- `meta.reopen_scope`: the `T7-ops-gate` capability check and the re-issued live delivery
  contract/review stand; output commit provenance and retrospective bulk authoring remain

The write is stored at `2026-12-16-status-reopen.json`; the read-back is stored at
`2026-12-16-projects-get.json`.
