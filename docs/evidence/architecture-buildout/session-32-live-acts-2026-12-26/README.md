# Session 32 live acts — 2026-12-26

Live service: `https://conveyor.nonagentic.ai`, tenant `nonagentic`. The session has two phases:

1. **Morning live acts (07:47–08:23Z, before the merge)** — executed against the pre-deploy build
   `CONVEYOR_GIT_SHA=9226a38fe9dc87e86c87f13fca383e05f126b4b1` (baseline collected
   2026-12-26T07:24:27Z: 284 migrations applied, highest `0289_produce_qc_result.sql`; image
   `sha256:78aa6dd3…`; PR #3758 was CLOSED unmerged so none of the lane's changes were live).
2. **Post-deploy live acts (21:34–21:51Z, after PR #3780 merged 20:54:12Z as `2cea1ac7…` and
   deployed)** — CONVEYOR-STRATEGY model publish + Board approval, truthful model metadata update,
   content page compose + render plan, 7/7 content probes, 8 content capability agents, and final
   independent verification.

All facts below come from the machine result files in this directory (listed at the end) and the
filed release receipt (`docs/evidence/RELEASE-2cea1ac75e6bca9f9ba63aee55cea3b52e50bddb.md`,
`docs/evidence/v4-release-receipt-2cea1ac7.json`). No metadata, approval or id was invented; where a
required input had no authoritative source the act was left live-pending.

## Merge and deploy — PR #3780 → `2cea1ac7`

| Field | Value |
|---|---|
| PR | **#3780** (`issue/3330-rework-pin-refresh`), **MERGED** 2026-12-26T20:54:12Z |
| Merge commit | `2cea1ac75e6bca9f9ba63aee55cea3b52e50bddb` |
| PR head | `bfbe2c5bc86abec344995b0e15c5affcf8ccafcb` (`bfbe2c5b`); tree `7c65491fa5cd750b067b7d51098fbaaf078dacb6` = merge tree |
| Deployed image | `ghcr.io/nonagenticai/conveyor@sha256:6ebd461200ff4b3f5323f37bc59d98674304125066b1d8147f449f0f37bc5c34` |
| Build time | `2026-12-26T21:00:01Z` (`content-live.json` deploy.version.build_time; `deploy-proof.json` carries no build_time field) |
| Deployed revision | `CONVEYOR_GIT_SHA=2cea1ac75e6bca9f9ba63aee55cea3b52e50bddb` in all four workloads |
| Migrations | **326** applied; highest `migrations/0331_tranche_reopen.sql`; init `migrate` exit 0 on all pods; origin/main tip at measurement `4b68fda4a15a798e24dd338f5e65003be9a9d7b0` also has 326 migration files ending `0331_tranche_reopen.sql` |
| Pods | **4/4 ready**: conveyor 2/2 (`conveyor-696b74b8f8-bxk6d` on <node>, `conveyor-696b74b8f8-t8f5s` on <node>), conveyor-worker 1/1 (`conveyor-worker-848ff8c68-stldf` on <node>), conveyor-record-worker 1/1 (`conveyor-record-worker-bfdcc755d-jr4wj` on <node>); all Running/Ready, restartCount 0 |
| Health | `GET /health` **200** `{"status":"ok"}`; `GET /health/ready` **200** `{"status":"ok","components":{"database":{"status":"ok"},"action_registry":{"status":"ok"},"worker":{"status":"ok"}}}` |
| `/api/actions` | **200**, **1,536** role-filtered actions (approver bearer, generated 2026-12-26T21:34:22Z); all six new actions present: `content.page_list`, `content.page_get`, `content.qa_record`, `content.build_verify`, `media.qa_page`, `erp.invoice_from_acceptance` |
| `/content` | **200** `text/html` |
| Registry invariants | `python3 -I scripts/check-registry-invariants.py --rev 2cea1ac75e6bca9f9ba63aee55cea3b52e50bddb` exit 0: 1,537 actions consistent across EXPECTED, the api count, parity samples and the actions dump |
| CI | PR #3780 `ci` run 51993035942 **success** (policy job + evidence-ratchet step success at head `bfbe2c5b`); main push `ci` run 52007247022 **success** (image, checks; policy skipped on push main) |

Deployed identity measured by `s32-deploy-proof.json` at 2026-12-26T21:39:24Z. Independent final
verification at 2026-12-26T21:49:17Z confirmed every deployment check: `pods_running_4_of_4`,
`all_containers_ready`, `conveyor_git_sha_all_match_target`, `image_digest_all_workloads_match`,
`migrator_326_all_pods`, `migrator_init_exit_0_all_pods`, `health_200_status_ok`,
`health_ready_200_all_ok`.

## Release receipt

Files: `docs/evidence/RELEASE-2cea1ac75e6bca9f9ba63aee55cea3b52e50bddb.md` and
`docs/evidence/v4-release-receipt-2cea1ac7.json` (measured 2026-12-26T21:43:05Z).

- Validator (`python3 scripts/release-receipt.py check --receipt docs/evidence/v4-release-receipt-2cea1ac7.json --deployed 2cea1ac75e6bca9f9ba63aee55cea3b52e50bddb`):
  **OK — 8 probes PASS; rollback 165s** (exit 0; re-run 2026-12-26).
- 8/8 probes PASS: api-health, ready, actions-list (1,536, six new present), web-root (including
  `/content` 200), worker (4/4 on the image digest and sha), auth-realm
  (`auth.nonagentic.ai/realms/portal` 200), registry-count (1,537 consistent), evidence-ratchet
  (PR #3780 CI run 51993035942 and main push run 52007247022; the separate design-pack-publish run
  52007246998 failure is the post-merge defect below).
- Rollback: **165 s** (2 m 45 s) from image-automation suspend to restored-and-ready — the
  2026-11-27 live drill measurement (`docs/evidence/S14-rollback-2026-11-27.md`), not re-exercised
  in this session; inside the 15-minute ceiling.
- `s32-release.json` records an earlier validator run (`exit 1`, `REFUSED`, probe `evidence-ratchet`
  is FAIL) before the filed receipt's evidence-ratchet probe carried PASS; re-running the validator
  against the filed receipt gives OK 8/8 as above. The design-pack-publish failure is recorded
  honestly in the receipt and below, not masked.

### Post-merge defect — design-pack-publish run 52007246998 failed

| Field | Value |
|---|---|
| Run | `52007246998` (`design-pack-publish`, push, main, head `2cea1ac75e6bca9f9ba63aee55cea3b52e50bddb`; created 2026-12-26T20:54:14Z, completed 20:58:54Z) — **failure** |
| Failing step | step 5 `one atomic ref update, never a pull request` (20:54:50Z → 20:58:52Z) |
| Classification | `real_content_check_data_failure` — real data/content checks, not infra/transient |
| Checks | 166 run; **163 passed, 3 failed** |
| Failed 1 | `python3 -I scripts/verify-claims.py --check` → `claims: FAIL project:T10: PROVEN project receipt is not proof: the acceptance receipt is stale: it names snapshot 3d38a377cf71c0afb8c06846e83e67f083e7143f, the installed snapshot 9657884d89bd6a1acd5ec9a572afd4d056f942e8; a receipt proves only at the snapshot git_sha` |
| Failed 2 | `bash scripts/ci/tests/choice_analysis.sh` → `AssertionError: (12, 15)` |
| Failed 3 | `bash scripts/ci/tests/studio_roadmap.sh REM.2` → `7 passed, 1 failed` (`FAIL: REM.2 — the claim ledger passes verify-claims --check`) |
| Refs (publish did not occur) | `design-pack-live` remains `71a6b6299d0ac8ea48bdb2c7f5a57d0f7040b24b` (`design-pack-live: from c84e2d7b4edbf5a24890da7dba40a37901246a61`, 2026-12-26T16:07:56Z; prior run 51971532224 succeeded at `c84e2d7b`); `design-pack-data` = `063767246987903d73630c34479132585f5d4c1e` (`design-pack-data: snapshot bundle 20261226T155600Z`); no `refs/tags/design-pack-data-at/2cea1ac…` tag (18 tags exist) |
| Live bundle (`design-pack-live`) | snapshot generated_at 2026-12-25T18:25:06Z, git_sha `3d38a377…`, 317 governed assets / 122 ADR rows (109 approved, 5 draft, 7 archived, 1 superseded; adr-0042 present, status approved), 2227 documents, 83 projects, 321 contracts — expected 315 governed assets / 121 ADR rows (`matches_expected_counts: false`) |
| Staging bundle (`design-pack-data`) | generated_at 2026-12-26T08:06:21Z, git_sha `9657884d…`, 317 governed assets / 122 ADR rows, 2258 documents, 84 projects, 326 contracts |
| Served snapshot | `https://conveyor.nonagentic.ai/design/data/snapshot.js` sha256 `bd838b50c93f146fcdd0f0edf64bc4527ccba8d4d3e84394a481c51bc65a370f`, git_sha `2cea1ac75e6bca9f9ba63aee55cea3b52e50bddb`, 317 governed assets / 122 ADR rows, 2258 documents, 84 projects, 326 contracts |
| Pod pack file | `/pack/current/docs/design/data/snapshot.js` sha256 `7184511f2dc31de8bbd056375b0d3ad64bf4b1456695926dbaeba0afed933f91` matches origin/design-pack-live (`71a6b629`) |
| Study freshness (`check-study-freshness.py --live`) | **DRIFT**: exit 1, 20 figures vs `docs/evidence/study-snapshot-2026-12-24` (worktree HEAD `e0e8c653`); origin/main `study-snapshot-2026-12-26` exit 1, 16 figures. Live 2258 documents / 317 governed assets / 326 contracts / 84 projects vs evidence 2227/315/321/83 (origin/main) and 2220/315/319/82 (worktree) |
| Known follow-ups | refresh the T10 acceptance receipt to the installed snapshot `9657884d89bd6a1acd5ec9a572afd4d056f942e8`; fix `choice_analysis` (12, 15); re-run `design-pack-publish`; refresh the study snapshot evidence |

## Post-deploy live acts (after `2cea1ac7` deployed)

### CONVEYOR-STRATEGY model publish

- Model `01a2ab48-538a-7352-9853-81191838d917`, project CONVEYOR-STRATEGY
  `01a29282-a9f9-7212-8798-0311e8be4fc7`.
- `models.publish` rc 0 → **published revision `01a2b446-d9ff-7bfc-9eeb-dd134c967eab`**, seq 1,
  **content_hash `02c3ccabcc85cae6a8f2c5cf7aac658947522855376ff1f26f5ceed51ed058c5`**
  (exact hash ends `…058c5`; the earlier brief/draft quoted `…088c5` — a one-hex-digit typo; live
  `models.get` validation hash and `s32-model-publish.json` agree on `…058c5`).
- Latest validation run `01a2ab5a-a586-74c5-a5ed-955f2616061e`: ruleset `conveyor-archimate-3.2-v1`
  v2, status `ok`, 0 findings; validation content_hash equals the published content_hash
  (`published_hash_matches_validation: true`).
- Board approval **`01a2b447-0191-79e9-a20d-cc15197420d1`** (`architecture.board_decide`, body
  `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e` conveyor-architecture-board, subject_kind `model`, decision
  `approved`, delegation_ref `01a2757e-5905-778d-bf46-25155d50a106`); readback status `approved`;
  visible in `approvals.list`.
- Readback: version 2, head_revision 1, `published_revision_id` = `01a2b446-…` (`models.get`
  exposes `published_revision: null` alongside the set id; matched by final verification).

### Truthful metadata update (`models.update`)

The final verifier (21:49:17Z) flagged the published model's metadata as a usability blocker: title
still said `DRAFT` and description said `Not published.` (observation `model_metadata_stale`). At
21:50:45Z `models.update` (with `_version` 2 precondition) made the minimal truthful change:

- title: `CONVEYOR-STRATEGY — DRAFT Phase B business architecture (Business layer + Strategy
  reference slice)` → `CONVEYOR-STRATEGY — Phase B business architecture (Business layer + Strategy
  reference slice)`
- description: removed "model stays an offline draft until" and "the draft model carries … Not
  published."; now "the BA1.3 model-binding/DB half lands in WP-14 #3164" and "the model carries 164
  elements … 318 relationships and 5 views".
- Version **2 → 3**; `published_revision_id` unchanged (`01a2b446-…`), `head_revision` 1 unchanged,
  content_hash unchanged (`02c3ccab…058c5`), graph counts unchanged (164 elements / 318
  relationships / 5 views); validation still `ok`; 14/14 checks passed; `result.status: SUCCESS`.
- Source inspection: `models.update` updates metadata and version only (`crates/store/src/model.rs`
  `update_model_tx`); it does not touch revision graph, `published_revision_id`, `head_revision` or
  the validation content hash.

### Content page and content production primitives

- Content page document **`01a2b447-36b6-719d-80e8-f4c188460474`** (`documents.compose`, active v1,
  idempotence check found no existing spec):
  title `Conveyor — one Rust application`, content_type `text/markdown`, `meta.page_spec`
  `site.page_spec/2` (tenant nonagentic, domain `conveyor.nonagentic.ai`, channel `website`,
  locale `en-GB`, i18n `en_only`, route `/`, adapter `homepage_manifest_v1`, page_path
  `content/pages/home.md`, 5 blocks, review_status `draft`, sha256 `236cb14d…`).
- `content.page_render` rc 0 → plan document **`b0b8c3f7-72f8-5e77-87f8-a60f6b30f85d`**
  (`content.page_plan/1`), `page_plan_sha`
  `2038429f3497f9391f2dd3bac24fa8ca09599b02b824d9e735d79c0df1570132`, branch
  `content/content-pages-home-md`, files `content/index.json` (250 B, sha256 `9ae983ff…`) and
  `content/pages/home.md` (1948 B, sha256 `4f61d9df…`); repeat call `created: false` (idempotent).
  `page_list` after render: total 1 with `plan_document_id` and `page_plan_sha` populated;
  `page_get` returns `spec_status` (block_count 5, review_status draft) and the `plan` object.
- **7/7 content action probes PASS** (`s32-content-live.json` probes_summary all true):
  P1 `content.page_list` (rc 0); P2 `content.page_get` unknown → 404; P3
  `erp.invoice_from_acceptance` unknown → 404; P4 `media.qa_page` empty/ambiguous input → 422;
  P5 `content.qa_record` missing result or job_id → 422, unknown job → 404; P6
  `content.build_verify` forbidden `command` → 422. Refusals list empty.
- **8 content capability agents active** (created rc 0, readback active; created 8 / reused 0 /
  activated 8 / refused 0), capability `01a1d039-0cfa-7ac7-bba6-2394150b788b`:

| key | live id | status | prompt_ref | allowed_actions count |
|---|---|---|---|---:|
| content_researcher | 01a2b448-8cb1-7211-a9a9-ea479aa3056c | active | content_researcher@1 | 5 |
| grounding_auditor | 01a2b448-9461-7da6-997c-61e9fcb922e4 | active | grounding_auditor@1 | 5 |
| copy_editor | 01a2b448-9bbd-703d-806b-28d0ae1378c8 | active | copy_editor@1 | 4 |
| visual_designer | 01a2b448-a312-7a45-a696-dda8de7aebde | active | visual_designer@1 | 4 |
| benchmark_records | 01a2b448-ab4a-7d27-9c29-4fea8d2ca5df | active | benchmark_records@1 | 4 |
| writer | 01a2b448-b2ab-760d-857a-6c282b5857fe | active | writer@1 | 5 |
| visual_qa | 01a2b448-b9ff-7b74-875b-d266ab4bdcb3 | active | visual_qa@1 | 5 |
| verifier | 01a2b448-c226-7931-b35c-ea416736b57c | active | verifier@1 | 9 |

- Existing agent list check: 149 agents across 2 pages; no existing agent matched the 8 role keys.
- The 8 content prompt recipes (below) were already active from the morning.

## Morning live acts (before the merge; 07:47–08:23Z)

### Architecture capability agents (5)

All five read back `active` v1, capability `01a1d039-0cfb-7325-8a65-4585704a3c82`, `prompt_ref`
`agent@1`, `model_ref` `tier-high`, `max_iterations` 16, `timeout_secs` 300. Readback verification:
params and allowed_actions equal the prepared payload; `role_sha256 == payload_role_sha256`.

| key | live id | status | allowed_actions count |
|---|---|---|---:|
| strategic_architect | 01a2b151-9873-7bef-862a-c1cd8c23940d | active | 66 |
| enterprise_architect | 01a2b151-9fd7-77fe-813f-6fc7a6f1bdc5 | active | 75 |
| programme_architect | 01a2b151-a725-7bd9-8cfd-52454ed106e3 | active | 75 |
| domain_architect | 01a2b151-ae9b-71b8-acd8-1b836900381d | active | 70 |
| system_architect | 01a2b151-b5df-788b-9cf6-7c0a51943fc4 | active | 66 |

### Content prompt recipes (8)

Summary: created 8, reused 0, activated 8, refused 0. Each was created `draft` v1 then activated
`active` v1; readback `active` v1.

| key@version | status |
|---|---|
| content_researcher@1 | active |
| grounding_auditor@1 | active |
| copy_editor@1 | active |
| visual_designer@1 | active |
| benchmark_records@1 | active |
| writer@1 | active |
| visual_qa@1 | active |
| verifier@1 | active |

### Architecture contracts — F-04 and G-05

Both: requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc`; approved by distinct human
`01a1e8a7-8b23-76a9-9114-aafb95f7a545` (`requester_approver_distinct: true`, approve HTTP 200);
readback status `live`, version 2, verified true. Board approval gate `architecture_board`, status
`approved`, `decided_by_kind: ["rule"]`, `approver_id: ["01a1cf1e-09dd-7580-99cc-de395f3e86cc"]`
(the service requester under the delegation; see verification observation), approval row pass true.

| gap | kind | id | phase | version/status | board approval id | delegation_ref | approved_by | approved_at |
|---|---|---|---|---|---|---|---|---|
| ADM-F-GAP-04 | delivery_contract | 01a2b151-c138-75b7-8c96-fa0fee57ac8e | f | v2 live | 01a2b151-ce88-7987-b7f9-120a99927ae0 | 01a2757e-5905-778d-bf46-25155d50a106 | 01a1e8a7-8b23-76a9-9114-aafb95f7a545 | 2026-12-26T07:47:42.396715Z |
| ADM-G-GAP-05 | statement_of_intent | 01a2b151-f44d-7651-89b1-40d4f87680e6 | g | v2 live | 01a2b152-01f1-70e6-8c53-2c4032023e14 | 01a2757e-5905-778d-bf46-25155d50a106 | 01a1e8a7-8b23-76a9-9114-aafb95f7a545 | 2026-12-26T07:47:55.597440Z |

### Procedures PR-ARCH-01..14

All 14 created `draft` v1 (rc 0) then published `published` v1 (rc 0, `lock_version` 2,
`publish_refused: false`). Pre-scan: 4 pages / 636 rows; no PR-ARCH keys existed before.

| key | title | procedure id | version/status |
|---|---|---|---|
| pr-arch-01 | Capability modelling | 01a2b151-980b-7e1f-9d4e-9b7cf1fd5f15 | v1 published |
| pr-arch-02 | Resource-gap analysis | 01a2b151-df79-75d7-a27c-ba4c9749160b | v1 published |
| pr-arch-03 | Current-state architecture | 01a2b151-f476-7824-8ea6-937a8657400e | v1 published |
| pr-arch-04 | Future-state and gap closure | 01a2b152-08be-717c-8c62-44090380b449 | v1 published |
| pr-arch-05 | State per tranche/project | 01a2b152-1cd4-79e9-8a4b-902bfd8923a8 | v1 published |
| pr-arch-06 | Plateau planning | 01a2b152-3169-7b02-87fc-6b398404cce7 | v1 published |
| pr-arch-07 | Service catalogue and service BDD | 01a2b152-4ce7-703a-b7b1-9b07ece523d3 | v1 published |
| pr-arch-08 | Studio publication and verification | 01a2b152-7059-729a-bbe5-ebbb102031d7 | v1 published |
| pr-arch-09 | RCDA decision cycle | 01a2b152-84a1-7759-917e-26ec5586cc5a | v1 published |
| pr-arch-10 | Architecture runway | 01a2b152-9999-719e-8a9a-492a60d45341 | v1 published |
| pr-arch-11 | Compliance review | 01a2b152-adcf-7900-b821-e2dde0eebdb2 | v1 published |
| pr-arch-12 | Waiver and PDCA review calendar | 01a2b152-c2a0-7566-892d-aa4fb630e690 | v1 published |
| pr-arch-13 | Phase advance | 01a2b152-d687-7a9e-b332-edcddda0795c | v1 published |
| pr-arch-14 | Board lifecycle | 01a2b152-eab0-7ba8-843e-ba4e7f17a2ca | v1 published |

### Published documents (31)

Every row: `documents.publish` gate approved by distinct human
`01a1e8a7-8b23-76a9-9114-aafb95f7a545` (target `document/<id>`, 1 approval, 1 approve decision),
document `active` v1, `publishable: true`, `meta.gate == approval_id`, outcome `published`.
Verification at `2026-12-26T08:07:09Z`: `all_ok: true`, `bad: 0`.

Per project: ARCH-PRELIM 20, ARCH-BIZ 5, ARCH-DATA 4, ARCH-PRINCIPLES 2 (total 31 published, 0
already_published, 0 refused). Full payloads and per-row approval readback are in
`s32-documents-publish.json`.

| # | document key | project | document id | gate/approval id | published_at |
|---:|---|---|---|---|---|
| 1 | ADM-A-GAP-06:driver_goal_objective | ARCH-PRELIM | 01a2ab48-e7c1-77de-aba3-3da3721f74e8 | 01a2b15c-96b5-73b9-be6d-143fe3b11a50 | 2026-12-26T07:59:35.330871Z |
| 2 | ADM-A-GAP-06:requirements_catalog | ARCH-PRELIM | 01a2ab49-4ace-74f5-86f7-70d338aa66d2 | 01a2b15d-5bf1-76f5-9477-18273b2bc46d | 2026-12-26T08:00:20.543704Z |
| 3 | ADM-A-GAP-06:solution_concept | ARCH-PRELIM | 01a2ab49-c37d-705f-8781-626dee1146dc | 01a2b15d-8769-70a9-b2b5-a9ce7bac5bce | 2026-12-26T08:00:31.394420Z |
| 4 | ADM-A-GAP-06:stakeholder_map | ARCH-PRELIM | 01a2ab48-5598-7566-ad1a-577c1adc8059 | 01a2b15d-b11c-7bd9-bcdb-b648e4021d98 | 2026-12-26T08:00:41.723617Z |
| 5 | ADM-C-GAP-05:conceptual_data | ARCH-DATA | 01a2ab4a-340c-7783-b2ba-ff4b7314a328 | 01a2b15d-d8f3-72ca-81ce-b64e55528e14 | 2026-12-26T08:00:52.140923Z |
| 6 | ADM-C-GAP-05:data_dissemination | ARCH-DATA | 01a2ab4a-a363-7792-958b-3510d352e47d | 01a2b15e-0274-76d1-8398-d09f9d1b78a1 | 2026-12-26T08:01:03.615812Z |
| 7 | ADM-C-GAP-05:logical_data | ARCH-DATA | 01a2ab4b-0cca-74ec-99d7-da36931c558f | 01a2b15e-30a9-7f0a-9c2a-1777ed1881f7 | 2026-12-26T08:01:15.107878Z |
| 8 | ADM-C-GAP-07:data_entity_catalog | ARCH-DATA | 01a2ab4b-7187-77c2-a444-8e461dcd7461 | 01a2b15e-5ccb-76ab-96ef-7b60f0cf4273 | 2026-12-26T08:01:25.900810Z |
| 9 | ADM-D-GAP-04:technology_standards | ARCH-PRELIM | 01a2ab4c-8bf7-76ea-a875-bf21f99fd563 | 01a2b15e-86bb-70f3-8253-0a352046cc22 | 2026-12-26T08:01:36.626163Z |
| 10 | ADM-E-GAP-09:benefits_diagram | ARCH-PRELIM | 01a2ab4c-d949-7592-aed8-a41ffdd29fbd | 01a2b15e-b1d3-71eb-8887-a9c83eba1655 | 2026-12-26T08:01:47.705460Z |
| 11 | ADM-E-GAP-09:candidate_solutions | ARCH-PRELIM | 01a2ab4d-294d-75fb-a342-6ed4f04960e7 | 01a2b15e-ded6-7998-beb4-85009283b804 | 2026-12-26T08:01:59.755991Z |
| 12 | ADM-E-GAP-09:gap_analysis | ARCH-PRELIM | 01a2ab4d-7ca0-7302-8d13-f365bc3aed2c | 01a2b15f-0a85-79c9-b5ff-52ce574c04c5 | 2026-12-26T08:02:10.587732Z |
| 13 | ADM-E-GAP-09:project_context_diagram | ARCH-PRELIM | 01a2ab4d-c690-7605-a23a-69c4be89dbb5 | 01a2b15f-3521-7b08-8a17-86ea6fdd9bd3 | 2026-12-26T08:02:21.551874Z |
| 14 | ADM-F-GAP-04:implementation_migration_plan | ARCH-BIZ | 01a2ab4e-18eb-76cf-bbf0-e6274cdce779 | 01a2b15f-5f80-790e-b4ff-a103cf8e52b4 | 2026-12-26T08:02:32.177317Z |
| 15 | ADM-G-GAP-06:compliance_review | ARCH-PRELIM | 01a2ab4e-6579-75f7-aafa-95b1e410d821 | 01a2b15f-895b-7b4e-ad00-d21fa1515621 | 2026-12-26T08:02:42.976310Z |
| 16 | ADM-H-GAP-04:architecture_change_request | ARCH-PRELIM | 01a2ab4e-b132-70cc-a16e-b16e8fca1054 | 01a2b15f-b381-7dba-9f7e-1d43d2b73502 | 2026-12-26T08:02:53.268775Z |
| 17 | ADM-H-GAP-04:architecture_requirement | ARCH-PRELIM | 01a2ab4f-0204-7350-9245-1b9f048f2095 | 01a2b15f-db07-7417-be76-b441e23904dc | 2026-12-26T08:03:03.812007Z |
| 18 | ADM-P-GAP-07:principle_derivation | ARCH-PRINCIPLES | 01a2ab50-2a98-7636-a8f9-bd530949c1f2 | 01a2b160-05c8-7eaf-a178-90e50bf338ab | 2026-12-26T08:03:14.874593Z |
| 19 | ADM-P-GAP-07:principle_realization | ARCH-PRINCIPLES | 01a2ab50-7b27-72cc-a981-ebaa054d61b4 | 01a2b160-300b-7125-97c4-37f55ade5f04 | 2026-12-26T08:03:24.847723Z |
| 20 | ADM-D-GAP-04:application_technology_matrix | ARCH-PRELIM | 01a2ab4b-c107-716d-b099-5617aac9d2a6 | 01a2b160-5779-7a82-8965-a54d933a00f2 | 2026-12-26T08:03:35.437549Z |
| 21 | ADM-D-GAP-04:system_technology_matrix | ARCH-PRELIM | 01a2ab4c-022d-75bd-b636-e9d5ca4bfb91 | 01a2b160-8176-7fac-aadf-f83eae507b9a | 2026-12-26T08:03:46.257972Z |
| 22 | ADM-D-GAP-04:technology_portfolio | ARCH-PRELIM | 01a2ab4c-4764-76a4-b72b-6a17a22eacbb | 01a2b160-ab3a-771e-9f98-3b6f45e488c2 | 2026-12-26T08:03:57.198282Z |
| 23 | ADM-P-GAP-04:terminology_register | ARCH-PRELIM | 01a2ab4f-5a65-70ab-83f3-c6f7c8e7b6bc | 01a2b160-d76b-7d8e-ba30-59925b45e4d1 | 2026-12-26T08:04:07.963874Z |
| 24 | ADM-P-GAP-05:project_plan | ARCH-PRELIM | 01a2ab4f-bf2f-7333-8ca3-c01eaedd2438 | 01a2b160-ff16-7c11-8910-81777dac9323 | 2026-12-26T08:04:18.682871Z |
| 25 | ADM-B-GAP-04:business_capability_map | ARCH-BIZ | 01a2ac6a-e5a9-7107-b2e8-b129fd09abca | 01a2b161-2958-7520-8d59-858d4e2741a5 | 2026-12-26T08:04:29.040413Z |
| 26 | ADM-B-GAP-04:business_footprint | ARCH-BIZ | 01a2ac6b-2af1-70cb-9972-53a96005f4f2 | 01a2b161-5143-7710-ac02-485387edb2ab | 2026-12-26T08:04:39.677496Z |
| 27 | ADM-B-GAP-04:functional_decomposition | ARCH-BIZ | 01a2ac6b-70de-7594-b37b-68e91d979be1 | 01a2b161-7b44-723b-a11d-155d95423d4b | 2026-12-26T08:04:50.801646Z |
| 28 | ADM-B-GAP-04:value_stream_stages | ARCH-BIZ | 01a2ac6b-b482-7099-a338-dcd720dbaef7 | 01a2b161-a7a9-76b6-8bf4-c303c5779dd4 | 2026-12-26T08:05:01.965057Z |
| 29 | ADM-D-GAP-04:environments_locations | ARCH-PRELIM | 01a2ac6b-fcd9-743c-8de4-ee325a958c3f | 01a2b161-d34d-75f7-9463-61945445c09e | 2026-12-26T08:05:13.294055Z |
| 30 | ADM-D-GAP-04:platform_decomposition | ARCH-PRELIM | 01a2ac6c-40b7-76cb-8979-198bbd058442 | 01a2b162-0012-7a5d-b61b-8f55bb416e72 | 2026-12-26T08:05:24.522963Z |
| 31 | ADM-D-GAP-04:processing | ARCH-PRELIM | 01a2ac6c-8185-7077-aed3-acac46fc8261 | 01a2b162-7e43-79d5-8cba-cb2dda56a959 | 2026-12-26T08:06:03.802184Z |

### P-series citation refactors

`s32-p-series.json` is the earlier run, which recorded interim status `refused` for all four
projects. `s32-p-series-completion.json` is the final state and the live reads in
`s32-verification.json` match it. No metadata was invented; where no authoritative source existed
the status is `live-pending` (`stopped: required metadata has no authoritative source; nothing
invented`).

#### #3311 SPEC-V2 — completed

- Contract: `01a23f95-1228-777f-a3c7-34a29fe1aae6` superseded → new live successor
  `01a2b156-1ff0-777c-8246-76de6109fe29` v2, approval `01a2b156-27ba-7e15-8bb4-079e01d9f2fb`.
- Artifacts (4 old superseded, 4 new approved; reviewer `01a1e8a7-8b23-76a9-9114-aafb95f7a545`;
  `change_initiative` = "The SPEC V2 operating-model adoption (tranche 0, retrospective rework
  #526)"):

| old artifact (superseded) | new artifact (approved) | old v | new v / artifact_version | entries |
|---|---|---|---|---:|
| 01a227a3-2eda-7ae0-9d24-4a09c829c02a | 01a2b156-57d7-7266-8f53-237a60758422 | v5 | v3 / av5 | 16 (extra check; no entries_count claim in file) |
| 01a227a4-b357-765b-8a74-d47086c3b2e9 | 01a2b156-b6e2-751f-b143-653787829d6c | v4 | v4 / av2 | 7 |
| 01a227a3-0797-7046-a459-73cb7eafd2e8 | 01a2b161-860b-7103-91a4-bcf88a4a1dca | v5 | v3 / av5 | 7 |
| 01a227a2-e275-7b7c-9f93-5fc5f9cd61ea | 01a2b161-db2a-7f5f-9246-0c2c12feb39d | v5 | v3 / av5 | 8 |

- Documents (7, all updated v1→v2, `body_matches_prepared: true`): `01a275b4-3091-7467-b213-ef7c98ee40b2`
  Statement Of Intent; `01a27589-e8fc-705d-aef4-ece9be73f090` User stories;
  `01a27589-e8ed-756c-8cb8-76e6ec724d5b` Acceptance criteria;
  `01a27589-ee40-709e-8c57-9d3461993eed` Definition of ready;
  `01a27594-338f-70ea-a265-a238c7cfa51b` Requirements catalog;
  `01a27594-6735-732f-911d-263304086939` Architecture Requirement Catalogue;
  `01a27594-2cbb-734a-9029-f0266bc0acde` Stakeholder map.

#### #3313 T12 — partial / live-pending

- Reason: "stopped: the draft successor of the requirements catalog requires change_initiative,
  purpose, stakeholders and scope, and none of them has an authoritative source for this artifact.
  Nothing was written."
- Prior-run refusal: `409 architecture_artifact_incomplete: 'the catalog artefact is incomplete:
  missing change_initiative, purpose, stakeholders, scope'`.
- Draft successor `01a2b154-9a5d-7358-8d88-273994db6f64` (draft v2, artifact_version 2) of
  `01a22d27-9005-71f4-9797-9f71d10e4a81` (approved v3, not retired). Missing fields:
  `change_initiative`, `purpose`, `stakeholders`, `scope` (all live values empty/`[]`;
  `metadata_sources_found` all null). No actions executed this run, no document updates. No metadata
  invented.

#### #3315 T19 — partial / live-pending

- Reason: "stopped: every T19 artifact in this plan requires change_initiative and no authoritative
  source exists for that field. Purpose/scope are already present; stakeholders has an authoritative
  committed source in rework-content-T19.json, but change_initiative does not, so nothing was
  written, the second artifact was not started, and the prepared document updates were not run."
- Prior-run refusal: `409 architecture_artifact_incomplete: 'the catalog artefact is incomplete:
  missing change_initiative, stakeholders'`.
- Contract successor `01a2b155-ac91-7fe8-9fa3-d12ce15fa26f` live v2, approval
  `01a2b155-b455-7521-a20d-74c784641072`.
- Draft successor `01a2b155-e591-7739-afc0-5f45dcf01ce0` (draft v2, artifact_version 3) of
  `01a22408-17a2-7a4e-855b-211237d4f836` (approved v4). Missing fields: `change_initiative`,
  `stakeholders`; purpose/scope present on live. Stakeholders source found in
  `docs/evidence/rework/tranche-4/rework-content-T19.json` but not written because
  `change_initiative` is missing. Second artifact (requirements catalog
  `01a22407-a652-72df-b425-6e28be1061d6`) not started. 9 document updates skipped (remain v1). No
  metadata invented.

#### #3312 T0 — partial / live-pending

- Reason: "stopped: every T0 artifact in this plan requires change_initiative and no authoritative
  source exists for that field. Purpose/scope are already present on all three; stakeholders has an
  authoritative committed source in rework-content-T0.json, but change_initiative does not, so
  nothing was written and no skipped artifact was started."
- Prior-run refusal: `409 architecture_artifact_incomplete: 'the catalog artefact is incomplete:
  missing change_initiative, stakeholders'`.
- Contract successor `01a2b156-f3a0-7006-8613-cb590e8b17db` live v2, approval
  `01a2b156-fb34-7a94-a012-1c29b2db2088`.
- Draft successor `01a2b157-2b7f-7a0c-9854-8e48bff3e94d` (draft v2, artifact_version 5) of
  `01a22787-9c5c-7955-81b8-7a4f5f7e3200` (approved v4). Missing fields: `change_initiative`,
  `stakeholders`; purpose/scope present on live. Stakeholders source found in
  `docs/evidence/rework/tranche-0/rework-content-T0.json` but not written because
  `change_initiative` is missing. Skipped artifacts: technology standards
  `01a22788-3693-75f5-b604-cdf61f404af0`, driver/goal/objective
  `01a22787-772b-748f-a3dd-398587c23912`. No document updates. No metadata invented.

#### #3301 S06c and #3308 S16 — live-pending (no live write target)

- **#3301 S06c**: "No live reviewed-record target carries the retired citation: the live S06c
  statement-of-architecture-work contract 01a23cfb-0962-7ba1-8cb1-68d5dc5e236d (live v2), the four
  live S06c SoAW documents (2,278 B each; ids 01a2290c-5557-74b1-8d2f-942b2d4e171d,
  01a2758f-e4bb-7480-8a1d-33f78de0901d, 01a26621-a422-72b6-8a92-a4c4d29efc11,
  01a2658b-1fe3-7287-ab1b-57e0e7841b49), all live S06c architecture_artifact entries and all 72
  live S06c documents contain no retired principle id (P1–P11) and no composed live-record SoAW
  document exists (the 12 composed live-record SoAW documents with meta.natural_key are
  S06/S06b/S06d/S08/S10/S11/S13/S15/S17/S19/T17/T19F; none is S06c). The stale citation in the
  issue's source is in the committed local rework-batch snapshot
  docs/evidence/rework/batch/tranche-7/S06c-bodies/S06c/statement-of-architecture-work.md
  (603,560 B), which embeds the T0 SoAW contract row 01a1ff45-b2ce-7276-8a88-cf3d744e7976
  (superseded; its live successor T0 SoAW 01a23d06-7e49-7ee0-9b10-e2283af0f106 carries the citation
  and is targeted by #3312). No live write target can be named without inventing one."
- **#3308 S16**: "No live reviewed-record target carries the retired citation: the live S16
  statement-of-architecture-work contract 01a23d02-3e5c-7827-9923-3af83d87f2c1 (live v2), the four
  live S16 SoAW documents (2,356 B each; ids 01a22918-7686-71ab-9b64-853dd80a5368,
  01a27590-dd6d-7357-82b3-5e4a23226202, 01a26622-9d2e-70e2-85f0-25440467f6cc,
  01a2658b-d39d-7243-9665-13ec65c7e436), all live S16 architecture_artifact entries and all 72
  live S16 documents contain no retired principle id (P1–P11) and no composed live-record SoAW
  document exists for S16. The stale citation in the issue's source is in the committed local
  rework-batch snapshot
  docs/evidence/rework/batch/tranche-7/S16-bodies/S16/statement-of-architecture-work.md, which
  embeds the T0 SoAW contract row 01a1ff45-b2ce-7276-8a88-cf3d744e7976 (targeted by #3312). No
  live write target can be named without inventing one."
- Both: 0 actions executed; unchanged.

### ADM profile v4 adoption

- Old: `conveyor-software-delivery` id `01a1f2c1-14c1-74c5-a078-eef117c4f82c`, status `adopted` v3
  (unchanged true), `adopted_at` `2026-11-19T07:50:26.220655Z`, board decision
  `01a1f2c8-e26f-79ce-a082-5526648a47c5`.
- New: `conveyor-software-delivery-v4` id `01a2b171-d8af-7965-a4a1-f84aa26de4c2`, status `adopted`
  v3, `adopted_at` `2026-12-26T08:22:46.279822Z`, `board_decision_id`
  `01a2b171-e9cc-7998-b015-c817a29cbc9f`.
- Board decision: body `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e` (conveyor-architecture-board),
  `subject_kind` `adm_profile`, `subject_id` new profile id, decision `approved`, `delegation_ref`
  `01a2757e-5905-778d-bf46-25155d50a106`. Steps: draft HTTP 200, board_decide HTTP 201, adopt HTTP
  200.
- Requirements: 9 phases (`preliminary`, `a`–`h`); per-phase artifact requirements preliminary 3, a
  4, b 1, c 1, d 1, e 4, f 1, g 1, h 2; **total 18**; `contract_kinds`: a
  `statement_of_architecture_work`, f `delivery_contract`, g `statement_of_intent`, h
  `request_for_architecture`; standard rows 64.
- Readback (`architecture.profile_get`): v4 adopted; with no key the newest `adopted_at` wins and
  returns v4; old profile v3 still adopted and unchanged. `approvals.get` is not a registered action
  (404); the approval id is recorded on the profile as `board_decision_id`.

### Independent verification

**Morning verifier** — fresh read-only verifier agent (separation of duties; did not perform
writes), verified `2026-12-26T08:20:59Z`; doctor OK — programme `conveyor buildout` is active.

- Overall **PASS**; discrepancies: **0**.
- Checks: arch_role_agents 5/5; content_prompts 8/8; contracts 2/2; procedures 14/14;
  documents_publish 31/31; p_series_artifacts 17/17; p_series_contracts 6/6; p_series_documents
  7/7; extra_checks_pass true.
- Observation (info) `board_rule_approver_equals_requester`: architecture_board gate approval rows
  from `architecture.board_decide` record `decisions[].decided_by_kind='rule'` with
  `approver_id == requested_by` (`01a1cf1e-09dd-7580-99cc-de395f3e86cc`, the service actor) under
  delegation `01a2757e-5905-778d-bf46-25155d50a106`; applies to both session-32 contract board
  approvals and the three p-series board approvals; matches `crates/actions/src/architecture.rs`
  `delegated_decider_kind()` (service principal => `rule`). Distinctness holds elsewhere: the
  contract's `approved_by` is distinct human `01a1e8a7-8b23-76a9-9114-aafb95f7a545`; all 31
  `documents.publish` approvals have approver `01a1e8a7…` distinct from requester `01a1cf1e…`;
  approved artifacts have `author_id != reviewer_id`.
- Observation (info) `p_series_earlier_status`: `s32-p-series.json` recorded interim `refused` for
  all four projects and a 409 on some artifact approvals; `s32-p-series-completion.json` records the
  final state (SPEC-V2 completed; T0/T19/T12 live-pending); live reads match the completion file.
  T0/T19/T12 draft successors remain draft (`reviewer_id` null) and no approval row references
  them; SPEC-V2's 4 old artifacts are superseded and the 4 new ones approved.
- Observation (info) `skipped_t19_documents`: T19's 9 skipped document ids remain at version 1
  (unchanged).
- Extra checks: SPEC-V2 new artifact entries counts 16, 7, 7, 8 (matches completion claims 7, 7, 8
  where claimed; first had no claim); p-series draft metadata (T0/T19/T12 `change_initiative: ""`,
  `stakeholders: []`; T12 purpose/scope length 0; all reviewer_id null) matches the stated refusal
  reasons.

**Post-deploy final verifier** — fresh read-only final verifier agent (separation of duties; own
reads, no live writes), verified `2026-12-26T21:49:17Z` at `target_sha`
`2cea1ac75e6bca9f9ba63aee55cea3b52e50bddb`; doctor OK.

- Overall **PASS**; discrepancies: **0**; 11 claimed files compared
  (`arch-role-agents.json`, `content-live.json`, `content-prompts.json`, `contracts.json`,
  `deploy-proof.json`, `documents-publish.json`, `model-publish.json`, `p-series-completion.json`,
  `procedures.json`, `profile-v4.json`, `verification.json`).
- Item 1 deployment: pass — pods 4/4, all containers ready, `CONVEYOR_GIT_SHA` all match,
  image digest all match, migrator 326 all pods, init migrate exit 0 all pods, health 200, ready
  200.
- Item 2 CONVEYOR-STRATEGY model: pass — version 2, published_revision_id matches, content_hash
  matches claim, validation status ok, models.get identical to stage-5 claim, board approval
  visible in approvals.list, status approved, matches claim. Brief hash typo recorded: brief quoted
  `…51ed088c5`; live and claim agree on `…51ed058c5`.
- Item 3 content capability: pass — `/api/actions` 200 with six new actions; page_list total 1 and
  item document_id/plan reference populated; page_get spec_status and plan present; page_list and
  page_get match claim; 8 content agents active; 5 architecture agents active; content agents and
  prompt recipes match claim; 8 prompt recipes active.
- Item 4 earlier live acts: pass — F-04/G-05 live v2; 14 procedures published ids match; 31
  documents published match; profile v4 adopted v3 current default and old v3 unchanged; SPEC-V2
  new artifacts approved / old superseded / docs v2 active; T0/T19/T12 drafts unapproved live-pending
  with no approval references; p-series artifacts/contracts/docs match prior live snapshot; T19
  skipped docs remain v1.
- Item 5 architecture strategy use surface: pass — board list readable, models.list ARCH-BIZ
  readable, 20 ARCH-PRELIM approved artifacts readable, documents.get published artefact readable,
  profile v4 adopted.
- Prior verification recheck: live re-read of arch agents, content prompts, contracts, procedures,
  documents publish, p-series — 0 discrepancies, result `consistent`.
- Observations: `model_metadata_stale` (usability-blocker at 21:49Z — title said DRAFT and
  description said Not published; fixed at 21:50:45Z by `models.update` v2→v3, see above);
  `board_decision_rule_kind` (info, same rule-kind note as morning); `t0_t19_t12_live_pending_by_design`
  (info; drafts version 2, reviewer_id null, 0 mentions across 4722 approval rows scanned);
  `content_spec_draft` (info; review_status draft, delivery null, qa_artifacts [], plan populated).

## Live-pending / not executed (exact reasons)

The two items that were pending at the morning checkpoint — CONVEYOR-STRATEGY model publish (waiting
on the 512 KiB cap deployment) and the content workbench/actions/agents (waiting on deploy) — are
**completed post-deploy** under `2cea1ac7` (sections above). The items below remain live-pending:

- **ADM-F-GAP-03 plateau**: live has no artifact_type for a plateau container (the 64 seeded standard
  rows contain no plateau type) and plateau-plan §5.2 questions Q5 (SD ownership; no project reaches
  SD) and Q8 (who authors and approves the 24 typed plateau rows and under which contract) remain
  open. 24 prepared entries (7 programme + 17 tranche) are authored; container fields (project_id,
  artifact_type_id, phase_code, plateau, artifact_kind, title, purpose, scope) unresolved — a new
  type via `architecture.types_create` and a Board Q8/Q5 decision are owner/Board acts.
- **ADM-H-GAP-01 changes.request**: `changes.request` requires `baseline_id` = the project's
  current approved scope baseline (`approved_by IS NOT NULL`); ARCH-PRELIM
  (`01a29281-ea0a-765f-8ef6-2b5f0d015b7e`) has `baselines.list` items `[]`, `pm.get` baselines `[]`
  gates `[]`. `baselines.take` writes `approved_by NULL` (not approved); `projects.baseline`
  requires an approved `charter` gate first. No baseline_id supplied or invented.
- **ADM-H-GAP-02 Design Board**: no `design_board` kind board live (only conveyor-architecture-board
  `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e` and t19f-live-gate-board
  `01a210c8-579b-7808-bc32-aef8899b0b7a`). Owner-supplied fields missing:
  `commissioning_authority` (string), `members` (seat/position records), `decision_limits` beyond
  governance-baseline §2 hand-off (quorum, sitting rules). `architecture.board_decide` refuses a
  stub (`governance_body_stub_fields`: charter, commissioning_authority, members, decision_limits all
  non-empty). Follow-up RfAW `01a2ab51-3d24-73b6-9fc9-53b2367a08f4` (live v2, approved under
  delegation `01a2757e-…`, approval `01a2ab51-54af-74a8-b352-8452e144104f`) awaits the same Design
  Board review/open. No owner value invented.
- **ADM-G-GAP-05 waiver cycle**: owner acts. No live waiver (`architecture.waivers_list` items
  `[]`); at plan read (07:45Z) ARCH-PRELIM had no delivery contract or compliance review, and no
  compliance review exists after the F-04 delivery contract act. A deviation review needs a chosen
  live delivery_contract, distinct reviewer, level/findings judgement and delegation_ref; the waiver
  needs `owner_user_id` (accepting asset owner distinct from reviewer), reason, cost_impact,
  risk_impact, future `reassessment_at`, and for high/unknown risk an approved board decision about
  the review. None of these owner/reviewer/judgement inputs exist in committed sources; none
  invented.
- **phases_advance (all ADM phases, including F and G)**: no ADM phase WBS nodes exist on any ARCH-*
  project (ARCH-PRELIM 8, ARCH-BIZ 9, ARCH-DATA 7, ARCH-MODEL 10, ARCH-PRINCIPLES 5; all kinds
  milestone/work_package; `materialise_adm_phases_tx` only via projects create/update/programme_meta/
  pm.charter/pm.plan). `advance_phase_tx` refuses any requested phase while an earlier phase node is
  unaccepted (`earlier_unaccepted_phase`), needs an approved `architecture.phases_advance` approval
  gate for (project, phase) (none exists; ARCH-PRELIM approvals list `[]`), and needs each phase's
  mandatory approved artefacts on the same project plus its contract kind: preliminary
  `principles_catalog` is not approved on any project; f `implementation_migration_plan` is on
  ARCH-BIZ (delivery_contract now on ARCH-PRELIM); g needs a live delivery_contract + compliance
  review + statement_of_intent on the same project (no compliance review exists; the new F-04
  contract is on ARCH-PRELIM and the G-05 statement_of_intent is also on ARCH-PRELIM, but no
  compliance review exists). No mandatory artefact chain is consolidated on one project.
- **ADM-G-GAP-06 / G-07 compliance coverage (templates only)**: each review needs a chosen
  level/findings/evidence for a specific contract by an actor other than the requester; a waiver
  additionally needs accepting owner, reason, cost/risk impact and future reassessment date; no
  waiver exists live. Live measurement at plan read (2026-12-26, before the session-32 contract
  acts): 325 contracts, 155 live, 53 live reviewed by 175 reviews, 102 live without a compliance
  review (54 SoAW, 41 statement_of_intent, 6 request_for_architecture, 1 delivery_contract); the two
  new ARCH-PRELIM contracts are among the uncovered. The `compliance_review` catalogue artefact is
  approved live on ARCH-PRELIM (`01a2ab4e-773b-7c68-970f-885fc0b80070`).
- **ADM-B-GAP-02 notation**: optional notation. The live standard carries `business_use_case`
  `01a22e43-1d9c-7050-a941-97ab76e82aca` and `process_flow`
  `01a22e43-1d9d-7108-97bc-0812b5c59ced` (both non-mandatory b/hld diagram). No content for either
  key is authored in committed sources; the choice is an owner decision. No live architecture_artifact
  of either type exists; prepared Board payload carries only decision evidence, no invented content.
- **#3186 benefit baseline (B10 / BL-04)**: profile `01a27f47-4899-7328-aeee-80f416ff1699` is draft
  v5 with placeholder baseline 0.0 (unit: metered production runs (M1 BL-04), measured 2026-12-16;
  "no production run is metered yet"). Session-30 evidence records `benefits.baseline` refused 409
  `benefit_change_required`: approved `benefit_profile` gate plus placeholder baseline 0.0;
  `benefits.baseline` has no change_id input; a change request is required (repo evidence, not
  re-executed). Two baseline measurement rows exist (`01a29799-d353-7d2c-96d8-914977a11519`,
  `01a27f96-e359-7e51-98be-0c698af557b1`). No value/target/profile/approval invented.
- **design-pack-publish red at `2cea1ac7`**: run 52007246998 failed 3 real data/content checks (T10
  stale acceptance receipt in verify-claims, `choice_analysis` (12, 15), `studio_roadmap` REM.2);
  `design-pack-live` remains `c84e2d7b` and study freshness is DRIFT. Follow-ups listed above.

## Evidence files (in this directory)

| File | Purpose |
|---|---|
| `s32-pre-deploy-baseline.json` | Read-only live baseline collected 2026-12-26T07:24:27Z: deployed `9226a38fe9`, 284 migrations, action counts, missing surfaces, prepared-live-act inputs |
| `s32-arch-role-agents.json` | Morning: 5 architecture capability agents create/activate/readback |
| `s32-content-prompts.json` | Morning: 8 content prompt recipes create/activate/readback |
| `s32-contracts.json` | Morning: F-04 delivery_contract and G-05 statement_of_intent request, board decide, approve, readback |
| `s32-procedures.json` | Morning: PR-ARCH-01..14 create/publish/readback |
| `s32-documents-publish.json` | Morning: 31 architecture documents publish payloads, gates/approvals, readback |
| `s32-p-series.json` | Morning P-series earlier run (interim `refused` statuses, superseded by completion) |
| `s32-p-series-completion.json` | Morning P-series final state: SPEC-V2 completed; T12/T19/T0 live-pending; S06c/S16 live-pending |
| `s32-profile-v4.json` | Morning: ADM profile v4 draft, board decide, adopt, readback |
| `s32-verification.json` | Morning independent verifier PASS at 08:20:59Z, 0 discrepancies |
| `s32-deploy-proof.json` | Post-deploy identity: pods 4/4, image digest, `CONVEYOR_GIT_SHA`, migrator 326, health/ready, `/api/actions` 1536, `/content` 200 |
| `s32-release.json` | Release-manager result for `2cea1ac7`: merge identity, deployed identity, probes, evidence-ratchet, rollback, honesty caveats |
| `s32-deploy-publish.json` | Post-merge design-pack-publish failure classification, refs, live/staging/served bundles, study freshness |
| `s32-model-publish.json` | Post-deploy CONVEYOR-STRATEGY `models.publish` + `architecture.board_decide` + readback |
| `s32-model-metadata.json` | Post-deploy `models.update` v2→v3 removing DRAFT/Not published wording; published revision/hash unchanged |
| `s32-content-live.json` | Post-deploy content page compose + render plan, 7/7 probes, 8 content capability agents, action describes, deploy version/build_time |
| `s32-final-verification.json` | Post-deploy final independent verifier PASS at 21:49:17Z at `2cea1ac7`, 0 discrepancies, prior-verification recheck |

Reference (not copied here, already filed): `docs/evidence/RELEASE-2cea1ac75e6bca9f9ba63aee55cea3b52e50bddb.md`
and `docs/evidence/v4-release-receipt-2cea1ac7.json`.

## Data notes and gaps

- `s32-verification.json` (verified_at 08:20:59Z) does not cover the ADM profile v4 adoption
  (08:22:46Z), which is recorded only in `s32-profile-v4.json` (self-readback; `approvals.get` is
  not a registered action, 404). The post-deploy final verifier covers profile v4 and all earlier
  acts.
- `s32-final-verification.json` (21:49:17Z) predates the `models.update` metadata refresh
  (21:50:45Z); `s32-model-metadata.json` is the agent's own readback (`models.get` + `models.list`
  before/after). Its 14/14 checks passed.
- `s32-release.json` records an earlier validator exit 1 REFUSED on probe `evidence-ratchet` FAIL;
  the filed `docs/evidence/v4-release-receipt-2cea1ac7.json` carries the evidence-ratchet probe
  PASS and re-running the validator gives OK 8/8 (exit 0). The design-pack-publish failure is
  recorded separately in the receipt markdown and in `s32-deploy-publish.json`.
- `models.get` readback shows `published_revision_id: 01a2b446-d9ff-7bfc-9eeb-dd134c967eab` while
  the `published_revision` field is `null`; the final verifier matched the `published_revision_id`
  claim (`published_revision_id_matches: true`) and the validation content hash matches the
  published content hash.
- Action counts differ by measurement point: baseline (07:18Z) 1,412; morning plan reads 1,387
  live / 1,413 origin_main / 1,419 repo lane; post-deploy served role-filtered 1,536 and registry
  1,537 (PR #3780 absorbed earlier batches). The six content actions are absent live at baseline
  and present post-deploy.
- `s32-p-series.json` interim `refused` statuses are superseded by `s32-p-series-completion.json`;
  the independent verifier confirmed the completion state against live reads.
- The batch merge/deployment after the morning acts is recorded in `s32-release.json`,
  `s32-deploy-proof.json`, `s32-deploy-publish.json` and the filed release receipt (PR #3780 merged
  2026-12-26T20:54:12Z as `2cea1ac7`; deployed image `sha256:6ebd4612…`; 326 migrations). At the
  morning baseline (07:24Z) live was `9226a38fe9` with PR #3758 CLOSED unmerged.
