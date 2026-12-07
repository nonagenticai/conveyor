---
document: merqi/M5T/wbs
version: 1
status: draft
project: M5T
category: project-wbs
owner: programme-manager
reviewer: SRO
review_date: 2027-01-15
---

# M5T — work breakdown structure

The delivery baseline: one node per part P1–P9. A node is accepted only by its named instrument
at the lane head, never by prose. The parts are serial because every action slice moves the same
registry, count and lock files. The unit is #1725 on the lane branch `issue/1725-m5t-definition`;
slices are commits and the PR opens once, at P9.

## Work packages

| ID | Work package | Artefacts and files | Owner | Acceptance command (or the gate that carries it) | Depends on |
|---|---|---|---|---|---|
| P1 | Decisions and ADR register: D10, the D7/D8 amendments, M5T-ADR-001/002/003 | `docs/plans/merqi/M0/decisions/D10-m5t-content-tool-estate.md`; `docs/plans/merqi/M5T/adr-register.md` | programme-architect | `python3 scripts/generate-standards.py --check-category adr-register` | S0 claim |
| P2 | SAFe inception: brief, inception analysis, architecture analysis, architecture design (the spec), typed UML artefacts and render, SoAW | `docs/plans/merqi/M0/briefs/M5T-content-tool-estate.md`; `inception-analysis.md`; `architecture-analysis.md`; `tool-estate-spec.md`; `statement-of-architecture-work.md`; `docs/architecture/m5t/` (manifest, two models, two artefacts) | solution-architect | `python3 -I scripts/model-artefacts.py --check --project M5T` then `--verify`; `python3 docs/design/scripts/build-docs.py --check` | P1 |
| P3 | Governance and contract: delivery-contract request, Phase-G compliance review, WBS, baseline, registers, change control | `delivery-contract.md`; `compliance-review.md`; `wbs.md`; `baseline.md`; `registers.md`; `change-control.md` | programme-manager | `python3 -I scripts/check-output-standard.py`; `bash scripts/ci/publish-standards.sh --check`; the live `architecture.contracts_get` read-back is pending the Board signature | P2 |
| P4 | M5T registered: seed row, live `development_projects` row, dossier/playbook/index, design pack | `seed/programme.json`; `seed/programme-definition.json`; the live project row; the dossier/playbook/index entries; the design pack | programme-manager | `bash scripts/ci/tests/merqi_m0_registration.sh`; `bash scripts/ci/build-design-pack.sh && node docs/design/scripts/check-coverage.cjs`; the live row read-back | P3 |
| P5 | Platform exposure and conveyor-tenant licences | licence tuples and their tests; ingress forward rules and the route registry (two estate repositories); the conveyor-tenant mint | platform owner | `GET https://api.nonagentic.ai/tts/health` = 200 and `/asr/health` = 200; a POST with the conveyor-tenant token = 200 | P3 |
| P6 | Registry substrate: migrations 0150 (expand) and 0151 (contract), store, vocabulary, `service_endpoint.get\|set\|list\|delete`, engine precedence, `produce.script` credential, `/settings/services` | `migrations/0150_*`, `migrations/0151_*`; `crates/store/src/tenant_service_endpoint.rs`; `crates/actions/src/service_endpoint/`; the invoke resolution; the web settings surface and its e2e | delivery sessions | the lane's GitHub-hosted preflight: store, action and RLS tests, the migration ledger and `--check-lock`, the settings e2e; `bash scripts/ci/gate-affected.sh` | P5; migrations head 0149 |
| P7 | Production core and delivery tools: `produce.brief`, `storyboard`, `still`, the shared compose transport, then `produce.qc` and `produce.deliver`; the asset phases bind to the existing `webscraper.scrape_bulk` and `media_discovery.search` (CR-M5T-004; `produce.render` deferred to M5V #1749) | `crates/actions/src/produce/`; `crates/produce/` pure modules; the mirror set per action in the same commit | delivery sessions | the lane preflight: registry count/name tests, phase-manifest test, the QC test, `parity_http_mcp`, the served-spec lock; `bash scripts/ci/gate-affected.sh` | P6 |
| P8 | Video, analysis and website: `media.generate_video` submit/poll transport and its stub contract test; `analyse.inspect\|assess\|extract_frames`; `produce.redesign`; the website blueprints; blueprint closure | `crates/actions/src/integrations/video.rs`; the analysis family modules; `crates/analysis/` rubrics; `crates/produce/blueprints/unresolved.json` | delivery sessions | the lane preflight: the stub contract test, the manifest test asserting `unresolved.json` empty, the egress allowlist and `scripts/check-egress.py`; `bash scripts/ci/gate-affected.sh` | P7 |
| P9 | Live proof, gates and the one PR | the verification table; the PR body with `Closes #1725`; the issue DoD | delivery sessions + programme-manager | `bash scripts/ci/gate-affected.sh`; `python3 scripts/ci/board.py --contract 1725`; the live proof table; the PR's CI and its merge | P5–P8 |

The exact final registry count is the registry test's, not this table's. Every action slice
includes its full mirror set in one commit: declaration plus `inventory::submit!`, OpenAPI, MCP,
manifest, `served-spec.lock.json`, `docs/design/data/actions.json`, registry counts/names,
`parity_http_mcp`, the egress allowlist when applicable, and the toolkit/provenance seed where
the action is a published tool.

## Acceptance

- A node is accepted by its named command or gate at the lane head; a result without a recorded
  run is `not measured`, never a pass.
- The Rust compile/lint verdict is the repository's GitHub-hosted preflight on the lane branch;
  no local compiling build is a gate. `bash scripts/ci/gate-affected.sh` is the diff-scoped
  pre-PR gate.
- A live part (the platform health checks, the token POST, the live proof) is accepted by a fresh
  verifier, never by the builder; a blocked call is recorded blocked, never invented.
- A node without an acceptance has no owner and is not in this baseline.

## Status

| Node | State at 2026-12-06 | Evidence |
|---|---|---|
| P1 | done on the lane | commit `5f4a705f2`; `adr-register.md` |
| P2 | committed except the two S3 drafts | commit `178343bc4` (brief, inception, spec, typed artefacts); `architecture-analysis.md` and `statement-of-architecture-work.md` are this session's uncommitted drafts; completes at the S3 commit |
| P3 | draft in this session | this set; the delivery contract and the compliance level are `pending #1725` |
| P4–P9 | planned | not started at this head |

## Links

- Plan: the M5T execution plan held with the owner; the unit is #1725
- Design: [tool-estate-spec.md](tool-estate-spec.md)
- Baseline: [baseline.md](baseline.md)
- Registers: [registers.md](registers.md)
- Change control: [change-control.md](change-control.md)
- Delivery contract: [delivery-contract.md](delivery-contract.md)
- Compliance review: [compliance-review.md](compliance-review.md)
