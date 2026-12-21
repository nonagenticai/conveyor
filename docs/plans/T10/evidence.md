# T10 (#3134) — operate SAFe 6.0 and MSP on the live record

Evidence plan for the wave-2 slice on `slice/spec-v2-wave2/3134-t10`. Repository code,
Rust integration proofs and the offline live-governance verifier are delivered here; the
serialised live-record window is executed by the lead after the slices integrate and the
engine deploy is live. Nothing in this document claims live acts that have not happened.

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
| T10P1.1 | `t10p1_1_pi_cadences_are_approved_timeboxed_and_materialised` | `cadences-list.json`, `approvals.json`, `msp.json` | offline proof green; live pending |
| T10P1.2 | `t10p1_2_safe_artefacts_are_typed_linked_rows` | `msp.json`, `architecture.json` | offline proof green; live pending |
| T10P1.3 | `t10p1_3_demo_credits_share_the_approval_record` | `msp.json`, `approvals.json`, `credit-lists.json` | offline proof green; live pending |
| T10P1.4 | `t10p1_4_retros_close_and_lessons_belong_to_closed_retros` | `msp.json` | offline proof green; live pending |
| T10P1.5 | `t10p1_5_cadences_refine_shares_one_implementation` | `msp.json` | offline proof green; live pending |
| T10P2.1 | `t10p2_1_tranche_reviews_carry_evidence_and_document` | `msp.json`, `artefacts.json`, `approvals.json`, `tranche-review-list.json` | offline proof green; live pending |
| T10P2.2 | `t10p2_2_benefit_profiles_are_six_group_gated_and_register_linked` | `msp.json`, `benefits-list.json`, `approvals.json` | offline proof green; live pending |
| T10P2.3 | `t10p2_3_transition_baselines_are_measured_and_plan_names_owner` | `msp.json`, `artefacts.json`, `realization-plan.json` | offline proof green; live pending |
| T10P2.4 | `t10p2_4_benefit_status_agrees_with_realisation` | `msp.json`, `programme-health.json`, `metrics-programme.json` | offline proof green; live pending |
| T10P2.5 | `t10p2_5_never_refused_gate_flag_has_a_governance_consumer` | `programme-health.json`, `approvals.json` | offline proof green; live pending |

Machine-readable binding: `docs/evidence/t10/plan.json`. Exact live input plan generated from
the observed snapshot (`origin/design-pack-data@7867867c`): `docs/evidence/t10/live-plan.json`.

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
