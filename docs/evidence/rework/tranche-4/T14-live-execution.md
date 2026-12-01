# T14 — the live execution of the v4 artefact set (slice of #854)

The rehearsal (`T14-v4-readiness.md`) was restore-side. This is the **live** run: same pack, same
sequence, against the deployed record through the pod's own binary. It minted its own ids; the
restore ids in the readiness doc are not these.

## Deployed identity

| Field | Value |
|---|---|
| Image | `ghcr.io/nonagenticai/conveyor:latest@sha256:e80061ebf67ff8e53426cfe72a3f752747b25bf5b58b1a73ad4c32cd19ac36b9` |
| `CONVEYOR_GIT_SHA` | `9ef678e0f5da0c23f0b6abb3dffb1d67b474913b` (descends from the v4 merge `232c0339d`) |
| Pre-write dump | `/tmp/conveyor-pre-t14-20261128T1917Z.dump`, 15.7 MB, sha256 `7982a0aa1cc373e3d8a5868da6fb7574926c718943e2e333ac6953849114bc85` |

## The run (2026-11-28, 19:19–19:37Z)

Transports: the deployed pod's binary, both directly (`ssh → kubectl exec deploy/conveyor`) and
copied to strato for `snapshot` (`/tmp/conveyor-pod-new` read against the primary on
`127.0.0.1:5432`; the `--database-url` argument is dropped by the shim). No branch binary was ever
pointed at the primary.

| Step | Result |
|---|---|
| Factory run 1 | **139 acts**; `projects.close` refused `409 … mandatory artefacts (missing: project-registers, project-wbs)` — the designed intermediate state |
| Body publisher | **5 applied** (change-control, delivery-contract, project-baseline, project-registers, project-wbs); **3 refused `EMPTY_POINTER`** (compliance-review on the empty Waivers heading, statement-of-intent with no contract row, waiver with no row); 10 authored and 1 stale (the authored SoAW) left in place |
| Factory run 2 | **11 acts**; `projects.close ok` — T14 closed at **version 15** |

No waiver was invented. The closure's `scientific_processor` clause remains **open item 1**, as the
live 2026-11-27 closure review records it.

## Live documents (25 published for T14 after the run)

| Category | Document id |
|---|---|
| user-stories / acceptance-criteria / definition-of-ready / definition-of-done | `01a2239e-0b66-7310-8600-9747c653b49d` / `01a2239e-33de-77be-a5f2-3dacd1fedd8e` / `01a2239e-5b5c-74a6-af74-5766cfa17341` / `01a2239e-8015-70eb-94b2-58792a71a9b6` |
| inception-analysis / architecture-analysis / architecture-design | `01a1ee39-76f7-7594-9bb1-7eae815558ad` / `01a2239e-d1a6-74f4-9f48-88406a6f65ae` / `01a1ee39-807e-71ba-949d-51617afd49e6` |
| statement-of-architecture-work / architecture-artifact | `01a2239f-1ffa-7127-b801-b678f7bb5b36` / `01a2239d-e4ed-75dd-aa66-ba9fcd614394` |
| project-brief / evidence | `01a223a0-d61f-7738-bd7f-3c9891ff25b0` / `01a223a0-f6aa-765e-b734-7c274cb3f059` |
| closure-review (retrospective) | `01a223a0-ae4b-7140-9d46-346e4d071d1b` (the 2026-11-27 review `01a21ca3…` stays published) |
| change-control / delivery-contract / project-baseline / project-registers / project-wbs | `01a223a6-7c3a-7587-a26f-bc0ccd1c69eb` / `01a223a6-8e2d-7637-bff4-59a3f89ec10d` / `01a223a6-a119-74ed-a411-b29f278d23be` / `01a223a6-b55d-776a-9262-91854ea3fcc8` / `01a223a6-c852-7442-836d-69507dcd992c` |

Record rows: scope baseline `01a223a0-5853-792f-9e03-8f713960a806` (approved by
`01a1e8a7…`, taken by `01a1e607…`), Statement of Architecture Work
`01a2239b-652b-76c8-bfbc-c75eed25c9fd`, delivery contract
`01a2239f-6915-717e-9a8e-37d19014feed` with
Board decision `01a2239b-7489-78c6-9939-07b4263864a5`, Phase-G review
`01a223a1-31bc-7792-8cb2-b6e6f29ee4df` at level `consistent` citing delegation
`01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.

## Proof at the live head

| Claim | Command | Result |
|---|---|---|
| Receipt | `verify-project.py --project T14 --snapshot /tmp/t14-live/post2/data` | **green — 16 checks, 0 failures** (exit 0); snapshot `git_sha 3002465df…`, `generated_at 2026-11-28T19:34:24Z` |
| Content | `rework-content-check.py … --wsjf 10,9,10,8 --closes true` | exit 0 — "T14 content is consistent with the facts" |
| Audit | fixpoint at the post snapshot with **regenerated** findings (`audit → generate-standards.py → audit`, `--out /tmp/t14-live/*`) | **0 T14 packages** (from 14); programme-wide **614**. The committed `standards-findings.json` still carries the 11 pre-run rows; the tranche publish re-pins it (slice D), so the zero becomes reproducible from the committed instruments only at that publish |
| Docs | `build-docs.py --check`, `check-docs.cjs`, `check-data.cjs`, `check-standards.cjs` | all exit 0 |
| Record | `promote-record.py --check` | exit 0 |

Pre-state (same instruments, before the writes): T14 closed v13, 1 published document, exactly the
14 packages the readiness doc names; tranche 4 `authorised`, tranche 5 `planned`.

## Limits and deferred acts

- **Three `EMPTY_POINTER` refusals are standards defects, not T14 gaps**: the compliance-review
  template requires a `Waivers` row, statement-of-intent requires a contract *document* row, and
  waiver requires a waiver. The live record has none by decision; `generate-standards` reports no
  T14 finding for them and the audit is clean. Fixing the template is not this lane.
- **`publish-artefact-bodies.py --dry-run` has a defect** on stale rows (`KeyError: '_summary'`,
  later a missing `_summary` guard); `--apply` is the proven path and was used. Not fixed here.
- **The committed public pack is not regenerated by this run.** `publish-data.sh` publishes the
  whole tranche's pack and belongs to the zero state before the tranche review (slice D).
- **Promotion-journal entries** for these acts are deferred to the review slice (slice D); the live
  acts here are evidenced by the factory transcript, the publisher journal
  (`/tmp/t14-live/publish-replay.jsonl`) and the receipt.

## Audit reconciliation (2026-11-28T20:33Z)

An independent read-only audit on #854 returned **NO on one gate** and two secondary discrepancies;
all three are accepted here:

- **The zero was derived from regenerated findings that were not committed.** The committed
  `docs/evidence/standards-findings.json` still carries 11 T14 rows with `resolved_by: null`, so a
  reader running the committed instruments derives 11 packages, not zero. The claim above now names
  the instrument state; the tranche publish (`publish-data.sh` + `publish-standards.sh`, slice D)
  re-pins the ledger against the live record and makes the zero reproducible.
- **The contract id named the Statement of Architecture Work.** It was `01a2239b-652b`; the
  delivery contract is `01a2239f-6915-717e-9a8e-37d19014feed`. Corrected above.
- **The verifier accepted any live contract as the delivery contract.** `check_contract`
  (`scripts/verify-project.py`) now filters `kind = delivery_contract` (the kind is
  manifest-overridable); re-running the ten members' receipts with the filter keeps them green and
  names the true contract ids.
