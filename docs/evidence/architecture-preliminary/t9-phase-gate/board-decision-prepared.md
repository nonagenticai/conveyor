---
document: evidence/architecture-preliminary/t9-phase-gate/board-decision-prepared
version: 1
status: prepared
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_issue: 3137
rationale: prepared subject-bound Architecture Board decision record for conveyor#3137 (P2, ADMP2.1) — the owner/Board act that binds the adopted ADM profile and the live approved principles catalogue to approved architecture_board approvals naming them; status prepared, live-pending; no approval row is written here and no owner or Board signature is invented.
---

# Subject-bound board decisions — prepared record (ADMP2.1, prepared — live-pending)

**Status: prepared — live-pending. This record writes nothing and signs nothing.** The
`architecture.board_decide` calls below are prepared inputs for the owner/Board through the
governed path (`conveyor-gate-approval`, `architecture-board-operation`). No approval row, no
subject-bound meta and no profile update exists in the tenant because of this file; the Board or
owner decides.

## 1. What the code now enforces

- `adopt_profile_tx` (`crates/store/src/architecture.rs`) requires the cited `board_decision_id`
  to be an approved `architecture_board` approval whose `meta.subject_kind = 'adm_profile'` and
  `meta.subject_id = <profile id>`, recorded by an active, non-stub architecture board
  (`approved_subject_board_decision_tx`).
- `approve_artifact_tx` refuses approval of a `principles_catalog` unless an approved
  `architecture_board` approval whose `meta.subject_kind = 'artifact'` and
  `meta.subject_id = <artefact id>` names it; an optional `board_decision_id` passed to
  `architecture.artifacts_approve` must be that exact decision (refusal
  `architecture_board_decision_required`).
- `principles_catalogs_missing_board_decision_tx` reports every approved principles catalogue
  that carries no such approved subject-bound board decision.
- `scripts/ci/tests/t9_adm_phase_gate.sh ADMP2.1` checks this source and the tests statically;
  the Rust tests are compile/runtime-pending (no local cargo compile).

## 2. Measured live gaps (origin/design-pack-data@289b12db)

| Gap | Live row | Evidence |
|---|---|---|
| Adopted profile cites an approval with no `subject_kind`/`subject_id` | profile `conveyor-software-delivery` `01a1f2c1-14c1-74c5-a078-eef117c4f82c`; cited approval `01a1f2c8-e26f-79ce-a082-5526648a47c5` | issue #3137 current state; approval meta carries only `body_id`/`evidence` |
| Approved principles catalogue has no board decision naming it | PF-1 v5 `01a29265-dc42-7a32-9421-fda93f18518e` (project PLATFORM `01a1d039-0d39-79ce-84b6-1173b94bc67f`), superseding v4 `01a26a20-e88e-71d6-87b4-8aaacace8015` | issue #3137; `docs/evidence/architecture-links/principles-v5-reissue.md` |
| Project principles catalogue has no board decision naming it | GEMBA-WALK catalogue v3 `01a22b56-82b9-7308-b65d-551a81b87b8c` (project `01a21af4-f064-79b3-b302-7d9d81f9d072`) | `architecture.json` (design-pack data branch) |

The active non-stub Architecture Board is `conveyor-architecture-board`
(`01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, charter/commissioning authority/decision limits/members
non-empty). A decision cited by a stub board would not satisfy the rule (ADMP2.2).

## 3. Prepared `architecture.board_decide` inputs (NOT invoked)

The Board records one approved decision naming each subject. The inputs are prepared inputs for
the human/Board act; no session executes them and no approval is claimed.

```json
[
  {
    "body_id": "01a1f2c0-b22a-7e27-a6cc-1a8e48db327e",
    "decision": "approved",
    "evidence": {
      "subject": "adopted ADM profile conveyor-software-delivery",
      "profile_id": "01a1f2c1-14c1-74c5-a078-eef117c4f82c",
      "purpose": "subject-bound adoption decision (replaces the unbound citation 01a1f2c8-e26f-79ce-a082-5526648a47c5)"
    },
    "subject_kind": "adm_profile",
    "subject_id": "01a1f2c1-14c1-74c5-a078-eef117c4f82c"
  },
  {
    "body_id": "01a1f2c0-b22a-7e27-a6cc-1a8e48db327e",
    "decision": "approved",
    "evidence": {
      "subject": "PF-1 v5 principles catalogue AP-01…AP-33",
      "artefact_id": "01a29265-dc42-7a32-9421-fda93f18518e",
      "supersedes": "01a26a20-e88e-71d6-87b4-8aaacace8015",
      "source": "docs/evidence/architecture-links/principles-v5-reissue.md"
    },
    "subject_kind": "artifact",
    "subject_id": "01a29265-dc42-7a32-9421-fda93f18518e"
  },
  {
    "body_id": "01a1f2c0-b22a-7e27-a6cc-1a8e48db327e",
    "decision": "approved",
    "evidence": {
      "subject": "GEMBA-WALK principles catalogue v3",
      "artefact_id": "01a22b56-82b9-7308-b65d-551a81b87b8c",
      "project_id": "01a21af4-f064-79b3-b302-7d9d81f9d072"
    },
    "subject_kind": "artifact",
    "subject_id": "01a22b56-82b9-7308-b65d-551a81b87b8c"
  }
]
```

## 4. Binding the adopted profile's citation

`adm_profile.board_decision_id` is immutable on an adopted profile (an adopted profile is not
edited in place; `upsert_profile_tx` refuses it and no action rewrites the column). The owner/Board
repair is therefore either:

- record the subject-bound decision above, then adopt a new draft profile version under a new key
  through `architecture.profile_tailor` + `adopt_with_decision_id` naming that decision, or
- an owner-authorized migration/repair of the `board_decision_id` citation to the new subject-bound
  approval (owner act; not performed here).

The live principles catalogues are bound by the board decision rows above; their approved bodies
are never edited.

## 5. What this does not claim (live-pending)

- **No live approval row is written.** No `architecture.board_decide` call was invoked by this
  delivery; every JSON block above is a prepared input.
- **No owner/Board signature is invented.** Recording the decisions is a Board/owner act through
  the governed path.
- **No live profile repair is performed.** The adopted profile's existing unbound citation
  remains until the owner/Board acts as in §4.
- **Runtime tests pending.** The Rust tests covering ADMP2.1 are compile/runtime-pending at
  preflight; `scripts/ci/tests/t9_adm_phase_gate.sh ADMP2.1` verifies committed source/tests and
  this prepared record only.
