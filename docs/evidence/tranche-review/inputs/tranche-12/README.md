# Tranche-12 review inputs (#1046)

The review that closes tranche 12 and authorises tranche 13. Its evidence must come from the
**same snapshot** as the exit it consumes — never from memory, never hand-typed ids. This
directory holds the one piece that can be built before the gate opens: `evidence.py`, the
deriver adapted from `../tr5/evidence.py` (same validated classes and strictness; tranche and
members are parameters).

## Fixed values (from #1046 and the tranche-review precedent)

| Field | Value |
|---|---|
| Tranche 12 | `01a1e9e1-3c15-7bd6-9249-1327c195635d` |
| Tranche 13 | authorisation target; id read from the snapshot |
| Member | `T15` |
| P0 project | `01a1dcb8-d24b-76de-b901-56fd56e001bc` |
| Delegation | `01a2021d-cca2-757c-bfc2-21bd4e4b6d85` |
| Requester | `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` |
| Approver (distinct) | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` |

## Run order

1. **Snapshot** at the deployed head, read-only, **stamped with the receipts' sha** (the exit's
   `snapshot_sha` / the tranche-12 receipts' `snapshot.git_sha`), never this worktree's HEAD: a
   receipt is fresh only when its `snapshot.git_sha` equals the snapshot manifest's `git_sha`, and
   `scripts/snapshot-live.sh` stamps `git rev-parse HEAD` of the tree it runs from — run it from a
   checkout at that sha or pass an explicit `--git-sha` to the prod shim's `snapshot`.
2. **Exit**: `python3 scripts/check-tranche-exit.py --tranche 12 --snapshot <snap>/data
   --json-out <snap>/exit.json` → exit 0.
3. **Audit**: `python3 scripts/audit-programme-conformance.py --snapshot <snap>/data --report
   --out <work>/audit` → `<work>/audit/conformance-gap-register.json` (`--report` exits 0
   regardless of gaps; `--strict` is the failing path, and `--out` must never be
   `docs/evidence`).
4. **Run the act**:
   `BIN=<record shim> SNAP=<snap>/data EXIT=<snap>/exit.json OUT=<snap>/review.json
   ./run-review.sh`.
   It derives the evidence (`evidence.py --tranche 12 --members T15 --exit … --audit …`,
   refusing a stale exit, a wrong tranche, a non-ready exit, an open member package or an empty
   class), then runs `approvals.request` → `approvals.decide` → `tranches.review` → the
   `tranches.list` / `tranches.review_list` read-back → `documents.compose` →
   `documents.publish` (If-Match) → `documents.get`. `DRY=1` prints every payload and invokes
   nothing; `KEEP=1` keeps the act inputs/results for `docs/evidence/tranche-review/tranche-12/`.
5. **Receipt**: `docs/evidence/tranche-review/tranche-12.md`, tr9's shape, every id from `OUT`.
   Commit, push, one PR `Closes #1046`.

`selftest.py` proves the deriver's guards and the runner's dry path on a synthetic fixture;
`compose_body.py` builds the document payload from the evidence and the read-back and refuses a
missing standard heading. Nothing here derives from a stale receipt.
