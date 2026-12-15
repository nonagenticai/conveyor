# Conformance audit — the 57 service acceptance scenarios (#2581)

Baseline: `main@fe5fea6bd546cd5077d18986f382f2873454d4e9` on lane `issue/2581-proof-conformance-audit` (see the pushed head for the audit commit).

Every `@verify=svc-*` acceptance scenario in the 14 `docs/plans/architecture/services/AS-*.md` documents is classified from reproducible evidence as **proven**, **extraction-wall**, **unimplemented** or **contradicted**.

## Result

| Class | Count | Meaning |
|---|---:|---|
| `proven` | 0 | Discharged by an extracted Lean theorem (`PROOF-ORDER`, `WAVE1-*`). |
| `extraction-wall` | 33 | Implemented and correct; blocked from pure-leaf Lean extraction by DB/HTTP/async/String/Vec/trait dispatch. |
| `unimplemented` | 13 | No code implements the Then/And clause; named absence. |
| `contradicted` | 11 | Code exists and violates the criterion; witnessed by a failing check at the lane head. |
| **Total** | **57** | |

No `svc-*` scenario is discharged by an existing extracted theorem: the committed manifest holds only `PROOF-ORDER`, `WAVE1-APPROVAL`, `WAVE1-RUN-STATUS` and `WAVE1-VERSION`, none of which matches a service acceptance id. No `contradicted` scenario's subject is a pure extracted function, so `proof/audit/Counterexamples.lean` records that no Lean `¬ criterion` theorem applies (all eleven defects are persistence/transport/validation/orchestration paths).

## Files

| Path | What |
|---|---|
| `scripts/proof/conformance-corpus.py` | Parses the 14 AS documents into `proof/audit/corpus.json`; `--check` regenerates in memory and fails on stale/hand-edited bytes. |
| `proof/audit/corpus.json` | Derived corpus: 57 scenario rows with verify id, service, feature, scenario, ordered Given/When/Then/And steps, Verification command, source path + sha256. |
| `proof/audit/verdicts.json` | One verdict per corpus scenario with classification, summary, evidence (file:line + command), source, and witness/absence data. |
| `proof/audit/conformance.json` | Committed result published by `scripts/proof/extraction-index.py`; rows `{verify, reason, kind, source, evidence}`. |
| `proof/audit/witnesses/` | Eleven focused contradiction witnesses (`svc-*.py`, fail with exit 1 at the head) and `absence.py` (reproduces the 13 unimplemented absences, exit 0). |
| `proof/audit/Counterexamples.lean` | Records that no contradicted criterion is over an extracted pure function. |
| `proof/scripts/audit-witnesses.sh` | `@verify=AUDIT-VERDICTS` gate: schema check + every witness failure + every absence reproduction. |
| `scripts/proof/tests/test_conformance.py` | Tests `AUDIT-CORPUS`, `AUDIT-VERDICTS` and `AUDIT-PUBLISH` (extraction-index merge). |

## Acceptance

```bash
python3 scripts/proof/conformance-corpus.py --check
bash proof/scripts/audit-witnesses.sh
python3 scripts/proof/tests/test_conformance.py
python3 scripts/proof/tests/test_extraction_index.py
```

## Contradicted scenarios (11)

| verify | scenario | contradiction | witness command (fails at head) |
|---|---|---|---|
| `svc-01.3` | an update without its precondition is refused | Contradicted: a missing or stale If-Match on portfolios.update is refused with HTTP 412 precondition-failed, not the scenario's 409. The version-preservation clause holds because VersionMismatch returns before any UPDATE. | `python3 proof/audit/witnesses/proof_bridge.py svc-01.3` (exit 1) |
| `svc-06.4` | a superseded artefact keeps its identity | Contradicted: the successor links to the predecessor by pinned id (supersedes_id=id), but supersede_artifact_tx also mutates the predecessor row: status='superseded', superseded_by_id set, and version = version + 1. The scenario requires the predecessor row and version to be unchanged. | `python3 proof/audit/witnesses/proof_bridge.py svc-06.4` (exit 1) |
| `svc-10.4` | completion without evidence is refused | Contradicted: moving a card to done without required evidence is refused, but with HTTP 422 (card_done_criteria_unmet / card_done_evidence_missing / work_package_evidence_unmet), not the scenario's 409. The card is not marked done (refusal precedes the move). | `python3 proof/audit/witnesses/proof_bridge.py svc-10.4` (exit 1) |
| `svc-20.2` | a threshold change without measured evidence is refused | Contradicted: metrics.threshold_update never looks for a crossing measurement; it validates the threshold shape and inserts a new version unconditionally. The existing test shows HTTP 200 and version 1 -> 2 -> 3 with no approvals recorded. | `python3 proof/audit/witnesses/proof_bridge.py svc-20.2` (exit 1) |
| `svc-25.2` | schema-invalid input is refused before the backend | Contradicted: tools.call refuses schema-invalid input with 422 before the backend, but on that refusal it calls record_refusal, which inserts a tool_call row with status 'refused'. The criterion says no tool_call row occurs. The named test only unit-tests validate_input. | `python3 proof/audit/witnesses/proof_bridge.py svc-25.2` (exit 1) |
| `svc-29.1` | a unit is merged only after its gate is green | Contradicted: dev.verify opens the review gate requiring an already-recorded green CI step rather than recording a verdict, and the Merge step accepts any 40-hex merge_sha without binding it to the CI head; the existing integration test records a freshly random merge_sha different from the pipeline head and succeeds. | `python3 proof/audit/witnesses/proof_bridge.py svc-29.1` (exit 1) |
| `svc-29.2` | a merge before a green verdict is refused | Contradicted: when the lane has a red CI verdict (no passing verdict at its head), dev.merge is refused with 422 ci_red, not the scenario's 409; only a missing CI step returns 409 ci_missing. No merge/approval row is written on the red refusal. | `python3 proof/audit/witnesses/proof_bridge.py svc-29.2` (exit 1) |
| `svc-29.3` | a failed deploy is rolled back | Contradicted: dev.rollback only records caller-supplied rollback evidence (a RollbackExercise step with deployed/restored digests and health_status 200); it never invokes the restore path (ops.rollback / kubectl rollout undo is a separate action) and never requires that a live probe failed, so invoking dev.rollback does not restore the previous revision. The doc's Verification command scripts/ci/tests/rollback_drill.sh is the unrelated REL.8 applier/budget receipt gate and exits 3 NEEDS-LIVE (receipt absent). | `python3 proof/audit/witnesses/proof_bridge.py svc-29.3` (exit 1) |
| `svc-29.4` | opening a lane without a claimed unit is refused | Contradicted: dev.open composes development_projects.charter, which validates only non-empty title/repo/lane/acceptance and an optional issue_ref shape. It never checks for a claimed issue or a pushed lane; the dev_family helper opens with a fresh random lane and no issue_ref and expects success. | `python3 proof/audit/witnesses/proof_bridge.py svc-29.4` (exit 1) |
| `svc-41.2` | an unbound capability is refused | Contradicted: an unbound capability is not refused. resolve_targets_tx sets credential=None when packs.is_empty(), retrieve returns Ok(Retrieval { packs:[], hits:[], .. }), and knowledge.query answers HTTP 200 with hits: []. The parity harness explicitly encodes this empty-hit 200 behaviour. | `python3 proof/audit/witnesses/proof_bridge.py svc-41.2` (exit 1) |
| `svc-41.3` | an unavailable knowledge service fails closed | Contradicted: missing strata credential returns 422 naming strata_rag.token and missing endpoint URL returns 503 naming the service, but an unreachable strata pack is recorded as a warning and knowledge.query returns HTTP 200 degraded when the binding's required flag is false — and BindKnowledgeIn.required defaults to false. With the default binding, an unreachable strata does not fail the call. The named test strata_live_action.rs is an #[ignore] live happy-path test; required: true coverage is knowledge_degraded.rs. | `python3 proof/audit/witnesses/proof_bridge.py svc-41.3` (exit 1) |

## Unimplemented scenarios (13)

| verify | scenario | absent implementation | absence command (reproduces) |
|---|---|---|---|
| `svc-06.3` | a contract with incomplete metadata is refused | Unimplemented: ContractRequestIn has no purpose, scope or review_date fields and request_contract_tx validates only kind/phase/supersedes, then inserts; there is no 422 metadata refusal. The named test never invokes architecture.contracts_request. | `python3 scripts/proof/absence.py svc-06.3` (exit 0) |
| `svc-31.1` | a brief becomes one campaign and one typed lead | Unimplemented: AS-31 is marked ABSENT (target family campaign.*, lead.*); no campaign.*/lead.* action family exists to write a campaign row or typed lead card. crates/actions/tests/campaign_lead.rs does not exist. | `python3 scripts/proof/absence.py svc-31.1` (exit 0) |
| `svc-31.2` | a lead without a recorded consent or owner is refused | Unimplemented: AS-31 is marked ABSENT (target family campaign.*, lead.*); no lead-intake action or consent/owner 422 refusal exists. crates/actions/tests/campaign_lead.rs does not exist. | `python3 scripts/proof/absence.py svc-31.2` (exit 0) |
| `svc-31.3` | a campaign with no contract fails closed | Unimplemented: AS-31 is marked ABSENT (target family campaign.*, lead.*); no campaign action or tenant campaign-contract lookup/error exists. crates/actions/tests/campaign_lead.rs does not exist. | `python3 scripts/proof/absence.py svc-31.3` (exit 0) |
| `svc-31.4` | intake is pull-based | Unimplemented: AS-31 is marked ABSENT (target family campaign.*, lead.*); no lead consent model or outbound-step refusal exists. crates/actions/tests/campaign_lead.rs does not exist. | `python3 scripts/proof/absence.py svc-31.4` (exit 0) |
| `svc-33.1` | a qualified lead advances to an order | Unimplemented: AS-33 is marked ABSENT (target family sales.*); no sales.* advance action exists to move a qualified lead card or record the procedure step. The only partial test is m3_sales_procedure_run, which uses cards.create/runs.create and accepts 404 as success; the sales gate test is an #[ignore] placeholder; sales_lead_order.rs does not exist. | `python3 scripts/proof/absence.py svc-33.1` (exit 0) |
| `svc-33.2` | an unqualified lead cannot become an order | Unimplemented: AS-33 is marked ABSENT (target family sales.*); no sales qualification refusal exists. The only partial test is m3_sales_procedure_run, which uses cards.create/runs.create and accepts 404 as success; the sales gate test is an #[ignore] placeholder; sales_lead_order.rs does not exist. | `python3 scripts/proof/absence.py svc-33.2` (exit 0) |
| `svc-33.3` | the executor cannot approve its own sale | Unimplemented: AS-33 is marked ABSENT (target family sales.*); no sales approval action carries the self-approval refusal. The only partial test is m3_sales_procedure_run, which uses cards.create/runs.create and accepts 404 as success; the sales gate test is an #[ignore] placeholder; sales_lead_order.rs does not exist. | `python3 scripts/proof/absence.py svc-33.3` (exit 0) |
| `svc-33.4` | a missing sales procedure fails closed | Unimplemented: AS-33 is marked ABSENT (target family sales.*); no sales procedure lookup or missing-procedure error exists. The only partial test is m3_sales_procedure_run, which uses cards.create/runs.create and accepts 404 as success; the sales gate test is an #[ignore] placeholder; sales_lead_order.rs does not exist. | `python3 scripts/proof/absence.py svc-33.4` (exit 0) |
| `svc-40.1` | a reviewed page spec publishes as a new version | Unimplemented: publish.start/publish.status implement #70 design-pack repository publishing, not AS-40 page-spec publication; no page-spec input, review gate, publish version or served-revision output exists; publish.start enqueues a #70 design-pack repository publish returning job_id/state/already_running. | `python3 scripts/proof/absence.py svc-40.1` (exit 0) |
| `svc-40.2` | an unreviewed page spec is refused | Unimplemented: publish.start/publish.status implement #70 design-pack repository publishing, not AS-40 page-spec publication; no review-approval check or 409 refusal for an unreviewed page spec exists; publish.start's only refusals are 422 publish_not_configured. | `python3 scripts/proof/absence.py svc-40.2` (exit 0) |
| `svc-40.3` | a harness failure is reported, not half-published | Unimplemented: publish.start/publish.status implement #70 design-pack repository publishing, not AS-40 page-spec publication; the named test a_harness_failure_is_reported_not_half_published does not exist and no shared harness publication is implemented (the design-pack worker failure path is for repository pack PRs). | `python3 scripts/proof/absence.py svc-40.3` (exit 0) |
| `svc-40.4` | republishing keeps the prior version | Unimplemented: publish.start/publish.status implement #70 design-pack repository publishing, not AS-40 page-spec publication; no version store or prior-version retrieval exists; publish.status reads the latest job for the repository and publish.start dedupes one live job. | `python3 scripts/proof/absence.py svc-40.4` (exit 0) |

## Extraction-wall scenarios (33) — next pure leaves

Correct behaviour outside the pure-leaf boundary. The blocker and any pure decision leaf worth extracting next:

| verify | scenario | blocker | next pure leaf |
|---|---|---|---|
| `svc-01.1` | a portfolio is created once | Postgres transaction + outbox insert (async sqlx) | none substantial (key/name trim is trivial String handling) |
| `svc-01.2` | a duplicate portfolio is refused | Postgres unique index + async sqlx transaction | none: uniqueness is intentionally the DB constraint |
| `svc-01.4` | the in-flight set is one scoped read | Postgres/RLS scoped queries + async handler | in_flight_set_tx status default/parse over the tenant JSON setting (crates/store/src/spine.rs:1320) |
| `svc-01.5` | a cross-tenant read is refused | Postgres RLS/scoped transaction + SQL tenant predicate | none: tenancy guard is the DB predicate |
| `svc-06.1` | an artefact is created with its type and approved | Postgres/sqlx async transaction + event outbox | artifact-kind completeness predicate ensure_artifact_complete_tx (crates/store/src/architecture.rs:1482) |
| `svc-06.2` | a phase advance missing a mandatory artefact is refused | sqlx async queries over profile/catalogue/artifacts | mandatory_sets_tx resolution/merge over JSON requirements (crates/store/src/architecture.rs:2972) |
| `svc-08.1` | a project is chartered once | sqlx transaction inserts/asset/approval rows, async | none substantial; the missing sponsor-seat input is a doc-vs-input gap noted in the summary |
| `svc-08.2` | the executor cannot approve its own gate | Postgres policy/approval reads + async transaction | separation predicate requested_by == Some(approver_id) && !sole_holder_waiver (crates/store/src/approval.rs:1155) |
| `svc-08.3` | a baseline change needs a change request | sqlx async guard reading baseline/register/approval | guard decision rule over change kind/approved/baseline_ref (crates/actions/src/spine/mod.rs:2113-2147) |
| `svc-08.4` | closure with an open item is refused | Postgres published-document read + async transaction | closure_review_open_items / closure_review_items_are_none (crates/actions/src/programme.rs:293,320; String/Vec parsing blocker) |
| `svc-10.1` | a card is created in a board | sqlx transaction insert + outbox event async | none substantial; owner/assignee is absent from CardCreateIn (summary) |
| `svc-10.2` | an invalid transition is refused | DB matrix/cache + async handler | conveyor_domain::board::may_move (crates/domain/src/board.rs:271) |
| `svc-10.3` | a spec missing the delivery-item shape is refused | DB/HTTP/async action + Gherkin parser/String/Vec | validate/parse_feature/verify_id (crates/domain/src/work_package_spec.rs:159,181,471) |
| `svc-14.1` | a qualifying item is decided by the meeting's rule | Postgres/sqlx transaction and async handler | decision-rule outcome arithmetic over (approve, reject, chair, rule) (crates/store/src/meetings.rs:2510-2586) |
| `svc-14.2` | an item missing a required department is deferred | sqlx async transaction | participation-sufficiency arithmetic and required_departments/required_seats helpers (crates/store/src/meetings.rs:2358-2392,2796,2848) |
| `svc-14.3` | a meeting cannot lower a linked approval's control | sqlx async transaction + approval/gate reads | stricter-policy comparison and evidence_count (crates/store/src/meetings.rs:2592-2615,306) |
| `svc-14.4` | an asynchronous seat decision is recorded as the meeting's | sqlx async transaction + HTTP/MCP surface plumbing | via construction and outcome arithmetic (crates/store/src/meetings.rs:2484-2586) |
| `svc-16.1` | a position is created and charted once | async Postgres transaction + recursive CTE | ScopeColumns::parse (crates/actions/src/positions.rs:740) or validate_chain (:786) |
| `svc-16.2` | an escalation with no holder in the chain is refused | async DB walk over recursive chain_of_command view | class-holding predicate position_holds_class_tx (crates/store/src/positions.rs:917-940) |
| `svc-16.3` | a lapsed delegation stops resolving on its date | async Postgres now() comparison + transaction wrapper | delegation liveness window predicate live_delegation_tx (crates/store/src/positions.rs:750-761) |
| `svc-16.4` | authority resolves to the lowest ancestor holding it | async DB recursive view + SQL walk | class-holding predicate position_holds_class_tx (crates/store/src/positions.rs:917-940) |
| `svc-20.1` | a flow metric recomputes from rows | async SQL aggregation in flow_tx | read-time rate ratio arithmetic in the handler (crates/actions/src/metrics/mod.rs:799) |
| `svc-20.3` | a billing mismatch opens an incident | input validation + async DB card creation/ledger write | conveyor_domain::metrics::reconcile (crates/domain/src/metrics.rs:190) and ReconciliationState::as_str (:178-188) |
| `svc-20.4` | a usage read is tenant-scoped | async SQL aggregation + Postgres RLS/scoped transaction | none: tenant scoping is a SQL predicate |
| `svc-25.1` | a governed call resolves, validates and is ledgered | async Postgres resolve/ledger/outbox + HTTP destination dispatch | validate_input schema decision (crates/actions/src/spec.rs:1467) |
| `svc-25.3` | a destructive call without approval is refused | async DB approval/policy read + transaction | Effect::rank (crates/actions/src/spec.rs:113) and the approval-match predicate |
| `svc-25.4` | a missing credential alias fails closed | async Postgres tool resolution + HTTP dispatch | credential candidate precedence loop (crates/actions/src/invoke.rs:2882-2958) |
| `svc-41.1` | a bound capability returns a hit carrying its pack and layer | Postgres transaction + async reqwest HTTP to strata + String/Vec/serde_json::Value | input validation + top_k clamp (crates/actions/src/knowledge/query.rs:74-92); required-vs-optional degradation decision (retrieval.rs:142-149,179-213) |
| `svc-41.4` | another tenant's pack is not reachable | Postgres RLS/scoped transactions + HTTP strata tenant header | none: tenant predicate lives in SQL/RLS; pack ownership refusal is external strata |
| `svc-43.1` | a task request runs on the shared run path | Postgres run/job rows + async handler + axum/rmcp transport | start_result (crates/actions/src/mcp/tasks.rs:81-95) and output_run_id (:63-68) |
| `svc-43.2` | a gate surfaces as a task input request | Postgres approval/run reads + approvals.decide invocation + async rmcp transport | response_decision/response_reason/delegation_ref (crates/actions/src/mcp/tasks.rs:322-346,371-374) |
| `svc-43.3` | a caller without the task scope is refused | auth session/role policy resolution + async invoke/DB transaction | permits_with (spec.rs:1065-1069) + Scope::granted_to (586-687) + precheck authority match (invoke.rs:1387-1395) |
| `svc-43.4` | an unauthenticated caller fails closed | axum middleware + async auth/DB identity lookup + HTTP licence introspection + JWKS fetch/JWT verification | AuthError::code (crates/auth/src/error.rs:57-74), is_asymmetric (jwks.rs:318), is_jwt_shaped (machine.rs:67) |

## All 57 scenarios by class

| verify | service | scenario | class | evidence (file:line / command) |
|---|---|---|---|---|
| `svc-01.1` | AS-01 | a portfolio is created once | `extraction-wall` | `crates/actions/src/portfolio/portfolios.rs:73-107`, `crates/store/src/portfolio.rs:283` |
| `svc-01.2` | AS-01 | a duplicate portfolio is refused | `extraction-wall` | `crates/actions/src/control/mod.rs:45-54`, `crates/actions/src/portfolio/portfolios.rs:87` |
| `svc-01.3` | AS-01 | an update without its precondition is refused | `contradicted` | `crates/actions/src/invoke.rs:515-527`, `crates/actions/src/portfolio/portfolios.rs:154-191` |
| `svc-01.4` | AS-01 | the in-flight set is one scoped read | `extraction-wall` | `crates/actions/src/spine/mod.rs:3094-3130`, `crates/store/src/spine.rs:1347-1398` |
| `svc-01.5` | AS-01 | a cross-tenant read is refused | `extraction-wall` | `crates/store/src/portfolio.rs:307-319`, `crates/actions/src/portfolio/portfolios.rs:52-59` |
| `svc-06.1` | AS-06 | an artefact is created with its type and approved | `extraction-wall` | `crates/actions/src/architecture.rs:429-470`, `crates/actions/src/architecture.rs:624-644` |
| `svc-06.2` | AS-06 | a phase advance missing a mandatory artefact is refused | `extraction-wall` | `crates/actions/src/architecture.rs:2152`, `crates/actions/src/architecture.rs:110-112` |
| `svc-06.3` | AS-06 | a contract with incomplete metadata is refused | `unimplemented` | `crates/actions/src/architecture.rs:1773-1790`, `crates/actions/src/architecture.rs:1860-1875` |
| `svc-06.4` | AS-06 | a superseded artefact keeps its identity | `contradicted` | `crates/store/src/architecture.rs:1588-1664`, `crates/store/src/architecture.rs:1607-1616` |
| `svc-08.1` | AS-08 | a project is chartered once | `extraction-wall` | `crates/actions/src/pm/mod.rs:611-693`, `crates/actions/src/pm/mod.rs:569-587` |
| `svc-08.2` | AS-08 | the executor cannot approve its own gate | `extraction-wall` | `crates/actions/src/pm/mod.rs:501`, `crates/actions/src/pm/mod.rs:1004-1119` |
| `svc-08.3` | AS-08 | a baseline change needs a change request | `extraction-wall` | `crates/actions/src/spine/mod.rs:2104-2153`, `crates/actions/src/pm/mod.rs:863` |
| `svc-08.4` | AS-08 | closure with an open item is refused | `extraction-wall` | `crates/actions/src/board/projects.rs:502-561`, `crates/actions/src/programme.rs:249-283` |
| `svc-10.1` | AS-10 | a card is created in a board | `extraction-wall` | `crates/actions/src/board/cards.rs:393-565`, `crates/actions/src/board/views.rs:909-961` |
| `svc-10.2` | AS-10 | an invalid transition is refused | `extraction-wall` | `crates/actions/src/board/cards.rs:751-848`, `crates/actions/src/board/matrix.rs:115-117` |
| `svc-10.3` | AS-10 | a spec missing the delivery-item shape is refused | `extraction-wall` | `crates/actions/src/board/work_package_specs.rs:206-275`, `crates/actions/src/board/work_package_specs.rs:523-534` |
| `svc-10.4` | AS-10 | completion without evidence is refused | `contradicted` | `crates/actions/src/board/cards.rs:66-125`, `crates/actions/src/board/cards.rs:183-188` |
| `svc-14.1` | AS-14 | a qualifying item is decided by the meeting's rule | `extraction-wall` | `crates/actions/src/meetings.rs:794-824`, `crates/store/src/meetings.rs:2294-2668` |
| `svc-14.2` | AS-14 | an item missing a required department is deferred | `extraction-wall` | `crates/store/src/meetings.rs:2350-2392`, `crates/store/src/meetings.rs:2398-2406` |
| `svc-14.3` | AS-14 | a meeting cannot lower a linked approval's control | `extraction-wall` | `crates/store/src/meetings.rs:2588-2637`, `crates/actions/src/meetings.rs:41` |
| `svc-14.4` | AS-14 | an asynchronous seat decision is recorded as the meeting's | `extraction-wall` | `crates/actions/src/meetings.rs:598-618`, `crates/actions/src/meetings.rs:714-756` |
| `svc-16.1` | AS-16 | a position is created and charted once | `extraction-wall` | `crates/actions/src/positions.rs:304-351`, `crates/store/src/positions.rs:346-406` |
| `svc-16.2` | AS-16 | an escalation with no holder in the chain is refused | `extraction-wall` | `crates/actions/src/positions.rs:564-615`, `crates/store/src/positions.rs:574-585` |
| `svc-16.3` | AS-16 | a lapsed delegation stops resolving on its date | `extraction-wall` | `crates/actions/src/authority.rs:315-356`, `crates/store/src/positions.rs:750-771` |
| `svc-16.4` | AS-16 | authority resolves to the lowest ancestor holding it | `extraction-wall` | `crates/actions/src/positions.rs:564-615`, `crates/store/src/positions.rs:574-585` |
| `svc-20.1` | AS-20 | a flow metric recomputes from rows | `extraction-wall` | `crates/actions/src/metrics/mod.rs:772-810`, `crates/store/src/metrics.rs:1335-1425` |
| `svc-20.2` | AS-20 | a threshold change without measured evidence is refused | `contradicted` | `crates/actions/src/metrics/mod.rs:139-178`, `crates/store/src/metrics.rs:146-174` |
| `svc-20.3` | AS-20 | a billing mismatch opens an incident | `extraction-wall` | `crates/actions/src/metrics/mod.rs:1236-1385`, `crates/domain/src/metrics.rs:169-197` |
| `svc-20.4` | AS-20 | a usage read is tenant-scoped | `extraction-wall` | `crates/actions/src/metrics/mod.rs:668-701`, `crates/store/src/metrics.rs:582-649` |
| `svc-25.1` | AS-25 | a governed call resolves, validates and is ledgered | `extraction-wall` | `crates/actions/src/broker.rs:319-336`, `crates/actions/src/broker.rs:428-830` |
| `svc-25.2` | AS-25 | schema-invalid input is refused before the backend | `contradicted` | `crates/actions/src/broker.rs:625-639`, `crates/actions/src/broker.rs:361-409` |
| `svc-25.3` | AS-25 | a destructive call without approval is refused | `extraction-wall` | `crates/actions/src/broker.rs:647-666`, `crates/actions/src/control/approvals.rs:1091-1115` |
| `svc-25.4` | AS-25 | a missing credential alias fails closed | `extraction-wall` | `crates/actions/src/broker.rs:495-507`, `crates/actions/tests/tool_platform.rs:1607-1650` |
| `svc-29.1` | AS-29 | a unit is merged only after its gate is green | `contradicted` | `crates/actions/src/development.rs:2678-2686`, `crates/actions/src/development.rs:1250-1288` |
| `svc-29.2` | AS-29 | a merge before a green verdict is refused | `contradicted` | `crates/actions/src/development.rs:1406-1422`, `crates/actions/src/development.rs:1424-1431` |
| `svc-29.3` | AS-29 | a failed deploy is rolled back | `contradicted` | `crates/actions/src/development.rs:2736-2753`, `crates/actions/src/development.rs:1598-1692` |
| `svc-29.4` | AS-29 | opening a lane without a claimed unit is refused | `contradicted` | `crates/actions/src/development.rs:2625-2642`, `crates/actions/src/development.rs:825-914` |
| `svc-31.1` | AS-31 | a brief becomes one campaign and one typed lead | `unimplemented` | `docs/plans/architecture/services/AS-31-marketing-campaign-and-lead-intake.md:18`, `docs/design/data/actions.json:1` |
| `svc-31.2` | AS-31 | a lead without a recorded consent or owner is refused | `unimplemented` | `docs/plans/architecture/services/AS-31-marketing-campaign-and-lead-intake.md:18`, `docs/design/data/actions.json:1` |
| `svc-31.3` | AS-31 | a campaign with no contract fails closed | `unimplemented` | `docs/plans/architecture/services/AS-31-marketing-campaign-and-lead-intake.md:18`, `docs/design/data/actions.json:1` |
| `svc-31.4` | AS-31 | intake is pull-based | `unimplemented` | `docs/plans/architecture/services/AS-31-marketing-campaign-and-lead-intake.md:18`, `docs/design/data/actions.json:1` |
| `svc-33.1` | AS-33 | a qualified lead advances to an order | `unimplemented` | `docs/plans/architecture/services/AS-33-sales-lead-to-order.md:18`, `docs/design/data/actions.json:1` |
| `svc-33.2` | AS-33 | an unqualified lead cannot become an order | `unimplemented` | `docs/plans/architecture/services/AS-33-sales-lead-to-order.md:18`, `docs/design/data/actions.json:1` |
| `svc-33.3` | AS-33 | the executor cannot approve its own sale | `unimplemented` | `docs/plans/architecture/services/AS-33-sales-lead-to-order.md:18`, `docs/design/data/actions.json:1` |
| `svc-33.4` | AS-33 | a missing sales procedure fails closed | `unimplemented` | `docs/plans/architecture/services/AS-33-sales-lead-to-order.md:18`, `docs/design/data/actions.json:1` |
| `svc-40.1` | AS-40 | a reviewed page spec publishes as a new version | `unimplemented` | `crates/actions/src/publish.rs:40-54`, `crates/actions/src/publish.rs:60-185` |
| `svc-40.2` | AS-40 | an unreviewed page spec is refused | `unimplemented` | `crates/actions/src/publish.rs:85-105`, `crates/api/tests/publish_action.rs:37-51` |
| `svc-40.3` | AS-40 | a harness failure is reported, not half-published | `unimplemented` | `docs/plans/architecture/services/AS-40-publication-seam.md:72`, `crates/api/tests/publish_action.rs:15-66` |
| `svc-40.4` | AS-40 | republishing keeps the prior version | `unimplemented` | `crates/actions/src/publish.rs:23-29`, `crates/actions/src/publish.rs:113-149` |
| `svc-41.1` | AS-41 | a bound capability returns a hit carrying its pack and layer | `extraction-wall` | `crates/actions/src/knowledge/query.rs:68-123`, `crates/actions/src/knowledge/retrieval.rs:73-100` |
| `svc-41.2` | AS-41 | an unbound capability is refused | `contradicted` | `crates/actions/src/knowledge/retrieval.rs:83-99`, `crates/actions/src/knowledge/retrieval.rs:114-121` |
| `svc-41.3` | AS-41 | an unavailable knowledge service fails closed | `contradicted` | `crates/actions/src/knowledge/retrieval.rs:86-92`, `crates/actions/src/knowledge/retrieval.rs:135-200` |
| `svc-41.4` | AS-41 | another tenant's pack is not reachable | `extraction-wall` | `crates/store/src/capability.rs:285-298`, `crates/store/src/capability.rs:855-909` |
| `svc-43.1` | AS-43 | a task request runs on the shared run path | `extraction-wall` | `crates/actions/src/board/projects.rs:1414-1476`, `crates/store/src/run.rs:1144-1165` |
| `svc-43.2` | AS-43 | a gate surfaces as a task input request | `extraction-wall` | `crates/actions/src/mcp/tasks.rs:98-135`, `crates/actions/src/mcp/tasks.rs:144-204` |
| `svc-43.3` | AS-43 | a caller without the task scope is refused | `extraction-wall` | `crates/actions/src/board/projects.rs:1420-1431`, `crates/actions/src/invoke.rs:1387-1397` |
| `svc-43.4` | AS-43 | an unauthenticated caller fails closed | `extraction-wall` | `crates/api/src/lib.rs:180-186`, `crates/api/src/lib.rs:269-283` |
