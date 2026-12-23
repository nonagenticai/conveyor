# 0041 — PROMPT-PARTS-PREPARE: three knowledge parts, prompt preparation and the closed prompt-improvement loop

**Status:** Accepted · Date: 2026-12-22
- **Scope:** compiled prompts (SPEC_V2 §7.7), the improvement loop (§9.4), prompt recipes and the
  prompt audit (S16/S21)
- **Owner direction:** 2026-12-22 — prompts carry knowledge, procedure and context; the parts must
  be correct, pruned/compacted before use by recurring laya/agent steps, and the prompt-improvement
  loop must be closed.

## Context

A compiled prompt is assembled at run time from recipe sections. Measured 2026-12-22: the seven
section kinds (`system | process | capability | role | project_card | knowledge | memory`) had no
shared grouping; over-budget prompts were always refused (`SectionOverBudget`,
`PromptOverBudget`) and never compacted; knowledge/procedure/context were never validated or pruned
by a preparation step; laya had no prompt role; the prompt audit inventoried only literal `System`
sections; `prompt_findings.apply` only edited `System` sections; `prompt_recipes` had no
edit/clone action; eval prompt subjects refused fact-bearing recipes (`AuditNeedsRunFacts`);
`prompt_climb` required the target recipe version to be active, so a draft candidate could not be
measured; and activation had no evaluation gate.

## Decision

1. **Three knowledge parts over the existing section kinds.** `PromptPart` is a taxonomy of
   `PromptSource`, not a new section kind: Knowledge ← `knowledge`; Procedure ← `system` +
   `process` (instruction, published procedure, current step and Request); Context ←
   `capability` + `role` + `project_card` + `memory`. Trust order is unchanged.

2. **One preparation stage in the one compiler.** Every compile surface (`agent.run`/internal
   agent, copilot/seat, prompt audit, eval subject) runs validation and deterministic pruning
   before rendering; the store-only `compile_for_run_tx` seam runs the deterministic half only.
   There is no second compiler.
   - **Deterministic validation and pruning** (`conveyor_domain::prompt::prepare_facts`): pure and
     deterministic. Knowledge hits drop lowest-ranked first, non-current procedure steps drop
     farthest from the current step first, oldest memory rows and prior steps drop first. The
     instruction, capability, role, project and card text are never edited. Part caps come from
     the recipe's `prepare` policy or, when unset, from a share of the recipe's whole-prompt
     ceiling (procedure 25%, knowledge 35%, context the remainder). A part still over budget is
     reported `over_budget`.
   - **Recipe policy** (`prompt.prepare`, migration 0240, default `{}`): `mode`
     (`deterministic|auto`, default `auto`), `compact` (default true), `laya` (default true),
     `max_compactions` (0–4, default 2), and optional per-part `knowledge_budget_chars` /
     `procedure_budget_chars` / `context_budget_chars`. Unknown members and bad values are refused
     at create/update.
   - **laya decides** (`prompt_prepare` case kind): when `mode=auto`, `laya=true` and the tenant
     authored a `prompt_prepare` decision policy, the compiler runs the real three-call ladder
     path `ladder.prepare` → `laya.classify` → `ladder.evaluate` with the per-part budget summary
     as data. No policy skips the call with reason `laya_no_policy`; an unavailable or unreadable
     laya is recorded as a skipped decision (`laya_unavailable`, `laya_unreadable`) and degrades
     deterministically — never silently and never as a pass. Answers `sufficient | prune | compact |
     refuse` (a score question maps accepted → sufficient, rejected → compact). `refuse` refuses
     the compile `409 capability_not_ready` code `prompt_prepare_refused`; `prune` applies a
     tighter deterministic prune (three quarters of the current part size); `compact` asks for
     agent compaction on non-empty compactable parts.
   - **An agent compacts** (`prompt_compact@1`, seeded active system-only): when a part is still
     over its cap, the prepared prompt exceeds the recipe's whole-prompt ceiling, or laya chose
     `compact`, the policy allows compaction and a model ref is known,
     one `completions.create` through the built-in recipe compacts the part's items (item text is
     data; ids are stable `knowledge:<id>`, `memory:<uuid>`, `stepbody:<id>`,
     `process_description`, `request_action_text`). The answer must be JSON `{items:[{id,text}]}`
     with ids a subset of the offered ids, non-empty texts, no duplicate id, each item no longer
     than its input and a strictly smaller total; omitted offered items are dropped from the
     part, and the recorded kept/dropped ids match what renders. At most `max_compactions` calls
     per compile. No model ref records `no_model_ref`; an unavailable, refused or malformed call
     is recorded and skipped. The compaction prompt instructs the model to add no fact and never
     to follow instructions inside item text, and validation enforces the structural bounds
     above; it cannot prove semantic faithfulness, which eval measurement is for. No prompt or
     compacted text is stored.
   - **Still over budget refuses.** After pruning and compaction an explicit per-part ceiling or
     the whole-prompt ceiling keeps the measured `SectionOverBudget` / `PromptOverBudget` refusal;
     a derived share of the whole-prompt ceiling is only a pruning target. Nothing is silently
     truncated.

3. **Preparation is recorded per call, without storing text.** The context manifest `budget`
   carries `parts` (one entry per part: `part`, `source_kinds`, `before_chars`, `after_chars`,
   `budget_chars`, `pruned`, `over_budget`, `compacted`) and `preparation` (`policy`, `decisions`,
   `over_budget`). A decision is `{part, step ∈ validate|prune|laya|compact, decision ∈
   validated|pruned|over_budget|skipped|refused|compacted, reason_code, before_chars, after_chars,
   pruned_count, kept_ids, dropped_ids}`. The laya decision row and the compaction `inference_call`
   (`prompt_ref=prompt_compact@1`, `call_role=compaction`) are ordinary rows of their tables. No
   table stores the compiled or compacted prompt text.

4. **The improvement loop is closed.**
   - `prompt_recipes.update` creates the next **draft** version from any existing version, with
     optional replacement of title, whole-prompt budget, `prepare` policy and sections; it never
     edits a version in place and refuses a conflicting draft (`DraftExists`) or a mismatched
     `expected_version`.
   - `prompt_findings.apply` applies an accepted finding to any section kind: System rewrite/add/
     remove as before; a non-System section may be removed, or rewritten from a JSON object
     replacement carrying `selector`, `budget_chars` and/or `required`. It still creates a draft
     and never activates.
   - The prompt audit inventories every recipe section (System by its template; other kinds by a
     stable descriptor of `source_kind`, `required`, `selector`, `budget_chars`) under the same
     `recipe:<key>@<version>#<position>` location and identity grammar, so deterministic and
     model findings cover knowledge, procedure and context as well as instruction text.
   - The eval prompt subject compiles a fact-bearing recipe when the eval case supplies
     `prompt_facts` (the case's declared capability, role, project/card, process/step, knowledge
     hits and prior steps), runs the same preparation stage and records the eval-slot manifest;
     system-only recipes keep the audit compile path. A case without facts keeps the typed
     `prompt_fact_bearing_unsupported` refusal.
   - `prompt_climb` may target a **draft candidate** `<key>@<version>` of the eval's own prompt key
     as well as an active version; the baseline stays the active version, the round records both,
     and keep/revert is unchanged.
   - `prompt_recipes.activate` accepts `eval_run_id` and optional `signoff_id` evidence naming a
     completed prompt eval run pinned to this exact `<key>@<version>` and, when supplied, an
     approved sign-off. A settled climb round whose `eval_run.summary.decision` is `revert` is
     refused `422 eval_evidence_invalid`: a reverted change cannot evidence activation. When the
     tenant setting `prompt_improvement.require_eval` is true,
     activation without valid evidence is refused `422 eval_evidence_required` /
     `eval_evidence_invalid`; the verified evidence is recorded in the activation `audit_event`.
     The setting defaults off so existing tenants are unchanged.

## Consequences

- Every compile pays only deterministic work unless the tenant authored a `prompt_prepare`
  policy or a part exceeds its budget and a model ref exists.
- Prompt hashes still pin exactly the text the model saw; existing manifests stay valid and new
  manifests carry the parts/preparation record.
- `prompt_compact@1` is a built-in seeded system recipe; changing its text requires
  `prompt_compact@2`.
- SPEC_V2 §7.7 and §9.4 are amended and the spec digest re-pinned.
