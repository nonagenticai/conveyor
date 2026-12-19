# ArchiMate decision pack — delivery-readiness review

> **REVIEW RECORD — historical, not a decision.** This document is the delivery-readiness review written on 2026-12-19 **before** the audit's final fixes; it is kept as the review trail, not as a decision. **Verdict as written:** "not yet split-ready" (unit skeletons not issue-contract bodies; 2 migrations mis-numbered; 17 owner rows unsigned). **Disposition:** all must-fix/should-fix items were applied in `04-consistency-audit.md` §8 (M-1…M-13 + §4 corrections) and §9 (MF-1…MF-5, SF-1…SF-8, NT-1…NT-2); the post-review corrections to this record (canonical set amended to **14 units** with C-U9 per MF-4, migrations **0226/0227/0228**, `04-originals/` decks present, 16 source files, stale line refs) are logged in `04-consistency-audit.md` §10. **Current status:** the decisions are complete and **owner sign-off is pending** — see the top-level `DECISION-REGISTER.md` for the decision rows and `UNITS.md` for the canonical unit set. Since the review, splitting waits only on owner sign-off and the unit contract bodies.

**Reviewer:** fresh, read-only, 2026-12-19. **Evidence:** the package markdown files (`00-decisions/`, `01-prior/`, `02-inputs/`, `03-sources/`; read) against `origin/main` `719bff5352` (one commit ahead of the docs' `d1e3b86951`; verified by `git show origin/main:<path>`). **Verdict:** the three decisions agree on the design after audit §8; **not yet split-ready**: the unit skeletons are not issue-contract bodies, 2 migrations are mis-numbered against current `main`, and 17 owner rows are still unsigned. Splitting is safe only after the checklist in §3.

## 1. Unit inventory, dedupe, canonical set

All 26 proposed units across P §5, C §6, D §7, R §8 (line ranges quoted in the original review were measured at the pre-package filenames and are superseded; resolve by section). P=principle doc, C=capability doc, D=data-arch doc, R=prior report. Migration ids `0217`–`0219` in the tables below are the originally proposed ids; the applied decisions use **`0226`–`0228`** (see §6 and `04-consistency-audit.md` §9–§10).

| Proposal | One line | Source | Proposed deps | Overlap / verdict |
|---|---|---|---|---|
| P-U1 | Publish PF-1 v5 (AP-01…20), snapshot, SPEC §3 projection, re-issue receipt | P §5 | — → P-U2 | KEEP; absorbs R CU0 principle half; live Board act needed |
| P-U2 | Namespace/ID migration to AP-## + `check-principles.py` lint | P §5 | P-U1 | KEEP; shares docs with C-U0 and data docs with P-U3/DU5 |
| P-U3 | Derivation/realization refresh (20 entries, B1–B6) + phase-gate refusal + evidence paths | P §5 | P-U2 | KEEP + **merge DU5** (same retired-script/evidence work) |
| C-U0 | Capability definition & catalogue reconciliation docs; §8.2/D79; re-point framework map | C §6 | O-1,O-2,O-4 | KEEP; absorbs R CU0 capability half; shares SPEC/architecture docs with P-U1 |
| C-U1 | Materialise C-01…C-22 rows under 7 domains (migration + seed) | C §6 | C-U0, DU2, DU3 | **MERGE DU2 + DU3 into C-U1** (3-way duplicate; C-U1 not otherwise independent) |
| C-U2 | Trace bridge: `trace_link` END_TYPES 10→18 (code only) | C §6 | none | = R CU1. KEEP; owns D §4.4 trace-end code; no DU owns it |
| C-U3 | Model-backed ADM artefacts + phase staleness + Board `subject_kind='model'` | C §6 | none | = R CU2. KEEP; scenario set omits board/model + view-mismatch rows |
| C-U4 | Join anchors + strategy/campaign fields + strict `campaign.create` + `campaign.get\|list` | C §6 | C-U2, O-7 | = R CU3. KEEP + **merge DU1** (its migration/data-catalogue half) |
| C-U5 | `benefits.trace` read + `benefit_link` text-ref resolution | C §6 | C-U2, C-U4 | = R CU4. KEEP + **merge R CU8** (read-time resolution per D §3.3; R CU8 says "backfill" — resolve) |
| C-U6 | Conveyor's own Motivation/Strategy model (live) + Phase A/B artefacts | C §6 | C-U2,C-U3,C-U4,C-U5,C-U7 | = R CU7 extended. KEEP + **merge DU6** (committed mirror + binding check) |
| C-U7 | `strategy-architect` skill + viewpoint table + allowlist tests | C §6 | C-U2,C-U4,C-U5 | = R CU6. KEEP; role/skill table rows owner-applied (O-8) |
| DU1 | Migration 0217 join anchors + data-catalogue registration | D §7 | none | **MERGE into C-U4**; its title "CU3/CU4" mis-aliases (should C-U4/CU3) |
| DU2 | Domain vocabulary 9→7 (migration 0218) + code/tests | D §7 | C-U0 | **MERGE into C-U1** |
| DU3 | `seed/capability-catalogue.json` + `seed_catalogue` create-only import | D §7 | DU2 | **MERGE into C-U1**; also owns C-U1 cap-cat-1/3/4 acceptance |
| DU4 | Contract migration 0219 drop `business_capability` | D §7 | DU3 live + release; C-U0 | KEEP (Phase 4, late); needs renumber |
| DU5 | Data-architecture evidence truth (retired generator, coverage, counts) | D §7 | none | **MERGE into P-U3** (overlaps `principles-der-1` + P-U2's data-doc edits) |
| DU6 | Committed model mirror + binding-completeness check | D §7 | C-U2/CU1, C-U6/CU7, DU3 | **MERGE into C-U6** (its verify overlaps `arch-model-2/4`) |
| R CU0 | Principle namespace + spec-drift reconciliation | R §8 | owner decisions 1–2 | **SPLIT**: principle half → P-U1, capability half → C-U0 |
| R CU1 | Trace bridge | R §8 | none | ≡ C-U2 |
| R CU2 | Model-backed ADM artefacts | R §8 | none | ≡ C-U3 |
| R CU3 | Strategy/campaign join 0217 | R §8 | CU1, dec. 3–6 | ≡ C-U4 (≡ DU1) |
| R CU4 | `benefits.trace` | R §8 | CU1, CU3 | ≡ C-U5 |
| R CU8 | Resolve `benefit_link` text refs | R §8 | CU1, CU3 | **MERGE into C-U5**; skeleton only (no scenarios) |
| R CU6 | Strategy-architect skill | R §8 | CU1, CU3, CU4 | ≡ C-U7 |
| R CU5 | Console "Motivation & Strategy" tab + benefit rail | R §8 | CU2, CU4 | KEEP as **C-U8** (orphan alias); **missing blocking dep C-U4** (counts need a linked campaign) |
| R CU7 | Conveyor's own Motivation & Strategy model | R §8 | CU1–CU6 | ≡ C-U6 (extended) |
| PT-1 / PT-2 | Baselines BL-01…05; 100 compliance reviews | R §7/§8 | — | NOT delivery units (governed programme work); keep out of the rollup split |

**Recommended canonical set — 14 issue-sized units** (absorbs the 26 proposals; 13 collapses, 1 new: **C-U9**, added by `04-consistency-audit.md` §9 MF-4 and defined in C §6 and the `INDEX.md` canonical unit table; this review as originally written listed 13; C-U4/C-U6 dependencies and C-U6 wave follow C §6 and `INDEX.md`):

| Canonical | Absorbs | One-line scope | Depends (issue) | Wave |
|---|---|---|---|---|
| P-U1 | P-U1, R CU0(a) | PF-1 v5 catalogue/snapshot/SPEC §3/receipt | — (sign-off precondition) | 1 |
| C-U0 | C-U0, R CU0(b) | Capability reconciliation docs + map re-point | P-U1 (shared docs) | 1b/2 |
| P-U2 | P-U2 | AP-## migration + citation lint | P-U1, C-U0 | 2 |
| P-U3 | P-U3, DU5 | Derivation/realization, gates, evidence truth | P-U2 | 3 |
| C-U1 | C-U1, DU2, DU3 | 9→7 domain migration + C-01…C-22 seed import | sign-off (O-1…O-4,O-9,O-11,O-12,D-3) | 1 |
| C-U2 | C-U2, R CU1 | `trace_link` ends 10→18 + tests | — | 1 |
| C-U3 | C-U3, R CU2 | Model-backed artefacts, staleness, Board model | — | 1 |
| **C-U9** | **new (MF-4)** | **Publish programme Motivation/Strategy model core (COA-01…07, VS-01…03 + ST-01…14, 21 active capability elements, Motivation spine, AP-01…20; no campaign/benefit bindings)** | **C-U1, C-U2, C-U3, P-U1** | **2** |
| C-U4 | C-U4, DU1, R CU3 | Join migration + strict campaign + `campaign.get\|list` | C-U2, C-U1, C-U9 (shared `migrate.rs`/data catalogue) | 2 |
| C-U5 | C-U5, R CU4, R CU8 | `benefits.trace` incl. text-ref resolution | C-U2, C-U4 | 3 |
| C-U7 | C-U7, R CU6 | Strategy-architect skill + viewpoints | C-U2, C-U4, C-U5 | 3 |
| C-U6 | C-U6, R CU7, DU6 | Programme model live + mirror/binding check | C-U9,C-U2,C-U3,C-U4,C-U5,C-U7,C-U1,P-U1 | 4 (after C-U7) |
| C-U8 | R CU5 | Console tab + benefit rail + Playwright | C-U3, C-U4, C-U5 | 3 |
| DU4 | DU4 | Drop `business_capability` after one release | C-U0, C-U1 live in a release | 4 |

**Dependency table (parallel vs sequential).**

| Wave | Can run in parallel | Sequential precondition |
|---|---|---|
| 1 | P-U1 · C-U1 · C-U2 · C-U3 | none (after owner sign-off in §3) |
| 1b/2 | C-U0 (after P-U1) · P-U2 (after C-U0) · C-U9 (after C-U1+C-U2+C-U3+P-U1) · C-U4 (after C-U2+C-U1+C-U9; file-sequenced with C-U1) | C-U1→C-U4 share `crates/store/src/migrate.rs`, `data-entities.json`, `data-architecture.md` → cannot be parallel PRs |
| 3 | C-U5 (after C-U4) · C-U7 (after C-U5) · C-U8 (after C-U3, C-U4, C-U5) · P-U3 (after P-U2) | C-U5 follows C-U4; C-U7/C-U8 follow C-U5 |
| 4 | C-U6 (after C-U9+C-U5+C-U7) · DU4 | C-U6 is last of the code chain; live authoring; DU4 after C-U1/C-U4 shipped and one release |

Critical paths: **(a)** P-U1 → C-U0 → P-U2 → P-U3; **(b)** C-U2 → C-U9 → C-U4 → C-U5 → C-U7 → C-U6; **(c)** C-U1 → C-U9 → C-U4.

## 2. Template compliance (contract: `origin/main:docs/plans/03-DELIVERY.md` L90-188, `.github/ISSUE_TEMPLATE/unit.md`, `scripts/ci/issue_contract.py` L61-130)

Required sections (`CONTRACT_SECTIONS`): Goal · Programme · References · Baseline · User story · Parts and acceptance criteria · Dependencies · Definition of ready · Definition of done (+ Plan/audit source, Current state measured, Out of scope, Deployment prerequisite, Open questions, Evidence at completion). Story regex requires literal `so that` (`issue_contract.py:112`); scenarios need own-line `@verify=<id>` + `Scenario:` + `Verify:` per `### P<n>` part; `Verify:` must route to an executable artifact since 2026-12-15; `live:`/`produced:` needs `acceptance-blocked-by #N` since 2026-12-16; INVEST with own evidence; DoD table one row per `@verify`, evidence filled.

**Gap codes (12 classes, 149 unit×class instances across 14 canonical units; 138 across the original 13 before C-U9):** G1 Goal+Plan/audit source · G2 Programme table values (Tranche/Brief/ADM phase/plateau/Benefits) · G3 References table + Baseline `main@sha`/date/blob shas · G4 Current state (measured) table · G5 story lacks literal `so that` · G6 no `### P<n>` Gherkin `Feature:`/`Scenario:` with `Verify:` per scenario · G7 no INVEST six rows with own evidence · G8 no per-scenario DoD table · G9 no typed Dependencies table (`blocked-by`/`blocks`/`related`, issue #, source) · G10 no action/schema acceptance (registry, `parity_http_mcp`, `served-spec.lock.json`, `actions.json`, design-pack index) · G11 no Out of scope / Deployment prerequisite / Open questions / Evidence at completion, labels, rollup sub-issue link, live gate · G12 `board.py --contract-body`/`--dor` not run; split justification (repo rule: ≤5 splits / package issues, `issue-create` §4).

| Canonical | Source of skeleton | Missing gap codes |
|---|---|---|
| P-U1 | P §5 story + 4 `@verify` bullets | G1,G2,G3,G4,G5,G6,G7,G8,G9,G11,G12 (partial G10 n/a) |
| C-U0 | C §6 story + 4 bullets + "Depends: O-1,O-2,O-4" | G1,G2,G3,G4,G5,G6,G7,G8,G9,G11,G12 |
| P-U2 | P §5 story + 4 bullets | G1,G2,G3,G4,G5,G6,G7,G8,G9,G11,G12 |
| C-U1 | C §6 + DU2 + DU3 stories + 12 bullets + DoD lines | G1,G2,G3,G4,G5,G6,G7,G8,G9,G10,G11,G12 |
| C-U2 | C-U2 4 bullets + prior CU1 (Gherkin, INVEST, DoD prose, deps) | G1,G2,G3,G4,G6,G8,G9,G10,G11,G12 |
| C-U3 | C-U3 4 bullets + prior CU2 (Gherkin, INVEST, DoD prose) | G1,G2,G3,G4,G6,G8,G9,G10,G11,G12 |
| C-U9 | C §6 C-U9 story + 3 `@verify` bullets (new, MF-4; no prior skeleton) | G1,G2,G3,G4,G5,G6,G7,G8,G9,G11,G12 |
| C-U4 | C-U4 4 bullets + DU1 4 bullets/DoD + prior CU3 | G1,G2,G3,G4,G5,G6,G8,G9,G10,G11,G12 |
| C-U5 | C-U5 4 bullets + prior CU4; R CU8 skeleton has no scenarios | G1,G2,G3,G4,G5,G6(partial: CU8 rows),G8,G9,G10,G11,G12 |
| C-U7 | C-U7 3 bullets + prior CU6 (Gherkin, INVEST, DoD prose) | G1,G2,G3,G4,G5,G6,G8,G9,G11,G12 |
| C-U6 | C-U6 4 bullets + DU6 4 bullets/DoD + prior CU7 | G1,G2,G3,G4,G5,G6,G8,G9,G11,G12 |
| C-U8 | prior CU5 (Gherkin, INVEST, DoD prose) | G1,G2,G3,G4,G6,G8,G9,G11,G12 |
| P-U3 | P-U3 4 bullets + DU5 4 bullets/DoD | G1,G2,G3,G4,G5,G6,G7,G8,G9,G11,G12 |
| DU4 | DU4 3 bullets + DoD line | G1,G2,G3,G4,G5,G6,G7,G8,G9,G11,G12 |

Notes for the splitter: every decision-doc skeleton is a **unit proposal, not an issue body**; all P/C/D story lines (incl. C-U9) use `so` or omit the clause (C-U3…C-U7 and C-U9 omit it), so every story must be rewritten with `so that` or taken from the prior report/analysis (which already has valid `so that` stories for CU1–CU7). `cargo test -p conveyor-api --test togaf_architecture_phases` (prior CU2.4) exists (`crates/api/tests/togaf_architecture_phases.rs`; package `conveyor-api` at `crates/api/Cargo.toml:2`); `trace_link_ends`, `strategy_join`, `campaign_join`, `benefits_trace`, `architecture_destination` targets exist only as "to create" — mark them and verify the crate (`crates/actions/tests` vs `crates/store/tests`).

## 3. Owner decisions blocking units

Deduped from P §6, C §7, D §8, audit §7, R §10 (line numbers quoted in the original review are superseded; resolve by section).

| Decision | Blocks | Blocks issue creation / delivery |
|---|---|---|
| 1. PF-1 v5 AP-01…AP-20 text/IDs, decision row, adoption date (P §6; D-1; audit 1) | P-U1 (live artefact/Board), P-U2, P-U3 | creation (shapes catalogue snapshot/SPEC) + delivery (Board receipt) |
| 2. DP-1…DP-13 fold into v5 now vs crosswalked domain extension (P §6; D-1; audit 2) | P-U1, P-U2 | creation |
| 3. Waiver for live compliance reviews still citing old `P#` (P §6; audit 3) | P-U3 (compliance scenario) | delivery only (waiver later) |
| 4. C-01…C-22, 7 domains, one-definition-two-usages, adoption date (C O-1…O-4; D-2; audit 4) | C-U0, C-U1, C-U3/C-U6 | creation |
| 5. O-5 SAFe `value_stream` row ↔ element pair; stages/COA model-only (C §7; audit 5) | C-U2, C-U1, C-U6 | creation |
| 6. O-6/D-5 catalogue as planning unit, 17 projects stay, `capabilities.portfolio`, Board `subject_kind='model'` (audit 6) | C-U3, C-U1, C-U6 | creation |
| 7. O-7/D-5 `0226` anchors, strict `campaign.create`, conveyor SoR (audit 7; R dec. 3–6; incl. R dec. 4 "approved strategy set" definition) | C-U4, C-U5, C-U8 | creation |
| 8. O-8 `strategy-architect` skill + role/skill table rows (audit 8) | C-U7 | creation (skill); delivery (owner-applied role rows) |
| 9. O-9/D-9 AP-03 + AP-12 seed bootstrap: draft+publish vs owner exception (P §6a; audit §8 item 14) | C-U1 | creation |
| 10. O-10/D-10 AP-11 dual representations + canonical `meta.principles` rule (P §6b) | C-U1, C-U6, C-U4 (links) | creation |
| 11. O-11/D-11 AP-09 C-11 DEFERRED, not seeded active until M3 (P §6c) | C-U1 | creation |
| 12. O-12/D-12 AP-04 instrument/noise band for `benefits.trace`, `capabilities.portfolio`, seed (P §6d) | C-U1, C-U5, C-U6 | creation; if deferred → delivery |
| 13. D-3 `0227` delete legacy 9 rows vs hide (D §8; audit 9) | C-U1 | creation |
| 14. D-4 per-tenant seed for every active tenant (C O-3; D-4; audit 10) | C-U1 | creation (confirm); delivery (live tenants) |
| 15. D-6 `0228` timing ≥1 release + tenant-unique code (D §8; audit 11) | DU4 | delivery (create as blocked) |
| 16. D-7 retired `build-programme-seed.py` / `coverage.json` build product (D §8; audit 12) | P-U3 | confirm before creation (docs already recommend) |
| 17. D-8 no entry trace end / no trace meta column (D §8; audit 13) | P-U2, C-U2, C-U6 | creation |
| R dec. 9 (profile stays permissive), dec. 10 (content provenance deferred) | none | not blocking — record as answered/deferred |

**Minimal sign-off checklist (in order; sign, then split):**
1. Adopt PF-1 v5 (AP-01…AP-20 text/IDs, adoption date) and decide DP-1…DP-13 fold vs crosswalked (rows 1–2).
2. Adopt C-01…C-22, the 7 L1 domains, and "one definition, two usages" + adoption date (row 4).
3. Confirm O-5 (value_stream pair; stages/COA model-only) and D-8 (no entry end/meta) (rows 5, 17).
4. Confirm O-6/D-5 (planning unit, Board model subject, `capabilities.portfolio`), O-7 (anchors, strict campaign, SoR; record the "approved strategy set" rule from R dec. 4) — unlocks C-U3/C-U4/C-U5/C-U8 (rows 6–7).
5. Confirm O-8 (skill + owner-applied role rows) — unlocks C-U7 (row 8).
6. Confirm O-9…O-12/D-9…D-12 (AP-03/AP-11/AP-09/AP-04) and D-3, D-4, D-6, D-7 — unlocks C-U1, DU4, P-U3 (rows 9–15).
7. Note D-7 confirmed and the old-P# waiver (row 3) as a delivery-only follow-up; record R dec. 9–10 as answered/deferred. Then split.

## 4. Traceability (spot-checked across P, C, D, audit, R, Agent A/B; `origin/main`)

| Family | Defined in | Cited in | Verdict |
|---|---|---|---|
| AP-01…AP-20 | P §2a/§2b (all 20) | C §3b cites 17/20 (AP-05, AP-07, AP-12 uncited — no phantom IDs); D cites 7; audit §5 all classes; R pre-namespace (P1–P11/PF-1 P1–P10) | Consistent; 3 APs have no capability row citation (non-blocking) |
| C-01…C-22 | C §3a/§3b (all 22); 7 domains | D cites C-01/C-11/C-18…22; P cites C-01/C-11/C-22; R says C-01…C-17 | Consistent; R superseded |
| 7 domain codes | C §3 L42; D §3.3 L82 | identical in both; 9→7 map covers all 9 old codes | Consistent |
| VS-01…03, ST-01…14, COA-01…07 | Agent A §3.10–3.11 | C §3b (all 14 ST, 3 VS), D §3.1/§3.4, R | Consistent; C-21 leaves OUT-04→GO-01 vs GO-04 conflict open |
| G-01…G-12 | Agent A §5 | R cites 11 (omits G-08); P G-04/G-06; C G-06/G-07/G-10/G-12; D none | Consistent after G-12 correction; R still carries wrong G-12 "restore coverage.json" |
| CU0…CU8 | R §8 | C maps CU0→C-U0, CU1→C-U2, CU2→C-U3, CU3→C-U4, CU4→C-U5, CU6→C-U7, CU7→C-U6; CU5/CU8 un-mapped; C-U1 new | Fully mapped only after §1 merges; C tables still mix bare `CU#` aliases (§3a/§4/§5/§7) |
| PT-1/PT-2 | R §7/§8 | C §7, D §6 | Consistent; not delivery units |

**Residual divergences to resolve at split time:** (1) R (prior) still says 17 capabilities, one migration `0217`, "restore `coverage.json`" (§7; line ref in the original review is superseded) — mark R superseded except CU5/CU8 detail; (2) R CU8 says "backfill/resolve procedure", D §3.3 says read-time resolution, no backfill — adopt D, merge into C-U5; (3) C-U6 vs C-U8 dependencies: R CU5 omits CU3 (=C-U4) though its counts need a linked campaign; (4) C §5 assigns `capabilities.portfolio` to "C-U1/C-U6" — assign to exactly one (recommend C-U1); (5) D §4.4 code-only changes (trace ends, Board model, artefact validation, campaign/strategy, reads) have no DU owner — owned by C-U2/C-U3/C-U4/C-U5; (6) D DU1 title says "DU3/CU4" — should be C-U4/CU3; (7) C-U3 scenarios omit Board `subject_kind='model'` and prior CU2.3 view-mismatch; (8) baseline/ids: docs cite `d1e3b86951`, `origin/main` is `719bff5352`; `migrate.rs:906-919` shows `0223`–`0225` landed and notes "memory lane takes 0217-0222" — **0217/0218/0219 are stale; next free is 0226**.

## 5. First wave and sequential chains (after sign-off)

| Session | Issue | Reads |
|---|---|---|
| S1 | P-U1 | P §1-§4, §6, audit §8; SPEC §3/§8.1; `architecture_phase_review.rs`; `architecture_reissue_evidence.sh`; `conveyor-gate-approval` |
| S2 | C-U2 | C §3d/§6, D §4.4; `crates/store/src/trace_link.rs`, `model.rs:1353`; Agent B CU1 |
| S3 | C-U3 | C §6, D §4.4; `crates/actions/src/architecture.rs`, `store/src/architecture.rs`; Agent B CU2 |
| S4 | C-U1 | C §3/§5/§7, D §4.2/§5; `capability_domain.rs`, `capability.rs`, `provisioning.rs`, `seed/`; C O-9/O-11/O-12 |

Then: **chain A (docs)** C-U0 → P-U2 → P-U3 (one session each; shared files force sequence); **chain B (code)** C-U9 → C-U4 → C-U5 → C-U7 → C-U6; **C-U8** after C-U5; **DU4** last. Every session reads `docs/plans/03-DELIVERY.md` § Issue content contract, `.github/ISSUE_TEMPLATE/unit.md`, `.claude/skills/issue-create/SKILL.md`, `.claude/skills/bdd-delivery/SKILL.md`, SPEC §5.8, and re-verifies its refs at `origin/main`.

## 6. Gaps to close before splitting

| Gap | Measured fact | Fix before split |
|---|---|---|
| Baseline stale | docs measured at `d1e3b86951`; `origin/main` = `719bff5352` (#3045) | re-baseline; record `main@<sha>`, date, blob shas |
| Migration ids | `0217`–`0222` noted taken by memory lane (`migrate.rs:908-909`); `0223`–`0225` exist (main's own migrations) | applied mapping: **`0226` = C-U4** (strategy/architecture join anchors) / **`0227` = C-U1** (capability domain vocabulary 9→7) / **`0228` = DU4** (drop `business_capability`, later release); re-check `migrations/README.md:43-55` at pickup |
| Shared files | C-U1 and C-U4 both touch `migrate.rs`, `data-entities.json`, `data-architecture.md`; P-U1/C-U0 share SPEC/architecture docs | sequence as §1 (blocked-by), or one session |
| Exact paths | P cites ellipsised successors; full names at `origin/main`: `docs/evidence/reauthor/2026-12-15/authoring/successors/01a2024b-189b-74a4-ab47-d84fcb283a8d.md` and `01a2024b-6fec-76e7-9b7d-4c8f89fcead8.md` | use full paths |
| Test/script names | `scripts/ci/check-principles.py`, `catalogue.v5.json`, `seed/capability-catalogue.json`, `apps/web/e2e/motivation-strategy.spec.ts`, test targets `trace_link_ends` / `strategy_join` / `campaign_join` / `benefits_trace` / `architecture_destination` do not exist (to create); `togaf_architecture_phases` (prior CU2.4) exists at `crates/api/tests/togaf_architecture_phases.rs`; existing: `scripts/check-migration-ledger.py --check`, `scripts/check-data-architecture.py --check\|--write`, `scripts/check-data-governance.py --check`, `scripts/build-coverage.py --check`, `scripts/ci/tests/data_architecture_review.sh`, `scripts/ci/tests/architecture_reissue_evidence.sh`, `scripts/programme-record.py` | mark `to create`; correct package/target; live acts as `live:` + `acceptance-blocked-by #N` |
| Source refs | original `.pptx` decks **present** in `04-originals/` (`TOGAF-ADM-Non-Agentic-English-Reviewed.pptx`, `ADM-Applied-on-Architecture-Capability.pptx`); transcripts `03-sources/01-deck-togaf-adm-non-agentic.md` and `03-sources/02-deck-adm-applied-architecture-capability.md` (59/59 slides each); Horizzon URL unreadable (JS shell); 7 readable URLs in `03-sources/03-articles-digest.md` | already packaged under `04-originals/` and `03-sources/`; list the 8 URLs with status; do not claim the unreadable one |
| Artifact layout | 16 source markdown files (`archimate-*.md` working copies), no index at review time | package now laid out as `INDEX.md` + `00-decisions/`, `01-prior/`, `02-inputs/`, `03-sources/`, `04-originals/`; `INDEX.md` lists each file with role/status/sha256/bytes, baseline `origin/main` sha, the 8 URLs + status, the exact repo paths each decision governs (P §4b, C §5, D §4.4/§5, audit §8), the 5 convention paths (§5), and the canonical unit → source-section map |

**Top 3 to close before splitting:** (1) owner sign-off rows 1–17 (§3) with adoption dates — no issue can carry a frozen contract without them; (2) re-baseline to `719bff5352` and renumber migrations (`0217`–`0219` → `0226`–`0228`) plus sequence C-U1/C-U4/C-U9; (3) rewrite the 14 canonical units into contract bodies (Goal, Programme table with live Tranche/Brief/ADM phase/Benefits, References+blob shas, measured Current state, `so that` story, `### P<n>` Gherkin with routed `Verify:`, INVEST, per-`@verify` DoD table) — pass `python3 scripts/ci/board.py --contract-body <body>` before creating any issue.
