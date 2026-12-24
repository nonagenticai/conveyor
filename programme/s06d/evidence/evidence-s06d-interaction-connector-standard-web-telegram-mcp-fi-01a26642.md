---
document_id: "01a26642-276f-7161-93ed-b69022e6bc68"
version: 1
title: "Evidence — S06d Interaction connector standard — web, Telegram, MCP first"
project: "S06d"
unit: "S06d"
category: "evidence"
published_at: "2026-12-11T18:13:02.484784+00:00"
---

# Evidence — S06d Interaction Connector Standard (retrospective, 2026-11-28)

## Claim

S06d delivers the interaction connector standard: web, Telegram and MCP are three instances of one class, the next connector is one ConnectorSpec plus one binding row, one inbound route and one shared command grammar serve them, one multicast dispatcher offers a pending approval to every eligible channel, the first terminal response expires the losing deliveries and sends one closure notice, and the tenant-admin grant matrix cannot widen the computed machine floor.

## Evidence

The tree carries `crates/actions/src/channel/mod.rs`, `command.rs` and the `connectors/` adapters; `crates/api/src/routes/channels.rs` is the single inbound route; `apps/server/src/worker.rs` runs interaction.dispatch and interaction.close; `crates/actions/src/control/channels.rs` holds the seven channels actions; and `migrations/0038_s06d_connector_standard.sql` is the DDL. The suites are `crates/api/tests/channel_inbound.rs`, `crates/api/tests/channel_policy.rs` and `apps/server/tests/interaction_dispatch.rs`.

## Verification

The slice plan's §5 gate result at `99ed39f` plus the five-failure fix is the recorded verdict: clippy and fmt clean, the served lock OK, and every affected binary re-run green (`conveyor-api --lib`, `externals_declared`, `kata_role`, `channel_inbound`, `channel_policy`, `conveyor-server --test prune`, `interaction_dispatch`, `conveyor-store --lib`). The receipt for this pack is `docs/evidence/rework/S06d.json`, green on the 17 checks in `acceptance/programme/S06d.toml` at the 2026-11-28 snapshot.

## Links

The plan is `docs/plans/slices/S06d-connector-standard.md`; the manifest is `acceptance/programme/S06d.toml`; the migration is `migrations/0038_s06d_connector_standard.sql`; the policy suite is `crates/api/tests/channel_policy.rs`; the dispatch suite is `apps/server/tests/interaction_dispatch.rs`. The project row is `01a1d039-0d2b-7b80-93fe-c1daf60c5c1f` on the programme record, and the pack's decision authority is the standing delegation this review cites.

## Gap

Two limits are recorded. The five-failure fix was verified binary by binary, and the full workspace suite was not repeated end-to-end afterwards, so a regression outside the affected binaries is not excluded by the recorded gate. And the two shipped adapters are Telegram and the JSON webhook; the web and MCP instances are the human session and the licence principal rather than new adapter code, so a future platform still has to land its own parser. Neither limit is claimed closed.
