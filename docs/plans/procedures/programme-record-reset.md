---
document: procedure-programme-record-reset
title: Procedure — the 2026-12-25 programme record reset (Phase R unit U2)
version: 1
status: active
owner: programme-manager
review_date: 2027-01-15
category: programme-governance
programme: conveyor buildout
---

# Procedure — the 2026-12-25 programme record reset (U2)

The owner-recorded 2026-12-25 remediation decision (`docs/plans/programme-remediation-2026-12-25.md`,
R3–R6) resets the `conveyor buildout` record to what is proven. This procedure executes it through
governed actions only, using `scripts/programme-record-reset.py`. Nothing here writes SQL and no
step invents an owner approval: the decision document is the `decision_ref` every act carries, and
the `tranche.reopen` / `change` gates are opened as requests and decided by a distinct approver.

## State measured 2026-12-26 (before the run)

- The deployed service does **not** register `tranches.reopen` (live `actions.describe` → 404 `no
  action "tranches.reopen" is registered`; `actions.list` 1,387 actions without it). The action is
  carried by PR **#3780** (branch `issue/3330-rework-pin-refresh`, issue #3728), which is open and
  blocked on pending CI. The 2026-12-25 decision record is on the same branch.
- Snapshot `/design/data/msp.json` (`generated_at` 2026-12-24T15:24:35Z) and `/design/data/programme.json`
  (`generated_at` 2026-12-26T08:06:21Z): 18 tranches (16 `closed`, 2 `authorised`), 10 closed
  projects, 71 accepted WBS nodes (11 weak-evidence), 9 orphan phase nodes, 2 membership
  disagreements (BLOG-PROGRAMME ↔ CODING-DRILL), 2 start-card probe rows.
- The dry-run plan is committed at `docs/evidence/programme-record-reset/2026-12-26-dry-run.json`
  and matches the measured counts: 18 tranches, 10 projects, 11 WBS nodes, 9 orphan phases, 2
  membership fixes, 2 probe rows, 16 reconstructed reviews.

## Preconditions

1. **PR #3780 is merged and deployed.** Confirm the served surface carries the action:
   ```bash
   python3 scripts/programme-record.py --check --action actions.list --input '{}' \
     | python3 -c 'import json,sys; print("tranches.reopen" in {a["name"] for a in json.load(sys.stdin)["actions"]})'
   # must print True; the runner preflights the same list and refuses --apply when it is False
   ```
   `served-spec.lock.json` on the deployment SHA carries `POST /api/actions/tranches.reopen/invocations`.
2. **A fresh snapshot directory** built read-only from the live database (or the served snapshot):
   ```bash
   export SNAPSHOT_DATABASE_URL=...        # read-only URL for the primary (never committed)
   export PROGRAMME_RECORD_BIN=...         # the deployed branch binary
   scripts/snapshot-live.sh /tmp/u2-snapshot   # writes data/ (msp.json, programme.json, ...)
   ```
   The runner reads `msp.json` (required) and `programme.json` (project rows) from `--snapshot DIR`.
3. **The 2026-12-25 decision record is published as a `decision` document** in the engine — this
   is the `decision_ref` every reset act carries and the recorded **freeze**: the record stays
   frozen from the reset until the Phase A re-baseline (A4) is accepted, and tranche 0 stays
   `planned` until then. Publish it through `documents.compose` (category `decision`, body = the
   decision record) and `documents.publish` (a `documents.publish` approval gate, approved by the
   approver), then read back the document id:
   ```bash
   python3 scripts/programme-record.py --action documents.compose \
     --input '{"title":"Programme remediation decision — 2026-12-25","category":"decision","body":"<the record>"}' \
     --evidence docs/plans/programme-remediation-2026-12-25.md --quiet
   python3 scripts/programme-record.py --action documents.publish \
     --input '{"id":"<document id>","publish":true}' --if-match 1 \
     --evidence docs/plans/programme-remediation-2026-12-25.md --quiet
   export DECISION_REF=<document id>       # a UUID: validated as an active published decision
   export EVIDENCE=/tmp/u2-reset-evidence.txt
   ```
   The runner refuses `--apply` when `--decision-ref` is not an active published `decision`
   document.

## Dry run

```bash
python3 scripts/programme-record-reset.py --snapshot /tmp/u2-snapshot --dry-run \
  --json /tmp/u2-plan.json
```

The plan names every target row: 18 tranches → `planned` (tranche 0 stays `planned`, never
authorised here), the 10 closed projects to reopen (T15 is excluded — it is active and clears the
nine gates), the 11 accepted weak-evidence WBS nodes (4 PLATFORM narrative-evidence work packages,
6 `/tmp`-evidence deliverables, 1 P0 bare-UUID deliverable), the 9 orphan phase nodes to cancel,
the 2 membership swaps (BLOG-PROGRAMME → tranche 15, CODING-DRILL → tranche 14), the 2 probe rows
reporting blocked, and the 16 reconstructed tranche reviews kept as history. A dry run invokes no
write; its `preflight.registry.tranches.reopen` names whether the surface is live.

## Request the gates (a distinct approver decides)

```bash
python3 scripts/programme-record-reset.py --snapshot /tmp/u2-snapshot --request-gates \
  --decision-ref "$DECISION_REF" --evidence "$EVIDENCE" --json /tmp/u2-gates.json
```

This opens, and only opens, the pending gates the acts need:

- one `tranche.reopen` gate per closed/authorised tranche (target = the tranche id);
- one `changes.request` change gate per WBS project that holds an approved scope baseline
  (PLATFORM, T7, T16, P0) — the `wbs.update` change guard requires an approved `change` gate whose
  change row names that baseline.

Each tranche gate is opened through the `approvals.request` contract with a **literal** target:
`{gate: "tranche.reopen", kind: "gate", target: "<tranche id>", description}` — no `action` and no
`input`. `tranches.reopen` declares no `approval_target`, so the engine refuses a gate opened for
it (`422`: `action != gate`, and `resolve_request_target` refuses an action that declares no
approval target); the gate is matched by `meta.target` = the tranche id. The harness stub mirrors
that validation (RESET.7), so a payload carrying `action` fails offline.

A distinct approver decides each gate (`approvals.decide` or the console). The reset never decides
its own gate; `--request-gates` skips gates that are already approved or pending.

## Apply

```bash
python3 scripts/programme-record-reset.py --snapshot /tmp/u2-snapshot --apply \
  --decision-ref "$DECISION_REF" --evidence "$EVIDENCE" --json /tmp/u2-apply.json
```

The runner preflights first and refuses with **zero writes** when `tranches.reopen` is not in the
registry, when the decision reference is invalid, or when any required `tranche.reopen` / approved
`change` gate is missing. Every act goes through `scripts/programme-record.py` with a read-back:
`tranches.reopen` (state `planned`, authorisation fields cleared, `decision_ref` recorded),
`projects.programme_meta` (`viability = rework` where absent, version-guarded) then
`projects.reopen`, `wbs.update` (accepted → `open` with the project's `change_id`; orphan phases →
`cancelled`), and `programmes.project_assign` (the tranche membership swap, keeping the stream).
It is resumable: a second `--apply` skips every completed act and invokes no write.

The two probe rows (`PROCESS-FLOW-PROBE-2026-12-24`, `OPENPLANNER-V2-DEMO-PACKAGE-ASSE`) are
reported **blocked** and never forced: `projects.archive` accepts only `closed` projects, and an
active non-programme row cannot pass the closure gate. That engine surface gap is routed to the A4
re-baseline disposition, not worked around.

## Regenerate the ledgers after the reset

From a fresh snapshot of the reset record (`scripts/snapshot-live.sh`):

```bash
python3 scripts/build-programme-progress.py --snapshot <dir/data> --outputs-dir <dir/docs> \
  --out docs/plans/PROGRAMME-PROGRESS.md
python3 scripts/verify-claims.py --check          # claims ledger regenerated from live evidence
python3 scripts/closure-open-items.py --check     # closure carrier ledger
python3 scripts/verify-project.py --snapshot <dir/data>   # the nine-gate verdicts, reset record
python3 scripts/audit-programme-conformance.py --snapshot <dir/data> --strict --fail-on P0,P1
```

Record the freeze: the reset result JSON (`/tmp/u2-apply.json`) and the regenerated ledgers are the
reset receipt; tranche 0 is left `planned`. It is re-authorised only after the Phase A re-baseline
(A4) is accepted, through `tranches.reopen` with `to_state: authorised` on the genesis tranche
under its approved `tranche.reopen` gate (and the tranche-exit gate wired into `tranches.review`).

## Recorded gaps and out of scope

- **Reconstructed reviews (R4).** The 16 tranche reviews recorded 2026-12-21 for tranches 0–13 have
  no void/supersede action in the engine. They are kept as history, never deleted; the plan names
  them (`reviews_void`) and the decision document is their recorded supersession. Each tranche
  gets a real review when its remediation completes (`tranches.review`): the engine counts only
  the reviews since the tranche's current authorisation (`authorised_at`), so an earlier one does
  not stand in the way of the new one. The review needs a gate requested after that authorisation
  and after the tranche's last reopening; an older `tranches.review` gate is refused (`tranche_review_approval_stale`).
- **Probe rows.** `projects.archive` accepts only `closed` projects; archiving the two active
  non-programme rows needs an engine route or an owner disposition (A4).
- **Membership stream.** `programmes.project_assign` keeps each project's existing stream (BLOG);
  only the tranche membership is swapped to match the project row and ADR 0035.
- **Owner acts (U5)** are not part of this reset: the conformance-baseline acceptance (#3731, in
  PR #3780), the 16 A1 §3 owner confirmations (`docs/plans/owner-direction-register-2026-12-26.md`),
  and ADR 0043's 5 open owner decisions (PR #3804).
