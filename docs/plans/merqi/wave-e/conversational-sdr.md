---
document: merqi/wave-e/conversational-sdr
version: 1
status: draft
project: M4
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
wave: E
live_status: live-pending
---

# Wave E.1 — Conversational SDR (local definition)

## Ruling 26 status

Deferred by ruling 26; the owner lifted ruling 26 on 2026-12-22 for **local Wave E definitions
only**. This is local build-out only: **no live writes**, no live state claimed; status
`live-pending`.

## What exists at HEAD

- Transcript store actions: `conversations.upsert` and `conversations.import_turns` (2
  `conversations.*` actions in `docs/design/data/actions.json`; source
  `crates/actions/src/conversations.rs`). `conversations.upsert` creates or updates a
  conversation by tenant-unique `external_id` with a `channel` (`web_chat`, `chat`, …);
  `conversations.import_turns` imports turns idempotently on `(conversation_id, seq)` and refuses
  a colliding turn with 409.
- Transcript tables: `conversation` and `conversation_turn` (`migrations/0018_copilot.sql`);
  external columns `external_id`, `channel`, `external_customer_ref`, `meta`
  (`migrations/0186_conversation_external.sql`); subject/seat binding `subject_kind`,
  `subject_id`, `position_id` (`migrations/0223_conversation_surface.sql`).
- Existing capture, qualification and handover seams: `lead.capture`, `lead.qualify`,
  `lead.handover`, `lead.intake` and the reads `lead.qualification_get`, `lead.handover_get`,
  `lead.handover_list` (7 `lead.*` actions; `crates/actions/src/lead.rs`,
  `crates/actions/src/lead_handover.rs`; `migrations/0192_lead_capture.sql`,
  `migrations/0212_lead_qualification_handover.sql`).
- Site and placement surfaces: `site.plan`, `site.publish`, `site.publish_page`, `site.verify`,
  `site.inventory_list` (5 `site.*` actions; `crates/actions/src/site/plan.rs`,
  `crates/actions/src/site/publish.rs`, `crates/actions/src/site/verify.rs`) and
  `webdesign.redesign`, `webdesign.refine` (2 actions; `crates/actions/src/produce/webdesign.rs`).
- Agent execution: `agent.run` exists in `docs/design/data/actions.json`; the copilot chat
  transport exemption is recorded in `crates/actions/src/agent_surface.rs`; copilot routes live in
  `crates/api/src/copilot/mod.rs`.
- The agent site channel / webchat widget (agent #128/#131/#132 — website actions, conversation
  export, CSP-safe widget) is on the external `agent` platform, cited in
  `docs/plans/merqi/V2-ROADMAP.md` and measured in
  `docs/plans/web-presence/site-parity-inventory.md` (§1, §2.2, §3.1); it is not a conveyor
  action or crate in this repository.

## What is absent or designed

- Absent at HEAD: no `sdr.*` action namespace (0 names in `docs/design/data/actions.json`), no
  `website.*` action namespace (0 names), no webchat or widget route/asset in `crates/api/` or
  `apps/web/`, no conversation export action in conveyor (only `conversations.upsert` and
  `conversations.import_turns`), no SDR conversation policy or qualification loop, and no
  conversation-to-handover procedure.
- Designed locally (not built): an SDR conversation is an external agent-platform session whose
  transcript is stored in conveyor via `conversations.upsert` + `conversations.import_turns`,
  with the conversation anchored to its subject (`migrations/0223_conversation_surface.sql`); a
  lead raised in conversation goes through `lead.capture` → `lead.qualify` → `lead.handover` with
  consent enforced; the agent platform owns the webchat runtime and conveyor owns the record.

## Local definition

- **Owner:** M4 (deferred by ruling 26). **Activation:** owner approval lifts ruling 26 for build.
- **Boundary:** the SDR is a conversational front end that captures and qualifies a lead and
  produces one handover record; it is **not** a sales pipeline (ruling 26), issues no outbound
  send, syncs no external CRM (D4) and adds no second conversation store.
- **Seams:** transcript → `conversations.*`; capture → `lead.capture`; score → `lead.qualify`;
  handover → `lead.handover`; placement → `site.*` / `webdesign.*`; runtime → external `agent`
  site channel.

## Acceptance criteria

```gherkin
Feature: a conversational SDR transcript becomes a qualified, consented lead handover

  @verify=WVE.1.1
  Scenario: a webchat conversation is stored as one tenant transcript
    Given a tenant and an external conversation identifier from a web_chat channel
    When conversations.upsert and conversations.import_turns store the conversation and its turns
    Then one conversation and its ordered turns exist for that tenant
    And an identical replay writes nothing

  @verify=WVE.1.2
  Scenario: a conversation-derived lead is qualified and handed over only with consent
    Given a lead captured from the conversation with consent_to_contact recorded
    When lead.qualify scores it and lead.handover runs with an active owner
    Then one lead_handover record carries the score, evidence and source
    And a lead without consent or a qualified band is refused

  @verify=WVE.1.3
  Scenario: the SDR is not claimed live and stays behind ruling 26
    Given the local Wave E definition set at HEAD
    When the definition is checked
    Then no sdr.* or website.* action is claimed as shipped
    And the live clause is marked live-pending with no live writes
```

Verify: `bash scripts/ci/tests/merqi_wave_e_definitions.sh WVE.1`

## Dependencies and blockers

- **Blocked by ruling 26** (deferred) — activation needs **owner approval**; the 2026-12-22 lift
  covers local definitions only.
- **External:** the agent site channel / webchat runtime and conversation export on the external
  `agent` platform (#128/#131/#132), per `docs/plans/merqi/V2-ROADMAP.md`.
- **Local seams:** `conversations.*` (#2572; migration `migrations/0223_conversation_surface.sql`),
  `lead.*` (#2916 shipped Wave D D4), Wave D live proof, M4, M8 strategy and claims.
- **Live blockers:** **#3164** (C-U6 published-model bindings), **#3337** (tenant A strategy +
  brand content package), the Wave D live run and owner approval.

## Live-pending

Status: `live-pending`. No conversation upsert or import, no webchat session, no SDR
qualification or handover has run live; no live writes were made and no live state claimed.
Blocked by owner approval, #3164, #3337 and the Wave D live run.

## Non-claims

- SDR is not shipped, not live and not a V1 capability (ruling 26 deferred it).
- No `sdr.*` or `website.*` action exists in this repository; the agent site channel is on the
  external `agent` platform and is not claimed to run in conveyor.
- No live conversation, lead, qualification or handover row is claimed.
