# T20 acceptance suites — executed at the delivery head (issue #3142, T20P1.3)

- Captured: 2026-12-21T06:11:12Z
- Delivery head: `{head}`
- Rust behavioural route: `T20_CI_EVIDENCE` verifies the immutable CI runs 48882598377@ec45089f26 (PR run, per-test PASS lines) and 48889346712@d567247f98 (merge-group run, 7523/7523 passed) because local Rust compilation is withheld on m4 (owner direction 2026-11-20).
- Everything else below executed locally at the head against the materialised snapshot `origin/design-pack-live@b0644595` (manifest git_sha `e78c8420f0bb5b77ac24e4b775b0c00302233699`).

| Suite | Command | Exit | Result |
|---|---|---|---|
| chain-gate self-test | `python3 -I scripts/check-t20-chain-gate.py --self-test` | 0 | PASS |
| t20_delivery | `bash scripts/ci/tests/t20_delivery.sh` | 0 | PASS |
| t20_model_source | `bash scripts/ci/tests/t20_model_source.sh` | 0 | PASS |
| t20_artefact_pack | `bash scripts/ci/tests/t20_artefact_pack.sh` | 0 | PASS |
| t20_design_doc | `REQUIRE_PACK=1 bash scripts/ci/tests/t20_design_doc.sh` | 0 | PASS |
| t20_live_evidence | `bash scripts/ci/tests/t20_live_evidence.sh` | 0 | PASS |
| behavioural:chart-projections | `T20_CI_EVIDENCE=48882598377@ec45089f26a8976f44f360115423396183dba640 48889346712@d567247f98adae7d9b282a0ebefd52afb3f56445 bash scripts/ci/tests/t20_behavioural.sh chart-projections` | 0 | PASS |
| behavioural:escalation | `T20_CI_EVIDENCE=48882598377@ec45089f26a8976f44f360115423396183dba640 48889346712@d567247f98adae7d9b282a0ebefd52afb3f56445 bash scripts/ci/tests/t20_behavioural.sh escalation` | 0 | PASS |
| behavioural:one-accountable | `T20_CI_EVIDENCE=48882598377@ec45089f26a8976f44f360115423396183dba640 48889346712@d567247f98adae7d9b282a0ebefd52afb3f56445 bash scripts/ci/tests/t20_behavioural.sh one-accountable` | 0 | PASS |
| behavioural:sole-holder | `T20_CI_EVIDENCE=48882598377@ec45089f26a8976f44f360115423396183dba640 48889346712@d567247f98adae7d9b282a0ebefd52afb3f56445 bash scripts/ci/tests/t20_behavioural.sh sole-holder` | 0 | PASS |
| behavioural:benefit-accountable-seat | `T20_CI_EVIDENCE=48882598377@ec45089f26a8976f44f360115423396183dba640 48889346712@d567247f98adae7d9b282a0ebefd52afb3f56445 bash scripts/ci/tests/t20_behavioural.sh benefit-accountable-seat` | 0 | PASS |
| acceptance:manifest | `bash scripts/ci/tests/t20_acceptance_gate.sh manifest` | 0 | PASS |
| acceptance:self-test | `bash scripts/ci/tests/t20_acceptance_gate.sh self-test` | 0 | PASS |
| acceptance:live-bindings | `bash scripts/ci/tests/t20_acceptance_gate.sh live-bindings` | 0 | PASS |
| acceptance:record | `bash scripts/ci/tests/t20_acceptance_gate.sh record` | 0 | PASS |
| acceptance:group:chart-projections | `bash scripts/ci/tests/t20_acceptance_gate.sh group chart-projections` | 0 | PASS |
| acceptance:group:escalation | `bash scripts/ci/tests/t20_acceptance_gate.sh group escalation` | 0 | PASS |
| acceptance:group:one-accountable | `bash scripts/ci/tests/t20_acceptance_gate.sh group one-accountable` | 0 | PASS |
| acceptance:group:sole-holder | `bash scripts/ci/tests/t20_acceptance_gate.sh group sole-holder` | 0 | PASS |
| acceptance:group:benefit-accountable-seat | `bash scripts/ci/tests/t20_acceptance_gate.sh group benefit-accountable-seat` | 0 | PASS |

## Outputs

### chain-gate self-test (exit 0)
```
t20-chain-gate: 8 clauses and 23 tests are mapped and bound
```

### t20_delivery (exit 0)
```
ok: the T20 pack carries thirteen .md files
ok: the T20 pack files are exactly the thirteen expected documents
ok: the register lists rows T20-A0 through T20-A17
ok: the register carries 18 artefact rows
ok: every docs/plans/T20/*.md pointer in the register resolves
ok: seed/programme.json parses as JSON
ok: seed/programme.json's T20 carries meta.tranche == 10
ok: seed/programme-definition.json parses as JSON
ok: tranche 10's exit text names S12, T5 and T20
ok: the design adds portfolio to the scope_kind vocabulary
ok: the design carries the portfolio-root resolution
ok: the design states portfolio is design only with no migration
ok: scripts/governance-chain.py compiles
ok: REQUIRED_TYPES names the seven artefact types
ok: PROFILES['T20'] carries exactly the REQUIRED_TYPES artefacts
ok: every T20 artefact carries entries
ok: the seven T20 links have artefact-key endpoints
ok: the governance chain wires the --check read-back and every apply ends with it
t20_delivery: passed=18 failed=0
```

### t20_model_source (exit 0)
```
t20 model source: seed row active (tranche 10, model-backed outputs); the determination is recorded
```

### t20_artefact_pack (exit 0)
```
check T20: ok
coverage: the register matches the record (148 typed, 148 backed)
ok: T20 authored business_capability_map, solution_concept; backed business_capability_map, solution_concept
```

### t20_design_doc (exit 0)
```
t20 design doc: 7 live rows named and approved (0 superseded history rows not required); no to-create claim (T20DOC.1)
```

### t20_live_evidence (exit 0)
```
t20 live evidence: both approved heads named; supersede/update/approve receipts and the entry repair committed; COMPLETE.1 present (T20LIVE.1-4)
```

### behavioural:chart-projections (exit 0)
```
t20 evidence: group chart-projections
run 48882598377 ci pull_request head ec45089f26a8976f44f360115423396183dba640 created 2026-12-11T21:46:44Z conclusion success
  mode: per-test status lines
  PASS [   1.588s] ( 578/1988) conveyor-actions::positions the_chain_and_the_chart_read_the_same_graph
  PASS [   1.584s] ( 465/1573) conveyor-actions::positions the_chart_carries_the_raci_overlay_of_its_scope
  jobs: pr-contract=150327818420, dco=150327818894, no-private-refs=150327818973, design-pack=150327818974, lint=150327818979, classify=150327819062, secret-scan=150327819154, checks-fast=150333953894, evidence-ratchet=150333953959, delivery-governance=150333954038, lean-model=150333954065, service-image=150333954080, checks-shard (3)=150334181063, checks-shard (4)=150334181136, checks-shard (2)=150334181247, checks-shard (1)=150334181440, checks=150350758825
run 48889346712 ci merge_group head d567247f98adae7d9b282a0ebefd52afb3f56445 created 2026-12-11T22:28:50Z conclusion success
  mode: workspace summary (the run prints fail-level statuses only)
  route: nextest --workspace, filtered to conveyor-actions conveyor-actions-derive conveyor-analysis conveyor-api conveyor-auth conveyor-billing-shim conveyor-blog conveyor-bus conveyor-deck conveyor-domain conveyor-host conveyor-host-agent conveyor-inference-router conveyor-licenses conveyor-media conveyor-motion conveyor-ops conveyor-pack conveyor-platform conveyor-produce conveyor-render conveyor-research conveyor-runner conveyor-scientific conveyor-server conveyor-sheets conveyor-store conveyor-web conveyor-workflow conveyor-zipstore walk-game walk-stairs walk-world (the queue gate's cache-compatible build)
  7523 tests run: 7523 passed
  jobs: design-pack=150351511108, classify=150351511611, no-private-refs=150351511665, dco=150351511707, secret-scan=150351511720, lint=150351511790, image=150351712130, service-image=150351712142, checks-merge=150351712215, checks=150390459501
t20 evidence: verified 2 run(s), 2 test(s)
```

### behavioural:escalation (exit 0)
```
t20 evidence: group escalation
run 48882598377 ci pull_request head ec45089f26a8976f44f360115423396183dba640 created 2026-12-11T21:46:44Z conclusion success
  mode: per-test status lines
  PASS [   1.685s] ( 516/1766) conveyor-actions::positions escalation_lands_on_the_lowest_holder
  PASS [   1.594s] ( 460/1573) conveyor-actions::positions no_holder_in_the_chain_refuses
  PASS [   1.720s] ( 455/1573) conveyor-actions::positions a_lapsed_delegation_is_ignored_by_the_escalation
  PASS [   1.707s] ( 514/1766) conveyor-actions::positions a_vacant_seat_cannot_decide_on_the_escalation_path
  PASS [   1.685s] ( 573/1988) conveyor-actions::positions a_closed_ancestor_does_not_hold_the_class
  PASS [   1.610s] ( 459/1573) conveyor-actions::positions a_withhold_beats_a_delegation_at_escalation
  PASS [   1.557s] ( 576/1988) conveyor-actions::positions a_live_delegation_resolves_the_escalation
  jobs: pr-contract=150327818420, dco=150327818894, no-private-refs=150327818973, design-pack=150327818974, lint=150327818979, classify=150327819062, secret-scan=150327819154, checks-fast=150333953894, evidence-ratchet=150333953959, delivery-governance=150333954038, lean-model=150333954065, service-image=150333954080, checks-shard (3)=150334181063, checks-shard (4)=150334181136, checks-shard (2)=150334181247, checks-shard (1)=150334181440, checks=150350758825
run 48889346712 ci merge_group head d567247f98adae7d9b282a0ebefd52afb3f56445 created 2026-12-11T22:28:50Z conclusion success
  mode: workspace summary (the run prints fail-level statuses only)
  route: nextest --workspace, filtered to conveyor-actions conveyor-actions-derive conveyor-analysis conveyor-api conveyor-auth conveyor-billing-shim conveyor-blog conveyor-bus conveyor-deck conveyor-domain conveyor-host conveyor-host-agent conveyor-inference-router conveyor-licenses conveyor-media conveyor-motion conveyor-ops conveyor-pack conveyor-platform conveyor-produce conveyor-render conveyor-research conveyor-runner conveyor-scientific conveyor-server conveyor-sheets conveyor-store conveyor-web conveyor-workflow conveyor-zipstore walk-game walk-stairs walk-world (the queue gate's cache-compatible build)
  7523 tests run: 7523 passed
  jobs: design-pack=150351511108, classify=150351511611, no-private-refs=150351511665, dco=150351511707, secret-scan=150351511720, lint=150351511790, image=150351712130, service-image=150351712142, checks-merge=150351712215, checks=150390459501
t20 evidence: verified 2 run(s), 7 test(s)
```

### behavioural:one-accountable (exit 0)
```
t20 evidence: group one-accountable
run 48882598377 ci pull_request head ec45089f26a8976f44f360115423396183dba640 created 2026-12-11T21:46:44Z conclusion success
  mode: per-test status lines
  PASS [   1.667s] ( 613/1766) conveyor-actions::raci a_second_accountable_is_refused
  PASS [   1.570s] ( 747/2190) conveyor-actions::raci one_holder_as_accountable_and_responsible_is_refused
  PASS [   1.554s] ( 748/2190) conveyor-actions::raci the_implementer_cannot_be_the_accountable
  PASS [   1.613s] (1467/1573) conveyor-store::raci_graph a_second_accountable_is_refused
  PASS [   1.601s] (1644/1766) conveyor-store::raci_graph a_vacant_accountable_never_collides
  PASS [   1.655s] (1468/1573) conveyor-store::raci_graph one_holder_cannot_be_both
  PASS [   1.510s] (1646/1766) conveyor-store::raci_graph the_implementer_cannot_be_the_accountable
  PASS [   1.650s] ( 357/2190) conveyor-actions::development_project the_implementer_cannot_decide_its_own_merge_gate
  jobs: pr-contract=150327818420, dco=150327818894, no-private-refs=150327818973, design-pack=150327818974, lint=150327818979, classify=150327819062, secret-scan=150327819154, checks-fast=150333953894, evidence-ratchet=150333953959, delivery-governance=150333954038, lean-model=150333954065, service-image=150333954080, checks-shard (3)=150334181063, checks-shard (4)=150334181136, checks-shard (2)=150334181247, checks-shard (1)=150334181440, checks=150350758825
run 48889346712 ci merge_group head d567247f98adae7d9b282a0ebefd52afb3f56445 created 2026-12-11T22:28:50Z conclusion success
  mode: workspace summary (the run prints fail-level statuses only)
  route: nextest --workspace, filtered to conveyor-actions conveyor-actions-derive conveyor-analysis conveyor-api conveyor-auth conveyor-billing-shim conveyor-blog conveyor-bus conveyor-deck conveyor-domain conveyor-host conveyor-host-agent conveyor-inference-router conveyor-licenses conveyor-media conveyor-motion conveyor-ops conveyor-pack conveyor-platform conveyor-produce conveyor-render conveyor-research conveyor-runner conveyor-scientific conveyor-server conveyor-sheets conveyor-store conveyor-web conveyor-workflow conveyor-zipstore walk-game walk-stairs walk-world (the queue gate's cache-compatible build)
  7523 tests run: 7523 passed
  jobs: design-pack=150351511108, classify=150351511611, no-private-refs=150351511665, dco=150351511707, secret-scan=150351511720, lint=150351511790, image=150351712130, service-image=150351712142, checks-merge=150351712215, checks=150390459501
t20 evidence: verified 2 run(s), 8 test(s)
```

### behavioural:sole-holder (exit 0)
```
t20 evidence: group sole-holder
run 48882598377 ci pull_request head ec45089f26a8976f44f360115423396183dba640 created 2026-12-11T21:46:44Z conclusion success
  mode: per-test status lines
  PASS [   1.666s] ( 745/2190) conveyor-actions::raci a_one_human_tenant_completes_a_subject_with_two_seats
  PASS [   1.478s] ( 695/1988) conveyor-actions::raci one_seat_is_never_both_letters_in_a_one_human_tenant
  PASS [   1.475s] ( 696/1988) conveyor-actions::raci the_sole_member_may_account_for_the_project_they_implement
  PASS [   1.637s] ( 136/2190) conveyor-actions::approval_policies the_sole_holder_waiver_round_trip
  PASS [   1.547s] ( 309/1766) conveyor-actions::development_project the_sole_holder_implementer_decides_its_own_merge_gate
  PASS [   1.717s] (1148/1988) conveyor-api::pm_self_approval the_sole_holder_decides_its_own_charter_gate
  jobs: pr-contract=150327818420, dco=150327818894, no-private-refs=150327818973, design-pack=150327818974, lint=150327818979, classify=150327819062, secret-scan=150327819154, checks-fast=150333953894, evidence-ratchet=150333953959, delivery-governance=150333954038, lean-model=150333954065, service-image=150333954080, checks-shard (3)=150334181063, checks-shard (4)=150334181136, checks-shard (2)=150334181247, checks-shard (1)=150334181440, checks=150350758825
run 48889346712 ci merge_group head d567247f98adae7d9b282a0ebefd52afb3f56445 created 2026-12-11T22:28:50Z conclusion success
  mode: workspace summary (the run prints fail-level statuses only)
  route: nextest --workspace, filtered to conveyor-actions conveyor-actions-derive conveyor-analysis conveyor-api conveyor-auth conveyor-billing-shim conveyor-blog conveyor-bus conveyor-deck conveyor-domain conveyor-host conveyor-host-agent conveyor-inference-router conveyor-licenses conveyor-media conveyor-motion conveyor-ops conveyor-pack conveyor-platform conveyor-produce conveyor-render conveyor-research conveyor-runner conveyor-scientific conveyor-server conveyor-sheets conveyor-store conveyor-web conveyor-workflow conveyor-zipstore walk-game walk-stairs walk-world (the queue gate's cache-compatible build)
  7523 tests run: 7523 passed
  jobs: design-pack=150351511108, classify=150351511611, no-private-refs=150351511665, dco=150351511707, secret-scan=150351511720, lint=150351511790, image=150351712130, service-image=150351712142, checks-merge=150351712215, checks=150390459501
t20 evidence: verified 2 run(s), 6 test(s)
```

### behavioural:benefit-accountable-seat (exit 0)
```
t20 evidence: group benefit-accountable-seat
run 48882598377 ci pull_request head ec45089f26a8976f44f360115423396183dba640 created 2026-12-11T21:46:44Z conclusion success
  mode: per-test status lines
  PASS [   1.288s] ( 177/1766) conveyor-actions::benefits_accountability the_raci_accountable_wins
  PASS [   1.373s] ( 193/1988) conveyor-actions::benefits_accountability the_programmes_accountable_serves_a_project_with_none
  PASS [   2.130s] ( 163/1573) conveyor-actions::benefits_accountability the_chain_escalates_to_the_lowest_ancestor_holding_approve
  PASS [   1.557s] ( 200/2190) conveyor-actions::benefits_accountability the_change_chain_seat_itself_answers_when_it_holds_approve
  PASS [   1.893s] ( 197/2190) conveyor-actions::benefits_accountability a_one_human_tenant_resolves_and_never_refuses
  PASS [   2.316s] ( 162/1573) conveyor-actions::benefits_accountability an_empty_chain_names_the_class_and_its_root
  PASS [   1.736s] ( 191/1988) conveyor-actions::benefits_accountability a_resolved_vacant_accountable_seat_is_refused
  PASS [   1.424s] ( 172/1766) conveyor-actions::benefits_accountability a_resolved_vacant_chain_seat_is_refused
  PASS [   1.701s] ( 199/2190) conveyor-actions::benefits_accountability several_chain_roots_that_disagree_are_ambiguous
  PASS [   1.487s] ( 192/1988) conveyor-actions::benefits_accountability several_roots_that_agree_resolve_once
  PASS [   6.864s] (1901/2190) conveyor-server::organisation_loop architecture_and_benefits_acceptance
  jobs: pr-contract=150327818420, dco=150327818894, no-private-refs=150327818973, design-pack=150327818974, lint=150327818979, classify=150327819062, secret-scan=150327819154, checks-fast=150333953894, evidence-ratchet=150333953959, delivery-governance=150333954038, lean-model=150333954065, service-image=150333954080, checks-shard (3)=150334181063, checks-shard (4)=150334181136, checks-shard (2)=150334181247, checks-shard (1)=150334181440, checks=150350758825
run 48889346712 ci merge_group head d567247f98adae7d9b282a0ebefd52afb3f56445 created 2026-12-11T22:28:50Z conclusion success
  mode: workspace summary (the run prints fail-level statuses only)
  route: nextest --workspace, filtered to conveyor-actions conveyor-actions-derive conveyor-analysis conveyor-api conveyor-auth conveyor-billing-shim conveyor-blog conveyor-bus conveyor-deck conveyor-domain conveyor-host conveyor-host-agent conveyor-inference-router conveyor-licenses conveyor-media conveyor-motion conveyor-ops conveyor-pack conveyor-platform conveyor-produce conveyor-render conveyor-research conveyor-runner conveyor-scientific conveyor-server conveyor-sheets conveyor-store conveyor-web conveyor-workflow conveyor-zipstore walk-game walk-stairs walk-world (the queue gate's cache-compatible build)
  7523 tests run: 7523 passed
  jobs: design-pack=150351511108, classify=150351511611, no-private-refs=150351511665, dco=150351511707, secret-scan=150351511720, lint=150351511790, image=150351712130, service-image=150351712142, checks-merge=150351712215, checks=150390459501
t20 evidence: verified 2 run(s), 11 test(s)
```

### acceptance:manifest (exit 0)
```
PASS T20M.1: manifest parses, 11 checks, every gate check resolves
```

### acceptance:self-test (exit 0)
```
t20 evidence self-test: passed=8 failed=0
PASS T20E.3: the evidence verifier refuses a FAIL line, a missing test, a wrong head sha and a failed run
```

### acceptance:live-bindings (exit 0)
```
PASS T20E.5: 11 live bindings resolve to tests/<target>.rs; organisation_loop is conveyor-server
```

### acceptance:record (exit 0)
```
PASS T20E.1: the record is green; 5 tree rows and 5 group rows pass, each group row citing runs 48882598377 and 48889346712
```

### acceptance:group:chart-projections (exit 0)
```
PASS T20E.2: T20-chart-projections declares its evidence command; recorded state=pass, citing runs 48882598377, 48889346712
```

### acceptance:group:escalation (exit 0)
```
PASS T20E.2: T20-escalation declares its evidence command; recorded state=pass, citing runs 48882598377, 48889346712
```

### acceptance:group:one-accountable (exit 0)
```
PASS T20E.2: T20-one-accountable declares its evidence command; recorded state=pass, citing runs 48882598377, 48889346712
```

### acceptance:group:sole-holder (exit 0)
```
PASS T20E.2: T20-sole-holder declares its evidence command; recorded state=pass, citing runs 48882598377, 48889346712
```

### acceptance:group:benefit-accountable-seat (exit 0)
```
PASS T20E.2: T20-benefit-accountable-seat declares its evidence command; recorded state=pass, citing runs 48882598377, 48889346712
```

