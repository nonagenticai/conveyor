# ArchiMate decisions — independent adversarial sign-off review

> **REVIEW RECORD — historical, not a decision.** This is the independent adversarial review written on 2026-12-19; it is kept as the review trail, not as a decision. **Verdict as written:** **SIGN-OFF WITH CONDITIONS** — "5 must-fix items block issue-splitting" (MF-1…MF-5), plus SF-1…SF-8 and NT-1…NT-2. **Disposition:** all five must-fix items (MF-1…MF-5) and all should-fix/nice-to-have items were **applied** in `04-consistency-audit.md` §9 (migrations renumbered 0226/0227/0228; create-only importer + AP-12 bootstrap; composite tenant FKs; C-U9 model core added so strict `campaign.create` no longer deadlocks against C-U6; tenant-editable 7-domain defaults with `operations`→`organisation_governance`), and pre-fix facts in this text (e.g. `0217`–`0219`, wrong 9→7 mapping) are superseded by the decisions as corrected. **Current status:** the decisions are complete and **owner sign-off is pending** — see the top-level `DECISION-REGISTER.md` for the decision rows and `UNITS.md` for the canonical unit set. Splitting now waits only on owner sign-off and the unit contract bodies.

**Reviewer:** fresh, read-only (repo read via `git -C … show origin/main:…`; no other file written). **Date:** 2026-12-19.
**Evidence base:** docs pinned `d1e3b86951`; `origin/main` is now **`719bff5352`** (#3045 conversation surface, +292 lines SPEC, migrations 0223–0225, 169 files). All line cites below checked against the pinned sha unless marked origin/main.

## 1. Verdict

**SIGN-OFF WITH CONDITIONS.** The three decisions are coherent, evidence-heavy and mostly right on the merits: one evolved Board-governed PF-1 v5 in a fresh `AP-##` namespace, one `capability` definition/two usages with a 22-row catalogue, and an expand-only data evolution that adds no tables. The audit's 13 mismatches and 6 factual corrections were genuinely applied across P/C/D, and my 27 spot-checks confirm nearly all repo claims. But **5 must-fix items block issue-splitting**: (1) the proposed migration ids `0217/0218/0219` are already taken — `0217–0222` exist on `origin/issue/3044-memory-defects` and `0223–0225` are on main; (2) the "create-only seed import via `seed_catalogue`" does not match the existing importer, which **updates** existing rows and hard-codes the `operations` domain (and the seed write bypasses AP-12 as well as AP-03); (3) strict `campaign.create` needs a published COA element that is only created by C-U6, which itself depends on C-U4 (ordering deadlock); (4) `0217` uses single-column FKs although `strategy_set UNIQUE (tenant_id, id)` exists and D:99 claims it is reused; (5) the 9→7 remap sends `operations_governance` to `delivery_operations` and hard-codes conveyor's own org domains in a shared tenant trigger, against O-3 and AP-10. None is architectural; all are fixable in the documents before the split.

## 2. Must-fix / should-fix / nice-to-have

| ID | Where | Issue | Proposed change |
|---|---|---|---|
| **MF-1** | D:9,107; C:181,185,229,211; audit:19-21 | `0217/0218/0219` are **not** free: `origin/main` ends `0225_autonomy_ceiling.sql` (216 `.sql`); `migrate.rs` says 0217–0222 are the memory lane (#3044/#3045); `origin/issue/3044-memory-defects` carries `0217_active_memory.sql`…`0222_read_model_indexes.sql` | Renumber now (next free **0226/0227/0228**), or use symbolic names; update D §4–§7, C §5–§6, audit; re-pin evidence base to `719bff5352` |
| **MF-2** | C:7,182,207,211; D:11,153,162,208-209,246 | "`seed_catalogue` create-only so tenant edits survive" is false against current code: `import_capability_tx` upserts (UPDATE on diff, `crates/store/src/capability.rs:790-808`), hard-codes default portfolio and domain `"operations"` (`:753-762`), and `CapabilityImport` has no domain/owner fields. Seed write is also a direct store write (AP-12) not named in O-9/D-9 | Specify the importer change (create-only `ON CONFLICT DO NOTHING`, domain+portfolio from seed, extend `CapabilityImport`) or align DU3 `data-cap-seed-2`; record AP-12 with AP-03 in O-9/D-9 |
| **MF-3** | D:99 vs D:129; D:112-131 | D:99 says `strategy_set UNIQUE (tenant_id,id)` is "reused by campaign FK", but 0217 emits single-column `REFERENCES strategy_set (id)` (and same for programme/project/portfolio). FK checks bypass RLS, so cross-tenant safety rests only on action validation | Use `FOREIGN KEY (tenant_id, strategy_set_id) REFERENCES strategy_set (tenant_id, id)` (`0200:37` confirmed); add `UNIQUE (tenant_id,id)` + composite FKs for programme/project where added, or state why not |
| **MF-4** | C:232-235 (C-U4), C:251 (C-U6 depends C-U4), D:177-178 | Strict `campaign.create` (phase 2) requires a published COA element; the COA-01…07 elements are authored in the programme model (C-U6, phase 3), which depends on C-U4. Until C-U6 lands, no campaign can be created in any tenant (breaks `crates/actions/tests/campaign_lead.rs`) | Publish the model/COA elements before (or in the same unit as) strict `campaign.create`; enumerate and update existing campaign tests |
| **MF-5** | C:118,40; D:82,135-142; `provisioning.rs:131-140`; P:77 (AP-10) | 9→7 mapping sends starter capability `operations_governance` ("Operations, approvals, authority, capabilities, tenant workspace", domain `operations`) to `delivery_operations` — wrong domain. 7 codes are re-hard-coded in migration, `DOMAIN_CODES`, trigger, store fallback, starters, while `capability_domain` is tenant-scoped and O-3 says tenants own their catalogue: violates AP-10 | Map `operations`→`organisation_governance` (or split); make domain labels/codes tenant-editable rows seeded with 7 defaults (trigger ensures defaults only), or keep 9 for AI-agent usage and model L1 domains in the business catalogue |
| **SF-1** | C:166,292; D:30,169,263; audit:55 | `.gitignore:46-48` is **wrong**; block is `45-47` (`45 /docs/design/data/*`, `46 !actions.json`, `47 !issues.json`). The audit's "off-by-one" inverted the docs' original right cite and the fixer propagated it | Change all to `.gitignore:45-47` |
| **SF-2** | P:213,343 | `approval_policies.rs:6,10-11` — P4 is at line **6** ("under §5.4/P4"); 10-11 is `mod support; use …` | Cite `approval_policies.rs:6` (and `:665` test if needed) |
| **SF-3** | D:145,179,217,219 | DU4 lists only `framework_targets.rs:32` + `output-standard.json` before `DROP TABLE business_capability`, but `crates/actions/tests/safe_work_items.rs:639-643` asserts the table's comment (`SELECT obj_description('business_capability'::regclass…)`) and `scripts/check-data-architecture.py:112` regex requires a `business_capability` table | Add both to DU4/C-U0 re-point list and DoD |
| **SF-4** | D:74 | Sentence says `stakeholder_profile ↔ stakeholder element via trace_link`, then correctly says `nonfunctional_requirement` end is not for stakeholders and it binds via `model_element.meta.stakeholder_profile_id`; trace_link has no `stakeholder_profile` end | Drop "via `trace_link`"; state meta binding only |
| **SF-5** | C:7,40; D:11,208; D:253 D-11 | "22 rows" everywhere vs AP-09 and recommended O-11 (exclude C-11 until M3); DU6 `data-mirror-2` expects 22 bound elements | Decide before split: either 21 seeded + C-11 projection-only, or ratify the exception; align counts and DU6 |
| **SF-6** | D:83,209; D:232 | "One-to-one binding" is test-only: `trace_link` UNIQUE is per `(tenant,from,to,kind)` — two capabilities can share one element, one capability can bind two; `model_element.meta.key` has no uniqueness per model | Add uniqueness test/constraint semantics (one active `traces` per capability row, unique `meta.key` per model) in DU6/C-U6 |
| **SF-7** | P:144-148,219,260-261 | P-U2 lint rule "context-scoped, not blind text replace" is unspecified — non-principle `P1` in `seed/output-standard.json`/`catalogue.json`, approved immutable artefact bodies, requirements facts | Write the exact allow/deny rule in `check-principles.py` and list the files it scans before the split |
| **SF-8** | D:29; `scripts/grants-runtime.sql:48-50` | `trace_link` called "append-only" — UPDATE is revoked but DELETE is kept and `trace_links.delete` exists | Say "append-only in place (no UPDATE); delete + recreate via action" |
| **NT-1** | C:115,297; D:25,30,262; P:24,153,347 | Line/count drift at `origin/main`: SPEC §8.1 `:1509/:1519`, §8.2 `:1606/:1626-1633`, D79 `:2718`; `claims.json` principles page `:1580`; data-architecture `:276` now 3667 cols (was 3652); glossary 1471 (was 1466) | Refresh at issue pickup; note pinned sha in each issue |
| **NT-2** | C:272 | O-5 recommendation says "ratify (owner decision O-10)" while O-10 says "ratify O-5" — circular wording | Cross-reference only |

## 3. Substantive challenges

1. **AP namespace synthesis (P:12-40): sound, one caveat.** A fresh `AP-##` is right — keeping PF-1's `P1–P10` would silently reinterpret most existing SPEC `P#` citations (P:31-35), and PF-1 is the only §8.1 governed artefact (`SPEC:1519`). Caveat: folding SPEC "hard invariants" (decision ladder, dual control, model-call budgets, tenant-config) into a Board-approved *architecture* `principles_catalog` makes the Board approver of the product's operating-model safety rules (the PF-1 advocate's own objection, `argument-spec.md` §2.1-2). Acceptable only if the text keeps the two groups visibly distinct (it does, AP-01…10 vs 11…20) and the Board sign-off explicitly covers both. Also: changing `PRINCIPLE_KEYS` to 20 forces 20 derivation/realization objects in P0; `check-p0-notation.py:94-98` only admits driver/assessment→goal, outcome→goal, principle→goal|outcome — workable but must be modelled, not asserted.
2. **Merge SPEC P1 + PF-1 P1 → AP-11 (P:78): right call.** Both state "one record per fact"; the merged statement keeps "pinned reference" join and one-registry; no loss.
3. **7 domains / 9→7 remap (C:40,118): I would decide differently** (MF-5). The 0188 vocabulary is also the AI-agent/starter capability domain (`capability_domain.rs:21-31`; `provisioning.rs:54-140`) — `content`, `website`, `operations`, `conversation`. Replacing it with `strategy_architecture`, `programme_benefits`, … makes the table speak *conveyor's* enterprise-architecture domains to every tenant and silently re-domains live starter capabilities (`operations_governance`→`delivery_operations`). Options: make `capability_domain` tenant-extensible with the 7 as seeded defaults, or tag catalogue domains in `meta` instead of a new fixed vocabulary.
4. **C-01/C-02 re-scope, C-18…C-22 splits (C:7,49-69,100-109): right.** Dropping benefit rows from C-01 → C-21 and compliance/waivers from C-02 → C-19 removes conflations; IDs C-01…C-17 kept.
5. **C-11 deferred but seeded (C:87,278): conflict with AP-09 and "22 rows".** Seeding a `draft` row with `consumer='not yet read'` is defensible only if excluded from the active catalogue/planning read; recommended answer O-11 (exclude until M3) should become the decision, not an option (SF-5).
6. **0217/0218/0219 split (D:107-145): pattern right, ids wrong.** Expand `0217`/`0218` + contract `0219` after one release matches 0187's own cadence; 0218's in-tx `NO FORCE`/restore matches `0187:20-22`. Rollback leaves both 7-code and re-ensured 9-code rows — acceptable, stated. Contract risk is the unmentioned tests/scripts (SF-3). For 0217, prefer composite tenant FKs (MF-3).
7. **No new tables (D:7,12): right** (AP-09; `trace_link` is one polymorphic join). Cost: "one-to-one" and cross-tenant integrity are action/test-enforced only (SF-6/MF-3) — acceptable if DU6 tests are mandatory, not aspirational.
8. **Seed import vs publish gate (C:276, D:253): the right question, answer incomplete.** `capabilities.publish` does require a human gate (`capabilities.rs:382-426`, confirmed). Recommended (i) draft + publish is clean but human approval of 22 rows × every active tenant is heavy; if (ii) exception is chosen it must be tied to the seed-file hash and also cover AP-12 (seed writes SQL outside the action envelope). The existing importer is update-on-diff, so "create-only" is a code change, not a seed-file change (MF-2).
9. **Strict `campaign.create` (D:151, C:229-235): right intent, ordering broken** (MF-4). Pre-prod forward-only justifies the break; existing callers/tests must be updated with it.
10. **Category claim / standards cosplay:** the docs keep §8.6 wording and profile 30/11 honestly; no `constraint`/`restricts`/`stage` kind invented (C:117, D:72-73; confirmed `archimate.rs` 30 kinds/11 rels, `serving` at :172). Good.

## 4. Fix-application verification (audit §2, §3, §8)

| Item | Applied? | Note |
|---|---|---|
| M-1 unit prefixes (`P-U`, `C-U`/`CU`, `DU`; D:176 `C-U2/CU1`) | YES | P:240-242, C:7,195; D:175-178 |
| M-2 C-U1 cites `0218` (DU2), 0217 join | YES | C:211,181 (but ids now collide, MF-1) |
| M-3 single seed truth | PARTIAL | Wording consistent in C:7,182,207, D:11,153,162; **mechanism claim wrong vs current importer** (MF-2) |
| M-4 no entry end / no trace meta column | YES | P:134-143,155-161,303-304, D:78,250 |
| M-5 `build-programme-seed.py` retired | YES | P:46-47,108,275,301-302,340 |
| M-6 `coverage.json` build product | PARTIAL | Wording fixed (C:166,292, D:30,169,263) but `.gitignore:46-48` cite wrong (SF-1) |
| M-7 `parent_id` nullable | YES | C:22,113,115,297; D:21,83 |
| M-8 "at most one" | YES | D:71 |
| M-9 `serving` | YES | C:114 |
| M-10 15 kept IDs, C-09 ops clause, C-07/C-12 links | YES | C:9,54,56,59; confirmed vs `capability-model.md:75,77,80` |
| M-11 already-decided → formal sign-off | YES | C:271, D:253, P:305 |
| M-12 `output-standard.json` concept | YES | C:178; D:21,145,179,217,243,261 |
| M-13 cap-cat-1 no migration rows | YES | C:207,211 |
| §4 fixes: PRINCIPLE_KEYS 27; actions 44; allowlist 13; claims:781; capabilities.rs:382-426 | YES | P:24,144; C:31,301; D:30,262; P:153,347; D:153 |
| §4 fixes: `.gitignore`; `approval_policies` | **NO** | Wrong values applied (SF-1, SF-2) |
| §6 stage convention (`ST-xx` = value_stream element) | YES | C:117, D:72 |
| Owner rows O-9…O-12 / D-9…D-12 (AP-03/11/09/04) | YES | C:276-279, D:253, P:308-319 |

## 5. Evidence spot-checks (origin/main unless noted)

| Claim | Verified at | Verdict |
|---|---|---|
| Latest migration 0216, 213 `.sql`; `migrate.rs:902-905` ends 216 | true at `d1e3b86951`; **at 719bff5352: 0225, 216 files, vector → 225** | WRONG now (stale — MF-1) |
| `0187` portfolio_id NOT NULL (:42), `domain_id` NOT NULL, `parent_id` nullable; NO FORCE :20-22 | `0187:20-22,42-44`; `0188:44-66` | CONFIRMED |
| `trace_link` no end-type CHECK; 5 kinds; END_TYPES 10; `end_table` 10 | `0002:303-315`; `trace_link.rs:40-51,53,168-182` | CONFIRMED |
| `capability_domain` 9 codes; check regex only | `0188:17-26,42-56,74-102`; `capability_domain.rs:21-31` | CONFIRMED |
| `seed/capability.json` 20 rows, source_note "18" | parsed: 20; note text present | CONFIRMED |
| `capability-model.md` L17 draft doc; C-01…C-17 L69-85; L199 `business_capabilities.*`; C-09 lacks ops clause; C-07/C-12 links | `:17,69-85,77,54,59,199` | CONFIRMED |
| `output-standard.json` concept[6] business_capability → table `business_capability`; `framework_targets.rs:32` | parsed; test file | CONFIRMED |
| `PRINCIPLE_KEYS` at `check-p0-notation.py:27`; view rules :89-116 | read | CONFIRMED |
| `architecture_phase_review.rs:17-21` Preliminary P set; `business_capability_map` at B/F (:34,:41) | read | CONFIRMED |
| 44 `architecture.*` actions; `capabilities.*` 8; `capability_domains.list\|update`; `trace_links.create\|delete\|list\|view` | counted | CONFIRMED |
| FORCE RLS on model / strategy_set / campaign | `0009:205-243`; `0200:45-49`; `0208:33-37` | CONFIRMED |
| `capabilities.publish` human gate | `capabilities.rs:380-426` | CONFIRMED |
| `seed_programme.rs:5-7` retired note; `publish-data.sh:413` | read | CONFIRMED |
| `.gitignore` 46-48 | actual **45-47** | WRONG (SF-1) |
| `approval_policies.rs:6,10-11` P4 | P4 at **:6**; 10-11 `mod support`/use | WRONG (SF-2) |
| `data-entities` 296 entities / 13 contexts / 13 allowlist / 1466 glossary; data-arch 3652 cols | d1e3 CONFIRMED; at origin: 296/13/13/1471, 3667 cols | CONFIRMED (drifted) |
| P0 model `p1…p10`, stale `01a2024a…` in model+manifest; v4 `01a26a20…` approved; page `01a2757c-9199…` PROVEN; 7 derivation edges | model/manifest/reissue/`claims.json:1576` (d1e3; 1580 at origin); successor `189b-74a4:11-17` | CONFIRMED |
| `seed/programme.json` 75 projects; statuses T9/T19F closed, T20/T3/T5 active, M2/M6 paused, M7 draft, M3 active | parsed | CONFIRMED |
| `claims.json:781` "principles.list returned no rows"; `0200:37` UNIQUE(tenant,id); `0208:13-30`; `0144:16`; `0147:14`; `0044:314-335`; `0054:26,153,222-237`; `0145:15` | read | CONFIRMED |
| `import_capability_tx` create-only | updates on diff `capability.rs:790-808`, domain `operations` :753-762 | **WRONG** (MF-2) |
| `data-governance` 16 ownership / 5 / 12; `master-data` 19 / 11 / 3; 0210/0211 tables | parsed/read | CONFIRMED |
| Profile 30 kinds / 11 rels; `serving`; Layer/Motivation 7/Strategy 4 | `archimate.rs` | CONFIRMED |

## 6. Top risks

1. **Migration-id collision** with an in-flight lane (0217–0222 on `issue/3044-memory-defects`; main at 0225) — issue bodies and SQL hard-code ids. *Mitigation present:* D:107 "renumber at pickup". *Missing:* renumber before split (MF-1).
2. **Seed importer semantics / AP-12:** "create-only, tenant edits survive" is not what `import_capability_tx` does today; re-seed would overwrite edits and put C-rows in `operations`. *Missing:* importer code change + AP-12 bootstrap row (MF-2).
3. **Domain vocabulary conflation & hard-coding (AP-10/O-3):** tenant-scoped `capability_domain` replaced by conveyor's 7 fixed codes; wrong `operations_governance` mapping; shared with AI-agent readiness. *Missing:* tenancy/editability decision (MF-5).
4. **Sequencing / breaking `campaign.create`:** strict COA gate before COA exists (C-U4 before C-U6, C-U6 depends on C-U4); existing `campaign_lead.rs` callers break. *Missing:* resequence + test/caller inventory (MF-4).
5. **Polymorphic trace integrity & contract drop:** single-column FKs on 0217; "one-to-one" and unique `meta.key` unenforced; `0219` DROP breaks `safe_work_items.rs:639-643` and `check-data-architecture.py:112` beyond the listed two re-points; governance-theatre residual (committed snapshot checked, live approval only receipt-text-asserted). *Partial mitigation:* action validation, DU6 checks; *missing:* composite FKs, test enumeration (MF-3, SF-3, SF-6).

## 7. Owner sign-off checklist (decide before issue splitting)

- **PF-1 v5:** AP-01…AP-20 text/IDs + Board sign-off + adoption date; DP-1…13 fold-in vs crosswalked extension; waiver for live compliance reviews citing old `P#` (P:305-307; D:253 D-1).
- **Capability:** O-1 (C-01…C-22, C-01/C-02 re-scope, C-18…C-22), O-2 (7 domains — or revised tenancy per MF-5), O-3 (tenant scope/seed), O-4 (one definition, two usages sign-off), O-5/O-10 (dual representation + canonical citation), O-6 (planning unit, `capabilities.portfolio`, Board `subject_kind='model'`), O-7 (`0217` anchors, strict `campaign.create`, conveyor SoR), O-8 (`strategy-architect` skill).
- **Cross-document (same row in P/C/D):** O-9/D-9 (AP-03 + AP-12 seed bootstrap), O-10/D-10 (AP-11 dual representation), O-11/D-11 (AP-09 C-11), O-12/D-12 (AP-04 instruments).
- **Data:** D-2 (capability sign-off), D-3 (delete 9 legacy domain rows in-migration), D-4 (per-tenant create-only seed), D-5 (anchors/strict create/Board model), D-6 (0219 timing, tenant-unique code), D-7 (retired generator/build product), D-8 (no entry trace end / no trace meta), plus **renumbered migration ids** (MF-1) and the **C-U4/C-U6 ordering** correction (MF-4).
