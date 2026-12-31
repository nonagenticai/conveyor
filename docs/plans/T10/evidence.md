# T10 (#3134) — operate SAFe 6.0 and MSP on the live record

Evidence plan for the wave-2 slice on `slice/spec-v2-wave2/3134-t10`. Repository code,
Rust integration proofs and the offline live-governance verifier are delivered here; the
serialised live-record window was executed on 2026-12-21 against tenant `nonagentic` with the
integrated lane binary; every claim below is backed by the committed read-backs in
`docs/evidence/t10/live/`.

## Scenario bindings

Every scenario has one proving integration test in
`crates/actions/tests/t10_live_governance.rs` (real HTTP + fresh Postgres 19). The verifier
`scripts/ci/tests/t10_live_governance.sh <id>` (and `--all`) checks the test exists, is
annotated, asserts and is not ignored, checks the implementation markers and gate clauses,
and runs `scripts/check-t10-cadence-gate.py --self-test`. When
`docs/evidence/t10/live/` contains the committed live read-backs, it also asserts the
live-record outcome for that scenario; `T10_REQUIRE_LIVE=1` makes missing live read-backs
a failure.

| Scenario | Proving test (`crates/actions/tests/t10_live_governance.rs`) | Live read-backs (`docs/evidence/t10/live/`) | State |
|---|---|---|---|
| T10P1.1 | `t10p1_1_pi_cadences_are_approved_timeboxed_and_materialised` | `cadences-list.json`, `approvals.json`, `msp.json` | offline proof green; live read-back green |
| T10P1.2 | `t10p1_2_safe_artefacts_are_typed_linked_rows` | `msp.json`, `architecture.json` | offline proof green; live read-back green |
| T10P1.3 | `t10p1_3_demo_credits_share_the_approval_record` | `msp.json`, `approvals.json`, `credit-lists.json` | offline proof green; live read-back green |
| T10P1.4 | `t10p1_4_retros_close_and_lessons_belong_to_closed_retros` | `msp.json` | offline proof green; live read-back green |
| T10P1.5 | `t10p1_5_cadences_refine_shares_one_implementation` | `msp.json` | offline proof green; live read-back green |
| T10P2.1 | `t10p2_1_tranche_reviews_carry_evidence_and_document` | `msp.json`, `artefacts.json`, `approvals.json`, `tranche-review-list.json` | offline proof green; live read-back green |
| T10P2.2 | `t10p2_2_benefit_profiles_are_six_group_gated_and_register_linked` | `msp.json`, `benefits-list.json`, `approvals.json` | offline proof green; live read-back green |
| T10P2.3 | `t10p2_3_transition_baselines_are_measured_and_plan_names_owner` | `msp.json`, `artefacts.json`, `realization-plan.json` | offline proof green; live read-back green |
| T10P2.4 | `t10p2_4_benefit_status_agrees_with_realisation` | `msp.json`, `programme-health.json`, `metrics-programme.json` | offline proof green; live read-back green |
| T10P2.5 | `t10p2_5_never_refused_gate_flag_has_a_governance_consumer` | `programme-health.json`, `approvals.json` | offline proof green; live read-back green |

Machine-readable binding: `docs/evidence/t10/plan.json`. Exact live input plan generated from
the observed snapshot (`origin/design-pack-data@7867867c`): `docs/evidence/t10/live-plan.json`.

## Schema attribution

R-D05 benefit rows: `benefit_profile`, `benefit_link` and `benefit_transition` are created by
`migrations/0044_plan_spine.sql` (T1); `migrations/0136_benefit_plan_structures.sql` is T10's
extension and adds `governed_asset_benefit_binding` and `benefit_dependency`.

## Code delivered

- **P1.1 PI cadence operations** — `cadences.create`/`cadences.update` carry the timebox,
  tranche and board/card-type metadata; `cadences.approve_plan` records human or delegated
  rule approval; `cadences.plan` / `materialise_pi_tx` materialises against the configured
  board and card type, and `ensure_pi_cadence_tx` resolves the timeboxed ART.
- **P1.2 SAFe artefact actions** — the ten concept actions remain the only writers; the
  snapshot publishes all ten arrays and the test drives each through the HTTP action surface
  (`teams.create`, `tranche_teams.add`, `pi_objectives.create`, `pi_risks.create`,
  `pi_confidence_votes.cast`, `epics.create`, `features.create`, `strategic_themes.create`,
  `value_streams.create`, `value_stream_budgets.create`, `nonfunctional_requirements.create`).
- **P1.3 One demo-credit record** — `credit_demo_record_tx` is the single writer for the
  `cadences.demo` approval row; `cadences.demo`, `cadences.credit_demo` and the worker tick
  all traverse it. The snapshot's `demo_credits` reads the approval rows, never
  `programme_demo_credit`; unaccepted and untyped evidence are refused.
- **P1.4 Retros and lessons** — `retros.record_findings` / `retros.close` close against the
  retro card and lessons; `propose_lesson_tx` attaches an existing unlinked lesson with the
  same statement/fingerprint to the named retro instead of duplicating it.
- **P1.5 One refinement implementation** — `refine_cadence_tx` is called by both
  `cadences.refine` and the worker tick (`apps/server/src/cadence.rs`): it re-scores the
  programme backlog into `meta.wsjf_history`, runs the shared stale/unscorable flagging,
  and materialises the cadence in the same transaction. `refine_backlog_tx` remains for its
  existing tests.
- **P2.1 Tranche reviews** — `tranches.review` requires a published active
  `tranche-review` document, four-class UUID evidence and a pinned `snapshot_sha`;
  `review_tranche_tx` repairs a legacy incomplete same-decision review in place and
  continues to refuse a second complete review. The snapshot projection exposes `document_id`.
- **P2.2 Benefit profiles** — six field-group validation naming missing groups, approval-
  gated `active`/`realized` status via the `benefit_profile` gate, and register links that
  must name a `kind='benefit'` row. `BenefitOut` exposes `register_item_id`.
- **P2.3 Transition baselines and plan owner** — `sync_transition_typed_values_tx` records
  `baseline_measured_at`/`post_measured_at` from readings; `benefits.realization_plan`
  (now a write action) accepts `governed_asset_id` + `post_closure_owner`, validates the
  durable `job` row and merges `meta.post_closure_owner`.
- **P2.4 Status agreement** — `benefit_status_agrees` is shared by the snapshot and
  `metrics.programme`; snapshot rows and programme health report `status_disagreement(s)`.
  The snapshot recognises `evidence.post`/top-level `post_value` so B1/B5's recorded post
  readings make their transitioned/realised state agree with `realized`.
- **P2.5 Never-refused consumer** — `programme_health.governance` reads the tenant approval
  and `gate_refusal` ledgers and lists every gate with decided approvals and no rejection or
  refusal as `broken` (`broken_gates`), clearing when a rejection or refusal is recorded.

## Verification commands

```bash
bash scripts/ci/early-gate.sh
cargo fmt --all -- --check
bash scripts/ci/tests/t10_live_governance.sh T10P1.1
# ... each T10P1.1..T10P2.5, or:
bash scripts/ci/tests/t10_live_governance.sh --all
python3 -I scripts/check-t10-cadence-gate.py --self-test
python3 -I scripts/ci/tests/test_audit_t10.py
```

Rust proofs run in `preflight.yml` (push to the slice branch) and the PR's `ci-public.yml`.
No local compiling cargo is used.

## Live window (lead, after deploy)

Exact inputs are in `docs/evidence/t10/live-plan.json`. The serialised order is:

1. **P1.1** — for each of the 16 PI cadences: `cadences.update` with live If-Match, timebox,
   tranche, merged meta (`board_id` = live board with intake/active lanes; `card_type_code` =
   a live card type such as `development_feature_new`); `cadences.approve_plan` with
   `decision=approve` as the designated human approver (HTTP user token); `cadences.plan`.
2. **P1.2** — create the typed SAFe rows through the registered actions in
   `live-plan.json.safe_artefacts` (team → tranche_team → PI objective/risk/vote; epic →
   feature → NFR; theme; value stream → budget).
3. **P1.3** — call `cadences.credit_demo` for all 216 legacy (cadence, deliverable) pairs;
   capture `cadences.credit_list` per demo cadence in `credit-lists.json`.
4. **P1.4** — update the 14 planned retro cadences with `meta.board_id`/`meta.card_type_code`
   (`coach`), record their findings from the existing lesson rows, close them with
   `retros.close`; attach the four unlinked lessons with `programme_lessons.propose` to the
   closed tranche-0 and tranche-14 retros (the two failed-run lessons carry their live card and
   run ids as the two independent evidence references, with a blank finding key).
5. **P2.1** — create/publish the missing tranche-1 review document (compose + publish gate),
   request/approve one `tranches.review` gate per reviewed tranche (reuse the existing
   approved tranche-1 gate `01a1ffa9-76b2-7956-98ba-c1d0be651017`), then record all 17
   reviews with four-class UUID arrays, pinned snapshot sha and the mapped published
   document id.
6. **P2.2** — create the six missing benefit register rows (B-LOOP, B1, B9-B12), approve
   the `benefit_profile` gate for all 13 profiles, update B3 capabilities/risks and B8 risks
   to arrays, link every profile to a kind='benefit' register row, and set B-LOOP and B3
   status `realized` (approval-gated; their baseline/post readings exist).
7. **P2.3** — record `benefits.baseline` for B9-B12 (the four null baselines), then call
   `benefits.realization_plan` with the approved plan asset
   `01a2417f-ae1e-7122-8190-596dd8a6cd80`, a benefit id and a live tenant `job` id as
   `post_closure_owner`.
8. **P2.5** — record negative-path refusals (invalid tranche-review evidence; invalid
   benefit gate request) and read `approvals.list`, `tranches.review_list`,
   `benefits.list`, `metrics.programme`, the refreshed snapshot `msp.json`,
   `architecture.json`, `artefacts.json` and `programme_health` into
   `docs/evidence/t10/live/`.
9. Run `T10_REQUIRE_LIVE=1 bash scripts/ci/tests/t10_live_governance.sh --all`.

`docs/evidence/rework/T10.json` is regenerated by `scripts/verify-project.py --project T10`
against the fresh snapshot after the live window; its existing cadence-gate content block
and receipt are left as generated until then.

## Live window execution — 2026-12-21 (tenant `nonagentic`)

Executed serially from this slice worktree with `/tmp/live-ops-3136/conveyor-lane` and the
`conveyor-approver` HTTP token (minted per window; never stored in the repository). No
direct SQL writes or hand-edited snapshots were used. The fresh read-only snapshot was
generated with the lane binary at `T08:00:00Z` and the action read-backs were captured
immediately afterwards.

### Actor results

- **P1.1 (16 PI cadences)** — all 16 updated with merged live meta + timebox/tranche/board
  metadata, approved by the human `conveyor-approver` via `cadences.approve_plan`, and
  materialised through `cadences.plan`. Human gate ids:
  - `tranche-0` `01a2977a-2b49-7842-aa05-8dbe561cd1e3`
  - `tranche-1` `01a2977a-5f47-7f23-9f4c-41b67af9680d`
  - `tranche-2` `01a2977b-6712-7ead-bca0-88de903d3eab`
  - `tranche-3` `01a2977b-8ec3-7628-8b54-3d2ee5a854f3`
  - `tranche-4` `01a2977b-bba5-79c7-b929-63116c2235a4`
  - `tranche-5` `01a2977b-eac1-768c-9f69-bcda284124e2`
  - `tranche-6` `01a2977c-2362-72c4-8196-ffc5ebe1e53c`
  - `tranche-7` `01a2977c-5908-7289-aebc-3faac66e316c`
  - `tranche-8` `01a2977c-8f8b-7da1-83cc-a935a5130b8f`
  - `tranche-9` `01a2977c-bd8f-7ef1-b8d2-4bc1d471cffa`
  - `tranche-10` `01a2977a-9712-70f9-ba8e-db2ec1b197c8`
  - `tranche-11` `01a2977a-c931-7ea9-aa96-0f4614d0432d`
  - `tranche-12` `01a2977a-ffb2-7bdb-b54a-abfd24dc5e85`
  - `tranche-13` `01a2977b-337f-7fb7-afe8-477ca5205055`
  - `PI-14` `01a29779-f45f-7ab0-93d9-f82c8322b8ea`
  - `2026-PI-T19F` `01a29779-7a12-7907-9be8-c37a54f1a835`
- **P1.2 (SAFe artefacts)** — all eleven calls succeeded: team
  `01a2977d-10ed-7dc2-8603-dad48ccc18db`, tranche-team
  `01a2977d-228f-76bb-8279-29369e7565f2`, PI objective
  `01a2977d-352a-7ed0-99a8-2439bf1ab837`, PI risk
  `01a2977d-47ac-7606-b1fe-53378530b11f`, confidence vote
  `01a2977d-58c9-73d6-9846-18d4e70a94a2`, epic
  `01a2977d-6ae6-75b0-a12c-e8634f0878d1`, feature
  `01a2977d-7d29-7088-9af7-914da0e77a42`, strategic theme
  `01a2977d-8fe3-7851-b33d-e6acced1371e`, value stream
  `01a2977d-a2be-779f-b3f2-1cc6cb4bf80a`, budget
  `01a2977d-b6a3-75e1-93ad-0303fb61d0f1`, NFR
  `01a2977d-c4cf-7311-b7ac-3475497c8dce`.
- **P1.3 (demo credits)** — all 216 `(cadence, deliverable)` pairs credited through
  `cadences.credit_demo`; each is one `cadences.demo` approval row with copied typed
  evidence. `credit-lists.json` reconciles all 14 demo cadences with the snapshot.
- **P1.4 (retros/lessons)** — all 14 planned retros updated, findings recorded and closed;
  all 15 retros are `closed`. Nine unlinked lessons present during the window (the four in
  the plan plus five failed-run lessons created by concurrent runs) were attached with
  `programme_lessons.propose`; after the window all 42 lessons belong to closed retros and
  none is unlinked. A racing worker tick briefly overwrote two just-closed retros to
  `materialised`; both were re-closed and the guard was fixed in commit `87f1db5f0d`
  (`UPDATE ... AND state = 'planned'`).
- **P2.1 (tranche reviews)** — composed and published tranche-1 review document
  `01a29792-4362-726f-bdb3-8c7a9d1eb9dc` (publish gate
  `01a29792-5d7f-73ab-b4ed-4a5145ec1d85`). The existing tranche-14 review already pointed
  at active draft `01a27955-12d1-739e-a0cb-12ec4b80819b`; that document was published under
  gate `01a29792-9a9a-74a5-9e3a-1e7c5f93e848` rather than re-reviewing. Sixteen reviews were
  repaired in place with four-class UUID evidence, pinned snapshot sha and published
  documents; tranche 0 used new approved gate `01a29792-ec80-7ea9-9fc5-0a2558b62a3d`;
  the other tranches reused their existing approved gates:
  tranche 1 `01a1ffa9-76b2-7956-98ba-c1d0be651017`,
  tranche 2 `01a20224-049e-7379-ac10-198ae966d628`,
  tranche 3 `01a22231-3f22-734a-b99f-f4f2f9fe1fc2`,
  tranche 4 `01a2241f-dd95-7e5b-b896-53c7003915a2`,
  tranche 5 `01a2285a-df5f-76cf-8fd4-50be00568f50`,
  tranche 6 `01a2289f-1739-7856-8d14-2a7cfd6ad86d`,
  tranche 7 `01a22929-7724-721f-943d-9b51ae89edbf`,
  tranche 8 `01a22b14-ab10-7f86-a660-cb7f12565253`,
  tranche 9 `01a22b49-ea21-715e-ab30-a64f361ac4fa`,
  tranche 10 `01a22b81-b342-73c7-a722-20a00910ac83`,
  tranche 11 `01a22c66-7e93-70c2-9fb0-6e0857c1f5d9`,
  tranche 12 `01a22c80-b4c7-7c61-80a1-c6ae9f3bb19a`,
  tranche 13 `01a23b15-35ca-73ef-a33c-76edc3cd9618`,
  tranche 14 `01a27955-d4c0-762c-9dc7-7b54c934df71`.
  The first repair attempt hit a 500 from the new existing-row query ordering by a
  non-existent `created_at`; commit `87f1db5f0d` corrected it to `reviewed_at` and the
  rebuilt lane binary completed all 16 repairs.
- **P2.2 (benefit profiles)** — created benefit register rows for B-LOOP
  `01a29795-a76a-7584-b1b9-afb82570befa`, B1 `01a29795-bcc7-7b24-9c4c-2aa3511594c3`,
  B9 `01a29795-d36a-78ef-ad10-17d2c042134f`, B10 `01a29795-e7c1-7930-8697-74743629297a`,
  B11 `01a29795-f8c4-726a-afa2-f25dddfb9a55`, B12 `01a29796-084e-7bf3-b078-2eda2d93ace0`.
  All 13 `benefit_profile` gates approved (B-LOOP `01a29796-1bad-7f9a-8ee9-d6c1f65a4e1c`,
  B1 `01a29796-3c55-75a6-bac7-e4b84ecb131c`, B10 `01a29796-5346-7953-9b31-df19a063c97a`,
  B11 `01a29796-70e3-7947-b6af-bfb6ba14289b`, B12 `01a29796-8e8f-762e-b036-e0f70bc1044a`,
  B2 `01a29796-ab5c-7c54-94f6-21d7e644476f`, B3 `01a29796-c79b-7090-8f03-d23e41d0f66a`,
  B4 `01a29796-e578-7bfa-96dc-aaf60b8dfaaa`, B5 `01a29796-fe08-75e1-9452-90074aeefee6`,
  B6 `01a29797-24a2-7e12-b751-44d985aaf864`, B7 `01a29797-42f6-7339-99bc-7233ef3dc8fd`,
  B8 `01a29797-6661-74f1-badc-3b0f061fb831`, B9 `01a29797-8940-79b6-8221-3f97f9ca3747`);
  all 13 profiles updated with register links, six-group fixes and B-LOOP/B3 `realized`.
- **P2.3 (baselines / realization plan)** — `benefits.baseline` recorded for B9–B12
  (`01a29799-c0ea-7e44-9e90-7aac595fd816`, `01a29799-d353-7d2c-96d8-914977a11519`,
  `01a29799-e36f-780b-bf6e-ee2440c86260`, `01a29799-f690-76d0-baa9-8bef70e9b5fe`);
  all 13 transitions now carry `baseline_measured_at`. `benefits.realization_plan` set
  `meta.post_closure_owner = 01a2979a-0c6c-73b0-8421-c64a1773455a` on plan asset
  `01a2417f-ae1e-7122-8190-596dd8a6cd80`.
- **P2.5 (negative paths and read-backs)** — invalid `tranches.review` evidence was refused
  422 `tranche_evidence_missing` under gate `01a2979d-94ca-78ac-839c-3d84de21798d`,
  recording refusal row `01a2979d-c24f-7ef9-bc2d-88f97f2bc20e`; the invalid
  `benefit_profile` request was refused 422 and recorded refusal row
  `01a2979d-8289-7c27-9966-4503f7f61135`. `programme_health.governance` reports
  `tranches.review` (18 approved / 2 refused) and `benefit_profile` (13 approved / 1
  refused) as `ok`, with 24 never-refused gates reported `broken`.
  Read-backs written: `msp.json`, `architecture.json`, `artefacts.json`,
  `programme-health.json`, `cadences-list.json`, `credit-lists.json`,
  `tranche-review-list.json`, `benefits-list.json`, `realization-plan.json`,
  `metrics-programme.json`, `approvals.json`.

`T10_REQUIRE_LIVE=1 bash scripts/ci/tests/t10_live_governance.sh --all` returns exit 0 with
all ten scenario checks green.
