# Re-author governance outputs — the governed batch

Every write this run made through `scripts/programme-record.py` (the deployed engine's operator path: ssh + `conveyor admin action invoke`, as the tenant's service actor) and the row each write read back.

```
== write: documents.compose ==
{
  "body": "---\ndocument: T19F/closure-review\nversion: 3\nstatus: published\nproject: T19F\ncategory: closure-review\nowner: programme-manager\nreviewer: Architecture Board\nreview_date: 2026-12-01\nartifact_kind: closure-review\nphase: G\nplateau: capability\n---\n\n# T19F \u2014 Forum bindings: closure review\n\nWhether the project delivered its acceptance, on its evidence, and the decision that follows.\n\n## Outcome vs acceptance\n\n| Acceptance criterion | Evidence | Result |\n|---|---|---|\n| Every P-scenario in `docs/plans/T19F-meeting-bindings.md` \u00a7P1\u2013P5 passes | the construction table in `docs/plans/T19F/evidence.md`; tests at `eb0deb61` | pass |\n| The repo gate is green at the exact head | PR #700's `preflight` and the merge-group `ci`; merge commit `eb0deb61` | pass |\n| Migration 0073 is in the ledger and live | live `_sqlx_migrations` max 73, 72 rows (`docs/evidence/t19f/seed-readback.txt`) | pass |\n| The registry, parity and OpenAPI lock agree | 587 actions; `registry`, `parity_http_mcp`, `--check-lock` at `eb0deb61` | pass |\n| The design pack agrees | `check-data`, `check-coverage`, `check-docs`, `check-v2`, `check-console`, `build-docs --check` | pass |\n| T19F is a live programme row with its board and B7 link | seed created 1 project + 1 board; `programmes.refresh` skipped 52; project `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` | pass |\n| **The live gate**: the v1 pin, the board sitting decided `via='meeting'`, and the cadence materialised once | `scripts/t19f-live-gate-check.py --check` \u2014 13/13 assertions PASS (`docs/evidence/t19f/live-gate-check.txt`) | pass |\n| **The policy v2 publish** through the reviewed authoring route | human gate `01a211d8-001f-7296-bbc1-ccb13835a3ef` decided by FR Test (`decided_by_kind='human'`, `via.channel='web'`); `authoring.review` + `authoring.publish` wrote v2 `01a211da-c391-7867-86dd-d22f9cfed5d5`; the v1 meeting still resolves v1 (`gate/05b-human-decision.md`, `gate/07-authoring-publish.md`) | pass |\n| T19F's seven mandatory TOGAF artefacts are approved rows | `scripts/governance-chain.py --project T19F --check` \u2014 7/7 approved, 24/24 checks pass | pass |\n| T19F has live architecture contracts, requester \u2260 approver | SoAW `01a210bd-ba25-78c1-a363-3eea5aa71335`, delivery contract `01a210bd-f408-778a-b67e-9b6cf36ca62a`, both board-decided | pass |\n| Each live contract has a Phase-G compliance review | two `architecture.reviews_record` rows, level `conformant`, read back from the published `architecture.json` | pass |\n| B7 has a measurement baseline and an owner, and this unit does not overwrite it | baseline read back unchanged (`gov/benefit-b7-baseline.md`) | pass |\n| The TOGAF `architecture-artifact` standard is evidenced, not partial | published output `01a210be-6a72-77d4-ae4f-9ab9fa3c7f2a` with Metadata / Entries / Links / Document | pass |\n| The strict conformance publish | red on pre-existing programme-wide debt (T5/T6/T8/T15/T17 P0s; S18/S21/SPEC-V2 ledger rows) and on T19F's declared active-in-planned-tranche P1; the first publish was report-only with the exact findings (`docs/evidence/t19f/publish-final.log`). The strict remediation and the strict publish are the follow-on conformance unit; this review does not claim them | **open (disclosed)** |\n| One PR `Closes #684` merged | PR #711, merge commit `9ace4e81`; the human-review completion and the record refresh land on the close-out PR (#722) | pass |\n\n## Evidence\n\n- The live gate: `scripts/t19f-live-gate-check.py --check` \u2014 13 PASS, 0 FAIL. The human gate\n  `01a211d8-001f-7296-bbc1-ccb13835a3ef` was decided by FR Test (`decided_by_kind='human'`,\n  `via.channel='web'`); `authoring.publish` wrote meeting_type v2\n  `01a211da-c391-7867-86dd-d22f9cfed5d5`; the v1-pinned meeting still resolves v1\n  (`docs/evidence/t19f/gate/05b-human-decision.md`, `07-authoring-publish.md`,\n  `live-gate-check.txt`).\n- The governance chain: `scripts/governance-chain.py --project T19F --check` \u2014 24/24 (seven\n  approved artefacts, two live contracts with a requester distinct from the approver, B7 read back\n  and not overwritten, one Phase-G compliance review per contract, the published\n  `architecture-artifact` document).\n- The construction record: merges `bf0d9590` (PR #686), `eb0deb61` (PR #700), `9ace4e81` (PR\n  #711), `ac115c81` (PR #715); `docs/plans/T19F/evidence.md` and `docs/evidence/t19f/`.\n- The programme record: the live row (project `01a210ba-b6cb-76cc-82a3-a2b45cfb498f`, its board,\n  B7) and the published pack.\n\n## Open items\n\nNone. The strict conformance publish disclosed as open in the acceptance table is delivered: #726 ran the strict publish and the strict audit is OK at 2026-11-25T09:52Z, merged in PR #731 `cf82a8fe` (Record, 2026-12-14, #2592), so the follow-on conformance unit no longer carries an open item for T19F. The deferred project closure is also recorded live: project `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` reads `status: closed`, B7 was re-measured from baseline 0.0 to 1.0 (`01a2426b-4fcb-7bfc-ac2c-7378bf1e14c2`, 2026-12-04), and the tranche 2\u21924 authorisation chain is recorded (Record, 2026-12-15, #2237). No open item remains.\n\n## Decision\n\nAcceptance is met on every row except the strict conformance publish, which is disclosed above and belongs to the follow-on conformance unit (the product's own strict gate is red on programme-wide debt that predates T19F, not on T19F's evidence). The human review was the product's designed gate: the admin CLI records `service` and `authoring.review` refuses a machine-only review, so FR Test \u2014 the tenant's human `app_user` seat, never the owner's personal account \u2014 decided a fresh gate in the signed-in console. **Project closure is deferred to the tranche-6 review**:\nT19F computes to tranche 6 from T19 (4) and T17 (5), and a project closed inside a planned tranche\nmanufactures a `project_in_unauthorised_tranche` P0. T19F therefore stays `active` until the\ntranche-6 review records the closure, exactly as the plan's closure note declares.\n\n## Record\n\n- Recorded 2026-12-14, #2592: the strict conformance publish is delivered \u2014 #726 ran the strict\n  publish and the strict audit is OK at 2026-11-25T09:52Z; PR #731 `cf82a8fe`.\n- Recorded 2026-12-15, #2237: the tranche-6 closure and B7 realisation are recorded live \u2014 T19F\n  `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` reads `status: closed`; B7\n  `01a20c80-c0c3-7788-9cc2-bb18a102a2f7` baseline 0.0 \u2192 post measurement 1.0\n  (`01a2426b-4fcb-7bfc-ac2c-7378bf1e14c2`, 2026-12-04); the tranche 2\u21924 chain is recorded \u2014\n  tranches 2/3/4 authorised 2026-11-21/22/28 by reviews\n  `01a1ffa9-c06f-7921-9d6b-611d871ce6cc`, `01a20227-ca12-708d-b844-8ad4c08076bb`,\n  `01a22231-474d-7ce9-bc57-8bb7c99c2dbb`. Read-back:\n  `docs/evidence/receipts/2237/programme-live-readback.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:15.107822Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afa-eec1-736d-b36f-a597a8c1ed7f",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2781f-4941-71f3-af51-ee9a8d35034e",
      "document_id": "01a2781f-4941-71f3-af51-ee9a8d35034e",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2781f-4941-71f3-af51-ee9a8d35034e.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a"
    },
    "sha256": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a",
    "size_bytes": 6755,
    "unit": "T19F"
  },
  "parent_document_id": null,
  "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 6755,
  "status": "active",
  "title": "Closure review \u2014 T19F Forum bindings",
  "unit": "T19F",
  "updated_at": "2026-12-15T18:33:15.107822Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "---\ndocument: T19F/closure-review\nversion: 3\nstatus: published\nproject: T19F\ncategory: closure-review\nowner: programme-manager\nreviewer: Architecture Board\nreview_date: 2026-12-01\nartifact_kind: closure-review\nphase: G\nplateau: capability\n---\n\n# T19F \u2014 Forum bindings: closure review\n\nWhether the project delivered its acceptance, on its evidence, and the decision that follows.\n\n## Outcome vs acceptance\n\n| Acceptance criterion | Evidence | Result |\n|---|---|---|\n| Every P-scenario in `docs/plans/T19F-meeting-bindings.md` \u00a7P1\u2013P5 passes | the construction table in `docs/plans/T19F/evidence.md`; tests at `eb0deb61` | pass |\n| The repo gate is green at the exact head | PR #700's `preflight` and the merge-group `ci`; merge commit `eb0deb61` | pass |\n| Migration 0073 is in the ledger and live | live `_sqlx_migrations` max 73, 72 rows (`docs/evidence/t19f/seed-readback.txt`) | pass |\n| The registry, parity and OpenAPI lock agree | 587 actions; `registry`, `parity_http_mcp`, `--check-lock` at `eb0deb61` | pass |\n| The design pack agrees | `check-data`, `check-coverage`, `check-docs`, `check-v2`, `check-console`, `build-docs --check` | pass |\n| T19F is a live programme row with its board and B7 link | seed created 1 project + 1 board; `programmes.refresh` skipped 52; project `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` | pass |\n| **The live gate**: the v1 pin, the board sitting decided `via='meeting'`, and the cadence materialised once | `scripts/t19f-live-gate-check.py --check` \u2014 13/13 assertions PASS (`docs/evidence/t19f/live-gate-check.txt`) | pass |\n| **The policy v2 publish** through the reviewed authoring route | human gate `01a211d8-001f-7296-bbc1-ccb13835a3ef` decided by FR Test (`decided_by_kind='human'`, `via.channel='web'`); `authoring.review` + `authoring.publish` wrote v2 `01a211da-c391-7867-86dd-d22f9cfed5d5`; the v1 meeting still resolves v1 (`gate/05b-human-decision.md`, `gate/07-authoring-publish.md`) | pass |\n| T19F's seven mandatory TOGAF artefacts are approved rows | `scripts/governance-chain.py --project T19F --check` \u2014 7/7 approved, 24/24 checks pass | pass |\n| T19F has live architecture contracts, requester \u2260 approver | SoAW `01a210bd-ba25-78c1-a363-3eea5aa71335`, delivery contract `01a210bd-f408-778a-b67e-9b6cf36ca62a`, both board-decided | pass |\n| Each live contract has a Phase-G compliance review | two `architecture.reviews_record` rows, level `conformant`, read back from the published `architecture.json` | pass |\n| B7 has a measurement baseline and an owner, and this unit does not overwrite it | baseline read back unchanged (`gov/benefit-b7-baseline.md`) | pass |\n| The TOGAF `architecture-artifact` standard is evidenced, not partial | published output `01a210be-6a72-77d4-ae4f-9ab9fa3c7f2a` with Metadata / Entries / Links / Document | pass |\n| The strict conformance publish | red on pre-existing programme-wide debt (T5/T6/T8/T15/T17 P0s; S18/S21/SPEC-V2 ledger rows) and on T19F's declared active-in-planned-tranche P1; the first publish was report-only with the exact findings (`docs/evidence/t19f/publish-final.log`). The strict remediation and the strict publish are the follow-on conformance unit; this review does not claim them | **open (disclosed)** |\n| One PR `Closes #684` merged | PR #711, merge commit `9ace4e81`; the human-review completion and the record refresh land on the close-out PR (#722) | pass |\n\n## Evidence\n\n- The live gate: `scripts/t19f-live-gate-check.py --check` \u2014 13 PASS, 0 FAIL. The human gate\n  `01a211d8-001f-7296-bbc1-ccb13835a3ef` was decided by FR Test (`decided_by_kind='human'`,\n  `via.channel='web'`); `authoring.publish` wrote meeting_type v2\n  `01a211da-c391-7867-86dd-d22f9cfed5d5`; the v1-pinned meeting still resolves v1\n  (`docs/evidence/t19f/gate/05b-human-decision.md`, `07-authoring-publish.md`,\n  `live-gate-check.txt`).\n- The governance chain: `scripts/governance-chain.py --project T19F --check` \u2014 24/24 (seven\n  approved artefacts, two live contracts with a requester distinct from the approver, B7 read back\n  and not overwritten, one Phase-G compliance review per contract, the published\n  `architecture-artifact` document).\n- The construction record: merges `bf0d9590` (PR #686), `eb0deb61` (PR #700), `9ace4e81` (PR\n  #711), `ac115c81` (PR #715); `docs/plans/T19F/evidence.md` and `docs/evidence/t19f/`.\n- The programme record: the live row (project `01a210ba-b6cb-76cc-82a3-a2b45cfb498f`, its board,\n  B7) and the published pack.\n\n## Open items\n\nNone. The strict conformance publish disclosed as open in the acceptance table is delivered: #726 ran the strict publish and the strict audit is OK at 2026-11-25T09:52Z, merged in PR #731 `cf82a8fe` (Record, 2026-12-14, #2592), so the follow-on conformance unit no longer carries an open item for T19F. The deferred project closure is also recorded live: project `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` reads `status: closed`, B7 was re-measured from baseline 0.0 to 1.0 (`01a2426b-4fcb-7bfc-ac2c-7378bf1e14c2`, 2026-12-04), and the tranche 2\u21924 authorisation chain is recorded (Record, 2026-12-15, #2237). No open item remains.\n\n## Decision\n\nAcceptance is met on every row except the strict conformance publish, which is disclosed above and belongs to the follow-on conformance unit (the product's own strict gate is red on programme-wide debt that predates T19F, not on T19F's evidence). The human review was the product's designed gate: the admin CLI records `service` and `authoring.review` refuses a machine-only review, so FR Test \u2014 the tenant's human `app_user` seat, never the owner's personal account \u2014 decided a fresh gate in the signed-in console. **Project closure is deferred to the tranche-6 review**:\nT19F computes to tranche 6 from T19 (4) and T17 (5), and a project closed inside a planned tranche\nmanufactures a `project_in_unauthorised_tranche` P0. T19F therefore stays `active` until the\ntranche-6 review records the closure, exactly as the plan's closure note declares.\n\n## Record\n\n- Recorded 2026-12-14, #2592: the strict conformance publish is delivered \u2014 #726 ran the strict\n  publish and the strict audit is OK at 2026-11-25T09:52Z; PR #731 `cf82a8fe`.\n- Recorded 2026-12-15, #2237: the tranche-6 closure and B7 realisation are recorded live \u2014 T19F\n  `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` reads `status: closed`; B7\n  `01a20c80-c0c3-7788-9cc2-bb18a102a2f7` baseline 0.0 \u2192 post measurement 1.0\n  (`01a2426b-4fcb-7bfc-ac2c-7378bf1e14c2`, 2026-12-04); the tranche 2\u21924 chain is recorded \u2014\n  tranches 2/3/4 authorised 2026-11-21/22/28 by reviews\n  `01a1ffa9-c06f-7921-9d6b-611d871ce6cc`, `01a20227-ca12-708d-b844-8ad4c08076bb`,\n  `01a22231-474d-7ce9-bc57-8bb7c99c2dbb`. Read-back:\n  `docs/evidence/receipts/2237/programme-live-readback.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:15.107822Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afa-eec1-736d-b36f-a597a8c1ed7f",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2781f-4941-71f3-af51-ee9a8d35034e",
      "document_id": "01a2781f-4941-71f3-af51-ee9a8d35034e",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2781f-4941-71f3-af51-ee9a8d35034e.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a"
    },
    "sha256": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a",
    "size_bytes": 6755,
    "unit": "T19F"
  },
  "parent_document_id": null,
  "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 6755,
  "status": "active",
  "title": "Closure review \u2014 T19F Forum bindings",
  "unit": "T19F",
  "updated_at": "2026-12-15T18:33:15.107822Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "---\ndocument: T17/closure-review\nversion: 1\nstatus: published\nproject: T17\ncategory: closure-review\nowner: programme-manager\nreviewer: Architecture Board\nreview_date: 2026-11-25\nartifact_kind: closure-review\nphase: G\nplateau: capability\n---\n\n# T17 \u2014 Tenant asset authoring: closure review\n\nWhether the project delivered its acceptance, on its evidence, and the decision that follows.\n\n## Outcome vs acceptance\n\n| Acceptance criterion | Evidence | Result |\n|---|---|---|\n| A short brief plus documents drafts a catalogue of departments and jobs | `crates/actions/tests/authoring.rs::a_chat_brief_drafts_the_org_and_job_catalogue` | pass |\n| Documents yield linked procedure and policy drafts | `authoring.rs::documents_yield_linked_procedure_and_policy_drafts`; `authoring.rs::a_draft_that_references_an_unpublished_asset_is_refused` | pass |\n| A reviewed catalogue publishes with its decisions | `authoring.rs::a_reviewed_catalogue_publishes_with_its_decisions`; `crates/actions/tests/authoring_standard.rs`; `apps/web/e2e/authoring.spec.ts` | pass |\n| No asset publishes itself | `crates/actions/tests/asset_review.rs::the_authoring_job_cannot_publish_its_own_asset`, `::a_non_human_decision_cannot_complete_an_asset_gate` | pass |\n| No asset widens a tool grant | `asset_review.rs::an_asset_never_widens_a_tool_grant` | pass |\n| The delivery is on main and gated | issues #87 (PR #632, `c29c7f52`), #629 (PR #659, `38334552`), #655 (PR #687, `ca392a97`); `actions:authoring` = `exists` (`v2-coverage.md`) | pass |\n\n## Evidence\n\n- Delivery merges: `c29c7f52d939` (PR #632), `38334552e9b8` (PR #659), `ca392a97d7d8` (PR #687).\n- Behaviour: the `authoring.rs`, `authoring_standard.rs` and `asset_review.rs` scenarios; the\n  real-app authoring E2E.\n- Dependencies: T3 (#74) and T16 (#85) are closed; the live procedure/policy ingestion is T16's\n  capability, and this project's tests prove the linked drafts and the refused dependency order.\n- The inception set: `docs/plans/inception/T17/`.\n\n## Open items\n\nNone. No open rework items remain: all six acceptance criteria pass on the recorded merges (PR #632 `c29c7f52d939`, PR #659 `38334552e9b8`, PR #687 `ca392a97d7d8`) and the checked-in scenarios; dependencies T3 (#74) and T16 (#85) are closed; the publish-time dependency check is delivered in `crates/store/src/authoring.rs::asset_publish_tx` with `scripts/check-claims.py --publish-order`; and the live T17 row reads `status: closed` under the tranche-5 authorisation recorded 2026-11-28 (read-back `docs/evidence/receipts/2237/programme-live-readback.md`).\n\n## Decision\n\nClose. Acceptance is met on the evidence above; the listed items are recorded as scoped refusals or\nanother unit's capability, and no tranche authorisation is manufactured.\n\n## Record\n\n- Recorded 2026-12-14, #2592: the earlier bullets are delivered \u2014 the publish-time dependency check\n  is `crates/store/src/authoring.rs::asset_publish_tx` + `scripts/check-claims.py --publish-order`;\n  #655/PR #687 is cited; the T17 gate command is `bash scripts/ci/tests/t17_gate.sh`.\n- Recorded 2026-12-15, #2237: the tranche-5 authorisation is recorded live \u2014 tranche 5 row\n  `01a1e9e0-fe45-77e0-993a-d571fecc5ec1` authorised `2026-11-28T21:46:39Z` by the tranche-4\n  `continue` review `01a2241f-e3dd-7079-b4c6-40cbed252f8b`; T17 reads `status: closed`. Read-back:\n  `docs/evidence/receipts/2237/programme-live-readback.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:15.343057Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afa-efa7-74d1-bcd1-c404428bbae9",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2781f-0a04-7363-8df0-298d9d9a6216",
      "document_id": "01a2781f-0a04-7363-8df0-298d9d9a6216",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2781f-0a04-7363-8df0-298d9d9a6216.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481"
    },
    "sha256": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481",
    "size_bytes": 3397,
    "unit": "T17"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3397,
  "status": "active",
  "title": "Closure review \u2014 T17 Tenant asset authoring",
  "unit": "T17",
  "updated_at": "2026-12-15T18:33:15.343057Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "---\ndocument: T17/closure-review\nversion: 1\nstatus: published\nproject: T17\ncategory: closure-review\nowner: programme-manager\nreviewer: Architecture Board\nreview_date: 2026-11-25\nartifact_kind: closure-review\nphase: G\nplateau: capability\n---\n\n# T17 \u2014 Tenant asset authoring: closure review\n\nWhether the project delivered its acceptance, on its evidence, and the decision that follows.\n\n## Outcome vs acceptance\n\n| Acceptance criterion | Evidence | Result |\n|---|---|---|\n| A short brief plus documents drafts a catalogue of departments and jobs | `crates/actions/tests/authoring.rs::a_chat_brief_drafts_the_org_and_job_catalogue` | pass |\n| Documents yield linked procedure and policy drafts | `authoring.rs::documents_yield_linked_procedure_and_policy_drafts`; `authoring.rs::a_draft_that_references_an_unpublished_asset_is_refused` | pass |\n| A reviewed catalogue publishes with its decisions | `authoring.rs::a_reviewed_catalogue_publishes_with_its_decisions`; `crates/actions/tests/authoring_standard.rs`; `apps/web/e2e/authoring.spec.ts` | pass |\n| No asset publishes itself | `crates/actions/tests/asset_review.rs::the_authoring_job_cannot_publish_its_own_asset`, `::a_non_human_decision_cannot_complete_an_asset_gate` | pass |\n| No asset widens a tool grant | `asset_review.rs::an_asset_never_widens_a_tool_grant` | pass |\n| The delivery is on main and gated | issues #87 (PR #632, `c29c7f52`), #629 (PR #659, `38334552`), #655 (PR #687, `ca392a97`); `actions:authoring` = `exists` (`v2-coverage.md`) | pass |\n\n## Evidence\n\n- Delivery merges: `c29c7f52d939` (PR #632), `38334552e9b8` (PR #659), `ca392a97d7d8` (PR #687).\n- Behaviour: the `authoring.rs`, `authoring_standard.rs` and `asset_review.rs` scenarios; the\n  real-app authoring E2E.\n- Dependencies: T3 (#74) and T16 (#85) are closed; the live procedure/policy ingestion is T16's\n  capability, and this project's tests prove the linked drafts and the refused dependency order.\n- The inception set: `docs/plans/inception/T17/`.\n\n## Open items\n\nNone. No open rework items remain: all six acceptance criteria pass on the recorded merges (PR #632 `c29c7f52d939`, PR #659 `38334552e9b8`, PR #687 `ca392a97d7d8`) and the checked-in scenarios; dependencies T3 (#74) and T16 (#85) are closed; the publish-time dependency check is delivered in `crates/store/src/authoring.rs::asset_publish_tx` with `scripts/check-claims.py --publish-order`; and the live T17 row reads `status: closed` under the tranche-5 authorisation recorded 2026-11-28 (read-back `docs/evidence/receipts/2237/programme-live-readback.md`).\n\n## Decision\n\nClose. Acceptance is met on the evidence above; the listed items are recorded as scoped refusals or\nanother unit's capability, and no tranche authorisation is manufactured.\n\n## Record\n\n- Recorded 2026-12-14, #2592: the earlier bullets are delivered \u2014 the publish-time dependency check\n  is `crates/store/src/authoring.rs::asset_publish_tx` + `scripts/check-claims.py --publish-order`;\n  #655/PR #687 is cited; the T17 gate command is `bash scripts/ci/tests/t17_gate.sh`.\n- Recorded 2026-12-15, #2237: the tranche-5 authorisation is recorded live \u2014 tranche 5 row\n  `01a1e9e0-fe45-77e0-993a-d571fecc5ec1` authorised `2026-11-28T21:46:39Z` by the tranche-4\n  `continue` review `01a2241f-e3dd-7079-b4c6-40cbed252f8b`; T17 reads `status: closed`. Read-back:\n  `docs/evidence/receipts/2237/programme-live-readback.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:15.343057Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afa-efa7-74d1-bcd1-c404428bbae9",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2781f-0a04-7363-8df0-298d9d9a6216",
      "document_id": "01a2781f-0a04-7363-8df0-298d9d9a6216",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2781f-0a04-7363-8df0-298d9d9a6216.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481"
    },
    "sha256": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481",
    "size_bytes": 3397,
    "unit": "T17"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3397,
  "status": "active",
  "title": "Closure review \u2014 T17 Tenant asset authoring",
  "unit": "T17",
  "updated_at": "2026-12-15T18:33:15.343057Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "---\ndocument: T17/closure-review\nversion: 1\nstatus: published\nproject: T17\ncategory: closure-review\nowner: programme-manager\nreviewer: Architecture Board\nreview_date: 2026-11-25\nartifact_kind: closure-review\nphase: G\nplateau: capability\n---\n\n# T17 \u2014 Tenant asset authoring: closure review\n\nWhether the project delivered its acceptance, on its evidence, and the decision that follows.\n\n## Outcome vs acceptance\n\n| Acceptance criterion | Evidence | Result |\n|---|---|---|\n| A short brief plus documents drafts a catalogue of departments and jobs | `crates/actions/tests/authoring.rs::a_chat_brief_drafts_the_org_and_job_catalogue` | pass |\n| Documents yield linked procedure and policy drafts | `authoring.rs::documents_yield_linked_procedure_and_policy_drafts`; `authoring.rs::a_draft_that_references_an_unpublished_asset_is_refused` | pass |\n| A reviewed catalogue publishes with its decisions | `authoring.rs::a_reviewed_catalogue_publishes_with_its_decisions`; `crates/actions/tests/authoring_standard.rs`; `apps/web/e2e/authoring.spec.ts` | pass |\n| No asset publishes itself | `crates/actions/tests/asset_review.rs::the_authoring_job_cannot_publish_its_own_asset`, `::a_non_human_decision_cannot_complete_an_asset_gate` | pass |\n| No asset widens a tool grant | `asset_review.rs::an_asset_never_widens_a_tool_grant` | pass |\n| The delivery is on main and gated | issues #87 (PR #632, `c29c7f52`), #629 (PR #659, `38334552`), #655 (PR #687, `ca392a97`); `actions:authoring` = `exists` (`v2-coverage.md`) | pass |\n\n## Evidence\n\n- Delivery merges: `c29c7f52d939` (PR #632), `38334552e9b8` (PR #659), `ca392a97d7d8` (PR #687).\n- Behaviour: the `authoring.rs`, `authoring_standard.rs` and `asset_review.rs` scenarios; the\n  real-app authoring E2E.\n- Dependencies: T3 (#74) and T16 (#85) are closed; the live procedure/policy ingestion is T16's\n  capability, and this project's tests prove the linked drafts and the refused dependency order.\n- The inception set: `docs/plans/inception/T17/`.\n\n## Open items\n\nNone. No open rework items remain: all six acceptance criteria pass on the recorded merges (PR #632 `c29c7f52d939`, PR #659 `38334552e9b8`, PR #687 `ca392a97d7d8`) and the checked-in scenarios; dependencies T3 (#74) and T16 (#85) are closed; the publish-time dependency check is delivered in `crates/store/src/authoring.rs::asset_publish_tx` with `scripts/check-claims.py --publish-order`; and the live T17 row reads `status: closed` under the tranche-5 authorisation recorded 2026-11-28 (read-back `docs/evidence/receipts/2237/programme-live-readback.md`).\n\n## Decision\n\nClose. Acceptance is met on the evidence above; the listed items are recorded as scoped refusals or\nanother unit's capability, and no tranche authorisation is manufactured.\n\n## Record\n\n- Recorded 2026-12-14, #2592: the earlier bullets are delivered \u2014 the publish-time dependency check\n  is `crates/store/src/authoring.rs::asset_publish_tx` + `scripts/check-claims.py --publish-order`;\n  #655/PR #687 is cited; the T17 gate command is `bash scripts/ci/tests/t17_gate.sh`.\n- Recorded 2026-12-15, #2237: the tranche-5 authorisation is recorded live \u2014 tranche 5 row\n  `01a1e9e0-fe45-77e0-993a-d571fecc5ec1` authorised `2026-11-28T21:46:39Z` by the tranche-4\n  `continue` review `01a2241f-e3dd-7079-b4c6-40cbed252f8b`; T17 reads `status: closed`. Read-back:\n  `docs/evidence/receipts/2237/programme-live-readback.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:15.443927Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afa-f017-7235-8c70-77d43f0b5c7b",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2781f-264e-77e8-abcd-ae33c48f44a8",
      "document_id": "01a2781f-264e-77e8-abcd-ae33c48f44a8",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2781f-264e-77e8-abcd-ae33c48f44a8.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481"
    },
    "sha256": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481",
    "size_bytes": 3397,
    "unit": "T17"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3397,
  "status": "active",
  "title": "Closure review \u2014 T17 Tenant asset authoring",
  "unit": "T17",
  "updated_at": "2026-12-15T18:33:15.443927Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "---\ndocument: T17/closure-review\nversion: 1\nstatus: published\nproject: T17\ncategory: closure-review\nowner: programme-manager\nreviewer: Architecture Board\nreview_date: 2026-11-25\nartifact_kind: closure-review\nphase: G\nplateau: capability\n---\n\n# T17 \u2014 Tenant asset authoring: closure review\n\nWhether the project delivered its acceptance, on its evidence, and the decision that follows.\n\n## Outcome vs acceptance\n\n| Acceptance criterion | Evidence | Result |\n|---|---|---|\n| A short brief plus documents drafts a catalogue of departments and jobs | `crates/actions/tests/authoring.rs::a_chat_brief_drafts_the_org_and_job_catalogue` | pass |\n| Documents yield linked procedure and policy drafts | `authoring.rs::documents_yield_linked_procedure_and_policy_drafts`; `authoring.rs::a_draft_that_references_an_unpublished_asset_is_refused` | pass |\n| A reviewed catalogue publishes with its decisions | `authoring.rs::a_reviewed_catalogue_publishes_with_its_decisions`; `crates/actions/tests/authoring_standard.rs`; `apps/web/e2e/authoring.spec.ts` | pass |\n| No asset publishes itself | `crates/actions/tests/asset_review.rs::the_authoring_job_cannot_publish_its_own_asset`, `::a_non_human_decision_cannot_complete_an_asset_gate` | pass |\n| No asset widens a tool grant | `asset_review.rs::an_asset_never_widens_a_tool_grant` | pass |\n| The delivery is on main and gated | issues #87 (PR #632, `c29c7f52`), #629 (PR #659, `38334552`), #655 (PR #687, `ca392a97`); `actions:authoring` = `exists` (`v2-coverage.md`) | pass |\n\n## Evidence\n\n- Delivery merges: `c29c7f52d939` (PR #632), `38334552e9b8` (PR #659), `ca392a97d7d8` (PR #687).\n- Behaviour: the `authoring.rs`, `authoring_standard.rs` and `asset_review.rs` scenarios; the\n  real-app authoring E2E.\n- Dependencies: T3 (#74) and T16 (#85) are closed; the live procedure/policy ingestion is T16's\n  capability, and this project's tests prove the linked drafts and the refused dependency order.\n- The inception set: `docs/plans/inception/T17/`.\n\n## Open items\n\nNone. No open rework items remain: all six acceptance criteria pass on the recorded merges (PR #632 `c29c7f52d939`, PR #659 `38334552e9b8`, PR #687 `ca392a97d7d8`) and the checked-in scenarios; dependencies T3 (#74) and T16 (#85) are closed; the publish-time dependency check is delivered in `crates/store/src/authoring.rs::asset_publish_tx` with `scripts/check-claims.py --publish-order`; and the live T17 row reads `status: closed` under the tranche-5 authorisation recorded 2026-11-28 (read-back `docs/evidence/receipts/2237/programme-live-readback.md`).\n\n## Decision\n\nClose. Acceptance is met on the evidence above; the listed items are recorded as scoped refusals or\nanother unit's capability, and no tranche authorisation is manufactured.\n\n## Record\n\n- Recorded 2026-12-14, #2592: the earlier bullets are delivered \u2014 the publish-time dependency check\n  is `crates/store/src/authoring.rs::asset_publish_tx` + `scripts/check-claims.py --publish-order`;\n  #655/PR #687 is cited; the T17 gate command is `bash scripts/ci/tests/t17_gate.sh`.\n- Recorded 2026-12-15, #2237: the tranche-5 authorisation is recorded live \u2014 tranche 5 row\n  `01a1e9e0-fe45-77e0-993a-d571fecc5ec1` authorised `2026-11-28T21:46:39Z` by the tranche-4\n  `continue` review `01a2241f-e3dd-7079-b4c6-40cbed252f8b`; T17 reads `status: closed`. Read-back:\n  `docs/evidence/receipts/2237/programme-live-readback.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:15.443927Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afa-f017-7235-8c70-77d43f0b5c7b",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2781f-264e-77e8-abcd-ae33c48f44a8",
      "document_id": "01a2781f-264e-77e8-abcd-ae33c48f44a8",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2781f-264e-77e8-abcd-ae33c48f44a8.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481"
    },
    "sha256": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481",
    "size_bytes": 3397,
    "unit": "T17"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3397,
  "status": "active",
  "title": "Closure review \u2014 T17 Tenant asset authoring",
  "unit": "T17",
  "updated_at": "2026-12-15T18:33:15.443927Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "---\ndocument: T17/closure-review\nversion: 1\nstatus: published\nproject: T17\ncategory: closure-review\nowner: programme-manager\nreviewer: Architecture Board\nreview_date: 2026-11-25\nartifact_kind: closure-review\nphase: G\nplateau: capability\n---\n\n# T17 \u2014 Tenant asset authoring: closure review\n\nWhether the project delivered its acceptance, on its evidence, and the decision that follows.\n\n## Outcome vs acceptance\n\n| Acceptance criterion | Evidence | Result |\n|---|---|---|\n| A short brief plus documents drafts a catalogue of departments and jobs | `crates/actions/tests/authoring.rs::a_chat_brief_drafts_the_org_and_job_catalogue` | pass |\n| Documents yield linked procedure and policy drafts | `authoring.rs::documents_yield_linked_procedure_and_policy_drafts`; `authoring.rs::a_draft_that_references_an_unpublished_asset_is_refused` | pass |\n| A reviewed catalogue publishes with its decisions | `authoring.rs::a_reviewed_catalogue_publishes_with_its_decisions`; `crates/actions/tests/authoring_standard.rs`; `apps/web/e2e/authoring.spec.ts` | pass |\n| No asset publishes itself | `crates/actions/tests/asset_review.rs::the_authoring_job_cannot_publish_its_own_asset`, `::a_non_human_decision_cannot_complete_an_asset_gate` | pass |\n| No asset widens a tool grant | `asset_review.rs::an_asset_never_widens_a_tool_grant` | pass |\n| The delivery is on main and gated | issues #87 (PR #632, `c29c7f52`), #629 (PR #659, `38334552`), #655 (PR #687, `ca392a97`); `actions:authoring` = `exists` (`v2-coverage.md`) | pass |\n\n## Evidence\n\n- Delivery merges: `c29c7f52d939` (PR #632), `38334552e9b8` (PR #659), `ca392a97d7d8` (PR #687).\n- Behaviour: the `authoring.rs`, `authoring_standard.rs` and `asset_review.rs` scenarios; the\n  real-app authoring E2E.\n- Dependencies: T3 (#74) and T16 (#85) are closed; the live procedure/policy ingestion is T16's\n  capability, and this project's tests prove the linked drafts and the refused dependency order.\n- The inception set: `docs/plans/inception/T17/`.\n\n## Open items\n\nNone. No open rework items remain: all six acceptance criteria pass on the recorded merges (PR #632 `c29c7f52d939`, PR #659 `38334552e9b8`, PR #687 `ca392a97d7d8`) and the checked-in scenarios; dependencies T3 (#74) and T16 (#85) are closed; the publish-time dependency check is delivered in `crates/store/src/authoring.rs::asset_publish_tx` with `scripts/check-claims.py --publish-order`; and the live T17 row reads `status: closed` under the tranche-5 authorisation recorded 2026-11-28 (read-back `docs/evidence/receipts/2237/programme-live-readback.md`).\n\n## Decision\n\nClose. Acceptance is met on the evidence above; the listed items are recorded as scoped refusals or\nanother unit's capability, and no tranche authorisation is manufactured.\n\n## Record\n\n- Recorded 2026-12-14, #2592: the earlier bullets are delivered \u2014 the publish-time dependency check\n  is `crates/store/src/authoring.rs::asset_publish_tx` + `scripts/check-claims.py --publish-order`;\n  #655/PR #687 is cited; the T17 gate command is `bash scripts/ci/tests/t17_gate.sh`.\n- Recorded 2026-12-15, #2237: the tranche-5 authorisation is recorded live \u2014 tranche 5 row\n  `01a1e9e0-fe45-77e0-993a-d571fecc5ec1` authorised `2026-11-28T21:46:39Z` by the tranche-4\n  `continue` review `01a2241f-e3dd-7079-b4c6-40cbed252f8b`; T17 reads `status: closed`. Read-back:\n  `docs/evidence/receipts/2237/programme-live-readback.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:15.343057Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afa-efa7-74d1-bcd1-c404428bbae9",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2781f-0a04-7363-8df0-298d9d9a6216",
      "document_id": "01a2781f-0a04-7363-8df0-298d9d9a6216",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2781f-0a04-7363-8df0-298d9d9a6216.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481"
    },
    "sha256": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481",
    "size_bytes": 3397,
    "unit": "T17"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
  "publish_requested_at": "2026-12-15T18:33:18.592455Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3397,
  "status": "active",
  "title": "Closure review \u2014 T17 Tenant asset authoring",
  "unit": "T17",
  "updated_at": "2026-12-15T18:33:18.592455Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "---\ndocument: T17/closure-review\nversion: 1\nstatus: published\nproject: T17\ncategory: closure-review\nowner: programme-manager\nreviewer: Architecture Board\nreview_date: 2026-11-25\nartifact_kind: closure-review\nphase: G\nplateau: capability\n---\n\n# T17 \u2014 Tenant asset authoring: closure review\n\nWhether the project delivered its acceptance, on its evidence, and the decision that follows.\n\n## Outcome vs acceptance\n\n| Acceptance criterion | Evidence | Result |\n|---|---|---|\n| A short brief plus documents drafts a catalogue of departments and jobs | `crates/actions/tests/authoring.rs::a_chat_brief_drafts_the_org_and_job_catalogue` | pass |\n| Documents yield linked procedure and policy drafts | `authoring.rs::documents_yield_linked_procedure_and_policy_drafts`; `authoring.rs::a_draft_that_references_an_unpublished_asset_is_refused` | pass |\n| A reviewed catalogue publishes with its decisions | `authoring.rs::a_reviewed_catalogue_publishes_with_its_decisions`; `crates/actions/tests/authoring_standard.rs`; `apps/web/e2e/authoring.spec.ts` | pass |\n| No asset publishes itself | `crates/actions/tests/asset_review.rs::the_authoring_job_cannot_publish_its_own_asset`, `::a_non_human_decision_cannot_complete_an_asset_gate` | pass |\n| No asset widens a tool grant | `asset_review.rs::an_asset_never_widens_a_tool_grant` | pass |\n| The delivery is on main and gated | issues #87 (PR #632, `c29c7f52`), #629 (PR #659, `38334552`), #655 (PR #687, `ca392a97`); `actions:authoring` = `exists` (`v2-coverage.md`) | pass |\n\n## Evidence\n\n- Delivery merges: `c29c7f52d939` (PR #632), `38334552e9b8` (PR #659), `ca392a97d7d8` (PR #687).\n- Behaviour: the `authoring.rs`, `authoring_standard.rs` and `asset_review.rs` scenarios; the\n  real-app authoring E2E.\n- Dependencies: T3 (#74) and T16 (#85) are closed; the live procedure/policy ingestion is T16's\n  capability, and this project's tests prove the linked drafts and the refused dependency order.\n- The inception set: `docs/plans/inception/T17/`.\n\n## Open items\n\nNone. No open rework items remain: all six acceptance criteria pass on the recorded merges (PR #632 `c29c7f52d939`, PR #659 `38334552e9b8`, PR #687 `ca392a97d7d8`) and the checked-in scenarios; dependencies T3 (#74) and T16 (#85) are closed; the publish-time dependency check is delivered in `crates/store/src/authoring.rs::asset_publish_tx` with `scripts/check-claims.py --publish-order`; and the live T17 row reads `status: closed` under the tranche-5 authorisation recorded 2026-11-28 (read-back `docs/evidence/receipts/2237/programme-live-readback.md`).\n\n## Decision\n\nClose. Acceptance is met on the evidence above; the listed items are recorded as scoped refusals or\nanother unit's capability, and no tranche authorisation is manufactured.\n\n## Record\n\n- Recorded 2026-12-14, #2592: the earlier bullets are delivered \u2014 the publish-time dependency check\n  is `crates/store/src/authoring.rs::asset_publish_tx` + `scripts/check-claims.py --publish-order`;\n  #655/PR #687 is cited; the T17 gate command is `bash scripts/ci/tests/t17_gate.sh`.\n- Recorded 2026-12-15, #2237: the tranche-5 authorisation is recorded live \u2014 tranche 5 row\n  `01a1e9e0-fe45-77e0-993a-d571fecc5ec1` authorised `2026-11-28T21:46:39Z` by the tranche-4\n  `continue` review `01a2241f-e3dd-7079-b4c6-40cbed252f8b`; T17 reads `status: closed`. Read-back:\n  `docs/evidence/receipts/2237/programme-live-readback.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:15.343057Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afa-efa7-74d1-bcd1-c404428bbae9",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2781f-0a04-7363-8df0-298d9d9a6216",
      "document_id": "01a2781f-0a04-7363-8df0-298d9d9a6216",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2781f-0a04-7363-8df0-298d9d9a6216.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481"
    },
    "sha256": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481",
    "size_bytes": 3397,
    "unit": "T17"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
  "publish_requested_at": "2026-12-15T18:33:18.592455Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3397,
  "status": "active",
  "title": "Closure review \u2014 T17 Tenant asset authoring",
  "unit": "T17",
  "updated_at": "2026-12-15T18:33:18.592455Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "---\ndocument: T19F/closure-review\nversion: 3\nstatus: published\nproject: T19F\ncategory: closure-review\nowner: programme-manager\nreviewer: Architecture Board\nreview_date: 2026-12-01\nartifact_kind: closure-review\nphase: G\nplateau: capability\n---\n\n# T19F \u2014 Forum bindings: closure review\n\nWhether the project delivered its acceptance, on its evidence, and the decision that follows.\n\n## Outcome vs acceptance\n\n| Acceptance criterion | Evidence | Result |\n|---|---|---|\n| Every P-scenario in `docs/plans/T19F-meeting-bindings.md` \u00a7P1\u2013P5 passes | the construction table in `docs/plans/T19F/evidence.md`; tests at `eb0deb61` | pass |\n| The repo gate is green at the exact head | PR #700's `preflight` and the merge-group `ci`; merge commit `eb0deb61` | pass |\n| Migration 0073 is in the ledger and live | live `_sqlx_migrations` max 73, 72 rows (`docs/evidence/t19f/seed-readback.txt`) | pass |\n| The registry, parity and OpenAPI lock agree | 587 actions; `registry`, `parity_http_mcp`, `--check-lock` at `eb0deb61` | pass |\n| The design pack agrees | `check-data`, `check-coverage`, `check-docs`, `check-v2`, `check-console`, `build-docs --check` | pass |\n| T19F is a live programme row with its board and B7 link | seed created 1 project + 1 board; `programmes.refresh` skipped 52; project `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` | pass |\n| **The live gate**: the v1 pin, the board sitting decided `via='meeting'`, and the cadence materialised once | `scripts/t19f-live-gate-check.py --check` \u2014 13/13 assertions PASS (`docs/evidence/t19f/live-gate-check.txt`) | pass |\n| **The policy v2 publish** through the reviewed authoring route | human gate `01a211d8-001f-7296-bbc1-ccb13835a3ef` decided by FR Test (`decided_by_kind='human'`, `via.channel='web'`); `authoring.review` + `authoring.publish` wrote v2 `01a211da-c391-7867-86dd-d22f9cfed5d5`; the v1 meeting still resolves v1 (`gate/05b-human-decision.md`, `gate/07-authoring-publish.md`) | pass |\n| T19F's seven mandatory TOGAF artefacts are approved rows | `scripts/governance-chain.py --project T19F --check` \u2014 7/7 approved, 24/24 checks pass | pass |\n| T19F has live architecture contracts, requester \u2260 approver | SoAW `01a210bd-ba25-78c1-a363-3eea5aa71335`, delivery contract `01a210bd-f408-778a-b67e-9b6cf36ca62a`, both board-decided | pass |\n| Each live contract has a Phase-G compliance review | two `architecture.reviews_record` rows, level `conformant`, read back from the published `architecture.json` | pass |\n| B7 has a measurement baseline and an owner, and this unit does not overwrite it | baseline read back unchanged (`gov/benefit-b7-baseline.md`) | pass |\n| The TOGAF `architecture-artifact` standard is evidenced, not partial | published output `01a210be-6a72-77d4-ae4f-9ab9fa3c7f2a` with Metadata / Entries / Links / Document | pass |\n| The strict conformance publish | red on pre-existing programme-wide debt (T5/T6/T8/T15/T17 P0s; S18/S21/SPEC-V2 ledger rows) and on T19F's declared active-in-planned-tranche P1; the first publish was report-only with the exact findings (`docs/evidence/t19f/publish-final.log`). The strict remediation and the strict publish are the follow-on conformance unit; this review does not claim them | **open (disclosed)** |\n| One PR `Closes #684` merged | PR #711, merge commit `9ace4e81`; the human-review completion and the record refresh land on the close-out PR (#722) | pass |\n\n## Evidence\n\n- The live gate: `scripts/t19f-live-gate-check.py --check` \u2014 13 PASS, 0 FAIL. The human gate\n  `01a211d8-001f-7296-bbc1-ccb13835a3ef` was decided by FR Test (`decided_by_kind='human'`,\n  `via.channel='web'`); `authoring.publish` wrote meeting_type v2\n  `01a211da-c391-7867-86dd-d22f9cfed5d5`; the v1-pinned meeting still resolves v1\n  (`docs/evidence/t19f/gate/05b-human-decision.md`, `07-authoring-publish.md`,\n  `live-gate-check.txt`).\n- The governance chain: `scripts/governance-chain.py --project T19F --check` \u2014 24/24 (seven\n  approved artefacts, two live contracts with a requester distinct from the approver, B7 read back\n  and not overwritten, one Phase-G compliance review per contract, the published\n  `architecture-artifact` document).\n- The construction record: merges `bf0d9590` (PR #686), `eb0deb61` (PR #700), `9ace4e81` (PR\n  #711), `ac115c81` (PR #715); `docs/plans/T19F/evidence.md` and `docs/evidence/t19f/`.\n- The programme record: the live row (project `01a210ba-b6cb-76cc-82a3-a2b45cfb498f`, its board,\n  B7) and the published pack.\n\n## Open items\n\nNone. The strict conformance publish disclosed as open in the acceptance table is delivered: #726 ran the strict publish and the strict audit is OK at 2026-11-25T09:52Z, merged in PR #731 `cf82a8fe` (Record, 2026-12-14, #2592), so the follow-on conformance unit no longer carries an open item for T19F. The deferred project closure is also recorded live: project `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` reads `status: closed`, B7 was re-measured from baseline 0.0 to 1.0 (`01a2426b-4fcb-7bfc-ac2c-7378bf1e14c2`, 2026-12-04), and the tranche 2\u21924 authorisation chain is recorded (Record, 2026-12-15, #2237). No open item remains.\n\n## Decision\n\nAcceptance is met on every row except the strict conformance publish, which is disclosed above and belongs to the follow-on conformance unit (the product's own strict gate is red on programme-wide debt that predates T19F, not on T19F's evidence). The human review was the product's designed gate: the admin CLI records `service` and `authoring.review` refuses a machine-only review, so FR Test \u2014 the tenant's human `app_user` seat, never the owner's personal account \u2014 decided a fresh gate in the signed-in console. **Project closure is deferred to the tranche-6 review**:\nT19F computes to tranche 6 from T19 (4) and T17 (5), and a project closed inside a planned tranche\nmanufactures a `project_in_unauthorised_tranche` P0. T19F therefore stays `active` until the\ntranche-6 review records the closure, exactly as the plan's closure note declares.\n\n## Record\n\n- Recorded 2026-12-14, #2592: the strict conformance publish is delivered \u2014 #726 ran the strict\n  publish and the strict audit is OK at 2026-11-25T09:52Z; PR #731 `cf82a8fe`.\n- Recorded 2026-12-15, #2237: the tranche-6 closure and B7 realisation are recorded live \u2014 T19F\n  `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` reads `status: closed`; B7\n  `01a20c80-c0c3-7788-9cc2-bb18a102a2f7` baseline 0.0 \u2192 post measurement 1.0\n  (`01a2426b-4fcb-7bfc-ac2c-7378bf1e14c2`, 2026-12-04); the tranche 2\u21924 chain is recorded \u2014\n  tranches 2/3/4 authorised 2026-11-21/22/28 by reviews\n  `01a1ffa9-c06f-7921-9d6b-611d871ce6cc`, `01a20227-ca12-708d-b844-8ad4c08076bb`,\n  `01a22231-474d-7ce9-bc57-8bb7c99c2dbb`. Read-back:\n  `docs/evidence/receipts/2237/programme-live-readback.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:15.107822Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afa-eec1-736d-b36f-a597a8c1ed7f",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2781f-4941-71f3-af51-ee9a8d35034e",
      "document_id": "01a2781f-4941-71f3-af51-ee9a8d35034e",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2781f-4941-71f3-af51-ee9a8d35034e.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a"
    },
    "sha256": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a",
    "size_bytes": 6755,
    "unit": "T19F"
  },
  "parent_document_id": null,
  "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
  "publish_requested_at": "2026-12-15T18:33:18.423686Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 6755,
  "status": "active",
  "title": "Closure review \u2014 T19F Forum bindings",
  "unit": "T19F",
  "updated_at": "2026-12-15T18:33:18.423686Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "---\ndocument: T19F/closure-review\nversion: 3\nstatus: published\nproject: T19F\ncategory: closure-review\nowner: programme-manager\nreviewer: Architecture Board\nreview_date: 2026-12-01\nartifact_kind: closure-review\nphase: G\nplateau: capability\n---\n\n# T19F \u2014 Forum bindings: closure review\n\nWhether the project delivered its acceptance, on its evidence, and the decision that follows.\n\n## Outcome vs acceptance\n\n| Acceptance criterion | Evidence | Result |\n|---|---|---|\n| Every P-scenario in `docs/plans/T19F-meeting-bindings.md` \u00a7P1\u2013P5 passes | the construction table in `docs/plans/T19F/evidence.md`; tests at `eb0deb61` | pass |\n| The repo gate is green at the exact head | PR #700's `preflight` and the merge-group `ci`; merge commit `eb0deb61` | pass |\n| Migration 0073 is in the ledger and live | live `_sqlx_migrations` max 73, 72 rows (`docs/evidence/t19f/seed-readback.txt`) | pass |\n| The registry, parity and OpenAPI lock agree | 587 actions; `registry`, `parity_http_mcp`, `--check-lock` at `eb0deb61` | pass |\n| The design pack agrees | `check-data`, `check-coverage`, `check-docs`, `check-v2`, `check-console`, `build-docs --check` | pass |\n| T19F is a live programme row with its board and B7 link | seed created 1 project + 1 board; `programmes.refresh` skipped 52; project `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` | pass |\n| **The live gate**: the v1 pin, the board sitting decided `via='meeting'`, and the cadence materialised once | `scripts/t19f-live-gate-check.py --check` \u2014 13/13 assertions PASS (`docs/evidence/t19f/live-gate-check.txt`) | pass |\n| **The policy v2 publish** through the reviewed authoring route | human gate `01a211d8-001f-7296-bbc1-ccb13835a3ef` decided by FR Test (`decided_by_kind='human'`, `via.channel='web'`); `authoring.review` + `authoring.publish` wrote v2 `01a211da-c391-7867-86dd-d22f9cfed5d5`; the v1 meeting still resolves v1 (`gate/05b-human-decision.md`, `gate/07-authoring-publish.md`) | pass |\n| T19F's seven mandatory TOGAF artefacts are approved rows | `scripts/governance-chain.py --project T19F --check` \u2014 7/7 approved, 24/24 checks pass | pass |\n| T19F has live architecture contracts, requester \u2260 approver | SoAW `01a210bd-ba25-78c1-a363-3eea5aa71335`, delivery contract `01a210bd-f408-778a-b67e-9b6cf36ca62a`, both board-decided | pass |\n| Each live contract has a Phase-G compliance review | two `architecture.reviews_record` rows, level `conformant`, read back from the published `architecture.json` | pass |\n| B7 has a measurement baseline and an owner, and this unit does not overwrite it | baseline read back unchanged (`gov/benefit-b7-baseline.md`) | pass |\n| The TOGAF `architecture-artifact` standard is evidenced, not partial | published output `01a210be-6a72-77d4-ae4f-9ab9fa3c7f2a` with Metadata / Entries / Links / Document | pass |\n| The strict conformance publish | red on pre-existing programme-wide debt (T5/T6/T8/T15/T17 P0s; S18/S21/SPEC-V2 ledger rows) and on T19F's declared active-in-planned-tranche P1; the first publish was report-only with the exact findings (`docs/evidence/t19f/publish-final.log`). The strict remediation and the strict publish are the follow-on conformance unit; this review does not claim them | **open (disclosed)** |\n| One PR `Closes #684` merged | PR #711, merge commit `9ace4e81`; the human-review completion and the record refresh land on the close-out PR (#722) | pass |\n\n## Evidence\n\n- The live gate: `scripts/t19f-live-gate-check.py --check` \u2014 13 PASS, 0 FAIL. The human gate\n  `01a211d8-001f-7296-bbc1-ccb13835a3ef` was decided by FR Test (`decided_by_kind='human'`,\n  `via.channel='web'`); `authoring.publish` wrote meeting_type v2\n  `01a211da-c391-7867-86dd-d22f9cfed5d5`; the v1-pinned meeting still resolves v1\n  (`docs/evidence/t19f/gate/05b-human-decision.md`, `07-authoring-publish.md`,\n  `live-gate-check.txt`).\n- The governance chain: `scripts/governance-chain.py --project T19F --check` \u2014 24/24 (seven\n  approved artefacts, two live contracts with a requester distinct from the approver, B7 read back\n  and not overwritten, one Phase-G compliance review per contract, the published\n  `architecture-artifact` document).\n- The construction record: merges `bf0d9590` (PR #686), `eb0deb61` (PR #700), `9ace4e81` (PR\n  #711), `ac115c81` (PR #715); `docs/plans/T19F/evidence.md` and `docs/evidence/t19f/`.\n- The programme record: the live row (project `01a210ba-b6cb-76cc-82a3-a2b45cfb498f`, its board,\n  B7) and the published pack.\n\n## Open items\n\nNone. The strict conformance publish disclosed as open in the acceptance table is delivered: #726 ran the strict publish and the strict audit is OK at 2026-11-25T09:52Z, merged in PR #731 `cf82a8fe` (Record, 2026-12-14, #2592), so the follow-on conformance unit no longer carries an open item for T19F. The deferred project closure is also recorded live: project `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` reads `status: closed`, B7 was re-measured from baseline 0.0 to 1.0 (`01a2426b-4fcb-7bfc-ac2c-7378bf1e14c2`, 2026-12-04), and the tranche 2\u21924 authorisation chain is recorded (Record, 2026-12-15, #2237). No open item remains.\n\n## Decision\n\nAcceptance is met on every row except the strict conformance publish, which is disclosed above and belongs to the follow-on conformance unit (the product's own strict gate is red on programme-wide debt that predates T19F, not on T19F's evidence). The human review was the product's designed gate: the admin CLI records `service` and `authoring.review` refuses a machine-only review, so FR Test \u2014 the tenant's human `app_user` seat, never the owner's personal account \u2014 decided a fresh gate in the signed-in console. **Project closure is deferred to the tranche-6 review**:\nT19F computes to tranche 6 from T19 (4) and T17 (5), and a project closed inside a planned tranche\nmanufactures a `project_in_unauthorised_tranche` P0. T19F therefore stays `active` until the\ntranche-6 review records the closure, exactly as the plan's closure note declares.\n\n## Record\n\n- Recorded 2026-12-14, #2592: the strict conformance publish is delivered \u2014 #726 ran the strict\n  publish and the strict audit is OK at 2026-11-25T09:52Z; PR #731 `cf82a8fe`.\n- Recorded 2026-12-15, #2237: the tranche-6 closure and B7 realisation are recorded live \u2014 T19F\n  `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` reads `status: closed`; B7\n  `01a20c80-c0c3-7788-9cc2-bb18a102a2f7` baseline 0.0 \u2192 post measurement 1.0\n  (`01a2426b-4fcb-7bfc-ac2c-7378bf1e14c2`, 2026-12-04); the tranche 2\u21924 chain is recorded \u2014\n  tranches 2/3/4 authorised 2026-11-21/22/28 by reviews\n  `01a1ffa9-c06f-7921-9d6b-611d871ce6cc`, `01a20227-ca12-708d-b844-8ad4c08076bb`,\n  `01a22231-474d-7ce9-bc57-8bb7c99c2dbb`. Read-back:\n  `docs/evidence/receipts/2237/programme-live-readback.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:15.107822Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afa-eec1-736d-b36f-a597a8c1ed7f",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2781f-4941-71f3-af51-ee9a8d35034e",
      "document_id": "01a2781f-4941-71f3-af51-ee9a8d35034e",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2781f-4941-71f3-af51-ee9a8d35034e.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a"
    },
    "sha256": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a",
    "size_bytes": 6755,
    "unit": "T19F"
  },
  "parent_document_id": null,
  "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
  "publish_requested_at": "2026-12-15T18:33:18.423686Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 6755,
  "status": "active",
  "title": "Closure review \u2014 T19F Forum bindings",
  "unit": "T19F",
  "updated_at": "2026-12-15T18:33:18.423686Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "---\ndocument: T17/closure-review\nversion: 1\nstatus: published\nproject: T17\ncategory: closure-review\nowner: programme-manager\nreviewer: Architecture Board\nreview_date: 2026-11-25\nartifact_kind: closure-review\nphase: G\nplateau: capability\n---\n\n# T17 \u2014 Tenant asset authoring: closure review\n\nWhether the project delivered its acceptance, on its evidence, and the decision that follows.\n\n## Outcome vs acceptance\n\n| Acceptance criterion | Evidence | Result |\n|---|---|---|\n| A short brief plus documents drafts a catalogue of departments and jobs | `crates/actions/tests/authoring.rs::a_chat_brief_drafts_the_org_and_job_catalogue` | pass |\n| Documents yield linked procedure and policy drafts | `authoring.rs::documents_yield_linked_procedure_and_policy_drafts`; `authoring.rs::a_draft_that_references_an_unpublished_asset_is_refused` | pass |\n| A reviewed catalogue publishes with its decisions | `authoring.rs::a_reviewed_catalogue_publishes_with_its_decisions`; `crates/actions/tests/authoring_standard.rs`; `apps/web/e2e/authoring.spec.ts` | pass |\n| No asset publishes itself | `crates/actions/tests/asset_review.rs::the_authoring_job_cannot_publish_its_own_asset`, `::a_non_human_decision_cannot_complete_an_asset_gate` | pass |\n| No asset widens a tool grant | `asset_review.rs::an_asset_never_widens_a_tool_grant` | pass |\n| The delivery is on main and gated | issues #87 (PR #632, `c29c7f52`), #629 (PR #659, `38334552`), #655 (PR #687, `ca392a97`); `actions:authoring` = `exists` (`v2-coverage.md`) | pass |\n\n## Evidence\n\n- Delivery merges: `c29c7f52d939` (PR #632), `38334552e9b8` (PR #659), `ca392a97d7d8` (PR #687).\n- Behaviour: the `authoring.rs`, `authoring_standard.rs` and `asset_review.rs` scenarios; the\n  real-app authoring E2E.\n- Dependencies: T3 (#74) and T16 (#85) are closed; the live procedure/policy ingestion is T16's\n  capability, and this project's tests prove the linked drafts and the refused dependency order.\n- The inception set: `docs/plans/inception/T17/`.\n\n## Open items\n\nNone. No open rework items remain: all six acceptance criteria pass on the recorded merges (PR #632 `c29c7f52d939`, PR #659 `38334552e9b8`, PR #687 `ca392a97d7d8`) and the checked-in scenarios; dependencies T3 (#74) and T16 (#85) are closed; the publish-time dependency check is delivered in `crates/store/src/authoring.rs::asset_publish_tx` with `scripts/check-claims.py --publish-order`; and the live T17 row reads `status: closed` under the tranche-5 authorisation recorded 2026-11-28 (read-back `docs/evidence/receipts/2237/programme-live-readback.md`).\n\n## Decision\n\nClose. Acceptance is met on the evidence above; the listed items are recorded as scoped refusals or\nanother unit's capability, and no tranche authorisation is manufactured.\n\n## Record\n\n- Recorded 2026-12-14, #2592: the earlier bullets are delivered \u2014 the publish-time dependency check\n  is `crates/store/src/authoring.rs::asset_publish_tx` + `scripts/check-claims.py --publish-order`;\n  #655/PR #687 is cited; the T17 gate command is `bash scripts/ci/tests/t17_gate.sh`.\n- Recorded 2026-12-15, #2237: the tranche-5 authorisation is recorded live \u2014 tranche 5 row\n  `01a1e9e0-fe45-77e0-993a-d571fecc5ec1` authorised `2026-11-28T21:46:39Z` by the tranche-4\n  `continue` review `01a2241f-e3dd-7079-b4c6-40cbed252f8b`; T17 reads `status: closed`. Read-back:\n  `docs/evidence/receipts/2237/programme-live-readback.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:15.443927Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afa-f017-7235-8c70-77d43f0b5c7b",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2781f-264e-77e8-abcd-ae33c48f44a8",
      "document_id": "01a2781f-264e-77e8-abcd-ae33c48f44a8",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2781f-264e-77e8-abcd-ae33c48f44a8.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481"
    },
    "sha256": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481",
    "size_bytes": 3397,
    "unit": "T17"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
  "publish_requested_at": "2026-12-15T18:33:18.661978Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3397,
  "status": "active",
  "title": "Closure review \u2014 T17 Tenant asset authoring",
  "unit": "T17",
  "updated_at": "2026-12-15T18:33:18.661978Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "---\ndocument: T17/closure-review\nversion: 1\nstatus: published\nproject: T17\ncategory: closure-review\nowner: programme-manager\nreviewer: Architecture Board\nreview_date: 2026-11-25\nartifact_kind: closure-review\nphase: G\nplateau: capability\n---\n\n# T17 \u2014 Tenant asset authoring: closure review\n\nWhether the project delivered its acceptance, on its evidence, and the decision that follows.\n\n## Outcome vs acceptance\n\n| Acceptance criterion | Evidence | Result |\n|---|---|---|\n| A short brief plus documents drafts a catalogue of departments and jobs | `crates/actions/tests/authoring.rs::a_chat_brief_drafts_the_org_and_job_catalogue` | pass |\n| Documents yield linked procedure and policy drafts | `authoring.rs::documents_yield_linked_procedure_and_policy_drafts`; `authoring.rs::a_draft_that_references_an_unpublished_asset_is_refused` | pass |\n| A reviewed catalogue publishes with its decisions | `authoring.rs::a_reviewed_catalogue_publishes_with_its_decisions`; `crates/actions/tests/authoring_standard.rs`; `apps/web/e2e/authoring.spec.ts` | pass |\n| No asset publishes itself | `crates/actions/tests/asset_review.rs::the_authoring_job_cannot_publish_its_own_asset`, `::a_non_human_decision_cannot_complete_an_asset_gate` | pass |\n| No asset widens a tool grant | `asset_review.rs::an_asset_never_widens_a_tool_grant` | pass |\n| The delivery is on main and gated | issues #87 (PR #632, `c29c7f52`), #629 (PR #659, `38334552`), #655 (PR #687, `ca392a97`); `actions:authoring` = `exists` (`v2-coverage.md`) | pass |\n\n## Evidence\n\n- Delivery merges: `c29c7f52d939` (PR #632), `38334552e9b8` (PR #659), `ca392a97d7d8` (PR #687).\n- Behaviour: the `authoring.rs`, `authoring_standard.rs` and `asset_review.rs` scenarios; the\n  real-app authoring E2E.\n- Dependencies: T3 (#74) and T16 (#85) are closed; the live procedure/policy ingestion is T16's\n  capability, and this project's tests prove the linked drafts and the refused dependency order.\n- The inception set: `docs/plans/inception/T17/`.\n\n## Open items\n\nNone. No open rework items remain: all six acceptance criteria pass on the recorded merges (PR #632 `c29c7f52d939`, PR #659 `38334552e9b8`, PR #687 `ca392a97d7d8`) and the checked-in scenarios; dependencies T3 (#74) and T16 (#85) are closed; the publish-time dependency check is delivered in `crates/store/src/authoring.rs::asset_publish_tx` with `scripts/check-claims.py --publish-order`; and the live T17 row reads `status: closed` under the tranche-5 authorisation recorded 2026-11-28 (read-back `docs/evidence/receipts/2237/programme-live-readback.md`).\n\n## Decision\n\nClose. Acceptance is met on the evidence above; the listed items are recorded as scoped refusals or\nanother unit's capability, and no tranche authorisation is manufactured.\n\n## Record\n\n- Recorded 2026-12-14, #2592: the earlier bullets are delivered \u2014 the publish-time dependency check\n  is `crates/store/src/authoring.rs::asset_publish_tx` + `scripts/check-claims.py --publish-order`;\n  #655/PR #687 is cited; the T17 gate command is `bash scripts/ci/tests/t17_gate.sh`.\n- Recorded 2026-12-15, #2237: the tranche-5 authorisation is recorded live \u2014 tranche 5 row\n  `01a1e9e0-fe45-77e0-993a-d571fecc5ec1` authorised `2026-11-28T21:46:39Z` by the tranche-4\n  `continue` review `01a2241f-e3dd-7079-b4c6-40cbed252f8b`; T17 reads `status: closed`. Read-back:\n  `docs/evidence/receipts/2237/programme-live-readback.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:15.443927Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afa-f017-7235-8c70-77d43f0b5c7b",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2781f-264e-77e8-abcd-ae33c48f44a8",
      "document_id": "01a2781f-264e-77e8-abcd-ae33c48f44a8",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2781f-264e-77e8-abcd-ae33c48f44a8.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481"
    },
    "sha256": "0622b5bfd11565a0c414b1e12681abe549befad95f7714e4d6c6268c7f144481",
    "size_bytes": 3397,
    "unit": "T17"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
  "publish_requested_at": "2026-12-15T18:33:18.661978Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3397,
  "status": "active",
  "title": "Closure review \u2014 T17 Tenant asset authoring",
  "unit": "T17",
  "updated_at": "2026-12-15T18:33:18.661978Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:33:22.018270Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a2781f-0a04-7363-8df0-298d9d9a6216 as a new version with the same body (sha256 0622b5bfd115), then publish 01a27afa-efa7-74d1-bcd1-c404428bbae9 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27afb-0a48-7045-b05e-722b943f869e",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27afa-efa7-74d1-bcd1-c404428bbae9",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27afa-efa7-74d1-bcd1-c404428bbae9",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:33:22.018270Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a2781f-0a04-7363-8df0-298d9d9a6216 as a new version with the same body (sha256 0622b5bfd115), then publish 01a27afa-efa7-74d1-bcd1-c404428bbae9 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27afb-0a48-7045-b05e-722b943f869e",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27afa-efa7-74d1-bcd1-c404428bbae9",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27afa-efa7-74d1-bcd1-c404428bbae9",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:33:22.078049Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a2781f-4941-71f3-af51-ee9a8d35034e as a new version with the same body (sha256 fa8b972d2117), then publish 01a27afa-eec1-736d-b36f-a597a8c1ed7f under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27afb-0a83-721c-92e0-1da58ad76c73",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27afa-eec1-736d-b36f-a597a8c1ed7f",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27afa-eec1-736d-b36f-a597a8c1ed7f",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:33:22.078049Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a2781f-4941-71f3-af51-ee9a8d35034e as a new version with the same body (sha256 fa8b972d2117), then publish 01a27afa-eec1-736d-b36f-a597a8c1ed7f under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27afb-0a83-721c-92e0-1da58ad76c73",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27afa-eec1-736d-b36f-a597a8c1ed7f",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27afa-eec1-736d-b36f-a597a8c1ed7f",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:33:22.068863Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a2781f-264e-77e8-abcd-ae33c48f44a8 as a new version with the same body (sha256 0622b5bfd115), then publish 01a27afa-f017-7235-8c70-77d43f0b5c7b under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27afb-0a7b-7c6e-b5a3-ea7df1e9a0b9",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27afa-f017-7235-8c70-77d43f0b5c7b",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27afa-f017-7235-8c70-77d43f0b5c7b",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:33:22.068863Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a2781f-264e-77e8-abcd-ae33c48f44a8 as a new version with the same body (sha256 0622b5bfd115), then publish 01a27afa-f017-7235-8c70-77d43f0b5c7b under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27afb-0a7b-7c6e-b5a3-ea7df1e9a0b9",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27afa-f017-7235-8c70-77d43f0b5c7b",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27afa-f017-7235-8c70-77d43f0b5c7b",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Closure Review \u2014 S14 Independent deployment\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| V4 release receipt for the exact revision | Script checked in; recorded run receipt absent | \u00a77 requires `docs/evidence/RELEASE-<sha>.md`; no such receipt is in the tree |\n| Native harness self-test | Met by a recorded run receipt | `scripts/acceptance.py --self-test` 22/22 at `a2c2b72af4` in `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md` (28/28 at `a1c2463f22`, #2237 P4) |\n| Native acceptance map | Met in the delivered head's CI | `scripts/check-parity.py --require-native` runs in `parity.yml` |\n| Live native acceptance | Script checked in; recorded run receipt absent | `scripts/acceptance.py --sha ... --base-url` needs the deployed host |\n| Workspace suite | Met in the delivered head's CI | the workspace test suite |\n| Browser suite | Met in the delivered head's CI | `apps/web/playwright.config.ts` runs in `web.yml` |\n| Search relevance | Script checked in; recorded run receipt absent | `cargo test -p conveyor-api --test search_eval -- --ignored` |\n| Health and auth surfaces | Script checked in; recorded run receipt absent | the \u00a77 `curl` probes need the deployed host |\n| Andon on the new app | Script checked in; recorded run receipt absent | the \u00a77 action probes need the deployed host |\n| Coexistence | Script checked in; recorded run receipt absent | `kubectl -n conveyor get deploy,svc` and the old-host probe |\n| Rollback drill (15 minutes or less) | Script checked in; recorded run receipt absent | `docs/evidence/S14-rollback-<date>.md` is required; none is in the tree |\n\n## Evidence\n\n- `acceptance/native.toml`, `scripts/acceptance.py` and `.github/workflows/acceptance.yml`; the\n  workflow runs on a schedule and on dispatch, not on the merge gate.\n- `parity/native.tsv` and `scripts/check-parity.py`; `parity.yml` runs the native map in CI.\n- The plan's fixed deployment values: namespace and service `conveyor`, database `conveyor`,\n  `conveyor_migrate` owns the schema, `conveyor_runtime` is `NOSUPERUSER NOBYPASSRLS`, host\n  `conveyor.nonagentic.ai`, port 8930, realm `conveyor`.\n- Statement of Architecture Work and Delivery Contract \u2014 live, board-approved; Phase-G compliance\n  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework\n  packages.\n\n## Open items\n\nNone. The open items recorded at the 2026-12-04 decision were closed by the later receipts: former item 1 (V4 release receipt) is delivered by `docs/evidence/RELEASE-fa3f6da2fb350f00c7049eccaa9f2069f14ff692.md` (8 probes PASS, rollback 165 s, `verify-claims.py --claim REL.1` OK); former item 2 (live probes: native acceptance 9/9 contexts and 7/7 probes, health/auth, full andon lifecycle) by `docs/evidence/receipts/2237/RESL.md`; former item 3 (rollback drill) by `docs/evidence/S14-rollback-2026-11-27.md` (3 minutes, inside the 15-minute ceiling); former item 4 (search relevance) by `docs/evidence/receipts/2237/S14-search-eval.md` (recall@5 1.000 vs 0.725, MRR 0.946 vs 0.725); and former item 5 (acceptance self-test) by `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md` (22/22 at `a2c2b72af4`, re-measured 28/28 at `a1c2463f22`). No open item remains for S14.\n\n## Decision\n\nClose the S14 rework project. The independent-deployment code, harness, native map and deployment\nshapes are present; the live cutover evidence is not claimed and the absent receipts are recorded\nas open items for the release acceptance. The project's rework closure is separate from the go-live\ndecision, which remains the plan's V4 receipt and timed rollback drill.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.\n\n## Evidence added 2026-12-14\n\n- Former open item 5 (acceptance self-test receipt) is delivered: `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md`\n  records the `acceptance-self-test` probe **MEASURED** at `a2c2b72af4` (22/22, exit 0), and #2237 P4\n  re-measures 28/28 at `a1c2463f22`. The workflow's non-gating schedule is recorded, not open.\n- Items 1-4 remain open and are owned by #2237 (S14 live legs: V4 receipt, native/andon/coexistence\n  probes, rollback drill, search-eval run).\n\n## Evidence added 2026-12-15\n\n- Former item 1 (V4 release receipt) delivered: `docs/evidence/v4-release-receipt.json` and\n  `docs/evidence/RELEASE-fa3f6da2fb350f00c7049eccaa9f2069f14ff692.md`; `release-receipt.py check\n  --deployed fa3f6da2fb\u2026` \u2192 8 probes PASS, rollback 165 s; `verify-claims.py --claim REL.1` OK.\n- Former item 2 (live probes) delivered: native acceptance\n  `python3 -I scripts/acceptance.py --sha fa3f6da2fb\u2026 --base-url https://conveyor.nonagentic.ai\n  --skip-commands` \u2192 `PASS \u2014 contexts, probes all proved` (9/9 required contexts, 7/7 probes; the\n  manifest was corrected for the live branch protection), health/auth matrix, the full andon\n  lifecycle (incident `01a277f9-1b6a-7260-8cce-def0592d8cc5`; approvals\n  `01a277fb-3991-7398-88cc-ce4209500797` and `01a27801-b09f-7545-b430-5c746f14b63b`; mitigated\n  `2026-12-15T04:44:36Z`, resolved `04:44:41Z`, postmortem `01a27804-5490-738e-8cc9-889f63f47609`;\n  assert OK) and the measured coexistence state; receipts\n  `docs/evidence/receipts/2237/RESL.md`.\n- Former item 3 (rollback drill) delivered: `docs/evidence/S14-rollback-2026-11-27.md`\n  (`minutes: 3`; 165 s / 2 m 45 s measured in the executed 2026-11-27 drill, inside the\n  15-minute ceiling).\n- Former item 4 (search relevance) delivered: `search_eval --ignored` PASS (B recall@5 1.000 vs\n  A 0.725; MRR 0.946 vs 0.725); receipt `docs/evidence/receipts/2237/S14-search-eval.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:26.892338Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-1cc7-7785-8fcc-4e9993c7f9c0",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2782e-bd6d-73ba-9398-abfaf608fcf8",
      "document_id": "01a2782e-bd6d-73ba-9398-abfaf608fcf8",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2782e-bd6d-73ba-9398-abfaf608fcf8.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04"
    },
    "sha256": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04",
    "size_bytes": 5644
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5644,
  "status": "active",
  "title": "S14 \u2014 Closure review (record completed, 2026-12-04)",
  "unit": null,
  "updated_at": "2026-12-15T18:33:26.892338Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Closure Review \u2014 S14 Independent deployment\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| V4 release receipt for the exact revision | Script checked in; recorded run receipt absent | \u00a77 requires `docs/evidence/RELEASE-<sha>.md`; no such receipt is in the tree |\n| Native harness self-test | Met by a recorded run receipt | `scripts/acceptance.py --self-test` 22/22 at `a2c2b72af4` in `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md` (28/28 at `a1c2463f22`, #2237 P4) |\n| Native acceptance map | Met in the delivered head's CI | `scripts/check-parity.py --require-native` runs in `parity.yml` |\n| Live native acceptance | Script checked in; recorded run receipt absent | `scripts/acceptance.py --sha ... --base-url` needs the deployed host |\n| Workspace suite | Met in the delivered head's CI | the workspace test suite |\n| Browser suite | Met in the delivered head's CI | `apps/web/playwright.config.ts` runs in `web.yml` |\n| Search relevance | Script checked in; recorded run receipt absent | `cargo test -p conveyor-api --test search_eval -- --ignored` |\n| Health and auth surfaces | Script checked in; recorded run receipt absent | the \u00a77 `curl` probes need the deployed host |\n| Andon on the new app | Script checked in; recorded run receipt absent | the \u00a77 action probes need the deployed host |\n| Coexistence | Script checked in; recorded run receipt absent | `kubectl -n conveyor get deploy,svc` and the old-host probe |\n| Rollback drill (15 minutes or less) | Script checked in; recorded run receipt absent | `docs/evidence/S14-rollback-<date>.md` is required; none is in the tree |\n\n## Evidence\n\n- `acceptance/native.toml`, `scripts/acceptance.py` and `.github/workflows/acceptance.yml`; the\n  workflow runs on a schedule and on dispatch, not on the merge gate.\n- `parity/native.tsv` and `scripts/check-parity.py`; `parity.yml` runs the native map in CI.\n- The plan's fixed deployment values: namespace and service `conveyor`, database `conveyor`,\n  `conveyor_migrate` owns the schema, `conveyor_runtime` is `NOSUPERUSER NOBYPASSRLS`, host\n  `conveyor.nonagentic.ai`, port 8930, realm `conveyor`.\n- Statement of Architecture Work and Delivery Contract \u2014 live, board-approved; Phase-G compliance\n  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework\n  packages.\n\n## Open items\n\nNone. The open items recorded at the 2026-12-04 decision were closed by the later receipts: former item 1 (V4 release receipt) is delivered by `docs/evidence/RELEASE-fa3f6da2fb350f00c7049eccaa9f2069f14ff692.md` (8 probes PASS, rollback 165 s, `verify-claims.py --claim REL.1` OK); former item 2 (live probes: native acceptance 9/9 contexts and 7/7 probes, health/auth, full andon lifecycle) by `docs/evidence/receipts/2237/RESL.md`; former item 3 (rollback drill) by `docs/evidence/S14-rollback-2026-11-27.md` (3 minutes, inside the 15-minute ceiling); former item 4 (search relevance) by `docs/evidence/receipts/2237/S14-search-eval.md` (recall@5 1.000 vs 0.725, MRR 0.946 vs 0.725); and former item 5 (acceptance self-test) by `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md` (22/22 at `a2c2b72af4`, re-measured 28/28 at `a1c2463f22`). No open item remains for S14.\n\n## Decision\n\nClose the S14 rework project. The independent-deployment code, harness, native map and deployment\nshapes are present; the live cutover evidence is not claimed and the absent receipts are recorded\nas open items for the release acceptance. The project's rework closure is separate from the go-live\ndecision, which remains the plan's V4 receipt and timed rollback drill.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.\n\n## Evidence added 2026-12-14\n\n- Former open item 5 (acceptance self-test receipt) is delivered: `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md`\n  records the `acceptance-self-test` probe **MEASURED** at `a2c2b72af4` (22/22, exit 0), and #2237 P4\n  re-measures 28/28 at `a1c2463f22`. The workflow's non-gating schedule is recorded, not open.\n- Items 1-4 remain open and are owned by #2237 (S14 live legs: V4 receipt, native/andon/coexistence\n  probes, rollback drill, search-eval run).\n\n## Evidence added 2026-12-15\n\n- Former item 1 (V4 release receipt) delivered: `docs/evidence/v4-release-receipt.json` and\n  `docs/evidence/RELEASE-fa3f6da2fb350f00c7049eccaa9f2069f14ff692.md`; `release-receipt.py check\n  --deployed fa3f6da2fb\u2026` \u2192 8 probes PASS, rollback 165 s; `verify-claims.py --claim REL.1` OK.\n- Former item 2 (live probes) delivered: native acceptance\n  `python3 -I scripts/acceptance.py --sha fa3f6da2fb\u2026 --base-url https://conveyor.nonagentic.ai\n  --skip-commands` \u2192 `PASS \u2014 contexts, probes all proved` (9/9 required contexts, 7/7 probes; the\n  manifest was corrected for the live branch protection), health/auth matrix, the full andon\n  lifecycle (incident `01a277f9-1b6a-7260-8cce-def0592d8cc5`; approvals\n  `01a277fb-3991-7398-88cc-ce4209500797` and `01a27801-b09f-7545-b430-5c746f14b63b`; mitigated\n  `2026-12-15T04:44:36Z`, resolved `04:44:41Z`, postmortem `01a27804-5490-738e-8cc9-889f63f47609`;\n  assert OK) and the measured coexistence state; receipts\n  `docs/evidence/receipts/2237/RESL.md`.\n- Former item 3 (rollback drill) delivered: `docs/evidence/S14-rollback-2026-11-27.md`\n  (`minutes: 3`; 165 s / 2 m 45 s measured in the executed 2026-11-27 drill, inside the\n  15-minute ceiling).\n- Former item 4 (search relevance) delivered: `search_eval --ignored` PASS (B recall@5 1.000 vs\n  A 0.725; MRR 0.946 vs 0.725); receipt `docs/evidence/receipts/2237/S14-search-eval.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:26.892338Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-1cc7-7785-8fcc-4e9993c7f9c0",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2782e-bd6d-73ba-9398-abfaf608fcf8",
      "document_id": "01a2782e-bd6d-73ba-9398-abfaf608fcf8",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2782e-bd6d-73ba-9398-abfaf608fcf8.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04"
    },
    "sha256": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04",
    "size_bytes": 5644
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5644,
  "status": "active",
  "title": "S14 \u2014 Closure review (record completed, 2026-12-04)",
  "unit": null,
  "updated_at": "2026-12-15T18:33:26.892338Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "---\ndocument: T19F/closure-review\nversion: 3\nstatus: published\nproject: T19F\ncategory: closure-review\nowner: programme-manager\nreviewer: Architecture Board\nreview_date: 2026-12-01\nartifact_kind: closure-review\nphase: G\nplateau: capability\n---\n\n# T19F \u2014 Forum bindings: closure review\n\nWhether the project delivered its acceptance, on its evidence, and the decision that follows.\n\n## Outcome vs acceptance\n\n| Acceptance criterion | Evidence | Result |\n|---|---|---|\n| Every P-scenario in `docs/plans/T19F-meeting-bindings.md` \u00a7P1\u2013P5 passes | the construction table in `docs/plans/T19F/evidence.md`; tests at `eb0deb61` | pass |\n| The repo gate is green at the exact head | PR #700's `preflight` and the merge-group `ci`; merge commit `eb0deb61` | pass |\n| Migration 0073 is in the ledger and live | live `_sqlx_migrations` max 73, 72 rows (`docs/evidence/t19f/seed-readback.txt`) | pass |\n| The registry, parity and OpenAPI lock agree | 587 actions; `registry`, `parity_http_mcp`, `--check-lock` at `eb0deb61` | pass |\n| The design pack agrees | `check-data`, `check-coverage`, `check-docs`, `check-v2`, `check-console`, `build-docs --check` | pass |\n| T19F is a live programme row with its board and B7 link | seed created 1 project + 1 board; `programmes.refresh` skipped 52; project `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` | pass |\n| **The live gate**: the v1 pin, the board sitting decided `via='meeting'`, and the cadence materialised once | `scripts/t19f-live-gate-check.py --check` \u2014 13/13 assertions PASS (`docs/evidence/t19f/live-gate-check.txt`) | pass |\n| **The policy v2 publish** through the reviewed authoring route | human gate `01a211d8-001f-7296-bbc1-ccb13835a3ef` decided by FR Test (`decided_by_kind='human'`, `via.channel='web'`); `authoring.review` + `authoring.publish` wrote v2 `01a211da-c391-7867-86dd-d22f9cfed5d5`; the v1 meeting still resolves v1 (`gate/05b-human-decision.md`, `gate/07-authoring-publish.md`) | pass |\n| T19F's seven mandatory TOGAF artefacts are approved rows | `scripts/governance-chain.py --project T19F --check` \u2014 7/7 approved, 24/24 checks pass | pass |\n| T19F has live architecture contracts, requester \u2260 approver | SoAW `01a210bd-ba25-78c1-a363-3eea5aa71335`, delivery contract `01a210bd-f408-778a-b67e-9b6cf36ca62a`, both board-decided | pass |\n| Each live contract has a Phase-G compliance review | two `architecture.reviews_record` rows, level `conformant`, read back from the published `architecture.json` | pass |\n| B7 has a measurement baseline and an owner, and this unit does not overwrite it | baseline read back unchanged (`gov/benefit-b7-baseline.md`) | pass |\n| The TOGAF `architecture-artifact` standard is evidenced, not partial | published output `01a210be-6a72-77d4-ae4f-9ab9fa3c7f2a` with Metadata / Entries / Links / Document | pass |\n| The strict conformance publish | red on pre-existing programme-wide debt (T5/T6/T8/T15/T17 P0s; S18/S21/SPEC-V2 ledger rows) and on T19F's declared active-in-planned-tranche P1; the first publish was report-only with the exact findings (`docs/evidence/t19f/publish-final.log`). The strict remediation and the strict publish are the follow-on conformance unit; this review does not claim them | **open (disclosed)** |\n| One PR `Closes #684` merged | PR #711, merge commit `9ace4e81`; the human-review completion and the record refresh land on the close-out PR (#722) | pass |\n\n## Evidence\n\n- The live gate: `scripts/t19f-live-gate-check.py --check` \u2014 13 PASS, 0 FAIL. The human gate\n  `01a211d8-001f-7296-bbc1-ccb13835a3ef` was decided by FR Test (`decided_by_kind='human'`,\n  `via.channel='web'`); `authoring.publish` wrote meeting_type v2\n  `01a211da-c391-7867-86dd-d22f9cfed5d5`; the v1-pinned meeting still resolves v1\n  (`docs/evidence/t19f/gate/05b-human-decision.md`, `07-authoring-publish.md`,\n  `live-gate-check.txt`).\n- The governance chain: `scripts/governance-chain.py --project T19F --check` \u2014 24/24 (seven\n  approved artefacts, two live contracts with a requester distinct from the approver, B7 read back\n  and not overwritten, one Phase-G compliance review per contract, the published\n  `architecture-artifact` document).\n- The construction record: merges `bf0d9590` (PR #686), `eb0deb61` (PR #700), `9ace4e81` (PR\n  #711), `ac115c81` (PR #715); `docs/plans/T19F/evidence.md` and `docs/evidence/t19f/`.\n- The programme record: the live row (project `01a210ba-b6cb-76cc-82a3-a2b45cfb498f`, its board,\n  B7) and the published pack.\n\n## Open items\n\nNone. The strict conformance publish disclosed as open in the acceptance table is delivered: #726 ran the strict publish and the strict audit is OK at 2026-11-25T09:52Z, merged in PR #731 `cf82a8fe` (Record, 2026-12-14, #2592), so the follow-on conformance unit no longer carries an open item for T19F. The deferred project closure is also recorded live: project `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` reads `status: closed`, B7 was re-measured from baseline 0.0 to 1.0 (`01a2426b-4fcb-7bfc-ac2c-7378bf1e14c2`, 2026-12-04), and the tranche 2\u21924 authorisation chain is recorded (Record, 2026-12-15, #2237). No open item remains.\n\n## Decision\n\nAcceptance is met on every row except the strict conformance publish, which is disclosed above and belongs to the follow-on conformance unit (the product's own strict gate is red on programme-wide debt that predates T19F, not on T19F's evidence). The human review was the product's designed gate: the admin CLI records `service` and `authoring.review` refuses a machine-only review, so FR Test \u2014 the tenant's human `app_user` seat, never the owner's personal account \u2014 decided a fresh gate in the signed-in console. **Project closure is deferred to the tranche-6 review**:\nT19F computes to tranche 6 from T19 (4) and T17 (5), and a project closed inside a planned tranche\nmanufactures a `project_in_unauthorised_tranche` P0. T19F therefore stays `active` until the\ntranche-6 review records the closure, exactly as the plan's closure note declares.\n\n## Record\n\n- Recorded 2026-12-14, #2592: the strict conformance publish is delivered \u2014 #726 ran the strict\n  publish and the strict audit is OK at 2026-11-25T09:52Z; PR #731 `cf82a8fe`.\n- Recorded 2026-12-15, #2237: the tranche-6 closure and B7 realisation are recorded live \u2014 T19F\n  `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` reads `status: closed`; B7\n  `01a20c80-c0c3-7788-9cc2-bb18a102a2f7` baseline 0.0 \u2192 post measurement 1.0\n  (`01a2426b-4fcb-7bfc-ac2c-7378bf1e14c2`, 2026-12-04); the tranche 2\u21924 chain is recorded \u2014\n  tranches 2/3/4 authorised 2026-11-21/22/28 by reviews\n  `01a1ffa9-c06f-7921-9d6b-611d871ce6cc`, `01a20227-ca12-708d-b844-8ad4c08076bb`,\n  `01a22231-474d-7ce9-bc57-8bb7c99c2dbb`. Read-back:\n  `docs/evidence/receipts/2237/programme-live-readback.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:26.927788Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-1ce9-7235-9a94-092cc09b302b",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2781f-65ad-7500-90ac-060234fba542",
      "document_id": "01a2781f-65ad-7500-90ac-060234fba542",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2781f-65ad-7500-90ac-060234fba542.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a"
    },
    "sha256": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a",
    "size_bytes": 6755,
    "unit": "T19F"
  },
  "parent_document_id": null,
  "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 6755,
  "status": "active",
  "title": "Closure review \u2014 T19F Forum bindings",
  "unit": "T19F",
  "updated_at": "2026-12-15T18:33:26.927788Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "---\ndocument: T19F/closure-review\nversion: 3\nstatus: published\nproject: T19F\ncategory: closure-review\nowner: programme-manager\nreviewer: Architecture Board\nreview_date: 2026-12-01\nartifact_kind: closure-review\nphase: G\nplateau: capability\n---\n\n# T19F \u2014 Forum bindings: closure review\n\nWhether the project delivered its acceptance, on its evidence, and the decision that follows.\n\n## Outcome vs acceptance\n\n| Acceptance criterion | Evidence | Result |\n|---|---|---|\n| Every P-scenario in `docs/plans/T19F-meeting-bindings.md` \u00a7P1\u2013P5 passes | the construction table in `docs/plans/T19F/evidence.md`; tests at `eb0deb61` | pass |\n| The repo gate is green at the exact head | PR #700's `preflight` and the merge-group `ci`; merge commit `eb0deb61` | pass |\n| Migration 0073 is in the ledger and live | live `_sqlx_migrations` max 73, 72 rows (`docs/evidence/t19f/seed-readback.txt`) | pass |\n| The registry, parity and OpenAPI lock agree | 587 actions; `registry`, `parity_http_mcp`, `--check-lock` at `eb0deb61` | pass |\n| The design pack agrees | `check-data`, `check-coverage`, `check-docs`, `check-v2`, `check-console`, `build-docs --check` | pass |\n| T19F is a live programme row with its board and B7 link | seed created 1 project + 1 board; `programmes.refresh` skipped 52; project `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` | pass |\n| **The live gate**: the v1 pin, the board sitting decided `via='meeting'`, and the cadence materialised once | `scripts/t19f-live-gate-check.py --check` \u2014 13/13 assertions PASS (`docs/evidence/t19f/live-gate-check.txt`) | pass |\n| **The policy v2 publish** through the reviewed authoring route | human gate `01a211d8-001f-7296-bbc1-ccb13835a3ef` decided by FR Test (`decided_by_kind='human'`, `via.channel='web'`); `authoring.review` + `authoring.publish` wrote v2 `01a211da-c391-7867-86dd-d22f9cfed5d5`; the v1 meeting still resolves v1 (`gate/05b-human-decision.md`, `gate/07-authoring-publish.md`) | pass |\n| T19F's seven mandatory TOGAF artefacts are approved rows | `scripts/governance-chain.py --project T19F --check` \u2014 7/7 approved, 24/24 checks pass | pass |\n| T19F has live architecture contracts, requester \u2260 approver | SoAW `01a210bd-ba25-78c1-a363-3eea5aa71335`, delivery contract `01a210bd-f408-778a-b67e-9b6cf36ca62a`, both board-decided | pass |\n| Each live contract has a Phase-G compliance review | two `architecture.reviews_record` rows, level `conformant`, read back from the published `architecture.json` | pass |\n| B7 has a measurement baseline and an owner, and this unit does not overwrite it | baseline read back unchanged (`gov/benefit-b7-baseline.md`) | pass |\n| The TOGAF `architecture-artifact` standard is evidenced, not partial | published output `01a210be-6a72-77d4-ae4f-9ab9fa3c7f2a` with Metadata / Entries / Links / Document | pass |\n| The strict conformance publish | red on pre-existing programme-wide debt (T5/T6/T8/T15/T17 P0s; S18/S21/SPEC-V2 ledger rows) and on T19F's declared active-in-planned-tranche P1; the first publish was report-only with the exact findings (`docs/evidence/t19f/publish-final.log`). The strict remediation and the strict publish are the follow-on conformance unit; this review does not claim them | **open (disclosed)** |\n| One PR `Closes #684` merged | PR #711, merge commit `9ace4e81`; the human-review completion and the record refresh land on the close-out PR (#722) | pass |\n\n## Evidence\n\n- The live gate: `scripts/t19f-live-gate-check.py --check` \u2014 13 PASS, 0 FAIL. The human gate\n  `01a211d8-001f-7296-bbc1-ccb13835a3ef` was decided by FR Test (`decided_by_kind='human'`,\n  `via.channel='web'`); `authoring.publish` wrote meeting_type v2\n  `01a211da-c391-7867-86dd-d22f9cfed5d5`; the v1-pinned meeting still resolves v1\n  (`docs/evidence/t19f/gate/05b-human-decision.md`, `07-authoring-publish.md`,\n  `live-gate-check.txt`).\n- The governance chain: `scripts/governance-chain.py --project T19F --check` \u2014 24/24 (seven\n  approved artefacts, two live contracts with a requester distinct from the approver, B7 read back\n  and not overwritten, one Phase-G compliance review per contract, the published\n  `architecture-artifact` document).\n- The construction record: merges `bf0d9590` (PR #686), `eb0deb61` (PR #700), `9ace4e81` (PR\n  #711), `ac115c81` (PR #715); `docs/plans/T19F/evidence.md` and `docs/evidence/t19f/`.\n- The programme record: the live row (project `01a210ba-b6cb-76cc-82a3-a2b45cfb498f`, its board,\n  B7) and the published pack.\n\n## Open items\n\nNone. The strict conformance publish disclosed as open in the acceptance table is delivered: #726 ran the strict publish and the strict audit is OK at 2026-11-25T09:52Z, merged in PR #731 `cf82a8fe` (Record, 2026-12-14, #2592), so the follow-on conformance unit no longer carries an open item for T19F. The deferred project closure is also recorded live: project `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` reads `status: closed`, B7 was re-measured from baseline 0.0 to 1.0 (`01a2426b-4fcb-7bfc-ac2c-7378bf1e14c2`, 2026-12-04), and the tranche 2\u21924 authorisation chain is recorded (Record, 2026-12-15, #2237). No open item remains.\n\n## Decision\n\nAcceptance is met on every row except the strict conformance publish, which is disclosed above and belongs to the follow-on conformance unit (the product's own strict gate is red on programme-wide debt that predates T19F, not on T19F's evidence). The human review was the product's designed gate: the admin CLI records `service` and `authoring.review` refuses a machine-only review, so FR Test \u2014 the tenant's human `app_user` seat, never the owner's personal account \u2014 decided a fresh gate in the signed-in console. **Project closure is deferred to the tranche-6 review**:\nT19F computes to tranche 6 from T19 (4) and T17 (5), and a project closed inside a planned tranche\nmanufactures a `project_in_unauthorised_tranche` P0. T19F therefore stays `active` until the\ntranche-6 review records the closure, exactly as the plan's closure note declares.\n\n## Record\n\n- Recorded 2026-12-14, #2592: the strict conformance publish is delivered \u2014 #726 ran the strict\n  publish and the strict audit is OK at 2026-11-25T09:52Z; PR #731 `cf82a8fe`.\n- Recorded 2026-12-15, #2237: the tranche-6 closure and B7 realisation are recorded live \u2014 T19F\n  `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` reads `status: closed`; B7\n  `01a20c80-c0c3-7788-9cc2-bb18a102a2f7` baseline 0.0 \u2192 post measurement 1.0\n  (`01a2426b-4fcb-7bfc-ac2c-7378bf1e14c2`, 2026-12-04); the tranche 2\u21924 chain is recorded \u2014\n  tranches 2/3/4 authorised 2026-11-21/22/28 by reviews\n  `01a1ffa9-c06f-7921-9d6b-611d871ce6cc`, `01a20227-ca12-708d-b844-8ad4c08076bb`,\n  `01a22231-474d-7ce9-bc57-8bb7c99c2dbb`. Read-back:\n  `docs/evidence/receipts/2237/programme-live-readback.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:26.927788Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-1ce9-7235-9a94-092cc09b302b",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2781f-65ad-7500-90ac-060234fba542",
      "document_id": "01a2781f-65ad-7500-90ac-060234fba542",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2781f-65ad-7500-90ac-060234fba542.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a"
    },
    "sha256": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a",
    "size_bytes": 6755,
    "unit": "T19F"
  },
  "parent_document_id": null,
  "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 6755,
  "status": "active",
  "title": "Closure review \u2014 T19F Forum bindings",
  "unit": "T19F",
  "updated_at": "2026-12-15T18:33:26.927788Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Closure Review \u2014 S14 Independent deployment\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| V4 release receipt for the exact revision | Script checked in; recorded run receipt absent | \u00a77 requires `docs/evidence/RELEASE-<sha>.md`; no such receipt is in the tree |\n| Native harness self-test | Met by a recorded run receipt | `scripts/acceptance.py --self-test` 22/22 at `a2c2b72af4` in `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md` (28/28 at `a1c2463f22`, #2237 P4) |\n| Native acceptance map | Met in the delivered head's CI | `scripts/check-parity.py --require-native` runs in `parity.yml` |\n| Live native acceptance | Script checked in; recorded run receipt absent | `scripts/acceptance.py --sha ... --base-url` needs the deployed host |\n| Workspace suite | Met in the delivered head's CI | the workspace test suite |\n| Browser suite | Met in the delivered head's CI | `apps/web/playwright.config.ts` runs in `web.yml` |\n| Search relevance | Script checked in; recorded run receipt absent | `cargo test -p conveyor-api --test search_eval -- --ignored` |\n| Health and auth surfaces | Script checked in; recorded run receipt absent | the \u00a77 `curl` probes need the deployed host |\n| Andon on the new app | Script checked in; recorded run receipt absent | the \u00a77 action probes need the deployed host |\n| Coexistence | Script checked in; recorded run receipt absent | `kubectl -n conveyor get deploy,svc` and the old-host probe |\n| Rollback drill (15 minutes or less) | Script checked in; recorded run receipt absent | `docs/evidence/S14-rollback-<date>.md` is required; none is in the tree |\n\n## Evidence\n\n- `acceptance/native.toml`, `scripts/acceptance.py` and `.github/workflows/acceptance.yml`; the\n  workflow runs on a schedule and on dispatch, not on the merge gate.\n- `parity/native.tsv` and `scripts/check-parity.py`; `parity.yml` runs the native map in CI.\n- The plan's fixed deployment values: namespace and service `conveyor`, database `conveyor`,\n  `conveyor_migrate` owns the schema, `conveyor_runtime` is `NOSUPERUSER NOBYPASSRLS`, host\n  `conveyor.nonagentic.ai`, port 8930, realm `conveyor`.\n- Statement of Architecture Work and Delivery Contract \u2014 live, board-approved; Phase-G compliance\n  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework\n  packages.\n\n## Open items\n\nNone. The open items recorded at the 2026-12-04 decision were closed by the later receipts: former item 1 (V4 release receipt) is delivered by `docs/evidence/RELEASE-fa3f6da2fb350f00c7049eccaa9f2069f14ff692.md` (8 probes PASS, rollback 165 s, `verify-claims.py --claim REL.1` OK); former item 2 (live probes: native acceptance 9/9 contexts and 7/7 probes, health/auth, full andon lifecycle) by `docs/evidence/receipts/2237/RESL.md`; former item 3 (rollback drill) by `docs/evidence/S14-rollback-2026-11-27.md` (3 minutes, inside the 15-minute ceiling); former item 4 (search relevance) by `docs/evidence/receipts/2237/S14-search-eval.md` (recall@5 1.000 vs 0.725, MRR 0.946 vs 0.725); and former item 5 (acceptance self-test) by `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md` (22/22 at `a2c2b72af4`, re-measured 28/28 at `a1c2463f22`). No open item remains for S14.\n\n## Decision\n\nClose the S14 rework project. The independent-deployment code, harness, native map and deployment\nshapes are present; the live cutover evidence is not claimed and the absent receipts are recorded\nas open items for the release acceptance. The project's rework closure is separate from the go-live\ndecision, which remains the plan's V4 receipt and timed rollback drill.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.\n\n## Evidence added 2026-12-14\n\n- Former open item 5 (acceptance self-test receipt) is delivered: `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md`\n  records the `acceptance-self-test` probe **MEASURED** at `a2c2b72af4` (22/22, exit 0), and #2237 P4\n  re-measures 28/28 at `a1c2463f22`. The workflow's non-gating schedule is recorded, not open.\n- Items 1-4 remain open and are owned by #2237 (S14 live legs: V4 receipt, native/andon/coexistence\n  probes, rollback drill, search-eval run).\n\n## Evidence added 2026-12-15\n\n- Former item 1 (V4 release receipt) delivered: `docs/evidence/v4-release-receipt.json` and\n  `docs/evidence/RELEASE-fa3f6da2fb350f00c7049eccaa9f2069f14ff692.md`; `release-receipt.py check\n  --deployed fa3f6da2fb\u2026` \u2192 8 probes PASS, rollback 165 s; `verify-claims.py --claim REL.1` OK.\n- Former item 2 (live probes) delivered: native acceptance\n  `python3 -I scripts/acceptance.py --sha fa3f6da2fb\u2026 --base-url https://conveyor.nonagentic.ai\n  --skip-commands` \u2192 `PASS \u2014 contexts, probes all proved` (9/9 required contexts, 7/7 probes; the\n  manifest was corrected for the live branch protection), health/auth matrix, the full andon\n  lifecycle (incident `01a277f9-1b6a-7260-8cce-def0592d8cc5`; approvals\n  `01a277fb-3991-7398-88cc-ce4209500797` and `01a27801-b09f-7545-b430-5c746f14b63b`; mitigated\n  `2026-12-15T04:44:36Z`, resolved `04:44:41Z`, postmortem `01a27804-5490-738e-8cc9-889f63f47609`;\n  assert OK) and the measured coexistence state; receipts\n  `docs/evidence/receipts/2237/RESL.md`.\n- Former item 3 (rollback drill) delivered: `docs/evidence/S14-rollback-2026-11-27.md`\n  (`minutes: 3`; 165 s / 2 m 45 s measured in the executed 2026-11-27 drill, inside the\n  15-minute ceiling).\n- Former item 4 (search relevance) delivered: `search_eval --ignored` PASS (B recall@5 1.000 vs\n  A 0.725; MRR 0.946 vs 0.725); receipt `docs/evidence/receipts/2237/S14-search-eval.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:26.895333Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-1cca-764c-bf65-ddcf29886147",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2782f-0a83-7303-bf73-d9e4895c7b31",
      "document_id": "01a2782f-0a83-7303-bf73-d9e4895c7b31",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2782f-0a83-7303-bf73-d9e4895c7b31.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04"
    },
    "sha256": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04",
    "size_bytes": 5644
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5644,
  "status": "active",
  "title": "S14 \u2014 Closure review (record completed, 2026-12-04)",
  "unit": null,
  "updated_at": "2026-12-15T18:33:26.895333Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Closure Review \u2014 S14 Independent deployment\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| V4 release receipt for the exact revision | Script checked in; recorded run receipt absent | \u00a77 requires `docs/evidence/RELEASE-<sha>.md`; no such receipt is in the tree |\n| Native harness self-test | Met by a recorded run receipt | `scripts/acceptance.py --self-test` 22/22 at `a2c2b72af4` in `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md` (28/28 at `a1c2463f22`, #2237 P4) |\n| Native acceptance map | Met in the delivered head's CI | `scripts/check-parity.py --require-native` runs in `parity.yml` |\n| Live native acceptance | Script checked in; recorded run receipt absent | `scripts/acceptance.py --sha ... --base-url` needs the deployed host |\n| Workspace suite | Met in the delivered head's CI | the workspace test suite |\n| Browser suite | Met in the delivered head's CI | `apps/web/playwright.config.ts` runs in `web.yml` |\n| Search relevance | Script checked in; recorded run receipt absent | `cargo test -p conveyor-api --test search_eval -- --ignored` |\n| Health and auth surfaces | Script checked in; recorded run receipt absent | the \u00a77 `curl` probes need the deployed host |\n| Andon on the new app | Script checked in; recorded run receipt absent | the \u00a77 action probes need the deployed host |\n| Coexistence | Script checked in; recorded run receipt absent | `kubectl -n conveyor get deploy,svc` and the old-host probe |\n| Rollback drill (15 minutes or less) | Script checked in; recorded run receipt absent | `docs/evidence/S14-rollback-<date>.md` is required; none is in the tree |\n\n## Evidence\n\n- `acceptance/native.toml`, `scripts/acceptance.py` and `.github/workflows/acceptance.yml`; the\n  workflow runs on a schedule and on dispatch, not on the merge gate.\n- `parity/native.tsv` and `scripts/check-parity.py`; `parity.yml` runs the native map in CI.\n- The plan's fixed deployment values: namespace and service `conveyor`, database `conveyor`,\n  `conveyor_migrate` owns the schema, `conveyor_runtime` is `NOSUPERUSER NOBYPASSRLS`, host\n  `conveyor.nonagentic.ai`, port 8930, realm `conveyor`.\n- Statement of Architecture Work and Delivery Contract \u2014 live, board-approved; Phase-G compliance\n  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework\n  packages.\n\n## Open items\n\nNone. The open items recorded at the 2026-12-04 decision were closed by the later receipts: former item 1 (V4 release receipt) is delivered by `docs/evidence/RELEASE-fa3f6da2fb350f00c7049eccaa9f2069f14ff692.md` (8 probes PASS, rollback 165 s, `verify-claims.py --claim REL.1` OK); former item 2 (live probes: native acceptance 9/9 contexts and 7/7 probes, health/auth, full andon lifecycle) by `docs/evidence/receipts/2237/RESL.md`; former item 3 (rollback drill) by `docs/evidence/S14-rollback-2026-11-27.md` (3 minutes, inside the 15-minute ceiling); former item 4 (search relevance) by `docs/evidence/receipts/2237/S14-search-eval.md` (recall@5 1.000 vs 0.725, MRR 0.946 vs 0.725); and former item 5 (acceptance self-test) by `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md` (22/22 at `a2c2b72af4`, re-measured 28/28 at `a1c2463f22`). No open item remains for S14.\n\n## Decision\n\nClose the S14 rework project. The independent-deployment code, harness, native map and deployment\nshapes are present; the live cutover evidence is not claimed and the absent receipts are recorded\nas open items for the release acceptance. The project's rework closure is separate from the go-live\ndecision, which remains the plan's V4 receipt and timed rollback drill.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.\n\n## Evidence added 2026-12-14\n\n- Former open item 5 (acceptance self-test receipt) is delivered: `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md`\n  records the `acceptance-self-test` probe **MEASURED** at `a2c2b72af4` (22/22, exit 0), and #2237 P4\n  re-measures 28/28 at `a1c2463f22`. The workflow's non-gating schedule is recorded, not open.\n- Items 1-4 remain open and are owned by #2237 (S14 live legs: V4 receipt, native/andon/coexistence\n  probes, rollback drill, search-eval run).\n\n## Evidence added 2026-12-15\n\n- Former item 1 (V4 release receipt) delivered: `docs/evidence/v4-release-receipt.json` and\n  `docs/evidence/RELEASE-fa3f6da2fb350f00c7049eccaa9f2069f14ff692.md`; `release-receipt.py check\n  --deployed fa3f6da2fb\u2026` \u2192 8 probes PASS, rollback 165 s; `verify-claims.py --claim REL.1` OK.\n- Former item 2 (live probes) delivered: native acceptance\n  `python3 -I scripts/acceptance.py --sha fa3f6da2fb\u2026 --base-url https://conveyor.nonagentic.ai\n  --skip-commands` \u2192 `PASS \u2014 contexts, probes all proved` (9/9 required contexts, 7/7 probes; the\n  manifest was corrected for the live branch protection), health/auth matrix, the full andon\n  lifecycle (incident `01a277f9-1b6a-7260-8cce-def0592d8cc5`; approvals\n  `01a277fb-3991-7398-88cc-ce4209500797` and `01a27801-b09f-7545-b430-5c746f14b63b`; mitigated\n  `2026-12-15T04:44:36Z`, resolved `04:44:41Z`, postmortem `01a27804-5490-738e-8cc9-889f63f47609`;\n  assert OK) and the measured coexistence state; receipts\n  `docs/evidence/receipts/2237/RESL.md`.\n- Former item 3 (rollback drill) delivered: `docs/evidence/S14-rollback-2026-11-27.md`\n  (`minutes: 3`; 165 s / 2 m 45 s measured in the executed 2026-11-27 drill, inside the\n  15-minute ceiling).\n- Former item 4 (search relevance) delivered: `search_eval --ignored` PASS (B recall@5 1.000 vs\n  A 0.725; MRR 0.946 vs 0.725); receipt `docs/evidence/receipts/2237/S14-search-eval.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:26.895333Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-1cca-764c-bf65-ddcf29886147",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2782f-0a83-7303-bf73-d9e4895c7b31",
      "document_id": "01a2782f-0a83-7303-bf73-d9e4895c7b31",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2782f-0a83-7303-bf73-d9e4895c7b31.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04"
    },
    "sha256": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04",
    "size_bytes": 5644
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5644,
  "status": "active",
  "title": "S14 \u2014 Closure review (record completed, 2026-12-04)",
  "unit": null,
  "updated_at": "2026-12-15T18:33:26.895333Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Closure Review \u2014 S14 Independent deployment\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| V4 release receipt for the exact revision | Script checked in; recorded run receipt absent | \u00a77 requires `docs/evidence/RELEASE-<sha>.md`; no such receipt is in the tree |\n| Native harness self-test | Met by a recorded run receipt | `scripts/acceptance.py --self-test` 22/22 at `a2c2b72af4` in `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md` (28/28 at `a1c2463f22`, #2237 P4) |\n| Native acceptance map | Met in the delivered head's CI | `scripts/check-parity.py --require-native` runs in `parity.yml` |\n| Live native acceptance | Script checked in; recorded run receipt absent | `scripts/acceptance.py --sha ... --base-url` needs the deployed host |\n| Workspace suite | Met in the delivered head's CI | the workspace test suite |\n| Browser suite | Met in the delivered head's CI | `apps/web/playwright.config.ts` runs in `web.yml` |\n| Search relevance | Script checked in; recorded run receipt absent | `cargo test -p conveyor-api --test search_eval -- --ignored` |\n| Health and auth surfaces | Script checked in; recorded run receipt absent | the \u00a77 `curl` probes need the deployed host |\n| Andon on the new app | Script checked in; recorded run receipt absent | the \u00a77 action probes need the deployed host |\n| Coexistence | Script checked in; recorded run receipt absent | `kubectl -n conveyor get deploy,svc` and the old-host probe |\n| Rollback drill (15 minutes or less) | Script checked in; recorded run receipt absent | `docs/evidence/S14-rollback-<date>.md` is required; none is in the tree |\n\n## Evidence\n\n- `acceptance/native.toml`, `scripts/acceptance.py` and `.github/workflows/acceptance.yml`; the\n  workflow runs on a schedule and on dispatch, not on the merge gate.\n- `parity/native.tsv` and `scripts/check-parity.py`; `parity.yml` runs the native map in CI.\n- The plan's fixed deployment values: namespace and service `conveyor`, database `conveyor`,\n  `conveyor_migrate` owns the schema, `conveyor_runtime` is `NOSUPERUSER NOBYPASSRLS`, host\n  `conveyor.nonagentic.ai`, port 8930, realm `conveyor`.\n- Statement of Architecture Work and Delivery Contract \u2014 live, board-approved; Phase-G compliance\n  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework\n  packages.\n\n## Open items\n\nNone. The open items recorded at the 2026-12-04 decision were closed by the later receipts: former item 1 (V4 release receipt) is delivered by `docs/evidence/RELEASE-fa3f6da2fb350f00c7049eccaa9f2069f14ff692.md` (8 probes PASS, rollback 165 s, `verify-claims.py --claim REL.1` OK); former item 2 (live probes: native acceptance 9/9 contexts and 7/7 probes, health/auth, full andon lifecycle) by `docs/evidence/receipts/2237/RESL.md`; former item 3 (rollback drill) by `docs/evidence/S14-rollback-2026-11-27.md` (3 minutes, inside the 15-minute ceiling); former item 4 (search relevance) by `docs/evidence/receipts/2237/S14-search-eval.md` (recall@5 1.000 vs 0.725, MRR 0.946 vs 0.725); and former item 5 (acceptance self-test) by `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md` (22/22 at `a2c2b72af4`, re-measured 28/28 at `a1c2463f22`). No open item remains for S14.\n\n## Decision\n\nClose the S14 rework project. The independent-deployment code, harness, native map and deployment\nshapes are present; the live cutover evidence is not claimed and the absent receipts are recorded\nas open items for the release acceptance. The project's rework closure is separate from the go-live\ndecision, which remains the plan's V4 receipt and timed rollback drill.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.\n\n## Evidence added 2026-12-14\n\n- Former open item 5 (acceptance self-test receipt) is delivered: `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md`\n  records the `acceptance-self-test` probe **MEASURED** at `a2c2b72af4` (22/22, exit 0), and #2237 P4\n  re-measures 28/28 at `a1c2463f22`. The workflow's non-gating schedule is recorded, not open.\n- Items 1-4 remain open and are owned by #2237 (S14 live legs: V4 receipt, native/andon/coexistence\n  probes, rollback drill, search-eval run).\n\n## Evidence added 2026-12-15\n\n- Former item 1 (V4 release receipt) delivered: `docs/evidence/v4-release-receipt.json` and\n  `docs/evidence/RELEASE-fa3f6da2fb350f00c7049eccaa9f2069f14ff692.md`; `release-receipt.py check\n  --deployed fa3f6da2fb\u2026` \u2192 8 probes PASS, rollback 165 s; `verify-claims.py --claim REL.1` OK.\n- Former item 2 (live probes) delivered: native acceptance\n  `python3 -I scripts/acceptance.py --sha fa3f6da2fb\u2026 --base-url https://conveyor.nonagentic.ai\n  --skip-commands` \u2192 `PASS \u2014 contexts, probes all proved` (9/9 required contexts, 7/7 probes; the\n  manifest was corrected for the live branch protection), health/auth matrix, the full andon\n  lifecycle (incident `01a277f9-1b6a-7260-8cce-def0592d8cc5`; approvals\n  `01a277fb-3991-7398-88cc-ce4209500797` and `01a27801-b09f-7545-b430-5c746f14b63b`; mitigated\n  `2026-12-15T04:44:36Z`, resolved `04:44:41Z`, postmortem `01a27804-5490-738e-8cc9-889f63f47609`;\n  assert OK) and the measured coexistence state; receipts\n  `docs/evidence/receipts/2237/RESL.md`.\n- Former item 3 (rollback drill) delivered: `docs/evidence/S14-rollback-2026-11-27.md`\n  (`minutes: 3`; 165 s / 2 m 45 s measured in the executed 2026-11-27 drill, inside the\n  15-minute ceiling).\n- Former item 4 (search relevance) delivered: `search_eval --ignored` PASS (B recall@5 1.000 vs\n  A 0.725; MRR 0.946 vs 0.725); receipt `docs/evidence/receipts/2237/S14-search-eval.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:26.892338Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-1cc7-7785-8fcc-4e9993c7f9c0",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2782e-bd6d-73ba-9398-abfaf608fcf8",
      "document_id": "01a2782e-bd6d-73ba-9398-abfaf608fcf8",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2782e-bd6d-73ba-9398-abfaf608fcf8.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04"
    },
    "sha256": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04",
    "size_bytes": 5644
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
  "publish_requested_at": "2026-12-15T18:33:30.328376Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5644,
  "status": "active",
  "title": "S14 \u2014 Closure review (record completed, 2026-12-04)",
  "unit": null,
  "updated_at": "2026-12-15T18:33:30.328376Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Closure Review \u2014 S14 Independent deployment\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| V4 release receipt for the exact revision | Script checked in; recorded run receipt absent | \u00a77 requires `docs/evidence/RELEASE-<sha>.md`; no such receipt is in the tree |\n| Native harness self-test | Met by a recorded run receipt | `scripts/acceptance.py --self-test` 22/22 at `a2c2b72af4` in `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md` (28/28 at `a1c2463f22`, #2237 P4) |\n| Native acceptance map | Met in the delivered head's CI | `scripts/check-parity.py --require-native` runs in `parity.yml` |\n| Live native acceptance | Script checked in; recorded run receipt absent | `scripts/acceptance.py --sha ... --base-url` needs the deployed host |\n| Workspace suite | Met in the delivered head's CI | the workspace test suite |\n| Browser suite | Met in the delivered head's CI | `apps/web/playwright.config.ts` runs in `web.yml` |\n| Search relevance | Script checked in; recorded run receipt absent | `cargo test -p conveyor-api --test search_eval -- --ignored` |\n| Health and auth surfaces | Script checked in; recorded run receipt absent | the \u00a77 `curl` probes need the deployed host |\n| Andon on the new app | Script checked in; recorded run receipt absent | the \u00a77 action probes need the deployed host |\n| Coexistence | Script checked in; recorded run receipt absent | `kubectl -n conveyor get deploy,svc` and the old-host probe |\n| Rollback drill (15 minutes or less) | Script checked in; recorded run receipt absent | `docs/evidence/S14-rollback-<date>.md` is required; none is in the tree |\n\n## Evidence\n\n- `acceptance/native.toml`, `scripts/acceptance.py` and `.github/workflows/acceptance.yml`; the\n  workflow runs on a schedule and on dispatch, not on the merge gate.\n- `parity/native.tsv` and `scripts/check-parity.py`; `parity.yml` runs the native map in CI.\n- The plan's fixed deployment values: namespace and service `conveyor`, database `conveyor`,\n  `conveyor_migrate` owns the schema, `conveyor_runtime` is `NOSUPERUSER NOBYPASSRLS`, host\n  `conveyor.nonagentic.ai`, port 8930, realm `conveyor`.\n- Statement of Architecture Work and Delivery Contract \u2014 live, board-approved; Phase-G compliance\n  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework\n  packages.\n\n## Open items\n\nNone. The open items recorded at the 2026-12-04 decision were closed by the later receipts: former item 1 (V4 release receipt) is delivered by `docs/evidence/RELEASE-fa3f6da2fb350f00c7049eccaa9f2069f14ff692.md` (8 probes PASS, rollback 165 s, `verify-claims.py --claim REL.1` OK); former item 2 (live probes: native acceptance 9/9 contexts and 7/7 probes, health/auth, full andon lifecycle) by `docs/evidence/receipts/2237/RESL.md`; former item 3 (rollback drill) by `docs/evidence/S14-rollback-2026-11-27.md` (3 minutes, inside the 15-minute ceiling); former item 4 (search relevance) by `docs/evidence/receipts/2237/S14-search-eval.md` (recall@5 1.000 vs 0.725, MRR 0.946 vs 0.725); and former item 5 (acceptance self-test) by `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md` (22/22 at `a2c2b72af4`, re-measured 28/28 at `a1c2463f22`). No open item remains for S14.\n\n## Decision\n\nClose the S14 rework project. The independent-deployment code, harness, native map and deployment\nshapes are present; the live cutover evidence is not claimed and the absent receipts are recorded\nas open items for the release acceptance. The project's rework closure is separate from the go-live\ndecision, which remains the plan's V4 receipt and timed rollback drill.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.\n\n## Evidence added 2026-12-14\n\n- Former open item 5 (acceptance self-test receipt) is delivered: `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md`\n  records the `acceptance-self-test` probe **MEASURED** at `a2c2b72af4` (22/22, exit 0), and #2237 P4\n  re-measures 28/28 at `a1c2463f22`. The workflow's non-gating schedule is recorded, not open.\n- Items 1-4 remain open and are owned by #2237 (S14 live legs: V4 receipt, native/andon/coexistence\n  probes, rollback drill, search-eval run).\n\n## Evidence added 2026-12-15\n\n- Former item 1 (V4 release receipt) delivered: `docs/evidence/v4-release-receipt.json` and\n  `docs/evidence/RELEASE-fa3f6da2fb350f00c7049eccaa9f2069f14ff692.md`; `release-receipt.py check\n  --deployed fa3f6da2fb\u2026` \u2192 8 probes PASS, rollback 165 s; `verify-claims.py --claim REL.1` OK.\n- Former item 2 (live probes) delivered: native acceptance\n  `python3 -I scripts/acceptance.py --sha fa3f6da2fb\u2026 --base-url https://conveyor.nonagentic.ai\n  --skip-commands` \u2192 `PASS \u2014 contexts, probes all proved` (9/9 required contexts, 7/7 probes; the\n  manifest was corrected for the live branch protection), health/auth matrix, the full andon\n  lifecycle (incident `01a277f9-1b6a-7260-8cce-def0592d8cc5`; approvals\n  `01a277fb-3991-7398-88cc-ce4209500797` and `01a27801-b09f-7545-b430-5c746f14b63b`; mitigated\n  `2026-12-15T04:44:36Z`, resolved `04:44:41Z`, postmortem `01a27804-5490-738e-8cc9-889f63f47609`;\n  assert OK) and the measured coexistence state; receipts\n  `docs/evidence/receipts/2237/RESL.md`.\n- Former item 3 (rollback drill) delivered: `docs/evidence/S14-rollback-2026-11-27.md`\n  (`minutes: 3`; 165 s / 2 m 45 s measured in the executed 2026-11-27 drill, inside the\n  15-minute ceiling).\n- Former item 4 (search relevance) delivered: `search_eval --ignored` PASS (B recall@5 1.000 vs\n  A 0.725; MRR 0.946 vs 0.725); receipt `docs/evidence/receipts/2237/S14-search-eval.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:26.892338Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-1cc7-7785-8fcc-4e9993c7f9c0",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2782e-bd6d-73ba-9398-abfaf608fcf8",
      "document_id": "01a2782e-bd6d-73ba-9398-abfaf608fcf8",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2782e-bd6d-73ba-9398-abfaf608fcf8.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04"
    },
    "sha256": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04",
    "size_bytes": 5644
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
  "publish_requested_at": "2026-12-15T18:33:30.328376Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5644,
  "status": "active",
  "title": "S14 \u2014 Closure review (record completed, 2026-12-04)",
  "unit": null,
  "updated_at": "2026-12-15T18:33:30.328376Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "---\ndocument: T19F/closure-review\nversion: 3\nstatus: published\nproject: T19F\ncategory: closure-review\nowner: programme-manager\nreviewer: Architecture Board\nreview_date: 2026-12-01\nartifact_kind: closure-review\nphase: G\nplateau: capability\n---\n\n# T19F \u2014 Forum bindings: closure review\n\nWhether the project delivered its acceptance, on its evidence, and the decision that follows.\n\n## Outcome vs acceptance\n\n| Acceptance criterion | Evidence | Result |\n|---|---|---|\n| Every P-scenario in `docs/plans/T19F-meeting-bindings.md` \u00a7P1\u2013P5 passes | the construction table in `docs/plans/T19F/evidence.md`; tests at `eb0deb61` | pass |\n| The repo gate is green at the exact head | PR #700's `preflight` and the merge-group `ci`; merge commit `eb0deb61` | pass |\n| Migration 0073 is in the ledger and live | live `_sqlx_migrations` max 73, 72 rows (`docs/evidence/t19f/seed-readback.txt`) | pass |\n| The registry, parity and OpenAPI lock agree | 587 actions; `registry`, `parity_http_mcp`, `--check-lock` at `eb0deb61` | pass |\n| The design pack agrees | `check-data`, `check-coverage`, `check-docs`, `check-v2`, `check-console`, `build-docs --check` | pass |\n| T19F is a live programme row with its board and B7 link | seed created 1 project + 1 board; `programmes.refresh` skipped 52; project `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` | pass |\n| **The live gate**: the v1 pin, the board sitting decided `via='meeting'`, and the cadence materialised once | `scripts/t19f-live-gate-check.py --check` \u2014 13/13 assertions PASS (`docs/evidence/t19f/live-gate-check.txt`) | pass |\n| **The policy v2 publish** through the reviewed authoring route | human gate `01a211d8-001f-7296-bbc1-ccb13835a3ef` decided by FR Test (`decided_by_kind='human'`, `via.channel='web'`); `authoring.review` + `authoring.publish` wrote v2 `01a211da-c391-7867-86dd-d22f9cfed5d5`; the v1 meeting still resolves v1 (`gate/05b-human-decision.md`, `gate/07-authoring-publish.md`) | pass |\n| T19F's seven mandatory TOGAF artefacts are approved rows | `scripts/governance-chain.py --project T19F --check` \u2014 7/7 approved, 24/24 checks pass | pass |\n| T19F has live architecture contracts, requester \u2260 approver | SoAW `01a210bd-ba25-78c1-a363-3eea5aa71335`, delivery contract `01a210bd-f408-778a-b67e-9b6cf36ca62a`, both board-decided | pass |\n| Each live contract has a Phase-G compliance review | two `architecture.reviews_record` rows, level `conformant`, read back from the published `architecture.json` | pass |\n| B7 has a measurement baseline and an owner, and this unit does not overwrite it | baseline read back unchanged (`gov/benefit-b7-baseline.md`) | pass |\n| The TOGAF `architecture-artifact` standard is evidenced, not partial | published output `01a210be-6a72-77d4-ae4f-9ab9fa3c7f2a` with Metadata / Entries / Links / Document | pass |\n| The strict conformance publish | red on pre-existing programme-wide debt (T5/T6/T8/T15/T17 P0s; S18/S21/SPEC-V2 ledger rows) and on T19F's declared active-in-planned-tranche P1; the first publish was report-only with the exact findings (`docs/evidence/t19f/publish-final.log`). The strict remediation and the strict publish are the follow-on conformance unit; this review does not claim them | **open (disclosed)** |\n| One PR `Closes #684` merged | PR #711, merge commit `9ace4e81`; the human-review completion and the record refresh land on the close-out PR (#722) | pass |\n\n## Evidence\n\n- The live gate: `scripts/t19f-live-gate-check.py --check` \u2014 13 PASS, 0 FAIL. The human gate\n  `01a211d8-001f-7296-bbc1-ccb13835a3ef` was decided by FR Test (`decided_by_kind='human'`,\n  `via.channel='web'`); `authoring.publish` wrote meeting_type v2\n  `01a211da-c391-7867-86dd-d22f9cfed5d5`; the v1-pinned meeting still resolves v1\n  (`docs/evidence/t19f/gate/05b-human-decision.md`, `07-authoring-publish.md`,\n  `live-gate-check.txt`).\n- The governance chain: `scripts/governance-chain.py --project T19F --check` \u2014 24/24 (seven\n  approved artefacts, two live contracts with a requester distinct from the approver, B7 read back\n  and not overwritten, one Phase-G compliance review per contract, the published\n  `architecture-artifact` document).\n- The construction record: merges `bf0d9590` (PR #686), `eb0deb61` (PR #700), `9ace4e81` (PR\n  #711), `ac115c81` (PR #715); `docs/plans/T19F/evidence.md` and `docs/evidence/t19f/`.\n- The programme record: the live row (project `01a210ba-b6cb-76cc-82a3-a2b45cfb498f`, its board,\n  B7) and the published pack.\n\n## Open items\n\nNone. The strict conformance publish disclosed as open in the acceptance table is delivered: #726 ran the strict publish and the strict audit is OK at 2026-11-25T09:52Z, merged in PR #731 `cf82a8fe` (Record, 2026-12-14, #2592), so the follow-on conformance unit no longer carries an open item for T19F. The deferred project closure is also recorded live: project `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` reads `status: closed`, B7 was re-measured from baseline 0.0 to 1.0 (`01a2426b-4fcb-7bfc-ac2c-7378bf1e14c2`, 2026-12-04), and the tranche 2\u21924 authorisation chain is recorded (Record, 2026-12-15, #2237). No open item remains.\n\n## Decision\n\nAcceptance is met on every row except the strict conformance publish, which is disclosed above and belongs to the follow-on conformance unit (the product's own strict gate is red on programme-wide debt that predates T19F, not on T19F's evidence). The human review was the product's designed gate: the admin CLI records `service` and `authoring.review` refuses a machine-only review, so FR Test \u2014 the tenant's human `app_user` seat, never the owner's personal account \u2014 decided a fresh gate in the signed-in console. **Project closure is deferred to the tranche-6 review**:\nT19F computes to tranche 6 from T19 (4) and T17 (5), and a project closed inside a planned tranche\nmanufactures a `project_in_unauthorised_tranche` P0. T19F therefore stays `active` until the\ntranche-6 review records the closure, exactly as the plan's closure note declares.\n\n## Record\n\n- Recorded 2026-12-14, #2592: the strict conformance publish is delivered \u2014 #726 ran the strict\n  publish and the strict audit is OK at 2026-11-25T09:52Z; PR #731 `cf82a8fe`.\n- Recorded 2026-12-15, #2237: the tranche-6 closure and B7 realisation are recorded live \u2014 T19F\n  `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` reads `status: closed`; B7\n  `01a20c80-c0c3-7788-9cc2-bb18a102a2f7` baseline 0.0 \u2192 post measurement 1.0\n  (`01a2426b-4fcb-7bfc-ac2c-7378bf1e14c2`, 2026-12-04); the tranche 2\u21924 chain is recorded \u2014\n  tranches 2/3/4 authorised 2026-11-21/22/28 by reviews\n  `01a1ffa9-c06f-7921-9d6b-611d871ce6cc`, `01a20227-ca12-708d-b844-8ad4c08076bb`,\n  `01a22231-474d-7ce9-bc57-8bb7c99c2dbb`. Read-back:\n  `docs/evidence/receipts/2237/programme-live-readback.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:26.927788Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-1ce9-7235-9a94-092cc09b302b",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2781f-65ad-7500-90ac-060234fba542",
      "document_id": "01a2781f-65ad-7500-90ac-060234fba542",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2781f-65ad-7500-90ac-060234fba542.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a"
    },
    "sha256": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a",
    "size_bytes": 6755,
    "unit": "T19F"
  },
  "parent_document_id": null,
  "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
  "publish_requested_at": "2026-12-15T18:33:30.328370Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 6755,
  "status": "active",
  "title": "Closure review \u2014 T19F Forum bindings",
  "unit": "T19F",
  "updated_at": "2026-12-15T18:33:30.328370Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "---\ndocument: T19F/closure-review\nversion: 3\nstatus: published\nproject: T19F\ncategory: closure-review\nowner: programme-manager\nreviewer: Architecture Board\nreview_date: 2026-12-01\nartifact_kind: closure-review\nphase: G\nplateau: capability\n---\n\n# T19F \u2014 Forum bindings: closure review\n\nWhether the project delivered its acceptance, on its evidence, and the decision that follows.\n\n## Outcome vs acceptance\n\n| Acceptance criterion | Evidence | Result |\n|---|---|---|\n| Every P-scenario in `docs/plans/T19F-meeting-bindings.md` \u00a7P1\u2013P5 passes | the construction table in `docs/plans/T19F/evidence.md`; tests at `eb0deb61` | pass |\n| The repo gate is green at the exact head | PR #700's `preflight` and the merge-group `ci`; merge commit `eb0deb61` | pass |\n| Migration 0073 is in the ledger and live | live `_sqlx_migrations` max 73, 72 rows (`docs/evidence/t19f/seed-readback.txt`) | pass |\n| The registry, parity and OpenAPI lock agree | 587 actions; `registry`, `parity_http_mcp`, `--check-lock` at `eb0deb61` | pass |\n| The design pack agrees | `check-data`, `check-coverage`, `check-docs`, `check-v2`, `check-console`, `build-docs --check` | pass |\n| T19F is a live programme row with its board and B7 link | seed created 1 project + 1 board; `programmes.refresh` skipped 52; project `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` | pass |\n| **The live gate**: the v1 pin, the board sitting decided `via='meeting'`, and the cadence materialised once | `scripts/t19f-live-gate-check.py --check` \u2014 13/13 assertions PASS (`docs/evidence/t19f/live-gate-check.txt`) | pass |\n| **The policy v2 publish** through the reviewed authoring route | human gate `01a211d8-001f-7296-bbc1-ccb13835a3ef` decided by FR Test (`decided_by_kind='human'`, `via.channel='web'`); `authoring.review` + `authoring.publish` wrote v2 `01a211da-c391-7867-86dd-d22f9cfed5d5`; the v1 meeting still resolves v1 (`gate/05b-human-decision.md`, `gate/07-authoring-publish.md`) | pass |\n| T19F's seven mandatory TOGAF artefacts are approved rows | `scripts/governance-chain.py --project T19F --check` \u2014 7/7 approved, 24/24 checks pass | pass |\n| T19F has live architecture contracts, requester \u2260 approver | SoAW `01a210bd-ba25-78c1-a363-3eea5aa71335`, delivery contract `01a210bd-f408-778a-b67e-9b6cf36ca62a`, both board-decided | pass |\n| Each live contract has a Phase-G compliance review | two `architecture.reviews_record` rows, level `conformant`, read back from the published `architecture.json` | pass |\n| B7 has a measurement baseline and an owner, and this unit does not overwrite it | baseline read back unchanged (`gov/benefit-b7-baseline.md`) | pass |\n| The TOGAF `architecture-artifact` standard is evidenced, not partial | published output `01a210be-6a72-77d4-ae4f-9ab9fa3c7f2a` with Metadata / Entries / Links / Document | pass |\n| The strict conformance publish | red on pre-existing programme-wide debt (T5/T6/T8/T15/T17 P0s; S18/S21/SPEC-V2 ledger rows) and on T19F's declared active-in-planned-tranche P1; the first publish was report-only with the exact findings (`docs/evidence/t19f/publish-final.log`). The strict remediation and the strict publish are the follow-on conformance unit; this review does not claim them | **open (disclosed)** |\n| One PR `Closes #684` merged | PR #711, merge commit `9ace4e81`; the human-review completion and the record refresh land on the close-out PR (#722) | pass |\n\n## Evidence\n\n- The live gate: `scripts/t19f-live-gate-check.py --check` \u2014 13 PASS, 0 FAIL. The human gate\n  `01a211d8-001f-7296-bbc1-ccb13835a3ef` was decided by FR Test (`decided_by_kind='human'`,\n  `via.channel='web'`); `authoring.publish` wrote meeting_type v2\n  `01a211da-c391-7867-86dd-d22f9cfed5d5`; the v1-pinned meeting still resolves v1\n  (`docs/evidence/t19f/gate/05b-human-decision.md`, `07-authoring-publish.md`,\n  `live-gate-check.txt`).\n- The governance chain: `scripts/governance-chain.py --project T19F --check` \u2014 24/24 (seven\n  approved artefacts, two live contracts with a requester distinct from the approver, B7 read back\n  and not overwritten, one Phase-G compliance review per contract, the published\n  `architecture-artifact` document).\n- The construction record: merges `bf0d9590` (PR #686), `eb0deb61` (PR #700), `9ace4e81` (PR\n  #711), `ac115c81` (PR #715); `docs/plans/T19F/evidence.md` and `docs/evidence/t19f/`.\n- The programme record: the live row (project `01a210ba-b6cb-76cc-82a3-a2b45cfb498f`, its board,\n  B7) and the published pack.\n\n## Open items\n\nNone. The strict conformance publish disclosed as open in the acceptance table is delivered: #726 ran the strict publish and the strict audit is OK at 2026-11-25T09:52Z, merged in PR #731 `cf82a8fe` (Record, 2026-12-14, #2592), so the follow-on conformance unit no longer carries an open item for T19F. The deferred project closure is also recorded live: project `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` reads `status: closed`, B7 was re-measured from baseline 0.0 to 1.0 (`01a2426b-4fcb-7bfc-ac2c-7378bf1e14c2`, 2026-12-04), and the tranche 2\u21924 authorisation chain is recorded (Record, 2026-12-15, #2237). No open item remains.\n\n## Decision\n\nAcceptance is met on every row except the strict conformance publish, which is disclosed above and belongs to the follow-on conformance unit (the product's own strict gate is red on programme-wide debt that predates T19F, not on T19F's evidence). The human review was the product's designed gate: the admin CLI records `service` and `authoring.review` refuses a machine-only review, so FR Test \u2014 the tenant's human `app_user` seat, never the owner's personal account \u2014 decided a fresh gate in the signed-in console. **Project closure is deferred to the tranche-6 review**:\nT19F computes to tranche 6 from T19 (4) and T17 (5), and a project closed inside a planned tranche\nmanufactures a `project_in_unauthorised_tranche` P0. T19F therefore stays `active` until the\ntranche-6 review records the closure, exactly as the plan's closure note declares.\n\n## Record\n\n- Recorded 2026-12-14, #2592: the strict conformance publish is delivered \u2014 #726 ran the strict\n  publish and the strict audit is OK at 2026-11-25T09:52Z; PR #731 `cf82a8fe`.\n- Recorded 2026-12-15, #2237: the tranche-6 closure and B7 realisation are recorded live \u2014 T19F\n  `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` reads `status: closed`; B7\n  `01a20c80-c0c3-7788-9cc2-bb18a102a2f7` baseline 0.0 \u2192 post measurement 1.0\n  (`01a2426b-4fcb-7bfc-ac2c-7378bf1e14c2`, 2026-12-04); the tranche 2\u21924 chain is recorded \u2014\n  tranches 2/3/4 authorised 2026-11-21/22/28 by reviews\n  `01a1ffa9-c06f-7921-9d6b-611d871ce6cc`, `01a20227-ca12-708d-b844-8ad4c08076bb`,\n  `01a22231-474d-7ce9-bc57-8bb7c99c2dbb`. Read-back:\n  `docs/evidence/receipts/2237/programme-live-readback.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:26.927788Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-1ce9-7235-9a94-092cc09b302b",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2781f-65ad-7500-90ac-060234fba542",
      "document_id": "01a2781f-65ad-7500-90ac-060234fba542",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2781f-65ad-7500-90ac-060234fba542.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a"
    },
    "sha256": "fa8b972d211762675d1eff9c4c524a8ad8dd8599152531502aaa2f6115e5307a",
    "size_bytes": 6755,
    "unit": "T19F"
  },
  "parent_document_id": null,
  "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
  "publish_requested_at": "2026-12-15T18:33:30.328370Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 6755,
  "status": "active",
  "title": "Closure review \u2014 T19F Forum bindings",
  "unit": "T19F",
  "updated_at": "2026-12-15T18:33:30.328370Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Closure Review \u2014 S14 Independent deployment\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| V4 release receipt for the exact revision | Script checked in; recorded run receipt absent | \u00a77 requires `docs/evidence/RELEASE-<sha>.md`; no such receipt is in the tree |\n| Native harness self-test | Met by a recorded run receipt | `scripts/acceptance.py --self-test` 22/22 at `a2c2b72af4` in `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md` (28/28 at `a1c2463f22`, #2237 P4) |\n| Native acceptance map | Met in the delivered head's CI | `scripts/check-parity.py --require-native` runs in `parity.yml` |\n| Live native acceptance | Script checked in; recorded run receipt absent | `scripts/acceptance.py --sha ... --base-url` needs the deployed host |\n| Workspace suite | Met in the delivered head's CI | the workspace test suite |\n| Browser suite | Met in the delivered head's CI | `apps/web/playwright.config.ts` runs in `web.yml` |\n| Search relevance | Script checked in; recorded run receipt absent | `cargo test -p conveyor-api --test search_eval -- --ignored` |\n| Health and auth surfaces | Script checked in; recorded run receipt absent | the \u00a77 `curl` probes need the deployed host |\n| Andon on the new app | Script checked in; recorded run receipt absent | the \u00a77 action probes need the deployed host |\n| Coexistence | Script checked in; recorded run receipt absent | `kubectl -n conveyor get deploy,svc` and the old-host probe |\n| Rollback drill (15 minutes or less) | Script checked in; recorded run receipt absent | `docs/evidence/S14-rollback-<date>.md` is required; none is in the tree |\n\n## Evidence\n\n- `acceptance/native.toml`, `scripts/acceptance.py` and `.github/workflows/acceptance.yml`; the\n  workflow runs on a schedule and on dispatch, not on the merge gate.\n- `parity/native.tsv` and `scripts/check-parity.py`; `parity.yml` runs the native map in CI.\n- The plan's fixed deployment values: namespace and service `conveyor`, database `conveyor`,\n  `conveyor_migrate` owns the schema, `conveyor_runtime` is `NOSUPERUSER NOBYPASSRLS`, host\n  `conveyor.nonagentic.ai`, port 8930, realm `conveyor`.\n- Statement of Architecture Work and Delivery Contract \u2014 live, board-approved; Phase-G compliance\n  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework\n  packages.\n\n## Open items\n\nNone. The open items recorded at the 2026-12-04 decision were closed by the later receipts: former item 1 (V4 release receipt) is delivered by `docs/evidence/RELEASE-fa3f6da2fb350f00c7049eccaa9f2069f14ff692.md` (8 probes PASS, rollback 165 s, `verify-claims.py --claim REL.1` OK); former item 2 (live probes: native acceptance 9/9 contexts and 7/7 probes, health/auth, full andon lifecycle) by `docs/evidence/receipts/2237/RESL.md`; former item 3 (rollback drill) by `docs/evidence/S14-rollback-2026-11-27.md` (3 minutes, inside the 15-minute ceiling); former item 4 (search relevance) by `docs/evidence/receipts/2237/S14-search-eval.md` (recall@5 1.000 vs 0.725, MRR 0.946 vs 0.725); and former item 5 (acceptance self-test) by `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md` (22/22 at `a2c2b72af4`, re-measured 28/28 at `a1c2463f22`). No open item remains for S14.\n\n## Decision\n\nClose the S14 rework project. The independent-deployment code, harness, native map and deployment\nshapes are present; the live cutover evidence is not claimed and the absent receipts are recorded\nas open items for the release acceptance. The project's rework closure is separate from the go-live\ndecision, which remains the plan's V4 receipt and timed rollback drill.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.\n\n## Evidence added 2026-12-14\n\n- Former open item 5 (acceptance self-test receipt) is delivered: `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md`\n  records the `acceptance-self-test` probe **MEASURED** at `a2c2b72af4` (22/22, exit 0), and #2237 P4\n  re-measures 28/28 at `a1c2463f22`. The workflow's non-gating schedule is recorded, not open.\n- Items 1-4 remain open and are owned by #2237 (S14 live legs: V4 receipt, native/andon/coexistence\n  probes, rollback drill, search-eval run).\n\n## Evidence added 2026-12-15\n\n- Former item 1 (V4 release receipt) delivered: `docs/evidence/v4-release-receipt.json` and\n  `docs/evidence/RELEASE-fa3f6da2fb350f00c7049eccaa9f2069f14ff692.md`; `release-receipt.py check\n  --deployed fa3f6da2fb\u2026` \u2192 8 probes PASS, rollback 165 s; `verify-claims.py --claim REL.1` OK.\n- Former item 2 (live probes) delivered: native acceptance\n  `python3 -I scripts/acceptance.py --sha fa3f6da2fb\u2026 --base-url https://conveyor.nonagentic.ai\n  --skip-commands` \u2192 `PASS \u2014 contexts, probes all proved` (9/9 required contexts, 7/7 probes; the\n  manifest was corrected for the live branch protection), health/auth matrix, the full andon\n  lifecycle (incident `01a277f9-1b6a-7260-8cce-def0592d8cc5`; approvals\n  `01a277fb-3991-7398-88cc-ce4209500797` and `01a27801-b09f-7545-b430-5c746f14b63b`; mitigated\n  `2026-12-15T04:44:36Z`, resolved `04:44:41Z`, postmortem `01a27804-5490-738e-8cc9-889f63f47609`;\n  assert OK) and the measured coexistence state; receipts\n  `docs/evidence/receipts/2237/RESL.md`.\n- Former item 3 (rollback drill) delivered: `docs/evidence/S14-rollback-2026-11-27.md`\n  (`minutes: 3`; 165 s / 2 m 45 s measured in the executed 2026-11-27 drill, inside the\n  15-minute ceiling).\n- Former item 4 (search relevance) delivered: `search_eval --ignored` PASS (B recall@5 1.000 vs\n  A 0.725; MRR 0.946 vs 0.725); receipt `docs/evidence/receipts/2237/S14-search-eval.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:26.895333Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-1cca-764c-bf65-ddcf29886147",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2782f-0a83-7303-bf73-d9e4895c7b31",
      "document_id": "01a2782f-0a83-7303-bf73-d9e4895c7b31",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2782f-0a83-7303-bf73-d9e4895c7b31.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04"
    },
    "sha256": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04",
    "size_bytes": 5644
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
  "publish_requested_at": "2026-12-15T18:33:30.328534Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5644,
  "status": "active",
  "title": "S14 \u2014 Closure review (record completed, 2026-12-04)",
  "unit": null,
  "updated_at": "2026-12-15T18:33:30.328534Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Closure Review \u2014 S14 Independent deployment\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| V4 release receipt for the exact revision | Script checked in; recorded run receipt absent | \u00a77 requires `docs/evidence/RELEASE-<sha>.md`; no such receipt is in the tree |\n| Native harness self-test | Met by a recorded run receipt | `scripts/acceptance.py --self-test` 22/22 at `a2c2b72af4` in `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md` (28/28 at `a1c2463f22`, #2237 P4) |\n| Native acceptance map | Met in the delivered head's CI | `scripts/check-parity.py --require-native` runs in `parity.yml` |\n| Live native acceptance | Script checked in; recorded run receipt absent | `scripts/acceptance.py --sha ... --base-url` needs the deployed host |\n| Workspace suite | Met in the delivered head's CI | the workspace test suite |\n| Browser suite | Met in the delivered head's CI | `apps/web/playwright.config.ts` runs in `web.yml` |\n| Search relevance | Script checked in; recorded run receipt absent | `cargo test -p conveyor-api --test search_eval -- --ignored` |\n| Health and auth surfaces | Script checked in; recorded run receipt absent | the \u00a77 `curl` probes need the deployed host |\n| Andon on the new app | Script checked in; recorded run receipt absent | the \u00a77 action probes need the deployed host |\n| Coexistence | Script checked in; recorded run receipt absent | `kubectl -n conveyor get deploy,svc` and the old-host probe |\n| Rollback drill (15 minutes or less) | Script checked in; recorded run receipt absent | `docs/evidence/S14-rollback-<date>.md` is required; none is in the tree |\n\n## Evidence\n\n- `acceptance/native.toml`, `scripts/acceptance.py` and `.github/workflows/acceptance.yml`; the\n  workflow runs on a schedule and on dispatch, not on the merge gate.\n- `parity/native.tsv` and `scripts/check-parity.py`; `parity.yml` runs the native map in CI.\n- The plan's fixed deployment values: namespace and service `conveyor`, database `conveyor`,\n  `conveyor_migrate` owns the schema, `conveyor_runtime` is `NOSUPERUSER NOBYPASSRLS`, host\n  `conveyor.nonagentic.ai`, port 8930, realm `conveyor`.\n- Statement of Architecture Work and Delivery Contract \u2014 live, board-approved; Phase-G compliance\n  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework\n  packages.\n\n## Open items\n\nNone. The open items recorded at the 2026-12-04 decision were closed by the later receipts: former item 1 (V4 release receipt) is delivered by `docs/evidence/RELEASE-fa3f6da2fb350f00c7049eccaa9f2069f14ff692.md` (8 probes PASS, rollback 165 s, `verify-claims.py --claim REL.1` OK); former item 2 (live probes: native acceptance 9/9 contexts and 7/7 probes, health/auth, full andon lifecycle) by `docs/evidence/receipts/2237/RESL.md`; former item 3 (rollback drill) by `docs/evidence/S14-rollback-2026-11-27.md` (3 minutes, inside the 15-minute ceiling); former item 4 (search relevance) by `docs/evidence/receipts/2237/S14-search-eval.md` (recall@5 1.000 vs 0.725, MRR 0.946 vs 0.725); and former item 5 (acceptance self-test) by `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md` (22/22 at `a2c2b72af4`, re-measured 28/28 at `a1c2463f22`). No open item remains for S14.\n\n## Decision\n\nClose the S14 rework project. The independent-deployment code, harness, native map and deployment\nshapes are present; the live cutover evidence is not claimed and the absent receipts are recorded\nas open items for the release acceptance. The project's rework closure is separate from the go-live\ndecision, which remains the plan's V4 receipt and timed rollback drill.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.\n\n## Evidence added 2026-12-14\n\n- Former open item 5 (acceptance self-test receipt) is delivered: `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md`\n  records the `acceptance-self-test` probe **MEASURED** at `a2c2b72af4` (22/22, exit 0), and #2237 P4\n  re-measures 28/28 at `a1c2463f22`. The workflow's non-gating schedule is recorded, not open.\n- Items 1-4 remain open and are owned by #2237 (S14 live legs: V4 receipt, native/andon/coexistence\n  probes, rollback drill, search-eval run).\n\n## Evidence added 2026-12-15\n\n- Former item 1 (V4 release receipt) delivered: `docs/evidence/v4-release-receipt.json` and\n  `docs/evidence/RELEASE-fa3f6da2fb350f00c7049eccaa9f2069f14ff692.md`; `release-receipt.py check\n  --deployed fa3f6da2fb\u2026` \u2192 8 probes PASS, rollback 165 s; `verify-claims.py --claim REL.1` OK.\n- Former item 2 (live probes) delivered: native acceptance\n  `python3 -I scripts/acceptance.py --sha fa3f6da2fb\u2026 --base-url https://conveyor.nonagentic.ai\n  --skip-commands` \u2192 `PASS \u2014 contexts, probes all proved` (9/9 required contexts, 7/7 probes; the\n  manifest was corrected for the live branch protection), health/auth matrix, the full andon\n  lifecycle (incident `01a277f9-1b6a-7260-8cce-def0592d8cc5`; approvals\n  `01a277fb-3991-7398-88cc-ce4209500797` and `01a27801-b09f-7545-b430-5c746f14b63b`; mitigated\n  `2026-12-15T04:44:36Z`, resolved `04:44:41Z`, postmortem `01a27804-5490-738e-8cc9-889f63f47609`;\n  assert OK) and the measured coexistence state; receipts\n  `docs/evidence/receipts/2237/RESL.md`.\n- Former item 3 (rollback drill) delivered: `docs/evidence/S14-rollback-2026-11-27.md`\n  (`minutes: 3`; 165 s / 2 m 45 s measured in the executed 2026-11-27 drill, inside the\n  15-minute ceiling).\n- Former item 4 (search relevance) delivered: `search_eval --ignored` PASS (B recall@5 1.000 vs\n  A 0.725; MRR 0.946 vs 0.725); receipt `docs/evidence/receipts/2237/S14-search-eval.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:26.895333Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-1cca-764c-bf65-ddcf29886147",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2782f-0a83-7303-bf73-d9e4895c7b31",
      "document_id": "01a2782f-0a83-7303-bf73-d9e4895c7b31",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2782f-0a83-7303-bf73-d9e4895c7b31.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04"
    },
    "sha256": "06366f4af770bca9b739b725db1ec53c0435b13c675c701879e7721db3117f04",
    "size_bytes": 5644
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
  "publish_requested_at": "2026-12-15T18:33:30.328534Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5644,
  "status": "active",
  "title": "S14 \u2014 Closure review (record completed, 2026-12-04)",
  "unit": null,
  "updated_at": "2026-12-15T18:33:30.328534Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:33:33.693859Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a2782e-bd6d-73ba-9398-abfaf608fcf8 as a new version with the same body (sha256 06366f4af770), then publish 01a27afb-1cc7-7785-8fcc-4e9993c7f9c0 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27afb-37de-7d96-b9a0-ca436ae4508d",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27afb-1cc7-7785-8fcc-4e9993c7f9c0",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27afb-1cc7-7785-8fcc-4e9993c7f9c0",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:33:33.693859Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a2782e-bd6d-73ba-9398-abfaf608fcf8 as a new version with the same body (sha256 06366f4af770), then publish 01a27afb-1cc7-7785-8fcc-4e9993c7f9c0 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27afb-37de-7d96-b9a0-ca436ae4508d",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27afb-1cc7-7785-8fcc-4e9993c7f9c0",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27afb-1cc7-7785-8fcc-4e9993c7f9c0",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:33:33.734566Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a2782f-0a83-7303-bf73-d9e4895c7b31 as a new version with the same body (sha256 06366f4af770), then publish 01a27afb-1cca-764c-bf65-ddcf29886147 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27afb-3807-7ebf-9c19-3f299181fa13",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27afb-1cca-764c-bf65-ddcf29886147",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27afb-1cca-764c-bf65-ddcf29886147",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:33:33.734566Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a2782f-0a83-7303-bf73-d9e4895c7b31 as a new version with the same body (sha256 06366f4af770), then publish 01a27afb-1cca-764c-bf65-ddcf29886147 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27afb-3807-7ebf-9c19-3f299181fa13",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27afb-1cca-764c-bf65-ddcf29886147",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27afb-1cca-764c-bf65-ddcf29886147",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:33:33.693912Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a2781f-65ad-7500-90ac-060234fba542 as a new version with the same body (sha256 fa8b972d2117), then publish 01a27afb-1ce9-7235-9a94-092cc09b302b under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27afb-38d1-7ecb-81ed-8164e31659b5",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27afb-1ce9-7235-9a94-092cc09b302b",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27afb-1ce9-7235-9a94-092cc09b302b",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:33:33.693912Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a2781f-65ad-7500-90ac-060234fba542 as a new version with the same body (sha256 fa8b972d2117), then publish 01a27afb-1ce9-7235-9a94-092cc09b302b under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27afb-38d1-7ecb-81ed-8164e31659b5",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27afb-1ce9-7235-9a94-092cc09b302b",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27afb-1ce9-7235-9a94-092cc09b302b",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Closure Review \u2014 S21 Message construction (the compiled prompt)\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| A required source fails by name before a model call | Met in the delivered head's CI | `crates/domain/tests/prompt_memory.rs` and the readiness tests |\n| The same recipe and facts compile byte-identically | Met in the delivered head's CI | `prompt_memory.rs::the_same_recipe_and_facts_compile_byte_identically_and_a_changed_selection_changes_the_hash` |\n| Changing the card changes the hash; an unrelated tenant's card does not | Met in the delivered head's CI | the same hash test, plus the tenant-scoped store read and its RLS suite |\n| An over-budget section refuses with the measurement | Met in the delivered head's CI | `prompt_compile.rs`, `prompt_memory.rs` and `prompt_request.rs` budget tests |\n| The prompt audit names the compiled text by `(prompt_ref, prompt_sha256)` | Met in the delivered head's CI | `crates/api/tests/copilot_identity.rs` |\n| The build-step receipts | Receipts checked in for steps 3\u201311; the offline gate command is in the plan's `## Gate` | `docs/evidence/S21-WORKPACKAGE.md`, `S21-EXECUTOR.md`, `S21-APPLY.md`, `S21-RUN.md`, `S21-MEMORY.md`, `S21-REQUEST.md`, `S21-HANDOFF.md`, `S21-LAYA.md`, `S21-EXECUTION.md`, `T0-RELEASE-LAYERS.md`; `bash scripts/ci/tests/licence_gated_proofs.sh` |\n| The live model and laya proofs | Script checked in; recorded run receipt absent | two `#[ignore]`d tests in `internal_agent_runtime`; `S21-RUN.md` records the run blocked on a caller licence |\n\nThe plan has no single gate section; its acceptance is \u00a79 and the per-step receipts. The compiled\nprompt, the executor, the applying gate, the work-package run, the episodic memory, the Request\nsource, the handoff, the L1 laya gate and the release layers are present at the head. The live\nregister carries no open rework package for S21.\n\n## Evidence\n\n- `migrations/0030_prompt_catalogue.sql`, `0031_s21_prompt_budget.sql`, `0032_s21_plan_outputs.sql`,\n  `0062_s21_prompt_selection.sql`, `0071_ladder_option_sets.sql` and `0074_organisation_layers.sql`;\n  the `prompt`, `prompt_section`, `decision_option_set`, `decision_option_set_option` and\n  `organisation_layer` tables \u2014 present at the head.\n- `crates/domain/src/{prompt,plan,prompt_audit,ladder}.rs`; `crates/store/src/{prompt,memory,run}.rs`;\n  `crates/actions/src/prompt/*`, `executor/*` and `memory/*` \u2014 present at the head.\n- The checked-in test targets and the per-step receipts above.\n- Statement of Architecture Work and Delivery Contract \u2014 live, board-approved; Phase-G compliance\n  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework\n  packages.\n\n## Open items\n\nNone. Former open item 1 (the two live model and laya proofs) is delivered: with 1-day licence tokens on tenant `nonagentic` (inference-router `01a1e15d-f642-7793-b794-4a22f67b20d4`, laya `01a1e252-ae03-7306-bb48-a82cd9dd76f3`), `internal_agent_runtime --ignored` ran both legs green at deployed `fa3f6da2fb` (2 passed, 0 failed, 89.25 s; `docs/evidence/receipts/2237/S21-live-legs.md`; `verify-claims.py --claim REL.3` OK). Former items 2 and 3 are delivered as recorded on 2026-12-14: `docs/plans/slices/S21-message-construction.md` \u00a7Gate carries `bash scripts/ci/tests/licence_gated_proofs.sh`, and the marker test exists at `crates/actions/tests/card_handoff.rs::moving_an_unbound_delivery_card_into_active_is_refused`. No open item remains for S21.\n\n## Decision\n\nClose the S21 rework project. The five \u00a79 acceptance criteria are checked in and run in CI, the\nstep receipts are in the tree, the architecture contracts and Phase-G review are live, and the\nrework register is zero. The blocked live model/laya proof, the absent gate section and the\nlane-refusal residual are recorded as open items, not fabricated as passes.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.\n\n## Evidence added 2026-12-14\n\n- Former item 2 (no `## Gate`): `docs/plans/slices/S21-message-construction.md` \u00a7Gate carries one\n  reproducing command, `bash scripts/ci/tests/licence_gated_proofs.sh`, asserted by `receipts_check.py licence`.\n- Former item 3 (v1-p66-1 marker): the marker test exists at\n  `crates/actions/tests/card_handoff.rs::moving_an_unbound_delivery_card_into_active_is_refused`\n  (`card_unassigned`), named in `v1-conformance-findings.json`'s `v1-p66-1.resolved_by`.\n- Open item 1 remains: the two live legs are GATED on the owner-minted sealed\n  `inference.token`/`laya.token` (#2237 P5).\n\n## Evidence added 2026-12-15\n\n- Former item 1 (the two live proofs) delivered: with 1-day licence tokens on tenant `nonagentic`\n  (inference-router `01a1e15d-f642-7793-b794-4a22f67b20d4`, laya\n  `01a1e252-ae03-7306-bb48-a82cd9dd76f3`), `internal_agent_runtime --ignored` ran both legs green\n  at deployed `fa3f6da2fb`: `the_live_run_executes_against_the_real_router_and_laya ... ok` and\n  `the_live_model_executes_the_compiled_prompt ... ok` (2 passed, 0 failed, 89.25 s). Provider\n  responses and requests: `docs/evidence/rel3-model-leg.json`,\n  `docs/evidence/rel3-router-laya-leg.json`; receipt\n  `docs/evidence/receipts/2237/S21-live-legs.md`; `verify-claims.py --claim REL.3` OK;\n  `docs/evidence/receipts/2094/P2-licence-gated.md` MEASURED; `licence_gated_proofs.sh` green.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:38.741352Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-4b14-7663-8f34-ce7285b75a8a",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2784a-8b69-7208-ad61-a565fc30ef07",
      "document_id": "01a2784a-8b69-7208-ad61-a565fc30ef07",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2784a-8b69-7208-ad61-a565fc30ef07.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a"
    },
    "sha256": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a",
    "size_bytes": 5374
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5374,
  "status": "active",
  "title": "S21 \u2014 Closure review (record completed, 2026-12-04)",
  "unit": null,
  "updated_at": "2026-12-15T18:33:38.741352Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Closure Review \u2014 S21 Message construction (the compiled prompt)\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| A required source fails by name before a model call | Met in the delivered head's CI | `crates/domain/tests/prompt_memory.rs` and the readiness tests |\n| The same recipe and facts compile byte-identically | Met in the delivered head's CI | `prompt_memory.rs::the_same_recipe_and_facts_compile_byte_identically_and_a_changed_selection_changes_the_hash` |\n| Changing the card changes the hash; an unrelated tenant's card does not | Met in the delivered head's CI | the same hash test, plus the tenant-scoped store read and its RLS suite |\n| An over-budget section refuses with the measurement | Met in the delivered head's CI | `prompt_compile.rs`, `prompt_memory.rs` and `prompt_request.rs` budget tests |\n| The prompt audit names the compiled text by `(prompt_ref, prompt_sha256)` | Met in the delivered head's CI | `crates/api/tests/copilot_identity.rs` |\n| The build-step receipts | Receipts checked in for steps 3\u201311; the offline gate command is in the plan's `## Gate` | `docs/evidence/S21-WORKPACKAGE.md`, `S21-EXECUTOR.md`, `S21-APPLY.md`, `S21-RUN.md`, `S21-MEMORY.md`, `S21-REQUEST.md`, `S21-HANDOFF.md`, `S21-LAYA.md`, `S21-EXECUTION.md`, `T0-RELEASE-LAYERS.md`; `bash scripts/ci/tests/licence_gated_proofs.sh` |\n| The live model and laya proofs | Script checked in; recorded run receipt absent | two `#[ignore]`d tests in `internal_agent_runtime`; `S21-RUN.md` records the run blocked on a caller licence |\n\nThe plan has no single gate section; its acceptance is \u00a79 and the per-step receipts. The compiled\nprompt, the executor, the applying gate, the work-package run, the episodic memory, the Request\nsource, the handoff, the L1 laya gate and the release layers are present at the head. The live\nregister carries no open rework package for S21.\n\n## Evidence\n\n- `migrations/0030_prompt_catalogue.sql`, `0031_s21_prompt_budget.sql`, `0032_s21_plan_outputs.sql`,\n  `0062_s21_prompt_selection.sql`, `0071_ladder_option_sets.sql` and `0074_organisation_layers.sql`;\n  the `prompt`, `prompt_section`, `decision_option_set`, `decision_option_set_option` and\n  `organisation_layer` tables \u2014 present at the head.\n- `crates/domain/src/{prompt,plan,prompt_audit,ladder}.rs`; `crates/store/src/{prompt,memory,run}.rs`;\n  `crates/actions/src/prompt/*`, `executor/*` and `memory/*` \u2014 present at the head.\n- The checked-in test targets and the per-step receipts above.\n- Statement of Architecture Work and Delivery Contract \u2014 live, board-approved; Phase-G compliance\n  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework\n  packages.\n\n## Open items\n\nNone. Former open item 1 (the two live model and laya proofs) is delivered: with 1-day licence tokens on tenant `nonagentic` (inference-router `01a1e15d-f642-7793-b794-4a22f67b20d4`, laya `01a1e252-ae03-7306-bb48-a82cd9dd76f3`), `internal_agent_runtime --ignored` ran both legs green at deployed `fa3f6da2fb` (2 passed, 0 failed, 89.25 s; `docs/evidence/receipts/2237/S21-live-legs.md`; `verify-claims.py --claim REL.3` OK). Former items 2 and 3 are delivered as recorded on 2026-12-14: `docs/plans/slices/S21-message-construction.md` \u00a7Gate carries `bash scripts/ci/tests/licence_gated_proofs.sh`, and the marker test exists at `crates/actions/tests/card_handoff.rs::moving_an_unbound_delivery_card_into_active_is_refused`. No open item remains for S21.\n\n## Decision\n\nClose the S21 rework project. The five \u00a79 acceptance criteria are checked in and run in CI, the\nstep receipts are in the tree, the architecture contracts and Phase-G review are live, and the\nrework register is zero. The blocked live model/laya proof, the absent gate section and the\nlane-refusal residual are recorded as open items, not fabricated as passes.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.\n\n## Evidence added 2026-12-14\n\n- Former item 2 (no `## Gate`): `docs/plans/slices/S21-message-construction.md` \u00a7Gate carries one\n  reproducing command, `bash scripts/ci/tests/licence_gated_proofs.sh`, asserted by `receipts_check.py licence`.\n- Former item 3 (v1-p66-1 marker): the marker test exists at\n  `crates/actions/tests/card_handoff.rs::moving_an_unbound_delivery_card_into_active_is_refused`\n  (`card_unassigned`), named in `v1-conformance-findings.json`'s `v1-p66-1.resolved_by`.\n- Open item 1 remains: the two live legs are GATED on the owner-minted sealed\n  `inference.token`/`laya.token` (#2237 P5).\n\n## Evidence added 2026-12-15\n\n- Former item 1 (the two live proofs) delivered: with 1-day licence tokens on tenant `nonagentic`\n  (inference-router `01a1e15d-f642-7793-b794-4a22f67b20d4`, laya\n  `01a1e252-ae03-7306-bb48-a82cd9dd76f3`), `internal_agent_runtime --ignored` ran both legs green\n  at deployed `fa3f6da2fb`: `the_live_run_executes_against_the_real_router_and_laya ... ok` and\n  `the_live_model_executes_the_compiled_prompt ... ok` (2 passed, 0 failed, 89.25 s). Provider\n  responses and requests: `docs/evidence/rel3-model-leg.json`,\n  `docs/evidence/rel3-router-laya-leg.json`; receipt\n  `docs/evidence/receipts/2237/S21-live-legs.md`; `verify-claims.py --claim REL.3` OK;\n  `docs/evidence/receipts/2094/P2-licence-gated.md` MEASURED; `licence_gated_proofs.sh` green.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:38.741352Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-4b14-7663-8f34-ce7285b75a8a",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2784a-8b69-7208-ad61-a565fc30ef07",
      "document_id": "01a2784a-8b69-7208-ad61-a565fc30ef07",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2784a-8b69-7208-ad61-a565fc30ef07.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a"
    },
    "sha256": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a",
    "size_bytes": 5374
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5374,
  "status": "active",
  "title": "S21 \u2014 Closure review (record completed, 2026-12-04)",
  "unit": null,
  "updated_at": "2026-12-15T18:33:38.741352Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Closure Review \u2014 S21 Message construction (the compiled prompt)\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| A required source fails by name before a model call | Met in the delivered head's CI | `crates/domain/tests/prompt_memory.rs` and the readiness tests |\n| The same recipe and facts compile byte-identically | Met in the delivered head's CI | `prompt_memory.rs::the_same_recipe_and_facts_compile_byte_identically_and_a_changed_selection_changes_the_hash` |\n| Changing the card changes the hash; an unrelated tenant's card does not | Met in the delivered head's CI | the same hash test, plus the tenant-scoped store read and its RLS suite |\n| An over-budget section refuses with the measurement | Met in the delivered head's CI | `prompt_compile.rs`, `prompt_memory.rs` and `prompt_request.rs` budget tests |\n| The prompt audit names the compiled text by `(prompt_ref, prompt_sha256)` | Met in the delivered head's CI | `crates/api/tests/copilot_identity.rs` |\n| The build-step receipts | Receipts checked in for steps 3\u201311; the offline gate command is in the plan's `## Gate` | `docs/evidence/S21-WORKPACKAGE.md`, `S21-EXECUTOR.md`, `S21-APPLY.md`, `S21-RUN.md`, `S21-MEMORY.md`, `S21-REQUEST.md`, `S21-HANDOFF.md`, `S21-LAYA.md`, `S21-EXECUTION.md`, `T0-RELEASE-LAYERS.md`; `bash scripts/ci/tests/licence_gated_proofs.sh` |\n| The live model and laya proofs | Script checked in; recorded run receipt absent | two `#[ignore]`d tests in `internal_agent_runtime`; `S21-RUN.md` records the run blocked on a caller licence |\n\nThe plan has no single gate section; its acceptance is \u00a79 and the per-step receipts. The compiled\nprompt, the executor, the applying gate, the work-package run, the episodic memory, the Request\nsource, the handoff, the L1 laya gate and the release layers are present at the head. The live\nregister carries no open rework package for S21.\n\n## Evidence\n\n- `migrations/0030_prompt_catalogue.sql`, `0031_s21_prompt_budget.sql`, `0032_s21_plan_outputs.sql`,\n  `0062_s21_prompt_selection.sql`, `0071_ladder_option_sets.sql` and `0074_organisation_layers.sql`;\n  the `prompt`, `prompt_section`, `decision_option_set`, `decision_option_set_option` and\n  `organisation_layer` tables \u2014 present at the head.\n- `crates/domain/src/{prompt,plan,prompt_audit,ladder}.rs`; `crates/store/src/{prompt,memory,run}.rs`;\n  `crates/actions/src/prompt/*`, `executor/*` and `memory/*` \u2014 present at the head.\n- The checked-in test targets and the per-step receipts above.\n- Statement of Architecture Work and Delivery Contract \u2014 live, board-approved; Phase-G compliance\n  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework\n  packages.\n\n## Open items\n\nNone. Former open item 1 (the two live model and laya proofs) is delivered: with 1-day licence tokens on tenant `nonagentic` (inference-router `01a1e15d-f642-7793-b794-4a22f67b20d4`, laya `01a1e252-ae03-7306-bb48-a82cd9dd76f3`), `internal_agent_runtime --ignored` ran both legs green at deployed `fa3f6da2fb` (2 passed, 0 failed, 89.25 s; `docs/evidence/receipts/2237/S21-live-legs.md`; `verify-claims.py --claim REL.3` OK). Former items 2 and 3 are delivered as recorded on 2026-12-14: `docs/plans/slices/S21-message-construction.md` \u00a7Gate carries `bash scripts/ci/tests/licence_gated_proofs.sh`, and the marker test exists at `crates/actions/tests/card_handoff.rs::moving_an_unbound_delivery_card_into_active_is_refused`. No open item remains for S21.\n\n## Decision\n\nClose the S21 rework project. The five \u00a79 acceptance criteria are checked in and run in CI, the\nstep receipts are in the tree, the architecture contracts and Phase-G review are live, and the\nrework register is zero. The blocked live model/laya proof, the absent gate section and the\nlane-refusal residual are recorded as open items, not fabricated as passes.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.\n\n## Evidence added 2026-12-14\n\n- Former item 2 (no `## Gate`): `docs/plans/slices/S21-message-construction.md` \u00a7Gate carries one\n  reproducing command, `bash scripts/ci/tests/licence_gated_proofs.sh`, asserted by `receipts_check.py licence`.\n- Former item 3 (v1-p66-1 marker): the marker test exists at\n  `crates/actions/tests/card_handoff.rs::moving_an_unbound_delivery_card_into_active_is_refused`\n  (`card_unassigned`), named in `v1-conformance-findings.json`'s `v1-p66-1.resolved_by`.\n- Open item 1 remains: the two live legs are GATED on the owner-minted sealed\n  `inference.token`/`laya.token` (#2237 P5).\n\n## Evidence added 2026-12-15\n\n- Former item 1 (the two live proofs) delivered: with 1-day licence tokens on tenant `nonagentic`\n  (inference-router `01a1e15d-f642-7793-b794-4a22f67b20d4`, laya\n  `01a1e252-ae03-7306-bb48-a82cd9dd76f3`), `internal_agent_runtime --ignored` ran both legs green\n  at deployed `fa3f6da2fb`: `the_live_run_executes_against_the_real_router_and_laya ... ok` and\n  `the_live_model_executes_the_compiled_prompt ... ok` (2 passed, 0 failed, 89.25 s). Provider\n  responses and requests: `docs/evidence/rel3-model-leg.json`,\n  `docs/evidence/rel3-router-laya-leg.json`; receipt\n  `docs/evidence/receipts/2237/S21-live-legs.md`; `verify-claims.py --claim REL.3` OK;\n  `docs/evidence/receipts/2094/P2-licence-gated.md` MEASURED; `licence_gated_proofs.sh` green.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:38.880917Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-4b9f-744c-ac28-a626a24ae4af",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2784a-aae3-716a-929f-4f6af8811365",
      "document_id": "01a2784a-aae3-716a-929f-4f6af8811365",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2784a-aae3-716a-929f-4f6af8811365.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a"
    },
    "sha256": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a",
    "size_bytes": 5374
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5374,
  "status": "active",
  "title": "S21 \u2014 Closure review (record completed, 2026-12-04)",
  "unit": null,
  "updated_at": "2026-12-15T18:33:38.880917Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Closure Review \u2014 S21 Message construction (the compiled prompt)\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| A required source fails by name before a model call | Met in the delivered head's CI | `crates/domain/tests/prompt_memory.rs` and the readiness tests |\n| The same recipe and facts compile byte-identically | Met in the delivered head's CI | `prompt_memory.rs::the_same_recipe_and_facts_compile_byte_identically_and_a_changed_selection_changes_the_hash` |\n| Changing the card changes the hash; an unrelated tenant's card does not | Met in the delivered head's CI | the same hash test, plus the tenant-scoped store read and its RLS suite |\n| An over-budget section refuses with the measurement | Met in the delivered head's CI | `prompt_compile.rs`, `prompt_memory.rs` and `prompt_request.rs` budget tests |\n| The prompt audit names the compiled text by `(prompt_ref, prompt_sha256)` | Met in the delivered head's CI | `crates/api/tests/copilot_identity.rs` |\n| The build-step receipts | Receipts checked in for steps 3\u201311; the offline gate command is in the plan's `## Gate` | `docs/evidence/S21-WORKPACKAGE.md`, `S21-EXECUTOR.md`, `S21-APPLY.md`, `S21-RUN.md`, `S21-MEMORY.md`, `S21-REQUEST.md`, `S21-HANDOFF.md`, `S21-LAYA.md`, `S21-EXECUTION.md`, `T0-RELEASE-LAYERS.md`; `bash scripts/ci/tests/licence_gated_proofs.sh` |\n| The live model and laya proofs | Script checked in; recorded run receipt absent | two `#[ignore]`d tests in `internal_agent_runtime`; `S21-RUN.md` records the run blocked on a caller licence |\n\nThe plan has no single gate section; its acceptance is \u00a79 and the per-step receipts. The compiled\nprompt, the executor, the applying gate, the work-package run, the episodic memory, the Request\nsource, the handoff, the L1 laya gate and the release layers are present at the head. The live\nregister carries no open rework package for S21.\n\n## Evidence\n\n- `migrations/0030_prompt_catalogue.sql`, `0031_s21_prompt_budget.sql`, `0032_s21_plan_outputs.sql`,\n  `0062_s21_prompt_selection.sql`, `0071_ladder_option_sets.sql` and `0074_organisation_layers.sql`;\n  the `prompt`, `prompt_section`, `decision_option_set`, `decision_option_set_option` and\n  `organisation_layer` tables \u2014 present at the head.\n- `crates/domain/src/{prompt,plan,prompt_audit,ladder}.rs`; `crates/store/src/{prompt,memory,run}.rs`;\n  `crates/actions/src/prompt/*`, `executor/*` and `memory/*` \u2014 present at the head.\n- The checked-in test targets and the per-step receipts above.\n- Statement of Architecture Work and Delivery Contract \u2014 live, board-approved; Phase-G compliance\n  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework\n  packages.\n\n## Open items\n\nNone. Former open item 1 (the two live model and laya proofs) is delivered: with 1-day licence tokens on tenant `nonagentic` (inference-router `01a1e15d-f642-7793-b794-4a22f67b20d4`, laya `01a1e252-ae03-7306-bb48-a82cd9dd76f3`), `internal_agent_runtime --ignored` ran both legs green at deployed `fa3f6da2fb` (2 passed, 0 failed, 89.25 s; `docs/evidence/receipts/2237/S21-live-legs.md`; `verify-claims.py --claim REL.3` OK). Former items 2 and 3 are delivered as recorded on 2026-12-14: `docs/plans/slices/S21-message-construction.md` \u00a7Gate carries `bash scripts/ci/tests/licence_gated_proofs.sh`, and the marker test exists at `crates/actions/tests/card_handoff.rs::moving_an_unbound_delivery_card_into_active_is_refused`. No open item remains for S21.\n\n## Decision\n\nClose the S21 rework project. The five \u00a79 acceptance criteria are checked in and run in CI, the\nstep receipts are in the tree, the architecture contracts and Phase-G review are live, and the\nrework register is zero. The blocked live model/laya proof, the absent gate section and the\nlane-refusal residual are recorded as open items, not fabricated as passes.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.\n\n## Evidence added 2026-12-14\n\n- Former item 2 (no `## Gate`): `docs/plans/slices/S21-message-construction.md` \u00a7Gate carries one\n  reproducing command, `bash scripts/ci/tests/licence_gated_proofs.sh`, asserted by `receipts_check.py licence`.\n- Former item 3 (v1-p66-1 marker): the marker test exists at\n  `crates/actions/tests/card_handoff.rs::moving_an_unbound_delivery_card_into_active_is_refused`\n  (`card_unassigned`), named in `v1-conformance-findings.json`'s `v1-p66-1.resolved_by`.\n- Open item 1 remains: the two live legs are GATED on the owner-minted sealed\n  `inference.token`/`laya.token` (#2237 P5).\n\n## Evidence added 2026-12-15\n\n- Former item 1 (the two live proofs) delivered: with 1-day licence tokens on tenant `nonagentic`\n  (inference-router `01a1e15d-f642-7793-b794-4a22f67b20d4`, laya\n  `01a1e252-ae03-7306-bb48-a82cd9dd76f3`), `internal_agent_runtime --ignored` ran both legs green\n  at deployed `fa3f6da2fb`: `the_live_run_executes_against_the_real_router_and_laya ... ok` and\n  `the_live_model_executes_the_compiled_prompt ... ok` (2 passed, 0 failed, 89.25 s). Provider\n  responses and requests: `docs/evidence/rel3-model-leg.json`,\n  `docs/evidence/rel3-router-laya-leg.json`; receipt\n  `docs/evidence/receipts/2237/S21-live-legs.md`; `verify-claims.py --claim REL.3` OK;\n  `docs/evidence/receipts/2094/P2-licence-gated.md` MEASURED; `licence_gated_proofs.sh` green.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:38.880917Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-4b9f-744c-ac28-a626a24ae4af",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2784a-aae3-716a-929f-4f6af8811365",
      "document_id": "01a2784a-aae3-716a-929f-4f6af8811365",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2784a-aae3-716a-929f-4f6af8811365.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a"
    },
    "sha256": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a",
    "size_bytes": 5374
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5374,
  "status": "active",
  "title": "S21 \u2014 Closure review (record completed, 2026-12-04)",
  "unit": null,
  "updated_at": "2026-12-15T18:33:38.880917Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Closure Review \u2014 S18 Kata continuous improvement\n\nProject: S18 \u2014 Kata continuous improvement \u00b7 Tranche 9 \u00b7 Issues #12, #30 \u00b7 Plan:\n`docs/plans/slices/S18-kata-improvement.md` \u00b7 Reopened under the owner's retrospective rework and\nre-certified at the 2026-12-04 record.\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| The `conveyor` arm measures one pinned subject through the public action surface | Met in the delivered head | the producer seam and `apps/server/tests/benchmark_arm.rs`; the run pins `subject_kind`/id (S18 \u00a75) |\n| Two versions compare with an exact McNemar delta | Met in the delivered head | `crates/api/tests/benchmark_trend.rs`; `benchmark_runs.trend` derives the points, no new table |\n| The improvement job does what a person does and records keep/revert | Met live | run `01a253f0-1212-753b-93f2-4a0f48e6a19f`: `keep`, p = 0.0020, 10 candidate-only vs 0 baseline-only, at deployed revision `0e1f1d4c4f4d7020f0a5751dd729c36af34aee95`; `docs/evidence/2026-12-08-s18-verified50-verdict.md` |\n| Screen 14's version-to-version trend and regression flag | Delivered with the S12 surface | the screen rows and `improvement.spec.ts` (S18 \u00a75) |\n| The instrument repair (#1735) admits the case's failing-test material, never the gold patch | Met in the delivered head | the golden-eval-script oracle (50/50 non-empty commands) and the session projection test (S18 \u00a75) |\n\nThe aggregate is built: the arm, the trend query, the improvement job and the screen are live; the\nlive verdict is decisive on the comparable pairs. The project's one open unit, #12, closed\n2026-12-08T09:24:41Z; its reopened acceptance \u2014 a fresh live run at a deployed revision carrying\n#638 with a recorded verdict \u2014 is #1687, closed 2026-12-08T09:24:40Z.\n\n## Evidence\n\n- WBS deliverable \"The kata improvement loop \u2014 a conveyor-arm producer that measures one pinned\n  subject\" `01a22b25-9cdd-76c8-897b-4c7ea4bb209e` \u2014 accepted.\n- Charter gate `01a22b20-3348-7d70-bbb3-0ea73c27ff95`; scope baseline\n  `01a22b25-9deb-7769-9cb3-a544a1631b5e`, schedule `01a22b25-ae78-7c7d-a8ac-2e87d29202a4`, cost\n  `01a22b25-d1d1-7dae-b8e9-ce769b18972e` \u2014 approved.\n- Live delivery contract `01a23d03-271b-7424-9b7e-27c87ae9e65b`; Phase-G compliance review\n  `01a2420e-4ca8-7a90-be7e-9334dc2096ab` \u2014 `consistent` (2026-12-04), citing the published\n  standing delegation.\n- The published output set: project brief, inception/architecture analyses, architecture design and\n  the seven typed artefacts, Statement of Architecture Work, delivery contract, compliance review,\n  WBS, registers, baseline, change control, evidence, user stories and acceptance \u2014 and this\n  closure review.\n- Tranche 9 \u2014 closed; zero open rework packages on the live register; S18 owns no open P0 (the\n  ledger's `v1-s18-1` is resolved by `fa0ba44ac`).\n\n## Open items\n\nNone. The one open unit, #12, closed 2026-12-08T09:24:41Z together with its reopened acceptance #1687, and the live keep/revert clause is met by the recorded `revert` verdict on candidate `01a27814-847d-7e9c-b55b-8307a57f6e8f` against promoted baseline `01a267e2-5377-756e-bb33-c2582f2d60f2` (all_cases p = 0.0013, 16 baseline-only vs 2 candidate-only, resolved 11 / withheld 39). The programme row `01a1d039-0d30-7f95-9d93-30eaabfec6da` reads `status: closed` with no `seed_live_drift`; tranche 9 is closed, the live register carries zero open rework packages, and S18 owns no open P0 (the ledger's `v1-s18-1` is resolved by `fa0ba44ac`). No open item remains.\n\n## Decision\n\nClose S18. Its one open unit landed, the live improvement verdict is decisive and recorded, every\ndeclared output is published, the Phase-G review is consistent, and the register carries no open\nP0. The withheld cases and the seed reconciliation are recorded above; nothing is waived.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded\n2026-12-08.\n\n## Evidence added 2026-12-15\n\n- The live gate's recorded keep/revert clause is met: candidate run\n  `01a27814-847d-7e9c-b55b-8307a57f6e8f` (labelled\n  `conveyor-s18-kata20-tools50-final+failing-test`, agent `s18-kata-baseline` v8, 20 turns,\n  `max_tool_calls 50`, `verdict_metric all_cases`) compared against the promoted baseline\n  `01a267e2-5377-756e-bb33-c2582f2d60f2` recorded the improvement job verdict **`revert`**:\n  `all_cases p = 0.0013` with a negative delta (16 baseline-only vs 2 candidate-only; graded\n  p = 1.0000), resolved 11 / withheld 39. The loop rejected the candidate; the screen's\n  comparison view reads the same `benchmark_runs.compare` numbers (p 0.0013, 16 vs 2).\n- The programme row reconciliation is live: project S18 `01a1d039-0d30-7f95-9d93-30eaabfec6da`\n  reads `status: closed`; `seed/programme.json` also reads `closed` (no `seed_live_drift`).\n- Phase-G review packages remain answered by the 2026-12-04 rework record.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:38.996983Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-4c17-7163-b7f3-94e18036adcb",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a27892-d709-77e3-9ac1-19aa47cc2f8a",
      "document_id": "01a27892-d709-77e3-9ac1-19aa47cc2f8a",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a27892-d709-77e3-9ac1-19aa47cc2f8a.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5"
    },
    "sha256": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5",
    "size_bytes": 4892,
    "unit": "S18"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4892,
  "status": "active",
  "title": "S18 \u2014 Closure review (2026-12-08)",
  "unit": "S18",
  "updated_at": "2026-12-15T18:33:38.996983Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Closure Review \u2014 S18 Kata continuous improvement\n\nProject: S18 \u2014 Kata continuous improvement \u00b7 Tranche 9 \u00b7 Issues #12, #30 \u00b7 Plan:\n`docs/plans/slices/S18-kata-improvement.md` \u00b7 Reopened under the owner's retrospective rework and\nre-certified at the 2026-12-04 record.\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| The `conveyor` arm measures one pinned subject through the public action surface | Met in the delivered head | the producer seam and `apps/server/tests/benchmark_arm.rs`; the run pins `subject_kind`/id (S18 \u00a75) |\n| Two versions compare with an exact McNemar delta | Met in the delivered head | `crates/api/tests/benchmark_trend.rs`; `benchmark_runs.trend` derives the points, no new table |\n| The improvement job does what a person does and records keep/revert | Met live | run `01a253f0-1212-753b-93f2-4a0f48e6a19f`: `keep`, p = 0.0020, 10 candidate-only vs 0 baseline-only, at deployed revision `0e1f1d4c4f4d7020f0a5751dd729c36af34aee95`; `docs/evidence/2026-12-08-s18-verified50-verdict.md` |\n| Screen 14's version-to-version trend and regression flag | Delivered with the S12 surface | the screen rows and `improvement.spec.ts` (S18 \u00a75) |\n| The instrument repair (#1735) admits the case's failing-test material, never the gold patch | Met in the delivered head | the golden-eval-script oracle (50/50 non-empty commands) and the session projection test (S18 \u00a75) |\n\nThe aggregate is built: the arm, the trend query, the improvement job and the screen are live; the\nlive verdict is decisive on the comparable pairs. The project's one open unit, #12, closed\n2026-12-08T09:24:41Z; its reopened acceptance \u2014 a fresh live run at a deployed revision carrying\n#638 with a recorded verdict \u2014 is #1687, closed 2026-12-08T09:24:40Z.\n\n## Evidence\n\n- WBS deliverable \"The kata improvement loop \u2014 a conveyor-arm producer that measures one pinned\n  subject\" `01a22b25-9cdd-76c8-897b-4c7ea4bb209e` \u2014 accepted.\n- Charter gate `01a22b20-3348-7d70-bbb3-0ea73c27ff95`; scope baseline\n  `01a22b25-9deb-7769-9cb3-a544a1631b5e`, schedule `01a22b25-ae78-7c7d-a8ac-2e87d29202a4`, cost\n  `01a22b25-d1d1-7dae-b8e9-ce769b18972e` \u2014 approved.\n- Live delivery contract `01a23d03-271b-7424-9b7e-27c87ae9e65b`; Phase-G compliance review\n  `01a2420e-4ca8-7a90-be7e-9334dc2096ab` \u2014 `consistent` (2026-12-04), citing the published\n  standing delegation.\n- The published output set: project brief, inception/architecture analyses, architecture design and\n  the seven typed artefacts, Statement of Architecture Work, delivery contract, compliance review,\n  WBS, registers, baseline, change control, evidence, user stories and acceptance \u2014 and this\n  closure review.\n- Tranche 9 \u2014 closed; zero open rework packages on the live register; S18 owns no open P0 (the\n  ledger's `v1-s18-1` is resolved by `fa0ba44ac`).\n\n## Open items\n\nNone. The one open unit, #12, closed 2026-12-08T09:24:41Z together with its reopened acceptance #1687, and the live keep/revert clause is met by the recorded `revert` verdict on candidate `01a27814-847d-7e9c-b55b-8307a57f6e8f` against promoted baseline `01a267e2-5377-756e-bb33-c2582f2d60f2` (all_cases p = 0.0013, 16 baseline-only vs 2 candidate-only, resolved 11 / withheld 39). The programme row `01a1d039-0d30-7f95-9d93-30eaabfec6da` reads `status: closed` with no `seed_live_drift`; tranche 9 is closed, the live register carries zero open rework packages, and S18 owns no open P0 (the ledger's `v1-s18-1` is resolved by `fa0ba44ac`). No open item remains.\n\n## Decision\n\nClose S18. Its one open unit landed, the live improvement verdict is decisive and recorded, every\ndeclared output is published, the Phase-G review is consistent, and the register carries no open\nP0. The withheld cases and the seed reconciliation are recorded above; nothing is waived.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded\n2026-12-08.\n\n## Evidence added 2026-12-15\n\n- The live gate's recorded keep/revert clause is met: candidate run\n  `01a27814-847d-7e9c-b55b-8307a57f6e8f` (labelled\n  `conveyor-s18-kata20-tools50-final+failing-test`, agent `s18-kata-baseline` v8, 20 turns,\n  `max_tool_calls 50`, `verdict_metric all_cases`) compared against the promoted baseline\n  `01a267e2-5377-756e-bb33-c2582f2d60f2` recorded the improvement job verdict **`revert`**:\n  `all_cases p = 0.0013` with a negative delta (16 baseline-only vs 2 candidate-only; graded\n  p = 1.0000), resolved 11 / withheld 39. The loop rejected the candidate; the screen's\n  comparison view reads the same `benchmark_runs.compare` numbers (p 0.0013, 16 vs 2).\n- The programme row reconciliation is live: project S18 `01a1d039-0d30-7f95-9d93-30eaabfec6da`\n  reads `status: closed`; `seed/programme.json` also reads `closed` (no `seed_live_drift`).\n- Phase-G review packages remain answered by the 2026-12-04 rework record.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:38.996983Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-4c17-7163-b7f3-94e18036adcb",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a27892-d709-77e3-9ac1-19aa47cc2f8a",
      "document_id": "01a27892-d709-77e3-9ac1-19aa47cc2f8a",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a27892-d709-77e3-9ac1-19aa47cc2f8a.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5"
    },
    "sha256": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5",
    "size_bytes": 4892,
    "unit": "S18"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4892,
  "status": "active",
  "title": "S18 \u2014 Closure review (2026-12-08)",
  "unit": "S18",
  "updated_at": "2026-12-15T18:33:38.996983Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Closure Review \u2014 S21 Message construction (the compiled prompt)\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| A required source fails by name before a model call | Met in the delivered head's CI | `crates/domain/tests/prompt_memory.rs` and the readiness tests |\n| The same recipe and facts compile byte-identically | Met in the delivered head's CI | `prompt_memory.rs::the_same_recipe_and_facts_compile_byte_identically_and_a_changed_selection_changes_the_hash` |\n| Changing the card changes the hash; an unrelated tenant's card does not | Met in the delivered head's CI | the same hash test, plus the tenant-scoped store read and its RLS suite |\n| An over-budget section refuses with the measurement | Met in the delivered head's CI | `prompt_compile.rs`, `prompt_memory.rs` and `prompt_request.rs` budget tests |\n| The prompt audit names the compiled text by `(prompt_ref, prompt_sha256)` | Met in the delivered head's CI | `crates/api/tests/copilot_identity.rs` |\n| The build-step receipts | Receipts checked in for steps 3\u201311; the offline gate command is in the plan's `## Gate` | `docs/evidence/S21-WORKPACKAGE.md`, `S21-EXECUTOR.md`, `S21-APPLY.md`, `S21-RUN.md`, `S21-MEMORY.md`, `S21-REQUEST.md`, `S21-HANDOFF.md`, `S21-LAYA.md`, `S21-EXECUTION.md`, `T0-RELEASE-LAYERS.md`; `bash scripts/ci/tests/licence_gated_proofs.sh` |\n| The live model and laya proofs | Script checked in; recorded run receipt absent | two `#[ignore]`d tests in `internal_agent_runtime`; `S21-RUN.md` records the run blocked on a caller licence |\n\nThe plan has no single gate section; its acceptance is \u00a79 and the per-step receipts. The compiled\nprompt, the executor, the applying gate, the work-package run, the episodic memory, the Request\nsource, the handoff, the L1 laya gate and the release layers are present at the head. The live\nregister carries no open rework package for S21.\n\n## Evidence\n\n- `migrations/0030_prompt_catalogue.sql`, `0031_s21_prompt_budget.sql`, `0032_s21_plan_outputs.sql`,\n  `0062_s21_prompt_selection.sql`, `0071_ladder_option_sets.sql` and `0074_organisation_layers.sql`;\n  the `prompt`, `prompt_section`, `decision_option_set`, `decision_option_set_option` and\n  `organisation_layer` tables \u2014 present at the head.\n- `crates/domain/src/{prompt,plan,prompt_audit,ladder}.rs`; `crates/store/src/{prompt,memory,run}.rs`;\n  `crates/actions/src/prompt/*`, `executor/*` and `memory/*` \u2014 present at the head.\n- The checked-in test targets and the per-step receipts above.\n- Statement of Architecture Work and Delivery Contract \u2014 live, board-approved; Phase-G compliance\n  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework\n  packages.\n\n## Open items\n\nNone. Former open item 1 (the two live model and laya proofs) is delivered: with 1-day licence tokens on tenant `nonagentic` (inference-router `01a1e15d-f642-7793-b794-4a22f67b20d4`, laya `01a1e252-ae03-7306-bb48-a82cd9dd76f3`), `internal_agent_runtime --ignored` ran both legs green at deployed `fa3f6da2fb` (2 passed, 0 failed, 89.25 s; `docs/evidence/receipts/2237/S21-live-legs.md`; `verify-claims.py --claim REL.3` OK). Former items 2 and 3 are delivered as recorded on 2026-12-14: `docs/plans/slices/S21-message-construction.md` \u00a7Gate carries `bash scripts/ci/tests/licence_gated_proofs.sh`, and the marker test exists at `crates/actions/tests/card_handoff.rs::moving_an_unbound_delivery_card_into_active_is_refused`. No open item remains for S21.\n\n## Decision\n\nClose the S21 rework project. The five \u00a79 acceptance criteria are checked in and run in CI, the\nstep receipts are in the tree, the architecture contracts and Phase-G review are live, and the\nrework register is zero. The blocked live model/laya proof, the absent gate section and the\nlane-refusal residual are recorded as open items, not fabricated as passes.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.\n\n## Evidence added 2026-12-14\n\n- Former item 2 (no `## Gate`): `docs/plans/slices/S21-message-construction.md` \u00a7Gate carries one\n  reproducing command, `bash scripts/ci/tests/licence_gated_proofs.sh`, asserted by `receipts_check.py licence`.\n- Former item 3 (v1-p66-1 marker): the marker test exists at\n  `crates/actions/tests/card_handoff.rs::moving_an_unbound_delivery_card_into_active_is_refused`\n  (`card_unassigned`), named in `v1-conformance-findings.json`'s `v1-p66-1.resolved_by`.\n- Open item 1 remains: the two live legs are GATED on the owner-minted sealed\n  `inference.token`/`laya.token` (#2237 P5).\n\n## Evidence added 2026-12-15\n\n- Former item 1 (the two live proofs) delivered: with 1-day licence tokens on tenant `nonagentic`\n  (inference-router `01a1e15d-f642-7793-b794-4a22f67b20d4`, laya\n  `01a1e252-ae03-7306-bb48-a82cd9dd76f3`), `internal_agent_runtime --ignored` ran both legs green\n  at deployed `fa3f6da2fb`: `the_live_run_executes_against_the_real_router_and_laya ... ok` and\n  `the_live_model_executes_the_compiled_prompt ... ok` (2 passed, 0 failed, 89.25 s). Provider\n  responses and requests: `docs/evidence/rel3-model-leg.json`,\n  `docs/evidence/rel3-router-laya-leg.json`; receipt\n  `docs/evidence/receipts/2237/S21-live-legs.md`; `verify-claims.py --claim REL.3` OK;\n  `docs/evidence/receipts/2094/P2-licence-gated.md` MEASURED; `licence_gated_proofs.sh` green.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:38.741352Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-4b14-7663-8f34-ce7285b75a8a",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2784a-8b69-7208-ad61-a565fc30ef07",
      "document_id": "01a2784a-8b69-7208-ad61-a565fc30ef07",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2784a-8b69-7208-ad61-a565fc30ef07.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a"
    },
    "sha256": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a",
    "size_bytes": 5374
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
  "publish_requested_at": "2026-12-15T18:33:42.454699Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5374,
  "status": "active",
  "title": "S21 \u2014 Closure review (record completed, 2026-12-04)",
  "unit": null,
  "updated_at": "2026-12-15T18:33:42.454699Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Closure Review \u2014 S21 Message construction (the compiled prompt)\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| A required source fails by name before a model call | Met in the delivered head's CI | `crates/domain/tests/prompt_memory.rs` and the readiness tests |\n| The same recipe and facts compile byte-identically | Met in the delivered head's CI | `prompt_memory.rs::the_same_recipe_and_facts_compile_byte_identically_and_a_changed_selection_changes_the_hash` |\n| Changing the card changes the hash; an unrelated tenant's card does not | Met in the delivered head's CI | the same hash test, plus the tenant-scoped store read and its RLS suite |\n| An over-budget section refuses with the measurement | Met in the delivered head's CI | `prompt_compile.rs`, `prompt_memory.rs` and `prompt_request.rs` budget tests |\n| The prompt audit names the compiled text by `(prompt_ref, prompt_sha256)` | Met in the delivered head's CI | `crates/api/tests/copilot_identity.rs` |\n| The build-step receipts | Receipts checked in for steps 3\u201311; the offline gate command is in the plan's `## Gate` | `docs/evidence/S21-WORKPACKAGE.md`, `S21-EXECUTOR.md`, `S21-APPLY.md`, `S21-RUN.md`, `S21-MEMORY.md`, `S21-REQUEST.md`, `S21-HANDOFF.md`, `S21-LAYA.md`, `S21-EXECUTION.md`, `T0-RELEASE-LAYERS.md`; `bash scripts/ci/tests/licence_gated_proofs.sh` |\n| The live model and laya proofs | Script checked in; recorded run receipt absent | two `#[ignore]`d tests in `internal_agent_runtime`; `S21-RUN.md` records the run blocked on a caller licence |\n\nThe plan has no single gate section; its acceptance is \u00a79 and the per-step receipts. The compiled\nprompt, the executor, the applying gate, the work-package run, the episodic memory, the Request\nsource, the handoff, the L1 laya gate and the release layers are present at the head. The live\nregister carries no open rework package for S21.\n\n## Evidence\n\n- `migrations/0030_prompt_catalogue.sql`, `0031_s21_prompt_budget.sql`, `0032_s21_plan_outputs.sql`,\n  `0062_s21_prompt_selection.sql`, `0071_ladder_option_sets.sql` and `0074_organisation_layers.sql`;\n  the `prompt`, `prompt_section`, `decision_option_set`, `decision_option_set_option` and\n  `organisation_layer` tables \u2014 present at the head.\n- `crates/domain/src/{prompt,plan,prompt_audit,ladder}.rs`; `crates/store/src/{prompt,memory,run}.rs`;\n  `crates/actions/src/prompt/*`, `executor/*` and `memory/*` \u2014 present at the head.\n- The checked-in test targets and the per-step receipts above.\n- Statement of Architecture Work and Delivery Contract \u2014 live, board-approved; Phase-G compliance\n  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework\n  packages.\n\n## Open items\n\nNone. Former open item 1 (the two live model and laya proofs) is delivered: with 1-day licence tokens on tenant `nonagentic` (inference-router `01a1e15d-f642-7793-b794-4a22f67b20d4`, laya `01a1e252-ae03-7306-bb48-a82cd9dd76f3`), `internal_agent_runtime --ignored` ran both legs green at deployed `fa3f6da2fb` (2 passed, 0 failed, 89.25 s; `docs/evidence/receipts/2237/S21-live-legs.md`; `verify-claims.py --claim REL.3` OK). Former items 2 and 3 are delivered as recorded on 2026-12-14: `docs/plans/slices/S21-message-construction.md` \u00a7Gate carries `bash scripts/ci/tests/licence_gated_proofs.sh`, and the marker test exists at `crates/actions/tests/card_handoff.rs::moving_an_unbound_delivery_card_into_active_is_refused`. No open item remains for S21.\n\n## Decision\n\nClose the S21 rework project. The five \u00a79 acceptance criteria are checked in and run in CI, the\nstep receipts are in the tree, the architecture contracts and Phase-G review are live, and the\nrework register is zero. The blocked live model/laya proof, the absent gate section and the\nlane-refusal residual are recorded as open items, not fabricated as passes.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.\n\n## Evidence added 2026-12-14\n\n- Former item 2 (no `## Gate`): `docs/plans/slices/S21-message-construction.md` \u00a7Gate carries one\n  reproducing command, `bash scripts/ci/tests/licence_gated_proofs.sh`, asserted by `receipts_check.py licence`.\n- Former item 3 (v1-p66-1 marker): the marker test exists at\n  `crates/actions/tests/card_handoff.rs::moving_an_unbound_delivery_card_into_active_is_refused`\n  (`card_unassigned`), named in `v1-conformance-findings.json`'s `v1-p66-1.resolved_by`.\n- Open item 1 remains: the two live legs are GATED on the owner-minted sealed\n  `inference.token`/`laya.token` (#2237 P5).\n\n## Evidence added 2026-12-15\n\n- Former item 1 (the two live proofs) delivered: with 1-day licence tokens on tenant `nonagentic`\n  (inference-router `01a1e15d-f642-7793-b794-4a22f67b20d4`, laya\n  `01a1e252-ae03-7306-bb48-a82cd9dd76f3`), `internal_agent_runtime --ignored` ran both legs green\n  at deployed `fa3f6da2fb`: `the_live_run_executes_against_the_real_router_and_laya ... ok` and\n  `the_live_model_executes_the_compiled_prompt ... ok` (2 passed, 0 failed, 89.25 s). Provider\n  responses and requests: `docs/evidence/rel3-model-leg.json`,\n  `docs/evidence/rel3-router-laya-leg.json`; receipt\n  `docs/evidence/receipts/2237/S21-live-legs.md`; `verify-claims.py --claim REL.3` OK;\n  `docs/evidence/receipts/2094/P2-licence-gated.md` MEASURED; `licence_gated_proofs.sh` green.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:38.741352Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-4b14-7663-8f34-ce7285b75a8a",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2784a-8b69-7208-ad61-a565fc30ef07",
      "document_id": "01a2784a-8b69-7208-ad61-a565fc30ef07",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2784a-8b69-7208-ad61-a565fc30ef07.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a"
    },
    "sha256": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a",
    "size_bytes": 5374
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
  "publish_requested_at": "2026-12-15T18:33:42.454699Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5374,
  "status": "active",
  "title": "S21 \u2014 Closure review (record completed, 2026-12-04)",
  "unit": null,
  "updated_at": "2026-12-15T18:33:42.454699Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Closure Review \u2014 S21 Message construction (the compiled prompt)\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| A required source fails by name before a model call | Met in the delivered head's CI | `crates/domain/tests/prompt_memory.rs` and the readiness tests |\n| The same recipe and facts compile byte-identically | Met in the delivered head's CI | `prompt_memory.rs::the_same_recipe_and_facts_compile_byte_identically_and_a_changed_selection_changes_the_hash` |\n| Changing the card changes the hash; an unrelated tenant's card does not | Met in the delivered head's CI | the same hash test, plus the tenant-scoped store read and its RLS suite |\n| An over-budget section refuses with the measurement | Met in the delivered head's CI | `prompt_compile.rs`, `prompt_memory.rs` and `prompt_request.rs` budget tests |\n| The prompt audit names the compiled text by `(prompt_ref, prompt_sha256)` | Met in the delivered head's CI | `crates/api/tests/copilot_identity.rs` |\n| The build-step receipts | Receipts checked in for steps 3\u201311; the offline gate command is in the plan's `## Gate` | `docs/evidence/S21-WORKPACKAGE.md`, `S21-EXECUTOR.md`, `S21-APPLY.md`, `S21-RUN.md`, `S21-MEMORY.md`, `S21-REQUEST.md`, `S21-HANDOFF.md`, `S21-LAYA.md`, `S21-EXECUTION.md`, `T0-RELEASE-LAYERS.md`; `bash scripts/ci/tests/licence_gated_proofs.sh` |\n| The live model and laya proofs | Script checked in; recorded run receipt absent | two `#[ignore]`d tests in `internal_agent_runtime`; `S21-RUN.md` records the run blocked on a caller licence |\n\nThe plan has no single gate section; its acceptance is \u00a79 and the per-step receipts. The compiled\nprompt, the executor, the applying gate, the work-package run, the episodic memory, the Request\nsource, the handoff, the L1 laya gate and the release layers are present at the head. The live\nregister carries no open rework package for S21.\n\n## Evidence\n\n- `migrations/0030_prompt_catalogue.sql`, `0031_s21_prompt_budget.sql`, `0032_s21_plan_outputs.sql`,\n  `0062_s21_prompt_selection.sql`, `0071_ladder_option_sets.sql` and `0074_organisation_layers.sql`;\n  the `prompt`, `prompt_section`, `decision_option_set`, `decision_option_set_option` and\n  `organisation_layer` tables \u2014 present at the head.\n- `crates/domain/src/{prompt,plan,prompt_audit,ladder}.rs`; `crates/store/src/{prompt,memory,run}.rs`;\n  `crates/actions/src/prompt/*`, `executor/*` and `memory/*` \u2014 present at the head.\n- The checked-in test targets and the per-step receipts above.\n- Statement of Architecture Work and Delivery Contract \u2014 live, board-approved; Phase-G compliance\n  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework\n  packages.\n\n## Open items\n\nNone. Former open item 1 (the two live model and laya proofs) is delivered: with 1-day licence tokens on tenant `nonagentic` (inference-router `01a1e15d-f642-7793-b794-4a22f67b20d4`, laya `01a1e252-ae03-7306-bb48-a82cd9dd76f3`), `internal_agent_runtime --ignored` ran both legs green at deployed `fa3f6da2fb` (2 passed, 0 failed, 89.25 s; `docs/evidence/receipts/2237/S21-live-legs.md`; `verify-claims.py --claim REL.3` OK). Former items 2 and 3 are delivered as recorded on 2026-12-14: `docs/plans/slices/S21-message-construction.md` \u00a7Gate carries `bash scripts/ci/tests/licence_gated_proofs.sh`, and the marker test exists at `crates/actions/tests/card_handoff.rs::moving_an_unbound_delivery_card_into_active_is_refused`. No open item remains for S21.\n\n## Decision\n\nClose the S21 rework project. The five \u00a79 acceptance criteria are checked in and run in CI, the\nstep receipts are in the tree, the architecture contracts and Phase-G review are live, and the\nrework register is zero. The blocked live model/laya proof, the absent gate section and the\nlane-refusal residual are recorded as open items, not fabricated as passes.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.\n\n## Evidence added 2026-12-14\n\n- Former item 2 (no `## Gate`): `docs/plans/slices/S21-message-construction.md` \u00a7Gate carries one\n  reproducing command, `bash scripts/ci/tests/licence_gated_proofs.sh`, asserted by `receipts_check.py licence`.\n- Former item 3 (v1-p66-1 marker): the marker test exists at\n  `crates/actions/tests/card_handoff.rs::moving_an_unbound_delivery_card_into_active_is_refused`\n  (`card_unassigned`), named in `v1-conformance-findings.json`'s `v1-p66-1.resolved_by`.\n- Open item 1 remains: the two live legs are GATED on the owner-minted sealed\n  `inference.token`/`laya.token` (#2237 P5).\n\n## Evidence added 2026-12-15\n\n- Former item 1 (the two live proofs) delivered: with 1-day licence tokens on tenant `nonagentic`\n  (inference-router `01a1e15d-f642-7793-b794-4a22f67b20d4`, laya\n  `01a1e252-ae03-7306-bb48-a82cd9dd76f3`), `internal_agent_runtime --ignored` ran both legs green\n  at deployed `fa3f6da2fb`: `the_live_run_executes_against_the_real_router_and_laya ... ok` and\n  `the_live_model_executes_the_compiled_prompt ... ok` (2 passed, 0 failed, 89.25 s). Provider\n  responses and requests: `docs/evidence/rel3-model-leg.json`,\n  `docs/evidence/rel3-router-laya-leg.json`; receipt\n  `docs/evidence/receipts/2237/S21-live-legs.md`; `verify-claims.py --claim REL.3` OK;\n  `docs/evidence/receipts/2094/P2-licence-gated.md` MEASURED; `licence_gated_proofs.sh` green.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:38.880917Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-4b9f-744c-ac28-a626a24ae4af",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2784a-aae3-716a-929f-4f6af8811365",
      "document_id": "01a2784a-aae3-716a-929f-4f6af8811365",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2784a-aae3-716a-929f-4f6af8811365.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a"
    },
    "sha256": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a",
    "size_bytes": 5374
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
  "publish_requested_at": "2026-12-15T18:33:42.791360Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5374,
  "status": "active",
  "title": "S21 \u2014 Closure review (record completed, 2026-12-04)",
  "unit": null,
  "updated_at": "2026-12-15T18:33:42.791360Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Closure Review \u2014 S21 Message construction (the compiled prompt)\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| A required source fails by name before a model call | Met in the delivered head's CI | `crates/domain/tests/prompt_memory.rs` and the readiness tests |\n| The same recipe and facts compile byte-identically | Met in the delivered head's CI | `prompt_memory.rs::the_same_recipe_and_facts_compile_byte_identically_and_a_changed_selection_changes_the_hash` |\n| Changing the card changes the hash; an unrelated tenant's card does not | Met in the delivered head's CI | the same hash test, plus the tenant-scoped store read and its RLS suite |\n| An over-budget section refuses with the measurement | Met in the delivered head's CI | `prompt_compile.rs`, `prompt_memory.rs` and `prompt_request.rs` budget tests |\n| The prompt audit names the compiled text by `(prompt_ref, prompt_sha256)` | Met in the delivered head's CI | `crates/api/tests/copilot_identity.rs` |\n| The build-step receipts | Receipts checked in for steps 3\u201311; the offline gate command is in the plan's `## Gate` | `docs/evidence/S21-WORKPACKAGE.md`, `S21-EXECUTOR.md`, `S21-APPLY.md`, `S21-RUN.md`, `S21-MEMORY.md`, `S21-REQUEST.md`, `S21-HANDOFF.md`, `S21-LAYA.md`, `S21-EXECUTION.md`, `T0-RELEASE-LAYERS.md`; `bash scripts/ci/tests/licence_gated_proofs.sh` |\n| The live model and laya proofs | Script checked in; recorded run receipt absent | two `#[ignore]`d tests in `internal_agent_runtime`; `S21-RUN.md` records the run blocked on a caller licence |\n\nThe plan has no single gate section; its acceptance is \u00a79 and the per-step receipts. The compiled\nprompt, the executor, the applying gate, the work-package run, the episodic memory, the Request\nsource, the handoff, the L1 laya gate and the release layers are present at the head. The live\nregister carries no open rework package for S21.\n\n## Evidence\n\n- `migrations/0030_prompt_catalogue.sql`, `0031_s21_prompt_budget.sql`, `0032_s21_plan_outputs.sql`,\n  `0062_s21_prompt_selection.sql`, `0071_ladder_option_sets.sql` and `0074_organisation_layers.sql`;\n  the `prompt`, `prompt_section`, `decision_option_set`, `decision_option_set_option` and\n  `organisation_layer` tables \u2014 present at the head.\n- `crates/domain/src/{prompt,plan,prompt_audit,ladder}.rs`; `crates/store/src/{prompt,memory,run}.rs`;\n  `crates/actions/src/prompt/*`, `executor/*` and `memory/*` \u2014 present at the head.\n- The checked-in test targets and the per-step receipts above.\n- Statement of Architecture Work and Delivery Contract \u2014 live, board-approved; Phase-G compliance\n  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework\n  packages.\n\n## Open items\n\nNone. Former open item 1 (the two live model and laya proofs) is delivered: with 1-day licence tokens on tenant `nonagentic` (inference-router `01a1e15d-f642-7793-b794-4a22f67b20d4`, laya `01a1e252-ae03-7306-bb48-a82cd9dd76f3`), `internal_agent_runtime --ignored` ran both legs green at deployed `fa3f6da2fb` (2 passed, 0 failed, 89.25 s; `docs/evidence/receipts/2237/S21-live-legs.md`; `verify-claims.py --claim REL.3` OK). Former items 2 and 3 are delivered as recorded on 2026-12-14: `docs/plans/slices/S21-message-construction.md` \u00a7Gate carries `bash scripts/ci/tests/licence_gated_proofs.sh`, and the marker test exists at `crates/actions/tests/card_handoff.rs::moving_an_unbound_delivery_card_into_active_is_refused`. No open item remains for S21.\n\n## Decision\n\nClose the S21 rework project. The five \u00a79 acceptance criteria are checked in and run in CI, the\nstep receipts are in the tree, the architecture contracts and Phase-G review are live, and the\nrework register is zero. The blocked live model/laya proof, the absent gate section and the\nlane-refusal residual are recorded as open items, not fabricated as passes.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.\n\n## Evidence added 2026-12-14\n\n- Former item 2 (no `## Gate`): `docs/plans/slices/S21-message-construction.md` \u00a7Gate carries one\n  reproducing command, `bash scripts/ci/tests/licence_gated_proofs.sh`, asserted by `receipts_check.py licence`.\n- Former item 3 (v1-p66-1 marker): the marker test exists at\n  `crates/actions/tests/card_handoff.rs::moving_an_unbound_delivery_card_into_active_is_refused`\n  (`card_unassigned`), named in `v1-conformance-findings.json`'s `v1-p66-1.resolved_by`.\n- Open item 1 remains: the two live legs are GATED on the owner-minted sealed\n  `inference.token`/`laya.token` (#2237 P5).\n\n## Evidence added 2026-12-15\n\n- Former item 1 (the two live proofs) delivered: with 1-day licence tokens on tenant `nonagentic`\n  (inference-router `01a1e15d-f642-7793-b794-4a22f67b20d4`, laya\n  `01a1e252-ae03-7306-bb48-a82cd9dd76f3`), `internal_agent_runtime --ignored` ran both legs green\n  at deployed `fa3f6da2fb`: `the_live_run_executes_against_the_real_router_and_laya ... ok` and\n  `the_live_model_executes_the_compiled_prompt ... ok` (2 passed, 0 failed, 89.25 s). Provider\n  responses and requests: `docs/evidence/rel3-model-leg.json`,\n  `docs/evidence/rel3-router-laya-leg.json`; receipt\n  `docs/evidence/receipts/2237/S21-live-legs.md`; `verify-claims.py --claim REL.3` OK;\n  `docs/evidence/receipts/2094/P2-licence-gated.md` MEASURED; `licence_gated_proofs.sh` green.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:38.880917Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-4b9f-744c-ac28-a626a24ae4af",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2784a-aae3-716a-929f-4f6af8811365",
      "document_id": "01a2784a-aae3-716a-929f-4f6af8811365",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a2784a-aae3-716a-929f-4f6af8811365.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a"
    },
    "sha256": "5404e086b424313577097205532e9a0f6cb4fe2d2ade24bc5f99d3c4b0aeba3a",
    "size_bytes": 5374
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
  "publish_requested_at": "2026-12-15T18:33:42.791360Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5374,
  "status": "active",
  "title": "S21 \u2014 Closure review (record completed, 2026-12-04)",
  "unit": null,
  "updated_at": "2026-12-15T18:33:42.791360Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Closure Review \u2014 S18 Kata continuous improvement\n\nProject: S18 \u2014 Kata continuous improvement \u00b7 Tranche 9 \u00b7 Issues #12, #30 \u00b7 Plan:\n`docs/plans/slices/S18-kata-improvement.md` \u00b7 Reopened under the owner's retrospective rework and\nre-certified at the 2026-12-04 record.\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| The `conveyor` arm measures one pinned subject through the public action surface | Met in the delivered head | the producer seam and `apps/server/tests/benchmark_arm.rs`; the run pins `subject_kind`/id (S18 \u00a75) |\n| Two versions compare with an exact McNemar delta | Met in the delivered head | `crates/api/tests/benchmark_trend.rs`; `benchmark_runs.trend` derives the points, no new table |\n| The improvement job does what a person does and records keep/revert | Met live | run `01a253f0-1212-753b-93f2-4a0f48e6a19f`: `keep`, p = 0.0020, 10 candidate-only vs 0 baseline-only, at deployed revision `0e1f1d4c4f4d7020f0a5751dd729c36af34aee95`; `docs/evidence/2026-12-08-s18-verified50-verdict.md` |\n| Screen 14's version-to-version trend and regression flag | Delivered with the S12 surface | the screen rows and `improvement.spec.ts` (S18 \u00a75) |\n| The instrument repair (#1735) admits the case's failing-test material, never the gold patch | Met in the delivered head | the golden-eval-script oracle (50/50 non-empty commands) and the session projection test (S18 \u00a75) |\n\nThe aggregate is built: the arm, the trend query, the improvement job and the screen are live; the\nlive verdict is decisive on the comparable pairs. The project's one open unit, #12, closed\n2026-12-08T09:24:41Z; its reopened acceptance \u2014 a fresh live run at a deployed revision carrying\n#638 with a recorded verdict \u2014 is #1687, closed 2026-12-08T09:24:40Z.\n\n## Evidence\n\n- WBS deliverable \"The kata improvement loop \u2014 a conveyor-arm producer that measures one pinned\n  subject\" `01a22b25-9cdd-76c8-897b-4c7ea4bb209e` \u2014 accepted.\n- Charter gate `01a22b20-3348-7d70-bbb3-0ea73c27ff95`; scope baseline\n  `01a22b25-9deb-7769-9cb3-a544a1631b5e`, schedule `01a22b25-ae78-7c7d-a8ac-2e87d29202a4`, cost\n  `01a22b25-d1d1-7dae-b8e9-ce769b18972e` \u2014 approved.\n- Live delivery contract `01a23d03-271b-7424-9b7e-27c87ae9e65b`; Phase-G compliance review\n  `01a2420e-4ca8-7a90-be7e-9334dc2096ab` \u2014 `consistent` (2026-12-04), citing the published\n  standing delegation.\n- The published output set: project brief, inception/architecture analyses, architecture design and\n  the seven typed artefacts, Statement of Architecture Work, delivery contract, compliance review,\n  WBS, registers, baseline, change control, evidence, user stories and acceptance \u2014 and this\n  closure review.\n- Tranche 9 \u2014 closed; zero open rework packages on the live register; S18 owns no open P0 (the\n  ledger's `v1-s18-1` is resolved by `fa0ba44ac`).\n\n## Open items\n\nNone. The one open unit, #12, closed 2026-12-08T09:24:41Z together with its reopened acceptance #1687, and the live keep/revert clause is met by the recorded `revert` verdict on candidate `01a27814-847d-7e9c-b55b-8307a57f6e8f` against promoted baseline `01a267e2-5377-756e-bb33-c2582f2d60f2` (all_cases p = 0.0013, 16 baseline-only vs 2 candidate-only, resolved 11 / withheld 39). The programme row `01a1d039-0d30-7f95-9d93-30eaabfec6da` reads `status: closed` with no `seed_live_drift`; tranche 9 is closed, the live register carries zero open rework packages, and S18 owns no open P0 (the ledger's `v1-s18-1` is resolved by `fa0ba44ac`). No open item remains.\n\n## Decision\n\nClose S18. Its one open unit landed, the live improvement verdict is decisive and recorded, every\ndeclared output is published, the Phase-G review is consistent, and the register carries no open\nP0. The withheld cases and the seed reconciliation are recorded above; nothing is waived.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded\n2026-12-08.\n\n## Evidence added 2026-12-15\n\n- The live gate's recorded keep/revert clause is met: candidate run\n  `01a27814-847d-7e9c-b55b-8307a57f6e8f` (labelled\n  `conveyor-s18-kata20-tools50-final+failing-test`, agent `s18-kata-baseline` v8, 20 turns,\n  `max_tool_calls 50`, `verdict_metric all_cases`) compared against the promoted baseline\n  `01a267e2-5377-756e-bb33-c2582f2d60f2` recorded the improvement job verdict **`revert`**:\n  `all_cases p = 0.0013` with a negative delta (16 baseline-only vs 2 candidate-only; graded\n  p = 1.0000), resolved 11 / withheld 39. The loop rejected the candidate; the screen's\n  comparison view reads the same `benchmark_runs.compare` numbers (p 0.0013, 16 vs 2).\n- The programme row reconciliation is live: project S18 `01a1d039-0d30-7f95-9d93-30eaabfec6da`\n  reads `status: closed`; `seed/programme.json` also reads `closed` (no `seed_live_drift`).\n- Phase-G review packages remain answered by the 2026-12-04 rework record.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:38.996983Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-4c17-7163-b7f3-94e18036adcb",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a27892-d709-77e3-9ac1-19aa47cc2f8a",
      "document_id": "01a27892-d709-77e3-9ac1-19aa47cc2f8a",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a27892-d709-77e3-9ac1-19aa47cc2f8a.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5"
    },
    "sha256": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5",
    "size_bytes": 4892,
    "unit": "S18"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
  "publish_requested_at": "2026-12-15T18:33:43.168549Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4892,
  "status": "active",
  "title": "S18 \u2014 Closure review (2026-12-08)",
  "unit": "S18",
  "updated_at": "2026-12-15T18:33:43.168549Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Closure Review \u2014 S18 Kata continuous improvement\n\nProject: S18 \u2014 Kata continuous improvement \u00b7 Tranche 9 \u00b7 Issues #12, #30 \u00b7 Plan:\n`docs/plans/slices/S18-kata-improvement.md` \u00b7 Reopened under the owner's retrospective rework and\nre-certified at the 2026-12-04 record.\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| The `conveyor` arm measures one pinned subject through the public action surface | Met in the delivered head | the producer seam and `apps/server/tests/benchmark_arm.rs`; the run pins `subject_kind`/id (S18 \u00a75) |\n| Two versions compare with an exact McNemar delta | Met in the delivered head | `crates/api/tests/benchmark_trend.rs`; `benchmark_runs.trend` derives the points, no new table |\n| The improvement job does what a person does and records keep/revert | Met live | run `01a253f0-1212-753b-93f2-4a0f48e6a19f`: `keep`, p = 0.0020, 10 candidate-only vs 0 baseline-only, at deployed revision `0e1f1d4c4f4d7020f0a5751dd729c36af34aee95`; `docs/evidence/2026-12-08-s18-verified50-verdict.md` |\n| Screen 14's version-to-version trend and regression flag | Delivered with the S12 surface | the screen rows and `improvement.spec.ts` (S18 \u00a75) |\n| The instrument repair (#1735) admits the case's failing-test material, never the gold patch | Met in the delivered head | the golden-eval-script oracle (50/50 non-empty commands) and the session projection test (S18 \u00a75) |\n\nThe aggregate is built: the arm, the trend query, the improvement job and the screen are live; the\nlive verdict is decisive on the comparable pairs. The project's one open unit, #12, closed\n2026-12-08T09:24:41Z; its reopened acceptance \u2014 a fresh live run at a deployed revision carrying\n#638 with a recorded verdict \u2014 is #1687, closed 2026-12-08T09:24:40Z.\n\n## Evidence\n\n- WBS deliverable \"The kata improvement loop \u2014 a conveyor-arm producer that measures one pinned\n  subject\" `01a22b25-9cdd-76c8-897b-4c7ea4bb209e` \u2014 accepted.\n- Charter gate `01a22b20-3348-7d70-bbb3-0ea73c27ff95`; scope baseline\n  `01a22b25-9deb-7769-9cb3-a544a1631b5e`, schedule `01a22b25-ae78-7c7d-a8ac-2e87d29202a4`, cost\n  `01a22b25-d1d1-7dae-b8e9-ce769b18972e` \u2014 approved.\n- Live delivery contract `01a23d03-271b-7424-9b7e-27c87ae9e65b`; Phase-G compliance review\n  `01a2420e-4ca8-7a90-be7e-9334dc2096ab` \u2014 `consistent` (2026-12-04), citing the published\n  standing delegation.\n- The published output set: project brief, inception/architecture analyses, architecture design and\n  the seven typed artefacts, Statement of Architecture Work, delivery contract, compliance review,\n  WBS, registers, baseline, change control, evidence, user stories and acceptance \u2014 and this\n  closure review.\n- Tranche 9 \u2014 closed; zero open rework packages on the live register; S18 owns no open P0 (the\n  ledger's `v1-s18-1` is resolved by `fa0ba44ac`).\n\n## Open items\n\nNone. The one open unit, #12, closed 2026-12-08T09:24:41Z together with its reopened acceptance #1687, and the live keep/revert clause is met by the recorded `revert` verdict on candidate `01a27814-847d-7e9c-b55b-8307a57f6e8f` against promoted baseline `01a267e2-5377-756e-bb33-c2582f2d60f2` (all_cases p = 0.0013, 16 baseline-only vs 2 candidate-only, resolved 11 / withheld 39). The programme row `01a1d039-0d30-7f95-9d93-30eaabfec6da` reads `status: closed` with no `seed_live_drift`; tranche 9 is closed, the live register carries zero open rework packages, and S18 owns no open P0 (the ledger's `v1-s18-1` is resolved by `fa0ba44ac`). No open item remains.\n\n## Decision\n\nClose S18. Its one open unit landed, the live improvement verdict is decisive and recorded, every\ndeclared output is published, the Phase-G review is consistent, and the register carries no open\nP0. The withheld cases and the seed reconciliation are recorded above; nothing is waived.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded\n2026-12-08.\n\n## Evidence added 2026-12-15\n\n- The live gate's recorded keep/revert clause is met: candidate run\n  `01a27814-847d-7e9c-b55b-8307a57f6e8f` (labelled\n  `conveyor-s18-kata20-tools50-final+failing-test`, agent `s18-kata-baseline` v8, 20 turns,\n  `max_tool_calls 50`, `verdict_metric all_cases`) compared against the promoted baseline\n  `01a267e2-5377-756e-bb33-c2582f2d60f2` recorded the improvement job verdict **`revert`**:\n  `all_cases p = 0.0013` with a negative delta (16 baseline-only vs 2 candidate-only; graded\n  p = 1.0000), resolved 11 / withheld 39. The loop rejected the candidate; the screen's\n  comparison view reads the same `benchmark_runs.compare` numbers (p 0.0013, 16 vs 2).\n- The programme row reconciliation is live: project S18 `01a1d039-0d30-7f95-9d93-30eaabfec6da`\n  reads `status: closed`; `seed/programme.json` also reads `closed` (no `seed_live_drift`).\n- Phase-G review packages remain answered by the 2026-12-04 rework record.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:38.996983Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-4c17-7163-b7f3-94e18036adcb",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a27892-d709-77e3-9ac1-19aa47cc2f8a",
      "document_id": "01a27892-d709-77e3-9ac1-19aa47cc2f8a",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a27892-d709-77e3-9ac1-19aa47cc2f8a.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5"
    },
    "sha256": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5",
    "size_bytes": 4892,
    "unit": "S18"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
  "publish_requested_at": "2026-12-15T18:33:43.168549Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4892,
  "status": "active",
  "title": "S18 \u2014 Closure review (2026-12-08)",
  "unit": "S18",
  "updated_at": "2026-12-15T18:33:43.168549Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:33:46.321368Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a2784a-8b69-7208-ad61-a565fc30ef07 as a new version with the same body (sha256 5404e086b424), then publish 01a27afb-4b14-7663-8f34-ce7285b75a8a under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27afb-695e-7354-b0a8-3bea2404f7b9",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27afb-4b14-7663-8f34-ce7285b75a8a",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27afb-4b14-7663-8f34-ce7285b75a8a",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:33:46.321368Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a2784a-8b69-7208-ad61-a565fc30ef07 as a new version with the same body (sha256 5404e086b424), then publish 01a27afb-4b14-7663-8f34-ce7285b75a8a under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27afb-695e-7354-b0a8-3bea2404f7b9",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27afb-4b14-7663-8f34-ce7285b75a8a",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27afb-4b14-7663-8f34-ce7285b75a8a",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:33:47.088599Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a27892-d709-77e3-9ac1-19aa47cc2f8a as a new version with the same body (sha256 e831b6012c1a), then publish 01a27afb-4c17-7163-b7f3-94e18036adcb under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27afb-6c53-7e44-b9bd-3128ab24881b",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27afb-4c17-7163-b7f3-94e18036adcb",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27afb-4c17-7163-b7f3-94e18036adcb",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:33:47.088599Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a27892-d709-77e3-9ac1-19aa47cc2f8a as a new version with the same body (sha256 e831b6012c1a), then publish 01a27afb-4c17-7163-b7f3-94e18036adcb under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27afb-6c53-7e44-b9bd-3128ab24881b",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27afb-4c17-7163-b7f3-94e18036adcb",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27afb-4c17-7163-b7f3-94e18036adcb",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:33:46.737680Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a2784a-aae3-716a-929f-4f6af8811365 as a new version with the same body (sha256 5404e086b424), then publish 01a27afb-4b9f-744c-ac28-a626a24ae4af under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27afb-6ae2-7bf6-882c-af5f25c07978",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27afb-4b9f-744c-ac28-a626a24ae4af",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27afb-4b9f-744c-ac28-a626a24ae4af",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:33:46.737680Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a2784a-aae3-716a-929f-4f6af8811365 as a new version with the same body (sha256 5404e086b424), then publish 01a27afb-4b9f-744c-ac28-a626a24ae4af under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27afb-6ae2-7bf6-882c-af5f25c07978",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27afb-4b9f-744c-ac28-a626a24ae4af",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27afb-4b9f-744c-ac28-a626a24ae4af",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Closure Review \u2014 S18 Kata continuous improvement\n\nProject: S18 \u2014 Kata continuous improvement \u00b7 Tranche 9 \u00b7 Issues #12, #30 \u00b7 Plan:\n`docs/plans/slices/S18-kata-improvement.md` \u00b7 Reopened under the owner's retrospective rework and\nre-certified at the 2026-12-04 record.\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| The `conveyor` arm measures one pinned subject through the public action surface | Met in the delivered head | the producer seam and `apps/server/tests/benchmark_arm.rs`; the run pins `subject_kind`/id (S18 \u00a75) |\n| Two versions compare with an exact McNemar delta | Met in the delivered head | `crates/api/tests/benchmark_trend.rs`; `benchmark_runs.trend` derives the points, no new table |\n| The improvement job does what a person does and records keep/revert | Met live | run `01a253f0-1212-753b-93f2-4a0f48e6a19f`: `keep`, p = 0.0020, 10 candidate-only vs 0 baseline-only, at deployed revision `0e1f1d4c4f4d7020f0a5751dd729c36af34aee95`; `docs/evidence/2026-12-08-s18-verified50-verdict.md` |\n| Screen 14's version-to-version trend and regression flag | Delivered with the S12 surface | the screen rows and `improvement.spec.ts` (S18 \u00a75) |\n| The instrument repair (#1735) admits the case's failing-test material, never the gold patch | Met in the delivered head | the golden-eval-script oracle (50/50 non-empty commands) and the session projection test (S18 \u00a75) |\n\nThe aggregate is built: the arm, the trend query, the improvement job and the screen are live; the\nlive verdict is decisive on the comparable pairs. The project's one open unit, #12, closed\n2026-12-08T09:24:41Z; its reopened acceptance \u2014 a fresh live run at a deployed revision carrying\n#638 with a recorded verdict \u2014 is #1687, closed 2026-12-08T09:24:40Z.\n\n## Evidence\n\n- WBS deliverable \"The kata improvement loop \u2014 a conveyor-arm producer that measures one pinned\n  subject\" `01a22b25-9cdd-76c8-897b-4c7ea4bb209e` \u2014 accepted.\n- Charter gate `01a22b20-3348-7d70-bbb3-0ea73c27ff95`; scope baseline\n  `01a22b25-9deb-7769-9cb3-a544a1631b5e`, schedule `01a22b25-ae78-7c7d-a8ac-2e87d29202a4`, cost\n  `01a22b25-d1d1-7dae-b8e9-ce769b18972e` \u2014 approved.\n- Live delivery contract `01a23d03-271b-7424-9b7e-27c87ae9e65b`; Phase-G compliance review\n  `01a2420e-4ca8-7a90-be7e-9334dc2096ab` \u2014 `consistent` (2026-12-04), citing the published\n  standing delegation.\n- The published output set: project brief, inception/architecture analyses, architecture design and\n  the seven typed artefacts, Statement of Architecture Work, delivery contract, compliance review,\n  WBS, registers, baseline, change control, evidence, user stories and acceptance \u2014 and this\n  closure review.\n- Tranche 9 \u2014 closed; zero open rework packages on the live register; S18 owns no open P0 (the\n  ledger's `v1-s18-1` is resolved by `fa0ba44ac`).\n\n## Open items\n\nNone. The one open unit, #12, closed 2026-12-08T09:24:41Z together with its reopened acceptance #1687, and the live keep/revert clause is met by the recorded `revert` verdict on candidate `01a27814-847d-7e9c-b55b-8307a57f6e8f` against promoted baseline `01a267e2-5377-756e-bb33-c2582f2d60f2` (all_cases p = 0.0013, 16 baseline-only vs 2 candidate-only, resolved 11 / withheld 39). The programme row `01a1d039-0d30-7f95-9d93-30eaabfec6da` reads `status: closed` with no `seed_live_drift`; tranche 9 is closed, the live register carries zero open rework packages, and S18 owns no open P0 (the ledger's `v1-s18-1` is resolved by `fa0ba44ac`). No open item remains.\n\n## Decision\n\nClose S18. Its one open unit landed, the live improvement verdict is decisive and recorded, every\ndeclared output is published, the Phase-G review is consistent, and the register carries no open\nP0. The withheld cases and the seed reconciliation are recorded above; nothing is waived.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded\n2026-12-08.\n\n## Evidence added 2026-12-15\n\n- The live gate's recorded keep/revert clause is met: candidate run\n  `01a27814-847d-7e9c-b55b-8307a57f6e8f` (labelled\n  `conveyor-s18-kata20-tools50-final+failing-test`, agent `s18-kata-baseline` v8, 20 turns,\n  `max_tool_calls 50`, `verdict_metric all_cases`) compared against the promoted baseline\n  `01a267e2-5377-756e-bb33-c2582f2d60f2` recorded the improvement job verdict **`revert`**:\n  `all_cases p = 0.0013` with a negative delta (16 baseline-only vs 2 candidate-only; graded\n  p = 1.0000), resolved 11 / withheld 39. The loop rejected the candidate; the screen's\n  comparison view reads the same `benchmark_runs.compare` numbers (p 0.0013, 16 vs 2).\n- The programme row reconciliation is live: project S18 `01a1d039-0d30-7f95-9d93-30eaabfec6da`\n  reads `status: closed`; `seed/programme.json` also reads `closed` (no `seed_live_drift`).\n- Phase-G review packages remain answered by the 2026-12-04 rework record.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:52.652804Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-8171-721b-adb2-5b6f166459bd",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a27892-f2da-72a6-af6b-43e40a24e2fd",
      "document_id": "01a27892-f2da-72a6-af6b-43e40a24e2fd",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a27892-f2da-72a6-af6b-43e40a24e2fd.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5"
    },
    "sha256": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5",
    "size_bytes": 4892,
    "unit": "S18"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4892,
  "status": "active",
  "title": "S18 \u2014 Closure review (2026-12-08)",
  "unit": "S18",
  "updated_at": "2026-12-15T18:33:52.652804Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Closure Review \u2014 S18 Kata continuous improvement\n\nProject: S18 \u2014 Kata continuous improvement \u00b7 Tranche 9 \u00b7 Issues #12, #30 \u00b7 Plan:\n`docs/plans/slices/S18-kata-improvement.md` \u00b7 Reopened under the owner's retrospective rework and\nre-certified at the 2026-12-04 record.\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| The `conveyor` arm measures one pinned subject through the public action surface | Met in the delivered head | the producer seam and `apps/server/tests/benchmark_arm.rs`; the run pins `subject_kind`/id (S18 \u00a75) |\n| Two versions compare with an exact McNemar delta | Met in the delivered head | `crates/api/tests/benchmark_trend.rs`; `benchmark_runs.trend` derives the points, no new table |\n| The improvement job does what a person does and records keep/revert | Met live | run `01a253f0-1212-753b-93f2-4a0f48e6a19f`: `keep`, p = 0.0020, 10 candidate-only vs 0 baseline-only, at deployed revision `0e1f1d4c4f4d7020f0a5751dd729c36af34aee95`; `docs/evidence/2026-12-08-s18-verified50-verdict.md` |\n| Screen 14's version-to-version trend and regression flag | Delivered with the S12 surface | the screen rows and `improvement.spec.ts` (S18 \u00a75) |\n| The instrument repair (#1735) admits the case's failing-test material, never the gold patch | Met in the delivered head | the golden-eval-script oracle (50/50 non-empty commands) and the session projection test (S18 \u00a75) |\n\nThe aggregate is built: the arm, the trend query, the improvement job and the screen are live; the\nlive verdict is decisive on the comparable pairs. The project's one open unit, #12, closed\n2026-12-08T09:24:41Z; its reopened acceptance \u2014 a fresh live run at a deployed revision carrying\n#638 with a recorded verdict \u2014 is #1687, closed 2026-12-08T09:24:40Z.\n\n## Evidence\n\n- WBS deliverable \"The kata improvement loop \u2014 a conveyor-arm producer that measures one pinned\n  subject\" `01a22b25-9cdd-76c8-897b-4c7ea4bb209e` \u2014 accepted.\n- Charter gate `01a22b20-3348-7d70-bbb3-0ea73c27ff95`; scope baseline\n  `01a22b25-9deb-7769-9cb3-a544a1631b5e`, schedule `01a22b25-ae78-7c7d-a8ac-2e87d29202a4`, cost\n  `01a22b25-d1d1-7dae-b8e9-ce769b18972e` \u2014 approved.\n- Live delivery contract `01a23d03-271b-7424-9b7e-27c87ae9e65b`; Phase-G compliance review\n  `01a2420e-4ca8-7a90-be7e-9334dc2096ab` \u2014 `consistent` (2026-12-04), citing the published\n  standing delegation.\n- The published output set: project brief, inception/architecture analyses, architecture design and\n  the seven typed artefacts, Statement of Architecture Work, delivery contract, compliance review,\n  WBS, registers, baseline, change control, evidence, user stories and acceptance \u2014 and this\n  closure review.\n- Tranche 9 \u2014 closed; zero open rework packages on the live register; S18 owns no open P0 (the\n  ledger's `v1-s18-1` is resolved by `fa0ba44ac`).\n\n## Open items\n\nNone. The one open unit, #12, closed 2026-12-08T09:24:41Z together with its reopened acceptance #1687, and the live keep/revert clause is met by the recorded `revert` verdict on candidate `01a27814-847d-7e9c-b55b-8307a57f6e8f` against promoted baseline `01a267e2-5377-756e-bb33-c2582f2d60f2` (all_cases p = 0.0013, 16 baseline-only vs 2 candidate-only, resolved 11 / withheld 39). The programme row `01a1d039-0d30-7f95-9d93-30eaabfec6da` reads `status: closed` with no `seed_live_drift`; tranche 9 is closed, the live register carries zero open rework packages, and S18 owns no open P0 (the ledger's `v1-s18-1` is resolved by `fa0ba44ac`). No open item remains.\n\n## Decision\n\nClose S18. Its one open unit landed, the live improvement verdict is decisive and recorded, every\ndeclared output is published, the Phase-G review is consistent, and the register carries no open\nP0. The withheld cases and the seed reconciliation are recorded above; nothing is waived.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded\n2026-12-08.\n\n## Evidence added 2026-12-15\n\n- The live gate's recorded keep/revert clause is met: candidate run\n  `01a27814-847d-7e9c-b55b-8307a57f6e8f` (labelled\n  `conveyor-s18-kata20-tools50-final+failing-test`, agent `s18-kata-baseline` v8, 20 turns,\n  `max_tool_calls 50`, `verdict_metric all_cases`) compared against the promoted baseline\n  `01a267e2-5377-756e-bb33-c2582f2d60f2` recorded the improvement job verdict **`revert`**:\n  `all_cases p = 0.0013` with a negative delta (16 baseline-only vs 2 candidate-only; graded\n  p = 1.0000), resolved 11 / withheld 39. The loop rejected the candidate; the screen's\n  comparison view reads the same `benchmark_runs.compare` numbers (p 0.0013, 16 vs 2).\n- The programme row reconciliation is live: project S18 `01a1d039-0d30-7f95-9d93-30eaabfec6da`\n  reads `status: closed`; `seed/programme.json` also reads `closed` (no `seed_live_drift`).\n- Phase-G review packages remain answered by the 2026-12-04 rework record.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:52.652804Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-8171-721b-adb2-5b6f166459bd",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a27892-f2da-72a6-af6b-43e40a24e2fd",
      "document_id": "01a27892-f2da-72a6-af6b-43e40a24e2fd",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a27892-f2da-72a6-af6b-43e40a24e2fd.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5"
    },
    "sha256": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5",
    "size_bytes": 4892,
    "unit": "S18"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4892,
  "status": "active",
  "title": "S18 \u2014 Closure review (2026-12-08)",
  "unit": "S18",
  "updated_at": "2026-12-15T18:33:52.652804Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Closure Review \u2014 S15 Capability, knowledge and memory\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| (a) Domain knowledge hit carries `pack` and `layer` | Met live (2026-12-15) | `crates/actions/tests/strata_live.rs::a_document_is_ingested_queried_and_pruned_for_one_source` and `deployed_registry_serves_documents_ingest`; receipt `docs/evidence/receipts/2237/RESL.md` (STRATA.5/6) |\n| (b) Pinned version does not change the pinned hits | Met live (2026-12-15) | `crates/actions/tests/strata_live.rs::pinned_version_does_not_change_pinned_hits` (`@verify=STRATA.1`); receipt `docs/evidence/receipts/2237/RESL.md` |\n| (c) Unreachable required pack fails `knowledge_degraded` | Met in the delivered head's CI | `crates/api/tests/knowledge_degraded.rs::unreachable_pack_after_start_reports_degraded` (`@verify=STRATA.3`) |\n| (d) Hot memory, two writers and two transactions | Met in the delivered head's CI | `crates/actions/tests/process_step.rs` memory tests; `crates/store/src/run.rs:record_run_memory` |\n| (e) Cold memory digest by `source_ids` | Met in the delivered head's CI | `apps/server/tests/memory_consolidate.rs` |\n| (f) Dedupe: two cards, two documents | Met live (2026-12-15) | `crates/actions/tests/strata_live.rs::two_cards_yield_two_documents` (`@verify=STRATA.2`); receipt `docs/evidence/receipts/2237/RESL.md` |\n| (g) Consolidation replay is idempotent | Met in the delivered head's CI | `apps/server/tests/memory_consolidate.rs` |\n| (h) Run binding and `allowed_actions` refusal | Met in the delivered head's CI | `crates/actions/tests/run_capability.rs` |\n| (i) No second vector store | Met by the standing CI gate | `scripts/ci/tests/no_second_vector_store.sh` (`@verify=STRATA.4`), wired into the design-pack CI list (#2592) |\n| (j) Readiness blocks before the run | Met in the delivered head's CI | `crates/api/tests/capability_readiness.rs` |\n| (k) Caps and prompt validated at write | Met in the delivered head's CI | `crates/actions/tests/capability.rs` |\n| (l) The executor config is the only source | Met in the delivered head's CI | `crates/actions/tests/agent_run_resolved.rs` |\n\nThe aggregate is present at the head: the five tables, the four forward-reference columns, the ten\nactions, the two events, the consolidation job and the one `strata_rag` client. The live register\ncarries no open rework package for S15.\n\n## Evidence\n\n- `migrations/0020_capability.sql`, `migrations/0027_run_capability_fks.sql`,\n  `seed/capability.json`, `crates/domain/src/{capability,memory}.rs`,\n  `crates/store/src/{capability,memory}.rs`, `crates/store/src/jobs/memory_consolidate.rs`,\n  `crates/actions/src/capability/*` and `crates/api/src/knowledge/*` \u2014 present at the head.\n- The checked-in test targets above; the live strata targets are `#[ignore]`d by default.\n- Statement of Architecture Work and Delivery Contract \u2014 live, board-approved; Phase-G compliance\n  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework\n  packages.\n\n## Open items\n\nNone. Former open item 1 (the live strata proof) is delivered: the ignored live suite ran against the deployed `strata-rag` at revision `fa3f6da2fb350f00c7049eccaa9f2069f14ff692` with `4 passed; 0 failed` (ingest/query/prune for one source, `two_cards_yield_two_documents` `@verify=STRATA.2`/`STRATA.5`, `pinned_version_does_not_change_pinned_hits` `@verify=STRATA.1`, `deployed_registry_serves_documents_ingest` `@verify=STRATA.6`; receipt `docs/evidence/receipts/2237/RESL.md`). Former open items 2 and 3 are delivered by `crates/api/tests/knowledge_degraded.rs` (`@verify=STRATA.3`, non-ignored in CI) and `scripts/ci/tests/no_second_vector_store.sh` (`@verify=STRATA.4`, standing CI gate in the design-pack list, #2592). No open item remains for S15.\n\n\n## Decision\n\nClose the S15 rework project. The CI-resident tests prove the memory, binding, readiness, caps and\nexecutor-config properties; the architecture contracts and Phase-G review are live; the rework\nregister is zero. The live strata receipts and the stale no-vector-store grep are recorded as open\nitems, not fabricated as passes.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.\n\n## Evidence added 2026-12-14\n\n- Former open item 2 (runtime `knowledge_degraded`) is delivered: `crates/api/tests/knowledge_degraded.rs`\n  (`@verify=STRATA.3`) runs non-ignored in CI.\n- Former open item 3 (no-second-vector-store gate) is delivered: `scripts/ci/tests/no_second_vector_store.sh`\n  (`@verify=STRATA.4`) scans SQL/migrations with a fixture self-test and is now a standing CI gate\n  in the design-pack list (#2592).\n- Open item 1 remains: the live strata proof (a) needs a reachable `strata_rag`; (b) and (f) targets\n  exist but are `#[ignore]`d, and no run receipt (`receipts/2237/RESL.md`) is on main \u2014 owned by #2237 P8.\n\n## Evidence added 2026-12-15\n\n- Open item 1 is delivered: the ignored live strata suite ran against the deployed `strata-rag` at\n  revision `fa3f6da2fb350f00c7049eccaa9f2069f14ff692` \u2014 `test result: ok. 4 passed; 0 failed;\n  0 ignored; 0 measured; 0 filtered out`\n  (`cargo-guard.py test -p conveyor-actions --test strata_live -- --ignored --nocapture`), with\n  the owner token and tenant supplied through `CONVEYOR_STRATA_RAG_TOKEN` /\n  `CONVEYOR_STRATA_RAG_TENANT` (never printed or committed):\n  - `a_document_is_ingested_queried_and_pruned_for_one_source` \u2014 ingest, query and prune one\n    source, keeping the run named by `except_run`;\n  - `two_cards_yield_two_documents` (`@verify=STRATA.2`, `STRATA.5`) \u2014 two cards with the same\n    body produce two documents with distinct source ids; after card A's run-2 ingest, pruning\n    card A's source leaves both card headers and does not delete card B's shared body;\n  - `pinned_version_does_not_change_pinned_hits` (`@verify=STRATA.1`) \u2014 receipt\n    `{\"hit_count\":1,\"leaf_count\":1,\"pack\":\"s15-pinned-\u2026@1\",\"pinned_hits_unchanged\":true}`;\n  - `deployed_registry_serves_documents_ingest` (`@verify=STRATA.6`) \u2014 the deployed registry\n    serves `documents.ingest`.\n  Receipt: `docs/evidence/receipts/2237/RESL.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:53.032294Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-82f3-708e-83ac-1a925065b919",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a278da-a22a-7103-874e-709294862d7b",
      "document_id": "01a278da-a22a-7103-874e-709294862d7b",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a278da-a22a-7103-874e-709294862d7b.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8"
    },
    "sha256": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8",
    "size_bytes": 6163
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 6163,
  "status": "active",
  "title": "S15 \u2014 Closure review (record completed, 2026-12-04)",
  "unit": null,
  "updated_at": "2026-12-15T18:33:53.032294Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Closure Review \u2014 S15 Capability, knowledge and memory\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| (a) Domain knowledge hit carries `pack` and `layer` | Met live (2026-12-15) | `crates/actions/tests/strata_live.rs::a_document_is_ingested_queried_and_pruned_for_one_source` and `deployed_registry_serves_documents_ingest`; receipt `docs/evidence/receipts/2237/RESL.md` (STRATA.5/6) |\n| (b) Pinned version does not change the pinned hits | Met live (2026-12-15) | `crates/actions/tests/strata_live.rs::pinned_version_does_not_change_pinned_hits` (`@verify=STRATA.1`); receipt `docs/evidence/receipts/2237/RESL.md` |\n| (c) Unreachable required pack fails `knowledge_degraded` | Met in the delivered head's CI | `crates/api/tests/knowledge_degraded.rs::unreachable_pack_after_start_reports_degraded` (`@verify=STRATA.3`) |\n| (d) Hot memory, two writers and two transactions | Met in the delivered head's CI | `crates/actions/tests/process_step.rs` memory tests; `crates/store/src/run.rs:record_run_memory` |\n| (e) Cold memory digest by `source_ids` | Met in the delivered head's CI | `apps/server/tests/memory_consolidate.rs` |\n| (f) Dedupe: two cards, two documents | Met live (2026-12-15) | `crates/actions/tests/strata_live.rs::two_cards_yield_two_documents` (`@verify=STRATA.2`); receipt `docs/evidence/receipts/2237/RESL.md` |\n| (g) Consolidation replay is idempotent | Met in the delivered head's CI | `apps/server/tests/memory_consolidate.rs` |\n| (h) Run binding and `allowed_actions` refusal | Met in the delivered head's CI | `crates/actions/tests/run_capability.rs` |\n| (i) No second vector store | Met by the standing CI gate | `scripts/ci/tests/no_second_vector_store.sh` (`@verify=STRATA.4`), wired into the design-pack CI list (#2592) |\n| (j) Readiness blocks before the run | Met in the delivered head's CI | `crates/api/tests/capability_readiness.rs` |\n| (k) Caps and prompt validated at write | Met in the delivered head's CI | `crates/actions/tests/capability.rs` |\n| (l) The executor config is the only source | Met in the delivered head's CI | `crates/actions/tests/agent_run_resolved.rs` |\n\nThe aggregate is present at the head: the five tables, the four forward-reference columns, the ten\nactions, the two events, the consolidation job and the one `strata_rag` client. The live register\ncarries no open rework package for S15.\n\n## Evidence\n\n- `migrations/0020_capability.sql`, `migrations/0027_run_capability_fks.sql`,\n  `seed/capability.json`, `crates/domain/src/{capability,memory}.rs`,\n  `crates/store/src/{capability,memory}.rs`, `crates/store/src/jobs/memory_consolidate.rs`,\n  `crates/actions/src/capability/*` and `crates/api/src/knowledge/*` \u2014 present at the head.\n- The checked-in test targets above; the live strata targets are `#[ignore]`d by default.\n- Statement of Architecture Work and Delivery Contract \u2014 live, board-approved; Phase-G compliance\n  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework\n  packages.\n\n## Open items\n\nNone. Former open item 1 (the live strata proof) is delivered: the ignored live suite ran against the deployed `strata-rag` at revision `fa3f6da2fb350f00c7049eccaa9f2069f14ff692` with `4 passed; 0 failed` (ingest/query/prune for one source, `two_cards_yield_two_documents` `@verify=STRATA.2`/`STRATA.5`, `pinned_version_does_not_change_pinned_hits` `@verify=STRATA.1`, `deployed_registry_serves_documents_ingest` `@verify=STRATA.6`; receipt `docs/evidence/receipts/2237/RESL.md`). Former open items 2 and 3 are delivered by `crates/api/tests/knowledge_degraded.rs` (`@verify=STRATA.3`, non-ignored in CI) and `scripts/ci/tests/no_second_vector_store.sh` (`@verify=STRATA.4`, standing CI gate in the design-pack list, #2592). No open item remains for S15.\n\n\n## Decision\n\nClose the S15 rework project. The CI-resident tests prove the memory, binding, readiness, caps and\nexecutor-config properties; the architecture contracts and Phase-G review are live; the rework\nregister is zero. The live strata receipts and the stale no-vector-store grep are recorded as open\nitems, not fabricated as passes.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.\n\n## Evidence added 2026-12-14\n\n- Former open item 2 (runtime `knowledge_degraded`) is delivered: `crates/api/tests/knowledge_degraded.rs`\n  (`@verify=STRATA.3`) runs non-ignored in CI.\n- Former open item 3 (no-second-vector-store gate) is delivered: `scripts/ci/tests/no_second_vector_store.sh`\n  (`@verify=STRATA.4`) scans SQL/migrations with a fixture self-test and is now a standing CI gate\n  in the design-pack list (#2592).\n- Open item 1 remains: the live strata proof (a) needs a reachable `strata_rag`; (b) and (f) targets\n  exist but are `#[ignore]`d, and no run receipt (`receipts/2237/RESL.md`) is on main \u2014 owned by #2237 P8.\n\n## Evidence added 2026-12-15\n\n- Open item 1 is delivered: the ignored live strata suite ran against the deployed `strata-rag` at\n  revision `fa3f6da2fb350f00c7049eccaa9f2069f14ff692` \u2014 `test result: ok. 4 passed; 0 failed;\n  0 ignored; 0 measured; 0 filtered out`\n  (`cargo-guard.py test -p conveyor-actions --test strata_live -- --ignored --nocapture`), with\n  the owner token and tenant supplied through `CONVEYOR_STRATA_RAG_TOKEN` /\n  `CONVEYOR_STRATA_RAG_TENANT` (never printed or committed):\n  - `a_document_is_ingested_queried_and_pruned_for_one_source` \u2014 ingest, query and prune one\n    source, keeping the run named by `except_run`;\n  - `two_cards_yield_two_documents` (`@verify=STRATA.2`, `STRATA.5`) \u2014 two cards with the same\n    body produce two documents with distinct source ids; after card A's run-2 ingest, pruning\n    card A's source leaves both card headers and does not delete card B's shared body;\n  - `pinned_version_does_not_change_pinned_hits` (`@verify=STRATA.1`) \u2014 receipt\n    `{\"hit_count\":1,\"leaf_count\":1,\"pack\":\"s15-pinned-\u2026@1\",\"pinned_hits_unchanged\":true}`;\n  - `deployed_registry_serves_documents_ingest` (`@verify=STRATA.6`) \u2014 the deployed registry\n    serves `documents.ingest`.\n  Receipt: `docs/evidence/receipts/2237/RESL.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:53.032294Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-82f3-708e-83ac-1a925065b919",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a278da-a22a-7103-874e-709294862d7b",
      "document_id": "01a278da-a22a-7103-874e-709294862d7b",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a278da-a22a-7103-874e-709294862d7b.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8"
    },
    "sha256": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8",
    "size_bytes": 6163
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 6163,
  "status": "active",
  "title": "S15 \u2014 Closure review (record completed, 2026-12-04)",
  "unit": null,
  "updated_at": "2026-12-15T18:33:53.032294Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Closure Review \u2014 S15 Capability, knowledge and memory\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| (a) Domain knowledge hit carries `pack` and `layer` | Met live (2026-12-15) | `crates/actions/tests/strata_live.rs::a_document_is_ingested_queried_and_pruned_for_one_source` and `deployed_registry_serves_documents_ingest`; receipt `docs/evidence/receipts/2237/RESL.md` (STRATA.5/6) |\n| (b) Pinned version does not change the pinned hits | Met live (2026-12-15) | `crates/actions/tests/strata_live.rs::pinned_version_does_not_change_pinned_hits` (`@verify=STRATA.1`); receipt `docs/evidence/receipts/2237/RESL.md` |\n| (c) Unreachable required pack fails `knowledge_degraded` | Met in the delivered head's CI | `crates/api/tests/knowledge_degraded.rs::unreachable_pack_after_start_reports_degraded` (`@verify=STRATA.3`) |\n| (d) Hot memory, two writers and two transactions | Met in the delivered head's CI | `crates/actions/tests/process_step.rs` memory tests; `crates/store/src/run.rs:record_run_memory` |\n| (e) Cold memory digest by `source_ids` | Met in the delivered head's CI | `apps/server/tests/memory_consolidate.rs` |\n| (f) Dedupe: two cards, two documents | Met live (2026-12-15) | `crates/actions/tests/strata_live.rs::two_cards_yield_two_documents` (`@verify=STRATA.2`); receipt `docs/evidence/receipts/2237/RESL.md` |\n| (g) Consolidation replay is idempotent | Met in the delivered head's CI | `apps/server/tests/memory_consolidate.rs` |\n| (h) Run binding and `allowed_actions` refusal | Met in the delivered head's CI | `crates/actions/tests/run_capability.rs` |\n| (i) No second vector store | Met by the standing CI gate | `scripts/ci/tests/no_second_vector_store.sh` (`@verify=STRATA.4`), wired into the design-pack CI list (#2592) |\n| (j) Readiness blocks before the run | Met in the delivered head's CI | `crates/api/tests/capability_readiness.rs` |\n| (k) Caps and prompt validated at write | Met in the delivered head's CI | `crates/actions/tests/capability.rs` |\n| (l) The executor config is the only source | Met in the delivered head's CI | `crates/actions/tests/agent_run_resolved.rs` |\n\nThe aggregate is present at the head: the five tables, the four forward-reference columns, the ten\nactions, the two events, the consolidation job and the one `strata_rag` client. The live register\ncarries no open rework package for S15.\n\n## Evidence\n\n- `migrations/0020_capability.sql`, `migrations/0027_run_capability_fks.sql`,\n  `seed/capability.json`, `crates/domain/src/{capability,memory}.rs`,\n  `crates/store/src/{capability,memory}.rs`, `crates/store/src/jobs/memory_consolidate.rs`,\n  `crates/actions/src/capability/*` and `crates/api/src/knowledge/*` \u2014 present at the head.\n- The checked-in test targets above; the live strata targets are `#[ignore]`d by default.\n- Statement of Architecture Work and Delivery Contract \u2014 live, board-approved; Phase-G compliance\n  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework\n  packages.\n\n## Open items\n\nNone. Former open item 1 (the live strata proof) is delivered: the ignored live suite ran against the deployed `strata-rag` at revision `fa3f6da2fb350f00c7049eccaa9f2069f14ff692` with `4 passed; 0 failed` (ingest/query/prune for one source, `two_cards_yield_two_documents` `@verify=STRATA.2`/`STRATA.5`, `pinned_version_does_not_change_pinned_hits` `@verify=STRATA.1`, `deployed_registry_serves_documents_ingest` `@verify=STRATA.6`; receipt `docs/evidence/receipts/2237/RESL.md`). Former open items 2 and 3 are delivered by `crates/api/tests/knowledge_degraded.rs` (`@verify=STRATA.3`, non-ignored in CI) and `scripts/ci/tests/no_second_vector_store.sh` (`@verify=STRATA.4`, standing CI gate in the design-pack list, #2592). No open item remains for S15.\n\n\n## Decision\n\nClose the S15 rework project. The CI-resident tests prove the memory, binding, readiness, caps and\nexecutor-config properties; the architecture contracts and Phase-G review are live; the rework\nregister is zero. The live strata receipts and the stale no-vector-store grep are recorded as open\nitems, not fabricated as passes.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.\n\n## Evidence added 2026-12-14\n\n- Former open item 2 (runtime `knowledge_degraded`) is delivered: `crates/api/tests/knowledge_degraded.rs`\n  (`@verify=STRATA.3`) runs non-ignored in CI.\n- Former open item 3 (no-second-vector-store gate) is delivered: `scripts/ci/tests/no_second_vector_store.sh`\n  (`@verify=STRATA.4`) scans SQL/migrations with a fixture self-test and is now a standing CI gate\n  in the design-pack list (#2592).\n- Open item 1 remains: the live strata proof (a) needs a reachable `strata_rag`; (b) and (f) targets\n  exist but are `#[ignore]`d, and no run receipt (`receipts/2237/RESL.md`) is on main \u2014 owned by #2237 P8.\n\n## Evidence added 2026-12-15\n\n- Open item 1 is delivered: the ignored live strata suite ran against the deployed `strata-rag` at\n  revision `fa3f6da2fb350f00c7049eccaa9f2069f14ff692` \u2014 `test result: ok. 4 passed; 0 failed;\n  0 ignored; 0 measured; 0 filtered out`\n  (`cargo-guard.py test -p conveyor-actions --test strata_live -- --ignored --nocapture`), with\n  the owner token and tenant supplied through `CONVEYOR_STRATA_RAG_TOKEN` /\n  `CONVEYOR_STRATA_RAG_TENANT` (never printed or committed):\n  - `a_document_is_ingested_queried_and_pruned_for_one_source` \u2014 ingest, query and prune one\n    source, keeping the run named by `except_run`;\n  - `two_cards_yield_two_documents` (`@verify=STRATA.2`, `STRATA.5`) \u2014 two cards with the same\n    body produce two documents with distinct source ids; after card A's run-2 ingest, pruning\n    card A's source leaves both card headers and does not delete card B's shared body;\n  - `pinned_version_does_not_change_pinned_hits` (`@verify=STRATA.1`) \u2014 receipt\n    `{\"hit_count\":1,\"leaf_count\":1,\"pack\":\"s15-pinned-\u2026@1\",\"pinned_hits_unchanged\":true}`;\n  - `deployed_registry_serves_documents_ingest` (`@verify=STRATA.6`) \u2014 the deployed registry\n    serves `documents.ingest`.\n  Receipt: `docs/evidence/receipts/2237/RESL.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:53.505288Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-84c4-77fc-9275-0aa1c9a08d4b",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a278da-be66-7710-b822-e2e57b945438",
      "document_id": "01a278da-be66-7710-b822-e2e57b945438",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a278da-be66-7710-b822-e2e57b945438.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8"
    },
    "sha256": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8",
    "size_bytes": 6163
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 6163,
  "status": "active",
  "title": "S15 \u2014 Closure review (record completed, 2026-12-04)",
  "unit": null,
  "updated_at": "2026-12-15T18:33:53.505288Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Closure Review \u2014 S15 Capability, knowledge and memory\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| (a) Domain knowledge hit carries `pack` and `layer` | Met live (2026-12-15) | `crates/actions/tests/strata_live.rs::a_document_is_ingested_queried_and_pruned_for_one_source` and `deployed_registry_serves_documents_ingest`; receipt `docs/evidence/receipts/2237/RESL.md` (STRATA.5/6) |\n| (b) Pinned version does not change the pinned hits | Met live (2026-12-15) | `crates/actions/tests/strata_live.rs::pinned_version_does_not_change_pinned_hits` (`@verify=STRATA.1`); receipt `docs/evidence/receipts/2237/RESL.md` |\n| (c) Unreachable required pack fails `knowledge_degraded` | Met in the delivered head's CI | `crates/api/tests/knowledge_degraded.rs::unreachable_pack_after_start_reports_degraded` (`@verify=STRATA.3`) |\n| (d) Hot memory, two writers and two transactions | Met in the delivered head's CI | `crates/actions/tests/process_step.rs` memory tests; `crates/store/src/run.rs:record_run_memory` |\n| (e) Cold memory digest by `source_ids` | Met in the delivered head's CI | `apps/server/tests/memory_consolidate.rs` |\n| (f) Dedupe: two cards, two documents | Met live (2026-12-15) | `crates/actions/tests/strata_live.rs::two_cards_yield_two_documents` (`@verify=STRATA.2`); receipt `docs/evidence/receipts/2237/RESL.md` |\n| (g) Consolidation replay is idempotent | Met in the delivered head's CI | `apps/server/tests/memory_consolidate.rs` |\n| (h) Run binding and `allowed_actions` refusal | Met in the delivered head's CI | `crates/actions/tests/run_capability.rs` |\n| (i) No second vector store | Met by the standing CI gate | `scripts/ci/tests/no_second_vector_store.sh` (`@verify=STRATA.4`), wired into the design-pack CI list (#2592) |\n| (j) Readiness blocks before the run | Met in the delivered head's CI | `crates/api/tests/capability_readiness.rs` |\n| (k) Caps and prompt validated at write | Met in the delivered head's CI | `crates/actions/tests/capability.rs` |\n| (l) The executor config is the only source | Met in the delivered head's CI | `crates/actions/tests/agent_run_resolved.rs` |\n\nThe aggregate is present at the head: the five tables, the four forward-reference columns, the ten\nactions, the two events, the consolidation job and the one `strata_rag` client. The live register\ncarries no open rework package for S15.\n\n## Evidence\n\n- `migrations/0020_capability.sql`, `migrations/0027_run_capability_fks.sql`,\n  `seed/capability.json`, `crates/domain/src/{capability,memory}.rs`,\n  `crates/store/src/{capability,memory}.rs`, `crates/store/src/jobs/memory_consolidate.rs`,\n  `crates/actions/src/capability/*` and `crates/api/src/knowledge/*` \u2014 present at the head.\n- The checked-in test targets above; the live strata targets are `#[ignore]`d by default.\n- Statement of Architecture Work and Delivery Contract \u2014 live, board-approved; Phase-G compliance\n  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework\n  packages.\n\n## Open items\n\nNone. Former open item 1 (the live strata proof) is delivered: the ignored live suite ran against the deployed `strata-rag` at revision `fa3f6da2fb350f00c7049eccaa9f2069f14ff692` with `4 passed; 0 failed` (ingest/query/prune for one source, `two_cards_yield_two_documents` `@verify=STRATA.2`/`STRATA.5`, `pinned_version_does_not_change_pinned_hits` `@verify=STRATA.1`, `deployed_registry_serves_documents_ingest` `@verify=STRATA.6`; receipt `docs/evidence/receipts/2237/RESL.md`). Former open items 2 and 3 are delivered by `crates/api/tests/knowledge_degraded.rs` (`@verify=STRATA.3`, non-ignored in CI) and `scripts/ci/tests/no_second_vector_store.sh` (`@verify=STRATA.4`, standing CI gate in the design-pack list, #2592). No open item remains for S15.\n\n\n## Decision\n\nClose the S15 rework project. The CI-resident tests prove the memory, binding, readiness, caps and\nexecutor-config properties; the architecture contracts and Phase-G review are live; the rework\nregister is zero. The live strata receipts and the stale no-vector-store grep are recorded as open\nitems, not fabricated as passes.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.\n\n## Evidence added 2026-12-14\n\n- Former open item 2 (runtime `knowledge_degraded`) is delivered: `crates/api/tests/knowledge_degraded.rs`\n  (`@verify=STRATA.3`) runs non-ignored in CI.\n- Former open item 3 (no-second-vector-store gate) is delivered: `scripts/ci/tests/no_second_vector_store.sh`\n  (`@verify=STRATA.4`) scans SQL/migrations with a fixture self-test and is now a standing CI gate\n  in the design-pack list (#2592).\n- Open item 1 remains: the live strata proof (a) needs a reachable `strata_rag`; (b) and (f) targets\n  exist but are `#[ignore]`d, and no run receipt (`receipts/2237/RESL.md`) is on main \u2014 owned by #2237 P8.\n\n## Evidence added 2026-12-15\n\n- Open item 1 is delivered: the ignored live strata suite ran against the deployed `strata-rag` at\n  revision `fa3f6da2fb350f00c7049eccaa9f2069f14ff692` \u2014 `test result: ok. 4 passed; 0 failed;\n  0 ignored; 0 measured; 0 filtered out`\n  (`cargo-guard.py test -p conveyor-actions --test strata_live -- --ignored --nocapture`), with\n  the owner token and tenant supplied through `CONVEYOR_STRATA_RAG_TOKEN` /\n  `CONVEYOR_STRATA_RAG_TENANT` (never printed or committed):\n  - `a_document_is_ingested_queried_and_pruned_for_one_source` \u2014 ingest, query and prune one\n    source, keeping the run named by `except_run`;\n  - `two_cards_yield_two_documents` (`@verify=STRATA.2`, `STRATA.5`) \u2014 two cards with the same\n    body produce two documents with distinct source ids; after card A's run-2 ingest, pruning\n    card A's source leaves both card headers and does not delete card B's shared body;\n  - `pinned_version_does_not_change_pinned_hits` (`@verify=STRATA.1`) \u2014 receipt\n    `{\"hit_count\":1,\"leaf_count\":1,\"pack\":\"s15-pinned-\u2026@1\",\"pinned_hits_unchanged\":true}`;\n  - `deployed_registry_serves_documents_ingest` (`@verify=STRATA.6`) \u2014 the deployed registry\n    serves `documents.ingest`.\n  Receipt: `docs/evidence/receipts/2237/RESL.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:53.505288Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-84c4-77fc-9275-0aa1c9a08d4b",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a278da-be66-7710-b822-e2e57b945438",
      "document_id": "01a278da-be66-7710-b822-e2e57b945438",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a278da-be66-7710-b822-e2e57b945438.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8"
    },
    "sha256": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8",
    "size_bytes": 6163
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 6163,
  "status": "active",
  "title": "S15 \u2014 Closure review (record completed, 2026-12-04)",
  "unit": null,
  "updated_at": "2026-12-15T18:33:53.505288Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Closure Review \u2014 S18 Kata continuous improvement\n\nProject: S18 \u2014 Kata continuous improvement \u00b7 Tranche 9 \u00b7 Issues #12, #30 \u00b7 Plan:\n`docs/plans/slices/S18-kata-improvement.md` \u00b7 Reopened under the owner's retrospective rework and\nre-certified at the 2026-12-04 record.\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| The `conveyor` arm measures one pinned subject through the public action surface | Met in the delivered head | the producer seam and `apps/server/tests/benchmark_arm.rs`; the run pins `subject_kind`/id (S18 \u00a75) |\n| Two versions compare with an exact McNemar delta | Met in the delivered head | `crates/api/tests/benchmark_trend.rs`; `benchmark_runs.trend` derives the points, no new table |\n| The improvement job does what a person does and records keep/revert | Met live | run `01a253f0-1212-753b-93f2-4a0f48e6a19f`: `keep`, p = 0.0020, 10 candidate-only vs 0 baseline-only, at deployed revision `0e1f1d4c4f4d7020f0a5751dd729c36af34aee95`; `docs/evidence/2026-12-08-s18-verified50-verdict.md` |\n| Screen 14's version-to-version trend and regression flag | Delivered with the S12 surface | the screen rows and `improvement.spec.ts` (S18 \u00a75) |\n| The instrument repair (#1735) admits the case's failing-test material, never the gold patch | Met in the delivered head | the golden-eval-script oracle (50/50 non-empty commands) and the session projection test (S18 \u00a75) |\n\nThe aggregate is built: the arm, the trend query, the improvement job and the screen are live; the\nlive verdict is decisive on the comparable pairs. The project's one open unit, #12, closed\n2026-12-08T09:24:41Z; its reopened acceptance \u2014 a fresh live run at a deployed revision carrying\n#638 with a recorded verdict \u2014 is #1687, closed 2026-12-08T09:24:40Z.\n\n## Evidence\n\n- WBS deliverable \"The kata improvement loop \u2014 a conveyor-arm producer that measures one pinned\n  subject\" `01a22b25-9cdd-76c8-897b-4c7ea4bb209e` \u2014 accepted.\n- Charter gate `01a22b20-3348-7d70-bbb3-0ea73c27ff95`; scope baseline\n  `01a22b25-9deb-7769-9cb3-a544a1631b5e`, schedule `01a22b25-ae78-7c7d-a8ac-2e87d29202a4`, cost\n  `01a22b25-d1d1-7dae-b8e9-ce769b18972e` \u2014 approved.\n- Live delivery contract `01a23d03-271b-7424-9b7e-27c87ae9e65b`; Phase-G compliance review\n  `01a2420e-4ca8-7a90-be7e-9334dc2096ab` \u2014 `consistent` (2026-12-04), citing the published\n  standing delegation.\n- The published output set: project brief, inception/architecture analyses, architecture design and\n  the seven typed artefacts, Statement of Architecture Work, delivery contract, compliance review,\n  WBS, registers, baseline, change control, evidence, user stories and acceptance \u2014 and this\n  closure review.\n- Tranche 9 \u2014 closed; zero open rework packages on the live register; S18 owns no open P0 (the\n  ledger's `v1-s18-1` is resolved by `fa0ba44ac`).\n\n## Open items\n\nNone. The one open unit, #12, closed 2026-12-08T09:24:41Z together with its reopened acceptance #1687, and the live keep/revert clause is met by the recorded `revert` verdict on candidate `01a27814-847d-7e9c-b55b-8307a57f6e8f` against promoted baseline `01a267e2-5377-756e-bb33-c2582f2d60f2` (all_cases p = 0.0013, 16 baseline-only vs 2 candidate-only, resolved 11 / withheld 39). The programme row `01a1d039-0d30-7f95-9d93-30eaabfec6da` reads `status: closed` with no `seed_live_drift`; tranche 9 is closed, the live register carries zero open rework packages, and S18 owns no open P0 (the ledger's `v1-s18-1` is resolved by `fa0ba44ac`). No open item remains.\n\n## Decision\n\nClose S18. Its one open unit landed, the live improvement verdict is decisive and recorded, every\ndeclared output is published, the Phase-G review is consistent, and the register carries no open\nP0. The withheld cases and the seed reconciliation are recorded above; nothing is waived.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded\n2026-12-08.\n\n## Evidence added 2026-12-15\n\n- The live gate's recorded keep/revert clause is met: candidate run\n  `01a27814-847d-7e9c-b55b-8307a57f6e8f` (labelled\n  `conveyor-s18-kata20-tools50-final+failing-test`, agent `s18-kata-baseline` v8, 20 turns,\n  `max_tool_calls 50`, `verdict_metric all_cases`) compared against the promoted baseline\n  `01a267e2-5377-756e-bb33-c2582f2d60f2` recorded the improvement job verdict **`revert`**:\n  `all_cases p = 0.0013` with a negative delta (16 baseline-only vs 2 candidate-only; graded\n  p = 1.0000), resolved 11 / withheld 39. The loop rejected the candidate; the screen's\n  comparison view reads the same `benchmark_runs.compare` numbers (p 0.0013, 16 vs 2).\n- The programme row reconciliation is live: project S18 `01a1d039-0d30-7f95-9d93-30eaabfec6da`\n  reads `status: closed`; `seed/programme.json` also reads `closed` (no `seed_live_drift`).\n- Phase-G review packages remain answered by the 2026-12-04 rework record.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:52.652804Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-8171-721b-adb2-5b6f166459bd",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a27892-f2da-72a6-af6b-43e40a24e2fd",
      "document_id": "01a27892-f2da-72a6-af6b-43e40a24e2fd",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a27892-f2da-72a6-af6b-43e40a24e2fd.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5"
    },
    "sha256": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5",
    "size_bytes": 4892,
    "unit": "S18"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
  "publish_requested_at": "2026-12-15T18:33:56.911117Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4892,
  "status": "active",
  "title": "S18 \u2014 Closure review (2026-12-08)",
  "unit": "S18",
  "updated_at": "2026-12-15T18:33:56.911117Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Closure Review \u2014 S18 Kata continuous improvement\n\nProject: S18 \u2014 Kata continuous improvement \u00b7 Tranche 9 \u00b7 Issues #12, #30 \u00b7 Plan:\n`docs/plans/slices/S18-kata-improvement.md` \u00b7 Reopened under the owner's retrospective rework and\nre-certified at the 2026-12-04 record.\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| The `conveyor` arm measures one pinned subject through the public action surface | Met in the delivered head | the producer seam and `apps/server/tests/benchmark_arm.rs`; the run pins `subject_kind`/id (S18 \u00a75) |\n| Two versions compare with an exact McNemar delta | Met in the delivered head | `crates/api/tests/benchmark_trend.rs`; `benchmark_runs.trend` derives the points, no new table |\n| The improvement job does what a person does and records keep/revert | Met live | run `01a253f0-1212-753b-93f2-4a0f48e6a19f`: `keep`, p = 0.0020, 10 candidate-only vs 0 baseline-only, at deployed revision `0e1f1d4c4f4d7020f0a5751dd729c36af34aee95`; `docs/evidence/2026-12-08-s18-verified50-verdict.md` |\n| Screen 14's version-to-version trend and regression flag | Delivered with the S12 surface | the screen rows and `improvement.spec.ts` (S18 \u00a75) |\n| The instrument repair (#1735) admits the case's failing-test material, never the gold patch | Met in the delivered head | the golden-eval-script oracle (50/50 non-empty commands) and the session projection test (S18 \u00a75) |\n\nThe aggregate is built: the arm, the trend query, the improvement job and the screen are live; the\nlive verdict is decisive on the comparable pairs. The project's one open unit, #12, closed\n2026-12-08T09:24:41Z; its reopened acceptance \u2014 a fresh live run at a deployed revision carrying\n#638 with a recorded verdict \u2014 is #1687, closed 2026-12-08T09:24:40Z.\n\n## Evidence\n\n- WBS deliverable \"The kata improvement loop \u2014 a conveyor-arm producer that measures one pinned\n  subject\" `01a22b25-9cdd-76c8-897b-4c7ea4bb209e` \u2014 accepted.\n- Charter gate `01a22b20-3348-7d70-bbb3-0ea73c27ff95`; scope baseline\n  `01a22b25-9deb-7769-9cb3-a544a1631b5e`, schedule `01a22b25-ae78-7c7d-a8ac-2e87d29202a4`, cost\n  `01a22b25-d1d1-7dae-b8e9-ce769b18972e` \u2014 approved.\n- Live delivery contract `01a23d03-271b-7424-9b7e-27c87ae9e65b`; Phase-G compliance review\n  `01a2420e-4ca8-7a90-be7e-9334dc2096ab` \u2014 `consistent` (2026-12-04), citing the published\n  standing delegation.\n- The published output set: project brief, inception/architecture analyses, architecture design and\n  the seven typed artefacts, Statement of Architecture Work, delivery contract, compliance review,\n  WBS, registers, baseline, change control, evidence, user stories and acceptance \u2014 and this\n  closure review.\n- Tranche 9 \u2014 closed; zero open rework packages on the live register; S18 owns no open P0 (the\n  ledger's `v1-s18-1` is resolved by `fa0ba44ac`).\n\n## Open items\n\nNone. The one open unit, #12, closed 2026-12-08T09:24:41Z together with its reopened acceptance #1687, and the live keep/revert clause is met by the recorded `revert` verdict on candidate `01a27814-847d-7e9c-b55b-8307a57f6e8f` against promoted baseline `01a267e2-5377-756e-bb33-c2582f2d60f2` (all_cases p = 0.0013, 16 baseline-only vs 2 candidate-only, resolved 11 / withheld 39). The programme row `01a1d039-0d30-7f95-9d93-30eaabfec6da` reads `status: closed` with no `seed_live_drift`; tranche 9 is closed, the live register carries zero open rework packages, and S18 owns no open P0 (the ledger's `v1-s18-1` is resolved by `fa0ba44ac`). No open item remains.\n\n## Decision\n\nClose S18. Its one open unit landed, the live improvement verdict is decisive and recorded, every\ndeclared output is published, the Phase-G review is consistent, and the register carries no open\nP0. The withheld cases and the seed reconciliation are recorded above; nothing is waived.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded\n2026-12-08.\n\n## Evidence added 2026-12-15\n\n- The live gate's recorded keep/revert clause is met: candidate run\n  `01a27814-847d-7e9c-b55b-8307a57f6e8f` (labelled\n  `conveyor-s18-kata20-tools50-final+failing-test`, agent `s18-kata-baseline` v8, 20 turns,\n  `max_tool_calls 50`, `verdict_metric all_cases`) compared against the promoted baseline\n  `01a267e2-5377-756e-bb33-c2582f2d60f2` recorded the improvement job verdict **`revert`**:\n  `all_cases p = 0.0013` with a negative delta (16 baseline-only vs 2 candidate-only; graded\n  p = 1.0000), resolved 11 / withheld 39. The loop rejected the candidate; the screen's\n  comparison view reads the same `benchmark_runs.compare` numbers (p 0.0013, 16 vs 2).\n- The programme row reconciliation is live: project S18 `01a1d039-0d30-7f95-9d93-30eaabfec6da`\n  reads `status: closed`; `seed/programme.json` also reads `closed` (no `seed_live_drift`).\n- Phase-G review packages remain answered by the 2026-12-04 rework record.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:52.652804Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-8171-721b-adb2-5b6f166459bd",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a27892-f2da-72a6-af6b-43e40a24e2fd",
      "document_id": "01a27892-f2da-72a6-af6b-43e40a24e2fd",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a27892-f2da-72a6-af6b-43e40a24e2fd.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5"
    },
    "sha256": "e831b6012c1afa881853ee27b31bae750c55206f7aed9662cb0fa10a557d56b5",
    "size_bytes": 4892,
    "unit": "S18"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
  "publish_requested_at": "2026-12-15T18:33:56.911117Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4892,
  "status": "active",
  "title": "S18 \u2014 Closure review (2026-12-08)",
  "unit": "S18",
  "updated_at": "2026-12-15T18:33:56.911117Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Closure Review \u2014 S15 Capability, knowledge and memory\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| (a) Domain knowledge hit carries `pack` and `layer` | Met live (2026-12-15) | `crates/actions/tests/strata_live.rs::a_document_is_ingested_queried_and_pruned_for_one_source` and `deployed_registry_serves_documents_ingest`; receipt `docs/evidence/receipts/2237/RESL.md` (STRATA.5/6) |\n| (b) Pinned version does not change the pinned hits | Met live (2026-12-15) | `crates/actions/tests/strata_live.rs::pinned_version_does_not_change_pinned_hits` (`@verify=STRATA.1`); receipt `docs/evidence/receipts/2237/RESL.md` |\n| (c) Unreachable required pack fails `knowledge_degraded` | Met in the delivered head's CI | `crates/api/tests/knowledge_degraded.rs::unreachable_pack_after_start_reports_degraded` (`@verify=STRATA.3`) |\n| (d) Hot memory, two writers and two transactions | Met in the delivered head's CI | `crates/actions/tests/process_step.rs` memory tests; `crates/store/src/run.rs:record_run_memory` |\n| (e) Cold memory digest by `source_ids` | Met in the delivered head's CI | `apps/server/tests/memory_consolidate.rs` |\n| (f) Dedupe: two cards, two documents | Met live (2026-12-15) | `crates/actions/tests/strata_live.rs::two_cards_yield_two_documents` (`@verify=STRATA.2`); receipt `docs/evidence/receipts/2237/RESL.md` |\n| (g) Consolidation replay is idempotent | Met in the delivered head's CI | `apps/server/tests/memory_consolidate.rs` |\n| (h) Run binding and `allowed_actions` refusal | Met in the delivered head's CI | `crates/actions/tests/run_capability.rs` |\n| (i) No second vector store | Met by the standing CI gate | `scripts/ci/tests/no_second_vector_store.sh` (`@verify=STRATA.4`), wired into the design-pack CI list (#2592) |\n| (j) Readiness blocks before the run | Met in the delivered head's CI | `crates/api/tests/capability_readiness.rs` |\n| (k) Caps and prompt validated at write | Met in the delivered head's CI | `crates/actions/tests/capability.rs` |\n| (l) The executor config is the only source | Met in the delivered head's CI | `crates/actions/tests/agent_run_resolved.rs` |\n\nThe aggregate is present at the head: the five tables, the four forward-reference columns, the ten\nactions, the two events, the consolidation job and the one `strata_rag` client. The live register\ncarries no open rework package for S15.\n\n## Evidence\n\n- `migrations/0020_capability.sql`, `migrations/0027_run_capability_fks.sql`,\n  `seed/capability.json`, `crates/domain/src/{capability,memory}.rs`,\n  `crates/store/src/{capability,memory}.rs`, `crates/store/src/jobs/memory_consolidate.rs`,\n  `crates/actions/src/capability/*` and `crates/api/src/knowledge/*` \u2014 present at the head.\n- The checked-in test targets above; the live strata targets are `#[ignore]`d by default.\n- Statement of Architecture Work and Delivery Contract \u2014 live, board-approved; Phase-G compliance\n  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework\n  packages.\n\n## Open items\n\nNone. Former open item 1 (the live strata proof) is delivered: the ignored live suite ran against the deployed `strata-rag` at revision `fa3f6da2fb350f00c7049eccaa9f2069f14ff692` with `4 passed; 0 failed` (ingest/query/prune for one source, `two_cards_yield_two_documents` `@verify=STRATA.2`/`STRATA.5`, `pinned_version_does_not_change_pinned_hits` `@verify=STRATA.1`, `deployed_registry_serves_documents_ingest` `@verify=STRATA.6`; receipt `docs/evidence/receipts/2237/RESL.md`). Former open items 2 and 3 are delivered by `crates/api/tests/knowledge_degraded.rs` (`@verify=STRATA.3`, non-ignored in CI) and `scripts/ci/tests/no_second_vector_store.sh` (`@verify=STRATA.4`, standing CI gate in the design-pack list, #2592). No open item remains for S15.\n\n\n## Decision\n\nClose the S15 rework project. The CI-resident tests prove the memory, binding, readiness, caps and\nexecutor-config properties; the architecture contracts and Phase-G review are live; the rework\nregister is zero. The live strata receipts and the stale no-vector-store grep are recorded as open\nitems, not fabricated as passes.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.\n\n## Evidence added 2026-12-14\n\n- Former open item 2 (runtime `knowledge_degraded`) is delivered: `crates/api/tests/knowledge_degraded.rs`\n  (`@verify=STRATA.3`) runs non-ignored in CI.\n- Former open item 3 (no-second-vector-store gate) is delivered: `scripts/ci/tests/no_second_vector_store.sh`\n  (`@verify=STRATA.4`) scans SQL/migrations with a fixture self-test and is now a standing CI gate\n  in the design-pack list (#2592).\n- Open item 1 remains: the live strata proof (a) needs a reachable `strata_rag`; (b) and (f) targets\n  exist but are `#[ignore]`d, and no run receipt (`receipts/2237/RESL.md`) is on main \u2014 owned by #2237 P8.\n\n## Evidence added 2026-12-15\n\n- Open item 1 is delivered: the ignored live strata suite ran against the deployed `strata-rag` at\n  revision `fa3f6da2fb350f00c7049eccaa9f2069f14ff692` \u2014 `test result: ok. 4 passed; 0 failed;\n  0 ignored; 0 measured; 0 filtered out`\n  (`cargo-guard.py test -p conveyor-actions --test strata_live -- --ignored --nocapture`), with\n  the owner token and tenant supplied through `CONVEYOR_STRATA_RAG_TOKEN` /\n  `CONVEYOR_STRATA_RAG_TENANT` (never printed or committed):\n  - `a_document_is_ingested_queried_and_pruned_for_one_source` \u2014 ingest, query and prune one\n    source, keeping the run named by `except_run`;\n  - `two_cards_yield_two_documents` (`@verify=STRATA.2`, `STRATA.5`) \u2014 two cards with the same\n    body produce two documents with distinct source ids; after card A's run-2 ingest, pruning\n    card A's source leaves both card headers and does not delete card B's shared body;\n  - `pinned_version_does_not_change_pinned_hits` (`@verify=STRATA.1`) \u2014 receipt\n    `{\"hit_count\":1,\"leaf_count\":1,\"pack\":\"s15-pinned-\u2026@1\",\"pinned_hits_unchanged\":true}`;\n  - `deployed_registry_serves_documents_ingest` (`@verify=STRATA.6`) \u2014 the deployed registry\n    serves `documents.ingest`.\n  Receipt: `docs/evidence/receipts/2237/RESL.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:53.032294Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-82f3-708e-83ac-1a925065b919",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a278da-a22a-7103-874e-709294862d7b",
      "document_id": "01a278da-a22a-7103-874e-709294862d7b",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a278da-a22a-7103-874e-709294862d7b.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8"
    },
    "sha256": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8",
    "size_bytes": 6163
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
  "publish_requested_at": "2026-12-15T18:33:57.453040Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 6163,
  "status": "active",
  "title": "S15 \u2014 Closure review (record completed, 2026-12-04)",
  "unit": null,
  "updated_at": "2026-12-15T18:33:57.453040Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Closure Review \u2014 S15 Capability, knowledge and memory\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| (a) Domain knowledge hit carries `pack` and `layer` | Met live (2026-12-15) | `crates/actions/tests/strata_live.rs::a_document_is_ingested_queried_and_pruned_for_one_source` and `deployed_registry_serves_documents_ingest`; receipt `docs/evidence/receipts/2237/RESL.md` (STRATA.5/6) |\n| (b) Pinned version does not change the pinned hits | Met live (2026-12-15) | `crates/actions/tests/strata_live.rs::pinned_version_does_not_change_pinned_hits` (`@verify=STRATA.1`); receipt `docs/evidence/receipts/2237/RESL.md` |\n| (c) Unreachable required pack fails `knowledge_degraded` | Met in the delivered head's CI | `crates/api/tests/knowledge_degraded.rs::unreachable_pack_after_start_reports_degraded` (`@verify=STRATA.3`) |\n| (d) Hot memory, two writers and two transactions | Met in the delivered head's CI | `crates/actions/tests/process_step.rs` memory tests; `crates/store/src/run.rs:record_run_memory` |\n| (e) Cold memory digest by `source_ids` | Met in the delivered head's CI | `apps/server/tests/memory_consolidate.rs` |\n| (f) Dedupe: two cards, two documents | Met live (2026-12-15) | `crates/actions/tests/strata_live.rs::two_cards_yield_two_documents` (`@verify=STRATA.2`); receipt `docs/evidence/receipts/2237/RESL.md` |\n| (g) Consolidation replay is idempotent | Met in the delivered head's CI | `apps/server/tests/memory_consolidate.rs` |\n| (h) Run binding and `allowed_actions` refusal | Met in the delivered head's CI | `crates/actions/tests/run_capability.rs` |\n| (i) No second vector store | Met by the standing CI gate | `scripts/ci/tests/no_second_vector_store.sh` (`@verify=STRATA.4`), wired into the design-pack CI list (#2592) |\n| (j) Readiness blocks before the run | Met in the delivered head's CI | `crates/api/tests/capability_readiness.rs` |\n| (k) Caps and prompt validated at write | Met in the delivered head's CI | `crates/actions/tests/capability.rs` |\n| (l) The executor config is the only source | Met in the delivered head's CI | `crates/actions/tests/agent_run_resolved.rs` |\n\nThe aggregate is present at the head: the five tables, the four forward-reference columns, the ten\nactions, the two events, the consolidation job and the one `strata_rag` client. The live register\ncarries no open rework package for S15.\n\n## Evidence\n\n- `migrations/0020_capability.sql`, `migrations/0027_run_capability_fks.sql`,\n  `seed/capability.json`, `crates/domain/src/{capability,memory}.rs`,\n  `crates/store/src/{capability,memory}.rs`, `crates/store/src/jobs/memory_consolidate.rs`,\n  `crates/actions/src/capability/*` and `crates/api/src/knowledge/*` \u2014 present at the head.\n- The checked-in test targets above; the live strata targets are `#[ignore]`d by default.\n- Statement of Architecture Work and Delivery Contract \u2014 live, board-approved; Phase-G compliance\n  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework\n  packages.\n\n## Open items\n\nNone. Former open item 1 (the live strata proof) is delivered: the ignored live suite ran against the deployed `strata-rag` at revision `fa3f6da2fb350f00c7049eccaa9f2069f14ff692` with `4 passed; 0 failed` (ingest/query/prune for one source, `two_cards_yield_two_documents` `@verify=STRATA.2`/`STRATA.5`, `pinned_version_does_not_change_pinned_hits` `@verify=STRATA.1`, `deployed_registry_serves_documents_ingest` `@verify=STRATA.6`; receipt `docs/evidence/receipts/2237/RESL.md`). Former open items 2 and 3 are delivered by `crates/api/tests/knowledge_degraded.rs` (`@verify=STRATA.3`, non-ignored in CI) and `scripts/ci/tests/no_second_vector_store.sh` (`@verify=STRATA.4`, standing CI gate in the design-pack list, #2592). No open item remains for S15.\n\n\n## Decision\n\nClose the S15 rework project. The CI-resident tests prove the memory, binding, readiness, caps and\nexecutor-config properties; the architecture contracts and Phase-G review are live; the rework\nregister is zero. The live strata receipts and the stale no-vector-store grep are recorded as open\nitems, not fabricated as passes.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.\n\n## Evidence added 2026-12-14\n\n- Former open item 2 (runtime `knowledge_degraded`) is delivered: `crates/api/tests/knowledge_degraded.rs`\n  (`@verify=STRATA.3`) runs non-ignored in CI.\n- Former open item 3 (no-second-vector-store gate) is delivered: `scripts/ci/tests/no_second_vector_store.sh`\n  (`@verify=STRATA.4`) scans SQL/migrations with a fixture self-test and is now a standing CI gate\n  in the design-pack list (#2592).\n- Open item 1 remains: the live strata proof (a) needs a reachable `strata_rag`; (b) and (f) targets\n  exist but are `#[ignore]`d, and no run receipt (`receipts/2237/RESL.md`) is on main \u2014 owned by #2237 P8.\n\n## Evidence added 2026-12-15\n\n- Open item 1 is delivered: the ignored live strata suite ran against the deployed `strata-rag` at\n  revision `fa3f6da2fb350f00c7049eccaa9f2069f14ff692` \u2014 `test result: ok. 4 passed; 0 failed;\n  0 ignored; 0 measured; 0 filtered out`\n  (`cargo-guard.py test -p conveyor-actions --test strata_live -- --ignored --nocapture`), with\n  the owner token and tenant supplied through `CONVEYOR_STRATA_RAG_TOKEN` /\n  `CONVEYOR_STRATA_RAG_TENANT` (never printed or committed):\n  - `a_document_is_ingested_queried_and_pruned_for_one_source` \u2014 ingest, query and prune one\n    source, keeping the run named by `except_run`;\n  - `two_cards_yield_two_documents` (`@verify=STRATA.2`, `STRATA.5`) \u2014 two cards with the same\n    body produce two documents with distinct source ids; after card A's run-2 ingest, pruning\n    card A's source leaves both card headers and does not delete card B's shared body;\n  - `pinned_version_does_not_change_pinned_hits` (`@verify=STRATA.1`) \u2014 receipt\n    `{\"hit_count\":1,\"leaf_count\":1,\"pack\":\"s15-pinned-\u2026@1\",\"pinned_hits_unchanged\":true}`;\n  - `deployed_registry_serves_documents_ingest` (`@verify=STRATA.6`) \u2014 the deployed registry\n    serves `documents.ingest`.\n  Receipt: `docs/evidence/receipts/2237/RESL.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:53.032294Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-82f3-708e-83ac-1a925065b919",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a278da-a22a-7103-874e-709294862d7b",
      "document_id": "01a278da-a22a-7103-874e-709294862d7b",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a278da-a22a-7103-874e-709294862d7b.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8"
    },
    "sha256": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8",
    "size_bytes": 6163
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
  "publish_requested_at": "2026-12-15T18:33:57.453040Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 6163,
  "status": "active",
  "title": "S15 \u2014 Closure review (record completed, 2026-12-04)",
  "unit": null,
  "updated_at": "2026-12-15T18:33:57.453040Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Closure Review \u2014 S15 Capability, knowledge and memory\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| (a) Domain knowledge hit carries `pack` and `layer` | Met live (2026-12-15) | `crates/actions/tests/strata_live.rs::a_document_is_ingested_queried_and_pruned_for_one_source` and `deployed_registry_serves_documents_ingest`; receipt `docs/evidence/receipts/2237/RESL.md` (STRATA.5/6) |\n| (b) Pinned version does not change the pinned hits | Met live (2026-12-15) | `crates/actions/tests/strata_live.rs::pinned_version_does_not_change_pinned_hits` (`@verify=STRATA.1`); receipt `docs/evidence/receipts/2237/RESL.md` |\n| (c) Unreachable required pack fails `knowledge_degraded` | Met in the delivered head's CI | `crates/api/tests/knowledge_degraded.rs::unreachable_pack_after_start_reports_degraded` (`@verify=STRATA.3`) |\n| (d) Hot memory, two writers and two transactions | Met in the delivered head's CI | `crates/actions/tests/process_step.rs` memory tests; `crates/store/src/run.rs:record_run_memory` |\n| (e) Cold memory digest by `source_ids` | Met in the delivered head's CI | `apps/server/tests/memory_consolidate.rs` |\n| (f) Dedupe: two cards, two documents | Met live (2026-12-15) | `crates/actions/tests/strata_live.rs::two_cards_yield_two_documents` (`@verify=STRATA.2`); receipt `docs/evidence/receipts/2237/RESL.md` |\n| (g) Consolidation replay is idempotent | Met in the delivered head's CI | `apps/server/tests/memory_consolidate.rs` |\n| (h) Run binding and `allowed_actions` refusal | Met in the delivered head's CI | `crates/actions/tests/run_capability.rs` |\n| (i) No second vector store | Met by the standing CI gate | `scripts/ci/tests/no_second_vector_store.sh` (`@verify=STRATA.4`), wired into the design-pack CI list (#2592) |\n| (j) Readiness blocks before the run | Met in the delivered head's CI | `crates/api/tests/capability_readiness.rs` |\n| (k) Caps and prompt validated at write | Met in the delivered head's CI | `crates/actions/tests/capability.rs` |\n| (l) The executor config is the only source | Met in the delivered head's CI | `crates/actions/tests/agent_run_resolved.rs` |\n\nThe aggregate is present at the head: the five tables, the four forward-reference columns, the ten\nactions, the two events, the consolidation job and the one `strata_rag` client. The live register\ncarries no open rework package for S15.\n\n## Evidence\n\n- `migrations/0020_capability.sql`, `migrations/0027_run_capability_fks.sql`,\n  `seed/capability.json`, `crates/domain/src/{capability,memory}.rs`,\n  `crates/store/src/{capability,memory}.rs`, `crates/store/src/jobs/memory_consolidate.rs`,\n  `crates/actions/src/capability/*` and `crates/api/src/knowledge/*` \u2014 present at the head.\n- The checked-in test targets above; the live strata targets are `#[ignore]`d by default.\n- Statement of Architecture Work and Delivery Contract \u2014 live, board-approved; Phase-G compliance\n  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework\n  packages.\n\n## Open items\n\nNone. Former open item 1 (the live strata proof) is delivered: the ignored live suite ran against the deployed `strata-rag` at revision `fa3f6da2fb350f00c7049eccaa9f2069f14ff692` with `4 passed; 0 failed` (ingest/query/prune for one source, `two_cards_yield_two_documents` `@verify=STRATA.2`/`STRATA.5`, `pinned_version_does_not_change_pinned_hits` `@verify=STRATA.1`, `deployed_registry_serves_documents_ingest` `@verify=STRATA.6`; receipt `docs/evidence/receipts/2237/RESL.md`). Former open items 2 and 3 are delivered by `crates/api/tests/knowledge_degraded.rs` (`@verify=STRATA.3`, non-ignored in CI) and `scripts/ci/tests/no_second_vector_store.sh` (`@verify=STRATA.4`, standing CI gate in the design-pack list, #2592). No open item remains for S15.\n\n\n## Decision\n\nClose the S15 rework project. The CI-resident tests prove the memory, binding, readiness, caps and\nexecutor-config properties; the architecture contracts and Phase-G review are live; the rework\nregister is zero. The live strata receipts and the stale no-vector-store grep are recorded as open\nitems, not fabricated as passes.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.\n\n## Evidence added 2026-12-14\n\n- Former open item 2 (runtime `knowledge_degraded`) is delivered: `crates/api/tests/knowledge_degraded.rs`\n  (`@verify=STRATA.3`) runs non-ignored in CI.\n- Former open item 3 (no-second-vector-store gate) is delivered: `scripts/ci/tests/no_second_vector_store.sh`\n  (`@verify=STRATA.4`) scans SQL/migrations with a fixture self-test and is now a standing CI gate\n  in the design-pack list (#2592).\n- Open item 1 remains: the live strata proof (a) needs a reachable `strata_rag`; (b) and (f) targets\n  exist but are `#[ignore]`d, and no run receipt (`receipts/2237/RESL.md`) is on main \u2014 owned by #2237 P8.\n\n## Evidence added 2026-12-15\n\n- Open item 1 is delivered: the ignored live strata suite ran against the deployed `strata-rag` at\n  revision `fa3f6da2fb350f00c7049eccaa9f2069f14ff692` \u2014 `test result: ok. 4 passed; 0 failed;\n  0 ignored; 0 measured; 0 filtered out`\n  (`cargo-guard.py test -p conveyor-actions --test strata_live -- --ignored --nocapture`), with\n  the owner token and tenant supplied through `CONVEYOR_STRATA_RAG_TOKEN` /\n  `CONVEYOR_STRATA_RAG_TENANT` (never printed or committed):\n  - `a_document_is_ingested_queried_and_pruned_for_one_source` \u2014 ingest, query and prune one\n    source, keeping the run named by `except_run`;\n  - `two_cards_yield_two_documents` (`@verify=STRATA.2`, `STRATA.5`) \u2014 two cards with the same\n    body produce two documents with distinct source ids; after card A's run-2 ingest, pruning\n    card A's source leaves both card headers and does not delete card B's shared body;\n  - `pinned_version_does_not_change_pinned_hits` (`@verify=STRATA.1`) \u2014 receipt\n    `{\"hit_count\":1,\"leaf_count\":1,\"pack\":\"s15-pinned-\u2026@1\",\"pinned_hits_unchanged\":true}`;\n  - `deployed_registry_serves_documents_ingest` (`@verify=STRATA.6`) \u2014 the deployed registry\n    serves `documents.ingest`.\n  Receipt: `docs/evidence/receipts/2237/RESL.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:53.505288Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-84c4-77fc-9275-0aa1c9a08d4b",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a278da-be66-7710-b822-e2e57b945438",
      "document_id": "01a278da-be66-7710-b822-e2e57b945438",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a278da-be66-7710-b822-e2e57b945438.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8"
    },
    "sha256": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8",
    "size_bytes": 6163
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
  "publish_requested_at": "2026-12-15T18:33:57.651244Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 6163,
  "status": "active",
  "title": "S15 \u2014 Closure review (record completed, 2026-12-04)",
  "unit": null,
  "updated_at": "2026-12-15T18:33:57.651244Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Closure Review \u2014 S15 Capability, knowledge and memory\n\n## Outcome vs acceptance\n\n| Acceptance gate | Outcome | Evidence |\n|---|---|---|\n| (a) Domain knowledge hit carries `pack` and `layer` | Met live (2026-12-15) | `crates/actions/tests/strata_live.rs::a_document_is_ingested_queried_and_pruned_for_one_source` and `deployed_registry_serves_documents_ingest`; receipt `docs/evidence/receipts/2237/RESL.md` (STRATA.5/6) |\n| (b) Pinned version does not change the pinned hits | Met live (2026-12-15) | `crates/actions/tests/strata_live.rs::pinned_version_does_not_change_pinned_hits` (`@verify=STRATA.1`); receipt `docs/evidence/receipts/2237/RESL.md` |\n| (c) Unreachable required pack fails `knowledge_degraded` | Met in the delivered head's CI | `crates/api/tests/knowledge_degraded.rs::unreachable_pack_after_start_reports_degraded` (`@verify=STRATA.3`) |\n| (d) Hot memory, two writers and two transactions | Met in the delivered head's CI | `crates/actions/tests/process_step.rs` memory tests; `crates/store/src/run.rs:record_run_memory` |\n| (e) Cold memory digest by `source_ids` | Met in the delivered head's CI | `apps/server/tests/memory_consolidate.rs` |\n| (f) Dedupe: two cards, two documents | Met live (2026-12-15) | `crates/actions/tests/strata_live.rs::two_cards_yield_two_documents` (`@verify=STRATA.2`); receipt `docs/evidence/receipts/2237/RESL.md` |\n| (g) Consolidation replay is idempotent | Met in the delivered head's CI | `apps/server/tests/memory_consolidate.rs` |\n| (h) Run binding and `allowed_actions` refusal | Met in the delivered head's CI | `crates/actions/tests/run_capability.rs` |\n| (i) No second vector store | Met by the standing CI gate | `scripts/ci/tests/no_second_vector_store.sh` (`@verify=STRATA.4`), wired into the design-pack CI list (#2592) |\n| (j) Readiness blocks before the run | Met in the delivered head's CI | `crates/api/tests/capability_readiness.rs` |\n| (k) Caps and prompt validated at write | Met in the delivered head's CI | `crates/actions/tests/capability.rs` |\n| (l) The executor config is the only source | Met in the delivered head's CI | `crates/actions/tests/agent_run_resolved.rs` |\n\nThe aggregate is present at the head: the five tables, the four forward-reference columns, the ten\nactions, the two events, the consolidation job and the one `strata_rag` client. The live register\ncarries no open rework package for S15.\n\n## Evidence\n\n- `migrations/0020_capability.sql`, `migrations/0027_run_capability_fks.sql`,\n  `seed/capability.json`, `crates/domain/src/{capability,memory}.rs`,\n  `crates/store/src/{capability,memory}.rs`, `crates/store/src/jobs/memory_consolidate.rs`,\n  `crates/actions/src/capability/*` and `crates/api/src/knowledge/*` \u2014 present at the head.\n- The checked-in test targets above; the live strata targets are `#[ignore]`d by default.\n- Statement of Architecture Work and Delivery Contract \u2014 live, board-approved; Phase-G compliance\n  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework\n  packages.\n\n## Open items\n\nNone. Former open item 1 (the live strata proof) is delivered: the ignored live suite ran against the deployed `strata-rag` at revision `fa3f6da2fb350f00c7049eccaa9f2069f14ff692` with `4 passed; 0 failed` (ingest/query/prune for one source, `two_cards_yield_two_documents` `@verify=STRATA.2`/`STRATA.5`, `pinned_version_does_not_change_pinned_hits` `@verify=STRATA.1`, `deployed_registry_serves_documents_ingest` `@verify=STRATA.6`; receipt `docs/evidence/receipts/2237/RESL.md`). Former open items 2 and 3 are delivered by `crates/api/tests/knowledge_degraded.rs` (`@verify=STRATA.3`, non-ignored in CI) and `scripts/ci/tests/no_second_vector_store.sh` (`@verify=STRATA.4`, standing CI gate in the design-pack list, #2592). No open item remains for S15.\n\n\n## Decision\n\nClose the S15 rework project. The CI-resident tests prove the memory, binding, readiness, caps and\nexecutor-config properties; the architecture contracts and Phase-G review are live; the rework\nregister is zero. The live strata receipts and the stale no-vector-store grep are recorded as open\nitems, not fabricated as passes.\n\nDecision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.\n\n## Evidence added 2026-12-14\n\n- Former open item 2 (runtime `knowledge_degraded`) is delivered: `crates/api/tests/knowledge_degraded.rs`\n  (`@verify=STRATA.3`) runs non-ignored in CI.\n- Former open item 3 (no-second-vector-store gate) is delivered: `scripts/ci/tests/no_second_vector_store.sh`\n  (`@verify=STRATA.4`) scans SQL/migrations with a fixture self-test and is now a standing CI gate\n  in the design-pack list (#2592).\n- Open item 1 remains: the live strata proof (a) needs a reachable `strata_rag`; (b) and (f) targets\n  exist but are `#[ignore]`d, and no run receipt (`receipts/2237/RESL.md`) is on main \u2014 owned by #2237 P8.\n\n## Evidence added 2026-12-15\n\n- Open item 1 is delivered: the ignored live strata suite ran against the deployed `strata-rag` at\n  revision `fa3f6da2fb350f00c7049eccaa9f2069f14ff692` \u2014 `test result: ok. 4 passed; 0 failed;\n  0 ignored; 0 measured; 0 filtered out`\n  (`cargo-guard.py test -p conveyor-actions --test strata_live -- --ignored --nocapture`), with\n  the owner token and tenant supplied through `CONVEYOR_STRATA_RAG_TOKEN` /\n  `CONVEYOR_STRATA_RAG_TENANT` (never printed or committed):\n  - `a_document_is_ingested_queried_and_pruned_for_one_source` \u2014 ingest, query and prune one\n    source, keeping the run named by `except_run`;\n  - `two_cards_yield_two_documents` (`@verify=STRATA.2`, `STRATA.5`) \u2014 two cards with the same\n    body produce two documents with distinct source ids; after card A's run-2 ingest, pruning\n    card A's source leaves both card headers and does not delete card B's shared body;\n  - `pinned_version_does_not_change_pinned_hits` (`@verify=STRATA.1`) \u2014 receipt\n    `{\"hit_count\":1,\"leaf_count\":1,\"pack\":\"s15-pinned-\u2026@1\",\"pinned_hits_unchanged\":true}`;\n  - `deployed_registry_serves_documents_ingest` (`@verify=STRATA.6`) \u2014 the deployed registry\n    serves `documents.ingest`.\n  Receipt: `docs/evidence/receipts/2237/RESL.md`.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:33:53.505288Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27afb-84c4-77fc-9275-0aa1c9a08d4b",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a278da-be66-7710-b822-e2e57b945438",
      "document_id": "01a278da-be66-7710-b822-e2e57b945438",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-15/authoring/closure-reviews/01a278da-be66-7710-b822-e2e57b945438.md",
        "rationale": "author the missing sections from the live closure review under the template headings, preserving the recorded evidence verbatim",
        "sha256": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8",
        "source": "worklist:docs/evidence/reauthor/2026-12-15/worklist"
      },
      "sha256": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8"
    },
    "sha256": "f09da6d1fe964ac2b4bdc3b4c065f86300a58a900659103e328ebbd2f866d3d8",
    "size_bytes": 6163
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
  "publish_requested_at": "2026-12-15T18:33:57.651244Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 6163,
  "status": "active",
  "title": "S15 \u2014 Closure review (record completed, 2026-12-04)",
  "unit": null,
  "updated_at": "2026-12-15T18:33:57.651244Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:34:01.183918Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a27892-f2da-72a6-af6b-43e40a24e2fd as a new version with the same body (sha256 e831b6012c1a), then publish 01a27afb-8171-721b-adb2-5b6f166459bd under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27afb-a365-7596-9843-eb48a0fa7d00",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27afb-8171-721b-adb2-5b6f166459bd",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27afb-8171-721b-adb2-5b6f166459bd",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:34:01.183918Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a27892-f2da-72a6-af6b-43e40a24e2fd as a new version with the same body (sha256 e831b6012c1a), then publish 01a27afb-8171-721b-adb2-5b6f166459bd under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27afb-a365-7596-9843-eb48a0fa7d00",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27afb-8171-721b-adb2-5b6f166459bd",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27afb-8171-721b-adb2-5b6f166459bd",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:34:01.742613Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a278da-be66-7710-b822-e2e57b945438 as a new version with the same body (sha256 f09da6d1fe96), then publish 01a27afb-84c4-77fc-9275-0aa1c9a08d4b under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27afb-a5a5-781c-9a5f-94c570c02f1a",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27afb-84c4-77fc-9275-0aa1c9a08d4b",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27afb-84c4-77fc-9275-0aa1c9a08d4b",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:34:01.742613Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a278da-be66-7710-b822-e2e57b945438 as a new version with the same body (sha256 f09da6d1fe96), then publish 01a27afb-84c4-77fc-9275-0aa1c9a08d4b under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27afb-a5a5-781c-9a5f-94c570c02f1a",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27afb-84c4-77fc-9275-0aa1c9a08d4b",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27afb-84c4-77fc-9275-0aa1c9a08d4b",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:34:01.713726Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a278da-a22a-7103-874e-709294862d7b as a new version with the same body (sha256 f09da6d1fe96), then publish 01a27afb-82f3-708e-83ac-1a925065b919 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27afb-a585-7a70-bec0-14a114909374",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27afb-82f3-708e-83ac-1a925065b919",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27afb-82f3-708e-83ac-1a925065b919",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:34:01.713726Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a278da-a22a-7103-874e-709294862d7b as a new version with the same body (sha256 f09da6d1fe96), then publish 01a27afb-82f3-708e-83ac-1a925065b919 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27afb-a585-7a70-bec0-14a114909374",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27afb-82f3-708e-83ac-1a925065b919",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27afb-82f3-708e-83ac-1a925065b919",
  "version": 1
}
```
