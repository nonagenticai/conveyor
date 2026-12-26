---
document: merqi/wave-e/u7-merqi-site-retirement
version: 1
status: draft
project: W1
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
wave: E
live_status: live-pending
---

# Wave E.6 — merqi-site retirement (U7, local definition)

## Ruling 26 status

Deferred by ruling 26; the owner lifted ruling 26 on 2026-12-22 for **local Wave E definitions
only**. This is local build-out only: **no live writes**, no live state claimed; status
`live-pending`.

## What exists at HEAD

- Measured estate inventory (`docs/plans/web-presence/site-parity-inventory.md`, 2026-12-12):
  - §1 hosts: merqi.nl / www.merqi.nl → tunnel merqi `1b5c0ff2` → `services-istio/merqi-site` →
    `merqi-site:80`, path-routed `merqi-edge:80`; `api.merqi.nl` → `services-istio/merqi-edge`;
    `chat.merqi.nl` → `chat-bridge-merqi:8080`; `merqi-edge` and `chat-bridge-merqi` are
    archived; live image `<registry>/merqi-site:latest@sha256:7cf7ef7b…`.
  - §2.3 probes: `https://merqi.nl/` returns 200; `https://chat.merqi.nl/` 302 → merqi.nl;
    chat bridge health 200; edge health 200; newsletter 503; the site-local `/chat-widget.js` is
    a fork with no chat-bridge widget asset.
  - §4 checklist: repo HEAD `edb061a`; 6 source HTML pages; 32 `dist/` HTML files; 8 locales
    (`ar de en es fr he nl pl`); 4 pages per locale; 32 sitemap `<loc>`; no hreflang; 1 nginx
    `location` block; 1 `http`→`https` 301; security headers CSP allows `api`/`chat.merqi.nl` with
    no HSTS; 3,040 Python LOC / 14 files to remove.
- D12 rulings (`docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md`, rulings 1–16): ruling 10
  English-first cutover, no locale deleted, only re-homed; owner ruling 20 of 2026-12-14 (not in
  D12): all eight locales re-authored eventually and `merqi-site` retires completely, not
  partially; archived `merqi-edge` / `chat-bridge-merqi`
  keep no live reference and stay archived.
- Replacement seams at HEAD: `site.plan`, `site.publish`, `site.publish_page`, `site.verify`,
  `site.inventory_list` (5 `site.*` actions; `crates/actions/src/site/plan.rs`,
  `crates/actions/src/site/publish.rs`, `crates/actions/src/site/verify.rs`);
  `lead.capture` (`crates/actions/src/lead.rs`); `conversations.upsert`,
  `conversations.import_turns` (2 actions; `crates/actions/src/conversations.rs`); `email.send`
  (+ `email_suppression`; `crates/actions/src/email.rs`).
- W1 boundary (`docs/plans/web-presence.md`): conveyor authors, reviews and versions page specs
  and publishes through one seam; the shared `websites` repository renders and serves; the
  conveyor owns neither the harness nor any product runtime.
- This repository holds no `merqi-site` source; the only `merqi-site` strings are test lead
  source labels in `crates/actions/tests/lead_capture.rs` and
  `crates/actions/tests/lead_qualification_handover.rs`. Deployment manifests live outside this
  repository (`gitops-production`) and are not modified here.
- Local retirement guard built in this work package (merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25; not live): the machine-readable
  parity checklist `docs/plans/merqi/wave-e/u7-retirement-parity.json` records all eight locales
  (`ar`, `de`, `en`, `es`, `fr`, `he`, `nl`, `pl`) as `re_authored: false` with status
  `live-pending`, the replacement `site.verify` and release receipt `live-pending`, archived
  helpers `merqi-edge` and `chat-bridge-merqi` archived, old apps sales/marketing/growth/Twenty
  untouched (D4), and `live_retirement_act.performed: false`. The guard
  `scripts/check-merqi-site-retirement.py` validates that checklist and refuses a retirement
  proposal with fewer than all eight locales re-authored, without replacement-path live
  `site.verify` evidence and a release receipt naming the deployed revision, with a live
  reference to an archived helper, or with a touched old application; it performs no live write
  and no live retirement act. The offline harness `scripts/ci/tests/merqi_u7_retirement.sh`
  runs scenarios WVE.6.1–WVE.6.4 with positive and negative fixtures.

## What is absent or designed

- Local parity checklist only: `docs/plans/merqi/wave-e/u7-retirement-parity.json` records the
  eight-locale, replacement-path, archived-helper and old-app parity rows locally, all
  `live-pending` (no locale marked re-authored, no live verify evidence, no release receipt).
  Absent at HEAD: replacement pages authored for the eight locales (English-first); live
  per-route/per-locale re-author status; live `site.verify` evidence or a release receipt naming
  a deployed revision; any live retirement evidence. D12's evidence records that
  `nonagenticai/websites` did not exist at 2026-12-13 and the repository is not in this
  checkout; `merqi-site` code and manifests are outside this repository.
- Designed locally: the retirement sequence — (1) re-author all eight locales
  through conveyor page specs and `websites` `sites/merqi` (English first per D12 ruling 10);
  (2) move the chat widget to the agent site channel and capture leads via `lead.capture`;
  (3) verify no live reference to the archived `merqi-edge` and `chat-bridge-merqi`; (4) only
  after full eight-locale parity retire `merqi-site` (deployment, VirtualService, tunnel/DNS) as
  a live change-controlled act with a release receipt and a live probe; (5) the old sales,
  marketing, growth and Twenty applications stay untouched (D4).

## Local definition

- **Owner:** U7 (merqi joins, stage 9), with W1 for the publishing seam; `merqi-site` retirement
  is a live, change-controlled act outside this repository.
- **Boundary:** no locale is deleted (D12 ruling 10); no partial retirement (owner ruling 20 of
  2026-12-14); the four
  old applications stay untouched (D4); no cluster, DNS, tunnel or traffic change is made from
  this repository or definition set.
- **Gate:** retirement completes only when all eight locales (`ar`, `de`, `en`, `es`, `fr`, `he`,
  `nl`, `pl`) are re-authored and verified through the replacement path, and a live probe and
  release receipt prove the replacement revision. Locally,
  `scripts/check-merqi-site-retirement.py` enforces this gate statically: `--propose` refuses a
  proposal missing any of the eight locales, missing replacement-path live `site.verify`
  evidence (plan, route and locale markers) or a release receipt naming the deployed revision,
  or claiming a live reference to `merqi-edge`/`chat-bridge-merqi`, a touched old application,
  or a live retirement act; `--check` asserts the committed parity checklist is `live-pending`
  with no live retirement act and no deployment, DNS, tunnel or traffic change from this
  repository.

## Acceptance criteria

```gherkin
Feature: merqi-site retires completely only after every locale is re-authored and probed

  @verify=WVE.6.1
  Scenario: a partial locale set refuses retirement
    Given the eight merqi.nl locales ar, de, en, es, fr, he, nl and pl
    When a retirement is proposed with fewer than all eight locales re-authored
    Then the retirement is refused
    And merqi-site retires completely only after all eight locales are re-authored

  @verify=WVE.6.2
  Scenario: the replacement path is proven live before retirement
    Given re-authored pages for the locales served by the replacement path
    When site.verify checks the live markers and the release receipt is recorded
    Then site.verify is green on the plan, route and locale markers
    And the release receipt names the deployed revision

  @verify=WVE.6.3
  Scenario: no live reference to the archived helpers remains and old apps stay untouched
    Given the archived merqi-edge and chat-bridge-merqi repositories
    When the retirement check runs
    Then no live reference to either remains and both stay archived
    And the old sales, marketing, growth and Twenty applications are unchanged (D4)

  @verify=WVE.6.4
  Scenario: this definition set performs no live retirement act
    Given the local Wave E definition set at HEAD
    When the retirement definition is checked
    Then the retirement is marked live-pending
    And no deployment, DNS, tunnel or traffic change is made from this repository
```

Verify: `bash scripts/ci/tests/merqi_wave_e_definitions.sh WVE.6`
Verify: `bash scripts/ci/tests/merqi_u7_retirement.sh`

## Dependencies and blockers

- **U7:** merqi joins (stage 9); `merqi-site` retirement is the U7 retirement act.
- **U1:** the site-parity inventory (#2383, merged per the owner plan); **U2:** provisioning and
  campaign scope; **U3:** `site.*` and `lead.capture`.
- **U4:** the agent site channel and webchat (external `agent` platform); **U5:** the `websites`
  repository (external; W1 #2652 / PR #2707 per `docs/plans/merqi/V2-ROADMAP.md`).
- **W1** (`docs/plans/web-presence.md`), **locales** ([`locales.md`](locales.md)) — the seven
  remaining locales must be re-authored first.
- **D12** ruling 10 (`docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md`) and owner ruling 20
  of 2026-12-14 (D12 records rulings 1–16).
- **Live blockers:** the external `websites` repository, the agent site channel, live page proof
  (#3164, #3337), a live probe and owner approval.

## Live-pending

Status: `live-pending`. `merqi-site` is not retired, no deployment/VirtualService/tunnel/DNS
change has been made, no replacement locale parity has been verified live and no live probe has
been re-run (the inventory measurement is dated 2026-12-12); no live writes were made and no live
state claimed. The local parity checklist, guard and harness are built locally only; every live
clause (replacement pages, live `site.verify`, release receipt, live reference check, retirement
act) remains `live-pending`.

## Non-claims

- No retirement is executed; no cluster, DNS, tunnel or traffic change; `merqi-site` is not
  claimed offline; no parity pass or live probe is claimed; the local guard performs no live
  retirement act.
- No locale is deleted; no `merqi-site` code or manifest exists in this repository; no live run
  is claimed.
- The local guard and parity checklist are not live evidence: no replacement locale page is
  published, no live `site.verify` is green, no release receipt names a deployed revision and
  the live reference check of `merqi-edge`/`chat-bridge-merqi` remains `live-pending`.
