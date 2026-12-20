# Argument: why SPEC_V2 §3 P1–P11 should be the authoritative principle catalogue

> **Advocate input — argument as submitted; the decision is 00-decisions/01 §2 (AP-01…AP-20).**
>
> **Numbering note:** `P#` in this input is NOT the `AP-##` numbering. In the decision (`00-decisions/01-principles-authoritative.md` §2), **AP-01…AP-10 = SPEC_V2 §3 system invariants** (SPEC P2→AP-01, P3→AP-02, P4→AP-03, P5→AP-04, P6→AP-05, P7→AP-06, P8→AP-07, P9→AP-08, P10→AP-09, P11→AP-10; SPEC P1 merges into AP-11 with PF-1 P1) and **AP-11…AP-20 = PF-1 P1…P10**; the §4a crosswalk maps old `P#` to `AP-##`. Do not read an input `P#` as `AP-##`.

Repo evidence read at `origin/main` = `d1e3b86951`; no live DB queried. "Verified" = read from repo at that ref.
"Assumed" is marked. Companion analysis: `01-prior/01-strategy-motivation-report-plan.md`
§3/§7/G-04, `01-prior/02-strategy-motivation-analysis.md` §3.5.

## 1. The two catalogues as they actually stand

| | SPEC §3 "Principles — hard invariants" | PF-1 architecture principles |
|---|---|---|
| Where | `docs/SPEC_V2.md:250-264` (11 rows, each with an Enforcement column) | `docs/architecture/p0/models/preliminary_psa.archimate.json:39-63` (elements `p1`–`p10`, titles only) |
| Texts | P1 One record per fact; P2 Rule → laya → generation → human; P3 no work/transition/completion without card/action/evidence; P4 executor never approves own work (D77 sole-holder exception); P5 measurement before adoption; P6 meta-jobs are ordinary jobs; P7 system builds itself under its own gates; P8 fail closed on missing configuration (`409 *_not_ready blocking[]`); P9 every model call ledgered and budgeted; P10 no speculative aggregates; P11 tenant configuration over code | P1 One model, one store, one action registry; P2 Every mutation is an action; DB is not the API; P3 Tenant isolation is structural, not a filter; P4 Publication is a decision, never a side effect; P5 Every output is versioned, attributable and reversible; P6 Programme truth is computed, never hand-written; P7 Gates refuse; a gate that never refuses is broken; P8 Typed dependencies, explicit gates; P9 Secrets never leave their boundary; P10 The estate is one deployable service per concept, absorbed not duplicated |
| Provenance | SPEC table; in this clone the earliest blame-bearing commit for §3 is `d6ec843c48` (2026-12-03; history boundary). Evolves with SPEC (e.g. D77 added at `SPEC_V2.md:257,632,2453`). No Board approval row found | Drafted as P0 Preliminary PF-1, "proposed for P0 acceptance" (`docs/plans/T9-architecture-capability.md:48`); P0 model committed 2026-12-06 (`2665c7181d`); Board-approved online 2026-12-10/11 (`docs/evidence/t9-live/README.md` ART.14, `pf1-20261210T200252Z.json`); re-issued project-scoped 2026-12-12 to `01a26a20-e88e-71d6-87b4-8aaacace8015` (10 entries, approved; doc `01a2757c-9199-7578-9358-31365340f499`) superseding `01a2618d-…` (`docs/evidence/architecture-links/2026-12-12-reissue.md`, `.measure.json`) |
| Rationale/implications | Not per-principle in §3; Enforcement column instead | Claimed per entry in the live `principles_catalog` (`{uid, statement, rationale, implications}`, SPEC §8.1 `SPEC_V2.md:1273`); full statement/rationale/implications are not committed verbatim — only titles are in the model |
| Where cited (verified) | `programme-architecture.md:42-54` (full table) and body `:126` P3, `:133` P2, `:141` P5, `:143` P6, `:219` P5, `:239` P3, `:282` P1/P10; `future-state.md:179`; `plateau-plan.md:61`; inception designs `C1:112-119`, `T12:77-86`, `T17:117-119`, `W1:131-133` ("Principles applied (SPEC_V2 §3)"); `t0/models/b_hld.archimate.json:18-19` (P1, P11); `crates/actions/src/toolkits/usage.rs:2` (P10); `docs/decisions/0006-tool-absorption-grouping.md:35` (P10); tests cite P4 (`approval_policies.rs:6`) | `programme-architecture.md:38` ("governed by the live principles catalog PF-1"); P0 manifest/derivation/realization artefacts; benefit edges B5→P1, B1→P4/P5/P7, B4→P9, B6→P8, B2→P10 (7 of 10; successor doc `docs/evidence/reauthor/2026-12-15/authoring/successors/01a2024b-189b-…md`); realization rows to files (`…/01a2024b-6fec-…md`); `scripts/ci/check-p0-notation.py:30,102-116,142`; `scripts/ci/tests/architecture_reissue_evidence.sh`; tests use `PF-1` only as charter fixture text |
| Enforced by | Product mechanisms named in the table and verified: §10.1 ownership matrix (`SPEC_V2.md:1606`), decision ladder §7, domain card/action/evidence, dual control + `self_approval='allowed'` refused (`approval_policies.rs:665`), `eval/benchmark` pins, `job_key`, gates, `409 *_not_ready`, `inference_call` ledger tests, `tools.usage` zero-use report, `*_policy` rows | Only artefact-shape checks: P0 notation check (10 principle elements drawn/realized), reissue receipt (ten entries verbatim), ART.14 page supersession. No test validates PF-1's content or that it conforms to SPEC §3 |
| Conflict | `programme-architecture.md:38-40` says "live principles catalog PF-1 … eleven principles P1–P11 … adopted here unchanged" — false against the committed P0 model, which carries the different P1–P10. The page's own body (above) cites the SPEC meanings | Third drift already present: design-pack fixture `docs/design/v2.js:5984-5990` lists `P-01…P-06` (a mix: One record per fact, Rows and gates, Tenant configuration over code, Reuse before build, executor cannot approve own gate, baseline measured) |

Honest note on PF-1's full texts: the committed model carries titles and says each is "the PF-1 architecture principle (the live principles catalogue, row …, entry Pn)". The `statement/rationale/implications` bodies live in the live artefact/document, which I did not query; my reading of the content is from the P0 model, the t9-live proof (entries list 10), and the prior analysis.

## 2. The case for SPEC §3 P1–P11

1. **Category and altitude.** SPEC §3 is titled "Principles — hard invariants": rules the whole system, every
   job, every tenant and the architecture capability itself must obey. PF-1 is output of the architecture
   capability (T9, P0 Preliminary). An authority must bind the artefact it produces, not be produced by it;
   otherwise the architecture catalogue (Board-approved by the same capability) can silently contradict the
   invariants the product is built and tested against — which is exactly what happened: PF-1 has no rule
   against an LLM selecting/routing/approving (SPEC P2), no separation of duties (P4), no measurement-before-
   adoption (P5), no ledgered model calls (P9), no tenant-config-over-code (P11).
2. **Coverage of what conveyor uniquely is.** SPEC §3 covers the AI decision ladder (P2), dual control (P4),
   empirical adoption (P5), ordinary meta-jobs (P6), self-development under gates (P7), fail-closed config
   (P8), model-call accounting (P9) and multi-tenant configuration (P11). PF-1 omits all eight; it maps
   partially to P1/P3/P10 and adds architecture-estate rules (structural RLS, publish-as-decision,
   version/reversibility, secrets boundary, absorb-don't-duplicate). Dropping SPEC P2/P4/P5/P9/P11 from
   authority would demote explicit, enforced safety and governance invariants to unstated background.
3. **Enforcement is real and named.** Every SPEC row names a built mechanism, and tests exist for the sharp
   ones: `self_approval='allowed'` cannot be stored (`crates/actions/tests/approval_policies.rs:665`, comment
   `:6` "under §5.4/P4"); D77 is written into the SPEC (`SPEC_V2.md:2453`); `tools.usage` cites "§3 P10"
   (`toolkits/usage.rs:2`); `inference_call` rows are asserted in many tests; the ownership matrix is
   `SPEC_V2.md:1606`; fail-closed refusals are `409 *_not_ready` with `blocking[]`. PF-1's "realization" is a
   dated document mirror (`main@f14b7d36`) naming files, plus a P0 view check; no gate asserts a PF-1 entry's
   meaning or conformance.
4. **Citation practice is already SPEC-centred.** Inception architecture designs state "Principles applied
   (SPEC_V2 §3)" and list SPEC P-numbers (C1, T12, T17, W1); `programme-architecture.md`'s body cites P1, P2,
   P3, P5, P6, P10 with SPEC meanings at eight places; T0's HLD model documents capabilities with "carrier
   SPEC_V2 §3 P1/P11"; an ADR cites P10. PF-1 is cited as an artefact object (P0 model, links, receipts),
   not as the vocabulary delivery projects use to justify designs.
5. **Stability.** SPEC §3 is a long-lived, versioned contract referenced by decisions D31/D34/D40/D77 and the
   whole §10.1/§11/§8 surface. PF-1 has been re-versioned three times in under a month (v2→v3→v4), was
   stranded with `project_id: null` until the 2026-12-12 re-issue, and its derivation edges cover only 7 of
   10 principles. Sunk evidence work around the re-issue is real but is process cost, not content authority.
6. **SPEC §8.1 already prescribes the governed form.** `SPEC_V2.md:1273` says the architecture principles are
   `architecture_artifact(type='principles_catalog')` with entries `{uid, statement, rationale, implications}`
   approved by the Board. Authority does not require PF-1's text to survive: it requires the SPEC content to
   be materialised in that row. Keeping SPEC as source and the artefact as approved presentation loses
   nothing in TOGAF terms.

## 3. Steelman of PF-1, then rebuttal/accommodation

**Strongest PF-1 case (conceded):**
- It is the only catalogue actually approved through the governance path: Board decision + `artifacts_approve`
  (ART.14), then project-scoped re-issue under owner direction. SPEC §3 has no approval row.
- It is a real TOGAF Preliminary artefact: ten entries with `statement/rationale/implications`, a derivation
  diagram to benefits B1–B6, a realization diagram to code/gates, and links in the artefact repository that
  compliance and phase gates can traverse. It is queryable by uid; SPEC §3 is Markdown.
- Its content is concrete, architecture-level and partly unique: structural tenant isolation, publication as
  a decision, versioned/attributable/reversible outputs, gates that refuse (and are tested to refuse), typed
  dependencies, secrets boundary, one deployable service per concept. Some of these (RLS) are among the few
  rules genuinely backed by schema-wide migrations.
- `programme-architecture.md` names PF-1 as the governing live catalogue; the T9/Board machinery expects a
  `principles_catalog` row.

**Rebuttal:**
- Board approval of an artefact makes it a valid *architecture instantiation*; it cannot supersede the
  invariants the architecture is assessed against. The approval trace itself records the artefact as
  "proposed for P0 acceptance" and the 2026-12-12 act was a project-scoping repair, not a content decision
  choosing between catalogues.
- The TOGAF strengths are form, not content: they can be had while the authority is SPEC §3 (see §4–§5).
- PF-1 cannot serve as the citation vocabulary for the delivery designs already written: T17 and W1 cite
  P1/P2/P3/P4/P5/P6/P8/P10/P11 in SPEC meanings; PF-1 has no P2 (LLM decision ladder), P4 (separation of
  duties), P5 (measurement), P6, P9, P11 (tenant config). Adopting PF-1 wholesale would orphan those
  citations or silently reinterpret them.
- Where PF-1 and SPEC overlap, they also collide in granularity: PF-1's P1 folds "one model/store" with
  "one action registry" (SPEC P1 + part of P3); PF-1's P2 is SPEC P3's action rule recast as an API rule;
  PF-1's P7 (gates refuse) is adjacent to SPEC P8 (fail-closed config) but a different obligation.
- PF-1's unique content is worth keeping — as architecture principles derived from, or additional to, the
  invariants, not as a rival P-series.

## 4. Operational definition of "authoritative" for conveyor

If SPEC §3 is authoritative, it must mean all of the following, not a slogan:
1. **One ID namespace.** `P1…P11` = SPEC §3 only, everywhere (docs, models, requirements, contracts, tests,
   gates, PR text). PF-1's entries get distinct IDs (`AP1…AP10` or `A1…A10`) or are retired. "P4" unambiguously
   means "executor never approves own work"; no two texts may share an ID.
2. **One source of record and one approved projection.** Normative text lives in `docs/SPEC_V2.md` §3
   (reviewed by spec change). The served/Board-approved form is one `architecture_artifact(type=
   'principles_catalog')` in project PLATFORM/P0 whose entries are the same statements with `uid, statement,
   rationale, implications`, generated/checked from SPEC. Its published `document_id` is the principles page.
   `governed_asset(kind='principle')` / `principles.*` rows (`migrations/0002_domain.sql:256`,
   `crates/actions/src/governance/assets.rs:1001-1125`) must either bind to the same rows (one record per fact,
   SPEC P1!) or be explicitly retired for principle catalogues; they are currently a third, unused store.
3. **Citation rules.** Models: an ArchiMate `principle` element's `key`/`documentation` names `SPEC_V2 §3 P#`
   and the catalogue entry uid; derivation/realization edges point at entries, not prose. Requirements,
   capabilities and contracts cite `P#` plus the entry uid, with `trace_link` edges (`traces|realises|derives|
   satisfies`) to the `architecture_artifact_entry`; a contract's compliance review cites the P#s it conforms
   to or waives. A citation of "P#" must resolve to exactly one row in the catalogue.
4. **Gate validation.** (a) A CI check (extend `scripts/ci/check-p0-notation.py`, which currently hardcodes
   `PRINCIPLE_KEYS = p1..p10` at line 30) asserts the catalogue artefact's 11 entries equal SPEC §3 texts and
   that every model requirement/contract citation resolves. (b) `architecture.phases_advance` requires a live,
   approved `principles_catalog` derived from the SPEC (link `derivation` from catalogue to the SPEC/P0
   requirements), so Preliminary cannot close on a conflicting catalogue. (c) A doc check refuses a file that
   names a P# whose meaning contradicts SPEC §3 (catches `programme-architecture.md:38-40` drift and the
   `v2.js` P-01…P-06 fixture). (d) Compliance reviews record one level per project against these entries.
5. **Where it lives.** Text: `docs/SPEC_V2.md` §3. Governing row: `architecture_artifact` +
   `architecture_artifact_entry` + `document` in the live record (Board-approved). Model: `models.*` under
   `docs/architecture/p0/`. Not in `seed/` (no principle rows are seeded today) and not in a second
   governance table.

## 5. Recommended structure (layering/synthesis, with migration)

Recommendation: **SPEC §3 P1–P11 is the authoritative catalogue; PF-1 is re-issued as a derived architecture-
principles artefact, not a parallel catalogue.**
- Keep `docs/SPEC_V2.md` §3 P1–P11 as the single normative ID set. Add a short rationale/implications clause
  per row or keep the Enforcement column and host rationale in the catalogue entry.
- Author the `principles_catalog` artefact (new version superseding `01a26a20-…`, approved by the Board)
  whose entries are P1–P11 with `{uid, statement, rationale, implications}`. Retain PF-1's genuinely
  architecture-specific content as a second, namespaced set in the same artefact (or a linked
  `principles_catalog` in the same project): `AP1` structural tenant isolation, `AP2` every mutation is an
  action / DB is not the API, `AP3` publication is a decision, `AP4` outputs versioned/attributable/
  reversible, `AP5` gates must be able to refuse (tested), `AP6` typed dependencies and explicit gates,
  `AP7` secrets never leave their boundary, `AP8` absorbed not duplicated — each with a `derivation` link to
  the SPEC P# it serves (or "additional architecture principle").
- Migration: (1) Board action to supersede `01a26a20-e88e-71d6-87b4-8aaacace8015` with the new version (approved rows are
  immutable); (2) relink the derivation/realization artefacts and benefit edges to the new entry uids;
  (3) rewrite P0 `preliminary_psa.archimate.json` `p1…p10` to the P1–P11 (plus AP) keys, update
  `check-p0-notation.py` `PRINCIPLE_KEYS`, and update `programme-architecture.md` §2 to state the true
  relationship (SPEC §3 authoritative; catalogue derived); (4) update `v2.js` fixture P-01…P-06 and any
  doc citing "P#" with PF-1 meanings; (5) run the new catalogue check and re-issue the T9/live receipts.
- If the owner prefers PF-1's text as the catalogue, the minimum honest fix is still one namespace: rename
  PF-1's IDs to `AP#` (or retire it) and point every "P#" citation at SPEC §3; do not leave two P-series.

## 6. Weaknesses of my side / what would change my mind

- SPEC §3 is not (verifiably in the repo) Board-approved, has no per-principle rationale/implications, no
  derivation/realization links, and no single gate checks its text; its enforcement is a table of mechanisms
  plus distributed tests, not per-principle conformance tooling. PF-1 has stronger artefact hygiene and
  governance ceremony today.
- I did not query the live record; I rely on committed receipts and JSON evidence. The live PF-1 entries'
  full statements could contain obligations closer to SPEC P2/P5/P9/P11 than their titles suggest (assumed
  unlikely from the ten titles, but unverified).
- Several PF-1 principles (RLS tenant isolation, secrets boundary, version/reversibility) are implemented
  and arguably more day-to-day operative than some SPEC rows. A synthesis that lifts them into `AP#` is not
  a rejection of their value.
- What would change my mind: (a) a Board/owner decision that the architecture capability's
  `principles_catalog` is by definition the sole principle vocabulary and SPEC §3 is only historical
  preamble; (b) evidence that delivery gates/compliance reviews already test conformance against PF-1
  entries and not SPEC P#s (I found none; tests use PF-1 only as fixture text); (c) discovery in the live
  record that PF-1 entries are explicitly labelled "derived from SPEC §3 P1–P11" and map one-to-one (the
  committed P0 model says the opposite by carrying different P-numbers); (d) a finding that SPEC §3 texts are
  actively contradicted by implemented behaviour while PF-1 matches behaviour. None of these are established
  by the committed evidence at `origin/main`.
