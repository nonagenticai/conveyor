# Tranche 5 — the exit and the review that authorises tranche 6 (#958)

Recorded live on 2026-11-29. The lane is `issue/958-tranche-5`; the write transport was the
lane's own binary at `9a9e9eccd` over the ssh tunnel to the primary (the branch honours
`delegation_ref`; governance rows are written through it), and every read below is the
product's own projection of the live rows (`scripts/snapshot-live.sh`, snapshot
`9a9e9eccdd3b006568e7f6fd9aea743cc1babfe2`, live schema `114`). The deployed binary at the
time of the execution was `CONVEYOR_GIT_SHA 1fa381e343fc…` (image
`sha256:a4ab2e93…`); no deployed action was needed — every document on this lane is
row-backed, so compose and publish are database writes.

## The record, after the run

| Tranche | State | Evidence |
|---|---|---|
| 5 | **closed** (v4) | `review_at 2026-11-29T17:29:37Z`; authorised by the tranche-4 review `01a2241f-e3dd-7079-b4c6-40cbed252f8b` |
| 6 | **authorised** (v2) | `authorisation_review_id 01a2285b-00fa-78f9-890a-168e7d74ff24` |

The review gate: approval `01a2285a-df5f-76cf-8fd4-50be00568f50` (`tranches.review`,
approve; requester `01a1e607…` ≠ approver `01a1e8a7…`), decided as a **rule** decision under
the standing delegation `01a2021d-cca2-757c-bfc2-21bd4e4b6d85` — recorded, never claimed as a
human. The review row is `01a2285b-00fa-78f9-890a-168e7d74ff24` (`continue`, reviewed_by
`01a1e8a7…`, the delegation in its evidence). The published review document is
`01a2285b-0d6d-739d-8645-72236d0d73fb` (`tranche-review`, project P0, unit `tranche-5`,
published `2026-11-29T17:29:49Z`, version 1).

## The five members

| Member | Live state | Receipt |
|---|---|---|
| S06 | active (v9) | green — 16 checks |
| S08 | closed (v10) | green — 18 checks |
| S17 | active (v10) | green — 16 checks |
| T17 | active (v13) | green — 16 checks |
| T7 | closed (v12) | green — 18 checks |

S06 stays active by its own instrument; S08 and T7 close; S17 and T17 are **reopened** from a
closed-without-closure-review residue to their declared keep-active state (their packs say
`closes: false`), which is the repair their `closed_without_closure_review` cards named. Every
receipt is rendered at `9a9e9eccd` from `/tmp/tr58/live-post/data`, and
`check-tranche-exit.py --tranche 5` exits 0: *tranche 5 exit criteria hold: every member is
green and fresh*.

## The factory run

`rework-batch.py --tranche 5 --snapshot /tmp/tr58/live-pre/data --content-dir
docs/evidence/rework --journal docs/evidence/rework/batch/tranche-5-live.jsonl --publish`
— **520 acts** (S06 108, S08 114, S17 87, T17 89, T7 122), journal
`docs/evidence/rework/batch/tranche-5-live.jsonl`, summary
`{"blocked": 0, "green": 5, "red": 0}`. The two designed intermediate refusals are recorded,
not hidden: S08's `projects.close` named `project-registers`, `project-wbs` and
`statement-of-architecture-work` and T7's named the first two; the publisher composed them from
the rows and the second pass closed both.

Eighteen board cards were cleared, including both CODE findings — `v1-p102-2:T7` and
`v1-p57-1:T17` — every `std-togaf-architecture-artifact-*` card, the two
`closed_without_closure_review` cards, and the tranche-level `contract_missing`,
`wbs_absent`, `closure_outputs_undeclared` and `unpublished_declared_output` cards.

The publisher refused two **optional** (`mandatory: false`) categories on each member —
`statement-of-intent` (no contract row) and `waiver` (no waiver row), both `EMPTY_POINTER`,
twice for S08 and T7 because their closes re-ran the publisher — and no waiver was invented.
No refusal is a tranche-5 package, and none is mandatory.

The #846 staging artefacts are archived, not lost: `batch/tranche-5/S06.log` and
`S06-bodies/` were renamed to `S06-526.log` / `S06-bodies-526/` (the archived log's sha256 is
byte-identical to the file at `origin/main`, `14f34272…`), and the live run then wrote its own
`S06.log` and `S06-bodies/`.

## The audit

The live rework register (`scripts/rework_register.py` on the post snapshot) is
**0 packages for the five members** (from 52), programme-wide **309 → 244 open**. The zero is
the **publish-shaped derivation**: `rework_register.py` runs the audit's own fixpoint (audit →
`generate-standards.py` → audit), and the same fixpoint run by hand on the live snapshot gives
the same 244 / 0. A bare `audit-programme-conformance.py` given the committed
`docs/evidence/standards-findings.json` reports 363 / **54** on that snapshot, because that
file was generated at 13:30Z, before the live documents existed; `publish-data.sh` pass 1
re-pins it (and `docs/evidence/rework-register.json`, likewise still the 13:30Z copy), and the
tranche publish is a separate lane — the same limitation the tranche-4 receipt records. The
zero is reproducible from the fixpoint, never from the stale committed ledger. The two CODE
findings carry their receipts:

- `v1-p57-1` (T17) — `resolved_by` commit `2abde2108`, `crates/actions/tests/sop_ingestion.rs`
  23 passed: the intake is one run of the **published** `procedure.author` process.
- `v1-p102-2` (T7) — `resolved_by` commit `646a9b54f`, `crates/actions/tests/ops_toolkit.rs`
  9 passed at the full-suite gate `ded8e1dda`: the cluster verbs are the internal ops toolkit,
  `tools.call` injects the binding's namespace before validation, one `tool_call` row per call,
  an out-of-binding namespace is refused 403 with no row, and the direct `ops.pods` path
  answers 403 `internal_action` to a non-internal caller.

## What the execution fixed (all committed on the lane)

- the tranche-5 refinement cadence carried **no** WSJF inputs; it is seeded with the five
  members' four integers (live version 2 → 3) or the factory refuses every member;
- the review's evidence helper filtered risk evidence to the tranche's members, and the five
  own no `risk` row (S08 one issue, T7 one change) — the class is the **programme's** risk
  register, which is the store's own resolution rule; the helper now cites the 77 live risks
  and reports the members' own rows under `detail.risk.member_register`;
- the SoAW composer rendered the programme-wide contract list into five headings
  (475,667 bytes against the 262,144 compose cap); the rendered rows are bounded to the
  template's `item_limit` while validation keeps the full rows;
- the design pack's manifest re-pins `actions.json` after the new tool binding moved it.

## Reproduce

```
python3 scripts/check-tranche-exit.py --tranche 5 --snapshot /tmp/tr58/live-post/data \
  --evidence-dir docs/evidence/rework
python3 scripts/rework_register.py --snapshot /tmp/tr58/live-post/data --out /tmp/register.json
# the same fixpoint by hand (audit -> generate-standards -> audit), the publish's own order:
python3 scripts/audit-programme-conformance.py --snapshot /tmp/tr58/live-post/data --out /tmp/fix --report
python3 scripts/generate-standards.py --snapshot /tmp/tr58/live-post/data --outputs-dir /tmp/tr58/live-post/docs \
  --gaps /tmp/fix/conformance-gap-register.json --findings-out /tmp/fix/standards-findings.json
python3 scripts/audit-programme-conformance.py --snapshot /tmp/tr58/live-post/data \
  --findings docs/evidence/v1-conformance-findings.json --findings /tmp/fix/standards-findings.json \
  --deep-review docs/evidence/record-w3/deep-review-findings.json \
  --deep-review docs/evidence/record-w4/deep-review-findings.json \
  --deep-review docs/evidence/record-w5/deep-review-findings.json \
  --rework-out /tmp/fix/rework.json --out /tmp/fix --report
python3 scripts/verify-project.py --project <KEY> --snapshot /tmp/tr58/live-post/data   # each of the five
python3 scripts/audit-programme-conformance.py --snapshot /tmp/tr58/live-post/data \
  --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json \
  --deep-review docs/evidence/record-w3/deep-review-findings.json \
  --deep-review docs/evidence/record-w4/deep-review-findings.json \
  --deep-review docs/evidence/record-w5/deep-review-findings.json \
  --rework-check v1-p102-2:T7 --out /tmp/audit
```

Raw acts: `docs/evidence/tranche-review/tranche-5/` (the update, the compose and publish, the
approval request and decision, the review) with their inputs.
