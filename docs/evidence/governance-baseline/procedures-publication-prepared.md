---
document: evidence/governance-baseline/procedures-publication-prepared
version: 1
status: pending
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_project: T9, T17
rationale: prepared evidence for publishing the four governance procedure drafts PR-ARCH-11…PR-ARCH-14 through the governed T17 authoring route and human review gate; status pending — no procedure row is published by this evidence.
---

# Governance procedures publication — prepared evidence (pending)

**Status: pending — nothing is published by this evidence.** This file prepares the governed
publication of the four governance procedure drafts
`PR-ARCH-11…PR-ARCH-14` in
[`../../plans/procedures/architecture-and-pm-procedures.md`](../../plans/procedures/architecture-and-pm-procedures.md)
(version 2). It records the route, the gate and the prepared steps; it records no procedure row,
no approval row and no published release.

| Field | Value |
|---|---|
| Subject procedures | `PR-ARCH-11` compliance review; `PR-ARCH-12` waiver and PDCA review calendar; `PR-ARCH-13` phase advance; `PR-ARCH-14` Board lifecycle |
| Source document | `docs/plans/procedures/architecture-and-pm-procedures.md` (status `draft`, version 2) |
| Route | T17 authoring route (`docs/SPEC_V2.md` §5.7): `authoring.intake` → `authoring.draft` → `authoring.review` → `approvals.request` → `approvals.decide` → `authoring.publish` |
| Owning publish action | `authoring.publish` delegates to `procedures.publish` in one transaction; it writes no target table itself |
| Human review gate | T17 human review gate: `authoring.review` and the owning procedure review `procedures.review_source`; the tenant-configurable default is a human reviewer; an unreviewed draft refuses `draft_not_reviewed` |
| Read-back | `procedures.get` / `procedures.list` |
| Trigger | conveyor#3153 Part P1 (`docs/plans/architecture/preliminary/governance-baseline.md` §2, §7) |

## 1. Why the T17 authoring route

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

## 2. Prepared steps (not executed)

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
   record the receipt (procedure id, version, source pack) in this evidence file's completion
   row.

## 3. Status and what is not claimed

- **Pending.** No procedure row exists for `PR-ARCH-11…PR-ARCH-14`; no `authoring.*` call has
  been made; no human review approval is recorded; no `procedures.publish` release exists.
- **The governed route requires an owner/Board act.** The human review gate and publication are
  owner/Board-signed through the governed path (`conveyor-gate-approval` /
  `architecture-board-operation`); a session prepares the evidence and never records the
  approval or the publication itself.
- **Not a callable claim.** `authoring.intake`, `authoring.draft`, `authoring.review`,
  `authoring.publish`, `approvals.request`, `approvals.decide`, `procedures.validate`,
  `procedures.review_source`, `procedures.publish`, `procedures.get` and `procedures.list`
  resolve in `docs/design/data/actions.json`; preparation is not a claim that any call ran.
- **Completion row (to fill on the live act).**

  | Procedure | Published version | Release receipt | Read-back | Status |
  |---|---|---|---|---|
  | PR-ARCH-11 | — | — | — | pending |
  | PR-ARCH-12 | — | — | — | pending |
  | PR-ARCH-13 | — | — | — | pending |
  | PR-ARCH-14 | — | — | — | pending |
