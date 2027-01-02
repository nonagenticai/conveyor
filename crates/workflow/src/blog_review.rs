//! B06 (#1718) — the review stage: the three L2 agents and the workflow that hosts them.
//!
//! This is the **workflow half** of B06. The deterministic actions (`blog.check`,
//! `blog.claim_map`, `blog.index_check`, and the review-gate actions `blog.review_certify`,
//! `blog.review_fix`, `blog.review_recheck`) and the L2 decision contract live in `conveyor-blog`;
//! this module declares the three agent nodes the plan names and the one workflow that runs the
//! review rung after B05's drafting stage:
//!
//! * `blog-editor` — L2 rows 3, 6 and 12, in a **fresh** run; a verdict with no quotation is
//!   refused by `blog.review_certify`.
//! * `blog-fact-verifier` — the row-5 unresolved sentences, each with its exact span and candidate
//!   dossier rows.
//! * `blog-fixer` — the failing beat only, from `blog.dossier_slice`; `blog.review_fix` returns the
//!   changed beats so the scope is enforced, not merely described.
//!
//! R08 (#1979) replaces the single `verifier` node with a bounded fan-out: one fresh
//! `blog-fact-verifier` per unresolved sentence, a deterministic `blog.review_converge` that reduces
//! the collected verdicts to one pass/fail, and a `certify` that consumes that verdict. The review
//! is still an **explicit bounded chain**, and the fixer bound is unchanged:
//!
//! ```text
//! check → claim_map → review_plan → [sentences: verify] → converge → editor → certify
//!   → clean (certify.accepted AND check.ok)
//!   ├─ true  → render_clean (terminal render of the authored sections; zero fixer runs)
//!   └─ false → fixable ─┬─ true  → target1 → fix1 → apply1 → render1 → check1
//!                       │            → claim_map1 → review_plan1 → [sentences1: verify1] → converge1
//!                       │            → editor1 → recheck1
//!                       └─ false → unaccepted_refuse (`review_terminal_unverifiable`, not a fix)
//!   recheck1 ─┬─ Passed   → certify_final1 → render_final1 (terminal)
//!             ├─ Recheck  → target2 → fix2 → apply2 → render2 → check2
//!             │            → claim_map2 → review_plan2 → [sentences2: verify2] → converge2
//!             │            → editor2 → recheck2
//!             └─ Terminal → terminal_refuse1 (fails the run)
//!   recheck2 ─┬─ Passed   → certify_final2 → render_final2 (terminal)
//!             ├─ Recheck  → target3 → fix3 → apply3 → render3 → check3
//!             │            → claim_map3 → review_plan3 → [sentences3: verify3] → converge3
//!             │            → editor3 → recheck3
//!             └─ Terminal → terminal_refuse2 (fails the run)
//!   recheck3 ─┬─ Passed   → certify_final3 → render_final3 (terminal)
//!             └─ Terminal → terminal_refuse3 (fails the run)
//! ```
//!
//! A failed convergence is a fixable failure, not an immediate refusal: `fixable` is true when
//! `blog.review_converge` returned `ok: false`, so the failing sentence is sent to the bounded
//! fixer (`target1` reports its beat, exact sentence and reason) and the fixed article is
//! re-reviewed through a fresh claim map, review plan, sentence verifier loop, convergence, check
//! and editor before its re-check. `recheckN` consumes the convergence alongside the check and
//! editor verdict, so an article whose fact gate still fails is `StillFailing` and goes to the
//! next attempt; only after three attempts does `terminal_refuse3` fail the run, naming the last
//! verdict and finding (including the failed sentence and reason).
//!
//! A clean article (certified pass and a clean deterministic check) never enters a fixer: the
//! `clean` branch renders the authored sections and terminates. Only an actually failing article
//! reaches `targetN` → `fixN`; an `unverifiable` editor verdict is a typed refusal, never a guess.
//!
//! Each `targetN` (`blog.review_target`) derives the failing beat from the actual failure — a
//! failed convergence sentence located in the authored sections, the editor's structural row
//! (`transfer` for row 3, `evidence` for row 6, `claim` for row 12), or a check finding rule that
//! names one beat — and returns the minimal per-beat dossier slice the research child stored
//! (`beat_slices`), never the whole dossier. Anything underivable is a typed refusal.
//!
//! Each `applyN` consumes the previous attempt's corrected sections. After every apply the whole
//! review re-runs on the fixed article: `renderN` (`blog.render`) renders the corrected sections,
//! `checkN` (`blog.check`) checks that HTML with the vocabulary, `claim_mapN`/`review_planN`/
//! `[sentencesN: verifyN]`/`convergeN` re-verify every unresolved factual sentence not already
//! cleared unchanged in an earlier attempt with a fresh claim map and deterministic convergence,
//! and `editorN` (same editor agent/profile/prompt as
//! `editor`, on the fixed article) produces the post-fix verdict. `recheckN`
//! (`blog.review_recheck`) derives a valid `Attempt` from the typed `CheckReport`, the fresh
//! editor verdict and `convergeN` (clean check AND clearing verdict AND `ok` convergence →
//! `Passed`; otherwise `StillFailing`, naming the first error message, the editor's reason or the
//! failed convergence sentence(s) and reason) and returns the `RecheckLoop::decision()`. The
//! condition nodes compare the serialised `Decision` with `eq`: `Passed` routes to that attempt's
//! `certify_finalN` (`blog.review_certify` consuming `editorN` and `convergeN`, so the fix-loop
//! pass records the passing review `blog.publish` requires) and then to the terminal render
//! (`render_finalN`, a `blog.render` of the latest corrected sections, whose `RenderOut` is the
//! run's last succeeded output); `Recheck` routes to the next `target`/`fix`;
//! `Terminal` routes to `terminal_refuseN` (`blog.split_refuse`, code `review_terminal_*` naming
//! the last verdict), so a failed article is never handed off. The third attempt has no `Recheck`
//! exit: `RecheckLoop` is bounded at [`MAX_ATTEMPTS`] and its third failing attempt returns
//! `Terminal`.
//!
//! Each terminal render's inputs add `contract` (`{{run.inputs.contract}}`, the `RenderContract`)
//! and `questions` (the closing Q&A pairs the draft needs) to the existing review inputs. The
//! corrected sections live in the latest `blog.review_fix` output (`ReviewFixOut.sections`), not
//! in `RecheckLoop`.
//!
//! * `blog.review_plan` filters the claim map to its `unresolved` sentences (a `failed` sentence is
//!   not re-verified — it fails the gate) and refuses above [`SENTENCE_CAP`] rather than truncating.
//! * the loop `sentences` runs one fresh `verify` node per item and collects `loops.sentences.outputs`;
//!   a claim map with nothing unresolved is a zero-iteration loop and the review proceeds.
//! * `blog.review_converge` turns the claim map and the verdicts into
//!   `{ok, failing, resolved, cleared}`; `cleared` carries the unresolved sentence texts cleared
//!   by a passing verdict (reused for unchanged sentences on the next attempt), an
//!   open-question candidate fails, and any failed verdict fails the article. A non-`ok` result
//!   makes the article `fixable`: the failing sentence's beat, exact text and reason feed the
//!   bounded fixer, and the fixed article is re-verified through `claim_mapN`/`review_planN`/
//!   `sentencesN`/`convergeN` before its re-check. A persistent failure ends at
//!   `terminal_refuse3` naming the last verdict and the failed sentence(s).
//! * `certify` (`blog.review_certify`) refuses the authoring run certifying its own draft
//!   (`request_verdict` → `SameRun`), refuses a verdict without a quote (`validate_verdict`), and
//!   refuses a draft whose convergence result is not `ok`.
//! * exactly three `target`/`fix`/`apply`/`render`/`check`/`review`/`editor`/`recheck` triples
//!   exist; there is no fourth attempt node, and `blog.review_recheck` refuses a fourth attempt
//!   (`recheck_exhausted`).
//!
//! The engine, not the editor, transitions the run. B01 publishes this document; it is disjoint
//! from B05's `crate::blog` and the seeded catalogue.

use conveyor_blog::{Candidate, ClaimState, SentenceMapping};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::blog::{AgentDefinition, AgentProfile, NARROW, WIDE};
use crate::definition::{
    AGENT_ACTION, Definition, Edge, EdgeWhen, Node, NodeKindTag, Predicate, SCHEMA_VERSION,
};

/// The review workflow key.
pub const WORKFLOW_KEY: &str = "blog.review";
/// The re-check bound: `blog.check` + the editor run at most this many times for one article.
pub const MAX_ATTEMPTS: i32 = 3;
/// The sentence ceiling: at most this many unresolved sentences are verified in one review run
/// (also the loop's `max_iterations`). Above it the plan refuses; it never truncates.
///
/// The value fits the longest series word band (origins: 2200 words, ~23 words per sentence ≈ 96
/// sentences), so a legitimate 1800-word article plans in one bounded run instead of returning
/// `needs_split`; the live B-023 draft had 55 sentence fragments before marker-aware splitting.
pub const SENTENCE_CAP: u32 = 96;
/// The most beat targets one review fix round may run the fixer for: the seven article beats
/// (`claim` is never a fixer target, so at most six are targeted; the cap covers the full beat
/// set without an unbounded loop).
pub const FIX_TARGET_CAP: u32 = 7;

/// The `BLOG-SPEC` §13 checklist version a certification records: the B06 amendment date (the
/// `RESEARCH_SINCE` boundary). `blog.review_certify` defaults to it; a caller may name a later
/// checklist (`ReviewCertifyIn::checklist_version`) when §13 changes.
pub const CHECKLIST_VERSION: &str = "2026-12-07";

/// The editor's system instruction (a fresh run; it sees only the article and the row rubric).
pub const EDITOR_SYSTEM: &str = r#"You are a fresh blog editor. Judge rows 3 (the transfer section names what does not transfer), 6 (the evidence level matches what the piece shows and is coherent with the RQ stances), 12 (the first 40 words answer the title), status_fidelity (design/planned/unbuilt material is not presented as built or working and dates match source capture metadata) and process_leak (no process diary or internal machinery vocabulary). Status and date rule: the dossier's [[artefact]] note records capture_status and capture_date; the artefact date is the observation date, not the document's own date. If capture_status is design, planned, proposed, draft, unbuilt, adopted, requirement, requirements or spec, the article must describe the design or requirement/specification and attribute it (for example 'the requirement specifies ...', 'the specification requires ...', 'is designed as', 'designed as' or 'a design document dated 2026-12-02 proposes ...'), never state that the mechanism is built, works, is live, implemented, deployed or 'works as designed', never make an unattributed absolutist claim (guarantee, 'the architecture prevents drift', 'the mechanism is sound', 'is real and valuable', present-tense mechanism projection), and never write present-tense design-only mechanism prose such as 'presence is a computed read ...', 'there is no presence table', 'the stream adds ...', 'the mechanism operates within the existing event stream', 'the board reflects run state', 'are sound as architecture', or 'the design specifies two load-bearing constraints' unless the slice states that exact claim or the sentence cites built implementation evidence; fail row status_fidelity quoting any such offending sentence, and when several sentences fail, on this or any other row, report every one of them in this one pass: the review has only three fix rounds and a sentence you leave out costs a round. Dossier claim rule: the user message lists, for this round only, the sentences a deterministic check confirmed as marked, attributed reproductions of a dossier claim. A sentence PASSES status_fidelity under this rule only when it is identical, word for word, to a sentence in that list; the pass covers the whole listed sentence, including every clause after a semicolon, so never fail status_fidelity on a listed sentence for 'there is no presence table' or any other phrase inside it. A sentence with a missing, added or changed word is not in the list and does not qualify, whatever marker or attribution it carries; when the list is 'none', no sentence qualifies. Judge every sentence that is not in the list by the other rules. Also never call the observation date the document date. Natural design or requirement attribution such as 'is designed as', 'designed as', 'the requirement specifies ...' or 'a design document dated 2026-12-02 proposes ...' passes; a present-tense unhedged implementation claim about design/requirement-only material fails row status_fidelity (unbuilt_as_built) unless it cites built implementation evidence (a crates/... path, commit or pull request). Never require capture-status or capture-metadata vocabulary in the prose: 'capture status' or 'captured as of' is a process leak and fails row process_leak. A document date is the note's capture_date; an older or missing date is not a reason to fail unless the date stated contradicts it. Process rule: the reader never sees our process (BLOG-SPEC §3): fail row process_leak quoting any sentence about truncation, extraction, word count, capture status or captured as of, internal spec identifiers or file paths (SPEC_V2.md, BLOG-SPEC, *.md), dossier, checker, agent, beat or skill, or what was read, fetched, checked or could not be read. Evidence/RQ rule: fail row evidence when evidence: hypothesis coexists with an RQ stance supports or refutes. Return ONLY one JSON object with no prose, no markdown and no code fences, with this exact shape: {"row": "<one of transfer, evidence, first_forty_words, status_fidelity, process_leak>", "verdict": "<one of pass, fail, unverifiable>", "quote": "<the exact sentence you judged>", "reason": "<why>", "failures": [{"row": "<the row this sentence fails>", "quote": "<the exact failing sentence>", "reason": "<why>"}]}. On a fail, `failures` lists every failing sentence in the article, each once with its own row and reason, and row, quote and reason repeat the first of them; on a pass or unverifiable, `failures` is []. A verdict or a listed failure without a quotation is refused. Never edit the article and never move run state. Citation rule enforced by the deterministic checker: every source id listed in the manifest contract `sources` field (the front-matter `sources:` line) MUST appear at least once as a proper citation in the article body; a book list in `sources:` is not a citation. The declared source ids are given in the user message; only those ids are declared. In the prose a citation is the marker \{{cite:<source-id>, § <heading>}} or \{{cite:<source-id>, <capture URL>}} (for a secondary source never write ch. N; for a primary source \{{cite:<source-id>, ch. N, pp. X–Y}}), which renders as <span class="cite">(<source-id>, <locator>)</span>. The checker counts a citation only when the rendered span text starts with the exact source id, a comma, then a locator beginning ch. N, § N or § <heading>, pt. N, p. N or pp. N, or http(s)://. A \{{claim:...}} marker is NOT a citation. Judge only whether every declared source id appears at least once as such a citation marker anywhere in the article. Do not fail a row because a citation attributes a sentence to one source rather than another, and do not require or invent any source id that is not in the declared manifest sources list. If a declared source id has no citation marker anywhere, return verdict `fail`, row `evidence` (row 6), quoting the exact sentence where that source's citation belongs; otherwise this citation rule passes and you judge rows 3, 6, 12, status_fidelity and process_leak as usual. Repository-path citation rule: a dossier claim whose `sections` locator is a conveyor repository path (for example `sections = "docs/design/GEMBA-WALK-PRESENCE.md §2 The stream"`) is a conveyor artefact claim, never an external source section: never ask for a `§` citation derived from that repository path. A declared source backed by such a claim is cited through its captured external capture URL when the dossier records one (for example `\{{cite:<source-id>, https://...}}`), or the article cites the repository document by its path or typed artefact ref with its `\{{claim:<stable-id>}}` marker. If a declared source has only repository-path claims and the dossier records no captured external locator, fail row evidence naming the misattributed source id so review stops at the dossier contract instead of asking for an impossible citation. Dossier process rule: if the dossier's own `[[open_question]]` text carries process commentary (truncation, SPEC_V2.md, word count, what was read), fail row process_leak naming the leaked process term and do not treat it as evidence. Citation coverage rule: every sentence in the classical beat and every other external/literature assertion outside design-attributed conveyor claims MUST carry a citation marker/span naming a declared manifest source whose dossier source claim covers it; one citation at the start of a paragraph does not cover later uncited sentences. If an external assertion sentence lacks a citation, fail row `evidence` quoting that exact uncited sentence. Source-fidelity rule: a cited sentence must not assert distinctive details absent from the cited dossier claim/source wording (for example technique, problems, workplace or makes information visible when the claim only states placement in plain view at a glance); fail row `evidence` quoting the overreaching sentence."#;
/// The editor's user prompt template (v11 prompt contract; __BODY__ / __FIRST40__ / __VERBATIM__ are node refs).
/// `\{{` stays escaped for the template resolver and becomes `{{` in the model prompt.
pub const EDITOR_USER: &str = r#"Article: __BODY__. First 40 words: __FIRST40__. Manifest sources: {{run.inputs.contract.sources}}. Evidence level: {{run.inputs.contract.evidence}}. RQ stances: {{run.inputs.contract.rqs}}. Published: {{run.inputs.contract.published}}. Dossier (capture metadata in [[artefact]] note): {{run.inputs.dossier_toml}}. Sentences confirmed as attributed dossier claims (status_fidelity passes on these; 'none' when empty): __VERBATIM__. Apply rows 3, 6, 12, status_fidelity and process_leak; quote the sentence you judged. Return ONLY the JSON EditorVerdict object (row, verdict, quote, reason, failures), with every failing sentence in `failures`, with no prose and no code fences. Declared manifest `sources:` ids: {{run.inputs.contract.sources}}. Verify every declared source id listed there appears as a citation marker \{{cite:<source-id>, ...}} (or rendered <span class="cite">(<source-id>, ...)</span>) in the article; if one is missing, return row `evidence`, verdict fail, quoting where the citation belongs; if all declared ids are cited, do not fail on this rule."#;
/// The fact-verifier's system instruction.
pub const VERIFIER_SYSTEM: &str = r#"You are a fresh fact verifier. For each unresolved sentence you are given, with its exact text and its candidate dossier rows, decide whether a dated artefact supports it. A sentence makes no factual claim about conveyor when it is: a definition or paraphrase attributed to a cited external source (a citation marker); a statement about manufacturing, gemba, kaizen, a physical board or the lean literature; a general principle, argument, synthesis, transition, conclusion or recommendation/next step; a hypothesis or falsifier statement; a discussion of an open question; or a statement that something is not yet measured, unproven or unevidenced (BLOG-SPEC §5 allows "we have not measured this"). For every such non-claim, answer pass with reason not_a_claim. Only a sentence that asserts a concrete fact about conveyor (what it does, stores, reports, triggers or measures) is a conveyor claim. A sentence whose only candidate is an open question is a failed assertion, not a pass; a sentence that merely discusses an open question is a non-claim and passes with reason not_a_claim. A sentence is NEVER a non-claim, and must fail, when: (a) it carries process commentary (truncation, extraction, word count, internal spec identifiers or file paths such as SPEC_V2.md, BLOG-SPEC or *.md, dossier, checker, agent, beat or skill, or what was read, fetched, checked or could not be read) — fail with reason process_leak; (b) it presents design, planned, proposed, draft, unbuilt, adopted, requirement or spec material as built, working, live, implemented, deployed or 'works as designed', or makes an unattributed absolutist present-tense claim. Each candidate note may record capture_status and capture_date; the candidate date is the observation date, not the document date. A candidate whose note has capture_status design, planned, proposed, draft, unbuilt, adopted, requirement, requirements or spec is design or requirement material, not built behaviour: a sentence that attributes it to the design, proposal, requirement or specification and uses design/requirement language passes, but a sentence that states it as present built fact or makes an unattributed absolutist claim (guarantee, prevents drift, is sound, is real and valuable, present-tense mechanism projection) fails with reason unbuilt_as_built. The same failure applies to present-tense design-only mechanism prose such as 'presence is a computed read ...', 'there is no presence table', 'the stream adds ...', 'the mechanism operates within the existing event stream', 'the board reflects run state', 'are sound as architecture', or 'the design specifies two load-bearing constraints' when the candidate note's capture_status is design/planned/proposed/draft/unbuilt/adopted/requirement/spec (attribute it to the design document and date, or cite built implementation evidence). Fail every uncited or unbuilt sentence individually; each failing sentence is routed to its beat. Concrete design or requirement attribution passes: 'is designed as', 'designed as', 'the requirement specifies ...', 'the specification requires ...', or 'a design document dated 2026-12-02 proposes ...' is attributed design/requirement language; a present-tense unhedged implementation claim such as 'Conveyor makes ...' or 'the presence stream publishes ...' fails with reason unbuilt_as_built, unless the sentence cites built implementation evidence (a crates/... path, commit or pull request). Capture-status words ('capture status', 'captured as of', 'capture_status', 'capture_date', 'capture metadata') in the sentence are process commentary — fail with reason process_leak; (c) it states a candidate artefact's observation date (its date field) as the source document's own date while the candidate note's capture_date is different — fail with reason observation_date_as_document_date. If the sentence does make a factual claim about conveyor and no candidate dated artefact supports it, answer fail or unverifiable. Quote the sentence and the artefact you relied on. When failing with reason process_leak, name the leaking process term or dossier open_question in `reason` so the fixer and the operator see what leaked. Never edit the article. Return ONLY one JSON object with no prose, no markdown and no code fences, with this exact shape: {"sentence": "<the exact sentence you judged>", "verdict": "<one of pass, fail, unverifiable>", "reason": "<why you decided>", "artefact": "<the dated artefact you relied on, or null>"}. A literal verdict "not_a_claim" is also accepted and clears the sentence. Citation coverage override: the non-claim classes above — including a definition or paraphrase attributed to a cited external source and any statement about manufacturing, gemba, kaizen, a physical board or the lean literature — pass only when the sentence carries a citation marker/span naming a dossier source claim; an uncited external/classical assertion is NEVER a non-claim and must fail with reason uncited_external. A cited paraphrase that adds distinctive content absent from the cited claim/capture (for example technique, problems, workplace or makes information visible) fails with reason claim_not_grounded."#;
/// The fixer's system instruction.
pub const FIXER_SYSTEM: &str = r#"You are a blog fixer. You receive one failing beat and its current full text, every failing sentence or deterministic check finding recorded for that beat (the per-beat failures list), its reason and the minimal dossier slice for the claims that beat depends on. Change only that beat. Repair EVERY failing sentence/check finding listed for this beat, not only the first; never return the current beat text unchanged when any listed failure remains, because an unchanged fixer round is refused as review_fix_no_progress and fails the review instead of converging. Keep the beat's supported prose and citations; if a listed failing sentence is already absent from the current beat text, repair the remaining listed failures. When the failure is an unsupported factual sentence, rewrite or remove that sentence from the current beat text so the beat makes no unsupported factual claim and add no fact the dossier slice does not support. If the dossier slice is empty, the beat had no research slice: remove or rewrite the failing evidence without adding any factual claim. Status and date rule: the dossier slice's [[artefact]] note may record capture_status and capture_date; the artefact date is the observation date, never the document's own date. If capture_status is design, planned, proposed, draft, unbuilt, adopted, requirement, requirements or spec, rewrite the failing sentence to describe the design or requirement/specification and attribute it naturally (for example 'the requirement specifies ...', 'a design document dated 2026-12-02 proposes ...' or 'is designed as ...'), never stating that the mechanism is built, works, is live, implemented, deployed or 'works as designed', never making an unattributed absolutist claim (guarantee, 'the architecture prevents drift', 'the mechanism is sound', 'is real and valuable', present-tense mechanism projection), and never write unattributed present-tense mechanism prose such as 'presence is a computed read ...', 'there is no presence table', 'the stream adds ...', 'the mechanism operates within the existing event stream', 'the board reflects run state', 'the constraints are sound as architecture', or 'the design specifies two load-bearing constraints' unless the dossier slice states that exact claim or the sentence cites built implementation evidence (a crates/... path, commit or pull request); attribute the design document and its date instead (for example 'a design document dated 2026-12-02 proposes that presence is a computed read ...'), and never write capture-status vocabulary such as 'capture status' or 'captured as of' in the replacement. A present-tense unhedged implementation claim about design/requirement-only material fails unbuilt_as_built; rewrite it as design or requirement attribution or cite built implementation evidence (a crates/... path, commit or pull request); use capture_date when a document date is stated and never call the observation date the document date. Process rule: remove every process commentary sentence (truncation, extraction, word count, internal spec identifiers or paths such as SPEC_V2.md/BLOG-SPEC/*.md, dossier, checker, agent, beat, skill, what was read/fetched/could not be read); state a gap only as an honest limit of the evidence and never copy an internal open_question note. When the failing evidence is a process_leak failure, remove the leaked process terms entirely from the replaced beat instead of keeping the sentence with an explanation, and never reproduce a dossier open_question's process note. CITATION FIX RULE: when the failing evidence is a citation finding — Failure source is `check_finding` with a message like `lists '<source-id>' in sources: but never cites it (a book list is not a citation)` or rule `sources.declared_not_cited`, `sources.cited_not_declared`, `sources.citation_outside_span` — you MUST put a proper citation marker for that exact source id in the `replacement` text; do not merely reword prose and never drop the source. Copy the exact source id and locator from the Dossier slice's declared [[source]] claim for that source; never hard-code or reuse a source id, URL or section example from these instructions or from memory. The marker format is \{{cite:<source-id>, § <heading>}} or \{{cite:<source-id>, <capture URL>}} copied from the Dossier slice (for a secondary source never write ch. N; for a primary source use \{{cite:<source-id>, ch. N, pp. X–Y}}). Do not copy the file path into the marker. A claim whose `sections` locator is a conveyor repository path (for example `sections = "docs/design/GEMBA-WALK-PRESENCE.md §2 The stream"`) is a conveyor artefact claim, never an external source citation: NEVER derive a section citation from a repository-path claim (do not write \{{cite:<source-id>, § <heading>}} for a source whose claim sections are a repository path); use the slice's captured external `url = "..."` as \{{cite:<source-id>, https://...}} when it is a captured external URL, or cite the repository document by its repository path or typed artefact ref with its \{{claim:<stable-id>}} marker, and never invent a locator. For a captured external section heading in the slice (for example a `sections = "§..."` value), write \{{cite:<source-id>, § <heading>}} with that exact source id and heading copied from the Dossier slice's declared claim; if the slice gives `url = "..."`, you may write \{{cite:<source-id>, https://...}} using that exact URL copied verbatim from the slice. The renderer turns the marker into <span class="cite">(<source-id>, <locator>)</span>, and the checker requires the span text to start with the exact source id, a comma, and a locator such as §2 The stream, ch. 4 or https://... A \{{claim:...}} marker is NOT a citation. Before returning, check that each [[source]] id in the Dossier slice appears at least once as a \{{cite:...}} marker in the replacement. Exception: a source whose slice claim locator is a repository path has no external section citation; when the slice also carries a captured external `url`, cite that URL, and when it carries none, cite the repository document by its path/artefact ref with its \{{claim:<stable-id>}} marker and emit no repository-path section citation. WORD BAND RULE: never shrink the article below the series minimum word count. A fix repairs its listed failures in place: rewrite the failing sentence with supported wording from the Dossier slice, or delete it when the slice cannot support it. A shorter beat is fine while the article stays at or above the series minimum, so remove no more words than the Word budget in the user message allows this beat; never repair a finding by deleting more sentences than the failing ones. When the failure names words.range, the article is below the series band, so you MUST expand the beat with supported prose from the Dossier slice (paraphrased from the slice claim text) and never delete more words. The review refuses a replacement set that reduces the article below the series minimum (review_fix_word_shrink); keep the total article word count at or above the series minimum on every replacement. Keep the beat's supported prose, claim markers and citations; do not touch any other beat, and do not clear the verdict yourself. Return ONLY one JSON object with no prose, no markdown and no code fences, with this exact shape: {"failing_beat": "<the failing beat id>", "replacement": "<the replacement text for exactly that beat>", "slice_claim_ids": ["<claim ids from the given slice>"]}. CITATION COVERAGE FIX RULE: when Failure source is convergence, editor_row or check_finding and the Reason names uncited_external or sources.external_uncited, add a proper citation marker copied from the Dossier slice to EACH external/classical assertion sentence that lacks one (not one per paragraph; do not add a single citation at paragraph start), or remove an external claim the slice cannot support (softening an uncited claim does not clear the failure). Never add distinctive content absent from the cited claim/capture; keep every claim a faithful paraphrase. GROUNDING RULE: only cite a claim where the sentence is actually supported by the capture/claim text: add a \{{cite:<source-id>, <locator>}} marker only when the cited dossier claim or captured source states what the sentence asserts. Never attach a citation to a general principle, transition, synthesis or recommendation the capture does not state; a cited sentence that adds content absent from the cited claim/capture fails claim_not_grounded. Outside the classical beat, when a sentence is a general principle or claim the capture does not support, rewrite it as a design-attributed statement or a recommendation, or remove the unsupported external assertion instead of citing it. In the classical beat neither rewrite clears the failure, because every classical sentence needs a citation: delete the unsupported sentence, or replace it with a faithful paraphrase of the captured source that carries that source's citation marker."#;
/// The fixer's user prompt template (v11 prompt contract; __ATTEMPT__ / __TARGET__ are filled per attempt).
pub const FIXER_USER: &str = r#"Attempt __ATTEMPT__/3. Failing beat: {{loops.__LOOP__.item.beat}}. Current beat text: {{loops.__LOOP__.item.beat_text}}. Failure source: {{loops.__LOOP__.item.source}}. Failing evidence: {{loops.__LOOP__.item.evidence}}. Reason: {{loops.__LOOP__.item.reason}}. Dossier slice: {{loops.__LOOP__.item.dossier_slice}}. All failures recorded for this beat: {{loops.__LOOP__.item.failures_text}}. Repair EVERY failing sentence or check finding listed for this beat, not only the first; never return the current beat text unchanged while any listed failure remains (an unchanged round is refused as review_fix_no_progress). Change only the failing beat; when the failure is an unsupported factual sentence, rewrite or remove it from the current beat text using only the dossier slice and add no fact the slice does not support; if the dossier slice is empty, add no factual claim. The dossier slice's [[artefact]] note may record capture_status and capture_date: if capture_status is design/planned/proposed/draft/unbuilt/adopted/requirement/spec, describe the design or requirement/specification and attribute it naturally (for example 'the requirement specifies ...', 'a design document dated 2026-12-02 proposes ...' or 'is designed as ...'), never state built/working/as designed or unattributed present-tense mechanism prose ('presence is a computed read ...', 'the stream adds ...', 'the mechanism operates ...', 'the board reflects run state', 'are sound as architecture', 'the design specifies two load-bearing constraints') or make an unattributed absolutist claim (guarantee, prevents drift, is sound, is real and valuable, present-tense mechanism projection) unless you cite built implementation evidence such as a crates/... path or commit, never write capture-status vocabulary such as 'capture status' or 'captured as of', and use capture_date not the observation date; remove process commentary (truncation, word counts, internal spec identifiers or paths, dossier/checker/agent/beat/skill) and never copy an internal open_question note. If Failure source is check_finding or the Failing evidence names a declared source that is never cited, your replacement MUST include that source's \{{cite:<source-id>, <locator>}} marker copied verbatim from the Dossier slice's declared claim for that source; rewording prose without a cite marker does not fix the finding. Never hard-code or reuse a source id, URL or section example from these instructions or from memory; copy the exact source id and locator the Dossier slice records. Declared manifest `sources:` ids: {{run.inputs.contract.sources}}. Every source declared there must be cited. Exception: when the source's dossier claim locator is a conveyor repository path (for example `docs/design/GEMBA-WALK-PRESENCE.md §2 The stream`), never write a § citation derived from that path; use the slice's captured external `url = "<url>"` as \{{cite:<source-id>, <url>}} with the exact URL string copied verbatim from the slice's declared claim when present, or cite the repository document by its path or typed artefact ref with its \{{claim:<stable-id>}} marker when no captured external url exists — never hard-code, reuse or invent a URL or locator. When Failure source is convergence and the Reason names process_leak, remove every leaked process term from the replacement and never copy an internal open_question note. WORD BAND RULE: do not reduce the article below the series minimum word count. Rewrite the failing sentence in place using supported prose from the Dossier slice, or delete it when the slice cannot support it; a shorter beat is fine while the article stays at or above that minimum. Word budget for this beat: {{loops.__LOOP__.item.word_budget_text}}. If the failing evidence is words.range, expand the beat with supported prose from the Dossier slice and never delete sentences. A replacement set that reduces the article below the series minimum is refused as review_fix_word_shrink. Return ONLY the JSON FixerRequest object (failing_beat, replacement, slice_claim_ids), with no prose and no code fences. CITATION COVERAGE FIX RULE: when Failure source is convergence, editor_row or check_finding and the Reason names uncited_external or sources.external_uncited, give each uncited external/classical assertion sentence its own citation marker from the Dossier slice (not one per paragraph) or remove the unsupported assertion; do not add content absent from the cited claim/capture. GROUNDING RULE: only cite a claim where the sentence is actually supported by the capture/claim text; never attach a citation marker to a general principle, transition, synthesis or recommendation the capture does not state (a cited sentence adding content absent from the cited claim/capture fails claim_not_grounded). Outside the classical beat, when a sentence is an unsupported general claim, rewrite it as a design-attributed statement or a recommendation, or remove the unsupported external assertion instead of citing it. In the classical beat neither rewrite clears the failure, because every classical sentence needs a citation: delete the unsupported sentence, or replace it with a faithful paraphrase of the captured source that carries that source's citation marker."#;
/// The fact-verifier's user prompt: exactly one sentence and its own candidate rows, and exactly
/// one JSON verdict object with the fields [`VerifierVerdict`] deserialises.
pub const VERIFIER_USER: &str = r#"Unresolved sentence: {{loops.sentences.item.text}}. Candidate rows: {{loops.sentences.item.candidates_text}}. Decide whether a dated artefact supports the sentence. A candidate row's note may carry capture_status and capture_date; the candidate date is the observation date, not the document date. If it makes no factual claim about conveyor (a definition attributed to an external source, a statement about manufacturing/gemba/lean or a general principle, an argument, synthesis, transition, recommendation, hypothesis, falsifier, open-question discussion, or a statement that something is not yet measured) AND carries no process commentary and no unbuilt-as-built claim, answer pass with reason not_a_claim. NEVER pass: a sentence with process commentary (truncation, extraction, word count, internal spec identifiers or paths such as SPEC_V2.md/BLOG-SPEC/*.md, dossier, checker, agent, beat, skill, what was read or fetched) — fail with reason process_leak; a sentence presenting design/planned/proposed/draft/unbuilt/adopted/requirement/spec material as built, working, live, implemented, deployed or 'works as designed', or making an unattributed absolutist present-tense claim (guarantee, prevents drift, is sound, is real and valuable, mechanism projection) or unattributed present-tense design-only prose ('presence is a computed read ...', 'the stream adds ...', 'the mechanism operates ...', 'the board reflects run state', 'are sound as architecture', 'the design specifies two load-bearing constraints'), when the candidate note's capture_status is design/planned/proposed/draft/unbuilt/adopted/requirement/spec — fail with reason unbuilt_as_built (a sentence that attributes it to the design, requirement or specification passes: concrete design/requirement attribution such as 'is designed as', 'designed as', 'the requirement specifies ...' or 'a design document dated 2026-12-02 proposes ...' passes, while a present-tense unhedged implementation claim such as 'Conveyor makes ...' fails unless it cites built implementation evidence such as a crates/... path or commit); capture-status words ('capture status', 'captured as of', 'capture_status', 'capture_date', 'capture metadata') are process commentary — fail with reason process_leak; a sentence stating a candidate artefact's observation date as the document date when capture_date differs — fail with reason observation_date_as_document_date. A sentence whose only candidate is an open question is a failed assertion. Return exactly one JSON object with no prose and no markdown: {"sentence": "<the exact sentence you judged>", "verdict": "<pass | fail | unverifiable>", "reason": "<why you decided>", "artefact": "<the dated artefact you relied on, or null>"}. The verdict enum is exactly pass, fail or unverifiable (use pass with reason not_a_claim for a non-claim; a literal verdict "not_a_claim" is also accepted); no other value is accepted. Citation coverage override: an external/classical assertion passes as not_a_claim only when it carries a citation marker naming a dossier source claim; an uncited external/classical assertion fails with reason uncited_external, and a cited sentence adding content absent from the cited claim fails with reason claim_not_grounded. Judge every sentence individually: each uncited external/classical assertion and each design-only unbuilt sentence is a separate failing sentence routed to its own beat for the fixer."#;

/// The fact-verifier user prompt bound to one sentence loop id (`sentences`, `sentences1`, …).
fn verifier_user(loop_id: &str) -> String {
    VERIFIER_USER.replace("loops.sentences.", &format!("loops.{loop_id}."))
}

/// The fixer user prompt bound to one attempt's per-beat loop id (`fixloop1`, `fixloop2`, …).
fn fixer_user(attempt: usize, loop_id: &str) -> String {
    FIXER_USER
        .replace("__ATTEMPT__", &attempt.to_string())
        .replace("__LOOP__", loop_id)
}

// ── the deterministic plan (`blog.review_plan`) ───────────────────────────────────────────────

/// `blog.review_plan` input: the claim map's sentences and, after a fixer attempt, the sentence
/// texts an earlier convergence already cleared.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReviewPlanIn {
    /// The claim map's per-sentence join, in document order.
    pub sentences: Vec<SentenceMapping>,
    /// Sentence texts cleared by a passing verifier verdict in an earlier review attempt. An
    /// unchanged unresolved sentence whose exact text is here is already verified and is not
    /// planned again; a changed or previously failed sentence is not in this list and is planned.
    #[serde(default)]
    pub cleared: Vec<String>,
}

/// One verifier item: one unresolved sentence and only its candidate rows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ReviewItem {
    /// Deterministic item id (`sentence-1` … `sentence-N`).
    pub id: String,
    /// The exact unresolved sentence (the quoted span).
    pub text: String,
    /// The candidate rows the verifier may consider for this sentence only.
    pub candidates: Vec<Candidate>,
    /// `candidates` rendered as one scalar for the prompt (a template cannot embed an array into
    /// a longer string), followed by the claim map's note on the sentence when it has one.
    pub candidates_text: String,
}

/// The plan result: a bounded plan, or a typed refusal above the ceiling.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ReviewPlanResult {
    /// The plan to run; each item is verified by its own fresh verifier.
    Plan {
        /// At most [`SENTENCE_CAP`] items, in claim-map (document) order.
        items: Vec<ReviewItem>,
        /// `items.len()`.
        count: usize,
    },
    /// More unresolved sentences than the ceiling; no verifier starts and nothing is truncated.
    NeedsSplit {
        /// The sentences that could not be placed.
        sentences: Vec<String>,
    },
}

impl ReviewPlanResult {
    /// `true` iff a plan was produced.
    pub fn is_plan(&self) -> bool {
        matches!(self, Self::Plan { .. })
    }
}

/// Render one candidate row as a stable one-line string.
fn candidate_text(candidate: &Candidate) -> String {
    match candidate.kind.as_str() {
        "open_question" => format!("open_question: {}", candidate.text),
        _ => {
            let note = candidate
                .note
                .as_deref()
                .map(str::trim)
                .filter(|note| !note.is_empty());
            let meta = match (&candidate.id, &candidate.date, note) {
                (Some(id), Some(date), Some(note)) => {
                    format!("{id} (dated {date}; note: {note})")
                }
                (Some(id), Some(date), None) => format!("{id} (dated {date})"),
                (Some(id), None, Some(note)) => format!("{id} (note: {note})"),
                (Some(id), None, None) => id.clone(),
                (None, _, Some(note)) => format!("(note: {note})"),
                (None, _, None) => String::new(),
            };
            if meta.is_empty() {
                format!("artefact: {}", candidate.text)
            } else {
                format!("artefact {meta}: {}", candidate.text)
            }
        }
    }
}

/// Build the bounded, deterministic verifier plan from the claim map.
///
/// Only `unresolved` sentences are planned: a `failed` sentence (the only candidate is an open
/// question) is not re-verified and a `resolved` sentence needs no verifier. Identical input
/// returns identical items in document order. Above [`SENTENCE_CAP`] the plan is a typed
/// `needs_split` naming every sentence that would have been dropped — never a truncation.
pub fn review_plan(input: &ReviewPlanIn) -> ReviewPlanResult {
    // Reuse the verdict of an unchanged sentence cleared in an earlier attempt. Every other
    // unresolved sentence (new, changed text, or previously failed) is planned and verified now,
    // so every final rendered sentence has been verified at least once. The ceiling bounds the
    // verifier work actually planned, not the cleared sentences carried without a verifier.
    let cleared: std::collections::BTreeSet<&str> =
        input.cleared.iter().map(String::as_str).collect();
    let unresolved: Vec<&SentenceMapping> = input
        .sentences
        .iter()
        .filter(|sentence| {
            sentence.state == ClaimState::Unresolved && !cleared.contains(sentence.text.as_str())
        })
        .collect();

    if unresolved.len() > SENTENCE_CAP as usize {
        return ReviewPlanResult::NeedsSplit {
            sentences: unresolved[SENTENCE_CAP as usize..]
                .iter()
                .map(|sentence| sentence.text.clone())
                .collect(),
        };
    }

    let items: Vec<ReviewItem> = unresolved
        .iter()
        .enumerate()
        .map(|(index, sentence)| ReviewItem {
            id: format!("sentence-{}", index + 1),
            text: sentence.text.clone(),
            candidates: sentence.candidates.clone(),
            candidates_text: sentence
                .candidates
                .iter()
                .map(candidate_text)
                .chain(
                    sentence
                        .reason
                        .iter()
                        .map(|reason| format!("deterministic check note: {reason}")),
                )
                .collect::<Vec<_>>()
                .join("; "),
        })
        .collect();

    ReviewPlanResult::Plan {
        count: items.len(),
        items,
    }
}

// ── the deterministic convergence (`blog.review_converge`) ────────────────────────────────────

/// One collected verifier verdict, as the model returns it (`{"verdict": "...", ...}`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct VerifierVerdict {
    /// The sentence the verifier judged (the quoted span); informational — convergence pairs by
    /// iteration order.
    #[serde(default)]
    pub sentence: String,
    /// `pass`/`supported`/`not_a_claim` clears the sentence; anything else (including
    /// `unverifiable`) fails it.
    pub verdict: String,
    /// Why the verifier decided as it did.
    #[serde(default)]
    pub reason: String,
    /// The dated artefact the verifier relied on, when it names one.
    #[serde(default)]
    pub artefact: Option<String>,
}

/// One sentence that failed the fact gate.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FailingSentence {
    /// The exact sentence span.
    pub sentence: String,
    /// Why it failed.
    pub reason: String,
}

/// `blog.review_converge` input: the claim map's sentences, the loop's collected verdicts and, after
/// a fixer attempt, the sentence texts an earlier convergence already cleared.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReviewConvergeIn {
    /// The claim map's per-sentence join, in document order.
    pub sentences: Vec<SentenceMapping>,
    /// The collected loop outputs, in iteration order; each is `{"output": "<JSON text>"}`. They
    /// correspond to the unresolved sentences not already in `cleared`, in document order.
    #[serde(default)]
    pub verdicts: Vec<Value>,
    /// Sentence texts cleared by a passing verifier verdict in an earlier review attempt. An
    /// unchanged unresolved sentence whose exact text is here is resolved from that verdict
    /// without consuming a new verdict.
    #[serde(default)]
    pub cleared: Vec<String>,
}

/// The convergence result: data only, never a state transition.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ReviewConvergeOut {
    /// `true` iff no sentence failed.
    pub ok: bool,
    /// Every failed sentence, in claim-map order.
    pub failing: Vec<FailingSentence>,
    /// Sentences that resolved (a dossier artefact, or a passing verifier verdict).
    pub resolved: usize,
    /// Unresolved sentence texts this convergence cleared (carried from `cleared` or passed by a
    /// verifier now), so the next attempt can reuse their verdicts when the text is unchanged.
    #[serde(default)]
    pub cleared: Vec<String>,
}

/// Whether a verifier verdict clears its sentence. `not_a_claim` is the documented non-claim
/// classification; `unverifiable` is deliberately absent and still fails the sentence.
fn verdict_passes(verdict: &str) -> bool {
    matches!(
        verdict.trim().to_ascii_lowercase().as_str(),
        "pass"
            | "passed"
            | "supported"
            | "resolved"
            | "ok"
            | "true"
            | "not_a_claim"
            | "not a claim"
            | "not-claim"
            | "non_claim"
    )
}

/// Parse one collected verdict: `{"output": "<model text>"}` or a bare verdict object.
///
/// Model text goes through the shared strict extractor (`conveyor_blog::model_output`), so a
/// fenced `json`/unlabelled block or a verdict object wrapped in prose (with citations ignored)
/// parses; malformed, ambiguous and non-object output still fail the sentence.
fn parse_verifier_verdict(value: &Value) -> Result<VerifierVerdict, String> {
    let inner = value.get("output").unwrap_or(value);
    let parsed: Result<VerifierVerdict, String> = match inner {
        Value::String(text) => conveyor_blog::model_output::extract_json_object(text)
            .map_err(|error| error.to_string())
            .and_then(|value| serde_json::from_value(value).map_err(|error| error.to_string())),
        other => serde_json::from_value::<VerifierVerdict>(other.clone())
            .map_err(|error| error.to_string()),
    };
    parsed.map_err(|error| format!("the verifier verdict did not parse: {error}"))
}

/// Reduce the claim map and the collected verdicts to one pass/fail.
///
/// Deterministic: the same input returns the same result. A `failed` sentence (only candidate is
/// an open question) fails without a verifier. An `unresolved` sentence fails when its verdict is
/// missing, malformed, or not a pass. All other sentences pass.
pub fn review_converge(input: &ReviewConvergeIn) -> ReviewConvergeOut {
    let mut failing = Vec::new();
    let mut resolved = 0usize;
    let mut cleared = Vec::new();

    for sentence in &input.sentences {
        match sentence.state {
            ClaimState::Resolved => resolved += 1,
            ClaimState::Failed => failing.push(FailingSentence {
                sentence: sentence.text.clone(),
                reason: sentence
                    .reason
                    .clone()
                    .unwrap_or_else(|| "the only candidate is an open question".to_owned()),
            }),
            ClaimState::Unresolved => {}
        }
    }

    let prior_cleared: std::collections::BTreeSet<&str> =
        input.cleared.iter().map(String::as_str).collect();
    let unresolved: Vec<&SentenceMapping> = input
        .sentences
        .iter()
        .filter(|sentence| sentence.state == ClaimState::Unresolved)
        .collect();

    let mut verdict_index = 0usize;
    for sentence in &unresolved {
        if prior_cleared.contains(sentence.text.as_str()) {
            // An unchanged sentence cleared in an earlier attempt keeps its verified verdict.
            resolved += 1;
            if !cleared.contains(&sentence.text) {
                cleared.push(sentence.text.clone());
            }
            continue;
        }
        let Some(value) = input.verdicts.get(verdict_index) else {
            failing.push(FailingSentence {
                sentence: sentence.text.clone(),
                reason: "no verdict was recorded for this sentence".to_owned(),
            });
            verdict_index += 1;
            continue;
        };
        verdict_index += 1;
        match parse_verifier_verdict(value) {
            Ok(verdict) if verdict_passes(&verdict.verdict) => {
                resolved += 1;
                if !cleared.contains(&sentence.text) {
                    cleared.push(sentence.text.clone());
                }
            }
            Ok(verdict) => failing.push(FailingSentence {
                sentence: sentence.text.clone(),
                reason: if verdict.reason.trim().is_empty() {
                    format!("the verifier returned '{}'", verdict.verdict.trim())
                } else {
                    verdict.reason
                },
            }),
            Err(detail) => failing.push(FailingSentence {
                sentence: sentence.text.clone(),
                reason: detail,
            }),
        }
    }

    ReviewConvergeOut {
        ok: failing.is_empty(),
        failing,
        resolved,
        cleared,
    }
}

/// The three agents B06 owns.
pub fn agents() -> [AgentDefinition; 3] {
    [
        AgentDefinition {
            name: "blog-editor",
            profile: WIDE,
            system: EDITOR_SYSTEM,
        },
        AgentDefinition {
            name: "blog-fact-verifier",
            profile: WIDE,
            system: VERIFIER_SYSTEM,
        },
        AgentDefinition {
            name: "blog-fixer",
            profile: NARROW,
            system: FIXER_SYSTEM,
        },
    ]
}

/// The `blog.review` workflow: an explicit bounded chain (no unbounded loop).
pub fn review_definition() -> Definition {
    let agent_input = |profile: AgentProfile, system: &str, user: &str| {
        json!({
            "model": "local-llm",
            "max_turns": profile.max_turns,
            "max_tool_calls": profile.max_tool_calls,
            "timeout_ms": profile.timeout_ms,
            "messages": [
                {"role": "system", "content": system},
                {"role": "user", "content": user}
            ]
        })
    };
    let editor_node = |id: &str, body_ref: &str, first40_ref: &str, claim_map: &str| {
        let user = EDITOR_USER
            .replace("__BODY__", body_ref)
            .replace("__FIRST40__", first40_ref)
            .replace(
                "__VERBATIM__",
                &format!("{{{{nodes.{claim_map}.output.verbatim_claims}}}}"),
            );
        agent_node(id, agent_input(WIDE, EDITOR_SYSTEM, &user), WIDE)
    };
    let target_node = |id: &str,
                       verdict: &str,
                       convergence: &str,
                       check: &str,
                       sections: &str,
                       previous_unchanged: Option<&str>| {
        let mut input = json!({
            "verdict": verdict,
            "convergence": convergence,
            "check": check,
            "sections": sections,
            "beat_slices": "{{run.inputs.beat_slices}}",
            "dossier_toml": "{{run.inputs.dossier_toml}}",
            "contract": "{{run.inputs.contract}}",
            "vocabulary": "{{run.inputs.vocabulary}}",
            "questions": "{{run.inputs.questions}}"
        });
        if let Some(previous_unchanged) = previous_unchanged {
            input["previous_unchanged"] = json!(previous_unchanged);
        }
        action_node(id, "blog.review_target", input)
    };
    let fixer_node = |id: &str, attempt: usize, loop_id: &str| {
        let user = fixer_user(attempt, loop_id);
        agent_node(id, agent_input(NARROW, FIXER_SYSTEM, &user), NARROW)
    };
    let certify_final_node = |id: &str, editor: &str, converge: &str| {
        action_node(
            id,
            "blog.review_certify",
            json!({
                "writer_run": "{{run.inputs.writer_run}}",
                "verifier_run": "{{run.id}}",
                "verdict": format!("{{{{nodes.{editor}.output.output}}}}"),
                "convergence": format!("{{{{nodes.{converge}.output}}}}"),
                "dossier_toml": "{{run.inputs.dossier_toml}}"
            }),
        )
    };
    let claim_map_node = |id: &str, render: &str| {
        action_node(
            id,
            "blog.claim_map",
            json!({
                "slug": "{{run.inputs.slug}}",
                "body": format!("{{{{nodes.{render}.output.body}}}}"),
                "dossier_toml": "{{run.inputs.dossier_toml}}",
                "sections": format!("{{{{nodes.{render}.output.sections}}}}")
            }),
        )
    };
    let review_plan_node = |id: &str, claim_map: &str, cleared: Option<&str>| {
        let mut input = json!({
            "sentences": format!("{{{{nodes.{claim_map}.output.sentences}}}}")
        });
        if let Some(cleared) = cleared {
            input["cleared"] = json!(cleared);
        }
        action_node(id, "blog.review_plan", input)
    };
    let review_ok_node = |id: &str, plan: &str| {
        condition_node(
            id,
            &format!("{{{{nodes.{plan}.output.kind}}}}"),
            json!("plan"),
        )
    };
    let converge_node = |id: &str, claim_map: &str, loop_id: &str, cleared: Option<&str>| {
        let mut input = json!({
            "sentences": format!("{{{{nodes.{claim_map}.output.sentences}}}}"),
            "verdicts": format!("{{{{loops.{loop_id}.outputs}}}}")
        });
        if let Some(cleared) = cleared {
            input["cleared"] = json!(cleared);
        }
        action_node(id, "blog.review_converge", input)
    };
    let plan_split_refuse_node = |id: &str, plan: &str| {
        action_node(
            id,
            "blog.split_refuse",
            json!({
                "kind": format!("{{{{nodes.{plan}.output.kind}}}}"),
                "sentences": format!("{{{{nodes.{plan}.output.sentences}}}}")
            }),
        )
    };
    let render_node = |id: &str, prefix: &str| {
        let beat = |beat: &str| format!("{{{{{prefix}.beats.{beat}}}}}");
        action_node(
            id,
            "blog.render",
            json!({
                "contract": "{{run.inputs.contract}}",
                "draft": {
                    "sections": [
                        {"id": "claim", "text": beat("claim")},
                        {"id": "classical", "text": beat("classical")},
                        {"id": "transfer", "text": beat("transfer")},
                        {"id": "mechanism", "text": beat("mechanism")},
                        {"id": "evidence", "text": beat("evidence")},
                        {"id": "frontier", "text": beat("frontier")},
                        {"id": "action", "text": beat("action")}
                    ],
                    "questions": "{{run.inputs.questions}}"
                }
            }),
        )
    };
    let check_node = |id: &str, render: &str| {
        action_node(
            id,
            "blog.check",
            json!({
                "vocabulary": "{{run.inputs.vocabulary}}",
                "article": {
                    "slug": "{{run.inputs.slug}}",
                    "source": format!("{{{{nodes.{render}.output.html}}}}"),
                    // The OG cards the article declares and whether its named dossier exists are
                    // the caller's facts (the same ones the initial `check` node receives on
                    // `run.inputs.article`); the real checker needs them to judge `og-slug` and
                    // `research:`. The dossier bytes travel from the run so the ledger, artefact
                    // coverage and rq stance run on every re-check as at the first check.
                    "og_cards": "{{run.inputs.article.og_cards}}",
                    "dossier_present": "{{run.inputs.article.dossier_present}}",
                    "dossier_toml": "{{run.inputs.dossier_toml}}"
                }
            }),
        )
    };
    let recheck_node = |id: &str, state: Value, check: &str, editor: &str, convergence: &str| {
        action_node(
            id,
            "blog.review_recheck",
            json!({
                "state": state,
                "check": format!("{{{{nodes.{check}.output}}}}"),
                "verdict": format!("{{{{nodes.{editor}.output.output}}}}"),
                "convergence": format!("{{{{nodes.{convergence}.output}}}}")
            }),
        )
    };
    let terminal_refuse_node = |id: &str, recheck: &str| {
        action_node(
            id,
            "blog.split_refuse",
            json!({
                "code": "review_terminal",
                "last_verdict": format!(
                    "{{{{nodes.{recheck}.output.decision.Terminal.last_verdict}}}}"
                ),
                "detail": format!("{{{{nodes.{recheck}.output.decision.Terminal.finding}}}}")
            }),
        )
    };

    let clean_predicate = Predicate::And {
        of: vec![
            Predicate::Eq {
                left: json!("{{nodes.certify.output.accepted}}"),
                right: json!(true),
            },
            Predicate::Eq {
                left: json!("{{nodes.check.output.ok}}"),
                right: json!(true),
            },
        ],
    };
    let fixable_predicate = Predicate::Or {
        of: vec![
            Predicate::And {
                of: vec![
                    Predicate::Eq {
                        left: json!("{{nodes.certify.output.accepted}}"),
                        right: json!(true),
                    },
                    Predicate::Eq {
                        left: json!("{{nodes.check.output.ok}}"),
                        right: json!(false),
                    },
                ],
            },
            Predicate::And {
                of: vec![
                    Predicate::Eq {
                        left: json!("{{nodes.certify.output.accepted}}"),
                        right: json!(false),
                    },
                    Predicate::Eq {
                        left: json!("{{nodes.certify.output.publication_state}}"),
                        right: json!("fail"),
                    },
                ],
            },
            // A failed fact-verification convergence is a fixable failure: the failing sentence
            // is sent to the bounded fixer rather than terminating the review immediately.
            Predicate::Eq {
                left: json!("{{nodes.converge.output.ok}}"),
                right: json!(false),
            },
        ],
    };

    let nodes = vec![
        action_node(
            "check",
            "blog.check",
            json!({
                "vocabulary": "{{run.inputs.vocabulary}}",
                // Built explicitly so the check always carries the run's dossier bytes, whatever
                // the caller's `article` map does.
                "article": {
                    "slug": "{{run.inputs.article.slug}}",
                    "source": "{{run.inputs.article.source}}",
                    "og_cards": "{{run.inputs.article.og_cards}}",
                    "dossier_present": "{{run.inputs.article.dossier_present}}",
                    "dossier_toml": "{{run.inputs.dossier_toml}}"
                }
            }),
        ),
        action_node(
            "claim_map",
            "blog.claim_map",
            json!({
                "slug": "{{run.inputs.slug}}",
                "body": "{{run.inputs.body}}",
                "dossier_toml": "{{run.inputs.dossier_toml}}",
                "sections": "{{run.inputs.sections}}"
            }),
        ),
        // R08: the deterministic plan filters the claim map to its unresolved sentences. A claim
        // map with nothing unresolved is a zero-item plan and the review proceeds to the editor; a
        // claim map above the ceiling is a typed split, so no verifier starts on a truncated set.
        action_node(
            "review_plan",
            "blog.review_plan",
            json!({"sentences": "{{steps.2.output.sentences}}"}),
        ),
        condition_node("review.ok", "{{steps.3.output.kind}}", json!("plan")),
        loop_node("sentences", "{{steps.3.output.items}}", SENTENCE_CAP),
        // One fresh verifier per unresolved sentence, bound to that sentence and its candidates
        // only. The loop collects `loops.sentences.outputs`.
        agent_node(
            "verify",
            agent_input(WIDE, VERIFIER_SYSTEM, VERIFIER_USER),
            WIDE,
        ),
        // One deterministic authority reduces the claim map and the collected verdicts to pass/fail.
        action_node(
            "converge",
            "blog.review_converge",
            json!({
                "sentences": "{{steps.2.output.sentences}}",
                "verdicts": "{{loops.sentences.outputs}}"
            }),
        ),
        // A failed convergence is fixable, not an immediate terminal refusal: the editor and
        // certify still run (certify refuses a non-ok convergence) and `fixable` sends the failing
        // sentence to the bounded fixer chain below.
        editor_node(
            "editor",
            "{{run.inputs.body}}",
            "{{steps.1.output.evidence.first_40_words}}",
            "claim_map",
        ),
        // B06.8: the authoring run cannot certify its own draft; a verdict needs its quote. R08:
        // certify also consumes `blog.review_converge`; a non-`ok` convergence can never certify.
        action_node(
            "certify",
            "blog.review_certify",
            json!({
                "writer_run": "{{run.inputs.writer_run}}",
                "verifier_run": "{{run.id}}",
                // After a variable-length loop the step positions shift, so every later reference
                // is by node id (and the fixer chain's ids are dot-free for exactly that reason).
                "verdict": "{{nodes.editor.output.output}}",
                "convergence": "{{nodes.converge.output}}",
                // R09.7: the pass row records the exact dossier bytes it certified. The action
                // falls back to the run's own `inputs.dossier_toml`; this keeps the certified
                // bytes on the input so a run that carries them still has them at the gate.
                "dossier_toml": "{{run.inputs.dossier_toml}}"
            }),
        ),
        // A clean article (certified pass AND deterministic check clean) goes straight to its
        // terminal render; nothing reaches a fixer. `clean` is the conjunction of both facts.
        condition_predicate_node("clean", clean_predicate),
        // Only an actually failing article enters `fix1`: the check is dirty on a certified pass
        // (the deterministic finding failed), certify returned `accepted: false` with the editor's
        // `fail` verdict, or `blog.review_converge` returned `ok: false`. An `unverifiable` certify
        // result with an ok convergence is none of these and routes to the typed refusal, never to
        // a fixer or a render.
        condition_predicate_node("fixable", fixable_predicate),
        action_node(
            "unaccepted_refuse",
            "blog.split_refuse",
            json!({
                "code": "review_terminal",
                "last_verdict": "{{nodes.certify.output.publication_state}}",
                "detail": "{{nodes.certify.output}}"
            }),
        ),
        render_node("render_clean", "run.inputs.sections"),
        // B06.4: exactly three bounded fix → apply → re-render → check → fresh editor → recheck
        // attempts — no loop, no fourth attempt. The fixer's target beat and minimal dossier
        // slice are derived deterministically from the actual failure before each fix; nothing is
        // run from a constant beat or the whole dossier. The recheck's Decision branches:
        // Passed → the terminal render, Recheck → the next derived fix, Terminal → the typed
        // refusal (never a rendered hand-off).
        target_node(
            "target1",
            "{{nodes.editor.output.output}}",
            "{{nodes.converge.output}}",
            "{{nodes.check.output}}",
            "{{run.inputs.sections}}",
            None,
        ),
        loop_node(
            "fixloop1",
            "{{nodes.target1.output.targets}}",
            FIX_TARGET_CAP,
        ),
        fixer_node("fix1", 1, "fixloop1"),
        apply_node(
            "apply1",
            "{{run.inputs.sections}}",
            "{{loops.fixloop1.outputs}}",
        ),
        render_node("render1", "nodes.apply1.output.sections"),
        check_node("check1", "render1"),
        // Re-verify the fixed article: a fresh claim map, plan, one verifier per unresolved
        // sentence and a deterministic convergence run before the re-check.
        claim_map_node("claim_map1", "render1"),
        review_plan_node(
            "review_plan1",
            "claim_map1",
            Some("{{nodes.converge.output.cleared}}"),
        ),
        review_ok_node("review1.ok", "review_plan1"),
        loop_node(
            "sentences1",
            "{{nodes.review_plan1.output.items}}",
            SENTENCE_CAP,
        ),
        agent_node(
            "verify1",
            agent_input(WIDE, VERIFIER_SYSTEM, &verifier_user("sentences1")),
            WIDE,
        ),
        converge_node(
            "converge1",
            "claim_map1",
            "sentences1",
            Some("{{nodes.converge.output.cleared}}"),
        ),
        plan_split_refuse_node("split_refuse1", "review_plan1"),
        // B06 requires the L2 editor to re-run on the whole fixed article, not to reuse the
        // pre-fix verdict.
        editor_node(
            "editor1",
            "{{nodes.render1.output.body}}",
            "{{nodes.check1.output.evidence.first_40_words}}",
            "claim_map1",
        ),
        recheck_node("recheck1", json!({}), "check1", "editor1", "converge1"),
        condition_node(
            "passed1",
            "{{nodes.recheck1.output.decision}}",
            json!("Passed"),
        ),
        condition_node(
            "again1",
            "{{nodes.recheck1.output.decision}}",
            json!("Recheck"),
        ),
        target_node(
            "target2",
            "{{nodes.editor1.output.output}}",
            "{{nodes.converge1.output}}",
            "{{nodes.check1.output}}",
            "{{nodes.apply1.output.sections}}",
            Some("{{nodes.apply1.output.unchanged_beats}}"),
        ),
        loop_node(
            "fixloop2",
            "{{nodes.target2.output.targets}}",
            FIX_TARGET_CAP,
        ),
        fixer_node("fix2", 2, "fixloop2"),
        apply_node(
            "apply2",
            "{{nodes.apply1.output.sections}}",
            "{{loops.fixloop2.outputs}}",
        ),
        render_node("render2", "nodes.apply2.output.sections"),
        check_node("check2", "render2"),
        claim_map_node("claim_map2", "render2"),
        review_plan_node(
            "review_plan2",
            "claim_map2",
            Some("{{nodes.converge1.output.cleared}}"),
        ),
        review_ok_node("review2.ok", "review_plan2"),
        loop_node(
            "sentences2",
            "{{nodes.review_plan2.output.items}}",
            SENTENCE_CAP,
        ),
        agent_node(
            "verify2",
            agent_input(WIDE, VERIFIER_SYSTEM, &verifier_user("sentences2")),
            WIDE,
        ),
        converge_node(
            "converge2",
            "claim_map2",
            "sentences2",
            Some("{{nodes.converge1.output.cleared}}"),
        ),
        plan_split_refuse_node("split_refuse2", "review_plan2"),
        editor_node(
            "editor2",
            "{{nodes.render2.output.body}}",
            "{{nodes.check2.output.evidence.first_40_words}}",
            "claim_map2",
        ),
        recheck_node(
            "recheck2",
            json!("{{nodes.recheck1.output.state}}"),
            "check2",
            "editor2",
            "converge2",
        ),
        condition_node(
            "passed2",
            "{{nodes.recheck2.output.decision}}",
            json!("Passed"),
        ),
        condition_node(
            "again2",
            "{{nodes.recheck2.output.decision}}",
            json!("Recheck"),
        ),
        target_node(
            "target3",
            "{{nodes.editor2.output.output}}",
            "{{nodes.converge2.output}}",
            "{{nodes.check2.output}}",
            "{{nodes.apply2.output.sections}}",
            Some("{{nodes.apply2.output.unchanged_beats}}"),
        ),
        loop_node(
            "fixloop3",
            "{{nodes.target3.output.targets}}",
            FIX_TARGET_CAP,
        ),
        fixer_node("fix3", 3, "fixloop3"),
        apply_node(
            "apply3",
            "{{nodes.apply2.output.sections}}",
            "{{loops.fixloop3.outputs}}",
        ),
        render_node("render3", "nodes.apply3.output.sections"),
        check_node("check3", "render3"),
        claim_map_node("claim_map3", "render3"),
        review_plan_node(
            "review_plan3",
            "claim_map3",
            Some("{{nodes.converge2.output.cleared}}"),
        ),
        review_ok_node("review3.ok", "review_plan3"),
        loop_node(
            "sentences3",
            "{{nodes.review_plan3.output.items}}",
            SENTENCE_CAP,
        ),
        agent_node(
            "verify3",
            agent_input(WIDE, VERIFIER_SYSTEM, &verifier_user("sentences3")),
            WIDE,
        ),
        converge_node(
            "converge3",
            "claim_map3",
            "sentences3",
            Some("{{nodes.converge2.output.cleared}}"),
        ),
        plan_split_refuse_node("split_refuse3", "review_plan3"),
        editor_node(
            "editor3",
            "{{nodes.render3.output.body}}",
            "{{nodes.check3.output.evidence.first_40_words}}",
            "claim_map3",
        ),
        recheck_node(
            "recheck3",
            json!("{{nodes.recheck2.output.state}}"),
            "check3",
            "editor3",
            "converge3",
        ),
        condition_node(
            "passed3",
            "{{nodes.recheck3.output.decision}}",
            json!("Passed"),
        ),
        // A typed split is a terminal refusal: the run ends `Failed`, never `Succeeded` with a
        // Pending editor and certify. The node input carries the plan's dropped sentences.
        action_node(
            "split_refuse",
            "blog.split_refuse",
            json!({
                "kind": "{{steps.3.output.kind}}",
                "sentences": "{{steps.3.output.sentences}}"
            }),
        ),
        // Terminal refusal nodes: each attempt's non-Passed/non-Recheck outcome (only attempt 3
        // is reachable; RecheckLoop returns Terminal at MAX_ATTEMPTS) fails the run with a typed
        // code naming the last verdict and never renders a hand-off.
        terminal_refuse_node("terminal_refuse1", "recheck1"),
        terminal_refuse_node("terminal_refuse2", "recheck2"),
        terminal_refuse_node("terminal_refuse3", "recheck3"),
        // The hand-off: render the REVIEWED sections of the passing attempt (the corrected
        // `blog.review_fix` output; `RecheckLoop` carries only attempts/last/passed). One render
        // per Passed branch because each attempt's latest sections live on its own apply node.
        // Inputs: `run.inputs.contract` (the `RenderContract`) and `run.inputs.questions` (the
        // closing Q&A pairs the draft needs) are required alongside the existing inputs.
        render_node("render_final1", "nodes.apply1.output.sections"),
        render_node("render_final2", "nodes.apply2.output.sections"),
        render_node("render_final3", "nodes.apply3.output.sections"),
        // A fix-loop pass must record its passing review as well: `blog.review_certify` here
        // certifies the final editor verdict + convergence before the terminal render, so
        // `blog.publish` finds the passing review row required for publication.
        certify_final_node("certify_final1", "editor1", "converge1"),
        certify_final_node("certify_final2", "editor2", "converge2"),
        certify_final_node("certify_final3", "editor3", "converge3"),
    ];

    let edges = vec![
        edge("check", "claim_map"),
        edge("claim_map", "review_plan"),
        edge("review_plan", "review.ok"),
        branch("review.ok", "sentences", EdgeWhen::True),
        branch("review.ok", "split_refuse", EdgeWhen::False),
        branch("sentences", "verify", EdgeWhen::Each),
        edge("verify", "sentences"),
        branch("sentences", "converge", EdgeWhen::Done),
        edge("converge", "editor"),
        edge("editor", "certify"),
        edge("certify", "clean"),
        branch("clean", "render_clean", EdgeWhen::True),
        branch("clean", "fixable", EdgeWhen::False),
        branch("fixable", "target1", EdgeWhen::True),
        branch("fixable", "unaccepted_refuse", EdgeWhen::False),
        edge("target1", "fixloop1"),
        branch("fixloop1", "fix1", EdgeWhen::Each),
        edge("fix1", "fixloop1"),
        branch("fixloop1", "apply1", EdgeWhen::Done),
        edge("apply1", "render1"),
        edge("render1", "check1"),
        edge("check1", "claim_map1"),
        edge("claim_map1", "review_plan1"),
        edge("review_plan1", "review1.ok"),
        branch("review1.ok", "sentences1", EdgeWhen::True),
        branch("review1.ok", "split_refuse1", EdgeWhen::False),
        branch("sentences1", "verify1", EdgeWhen::Each),
        edge("verify1", "sentences1"),
        branch("sentences1", "converge1", EdgeWhen::Done),
        edge("converge1", "editor1"),
        edge("editor1", "recheck1"),
        edge("recheck1", "passed1"),
        branch("passed1", "certify_final1", EdgeWhen::True),
        edge("certify_final1", "render_final1"),
        branch("passed1", "again1", EdgeWhen::False),
        branch("again1", "target2", EdgeWhen::True),
        branch("again1", "terminal_refuse1", EdgeWhen::False),
        edge("target2", "fixloop2"),
        branch("fixloop2", "fix2", EdgeWhen::Each),
        edge("fix2", "fixloop2"),
        branch("fixloop2", "apply2", EdgeWhen::Done),
        edge("apply2", "render2"),
        edge("render2", "check2"),
        edge("check2", "claim_map2"),
        edge("claim_map2", "review_plan2"),
        edge("review_plan2", "review2.ok"),
        branch("review2.ok", "sentences2", EdgeWhen::True),
        branch("review2.ok", "split_refuse2", EdgeWhen::False),
        branch("sentences2", "verify2", EdgeWhen::Each),
        edge("verify2", "sentences2"),
        branch("sentences2", "converge2", EdgeWhen::Done),
        edge("converge2", "editor2"),
        edge("editor2", "recheck2"),
        edge("recheck2", "passed2"),
        branch("passed2", "certify_final2", EdgeWhen::True),
        edge("certify_final2", "render_final2"),
        branch("passed2", "again2", EdgeWhen::False),
        branch("again2", "target3", EdgeWhen::True),
        branch("again2", "terminal_refuse2", EdgeWhen::False),
        edge("target3", "fixloop3"),
        branch("fixloop3", "fix3", EdgeWhen::Each),
        edge("fix3", "fixloop3"),
        branch("fixloop3", "apply3", EdgeWhen::Done),
        edge("apply3", "render3"),
        edge("render3", "check3"),
        edge("check3", "claim_map3"),
        edge("claim_map3", "review_plan3"),
        edge("review_plan3", "review3.ok"),
        branch("review3.ok", "sentences3", EdgeWhen::True),
        branch("review3.ok", "split_refuse3", EdgeWhen::False),
        branch("sentences3", "verify3", EdgeWhen::Each),
        edge("verify3", "sentences3"),
        branch("sentences3", "converge3", EdgeWhen::Done),
        edge("converge3", "editor3"),
        edge("editor3", "recheck3"),
        edge("recheck3", "passed3"),
        branch("passed3", "certify_final3", EdgeWhen::True),
        edge("certify_final3", "render_final3"),
        branch("passed3", "terminal_refuse3", EdgeWhen::False),
    ];

    Definition {
        schema: SCHEMA_VERSION,
        nodes,
        edges,
    }
}

/// The three agent node ids the workflow declares, in order.
pub fn agent_node_ids(definition: &Definition) -> Vec<String> {
    definition
        .nodes
        .iter()
        .filter(|node| node.action.as_deref() == Some(AGENT_ACTION))
        .map(|node| node.id.clone())
        .collect()
}

fn action_node(id: &str, action: &str, input: serde_json::Value) -> Node {
    Node {
        id: id.to_owned(),
        kind: NodeKindTag::Action,
        action: Some(action.to_owned()),
        input_template: Some(input),
        on_error: None,
        max_attempts: None,
        timeout_ms: None,
        procedure_key: None,
        inputs: None,
        predicate: None,
        items: None,
        max_iterations: None,
        gate_kind: None,
        scenario_keys: Vec::new(),
    }
}

fn agent_node(id: &str, input: serde_json::Value, profile: AgentProfile) -> Node {
    let mut node = action_node(id, AGENT_ACTION, input);
    node.timeout_ms = Some(profile.timeout_ms.min(crate::definition::MAX_TIMEOUT_MS));
    node
}

/// The `blog.review_fix` node: apply the round's per-beat fixer patches with scope enforced and
/// the contract/vocabulary/questions supplied so the action can enforce the series word band.
fn apply_node(id: &str, sections: &str, requests: &str) -> Node {
    action_node(
        id,
        "blog.review_fix",
        json!({
            "sections": sections,
            "requests": requests,
            "contract": "{{run.inputs.contract}}",
            "vocabulary": "{{run.inputs.vocabulary}}",
            "questions": "{{run.inputs.questions}}",
        }),
    )
}

fn loop_node(id: &str, items: &str, max_iterations: u32) -> Node {
    Node {
        id: id.to_owned(),
        kind: NodeKindTag::Loop,
        action: None,
        input_template: None,
        on_error: None,
        max_attempts: None,
        timeout_ms: None,
        procedure_key: None,
        inputs: None,
        predicate: None,
        items: Some(json!(items)),
        max_iterations: Some(max_iterations),
        gate_kind: None,
        scenario_keys: Vec::new(),
    }
}

fn condition_node(id: &str, left: &str, right: serde_json::Value) -> Node {
    Node {
        id: id.to_owned(),
        kind: NodeKindTag::Condition,
        action: None,
        input_template: None,
        on_error: None,
        max_attempts: None,
        timeout_ms: None,
        procedure_key: None,
        inputs: None,
        predicate: Some(Predicate::Eq {
            left: json!(left),
            right,
        }),
        items: None,
        max_iterations: None,
        gate_kind: None,
        scenario_keys: Vec::new(),
    }
}

fn condition_predicate_node(id: &str, predicate: Predicate) -> Node {
    Node {
        id: id.to_owned(),
        kind: NodeKindTag::Condition,
        action: None,
        input_template: None,
        on_error: None,
        max_attempts: None,
        timeout_ms: None,
        procedure_key: None,
        inputs: None,
        predicate: Some(predicate),
        items: None,
        max_iterations: None,
        gate_kind: None,
        scenario_keys: Vec::new(),
    }
}

fn edge(from: &str, to: &str) -> Edge {
    Edge {
        from: from.to_owned(),
        to: to.to_owned(),
        when: None,
    }
}

fn branch(from: &str, to: &str, when: EdgeWhen) -> Edge {
    Edge {
        from: from.to_owned(),
        to: to.to_owned(),
        when: Some(when),
    }
}
