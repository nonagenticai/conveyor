---
document_id: "01a27591-3ea3-71cd-a57b-c2b377439ab9"
version: 1
title: "Definition of Done — S06d Interaction Connector Standard (retrospective, 2026-11-28)"
project: "S06d"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:38:13.533543+00:00"
---

# Definition of Done — S06d Interaction Connector Standard

## Acceptance criteria

One row per scenario in the acceptance-criteria document: AC-1 binding validation, AC-2 inbound interaction, AC-3 the shared grammar, AC-4 multicast, AC-5 first response, AC-6 the machine floor and eval refusal, and AC-7 config as data. At the recorded gate each row is met by its named suite, and the one row without a whole-workspace verdict is AC-7's externals check combined with the un-repeated full run, which stays open as S06d-I3.

## Evidence at completion

The completion evidence is the plan's §5 gate result at `99ed39f` plus the five-failure fix, `migrations/0038_s06d_connector_standard.sql`, and the suites `crates/api/tests/channel_inbound.rs`, `crates/api/tests/channel_policy.rs` and `apps/server/tests/interaction_dispatch.rs`. The pack's receipt is `docs/evidence/rework/S06d.json`, read against the seventeen checks in `acceptance/programme/S06d.toml` at the pinned snapshot.

## Repo gate

The repository gate at delivery time was the plan's §5 sequence: the workspace test suite, clippy with warnings denied, fmt check and the served OpenAPI lock. After the five-failure fix each affected binary was re-run individually and the lock passed. The current compile route is the GitHub-hosted preflight workflow; the pack adds the offline rework content check and the normal pull-request CI as its own gates.

## Merge and closure

The pack merges as the tranche-8 rework's content, and its closure is the record the close gate reads: charter, baseline statement, seven Phase A–D artefacts, five register kinds, delivery contract, WBS deliverable, Phase-G review, project brief, evidence output and closure review. The project row is re-closed only on a green receipt with an approver other than the requester, and the tranche-8 review accepts the close; the un-repeated workspace run stays open as an issue, not as a passed item.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - no unit is recorded for this project in the registry.
- This document's published page: `docs/design/docs/output-01a2292e-a090-7426-b49a-6837cb8b65a7.html`.
