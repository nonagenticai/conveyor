---
document: evidence/architecture-preliminary/rcda-procedures-publication-prepared
version: 1
status: pending
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_project: T9, T17
rationale: prepared evidence for publishing the two RCDA procedure drafts PR-ARCH-09 and PR-ARCH-10 through the governed T17 authoring route and human review gate; status pending — no procedure row is published by this evidence.
---

# RCDA procedures publication — prepared evidence (pending)

**Status: pending — nothing is published by this evidence.** This file prepares the governed
publication of the two RCDA procedure drafts `PR-ARCH-09` (RCDA decision cycle) and `PR-ARCH-10`
(architecture runway) in
[`../../plans/procedures/architecture-and-pm-procedures.md`](../../plans/procedures/architecture-and-pm-procedures.md)
(status `draft`, version 2), grounded in the adopted RCDA practice
([`../../plans/architecture/preliminary/rcda-practice.md`](../../plans/architecture/preliminary/rcda-practice.md)
§2). It records the route, the human review gate and the prepared steps; it records no procedure
row, no approval row and no published release in the tenant.

| Field | Value |
|---|---|
| Subject procedures | `PR-ARCH-09` RCDA decision cycle; `PR-ARCH-10` architecture runway |
| Source document | `docs/plans/procedures/architecture-and-pm-procedures.md` (status `draft`, version 2) |
| Owning capabilities | `C-02 Enterprise architecture design (ADM)`, `C-19 Architecture governance and compliance` |
| Route | T17 authoring route (`docs/SPEC_V2.md` §5.6–§5.7): `authoring.intake` → `authoring.draft` → `procedures.validate` → `authoring.review` / `procedures.review_source` (human review gate) → `approvals.request` → `approvals.decide` → `authoring.publish` → `procedures.publish` → `procedures.get` / `procedures.list` |
| Owning publish action | `authoring.publish` delegates to `procedures.publish` in one transaction; it writes no target table itself |
| Human review gate | T17 human review gate: `authoring.review` and the owning procedure review `procedures.review_source`; the tenant-configurable default is a human reviewer; an unreviewed draft refuses `draft_not_reviewed` |
| Read-back | `procedures.get` / `procedures.list` |
| Trigger | conveyor#3155 Part P1 (`docs/plans/architecture/preliminary/rcda-practice.md` §2, §4) |

## 1. Why the T17 authoring route

The two procedures are authored documents first, so their route is the T17 authoring path
(`docs/SPEC_V2.md` §5.6–§5.7; `docs/plans/inception/T17/02-architecture-design.md`), not the
T16 source-conversion route:

```
authoring.intake → authoring.draft → procedures.validate → authoring.review / procedures.review_source → approvals.request → approvals.decide → authoring.publish → procedures.publish → procedures.get / procedures.list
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

1. **Intake** — call `authoring.intake` with the procedure document reference, the two procedure
   ids `PR-ARCH-09` and `PR-ARCH-10` and their capability owners (`C-02`, `C-19`).
2. **Draft** — call `authoring.draft` to create the procedure drafts from the authored numbered
   steps, gates, outputs, failure branches and Gherkin acceptance in the procedures document.
3. **Validate** — call `procedures.validate` on each draft (step vocabulary, preconditions and
   effects).
4. **Human review gate** — call `authoring.review` and `procedures.review_source`; the reviewer
   is a human or owner/Board delegate, distinct from the author (separation of duties:
   `draft_not_reviewed`, author never approves its own artefact). The session prepares this
   evidence and never invents the reviewer's approval.
5. **Approval** — call `approvals.request` then `approvals.decide` where the tenant requires a
   recorded approval; the approver is distinct from the requester.
6. **Publication** — call `authoring.publish`, which delegates to `procedures.publish` to write
   the immutable procedure release; a re-ingest or re-publish is a new version, never an edit
   of the published release.
7. **Read-back** — read each procedure with `procedures.get` / `procedures.list` and record the
   receipt (procedure id, version, source pack) in this evidence file's completion row.

## 3. Status and what is not claimed

- **Pending.** No procedure row exists for `PR-ARCH-09` or `PR-ARCH-10` in the tenant; no
  `authoring.*` call has been made; no human review approval is recorded; no `procedures.publish`
  release exists. The completion table below stays pending.
- **The governed route requires an owner/Board act.** The human review gate and publication are
  owner/Board-signed through the governed path (`conveyor-gate-approval` /
  `architecture-board-operation`); a session prepares the evidence and never records the
  approval or the publication itself.
- **Not a callable claim.** `authoring.intake`, `authoring.draft`, `procedures.validate`,
  `authoring.review`, `procedures.review_source`, `approvals.request`, `approvals.decide`,
  `authoring.publish`, `procedures.publish`, `procedures.get` and `procedures.list` resolve in
  `docs/design/data/actions.json`; preparation is not a claim that any call ran.
- **Completion row (to fill on the live act).**

  | Procedure | Published version | Release receipt | Read-back | Status |
  |---|---|---|---|---|
  | PR-ARCH-09 | — | — | — | pending |
  | PR-ARCH-10 | — | — | — | pending |
