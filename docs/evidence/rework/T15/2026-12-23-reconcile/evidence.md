# T15 acceptance reconciliation — 2026-12-23 (issue #3479)

Reconciliation of the published T15 closure review output
`01a27599-5d15-761d-bb82-c6b3c3a43e26` (title "Closure Review — T15 Tool authoring and BYO
(retrospective, 2026-11-28)"; gate `01a27599-7aa5-7f69-8676-73957462851a`, body sha256
`78bbc51de1b6c0045942f5caf47927492a992880314d00a405e56b035382275f`) against the merged evidence
at main@2389a9f0e0.

## Measured state

- **Superseded output.** `origin/design-pack-data:docs/design/docs/outputs.js` (generated
  2026-12-21T20:41:58Z; 2,209 outputs) carries T15 as 36 outputs; all 36 carry
  `provenance.commit` `9f38514dae2516c9ba2775143f66f22aeb95dd2f`, a recorded gate and owner
  `georgiedekker`. 11 titles still carry "retrospective" as historical metadata. The superseded
  closure output is row `01a27599-5d15-761d-bb82-c6b3c3a43e26`, published 2026-12-14T17:43:42Z.
- **Live project row.** `01a1d039-0d37-7f20-9959-979c31daeb5e` (key `T15`) reads `status: active`,
  version 18, `meta.reopen_decision_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b`
  (`docs/evidence/rework/T15/2026-12-16-projects-get.json`); it was reopened 2026-12-16 for the
  output commit-provenance gap and retrospective bulk authoring pending the shared mechanism
  #2918. The 2026-12-21 snapshot now records commit provenance on all 36 outputs.
- **Acceptance receipt.** `docs/evidence/rework/T15.json` is `verdict: green` (17 checks, 0
  failures; refreshed at the integrated head 2026-12-24: snapshot git sha
  `2389a9f0e0f096227887f3befdd169557f41d6c6`, generated 2026-12-24T06:30:47Z); `crates/actions/tests/openapi31.rs::an_openapi31_typed_ref_is_refused`
  and `crates/actions/tests/tool_promotion.rs::a_promotion_stamps_the_platform_version` are in
  the tree at HEAD (see item 2 and item 4 below).
- **Issues.** Issue #3139 is `CLOSED` (snapshot issue registry, updated
  2026-12-21T06:09:24Z), delivered in merge `6b56c67aa7` (PR #3266). Issue #86 was closed by
  PR #666, merge `a2ef9194eb2c`.
- **Tranche 12.** In `docs/evidence/t20/tranche-review/live/tranches-list.json` tranche 12 id
  `01a1e9e1-3c15-7bd6-9249-1327c195635d` reads `state: closed` (v4),
  `authorisation_review_id` `01a22c66-d056-70af-80e9-68a039fa983b`, `authorised_at`
  `2026-11-30T12:21:03.752Z`; issue #1044 (`tranche-11 review — close tranche 11 and authorise
  tranche 12`) and #961 (tranche-12 pack) read `CLOSED` in the snapshot issue registry.
  `docs/evidence/rework/tranche-12/tranche-exit.json` records `ready: true`, T15 green (16
  checks) at `7f0fed9447c2cdfd42604378c132ebd698ab3bbd`.

## Open-item verdicts

| # | Item / sub-item (as recorded in the superseded review) | Verdict | Evidence (file + id) |
|---|---|---|---|
| 1 | The V1 `/tools` surface is the legacy surface and is not evidence for T15 | DISCHARGED (scope statement) | No T15 gate or test uses `/tools`; `acceptance/programme/T15.toml` and `scripts/check-t15-tool-gate.py` bind only the v2 authoring/import/BYO actions (`toolkits.import_openapi`, `toolkits.import_mcp`, `tools.publish`, `tools.call`, `tool_bindings.*`, `tool_authoring.*`) |
| 2 | A promotion returns `requested` and does not stamp a platform version, which is a design refusal | DISCHARGED (design refusal superseded) | `crates/actions/src/tool_authoring.rs` `PromoteOut.platform_version: i64` (line 1220; comment at 1216-1219 "never `requested` alone"); handler sets `let platform_version = toolkit.toolkit_version` (line 2584), passes it to `open_promotion_tx` (2585-2595) and returns it (2601); `crates/store/src/tool_authoring.rs::open_promotion_tx` (lines 865-913) writes `meta.platform_version` on the promotion row; `crates/actions/tests/tool_promotion.rs::a_promotion_stamps_the_platform_version` (line 13, `@verify=TOOL.9`) asserts the output schema declares integer `platform_version`, wired `crates/actions/tests/all.rs:903-904`, shard `scripts/ci/shard_packages.py:559`. Caveat: the test's doc comment names `crates/api/tests/tool_promotion.rs` as the row-readback proof, which is not in the HEAD tree (it existed on the unmerged #2168 branch `e9e8d22874`); the proof at HEAD is the action-surface schema test plus the implementation. `crates/actions/tests/tool_authoring.rs::promotion_is_not_an_admin_toggle` (line 1631) still asserts `status: "requested"` and the review approval id |
| 3 | Caller-supplied URLs are refused and an archived-kag binding is not claimed | DISCHARGED (design refusal/scope) | `crates/actions/tests/byo_tools.rs::a_call_time_url_is_refused_and_a_byo_toolkit_is_tenant_scoped` (line 526) asserts a call-time `url` is refused 422 on field `url` with zero destination calls and an empty ledger, and the BYO toolkit is tenant-scoped; `::only_the_bound_subset_is_callable_and_each_call_is_audited` (line 436); no archived-kag binding in `seed/toolkits/*.json` and the design excludes it (`docs/plans/inception/T15/02-architecture-design.md`) |
| 4 | The design's dedicated 3.1 fixture (`crates/actions/tests/openapi31.rs`) was not created: parse half exercised by 3.1 samples in `tool_authoring.rs`, typed-refusal half unproven, risk T15-R1 open | DISCHARGED | `crates/actions/tests/openapi31.rs` exists at HEAD; `an_openapi31_typed_ref_is_refused` (line 52, `@verify=TOOL.10`) invokes `toolkits.import_openapi` with a 3.1.0 document whose request schema is `{"$ref": "#/components/schemas/Echo", "type": "object"}` and asserts HTTP 422 with `openapi_typed_ref` (typed refusal, not parse failure); wired `crates/actions/tests/all.rs:557-558`, shard `scripts/ci/shard_packages.py:397`; added in `2214ac3d40` (2026-12-12). Parse half: `crates/actions/tests/tool_authoring.rs` 3.1 samples (`"openapi": "3.1.0"` at lines 417, 566, 1500). The risk row `T15-R1` id `01a22c6f-61a1-7535-ad4a-193aa70ce875` still reads `status: open`, `review_at: 2027-01-15` in the last recorded live snapshot (`docs/evidence/t10/live/msp.json`, updated 2026-12-04) and in `docs/evidence/rework/tranche-12/rework-content-T15.json`; closing the register row is a live record act, not a proof gap |
| 5 | Tranche 12's authorisation is not claimed here; it is the #1044 programme chain's act, and the P0 package remains until that decision is recorded | DISCHARGED | Tranche 12 `01a1e9e1-3c15-7bd6-9249-1327c195635d` state `closed` v4, `authorisation_review_id` `01a22c66-d056-70af-80e9-68a039fa983b`, `authorised_at` `2026-11-30T12:21:03.752Z` (`docs/evidence/t20/tranche-review/live/tranches-list.json`); issues #1044 and #961 `CLOSED` in the snapshot issue registry; `docs/evidence/rework/tranche-12/tranche-exit.json` `ready: true`, T15 green 16 checks at `7f0fed9447c2cdfd42604378c132ebd698ab3bbd` |

## Later media follow-ups (measured at main@2389a9f0e0)

- #3286 merge `a92ae2d037` — `media_production` published and served: live call
  `docs/evidence/t14/live/2026-12-21/14-call-media_production.json`; tests
  `crates/actions/tests/media_production_toolkit.rs::published_media_production_toolkit_serves_the_tools_call_route`
  and `::committed_serve_route_receipt_is_accepted_for_the_published_toolkit`.
- #3436 / #3438 / #3444 merge `5c9fc1d2ae` — `docs/evidence/t14/live/2026-12-23/00-publish.json`
  (`media_production` v3 published, `ops` v2), `01-probe-media_production.json` (probe `live`,
  HTTP 200), `02-bindings-media_producer.json` (enabled `spend` binding
  `01a2a181-de75-74be-ae79-8824c969ae86`), `docs/evidence/demo-film/2026-12-23/live-proof.json`;
  test `crates/actions/tests/media_production_toolkit.rs::production_publication_evidence_records_published_probe_and_binding`.
- #3431 merge `c70dee31ff` — BYO probe resolves the tenant's registered endpoint and has no
  environment fallback: `crates/actions/tests/jeveration_text_to_image.rs::tools_probe_reads_the_tenant_jeveration_endpoint`
  (line 519, `@verify=BYOPROBE.1`) and `::tools_probe_does_not_fall_back_to_env_for_byo`
  (line 561, `@verify=BYOPROBE.2`).
- #3439 (jeveration promotion) and #3443 (jeveration price/PROVEN) are not merged at
  main@2389a9f0e0: their branches are `origin/issue/3439-jeveration-promotion` at `758c973f21`
  (claim commit only) and `origin/issue/3443-jeveration-price` at `acd5e53ac4`; `migrations/0269_jeveration_price.sql`
  is absent and `seed/toolkits/jeveration.json` remains `draft`. No evidence from either is
  relied on here.

## Decision

All items carried by the superseded closure review are discharged on merged evidence at
main@2389a9f0e0. The reconciled closure review is `closure-review.md` beside this file.
