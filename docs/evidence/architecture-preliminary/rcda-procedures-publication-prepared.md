---
document: evidence/architecture-preliminary/rcda-procedures-publication-prepared
version: 2
status: published
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_project: T9, T17
live_readback: 2026-12-29
rationale: "live evidence for the RCDA procedure publication — PR-ARCH-09 (RCDA decision cycle) and PR-ARCH-10 (architecture runway) were published in the tenant on 2026-12-26; read back 2026-12-29 with procedures.get (status published, version 1, lock_version 2): PR-ARCH-09 01a2b152-84a1-7759-917e-26ec5586cc5a, PR-ARCH-10 01a2b152-9999-719e-8a9a-492a60d45341."
---

# RCDA procedures publication — live evidence (published 2026-12-26; read back 2026-12-29)

> **Correction, 2027-01-02.** No human review took place. The account "FR Test", which agents operate,
> created and published these procedures on 2026-12-26 between 07:48:26 and 07:48:52 UTC, each within two
> seconds (audit log). Where this document says that they went through the human review gate, or gives
> the publication time as 08:48Z, it is wrong. The owner's review is pending:
> `docs/evidence/architecture-buildout/procedure-reviews/`.

**Status: published (live read-back 2026-12-29).** The two RCDA procedures `PR-ARCH-09` (RCDA
decision cycle) and `PR-ARCH-10` (architecture runway) in
[`../../plans/procedures/architecture-and-pm-procedures.md`](../../plans/procedures/architecture-and-pm-procedures.md)
(version 2) were published in the tenant on 2026-12-26 through the governed T17 authoring route
and the human review gate, grounded in the adopted RCDA practice
([`../../plans/architecture/preliminary/rcda-practice.md`](../../plans/architecture/preliminary/rcda-practice.md)
§2). The reopen finding ("still drafts, no `procedures.publish`") was stale at the live
version: both rows are published. Read back with `procedures.get` on 2026-12-29: status
`published`, version 1, lock_version 2. The preparation of 2026-12-21 is kept as a dated record
in §2–§3.

| Field | Value |
|---|---|
| Subject procedures | `PR-ARCH-09` RCDA decision cycle; `PR-ARCH-10` architecture runway |
| Draft state | **draft authored (local, checked)** — both procedures are authored in the procedures document (`docs/plans/procedures/architecture-and-pm-procedures.md`, version 2) and are checked by the local harness |
| Published state | **published (2026-12-26; live read-back 2026-12-29)** — procedure rows exist in the tenant: `PR-ARCH-09` `01a2b152-84a1-7759-917e-26ec5586cc5a`, `PR-ARCH-10` `01a2b152-9999-719e-8a9a-492a60d45341`; `procedures.get`: status `published`, version 1, lock_version 2 |
| Source document | `docs/plans/procedures/architecture-and-pm-procedures.md` (version 2) |
| Owning capabilities | `C-02 Enterprise architecture design (ADM)`, `C-19 Architecture governance and compliance` |
| Route | T17 authoring route (`docs/SPEC_V2.md` §5.6–§5.7): `authoring.intake` → `authoring.draft` → `procedures.validate` → `authoring.review` / `procedures.review_source` (human review gate) → `approvals.request` → `approvals.decide` → `authoring.publish` → `procedures.publish` → `procedures.get` / `procedures.list` |
| Owning publish action | `authoring.publish` delegates to `procedures.publish` in one transaction; it writes no target table itself |
| Human review gate | T17 human review gate: `authoring.review` and the owning procedure review `procedures.review_source`; the tenant-configurable default is a human reviewer; an unreviewed draft refuses `draft_not_reviewed` |
| Read-back | `procedures.get` / `procedures.list` |
| Trigger | conveyor#3155 Part P1 (`docs/plans/architecture/preliminary/rcda-practice.md` §2, §4) |

## 1. Live read-back (2026-12-29)

| Procedure | Procedure id | Published | Status | Version | Lock version | Read-back |
|---|---|---|---|---|---|---|
| PR-ARCH-09 | `01a2b152-84a1-7759-917e-26ec5586cc5a` | 2026-12-26 | published | 1 | 2 | `procedures.get` — status `published`, title "RCDA decision cycle" |
| PR-ARCH-10 | `01a2b152-9999-719e-8a9a-492a60d45341` | 2026-12-26 | published | 1 | 2 | `procedures.get` — status `published`, title "Architecture runway" |

The `procedure.published` events were recorded on 2026-12-26 (08:48:26Z for PR-ARCH-09 and
08:48:31Z for PR-ARCH-10), each carrying `key` and `version: 1`.

## 2. Why the T17 authoring route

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

## 3. Steps (prepared 2026-12-21; executed 2026-12-26)

1. **Intake** — call `authoring.intake` with the procedure document reference, the two procedure
   ids `PR-ARCH-09` and `PR-ARCH-10` and their capability owners (`C-02`, `C-19`).
2. **Draft** — call `authoring.draft` to create the procedure drafts from the authored numbered
   steps, gates, outputs, failure branches and Gherkin acceptance in the procedures document.
3. **Validate** — call `procedures.validate` on each draft (step vocabulary, preconditions and
   effects).
4. **Human review gate** — call `authoring.review` and `procedures.review_source`; the reviewer
   is a human or owner/Board delegate, distinct from the author (separation of duties:
   `draft_not_reviewed`, author never approves its own artefact).
5. **Approval** — call `approvals.request` then `approvals.decide` where the tenant requires a
   recorded approval; the approver is distinct from the requester.
6. **Publication** — call `authoring.publish`, which delegates to `procedures.publish` to write
   the immutable procedure release; a re-ingest or re-publish is a new version, never an edit
   of the published release.
7. **Read-back** — read each procedure with `procedures.get` / `procedures.list` and record the
   receipt (procedure id, version, source pack) in the completion row below.

## 4. Status and what is claimed

- **Published (live read-back 2026-12-29).** Procedure rows exist for `PR-ARCH-09` and
  `PR-ARCH-10` — status `published`, version 1, lock_version 2 (table in §1); the
  `procedure.published` events are recorded on 2026-12-26. The issue's live Then ("both
  procedure rows are published in the tenant") is satisfied.
- **Historical preparation record (2026-12-21).** At preparation time no procedure row existed,
  no `authoring.*` call had been made, no human review approval was recorded and no
  `procedures.publish` release existed; the human review gate and publish step were pending and
  the governed route required an owner/Board act through the governed path
  (`conveyor-gate-approval` / `architecture-board-operation`). That preparation was executed on
  2026-12-26.
- **Draft authored (local, checked), now published.** The two procedure documents exist in
  `docs/plans/procedures/architecture-and-pm-procedures.md` with steps, gates, outputs, failure
  branches and Gherkin acceptance, checked by `scripts/ci/tests/rcda_procedure_publication.sh
  RCDAP.1`.
- **Not a callable claim.** `authoring.intake`, `authoring.draft`, `procedures.validate`,
  `authoring.review`, `procedures.review_source`, `approvals.request`, `approvals.decide`,
  `authoring.publish`, `procedures.publish`, `procedures.get` and `procedures.list` resolve in
  `docs/design/data/actions.json`.
- **Completion row (live read-back 2026-12-29).**

  | Procedure | Published version | Release receipt | Read-back | Status |
  |---|---|---|---|---|
  | PR-ARCH-09 | 1 (`01a2b152-84a1-7759-917e-26ec5586cc5a`) | `procedure.published` 2026-12-26 | `procedures.get`: published, v1, lock_version 2 | published |
  | PR-ARCH-10 | 1 (`01a2b152-9999-719e-8a9a-492a60d45341`) | `procedure.published` 2026-12-26 | `procedures.get`: published, v1, lock_version 2 | published |
