# S21 step 10 — the L1 laya gate: receipt

Issue #656 · original PR #674 (`a94d2634`) · restored on `lane/self-development` at `f949edf451`
· ADR `0018-l1-laya-provenance` · CONTRACT §28 · S21 §22 · resolves rework `v1-w1c-3`,
`v1-w1c-4`, `v1-w1c-5`

**State: restored and statically validated; compile/test validation deferred.** The tree below is
what `crates/actions/src/ladder/mod.rs`, `crates/actions/src/ladder/laya.rs` and
`crates/actions/src/executor/internal_agent.rs` implement. No suite pass is claimed in this
receipt: the compile/lint/test verdict is `preflight.yml` / CI, which this restore session did
not run.

## What changes at this level

Before: `ladder.evaluate` read `answer`, `confidence`, `latency_ms` and `probabilities` from its
request body and wrote `rung = 'laya'`, so a `governance:write` caller could record an L1 decision
it had invented; options were inline request text; an outage could not become `gate_unavailable`;
and nothing could stop a case being asked.

After: the ladder builds the case from the effective policy, the tenant's laya config and the
authored option set; `laya.classify` performs the external `POST /v1/systemone` call (bearer from
the sealed `laya.token`); `ladder.evaluate` rebuilds the same document, requires a successful 200
`laya.classify` replay plus invocation for that exact request hash, and records the decision from
that exchange. A caller-supplied verdict is refused; options come only from
`decision_options.create|update|publish|refine|get`; an outage leaves either no decision row
(caller applies the policy) or, when a recorded call completed without a readable answer, an
unavailable decision with `meta.gate_unavailable = true`; and a policy whose `fire_when` does not
hold is not asked.

## Contract surface (static, current tree)

| Action / refusal | Meaning |
|---|---|
| `ladder.prepare` | Builds `{model, state, questions}` and its `fnv1a64:…` idempotency request hash; writes nothing |
| `laya.classify` | External action; posts `/v1/systemone`; records the idempotency replay and `action_invocation` |
| `ladder.evaluate` 201 | One `decision` with `rung='laya'`; answer/confidence/probabilities from the stored response, `latency_ms` from the invocation's `duration_ms`, `meta.laya_call_key` / `laya_invocation_id` / `case_sha256`, pinned option set version/hash and policy/refinement/laya-config versions |
| `422 caller_supplied_verdict` | `answer`, `confidence`, `probabilities` or `latency_ms` in the request; no decision row |
| `422 laya_call_unverified` | Call key with no completed 200 exchange: miss, failed replay, in-flight, another case's recorded body, missing invocation or mismatched invocation hash; no decision row |
| `422 invalid_input` (`errors[0].code = inline_options`) | Inline `options` on `ladder.prepare` or `ladder.evaluate`; no decision row |
| `422 laya_answer_not_in_options` | Choice answer outside the authored option set; no decision row |
| `409 option_set_missing` | Policy declares `meta.question_type = "choice"` with no authored set |
| `409 case_not_fired` | Policy `fire_when` does not hold for the case; no call, no decision row |
| `503 gate_unavailable` | Recorded 200 call completed without a readable answer; outcome follows `fail_policy`/`action`; the invocation boundary records one rule-rung `unavailable` decision with `meta.gate_unavailable = true` |

Options are authored and versioned rows (`decision_option_set` / `decision_option_set_option`;
tenant set shadows the platform library set; hidden options never reach the wire). The issue's
P2.4 name `decision_option_sets.set` is the retired pre-#526-rework action: the live registry
names are `decision_options.create`, `.update`, `.publish`, `.refine`, `.get`. The executor gate
path is `ladder.prepare` → `laya.classify` → `ladder.evaluate`; on an unreadable/outage judge the
executor applies `fail_policy` itself and writes no decision row (issue #656 P3).

## Test inventory (static; not executed in this session)

| File | Static count / relevant tests |
|---|---|
| `crates/actions/tests/ladder_laya.rs` | 12 tests: `the_precheck_call_records_the_case`, `evaluate_derives_the_verdict_from_the_recording`, `a_caller_supplied_confidence_is_refused`, `a_call_for_another_case_is_refused`, `the_question_comes_from_the_authored_set`, `an_answer_outside_the_set_is_refused`, `a_case_without_an_authored_set_is_refused`, `the_set_version_increments`, `a_choice_decision_records_the_authored_set`, `an_outage_follows_the_fail_policy`, `an_unrecorded_outage_writes_no_decision`, `a_case_that_does_not_fire_is_not_asked` |
| `crates/actions/tests/decision_ladder.rs` | 26 tests; relevant: `a_rule_a_laya_and_a_human_decision_share_one_audit_shape` (`@verify=a_rule_a_laya_and_a_human_decision_share_one_audit_shape`), `a_caller_cannot_supply_its_own_options`, `a_forged_laya_key_is_refused`, `a_tampered_laya_request_does_not_verify`, `a_closed_laya_outage_records_a_refused_unavailable_decision`, `an_open_laya_outage_records_its_action_and_annotate_note` |
| `crates/actions/tests/internal_agent_runtime.rs` | 31 tests (4 `#[ignore]` live legs); relevant: `the_gate_records_a_laya_decision`, `an_unavailable_judge_fails_closed` |
| `crates/actions/tests/registry.rs` / `parity_http_mcp.rs` | `decision_options.*` actions are in `EXPECTED` and parity-sampled; the `ladder.evaluate` parity sample expects `422 laya_call_unverified` |

## Scenarios (issue #656 acceptance → static test binding)

| Scenario | Test | Static contract check |
|---|---|---|
| P1.1 | `ladder_laya::the_precheck_call_records_the_case` | one stub call; `model_ref`, non-empty `state`, typed `score` question; replay stores request hash and response |
| P1.2 | `::evaluate_derives_the_verdict_from_the_recording` | `rung=laya`; answer/confidence/probabilities from response; latency from invocation `duration_ms`; `meta.laya_call_key`/`laya_invocation_id`/`case_sha256` |
| P1.3 | `::a_caller_supplied_confidence_is_refused` | `422 caller_supplied_verdict` for `answer`/`confidence`/`probabilities`/`latency_ms`, zero decisions |
| P1.4 | `::a_call_for_another_case_is_refused` | `422 laya_call_unverified`, zero decisions |
| P1.5 | `internal_agent_runtime::the_gate_records_a_laya_decision` | one laya call, one decision row (issue's placeholder name `the_gate_makes_one_laya_call` does not exist) |
| P2.1 | `ladder_laya::the_question_comes_from_the_authored_set` | `choice` over authored keys; inline `options` → `422 invalid_input` (`inline_options`) |
| P2.2 | `::an_answer_outside_the_set_is_refused` | `422 laya_answer_not_in_options`, zero decisions |
| P2.3 | `::a_case_without_an_authored_set_is_refused` | `409 option_set_missing` |
| P2.4 | `::the_set_version_increments`; `registry`; `parity_http_mcp` | authored set is version 1 after create, 2 after publish, 3 after update; next case reads the updated set |
| P2.5 | `::a_choice_decision_records_the_authored_set` | `option_set_version = 2`, two authored `decision_option` rows |
| P3.1 | `::an_outage_follows_the_fail_policy` | recorded 200 call with unreadable answer → `503 gate_unavailable`; closed → refused, open+handover → escalated; unavailable decision rows carry `meta.gate_unavailable = true`, no laya row |
| P3.1b | `::an_unrecorded_outage_writes_no_decision` | no completed exchange → `422 laya_call_unverified`, zero decisions |
| P3.2 | `::a_case_that_does_not_fire_is_not_asked` | `409 case_not_fired`, no stub call, zero decisions; clearing `fire_when` fires again |
| P4.1 | reversal proofs | **deferred** to the compile/test run; not re-run in this restore session |
| P4.2 | `audit-programme-conformance.py --rework-check v1-w1c-3/-4/-5` | findings register carries `resolved_by` for all three (historical resolution; not re-run here) |

## Validation state

Static checks run in this restore session:

- `cargo fmt --all -- --check` → exit 0
- `cargo metadata --locked --format-version 1` → exit 0
- `python3 scripts/verify-claims.py --check` → exit 0 (3604 observations; 3 source claims await intake)
- `python3 scripts/check-registry-invariants.py` → exit 0 (1213 actions consistent)
- `python3 scripts/check-migration-ledger.py --check` → exit 0 (236 migrations)
- `python3 scripts/ci/verify_id_audit.py --backlog scripts/ci/tests` → exit 0
- `python3 scripts/check-t2-decision-ladder-gate.py --self-test` → exit 0 (4 clauses, 19 tests)
- `bash scripts/ci/tests/closure_t2_decision_ladder.sh` → exit 0
- `bash scripts/ci/tests/licence_gated_proofs.sh` → exit 0 (tree pass; live card read NEEDS-LIVE)
- `bash -n` on the relevant harnesses → exit 0
- `git diff --check` → exit 0

Deferred:

- **Compile / test run**: `cargo nextest run -p conveyor-actions --test ladder_laya` and the
  `decision_ladder`, `internal_agent_runtime`, `registry`, `parity_http_mcp` suites run in
  GitHub-hosted `preflight.yml` / `ci-public.yml`; this session did not compile.
- **`served-spec.lock.json` is stale** for `POST /api/actions/ladder.prepare/invocations`
  (`aea634…`) and `POST /api/actions/ladder.evaluate/invocations` (`296690…`): `f949edf451`
  added fields to `PrepareIn` (`options`) and `EvaluateIn` (`answer`, `confidence`,
  `probabilities`, `latency_ms`, `options`), and the lock hashes the `$ref`-resolved operation
  including its input schema. Regenerate with a built binary
  (`bash scripts/ci/served-spec-lock.sh --binary <built-conveyor> --write`) or the CI
  `served-spec-lock` artifact; never hand-fabricate hashes.

## Notes (recorded, not hidden)

- `decision.input_hash` is the sha256 of the canonical input basis; the idempotency witness
  (`laya_request_hash`, `meta.laya_call_key`) is `idempotency::request_hash` (`fnv1a64:…`);
  `meta.case_sha256` is the sha256 of the canonical `plan.request`.
- `ladder.evaluate` writes its `meta` provenance members after any caller `meta`, so a caller
  cannot forge `laya_call_key`, `laya_invocation_id` or `case_sha256`.
- `record_unavailable_decision` adds `meta.gate_unavailable = true` to every recorded outage
  decision; the recorded-unreadable path keeps the rule rung because an outage has no verified
  laya answer.
- The backfilled issue body shares `@verify=the_precheck_call_records_the_case` across P1–P3 and
  names `decision_option_sets.set`; the issue body was not edited here. Both issue `@verify` ids
  bind one test file each in the tree (`ladder_laya.rs`, `decision_ladder.rs`); the issue's
  duplicate-id gap is reported in the issue comment.
- Residuals kept: automatic apply of an L1-accepted draft (ADR 0011:77), the SOP judge's own
  `laya.judge` question (out of scope), mid-loop budget enforcement (#526 lane), live
  model/laya proof (stub-backed here; estate caller-licence gate).
