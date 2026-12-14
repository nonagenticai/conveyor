# Re-author governance outputs — the governed batch

Every write this run made through `scripts/programme-record.py` (the deployed engine's operator path: ssh + `conveyor admin action invoke`, as the tenant's service actor) and the row each write read back.

```
== write: documents.compose ==
{
  "body": "# PI Plan \u2014 conveyor buildout, tranche 3\n\nThe plan for tranche 3 (S04, T13, T3): the objectives this increment is judged against, the\ndeliverables materialised for it, and the constraints the order respects.\n\n## Objectives\n\n- **O1 (BV 10, committed).** T13 proves the governed call path: release-grant enforcement at\n  `tools.call`, job storage over the broker, retirement over the zero-use report, and long-op\n  resume (`v1-w4a-5`).\n- **O2 (BV 8, committed).** The v1 verdict is a published table: every SPEC_V2 \u00a712 slice gate is\n  executed and recorded `implemented | partial | absent` with evidence (`scripts/verify-slices.py`).\n- **O3 (BV 9, committed).** The three registers are operated: fourteen programme risks with owners\n  and review dates, fifty-seven ADR rows, and B1\u2013B7 baselined and evaluated.\n- **O4 (BV 6, committed).** The record instruments tell the truth: render, strict audit, register\n  checks and a promotion journal that replays every programme write.\n- **O5 (BV 6, uncommitted).** S04 delivers the ActionSpec derive crate and the registry and spec\n  vocabularies with manifests that execute their own gates.\n- **O6 (BV 5, uncommitted).** T3 records the change path, the scope baseline, the compliance review\n  and the closure with published evidence.\n\n## Plan\n\n- T13: the tool platform deliverable (`01a20277-8d10-702f-a975-4dd6469e7b1d`) is accepted with\n  typed evidence, and the P1 batch (job storage, release grant, retirement, long-op resume) lands\n  on the lane.\n- S04: two open deliverables (the ActionSpec derive crate; the registry and spec vocabularies) and\n  the verdict harness that executes the manifests.\n- T3: the change path (consuming `v1-change-1`), the scope baseline, the compliance review and the\n  closure.\n\n## WSJF order\n\nOrdered by business value against the tranche's risk: O1 (10), O3 (9), O2 (8), O4 (6), O5 (6),\nO6 (5). The score itself is computed from the four typed inputs by the standard's `wsjf_order`\ncheck wherever accepted WBS rows carry them; it is never stored on the plan.\n\n## Capacity and WIP\n\nOne live-record writer; one Rust build at a time in the shared target; at most six concurrent\nread/audit agents; one open card per writer. The tranche is a record boundary, not a calendar:\ntranche 4 is authorised as soon as the tr3 review is recorded and the dependency graph allows.\n\n## Evidence\n\n- Cadence row `01a20280-a739-7bb9-823f-232f34b32aaa` (kind `pi`, period `tranche-3`).\n- Plan gate approval `01a2051a-2908-7464-9b8e-5b9fa7b0b29f` \u2014 an `approved` PI-plan gate with a\n  `rule` decision carrying `via.delegation_ref` `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`.\n- Tranche row `01a1e9e0-eb54-74d8-a2b5-44fb2b87eb52`.\n- The promotion journal `docs/evidence/record/journal.jsonl`.\n\n## Dependencies\n\n- T3 depends on `v1-change-1` (the approval's `meta.change_id`).\n- T13 depends on `v1-p1110-1`, `v1-p119-1` (retirement half; the kata half is re-anchored to T5)\n  and `v1-w4a-5`.\n- S04 depends on the verdict harness executing its manifests.\n\n## Backlog refinement\n\nThe tr3 refinement cadence `01a20280-d52b-7791-a9b1-ebc2a10b5c3d` re-scored the backlog before\nthis plan was taken: `v1-w4a-5` moved from unscored to committed, the ADR seed to delivered, the\nkata contract-test instrument to T5 scope, and the programme artefact factory to the published\nprogramme set with per-project cards following.\n",
  "card_id": null,
  "category": "pi-plan",
  "content_hash": "119b5ddd2d17537a885f81229a0ea430e01eefd873f7544346d9b501ff3edb50",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.193683Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-94c7-738d-80d6-e24d0b480ef1",
  "kind": "document",
  "meta": {
    "category": "pi-plan",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "pi-plan",
      "claim_id": "output:01a2220d-4ee3-76b9-a999-2a866ad61d68",
      "document_id": "01a2220d-4ee3-76b9-a999-2a866ad61d68",
      "sha256": "119b5ddd2d17537a885f81229a0ea430e01eefd873f7544346d9b501ff3edb50"
    },
    "sha256": "119b5ddd2d17537a885f81229a0ea430e01eefd873f7544346d9b501ff3edb50",
    "size_bytes": 3368,
    "unit": "tranche-3"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3368,
  "status": "active",
  "title": "PI Plan \u2014 conveyor buildout, tranche 3",
  "unit": "tranche-3",
  "updated_at": "2026-12-14T17:06:58.193683Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# PI Plan \u2014 conveyor buildout, tranche 3\n\nThe plan for tranche 3 (S04, T13, T3): the objectives this increment is judged against, the\ndeliverables materialised for it, and the constraints the order respects.\n\n## Objectives\n\n- **O1 (BV 10, committed).** T13 proves the governed call path: release-grant enforcement at\n  `tools.call`, job storage over the broker, retirement over the zero-use report, and long-op\n  resume (`v1-w4a-5`).\n- **O2 (BV 8, committed).** The v1 verdict is a published table: every SPEC_V2 \u00a712 slice gate is\n  executed and recorded `implemented | partial | absent` with evidence (`scripts/verify-slices.py`).\n- **O3 (BV 9, committed).** The three registers are operated: fourteen programme risks with owners\n  and review dates, fifty-seven ADR rows, and B1\u2013B7 baselined and evaluated.\n- **O4 (BV 6, committed).** The record instruments tell the truth: render, strict audit, register\n  checks and a promotion journal that replays every programme write.\n- **O5 (BV 6, uncommitted).** S04 delivers the ActionSpec derive crate and the registry and spec\n  vocabularies with manifests that execute their own gates.\n- **O6 (BV 5, uncommitted).** T3 records the change path, the scope baseline, the compliance review\n  and the closure with published evidence.\n\n## Plan\n\n- T13: the tool platform deliverable (`01a20277-8d10-702f-a975-4dd6469e7b1d`) is accepted with\n  typed evidence, and the P1 batch (job storage, release grant, retirement, long-op resume) lands\n  on the lane.\n- S04: two open deliverables (the ActionSpec derive crate; the registry and spec vocabularies) and\n  the verdict harness that executes the manifests.\n- T3: the change path (consuming `v1-change-1`), the scope baseline, the compliance review and the\n  closure.\n\n## WSJF order\n\nOrdered by business value against the tranche's risk: O1 (10), O3 (9), O2 (8), O4 (6), O5 (6),\nO6 (5). The score itself is computed from the four typed inputs by the standard's `wsjf_order`\ncheck wherever accepted WBS rows carry them; it is never stored on the plan.\n\n## Capacity and WIP\n\nOne live-record writer; one Rust build at a time in the shared target; at most six concurrent\nread/audit agents; one open card per writer. The tranche is a record boundary, not a calendar:\ntranche 4 is authorised as soon as the tr3 review is recorded and the dependency graph allows.\n\n## Evidence\n\n- Cadence row `01a20280-a739-7bb9-823f-232f34b32aaa` (kind `pi`, period `tranche-3`).\n- Plan gate approval `01a2051a-2908-7464-9b8e-5b9fa7b0b29f` \u2014 an `approved` PI-plan gate with a\n  `rule` decision carrying `via.delegation_ref` `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`.\n- Tranche row `01a1e9e0-eb54-74d8-a2b5-44fb2b87eb52`.\n- The promotion journal `docs/evidence/record/journal.jsonl`.\n\n## Dependencies\n\n- T3 depends on `v1-change-1` (the approval's `meta.change_id`).\n- T13 depends on `v1-p1110-1`, `v1-p119-1` (retirement half; the kata half is re-anchored to T5)\n  and `v1-w4a-5`.\n- S04 depends on the verdict harness executing its manifests.\n\n## Backlog refinement\n\nThe tr3 refinement cadence `01a20280-d52b-7791-a9b1-ebc2a10b5c3d` re-scored the backlog before\nthis plan was taken: `v1-w4a-5` moved from unscored to committed, the ADR seed to delivered, the\nkata contract-test instrument to T5 scope, and the programme artefact factory to the published\nprogramme set with per-project cards following.\n",
  "card_id": null,
  "category": "pi-plan",
  "content_hash": "119b5ddd2d17537a885f81229a0ea430e01eefd873f7544346d9b501ff3edb50",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.193683Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-94c7-738d-80d6-e24d0b480ef1",
  "kind": "document",
  "meta": {
    "category": "pi-plan",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "pi-plan",
      "claim_id": "output:01a2220d-4ee3-76b9-a999-2a866ad61d68",
      "document_id": "01a2220d-4ee3-76b9-a999-2a866ad61d68",
      "sha256": "119b5ddd2d17537a885f81229a0ea430e01eefd873f7544346d9b501ff3edb50"
    },
    "sha256": "119b5ddd2d17537a885f81229a0ea430e01eefd873f7544346d9b501ff3edb50",
    "size_bytes": 3368,
    "unit": "tranche-3"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3368,
  "status": "active",
  "title": "PI Plan \u2014 conveyor buildout, tranche 3",
  "unit": "tranche-3",
  "updated_at": "2026-12-14T17:06:58.193683Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# T3 \u2014 Gap analysis\n\n## Baseline\n\nBefore the record was completed, T3 was closed without a baseline, a delivery contract or a Phase-G\nreview: the PM path had code but no governed record.\n\n## Target\n\nThe T3 gate: PM runs a request end to end; cannot approve its own gate; a baseline change requires\na change request \u2014 with the charter, frozen baseline, contract, review and closure recorded.\n\n## Gaps and work packages\n\n- The vacuous closure \u2192 reopened and re-closed with the record (this document set).\n- The missing typed artefacts \u2192 seven approved artefact rows.\n- The missing TOGAF documents \u2192 the seven published documents of this set.\n- The acceptance of the deliverables \u2192 change `01a2052e-5648\u2026`, approved.\n",
  "card_id": null,
  "category": "gap-analysis",
  "content_hash": "61fd350d37ec89a05b420e1e8724efaa104ed01d303793775206eb8a595e86dc",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.187969Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-9497-73cf-9393-bce9c9f9cfca",
  "kind": "document",
  "meta": {
    "category": "gap-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "gap-analysis",
      "claim_id": "output:01a2220b-a348-7183-be82-91c97111e4af",
      "document_id": "01a2220b-a348-7183-be82-91c97111e4af",
      "sha256": "61fd350d37ec89a05b420e1e8724efaa104ed01d303793775206eb8a595e86dc"
    },
    "sha256": "61fd350d37ec89a05b420e1e8724efaa104ed01d303793775206eb8a595e86dc",
    "size_bytes": 728,
    "unit": "T3"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 728,
  "status": "active",
  "title": "T3 \u2014 Gap analysis",
  "unit": "T3",
  "updated_at": "2026-12-14T17:06:58.187969Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# T3 \u2014 Gap analysis\n\n## Baseline\n\nBefore the record was completed, T3 was closed without a baseline, a delivery contract or a Phase-G\nreview: the PM path had code but no governed record.\n\n## Target\n\nThe T3 gate: PM runs a request end to end; cannot approve its own gate; a baseline change requires\na change request \u2014 with the charter, frozen baseline, contract, review and closure recorded.\n\n## Gaps and work packages\n\n- The vacuous closure \u2192 reopened and re-closed with the record (this document set).\n- The missing typed artefacts \u2192 seven approved artefact rows.\n- The missing TOGAF documents \u2192 the seven published documents of this set.\n- The acceptance of the deliverables \u2192 change `01a2052e-5648\u2026`, approved.\n",
  "card_id": null,
  "category": "gap-analysis",
  "content_hash": "61fd350d37ec89a05b420e1e8724efaa104ed01d303793775206eb8a595e86dc",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.187969Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-9497-73cf-9393-bce9c9f9cfca",
  "kind": "document",
  "meta": {
    "category": "gap-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "gap-analysis",
      "claim_id": "output:01a2220b-a348-7183-be82-91c97111e4af",
      "document_id": "01a2220b-a348-7183-be82-91c97111e4af",
      "sha256": "61fd350d37ec89a05b420e1e8724efaa104ed01d303793775206eb8a595e86dc"
    },
    "sha256": "61fd350d37ec89a05b420e1e8724efaa104ed01d303793775206eb8a595e86dc",
    "size_bytes": 728,
    "unit": "T3"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 728,
  "status": "active",
  "title": "T3 \u2014 Gap analysis",
  "unit": "T3",
  "updated_at": "2026-12-14T17:06:58.187969Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "---\ndocument: GEMBA-WALK/change-request-001\nversion: 1\nstatus: proposed\nproject: GEMBA-WALK\ncategory: change-request\nowner: programme-architect\nreviewer: Architecture Board\nreview_date: 2026-11-27\nchange: CR-WALK-001\n---\n\n# GEMBA-WALK \u2014 Change request 001: the game host and its own identity\n\n## Change requests\n\nChange the accepted delivery architecture for the Gemba Walk from **a `/walk/` sub-site on the\noperator origin using the `conveyor-web` client, with production sign-in deferred**, to **a\nfirst-class client served at `https://game.nonagentic.ai/` with its own public Keycloak client\n`conveyor-game`**, while keeping one image, one service, one API and one principal set.\n\nThe owner's direction of 2026-11-27 is the driver: the game is a secondary UI that may become the\nprimary UI, it needs its own Keycloak setup and its own URL, and the UI must work first time.\n\nThis request changes the scope of G0 (#813), the frozen route model (W0), the serving architecture\n(SPEC \u00a74/\u00a710), the identity contract (ADR 0021 decision 4), and the governing decisions D67 and\n\u00a710.5.11. It does **not** change the parity goal, the action registry, the data model, the\n`apps/web` client, or the primacy decision (P6).\n\n## 2. Why the accepted design no longer meets the direction\n\n| Accepted position | Source | Why it falls short |\n|---|---|---|\n| static sub-site at `/walk/`, same image and origin | ADR 0021 decision 1; SPEC \u00a74, \u00a710 | a sub-path on the operator origin cannot be the game's own product URL; a later promotion would require a second move |\n| the same public client with a `/walk/` redirect URI, or a dedicated client \"if the identity operator prefers isolation\" | ADR 0021 decision 4; SPEC \u00a710 | leaves the identity question open; the owner has now chosen isolation; a production sign-in is not provable on the operator client's redirect set |\n| production sign-in is `acceptance-blocked-by` an external redirect registration | issue #813; plan \u00a77 | the owner has made the identity setup part of the work; an acceptance-blocked scenario is not \"works first time\" |\n| the walk path is `/walk` + app path | plan \u00a74; census | a game host at the root makes parity an equality; keeping the prefix on the new host would ship an artificial URL |\n\n## 3. Options considered\n\n| Option | Shape | Assessment |\n|---|---|---|\n| **A. Keep the sub-site; add a redirect URI** | `https://conveyor.nonagentic.ai/walk/`, `conveyor-web` | Rejected. It does not give the game its own URL or its own client, and the owner's direction names both. It also makes a later primacy move a second migration. |\n| **B. New realm, new deployment, new host** | realm `game`, its own service and image, `game.nonagentic.ai` | Rejected. A second realm duplicates the user set and breaks single sign-on; a second deployment doubles the runtime, secrets, probes, image and CI surface for no capability. The estate's realm policy is one realm per app, and `conveyor` already is that realm. |\n| **C. Same image and service, second host, dedicated client in the same realm** | `conveyor-public-vs` gains `game.nonagentic.ai`; the server dispatches on `Host`; Keycloak gains public client `conveyor-game` in realm `conveyor`; the API accepts the two-client `azp` allowlist | **Chosen.** It gives the game its own URL, session client and redirect policy with no new runtime, no CORS (the API is same-origin on both hosts), no duplicated users and a reversible rollout. |\n\n## Impact\n\n### 4.1 Scope\n\n- **W0 (census and instrument)** is amended: the census's `walk` field becomes the host-rooted app\n  path (`/portfolio`, not `/walk/portfolio`; the entrance is `/`). The route and action counts stay\n  52 / 598 at the re-baseline. The instrument's claim checks are unchanged; only the key changes.\n- **W2 is split** into W2a (serving and identity), W2b (the client), W2c (tests and CI). G0's\n  parts gain the host matrix, the identity acceptance and the live proof.\n- **A second repository change** is part of the unit: `gitops-production` gains the Keycloak client,\n  the tunnel ingress, the VirtualService host and the deployment env. It is one PR in that repo,\n  delivered with the same evidence discipline.\n- **Out of scope remains**: S1\u2013S4, any new table/action/event/read route, a second realm, a second\n  deployment, a new port, primacy, and any production data write.\n\n### 4.2 Schedule\n\nNo calendar change. The stage order changes: the change record and the delegated decision are\nrecorded **before** the build; the conveyor image is deployed **before** the game host is routed;\nthe realm Job runs **before** the live sign-in proof.\n\n### 4.3 Cost\n\n| Item | Cost |\n|---|---|\n| Runtime | none: the same process, image, service and database; the second host is another VirtualService host |\n| Keycloak | one public client and one audience mapper in an existing realm; the manual realm Job re-run |\n| Build/CI | one wasm build in the existing image stage and the walk workflow; no new runner class |\n| Test | the host matrix (Rust integration) and one deployed OIDC spec; the dev suite is unchanged |\n| Operations | one more hostname in the tunnel ConfigMap and one more line in the dns-ensure-derived DNS; no cert or gateway change |\n\n### 4.4 Benefit\n\nB8 remains the project's enabling benefit; this change does not claim a measured benefit. The\nenabling effects are concrete: a product URL the owner named; a separate client session and\nredirect policy; a production sign-in that can be proven; and a first-class path to the P6 primacy\ndecision without a later migration.\n\n### 4.5 Risk\n\n| Change to the register | Detail |\n|---|---|\n| R-WALK-4 closed | the OIDC redirect/client is no longer external; it is delivered and proven in this unit |\n| R-WALK-6 added | the game host could serve an operator surface (MCP, design, operator index); controlled by a router-level host gate, a host-aware static dispatch, `app()` integration tests and live 404 probes |\n| R-WALK-7 added | the `azp` allowlist could widen the replay guard or default the game id from the audience; controlled by an explicit optional field, a two-id allowlist and rejection tests |\n| R-WALK-8 added | the Keycloak client could drift or the manual Job could be skipped; controlled by a git-managed rep, a create-or-refuse preflight and an admin-API read-back |\n| R-WALK-9 added | DNS, tunnel or VirtualService lag could make the host unavailable after the merge; controlled by the dns-ensure read-back and the live probes |\n\n### 4.6 Affected contracts and decisions\n\n- **SoAW v2** \u2014 the Phase-A assignment now includes the host and the production identity; the\n  contract is superseded, not edited in place.\n- **Delivery contract (Phase F)** \u2014 created with the amended commitments and the host/identity\n  evidence method.\n- **SPEC_V2 D68** \u2014 supersedes D67 in part; \u00a710.5.11's serving sentence is amended with a pointer.\n- **Typed artefacts** \u2014 `solution_concept`, `requirements_catalog` and `technology_standards`\n  supersede to v3; `data_entity_catalog` is unchanged (no new entity).\n- **ADR 0021 decisions 1 and 4** \u2014 superseded in part by ADR 0024; the rest stands.\n\n## Decisions\n\n**Approved as a delegated rule decision under the published delegation of 2026-11-22 (reference\n`01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; expiry 2027-02-18) \u2014 not a human signature.** The\nArchitecture Board decision is recorded live with that reference; the SoAW v2 and the delivery\ncontract are approved by a distinct approver. The owner's direction is the request's driver; the\ndelegation is what permits the routine gate to be decided without a human signature.\n\n## 6. Implementation order\n\n1. This request and ADR 0024 are committed; the affected documents are versioned.\n2. The live `changes.request`, Board decision, SoAW v2 supersession and delivery contract are\n   recorded and read back.\n3. The gitops change is prepared and reviewed; it is **not merged** yet.\n4. The conveyor service and identity code and the walk client are built, tested and merged; the\n   image is deployed with the game host configured but **not routed**.\n5. The gitops change is merged; Flux applies the env, the tunnel ingress and the VirtualService\n   host; the realm Job is run; the client and mapper are read back from the admin API.\n6. The live host and the real sign-in are proven; the evidence is recorded; the issue closes.\n\n## 7. Acceptance evidence\n\n| Scenario | Evidence |\n|---|---|\n| The census is re-keyed and the instrument still checks claims | `python3 scripts/build-walk-coverage.py --check` + `--self-test` + the re-frozen census |\n| The game host serves only the walk and the API | Rust host-matrix tests through `app()`, including `/mcp` and `/design` 404 |\n| The operator host is unchanged and redirects the legacy path | the operator tests + the `/walk/portfolio` 308 |\n| The Keycloak client exists and is correct | the realm Job log + an admin-API read of `conveyor-game`, its redirect URIs, web origins, PKCE and the `conveyor` audience mapper |\n| A real production sign-in works | the deployed Playwright OIDC spec as `conveyor-e2e`, the Portfolio read and `/api/me` 200 |\n| The change is governed | the live change row, the Board decision, SoAW v2, the delivery contract and the document read-backs |\n\n## 8. Rollback\n\nRemove `game.nonagentic.ai` from `conveyor-public-vs` and the cloudflared ingress, and drop the two\ndeployment env values; the service and the operator origin are unaffected, and the Keycloak client\nstays inert. The walk tree and the `/walk/*` 308 can be removed in a follow-up if the direction is\nreversed; no data is migrated, so there is nothing to roll back in the database. A rollback is a\nchange request with its own evidence.\n\n## 9. Links\n\n- ADR 0024: `../../../decisions/0024-gemba-walk-host-and-identity.md`\n- ADR 0021: `../../../decisions/0021-gemba-walk-client.md`\n- Spec: `../../../design/GEMBA-WALK-SPEC.md` \u00a74, \u00a79, \u00a710, \u00a711\n- Plan: `../../../plans/GEMBA-WALK.md` \u00a77, \u00a78, \u00a710\n- WBS/registers: `07-governance-and-evidence.md`\n- Artefact register: `03-artifact-register.md`\n- Issue: #813 (G0); S1\u2013S4 #814\u2013#817\n- Delegation: `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` (expiry 2027-02-18)\n",
  "card_id": null,
  "category": "change-control",
  "content_hash": "d2ff4e28b67e4e509641e167a11ea40f2a19f3d466a932aadb04257276a4a631",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.438324Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-955f-73eb-ad3d-961ac315790d",
  "kind": "document",
  "meta": {
    "category": "change-control",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "change-control",
      "claim_id": "output:01a21bf9-ea76-7286-9cd8-e3127df29d09",
      "document_id": "01a21bf9-ea76-7286-9cd8-e3127df29d09",
      "sha256": "d2ff4e28b67e4e509641e167a11ea40f2a19f3d466a932aadb04257276a4a631"
    },
    "sha256": "d2ff4e28b67e4e509641e167a11ea40f2a19f3d466a932aadb04257276a4a631",
    "size_bytes": 10177,
    "unit": "#813"
  },
  "parent_document_id": null,
  "project_id": "01a21af4-f064-79b3-b302-7d9d81f9d072",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 10177,
  "status": "active",
  "title": "CR-WALK-001 \u2014 Change request: the game host and its own identity",
  "unit": "#813",
  "updated_at": "2026-12-14T17:06:58.438324Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "---\ndocument: GEMBA-WALK/change-request-001\nversion: 1\nstatus: proposed\nproject: GEMBA-WALK\ncategory: change-request\nowner: programme-architect\nreviewer: Architecture Board\nreview_date: 2026-11-27\nchange: CR-WALK-001\n---\n\n# GEMBA-WALK \u2014 Change request 001: the game host and its own identity\n\n## Change requests\n\nChange the accepted delivery architecture for the Gemba Walk from **a `/walk/` sub-site on the\noperator origin using the `conveyor-web` client, with production sign-in deferred**, to **a\nfirst-class client served at `https://game.nonagentic.ai/` with its own public Keycloak client\n`conveyor-game`**, while keeping one image, one service, one API and one principal set.\n\nThe owner's direction of 2026-11-27 is the driver: the game is a secondary UI that may become the\nprimary UI, it needs its own Keycloak setup and its own URL, and the UI must work first time.\n\nThis request changes the scope of G0 (#813), the frozen route model (W0), the serving architecture\n(SPEC \u00a74/\u00a710), the identity contract (ADR 0021 decision 4), and the governing decisions D67 and\n\u00a710.5.11. It does **not** change the parity goal, the action registry, the data model, the\n`apps/web` client, or the primacy decision (P6).\n\n## 2. Why the accepted design no longer meets the direction\n\n| Accepted position | Source | Why it falls short |\n|---|---|---|\n| static sub-site at `/walk/`, same image and origin | ADR 0021 decision 1; SPEC \u00a74, \u00a710 | a sub-path on the operator origin cannot be the game's own product URL; a later promotion would require a second move |\n| the same public client with a `/walk/` redirect URI, or a dedicated client \"if the identity operator prefers isolation\" | ADR 0021 decision 4; SPEC \u00a710 | leaves the identity question open; the owner has now chosen isolation; a production sign-in is not provable on the operator client's redirect set |\n| production sign-in is `acceptance-blocked-by` an external redirect registration | issue #813; plan \u00a77 | the owner has made the identity setup part of the work; an acceptance-blocked scenario is not \"works first time\" |\n| the walk path is `/walk` + app path | plan \u00a74; census | a game host at the root makes parity an equality; keeping the prefix on the new host would ship an artificial URL |\n\n## 3. Options considered\n\n| Option | Shape | Assessment |\n|---|---|---|\n| **A. Keep the sub-site; add a redirect URI** | `https://conveyor.nonagentic.ai/walk/`, `conveyor-web` | Rejected. It does not give the game its own URL or its own client, and the owner's direction names both. It also makes a later primacy move a second migration. |\n| **B. New realm, new deployment, new host** | realm `game`, its own service and image, `game.nonagentic.ai` | Rejected. A second realm duplicates the user set and breaks single sign-on; a second deployment doubles the runtime, secrets, probes, image and CI surface for no capability. The estate's realm policy is one realm per app, and `conveyor` already is that realm. |\n| **C. Same image and service, second host, dedicated client in the same realm** | `conveyor-public-vs` gains `game.nonagentic.ai`; the server dispatches on `Host`; Keycloak gains public client `conveyor-game` in realm `conveyor`; the API accepts the two-client `azp` allowlist | **Chosen.** It gives the game its own URL, session client and redirect policy with no new runtime, no CORS (the API is same-origin on both hosts), no duplicated users and a reversible rollout. |\n\n## Impact\n\n### 4.1 Scope\n\n- **W0 (census and instrument)** is amended: the census's `walk` field becomes the host-rooted app\n  path (`/portfolio`, not `/walk/portfolio`; the entrance is `/`). The route and action counts stay\n  52 / 598 at the re-baseline. The instrument's claim checks are unchanged; only the key changes.\n- **W2 is split** into W2a (serving and identity), W2b (the client), W2c (tests and CI). G0's\n  parts gain the host matrix, the identity acceptance and the live proof.\n- **A second repository change** is part of the unit: `gitops-production` gains the Keycloak client,\n  the tunnel ingress, the VirtualService host and the deployment env. It is one PR in that repo,\n  delivered with the same evidence discipline.\n- **Out of scope remains**: S1\u2013S4, any new table/action/event/read route, a second realm, a second\n  deployment, a new port, primacy, and any production data write.\n\n### 4.2 Schedule\n\nNo calendar change. The stage order changes: the change record and the delegated decision are\nrecorded **before** the build; the conveyor image is deployed **before** the game host is routed;\nthe realm Job runs **before** the live sign-in proof.\n\n### 4.3 Cost\n\n| Item | Cost |\n|---|---|\n| Runtime | none: the same process, image, service and database; the second host is another VirtualService host |\n| Keycloak | one public client and one audience mapper in an existing realm; the manual realm Job re-run |\n| Build/CI | one wasm build in the existing image stage and the walk workflow; no new runner class |\n| Test | the host matrix (Rust integration) and one deployed OIDC spec; the dev suite is unchanged |\n| Operations | one more hostname in the tunnel ConfigMap and one more line in the dns-ensure-derived DNS; no cert or gateway change |\n\n### 4.4 Benefit\n\nB8 remains the project's enabling benefit; this change does not claim a measured benefit. The\nenabling effects are concrete: a product URL the owner named; a separate client session and\nredirect policy; a production sign-in that can be proven; and a first-class path to the P6 primacy\ndecision without a later migration.\n\n### 4.5 Risk\n\n| Change to the register | Detail |\n|---|---|\n| R-WALK-4 closed | the OIDC redirect/client is no longer external; it is delivered and proven in this unit |\n| R-WALK-6 added | the game host could serve an operator surface (MCP, design, operator index); controlled by a router-level host gate, a host-aware static dispatch, `app()` integration tests and live 404 probes |\n| R-WALK-7 added | the `azp` allowlist could widen the replay guard or default the game id from the audience; controlled by an explicit optional field, a two-id allowlist and rejection tests |\n| R-WALK-8 added | the Keycloak client could drift or the manual Job could be skipped; controlled by a git-managed rep, a create-or-refuse preflight and an admin-API read-back |\n| R-WALK-9 added | DNS, tunnel or VirtualService lag could make the host unavailable after the merge; controlled by the dns-ensure read-back and the live probes |\n\n### 4.6 Affected contracts and decisions\n\n- **SoAW v2** \u2014 the Phase-A assignment now includes the host and the production identity; the\n  contract is superseded, not edited in place.\n- **Delivery contract (Phase F)** \u2014 created with the amended commitments and the host/identity\n  evidence method.\n- **SPEC_V2 D68** \u2014 supersedes D67 in part; \u00a710.5.11's serving sentence is amended with a pointer.\n- **Typed artefacts** \u2014 `solution_concept`, `requirements_catalog` and `technology_standards`\n  supersede to v3; `data_entity_catalog` is unchanged (no new entity).\n- **ADR 0021 decisions 1 and 4** \u2014 superseded in part by ADR 0024; the rest stands.\n\n## Decisions\n\n**Approved as a delegated rule decision under the published delegation of 2026-11-22 (reference\n`01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; expiry 2027-02-18) \u2014 not a human signature.** The\nArchitecture Board decision is recorded live with that reference; the SoAW v2 and the delivery\ncontract are approved by a distinct approver. The owner's direction is the request's driver; the\ndelegation is what permits the routine gate to be decided without a human signature.\n\n## 6. Implementation order\n\n1. This request and ADR 0024 are committed; the affected documents are versioned.\n2. The live `changes.request`, Board decision, SoAW v2 supersession and delivery contract are\n   recorded and read back.\n3. The gitops change is prepared and reviewed; it is **not merged** yet.\n4. The conveyor service and identity code and the walk client are built, tested and merged; the\n   image is deployed with the game host configured but **not routed**.\n5. The gitops change is merged; Flux applies the env, the tunnel ingress and the VirtualService\n   host; the realm Job is run; the client and mapper are read back from the admin API.\n6. The live host and the real sign-in are proven; the evidence is recorded; the issue closes.\n\n## 7. Acceptance evidence\n\n| Scenario | Evidence |\n|---|---|\n| The census is re-keyed and the instrument still checks claims | `python3 scripts/build-walk-coverage.py --check` + `--self-test` + the re-frozen census |\n| The game host serves only the walk and the API | Rust host-matrix tests through `app()`, including `/mcp` and `/design` 404 |\n| The operator host is unchanged and redirects the legacy path | the operator tests + the `/walk/portfolio` 308 |\n| The Keycloak client exists and is correct | the realm Job log + an admin-API read of `conveyor-game`, its redirect URIs, web origins, PKCE and the `conveyor` audience mapper |\n| A real production sign-in works | the deployed Playwright OIDC spec as `conveyor-e2e`, the Portfolio read and `/api/me` 200 |\n| The change is governed | the live change row, the Board decision, SoAW v2, the delivery contract and the document read-backs |\n\n## 8. Rollback\n\nRemove `game.nonagentic.ai` from `conveyor-public-vs` and the cloudflared ingress, and drop the two\ndeployment env values; the service and the operator origin are unaffected, and the Keycloak client\nstays inert. The walk tree and the `/walk/*` 308 can be removed in a follow-up if the direction is\nreversed; no data is migrated, so there is nothing to roll back in the database. A rollback is a\nchange request with its own evidence.\n\n## 9. Links\n\n- ADR 0024: `../../../decisions/0024-gemba-walk-host-and-identity.md`\n- ADR 0021: `../../../decisions/0021-gemba-walk-client.md`\n- Spec: `../../../design/GEMBA-WALK-SPEC.md` \u00a74, \u00a79, \u00a710, \u00a711\n- Plan: `../../../plans/GEMBA-WALK.md` \u00a77, \u00a78, \u00a710\n- WBS/registers: `07-governance-and-evidence.md`\n- Artefact register: `03-artifact-register.md`\n- Issue: #813 (G0); S1\u2013S4 #814\u2013#817\n- Delegation: `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` (expiry 2027-02-18)\n",
  "card_id": null,
  "category": "change-control",
  "content_hash": "d2ff4e28b67e4e509641e167a11ea40f2a19f3d466a932aadb04257276a4a631",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.438324Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-955f-73eb-ad3d-961ac315790d",
  "kind": "document",
  "meta": {
    "category": "change-control",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "change-control",
      "claim_id": "output:01a21bf9-ea76-7286-9cd8-e3127df29d09",
      "document_id": "01a21bf9-ea76-7286-9cd8-e3127df29d09",
      "sha256": "d2ff4e28b67e4e509641e167a11ea40f2a19f3d466a932aadb04257276a4a631"
    },
    "sha256": "d2ff4e28b67e4e509641e167a11ea40f2a19f3d466a932aadb04257276a4a631",
    "size_bytes": 10177,
    "unit": "#813"
  },
  "parent_document_id": null,
  "project_id": "01a21af4-f064-79b3-b302-7d9d81f9d072",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 10177,
  "status": "active",
  "title": "CR-WALK-001 \u2014 Change request: the game host and its own identity",
  "unit": "#813",
  "updated_at": "2026-12-14T17:06:58.438324Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# T3 \u2014 Candidate solutions\n\n## Candidates\n\n1. A new PM engine with its own state machine.\n2. The spine primitives composed by a PM job (chosen).\n3. A procedure-driven PM run over the bus.\n\n## Criteria\n\nDual control must be structural; the record must be the same rows every other surface reads; the\napproach must not fork the action registry; a baseline change must be a first-class change row.\n\n## Options rejected\n\nCandidate 1 duplicates the approval and baseline primitives and would fork the record. Candidate 3\nmakes the PM's gates depend on a run's completion; the gates must hold outside any run. Candidate 2\ncomposes `charter`, `projects.baseline`, `changes.request`, `close_request` and `close`, which are\nthe programme's own primitives.\n",
  "card_id": null,
  "category": "candidate-solutions",
  "content_hash": "ae720ebb30ae5797ca14fa755a57aadd0bf41cef01c58c14f369a11077d8bd87",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.465879Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-957d-73b3-967a-ed62f3ae6d7e",
  "kind": "document",
  "meta": {
    "category": "candidate-solutions",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "candidate-solutions",
      "claim_id": "output:01a2220b-913f-72c0-867f-ab7c62fb9938",
      "document_id": "01a2220b-913f-72c0-867f-ab7c62fb9938",
      "sha256": "ae720ebb30ae5797ca14fa755a57aadd0bf41cef01c58c14f369a11077d8bd87"
    },
    "sha256": "ae720ebb30ae5797ca14fa755a57aadd0bf41cef01c58c14f369a11077d8bd87",
    "size_bytes": 749,
    "unit": "T3"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 749,
  "status": "active",
  "title": "T3 \u2014 Candidate solutions",
  "unit": "T3",
  "updated_at": "2026-12-14T17:06:58.465879Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# T3 \u2014 Candidate solutions\n\n## Candidates\n\n1. A new PM engine with its own state machine.\n2. The spine primitives composed by a PM job (chosen).\n3. A procedure-driven PM run over the bus.\n\n## Criteria\n\nDual control must be structural; the record must be the same rows every other surface reads; the\napproach must not fork the action registry; a baseline change must be a first-class change row.\n\n## Options rejected\n\nCandidate 1 duplicates the approval and baseline primitives and would fork the record. Candidate 3\nmakes the PM's gates depend on a run's completion; the gates must hold outside any run. Candidate 2\ncomposes `charter`, `projects.baseline`, `changes.request`, `close_request` and `close`, which are\nthe programme's own primitives.\n",
  "card_id": null,
  "category": "candidate-solutions",
  "content_hash": "ae720ebb30ae5797ca14fa755a57aadd0bf41cef01c58c14f369a11077d8bd87",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.465879Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-957d-73b3-967a-ed62f3ae6d7e",
  "kind": "document",
  "meta": {
    "category": "candidate-solutions",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "candidate-solutions",
      "claim_id": "output:01a2220b-913f-72c0-867f-ab7c62fb9938",
      "document_id": "01a2220b-913f-72c0-867f-ab7c62fb9938",
      "sha256": "ae720ebb30ae5797ca14fa755a57aadd0bf41cef01c58c14f369a11077d8bd87"
    },
    "sha256": "ae720ebb30ae5797ca14fa755a57aadd0bf41cef01c58c14f369a11077d8bd87",
    "size_bytes": 749,
    "unit": "T3"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 749,
  "status": "active",
  "title": "T3 \u2014 Candidate solutions",
  "unit": "T3",
  "updated_at": "2026-12-14T17:06:58.465879Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "---\ndocument: GEMBA-WALK/governance-and-evidence\nversion: 2\nstatus: draft\nproject: GEMBA-WALK\ncategory: project-wbs\nphase: E\u2013G\nplateau: HLD + capability\nowner: programme-manager\nreviewer: SRO\nreview_date: 2026-12-03\n---\n\n# GEMBA-WALK \u2014 WBS, baseline, registers, change control and evidence\n\n> **Amendment 2026-11-27 (CR-WALK-001, ADR 0024).** W2 is split into W2a (serving and identity),\n> W2b (the client) and W2c (tests and CI); W0 is amended to host-rooted `walk` paths. R-WALK-4 is\n> closed, R-WALK-6..9 are added, and the identity is owned delivery work.\n\n## Work packages\n\n| ID | Work package | Stage | Owner | Acceptance (the plan's `Verify:`) | Status |\n|---|---|---|---|---|---|\n| W0 | Governance, census and parity instrument (host-rooted `walk` paths re-frozen at `01544010f`) | P0 | programme-manager | `python3 scripts/build-walk-coverage.py --check` | done 2026-11-27 (#813) |\n| W1 | Renderer spike: auth, SSE, schema forms, deep link, canvas-2D vs WebGL2; ADR 0023 | P0 | programme-architect | `docs/evidence/walk-spike.md`; ADR 0023 | done 2026-11-27 (run 45953201576) |\n| W1a | `crates/walk-world`: entities, components, resources, schedules, projection (\u00a71\u2013\u00a79 of the ECS design) | P1 | delivery (G0) | the headless tests in `walk-world` | done 2026-11-27 (#813) |\n| W1b | The command path and the wasm boundary: manifest, intents, receipts, deltas (\u00a78, \u00a711) | P1 | delivery (G0) | refusal + same-frame ordering tests | done 2026-11-27 (#813) |\n| W1c | The replay/determinism harness and the ambiguity test (\u00a710, \u00a714) | P1 | delivery (G0) | `replay_is_deterministic`, `no_schedule_ambiguity` | done 2026-11-27 (#813) |\n| W1d | The `FrameView` adapter and the canvas-2D renderer (\u00a713) | P1 | delivery (G0) | the world Playwright spec | done 2026-11-27 (#813); the browser golden spec is in the walk workflow |\n| W2a | Serving and identity: the host dispatch, the router-level game-host gate, `/config.json` per host, the `/walk` 308, the `azp` allowlist, the Keycloak client and its read-back | P1 | delivery (G0) | the Rust host matrix; the admin-API read-back | done 2026-11-27 (#813; live matrix 14/14) |\n| W2b | The client: auth, API, forms, router, shell, world entrance, Portfolio read + create/update | P1 | delivery (G0) | `node --test`; `tsc`; the foundation Playwright spec | done 2026-11-27 (#813) |\n| W2c | Tests and CI: the walk workflow, the deployed OIDC spec, the Dockerfile/wasm build, the census re-key | P1 | delivery (G0) | the walk workflow green; the deployed sign-in | done 2026-11-27 (#813; engine fix #839) |\n| W3 | Read parity across the seven wings | P2 | S1\u2013S3 | per-destination specs | done 2026-11-27 (#814/#877, #815/#874, #816/#880) |\n| W4 | Write parity and gates | P3 | S1\u2013S3 | contract tests per write | done 2026-11-27 (#814/#877, #815/#874, #816/#880) |\n| W5 | Retained V1 surfaces | P4 | S4 | every retained route and spec | planned |\n| W6 | Slice-dependent surfaces and gate audit | P5 | S4 | the gate audit matches `apps/web` | planned |\n| W7 | P6 parity gate and the primacy runbook | P6 | programme-manager + owner | instrument green; a11y/perf; the owner's decision | planned |\n| W8 | Hardening and the closure evidence | P6 | delivery (S4) | the closure review | planned |\n\nThe WBS is the build order; the issue split is by file ownership: G0 = W0\u2013W2 (with W2a\u2013W2c),\nS1\u2013S3 = W3\u2013W4 by wing, S4 = W5\u2013W8. The five build issues are created only after the inception set is published\n(#792); the split is the written exception approved for this plan.\n\n## Acceptance\n\nA work package is accepted by its named instrument, never by prose: the WBS row's Acceptance\ncolumn is the plan's `Verify:` and the evidence is the instrument's output at the delivery head.\nA row whose instrument fails is not accepted; a row whose evidence is a document is read back\nthrough the engine.\n\n## Status\n\n| Work package | State | Evidence |\n|---|---|---|\n| W0\u2013W2 | done 2026-11-27 | #813; the G0 evidence table above |\n| W3\u2013W4 | done 2026-11-27 | #814/#877, #815/#874, #816/#880; the W3/W4 evidence table above |\n| W5\u2013W8 | planned | S4 (#817) |\n\n## Baseline\n\n| Field | Value |\n|---|---|\n| Scope | the 52 `apps/web` route patterns, the 43 screens, the 46 specs and the 598 actions frozen in the 2026-11-27 census; the seven wings; the retained V1 surfaces; the game-host dispatch and boundary; the instrument; the P6 gate |\n| Schedule | stage order and gates, not calendar dates: P0 (census, spike, ADR 0022) \u2192 P1 (foundation + Portfolio) \u2192 P2 (reads) \u2192 P3 (writes) \u2192 P4 (V1) \u2192 P5 (slice-dependent) \u2192 P6 (gate). Each stage starts only when the previous gate is green. |\n| Cost | five build issues (G0 + S1\u2013S4) plus the inception issue #792; one static tree, one browser suite, one instrument, one public Keycloak client and one host route. No new runtime or service cost. No token-spend KPI (owner decision 2026-11-25). |\n| Approval | this baseline is approved with the inception set; a scope change is a change request (\u00a7Change control), never a silent edit |\n\nThe baseline is re-measured only by a signed commit that states what changed; the census is the\nfrozen comparator, not a live manifest.\n\n## Project registers\n\n### Risks\n\n| ID | Risk | Owner | Appetite | Mitigation | Review |\n|---|---|---|---|---|---|\n| R-WALK-1 | parity theatre: a client that looks finished while destinations/actions are omitted | programme architect | low | census + instrument + per-destination specs; no credit without a spec | each stage gate |\n| R-WALK-2 | two clients drift; a contract change lands in one | programme architect | medium | one census; behavioural trace parity; a contract test per write | every contract change |\n| R-WALK-3 | the engine misses bundle/startup/accessibility budgets | platform lead | low | canvas baseline; the P0 spike; ADR 0022 | P0 |\n| R-WALK-4 | **closed 2026-11-27** \u2014 the OIDC client is delivered (`conveyor-game`), not external | owner/ops | \u2014 | CR-WALK-001; the admin-API read-back | closed |\n| R-WALK-6 | the game host leaks an operator surface (`/mcp`, `/design`, the operator index) | programme architect | low | a router-level host gate, a host-aware dispatch, `app()` matrix tests, live 404 probes | G0 and every serving change |\n| R-WALK-7 | the `azp` allowlist widens the replay guard, or the game id is defaulted from the audience | platform lead | low | exactly two first-party ids; an explicit optional field; acceptance and rejection tests | every auth change |\n| R-WALK-8 | the Keycloak client drifts or the manual Job is skipped | platform lead | low | a git-managed rep with a create-or-refuse preflight; the admin-API read-back | G0 |\n| R-WALK-9 | DNS, tunnel or VirtualService lag after the merge | platform lead | medium | Flux applied-revision and object read-back; dns-ensure; `getent`/`curl` | G0 |\n| R-WALK-5 | no local Rust builds slow the wasm loop | platform lead | medium | GitHub preflight for the compile verdict; the baseline needs no Rust | each build issue |\n\n### Issues\n\n| ID | Issue | Raised | Owner | Status |\n|---|---|---|---|---|\n| I-WALK-1 | the inception set is not live until #792 publishes it | 2026-11-26 | programme-manager | closed \u2014 published 2026-11-27 (#792) |\n| I-WALK-2 | `/walk/*` deep links currently render the operator app | 2026-11-26 | delivery (G0) | closed \u2014 the 308 serves the game host (#813 W2a) |\n| I-WALK-3 | no walk route, app or spec exists | 2026-11-26 | delivery (G0) | closed \u2014 the client and its suite exist (#813 W2b/W2c) |\n\n### Assumptions\n\n| ID | Assumption | Validation |\n|---|---|---|\n| A-WALK-1 | the action registry and `actions.describe` are the sole authority for reachability | census + instrument at P0 |\n| A-WALK-2 | the same image and service can serve a second host and the walk tree at its root | met 2026-11-27: the host matrix in W2a, 14/14 live |\n| A-WALK-3 | the git-managed realm patch can create `conveyor-game` idempotently, and the API can accept two first-party `azp` values | met 2026-11-27: the realm Job's second run read the client back and passed; the auth tests are green |\n| A-WALK-4 | the Playwright harness can time the same scripted task in both clients | the P0 spike's trace |\n\n### Dependencies\n\n| ID | Dependency | Type | Owner | Status |\n|---|---|---|---|---|\n| D-WALK-1 | #792 inception publication | blocked-by (build) | programme-manager | delivered 2026-11-27 |\n| D-WALK-2 | the game client and host (`conveyor-game`, `game.nonagentic.ai`) | blocked-by (delivery) | platform lead | delivered in this unit (CR-WALK-001) |\n| D-WALK-6 | the gitops-production change: the realm patch, the tunnel ingress, the VirtualService host and the deployment env | related (delivery) | platform lead | closed \u2014 the PR merged and the realm Job ran (2026-11-27) |\n| D-WALK-3 | #395 the live delivery contract for the design gate | related | programme-architect | open |\n| D-WALK-4 | #526 the programme publish transport | related | programme-manager | open |\n| D-WALK-5 | slice-dependent surfaces (T13\u2013T15, T19, T7, T9, T17) | related (W6 audit) | the owning slices | planned |\n\n### Benefits\n\n| ID | Benefit | Profile | Baseline | Status |\n|---|---|---|---|---|\n| B-WALK-1 | faster, contract-faithful governance tasks in the operator surface | `04-msp-profile.md` \u00a72; live profile B8 `01a21af9-cfcd-73ab-8eff-39cab33f7525` (read back 2026-11-27) | `value: null` \u2014 unmeasured until the P6 post-measurement; never zero | draft |\n\n### Changes\n\n| ID | Change | Decision | Date |\n|---|---|---|---|\n| C-WALK-1 | GEMBA-WALK admitted to the programme as a cross-cutting unit under tranche 0 | ADR 0021 accepted; this inception (#792) | 2026-11-26 |\n| C-WALK-2 | the five-issue build split approved as the written exception | ADR 0021 consequences; plan \u00a78 | 2026-11-26 |\n| C-WALK-3 | the game host and its own public client replace the `/walk/` sub-site and the deferred sign-in | CR-WALK-001; ADR 0024; delegated Board decision | 2026-11-27 |\n\n## Change control\n\nA change to scope, baseline, the census or the architecture goes through the `change-control`\ntemplate: the request, its impact (scope/schedule/cost/benefit/risk), the affected contract and the\ndecision. A re-baseline is a signed commit stating what changed. A deviation from the architecture\n(a second backend, a fixture, a canvas-only work surface, a seat that grants authority) is a change\nrequest; a silent fork is refused. A change after the SoAW approval is a new contract version and\nre-opens the gate.\n\n## Evidence plan\n\n| Issue | Stage | Evidence (one row per scenario) | Record |\n|---|---|---|---|\n| #792 | inception | document ids and hash-equal bodies; `contracts_get`; the 10 artefact rows; the benefit profile; the re-audit | this issue's `Evidence at completion` |\n| G0 (`#813`) | P0\u2013P1 | the census reproduction (52/598); the instrument's four failure modes; the spike record; ADR 0022/0023/0024; the host matrix; the client read-back; the foundation Playwright spec; the deployed OIDC sign-in | recorded 2026-11-27 \u2014 see the evidence rows below |\n| S1\u2013S3 (#814/#877, #815/#874, #816/#880) | P2\u2013P3 | per-destination specs (empty/error/happy/refusal/write); the contract tests; the instrument's rows | recorded 2026-11-27 \u2014 see the wing evidence below |\n| S4 (to create) | P4\u2013P6 | all 52 routes; the gate audit; the a11y/perf measurements; the P6 runbook; the owner's decision | the PR body + the closure review |\n\n### G0 evidence, recorded 2026-11-27\n\n| Row | Result | Source |\n|---|---|---|\n| Deployed image | `sha-5a7d02d` = digest `sha256:fbdfb090\u2026`; Flux `ImagePolicy conveyor` applied; pods Ready | #813 and #839 close-outs |\n| Host matrix (live) | 14/14: game `/` and `/portfolio` 200, `/config.json` `conveyor-game`, missing asset 404, `/mcp` 404, `/design/*` 404; operator unchanged, `/walk/portfolio` 308 with the query; game legacy `/walk` 308 | `bash /tmp/game-live-matrix.sh` (recorded on #813) |\n| Deployed identity | real `conveyor-e2e` sign-in on `https://game.nonagentic.ai/`; `/api/me` 200; Today rendered | the deployed OIDC setup, passing on #813 |\n| Engine | `#world-canvas` `data-engine=\"ecs\"` after #839/#840; the suite now demands `ecs` | #839 close-out, live digest `sha256:fbdfb090\u2026` |\n| Keycloak | client `conveyor-game` created, its second Job run's preflight passed; redirects, web origins, PKCE and the audience mapper read back | #813 close-out |\n\n### W3/W4 evidence, recorded 2026-11-27\n\n| Wing | Delivery | Specs (the recorded proof) | Instrument |\n|---|---|---|---|\n| S1 \u2014 Portfolio & plan + Organisation | #814 / PR #877, head `873b016fc`, merge `30b769b28`; deployed digest `0d4815eb\u2026` | `e2e/portfolio/portfolio.spec.ts` and `e2e/portfolio-organisation/*.spec.ts` (12): programme, plan, validation, execution, decisions, runs, meetings, organisation, jobs, agents, tools, project-types | 15/15 census rows registered; the walk workflow green at the merge head |\n| S2 \u2014 Procedures & authoring + Govern & design | #815 / PR #874, head `2db1bf76f`, merge `e6f4c3ac9` | `e2e/procedures-governance/*.spec.ts` (9): procedures, processes, process-map, authoring, adm, architecture, requirements, models, copilot | 13/13 census rows registered; the walk workflow green at the merge head |\n| S3 \u2014 Knowledge + Measure & improve + Operations + Utilities | #816 / PR #880, head `c21deb4be`, merge `a92565410` | `e2e/measure-operations-utilities/*.spec.ts` (12): knowledge, improve, evals, benchmarks, usage, prompt-audit, metering, operations, search, platform, settings, approvals | 19/19 census rows registered; the committed record reads 50/52, the 2 absent are S4's |\n\nThe live-record read-backs this unit performed are in the register (`03-artifact-register.md`) and\non #847.\n\nA live or end-to-end part is accepted only by a fresh verifier (`validator-deep`/`aa-pr-auditor`),\nnever by the builder. The evidence table names the command and the SHA; a claim without a record is\nabsent.\n\n## Closure review\n\nThe project closes only on the P6 gate, not on \"the UI looks finished\": the instrument green with\nno open exemption; every destination `verified`; the named flows round-trip; a11y and performance\nmet; the owner's primacy decision recorded (or the walk recorded as an alternative client); the\ndelivery contract's compliance review at one level; the benefit profile's post-measurement recorded\nor `unmeasured`. A closed project updates the slice's coverage row and the programme register; a\nretirement of `apps/web` is a separate, later decision.\n\n## Links\n\n- Brief: `00-project-brief.md`\n- Architecture: `02-architecture-design.md`\n- MSP: `04-msp-profile.md`\n- SAFe: `05-safe-epic.md`\n- SoAW: `06-statement-of-architecture-work.md`\n- Plan: `docs/plans/GEMBA-WALK.md` \u00a77\u2013\u00a78, \u00a711\n- ADR 0024: `docs/decisions/0024-gemba-walk-host-and-identity.md`\n- Change request: `08-change-request-001-host-and-identity.md`\n- Templates: `seed/output-standard.json` (`project-wbs`, `project-baseline`, `project-registers`, `change-control`, `evidence`, `closure-review`)\n",
  "card_id": null,
  "category": "project-wbs",
  "content_hash": "d396a46870747f01609dac7d307b526e45b9491ce82596c12f182a135fc4b0a8",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.397031Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-953d-7517-b610-f522dc1ae61f",
  "kind": "document",
  "meta": {
    "category": "project-wbs",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "project-wbs",
      "claim_id": "output:01a21f03-ba3e-75b4-9e73-aaaecdb6f636",
      "document_id": "01a21f03-ba3e-75b4-9e73-aaaecdb6f636",
      "sha256": "d396a46870747f01609dac7d307b526e45b9491ce82596c12f182a135fc4b0a8"
    },
    "sha256": "d396a46870747f01609dac7d307b526e45b9491ce82596c12f182a135fc4b0a8",
    "size_bytes": 15000,
    "unit": "GEMBA-WALK"
  },
  "parent_document_id": null,
  "project_id": "01a21af4-f064-79b3-b302-7d9d81f9d072",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 15000,
  "status": "active",
  "title": "GEMBA-WALK \u2014 Project WBS",
  "unit": "GEMBA-WALK",
  "updated_at": "2026-12-14T17:06:58.397031Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "---\ndocument: GEMBA-WALK/governance-and-evidence\nversion: 2\nstatus: draft\nproject: GEMBA-WALK\ncategory: project-wbs\nphase: E\u2013G\nplateau: HLD + capability\nowner: programme-manager\nreviewer: SRO\nreview_date: 2026-12-03\n---\n\n# GEMBA-WALK \u2014 WBS, baseline, registers, change control and evidence\n\n> **Amendment 2026-11-27 (CR-WALK-001, ADR 0024).** W2 is split into W2a (serving and identity),\n> W2b (the client) and W2c (tests and CI); W0 is amended to host-rooted `walk` paths. R-WALK-4 is\n> closed, R-WALK-6..9 are added, and the identity is owned delivery work.\n\n## Work packages\n\n| ID | Work package | Stage | Owner | Acceptance (the plan's `Verify:`) | Status |\n|---|---|---|---|---|---|\n| W0 | Governance, census and parity instrument (host-rooted `walk` paths re-frozen at `01544010f`) | P0 | programme-manager | `python3 scripts/build-walk-coverage.py --check` | done 2026-11-27 (#813) |\n| W1 | Renderer spike: auth, SSE, schema forms, deep link, canvas-2D vs WebGL2; ADR 0023 | P0 | programme-architect | `docs/evidence/walk-spike.md`; ADR 0023 | done 2026-11-27 (run 45953201576) |\n| W1a | `crates/walk-world`: entities, components, resources, schedules, projection (\u00a71\u2013\u00a79 of the ECS design) | P1 | delivery (G0) | the headless tests in `walk-world` | done 2026-11-27 (#813) |\n| W1b | The command path and the wasm boundary: manifest, intents, receipts, deltas (\u00a78, \u00a711) | P1 | delivery (G0) | refusal + same-frame ordering tests | done 2026-11-27 (#813) |\n| W1c | The replay/determinism harness and the ambiguity test (\u00a710, \u00a714) | P1 | delivery (G0) | `replay_is_deterministic`, `no_schedule_ambiguity` | done 2026-11-27 (#813) |\n| W1d | The `FrameView` adapter and the canvas-2D renderer (\u00a713) | P1 | delivery (G0) | the world Playwright spec | done 2026-11-27 (#813); the browser golden spec is in the walk workflow |\n| W2a | Serving and identity: the host dispatch, the router-level game-host gate, `/config.json` per host, the `/walk` 308, the `azp` allowlist, the Keycloak client and its read-back | P1 | delivery (G0) | the Rust host matrix; the admin-API read-back | done 2026-11-27 (#813; live matrix 14/14) |\n| W2b | The client: auth, API, forms, router, shell, world entrance, Portfolio read + create/update | P1 | delivery (G0) | `node --test`; `tsc`; the foundation Playwright spec | done 2026-11-27 (#813) |\n| W2c | Tests and CI: the walk workflow, the deployed OIDC spec, the Dockerfile/wasm build, the census re-key | P1 | delivery (G0) | the walk workflow green; the deployed sign-in | done 2026-11-27 (#813; engine fix #839) |\n| W3 | Read parity across the seven wings | P2 | S1\u2013S3 | per-destination specs | done 2026-11-27 (#814/#877, #815/#874, #816/#880) |\n| W4 | Write parity and gates | P3 | S1\u2013S3 | contract tests per write | done 2026-11-27 (#814/#877, #815/#874, #816/#880) |\n| W5 | Retained V1 surfaces | P4 | S4 | every retained route and spec | planned |\n| W6 | Slice-dependent surfaces and gate audit | P5 | S4 | the gate audit matches `apps/web` | planned |\n| W7 | P6 parity gate and the primacy runbook | P6 | programme-manager + owner | instrument green; a11y/perf; the owner's decision | planned |\n| W8 | Hardening and the closure evidence | P6 | delivery (S4) | the closure review | planned |\n\nThe WBS is the build order; the issue split is by file ownership: G0 = W0\u2013W2 (with W2a\u2013W2c),\nS1\u2013S3 = W3\u2013W4 by wing, S4 = W5\u2013W8. The five build issues are created only after the inception set is published\n(#792); the split is the written exception approved for this plan.\n\n## Acceptance\n\nA work package is accepted by its named instrument, never by prose: the WBS row's Acceptance\ncolumn is the plan's `Verify:` and the evidence is the instrument's output at the delivery head.\nA row whose instrument fails is not accepted; a row whose evidence is a document is read back\nthrough the engine.\n\n## Status\n\n| Work package | State | Evidence |\n|---|---|---|\n| W0\u2013W2 | done 2026-11-27 | #813; the G0 evidence table above |\n| W3\u2013W4 | done 2026-11-27 | #814/#877, #815/#874, #816/#880; the W3/W4 evidence table above |\n| W5\u2013W8 | planned | S4 (#817) |\n\n## Baseline\n\n| Field | Value |\n|---|---|\n| Scope | the 52 `apps/web` route patterns, the 43 screens, the 46 specs and the 598 actions frozen in the 2026-11-27 census; the seven wings; the retained V1 surfaces; the game-host dispatch and boundary; the instrument; the P6 gate |\n| Schedule | stage order and gates, not calendar dates: P0 (census, spike, ADR 0022) \u2192 P1 (foundation + Portfolio) \u2192 P2 (reads) \u2192 P3 (writes) \u2192 P4 (V1) \u2192 P5 (slice-dependent) \u2192 P6 (gate). Each stage starts only when the previous gate is green. |\n| Cost | five build issues (G0 + S1\u2013S4) plus the inception issue #792; one static tree, one browser suite, one instrument, one public Keycloak client and one host route. No new runtime or service cost. No token-spend KPI (owner decision 2026-11-25). |\n| Approval | this baseline is approved with the inception set; a scope change is a change request (\u00a7Change control), never a silent edit |\n\nThe baseline is re-measured only by a signed commit that states what changed; the census is the\nfrozen comparator, not a live manifest.\n\n## Project registers\n\n### Risks\n\n| ID | Risk | Owner | Appetite | Mitigation | Review |\n|---|---|---|---|---|---|\n| R-WALK-1 | parity theatre: a client that looks finished while destinations/actions are omitted | programme architect | low | census + instrument + per-destination specs; no credit without a spec | each stage gate |\n| R-WALK-2 | two clients drift; a contract change lands in one | programme architect | medium | one census; behavioural trace parity; a contract test per write | every contract change |\n| R-WALK-3 | the engine misses bundle/startup/accessibility budgets | platform lead | low | canvas baseline; the P0 spike; ADR 0022 | P0 |\n| R-WALK-4 | **closed 2026-11-27** \u2014 the OIDC client is delivered (`conveyor-game`), not external | owner/ops | \u2014 | CR-WALK-001; the admin-API read-back | closed |\n| R-WALK-6 | the game host leaks an operator surface (`/mcp`, `/design`, the operator index) | programme architect | low | a router-level host gate, a host-aware dispatch, `app()` matrix tests, live 404 probes | G0 and every serving change |\n| R-WALK-7 | the `azp` allowlist widens the replay guard, or the game id is defaulted from the audience | platform lead | low | exactly two first-party ids; an explicit optional field; acceptance and rejection tests | every auth change |\n| R-WALK-8 | the Keycloak client drifts or the manual Job is skipped | platform lead | low | a git-managed rep with a create-or-refuse preflight; the admin-API read-back | G0 |\n| R-WALK-9 | DNS, tunnel or VirtualService lag after the merge | platform lead | medium | Flux applied-revision and object read-back; dns-ensure; `getent`/`curl` | G0 |\n| R-WALK-5 | no local Rust builds slow the wasm loop | platform lead | medium | GitHub preflight for the compile verdict; the baseline needs no Rust | each build issue |\n\n### Issues\n\n| ID | Issue | Raised | Owner | Status |\n|---|---|---|---|---|\n| I-WALK-1 | the inception set is not live until #792 publishes it | 2026-11-26 | programme-manager | closed \u2014 published 2026-11-27 (#792) |\n| I-WALK-2 | `/walk/*` deep links currently render the operator app | 2026-11-26 | delivery (G0) | closed \u2014 the 308 serves the game host (#813 W2a) |\n| I-WALK-3 | no walk route, app or spec exists | 2026-11-26 | delivery (G0) | closed \u2014 the client and its suite exist (#813 W2b/W2c) |\n\n### Assumptions\n\n| ID | Assumption | Validation |\n|---|---|---|\n| A-WALK-1 | the action registry and `actions.describe` are the sole authority for reachability | census + instrument at P0 |\n| A-WALK-2 | the same image and service can serve a second host and the walk tree at its root | met 2026-11-27: the host matrix in W2a, 14/14 live |\n| A-WALK-3 | the git-managed realm patch can create `conveyor-game` idempotently, and the API can accept two first-party `azp` values | met 2026-11-27: the realm Job's second run read the client back and passed; the auth tests are green |\n| A-WALK-4 | the Playwright harness can time the same scripted task in both clients | the P0 spike's trace |\n\n### Dependencies\n\n| ID | Dependency | Type | Owner | Status |\n|---|---|---|---|---|\n| D-WALK-1 | #792 inception publication | blocked-by (build) | programme-manager | delivered 2026-11-27 |\n| D-WALK-2 | the game client and host (`conveyor-game`, `game.nonagentic.ai`) | blocked-by (delivery) | platform lead | delivered in this unit (CR-WALK-001) |\n| D-WALK-6 | the gitops-production change: the realm patch, the tunnel ingress, the VirtualService host and the deployment env | related (delivery) | platform lead | closed \u2014 the PR merged and the realm Job ran (2026-11-27) |\n| D-WALK-3 | #395 the live delivery contract for the design gate | related | programme-architect | open |\n| D-WALK-4 | #526 the programme publish transport | related | programme-manager | open |\n| D-WALK-5 | slice-dependent surfaces (T13\u2013T15, T19, T7, T9, T17) | related (W6 audit) | the owning slices | planned |\n\n### Benefits\n\n| ID | Benefit | Profile | Baseline | Status |\n|---|---|---|---|---|\n| B-WALK-1 | faster, contract-faithful governance tasks in the operator surface | `04-msp-profile.md` \u00a72; live profile B8 `01a21af9-cfcd-73ab-8eff-39cab33f7525` (read back 2026-11-27) | `value: null` \u2014 unmeasured until the P6 post-measurement; never zero | draft |\n\n### Changes\n\n| ID | Change | Decision | Date |\n|---|---|---|---|\n| C-WALK-1 | GEMBA-WALK admitted to the programme as a cross-cutting unit under tranche 0 | ADR 0021 accepted; this inception (#792) | 2026-11-26 |\n| C-WALK-2 | the five-issue build split approved as the written exception | ADR 0021 consequences; plan \u00a78 | 2026-11-26 |\n| C-WALK-3 | the game host and its own public client replace the `/walk/` sub-site and the deferred sign-in | CR-WALK-001; ADR 0024; delegated Board decision | 2026-11-27 |\n\n## Change control\n\nA change to scope, baseline, the census or the architecture goes through the `change-control`\ntemplate: the request, its impact (scope/schedule/cost/benefit/risk), the affected contract and the\ndecision. A re-baseline is a signed commit stating what changed. A deviation from the architecture\n(a second backend, a fixture, a canvas-only work surface, a seat that grants authority) is a change\nrequest; a silent fork is refused. A change after the SoAW approval is a new contract version and\nre-opens the gate.\n\n## Evidence plan\n\n| Issue | Stage | Evidence (one row per scenario) | Record |\n|---|---|---|---|\n| #792 | inception | document ids and hash-equal bodies; `contracts_get`; the 10 artefact rows; the benefit profile; the re-audit | this issue's `Evidence at completion` |\n| G0 (`#813`) | P0\u2013P1 | the census reproduction (52/598); the instrument's four failure modes; the spike record; ADR 0022/0023/0024; the host matrix; the client read-back; the foundation Playwright spec; the deployed OIDC sign-in | recorded 2026-11-27 \u2014 see the evidence rows below |\n| S1\u2013S3 (#814/#877, #815/#874, #816/#880) | P2\u2013P3 | per-destination specs (empty/error/happy/refusal/write); the contract tests; the instrument's rows | recorded 2026-11-27 \u2014 see the wing evidence below |\n| S4 (to create) | P4\u2013P6 | all 52 routes; the gate audit; the a11y/perf measurements; the P6 runbook; the owner's decision | the PR body + the closure review |\n\n### G0 evidence, recorded 2026-11-27\n\n| Row | Result | Source |\n|---|---|---|\n| Deployed image | `sha-5a7d02d` = digest `sha256:fbdfb090\u2026`; Flux `ImagePolicy conveyor` applied; pods Ready | #813 and #839 close-outs |\n| Host matrix (live) | 14/14: game `/` and `/portfolio` 200, `/config.json` `conveyor-game`, missing asset 404, `/mcp` 404, `/design/*` 404; operator unchanged, `/walk/portfolio` 308 with the query; game legacy `/walk` 308 | `bash /tmp/game-live-matrix.sh` (recorded on #813) |\n| Deployed identity | real `conveyor-e2e` sign-in on `https://game.nonagentic.ai/`; `/api/me` 200; Today rendered | the deployed OIDC setup, passing on #813 |\n| Engine | `#world-canvas` `data-engine=\"ecs\"` after #839/#840; the suite now demands `ecs` | #839 close-out, live digest `sha256:fbdfb090\u2026` |\n| Keycloak | client `conveyor-game` created, its second Job run's preflight passed; redirects, web origins, PKCE and the audience mapper read back | #813 close-out |\n\n### W3/W4 evidence, recorded 2026-11-27\n\n| Wing | Delivery | Specs (the recorded proof) | Instrument |\n|---|---|---|---|\n| S1 \u2014 Portfolio & plan + Organisation | #814 / PR #877, head `873b016fc`, merge `30b769b28`; deployed digest `0d4815eb\u2026` | `e2e/portfolio/portfolio.spec.ts` and `e2e/portfolio-organisation/*.spec.ts` (12): programme, plan, validation, execution, decisions, runs, meetings, organisation, jobs, agents, tools, project-types | 15/15 census rows registered; the walk workflow green at the merge head |\n| S2 \u2014 Procedures & authoring + Govern & design | #815 / PR #874, head `2db1bf76f`, merge `e6f4c3ac9` | `e2e/procedures-governance/*.spec.ts` (9): procedures, processes, process-map, authoring, adm, architecture, requirements, models, copilot | 13/13 census rows registered; the walk workflow green at the merge head |\n| S3 \u2014 Knowledge + Measure & improve + Operations + Utilities | #816 / PR #880, head `c21deb4be`, merge `a92565410` | `e2e/measure-operations-utilities/*.spec.ts` (12): knowledge, improve, evals, benchmarks, usage, prompt-audit, metering, operations, search, platform, settings, approvals | 19/19 census rows registered; the committed record reads 50/52, the 2 absent are S4's |\n\nThe live-record read-backs this unit performed are in the register (`03-artifact-register.md`) and\non #847.\n\nA live or end-to-end part is accepted only by a fresh verifier (`validator-deep`/`aa-pr-auditor`),\nnever by the builder. The evidence table names the command and the SHA; a claim without a record is\nabsent.\n\n## Closure review\n\nThe project closes only on the P6 gate, not on \"the UI looks finished\": the instrument green with\nno open exemption; every destination `verified`; the named flows round-trip; a11y and performance\nmet; the owner's primacy decision recorded (or the walk recorded as an alternative client); the\ndelivery contract's compliance review at one level; the benefit profile's post-measurement recorded\nor `unmeasured`. A closed project updates the slice's coverage row and the programme register; a\nretirement of `apps/web` is a separate, later decision.\n\n## Links\n\n- Brief: `00-project-brief.md`\n- Architecture: `02-architecture-design.md`\n- MSP: `04-msp-profile.md`\n- SAFe: `05-safe-epic.md`\n- SoAW: `06-statement-of-architecture-work.md`\n- Plan: `docs/plans/GEMBA-WALK.md` \u00a77\u2013\u00a78, \u00a711\n- ADR 0024: `docs/decisions/0024-gemba-walk-host-and-identity.md`\n- Change request: `08-change-request-001-host-and-identity.md`\n- Templates: `seed/output-standard.json` (`project-wbs`, `project-baseline`, `project-registers`, `change-control`, `evidence`, `closure-review`)\n",
  "card_id": null,
  "category": "project-wbs",
  "content_hash": "d396a46870747f01609dac7d307b526e45b9491ce82596c12f182a135fc4b0a8",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.397031Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-953d-7517-b610-f522dc1ae61f",
  "kind": "document",
  "meta": {
    "category": "project-wbs",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "project-wbs",
      "claim_id": "output:01a21f03-ba3e-75b4-9e73-aaaecdb6f636",
      "document_id": "01a21f03-ba3e-75b4-9e73-aaaecdb6f636",
      "sha256": "d396a46870747f01609dac7d307b526e45b9491ce82596c12f182a135fc4b0a8"
    },
    "sha256": "d396a46870747f01609dac7d307b526e45b9491ce82596c12f182a135fc4b0a8",
    "size_bytes": 15000,
    "unit": "GEMBA-WALK"
  },
  "parent_document_id": null,
  "project_id": "01a21af4-f064-79b3-b302-7d9d81f9d072",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 15000,
  "status": "active",
  "title": "GEMBA-WALK \u2014 Project WBS",
  "unit": "GEMBA-WALK",
  "updated_at": "2026-12-14T17:06:58.397031Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "---\ndocument: GEMBA-WALK/safe-epic\nversion: 2\nstatus: draft\nproject: GEMBA-WALK\ncategory: epic\nowner: programme-manager\nreviewer: SRO\nreview_date: 2026-12-03\n---\n\n# GEMBA-WALK \u2014 SAFe epic\n\n> **Amendment 2026-11-27 (CR-WALK-001, ADR 0024).** The client is served at\n> `https://game.nonagentic.ai/` with its own public client `conveyor-game`; F1, the enablers and\n> PI-4 are updated, and the identity is owned delivery work rather than an external redirect.\n\n## Epic\n\n**Hypothesis.** If the conveyor serves a second, contract-faithful client at `https://game.nonagentic.ai/` whose every\nread and write goes through the existing registry, then the programme can measure whether the\naction contract is UI-independent, and the owner can decide primacy on a frozen census and\nper-destination evidence instead of a mock.\n\n**Outcome.** The P6 gate: every \u00a710.5 destination and retained V1 route has a walk route and a\nPlaywright spec asserting empty, error, happy and one refusal or write; every action in the frozen\ncensus is reachable and schema-rendered; the named write flows round-trip with the correct headers;\nthe accessibility and performance budgets are met; the owner signs the primacy decision \u2014 or the\nwalk remains an alternative client.\n\n**Non-goals.** A second backend, decision store or read model; SSR; native mobile; chat, audio or\nvideo; customer care; a replacement for `/design/`; a public unauthenticated mode; pixel parity\nwith the mock; retiring `apps/web` before the gate; any new table, action, event or port.\n\n## Features\n\n| ID | Feature | Parts | Acceptance (the plan's `Verify:`) |\n|---|---|---|---|\n| F1 | The served game host and its boundary | W2a | `apps/walk` static build + the host matrix in `web.rs`/`web_hosts.rs` |\n| F2 | Read parity across the \u00a710.5 destinations | W3 | per-destination specs: loading, empty, partial, error, denied |\n| F3 | Write parity and the server's gates | W4 | contract test per write: envelope, `If-Match`, `Idempotency-Key`, approval, refusal |\n| F4 | Retained V1 surfaces | W5 | every retained route and its spec |\n| F5 | Slice-dependent surfaces mirror the owning slice | W6 | a gate flips live only when the owning slice does |\n| F6 | The frozen census and the parity instrument | W0 | `python3 scripts/build-walk-coverage.py --check` |\n| F7 | Seats, world and accessibility | W2\u2013W3 | keyboard-only spec; focus return; contrast; 390 px / 200 % |\n| F8 | The P6 gate and the primacy runbook | W7 | the instrument green, a11y/perf met, the owner's decision |\n\n## Enablers\n\n| ID | Enabler | Serves |\n|---|---|---|\n| E1 | `docs/evidence/walk-census.json` + `scripts/build-walk-coverage.py` + exemptions | F6, F8 |\n| E2 | The PKCE identity flow, the dev cookie and the game client `conveyor-game` (git-managed, Job, read-back) | F1 |\n| E3 | The schema-driven action sheet over `actions.describe` | F2, F3 |\n| E4 | The `WorldView` port and the canvas-2D adapter | F7 |\n| E8 | `crates/walk-world` \u2014 the `bevy_ecs` simulation core (entities, components, schedules) and its headless tests | F7 |\n| E9 | The transport bridge: the manifest, intents, receipts and SSE deltas at the wasm boundary | F2, F7 |\n| E10 | The replay and determinism harness, including the schedule-ambiguity test | F7, F8 |\n| E11 | The `FrameView` adapter contract shared by canvas-2D and WebGL2 | F7 |\n| E5 | The host dispatch, the router-level game-host gate and the `/walk` 308 \u2014 with their Rust tests | F1 |\n| E12 | The gitops host route: the cloudflared ingress, the `conveyor-public-vs` host and the deployment env | F1 |\n| E13 | The dedicated Keycloak client `conveyor-game` and the API `azp` allowlist | F1, F8 |\n| E6 | The Playwright harness and the scripted decision-task traces | F2\u2013F4, F8 |\n| E7 | The walk CI workflow, the Dockerfile copy and the static build | F1, F8 |\n\n## WSJF\n\nThe score is computed from four typed integer inputs; the score itself is never stored.\n\n| Epic | Business value | Time criticality | Risk reduction | Job size | Computed |\n|---|---:|---:|---:|---:|---:|\n| GEMBA-WALK second client | 8 | 5 | 8 | 13 | (8 + 5 + 8) / 13 = **1.6** |\n\nThe inputs are the ranking record. A change to any input re-ranks the epic; an LLM may draft the\nnarrative, never the numbers. The five build issues are ranked by the same four inputs when they\nare created; S1\u2013S3 are parallel and equal-sized by construction, S4 carries the gate.\n\n## PI objectives \u2014 inception PI\n\n| ID | Objective | Committed | Business value | Demo evidence |\n|---|---|---|---:|---|\n| PI-1 | The inception set is published and the project is in the live register | committed | 8 | document ids, contract id, register row |\n| PI-2 | The census and instrument reproduce 52 routes and 598 actions without a server | committed | 8 | `build-walk-coverage.py --check` |\n| PI-3 | The spike proves PKCE, SSE, schema forms and a deep link on the dev origin | committed | 13 | the spike record; ADR 0022 |\n| PI-4 | The foundation serves `https://game.nonagentic.ai/`, signs in through `conveyor-game`, and completes a Portfolio read + one write | committed | 13 | delivered 2026-11-27: live host matrix 14/14, the deployed `conveyor-e2e` sign-in, the foundation suite; engine fix #839 |\n| PI-5 | Read parity across the seven wings | committed | 8 | delivered 2026-11-27: S1\u2013S3 (#814/#877, #815/#874, #816/#880); the per-destination specs; 50/52 census rows registered, S4's 2 remain |\n| PI-6 | Write parity with headers, approval and refusals | committed | 13 | delivered 2026-11-27: the S1\u2013S3 contract tests and refusal assertions; the instrument green on their rows |\n| PI-7 | Retained V1 and the slice-dependent gates | uncommitted | 5 | the V1 specs and the gate audit |\n| PI-8 | P6: the instrument green, budgets met, primacy decided | uncommitted | 8 | the P6 runbook and the owner's decision |\n\nThe committed set is the inception and foundation minimum. The uncommitted set is pulled in stage\norder; no objective is dropped from the P6 gate.\n\n## Dependencies\n\n| Relation | Artefact | Why |\n|---|---|---|\n| blocked-by | #792 | the inception set must be published before G0 is claimed \u2014 delivered 2026-11-27 |\n| blocks | G0 (#813, delivered 2026-11-27) | the build unit's W0\u2013W2 |\n| blocks | S1\u2013S4 (#814\u2013#817), file-disjoint | the wings and the P6 gate |\n| related | #395 | the delivery contract the design gate reads |\n| related | #526 | the programme publish transport this project's artefacts use |\n| blocks | the gitops-production change | the client, host, tunnel ingress and deployment env (CR-WALK-001) |\n\n## Demo evidence\n\nThe system demo exhibits: the census reproducing the baseline; the instrument failing on an\nunreachable action and passing after the fix; the spike's PKCE redirect, SSE update, a read form, a\nwrite with `If-Match`, a destructive action refused without approval, and a deep link; the game\nhost's entry and boundary, the real `conveyor-game` sign-in, and the `/walk` 308; the\nfoundation's Portfolio read and one real write; one read and one write per wing; the retained V1\nroutes; the a11y and performance measurements; the P6 decision. No demo, no credit.\n\n## Inspect & adapt\n\nThe retro reads the five scripted decision-task times in both clients, the census's absent/\nunreachable counts, the spec pass rate, the accessibility findings and the performance budgets. A\nsystemic contract finding becomes a change request on both clients; a UX finding becomes a kata\ncandidate (T5), not a walk-only patch. A destination that cannot reach parity without backend\nsurface is a stop-and-escalate, never a backend addition.\n\n## Links\n\n- Plan: `docs/plans/GEMBA-WALK.md`\n- MSP: `04-msp-profile.md`\n- Architecture: `02-architecture-design.md`\n- Spec: `docs/design/GEMBA-WALK-SPEC.md` \u00a711\u2013\u00a713\n- ADR 0024: `docs/decisions/0024-gemba-walk-host-and-identity.md`\n- Change request: `08-change-request-001-host-and-identity.md`\n",
  "card_id": null,
  "category": "epic",
  "content_hash": "304a9c9774edbe3a5f758a688135a8fcb183bc50e287bd55ad9f318f22cd9693",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.520233Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-95b3-75ef-bafe-ff0dcd4aa20a",
  "kind": "document",
  "meta": {
    "category": "epic",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "epic",
      "claim_id": "output:01a220c0-5171-700f-ae4c-19f698453d77",
      "document_id": "01a220c0-5171-700f-ae4c-19f698453d77",
      "sha256": "304a9c9774edbe3a5f758a688135a8fcb183bc50e287bd55ad9f318f22cd9693"
    },
    "sha256": "304a9c9774edbe3a5f758a688135a8fcb183bc50e287bd55ad9f318f22cd9693",
    "size_bytes": 7882,
    "unit": "GEMBA-WALK"
  },
  "parent_document_id": null,
  "project_id": "01a21af4-f064-79b3-b302-7d9d81f9d072",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 7882,
  "status": "active",
  "title": "GEMBA-WALK \u2014 SAFe epic",
  "unit": "GEMBA-WALK",
  "updated_at": "2026-12-14T17:06:58.520233Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "---\ndocument: GEMBA-WALK/safe-epic\nversion: 2\nstatus: draft\nproject: GEMBA-WALK\ncategory: epic\nowner: programme-manager\nreviewer: SRO\nreview_date: 2026-12-03\n---\n\n# GEMBA-WALK \u2014 SAFe epic\n\n> **Amendment 2026-11-27 (CR-WALK-001, ADR 0024).** The client is served at\n> `https://game.nonagentic.ai/` with its own public client `conveyor-game`; F1, the enablers and\n> PI-4 are updated, and the identity is owned delivery work rather than an external redirect.\n\n## Epic\n\n**Hypothesis.** If the conveyor serves a second, contract-faithful client at `https://game.nonagentic.ai/` whose every\nread and write goes through the existing registry, then the programme can measure whether the\naction contract is UI-independent, and the owner can decide primacy on a frozen census and\nper-destination evidence instead of a mock.\n\n**Outcome.** The P6 gate: every \u00a710.5 destination and retained V1 route has a walk route and a\nPlaywright spec asserting empty, error, happy and one refusal or write; every action in the frozen\ncensus is reachable and schema-rendered; the named write flows round-trip with the correct headers;\nthe accessibility and performance budgets are met; the owner signs the primacy decision \u2014 or the\nwalk remains an alternative client.\n\n**Non-goals.** A second backend, decision store or read model; SSR; native mobile; chat, audio or\nvideo; customer care; a replacement for `/design/`; a public unauthenticated mode; pixel parity\nwith the mock; retiring `apps/web` before the gate; any new table, action, event or port.\n\n## Features\n\n| ID | Feature | Parts | Acceptance (the plan's `Verify:`) |\n|---|---|---|---|\n| F1 | The served game host and its boundary | W2a | `apps/walk` static build + the host matrix in `web.rs`/`web_hosts.rs` |\n| F2 | Read parity across the \u00a710.5 destinations | W3 | per-destination specs: loading, empty, partial, error, denied |\n| F3 | Write parity and the server's gates | W4 | contract test per write: envelope, `If-Match`, `Idempotency-Key`, approval, refusal |\n| F4 | Retained V1 surfaces | W5 | every retained route and its spec |\n| F5 | Slice-dependent surfaces mirror the owning slice | W6 | a gate flips live only when the owning slice does |\n| F6 | The frozen census and the parity instrument | W0 | `python3 scripts/build-walk-coverage.py --check` |\n| F7 | Seats, world and accessibility | W2\u2013W3 | keyboard-only spec; focus return; contrast; 390 px / 200 % |\n| F8 | The P6 gate and the primacy runbook | W7 | the instrument green, a11y/perf met, the owner's decision |\n\n## Enablers\n\n| ID | Enabler | Serves |\n|---|---|---|\n| E1 | `docs/evidence/walk-census.json` + `scripts/build-walk-coverage.py` + exemptions | F6, F8 |\n| E2 | The PKCE identity flow, the dev cookie and the game client `conveyor-game` (git-managed, Job, read-back) | F1 |\n| E3 | The schema-driven action sheet over `actions.describe` | F2, F3 |\n| E4 | The `WorldView` port and the canvas-2D adapter | F7 |\n| E8 | `crates/walk-world` \u2014 the `bevy_ecs` simulation core (entities, components, schedules) and its headless tests | F7 |\n| E9 | The transport bridge: the manifest, intents, receipts and SSE deltas at the wasm boundary | F2, F7 |\n| E10 | The replay and determinism harness, including the schedule-ambiguity test | F7, F8 |\n| E11 | The `FrameView` adapter contract shared by canvas-2D and WebGL2 | F7 |\n| E5 | The host dispatch, the router-level game-host gate and the `/walk` 308 \u2014 with their Rust tests | F1 |\n| E12 | The gitops host route: the cloudflared ingress, the `conveyor-public-vs` host and the deployment env | F1 |\n| E13 | The dedicated Keycloak client `conveyor-game` and the API `azp` allowlist | F1, F8 |\n| E6 | The Playwright harness and the scripted decision-task traces | F2\u2013F4, F8 |\n| E7 | The walk CI workflow, the Dockerfile copy and the static build | F1, F8 |\n\n## WSJF\n\nThe score is computed from four typed integer inputs; the score itself is never stored.\n\n| Epic | Business value | Time criticality | Risk reduction | Job size | Computed |\n|---|---:|---:|---:|---:|---:|\n| GEMBA-WALK second client | 8 | 5 | 8 | 13 | (8 + 5 + 8) / 13 = **1.6** |\n\nThe inputs are the ranking record. A change to any input re-ranks the epic; an LLM may draft the\nnarrative, never the numbers. The five build issues are ranked by the same four inputs when they\nare created; S1\u2013S3 are parallel and equal-sized by construction, S4 carries the gate.\n\n## PI objectives \u2014 inception PI\n\n| ID | Objective | Committed | Business value | Demo evidence |\n|---|---|---|---:|---|\n| PI-1 | The inception set is published and the project is in the live register | committed | 8 | document ids, contract id, register row |\n| PI-2 | The census and instrument reproduce 52 routes and 598 actions without a server | committed | 8 | `build-walk-coverage.py --check` |\n| PI-3 | The spike proves PKCE, SSE, schema forms and a deep link on the dev origin | committed | 13 | the spike record; ADR 0022 |\n| PI-4 | The foundation serves `https://game.nonagentic.ai/`, signs in through `conveyor-game`, and completes a Portfolio read + one write | committed | 13 | delivered 2026-11-27: live host matrix 14/14, the deployed `conveyor-e2e` sign-in, the foundation suite; engine fix #839 |\n| PI-5 | Read parity across the seven wings | committed | 8 | delivered 2026-11-27: S1\u2013S3 (#814/#877, #815/#874, #816/#880); the per-destination specs; 50/52 census rows registered, S4's 2 remain |\n| PI-6 | Write parity with headers, approval and refusals | committed | 13 | delivered 2026-11-27: the S1\u2013S3 contract tests and refusal assertions; the instrument green on their rows |\n| PI-7 | Retained V1 and the slice-dependent gates | uncommitted | 5 | the V1 specs and the gate audit |\n| PI-8 | P6: the instrument green, budgets met, primacy decided | uncommitted | 8 | the P6 runbook and the owner's decision |\n\nThe committed set is the inception and foundation minimum. The uncommitted set is pulled in stage\norder; no objective is dropped from the P6 gate.\n\n## Dependencies\n\n| Relation | Artefact | Why |\n|---|---|---|\n| blocked-by | #792 | the inception set must be published before G0 is claimed \u2014 delivered 2026-11-27 |\n| blocks | G0 (#813, delivered 2026-11-27) | the build unit's W0\u2013W2 |\n| blocks | S1\u2013S4 (#814\u2013#817), file-disjoint | the wings and the P6 gate |\n| related | #395 | the delivery contract the design gate reads |\n| related | #526 | the programme publish transport this project's artefacts use |\n| blocks | the gitops-production change | the client, host, tunnel ingress and deployment env (CR-WALK-001) |\n\n## Demo evidence\n\nThe system demo exhibits: the census reproducing the baseline; the instrument failing on an\nunreachable action and passing after the fix; the spike's PKCE redirect, SSE update, a read form, a\nwrite with `If-Match`, a destructive action refused without approval, and a deep link; the game\nhost's entry and boundary, the real `conveyor-game` sign-in, and the `/walk` 308; the\nfoundation's Portfolio read and one real write; one read and one write per wing; the retained V1\nroutes; the a11y and performance measurements; the P6 decision. No demo, no credit.\n\n## Inspect & adapt\n\nThe retro reads the five scripted decision-task times in both clients, the census's absent/\nunreachable counts, the spec pass rate, the accessibility findings and the performance budgets. A\nsystemic contract finding becomes a change request on both clients; a UX finding becomes a kata\ncandidate (T5), not a walk-only patch. A destination that cannot reach parity without backend\nsurface is a stop-and-escalate, never a backend addition.\n\n## Links\n\n- Plan: `docs/plans/GEMBA-WALK.md`\n- MSP: `04-msp-profile.md`\n- Architecture: `02-architecture-design.md`\n- Spec: `docs/design/GEMBA-WALK-SPEC.md` \u00a711\u2013\u00a713\n- ADR 0024: `docs/decisions/0024-gemba-walk-host-and-identity.md`\n- Change request: `08-change-request-001-host-and-identity.md`\n",
  "card_id": null,
  "category": "epic",
  "content_hash": "304a9c9774edbe3a5f758a688135a8fcb183bc50e287bd55ad9f318f22cd9693",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.520233Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-95b3-75ef-bafe-ff0dcd4aa20a",
  "kind": "document",
  "meta": {
    "category": "epic",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "epic",
      "claim_id": "output:01a220c0-5171-700f-ae4c-19f698453d77",
      "document_id": "01a220c0-5171-700f-ae4c-19f698453d77",
      "sha256": "304a9c9774edbe3a5f758a688135a8fcb183bc50e287bd55ad9f318f22cd9693"
    },
    "sha256": "304a9c9774edbe3a5f758a688135a8fcb183bc50e287bd55ad9f318f22cd9693",
    "size_bytes": 7882,
    "unit": "GEMBA-WALK"
  },
  "parent_document_id": null,
  "project_id": "01a21af4-f064-79b3-b302-7d9d81f9d072",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 7882,
  "status": "active",
  "title": "GEMBA-WALK \u2014 SAFe epic",
  "unit": "GEMBA-WALK",
  "updated_at": "2026-12-14T17:06:58.520233Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# System Demo \u2014 conveyor buildout, tranche 3\n\nThe integrated increment demonstrated at the end of tranche 3, what was credited, and what the\ndemo could not show.\n\n## Demonstrated\n\nThe T13 tool platform deliverable (`01a20277-8d10-702f-a975-4dd6469e7b1d`, status `accepted`):\none governed call path with the release grant enforced at `tools.call`, job storage over the\nbroker with tenant-prefixed keys, retirement over the zero-use report, and the long-op resume\npath (pending + resume_token) as it lands. The call ledger records each call and its typed\nerror classes.\n\n## Evidence\n\nThe accepted deliverable carries three typed evidence refs. The supporting records are the broker\ntests, the accepted WBS row and the lane commits for `v1-p111-2`, `v1-p1110-1` and `v1-p119-1`.\n\n## Credits\n\nOne credit, `01a202c3-3e75-7861-94f3-d4773631bc04`, recorded at the tr3 demo cadence\n`01a20280-ef3f-7aac-8fad-3840a7995847` for deliverable `01a20277-8d10-702f-a975-4dd6469e7b1d`.\nThe credit copies the deliverable's evidence at credit time (3 refs). No demo, no credit: the\ncredit exists only because the deliverable is accepted with typed evidence.\n\n## Findings\n\n- `v1-w4a-5` (long-op resume) is the remaining T13 P1 and is named in the plan as committed.\n- `v1-p119-1`'s schema-drift kata half is re-anchored to T5: a destination 422 has no instrument,\n  and T5 must add a contract-test instrument class before a kata can open.\n\n## Links\n\n- Deliverable: `01a20277-8d10-702f-a975-4dd6469e7b1d`; cadence: `01a20280-ef3f-7aac-8fad-3840a7995847`.\n- Tranche: `01a1e9e0-eb54-74d8-a2b5-44fb2b87eb52`.\n",
  "card_id": null,
  "category": "system-demo",
  "content_hash": "598e60361b43f5fa0bff696db4ae4c0cbe30a3ab1499bc38ffdc59a21c753eac",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.906847Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-973b-7528-b3b2-d5912c4023d2",
  "kind": "document",
  "meta": {
    "category": "system-demo",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "system-demo",
      "claim_id": "output:01a2220d-71f0-743c-b498-fd44d2deaa8f",
      "document_id": "01a2220d-71f0-743c-b498-fd44d2deaa8f",
      "sha256": "598e60361b43f5fa0bff696db4ae4c0cbe30a3ab1499bc38ffdc59a21c753eac"
    },
    "sha256": "598e60361b43f5fa0bff696db4ae4c0cbe30a3ab1499bc38ffdc59a21c753eac",
    "size_bytes": 1587,
    "unit": "tranche-3"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1587,
  "status": "active",
  "title": "System Demo \u2014 conveyor buildout, tranche 3",
  "unit": "tranche-3",
  "updated_at": "2026-12-14T17:06:58.906847Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# System Demo \u2014 conveyor buildout, tranche 3\n\nThe integrated increment demonstrated at the end of tranche 3, what was credited, and what the\ndemo could not show.\n\n## Demonstrated\n\nThe T13 tool platform deliverable (`01a20277-8d10-702f-a975-4dd6469e7b1d`, status `accepted`):\none governed call path with the release grant enforced at `tools.call`, job storage over the\nbroker with tenant-prefixed keys, retirement over the zero-use report, and the long-op resume\npath (pending + resume_token) as it lands. The call ledger records each call and its typed\nerror classes.\n\n## Evidence\n\nThe accepted deliverable carries three typed evidence refs. The supporting records are the broker\ntests, the accepted WBS row and the lane commits for `v1-p111-2`, `v1-p1110-1` and `v1-p119-1`.\n\n## Credits\n\nOne credit, `01a202c3-3e75-7861-94f3-d4773631bc04`, recorded at the tr3 demo cadence\n`01a20280-ef3f-7aac-8fad-3840a7995847` for deliverable `01a20277-8d10-702f-a975-4dd6469e7b1d`.\nThe credit copies the deliverable's evidence at credit time (3 refs). No demo, no credit: the\ncredit exists only because the deliverable is accepted with typed evidence.\n\n## Findings\n\n- `v1-w4a-5` (long-op resume) is the remaining T13 P1 and is named in the plan as committed.\n- `v1-p119-1`'s schema-drift kata half is re-anchored to T5: a destination 422 has no instrument,\n  and T5 must add a contract-test instrument class before a kata can open.\n\n## Links\n\n- Deliverable: `01a20277-8d10-702f-a975-4dd6469e7b1d`; cadence: `01a20280-ef3f-7aac-8fad-3840a7995847`.\n- Tranche: `01a1e9e0-eb54-74d8-a2b5-44fb2b87eb52`.\n",
  "card_id": null,
  "category": "system-demo",
  "content_hash": "598e60361b43f5fa0bff696db4ae4c0cbe30a3ab1499bc38ffdc59a21c753eac",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.906847Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-973b-7528-b3b2-d5912c4023d2",
  "kind": "document",
  "meta": {
    "category": "system-demo",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "system-demo",
      "claim_id": "output:01a2220d-71f0-743c-b498-fd44d2deaa8f",
      "document_id": "01a2220d-71f0-743c-b498-fd44d2deaa8f",
      "sha256": "598e60361b43f5fa0bff696db4ae4c0cbe30a3ab1499bc38ffdc59a21c753eac"
    },
    "sha256": "598e60361b43f5fa0bff696db4ae4c0cbe30a3ab1499bc38ffdc59a21c753eac",
    "size_bytes": 1587,
    "unit": "tranche-3"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1587,
  "status": "active",
  "title": "System Demo \u2014 conveyor buildout, tranche 3",
  "unit": "tranche-3",
  "updated_at": "2026-12-14T17:06:58.906847Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Inspect and Adapt \u2014 conveyor buildout, tranche 3\n\nThe tranche-3 retro: what went well, what did not, the lessons recorded on the retro cadence,\nthe actions they produce and the kata candidates they raise.\n\n## What went well\n\n- The three registers are operated, not merely modelled: fourteen risks with owners and review\n  dates, fifty-seven ADR rows seeded through the decisions actions, and B1\u2013B7 baselined with\n  B1/B2/B4/B5/B6 active under approved changes.\n- The clean-build discipline produced a trustworthy binary and lock at `9ac63b41` (548 actions,\n  579 operations, `--check-lock` OK) after the shared target had polluted an earlier build.\n- The delegated rule path worked on every programme gate it was used on: PI plan, tranche\n  review, change approvals, all recorded `rule` with a published `via.delegation_ref`.\n\n## What did not\n\n- The promotion journal lost its last row when a trim by line count ignored a header object; the\n  `--check` grammar caught it, but only after the fact.\n- The first lock was generated from a binary built against a stale shared target and had to be\n  regenerated from a clean build.\n- A benefit baseline edit resets the profile to `draft`; activation is a second recorded write,\n  which cost an extra version on every profile.\n- The schema-drift kata cannot open: a destination 422 has no eval/benchmark instrument, and T5\n  refuses an unmeasurable kata.\n\n## Lessons\n\n- **k1.** A clean build before a lock regeneration is the only trustworthy verdict.\n- **k2.** The promotion journal must be validated after every append.\n- **k3.** A delegation document's owner project is part of its contract; the guard must accept\n  every owner the delegation actually uses.\n- **k4.** A measurement change resets a benefit profile to draft; activation is its own write.\n- **k5.** A defect with no instrument cannot open a kata; re-anchor rather than fabricate.\n\n## Actions\n\n- `v1-w4a-5` proceeds as a deliberate slice (timeout from `timeout_secs`, pending + resume_token,\n  a status tool).\n- `promote-record.py` gains `decisions.create`/`decisions.transition` replay before the\n  deploy-bound promotion.\n- The three programme screens (Risk, Decisions, Benefits evaluation) and the per-project factory\n  cards follow in tranche 4.\n\n## Kata candidates\n\nThe schema-drift kata is a candidate under T5, contingent on the contract-test instrument class.\nNo kata row is opened until that instrument exists; the finding is re-anchored to T5 and stays\nopen.\n\n## Links\n\n- Retro cadence: `01a20281-09ba-709a-b61e-51a22f2ed172` (closed; lessons k1\u2013k5 on the record).\n- Refinement cadence: `01a20280-d52b-7791-a9b1-ebc2a10b5c3d`.\n",
  "card_id": null,
  "category": "inspect-adapt",
  "content_hash": "886f74f06a74d940f1f14344c652cacad8321dcb56cc5979645009474d3b460e",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.863662Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-971f-71f3-9368-7457c409d0d1",
  "kind": "document",
  "meta": {
    "category": "inspect-adapt",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "inspect-adapt",
      "claim_id": "output:01a2220d-8452-7209-8fc0-edb6e872fa7e",
      "document_id": "01a2220d-8452-7209-8fc0-edb6e872fa7e",
      "sha256": "886f74f06a74d940f1f14344c652cacad8321dcb56cc5979645009474d3b460e"
    },
    "sha256": "886f74f06a74d940f1f14344c652cacad8321dcb56cc5979645009474d3b460e",
    "size_bytes": 2654,
    "unit": "tranche-3"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2654,
  "status": "active",
  "title": "Inspect and Adapt \u2014 conveyor buildout, tranche 3",
  "unit": "tranche-3",
  "updated_at": "2026-12-14T17:06:58.863662Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Inspect and Adapt \u2014 conveyor buildout, tranche 3\n\nThe tranche-3 retro: what went well, what did not, the lessons recorded on the retro cadence,\nthe actions they produce and the kata candidates they raise.\n\n## What went well\n\n- The three registers are operated, not merely modelled: fourteen risks with owners and review\n  dates, fifty-seven ADR rows seeded through the decisions actions, and B1\u2013B7 baselined with\n  B1/B2/B4/B5/B6 active under approved changes.\n- The clean-build discipline produced a trustworthy binary and lock at `9ac63b41` (548 actions,\n  579 operations, `--check-lock` OK) after the shared target had polluted an earlier build.\n- The delegated rule path worked on every programme gate it was used on: PI plan, tranche\n  review, change approvals, all recorded `rule` with a published `via.delegation_ref`.\n\n## What did not\n\n- The promotion journal lost its last row when a trim by line count ignored a header object; the\n  `--check` grammar caught it, but only after the fact.\n- The first lock was generated from a binary built against a stale shared target and had to be\n  regenerated from a clean build.\n- A benefit baseline edit resets the profile to `draft`; activation is a second recorded write,\n  which cost an extra version on every profile.\n- The schema-drift kata cannot open: a destination 422 has no eval/benchmark instrument, and T5\n  refuses an unmeasurable kata.\n\n## Lessons\n\n- **k1.** A clean build before a lock regeneration is the only trustworthy verdict.\n- **k2.** The promotion journal must be validated after every append.\n- **k3.** A delegation document's owner project is part of its contract; the guard must accept\n  every owner the delegation actually uses.\n- **k4.** A measurement change resets a benefit profile to draft; activation is its own write.\n- **k5.** A defect with no instrument cannot open a kata; re-anchor rather than fabricate.\n\n## Actions\n\n- `v1-w4a-5` proceeds as a deliberate slice (timeout from `timeout_secs`, pending + resume_token,\n  a status tool).\n- `promote-record.py` gains `decisions.create`/`decisions.transition` replay before the\n  deploy-bound promotion.\n- The three programme screens (Risk, Decisions, Benefits evaluation) and the per-project factory\n  cards follow in tranche 4.\n\n## Kata candidates\n\nThe schema-drift kata is a candidate under T5, contingent on the contract-test instrument class.\nNo kata row is opened until that instrument exists; the finding is re-anchored to T5 and stays\nopen.\n\n## Links\n\n- Retro cadence: `01a20281-09ba-709a-b61e-51a22f2ed172` (closed; lessons k1\u2013k5 on the record).\n- Refinement cadence: `01a20280-d52b-7791-a9b1-ebc2a10b5c3d`.\n",
  "card_id": null,
  "category": "inspect-adapt",
  "content_hash": "886f74f06a74d940f1f14344c652cacad8321dcb56cc5979645009474d3b460e",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.863662Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-971f-71f3-9368-7457c409d0d1",
  "kind": "document",
  "meta": {
    "category": "inspect-adapt",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "inspect-adapt",
      "claim_id": "output:01a2220d-8452-7209-8fc0-edb6e872fa7e",
      "document_id": "01a2220d-8452-7209-8fc0-edb6e872fa7e",
      "sha256": "886f74f06a74d940f1f14344c652cacad8321dcb56cc5979645009474d3b460e"
    },
    "sha256": "886f74f06a74d940f1f14344c652cacad8321dcb56cc5979645009474d3b460e",
    "size_bytes": 2654,
    "unit": "tranche-3"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2654,
  "status": "active",
  "title": "Inspect and Adapt \u2014 conveyor buildout, tranche 3",
  "unit": "tranche-3",
  "updated_at": "2026-12-14T17:06:58.863662Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "---\ndocument: T14/closure-review\nversion: 1\nstatus: published\nproject: T14\ncategory: closure-review\nowner: programme-manager\nreviewer: Architecture Board\nreview_date: 2026-11-27\nartifact_kind: closure-review\nphase: G\nplateau: capability\n---\n\n# Closure review \u2014 T14 Estate toolkits\n\nWhether the estate toolkits delivered their acceptance, on their evidence, and the decision that follows.\n\n## Outcome vs acceptance\n\nThe project's gate (seed/programme.json T14): each published toolkit has a probe and one live call;\n`scientific_processor` is scaled up for its probe and one live call, then scaled back; a zero-use report\nexists; a backend outage unbinds new runs and in-flight runs finish.\n\n- **Each published toolkit has a probe and one live call \u2014 pass.** The live catalogue carries 8\n  toolkits, 4 published (`image_gen`, `transcription`, `speech`, `coding`) with 5 published tools. The\n  call ledger (`tool_calls.list`, 2026-11-27) carries ok calls for every published toolkit: `coding` 12,\n  `image_gen` 4, `speech` 1, `transcription` 1.\n- **`scientific_processor` scaled up, probed, scaled back \u2014 not evidenced.** The live catalogue has no\n  `scientific_processor` row: the scientific toolkit was delivered as a draft (#560, closed) and is not\n  part of the live toolkit set. This is the closure's open item 1 below; it is recorded, not waived.\n- **A zero-use report exists \u2014 pass.** The toolkit and tool rows plus the call ledger are the report:\n  every published tool's call count, including the zero-use rows, is readable from `tools.list` and\n  `tool_calls.list` and rendered by the metering screen.\n- **A backend outage unbinds new runs and in-flight runs finish \u2014 pass.** The broker's `check_failed` and\n  `backend_error` classification is present in the live ledger (`transcription` 3 `check_failed`,\n  `coding` 2 `check_failed`, `speech` 4 `backend_error`, `transcription` 1 `backend_error`) and proved by\n  `crates/actions/tests/tool_platform.rs` (a 2xx whose own check fails is `check_failed`; a failed probe\n  unbinds new runs, in-flight runs finish).\n\n## Evidence\n\n- Live record read through `conveyor admin action invoke` (tenant `nonagentic`, 2026-11-27):\n  `projects.get` \u2192 T14 `Estate toolkits`, status `closed`, version 13; `toolkits.list` \u2192 8 toolkits\n  (4 published, 4 draft); `tools.list` \u2192 5 published tools; `tool_calls.list` \u2192 28 calls with the\n  statuses above.\n- The T14 units, all closed: #83 (T14), #558 (tool provenance and retirement gate), #560 (the scientific\n  toolkit as a draft), #561 (research and Lean toolkits), #688 (media-discovery licence bearer),\n  #776 (the mint's dedicated credential).\n- Tests: `crates/actions/tests/tool_platform.rs` (the verdict/check_failed rule and the binding and probe\n  behaviour) and `estate_toolkits.rs` (toolkit publication and the write-tool verification contract).\n\n## Open items\n\n1. **`scientific_processor` probe and one live call.** The toolkit is not in the live catalogue; its\n   draft (#560) is closed but unpublished. Owner: the T14/T15 estate lane. Next step: publish the\n   scientific toolkit, run its probe and one live call, scale it up and back, and record the result.\n   This is the one gate clause the closure carries as a condition.\n2. The four draft toolkits (`worker_management`, `billing`, `artifacts`, `retrieval`) remain drafts by\n   design; they are not part of the published estate this gate scores.\n\n## Decision\n\nClose. The project is closed in the live record (version 13) and the published estate meets the probe,\nlive-call, zero-use and outage clauses on the evidence above. The `scientific_processor` clause is not\nevidenced; it is carried as open item 1 with its owner and next step \u2014 recorded, not waived.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "31bbaac8d94ae868b6a335efeca576bbf766048e3c6c8b426fca8ed148cf4ef8",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.214001Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-94c8-7503-995d-11db4e1f1516",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a21ca3-bfd4-739f-828d-4972d2b801ea",
      "document_id": "01a21ca3-bfd4-739f-828d-4972d2b801ea",
      "sha256": "31bbaac8d94ae868b6a335efeca576bbf766048e3c6c8b426fca8ed148cf4ef8"
    },
    "sha256": "31bbaac8d94ae868b6a335efeca576bbf766048e3c6c8b426fca8ed148cf4ef8",
    "size_bytes": 3733,
    "unit": "T14"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3733,
  "status": "active",
  "title": "Closure review \u2014 T14 Estate toolkits",
  "unit": "T14",
  "updated_at": "2026-12-14T17:06:58.214001Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "---\ndocument: T14/closure-review\nversion: 1\nstatus: published\nproject: T14\ncategory: closure-review\nowner: programme-manager\nreviewer: Architecture Board\nreview_date: 2026-11-27\nartifact_kind: closure-review\nphase: G\nplateau: capability\n---\n\n# Closure review \u2014 T14 Estate toolkits\n\nWhether the estate toolkits delivered their acceptance, on their evidence, and the decision that follows.\n\n## Outcome vs acceptance\n\nThe project's gate (seed/programme.json T14): each published toolkit has a probe and one live call;\n`scientific_processor` is scaled up for its probe and one live call, then scaled back; a zero-use report\nexists; a backend outage unbinds new runs and in-flight runs finish.\n\n- **Each published toolkit has a probe and one live call \u2014 pass.** The live catalogue carries 8\n  toolkits, 4 published (`image_gen`, `transcription`, `speech`, `coding`) with 5 published tools. The\n  call ledger (`tool_calls.list`, 2026-11-27) carries ok calls for every published toolkit: `coding` 12,\n  `image_gen` 4, `speech` 1, `transcription` 1.\n- **`scientific_processor` scaled up, probed, scaled back \u2014 not evidenced.** The live catalogue has no\n  `scientific_processor` row: the scientific toolkit was delivered as a draft (#560, closed) and is not\n  part of the live toolkit set. This is the closure's open item 1 below; it is recorded, not waived.\n- **A zero-use report exists \u2014 pass.** The toolkit and tool rows plus the call ledger are the report:\n  every published tool's call count, including the zero-use rows, is readable from `tools.list` and\n  `tool_calls.list` and rendered by the metering screen.\n- **A backend outage unbinds new runs and in-flight runs finish \u2014 pass.** The broker's `check_failed` and\n  `backend_error` classification is present in the live ledger (`transcription` 3 `check_failed`,\n  `coding` 2 `check_failed`, `speech` 4 `backend_error`, `transcription` 1 `backend_error`) and proved by\n  `crates/actions/tests/tool_platform.rs` (a 2xx whose own check fails is `check_failed`; a failed probe\n  unbinds new runs, in-flight runs finish).\n\n## Evidence\n\n- Live record read through `conveyor admin action invoke` (tenant `nonagentic`, 2026-11-27):\n  `projects.get` \u2192 T14 `Estate toolkits`, status `closed`, version 13; `toolkits.list` \u2192 8 toolkits\n  (4 published, 4 draft); `tools.list` \u2192 5 published tools; `tool_calls.list` \u2192 28 calls with the\n  statuses above.\n- The T14 units, all closed: #83 (T14), #558 (tool provenance and retirement gate), #560 (the scientific\n  toolkit as a draft), #561 (research and Lean toolkits), #688 (media-discovery licence bearer),\n  #776 (the mint's dedicated credential).\n- Tests: `crates/actions/tests/tool_platform.rs` (the verdict/check_failed rule and the binding and probe\n  behaviour) and `estate_toolkits.rs` (toolkit publication and the write-tool verification contract).\n\n## Open items\n\n1. **`scientific_processor` probe and one live call.** The toolkit is not in the live catalogue; its\n   draft (#560) is closed but unpublished. Owner: the T14/T15 estate lane. Next step: publish the\n   scientific toolkit, run its probe and one live call, scale it up and back, and record the result.\n   This is the one gate clause the closure carries as a condition.\n2. The four draft toolkits (`worker_management`, `billing`, `artifacts`, `retrieval`) remain drafts by\n   design; they are not part of the published estate this gate scores.\n\n## Decision\n\nClose. The project is closed in the live record (version 13) and the published estate meets the probe,\nlive-call, zero-use and outage clauses on the evidence above. The `scientific_processor` clause is not\nevidenced; it is carried as open item 1 with its owner and next step \u2014 recorded, not waived.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "31bbaac8d94ae868b6a335efeca576bbf766048e3c6c8b426fca8ed148cf4ef8",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.214001Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-94c8-7503-995d-11db4e1f1516",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a21ca3-bfd4-739f-828d-4972d2b801ea",
      "document_id": "01a21ca3-bfd4-739f-828d-4972d2b801ea",
      "sha256": "31bbaac8d94ae868b6a335efeca576bbf766048e3c6c8b426fca8ed148cf4ef8"
    },
    "sha256": "31bbaac8d94ae868b6a335efeca576bbf766048e3c6c8b426fca8ed148cf4ef8",
    "size_bytes": 3733,
    "unit": "T14"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3733,
  "status": "active",
  "title": "Closure review \u2014 T14 Estate toolkits",
  "unit": "T14",
  "updated_at": "2026-12-14T17:06:58.214001Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# PI Objectives \u2014 conveyor buildout, tranche 3\n\nThe six objectives of tranche 3, their planned business value and the measurement that decides\nwhether each was met.\n\n## Objectives\n\n- **O1.** T13 proves the governed call path: release-grant enforcement, job storage, retirement\n  over the zero-use report, long-op resume.\n- **O2.** The v1 verdict is a published table, one row per SPEC_V2 \u00a712 slice gate.\n- **O3.** The three registers are operated: risks, ADRs and benefits with live rows and screens.\n- **O4.** The record instruments tell the truth: render, strict audit, register checks, journal.\n- **O5.** S04 delivers the ActionSpec derive crate and the registry and spec vocabularies.\n- **O6.** T3 records the change path, baseline, compliance review and closure.\n\n## Business value\n\nO1 10, O3 9, O2 8, O4 6, O5 6, O6 5. The committed set is O1\u2013O4 (35 of 44 planned points); O5 and\nO6 are stretch items for the tranche.\n\n## Measurement\n\n- O1: broker tests (release grant, storage round-trip, zero-use retirement, delayed-stub resume)\n  plus the accepted deliverable's typed evidence.\n- O2: `scripts/verify-slices.py` exits 0 and publishes the table; the table's own negative\n  self-test proves a failing gate is reported `absent`.\n- O3: live counts \u2014 fourteen risk rows, fifty-seven ADR rows, seven benefit baselines, profiles\n  active; `check-registers.py` exits 0.\n- O4: `generate-standards.py --check`, `audit-programme-conformance.py --strict`,\n  `verify-findings.py` and `promote-record.py --check` all exit 0 at the tranche head.\n- O5: the project manifest's gates execute their own checks; `verify-project.py --project S04`.\n- O6: T3's records exist and its manifest passes.\n\n## Evidence\n\n- Cadence `01a20280-a739-7bb9-823f-232f34b32aaa`; approval `01a2051a-2908-7464-9b8e-5b9fa7b0b29f`.\n- The v1 findings ledger at `docs/evidence/v1-conformance-findings.json` (188 findings, the\n  tr3 re-anchor recorded).\n- The promotion journal and the artefact pack.\n\n## Risks\n\n- R2 record theatre: a section resolving thinly is not evidence; the deep review samples it.\n- R10 v1 quality unknown: the verdict table may find real work; that is the instrument working.\n- R13 evidence theatre: every claim here is read back from the record, not asserted.\n\n## Links\n\n- Plan: `docs/plans/00-INDEX.md` and the tr3 slice plans.\n- Tranche: `01a1e9e0-eb54-74d8-a2b5-44fb2b87eb52`.\n",
  "card_id": null,
  "category": "pi-objectives",
  "content_hash": "36c63fdec345d49ed4670e7a13ae20b428852b748cd85068a7a4306d16fc7711",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.985078Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-97ed-72e2-8ff8-bfbd2d9388f4",
  "kind": "document",
  "meta": {
    "category": "pi-objectives",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "pi-objectives",
      "claim_id": "output:01a2220d-5fbd-76c7-8c19-ffe646be077a",
      "document_id": "01a2220d-5fbd-76c7-8c19-ffe646be077a",
      "sha256": "36c63fdec345d49ed4670e7a13ae20b428852b748cd85068a7a4306d16fc7711"
    },
    "sha256": "36c63fdec345d49ed4670e7a13ae20b428852b748cd85068a7a4306d16fc7711",
    "size_bytes": 2377,
    "unit": "tranche-3"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2377,
  "status": "active",
  "title": "PI Objectives \u2014 conveyor buildout, tranche 3",
  "unit": "tranche-3",
  "updated_at": "2026-12-14T17:06:58.985078Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# PI Objectives \u2014 conveyor buildout, tranche 3\n\nThe six objectives of tranche 3, their planned business value and the measurement that decides\nwhether each was met.\n\n## Objectives\n\n- **O1.** T13 proves the governed call path: release-grant enforcement, job storage, retirement\n  over the zero-use report, long-op resume.\n- **O2.** The v1 verdict is a published table, one row per SPEC_V2 \u00a712 slice gate.\n- **O3.** The three registers are operated: risks, ADRs and benefits with live rows and screens.\n- **O4.** The record instruments tell the truth: render, strict audit, register checks, journal.\n- **O5.** S04 delivers the ActionSpec derive crate and the registry and spec vocabularies.\n- **O6.** T3 records the change path, baseline, compliance review and closure.\n\n## Business value\n\nO1 10, O3 9, O2 8, O4 6, O5 6, O6 5. The committed set is O1\u2013O4 (35 of 44 planned points); O5 and\nO6 are stretch items for the tranche.\n\n## Measurement\n\n- O1: broker tests (release grant, storage round-trip, zero-use retirement, delayed-stub resume)\n  plus the accepted deliverable's typed evidence.\n- O2: `scripts/verify-slices.py` exits 0 and publishes the table; the table's own negative\n  self-test proves a failing gate is reported `absent`.\n- O3: live counts \u2014 fourteen risk rows, fifty-seven ADR rows, seven benefit baselines, profiles\n  active; `check-registers.py` exits 0.\n- O4: `generate-standards.py --check`, `audit-programme-conformance.py --strict`,\n  `verify-findings.py` and `promote-record.py --check` all exit 0 at the tranche head.\n- O5: the project manifest's gates execute their own checks; `verify-project.py --project S04`.\n- O6: T3's records exist and its manifest passes.\n\n## Evidence\n\n- Cadence `01a20280-a739-7bb9-823f-232f34b32aaa`; approval `01a2051a-2908-7464-9b8e-5b9fa7b0b29f`.\n- The v1 findings ledger at `docs/evidence/v1-conformance-findings.json` (188 findings, the\n  tr3 re-anchor recorded).\n- The promotion journal and the artefact pack.\n\n## Risks\n\n- R2 record theatre: a section resolving thinly is not evidence; the deep review samples it.\n- R10 v1 quality unknown: the verdict table may find real work; that is the instrument working.\n- R13 evidence theatre: every claim here is read back from the record, not asserted.\n\n## Links\n\n- Plan: `docs/plans/00-INDEX.md` and the tr3 slice plans.\n- Tranche: `01a1e9e0-eb54-74d8-a2b5-44fb2b87eb52`.\n",
  "card_id": null,
  "category": "pi-objectives",
  "content_hash": "36c63fdec345d49ed4670e7a13ae20b428852b748cd85068a7a4306d16fc7711",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.985078Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-97ed-72e2-8ff8-bfbd2d9388f4",
  "kind": "document",
  "meta": {
    "category": "pi-objectives",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "pi-objectives",
      "claim_id": "output:01a2220d-5fbd-76c7-8c19-ffe646be077a",
      "document_id": "01a2220d-5fbd-76c7-8c19-ffe646be077a",
      "sha256": "36c63fdec345d49ed4670e7a13ae20b428852b748cd85068a7a4306d16fc7711"
    },
    "sha256": "36c63fdec345d49ed4670e7a13ae20b428852b748cd85068a7a4306d16fc7711",
    "size_bytes": 2377,
    "unit": "tranche-3"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2377,
  "status": "active",
  "title": "PI Objectives \u2014 conveyor buildout, tranche 3",
  "unit": "tranche-3",
  "updated_at": "2026-12-14T17:06:58.985078Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Benefits Diagram \u2014 T10 SAFe cadence and MSP tranches\n\n## Goals and outcomes\n\n- **Planning that is computed, not asserted.** Cards materialise from the backlog in computed\n  WSJF order within the WIP slots, only after the plan is approved, and a repeated tick creates\n  nothing (`programme_cadence.rs`, `cadence_jobs.rs::pi_tick_is_idempotent`).\n- **Demos that are earned.** A deliverable without typed evidence cannot demo (`demo_gate.rs`).\n- **Retros that teach.** A retro cannot close without a lesson (`retro.rs`).\n- **Reviews that see the record.** An end-of-tranche review without baselines, benefit status or\n  risk evidence is refused (`tranche_review.rs`).\n- **Benefits that are measured.** A transition that never measured its baseline cannot report\n  the benefit realised (`benefit_transition.rs`).\n\n## Measures\n\n| Measure | Instrument | State |\n|---|---|---|\n| WSJF materialisation and WIP | `programme_cadence.rs::wsjf_is_computed_not_stored`, `::materialisation_respects_wip_slots` | proved |\n| Idempotent PI tick | `apps/server/tests/cadence_jobs.rs::pi_tick_is_idempotent` | proved |\n| Typed demo evidence | `demo_gate.rs::a_credit_needs_typed_evidence` | proved |\n| Retro lesson requirement | `retro.rs::retro_cannot_close_without_lessons` | proved |\n| Tranche-review evidence | `tranche_review.rs::a_review_without_evidence_is_refused` | proved |\n| Baseline before realisation | `benefit_transition.rs::a_missing_baseline_cannot_claim_realization` | proved |\n\n## Benefits and sub-benefits\n\nThe cadence is the delivery machinery the programme's benefits are reviewed against (B4/B5).\nIts sub-benefits: predictable PI commitments, an evidence-gated demo, lessons that accumulate,\ntranche reviews that cannot pass on prose, and benefit transitions that cannot precede their\nbaseline. T10 owns no benefit profile itself; the profiles and their measurements are U6's.\n",
  "card_id": null,
  "category": "benefits-diagram",
  "content_hash": "980b5cb97635f2dcadccaf6df9fda80700c8d794aea8f3ae078fef7c51df8277",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:00.228510Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-9c60-730e-856e-4bf38ecbe17b",
  "kind": "document",
  "meta": {
    "category": "benefits-diagram",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "benefits-diagram",
      "claim_id": "output:01a2220e-b4f7-76b1-bae9-ee8b48204367",
      "document_id": "01a2220e-b4f7-76b1-bae9-ee8b48204367",
      "sha256": "980b5cb97635f2dcadccaf6df9fda80700c8d794aea8f3ae078fef7c51df8277"
    },
    "sha256": "980b5cb97635f2dcadccaf6df9fda80700c8d794aea8f3ae078fef7c51df8277",
    "size_bytes": 1884,
    "unit": "T10"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d36-70c1-a5e8-f50956c5e3f9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1884,
  "status": "active",
  "title": "T10 \u2014 Benefits diagram (rework, 2026-11-22)",
  "unit": "T10",
  "updated_at": "2026-12-14T17:07:00.228510Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Benefits Diagram \u2014 T10 SAFe cadence and MSP tranches\n\n## Goals and outcomes\n\n- **Planning that is computed, not asserted.** Cards materialise from the backlog in computed\n  WSJF order within the WIP slots, only after the plan is approved, and a repeated tick creates\n  nothing (`programme_cadence.rs`, `cadence_jobs.rs::pi_tick_is_idempotent`).\n- **Demos that are earned.** A deliverable without typed evidence cannot demo (`demo_gate.rs`).\n- **Retros that teach.** A retro cannot close without a lesson (`retro.rs`).\n- **Reviews that see the record.** An end-of-tranche review without baselines, benefit status or\n  risk evidence is refused (`tranche_review.rs`).\n- **Benefits that are measured.** A transition that never measured its baseline cannot report\n  the benefit realised (`benefit_transition.rs`).\n\n## Measures\n\n| Measure | Instrument | State |\n|---|---|---|\n| WSJF materialisation and WIP | `programme_cadence.rs::wsjf_is_computed_not_stored`, `::materialisation_respects_wip_slots` | proved |\n| Idempotent PI tick | `apps/server/tests/cadence_jobs.rs::pi_tick_is_idempotent` | proved |\n| Typed demo evidence | `demo_gate.rs::a_credit_needs_typed_evidence` | proved |\n| Retro lesson requirement | `retro.rs::retro_cannot_close_without_lessons` | proved |\n| Tranche-review evidence | `tranche_review.rs::a_review_without_evidence_is_refused` | proved |\n| Baseline before realisation | `benefit_transition.rs::a_missing_baseline_cannot_claim_realization` | proved |\n\n## Benefits and sub-benefits\n\nThe cadence is the delivery machinery the programme's benefits are reviewed against (B4/B5).\nIts sub-benefits: predictable PI commitments, an evidence-gated demo, lessons that accumulate,\ntranche reviews that cannot pass on prose, and benefit transitions that cannot precede their\nbaseline. T10 owns no benefit profile itself; the profiles and their measurements are U6's.\n",
  "card_id": null,
  "category": "benefits-diagram",
  "content_hash": "980b5cb97635f2dcadccaf6df9fda80700c8d794aea8f3ae078fef7c51df8277",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:00.228510Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-9c60-730e-856e-4bf38ecbe17b",
  "kind": "document",
  "meta": {
    "category": "benefits-diagram",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "benefits-diagram",
      "claim_id": "output:01a2220e-b4f7-76b1-bae9-ee8b48204367",
      "document_id": "01a2220e-b4f7-76b1-bae9-ee8b48204367",
      "sha256": "980b5cb97635f2dcadccaf6df9fda80700c8d794aea8f3ae078fef7c51df8277"
    },
    "sha256": "980b5cb97635f2dcadccaf6df9fda80700c8d794aea8f3ae078fef7c51df8277",
    "size_bytes": 1884,
    "unit": "T10"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d36-70c1-a5e8-f50956c5e3f9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1884,
  "status": "active",
  "title": "T10 \u2014 Benefits diagram (rework, 2026-11-22)",
  "unit": "T10",
  "updated_at": "2026-12-14T17:07:00.228510Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# T3 \u2014 Benefits diagram\n\n## Goals and outcomes\n\nThe PM path's goal is an auditable request-to-closure loop; the outcome is that no gate, baseline\nor acceptance in the programme moves without a recorded, distinct decision.\n\n## Measures\n\n- Every gate carries a `rule` decision under a published delegation (measured by the approval\n  ledger).\n- A baseline mutation after the frozen baseline cites an approved change (measured by the change\n  rows).\n- Closure resolves against the baseline (measured by the closure gate's evidence).\n\n## Benefits and sub-benefits\n\nThe programme benefits served: B1 (auditable decisions) directly; B6 (the coverage the record\ngives) and B7 (through fewer rework loops) indirectly. The sub-benefits are the five accepted T3\ndeliverables.\n",
  "card_id": null,
  "category": "benefits-diagram",
  "content_hash": "8205d222404b9965a135d263a9f47657fa2c9fa52595c1d4b7e813dcde78aef7",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:00.272224Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-9c8e-7038-a758-8826795ed12c",
  "kind": "document",
  "meta": {
    "category": "benefits-diagram",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "benefits-diagram",
      "claim_id": "output:01a2220b-804e-71cf-86bb-6e500efb57c0",
      "document_id": "01a2220b-804e-71cf-86bb-6e500efb57c0",
      "sha256": "8205d222404b9965a135d263a9f47657fa2c9fa52595c1d4b7e813dcde78aef7"
    },
    "sha256": "8205d222404b9965a135d263a9f47657fa2c9fa52595c1d4b7e813dcde78aef7",
    "size_bytes": 768,
    "unit": "T3"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 768,
  "status": "active",
  "title": "T3 \u2014 Benefits diagram",
  "unit": "T3",
  "updated_at": "2026-12-14T17:07:00.272224Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# T3 \u2014 Benefits diagram\n\n## Goals and outcomes\n\nThe PM path's goal is an auditable request-to-closure loop; the outcome is that no gate, baseline\nor acceptance in the programme moves without a recorded, distinct decision.\n\n## Measures\n\n- Every gate carries a `rule` decision under a published delegation (measured by the approval\n  ledger).\n- A baseline mutation after the frozen baseline cites an approved change (measured by the change\n  rows).\n- Closure resolves against the baseline (measured by the closure gate's evidence).\n\n## Benefits and sub-benefits\n\nThe programme benefits served: B1 (auditable decisions) directly; B6 (the coverage the record\ngives) and B7 (through fewer rework loops) indirectly. The sub-benefits are the five accepted T3\ndeliverables.\n",
  "card_id": null,
  "category": "benefits-diagram",
  "content_hash": "8205d222404b9965a135d263a9f47657fa2c9fa52595c1d4b7e813dcde78aef7",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:00.272224Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-9c8e-7038-a758-8826795ed12c",
  "kind": "document",
  "meta": {
    "category": "benefits-diagram",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "benefits-diagram",
      "claim_id": "output:01a2220b-804e-71cf-86bb-6e500efb57c0",
      "document_id": "01a2220b-804e-71cf-86bb-6e500efb57c0",
      "sha256": "8205d222404b9965a135d263a9f47657fa2c9fa52595c1d4b7e813dcde78aef7"
    },
    "sha256": "8205d222404b9965a135d263a9f47657fa2c9fa52595c1d4b7e813dcde78aef7",
    "size_bytes": 768,
    "unit": "T3"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 768,
  "status": "active",
  "title": "T3 \u2014 Benefits diagram",
  "unit": "T3",
  "updated_at": "2026-12-14T17:07:00.272224Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Candidate Solutions \u2014 T10 SAFe cadence and MSP tranches\n\n## Candidates\n\n| Candidate | Shape | Outcome |\n|---|---|---|\n| Cadence state machine with an approved PI plan | explicit `planned \u2192 approved \u2192 running \u2192 closed` states; materialisation gated on the approved plan | adopted |\n| Cron-only backlog drain | a schedule that moves cards by stored priority | rejected: no approval gate, no idempotent tick |\n| Stored WSJF score | persist the computed score on the WBS row | rejected: the score is a function of four integers and is recomputed (\u00a78.2) |\n| Free-text demo evidence | any non-empty note satisfies the demo credit | rejected: replaced by typed evidence (`demo_gate.rs`) |\n| Tranche review by prose | the review records its own claim | rejected: the review must cite baselines, benefit status and the risk register (`tranche_review.rs`) |\n\n## Criteria\n\nThe five \u00a712 clauses: plan approval before materialisation; WIP-bounded WSJF order; typed demo\nevidence; a retro lesson requirement; a tranche review and benefit transition that cannot pass\nwithout measured evidence. Secondary: an idempotent tick, refinement of unscored/aged rows, and\na record that reads back through the product's own actions.\n\n## Options rejected\n\nThe stored-score and free-text shapes are the ones the V1 audit found still live\n(`v1-p83-1`, `v1-p83-4`); they are named as gaps, not as accepted design. The cron-only drain\nnever existed in code and was rejected at design time because it cannot carry an approval gate.\n",
  "card_id": null,
  "category": "candidate-solutions",
  "content_hash": "2d1229c9902a42c791f01ff81f57fdc948b8a9eabb3d8623544401175cd07c49",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:00.095908Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-9bdf-755b-aa1c-ae32a4a1acbe",
  "kind": "document",
  "meta": {
    "category": "candidate-solutions",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "candidate-solutions",
      "claim_id": "output:01a2220e-bdef-7710-8d6f-aae1a6c9ea2b",
      "document_id": "01a2220e-bdef-7710-8d6f-aae1a6c9ea2b",
      "sha256": "2d1229c9902a42c791f01ff81f57fdc948b8a9eabb3d8623544401175cd07c49"
    },
    "sha256": "2d1229c9902a42c791f01ff81f57fdc948b8a9eabb3d8623544401175cd07c49",
    "size_bytes": 1513,
    "unit": "T10"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d36-70c1-a5e8-f50956c5e3f9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1513,
  "status": "active",
  "title": "T10 \u2014 Candidate solutions (rework, 2026-11-22)",
  "unit": "T10",
  "updated_at": "2026-12-14T17:07:00.095908Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Candidate Solutions \u2014 T10 SAFe cadence and MSP tranches\n\n## Candidates\n\n| Candidate | Shape | Outcome |\n|---|---|---|\n| Cadence state machine with an approved PI plan | explicit `planned \u2192 approved \u2192 running \u2192 closed` states; materialisation gated on the approved plan | adopted |\n| Cron-only backlog drain | a schedule that moves cards by stored priority | rejected: no approval gate, no idempotent tick |\n| Stored WSJF score | persist the computed score on the WBS row | rejected: the score is a function of four integers and is recomputed (\u00a78.2) |\n| Free-text demo evidence | any non-empty note satisfies the demo credit | rejected: replaced by typed evidence (`demo_gate.rs`) |\n| Tranche review by prose | the review records its own claim | rejected: the review must cite baselines, benefit status and the risk register (`tranche_review.rs`) |\n\n## Criteria\n\nThe five \u00a712 clauses: plan approval before materialisation; WIP-bounded WSJF order; typed demo\nevidence; a retro lesson requirement; a tranche review and benefit transition that cannot pass\nwithout measured evidence. Secondary: an idempotent tick, refinement of unscored/aged rows, and\na record that reads back through the product's own actions.\n\n## Options rejected\n\nThe stored-score and free-text shapes are the ones the V1 audit found still live\n(`v1-p83-1`, `v1-p83-4`); they are named as gaps, not as accepted design. The cron-only drain\nnever existed in code and was rejected at design time because it cannot carry an approval gate.\n",
  "card_id": null,
  "category": "candidate-solutions",
  "content_hash": "2d1229c9902a42c791f01ff81f57fdc948b8a9eabb3d8623544401175cd07c49",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:00.095908Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-9bdf-755b-aa1c-ae32a4a1acbe",
  "kind": "document",
  "meta": {
    "category": "candidate-solutions",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "candidate-solutions",
      "claim_id": "output:01a2220e-bdef-7710-8d6f-aae1a6c9ea2b",
      "document_id": "01a2220e-bdef-7710-8d6f-aae1a6c9ea2b",
      "sha256": "2d1229c9902a42c791f01ff81f57fdc948b8a9eabb3d8623544401175cd07c49"
    },
    "sha256": "2d1229c9902a42c791f01ff81f57fdc948b8a9eabb3d8623544401175cd07c49",
    "size_bytes": 1513,
    "unit": "T10"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d36-70c1-a5e8-f50956c5e3f9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1513,
  "status": "active",
  "title": "T10 \u2014 Candidate solutions (rework, 2026-11-22)",
  "unit": "T10",
  "updated_at": "2026-12-14T17:07:00.095908Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Gap Analysis \u2014 T10 SAFe cadence and MSP tranches\n\n## Baseline\n\nThe V1 audit's measured state at the rework: eight findings open against T10, of which the\nmaterial ones are `v1-p82-5` (WSJF materialisation proved for a project backlog, not the\nprogramme-wide one), `v1-p83-1` (free-text placeholders satisfy the demo evidence check) and\n`v1-p83-4` (the baseline requirement before realisation is not gated). The tranche-4\nauthorisation was absent when T10 closed \u2014 recorded as the accepted exception `U3-EXC-T10` \u2014 and\nis now carried by the tr4 review.\n\n## Target\n\nThe five \u00a712 clauses, each an executable test: WSJF materialisation within WIP behind an\napproved plan (`programme_cadence.rs`, `cadence_jobs.rs`); typed demo evidence (`demo_gate.rs`);\na retro lesson requirement (`retro.rs`); an evidence-gated tranche review\n(`tranche_review.rs`); a baseline before realisation (`benefit_transition.rs`). Plus the\nretrospective record itself: charter, baseline, A\u2013D set, contract, Phase-G review, the published\noutputs and the closure chain.\n\n## Gaps and work packages\n\n- **Open findings:** `v1-p82-5`, `v1-p83-1`, `v1-p83-4` and the other five T10 findings are\n  carried in the conformance ledger; none is waived (decision 0012).\n- **Standard/code:** the demo gate must refuse free text; the tranche baseline must be a gate\n  condition \u2014 code packages owned by T10's finding set.\n- **Record:** the tranche-4 authorisation (now recorded by the tr4 review) and the closure\n  exception (`U3-EXC-T10`, accepted).\n",
  "card_id": null,
  "category": "gap-analysis",
  "content_hash": "a8fcb9a92ce48ea71f7559350109f2ab3f34e01943815fa0265f4b3eaf035daf",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:00.114364Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-9bf3-7598-b279-404a2062cc0e",
  "kind": "document",
  "meta": {
    "category": "gap-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "gap-analysis",
      "claim_id": "output:01a2220e-c529-7466-8389-38b9de96664b",
      "document_id": "01a2220e-c529-7466-8389-38b9de96664b",
      "sha256": "a8fcb9a92ce48ea71f7559350109f2ab3f34e01943815fa0265f4b3eaf035daf"
    },
    "sha256": "a8fcb9a92ce48ea71f7559350109f2ab3f34e01943815fa0265f4b3eaf035daf",
    "size_bytes": 1522,
    "unit": "T10"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d36-70c1-a5e8-f50956c5e3f9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1522,
  "status": "active",
  "title": "T10 \u2014 Gap analysis (rework, 2026-11-22)",
  "unit": "T10",
  "updated_at": "2026-12-14T17:07:00.114364Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Gap Analysis \u2014 T10 SAFe cadence and MSP tranches\n\n## Baseline\n\nThe V1 audit's measured state at the rework: eight findings open against T10, of which the\nmaterial ones are `v1-p82-5` (WSJF materialisation proved for a project backlog, not the\nprogramme-wide one), `v1-p83-1` (free-text placeholders satisfy the demo evidence check) and\n`v1-p83-4` (the baseline requirement before realisation is not gated). The tranche-4\nauthorisation was absent when T10 closed \u2014 recorded as the accepted exception `U3-EXC-T10` \u2014 and\nis now carried by the tr4 review.\n\n## Target\n\nThe five \u00a712 clauses, each an executable test: WSJF materialisation within WIP behind an\napproved plan (`programme_cadence.rs`, `cadence_jobs.rs`); typed demo evidence (`demo_gate.rs`);\na retro lesson requirement (`retro.rs`); an evidence-gated tranche review\n(`tranche_review.rs`); a baseline before realisation (`benefit_transition.rs`). Plus the\nretrospective record itself: charter, baseline, A\u2013D set, contract, Phase-G review, the published\noutputs and the closure chain.\n\n## Gaps and work packages\n\n- **Open findings:** `v1-p82-5`, `v1-p83-1`, `v1-p83-4` and the other five T10 findings are\n  carried in the conformance ledger; none is waived (decision 0012).\n- **Standard/code:** the demo gate must refuse free text; the tranche baseline must be a gate\n  condition \u2014 code packages owned by T10's finding set.\n- **Record:** the tranche-4 authorisation (now recorded by the tr4 review) and the closure\n  exception (`U3-EXC-T10`, accepted).\n",
  "card_id": null,
  "category": "gap-analysis",
  "content_hash": "a8fcb9a92ce48ea71f7559350109f2ab3f34e01943815fa0265f4b3eaf035daf",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:00.114364Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-9bf3-7598-b279-404a2062cc0e",
  "kind": "document",
  "meta": {
    "category": "gap-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "gap-analysis",
      "claim_id": "output:01a2220e-c529-7466-8389-38b9de96664b",
      "document_id": "01a2220e-c529-7466-8389-38b9de96664b",
      "sha256": "a8fcb9a92ce48ea71f7559350109f2ab3f34e01943815fa0265f4b3eaf035daf"
    },
    "sha256": "a8fcb9a92ce48ea71f7559350109f2ab3f34e01943815fa0265f4b3eaf035daf",
    "size_bytes": 1522,
    "unit": "T10"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d36-70c1-a5e8-f50956c5e3f9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1522,
  "status": "active",
  "title": "T10 \u2014 Gap analysis (rework, 2026-11-22)",
  "unit": "T10",
  "updated_at": "2026-12-14T17:07:00.114364Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "---\ndocument: GEMBA-WALK/change-request-001\nversion: 1\nstatus: proposed\nproject: GEMBA-WALK\ncategory: change-request\nowner: programme-architect\nreviewer: Architecture Board\nreview_date: 2026-11-27\nchange: CR-WALK-001\n---\n\n# GEMBA-WALK \u2014 Change request 001: the game host and its own identity\n\n## Change requests\n\nChange the accepted delivery architecture for the Gemba Walk from **a `/walk/` sub-site on the\noperator origin using the `conveyor-web` client, with production sign-in deferred**, to **a\nfirst-class client served at `https://game.nonagentic.ai/` with its own public Keycloak client\n`conveyor-game`**, while keeping one image, one service, one API and one principal set.\n\nThe owner's direction of 2026-11-27 is the driver: the game is a secondary UI that may become the\nprimary UI, it needs its own Keycloak setup and its own URL, and the UI must work first time.\n\nThis request changes the scope of G0 (#813), the frozen route model (W0), the serving architecture\n(SPEC \u00a74/\u00a710), the identity contract (ADR 0021 decision 4), and the governing decisions D67 and\n\u00a710.5.11. It does **not** change the parity goal, the action registry, the data model, the\n`apps/web` client, or the primacy decision (P6).\n\n## 2. Why the accepted design no longer meets the direction\n\n| Accepted position | Source | Why it falls short |\n|---|---|---|\n| static sub-site at `/walk/`, same image and origin | ADR 0021 decision 1; SPEC \u00a74, \u00a710 | a sub-path on the operator origin cannot be the game's own product URL; a later promotion would require a second move |\n| the same public client with a `/walk/` redirect URI, or a dedicated client \"if the identity operator prefers isolation\" | ADR 0021 decision 4; SPEC \u00a710 | leaves the identity question open; the owner has now chosen isolation; a production sign-in is not provable on the operator client's redirect set |\n| production sign-in is `acceptance-blocked-by` an external redirect registration | issue #813; plan \u00a77 | the owner has made the identity setup part of the work; an acceptance-blocked scenario is not \"works first time\" |\n| the walk path is `/walk` + app path | plan \u00a74; census | a game host at the root makes parity an equality; keeping the prefix on the new host would ship an artificial URL |\n\n## 3. Options considered\n\n| Option | Shape | Assessment |\n|---|---|---|\n| **A. Keep the sub-site; add a redirect URI** | `https://conveyor.nonagentic.ai/walk/`, `conveyor-web` | Rejected. It does not give the game its own URL or its own client, and the owner's direction names both. It also makes a later primacy move a second migration. |\n| **B. New realm, new deployment, new host** | realm `game`, its own service and image, `game.nonagentic.ai` | Rejected. A second realm duplicates the user set and breaks single sign-on; a second deployment doubles the runtime, secrets, probes, image and CI surface for no capability. The estate's realm policy is one realm per app, and `conveyor` already is that realm. |\n| **C. Same image and service, second host, dedicated client in the same realm** | `conveyor-public-vs` gains `game.nonagentic.ai`; the server dispatches on `Host`; Keycloak gains public client `conveyor-game` in realm `conveyor`; the API accepts the two-client `azp` allowlist | **Chosen.** It gives the game its own URL, session client and redirect policy with no new runtime, no CORS (the API is same-origin on both hosts), no duplicated users and a reversible rollout. |\n\n## Impact\n\n### 4.1 Scope\n\n- **W0 (census and instrument)** is amended: the census's `walk` field becomes the host-rooted app\n  path (`/portfolio`, not `/walk/portfolio`; the entrance is `/`). The route and action counts stay\n  52 / 598 at the re-baseline. The instrument's claim checks are unchanged; only the key changes.\n- **W2 is split** into W2a (serving and identity), W2b (the client), W2c (tests and CI). G0's\n  parts gain the host matrix, the identity acceptance and the live proof.\n- **A second repository change** is part of the unit: `gitops-production` gains the Keycloak client,\n  the tunnel ingress, the VirtualService host and the deployment env. It is one PR in that repo,\n  delivered with the same evidence discipline.\n- **Out of scope remains**: S1\u2013S4, any new table/action/event/read route, a second realm, a second\n  deployment, a new port, primacy, and any production data write.\n\n### 4.2 Schedule\n\nNo calendar change. The stage order changes: the change record and the delegated decision are\nrecorded **before** the build; the conveyor image is deployed **before** the game host is routed;\nthe realm Job runs **before** the live sign-in proof.\n\n### 4.3 Cost\n\n| Item | Cost |\n|---|---|\n| Runtime | none: the same process, image, service and database; the second host is another VirtualService host |\n| Keycloak | one public client and one audience mapper in an existing realm; the manual realm Job re-run |\n| Build/CI | one wasm build in the existing image stage and the walk workflow; no new runner class |\n| Test | the host matrix (Rust integration) and one deployed OIDC spec; the dev suite is unchanged |\n| Operations | one more hostname in the tunnel ConfigMap and one more line in the dns-ensure-derived DNS; no cert or gateway change |\n\n### 4.4 Benefit\n\nB8 remains the project's enabling benefit; this change does not claim a measured benefit. The\nenabling effects are concrete: a product URL the owner named; a separate client session and\nredirect policy; a production sign-in that can be proven; and a first-class path to the P6 primacy\ndecision without a later migration.\n\n### 4.5 Risk\n\n| Change to the register | Detail |\n|---|---|\n| R-WALK-4 closed | the OIDC redirect/client is no longer external; it is delivered and proven in this unit |\n| R-WALK-6 added | the game host could serve an operator surface (MCP, design, operator index); controlled by a router-level host gate, a host-aware static dispatch, `app()` integration tests and live 404 probes |\n| R-WALK-7 added | the `azp` allowlist could widen the replay guard or default the game id from the audience; controlled by an explicit optional field, a two-id allowlist and rejection tests |\n| R-WALK-8 added | the Keycloak client could drift or the manual Job could be skipped; controlled by a git-managed rep, a create-or-refuse preflight and an admin-API read-back |\n| R-WALK-9 added | DNS, tunnel or VirtualService lag could make the host unavailable after the merge; controlled by the dns-ensure read-back and the live probes |\n\n### 4.6 Affected contracts and decisions\n\n- **SoAW v2** \u2014 the Phase-A assignment now includes the host and the production identity; the\n  contract is superseded, not edited in place.\n- **Delivery contract (Phase F)** \u2014 created with the amended commitments and the host/identity\n  evidence method.\n- **SPEC_V2 D68** \u2014 supersedes D67 in part; \u00a710.5.11's serving sentence is amended with a pointer.\n- **Typed artefacts** \u2014 `solution_concept`, `requirements_catalog` and `technology_standards`\n  supersede to v3; `data_entity_catalog` is unchanged (no new entity).\n- **ADR 0021 decisions 1 and 4** \u2014 superseded in part by ADR 0024; the rest stands.\n\n## Decisions\n\n**Approved as a delegated rule decision under the published delegation of 2026-11-22 (reference\n`01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; expiry 2027-02-18) \u2014 not a human signature.** The\nArchitecture Board decision is recorded live with that reference; the SoAW v2 and the delivery\ncontract are approved by a distinct approver. The owner's direction is the request's driver; the\ndelegation is what permits the routine gate to be decided without a human signature.\n\n## 6. Implementation order\n\n1. This request and ADR 0024 are committed; the affected documents are versioned.\n2. The live `changes.request`, Board decision, SoAW v2 supersession and delivery contract are\n   recorded and read back.\n3. The gitops change is prepared and reviewed; it is **not merged** yet.\n4. The conveyor service and identity code and the walk client are built, tested and merged; the\n   image is deployed with the game host configured but **not routed**.\n5. The gitops change is merged; Flux applies the env, the tunnel ingress and the VirtualService\n   host; the realm Job is run; the client and mapper are read back from the admin API.\n6. The live host and the real sign-in are proven; the evidence is recorded; the issue closes.\n\n## 7. Acceptance evidence\n\n| Scenario | Evidence |\n|---|---|\n| The census is re-keyed and the instrument still checks claims | `python3 scripts/build-walk-coverage.py --check` + `--self-test` + the re-frozen census |\n| The game host serves only the walk and the API | Rust host-matrix tests through `app()`, including `/mcp` and `/design` 404 |\n| The operator host is unchanged and redirects the legacy path | the operator tests + the `/walk/portfolio` 308 |\n| The Keycloak client exists and is correct | the realm Job log + an admin-API read of `conveyor-game`, its redirect URIs, web origins, PKCE and the `conveyor` audience mapper |\n| A real production sign-in works | the deployed Playwright OIDC spec as `conveyor-e2e`, the Portfolio read and `/api/me` 200 |\n| The change is governed | the live change row, the Board decision, SoAW v2, the delivery contract and the document read-backs |\n\n## 8. Rollback\n\nRemove `game.nonagentic.ai` from `conveyor-public-vs` and the cloudflared ingress, and drop the two\ndeployment env values; the service and the operator origin are unaffected, and the Keycloak client\nstays inert. The walk tree and the `/walk/*` 308 can be removed in a follow-up if the direction is\nreversed; no data is migrated, so there is nothing to roll back in the database. A rollback is a\nchange request with its own evidence.\n\n## 9. Links\n\n- ADR 0024: `../../../decisions/0024-gemba-walk-host-and-identity.md`\n- ADR 0021: `../../../decisions/0021-gemba-walk-client.md`\n- Spec: `../../../design/GEMBA-WALK-SPEC.md` \u00a74, \u00a79, \u00a710, \u00a711\n- Plan: `../../../plans/GEMBA-WALK.md` \u00a77, \u00a78, \u00a710\n- WBS/registers: `07-governance-and-evidence.md`\n- Artefact register: `03-artifact-register.md`\n- Issue: #813 (G0); S1\u2013S4 #814\u2013#817\n- Delegation: `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` (expiry 2027-02-18)\n",
  "card_id": null,
  "category": "change-control",
  "content_hash": "d2ff4e28b67e4e509641e167a11ea40f2a19f3d466a932aadb04257276a4a631",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.438324Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-955f-73eb-ad3d-961ac315790d",
  "kind": "document",
  "meta": {
    "category": "change-control",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "change-control",
      "claim_id": "output:01a21bf9-ea76-7286-9cd8-e3127df29d09",
      "document_id": "01a21bf9-ea76-7286-9cd8-e3127df29d09",
      "sha256": "d2ff4e28b67e4e509641e167a11ea40f2a19f3d466a932aadb04257276a4a631"
    },
    "sha256": "d2ff4e28b67e4e509641e167a11ea40f2a19f3d466a932aadb04257276a4a631",
    "size_bytes": 10177,
    "unit": "#813"
  },
  "parent_document_id": null,
  "project_id": "01a21af4-f064-79b3-b302-7d9d81f9d072",
  "publish_requested_at": "2026-12-14T17:07:02.658887Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 10177,
  "status": "active",
  "title": "CR-WALK-001 \u2014 Change request: the game host and its own identity",
  "unit": "#813",
  "updated_at": "2026-12-14T17:07:02.658887Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "---\ndocument: GEMBA-WALK/change-request-001\nversion: 1\nstatus: proposed\nproject: GEMBA-WALK\ncategory: change-request\nowner: programme-architect\nreviewer: Architecture Board\nreview_date: 2026-11-27\nchange: CR-WALK-001\n---\n\n# GEMBA-WALK \u2014 Change request 001: the game host and its own identity\n\n## Change requests\n\nChange the accepted delivery architecture for the Gemba Walk from **a `/walk/` sub-site on the\noperator origin using the `conveyor-web` client, with production sign-in deferred**, to **a\nfirst-class client served at `https://game.nonagentic.ai/` with its own public Keycloak client\n`conveyor-game`**, while keeping one image, one service, one API and one principal set.\n\nThe owner's direction of 2026-11-27 is the driver: the game is a secondary UI that may become the\nprimary UI, it needs its own Keycloak setup and its own URL, and the UI must work first time.\n\nThis request changes the scope of G0 (#813), the frozen route model (W0), the serving architecture\n(SPEC \u00a74/\u00a710), the identity contract (ADR 0021 decision 4), and the governing decisions D67 and\n\u00a710.5.11. It does **not** change the parity goal, the action registry, the data model, the\n`apps/web` client, or the primacy decision (P6).\n\n## 2. Why the accepted design no longer meets the direction\n\n| Accepted position | Source | Why it falls short |\n|---|---|---|\n| static sub-site at `/walk/`, same image and origin | ADR 0021 decision 1; SPEC \u00a74, \u00a710 | a sub-path on the operator origin cannot be the game's own product URL; a later promotion would require a second move |\n| the same public client with a `/walk/` redirect URI, or a dedicated client \"if the identity operator prefers isolation\" | ADR 0021 decision 4; SPEC \u00a710 | leaves the identity question open; the owner has now chosen isolation; a production sign-in is not provable on the operator client's redirect set |\n| production sign-in is `acceptance-blocked-by` an external redirect registration | issue #813; plan \u00a77 | the owner has made the identity setup part of the work; an acceptance-blocked scenario is not \"works first time\" |\n| the walk path is `/walk` + app path | plan \u00a74; census | a game host at the root makes parity an equality; keeping the prefix on the new host would ship an artificial URL |\n\n## 3. Options considered\n\n| Option | Shape | Assessment |\n|---|---|---|\n| **A. Keep the sub-site; add a redirect URI** | `https://conveyor.nonagentic.ai/walk/`, `conveyor-web` | Rejected. It does not give the game its own URL or its own client, and the owner's direction names both. It also makes a later primacy move a second migration. |\n| **B. New realm, new deployment, new host** | realm `game`, its own service and image, `game.nonagentic.ai` | Rejected. A second realm duplicates the user set and breaks single sign-on; a second deployment doubles the runtime, secrets, probes, image and CI surface for no capability. The estate's realm policy is one realm per app, and `conveyor` already is that realm. |\n| **C. Same image and service, second host, dedicated client in the same realm** | `conveyor-public-vs` gains `game.nonagentic.ai`; the server dispatches on `Host`; Keycloak gains public client `conveyor-game` in realm `conveyor`; the API accepts the two-client `azp` allowlist | **Chosen.** It gives the game its own URL, session client and redirect policy with no new runtime, no CORS (the API is same-origin on both hosts), no duplicated users and a reversible rollout. |\n\n## Impact\n\n### 4.1 Scope\n\n- **W0 (census and instrument)** is amended: the census's `walk` field becomes the host-rooted app\n  path (`/portfolio`, not `/walk/portfolio`; the entrance is `/`). The route and action counts stay\n  52 / 598 at the re-baseline. The instrument's claim checks are unchanged; only the key changes.\n- **W2 is split** into W2a (serving and identity), W2b (the client), W2c (tests and CI). G0's\n  parts gain the host matrix, the identity acceptance and the live proof.\n- **A second repository change** is part of the unit: `gitops-production` gains the Keycloak client,\n  the tunnel ingress, the VirtualService host and the deployment env. It is one PR in that repo,\n  delivered with the same evidence discipline.\n- **Out of scope remains**: S1\u2013S4, any new table/action/event/read route, a second realm, a second\n  deployment, a new port, primacy, and any production data write.\n\n### 4.2 Schedule\n\nNo calendar change. The stage order changes: the change record and the delegated decision are\nrecorded **before** the build; the conveyor image is deployed **before** the game host is routed;\nthe realm Job runs **before** the live sign-in proof.\n\n### 4.3 Cost\n\n| Item | Cost |\n|---|---|\n| Runtime | none: the same process, image, service and database; the second host is another VirtualService host |\n| Keycloak | one public client and one audience mapper in an existing realm; the manual realm Job re-run |\n| Build/CI | one wasm build in the existing image stage and the walk workflow; no new runner class |\n| Test | the host matrix (Rust integration) and one deployed OIDC spec; the dev suite is unchanged |\n| Operations | one more hostname in the tunnel ConfigMap and one more line in the dns-ensure-derived DNS; no cert or gateway change |\n\n### 4.4 Benefit\n\nB8 remains the project's enabling benefit; this change does not claim a measured benefit. The\nenabling effects are concrete: a product URL the owner named; a separate client session and\nredirect policy; a production sign-in that can be proven; and a first-class path to the P6 primacy\ndecision without a later migration.\n\n### 4.5 Risk\n\n| Change to the register | Detail |\n|---|---|\n| R-WALK-4 closed | the OIDC redirect/client is no longer external; it is delivered and proven in this unit |\n| R-WALK-6 added | the game host could serve an operator surface (MCP, design, operator index); controlled by a router-level host gate, a host-aware static dispatch, `app()` integration tests and live 404 probes |\n| R-WALK-7 added | the `azp` allowlist could widen the replay guard or default the game id from the audience; controlled by an explicit optional field, a two-id allowlist and rejection tests |\n| R-WALK-8 added | the Keycloak client could drift or the manual Job could be skipped; controlled by a git-managed rep, a create-or-refuse preflight and an admin-API read-back |\n| R-WALK-9 added | DNS, tunnel or VirtualService lag could make the host unavailable after the merge; controlled by the dns-ensure read-back and the live probes |\n\n### 4.6 Affected contracts and decisions\n\n- **SoAW v2** \u2014 the Phase-A assignment now includes the host and the production identity; the\n  contract is superseded, not edited in place.\n- **Delivery contract (Phase F)** \u2014 created with the amended commitments and the host/identity\n  evidence method.\n- **SPEC_V2 D68** \u2014 supersedes D67 in part; \u00a710.5.11's serving sentence is amended with a pointer.\n- **Typed artefacts** \u2014 `solution_concept`, `requirements_catalog` and `technology_standards`\n  supersede to v3; `data_entity_catalog` is unchanged (no new entity).\n- **ADR 0021 decisions 1 and 4** \u2014 superseded in part by ADR 0024; the rest stands.\n\n## Decisions\n\n**Approved as a delegated rule decision under the published delegation of 2026-11-22 (reference\n`01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; expiry 2027-02-18) \u2014 not a human signature.** The\nArchitecture Board decision is recorded live with that reference; the SoAW v2 and the delivery\ncontract are approved by a distinct approver. The owner's direction is the request's driver; the\ndelegation is what permits the routine gate to be decided without a human signature.\n\n## 6. Implementation order\n\n1. This request and ADR 0024 are committed; the affected documents are versioned.\n2. The live `changes.request`, Board decision, SoAW v2 supersession and delivery contract are\n   recorded and read back.\n3. The gitops change is prepared and reviewed; it is **not merged** yet.\n4. The conveyor service and identity code and the walk client are built, tested and merged; the\n   image is deployed with the game host configured but **not routed**.\n5. The gitops change is merged; Flux applies the env, the tunnel ingress and the VirtualService\n   host; the realm Job is run; the client and mapper are read back from the admin API.\n6. The live host and the real sign-in are proven; the evidence is recorded; the issue closes.\n\n## 7. Acceptance evidence\n\n| Scenario | Evidence |\n|---|---|\n| The census is re-keyed and the instrument still checks claims | `python3 scripts/build-walk-coverage.py --check` + `--self-test` + the re-frozen census |\n| The game host serves only the walk and the API | Rust host-matrix tests through `app()`, including `/mcp` and `/design` 404 |\n| The operator host is unchanged and redirects the legacy path | the operator tests + the `/walk/portfolio` 308 |\n| The Keycloak client exists and is correct | the realm Job log + an admin-API read of `conveyor-game`, its redirect URIs, web origins, PKCE and the `conveyor` audience mapper |\n| A real production sign-in works | the deployed Playwright OIDC spec as `conveyor-e2e`, the Portfolio read and `/api/me` 200 |\n| The change is governed | the live change row, the Board decision, SoAW v2, the delivery contract and the document read-backs |\n\n## 8. Rollback\n\nRemove `game.nonagentic.ai` from `conveyor-public-vs` and the cloudflared ingress, and drop the two\ndeployment env values; the service and the operator origin are unaffected, and the Keycloak client\nstays inert. The walk tree and the `/walk/*` 308 can be removed in a follow-up if the direction is\nreversed; no data is migrated, so there is nothing to roll back in the database. A rollback is a\nchange request with its own evidence.\n\n## 9. Links\n\n- ADR 0024: `../../../decisions/0024-gemba-walk-host-and-identity.md`\n- ADR 0021: `../../../decisions/0021-gemba-walk-client.md`\n- Spec: `../../../design/GEMBA-WALK-SPEC.md` \u00a74, \u00a79, \u00a710, \u00a711\n- Plan: `../../../plans/GEMBA-WALK.md` \u00a77, \u00a78, \u00a710\n- WBS/registers: `07-governance-and-evidence.md`\n- Artefact register: `03-artifact-register.md`\n- Issue: #813 (G0); S1\u2013S4 #814\u2013#817\n- Delegation: `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` (expiry 2027-02-18)\n",
  "card_id": null,
  "category": "change-control",
  "content_hash": "d2ff4e28b67e4e509641e167a11ea40f2a19f3d466a932aadb04257276a4a631",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.438324Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-955f-73eb-ad3d-961ac315790d",
  "kind": "document",
  "meta": {
    "category": "change-control",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "change-control",
      "claim_id": "output:01a21bf9-ea76-7286-9cd8-e3127df29d09",
      "document_id": "01a21bf9-ea76-7286-9cd8-e3127df29d09",
      "sha256": "d2ff4e28b67e4e509641e167a11ea40f2a19f3d466a932aadb04257276a4a631"
    },
    "sha256": "d2ff4e28b67e4e509641e167a11ea40f2a19f3d466a932aadb04257276a4a631",
    "size_bytes": 10177,
    "unit": "#813"
  },
  "parent_document_id": null,
  "project_id": "01a21af4-f064-79b3-b302-7d9d81f9d072",
  "publish_requested_at": "2026-12-14T17:07:02.658887Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 10177,
  "status": "active",
  "title": "CR-WALK-001 \u2014 Change request: the game host and its own identity",
  "unit": "#813",
  "updated_at": "2026-12-14T17:07:02.658887Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# T3 \u2014 Candidate solutions\n\n## Candidates\n\n1. A new PM engine with its own state machine.\n2. The spine primitives composed by a PM job (chosen).\n3. A procedure-driven PM run over the bus.\n\n## Criteria\n\nDual control must be structural; the record must be the same rows every other surface reads; the\napproach must not fork the action registry; a baseline change must be a first-class change row.\n\n## Options rejected\n\nCandidate 1 duplicates the approval and baseline primitives and would fork the record. Candidate 3\nmakes the PM's gates depend on a run's completion; the gates must hold outside any run. Candidate 2\ncomposes `charter`, `projects.baseline`, `changes.request`, `close_request` and `close`, which are\nthe programme's own primitives.\n",
  "card_id": null,
  "category": "candidate-solutions",
  "content_hash": "ae720ebb30ae5797ca14fa755a57aadd0bf41cef01c58c14f369a11077d8bd87",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.465879Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-957d-73b3-967a-ed62f3ae6d7e",
  "kind": "document",
  "meta": {
    "category": "candidate-solutions",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "candidate-solutions",
      "claim_id": "output:01a2220b-913f-72c0-867f-ab7c62fb9938",
      "document_id": "01a2220b-913f-72c0-867f-ab7c62fb9938",
      "sha256": "ae720ebb30ae5797ca14fa755a57aadd0bf41cef01c58c14f369a11077d8bd87"
    },
    "sha256": "ae720ebb30ae5797ca14fa755a57aadd0bf41cef01c58c14f369a11077d8bd87",
    "size_bytes": 749,
    "unit": "T3"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": "2026-12-14T17:07:02.782803Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 749,
  "status": "active",
  "title": "T3 \u2014 Candidate solutions",
  "unit": "T3",
  "updated_at": "2026-12-14T17:07:02.782803Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# T3 \u2014 Candidate solutions\n\n## Candidates\n\n1. A new PM engine with its own state machine.\n2. The spine primitives composed by a PM job (chosen).\n3. A procedure-driven PM run over the bus.\n\n## Criteria\n\nDual control must be structural; the record must be the same rows every other surface reads; the\napproach must not fork the action registry; a baseline change must be a first-class change row.\n\n## Options rejected\n\nCandidate 1 duplicates the approval and baseline primitives and would fork the record. Candidate 3\nmakes the PM's gates depend on a run's completion; the gates must hold outside any run. Candidate 2\ncomposes `charter`, `projects.baseline`, `changes.request`, `close_request` and `close`, which are\nthe programme's own primitives.\n",
  "card_id": null,
  "category": "candidate-solutions",
  "content_hash": "ae720ebb30ae5797ca14fa755a57aadd0bf41cef01c58c14f369a11077d8bd87",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.465879Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-957d-73b3-967a-ed62f3ae6d7e",
  "kind": "document",
  "meta": {
    "category": "candidate-solutions",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "candidate-solutions",
      "claim_id": "output:01a2220b-913f-72c0-867f-ab7c62fb9938",
      "document_id": "01a2220b-913f-72c0-867f-ab7c62fb9938",
      "sha256": "ae720ebb30ae5797ca14fa755a57aadd0bf41cef01c58c14f369a11077d8bd87"
    },
    "sha256": "ae720ebb30ae5797ca14fa755a57aadd0bf41cef01c58c14f369a11077d8bd87",
    "size_bytes": 749,
    "unit": "T3"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": "2026-12-14T17:07:02.782803Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 749,
  "status": "active",
  "title": "T3 \u2014 Candidate solutions",
  "unit": "T3",
  "updated_at": "2026-12-14T17:07:02.782803Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# T3 \u2014 Gap analysis\n\n## Baseline\n\nBefore the record was completed, T3 was closed without a baseline, a delivery contract or a Phase-G\nreview: the PM path had code but no governed record.\n\n## Target\n\nThe T3 gate: PM runs a request end to end; cannot approve its own gate; a baseline change requires\na change request \u2014 with the charter, frozen baseline, contract, review and closure recorded.\n\n## Gaps and work packages\n\n- The vacuous closure \u2192 reopened and re-closed with the record (this document set).\n- The missing typed artefacts \u2192 seven approved artefact rows.\n- The missing TOGAF documents \u2192 the seven published documents of this set.\n- The acceptance of the deliverables \u2192 change `01a2052e-5648\u2026`, approved.\n",
  "card_id": null,
  "category": "gap-analysis",
  "content_hash": "61fd350d37ec89a05b420e1e8724efaa104ed01d303793775206eb8a595e86dc",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.187969Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-9497-73cf-9393-bce9c9f9cfca",
  "kind": "document",
  "meta": {
    "category": "gap-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "gap-analysis",
      "claim_id": "output:01a2220b-a348-7183-be82-91c97111e4af",
      "document_id": "01a2220b-a348-7183-be82-91c97111e4af",
      "sha256": "61fd350d37ec89a05b420e1e8724efaa104ed01d303793775206eb8a595e86dc"
    },
    "sha256": "61fd350d37ec89a05b420e1e8724efaa104ed01d303793775206eb8a595e86dc",
    "size_bytes": 728,
    "unit": "T3"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": "2026-12-14T17:07:02.813241Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 728,
  "status": "active",
  "title": "T3 \u2014 Gap analysis",
  "unit": "T3",
  "updated_at": "2026-12-14T17:07:02.813241Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# T3 \u2014 Gap analysis\n\n## Baseline\n\nBefore the record was completed, T3 was closed without a baseline, a delivery contract or a Phase-G\nreview: the PM path had code but no governed record.\n\n## Target\n\nThe T3 gate: PM runs a request end to end; cannot approve its own gate; a baseline change requires\na change request \u2014 with the charter, frozen baseline, contract, review and closure recorded.\n\n## Gaps and work packages\n\n- The vacuous closure \u2192 reopened and re-closed with the record (this document set).\n- The missing typed artefacts \u2192 seven approved artefact rows.\n- The missing TOGAF documents \u2192 the seven published documents of this set.\n- The acceptance of the deliverables \u2192 change `01a2052e-5648\u2026`, approved.\n",
  "card_id": null,
  "category": "gap-analysis",
  "content_hash": "61fd350d37ec89a05b420e1e8724efaa104ed01d303793775206eb8a595e86dc",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.187969Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-9497-73cf-9393-bce9c9f9cfca",
  "kind": "document",
  "meta": {
    "category": "gap-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "gap-analysis",
      "claim_id": "output:01a2220b-a348-7183-be82-91c97111e4af",
      "document_id": "01a2220b-a348-7183-be82-91c97111e4af",
      "sha256": "61fd350d37ec89a05b420e1e8724efaa104ed01d303793775206eb8a595e86dc"
    },
    "sha256": "61fd350d37ec89a05b420e1e8724efaa104ed01d303793775206eb8a595e86dc",
    "size_bytes": 728,
    "unit": "T3"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": "2026-12-14T17:07:02.813241Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 728,
  "status": "active",
  "title": "T3 \u2014 Gap analysis",
  "unit": "T3",
  "updated_at": "2026-12-14T17:07:02.813241Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "---\ndocument: GEMBA-WALK/safe-epic\nversion: 2\nstatus: draft\nproject: GEMBA-WALK\ncategory: epic\nowner: programme-manager\nreviewer: SRO\nreview_date: 2026-12-03\n---\n\n# GEMBA-WALK \u2014 SAFe epic\n\n> **Amendment 2026-11-27 (CR-WALK-001, ADR 0024).** The client is served at\n> `https://game.nonagentic.ai/` with its own public client `conveyor-game`; F1, the enablers and\n> PI-4 are updated, and the identity is owned delivery work rather than an external redirect.\n\n## Epic\n\n**Hypothesis.** If the conveyor serves a second, contract-faithful client at `https://game.nonagentic.ai/` whose every\nread and write goes through the existing registry, then the programme can measure whether the\naction contract is UI-independent, and the owner can decide primacy on a frozen census and\nper-destination evidence instead of a mock.\n\n**Outcome.** The P6 gate: every \u00a710.5 destination and retained V1 route has a walk route and a\nPlaywright spec asserting empty, error, happy and one refusal or write; every action in the frozen\ncensus is reachable and schema-rendered; the named write flows round-trip with the correct headers;\nthe accessibility and performance budgets are met; the owner signs the primacy decision \u2014 or the\nwalk remains an alternative client.\n\n**Non-goals.** A second backend, decision store or read model; SSR; native mobile; chat, audio or\nvideo; customer care; a replacement for `/design/`; a public unauthenticated mode; pixel parity\nwith the mock; retiring `apps/web` before the gate; any new table, action, event or port.\n\n## Features\n\n| ID | Feature | Parts | Acceptance (the plan's `Verify:`) |\n|---|---|---|---|\n| F1 | The served game host and its boundary | W2a | `apps/walk` static build + the host matrix in `web.rs`/`web_hosts.rs` |\n| F2 | Read parity across the \u00a710.5 destinations | W3 | per-destination specs: loading, empty, partial, error, denied |\n| F3 | Write parity and the server's gates | W4 | contract test per write: envelope, `If-Match`, `Idempotency-Key`, approval, refusal |\n| F4 | Retained V1 surfaces | W5 | every retained route and its spec |\n| F5 | Slice-dependent surfaces mirror the owning slice | W6 | a gate flips live only when the owning slice does |\n| F6 | The frozen census and the parity instrument | W0 | `python3 scripts/build-walk-coverage.py --check` |\n| F7 | Seats, world and accessibility | W2\u2013W3 | keyboard-only spec; focus return; contrast; 390 px / 200 % |\n| F8 | The P6 gate and the primacy runbook | W7 | the instrument green, a11y/perf met, the owner's decision |\n\n## Enablers\n\n| ID | Enabler | Serves |\n|---|---|---|\n| E1 | `docs/evidence/walk-census.json` + `scripts/build-walk-coverage.py` + exemptions | F6, F8 |\n| E2 | The PKCE identity flow, the dev cookie and the game client `conveyor-game` (git-managed, Job, read-back) | F1 |\n| E3 | The schema-driven action sheet over `actions.describe` | F2, F3 |\n| E4 | The `WorldView` port and the canvas-2D adapter | F7 |\n| E8 | `crates/walk-world` \u2014 the `bevy_ecs` simulation core (entities, components, schedules) and its headless tests | F7 |\n| E9 | The transport bridge: the manifest, intents, receipts and SSE deltas at the wasm boundary | F2, F7 |\n| E10 | The replay and determinism harness, including the schedule-ambiguity test | F7, F8 |\n| E11 | The `FrameView` adapter contract shared by canvas-2D and WebGL2 | F7 |\n| E5 | The host dispatch, the router-level game-host gate and the `/walk` 308 \u2014 with their Rust tests | F1 |\n| E12 | The gitops host route: the cloudflared ingress, the `conveyor-public-vs` host and the deployment env | F1 |\n| E13 | The dedicated Keycloak client `conveyor-game` and the API `azp` allowlist | F1, F8 |\n| E6 | The Playwright harness and the scripted decision-task traces | F2\u2013F4, F8 |\n| E7 | The walk CI workflow, the Dockerfile copy and the static build | F1, F8 |\n\n## WSJF\n\nThe score is computed from four typed integer inputs; the score itself is never stored.\n\n| Epic | Business value | Time criticality | Risk reduction | Job size | Computed |\n|---|---:|---:|---:|---:|---:|\n| GEMBA-WALK second client | 8 | 5 | 8 | 13 | (8 + 5 + 8) / 13 = **1.6** |\n\nThe inputs are the ranking record. A change to any input re-ranks the epic; an LLM may draft the\nnarrative, never the numbers. The five build issues are ranked by the same four inputs when they\nare created; S1\u2013S3 are parallel and equal-sized by construction, S4 carries the gate.\n\n## PI objectives \u2014 inception PI\n\n| ID | Objective | Committed | Business value | Demo evidence |\n|---|---|---|---:|---|\n| PI-1 | The inception set is published and the project is in the live register | committed | 8 | document ids, contract id, register row |\n| PI-2 | The census and instrument reproduce 52 routes and 598 actions without a server | committed | 8 | `build-walk-coverage.py --check` |\n| PI-3 | The spike proves PKCE, SSE, schema forms and a deep link on the dev origin | committed | 13 | the spike record; ADR 0022 |\n| PI-4 | The foundation serves `https://game.nonagentic.ai/`, signs in through `conveyor-game`, and completes a Portfolio read + one write | committed | 13 | delivered 2026-11-27: live host matrix 14/14, the deployed `conveyor-e2e` sign-in, the foundation suite; engine fix #839 |\n| PI-5 | Read parity across the seven wings | committed | 8 | delivered 2026-11-27: S1\u2013S3 (#814/#877, #815/#874, #816/#880); the per-destination specs; 50/52 census rows registered, S4's 2 remain |\n| PI-6 | Write parity with headers, approval and refusals | committed | 13 | delivered 2026-11-27: the S1\u2013S3 contract tests and refusal assertions; the instrument green on their rows |\n| PI-7 | Retained V1 and the slice-dependent gates | uncommitted | 5 | the V1 specs and the gate audit |\n| PI-8 | P6: the instrument green, budgets met, primacy decided | uncommitted | 8 | the P6 runbook and the owner's decision |\n\nThe committed set is the inception and foundation minimum. The uncommitted set is pulled in stage\norder; no objective is dropped from the P6 gate.\n\n## Dependencies\n\n| Relation | Artefact | Why |\n|---|---|---|\n| blocked-by | #792 | the inception set must be published before G0 is claimed \u2014 delivered 2026-11-27 |\n| blocks | G0 (#813, delivered 2026-11-27) | the build unit's W0\u2013W2 |\n| blocks | S1\u2013S4 (#814\u2013#817), file-disjoint | the wings and the P6 gate |\n| related | #395 | the delivery contract the design gate reads |\n| related | #526 | the programme publish transport this project's artefacts use |\n| blocks | the gitops-production change | the client, host, tunnel ingress and deployment env (CR-WALK-001) |\n\n## Demo evidence\n\nThe system demo exhibits: the census reproducing the baseline; the instrument failing on an\nunreachable action and passing after the fix; the spike's PKCE redirect, SSE update, a read form, a\nwrite with `If-Match`, a destructive action refused without approval, and a deep link; the game\nhost's entry and boundary, the real `conveyor-game` sign-in, and the `/walk` 308; the\nfoundation's Portfolio read and one real write; one read and one write per wing; the retained V1\nroutes; the a11y and performance measurements; the P6 decision. No demo, no credit.\n\n## Inspect & adapt\n\nThe retro reads the five scripted decision-task times in both clients, the census's absent/\nunreachable counts, the spec pass rate, the accessibility findings and the performance budgets. A\nsystemic contract finding becomes a change request on both clients; a UX finding becomes a kata\ncandidate (T5), not a walk-only patch. A destination that cannot reach parity without backend\nsurface is a stop-and-escalate, never a backend addition.\n\n## Links\n\n- Plan: `docs/plans/GEMBA-WALK.md`\n- MSP: `04-msp-profile.md`\n- Architecture: `02-architecture-design.md`\n- Spec: `docs/design/GEMBA-WALK-SPEC.md` \u00a711\u2013\u00a713\n- ADR 0024: `docs/decisions/0024-gemba-walk-host-and-identity.md`\n- Change request: `08-change-request-001-host-and-identity.md`\n",
  "card_id": null,
  "category": "epic",
  "content_hash": "304a9c9774edbe3a5f758a688135a8fcb183bc50e287bd55ad9f318f22cd9693",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.520233Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-95b3-75ef-bafe-ff0dcd4aa20a",
  "kind": "document",
  "meta": {
    "category": "epic",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "epic",
      "claim_id": "output:01a220c0-5171-700f-ae4c-19f698453d77",
      "document_id": "01a220c0-5171-700f-ae4c-19f698453d77",
      "sha256": "304a9c9774edbe3a5f758a688135a8fcb183bc50e287bd55ad9f318f22cd9693"
    },
    "sha256": "304a9c9774edbe3a5f758a688135a8fcb183bc50e287bd55ad9f318f22cd9693",
    "size_bytes": 7882,
    "unit": "GEMBA-WALK"
  },
  "parent_document_id": null,
  "project_id": "01a21af4-f064-79b3-b302-7d9d81f9d072",
  "publish_requested_at": "2026-12-14T17:07:03.232154Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 7882,
  "status": "active",
  "title": "GEMBA-WALK \u2014 SAFe epic",
  "unit": "GEMBA-WALK",
  "updated_at": "2026-12-14T17:07:03.232154Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "---\ndocument: GEMBA-WALK/safe-epic\nversion: 2\nstatus: draft\nproject: GEMBA-WALK\ncategory: epic\nowner: programme-manager\nreviewer: SRO\nreview_date: 2026-12-03\n---\n\n# GEMBA-WALK \u2014 SAFe epic\n\n> **Amendment 2026-11-27 (CR-WALK-001, ADR 0024).** The client is served at\n> `https://game.nonagentic.ai/` with its own public client `conveyor-game`; F1, the enablers and\n> PI-4 are updated, and the identity is owned delivery work rather than an external redirect.\n\n## Epic\n\n**Hypothesis.** If the conveyor serves a second, contract-faithful client at `https://game.nonagentic.ai/` whose every\nread and write goes through the existing registry, then the programme can measure whether the\naction contract is UI-independent, and the owner can decide primacy on a frozen census and\nper-destination evidence instead of a mock.\n\n**Outcome.** The P6 gate: every \u00a710.5 destination and retained V1 route has a walk route and a\nPlaywright spec asserting empty, error, happy and one refusal or write; every action in the frozen\ncensus is reachable and schema-rendered; the named write flows round-trip with the correct headers;\nthe accessibility and performance budgets are met; the owner signs the primacy decision \u2014 or the\nwalk remains an alternative client.\n\n**Non-goals.** A second backend, decision store or read model; SSR; native mobile; chat, audio or\nvideo; customer care; a replacement for `/design/`; a public unauthenticated mode; pixel parity\nwith the mock; retiring `apps/web` before the gate; any new table, action, event or port.\n\n## Features\n\n| ID | Feature | Parts | Acceptance (the plan's `Verify:`) |\n|---|---|---|---|\n| F1 | The served game host and its boundary | W2a | `apps/walk` static build + the host matrix in `web.rs`/`web_hosts.rs` |\n| F2 | Read parity across the \u00a710.5 destinations | W3 | per-destination specs: loading, empty, partial, error, denied |\n| F3 | Write parity and the server's gates | W4 | contract test per write: envelope, `If-Match`, `Idempotency-Key`, approval, refusal |\n| F4 | Retained V1 surfaces | W5 | every retained route and its spec |\n| F5 | Slice-dependent surfaces mirror the owning slice | W6 | a gate flips live only when the owning slice does |\n| F6 | The frozen census and the parity instrument | W0 | `python3 scripts/build-walk-coverage.py --check` |\n| F7 | Seats, world and accessibility | W2\u2013W3 | keyboard-only spec; focus return; contrast; 390 px / 200 % |\n| F8 | The P6 gate and the primacy runbook | W7 | the instrument green, a11y/perf met, the owner's decision |\n\n## Enablers\n\n| ID | Enabler | Serves |\n|---|---|---|\n| E1 | `docs/evidence/walk-census.json` + `scripts/build-walk-coverage.py` + exemptions | F6, F8 |\n| E2 | The PKCE identity flow, the dev cookie and the game client `conveyor-game` (git-managed, Job, read-back) | F1 |\n| E3 | The schema-driven action sheet over `actions.describe` | F2, F3 |\n| E4 | The `WorldView` port and the canvas-2D adapter | F7 |\n| E8 | `crates/walk-world` \u2014 the `bevy_ecs` simulation core (entities, components, schedules) and its headless tests | F7 |\n| E9 | The transport bridge: the manifest, intents, receipts and SSE deltas at the wasm boundary | F2, F7 |\n| E10 | The replay and determinism harness, including the schedule-ambiguity test | F7, F8 |\n| E11 | The `FrameView` adapter contract shared by canvas-2D and WebGL2 | F7 |\n| E5 | The host dispatch, the router-level game-host gate and the `/walk` 308 \u2014 with their Rust tests | F1 |\n| E12 | The gitops host route: the cloudflared ingress, the `conveyor-public-vs` host and the deployment env | F1 |\n| E13 | The dedicated Keycloak client `conveyor-game` and the API `azp` allowlist | F1, F8 |\n| E6 | The Playwright harness and the scripted decision-task traces | F2\u2013F4, F8 |\n| E7 | The walk CI workflow, the Dockerfile copy and the static build | F1, F8 |\n\n## WSJF\n\nThe score is computed from four typed integer inputs; the score itself is never stored.\n\n| Epic | Business value | Time criticality | Risk reduction | Job size | Computed |\n|---|---:|---:|---:|---:|---:|\n| GEMBA-WALK second client | 8 | 5 | 8 | 13 | (8 + 5 + 8) / 13 = **1.6** |\n\nThe inputs are the ranking record. A change to any input re-ranks the epic; an LLM may draft the\nnarrative, never the numbers. The five build issues are ranked by the same four inputs when they\nare created; S1\u2013S3 are parallel and equal-sized by construction, S4 carries the gate.\n\n## PI objectives \u2014 inception PI\n\n| ID | Objective | Committed | Business value | Demo evidence |\n|---|---|---|---:|---|\n| PI-1 | The inception set is published and the project is in the live register | committed | 8 | document ids, contract id, register row |\n| PI-2 | The census and instrument reproduce 52 routes and 598 actions without a server | committed | 8 | `build-walk-coverage.py --check` |\n| PI-3 | The spike proves PKCE, SSE, schema forms and a deep link on the dev origin | committed | 13 | the spike record; ADR 0022 |\n| PI-4 | The foundation serves `https://game.nonagentic.ai/`, signs in through `conveyor-game`, and completes a Portfolio read + one write | committed | 13 | delivered 2026-11-27: live host matrix 14/14, the deployed `conveyor-e2e` sign-in, the foundation suite; engine fix #839 |\n| PI-5 | Read parity across the seven wings | committed | 8 | delivered 2026-11-27: S1\u2013S3 (#814/#877, #815/#874, #816/#880); the per-destination specs; 50/52 census rows registered, S4's 2 remain |\n| PI-6 | Write parity with headers, approval and refusals | committed | 13 | delivered 2026-11-27: the S1\u2013S3 contract tests and refusal assertions; the instrument green on their rows |\n| PI-7 | Retained V1 and the slice-dependent gates | uncommitted | 5 | the V1 specs and the gate audit |\n| PI-8 | P6: the instrument green, budgets met, primacy decided | uncommitted | 8 | the P6 runbook and the owner's decision |\n\nThe committed set is the inception and foundation minimum. The uncommitted set is pulled in stage\norder; no objective is dropped from the P6 gate.\n\n## Dependencies\n\n| Relation | Artefact | Why |\n|---|---|---|\n| blocked-by | #792 | the inception set must be published before G0 is claimed \u2014 delivered 2026-11-27 |\n| blocks | G0 (#813, delivered 2026-11-27) | the build unit's W0\u2013W2 |\n| blocks | S1\u2013S4 (#814\u2013#817), file-disjoint | the wings and the P6 gate |\n| related | #395 | the delivery contract the design gate reads |\n| related | #526 | the programme publish transport this project's artefacts use |\n| blocks | the gitops-production change | the client, host, tunnel ingress and deployment env (CR-WALK-001) |\n\n## Demo evidence\n\nThe system demo exhibits: the census reproducing the baseline; the instrument failing on an\nunreachable action and passing after the fix; the spike's PKCE redirect, SSE update, a read form, a\nwrite with `If-Match`, a destructive action refused without approval, and a deep link; the game\nhost's entry and boundary, the real `conveyor-game` sign-in, and the `/walk` 308; the\nfoundation's Portfolio read and one real write; one read and one write per wing; the retained V1\nroutes; the a11y and performance measurements; the P6 decision. No demo, no credit.\n\n## Inspect & adapt\n\nThe retro reads the five scripted decision-task times in both clients, the census's absent/\nunreachable counts, the spec pass rate, the accessibility findings and the performance budgets. A\nsystemic contract finding becomes a change request on both clients; a UX finding becomes a kata\ncandidate (T5), not a walk-only patch. A destination that cannot reach parity without backend\nsurface is a stop-and-escalate, never a backend addition.\n\n## Links\n\n- Plan: `docs/plans/GEMBA-WALK.md`\n- MSP: `04-msp-profile.md`\n- Architecture: `02-architecture-design.md`\n- Spec: `docs/design/GEMBA-WALK-SPEC.md` \u00a711\u2013\u00a713\n- ADR 0024: `docs/decisions/0024-gemba-walk-host-and-identity.md`\n- Change request: `08-change-request-001-host-and-identity.md`\n",
  "card_id": null,
  "category": "epic",
  "content_hash": "304a9c9774edbe3a5f758a688135a8fcb183bc50e287bd55ad9f318f22cd9693",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.520233Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-95b3-75ef-bafe-ff0dcd4aa20a",
  "kind": "document",
  "meta": {
    "category": "epic",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "epic",
      "claim_id": "output:01a220c0-5171-700f-ae4c-19f698453d77",
      "document_id": "01a220c0-5171-700f-ae4c-19f698453d77",
      "sha256": "304a9c9774edbe3a5f758a688135a8fcb183bc50e287bd55ad9f318f22cd9693"
    },
    "sha256": "304a9c9774edbe3a5f758a688135a8fcb183bc50e287bd55ad9f318f22cd9693",
    "size_bytes": 7882,
    "unit": "GEMBA-WALK"
  },
  "parent_document_id": null,
  "project_id": "01a21af4-f064-79b3-b302-7d9d81f9d072",
  "publish_requested_at": "2026-12-14T17:07:03.232154Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 7882,
  "status": "active",
  "title": "GEMBA-WALK \u2014 SAFe epic",
  "unit": "GEMBA-WALK",
  "updated_at": "2026-12-14T17:07:03.232154Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Inspect and Adapt \u2014 conveyor buildout, tranche 3\n\nThe tranche-3 retro: what went well, what did not, the lessons recorded on the retro cadence,\nthe actions they produce and the kata candidates they raise.\n\n## What went well\n\n- The three registers are operated, not merely modelled: fourteen risks with owners and review\n  dates, fifty-seven ADR rows seeded through the decisions actions, and B1\u2013B7 baselined with\n  B1/B2/B4/B5/B6 active under approved changes.\n- The clean-build discipline produced a trustworthy binary and lock at `9ac63b41` (548 actions,\n  579 operations, `--check-lock` OK) after the shared target had polluted an earlier build.\n- The delegated rule path worked on every programme gate it was used on: PI plan, tranche\n  review, change approvals, all recorded `rule` with a published `via.delegation_ref`.\n\n## What did not\n\n- The promotion journal lost its last row when a trim by line count ignored a header object; the\n  `--check` grammar caught it, but only after the fact.\n- The first lock was generated from a binary built against a stale shared target and had to be\n  regenerated from a clean build.\n- A benefit baseline edit resets the profile to `draft`; activation is a second recorded write,\n  which cost an extra version on every profile.\n- The schema-drift kata cannot open: a destination 422 has no eval/benchmark instrument, and T5\n  refuses an unmeasurable kata.\n\n## Lessons\n\n- **k1.** A clean build before a lock regeneration is the only trustworthy verdict.\n- **k2.** The promotion journal must be validated after every append.\n- **k3.** A delegation document's owner project is part of its contract; the guard must accept\n  every owner the delegation actually uses.\n- **k4.** A measurement change resets a benefit profile to draft; activation is its own write.\n- **k5.** A defect with no instrument cannot open a kata; re-anchor rather than fabricate.\n\n## Actions\n\n- `v1-w4a-5` proceeds as a deliberate slice (timeout from `timeout_secs`, pending + resume_token,\n  a status tool).\n- `promote-record.py` gains `decisions.create`/`decisions.transition` replay before the\n  deploy-bound promotion.\n- The three programme screens (Risk, Decisions, Benefits evaluation) and the per-project factory\n  cards follow in tranche 4.\n\n## Kata candidates\n\nThe schema-drift kata is a candidate under T5, contingent on the contract-test instrument class.\nNo kata row is opened until that instrument exists; the finding is re-anchored to T5 and stays\nopen.\n\n## Links\n\n- Retro cadence: `01a20281-09ba-709a-b61e-51a22f2ed172` (closed; lessons k1\u2013k5 on the record).\n- Refinement cadence: `01a20280-d52b-7791-a9b1-ebc2a10b5c3d`.\n",
  "card_id": null,
  "category": "inspect-adapt",
  "content_hash": "886f74f06a74d940f1f14344c652cacad8321dcb56cc5979645009474d3b460e",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.863662Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-971f-71f3-9368-7457c409d0d1",
  "kind": "document",
  "meta": {
    "category": "inspect-adapt",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "inspect-adapt",
      "claim_id": "output:01a2220d-8452-7209-8fc0-edb6e872fa7e",
      "document_id": "01a2220d-8452-7209-8fc0-edb6e872fa7e",
      "sha256": "886f74f06a74d940f1f14344c652cacad8321dcb56cc5979645009474d3b460e"
    },
    "sha256": "886f74f06a74d940f1f14344c652cacad8321dcb56cc5979645009474d3b460e",
    "size_bytes": 2654,
    "unit": "tranche-3"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T17:07:03.385868Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2654,
  "status": "active",
  "title": "Inspect and Adapt \u2014 conveyor buildout, tranche 3",
  "unit": "tranche-3",
  "updated_at": "2026-12-14T17:07:03.385868Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Inspect and Adapt \u2014 conveyor buildout, tranche 3\n\nThe tranche-3 retro: what went well, what did not, the lessons recorded on the retro cadence,\nthe actions they produce and the kata candidates they raise.\n\n## What went well\n\n- The three registers are operated, not merely modelled: fourteen risks with owners and review\n  dates, fifty-seven ADR rows seeded through the decisions actions, and B1\u2013B7 baselined with\n  B1/B2/B4/B5/B6 active under approved changes.\n- The clean-build discipline produced a trustworthy binary and lock at `9ac63b41` (548 actions,\n  579 operations, `--check-lock` OK) after the shared target had polluted an earlier build.\n- The delegated rule path worked on every programme gate it was used on: PI plan, tranche\n  review, change approvals, all recorded `rule` with a published `via.delegation_ref`.\n\n## What did not\n\n- The promotion journal lost its last row when a trim by line count ignored a header object; the\n  `--check` grammar caught it, but only after the fact.\n- The first lock was generated from a binary built against a stale shared target and had to be\n  regenerated from a clean build.\n- A benefit baseline edit resets the profile to `draft`; activation is a second recorded write,\n  which cost an extra version on every profile.\n- The schema-drift kata cannot open: a destination 422 has no eval/benchmark instrument, and T5\n  refuses an unmeasurable kata.\n\n## Lessons\n\n- **k1.** A clean build before a lock regeneration is the only trustworthy verdict.\n- **k2.** The promotion journal must be validated after every append.\n- **k3.** A delegation document's owner project is part of its contract; the guard must accept\n  every owner the delegation actually uses.\n- **k4.** A measurement change resets a benefit profile to draft; activation is its own write.\n- **k5.** A defect with no instrument cannot open a kata; re-anchor rather than fabricate.\n\n## Actions\n\n- `v1-w4a-5` proceeds as a deliberate slice (timeout from `timeout_secs`, pending + resume_token,\n  a status tool).\n- `promote-record.py` gains `decisions.create`/`decisions.transition` replay before the\n  deploy-bound promotion.\n- The three programme screens (Risk, Decisions, Benefits evaluation) and the per-project factory\n  cards follow in tranche 4.\n\n## Kata candidates\n\nThe schema-drift kata is a candidate under T5, contingent on the contract-test instrument class.\nNo kata row is opened until that instrument exists; the finding is re-anchored to T5 and stays\nopen.\n\n## Links\n\n- Retro cadence: `01a20281-09ba-709a-b61e-51a22f2ed172` (closed; lessons k1\u2013k5 on the record).\n- Refinement cadence: `01a20280-d52b-7791-a9b1-ebc2a10b5c3d`.\n",
  "card_id": null,
  "category": "inspect-adapt",
  "content_hash": "886f74f06a74d940f1f14344c652cacad8321dcb56cc5979645009474d3b460e",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.863662Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-971f-71f3-9368-7457c409d0d1",
  "kind": "document",
  "meta": {
    "category": "inspect-adapt",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "inspect-adapt",
      "claim_id": "output:01a2220d-8452-7209-8fc0-edb6e872fa7e",
      "document_id": "01a2220d-8452-7209-8fc0-edb6e872fa7e",
      "sha256": "886f74f06a74d940f1f14344c652cacad8321dcb56cc5979645009474d3b460e"
    },
    "sha256": "886f74f06a74d940f1f14344c652cacad8321dcb56cc5979645009474d3b460e",
    "size_bytes": 2654,
    "unit": "tranche-3"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T17:07:03.385868Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2654,
  "status": "active",
  "title": "Inspect and Adapt \u2014 conveyor buildout, tranche 3",
  "unit": "tranche-3",
  "updated_at": "2026-12-14T17:07:03.385868Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "---\ndocument: GEMBA-WALK/governance-and-evidence\nversion: 2\nstatus: draft\nproject: GEMBA-WALK\ncategory: project-wbs\nphase: E\u2013G\nplateau: HLD + capability\nowner: programme-manager\nreviewer: SRO\nreview_date: 2026-12-03\n---\n\n# GEMBA-WALK \u2014 WBS, baseline, registers, change control and evidence\n\n> **Amendment 2026-11-27 (CR-WALK-001, ADR 0024).** W2 is split into W2a (serving and identity),\n> W2b (the client) and W2c (tests and CI); W0 is amended to host-rooted `walk` paths. R-WALK-4 is\n> closed, R-WALK-6..9 are added, and the identity is owned delivery work.\n\n## Work packages\n\n| ID | Work package | Stage | Owner | Acceptance (the plan's `Verify:`) | Status |\n|---|---|---|---|---|---|\n| W0 | Governance, census and parity instrument (host-rooted `walk` paths re-frozen at `01544010f`) | P0 | programme-manager | `python3 scripts/build-walk-coverage.py --check` | done 2026-11-27 (#813) |\n| W1 | Renderer spike: auth, SSE, schema forms, deep link, canvas-2D vs WebGL2; ADR 0023 | P0 | programme-architect | `docs/evidence/walk-spike.md`; ADR 0023 | done 2026-11-27 (run 45953201576) |\n| W1a | `crates/walk-world`: entities, components, resources, schedules, projection (\u00a71\u2013\u00a79 of the ECS design) | P1 | delivery (G0) | the headless tests in `walk-world` | done 2026-11-27 (#813) |\n| W1b | The command path and the wasm boundary: manifest, intents, receipts, deltas (\u00a78, \u00a711) | P1 | delivery (G0) | refusal + same-frame ordering tests | done 2026-11-27 (#813) |\n| W1c | The replay/determinism harness and the ambiguity test (\u00a710, \u00a714) | P1 | delivery (G0) | `replay_is_deterministic`, `no_schedule_ambiguity` | done 2026-11-27 (#813) |\n| W1d | The `FrameView` adapter and the canvas-2D renderer (\u00a713) | P1 | delivery (G0) | the world Playwright spec | done 2026-11-27 (#813); the browser golden spec is in the walk workflow |\n| W2a | Serving and identity: the host dispatch, the router-level game-host gate, `/config.json` per host, the `/walk` 308, the `azp` allowlist, the Keycloak client and its read-back | P1 | delivery (G0) | the Rust host matrix; the admin-API read-back | done 2026-11-27 (#813; live matrix 14/14) |\n| W2b | The client: auth, API, forms, router, shell, world entrance, Portfolio read + create/update | P1 | delivery (G0) | `node --test`; `tsc`; the foundation Playwright spec | done 2026-11-27 (#813) |\n| W2c | Tests and CI: the walk workflow, the deployed OIDC spec, the Dockerfile/wasm build, the census re-key | P1 | delivery (G0) | the walk workflow green; the deployed sign-in | done 2026-11-27 (#813; engine fix #839) |\n| W3 | Read parity across the seven wings | P2 | S1\u2013S3 | per-destination specs | done 2026-11-27 (#814/#877, #815/#874, #816/#880) |\n| W4 | Write parity and gates | P3 | S1\u2013S3 | contract tests per write | done 2026-11-27 (#814/#877, #815/#874, #816/#880) |\n| W5 | Retained V1 surfaces | P4 | S4 | every retained route and spec | planned |\n| W6 | Slice-dependent surfaces and gate audit | P5 | S4 | the gate audit matches `apps/web` | planned |\n| W7 | P6 parity gate and the primacy runbook | P6 | programme-manager + owner | instrument green; a11y/perf; the owner's decision | planned |\n| W8 | Hardening and the closure evidence | P6 | delivery (S4) | the closure review | planned |\n\nThe WBS is the build order; the issue split is by file ownership: G0 = W0\u2013W2 (with W2a\u2013W2c),\nS1\u2013S3 = W3\u2013W4 by wing, S4 = W5\u2013W8. The five build issues are created only after the inception set is published\n(#792); the split is the written exception approved for this plan.\n\n## Acceptance\n\nA work package is accepted by its named instrument, never by prose: the WBS row's Acceptance\ncolumn is the plan's `Verify:` and the evidence is the instrument's output at the delivery head.\nA row whose instrument fails is not accepted; a row whose evidence is a document is read back\nthrough the engine.\n\n## Status\n\n| Work package | State | Evidence |\n|---|---|---|\n| W0\u2013W2 | done 2026-11-27 | #813; the G0 evidence table above |\n| W3\u2013W4 | done 2026-11-27 | #814/#877, #815/#874, #816/#880; the W3/W4 evidence table above |\n| W5\u2013W8 | planned | S4 (#817) |\n\n## Baseline\n\n| Field | Value |\n|---|---|\n| Scope | the 52 `apps/web` route patterns, the 43 screens, the 46 specs and the 598 actions frozen in the 2026-11-27 census; the seven wings; the retained V1 surfaces; the game-host dispatch and boundary; the instrument; the P6 gate |\n| Schedule | stage order and gates, not calendar dates: P0 (census, spike, ADR 0022) \u2192 P1 (foundation + Portfolio) \u2192 P2 (reads) \u2192 P3 (writes) \u2192 P4 (V1) \u2192 P5 (slice-dependent) \u2192 P6 (gate). Each stage starts only when the previous gate is green. |\n| Cost | five build issues (G0 + S1\u2013S4) plus the inception issue #792; one static tree, one browser suite, one instrument, one public Keycloak client and one host route. No new runtime or service cost. No token-spend KPI (owner decision 2026-11-25). |\n| Approval | this baseline is approved with the inception set; a scope change is a change request (\u00a7Change control), never a silent edit |\n\nThe baseline is re-measured only by a signed commit that states what changed; the census is the\nfrozen comparator, not a live manifest.\n\n## Project registers\n\n### Risks\n\n| ID | Risk | Owner | Appetite | Mitigation | Review |\n|---|---|---|---|---|---|\n| R-WALK-1 | parity theatre: a client that looks finished while destinations/actions are omitted | programme architect | low | census + instrument + per-destination specs; no credit without a spec | each stage gate |\n| R-WALK-2 | two clients drift; a contract change lands in one | programme architect | medium | one census; behavioural trace parity; a contract test per write | every contract change |\n| R-WALK-3 | the engine misses bundle/startup/accessibility budgets | platform lead | low | canvas baseline; the P0 spike; ADR 0022 | P0 |\n| R-WALK-4 | **closed 2026-11-27** \u2014 the OIDC client is delivered (`conveyor-game`), not external | owner/ops | \u2014 | CR-WALK-001; the admin-API read-back | closed |\n| R-WALK-6 | the game host leaks an operator surface (`/mcp`, `/design`, the operator index) | programme architect | low | a router-level host gate, a host-aware dispatch, `app()` matrix tests, live 404 probes | G0 and every serving change |\n| R-WALK-7 | the `azp` allowlist widens the replay guard, or the game id is defaulted from the audience | platform lead | low | exactly two first-party ids; an explicit optional field; acceptance and rejection tests | every auth change |\n| R-WALK-8 | the Keycloak client drifts or the manual Job is skipped | platform lead | low | a git-managed rep with a create-or-refuse preflight; the admin-API read-back | G0 |\n| R-WALK-9 | DNS, tunnel or VirtualService lag after the merge | platform lead | medium | Flux applied-revision and object read-back; dns-ensure; `getent`/`curl` | G0 |\n| R-WALK-5 | no local Rust builds slow the wasm loop | platform lead | medium | GitHub preflight for the compile verdict; the baseline needs no Rust | each build issue |\n\n### Issues\n\n| ID | Issue | Raised | Owner | Status |\n|---|---|---|---|---|\n| I-WALK-1 | the inception set is not live until #792 publishes it | 2026-11-26 | programme-manager | closed \u2014 published 2026-11-27 (#792) |\n| I-WALK-2 | `/walk/*` deep links currently render the operator app | 2026-11-26 | delivery (G0) | closed \u2014 the 308 serves the game host (#813 W2a) |\n| I-WALK-3 | no walk route, app or spec exists | 2026-11-26 | delivery (G0) | closed \u2014 the client and its suite exist (#813 W2b/W2c) |\n\n### Assumptions\n\n| ID | Assumption | Validation |\n|---|---|---|\n| A-WALK-1 | the action registry and `actions.describe` are the sole authority for reachability | census + instrument at P0 |\n| A-WALK-2 | the same image and service can serve a second host and the walk tree at its root | met 2026-11-27: the host matrix in W2a, 14/14 live |\n| A-WALK-3 | the git-managed realm patch can create `conveyor-game` idempotently, and the API can accept two first-party `azp` values | met 2026-11-27: the realm Job's second run read the client back and passed; the auth tests are green |\n| A-WALK-4 | the Playwright harness can time the same scripted task in both clients | the P0 spike's trace |\n\n### Dependencies\n\n| ID | Dependency | Type | Owner | Status |\n|---|---|---|---|---|\n| D-WALK-1 | #792 inception publication | blocked-by (build) | programme-manager | delivered 2026-11-27 |\n| D-WALK-2 | the game client and host (`conveyor-game`, `game.nonagentic.ai`) | blocked-by (delivery) | platform lead | delivered in this unit (CR-WALK-001) |\n| D-WALK-6 | the gitops-production change: the realm patch, the tunnel ingress, the VirtualService host and the deployment env | related (delivery) | platform lead | closed \u2014 the PR merged and the realm Job ran (2026-11-27) |\n| D-WALK-3 | #395 the live delivery contract for the design gate | related | programme-architect | open |\n| D-WALK-4 | #526 the programme publish transport | related | programme-manager | open |\n| D-WALK-5 | slice-dependent surfaces (T13\u2013T15, T19, T7, T9, T17) | related (W6 audit) | the owning slices | planned |\n\n### Benefits\n\n| ID | Benefit | Profile | Baseline | Status |\n|---|---|---|---|---|\n| B-WALK-1 | faster, contract-faithful governance tasks in the operator surface | `04-msp-profile.md` \u00a72; live profile B8 `01a21af9-cfcd-73ab-8eff-39cab33f7525` (read back 2026-11-27) | `value: null` \u2014 unmeasured until the P6 post-measurement; never zero | draft |\n\n### Changes\n\n| ID | Change | Decision | Date |\n|---|---|---|---|\n| C-WALK-1 | GEMBA-WALK admitted to the programme as a cross-cutting unit under tranche 0 | ADR 0021 accepted; this inception (#792) | 2026-11-26 |\n| C-WALK-2 | the five-issue build split approved as the written exception | ADR 0021 consequences; plan \u00a78 | 2026-11-26 |\n| C-WALK-3 | the game host and its own public client replace the `/walk/` sub-site and the deferred sign-in | CR-WALK-001; ADR 0024; delegated Board decision | 2026-11-27 |\n\n## Change control\n\nA change to scope, baseline, the census or the architecture goes through the `change-control`\ntemplate: the request, its impact (scope/schedule/cost/benefit/risk), the affected contract and the\ndecision. A re-baseline is a signed commit stating what changed. A deviation from the architecture\n(a second backend, a fixture, a canvas-only work surface, a seat that grants authority) is a change\nrequest; a silent fork is refused. A change after the SoAW approval is a new contract version and\nre-opens the gate.\n\n## Evidence plan\n\n| Issue | Stage | Evidence (one row per scenario) | Record |\n|---|---|---|---|\n| #792 | inception | document ids and hash-equal bodies; `contracts_get`; the 10 artefact rows; the benefit profile; the re-audit | this issue's `Evidence at completion` |\n| G0 (`#813`) | P0\u2013P1 | the census reproduction (52/598); the instrument's four failure modes; the spike record; ADR 0022/0023/0024; the host matrix; the client read-back; the foundation Playwright spec; the deployed OIDC sign-in | recorded 2026-11-27 \u2014 see the evidence rows below |\n| S1\u2013S3 (#814/#877, #815/#874, #816/#880) | P2\u2013P3 | per-destination specs (empty/error/happy/refusal/write); the contract tests; the instrument's rows | recorded 2026-11-27 \u2014 see the wing evidence below |\n| S4 (to create) | P4\u2013P6 | all 52 routes; the gate audit; the a11y/perf measurements; the P6 runbook; the owner's decision | the PR body + the closure review |\n\n### G0 evidence, recorded 2026-11-27\n\n| Row | Result | Source |\n|---|---|---|\n| Deployed image | `sha-5a7d02d` = digest `sha256:fbdfb090\u2026`; Flux `ImagePolicy conveyor` applied; pods Ready | #813 and #839 close-outs |\n| Host matrix (live) | 14/14: game `/` and `/portfolio` 200, `/config.json` `conveyor-game`, missing asset 404, `/mcp` 404, `/design/*` 404; operator unchanged, `/walk/portfolio` 308 with the query; game legacy `/walk` 308 | `bash /tmp/game-live-matrix.sh` (recorded on #813) |\n| Deployed identity | real `conveyor-e2e` sign-in on `https://game.nonagentic.ai/`; `/api/me` 200; Today rendered | the deployed OIDC setup, passing on #813 |\n| Engine | `#world-canvas` `data-engine=\"ecs\"` after #839/#840; the suite now demands `ecs` | #839 close-out, live digest `sha256:fbdfb090\u2026` |\n| Keycloak | client `conveyor-game` created, its second Job run's preflight passed; redirects, web origins, PKCE and the audience mapper read back | #813 close-out |\n\n### W3/W4 evidence, recorded 2026-11-27\n\n| Wing | Delivery | Specs (the recorded proof) | Instrument |\n|---|---|---|---|\n| S1 \u2014 Portfolio & plan + Organisation | #814 / PR #877, head `873b016fc`, merge `30b769b28`; deployed digest `0d4815eb\u2026` | `e2e/portfolio/portfolio.spec.ts` and `e2e/portfolio-organisation/*.spec.ts` (12): programme, plan, validation, execution, decisions, runs, meetings, organisation, jobs, agents, tools, project-types | 15/15 census rows registered; the walk workflow green at the merge head |\n| S2 \u2014 Procedures & authoring + Govern & design | #815 / PR #874, head `2db1bf76f`, merge `e6f4c3ac9` | `e2e/procedures-governance/*.spec.ts` (9): procedures, processes, process-map, authoring, adm, architecture, requirements, models, copilot | 13/13 census rows registered; the walk workflow green at the merge head |\n| S3 \u2014 Knowledge + Measure & improve + Operations + Utilities | #816 / PR #880, head `c21deb4be`, merge `a92565410` | `e2e/measure-operations-utilities/*.spec.ts` (12): knowledge, improve, evals, benchmarks, usage, prompt-audit, metering, operations, search, platform, settings, approvals | 19/19 census rows registered; the committed record reads 50/52, the 2 absent are S4's |\n\nThe live-record read-backs this unit performed are in the register (`03-artifact-register.md`) and\non #847.\n\nA live or end-to-end part is accepted only by a fresh verifier (`validator-deep`/`aa-pr-auditor`),\nnever by the builder. The evidence table names the command and the SHA; a claim without a record is\nabsent.\n\n## Closure review\n\nThe project closes only on the P6 gate, not on \"the UI looks finished\": the instrument green with\nno open exemption; every destination `verified`; the named flows round-trip; a11y and performance\nmet; the owner's primacy decision recorded (or the walk recorded as an alternative client); the\ndelivery contract's compliance review at one level; the benefit profile's post-measurement recorded\nor `unmeasured`. A closed project updates the slice's coverage row and the programme register; a\nretirement of `apps/web` is a separate, later decision.\n\n## Links\n\n- Brief: `00-project-brief.md`\n- Architecture: `02-architecture-design.md`\n- MSP: `04-msp-profile.md`\n- SAFe: `05-safe-epic.md`\n- SoAW: `06-statement-of-architecture-work.md`\n- Plan: `docs/plans/GEMBA-WALK.md` \u00a77\u2013\u00a78, \u00a711\n- ADR 0024: `docs/decisions/0024-gemba-walk-host-and-identity.md`\n- Change request: `08-change-request-001-host-and-identity.md`\n- Templates: `seed/output-standard.json` (`project-wbs`, `project-baseline`, `project-registers`, `change-control`, `evidence`, `closure-review`)\n",
  "card_id": null,
  "category": "project-wbs",
  "content_hash": "d396a46870747f01609dac7d307b526e45b9491ce82596c12f182a135fc4b0a8",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.397031Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-953d-7517-b610-f522dc1ae61f",
  "kind": "document",
  "meta": {
    "category": "project-wbs",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "project-wbs",
      "claim_id": "output:01a21f03-ba3e-75b4-9e73-aaaecdb6f636",
      "document_id": "01a21f03-ba3e-75b4-9e73-aaaecdb6f636",
      "sha256": "d396a46870747f01609dac7d307b526e45b9491ce82596c12f182a135fc4b0a8"
    },
    "sha256": "d396a46870747f01609dac7d307b526e45b9491ce82596c12f182a135fc4b0a8",
    "size_bytes": 15000,
    "unit": "GEMBA-WALK"
  },
  "parent_document_id": null,
  "project_id": "01a21af4-f064-79b3-b302-7d9d81f9d072",
  "publish_requested_at": "2026-12-14T17:07:02.867214Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 15000,
  "status": "active",
  "title": "GEMBA-WALK \u2014 Project WBS",
  "unit": "GEMBA-WALK",
  "updated_at": "2026-12-14T17:07:02.867214Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "---\ndocument: GEMBA-WALK/governance-and-evidence\nversion: 2\nstatus: draft\nproject: GEMBA-WALK\ncategory: project-wbs\nphase: E\u2013G\nplateau: HLD + capability\nowner: programme-manager\nreviewer: SRO\nreview_date: 2026-12-03\n---\n\n# GEMBA-WALK \u2014 WBS, baseline, registers, change control and evidence\n\n> **Amendment 2026-11-27 (CR-WALK-001, ADR 0024).** W2 is split into W2a (serving and identity),\n> W2b (the client) and W2c (tests and CI); W0 is amended to host-rooted `walk` paths. R-WALK-4 is\n> closed, R-WALK-6..9 are added, and the identity is owned delivery work.\n\n## Work packages\n\n| ID | Work package | Stage | Owner | Acceptance (the plan's `Verify:`) | Status |\n|---|---|---|---|---|---|\n| W0 | Governance, census and parity instrument (host-rooted `walk` paths re-frozen at `01544010f`) | P0 | programme-manager | `python3 scripts/build-walk-coverage.py --check` | done 2026-11-27 (#813) |\n| W1 | Renderer spike: auth, SSE, schema forms, deep link, canvas-2D vs WebGL2; ADR 0023 | P0 | programme-architect | `docs/evidence/walk-spike.md`; ADR 0023 | done 2026-11-27 (run 45953201576) |\n| W1a | `crates/walk-world`: entities, components, resources, schedules, projection (\u00a71\u2013\u00a79 of the ECS design) | P1 | delivery (G0) | the headless tests in `walk-world` | done 2026-11-27 (#813) |\n| W1b | The command path and the wasm boundary: manifest, intents, receipts, deltas (\u00a78, \u00a711) | P1 | delivery (G0) | refusal + same-frame ordering tests | done 2026-11-27 (#813) |\n| W1c | The replay/determinism harness and the ambiguity test (\u00a710, \u00a714) | P1 | delivery (G0) | `replay_is_deterministic`, `no_schedule_ambiguity` | done 2026-11-27 (#813) |\n| W1d | The `FrameView` adapter and the canvas-2D renderer (\u00a713) | P1 | delivery (G0) | the world Playwright spec | done 2026-11-27 (#813); the browser golden spec is in the walk workflow |\n| W2a | Serving and identity: the host dispatch, the router-level game-host gate, `/config.json` per host, the `/walk` 308, the `azp` allowlist, the Keycloak client and its read-back | P1 | delivery (G0) | the Rust host matrix; the admin-API read-back | done 2026-11-27 (#813; live matrix 14/14) |\n| W2b | The client: auth, API, forms, router, shell, world entrance, Portfolio read + create/update | P1 | delivery (G0) | `node --test`; `tsc`; the foundation Playwright spec | done 2026-11-27 (#813) |\n| W2c | Tests and CI: the walk workflow, the deployed OIDC spec, the Dockerfile/wasm build, the census re-key | P1 | delivery (G0) | the walk workflow green; the deployed sign-in | done 2026-11-27 (#813; engine fix #839) |\n| W3 | Read parity across the seven wings | P2 | S1\u2013S3 | per-destination specs | done 2026-11-27 (#814/#877, #815/#874, #816/#880) |\n| W4 | Write parity and gates | P3 | S1\u2013S3 | contract tests per write | done 2026-11-27 (#814/#877, #815/#874, #816/#880) |\n| W5 | Retained V1 surfaces | P4 | S4 | every retained route and spec | planned |\n| W6 | Slice-dependent surfaces and gate audit | P5 | S4 | the gate audit matches `apps/web` | planned |\n| W7 | P6 parity gate and the primacy runbook | P6 | programme-manager + owner | instrument green; a11y/perf; the owner's decision | planned |\n| W8 | Hardening and the closure evidence | P6 | delivery (S4) | the closure review | planned |\n\nThe WBS is the build order; the issue split is by file ownership: G0 = W0\u2013W2 (with W2a\u2013W2c),\nS1\u2013S3 = W3\u2013W4 by wing, S4 = W5\u2013W8. The five build issues are created only after the inception set is published\n(#792); the split is the written exception approved for this plan.\n\n## Acceptance\n\nA work package is accepted by its named instrument, never by prose: the WBS row's Acceptance\ncolumn is the plan's `Verify:` and the evidence is the instrument's output at the delivery head.\nA row whose instrument fails is not accepted; a row whose evidence is a document is read back\nthrough the engine.\n\n## Status\n\n| Work package | State | Evidence |\n|---|---|---|\n| W0\u2013W2 | done 2026-11-27 | #813; the G0 evidence table above |\n| W3\u2013W4 | done 2026-11-27 | #814/#877, #815/#874, #816/#880; the W3/W4 evidence table above |\n| W5\u2013W8 | planned | S4 (#817) |\n\n## Baseline\n\n| Field | Value |\n|---|---|\n| Scope | the 52 `apps/web` route patterns, the 43 screens, the 46 specs and the 598 actions frozen in the 2026-11-27 census; the seven wings; the retained V1 surfaces; the game-host dispatch and boundary; the instrument; the P6 gate |\n| Schedule | stage order and gates, not calendar dates: P0 (census, spike, ADR 0022) \u2192 P1 (foundation + Portfolio) \u2192 P2 (reads) \u2192 P3 (writes) \u2192 P4 (V1) \u2192 P5 (slice-dependent) \u2192 P6 (gate). Each stage starts only when the previous gate is green. |\n| Cost | five build issues (G0 + S1\u2013S4) plus the inception issue #792; one static tree, one browser suite, one instrument, one public Keycloak client and one host route. No new runtime or service cost. No token-spend KPI (owner decision 2026-11-25). |\n| Approval | this baseline is approved with the inception set; a scope change is a change request (\u00a7Change control), never a silent edit |\n\nThe baseline is re-measured only by a signed commit that states what changed; the census is the\nfrozen comparator, not a live manifest.\n\n## Project registers\n\n### Risks\n\n| ID | Risk | Owner | Appetite | Mitigation | Review |\n|---|---|---|---|---|---|\n| R-WALK-1 | parity theatre: a client that looks finished while destinations/actions are omitted | programme architect | low | census + instrument + per-destination specs; no credit without a spec | each stage gate |\n| R-WALK-2 | two clients drift; a contract change lands in one | programme architect | medium | one census; behavioural trace parity; a contract test per write | every contract change |\n| R-WALK-3 | the engine misses bundle/startup/accessibility budgets | platform lead | low | canvas baseline; the P0 spike; ADR 0022 | P0 |\n| R-WALK-4 | **closed 2026-11-27** \u2014 the OIDC client is delivered (`conveyor-game`), not external | owner/ops | \u2014 | CR-WALK-001; the admin-API read-back | closed |\n| R-WALK-6 | the game host leaks an operator surface (`/mcp`, `/design`, the operator index) | programme architect | low | a router-level host gate, a host-aware dispatch, `app()` matrix tests, live 404 probes | G0 and every serving change |\n| R-WALK-7 | the `azp` allowlist widens the replay guard, or the game id is defaulted from the audience | platform lead | low | exactly two first-party ids; an explicit optional field; acceptance and rejection tests | every auth change |\n| R-WALK-8 | the Keycloak client drifts or the manual Job is skipped | platform lead | low | a git-managed rep with a create-or-refuse preflight; the admin-API read-back | G0 |\n| R-WALK-9 | DNS, tunnel or VirtualService lag after the merge | platform lead | medium | Flux applied-revision and object read-back; dns-ensure; `getent`/`curl` | G0 |\n| R-WALK-5 | no local Rust builds slow the wasm loop | platform lead | medium | GitHub preflight for the compile verdict; the baseline needs no Rust | each build issue |\n\n### Issues\n\n| ID | Issue | Raised | Owner | Status |\n|---|---|---|---|---|\n| I-WALK-1 | the inception set is not live until #792 publishes it | 2026-11-26 | programme-manager | closed \u2014 published 2026-11-27 (#792) |\n| I-WALK-2 | `/walk/*` deep links currently render the operator app | 2026-11-26 | delivery (G0) | closed \u2014 the 308 serves the game host (#813 W2a) |\n| I-WALK-3 | no walk route, app or spec exists | 2026-11-26 | delivery (G0) | closed \u2014 the client and its suite exist (#813 W2b/W2c) |\n\n### Assumptions\n\n| ID | Assumption | Validation |\n|---|---|---|\n| A-WALK-1 | the action registry and `actions.describe` are the sole authority for reachability | census + instrument at P0 |\n| A-WALK-2 | the same image and service can serve a second host and the walk tree at its root | met 2026-11-27: the host matrix in W2a, 14/14 live |\n| A-WALK-3 | the git-managed realm patch can create `conveyor-game` idempotently, and the API can accept two first-party `azp` values | met 2026-11-27: the realm Job's second run read the client back and passed; the auth tests are green |\n| A-WALK-4 | the Playwright harness can time the same scripted task in both clients | the P0 spike's trace |\n\n### Dependencies\n\n| ID | Dependency | Type | Owner | Status |\n|---|---|---|---|---|\n| D-WALK-1 | #792 inception publication | blocked-by (build) | programme-manager | delivered 2026-11-27 |\n| D-WALK-2 | the game client and host (`conveyor-game`, `game.nonagentic.ai`) | blocked-by (delivery) | platform lead | delivered in this unit (CR-WALK-001) |\n| D-WALK-6 | the gitops-production change: the realm patch, the tunnel ingress, the VirtualService host and the deployment env | related (delivery) | platform lead | closed \u2014 the PR merged and the realm Job ran (2026-11-27) |\n| D-WALK-3 | #395 the live delivery contract for the design gate | related | programme-architect | open |\n| D-WALK-4 | #526 the programme publish transport | related | programme-manager | open |\n| D-WALK-5 | slice-dependent surfaces (T13\u2013T15, T19, T7, T9, T17) | related (W6 audit) | the owning slices | planned |\n\n### Benefits\n\n| ID | Benefit | Profile | Baseline | Status |\n|---|---|---|---|---|\n| B-WALK-1 | faster, contract-faithful governance tasks in the operator surface | `04-msp-profile.md` \u00a72; live profile B8 `01a21af9-cfcd-73ab-8eff-39cab33f7525` (read back 2026-11-27) | `value: null` \u2014 unmeasured until the P6 post-measurement; never zero | draft |\n\n### Changes\n\n| ID | Change | Decision | Date |\n|---|---|---|---|\n| C-WALK-1 | GEMBA-WALK admitted to the programme as a cross-cutting unit under tranche 0 | ADR 0021 accepted; this inception (#792) | 2026-11-26 |\n| C-WALK-2 | the five-issue build split approved as the written exception | ADR 0021 consequences; plan \u00a78 | 2026-11-26 |\n| C-WALK-3 | the game host and its own public client replace the `/walk/` sub-site and the deferred sign-in | CR-WALK-001; ADR 0024; delegated Board decision | 2026-11-27 |\n\n## Change control\n\nA change to scope, baseline, the census or the architecture goes through the `change-control`\ntemplate: the request, its impact (scope/schedule/cost/benefit/risk), the affected contract and the\ndecision. A re-baseline is a signed commit stating what changed. A deviation from the architecture\n(a second backend, a fixture, a canvas-only work surface, a seat that grants authority) is a change\nrequest; a silent fork is refused. A change after the SoAW approval is a new contract version and\nre-opens the gate.\n\n## Evidence plan\n\n| Issue | Stage | Evidence (one row per scenario) | Record |\n|---|---|---|---|\n| #792 | inception | document ids and hash-equal bodies; `contracts_get`; the 10 artefact rows; the benefit profile; the re-audit | this issue's `Evidence at completion` |\n| G0 (`#813`) | P0\u2013P1 | the census reproduction (52/598); the instrument's four failure modes; the spike record; ADR 0022/0023/0024; the host matrix; the client read-back; the foundation Playwright spec; the deployed OIDC sign-in | recorded 2026-11-27 \u2014 see the evidence rows below |\n| S1\u2013S3 (#814/#877, #815/#874, #816/#880) | P2\u2013P3 | per-destination specs (empty/error/happy/refusal/write); the contract tests; the instrument's rows | recorded 2026-11-27 \u2014 see the wing evidence below |\n| S4 (to create) | P4\u2013P6 | all 52 routes; the gate audit; the a11y/perf measurements; the P6 runbook; the owner's decision | the PR body + the closure review |\n\n### G0 evidence, recorded 2026-11-27\n\n| Row | Result | Source |\n|---|---|---|\n| Deployed image | `sha-5a7d02d` = digest `sha256:fbdfb090\u2026`; Flux `ImagePolicy conveyor` applied; pods Ready | #813 and #839 close-outs |\n| Host matrix (live) | 14/14: game `/` and `/portfolio` 200, `/config.json` `conveyor-game`, missing asset 404, `/mcp` 404, `/design/*` 404; operator unchanged, `/walk/portfolio` 308 with the query; game legacy `/walk` 308 | `bash /tmp/game-live-matrix.sh` (recorded on #813) |\n| Deployed identity | real `conveyor-e2e` sign-in on `https://game.nonagentic.ai/`; `/api/me` 200; Today rendered | the deployed OIDC setup, passing on #813 |\n| Engine | `#world-canvas` `data-engine=\"ecs\"` after #839/#840; the suite now demands `ecs` | #839 close-out, live digest `sha256:fbdfb090\u2026` |\n| Keycloak | client `conveyor-game` created, its second Job run's preflight passed; redirects, web origins, PKCE and the audience mapper read back | #813 close-out |\n\n### W3/W4 evidence, recorded 2026-11-27\n\n| Wing | Delivery | Specs (the recorded proof) | Instrument |\n|---|---|---|---|\n| S1 \u2014 Portfolio & plan + Organisation | #814 / PR #877, head `873b016fc`, merge `30b769b28`; deployed digest `0d4815eb\u2026` | `e2e/portfolio/portfolio.spec.ts` and `e2e/portfolio-organisation/*.spec.ts` (12): programme, plan, validation, execution, decisions, runs, meetings, organisation, jobs, agents, tools, project-types | 15/15 census rows registered; the walk workflow green at the merge head |\n| S2 \u2014 Procedures & authoring + Govern & design | #815 / PR #874, head `2db1bf76f`, merge `e6f4c3ac9` | `e2e/procedures-governance/*.spec.ts` (9): procedures, processes, process-map, authoring, adm, architecture, requirements, models, copilot | 13/13 census rows registered; the walk workflow green at the merge head |\n| S3 \u2014 Knowledge + Measure & improve + Operations + Utilities | #816 / PR #880, head `c21deb4be`, merge `a92565410` | `e2e/measure-operations-utilities/*.spec.ts` (12): knowledge, improve, evals, benchmarks, usage, prompt-audit, metering, operations, search, platform, settings, approvals | 19/19 census rows registered; the committed record reads 50/52, the 2 absent are S4's |\n\nThe live-record read-backs this unit performed are in the register (`03-artifact-register.md`) and\non #847.\n\nA live or end-to-end part is accepted only by a fresh verifier (`validator-deep`/`aa-pr-auditor`),\nnever by the builder. The evidence table names the command and the SHA; a claim without a record is\nabsent.\n\n## Closure review\n\nThe project closes only on the P6 gate, not on \"the UI looks finished\": the instrument green with\nno open exemption; every destination `verified`; the named flows round-trip; a11y and performance\nmet; the owner's primacy decision recorded (or the walk recorded as an alternative client); the\ndelivery contract's compliance review at one level; the benefit profile's post-measurement recorded\nor `unmeasured`. A closed project updates the slice's coverage row and the programme register; a\nretirement of `apps/web` is a separate, later decision.\n\n## Links\n\n- Brief: `00-project-brief.md`\n- Architecture: `02-architecture-design.md`\n- MSP: `04-msp-profile.md`\n- SAFe: `05-safe-epic.md`\n- SoAW: `06-statement-of-architecture-work.md`\n- Plan: `docs/plans/GEMBA-WALK.md` \u00a77\u2013\u00a78, \u00a711\n- ADR 0024: `docs/decisions/0024-gemba-walk-host-and-identity.md`\n- Change request: `08-change-request-001-host-and-identity.md`\n- Templates: `seed/output-standard.json` (`project-wbs`, `project-baseline`, `project-registers`, `change-control`, `evidence`, `closure-review`)\n",
  "card_id": null,
  "category": "project-wbs",
  "content_hash": "d396a46870747f01609dac7d307b526e45b9491ce82596c12f182a135fc4b0a8",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.397031Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-953d-7517-b610-f522dc1ae61f",
  "kind": "document",
  "meta": {
    "category": "project-wbs",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "project-wbs",
      "claim_id": "output:01a21f03-ba3e-75b4-9e73-aaaecdb6f636",
      "document_id": "01a21f03-ba3e-75b4-9e73-aaaecdb6f636",
      "sha256": "d396a46870747f01609dac7d307b526e45b9491ce82596c12f182a135fc4b0a8"
    },
    "sha256": "d396a46870747f01609dac7d307b526e45b9491ce82596c12f182a135fc4b0a8",
    "size_bytes": 15000,
    "unit": "GEMBA-WALK"
  },
  "parent_document_id": null,
  "project_id": "01a21af4-f064-79b3-b302-7d9d81f9d072",
  "publish_requested_at": "2026-12-14T17:07:02.867214Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 15000,
  "status": "active",
  "title": "GEMBA-WALK \u2014 Project WBS",
  "unit": "GEMBA-WALK",
  "updated_at": "2026-12-14T17:07:02.867214Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# System Demo \u2014 conveyor buildout, tranche 3\n\nThe integrated increment demonstrated at the end of tranche 3, what was credited, and what the\ndemo could not show.\n\n## Demonstrated\n\nThe T13 tool platform deliverable (`01a20277-8d10-702f-a975-4dd6469e7b1d`, status `accepted`):\none governed call path with the release grant enforced at `tools.call`, job storage over the\nbroker with tenant-prefixed keys, retirement over the zero-use report, and the long-op resume\npath (pending + resume_token) as it lands. The call ledger records each call and its typed\nerror classes.\n\n## Evidence\n\nThe accepted deliverable carries three typed evidence refs. The supporting records are the broker\ntests, the accepted WBS row and the lane commits for `v1-p111-2`, `v1-p1110-1` and `v1-p119-1`.\n\n## Credits\n\nOne credit, `01a202c3-3e75-7861-94f3-d4773631bc04`, recorded at the tr3 demo cadence\n`01a20280-ef3f-7aac-8fad-3840a7995847` for deliverable `01a20277-8d10-702f-a975-4dd6469e7b1d`.\nThe credit copies the deliverable's evidence at credit time (3 refs). No demo, no credit: the\ncredit exists only because the deliverable is accepted with typed evidence.\n\n## Findings\n\n- `v1-w4a-5` (long-op resume) is the remaining T13 P1 and is named in the plan as committed.\n- `v1-p119-1`'s schema-drift kata half is re-anchored to T5: a destination 422 has no instrument,\n  and T5 must add a contract-test instrument class before a kata can open.\n\n## Links\n\n- Deliverable: `01a20277-8d10-702f-a975-4dd6469e7b1d`; cadence: `01a20280-ef3f-7aac-8fad-3840a7995847`.\n- Tranche: `01a1e9e0-eb54-74d8-a2b5-44fb2b87eb52`.\n",
  "card_id": null,
  "category": "system-demo",
  "content_hash": "598e60361b43f5fa0bff696db4ae4c0cbe30a3ab1499bc38ffdc59a21c753eac",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.906847Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-973b-7528-b3b2-d5912c4023d2",
  "kind": "document",
  "meta": {
    "category": "system-demo",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "system-demo",
      "claim_id": "output:01a2220d-71f0-743c-b498-fd44d2deaa8f",
      "document_id": "01a2220d-71f0-743c-b498-fd44d2deaa8f",
      "sha256": "598e60361b43f5fa0bff696db4ae4c0cbe30a3ab1499bc38ffdc59a21c753eac"
    },
    "sha256": "598e60361b43f5fa0bff696db4ae4c0cbe30a3ab1499bc38ffdc59a21c753eac",
    "size_bytes": 1587,
    "unit": "tranche-3"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T17:07:03.606250Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1587,
  "status": "active",
  "title": "System Demo \u2014 conveyor buildout, tranche 3",
  "unit": "tranche-3",
  "updated_at": "2026-12-14T17:07:03.606250Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# System Demo \u2014 conveyor buildout, tranche 3\n\nThe integrated increment demonstrated at the end of tranche 3, what was credited, and what the\ndemo could not show.\n\n## Demonstrated\n\nThe T13 tool platform deliverable (`01a20277-8d10-702f-a975-4dd6469e7b1d`, status `accepted`):\none governed call path with the release grant enforced at `tools.call`, job storage over the\nbroker with tenant-prefixed keys, retirement over the zero-use report, and the long-op resume\npath (pending + resume_token) as it lands. The call ledger records each call and its typed\nerror classes.\n\n## Evidence\n\nThe accepted deliverable carries three typed evidence refs. The supporting records are the broker\ntests, the accepted WBS row and the lane commits for `v1-p111-2`, `v1-p1110-1` and `v1-p119-1`.\n\n## Credits\n\nOne credit, `01a202c3-3e75-7861-94f3-d4773631bc04`, recorded at the tr3 demo cadence\n`01a20280-ef3f-7aac-8fad-3840a7995847` for deliverable `01a20277-8d10-702f-a975-4dd6469e7b1d`.\nThe credit copies the deliverable's evidence at credit time (3 refs). No demo, no credit: the\ncredit exists only because the deliverable is accepted with typed evidence.\n\n## Findings\n\n- `v1-w4a-5` (long-op resume) is the remaining T13 P1 and is named in the plan as committed.\n- `v1-p119-1`'s schema-drift kata half is re-anchored to T5: a destination 422 has no instrument,\n  and T5 must add a contract-test instrument class before a kata can open.\n\n## Links\n\n- Deliverable: `01a20277-8d10-702f-a975-4dd6469e7b1d`; cadence: `01a20280-ef3f-7aac-8fad-3840a7995847`.\n- Tranche: `01a1e9e0-eb54-74d8-a2b5-44fb2b87eb52`.\n",
  "card_id": null,
  "category": "system-demo",
  "content_hash": "598e60361b43f5fa0bff696db4ae4c0cbe30a3ab1499bc38ffdc59a21c753eac",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.906847Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-973b-7528-b3b2-d5912c4023d2",
  "kind": "document",
  "meta": {
    "category": "system-demo",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "system-demo",
      "claim_id": "output:01a2220d-71f0-743c-b498-fd44d2deaa8f",
      "document_id": "01a2220d-71f0-743c-b498-fd44d2deaa8f",
      "sha256": "598e60361b43f5fa0bff696db4ae4c0cbe30a3ab1499bc38ffdc59a21c753eac"
    },
    "sha256": "598e60361b43f5fa0bff696db4ae4c0cbe30a3ab1499bc38ffdc59a21c753eac",
    "size_bytes": 1587,
    "unit": "tranche-3"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T17:07:03.606250Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1587,
  "status": "active",
  "title": "System Demo \u2014 conveyor buildout, tranche 3",
  "unit": "tranche-3",
  "updated_at": "2026-12-14T17:07:03.606250Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# PI Plan \u2014 conveyor buildout, tranche 3\n\nThe plan for tranche 3 (S04, T13, T3): the objectives this increment is judged against, the\ndeliverables materialised for it, and the constraints the order respects.\n\n## Objectives\n\n- **O1 (BV 10, committed).** T13 proves the governed call path: release-grant enforcement at\n  `tools.call`, job storage over the broker, retirement over the zero-use report, and long-op\n  resume (`v1-w4a-5`).\n- **O2 (BV 8, committed).** The v1 verdict is a published table: every SPEC_V2 \u00a712 slice gate is\n  executed and recorded `implemented | partial | absent` with evidence (`scripts/verify-slices.py`).\n- **O3 (BV 9, committed).** The three registers are operated: fourteen programme risks with owners\n  and review dates, fifty-seven ADR rows, and B1\u2013B7 baselined and evaluated.\n- **O4 (BV 6, committed).** The record instruments tell the truth: render, strict audit, register\n  checks and a promotion journal that replays every programme write.\n- **O5 (BV 6, uncommitted).** S04 delivers the ActionSpec derive crate and the registry and spec\n  vocabularies with manifests that execute their own gates.\n- **O6 (BV 5, uncommitted).** T3 records the change path, the scope baseline, the compliance review\n  and the closure with published evidence.\n\n## Plan\n\n- T13: the tool platform deliverable (`01a20277-8d10-702f-a975-4dd6469e7b1d`) is accepted with\n  typed evidence, and the P1 batch (job storage, release grant, retirement, long-op resume) lands\n  on the lane.\n- S04: two open deliverables (the ActionSpec derive crate; the registry and spec vocabularies) and\n  the verdict harness that executes the manifests.\n- T3: the change path (consuming `v1-change-1`), the scope baseline, the compliance review and the\n  closure.\n\n## WSJF order\n\nOrdered by business value against the tranche's risk: O1 (10), O3 (9), O2 (8), O4 (6), O5 (6),\nO6 (5). The score itself is computed from the four typed inputs by the standard's `wsjf_order`\ncheck wherever accepted WBS rows carry them; it is never stored on the plan.\n\n## Capacity and WIP\n\nOne live-record writer; one Rust build at a time in the shared target; at most six concurrent\nread/audit agents; one open card per writer. The tranche is a record boundary, not a calendar:\ntranche 4 is authorised as soon as the tr3 review is recorded and the dependency graph allows.\n\n## Evidence\n\n- Cadence row `01a20280-a739-7bb9-823f-232f34b32aaa` (kind `pi`, period `tranche-3`).\n- Plan gate approval `01a2051a-2908-7464-9b8e-5b9fa7b0b29f` \u2014 an `approved` PI-plan gate with a\n  `rule` decision carrying `via.delegation_ref` `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`.\n- Tranche row `01a1e9e0-eb54-74d8-a2b5-44fb2b87eb52`.\n- The promotion journal `docs/evidence/record/journal.jsonl`.\n\n## Dependencies\n\n- T3 depends on `v1-change-1` (the approval's `meta.change_id`).\n- T13 depends on `v1-p1110-1`, `v1-p119-1` (retirement half; the kata half is re-anchored to T5)\n  and `v1-w4a-5`.\n- S04 depends on the verdict harness executing its manifests.\n\n## Backlog refinement\n\nThe tr3 refinement cadence `01a20280-d52b-7791-a9b1-ebc2a10b5c3d` re-scored the backlog before\nthis plan was taken: `v1-w4a-5` moved from unscored to committed, the ADR seed to delivered, the\nkata contract-test instrument to T5 scope, and the programme artefact factory to the published\nprogramme set with per-project cards following.\n",
  "card_id": null,
  "category": "pi-plan",
  "content_hash": "119b5ddd2d17537a885f81229a0ea430e01eefd873f7544346d9b501ff3edb50",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.193683Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-94c7-738d-80d6-e24d0b480ef1",
  "kind": "document",
  "meta": {
    "category": "pi-plan",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "pi-plan",
      "claim_id": "output:01a2220d-4ee3-76b9-a999-2a866ad61d68",
      "document_id": "01a2220d-4ee3-76b9-a999-2a866ad61d68",
      "sha256": "119b5ddd2d17537a885f81229a0ea430e01eefd873f7544346d9b501ff3edb50"
    },
    "sha256": "119b5ddd2d17537a885f81229a0ea430e01eefd873f7544346d9b501ff3edb50",
    "size_bytes": 3368,
    "unit": "tranche-3"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T17:07:02.709681Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3368,
  "status": "active",
  "title": "PI Plan \u2014 conveyor buildout, tranche 3",
  "unit": "tranche-3",
  "updated_at": "2026-12-14T17:07:02.709681Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# PI Plan \u2014 conveyor buildout, tranche 3\n\nThe plan for tranche 3 (S04, T13, T3): the objectives this increment is judged against, the\ndeliverables materialised for it, and the constraints the order respects.\n\n## Objectives\n\n- **O1 (BV 10, committed).** T13 proves the governed call path: release-grant enforcement at\n  `tools.call`, job storage over the broker, retirement over the zero-use report, and long-op\n  resume (`v1-w4a-5`).\n- **O2 (BV 8, committed).** The v1 verdict is a published table: every SPEC_V2 \u00a712 slice gate is\n  executed and recorded `implemented | partial | absent` with evidence (`scripts/verify-slices.py`).\n- **O3 (BV 9, committed).** The three registers are operated: fourteen programme risks with owners\n  and review dates, fifty-seven ADR rows, and B1\u2013B7 baselined and evaluated.\n- **O4 (BV 6, committed).** The record instruments tell the truth: render, strict audit, register\n  checks and a promotion journal that replays every programme write.\n- **O5 (BV 6, uncommitted).** S04 delivers the ActionSpec derive crate and the registry and spec\n  vocabularies with manifests that execute their own gates.\n- **O6 (BV 5, uncommitted).** T3 records the change path, the scope baseline, the compliance review\n  and the closure with published evidence.\n\n## Plan\n\n- T13: the tool platform deliverable (`01a20277-8d10-702f-a975-4dd6469e7b1d`) is accepted with\n  typed evidence, and the P1 batch (job storage, release grant, retirement, long-op resume) lands\n  on the lane.\n- S04: two open deliverables (the ActionSpec derive crate; the registry and spec vocabularies) and\n  the verdict harness that executes the manifests.\n- T3: the change path (consuming `v1-change-1`), the scope baseline, the compliance review and the\n  closure.\n\n## WSJF order\n\nOrdered by business value against the tranche's risk: O1 (10), O3 (9), O2 (8), O4 (6), O5 (6),\nO6 (5). The score itself is computed from the four typed inputs by the standard's `wsjf_order`\ncheck wherever accepted WBS rows carry them; it is never stored on the plan.\n\n## Capacity and WIP\n\nOne live-record writer; one Rust build at a time in the shared target; at most six concurrent\nread/audit agents; one open card per writer. The tranche is a record boundary, not a calendar:\ntranche 4 is authorised as soon as the tr3 review is recorded and the dependency graph allows.\n\n## Evidence\n\n- Cadence row `01a20280-a739-7bb9-823f-232f34b32aaa` (kind `pi`, period `tranche-3`).\n- Plan gate approval `01a2051a-2908-7464-9b8e-5b9fa7b0b29f` \u2014 an `approved` PI-plan gate with a\n  `rule` decision carrying `via.delegation_ref` `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`.\n- Tranche row `01a1e9e0-eb54-74d8-a2b5-44fb2b87eb52`.\n- The promotion journal `docs/evidence/record/journal.jsonl`.\n\n## Dependencies\n\n- T3 depends on `v1-change-1` (the approval's `meta.change_id`).\n- T13 depends on `v1-p1110-1`, `v1-p119-1` (retirement half; the kata half is re-anchored to T5)\n  and `v1-w4a-5`.\n- S04 depends on the verdict harness executing its manifests.\n\n## Backlog refinement\n\nThe tr3 refinement cadence `01a20280-d52b-7791-a9b1-ebc2a10b5c3d` re-scored the backlog before\nthis plan was taken: `v1-w4a-5` moved from unscored to committed, the ADR seed to delivered, the\nkata contract-test instrument to T5 scope, and the programme artefact factory to the published\nprogramme set with per-project cards following.\n",
  "card_id": null,
  "category": "pi-plan",
  "content_hash": "119b5ddd2d17537a885f81229a0ea430e01eefd873f7544346d9b501ff3edb50",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.193683Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-94c7-738d-80d6-e24d0b480ef1",
  "kind": "document",
  "meta": {
    "category": "pi-plan",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "pi-plan",
      "claim_id": "output:01a2220d-4ee3-76b9-a999-2a866ad61d68",
      "document_id": "01a2220d-4ee3-76b9-a999-2a866ad61d68",
      "sha256": "119b5ddd2d17537a885f81229a0ea430e01eefd873f7544346d9b501ff3edb50"
    },
    "sha256": "119b5ddd2d17537a885f81229a0ea430e01eefd873f7544346d9b501ff3edb50",
    "size_bytes": 3368,
    "unit": "tranche-3"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T17:07:02.709681Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3368,
  "status": "active",
  "title": "PI Plan \u2014 conveyor buildout, tranche 3",
  "unit": "tranche-3",
  "updated_at": "2026-12-14T17:07:02.709681Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "---\ndocument: T14/closure-review\nversion: 1\nstatus: published\nproject: T14\ncategory: closure-review\nowner: programme-manager\nreviewer: Architecture Board\nreview_date: 2026-11-27\nartifact_kind: closure-review\nphase: G\nplateau: capability\n---\n\n# Closure review \u2014 T14 Estate toolkits\n\nWhether the estate toolkits delivered their acceptance, on their evidence, and the decision that follows.\n\n## Outcome vs acceptance\n\nThe project's gate (seed/programme.json T14): each published toolkit has a probe and one live call;\n`scientific_processor` is scaled up for its probe and one live call, then scaled back; a zero-use report\nexists; a backend outage unbinds new runs and in-flight runs finish.\n\n- **Each published toolkit has a probe and one live call \u2014 pass.** The live catalogue carries 8\n  toolkits, 4 published (`image_gen`, `transcription`, `speech`, `coding`) with 5 published tools. The\n  call ledger (`tool_calls.list`, 2026-11-27) carries ok calls for every published toolkit: `coding` 12,\n  `image_gen` 4, `speech` 1, `transcription` 1.\n- **`scientific_processor` scaled up, probed, scaled back \u2014 not evidenced.** The live catalogue has no\n  `scientific_processor` row: the scientific toolkit was delivered as a draft (#560, closed) and is not\n  part of the live toolkit set. This is the closure's open item 1 below; it is recorded, not waived.\n- **A zero-use report exists \u2014 pass.** The toolkit and tool rows plus the call ledger are the report:\n  every published tool's call count, including the zero-use rows, is readable from `tools.list` and\n  `tool_calls.list` and rendered by the metering screen.\n- **A backend outage unbinds new runs and in-flight runs finish \u2014 pass.** The broker's `check_failed` and\n  `backend_error` classification is present in the live ledger (`transcription` 3 `check_failed`,\n  `coding` 2 `check_failed`, `speech` 4 `backend_error`, `transcription` 1 `backend_error`) and proved by\n  `crates/actions/tests/tool_platform.rs` (a 2xx whose own check fails is `check_failed`; a failed probe\n  unbinds new runs, in-flight runs finish).\n\n## Evidence\n\n- Live record read through `conveyor admin action invoke` (tenant `nonagentic`, 2026-11-27):\n  `projects.get` \u2192 T14 `Estate toolkits`, status `closed`, version 13; `toolkits.list` \u2192 8 toolkits\n  (4 published, 4 draft); `tools.list` \u2192 5 published tools; `tool_calls.list` \u2192 28 calls with the\n  statuses above.\n- The T14 units, all closed: #83 (T14), #558 (tool provenance and retirement gate), #560 (the scientific\n  toolkit as a draft), #561 (research and Lean toolkits), #688 (media-discovery licence bearer),\n  #776 (the mint's dedicated credential).\n- Tests: `crates/actions/tests/tool_platform.rs` (the verdict/check_failed rule and the binding and probe\n  behaviour) and `estate_toolkits.rs` (toolkit publication and the write-tool verification contract).\n\n## Open items\n\n1. **`scientific_processor` probe and one live call.** The toolkit is not in the live catalogue; its\n   draft (#560) is closed but unpublished. Owner: the T14/T15 estate lane. Next step: publish the\n   scientific toolkit, run its probe and one live call, scale it up and back, and record the result.\n   This is the one gate clause the closure carries as a condition.\n2. The four draft toolkits (`worker_management`, `billing`, `artifacts`, `retrieval`) remain drafts by\n   design; they are not part of the published estate this gate scores.\n\n## Decision\n\nClose. The project is closed in the live record (version 13) and the published estate meets the probe,\nlive-call, zero-use and outage clauses on the evidence above. The `scientific_processor` clause is not\nevidenced; it is carried as open item 1 with its owner and next step \u2014 recorded, not waived.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "31bbaac8d94ae868b6a335efeca576bbf766048e3c6c8b426fca8ed148cf4ef8",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.214001Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-94c8-7503-995d-11db4e1f1516",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a21ca3-bfd4-739f-828d-4972d2b801ea",
      "document_id": "01a21ca3-bfd4-739f-828d-4972d2b801ea",
      "sha256": "31bbaac8d94ae868b6a335efeca576bbf766048e3c6c8b426fca8ed148cf4ef8"
    },
    "sha256": "31bbaac8d94ae868b6a335efeca576bbf766048e3c6c8b426fca8ed148cf4ef8",
    "size_bytes": 3733,
    "unit": "T14"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
  "publish_requested_at": "2026-12-14T17:07:03.813495Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3733,
  "status": "active",
  "title": "Closure review \u2014 T14 Estate toolkits",
  "unit": "T14",
  "updated_at": "2026-12-14T17:07:03.813495Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "---\ndocument: T14/closure-review\nversion: 1\nstatus: published\nproject: T14\ncategory: closure-review\nowner: programme-manager\nreviewer: Architecture Board\nreview_date: 2026-11-27\nartifact_kind: closure-review\nphase: G\nplateau: capability\n---\n\n# Closure review \u2014 T14 Estate toolkits\n\nWhether the estate toolkits delivered their acceptance, on their evidence, and the decision that follows.\n\n## Outcome vs acceptance\n\nThe project's gate (seed/programme.json T14): each published toolkit has a probe and one live call;\n`scientific_processor` is scaled up for its probe and one live call, then scaled back; a zero-use report\nexists; a backend outage unbinds new runs and in-flight runs finish.\n\n- **Each published toolkit has a probe and one live call \u2014 pass.** The live catalogue carries 8\n  toolkits, 4 published (`image_gen`, `transcription`, `speech`, `coding`) with 5 published tools. The\n  call ledger (`tool_calls.list`, 2026-11-27) carries ok calls for every published toolkit: `coding` 12,\n  `image_gen` 4, `speech` 1, `transcription` 1.\n- **`scientific_processor` scaled up, probed, scaled back \u2014 not evidenced.** The live catalogue has no\n  `scientific_processor` row: the scientific toolkit was delivered as a draft (#560, closed) and is not\n  part of the live toolkit set. This is the closure's open item 1 below; it is recorded, not waived.\n- **A zero-use report exists \u2014 pass.** The toolkit and tool rows plus the call ledger are the report:\n  every published tool's call count, including the zero-use rows, is readable from `tools.list` and\n  `tool_calls.list` and rendered by the metering screen.\n- **A backend outage unbinds new runs and in-flight runs finish \u2014 pass.** The broker's `check_failed` and\n  `backend_error` classification is present in the live ledger (`transcription` 3 `check_failed`,\n  `coding` 2 `check_failed`, `speech` 4 `backend_error`, `transcription` 1 `backend_error`) and proved by\n  `crates/actions/tests/tool_platform.rs` (a 2xx whose own check fails is `check_failed`; a failed probe\n  unbinds new runs, in-flight runs finish).\n\n## Evidence\n\n- Live record read through `conveyor admin action invoke` (tenant `nonagentic`, 2026-11-27):\n  `projects.get` \u2192 T14 `Estate toolkits`, status `closed`, version 13; `toolkits.list` \u2192 8 toolkits\n  (4 published, 4 draft); `tools.list` \u2192 5 published tools; `tool_calls.list` \u2192 28 calls with the\n  statuses above.\n- The T14 units, all closed: #83 (T14), #558 (tool provenance and retirement gate), #560 (the scientific\n  toolkit as a draft), #561 (research and Lean toolkits), #688 (media-discovery licence bearer),\n  #776 (the mint's dedicated credential).\n- Tests: `crates/actions/tests/tool_platform.rs` (the verdict/check_failed rule and the binding and probe\n  behaviour) and `estate_toolkits.rs` (toolkit publication and the write-tool verification contract).\n\n## Open items\n\n1. **`scientific_processor` probe and one live call.** The toolkit is not in the live catalogue; its\n   draft (#560) is closed but unpublished. Owner: the T14/T15 estate lane. Next step: publish the\n   scientific toolkit, run its probe and one live call, scale it up and back, and record the result.\n   This is the one gate clause the closure carries as a condition.\n2. The four draft toolkits (`worker_management`, `billing`, `artifacts`, `retrieval`) remain drafts by\n   design; they are not part of the published estate this gate scores.\n\n## Decision\n\nClose. The project is closed in the live record (version 13) and the published estate meets the probe,\nlive-call, zero-use and outage clauses on the evidence above. The `scientific_processor` clause is not\nevidenced; it is carried as open item 1 with its owner and next step \u2014 recorded, not waived.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "31bbaac8d94ae868b6a335efeca576bbf766048e3c6c8b426fca8ed148cf4ef8",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.214001Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-94c8-7503-995d-11db4e1f1516",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a21ca3-bfd4-739f-828d-4972d2b801ea",
      "document_id": "01a21ca3-bfd4-739f-828d-4972d2b801ea",
      "sha256": "31bbaac8d94ae868b6a335efeca576bbf766048e3c6c8b426fca8ed148cf4ef8"
    },
    "sha256": "31bbaac8d94ae868b6a335efeca576bbf766048e3c6c8b426fca8ed148cf4ef8",
    "size_bytes": 3733,
    "unit": "T14"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
  "publish_requested_at": "2026-12-14T17:07:03.813495Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3733,
  "status": "active",
  "title": "Closure review \u2014 T14 Estate toolkits",
  "unit": "T14",
  "updated_at": "2026-12-14T17:07:03.813495Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# PI Objectives \u2014 conveyor buildout, tranche 3\n\nThe six objectives of tranche 3, their planned business value and the measurement that decides\nwhether each was met.\n\n## Objectives\n\n- **O1.** T13 proves the governed call path: release-grant enforcement, job storage, retirement\n  over the zero-use report, long-op resume.\n- **O2.** The v1 verdict is a published table, one row per SPEC_V2 \u00a712 slice gate.\n- **O3.** The three registers are operated: risks, ADRs and benefits with live rows and screens.\n- **O4.** The record instruments tell the truth: render, strict audit, register checks, journal.\n- **O5.** S04 delivers the ActionSpec derive crate and the registry and spec vocabularies.\n- **O6.** T3 records the change path, baseline, compliance review and closure.\n\n## Business value\n\nO1 10, O3 9, O2 8, O4 6, O5 6, O6 5. The committed set is O1\u2013O4 (35 of 44 planned points); O5 and\nO6 are stretch items for the tranche.\n\n## Measurement\n\n- O1: broker tests (release grant, storage round-trip, zero-use retirement, delayed-stub resume)\n  plus the accepted deliverable's typed evidence.\n- O2: `scripts/verify-slices.py` exits 0 and publishes the table; the table's own negative\n  self-test proves a failing gate is reported `absent`.\n- O3: live counts \u2014 fourteen risk rows, fifty-seven ADR rows, seven benefit baselines, profiles\n  active; `check-registers.py` exits 0.\n- O4: `generate-standards.py --check`, `audit-programme-conformance.py --strict`,\n  `verify-findings.py` and `promote-record.py --check` all exit 0 at the tranche head.\n- O5: the project manifest's gates execute their own checks; `verify-project.py --project S04`.\n- O6: T3's records exist and its manifest passes.\n\n## Evidence\n\n- Cadence `01a20280-a739-7bb9-823f-232f34b32aaa`; approval `01a2051a-2908-7464-9b8e-5b9fa7b0b29f`.\n- The v1 findings ledger at `docs/evidence/v1-conformance-findings.json` (188 findings, the\n  tr3 re-anchor recorded).\n- The promotion journal and the artefact pack.\n\n## Risks\n\n- R2 record theatre: a section resolving thinly is not evidence; the deep review samples it.\n- R10 v1 quality unknown: the verdict table may find real work; that is the instrument working.\n- R13 evidence theatre: every claim here is read back from the record, not asserted.\n\n## Links\n\n- Plan: `docs/plans/00-INDEX.md` and the tr3 slice plans.\n- Tranche: `01a1e9e0-eb54-74d8-a2b5-44fb2b87eb52`.\n",
  "card_id": null,
  "category": "pi-objectives",
  "content_hash": "36c63fdec345d49ed4670e7a13ae20b428852b748cd85068a7a4306d16fc7711",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.985078Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-97ed-72e2-8ff8-bfbd2d9388f4",
  "kind": "document",
  "meta": {
    "category": "pi-objectives",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "pi-objectives",
      "claim_id": "output:01a2220d-5fbd-76c7-8c19-ffe646be077a",
      "document_id": "01a2220d-5fbd-76c7-8c19-ffe646be077a",
      "sha256": "36c63fdec345d49ed4670e7a13ae20b428852b748cd85068a7a4306d16fc7711"
    },
    "sha256": "36c63fdec345d49ed4670e7a13ae20b428852b748cd85068a7a4306d16fc7711",
    "size_bytes": 2377,
    "unit": "tranche-3"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T17:07:03.994544Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2377,
  "status": "active",
  "title": "PI Objectives \u2014 conveyor buildout, tranche 3",
  "unit": "tranche-3",
  "updated_at": "2026-12-14T17:07:03.994544Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# PI Objectives \u2014 conveyor buildout, tranche 3\n\nThe six objectives of tranche 3, their planned business value and the measurement that decides\nwhether each was met.\n\n## Objectives\n\n- **O1.** T13 proves the governed call path: release-grant enforcement, job storage, retirement\n  over the zero-use report, long-op resume.\n- **O2.** The v1 verdict is a published table, one row per SPEC_V2 \u00a712 slice gate.\n- **O3.** The three registers are operated: risks, ADRs and benefits with live rows and screens.\n- **O4.** The record instruments tell the truth: render, strict audit, register checks, journal.\n- **O5.** S04 delivers the ActionSpec derive crate and the registry and spec vocabularies.\n- **O6.** T3 records the change path, baseline, compliance review and closure.\n\n## Business value\n\nO1 10, O3 9, O2 8, O4 6, O5 6, O6 5. The committed set is O1\u2013O4 (35 of 44 planned points); O5 and\nO6 are stretch items for the tranche.\n\n## Measurement\n\n- O1: broker tests (release grant, storage round-trip, zero-use retirement, delayed-stub resume)\n  plus the accepted deliverable's typed evidence.\n- O2: `scripts/verify-slices.py` exits 0 and publishes the table; the table's own negative\n  self-test proves a failing gate is reported `absent`.\n- O3: live counts \u2014 fourteen risk rows, fifty-seven ADR rows, seven benefit baselines, profiles\n  active; `check-registers.py` exits 0.\n- O4: `generate-standards.py --check`, `audit-programme-conformance.py --strict`,\n  `verify-findings.py` and `promote-record.py --check` all exit 0 at the tranche head.\n- O5: the project manifest's gates execute their own checks; `verify-project.py --project S04`.\n- O6: T3's records exist and its manifest passes.\n\n## Evidence\n\n- Cadence `01a20280-a739-7bb9-823f-232f34b32aaa`; approval `01a2051a-2908-7464-9b8e-5b9fa7b0b29f`.\n- The v1 findings ledger at `docs/evidence/v1-conformance-findings.json` (188 findings, the\n  tr3 re-anchor recorded).\n- The promotion journal and the artefact pack.\n\n## Risks\n\n- R2 record theatre: a section resolving thinly is not evidence; the deep review samples it.\n- R10 v1 quality unknown: the verdict table may find real work; that is the instrument working.\n- R13 evidence theatre: every claim here is read back from the record, not asserted.\n\n## Links\n\n- Plan: `docs/plans/00-INDEX.md` and the tr3 slice plans.\n- Tranche: `01a1e9e0-eb54-74d8-a2b5-44fb2b87eb52`.\n",
  "card_id": null,
  "category": "pi-objectives",
  "content_hash": "36c63fdec345d49ed4670e7a13ae20b428852b748cd85068a7a4306d16fc7711",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:06:58.985078Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-97ed-72e2-8ff8-bfbd2d9388f4",
  "kind": "document",
  "meta": {
    "category": "pi-objectives",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "pi-objectives",
      "claim_id": "output:01a2220d-5fbd-76c7-8c19-ffe646be077a",
      "document_id": "01a2220d-5fbd-76c7-8c19-ffe646be077a",
      "sha256": "36c63fdec345d49ed4670e7a13ae20b428852b748cd85068a7a4306d16fc7711"
    },
    "sha256": "36c63fdec345d49ed4670e7a13ae20b428852b748cd85068a7a4306d16fc7711",
    "size_bytes": 2377,
    "unit": "tranche-3"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T17:07:03.994544Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2377,
  "status": "active",
  "title": "PI Objectives \u2014 conveyor buildout, tranche 3",
  "unit": "tranche-3",
  "updated_at": "2026-12-14T17:07:03.994544Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
mux_client_request_session: session request failed: Session open refused by peer
Connection closed by 100.81.177.99 port 22
FAILED: approvals.request: transport exited 255
```

```
== write: documents.request_publish ==
{
  "body": "# Benefits Diagram \u2014 T10 SAFe cadence and MSP tranches\n\n## Goals and outcomes\n\n- **Planning that is computed, not asserted.** Cards materialise from the backlog in computed\n  WSJF order within the WIP slots, only after the plan is approved, and a repeated tick creates\n  nothing (`programme_cadence.rs`, `cadence_jobs.rs::pi_tick_is_idempotent`).\n- **Demos that are earned.** A deliverable without typed evidence cannot demo (`demo_gate.rs`).\n- **Retros that teach.** A retro cannot close without a lesson (`retro.rs`).\n- **Reviews that see the record.** An end-of-tranche review without baselines, benefit status or\n  risk evidence is refused (`tranche_review.rs`).\n- **Benefits that are measured.** A transition that never measured its baseline cannot report\n  the benefit realised (`benefit_transition.rs`).\n\n## Measures\n\n| Measure | Instrument | State |\n|---|---|---|\n| WSJF materialisation and WIP | `programme_cadence.rs::wsjf_is_computed_not_stored`, `::materialisation_respects_wip_slots` | proved |\n| Idempotent PI tick | `apps/server/tests/cadence_jobs.rs::pi_tick_is_idempotent` | proved |\n| Typed demo evidence | `demo_gate.rs::a_credit_needs_typed_evidence` | proved |\n| Retro lesson requirement | `retro.rs::retro_cannot_close_without_lessons` | proved |\n| Tranche-review evidence | `tranche_review.rs::a_review_without_evidence_is_refused` | proved |\n| Baseline before realisation | `benefit_transition.rs::a_missing_baseline_cannot_claim_realization` | proved |\n\n## Benefits and sub-benefits\n\nThe cadence is the delivery machinery the programme's benefits are reviewed against (B4/B5).\nIts sub-benefits: predictable PI commitments, an evidence-gated demo, lessons that accumulate,\ntranche reviews that cannot pass on prose, and benefit transitions that cannot precede their\nbaseline. T10 owns no benefit profile itself; the profiles and their measurements are U6's.\n",
  "card_id": null,
  "category": "benefits-diagram",
  "content_hash": "980b5cb97635f2dcadccaf6df9fda80700c8d794aea8f3ae078fef7c51df8277",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:00.228510Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-9c60-730e-856e-4bf38ecbe17b",
  "kind": "document",
  "meta": {
    "category": "benefits-diagram",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "benefits-diagram",
      "claim_id": "output:01a2220e-b4f7-76b1-bae9-ee8b48204367",
      "document_id": "01a2220e-b4f7-76b1-bae9-ee8b48204367",
      "sha256": "980b5cb97635f2dcadccaf6df9fda80700c8d794aea8f3ae078fef7c51df8277"
    },
    "sha256": "980b5cb97635f2dcadccaf6df9fda80700c8d794aea8f3ae078fef7c51df8277",
    "size_bytes": 1884,
    "unit": "T10"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d36-70c1-a5e8-f50956c5e3f9",
  "publish_requested_at": "2026-12-14T17:07:04.204109Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1884,
  "status": "active",
  "title": "T10 \u2014 Benefits diagram (rework, 2026-11-22)",
  "unit": "T10",
  "updated_at": "2026-12-14T17:07:04.204109Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Benefits Diagram \u2014 T10 SAFe cadence and MSP tranches\n\n## Goals and outcomes\n\n- **Planning that is computed, not asserted.** Cards materialise from the backlog in computed\n  WSJF order within the WIP slots, only after the plan is approved, and a repeated tick creates\n  nothing (`programme_cadence.rs`, `cadence_jobs.rs::pi_tick_is_idempotent`).\n- **Demos that are earned.** A deliverable without typed evidence cannot demo (`demo_gate.rs`).\n- **Retros that teach.** A retro cannot close without a lesson (`retro.rs`).\n- **Reviews that see the record.** An end-of-tranche review without baselines, benefit status or\n  risk evidence is refused (`tranche_review.rs`).\n- **Benefits that are measured.** A transition that never measured its baseline cannot report\n  the benefit realised (`benefit_transition.rs`).\n\n## Measures\n\n| Measure | Instrument | State |\n|---|---|---|\n| WSJF materialisation and WIP | `programme_cadence.rs::wsjf_is_computed_not_stored`, `::materialisation_respects_wip_slots` | proved |\n| Idempotent PI tick | `apps/server/tests/cadence_jobs.rs::pi_tick_is_idempotent` | proved |\n| Typed demo evidence | `demo_gate.rs::a_credit_needs_typed_evidence` | proved |\n| Retro lesson requirement | `retro.rs::retro_cannot_close_without_lessons` | proved |\n| Tranche-review evidence | `tranche_review.rs::a_review_without_evidence_is_refused` | proved |\n| Baseline before realisation | `benefit_transition.rs::a_missing_baseline_cannot_claim_realization` | proved |\n\n## Benefits and sub-benefits\n\nThe cadence is the delivery machinery the programme's benefits are reviewed against (B4/B5).\nIts sub-benefits: predictable PI commitments, an evidence-gated demo, lessons that accumulate,\ntranche reviews that cannot pass on prose, and benefit transitions that cannot precede their\nbaseline. T10 owns no benefit profile itself; the profiles and their measurements are U6's.\n",
  "card_id": null,
  "category": "benefits-diagram",
  "content_hash": "980b5cb97635f2dcadccaf6df9fda80700c8d794aea8f3ae078fef7c51df8277",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:00.228510Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-9c60-730e-856e-4bf38ecbe17b",
  "kind": "document",
  "meta": {
    "category": "benefits-diagram",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "benefits-diagram",
      "claim_id": "output:01a2220e-b4f7-76b1-bae9-ee8b48204367",
      "document_id": "01a2220e-b4f7-76b1-bae9-ee8b48204367",
      "sha256": "980b5cb97635f2dcadccaf6df9fda80700c8d794aea8f3ae078fef7c51df8277"
    },
    "sha256": "980b5cb97635f2dcadccaf6df9fda80700c8d794aea8f3ae078fef7c51df8277",
    "size_bytes": 1884,
    "unit": "T10"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d36-70c1-a5e8-f50956c5e3f9",
  "publish_requested_at": "2026-12-14T17:07:04.204109Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1884,
  "status": "active",
  "title": "T10 \u2014 Benefits diagram (rework, 2026-11-22)",
  "unit": "T10",
  "updated_at": "2026-12-14T17:07:04.204109Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Candidate Solutions \u2014 T10 SAFe cadence and MSP tranches\n\n## Candidates\n\n| Candidate | Shape | Outcome |\n|---|---|---|\n| Cadence state machine with an approved PI plan | explicit `planned \u2192 approved \u2192 running \u2192 closed` states; materialisation gated on the approved plan | adopted |\n| Cron-only backlog drain | a schedule that moves cards by stored priority | rejected: no approval gate, no idempotent tick |\n| Stored WSJF score | persist the computed score on the WBS row | rejected: the score is a function of four integers and is recomputed (\u00a78.2) |\n| Free-text demo evidence | any non-empty note satisfies the demo credit | rejected: replaced by typed evidence (`demo_gate.rs`) |\n| Tranche review by prose | the review records its own claim | rejected: the review must cite baselines, benefit status and the risk register (`tranche_review.rs`) |\n\n## Criteria\n\nThe five \u00a712 clauses: plan approval before materialisation; WIP-bounded WSJF order; typed demo\nevidence; a retro lesson requirement; a tranche review and benefit transition that cannot pass\nwithout measured evidence. Secondary: an idempotent tick, refinement of unscored/aged rows, and\na record that reads back through the product's own actions.\n\n## Options rejected\n\nThe stored-score and free-text shapes are the ones the V1 audit found still live\n(`v1-p83-1`, `v1-p83-4`); they are named as gaps, not as accepted design. The cron-only drain\nnever existed in code and was rejected at design time because it cannot carry an approval gate.\n",
  "card_id": null,
  "category": "candidate-solutions",
  "content_hash": "2d1229c9902a42c791f01ff81f57fdc948b8a9eabb3d8623544401175cd07c49",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:00.095908Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-9bdf-755b-aa1c-ae32a4a1acbe",
  "kind": "document",
  "meta": {
    "category": "candidate-solutions",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "candidate-solutions",
      "claim_id": "output:01a2220e-bdef-7710-8d6f-aae1a6c9ea2b",
      "document_id": "01a2220e-bdef-7710-8d6f-aae1a6c9ea2b",
      "sha256": "2d1229c9902a42c791f01ff81f57fdc948b8a9eabb3d8623544401175cd07c49"
    },
    "sha256": "2d1229c9902a42c791f01ff81f57fdc948b8a9eabb3d8623544401175cd07c49",
    "size_bytes": 1513,
    "unit": "T10"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d36-70c1-a5e8-f50956c5e3f9",
  "publish_requested_at": "2026-12-14T17:07:05.661423Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1513,
  "status": "active",
  "title": "T10 \u2014 Candidate solutions (rework, 2026-11-22)",
  "unit": "T10",
  "updated_at": "2026-12-14T17:07:05.661423Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Candidate Solutions \u2014 T10 SAFe cadence and MSP tranches\n\n## Candidates\n\n| Candidate | Shape | Outcome |\n|---|---|---|\n| Cadence state machine with an approved PI plan | explicit `planned \u2192 approved \u2192 running \u2192 closed` states; materialisation gated on the approved plan | adopted |\n| Cron-only backlog drain | a schedule that moves cards by stored priority | rejected: no approval gate, no idempotent tick |\n| Stored WSJF score | persist the computed score on the WBS row | rejected: the score is a function of four integers and is recomputed (\u00a78.2) |\n| Free-text demo evidence | any non-empty note satisfies the demo credit | rejected: replaced by typed evidence (`demo_gate.rs`) |\n| Tranche review by prose | the review records its own claim | rejected: the review must cite baselines, benefit status and the risk register (`tranche_review.rs`) |\n\n## Criteria\n\nThe five \u00a712 clauses: plan approval before materialisation; WIP-bounded WSJF order; typed demo\nevidence; a retro lesson requirement; a tranche review and benefit transition that cannot pass\nwithout measured evidence. Secondary: an idempotent tick, refinement of unscored/aged rows, and\na record that reads back through the product's own actions.\n\n## Options rejected\n\nThe stored-score and free-text shapes are the ones the V1 audit found still live\n(`v1-p83-1`, `v1-p83-4`); they are named as gaps, not as accepted design. The cron-only drain\nnever existed in code and was rejected at design time because it cannot carry an approval gate.\n",
  "card_id": null,
  "category": "candidate-solutions",
  "content_hash": "2d1229c9902a42c791f01ff81f57fdc948b8a9eabb3d8623544401175cd07c49",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:00.095908Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-9bdf-755b-aa1c-ae32a4a1acbe",
  "kind": "document",
  "meta": {
    "category": "candidate-solutions",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "candidate-solutions",
      "claim_id": "output:01a2220e-bdef-7710-8d6f-aae1a6c9ea2b",
      "document_id": "01a2220e-bdef-7710-8d6f-aae1a6c9ea2b",
      "sha256": "2d1229c9902a42c791f01ff81f57fdc948b8a9eabb3d8623544401175cd07c49"
    },
    "sha256": "2d1229c9902a42c791f01ff81f57fdc948b8a9eabb3d8623544401175cd07c49",
    "size_bytes": 1513,
    "unit": "T10"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d36-70c1-a5e8-f50956c5e3f9",
  "publish_requested_at": "2026-12-14T17:07:05.661423Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1513,
  "status": "active",
  "title": "T10 \u2014 Candidate solutions (rework, 2026-11-22)",
  "unit": "T10",
  "updated_at": "2026-12-14T17:07:05.661423Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# T3 \u2014 Benefits diagram\n\n## Goals and outcomes\n\nThe PM path's goal is an auditable request-to-closure loop; the outcome is that no gate, baseline\nor acceptance in the programme moves without a recorded, distinct decision.\n\n## Measures\n\n- Every gate carries a `rule` decision under a published delegation (measured by the approval\n  ledger).\n- A baseline mutation after the frozen baseline cites an approved change (measured by the change\n  rows).\n- Closure resolves against the baseline (measured by the closure gate's evidence).\n\n## Benefits and sub-benefits\n\nThe programme benefits served: B1 (auditable decisions) directly; B6 (the coverage the record\ngives) and B7 (through fewer rework loops) indirectly. The sub-benefits are the five accepted T3\ndeliverables.\n",
  "card_id": null,
  "category": "benefits-diagram",
  "content_hash": "8205d222404b9965a135d263a9f47657fa2c9fa52595c1d4b7e813dcde78aef7",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:00.272224Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-9c8e-7038-a758-8826795ed12c",
  "kind": "document",
  "meta": {
    "category": "benefits-diagram",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "benefits-diagram",
      "claim_id": "output:01a2220b-804e-71cf-86bb-6e500efb57c0",
      "document_id": "01a2220b-804e-71cf-86bb-6e500efb57c0",
      "sha256": "8205d222404b9965a135d263a9f47657fa2c9fa52595c1d4b7e813dcde78aef7"
    },
    "sha256": "8205d222404b9965a135d263a9f47657fa2c9fa52595c1d4b7e813dcde78aef7",
    "size_bytes": 768,
    "unit": "T3"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": "2026-12-14T17:07:05.175996Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 768,
  "status": "active",
  "title": "T3 \u2014 Benefits diagram",
  "unit": "T3",
  "updated_at": "2026-12-14T17:07:05.175996Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# T3 \u2014 Benefits diagram\n\n## Goals and outcomes\n\nThe PM path's goal is an auditable request-to-closure loop; the outcome is that no gate, baseline\nor acceptance in the programme moves without a recorded, distinct decision.\n\n## Measures\n\n- Every gate carries a `rule` decision under a published delegation (measured by the approval\n  ledger).\n- A baseline mutation after the frozen baseline cites an approved change (measured by the change\n  rows).\n- Closure resolves against the baseline (measured by the closure gate's evidence).\n\n## Benefits and sub-benefits\n\nThe programme benefits served: B1 (auditable decisions) directly; B6 (the coverage the record\ngives) and B7 (through fewer rework loops) indirectly. The sub-benefits are the five accepted T3\ndeliverables.\n",
  "card_id": null,
  "category": "benefits-diagram",
  "content_hash": "8205d222404b9965a135d263a9f47657fa2c9fa52595c1d4b7e813dcde78aef7",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:00.272224Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-9c8e-7038-a758-8826795ed12c",
  "kind": "document",
  "meta": {
    "category": "benefits-diagram",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "benefits-diagram",
      "claim_id": "output:01a2220b-804e-71cf-86bb-6e500efb57c0",
      "document_id": "01a2220b-804e-71cf-86bb-6e500efb57c0",
      "sha256": "8205d222404b9965a135d263a9f47657fa2c9fa52595c1d4b7e813dcde78aef7"
    },
    "sha256": "8205d222404b9965a135d263a9f47657fa2c9fa52595c1d4b7e813dcde78aef7",
    "size_bytes": 768,
    "unit": "T3"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": "2026-12-14T17:07:05.175996Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 768,
  "status": "active",
  "title": "T3 \u2014 Benefits diagram",
  "unit": "T3",
  "updated_at": "2026-12-14T17:07:05.175996Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Gap Analysis \u2014 T10 SAFe cadence and MSP tranches\n\n## Baseline\n\nThe V1 audit's measured state at the rework: eight findings open against T10, of which the\nmaterial ones are `v1-p82-5` (WSJF materialisation proved for a project backlog, not the\nprogramme-wide one), `v1-p83-1` (free-text placeholders satisfy the demo evidence check) and\n`v1-p83-4` (the baseline requirement before realisation is not gated). The tranche-4\nauthorisation was absent when T10 closed \u2014 recorded as the accepted exception `U3-EXC-T10` \u2014 and\nis now carried by the tr4 review.\n\n## Target\n\nThe five \u00a712 clauses, each an executable test: WSJF materialisation within WIP behind an\napproved plan (`programme_cadence.rs`, `cadence_jobs.rs`); typed demo evidence (`demo_gate.rs`);\na retro lesson requirement (`retro.rs`); an evidence-gated tranche review\n(`tranche_review.rs`); a baseline before realisation (`benefit_transition.rs`). Plus the\nretrospective record itself: charter, baseline, A\u2013D set, contract, Phase-G review, the published\noutputs and the closure chain.\n\n## Gaps and work packages\n\n- **Open findings:** `v1-p82-5`, `v1-p83-1`, `v1-p83-4` and the other five T10 findings are\n  carried in the conformance ledger; none is waived (decision 0012).\n- **Standard/code:** the demo gate must refuse free text; the tranche baseline must be a gate\n  condition \u2014 code packages owned by T10's finding set.\n- **Record:** the tranche-4 authorisation (now recorded by the tr4 review) and the closure\n  exception (`U3-EXC-T10`, accepted).\n",
  "card_id": null,
  "category": "gap-analysis",
  "content_hash": "a8fcb9a92ce48ea71f7559350109f2ab3f34e01943815fa0265f4b3eaf035daf",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:00.114364Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-9bf3-7598-b279-404a2062cc0e",
  "kind": "document",
  "meta": {
    "category": "gap-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "gap-analysis",
      "claim_id": "output:01a2220e-c529-7466-8389-38b9de96664b",
      "document_id": "01a2220e-c529-7466-8389-38b9de96664b",
      "sha256": "a8fcb9a92ce48ea71f7559350109f2ab3f34e01943815fa0265f4b3eaf035daf"
    },
    "sha256": "a8fcb9a92ce48ea71f7559350109f2ab3f34e01943815fa0265f4b3eaf035daf",
    "size_bytes": 1522,
    "unit": "T10"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d36-70c1-a5e8-f50956c5e3f9",
  "publish_requested_at": "2026-12-14T17:07:05.555411Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1522,
  "status": "active",
  "title": "T10 \u2014 Gap analysis (rework, 2026-11-22)",
  "unit": "T10",
  "updated_at": "2026-12-14T17:07:05.555411Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Gap Analysis \u2014 T10 SAFe cadence and MSP tranches\n\n## Baseline\n\nThe V1 audit's measured state at the rework: eight findings open against T10, of which the\nmaterial ones are `v1-p82-5` (WSJF materialisation proved for a project backlog, not the\nprogramme-wide one), `v1-p83-1` (free-text placeholders satisfy the demo evidence check) and\n`v1-p83-4` (the baseline requirement before realisation is not gated). The tranche-4\nauthorisation was absent when T10 closed \u2014 recorded as the accepted exception `U3-EXC-T10` \u2014 and\nis now carried by the tr4 review.\n\n## Target\n\nThe five \u00a712 clauses, each an executable test: WSJF materialisation within WIP behind an\napproved plan (`programme_cadence.rs`, `cadence_jobs.rs`); typed demo evidence (`demo_gate.rs`);\na retro lesson requirement (`retro.rs`); an evidence-gated tranche review\n(`tranche_review.rs`); a baseline before realisation (`benefit_transition.rs`). Plus the\nretrospective record itself: charter, baseline, A\u2013D set, contract, Phase-G review, the published\noutputs and the closure chain.\n\n## Gaps and work packages\n\n- **Open findings:** `v1-p82-5`, `v1-p83-1`, `v1-p83-4` and the other five T10 findings are\n  carried in the conformance ledger; none is waived (decision 0012).\n- **Standard/code:** the demo gate must refuse free text; the tranche baseline must be a gate\n  condition \u2014 code packages owned by T10's finding set.\n- **Record:** the tranche-4 authorisation (now recorded by the tr4 review) and the closure\n  exception (`U3-EXC-T10`, accepted).\n",
  "card_id": null,
  "category": "gap-analysis",
  "content_hash": "a8fcb9a92ce48ea71f7559350109f2ab3f34e01943815fa0265f4b3eaf035daf",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:00.114364Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-9bf3-7598-b279-404a2062cc0e",
  "kind": "document",
  "meta": {
    "category": "gap-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "gap-analysis",
      "claim_id": "output:01a2220e-c529-7466-8389-38b9de96664b",
      "document_id": "01a2220e-c529-7466-8389-38b9de96664b",
      "sha256": "a8fcb9a92ce48ea71f7559350109f2ab3f34e01943815fa0265f4b3eaf035daf"
    },
    "sha256": "a8fcb9a92ce48ea71f7559350109f2ab3f34e01943815fa0265f4b3eaf035daf",
    "size_bytes": 1522,
    "unit": "T10"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d36-70c1-a5e8-f50956c5e3f9",
  "publish_requested_at": "2026-12-14T17:07:05.555411Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1522,
  "status": "active",
  "title": "T10 \u2014 Gap analysis (rework, 2026-11-22)",
  "unit": "T10",
  "updated_at": "2026-12-14T17:07:05.555411Z",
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
  "created_at": "2026-12-14T17:07:06.682257Z",
  "decisions": [],
  "description": "Re-author the change-control output 01a21bf9-ea76-7286-9cd8-e3127df29d09 as a new version with the same body (sha256 d2ff4e28b67e), then publish 01a27585-955f-73eb-ad3d-961ac315790d under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-b628-793b-9cac-07b2a4eb61d8",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-955f-73eb-ad3d-961ac315790d",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-955f-73eb-ad3d-961ac315790d",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:06.682257Z",
  "decisions": [],
  "description": "Re-author the change-control output 01a21bf9-ea76-7286-9cd8-e3127df29d09 as a new version with the same body (sha256 d2ff4e28b67e), then publish 01a27585-955f-73eb-ad3d-961ac315790d under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-b628-793b-9cac-07b2a4eb61d8",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-955f-73eb-ad3d-961ac315790d",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-955f-73eb-ad3d-961ac315790d",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:07.054270Z",
  "decisions": [],
  "description": "Re-author the candidate-solutions output 01a2220b-913f-72c0-867f-ab7c62fb9938 as a new version with the same body (sha256 ae720ebb30ae), then publish 01a27585-957d-73b3-967a-ed62f3ae6d7e under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-b7b3-77da-b075-462d21c11c51",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-957d-73b3-967a-ed62f3ae6d7e",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-957d-73b3-967a-ed62f3ae6d7e",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:07.054270Z",
  "decisions": [],
  "description": "Re-author the candidate-solutions output 01a2220b-913f-72c0-867f-ab7c62fb9938 as a new version with the same body (sha256 ae720ebb30ae), then publish 01a27585-957d-73b3-967a-ed62f3ae6d7e under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-b7b3-77da-b075-462d21c11c51",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-957d-73b3-967a-ed62f3ae6d7e",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-957d-73b3-967a-ed62f3ae6d7e",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:07.642389Z",
  "decisions": [],
  "description": "Re-author the project-wbs output 01a21f03-ba3e-75b4-9e73-aaaecdb6f636 as a new version with the same body (sha256 d396a4687074), then publish 01a27585-953d-7517-b610-f522dc1ae61f under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-b9fd-74bd-b0dc-11c16ba5783f",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-953d-7517-b610-f522dc1ae61f",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-953d-7517-b610-f522dc1ae61f",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:07.642389Z",
  "decisions": [],
  "description": "Re-author the project-wbs output 01a21f03-ba3e-75b4-9e73-aaaecdb6f636 as a new version with the same body (sha256 d396a4687074), then publish 01a27585-953d-7517-b610-f522dc1ae61f under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-b9fd-74bd-b0dc-11c16ba5783f",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-953d-7517-b610-f522dc1ae61f",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-953d-7517-b610-f522dc1ae61f",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:07.682031Z",
  "decisions": [],
  "description": "Re-author the pi-plan output 01a2220d-4ee3-76b9-a999-2a866ad61d68 as a new version with the same body (sha256 119b5ddd2d17), then publish 01a27585-94c7-738d-80d6-e24d0b480ef1 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-ba17-7cd2-8cfa-9269e6d8a181",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-94c7-738d-80d6-e24d0b480ef1",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-94c7-738d-80d6-e24d0b480ef1",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:07.682031Z",
  "decisions": [],
  "description": "Re-author the pi-plan output 01a2220d-4ee3-76b9-a999-2a866ad61d68 as a new version with the same body (sha256 119b5ddd2d17), then publish 01a27585-94c7-738d-80d6-e24d0b480ef1 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-ba17-7cd2-8cfa-9269e6d8a181",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-94c7-738d-80d6-e24d0b480ef1",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-94c7-738d-80d6-e24d0b480ef1",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:07.836257Z",
  "decisions": [],
  "description": "Re-author the system-demo output 01a2220d-71f0-743c-b498-fd44d2deaa8f as a new version with the same body (sha256 598e60361b43), then publish 01a27585-973b-7528-b3b2-d5912c4023d2 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-bab6-7c07-8457-df31f3306492",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-973b-7528-b3b2-d5912c4023d2",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-973b-7528-b3b2-d5912c4023d2",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:07.836257Z",
  "decisions": [],
  "description": "Re-author the system-demo output 01a2220d-71f0-743c-b498-fd44d2deaa8f as a new version with the same body (sha256 598e60361b43), then publish 01a27585-973b-7528-b3b2-d5912c4023d2 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-bab6-7c07-8457-df31f3306492",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-973b-7528-b3b2-d5912c4023d2",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-973b-7528-b3b2-d5912c4023d2",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:08.189220Z",
  "decisions": [],
  "description": "Re-author the benefits-diagram output 01a2220e-b4f7-76b1-bae9-ee8b48204367 as a new version with the same body (sha256 980b5cb97635), then publish 01a27585-9c60-730e-856e-4bf38ecbe17b under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-bc08-732a-bfdb-1bb5c7cecb4d",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-9c60-730e-856e-4bf38ecbe17b",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-9c60-730e-856e-4bf38ecbe17b",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:08.189220Z",
  "decisions": [],
  "description": "Re-author the benefits-diagram output 01a2220e-b4f7-76b1-bae9-ee8b48204367 as a new version with the same body (sha256 980b5cb97635), then publish 01a27585-9c60-730e-856e-4bf38ecbe17b under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-bc08-732a-bfdb-1bb5c7cecb4d",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-9c60-730e-856e-4bf38ecbe17b",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-9c60-730e-856e-4bf38ecbe17b",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:08.420406Z",
  "decisions": [],
  "description": "Re-author the gap-analysis output 01a2220b-a348-7183-be82-91c97111e4af as a new version with the same body (sha256 61fd350d37ec), then publish 01a27585-9497-73cf-9393-bce9c9f9cfca under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-bd11-7a66-a624-0816565588d0",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-9497-73cf-9393-bce9c9f9cfca",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-9497-73cf-9393-bce9c9f9cfca",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:08.420406Z",
  "decisions": [],
  "description": "Re-author the gap-analysis output 01a2220b-a348-7183-be82-91c97111e4af as a new version with the same body (sha256 61fd350d37ec), then publish 01a27585-9497-73cf-9393-bce9c9f9cfca under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-bd11-7a66-a624-0816565588d0",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-9497-73cf-9393-bce9c9f9cfca",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-9497-73cf-9393-bce9c9f9cfca",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:08.504698Z",
  "decisions": [],
  "description": "Re-author the epic output 01a220c0-5171-700f-ae4c-19f698453d77 as a new version with the same body (sha256 304a9c9774ed), then publish 01a27585-95b3-75ef-bafe-ff0dcd4aa20a under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-bd67-7752-92d2-e5e07e9b9cc6",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-95b3-75ef-bafe-ff0dcd4aa20a",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-95b3-75ef-bafe-ff0dcd4aa20a",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:08.504698Z",
  "decisions": [],
  "description": "Re-author the epic output 01a220c0-5171-700f-ae4c-19f698453d77 as a new version with the same body (sha256 304a9c9774ed), then publish 01a27585-95b3-75ef-bafe-ff0dcd4aa20a under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-bd67-7752-92d2-e5e07e9b9cc6",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-95b3-75ef-bafe-ff0dcd4aa20a",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-95b3-75ef-bafe-ff0dcd4aa20a",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:09.639539Z",
  "decisions": [],
  "description": "Re-author the candidate-solutions output 01a2220e-bdef-7710-8d6f-aae1a6c9ea2b as a new version with the same body (sha256 2d1229c9902a), then publish 01a27585-9bdf-755b-aa1c-ae32a4a1acbe under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-c1ef-7373-8727-29f62d6573bd",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-9bdf-755b-aa1c-ae32a4a1acbe",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-9bdf-755b-aa1c-ae32a4a1acbe",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:09.639539Z",
  "decisions": [],
  "description": "Re-author the candidate-solutions output 01a2220e-bdef-7710-8d6f-aae1a6c9ea2b as a new version with the same body (sha256 2d1229c9902a), then publish 01a27585-9bdf-755b-aa1c-ae32a4a1acbe under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-c1ef-7373-8727-29f62d6573bd",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-9bdf-755b-aa1c-ae32a4a1acbe",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-9bdf-755b-aa1c-ae32a4a1acbe",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:08.586952Z",
  "decisions": [],
  "description": "Re-author the pi-objectives output 01a2220d-5fbd-76c7-8c19-ffe646be077a as a new version with the same body (sha256 36c63fdec345), then publish 01a27585-97ed-72e2-8ff8-bfbd2d9388f4 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-be09-7f5c-a99e-74255daa7f98",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-97ed-72e2-8ff8-bfbd2d9388f4",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-97ed-72e2-8ff8-bfbd2d9388f4",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:08.586952Z",
  "decisions": [],
  "description": "Re-author the pi-objectives output 01a2220d-5fbd-76c7-8c19-ffe646be077a as a new version with the same body (sha256 36c63fdec345), then publish 01a27585-97ed-72e2-8ff8-bfbd2d9388f4 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-be09-7f5c-a99e-74255daa7f98",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-97ed-72e2-8ff8-bfbd2d9388f4",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-97ed-72e2-8ff8-bfbd2d9388f4",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:08.505433Z",
  "decisions": [],
  "description": "Re-author the inspect-adapt output 01a2220d-8452-7209-8fc0-edb6e872fa7e as a new version with the same body (sha256 886f74f06a74), then publish 01a27585-971f-71f3-9368-7457c409d0d1 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-bd88-7853-93e6-81da1a1e9012",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-971f-71f3-9368-7457c409d0d1",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-971f-71f3-9368-7457c409d0d1",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:08.505433Z",
  "decisions": [],
  "description": "Re-author the inspect-adapt output 01a2220d-8452-7209-8fc0-edb6e872fa7e as a new version with the same body (sha256 886f74f06a74), then publish 01a27585-971f-71f3-9368-7457c409d0d1 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-bd88-7853-93e6-81da1a1e9012",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-971f-71f3-9368-7457c409d0d1",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-971f-71f3-9368-7457c409d0d1",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:10.887252Z",
  "decisions": [],
  "description": "Re-author the benefits-diagram output 01a2220b-804e-71cf-86bb-6e500efb57c0 as a new version with the same body (sha256 8205d222404b), then publish 01a27585-9c8e-7038-a758-8826795ed12c under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-c68d-7ca4-aef8-004fa0d45420",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-9c8e-7038-a758-8826795ed12c",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-9c8e-7038-a758-8826795ed12c",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:10.887252Z",
  "decisions": [],
  "description": "Re-author the benefits-diagram output 01a2220b-804e-71cf-86bb-6e500efb57c0 as a new version with the same body (sha256 8205d222404b), then publish 01a27585-9c8e-7038-a758-8826795ed12c under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-c68d-7ca4-aef8-004fa0d45420",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-9c8e-7038-a758-8826795ed12c",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-9c8e-7038-a758-8826795ed12c",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:11.768451Z",
  "decisions": [],
  "description": "Re-author the gap-analysis output 01a2220e-c529-7466-8389-38b9de96664b as a new version with the same body (sha256 a8fcb9a92ce4), then publish 01a27585-9bf3-7598-b279-404a2062cc0e under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-ca0b-7641-9fed-02278604ed2f",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-9bf3-7598-b279-404a2062cc0e",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-9bf3-7598-b279-404a2062cc0e",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:11.768451Z",
  "decisions": [],
  "description": "Re-author the gap-analysis output 01a2220e-c529-7466-8389-38b9de96664b as a new version with the same body (sha256 a8fcb9a92ce4), then publish 01a27585-9bf3-7598-b279-404a2062cc0e under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-ca0b-7641-9fed-02278604ed2f",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-9bf3-7598-b279-404a2062cc0e",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-9bf3-7598-b279-404a2062cc0e",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:09:27.153355Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a21ca3-bfd4-739f-828d-4972d2b801ea as a new version with the same body (sha256 31bbaac8d94a), then publish 01a27585-94c8-7503-995d-11db4e1f1516 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27587-dada-7708-ae2b-10629f73cabb",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-94c8-7503-995d-11db4e1f1516",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-94c8-7503-995d-11db4e1f1516",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:09:27.153355Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a21ca3-bfd4-739f-828d-4972d2b801ea as a new version with the same body (sha256 31bbaac8d94a), then publish 01a27585-94c8-7503-995d-11db4e1f1516 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27587-dada-7708-ae2b-10629f73cabb",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-94c8-7503-995d-11db4e1f1516",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-94c8-7503-995d-11db4e1f1516",
  "version": 1
}
```
