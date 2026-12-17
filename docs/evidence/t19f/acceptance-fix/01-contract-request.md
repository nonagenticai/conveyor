# T19F delivery contract — revision request (2026-12-16, issue #2900)

`architecture.reviews_record` refuses a second compliance review on the same
(project_id, contract_id) (`409 the compliance review: this delivery contract already records its
one level`); the live delivery contract's Phase-G review cannot be edited in place. The governed
repair is to supersede the live delivery contract `01a23d08-1fa2-72a2-86f5-71d99474aa9a` with a re-issued one and
record its Phase-G review under the published re-authored standing delegation
`01a2757e-5905-778d-bf46-25155d50a106`.

This act (`architecture.contracts_request`) requests the revised `delivery_contract` for T19F,
phase `f`, superseding `01a23d08-1fa2-72a2-86f5-71d99474aa9a`, requested by the tenant's default operator actor
(`01a1cf1e-09dd-7580-99cc-de395f3e86cc`, distinct from the approver). The body is the live
contract's body with `delegation_ref` updated to the published replacement, the contract's
declared `enacting_actions`, and a `revision_note`. Input: `01-contract-request-input.json`.

```
== write: architecture.contracts_request ==
{
  "approval_id": null,
  "approved_at": null,
  "approved_by": null,
  "body": {
    "acceptance_at": "2026-11-27",
    "approval": "The contract is approved by the board decision the factory records for this pack, under the standing delegation 01a2757e-5905-778d-bf46-25155d50a106; the Phase-G review is compliant for the record set, and the project stays active until the tranche-6 review takes the closure decision.",
    "commitments": "T19F delivers the two decision-forum bindings: a versioned policy authoring route through T17 that writes immutable meeting_type versions while meetings keep their pinned version, an explicit meeting-type binding on the governance body and the programme cadence, the board-sitting open/decide actions that decide through T19's arithmetic, and an idempotent cadence materialisation. The direct board path stays unchanged, and the project's closure is deferred to the tranche-6 review by its own plan.",
    "compliance": "Compliance is evidenced by `crates/api/tests/meetings_authoring.rs`, `crates/api/tests/meetings_binding.rs`, the design-pack checks and the live gate: `docs/evidence/t19f/live-gate-check.txt` records 13/13 PASS at 2026-11-27T00:10Z over the record, with the policy v1/v2, the sitting's per-seat decision and the cadence materialisation all asserted. The Phase-G review reads the same evidence at the pinned snapshot.",
    "delegation_ref": "01a2757e-5905-778d-bf46-25155d50a106",
    "enacting_actions": [
      "architecture.artifacts_create",
      "architecture.artifacts_approve",
      "architecture.contracts_request",
      "architecture.contracts_approve",
      "architecture.contracts_supersede",
      "architecture.reviews_record"
    ],
    "manifest": "acceptance/programme/T19F.toml \u2014 the project acceptance manifest: the project row, the approved baseline, the charter asset and gate, the contract, the Phase-G review, the waivers, the PI cadence/plan/objectives, the WSJF, the demo credits, the lessons, the product findings, the artefact standard, the rework resolution, the forum-gate binding check and the live gate command.",
    "retrospective": "This delivery contract is authored retrospectively for the tranche-6 rework. The contemporaneous delivery record is the plan and the T19F documentation under `docs/plans/T19F/`; the contract states what the tree and the live gate prove at the 2026-11-27 snapshot and does not invent a signature the delivery did not give.",
    "revision_note": "2026-12-16: re-issued so the Phase-G compliance review cites the published standing-delegation decision 01a2757e-5905-778d-bf46-25155d50a106, which superseded 01a2021d-cca2-757c-bfc2-21bd4e4b6d85 in the 2026-12 re-authoring; the verdict, level, findings and evidence are unchanged."
  },
  "enacting_actions": [
    "architecture.artifacts_create",
    "architecture.artifacts_approve",
    "architecture.contracts_request",
    "architecture.contracts_approve",
    "architecture.contracts_supersede",
    "architecture.reviews_record"
  ],
  "id": "01a27f99-5245-701d-ab8b-667b14cb8608",
  "kind": "delivery_contract",
  "phase_code": "f",
  "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requester_unknown": false,
  "status": "draft",
  "superseded_by_id": null,
  "supersedes_id": "01a23d08-1fa2-72a2-86f5-71d99474aa9a",
  "title": "Delivery Contract \u2014 T19F Decision-Forum Governance (revision under the published 2026-12 delegation)",
  "version": 1
}
== read-back: architecture.contracts_get ==
{
  "approval_id": null,
  "approved_at": null,
  "approved_by": null,
  "body": {
    "acceptance_at": "2026-11-27",
    "approval": "The contract is approved by the board decision the factory records for this pack, under the standing delegation 01a2757e-5905-778d-bf46-25155d50a106; the Phase-G review is compliant for the record set, and the project stays active until the tranche-6 review takes the closure decision.",
    "commitments": "T19F delivers the two decision-forum bindings: a versioned policy authoring route through T17 that writes immutable meeting_type versions while meetings keep their pinned version, an explicit meeting-type binding on the governance body and the programme cadence, the board-sitting open/decide actions that decide through T19's arithmetic, and an idempotent cadence materialisation. The direct board path stays unchanged, and the project's closure is deferred to the tranche-6 review by its own plan.",
    "compliance": "Compliance is evidenced by `crates/api/tests/meetings_authoring.rs`, `crates/api/tests/meetings_binding.rs`, the design-pack checks and the live gate: `docs/evidence/t19f/live-gate-check.txt` records 13/13 PASS at 2026-11-27T00:10Z over the record, with the policy v1/v2, the sitting's per-seat decision and the cadence materialisation all asserted. The Phase-G review reads the same evidence at the pinned snapshot.",
    "delegation_ref": "01a2757e-5905-778d-bf46-25155d50a106",
    "enacting_actions": [
      "architecture.artifacts_create",
      "architecture.artifacts_approve",
      "architecture.contracts_request",
      "architecture.contracts_approve",
      "architecture.contracts_supersede",
      "architecture.reviews_record"
    ],
    "manifest": "acceptance/programme/T19F.toml \u2014 the project acceptance manifest: the project row, the approved baseline, the charter asset and gate, the contract, the Phase-G review, the waivers, the PI cadence/plan/objectives, the WSJF, the demo credits, the lessons, the product findings, the artefact standard, the rework resolution, the forum-gate binding check and the live gate command.",
    "retrospective": "This delivery contract is authored retrospectively for the tranche-6 rework. The contemporaneous delivery record is the plan and the T19F documentation under `docs/plans/T19F/`; the contract states what the tree and the live gate prove at the 2026-11-27 snapshot and does not invent a signature the delivery did not give.",
    "revision_note": "2026-12-16: re-issued so the Phase-G compliance review cites the published standing-delegation decision 01a2757e-5905-778d-bf46-25155d50a106, which superseded 01a2021d-cca2-757c-bfc2-21bd4e4b6d85 in the 2026-12 re-authoring; the verdict, level, findings and evidence are unchanged."
  },
  "enacting_actions": [
    "architecture.artifacts_create",
    "architecture.artifacts_approve",
    "architecture.contracts_request",
    "architecture.contracts_approve",
    "architecture.contracts_supersede",
    "architecture.reviews_record"
  ],
  "id": "01a27f99-5245-701d-ab8b-667b14cb8608",
  "kind": "delivery_contract",
  "phase_code": "f",
  "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requester_unknown": false,
  "status": "draft",
  "superseded_by_id": null,
  "supersedes_id": "01a23d08-1fa2-72a2-86f5-71d99474aa9a",
  "title": "Delivery Contract \u2014 T19F Decision-Forum Governance (revision under the published 2026-12 delegation)",
  "version": 1
}
```
