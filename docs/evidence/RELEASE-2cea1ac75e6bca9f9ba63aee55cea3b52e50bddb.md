# Release receipt — merge `2cea1ac75e6b` (PR #3780)

<!-- receipt-revision: 2cea1ac75e6bca9f9ba63aee55cea3b52e50bddb -->
<!-- receipt-image: sha256:6ebd461200ff4b3f5323f37bc59d98674304125066b1d8147f449f0f37bc5c34 -->

Measured 2026-12-26T21:43Z after merge 2026-12-26T20:54:12Z. Machine receipt:
`docs/evidence/v4-release-receipt-2cea1ac7.json` (`python3 scripts/release-receipt.py check --receipt docs/evidence/v4-release-receipt-2cea1ac7.json --deployed 2cea1ac75e6bca9f9ba63aee55cea3b52e50bddb`).

## Deployed identity at measurement

| Field | Value |
|---|---|
| Merge commit | `2cea1ac75e6bca9f9ba63aee55cea3b52e50bddb` — PR #3780 (`issue/3330-rework-pin-refresh`) MERGED 2026-12-26T20:54:12Z; head `bfbe2c5bc86a` tree `7c65491fa5cd` = merge tree |
| Image | `ghcr.io/nonagenticai/conveyor@sha256:6ebd461200ff4b3f5323f37bc59d98674304125066b1d8147f449f0f37bc5c34` |
| Build time | `2026-12-26T21:00:01Z` (`content-live.json` deploy.version.build_time; deploy-proof.json carries no build_time field) |
| Deployed revision | `CONVEYOR_GIT_SHA=2cea1ac75e6bca9f9ba63aee55cea3b52e50bddb` in all four workloads |
| Migrations | 326 applied (`kubectl logs ... -c migrate`: "migrations applied and runtime grants re-applied", migrations: 326; highest `migrations/0331_tranche_reopen.sql`; init migrate exit 0) |
| Pods | conveyor 2/2 (`conveyor-696b74b8f8-bxk6d` on <node>, `conveyor-696b74b8f8-t8f5s` on <node>), conveyor-worker 1/1 (`conveyor-worker-848ff8c68-stldf`), conveyor-record-worker 1/1 (`conveyor-record-worker-bfdcc755d-jr4wj`), all ready, restartCount 0, on the digest above |

## Probes (8/8 PASS)

| Probe | Status | Observed |
|---|---|---|
| api-health | PASS | `/health` 200 `{"status":"ok"}` |
| ready | PASS | `/health/ready` 200 database/action_registry/worker ok |
| actions-list | PASS | `/api/actions` 200 with the designated approver bearer; 1,536 role-filtered actions; all six new actions present (content.build_verify, content.page_get, content.page_list, content.qa_record, erp.invoice_from_acceptance, media.qa_page) |
| web-root | PASS | `/` 200; `/content` 200 text/html |
| worker | PASS | conveyor 2/2, worker 1/1, record-worker 1/1 ready on sha256:6ebd4612...; `CONVEYOR_GIT_SHA` 2cea1ac in all four workloads |
| auth-realm | PASS | `auth.nonagentic.ai/realms/portal` 200 |
| registry-count | PASS | 1,536 served role-filtered actions; registry at 2cea1ac: 1,537 actions consistent across EXPECTED, the api count, the parity samples and the actions dump (`check-registry-invariants.py --rev 2cea1ac` exit 0) |
| evidence-ratchet | PASS | PR #3780 ci run 51993035942 policy job + "evidence-ratchet: the required-evidence ratchet" step success at head bfbe2c5b (tree of merge 2cea1ac); main push ci run 52007247022 success (image, checks; policy skipped on push main). The separate design-pack-publish run 52007246998 failed on data checks (below), not the evidence-ratchet step |

## Live acts recorded for the batch (tenant nonagentic)

- CONVEYOR-STRATEGY model `01a2ab48-538a-7352-9853-81191838d917` published 2026-12-26T21:34Z: revision `01a2b446-d9ff-7bfc-9eeb-dd134c967eab`, seq 1, content_hash `02c3ccabcc85cae6a8f2c5cf7aac658947522855376ff1f26f5ceed51ed058c5` matching validation run `01a2ab5a-a586-74c5-a5ed-955f2616061e` (status ok); board approval `01a2b447-0191-79e9-a20d-cc15197420d1` approved (delegation_ref `01a2757e-5905-778d-bf46-25155d50a106`); readback version 2, head_revision 1.
- Content page `01a2b447-36b6-719d-80e8-f4c188460474` ("Conveyor — one Rust application") composed 21:34Z; `content.page_render` produced document `b0b8c3f7-72f8-5e77-87f8-a60f6b30f85d` on branch `content/content-pages-home-md` (`content/index.json`, `content/pages/home.md`; page_plan_sha `2038429f...`), idempotent on repeat.
- 8 content capability agents created and activated (`01a2b448-...`: content_researcher, grounding_auditor, copy_editor, visual_designer, benchmark_records, writer, visual_qa, verifier); created 8, reused 0, activated 8, refused 0.
- 5 architecture role agents created/active (`01a2b151-...`): strategic_architect (66 allowed actions), enterprise_architect (75), programme_architect (75), domain_architect (70), system_architect (66).
- Contracts (2/2 verified, live v2): delivery_contract `01a2b151-c138-75b7-8c96-fa0fee57ac8e` (Phase F), statement_of_intent `01a2b151-f44d-7651-89b1-40d4f87680e6` (Phase G).
- Procedures: 14 `pr-arch-01..14` created (14/14 verified).
- Documents: 31/31 published (ARCH-PRELIM 20, ARCH-DATA 4, ARCH-BIZ 5, ARCH-PRINCIPLES 2), verification all_ok.
- Profile: `conveyor-software-delivery-v4` adopted (`01a2b171-d8af-7965-a4a1-f84aa26de4c2`, version 3, board decision `01a2b171-e9cc-7998-b015-c817a29cbc9f`), 9 phases, 18 artifact requirements, 64 standard rows; prior `conveyor-software-delivery` unchanged.
- P-series: SPEC-V2 completed; T12, T0, T19 live-pending (no authoritative change_initiative source; nothing written); S06c, S16 live-pending (no live reviewed-record target).
- content-live probes 7/7 true; refusals 0. Independent verification: overall PASS, 0 discrepancies (5/5 arch agents, 8/8 content prompts, 2/2 contracts, 14/14 procedures, 31/31 documents, 17/17 p-series artifacts, 6/6 p-series contracts, 7/7 p-series documents).
- Timestamps: contracts/procedures/arch role agents/content prompts/documents/profile/p-series/verification were executed 07:47–08:23Z (before the 20:54Z merge); model publish, content page, content capability agents and content-live probes ran 21:34–21:37Z after the 2cea1ac rollout (21:29–21:33Z).

## Post-merge defect found — design-pack-publish failure at 2cea1ac

Push run 52007246998 (`design-pack-publish`, main, head `2cea1ac75e6b`, created 2026-12-26T20:54:14Z, completed 20:58:54Z) concluded **failure** at step "one atomic ref update, never a pull request" (20:54:50Z → 20:58:52Z). `design-pack.sh --data` ran 166 checks; 163 passed, 3 failed:

- `python3 -I scripts/verify-claims.py --check` → `claims: FAIL project:T10: PROVEN project receipt is not proof: the acceptance receipt is stale: it names snapshot 3d38a377cf71c0afb8c06846e83e67f083e7143f, the installed snapshot is 9657884d89bd6a1acd5ec9a572afd4d056f942e8; a receipt proves only at the snapshot git_sha`
- `bash scripts/ci/tests/choice_analysis.sh` → `AssertionError: (12, 15)`
- `bash scripts/ci/tests/studio_roadmap.sh REM.2` → `7 passed, 1 failed` (`FAIL: REM.2 — the claim ledger passes verify-claims --check`)

Classification in `deploy-publish.json`: `real_content_check_data_failure` (real content checks, not infra/transient). No publish occurred:

- `design-pack-live` = `71a6b6299d0ac8ea48bdb2c7f5a57d0f7040b24b` ("design-pack-live: from c84e2d7b4edbf5a24890da7dba40a37901246a61", committed 2026-12-26T16:07:56Z; prior run 51971532224 succeeded at `c84e2d7b`); `design-pack-data` = `063767246987903d73630c34479132585f5d4c1e` ("design-pack-data: snapshot bundle 20261226T155600Z"); no `design-pack-data-at/2cea1ac` tag.
- Live bundle (design-pack-live): snapshot generated_at 2026-12-25T18:25:06Z, git_sha `3d38a377...`, 317 governed assets / 122 ADR rows (109 approved, 5 draft, 7 archived, 1 superseded; adr-0042 present), 2227 documents, 83 projects, 321 contracts; expected 315 governed assets / 121 ADR rows — `matches_expected_counts: false`.
- Staging bundle (design-pack-data): generated_at 2026-12-26T08:06:21Z, git_sha `9657884d...`, 317 governed assets / 122 ADR rows, 2258 documents, 84 projects, 326 contracts.
- Served `https://conveyor.nonagentic.ai/design/data/snapshot.js` (sha256 `bd838b50...`): git_sha `2cea1ac75e6bca9f9ba63aee55cea3b52e50bddb`, 317 governed assets / 122 ADR rows, 2258 documents, 84 projects, 326 contracts; pod `/pack/current/docs/design/data/snapshot.js` (sha256 `7184511f...`) matches origin/design-pack-live (`71a6b629`, from c84e2d7b).
- Study freshness (`check-study-freshness.py --live`): exit 1 **DRIFT** — 20 figures vs `docs/evidence/study-snapshot-2026-12-24` (worktree HEAD e0e8c653); origin/main's `study-snapshot-2026-12-26` still DRIFT (16 figures): live 2258 documents / 317 governed assets / 326 contracts / 84 projects vs evidence 2227 / 315 / 321 / 83.

## Rollback

Measured 165 s (2 m 45 s) from image-automation suspend to restored-and-ready in the 2026-11-27 live drill (`docs/evidence/S14-rollback-2026-11-27.md`), inside the 15-minute ceiling; not re-exercised in this session.

## Verdict

**Shipped** for merge `2cea1ac75e6bca9f9ba63aee55cea3b52e50bddb`: deployed identity matched (all four workloads on `CONVEYOR_GIT_SHA=2cea1ac` and image `sha256:6ebd...`), 326 migrations applied, probes 8/8 PASS (1,536 actions with all six new actions, `/content` 200). Design-pack live publication remains on the prior live ref pending the post-merge data-check fix: design-pack-publish run 52007246998 failed real data checks at the deployed revision (T10 stale acceptance receipt in verify-claims, choice_analysis, studio_roadmap REM.2), so `design-pack-live` remains at `c84e2d7b` (317 assets / 122 ADRs vs expected 315 / 121) and study freshness is DRIFT. Known follow-ups: refresh the T10 acceptance receipt to the installed snapshot `9657884d...`, fix `choice_analysis` (12, 15), re-run design-pack-publish, and refresh the study snapshot evidence.
