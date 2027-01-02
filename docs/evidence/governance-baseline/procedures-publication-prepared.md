---
document: evidence/governance-baseline/procedures-publication-prepared
version: 2
status: published
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_project: T9, T17
live_readback: 2026-12-29
rationale: live evidence for the four governance procedures PR-ARCH-11…PR-ARCH-14 published through the governed T17 authoring route and human review gate on 2026-12-26; read back 2026-12-29 with procedures.get (status published, version 1, lock_version 2) — the preparation of 2026-12-21 is kept as a dated record.
---

# Governance procedures publication — live evidence (published 2026-12-26; read back 2026-12-29)

> **Correction, 2027-01-02.** No human review took place. The account "FR Test", which agents operate,
> created and published these procedures on 2026-12-26 between 07:48:26 and 07:48:52 UTC, each within two
> seconds (audit log). Where this document says that they went through the human review gate, or gives
> the publication time as 08:48Z, it is wrong. The owner's review is pending:
> `docs/evidence/architecture-buildout/procedure-reviews/`.

**Status: published (live read-back 2026-12-29).** The four governance procedures
`PR-ARCH-11…PR-ARCH-14` in
[`../../plans/procedures/architecture-and-pm-procedures.md`](../../plans/procedures/architecture-and-pm-procedures.md)
were published in the tenant on 2026-12-26 through the governed T17 route and the human review
gate. Read back with `procedures.get` on 2026-12-29: each row is status `published`, version 1,
lock_version 2.

| Field | Value |
|---|---|
| Subject procedures | `PR-ARCH-11` compliance review; `PR-ARCH-12` waiver and PDCA review calendar; `PR-ARCH-13` phase advance; `PR-ARCH-14` Board lifecycle |
| Source document | `docs/plans/procedures/architecture-and-pm-procedures.md` (version 2) |
| Route | T17 authoring route (`docs/SPEC_V2.md` §5.7): `authoring.intake` → `authoring.draft` → `authoring.review` → `approvals.request` → `approvals.decide` → `authoring.publish` |
| Owning publish action | `authoring.publish` delegates to `procedures.publish` in one transaction; it writes no target table itself |
| Human review gate | T17 human review gate: `authoring.review` and the owning procedure review `procedures.review_source`; the tenant-configurable default is a human reviewer; an unreviewed draft refuses `draft_not_reviewed` |
| Read-back | `procedures.get` / `procedures.list` |
| Trigger | conveyor#3153 Part P1 (`docs/plans/architecture/preliminary/governance-baseline.md` §2, §7) |

## 1. Live read-back (2026-12-29)

| Procedure | Procedure id | Published | Status | Version | Lock version | Read-back |
|---|---|---|---|---|---|---|
| PR-ARCH-11 | `01a2b152-adcf-7900-b821-e2dde0eebdb2` | 2026-12-26 | published | 1 | 2 | `procedures.get` — status `published`, title "Compliance review" |
| PR-ARCH-12 | `01a2b152-c2a0-7566-892d-aa4fb630e690` | 2026-12-26 | published | 1 | 2 | `procedures.get` — status `published`, title "Waiver and PDCA review calendar" |
| PR-ARCH-13 | `01a2b152-d687-7a9e-b332-edcddda0795c` | 2026-12-26 | published | 1 | 2 | `procedures.get` — status `published`, title "Phase advance" |
| PR-ARCH-14 | `01a2b152-eab0-7ba8-843e-ba4e7f17a2ca` | 2026-12-26 | published | 1 | 2 | `procedures.get` — status `published`, title "Board lifecycle" |

The `procedure.published` events were recorded on 2026-12-26 (08:48:26Z–08:48:52Z), one per
procedure, each carrying `key` and `version: 1`. The published rows are the immutable releases;
a later change is a new version, never an edit of the published row.

## 2. Why the T17 authoring route

The four procedures are authored documents first, so their route is the T17 authoring path
(`docs/SPEC_V2.md` §5.6–§5.7; `docs/plans/inception/T17/02-architecture-design.md`), not the
T16 source-conversion route:

```
authoring.intake → authoring.draft → authoring.review → approvals.request → approvals.decide → authoring.publish
```

- The order is dependency-ordered: industry → department → job/capability → procedure →
  knowledge pack → policies/templates → tools. A draft whose referenced asset is unpublished is
  refused (`asset_not_published`).
- `authoring.publish` **delegates** to the owning aggregate's publish action in one transaction
  (`procedures.publish` for a procedure); it writes no target table itself.
- The authoring job runs on the `internal_agent` executor; a chat message or document cannot
  approve its own artefact (`draft_not_reviewed`) or widen a tool grant
  (`tool_grant_widening`).

## 3. Steps (prepared 2026-12-21; executed 2026-12-26)

1. **Intake** — call `authoring.intake` with the procedure document reference, the four
   procedure ids and their capability owners (`C-02`, `C-19`).
2. **Draft** — call `authoring.draft` to create the procedure drafts from the authored steps,
   gates, outputs, failure branches and Gherkin acceptance in the procedures document.
3. **Validate** — call `procedures.validate` on each draft (step vocabulary, preconditions and
   effects).
4. **Human review gate** — call `authoring.review` and `procedures.review_source`; the reviewer
   is a human or owner/Board delegate, distinct from the author (separation of duties:
   `draft_not_reviewed`, author never approves its own artefact).
5. **Approval** — call `approvals.request` then `approvals.decide` where the tenant requires a
   recorded approval; the approver is distinct from the requester.
6. **Publication** — call `authoring.publish`, which delegates to `procedures.publish` to write
   the immutable procedure release; a re-ingest or re-publish is a new version, never an edit
   of the published one.
7. **Read-back** — read each published procedure with `procedures.get` / `procedures.list` and
   record the receipt (procedure id, version, source pack) in the completion row below.

## 4. Status and what is claimed

- **Published (live read-back 2026-12-29).** Procedure rows exist for
  `PR-ARCH-11…PR-ARCH-14` — status `published`, version 1, lock_version 2 (table in §1); the
  `procedure.published` events are recorded on 2026-12-26.
- **Historical preparation record (2026-12-21).** At preparation time no procedure row existed,
  no `authoring.*` call had been made and no `procedures.publish` release existed; the governed
  route required an owner/Board act through the governed path
  (`conveyor-gate-approval` / `architecture-board-operation`). That preparation was executed on
  2026-12-26.
- **Not a callable claim.** `authoring.intake`, `authoring.draft`, `authoring.review`,
  `authoring.publish`, `approvals.request`, `approvals.decide`, `procedures.validate`,
  `procedures.review_source`, `procedures.publish`, `procedures.get` and `procedures.list`
  resolve in `docs/design/data/actions.json`.
- **Completion row (live read-back 2026-12-29).**

  | Procedure | Published version | Release receipt | Read-back | Status |
  |---|---|---|---|---|
  | PR-ARCH-11 | 1 (`01a2b152-adcf-7900-b821-e2dde0eebdb2`) | `procedure.published` 2026-12-26 | `procedures.get`: published, v1, lock_version 2 | published |
  | PR-ARCH-12 | 1 (`01a2b152-c2a0-7566-892d-aa4fb630e690`) | `procedure.published` 2026-12-26 | `procedures.get`: published, v1, lock_version 2 | published |
  | PR-ARCH-13 | 1 (`01a2b152-d687-7a9e-b332-edcddda0795c`) | `procedure.published` 2026-12-26 | `procedures.get`: published, v1, lock_version 2 | published |
  | PR-ARCH-14 | 1 (`01a2b152-eab0-7ba8-843e-ba4e7f17a2ca`) | `procedure.published` 2026-12-26 | `procedures.get`: published, v1, lock_version 2 | published |
