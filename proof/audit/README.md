# Conformance audit — the 73 service acceptance scenarios (#2581)

Baseline: `main@fe5fea6bd546cd5077d18986f382f2873454d4e9` on lane `issue/2581-proof-conformance-audit` (see the pushed head for the audit commit).

Every `@verify=svc-*` acceptance scenario in the 18 `docs/plans/architecture/services/AS-*.md` documents is classified from reproducible evidence as **proven**, **extraction-wall**, **unimplemented**, **contradicted** or **spec-mismatch**.

## Result

| Class | Count | Meaning |
|---|---|---|
| `proven` | 2 | Discharged by an extracted Lean theorem (an acceptance certificate, or the manifest's `PROOF-ORDER`/`WAVE1-*`). |
| `extraction-wall` | 69 | Implemented and correct; blocked from pure-leaf Lean extraction by DB/HTTP/async/String/Vec/trait dispatch. |
| `unimplemented` | 0 | No code implements the Then/And clause; named absence. |
| `contradicted` | 1 | Code exists and violates the criterion; witnessed by a failing check at the lane head. |
| `spec-mismatch` | 1 | The implementation and contract disagree on the precondition or model; the contract digest is pinned in `proof/classification/evidence.json`. |
| **Total** | **73** | |

The committed manifest (`proof/generated/manifest.json`) holds only non-service scenario ids (`CODING-SURFACE`, `PROOF-ORDER`, `WAVE1-*`, `WAVE2-*`), none of which matches a service acceptance id; two scenarios are `proven` through their acceptance certificates (`proof/certificates/svc-08.2.json`, theorem `svc_08_2_holds`; `proof/certificates/svc-10.2.json`, theorem `svc_10_2_holds`). No scenario is `unimplemented` in this revision: the twelve #2581 unimplemented rows were implemented and reclassified `extraction-wall` by #2718/#2911/#2719. One scenario is `contradicted` (`svc-31.2`, witnessed below) and one is `spec-mismatch` (`svc-41.4`, no pack-owner model), so `proof/audit/Counterexamples.lean` records that no Lean `¬ criterion` theorem applies.

## Files

| Path | What |
|---|---|
| `scripts/proof/conformance-corpus.py` | Parses the 18 AS documents into `proof/audit/corpus.json`; `--check` regenerates in memory and fails on stale/hand-edited bytes. |
| `proof/audit/corpus.json` | Derived corpus: 73 scenario rows with verify id, service, feature, scenario, ordered Given/When/Then/And steps, Verification command, source path + sha256. |
| `proof/audit/verdicts.json` | One verdict per corpus scenario with classification, summary, evidence (file:line + command), source, and witness/absence data. |
| `scripts/proof/conformance-result.py` | Derives `proof/audit/conformance.json` from `verdicts.json`; `--check` fails on an absent, stale or hand-edited result. |
| `proof/audit/conformance.json` | Committed result published by `scripts/proof/extraction-index.py`; rows `{verify, reason, kind, source, evidence}`. |
| `proof/audit/witnesses/` | `proof_bridge.py` (executable contract-derived witness runner for the contradicted rows, mapped to `crates/actions/tests/proof_bridge_witnesses.rs`); unimplemented absence probes live in `scripts/proof/absence.py`. |
| `proof/audit/Counterexamples.lean` | Records that the one contradicted criterion is not over an extracted pure function and no `¬ criterion` theorem applies. |
| `proof/scripts/audit-witnesses.sh` | `@verify=AUDIT-VERDICTS` gate: schema check + every witness failure + every absence reproduction. |
| `scripts/proof/tests/test_conformance.py` | Tests `AUDIT-CORPUS`, `AUDIT-VERDICTS` and `AUDIT-PUBLISH` (extraction-index merge). |

## Acceptance

```bash
python3 scripts/proof/conformance-corpus.py --check
python3 scripts/proof/conformance-result.py --check
bash proof/scripts/audit-witnesses.sh
python3 scripts/proof/tests/test_conformance.py
python3 scripts/proof/tests/test_extraction_index.py
```

## Contradicted scenarios (1)

| verify | scenario | contradiction | witness command (fails at head) |
|---|---|---|---|
| `svc-31.2` | a lead without a recorded consent or owner is refused | Contradicted: lead.capture accepts a lead with no consent record or accountable owner — LeadCaptureIn has no consent/owner field and the handler validates only address, source and caps, then writes the lead card and lead_capture row instead of refusing with 422. crates/actions/tests/campaign_lead.rs does not exist. | `python3 proof/audit/witnesses/proof_bridge.py svc-31.2` (exit 1) |

The eleven #2581 contradicted rows (`svc-01.3`, `svc-06.4`, `svc-10.4`, `svc-20.2`, `svc-25.2`, `svc-29.1`, `svc-29.2`, `svc-29.3`, `svc-29.4`, `svc-41.2`, `svc-41.3`) were fixed by #2718 and reclassified `extraction-wall`; their executable contract witnesses remain in `crates/actions/tests/proof_bridge_witnesses.rs` (runner `proof/audit/witnesses/proof_bridge.py`).

## Unimplemented scenarios (0)

None in this revision: every former #2581 unimplemented row is now implemented and classified `extraction-wall` (#2718, #2911, #2719).

## Spec-mismatch scenarios (1)

| verify | scenario | reason | evidence |
|---|---|---|---|
| `svc-41.4` | another tenant's pack is not reachable | Spec-mismatch: no conveyor pack-owner model exists; knowledge.query resolves capability bindings by tenant and the optional default binding can return 200; the named test crates/store/tests/capability.rs proves capability-table RLS but never calls knowledge.query, so the contract's 'another pack tenant' precondition cannot be discharged conveyor-side. | `crates/store/src/capability.rs:285-298`, `crates/store/tests/capability.rs:587-723` |

## Extraction-wall scenarios (69) — next pure leaves

Correct behaviour outside the pure-leaf boundary. The blocker and any pure decision leaf worth extracting next:

| verify | scenario | blocker | next pure leaf |
|---|---|---|---|
| `svc-01.1` | a portfolio is created once | Postgres transaction + outbox insert (async sqlx) | none substantial (key/name trim is trivial String handling) |
| `svc-01.2` | a duplicate portfolio is refused | Postgres unique index + async sqlx transaction | none: uniqueness is intentionally the DB constraint |
| `svc-01.3` | an update without its precondition is refused | Postgres transaction + If-Match precondition (async sqlx) | none: precondition status mapping lives at the HTTP/action boundary |
| `svc-01.4` | the in-flight set is one scoped read | Postgres/RLS scoped queries + async handler | in_flight_set_tx status default/parse over the tenant JSON setting (crates/store/src/spine.rs:1320) |
| `svc-01.5` | a cross-tenant read is refused | Postgres RLS/scoped transaction + SQL tenant predicate | none: tenancy guard is the DB predicate |
| `svc-04.1` | a benefit profile is created with its capabilities and a baseline | Postgres transaction + outbox insert (async sqlx) | none substantial: benefit_profile_missing completeness check (crates/domain/src/spine.rs:418) and one INSERT in insert_benefit_tx (crates/store/src/spine.rs:2739-2795) |
| `svc-04.2` | a realized status needs readings and evidence | Postgres transaction + measurement/transition reads (async sqlx) | measurement readiness check in update_benefit_tx (crates/store/src/spine.rs:3250-3275) |
| `svc-04.3` | a benefit profile with no linked outcome returns unlinked | Postgres trace_link/model_element reads + async handler (sqlx) | none substantial: read-only trace walk; outcome_element_ids_tx (crates/store/src/benefit_trace.rs:55-74) and unlinked status selection (crates/actions/src/benefit_trace.rs:613-616) |
| `svc-04.4` | a benefit dependency cycle is refused | Postgres transaction + recursive CTE cycle check (async sqlx) | cycle reachability query in insert_benefit_dependency_tx (crates/store/src/spine.rs:3760-3785) |
| `svc-05.1` | a capability is created and published through the human gate | Postgres capability insert/status update + human approval gate (async sqlx) | single INSERT in create_capability_tx (crates/store/src/capability.rs:509-536) and draft-to-active UPDATE in publish_capability_tx (crates/store/src/capability.rs:709-720) |
| `svc-05.2` | a tenant edit through update survives and is not overwritten | Postgres capability row update + If-Match version guard (async sqlx) | version-guarded UPDATE in update_capability_tx (crates/store/src/capability.rs:598-623); seed path import_capability_tx (crates/store/src/capability.rs:741-810) writes agent rows only |
| `svc-05.3` | the seven default capability domains are seeded and listed | Postgres capability_domain lazy seed + tenant read (async sqlx) | none: seven-default table in DOMAIN_CODES (crates/store/src/capability_domain.rs:22-31) and lazy ensure_capability_domains_tx (crates/store/src/capability_domain.rs:51-69) |
| `svc-05.4` | capabilities.portfolio aggregates delivery by C-ID and reports unlinked rows | Postgres multi-table aggregation read (async sqlx) | none: aggregation over existing rows in portfolio_tx (crates/store/src/capability_portfolio.rs:404-673) and unlinked assembly (crates/store/src/capability_portfolio.rs:554-565) |
| `svc-06.1` | an artefact is created with its type and approved | Postgres/sqlx async transaction + event outbox | artifact-kind completeness predicate ensure_artifact_complete_tx (crates/store/src/architecture.rs:1482) |
| `svc-06.2` | a phase advance missing a mandatory artefact is refused | sqlx async queries over profile/catalogue/artifacts | mandatory_sets_tx resolution/merge over JSON requirements (crates/store/src/architecture.rs:2972) |
| `svc-06.3` | a contract with incomplete metadata is refused | Postgres contract write + async sqlx validation and 422 refusal | none specified: implementation and test refs are in the audit verdict evidence |
| `svc-06.4` | a superseded artefact keeps its identity | Postgres transaction + FOR UPDATE row lock (async sqlx) | none: supersede is a persistence mutation |
| `svc-07.1` | a model is created in a declared language and an unknown language is refused | Postgres model insert + async handler (sqlx) | profile_or_refuse (crates/actions/src/model/mod.rs:73) and is_language (crates/store/src/model.rs:49); one INSERT in create_model_tx (crates/store/src/model.rs:315-344) |
| `svc-07.2` | element counts and unique canonical keys are enforced | Postgres model snapshot + binding-table reads (async sqlx) | binding_report element counts and duplicate-key detection (crates/actions/src/model/tools.rs:118-578) |
| `svc-07.3` | a missing trace binding is listed unbound and nothing is invented | Postgres trace_link/model_element reads (async sqlx) | unbound capability branch in binding_report (crates/actions/src/model/tools.rs:334-343) |
| `svc-07.4` | a duplicate traces link fails named | Postgres trace_link/model_element reads (async sqlx) | duplicate traces-link branch in binding_report (crates/actions/src/model/tools.rs:344-351) |
| `svc-08.1` | a project is chartered once | sqlx transaction inserts/asset/approval rows, async | none substantial; the missing sponsor-seat input is a doc-vs-input gap noted in the summary |
| `svc-08.3` | a baseline change needs a change request | sqlx async guard reading baseline/register/approval | guard decision rule over change kind/approved/baseline_ref (crates/actions/src/spine/mod.rs:2113-2147) |
| `svc-08.4` | closure with an open item is refused | Postgres published-document read + async transaction | closure_review_open_items / closure_review_items_are_none (crates/actions/src/programme.rs:293,320; String/Vec parsing blocker) |
| `svc-10.1` | a card is created in a board | sqlx transaction insert + outbox event async | none substantial; owner/assignee is absent from CardCreateIn (summary) |
| `svc-10.3` | a spec missing the delivery-item shape is refused | DB/HTTP/async action + Gherkin parser/String/Vec | validate/parse_feature/verify_id (crates/domain/src/work_package_spec.rs:159,181,471) |
| `svc-10.4` | completion without evidence is refused | Postgres transaction + board decision kernel + gate reads (async sqlx) | conveyor_proof_core::board::decide_move (crates/proof-core/src/board.rs) |
| `svc-14.1` | a qualifying item is decided by the meeting's rule | Postgres/sqlx transaction and async handler | decision-rule outcome arithmetic over (approve, reject, chair, rule) (crates/store/src/meetings.rs:2510-2586) |
| `svc-14.2` | an item missing a required department is deferred | sqlx async transaction | participation-sufficiency arithmetic and required_departments/required_seats helpers (crates/store/src/meetings.rs:2358-2392,2796,2848) |
| `svc-14.3` | a meeting cannot lower a linked approval's control | sqlx async transaction + approval/gate reads | stricter-policy comparison and evidence_count (crates/store/src/meetings.rs:2592-2615,306) |
| `svc-14.4` | an asynchronous seat decision is recorded as the meeting's | sqlx async transaction + HTTP/MCP surface plumbing | via construction and outcome arithmetic (crates/store/src/meetings.rs:2484-2586) |
| `svc-15.1` | a draft board cannot decide before its commissioning decision | Postgres governance_body/approval transaction (async sqlx) | draft-board guard in decide_board_tx (crates/store/src/architecture.rs:3550-3556); approval INSERT at crates/store/src/architecture.rs:3611-3616 |
| `svc-15.2` | a board sitting opens a meeting and pending approval and decides the subject | Postgres approval/meeting transaction + T19 decision arithmetic (async sqlx) | open_board_sitting_tx (crates/store/src/architecture.rs:3285-3416) and decide_board_sitting_tx (crates/store/src/architecture.rs:3418-3446) delegating to close_item_tx (crates/store/src/meetings.rs:2519-2586) |
| `svc-15.3` | a board decides a model subject by its published content hash | Postgres model/revision read + approval insert (async sqlx) | published_model_revision_tx (crates/store/src/architecture.rs:1715-1734) and the model subject evidence block (crates/store/src/architecture.rs:3586-3609) |
| `svc-15.4` | a delegated board decision records the delegation it cites | Postgres approval/approval_decision transaction + delegation document read (async sqlx) | delegated approval_decision insert (crates/store/src/architecture.rs:3633-3653) and evidence-only refusal (crates/actions/src/architecture.rs:3290-3296) |
| `svc-16.1` | a position is created and charted once | async Postgres transaction + recursive CTE | ScopeColumns::parse (crates/actions/src/positions.rs:740) or validate_chain (:786) |
| `svc-16.2` | an escalation with no holder in the chain is refused | async DB walk over recursive chain_of_command view | class-holding predicate position_holds_class_tx (crates/store/src/positions.rs:917-940) |
| `svc-16.3` | a lapsed delegation stops resolving on its date | async Postgres now() comparison + transaction wrapper | delegation liveness window predicate live_delegation_tx (crates/store/src/positions.rs:750-761) |
| `svc-16.4` | authority resolves to the lowest ancestor holding it | async DB recursive view + SQL walk | class-holding predicate position_holds_class_tx (crates/store/src/positions.rs:917-940) |
| `svc-20.1` | a flow metric recomputes from rows | async SQL aggregation in flow_tx | read-time rate ratio arithmetic in the handler (crates/actions/src/metrics/mod.rs:799) |
| `svc-20.2` | a threshold change without measured evidence is refused | Postgres transaction + ledger measurement query (async sqlx) | measurement classification match over metric names (crates/actions/src/metrics/mod.rs:168-177) |
| `svc-20.3` | a billing mismatch opens an incident | input validation + async DB card creation/ledger write | conveyor_domain::metrics::reconcile (crates/domain/src/metrics.rs:190) and ReconciliationState::as_str (:178-188) |
| `svc-20.4` | a usage read is tenant-scoped | async SQL aggregation + Postgres RLS/scoped transaction | none: tenant scoping is a SQL predicate |
| `svc-25.1` | a governed call resolves, validates and is ledgered | async Postgres resolve/ledger/outbox + HTTP destination dispatch | validate_input schema decision (crates/actions/src/spec.rs:1467) |
| `svc-25.2` | schema-invalid input is refused before the backend | HTTP broker dispatch + Postgres ledger/outbox (async) | validate_input schema decision (crates/actions/src/spec.rs) |
| `svc-25.3` | a destructive call without approval is refused | async DB approval/policy read + transaction | Effect::rank (crates/actions/src/spec.rs:113) and the approval-match predicate |
| `svc-25.4` | a missing credential alias fails closed | async Postgres tool resolution + HTTP dispatch | credential candidate precedence loop (crates/actions/src/invoke.rs:2882-2958) |
| `svc-29.1` | a unit is merged only after its gate is green | Postgres transaction + development step store (async sqlx) | none: step/gate persistence is transactional |
| `svc-29.2` | a merge before a green verdict is refused | Postgres transaction + gate store (async sqlx) | none: gate creation is persistence |
| `svc-29.3` | a failed deploy is rolled back | Kubernetes HTTP restore (ops.rollback) + Postgres step store (async) | rollback_target/level decision (crates/actions/src/ops/writes.rs) |
| `svc-29.4` | opening a lane without a claimed unit is refused | Postgres transaction + charter insert (async sqlx) | none: claim check is string parsing plus DB uniqueness |
| `svc-31.1` | a brief becomes one campaign and one typed lead | Postgres transaction + outbox insert (async sqlx) | none specified: implementation and test refs are in the audit verdict evidence |
| `svc-31.3` | a campaign with no contract fails closed | Postgres transaction + outbox insert (async sqlx) | none specified: implementation and test refs are in the audit verdict evidence |
| `svc-31.4` | intake is pull-based | Postgres transaction + outbox insert (async sqlx) | none specified: implementation and test refs are in the audit verdict evidence |
| `svc-33.1` | a qualified lead advances to an order | Postgres transaction + outbox insert (async sqlx) | none specified: implementation and test refs are in the audit verdict evidence |
| `svc-33.2` | an unqualified lead cannot become an order | Postgres transaction + outbox insert (async sqlx) | none specified: implementation and test refs are in the audit verdict evidence |
| `svc-33.3` | the executor cannot approve its own sale | Postgres transaction + outbox insert (async sqlx) | none specified: implementation and test refs are in the audit verdict evidence |
| `svc-33.4` | a missing sales procedure fails closed | Postgres transaction + outbox insert (async sqlx) | none specified: implementation and test refs are in the audit verdict evidence |
| `svc-40.1` | a reviewed page spec publishes as a new version | Postgres documents/approval reads + HTTP harness publish (async sqlx, reqwest) | site_publish and harness_failure (crates/actions/src/site/page_spec.rs:649) |
| `svc-40.2` | an unreviewed page spec is refused | Postgres documents/approval reads + HTTP harness publish (async sqlx, reqwest) | site_publish and harness_failure (crates/actions/src/site/page_spec.rs:649) |
| `svc-40.3` | a harness failure is reported, not half-published | Postgres documents/approval reads + HTTP harness publish (async sqlx, reqwest) | site_publish and harness_failure (crates/actions/src/site/page_spec.rs:649) |
| `svc-40.4` | republishing keeps the prior version | Postgres documents/approval reads + HTTP harness publish (async sqlx, reqwest) | site_publish and harness_failure (crates/actions/src/site/page_spec.rs:649) |
| `svc-41.1` | a bound capability returns a hit carrying its pack and layer | Postgres transaction + async reqwest HTTP to strata + String/Vec/serde_json::Value | input validation + top_k clamp (crates/actions/src/knowledge/query.rs:74-92); required-vs-optional degradation decision (retrieval.rs:142-149,179-213) |
| `svc-41.2` | an unbound capability is refused | Postgres capability resolution + async handler transaction | target resolution over manifest/audience rows (crates/actions/src/knowledge/retrieval.rs) |
| `svc-41.3` | an unavailable knowledge service fails closed | reqwest HTTP to strata + Postgres binding resolution (async) | required-vs-optional degradation decision (crates/actions/src/knowledge/retrieval.rs:142-215) |
| `svc-43.1` | a task request runs on the shared run path | Postgres run/job rows + async handler + axum/rmcp transport | start_result (crates/actions/src/mcp/tasks.rs:81-95) and output_run_id (:63-68) |
| `svc-43.2` | a gate surfaces as a task input request | Postgres approval/run reads + approvals.decide invocation + async rmcp transport | response_decision/response_reason/delegation_ref (crates/actions/src/mcp/tasks.rs:322-346,371-374) |
| `svc-43.3` | a caller without the task scope is refused | auth session/role policy resolution + async invoke/DB transaction | permits_with (spec.rs:1065-1069) + Scope::granted_to (586-687) + precheck authority match (invoke.rs:1387-1395) |
| `svc-43.4` | an unauthenticated caller fails closed | axum middleware + async auth/DB identity lookup + HTTP licence introspection + JWKS fetch/JWT verification | AuthError::code (crates/auth/src/error.rs:57-74), is_asymmetric (jwks.rs:318), is_jwt_shaped (machine.rs:67) |

## All 73 scenarios by class

| verify | service | scenario | class | evidence (file:line / command) |
|---|---|---|---|---|
| `svc-01.1` | AS-01 | a portfolio is created once | `extraction-wall` | `crates/actions/src/portfolio/portfolios.rs:73-107`, `crates/store/src/portfolio.rs:283`, `crates/actions/src/portfolio/mod.rs:84`, `crates/actions/src/portfolio/views.rs:311-325`, `crates/actions/tests/portfolio.rs:47-73` |
| `svc-01.2` | AS-01 | a duplicate portfolio is refused | `extraction-wall` | `crates/actions/src/control/mod.rs:45-54`, `crates/actions/src/portfolio/portfolios.rs:87`, `crates/actions/tests/portfolio.rs:142-155`, `crates/store/tests/portfolio.rs:150-177` |
| `svc-01.3` | AS-01 | an update without its precondition is refused | `extraction-wall` | `crates/actions/src/portfolio/portfolios.rs:154-162`, `crates/actions/src/portfolio/portfolios.rs:163-191`, `crates/store/src/portfolio.rs:339-343`, `crates/actions/tests/portfolio.rs:349-428` |
| `svc-01.4` | AS-01 | the in-flight set is one scoped read | `extraction-wall` | `crates/actions/src/spine/mod.rs:3094-3130`, `crates/store/src/spine.rs:1347-1398`, `migrations/0123_portfolio_hierarchy.sql:14`, `crates/actions/tests/portfolio.rs:159-302` |
| `svc-01.5` | AS-01 | a cross-tenant read is refused | `extraction-wall` | `crates/store/src/portfolio.rs:307-319`, `crates/actions/src/portfolio/portfolios.rs:52-59`, `crates/actions/src/portfolio/portfolios.rs:126-133`, `crates/store/tests/portfolio.rs:444-460` |
| `svc-04.1` | AS-04 | a benefit profile is created with its capabilities and a baseline | `extraction-wall` | `crates/actions/src/spine/mod.rs:4109-4176`, `crates/store/src/spine.rs:2739-2795`, `crates/domain/src/spine.rs:418-470`, `crates/actions/tests/benefit_lifecycle.rs:98-160`, `crates/actions/tests/benefit_lifecycle.rs:960-1005`, `crates/actions/tests/benefit_lifecycle.rs:1008-1045` |
| `svc-04.2` | AS-04 | a realized status needs readings and evidence | `extraction-wall` | `crates/actions/src/spine/mod.rs:4463-4541`, `crates/store/src/spine.rs:3217-3280`, `crates/actions/src/spine/mod.rs:260-283`, `crates/actions/tests/benefit_evaluation.rs:183-212`, `crates/actions/tests/benefit_lifecycle.rs:548-600` |
| `svc-04.3` | AS-04 | a benefit profile with no linked outcome returns unlinked | `extraction-wall` | `crates/actions/src/benefit_trace.rs:406-629`, `crates/store/src/benefit_trace.rs:36-74`, `crates/actions/tests/benefits_trace.rs:476-503`, `scripts/ci/tests/arch_benefits_trace.sh:324-360` |
| `svc-04.4` | AS-04 | a benefit dependency cycle is refused | `extraction-wall` | `crates/actions/src/spine/mod.rs:4614-4640`, `crates/store/src/spine.rs:3726-3800`, `crates/actions/src/spine/mod.rs:154-159`, `crates/actions/tests/benefit_structures.rs:431-480` |
| `svc-05.1` | AS-05 | a capability is created and published through the human gate | `extraction-wall` | `crates/actions/src/capability/capabilities.rs:414-498`, `crates/actions/src/capability/capabilities.rs:500-551`, `crates/store/src/capability.rs:509-536`, `crates/store/src/capability.rs:693-738`, `crates/actions/tests/capability_catalogue.rs:297-356`, `crates/actions/tests/capability_catalogue.rs:358-441`, `scripts/ci/tests/arch_capability_catalogue.sh:305-324` |
| `svc-05.2` | AS-05 | a tenant edit through update survives and is not overwritten | `extraction-wall` | `crates/actions/src/capability/capabilities.rs:553-644`, `crates/store/src/capability.rs:555-638`, `crates/store/src/capability.rs:741-810`, `crates/actions/tests/capability_catalogue.rs:444-530`, `scripts/ci/tests/arch_capability_catalogue.sh:325-342` |
| `svc-05.3` | AS-05 | the seven default capability domains are seeded and listed | `extraction-wall` | `crates/actions/src/capability/domains.rs:21-43`, `crates/store/src/capability_domain.rs:22-31`, `crates/store/src/capability_domain.rs:51-69`, `crates/store/tests/capability_domain_vocabulary.rs:115-190`, `scripts/ci/tests/arch_capability_catalogue.sh:142-172` |
| `svc-05.4` | AS-05 | capabilities.portfolio aggregates delivery by C-ID and reports unlinked rows | `extraction-wall` | `crates/actions/src/capability/portfolio.rs:66-147`, `crates/store/src/capability_portfolio.rs:404-673`, `crates/actions/tests/capability_portfolio.rs:124-307`, `scripts/ci/tests/arch_capability_catalogue.sh:373-405` |
| `svc-06.1` | AS-06 | an artefact is created with its type and approved | `extraction-wall` | `crates/actions/src/architecture.rs:429-470`, `crates/actions/src/architecture.rs:624-644`, `crates/store/src/architecture.rs:1276-1323`, `crates/store/src/architecture.rs:1536-1587`, `crates/actions/tests/architecture_artifacts.rs:49-144` |
| `svc-06.2` | AS-06 | a phase advance missing a mandatory artefact is refused | `extraction-wall` | `crates/actions/src/architecture.rs:2152`, `crates/actions/src/architecture.rs:110-112`, `crates/store/src/architecture.rs:3075-3229`, `crates/store/src/architecture.rs:3325-3327`, `crates/actions/tests/togaf_phase_g.rs:133`, `crates/actions/tests/togaf_profile_gates.rs:185-220`, `crates/api/tests/togaf_architecture_phases.rs:68-384` |
| `svc-06.3` | AS-06 | a contract with incomplete metadata is refused | `extraction-wall` | `crates/store/src/architecture.rs:2640-2645`, `crates/store/src/architecture.rs:2670-2725`, `migrations/0207_architecture_contract_metadata.sql:7-10`, `crates/actions/tests/architecture_contracts.rs:199-280` |
| `svc-06.4` | AS-06 | a superseded artefact keeps its identity | `extraction-wall` | `crates/store/src/architecture.rs:1592-1678`, `crates/store/src/architecture.rs:1611-1630`, `crates/store/src/architecture.rs:1631-1648`, `crates/actions/tests/architecture_supersede_entries.rs:84-151`, `crates/api/tests/architecture_artifacts.rs:118-143` |
| `svc-07.1` | AS-07 | a model is created in a declared language and an unknown language is refused | `extraction-wall` | `crates/actions/src/model/models.rs:73-139`, `crates/actions/src/model/mod.rs:73-84`, `crates/store/src/model.rs:46-52`, `crates/store/src/model.rs:315-344`, `crates/actions/tests/model_bpmn.rs:44-86` |
| `svc-07.2` | AS-07 | element counts and unique canonical keys are enforced | `extraction-wall` | `crates/actions/src/model/tools.rs:591-654`, `crates/actions/src/model/tools.rs:118-578`, `crates/actions/src/model/tools.rs:33-73`, `crates/store/src/model_binding.rs:41-197`, `crates/actions/tests/arch_model_bindings.rs:840-886`, `scripts/ci/tests/arch_programme_model_bindings.sh:402-432` |
| `svc-07.3` | AS-07 | a missing trace binding is listed unbound and nothing is invented | `extraction-wall` | `crates/actions/src/model/tools.rs:591-654`, `crates/actions/src/model/tools.rs:334-343`, `crates/actions/src/model/tools.rs:556-576`, `crates/actions/tests/arch_model_bindings.rs:793-837`, `scripts/ci/tests/arch_programme_model_bindings.sh:390-401` |
| `svc-07.4` | AS-07 | a duplicate traces link fails named | `extraction-wall` | `crates/actions/src/model/tools.rs:591-654`, `crates/actions/src/model/tools.rs:344-351`, `crates/actions/src/model/tools.rs:556-576`, `crates/actions/tests/arch_model_bindings.rs:889-925`, `scripts/ci/tests/arch_programme_model_bindings.sh:433-440` |
| `svc-08.1` | AS-08 | a project is chartered once | `extraction-wall` | `crates/actions/src/pm/mod.rs:611-693`, `crates/actions/src/pm/mod.rs:569-587`, `crates/actions/tests/project_types.rs:145-211`, `crates/api/tests/pm_lifecycle.rs:190-271` |
| `svc-08.2` | AS-08 | the executor cannot approve its own gate | `proven` | `crates/actions/src/pm/mod.rs:501`, `crates/actions/src/pm/mod.rs:1004-1119`, `crates/store/src/approval.rs:1193-1225`, `crates/actions/src/control/mod.rs:245-262`, `crates/actions/tests/pm_gate_proof.rs:90-290`, `crates/api/tests/pm_self_approval.rs:197-249`, `proof/Proof.lean + proof/certificates/svc-08.2.json` |
| `svc-08.3` | AS-08 | a baseline change needs a change request | `extraction-wall` | `crates/actions/src/spine/mod.rs:2104-2153`, `crates/actions/src/pm/mod.rs:863`, `crates/store/src/spine.rs:525`, `crates/actions/tests/pm_gate_unit_proof.rs:149-300`, `crates/api/tests/pm_baseline_change.rs:218-259`, `crates/api/tests/pm_baseline_change.rs:425-465` |
| `svc-08.4` | AS-08 | closure with an open item is refused | `extraction-wall` | `crates/actions/src/board/projects.rs:502-561`, `crates/actions/src/programme.rs:249-283`, `crates/actions/src/programme.rs:514-524`, `crates/actions/tests/close_gate.rs:39-234`, `crates/actions/tests/programme_close.rs:832-848` |
| `svc-10.1` | AS-10 | a card is created in a board | `extraction-wall` | `crates/actions/src/board/cards.rs:393-565`, `crates/actions/src/board/views.rs:909-961`, `crates/actions/tests/board.rs:266-655` |
| `svc-10.2` | AS-10 | an invalid transition is refused | `proven` | `crates/actions/src/board/cards.rs:751-848`, `crates/actions/src/board/matrix.rs:115-117`, `crates/actions/src/board/matrix.rs:197-220`, `crates/domain/src/board.rs:271`, `crates/actions/tests/board.rs:862-895`, `crates/actions/tests/board_satellites.rs:250-345`, `proof/Proof.lean + proof/certificates/svc-10.2.json` |
| `svc-10.3` | AS-10 | a spec missing the delivery-item shape is refused | `extraction-wall` | `crates/actions/src/board/work_package_specs.rs:206-275`, `crates/actions/src/board/work_package_specs.rs:523-534`, `crates/domain/src/work_package_spec.rs:159-175`, `crates/domain/src/work_package_spec.rs:342-347`, `crates/actions/tests/card_done_gate.rs:1056-1083`, `apps/server/Cargo.toml:2`, `apps/server/tests/card_spec_refusal.rs:154-186` |
| `svc-10.4` | AS-10 | completion without evidence is refused | `extraction-wall` | `crates/actions/src/board/cards.rs:66-188`, `crates/actions/src/board/cards.rs:751-800`, `crates/actions/tests/card_done_gate.rs:1848-1888`, `crates/actions/tests/card_done_gate.rs:1890-2136` |
| `svc-14.1` | AS-14 | a qualifying item is decided by the meeting's rule | `extraction-wall` | `crates/actions/src/meetings.rs:794-824`, `crates/store/src/meetings.rs:2294-2668`, `crates/store/src/meetings.rs:2484-2488`, `crates/store/src/approval.rs:1347`, `crates/api/tests/meetings_decision.rs:49-148` |
| `svc-14.2` | AS-14 | an item missing a required department is deferred | `extraction-wall` | `crates/store/src/meetings.rs:2350-2392`, `crates/store/src/meetings.rs:2398-2406`, `crates/store/src/meetings.rs:2671-2715`, `crates/api/tests/meetings_attendance.rs:81-158` |
| `svc-14.3` | AS-14 | a meeting cannot lower a linked approval's control | `extraction-wall` | `crates/store/src/meetings.rs:2588-2637`, `crates/actions/src/meetings.rs:41`, `crates/actions/src/meetings.rs:761-776`, `crates/api/tests/meetings_policy.rs:1-166`, `crates/api/tests/meetings_decision.rs:153-224` |
| `svc-14.4` | AS-14 | an asynchronous seat decision is recorded as the meeting's | `extraction-wall` | `crates/actions/src/meetings.rs:598-618`, `crates/actions/src/meetings.rs:714-756`, `crates/store/src/meetings.rs:1192-1340`, `crates/store/src/meetings.rs:2484-2586`, `crates/store/src/meetings.rs:1993-2089`, `crates/api/tests/meetings_human_seat.rs:88-204` |
| `svc-15.1` | AS-15 | a draft board cannot decide before its commissioning decision | `extraction-wall` | `crates/actions/src/architecture.rs:3265-3337`, `crates/store/src/architecture.rs:3484-3560`, `crates/store/src/architecture.rs:3611-3616`, `crates/actions/src/architecture.rs:79-99`, `crates/store/tests/architecture_board.rs:146-196`, `crates/actions/tests/pr-arch-14.rs:195-303` |
| `svc-15.2` | AS-15 | a board sitting opens a meeting and pending approval and decides the subject | `extraction-wall` | `crates/actions/src/architecture.rs:3408-3448`, `crates/actions/src/architecture.rs:3462-3485`, `crates/store/src/architecture.rs:3285-3416`, `crates/store/src/architecture.rs:3418-3446`, `crates/store/src/meetings.rs:2519-2586`, `crates/actions/tests/pr-arch-14.rs:304-440` |
| `svc-15.3` | AS-15 | a board decides a model subject by its published content hash | `extraction-wall` | `crates/actions/src/architecture.rs:3265-3337`, `crates/store/src/architecture.rs:1715-1734`, `crates/store/src/architecture.rs:3586-3609`, `crates/actions/tests/arch_model_artefacts.rs:514-611`, `scripts/ci/tests/arch_model_artefacts.sh:215-240` |
| `svc-15.4` | AS-15 | a delegated board decision records the delegation it cites | `extraction-wall` | `crates/actions/src/architecture.rs:3290-3325`, `crates/actions/src/programme.rs:414-479`, `crates/store/src/architecture.rs:3633-3653`, `crates/store/tests/architecture_board.rs:92-143`, `crates/actions/tests/pr-arch-14.rs:443-530` |
| `svc-16.1` | AS-16 | a position is created and charted once | `extraction-wall` | `crates/actions/src/positions.rs:304-351`, `crates/store/src/positions.rs:346-406`, `crates/actions/src/positions.rs:475-538`, `crates/store/src/positions.rs:590-663`, `crates/actions/tests/positions.rs:147-259` |
| `svc-16.2` | AS-16 | an escalation with no holder in the chain is refused | `extraction-wall` | `crates/actions/src/positions.rs:564-615`, `crates/store/src/positions.rs:574-585`, `crates/store/src/positions.rs:948-969`, `crates/actions/tests/positions.rs:936-959` |
| `svc-16.3` | AS-16 | a lapsed delegation stops resolving on its date | `extraction-wall` | `crates/actions/src/authority.rs:315-356`, `crates/store/src/positions.rs:750-771`, `crates/store/src/positions.rs:797-850`, `crates/actions/tests/positions.rs:328-410`, `crates/actions/tests/positions.rs:999-1047`, `crates/actions/tests/job_authority.rs:251-387` |
| `svc-16.4` | AS-16 | authority resolves to the lowest ancestor holding it | `extraction-wall` | `crates/actions/src/positions.rs:564-615`, `crates/store/src/positions.rs:574-585`, `crates/store/src/positions.rs:955-967`, `crates/actions/tests/positions.rs:915-932` |
| `svc-20.1` | AS-20 | a flow metric recomputes from rows | `extraction-wall` | `crates/actions/src/metrics/mod.rs:772-810`, `crates/store/src/metrics.rs:1335-1425`, `crates/actions/tests/metrics.rs:646-828`, `crates/actions/tests/metrics.rs:852-938` |
| `svc-20.2` | AS-20 | a threshold change without measured evidence is refused | `extraction-wall` | `crates/actions/src/metrics/mod.rs:150-205`, `crates/actions/src/metrics/mod.rs:188-200`, `crates/actions/tests/metrics.rs:1646-1689` |
| `svc-20.3` | AS-20 | a billing mismatch opens an incident | `extraction-wall` | `crates/actions/src/metrics/mod.rs:1236-1385`, `crates/domain/src/metrics.rs:169-197`, `crates/actions/tests/metrics.rs:1014-1176` |
| `svc-20.4` | AS-20 | a usage read is tenant-scoped | `extraction-wall` | `crates/actions/src/metrics/mod.rs:668-701`, `crates/store/src/metrics.rs:582-649`, `crates/store/tests/metrics_.rs:54-124` |
| `svc-25.1` | AS-25 | a governed call resolves, validates and is ledgered | `extraction-wall` | `crates/actions/src/broker.rs:319-336`, `crates/actions/src/broker.rs:428-830`, `crates/actions/src/broker.rs:946-1202`, `crates/actions/tests/tool_platform.rs:566-601`, `crates/actions/tests/tool_platform.rs:1078-1138` |
| `svc-25.2` | AS-25 | schema-invalid input is refused before the backend | `extraction-wall` | `crates/actions/src/broker.rs:533-548`, `crates/actions/tests/tool_input_schema.rs:67-165`, `crates/actions/tests/internal_agent_runtime.rs:1586` |
| `svc-25.3` | AS-25 | a destructive call without approval is refused | `extraction-wall` | `crates/actions/src/broker.rs:647-666`, `crates/actions/src/control/approvals.rs:1091-1115`, `crates/actions/tests/tool_platform.rs:1143-1173`, `crates/actions/tests/tool_execution_destructive.rs:15-106` |
| `svc-25.4` | AS-25 | a missing credential alias fails closed | `extraction-wall` | `crates/actions/src/broker.rs:495-507`, `crates/actions/tests/tool_platform.rs:1607-1650`, `crates/actions/tests/tool_credentials.rs:184-236`, `crates/actions/src/invoke.rs:2882-2958` |
| `svc-29.1` | AS-29 | a unit is merged only after its gate is green | `extraction-wall` | `crates/actions/src/development.rs:1277-1320`, `crates/actions/src/development.rs:1164-1200`, `crates/actions/tests/dev_family.rs:669-747` |
| `svc-29.2` | AS-29 | a merge before a green verdict is refused | `extraction-wall` | `crates/actions/src/development.rs:1438-1475`, `crates/actions/tests/dev_family.rs:749-819` |
| `svc-29.3` | AS-29 | a failed deploy is rolled back | `extraction-wall` | `crates/actions/src/development.rs:1650-1805`, `crates/actions/src/ops/writes.rs:340-422`, `crates/actions/tests/dev_family.rs:821-884`, `crates/actions/tests/development_project.rs:1259-1340` |
| `svc-29.4` | AS-29 | opening a lane without a claimed unit is refused | `extraction-wall` | `crates/actions/src/development.rs:2754-2805`, `crates/actions/src/development.rs:825-1112`, `crates/actions/tests/dev_family.rs:903-970` |
| `svc-31.1` | AS-31 | a brief becomes one campaign and one typed lead | `extraction-wall` | `crates/actions/src/campaign.rs:285,389`, `crates/store/src/campaign.rs:194,344`, `crates/actions/tests/campaign_lead.rs:107-204` |
| `svc-31.2` | AS-31 | a lead without a recorded consent or owner is refused | `contradicted` | `crates/actions/src/lead.rs:51-81`, `crates/actions/src/lead.rs:293-559`, `docs/design/data/actions.json:445` |
| `svc-31.3` | AS-31 | a campaign with no contract fails closed | `extraction-wall` | `crates/actions/src/campaign.rs:285`, `crates/store/src/campaign.rs:174`, `crates/actions/tests/campaign_lead.rs:271-356` |
| `svc-31.4` | AS-31 | intake is pull-based | `extraction-wall` | `crates/actions/src/campaign.rs:389`, `crates/store/src/campaign.rs:386`, `crates/actions/tests/campaign_lead.rs:358-470` |
| `svc-33.1` | AS-33 | a qualified lead advances to an order | `extraction-wall` | `crates/actions/src/sales.rs:194,426`, `crates/store/src/sales.rs:108`, `crates/actions/tests/sales_lead_order.rs:223-288` |
| `svc-33.2` | AS-33 | an unqualified lead cannot become an order | `extraction-wall` | `crates/actions/src/sales.rs:194`, `crates/actions/tests/sales_lead_order.rs:155`, `crates/actions/tests/sales_lead_order.rs:290-333` |
| `svc-33.3` | AS-33 | the executor cannot approve its own sale | `extraction-wall` | `crates/actions/src/sales.rs:426`, `crates/actions/tests/sales_lead_order.rs:335-417` |
| `svc-33.4` | AS-33 | a missing sales procedure fails closed | `extraction-wall` | `crates/actions/src/sales.rs:194`, `crates/actions/tests/sales_lead_order.rs:419-480` |
| `svc-40.1` | AS-40 | a reviewed page spec publishes as a new version | `extraction-wall` | `crates/actions/src/site/page_spec.rs:649`, `proof/bindings/as-40-publication.toml:35`, `crates/actions/tests/site_actions.rs:1` |
| `svc-40.2` | AS-40 | an unreviewed page spec is refused | `extraction-wall` | `crates/actions/src/site/page_spec.rs:649`, `proof/bindings/as-40-publication.toml:35`, `crates/actions/tests/site_actions.rs:1` |
| `svc-40.3` | AS-40 | a harness failure is reported, not half-published | `extraction-wall` | `crates/actions/src/site/page_spec.rs:649`, `proof/bindings/as-40-publication.toml:35`, `crates/actions/tests/site_actions.rs:1` |
| `svc-40.4` | AS-40 | republishing keeps the prior version | `extraction-wall` | `crates/actions/src/site/page_spec.rs:649`, `proof/bindings/as-40-publication.toml:35`, `crates/actions/tests/site_actions.rs:1` |
| `svc-41.1` | AS-41 | a bound capability returns a hit carrying its pack and layer | `extraction-wall` | `crates/actions/src/knowledge/query.rs:68-123`, `crates/actions/src/knowledge/retrieval.rs:73-100`, `crates/actions/src/knowledge/retrieval.rs:103-222`, `crates/actions/tests/knowledge_binding.rs:24-152` |
| `svc-41.2` | AS-41 | an unbound capability is refused | `extraction-wall` | `crates/actions/src/knowledge/query.rs:95-107`, `crates/actions/src/knowledge/retrieval.rs:73-100`, `crates/actions/tests/knowledge_binding.rs:157-236` |
| `svc-41.3` | AS-41 | an unavailable knowledge service fails closed | `extraction-wall` | `crates/actions/src/capability/views.rs:164-184`, `crates/actions/src/knowledge/retrieval.rs:120-235`, `crates/actions/tests/strata_live_action.rs:225-318` |
| `svc-41.4` | AS-41 | another tenant's pack is not reachable | `spec-mismatch` | `crates/store/src/capability.rs:285-298`, `crates/store/tests/capability.rs:587-723` |
| `svc-43.1` | AS-43 | a task request runs on the shared run path | `extraction-wall` | `crates/actions/src/board/projects.rs:1414-1476`, `crates/store/src/run.rs:1144-1165`, `crates/store/src/run.rs:1980-2001`, `crates/actions/src/control/run_create.rs:250-288`, `crates/actions/src/mcp.rs:220-335`, `crates/actions/src/mcp/tasks.rs:81-95`, `crates/actions/tests/mcp_tasks_contract.rs:14-55`, `crates/api/tests/mcp_tasks.rs:113-353` |
| `svc-43.2` | AS-43 | a gate surfaces as a task input request | `extraction-wall` | `crates/actions/src/mcp/tasks.rs:98-135`, `crates/actions/src/mcp/tasks.rs:144-204`, `crates/actions/src/mcp/tasks.rs:260-318`, `crates/actions/src/mcp/tasks.rs:411-508`, `crates/api/tests/mcp_tasks.rs:176-212`, `crates/actions/tests/agent_run_resolved.rs:1` |
| `svc-43.3` | AS-43 | a caller without the task scope is refused | `extraction-wall` | `crates/actions/src/board/projects.rs:1420-1431`, `crates/actions/src/invoke.rs:1387-1397`, `crates/actions/src/invoke.rs:1789-1794`, `crates/actions/src/spec.rs:586-687`, `crates/actions/src/mcp.rs:228-250`, `crates/actions/tests/mcp_meta.rs:31-78`, `crates/actions/tests/parity_http_mcp.rs:11298-11349` |
| `svc-43.4` | AS-43 | an unauthenticated caller fails closed | `extraction-wall` | `crates/api/src/lib.rs:180-186`, `crates/api/src/lib.rs:269-283`, `crates/api/src/extract.rs:35-49`, `crates/api/src/error.rs:143-150`, `crates/auth/src/error.rs:8-74`, `crates/auth/src/jwks.rs:262-300`, `crates/auth/src/machine.rs:67-273`, `crates/actions/tests/parity_http_mcp.rs:1`, `crates/api/tests/web_hosts.rs:54-57` |
