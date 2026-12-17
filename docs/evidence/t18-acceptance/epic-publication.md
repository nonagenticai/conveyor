# T18 — SAFe epic publication and fresh-snapshot proof (issue #2898, live-record half)

Measured 2026-12-16 against the live nonagentic tenant. The project `T18`
`01a20c80-b734-748a-b299-879ea19be681` is `active`, so SAFe §8.2 requires a published `epic`
document; the rework register carried the P1 package `std-safe-epic-t18:T18` ("SAFe artefact
absent: epic"). The governed path created, approved and published the document below.

`documents.compose` with `publishable: true` is refused by the engine (`409 publish_requires_gate`:
creation is never publication), as `scripts/publish_gate.py` documents. The governed sequence is:
compose a draft, `documents.request_publish`, open the `documents.publish` gate for
`document/<id>` with `approvals.request`, decide it as `conveyor-approver` under the published
owner-decision delegation, then `documents.publish` at the live `_version`.

## Live writes and read-backs

Every write ran through `python3 scripts/programme-record.py` with the pre-existing evidence file
`docs/evidence/t18-acceptance/epic/evidence.md`; raw outputs and read-backs are under
`docs/evidence/t18-acceptance/epic/readback/`, inputs under `.../epic/inputs/`.

| # | Action | Actor | Result | Read-back |
|---|---|---|---|---|
| 1 | `documents.compose` | `georgiedekker` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` | `01a27fd3-ea47-702b-a669-4e90a0d4cece` v1, category `epic`, unit `T18`, project T18, `publishable=false`, body sha256 `42a8f38871d93f6db619e85d33960f007e69bb38b4f411cd7e398f7703bd9abf` | `documents.get` returned the row with `created_by_name=georgiedekker` and the full 13,977-byte body (`compose.out`, `compose.json`, `compose-readback.json`) |
| 2 | `documents.request_publish` (If-Match 1) | `georgiedekker` | `publish_requested_at=2026-12-16T17:09:04.657983Z`, `published_at=null` | `documents.get` returned the same request timestamp (`request-publish.out`, `request-publish.json`) |
| 3 | `approvals.request` | `FR Test` `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | approval `01a27fd4-6c83-7f14-92cb-4076e5bccce9` pending, gate `documents.publish`, target `document/01a27fd3-ea47-702b-a669-4e90a0d4cece`, requester `FR Test` | `approvals.list` matched the pending row by id (`approval-request.out`, `approval-request.json`, `approval-request-readback.json`) |
| 4 | `approvals.decide` | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, `delegation_ref 01a2757e-5905-778d-bf46-25155d50a106` | approval status `approved`, version 2; decision `approve`, `decided_by_kind=rule`, `via={channel: internal, delegation_ref: 01a2757e-5905-778d-bf46-25155d50a106}` | `approvals.list` read back the approved gate with its single decision naming `conveyor-approver`; requester `FR Test` is distinct (`approval-decide.out`, `approval-decide.json`, `approval-decide-readback.json`) |
| 5 | `documents.publish` (If-Match 1) | `georgiedekker` | document `publishable=true`, `published_at=2026-12-16T17:09:45.863929Z`, `published_by_name=georgiedekker` | `documents.get` read back the published row; `meta.gate=01a27fd4-6c83-7f14-92cb-4076e5bccce9`, `meta.sha256=42a8f388...`, `meta.unit=T18` (`publish.out`, `publish.json`, `publish-readback.json`) |

The document body is `docs/evidence/t18-acceptance/epic/epic.md`: all nine epic-template headings
(`Epic`, `Features`, `Enablers`, `WSJF`, `Dependencies`, `PI objectives`, `Demo evidence`,
`Inspect & adapt`, `Links`) with content derived from T18's live rows (project, 13 destinations and
their specs, coverage record, five delivery units and issues, WBS WSJF inputs 9/7/10/5 → 5.2,
dependencies, tranche-4 PI objectives `01a27588-0364-7368-a1e5-b38a79d10423`, demo credit
`01a22405-c905-7e3f-a670-e5315b10abec`, lesson `01a22211-c87c-797e-868c-0830442f078b`, the
2026-12-16 reopen and the standing capability gaps).

## Fresh snapshot after publication

Built with the deployed snapshot binary (`--git-sha 5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`),
`generated_at 2026-12-16T17:09:45.863929Z`, `manifest_sha256
3be47a84b98cf3a012c9720cf901f716c6ee5c7d6fb0f3c7c6bbb96816dfb177`. The published document has
its rendered page `docs/output-01a27fd3-ea47-702b-a669-4e90a0d4cece.html` with the required
headings (saved in `epic/fresh/epic-page-headings.txt`).

`python3 scripts/verify-project.py --project T18 --snapshot <fresh>/data` (exit 1; receipt in
`epic/fresh/T18-receipt.json`, stdout in `epic/fresh/verify-project.out`):

| Check | Result | Detail |
|---|---|---|
| `T18-project` | PASS | project T18 is active (version 12) |
| `T18-baseline` | PASS | baseline `01a22405-2922-7b24-8caf-9a825acc6f07` approved |
| `T18-contract` | PASS | delivery contract `01a27f93-6aed-7d44-975a-0c39194a0909`, board decision `01a27f93-a9c4-7d3c-b1f8-a63be96bf575`, approver distinct from requester |
| `T18-review` | PASS | review `01a27f94-10ba-7d42-bf81-074009ae5d16` cites published delegation `01a2757e-5905-778d-bf46-25155d50a106` |
| `T18-waivers` | PASS | 0 active waivers |
| `T18-pi-cadence` | PASS | cadence `01a202a1-dbb9-7e49-b64a-cf97c3fab095`, refinement `01a202a2-2705-7392-a2d1-03ca2b3a174e` |
| `T18-pi-plan` | PASS | tranche-4 PI plan published |
| `T18-pi-objectives` | PASS | tranche-4 PI objectives published |
| `T18-wsjf` | PASS | 1 WBS node carries the four WSJF inputs |
| `T18-demo-credits` | PASS | 1 accepted deliverable has its demo credit |
| `T18-lessons` | PASS | lesson `01a22211-c87c-797e-868c-0830442f078b` |
| `T18-product` | PASS | no open P0 package |
| `T18-coverage` | PASS | `build-v2-coverage.py --check` exit 0 |
| `T18-capability` | FAIL (expected, sibling slice) | 12 named gaps: 9 destination specs without four-state cases (portfolio, meetings, programme, adm, documents, plan, operations, tools, studio); procedures has no happy publish path; improve route-stubs `kata.adopt`; adm asserts only the phase-advance refusal |
| `T18-artefact-standard` | **PASS** | no open standard artefact package for this project |
| `T18-rework` | **PASS** | no unresolved P0/P1 package for this project |
| `gate` | FAIL | only because `T18-capability` did not pass; `T18-artefact-standard` and `T18-rework` passed |

`python3 scripts/rework_register.py --snapshot <fresh>/data --outputs-dir <fresh>/docs --out <json>`
exit 0: 100 packages, 100 open; no package scoped or owned by T18; no `seed_live_drift:T18`
(summary in `epic/fresh/snapshot-evidence.json`). The package `std-safe-epic-t18:T18` is gone.

## `seed/programme.json` status

`seed/programme.json` has T18 `status: "closed"` while the live row is `active`, but the audit
emits no `seed_live_drift:T18` package: `scripts/audit-programme-conformance.py`'s
`acceptance_status("T18")` reads `acceptance/programme/T18.toml`'s pinned `T18-project`
`status = "active"` and exempts that difference by decision (lines 81–98, 1759–1778).
`scripts/ci/tests/seed_status_drift.sh` also explicitly requires T18's seed status to read
`closed`. The seed was therefore not changed; changing it would red the seed status drift check
without clearing any package.
