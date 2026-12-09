---
document: merqi/M5T/baseline
version: 1
status: draft
project: M5T
category: project-baseline
owner: programme-manager
reviewer: SRO
review_date: 2027-01-15
---

# M5T — project baseline

Status: baseline v1, prepared 2026-12-06; it takes effect only when the delivery contract is
approved. The measurement base is **`origin/main@d8bb574bb`, 2026-12-06**, plus the claim commit
`0870b1ef2` on the lane branch `issue/1725-m5t-definition` in the lane worktree. The measurement
is fixed; the delivery head moves with each slice and is cited by the evidence, not by this
document. A baseline change is a change request (`change-control.md`), never an edit in place.
CR-M5T-004 (owner, 2026-12-07) amends the P7 scope: `produce.qc` and `produce.deliver` replace the
two asset actions and `produce.render`; the measured base above is unchanged.

## Scope

**Measured base** (the facts the scope is sized against; all measured on the base above):

| Fact | Measurement |
|---|---|
| Action registry | 714 actions = 684 internal + 30 external (`crates/actions/tests/registry.rs:165-166,1018`) |
| Migrations | baseline head 0143 (141 files); after the S14 renumber (CR-M5T-006), head 0157 (154 files) with M5T's migrations at 0156/0157 |
| Blueprints | sixteen as data; 20 unresolved phase rows in `crates/produce/blueprints/unresolved.json` |
| Programme counts | 54 projects / 55 created / 53 boards, moving to 55/56/54 when the M5T seed row lands |
| Transports | twelve allowlisted files (`crates/api/tests/externals_declared.rs`); `scripts/check-egress.py` is the gate |
| Platform | `/image-gen/` exposed to the `conveyor` app; `/tts/` and `/asr/` have no forward rule; no video route |
| Lane | branch `issue/1725-m5t-definition`, worktree `.worktrees/issue-1725`, claim `0870b1ef2`, no PR |

**Scope baseline — in.** The nine parts P1–P9 and the files in `wbs.md`: the decisions and ADR
register; the SAFe inception set; the delivery contract request, compliance review, WBS, baseline,
registers and change control; the programme registration; the platform exposure and
conveyor-tenant licences (an external change set, tracked as a dependency); the registry substrate
(migrations 0157/0158, store, actions, engine, web); the production tools and the QC/delivery
actions, with the asset phases binding to the existing scraper/media actions and `produce.render`
deferred to M5V (#1749, CR-M5T-004); the video transport and the analysis/website actions; the
blueprint reconciliation; and the live proof with one PR.

**Scope baseline — out.** Any new crate, vendor SDK, Python service or external repository
(Layout A); a second secret store or dual-write; a commercial multi-provider registry (one URL
and one token per service per tenant); a local video service; any live video claim until a
provider or service is designated; any w2v repository edit or runtime dependency; M5A–M5C (gated
by M2); and any private host, slug or credential.

## Schedule

Stage order and gates, not calendar dates. The sequence is serial because every action slice
moves the same registry, count and lock files.

| Stage | Session | Delivers | Gate to leave the stage |
|---|---|---|---|
| S0 | contract + charter | #1725 contract, live M5T project row | `board.py --contract` and `--dor` exit 0; charter id recorded |
| S1 | decisions | D10, D7/D8 amendments, ADR register (P1) | ADR verifier |
| S2 | inception | brief, inception analysis | output standard |
| S3 | architecture | architecture analysis, design, typed artefacts and render, SoAW (P2) | `model-artefacts.py --check --verify`; build-docs |
| S4 | governance | contract request, compliance review, WBS, baseline, registers, change control (P3) | the docs gates; the contract is `pending` until signed |
| S5 | platform + licences | licence tuples, ingress forward rules, route registry, conveyor-tenant mint (P5) | health 200 on `/tts/` and `/asr/`; token POST 200 |
| S6 | registry substrate | migrations 0157/0158, store, vocabulary, `service_endpoint.*` (P6) | store/action/RLS tests; ledger and lock |
| S7 | registry engine + web | invoke precedence, `produce.script` credential, `/settings/services` e2e | tenant row wins; e2e green |
| S8 | production core | `produce.brief`, `storyboard`, `still`, shared compose transport (P7) | registry counts; phases |
| S9 | QC/delivery and asset-phase reuse | `produce.qc`, `produce.deliver`, the asset phases bound to `webscraper.scrape_bulk`/`media_discovery.search` (P7) | counts; QC test; phases |
| S10 | video | `media.generate_video` submit/poll transport, stub contract test (P8) | contract test; live leg blocked |
| S11 | analysis/website | `analyse.inspect\|assess\|extract_frames`, `produce.redesign`; website blueprints (P8) | counts; documents |
| S12 | closure | `unresolved.json` empty, manifest, served-spec lock, all mirrors | registry green; lock green |
| S13 | live proof | the public platform routes, the licences, the local GPU image path, the video stub/blocked leg | the proof table |
| S14 | gates + PR | the full gate, the issue DoD, one PR | PR `Closes #1725`; CI and merge |

The design gate opens only on the live approved delivery contract; the Phase-G review follows the
build evidence. The platform prerequisite gates S13's live proof, not the build slices. M2 gates
M5A–M5C, not M5T.

## Cost

- **One lane, one PR.** All slices are commits on `issue/1725-m5t-definition`; the PR opens once,
  at P9. The CI budget is the PR's full run and its merge, plus at most one fix run after a red;
  preflight dispatches on the lane are the compile loop and are not counted.
- **No new runtime or service cost in this repository** beyond the two migrations and the action
  catalogue. The platform prerequisite is two small change sets in estate repositories (or
  owner-applied); no new cluster service, host or route beyond the two forward rules.
- **No token-spend KPI** (owner decision 2026-11-25). The cost baseline is the S0–S14 session
  sequence, the file/action delta in `wbs.md`, and the lane's CI budget — not a spend target.
- The benefit is enabling, not direct: tenants can register their own content services and run the
  blueprints end to end. M1 measures any candidate baseline; the benefit is never claimed as a
  realisation by this project.

## Approval

**Approved 2026-12-07.** The owner authorised this approval and the four related governance
decisions in this session's AskUserQuestion; the decision is recorded by the designated
`conveyor-approver` seat under the standing delegation `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`,
never as an invented human signature.

- This baseline v1 is approved with the inception set, against the live delivery contract
  `01a25038-232f-7a77-8011-d7aef90d4267` (live 2026-12-07).
- The approver is a distinct seat: the programme-manager prepares, the Board/owner decides, and
  the decision records the decider and the date.
- A change to scope, schedule or cost goes through `changes.request` (`change-control.md`) and,
  once approved, a re-baselined version of this document; the approved version is immutable.
- The approval is recorded 2026-12-07; the Phase-G review is recorded against the live delivery
  contract in this session.

## Links

- Unit: #1725; programme parent #1290
- WBS: [wbs.md](wbs.md)
- Registers: [registers.md](registers.md)
- Change control: [change-control.md](change-control.md)
- Delivery contract: [delivery-contract.md](delivery-contract.md)
- Architecture analysis: [architecture-analysis.md](architecture-analysis.md)
- Design: [tool-estate-spec.md](tool-estate-spec.md)
