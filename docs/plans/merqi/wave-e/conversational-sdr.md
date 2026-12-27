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
- Local Wave E.1 build-out landed and is registered at HEAD (source-complete; Rust tests
  verified in PR #3449 CI (`b9b96f9849`), deployed 2026-12-25; commit `d89a876a4b` wired the
  module, ledger and registry mirrors): `crates/store/src/sdr.rs`, `crates/actions/src/sdr.rs`,
  `crates/actions/tests/sdr.rs`, `migrations/0248_sdr_conversation.sql`,
  `scripts/ci/tests/merqi_wave_e_sdr.sh`. The five `sdr.*` actions (`sdr.policy_set`,
  `sdr.policy_get`, `sdr.conversation_export`, `sdr.qualify`, `sdr.handover`) are declared in
  `docs/design/data/actions.json`, merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25, and not live.

## What is absent or designed

- Absent or designed at HEAD: `website.*` action namespace (0 names in
  `docs/design/data/actions.json`), no webchat or widget route/asset in `crates/api/` or
  `apps/web/`, and the external `agent` platform owns the SDR runtime. Before this local
  build-out no `sdr.*` action existed (0 names); the local source family, migration `0248` and
  registration now exist at HEAD, verified in PR #3449 CI (`b9b96f9849`), deployed 2026-12-25, and are not live.
- Designed locally (not built live): an SDR conversation is an external agent-platform session
  whose transcript is stored in conveyor via `conversations.upsert` +
  `conversations.import_turns`, with the conversation anchored to its subject
  (`migrations/0223_conversation_surface.sql`); a lead raised in conversation goes through
  `lead.capture` → `lead.qualify` → `lead.handover` with consent enforced; the agent platform
  owns the webchat runtime and conveyor owns the record.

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
    When sdr.qualify scores it and sdr.handover runs with an active owner
    Then one lead_handover record carries the score, evidence and source and card.updated is emitted
    And an unanchored conversation resolves its card from the qualification and a lead without consent or a qualified band is refused

  @verify=WVE.1.3
  Scenario: the SDR is not claimed live and stays behind ruling 26
    Given the local Wave E definition set at HEAD
    When the definition is checked
    Then no sdr.* or website.* action is claimed as shipped
    And the live clause is marked live-pending with no live writes

  @verify=WVE.1.4
  Scenario: the SDR policy is stored, read back and validated fail-closed
    Given a tenant with no SDR policy
    When sdr.policy_get reads it, or sdr.qualify runs without one, or sdr.policy_set receives an invalid policy
    Then sdr.policy_get refuses 404 and sdr.qualify refuses 409 with sdr_policy_missing before any row
    And an invalid policy refuses 422 and a valid policy carries its threshold, channels, required criteria and true no_outbound_send

  @verify=WVE.1.5
  Scenario: the SDR qualification loop enforces policy, suppression and rule validation
    Given a tenant SDR policy and a web_chat conversation anchored to a lead card
    When sdr.qualify scores the criteria against the policy
    Then both a lead_qualification row and an sdr_qualification snapshot exist
    And a disallowed channel, missing required criterion, invalid rule or suppressed address is refused

  @verify=WVE.1.6
  Scenario: the conversation-to-handover procedure fails closed and never self-approves
    Given an SDR-qualified conversation, an optional pre-existing lead_handover, and a lead without consent, an unqualified band or a suppressed address
    When sdr.handover runs
    Then every fail-closed check runs before the existing-record replay, the lead_handover link path and the create path
    And the request is refused and no handover row or outbound send is written
    And a machine principal naming itself as owner is refused with sdr_self_approval

  @verify=WVE.1.7
  Scenario: SDR records are tenant-isolated under FORCE RLS
    Given two tenants, one with a policy, exported conversation, qualification and handover
    When the second tenant reads or acts on the first tenant's ids and external ids
    Then every read or write is refused or returns nothing
    And FORCE RLS hides every SDR table from the schema owner without a tenant scope
```

Verify: `bash scripts/ci/tests/merqi_wave_e_definitions.sh WVE.1`
Verify (local SDR harness): `bash scripts/ci/tests/merqi_wave_e_sdr.sh`
Verify (Rust tests; verified in PR #3449 CI (`b9b96f9849`), deployed 2026-12-25):
`crates/actions/tests/sdr.rs` binds the same WVE.1.1–WVE.1.7 ids; the crate merges its
integration tests into the `integration` target (`crates/actions/Cargo.toml` sets
`autotests = false`), so the preflight/CI command is `cargo test -p conveyor-actions --test
integration sdr::wve_` — never a local gate.

## Dependencies and blockers

- **Blocked by ruling 26** (deferred) — activation needs **owner approval**; the 2026-12-22 lift
  covers local definitions only.
- **External:** the agent site channel / webchat runtime and conversation export on the external
  `agent` platform (#128/#131/#132), per `docs/plans/merqi/V2-ROADMAP.md`.
- **Local seams:** `conversations.*` (#2572; migration `migrations/0223_conversation_surface.sql`),
  `lead.*` (#2916 shipped Wave D D4), Wave D live proof, M4, M8 strategy and claims.
- **Live blockers:** **#3164** (C-U6 published-model bindings), **#3337** (tenant A strategy +
  brand content package), the Wave D live run and owner approval.
- **Local build-out registration (landed at HEAD in `d89a876a4b`):**
  `crates/actions/src/lib.rs` (`pub mod sdr;`), `crates/store/src/lib.rs` (`pub mod sdr;`),
  `crates/store/src/migrate.rs` ledger line `(248, "sdr conversation".to_owned()),`,
  `docs/design/data/actions.json`, `crates/actions/tests/registry.rs` expected set,
  `crates/actions/tests/parity_http_mcp.rs` samples and the guarded append-only block in
  `scripts/grants-runtime.sql` — all present at HEAD; the actions remain local, not live.

## Live-pending

Status: `live-pending`. The local source family is registered at HEAD (`d89a876a4b`), but no
conversation upsert or import, no webchat session, no SDR qualification or handover has run
live; no live writes were made and no live state claimed. Blocked by owner approval, #3164,
#3337 and the Wave D live run.

## Non-claims

- SDR is not live and not a V1 capability (ruling 26 deferred it); the local source family is
  registered at HEAD (module, ledger, `actions.json`, registry/parity tests, grants) and
  verified in PR #3449 CI (`b9b96f9849`), deployed 2026-12-25.
- No `sdr.*` or `website.*` action is claimed live or shipped; the agent site channel is on the
  external `agent` platform and is not claimed to run in conveyor.
- No live conversation, lead, qualification, export or handover row is claimed.

## Local implementation (build-out) — verified in PR #3449 CI (`b9b96f9849`), deployed 2026-12-25

Landed in this worktree and registered at HEAD in `d89a876a4b`; compile and runtime verdict is from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25 and is **not claimed** here.

- **Actions** (`crates/actions/src/sdr.rs`): `sdr.policy_set`, `sdr.policy_get`,
  `sdr.conversation_export`, `sdr.qualify`, `sdr.handover` — all `kind = "internal"`,
  `tenancy = "tenant"`, `effect` read/write (never send), no approval row written or decided.
  `sdr.handover` runs every fail-closed check (policy, qualified band, consent, suppression,
  self-approval, active owner) before the existing-record replay, the existing-`lead_handover`
  link path and the create path; the link path requires the existing handover to reference the
  SDR qualification's `lead_qualification_id` (`sdr_handover_conflict` otherwise). The card is
  resolved from an explicit `card_id`, the conversation anchor, or the qualification's card.
- **Store** (`crates/store/src/sdr.rs`): policy upsert/read, content-hashed export insert/replay,
  ordered conversation-turn read, append-only SDR qualification snapshots and the conversation
  handover link; every query binds `tenant_id`.
- **Migration** `migrations/0248_sdr_conversation.sql`: `sdr_policy`,
  `sdr_conversation_export`, `sdr_qualification`, `sdr_handover`, each with RLS ENABLE + FORCE
  and a `tenant_isolation` policy; `no_outbound_send` pinned true by CHECK on the policy and
  handover tables; `sdr_conversation_export` unique on `(tenant_id, conversation_id,
  content_hash)`; `sdr_handover` unique on `(tenant_id, conversation_id)`.
- **Tests** (`crates/actions/tests/sdr.rs`): source-complete scenarios WVE.1.1–WVE.1.7, including
  the `card.updated` event assertion, the unanchored-conversation qualification-card fallback and
  the pre-existing `lead_handover` link-path fail-closed cases; runtime CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25 — never
  claimed compiled or run in this session.
- **Harness** (`scripts/ci/tests/merqi_wave_e_sdr.sh`): offline static assertions for
  WVE.1.1–WVE.1.7 plus negative fixtures (tampered migration, action source, doc, test and store
  are refused), printing `ok: <id>` and exiting 0 on pass.
- **BDD delivery item** (below): story, Gherkin `@verify`, INVEST Definition of Ready and
  per-scenario Definition of Done with local commands and observed exit codes.

## BDD delivery item

**Story**

As a tenant's marketing operator, I want a web_chat SDR conversation to export, qualify and hand
over a consented lead through the existing lead seam, so that the deferred conversational SDR
capability is locally ready to activate without a second conversation store, outbound send or
live claim.

**Gherkin acceptance criteria**

```gherkin
Feature: a conversational SDR transcript becomes a qualified, consented lead handover

  @verify=WVE.1.1
  Scenario: a conversation exports as one ordered tenant transcript
    Given a web_chat conversation with imported turns
    When sdr.conversation_export runs and is replayed
    Then the export carries the ordered turns and content hash
    And the replay writes nothing and returns the same snapshot

  @verify=WVE.1.2
  Scenario: a conversation lead qualifies and hands over with consent
    Given an SDR policy, a web_chat conversation and a consented lead card
    When sdr.qualify and sdr.handover run with an active owner, with or without a conversation card anchor
    Then one lead_qualification and one lead_handover row carry the score, evidence and source
    And the existing lead.handover_get read returns the same handover and card.updated is emitted

  @verify=WVE.1.3
  Scenario: the SDR stays local and not live
    Given the local Wave E.1 definition and source
    When the definition and harness are checked
    Then live_status remains live-pending with no live writes
    And no website.* or send action is declared

  @verify=WVE.1.4
  Scenario: the SDR policy is validated fail-closed
    Given a tenant with no SDR policy
    When sdr.policy_get reads it, or sdr.qualify runs without one, or an invalid policy is set
    Then sdr.policy_get refuses 404, sdr.qualify refuses 409 with sdr_policy_missing, and invalid settings refuse 422
    And a valid policy is stored with version 1 and no_outbound_send true

  @verify=WVE.1.5
  Scenario: the qualification loop enforces policy and suppression
    Given a policy with an allowed channel and required criteria
    When sdr.qualify runs on a disallowed channel, missing criterion or suppressed lead
    Then it refuses and writes no qualification row
    And a valid run writes a lead_qualification row and an sdr_qualification snapshot

  @verify=WVE.1.6
  Scenario: handover refuses unsafe and self-approved handovers on every path
    Given a qualified conversation with or without a pre-existing lead_handover whose lead lacks consent, is unqualified or suppressed
    When sdr.handover runs, including as a machine principal naming itself
    Then each request is refused before the replay, link and create paths with no sdr_handover row and no outbound send
    And the machine self-approval refusal is sdr_self_approval and a mismatched pre-existing handover is sdr_handover_conflict

  @verify=WVE.1.7
  Scenario: SDR records are tenant-isolated
    Given two tenants and SDR rows in the first
    When the second tenant reads or acts on the first tenant's ids
    Then every access is refused or empty
    And FORCE RLS hides every SDR table from the schema owner without a tenant scope
```

**INVEST Definition of Ready**

| Criterion | Question | Evidence |
|---|---|---|
| Independent | Does it land without another unit's files? | The six SDR files are self-contained; the shared registration lines (`lib.rs`, `migrate.rs`, `actions.json`, registry/parity tests, grants) landed at HEAD in `d89a876a4b`. |
| Negotiable | Is the outcome fixed while the implementation is settled at delivery? | Fixed outcomes are the WVE.1.1–WVE.1.7 scenarios; action/store internals remain implementation detail. |
| Valuable | Does the `so that` name a benefit or a named gap? | Removes the deferred conversational SDR gap locally: export, policy/qualification loop and conversation-to-handover with no second store or outbound send. |
| Estimable | Are the baseline, the files and the acceptance command named? | Baseline: existing `conversations.*`/`lead.*` seams; files listed under Local implementation; harness `scripts/ci/tests/merqi_wave_e_sdr.sh`. |
| Small | One unit, one branch, one PR. | One Wave E.1 work package on lane `lane/architecture-buildout`; five actions, four tables, one migration, one test file, one harness. |
| Testable | Does every scenario carry `@verify`? | Every scenario above carries `@verify=WVE.1.1`–`@verify=WVE.1.7`, bound in `crates/actions/tests/sdr.rs` and the offline harness. |

**Definition of Done — one row per scenario**

| Scenario | Evidence at completion | Verify: |
|---|---|---|
| WVE.1.1 | `sdr_conversation_export` RLS + content-hash key, ordered turn read, idempotent replay; harness green | `bash scripts/ci/tests/merqi_wave_e_sdr.sh WVE.1.1` — exit 0 |
| WVE.1.2 | reused `lead_qualification`/`lead_handover` rows, card meta/comment with `card.updated` event assertion in the test, unanchored qualification-card fallback test, zero send rows; harness green | `bash scripts/ci/tests/merqi_wave_e_sdr.sh WVE.1.2` — exit 0 |
| WVE.1.3 | `live_status: live-pending`, no live writes, no website.* or send action; definitions harness green | `bash scripts/ci/tests/merqi_wave_e_sdr.sh WVE.1.3` and `bash scripts/ci/tests/merqi_wave_e_definitions.sh WVE.1` — exit 0 |
| WVE.1.4 | policy upsert with version bump, threshold/channel/criteria validation, `sdr.policy_get` missing 404, `sdr.qualify` missing 409 (`sdr_policy_missing`); harness green | `bash scripts/ci/tests/merqi_wave_e_sdr.sh WVE.1.4` — exit 0 |
| WVE.1.5 | policy/suppression/rule refusals with no rows, dual qualification writes; harness green | `bash scripts/ci/tests/merqi_wave_e_sdr.sh WVE.1.5` — exit 0 |
| WVE.1.6 | pre-existing `lead_handover` link path fails closed (qualified links deduplicated; unqualified/consent-withdrawn/suppressed/self-owner refused; mismatch `sdr_handover_conflict`), advisory lock keys asserted statically in the harness, no approval/send; harness green | `bash scripts/ci/tests/merqi_wave_e_sdr.sh WVE.1.6` — exit 0 |
| WVE.1.7 | four tables RLS ENABLE+FORCE + tenant_isolation, tenant-bound queries, FORCE RLS owner test; harness green | `bash scripts/ci/tests/merqi_wave_e_sdr.sh WVE.1.7` — exit 0 |

Rust source/test evidence (`crates/actions/tests/sdr.rs`) is source-complete; the compile and runtime verdict is from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25.
