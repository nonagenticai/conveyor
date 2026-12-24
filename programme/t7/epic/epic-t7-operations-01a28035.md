---
document_id: "01a28035-292c-7495-88e3-1b82011fcc70"
version: 1
title: "Epic — T7 Operations"
project: "T7"
unit: "T7"
category: "epic"
published_at: "2026-12-16T18:55:30.981526+00:00"
---

# Epic — T7 Operations

## Epic

T7 delivers the operations capability of SPEC_V2 §12: an injected pod failure is triaged,
mitigated by an approved write, resolved and postmortemed; a destructive action without the
tenant's configured approvals is refused; restart, scale, rollback and flag-flip are callable.

The outcome is observable end to end: the operations queue opens and triages an incident on the
board with no write; an approved mitigation sets `mitigated_at` and reads back; the incident
resolves with a linked postmortem governed document; the four destructive write verbs are
callable and read back while an undeclared verb is refused; an approval for another target is
refused; a host is registered before use and a systemic finding opens exactly one kata. The live
project row `01a1d039-0d34-7f89-a0be-f3de3c9f540e` records `measured_status: built`, phase G,
tranche 5, and the executable capability check `T7-ops-gate` passes (3 clauses, 11 bound tests).

## Features

| Feature | Acceptance | Test / evidence |
|---|---|---|
| Incidents are opened and triaged on the board from the operations queue | an incident enters the board from the operations queue and is triaged with no write | `crates/actions/tests/ops.rs::an_incident_is_triaged_with_no_write` |
| Runbooks and postmortems are governed documents linked to the incident | an incident resolves only with a linked postmortem document | `crates/actions/tests/ops.rs::an_incident_resolves_with_a_linked_postmortem` |
| The four write verbs are callable and read back; an undeclared verb is refused | restart, scale, rollback and flag-flip are callable and read back; an undeclared verb is refused | `crates/actions/tests/ops.rs::the_four_write_verbs_are_callable_and_read_back`, `crates/actions/tests/ops.rs::an_undeclared_verb_is_refused`, `crates/actions/tests/ops_write.rs::the_write_reads_back` |
| A destructive call without the tenant's configured approvals is refused | a destructive call with no approved gate is refused; an approval for another target is refused; the tenant policy sets the quorum | `crates/actions/tests/ops_write.rs::a_destructive_call_without_approval_is_refused`, `crates/actions/tests/ops_write.rs::an_approval_for_another_target_is_refused`, `crates/actions/tests/ops.rs::the_tenant_policy_sets_the_quorum` |
| An approved mitigation sets mitigated_at with a read-back | an approved write sets `mitigated_at` and reads it back | `crates/actions/tests/ops.rs::an_approved_mitigation_sets_mitigated_at_with_a_read_back` |
| Hosts are registered before use and a systemic finding opens exactly one kata | an unregistered host refuses; a systemic finding opens one kata candidate | `crates/actions/tests/ops_host.rs::an_unregistered_host_refuses`, `crates/actions/tests/ops.rs::a_systemic_finding_opens_exactly_one_kata` |

## Enablers

- The stable Rust action registry: `ops.incident`, `ops.triage`, `ops.mitigate`, `ops.postmortem`
  and `ops.resolve`, plus the four destructive verbs `ops.restart`, `ops.scale`, `ops.rollback`
  and `ops.flag_flip`, on unversioned `/api/actions/ops.*` routes.
- The approval gate for destructive actions: a approval must name the target and be decided by a
  distinct approver; an approval for another target is refused.
- The live-proof procedure `scripts/ops-live-proof.sh` (inject, open, triage, request, wait,
  mitigate, resolve, assert, cleanup) and host registration before a write.
- The executable acceptance instrument: `acceptance/programme/T7.toml` with
  `scripts/check-t7-ops-gate.py --self-test`, mapping every clause of the declared gate to the
  named tests above and validating the fresh-evidence receipt.
- The delivery contract `01a27ff6-51d2-739e-a567-cbc31aab3464` (reissued, supersedes
  `01a23ac3-af34-78d0-8231-aa4c1307f33c`) and its Phase-G review
  `01a27ff7-cf06-7977-a57b-f2817604d413` (level compliant), recorded under the published standing
  delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`.

## WSJF

| Input | Value |
|---|---|
| Business value | 10 |
| Time criticality | 9 |
| Risk reduction / opportunity enablement | 8 |
| Job size | 6 |
| **WSJF** | **(10 + 9 + 8) / 6 = 4.5** |

The inputs are the tranche-5 refinement cadence `01a22214-01a1-7e17-b901-c08d4b6964e4` record
for T7. The tranche-5 PI plan `01a22213-eb3e-7446-a435-853a6784c02b` scopes S08, T7, S06, S17
and T17 with a build-concurrency ceiling of 1 and one live-record writer.

## Dependencies

Upstream (T7 needs, kind `needs`): T2 Decision ladder
(`01a1d039-0d33-7282-b7b0-6dde32c38ab1`), T4 Kanban coach
(`01a1d039-0d33-7e7e-890e-b437b0c78db9`), T13 Tool platform
(`01a1d039-0d37-730f-8f8a-2f50e5a0933d`) and P0 Programme definition
(`01a1dcb8-d24b-76de-b901-56fd56e001bc`).

Downstream (T7 blocks): T12 One organisation loop
(`01a1d039-0d36-7de8-891c-4d3dcf110cf5`).

## PI objectives

The tranche-5 PI plan cadence `01a22213-eb3e-7446-a435-853a6784c02b` commits T7 to:

- **O1** (committed, business value 10): "T7's record is complete and its manifest green:
  charter, WSJF baseline, live delivery contract, Phase-G review and a published closure review,
  closed by a distinct approver."
- **O2** (committed, business value 9): "The operations gate executes: an incident is triaged with
  no write, an approved mitigation reads back, the incident resolves with a linked postmortem, and
  a destructive call without the tenant's approvals is refused."
- **O3** (committed, business value 8): "The four write verbs are callable and read back; an
  undeclared verb is refused; a dry run makes no write."
- **O4** (not committed, business value 7): "The cluster live proof runs against the deployed
  service once its operator CLI exists; it is deploy-bound and not claimed before then."
- **O5** (not committed, business value 6): "Tranche 5's remaining projects (S08, S06, S17, T17)
  are assessed against their manifests; the tranche review decides continue or pause on the
  evidence."

## Demo evidence

Six accepted WBS deliverables each carry a demo credit from the tranche-5 demo cadence
`01a22792-6752-7757-800e-3f4a35c95177`, credited 2026-11-29T13:50:36Z: credits
`01a22792-6b6c-7c98-80fc-59781bb22a4e`, `01a22792-6b71-7ef5-b9bb-62445adf8b1e`,
`01a22792-6b78-7fc8-a026-6260a46dff5a`, `01a22792-6b7f-7595-b48e-16f8c037e442`,
`01a22792-6b86-7280-a0bf-67cc2cd8174f` and `01a22792-6b8d-7224-b67d-2e21a410a5cc`. The
demonstration is the six feature scenarios in the table above: the incident lifecycle from the
operations queue to a linked postmortem, the four callable write verbs, the destructive-action
approval gate, the approved mitigation read-back, host registration and the single kata from a
systemic finding. The published acceptance evidence is document
`01a2757f-94c0-74c9-b77c-a578f09b5ec9` ("T7 — Acceptance evidence"), and the executable gate
check `T7-ops-gate` exits 0 with 3 clauses and 11 tests mapped and bound.

## Inspect & adapt

The tranche-5 retrospective produced lesson `01a22214-3f1f-7f35-936a-b8c2003e3601`: an operations
record whose acceptance exists only as a passing suite is not the same as one whose live proof
ran — name the live proof's prerequisites (the deployed operator CLI) in the plan, so its absence
is a measured item and never a silent gap. Evidence: `/tmp/u5a-r9/evidence/T7-acceptance.md`,
`acceptance/programme/T7.toml`, `docs/evidence/record/journal.jsonl`.

The 2026-12-16 acceptance repair (issue #2907) reopened T7 on the measured P1/P2 gaps: the Phase-G
review cited the unpublished standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the
delivery contract was reissued under the published replacement
`01a2757d-d272-74c5-ba5e-0c063c799f5b` with the same compliant verdict recorded on the new live
contract, the executable `T7-ops-gate` clause-bound check was bound into the manifest, and the
live row was reopened to `active`. This epic records the capability that is now proved; output
commit provenance is recorded by the shared pack mechanism from the snapshot manifest's
`git_sha`.

## Links

- Project: T7 Operations `01a1d039-0d34-7f89-a0be-f3de3c9f540e` (active), programme
  `01a1d039-0d24-7d16-ae52-4841e96ccfac`, tranche 5 `01a1e9e0-fe45-77e0-993a-d571fecc5ec1`.
- Plan and acceptance: `docs/SPEC_V2.md` §12, `acceptance/programme/T7.toml`,
  `scripts/check-t7-ops-gate.py`, `scripts/ops-live-proof.sh`.
- Contracts and review: delivery contract `01a27ff6-51d2-739e-a567-cbc31aab3464` (supersedes
  `01a23ac3-af34-78d0-8231-aa4c1307f33c`), Phase-G review `01a27ff7-cf06-7977-a57b-f2817604d413`;
  published delivery-contract output `01a275ad-f401-7263-851c-f08d68579372`.
- Published record: acceptance evidence `01a2757f-94c0-74c9-b77c-a578f09b5ec9`, project brief
  `01a2757f-1fd5-7236-b0f4-a129f9e20ef4`, project WBS `01a275ad-fb80-72e6-8731-26048792d3b6`,
  project dossier `01a2759c-4abb-7205-bea0-7d91002e7268`, closure review
  `01a2758d-0415-70a1-aebe-45fa47e7f874`.
- Issues: #78, #170, #171, #172, #2907.
- Evidence: `docs/evidence/rework/T7.json` and `docs/evidence/rework/T7/`.
