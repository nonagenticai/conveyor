---
document: merqi/M5T/statement-of-architecture-work
version: 1
status: draft
project: M5T
category: statement-of-architecture-work
phase: A
plateau: PSA
owner: programme-architect
reviewer: SRO
review_date: 2027-01-15
---

# M5T — Statement of Architecture Work

Status: Phase A contract, prepared 2026-12-06 on the M5T lane (`origin/main@d8bb574bb` plus the
claim commit `0870b1ef2`). It authorises the architecture work and the build under D10; it is not
approved until the Board or the owner signs it. No session signs a contract.

## Assignment

The Architecture Board assigns the M5T project to design and deliver the conveyor's content tool
estate under D2, D10, ADR 0007 and the owner's direction of 2026-12-06. The assignment authorises:
the service vocabulary and the resolution chain; the per-tenant service endpoint registry; the
catalogue of content actions and the one new video transport; the blueprint reconciliation; the
web settings surface; the programme registration and the full SAFe artefact set; and the live
proof against the verified public platform routes and the conveyor-tenant licence.

The assignment does not authorise: an edit to a legacy content repository; M5A–M5C flow
implementation (gated by M2); a platform change inside this repository (the platform prerequisite
is an external change set in two estate repositories or owner-applied); a local video service; a
second secret store, scheduler or mint; or a private host, repository slug or credential in the
public tree.

## Scope

**In — the nine parts P1–P9:**

| Part | Deliverable |
|---|---|
| P1 | D10, the D7/D8 amendments and the M5T ADR register |
| P2 | brief, inception analysis, architecture analysis, architecture design (the tool-estate spec), typed UML artefacts and render, this SoAW |
| P3 | delivery-contract request, Phase-G compliance review, WBS, baseline, registers, change control |
| P4 | M5T registered: seed row, live `development_projects` row, dossier/playbook/index, design pack |
| P5 | platform exposure and conveyor-tenant licences |
| P6 | tenant service endpoint registry: migrations 0150/0151, store, vocabulary, `service_endpoint.*` |
| P7 | production core (`produce.brief`, `storyboard`, `still`, shared compose transport) and the assets/QC/render/deliver actions |
| P8 | video (`media.generate_video` submit/poll), analysis actions, website family, blueprint closure |
| P9 | live proof, gates and the one PR |

**Artefacts expected by phase and plateau.** Preliminary and Phase A: the brief, the inception
and architecture analyses, this SoAW. Phase B: the reuse analysis and the typed UML component and
resolution models under `docs/architecture/m5t/`. Phase C: the tenant endpoint data entities —
migrations 0150/0151 and `crates/store/src/tenant_service_endpoint.rs` — and, in the same slice,
the canonical `docs/design/architecture/data-entities.json` and its generated ERD. Phase F: the
delivery contract request. Phase G: the compliance review against the live delivery contract.
The plateau is PSA for this assignment; the delivery design runs at HLD plus capability.

**Out.** A new crate, vendor SDK, Python service or external repository (Layout A); a second
secret store or dual-write; a commercial multi-provider registry (one URL and one token per
service per tenant is the v1 boundary); a local video service; a live video claim until a
provider or service is designated; any w2v repository edit or runtime dependency; M5A–M5C; and
any private reference.

## Responsibilities

| Role | Responsibility |
|---|---|
| Architecture Board / owner | approves this SoAW and the delivery contract; records one Phase-G compliance level; the owner designates an external video provider if a live video leg is wanted |
| SRO / sponsoring group | accepts the scope and the enabling-benefit status |
| programme-architect | owns the contract set and the Phase-G review; never signs its own contract or review |
| solution-architect | owns the analysis, the design, the typed artefacts and the contract request |
| programme-manager | owns the WBS, baseline, registers and change control; prepares the gates |
| quality-manager | owns the standards fixpoint, the closure evidence and the independent acceptance |
| delivery sessions (S1–S14) | own their slices and mirrors on the one lane; a seam change stops and asks the parent's owner |
| platform owner | owns the prerequisite: the licence tuples, the ingress forward rules, the route registry and the conveyor-tenant mint |
| BCM | owns the enabling-benefit status; M1 measures any candidate baseline |

## Acceptance criteria

1. D10 and the D7/D8 amendments are recorded as decision files, and the M5T ADR register passes
   its verifier (`python3 scripts/generate-standards.py --check-category adr-register`).
2. The artefact map is complete and checked: brief, inception, architecture analysis, architecture
   design, typed artefacts and render, SoAW, delivery contract request, compliance review, WBS,
   baseline, registers, change control, ADR register.
3. The typed artefacts pass `python3 -I scripts/model-artefacts.py --check --project M5T` and
   `--verify`; the design pack and pages build and check.
4. The registry carries the catalogue of `tool-estate-spec.md` §3: every new action has one
   destination, its declaration, OpenAPI, MCP, manifest, served-spec lock, design data, registry
   count/name, parity and egress rows in the same commit; the exact final count is the registry
   test's, not this document's.
5. The tenant endpoint registry is delivered as migrations 0150 (expand) and 0151 (contract) with
   the RLS policy, store, actions and engine precedence **tenant row → `CONVEYOR_EXTERNAL_<SERVICE>_URL`
   → unconfigured**; no dual-write and no second secret store; `produce.script` sends a credential.
6. Credentials are write-only end to end: no response, log or outbox event carries the value; the
   URL is ordinary configuration and may be shown.
7. The platform prerequisite is verified by its own checks: `GET https://api.nonagentic.ai/tts/health`
   and `/asr/health` return 200, and a POST with the conveyor-tenant token returns 200; the
   prerequisite is recorded as an external dependency, never absorbed into the conveyor diff.
8. `crates/produce/blueprints/unresolved.json` is empty at P8, or every remaining row is an
   explicit out-of-v1 entry with an owner decision; the video contract test runs against a local
   stub, and the live video leg is recorded **blocked** until a provider or service is designated.
9. The lane's gates are green at the delivery head: `bash scripts/ci/gate-affected.sh`,
   `python3 -I scripts/check-output-standard.py`, the standards check, the build-docs check, the
   design pack coverage check, the M5T registration test and `bash scripts/ci/no-private-refs.sh`;
   the Rust verdict is the repository's GitHub-hosted preflight/CI, not a local compiling build.
10. The delivery contract is live and approved by a distinct approver; the Phase-G review records
    exactly one level; one PR closes #1725 with the per-scenario evidence table.

## Contract

This document is the **Phase A Statement of Architecture Work**. It is not the delivery contract
and it is not the subject of the Phase-G review (#395; programme-architect skill). When the Board
acts, the SoAW enters the live record through `architecture.contracts_request` with kind
`statement_of_architecture_work`, `architecture.board_decide` records the Board's decision with a
`delegation_ref`, and `architecture.contracts_approve` is performed by a **distinct approver** —
never the requester.

Requested from the live record on 2026-12-07 under the owner's authorisation; the Board's
decision and the distinct approver's signature are recorded through `architecture.board_decide`
and `architecture.contracts_approve`, and the resulting contract id, version and approval date
are filled in below from the read-back, never invented. Approval of this SoAW authorises
Phases B–F; the separate [delivery contract](delivery-contract.md) authorises the build and is
the Phase-G subject.

| Slot | Content |
|---|---|
| Contract id | `01a25012-a693-774d-b5e4-13c7921f1ce0` |
| Version | 2 (row version at approval; the initial contract) |
| Approval date | 2026-12-07T10:35:37Z |
| Approver | `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), under the standing delegation `01a2021d-cca2-757c-bfc2-21bd4e4b6d85` |

## Links

- Brief: `../M0/briefs/M5T-content-tool-estate.md`
- Inception analysis: [inception-analysis.md](inception-analysis.md)
- Architecture analysis: [architecture-analysis.md](architecture-analysis.md)
- Architecture design: [tool-estate-spec.md](tool-estate-spec.md)
- ADR register: [adr-register.md](adr-register.md)
- Delivery contract: [delivery-contract.md](delivery-contract.md)
- Compliance review: [compliance-review.md](compliance-review.md)
- WBS, baseline, registers, change control: [wbs.md](wbs.md), [baseline.md](baseline.md),
  [registers.md](registers.md), [change-control.md](change-control.md)
- Unit: #1725; programme parent #1290
