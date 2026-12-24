---
document_id: "01a27597-4206-717a-8065-b97804e8a6ee"
version: 1
title: "Architecture Analysis — S21 Message construction (retrospective, 2026-11-28)"
project: "S21"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:41:19.330301+00:00"
---

# Architecture Analysis — S21 Message construction (retrospective, Phase G)

## Current state

At the pinned snapshot the project carries five tables — `prompt`, `prompt_section`, `decision_option_set`, `decision_option_set_option` and `organisation_layer` — the recipe, handoff, ladder, option and organisation-layer action families, and the prompt, memory, knowledge and executor modules across eleven build steps. The plan's status is built, the nine linked issues are closed, and the record measures built; the production-derived readiness record carries the project closed, its manifest declares no closure checks and pins it active, and the factory's reopen step restores active before the rework. The upstream seams the plan reads — the procedure, capability, knowledge, audit and retrieval surfaces — exist at the same snapshot.

## Options considered

Five choices were weighed. A fixed template against run-time selection: selection won, because a present but irrelevant section costs tokens and hides the fact that mattered. Storing the compiled text against storing only the pin and the SHA-256: hash-only won, so the prompt is not a second store to secure. A second retrieval path inside the compile transaction against one path called after the commit: the single path won. A caller-supplied laya verdict against an engine exchange the action verifies: verification won. And auto-applying an accepted draft against parking by default: park won, with the policy opting in.

## Risks

The same three risks the inception records recur here at architecture level: a second prompt surface drifting from the one compiler; the live proof blocked on a licensed caller and a reachable router and laya bridge; and tenant-authored recipes changing trust order or budget. The design answers each structurally — one renderer, one retrieval implementation, one dispatch map, one apply helper — but a review must still check that a new surface uses them rather than merely citing them. No risk is closed by prose.

## Dependency map

The slice plan's frontmatter declares seven upstream dependencies: S09 supplies retrieval and the strata packs the knowledge section queries; S11 the procedure and step rows the request renders; S13 the `agent.run` surface the executor extends; S15 the capability and knowledge tables; S16 the prompt audit that names the compiled text; and T2 and T13 the release and executor contract the runtime dispatches on. The project row records the same edges. The executor budget mechanism is outside every S21 step and arrives from another lane, and the live proof depends on the owner provisioning a licensed caller.
