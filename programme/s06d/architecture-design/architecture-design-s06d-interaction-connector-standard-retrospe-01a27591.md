---
document_id: "01a27591-5b00-748d-bb70-104c3f010111"
version: 1
title: "Architecture Design — S06d Interaction Connector Standard (retrospective, 2026-11-29)"
project: "S06d"
unit: ""
category: "architecture-design"
published_at: "2026-12-14T17:38:17.120355+00:00"
---

# Architecture Design — S06d Interaction Connector Standard (retrospective, 2026-11-29)
## Context and boundary

In scope are `crates/actions/src/channel/{mod,command}.rs`, `crates/actions/src/channel/connectors/{mod,telegram,webhook}.rs`, `crates/actions/src/control/channels.rs`, the `Authority::Channel` and `machine_forbidden` rules in `invoke` and `spec`, the store modules for interaction, RBAC, channel and delivery, the single inbound route in `crates/api/src/routes/channels.rs`, and the dispatch and close worker in `apps/server/src/worker.rs`. Out of scope are per-connector environment variables, a se…

The boundary is the member's own product surface and the record rows this rework writes; no other project's files are touched.

## Aggregates, tables and actions

The design is the delivered one: the member's product surfaces named in the SoAW, the register and WBS rows the factory writes, and the actions the acceptance manifest exercises. The acceptance checks are: S06d-project; S06d-baseline; S06d-charter; S06d-closure-outputs; S06d-contract; S06d-review; S06d-closure-gate; S06d-waivers; S06d-pi-cadence; S06d-pi-plan; S06d-pi-objectives; S06d-lessons; S06d-wsjf; S06d-demo-credits; S06d-product; S06d-artefact-standard; S06d-rework.

## Decisions

S06d delivers the interaction connector standard: one ConnectorSpec per kind, one binding row validated by the kind's schema, one inbound route, one shared command grammar, one multicast dispatcher with a first-response close, and a tenant-admin grant matrix over a machine floor that cannot be granted. Config and credentials are Postgres rows; there are no per-connector environment variables, and the web channel carries no machine grants.

The Phase-G review level is `compliant`: This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and it names every open package this pack resolves rather than leaving them implicit. The absent or partial records are std-delivery-user-stories-s06d:S06d, std-delivery-acceptance-criteria-s06d:S06d, std-delivery-definition-of-ready-s06d:S06d, std-delivery-definition-of-done-s06d:S06d, std-pmp-change-control-s06d:S06d, std-pmp-project-b…

## Acceptance

The gate is the slice plan's §5 result at `99ed39f` plus the five-failure fix: clippy and fmt clean, the served OpenAPI lock OK, and every affected binary re-run green (`conveyor-api --lib`, `externals_declared`, `kata_role`, `channel_inbound`, `channel_policy`, `conveyor-server --test prune`, `interaction_dispatch`, `conveyor-store --lib`). The full workspace suite was not repeated end-to-end after the fixes, and that is recorded as a limitation rather than a pass.

## Architecture artefacts

- Stakeholder Map — S06d Interaction Connector Standard (Phase A)
- Driver/Goal/Objective Catalog — S06d Interaction Connector Standard (Phase A)
- Requirements Catalog — S06d Interaction Connector Standard (Phase A)
- Solution Concept Diagram — S06d Interaction Connector Standard (Phase A)
- Business Capability Map — S06d Interaction Connector Standard (Phase B)
- Data Entity/Data Component Catalog — S06d Interaction Connector Standard (Phase C)
- Technology Standards Catalog — S06d Interaction Connector Standard (Phase D)
