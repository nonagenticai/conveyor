---
document: evidence/architecture-preliminary/t9-phase-gate/board-decision-prepared
version: 2
status: executed-live
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_issue: 3137
rationale: subject-bound Architecture Board decision record for conveyor#3137 (P2, ADMP2.1) — the two live decisions naming the PF-1 v5 and GEMBA-WALK principles catalogues were recorded through architecture.board_decide on 2026-12-29 under the standing delegation (live read-back 2026-12-29); the adm_profile repair was not acted and stays pending (out of the reopen scope).
---

# Subject-bound board decisions — recorded live (ADMP2.1, executed-live 2026-12-29)

**Status: executed-live — recorded and read back on 2026-12-29.** On the live record (live build
`5271e6eaa0`) the Architecture Board `conveyor-architecture-board`
(`01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`) recorded two approved subject-bound decisions through
`architecture.board_decide`:

| Subject | Subject kind | Subject id | Approval id |
|---|---|---|---|
| PF-1 v5 principles catalogue AP-01…AP-33 | `artifact` | `01a29265-dc42-7a32-9421-fda93f18518e` | `01a2c1cc-9aa6-7f1b-bc33-c363ab22e7f1` |
| GEMBA-WALK — Principles Catalog (version 4) | `artifact` | `01a22b56-82b9-7308-b65d-551a81b87b8c` | `01a2c1cc-b137-7d8f-b328-eed8a548ae64` |

Both decisions: decision `approved`, `subject_kind = artifact`, `decided_by_kind = rule`, actor
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`, delegation_ref
`01a2757d-d272-74c5-ba5e-0c063c799f5b`, body `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`. The
live-act records are under
`docs/evidence/architecture-buildout/arch-governance-reopen-2026-12-29/3137/`.

**Requester and decider identities (live read-back 2026-12-29; `identities.json`).** Both approvals
were `requested_by` `01a1cf1e-09dd-7580-99cc-de395f3e86cc` (FR Test) and decided by the same
identity `01a1cf1e-…` by rule under the delegation — the same identity requested and decided, so
these are **not** independent approvals. Independence rests only on the delegation document
`01a2757d-…` (authored and published by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`), whose
`documents.publish` gate `01a2757d-f10c-78ad-8f1e-9844331f94cd` was requested by `01a1cf1e-…`
and approved (human) by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` — different identities.

**Historical preparation (dated fact, 2026-12-28).** This record was prepared as a prepared
input — status prepared, live-pending — before the act; the preparation wrote no approval row
and claimed no Board decision. The Board act was executed on 2026-12-29; the prepared inputs
are kept in §3 as the executed payloads and the still-pending profile input.

## 1. What the code now enforces

- `adopt_profile_tx` (`crates/store/src/architecture.rs`) requires the cited `board_decision_id`
  to be an approved `architecture_board` approval whose `meta.subject_kind = 'adm_profile'` and
  `meta.subject_id = <profile id>`, recorded by an active, non-stub architecture board
  (`approved_subject_board_decision_tx`).
- `approve_artifact_tx` refuses approval of a `principles_catalog` unless an approved
  `architecture_board` approval whose `meta.subject_kind = 'artifact'` and
  `meta.subject_id = <artefact id>` names it (refusal `architecture_board_decision_required`);
  the public action input is unchanged (`{id}` only), so no served-spec lock change is needed.
- `principles_catalogs_missing_board_decision_tx` reports every approved principles catalogue
  that carries no such approved subject-bound board decision.
- `scripts/ci/tests/t9_adm_phase_gate.sh ADMP2.1` checks this source and the tests statically;
  the Rust tests are compile/runtime-pending (no local cargo compile).

## 2. Measured live gaps before the act (origin/design-pack-data@289b12db)

| Gap | Live row | State after the 2026-12-29 act |
|---|---|---|
| Adopted profile cites an approval with no `subject_kind`/`subject_id` | profile `conveyor-software-delivery` `01a1f2c1-14c1-74c5-a078-eef117c4f82c`; cited approval `01a1f2c8-e26f-79ce-a082-5526648a47c5` | **pending — not acted** (out of the reopen scope); the adopted v4 profile `01a2b171-d8af-7965-a4a1-f84aa26de4c2` carries the bound decision `01a2b171-e9cc-7998-b015-c817a29cbc9f` |
| Approved principles catalogue has no board decision naming it | PF-1 v5 `01a29265-dc42-7a32-9421-fda93f18518e` (project PLATFORM `01a1d039-0d39-79ce-84b6-1173b94bc67f`), superseding v4 `01a26a20-e88e-71d6-87b4-8aaacace8015` | **decided 2026-12-29** — approval `01a2c1cc-9aa6-7f1b-bc33-c363ab22e7f1` |
| Project principles catalogue has no board decision naming it | GEMBA-WALK catalogue `01a22b56-82b9-7308-b65d-551a81b87b8c` (project `01a21af4-f064-79b3-b302-7d9d81f9d072`) | **decided 2026-12-29** — approval `01a2c1cc-b137-7d8f-b328-eed8a548ae64` |

Live snapshot after the acts (read-back 2026-12-29): `board_problems: []`,
`principles_catalogs_missing_board_decision: []` on the public programme boundary. One
tenant-wide catalogue — the archived live-proof project's
`01a261bc-d513-7f3d-81ae-44cfbcc23079` ("T9 proof principles catalog", project
`01a261bc-c5c6-7f96-a596-26dae0a56d1c` archived) — still lacks a board decision; it is outside
the public programme boundary and was not decided. It is recorded here honestly, not claimed
decided.

The active non-stub Architecture Board is `conveyor-architecture-board`
(`01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, charter/commissioning authority/decision limits/members
non-empty). A decision cited by a stub board would not satisfy the rule (ADMP2.2).

## 3. Board decisions — executed 2026-12-29 (live) and the pending profile input

The two executed `architecture.board_decide` payloads (each returned an approval id — the two
ids in the table above):

```json
[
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
    "subject_id": "01a29265-dc42-7a32-9421-fda93f18518e",
    "delegation_ref": "01a2757d-d272-74c5-ba5e-0c063c799f5b"
  },
  {
    "body_id": "01a1f2c0-b22a-7e27-a6cc-1a8e48db327e",
    "decision": "approved",
    "evidence": {
      "subject": "GEMBA-WALK — Principles Catalog (version 4)",
      "artefact_id": "01a22b56-82b9-7308-b65d-551a81b87b8c",
      "project_id": "01a21af4-f064-79b3-b302-7d9d81f9d072"
    },
    "subject_kind": "artifact",
    "subject_id": "01a22b56-82b9-7308-b65d-551a81b87b8c",
    "delegation_ref": "01a2757d-d272-74c5-ba5e-0c063c799f5b"
  }
]
```

The `adm_profile` decision input remains **prepared, not invoked** (not acted in this scope):

```json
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
}
```

## 4. Binding the adopted profile's citation (pending)

`adm_profile.board_decision_id` is immutable on an adopted profile (an adopted profile is not
edited in place; `upsert_profile_tx` refuses it and no action rewrites the column). The
owner/Board repair is therefore either:

- record the subject-bound decision above, then adopt a new draft profile version under a new key
  through `architecture.profile_tailor` + `adopt_with_decision_id` naming that decision, or
- an owner-authorized migration/repair of the `board_decision_id` citation to the new subject-bound
  approval (owner act; not performed here).

The live principles catalogues are bound by the board decision rows recorded on 2026-12-29; their
approved bodies are never edited. The older profile `01a1f2c1-14c1-74c5-a078-eef117c4f82c` still
cites the unbound approval `01a1f2c8-e26f-79ce-a082-5526648a47c5`; the adopted v4 profile
`01a2b171-d8af-7965-a4a1-f84aa26de4c2` carries the bound decision
`01a2b171-e9cc-7998-b015-c817a29cbc9f`. This repair is pending and was not performed.

## 5. What this claims and what it does not claim

- **Live claim (read-back 2026-12-29).** Two approved subject-bound `architecture_board`
  decisions exist: `01a2c1cc-9aa6-7f1b-bc33-c363ab22e7f1` naming PF-1 v5
  `01a29265-dc42-7a32-9421-fda93f18518e` and `01a2c1cc-b137-7d8f-b328-eed8a548ae64` naming
  GEMBA-WALK `01a22b56-82b9-7308-b65d-551a81b87b8c`; the after-act snapshot reports
  `board_problems: []` and `principles_catalogs_missing_board_decision: []` on the public
  programme boundary.
- **No owner/Board signature is invented.** Both decisions are `decided_by_kind = rule` under the
  standing delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`.
- **Not claimed — profile repair.** No live profile repair was performed: the older profile's
  unbound citation `01a1f2c8-e26f-79ce-a082-5526648a47c5` remains until the owner/Board acts as
  in §4.
- **Not claimed — archived catalogue.** `01a261bc-d513-7f3d-81ae-44cfbcc23079` (archived
  live-proof project, outside the public boundary) still lacks a board decision.
- **Runtime tests pending.** The Rust tests covering ADMP2.1 are compile/runtime-pending at
  preflight; `scripts/ci/tests/t9_adm_phase_gate.sh ADMP2.1` verifies committed source/tests and
  this record only.
