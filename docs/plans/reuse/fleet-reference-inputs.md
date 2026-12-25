---
document: reuse/fleet-reference-inputs
version: 1
status: draft
author: programme-architect
date: 2026-12-13
reviewer: SRO
review_date: 2027-01-15
related_project: BLOG-PROGRAMME, W1, T6, T13
rationale: the owner's private development fleet already exercises the delivery and blog-authoring methods the conveyor must implement; recording it as a reference input keeps the models in one place without creating a dependency
---

# Fleet reference inputs

**Boundary.** The owner's private development fleet is an **input to be analysed**, never a platform
to depend on. It is a separate repository and toolchain with its own lifecycle; the conveyor takes
no runtime dependency on it, imports no credential, prompt or script, and copies code only through a
recorded decision (D4's posture, applied to the fleet). What it supplies is a **worked model**: a
delivery method and a blog-authoring pipeline that the conveyor's own projects implement in-product.

Two inputs are recorded here:

1. the fleet's **delivery machinery** — the model for the conveyor's work claims, unit protocol,
   gates, evidence and build routing (T0–T2, T6, T13, T5);
2. the fleet's **blog authoring** — the model for the blog and web-presence capability the marketing
   programme delivers (BLOG-PROGRAMME, M4, M5A, W1).

## 1. Delivery machinery — the reference model

The fleet's method is the same method the conveyor's unit protocol encodes; the table names the
reference artefact by role, and the conveyor project that should cite it.

| Conveyor capability | Fleet reference (by role) | Where the conveyor cites it |
|---|---|---|
| Work is claimed by a pushed branch, never by conversation | a claim-before-branch guard, a claim skill, a stale-claim reaper and a board janitor agent | T0/T1/T2 — the unit protocol (`03-DELIVERY.md`) |
| One unit = one lane = one PR | branch-rule, push and comment skills; a duplicate-PR guard; a PR-window guard | T1/T2 — the lane contract |
| The BDD delivery item | the BDD skill (story, Gherkin with `@verify`, INVEST, per-scenario DoD) | T0/T2 — SPEC_V2 §5.8 and the unit contract |
| Gate evidence and exit codes | gate-run, exit-code, gate-evidence and failure-triage skills; the masked-exit guard | T6 — development projects; T5 — measured improvement |
| Build routing | the rust-build skill and the build guard; no compiling build on shared hardware | T6/T13 — the routing policy |
| Secrets and rule integrity | credential-material and rule-file guards | T13 — tool and credential governance |
| Serialised browser work | a machine-wide browser lease, its gate and a browser agent | T13/T14 — a tool with an effect class |
| Independent review before a merge | an adversarial PR auditor and fast/deep validators | T6/T12 — the verification ladder |
| Merge and live verification | merge-verification and red-main scripts | T7/T12 — release receipt and live probe |

Each row is a **model to re-implement as rows and gates**, not a script to port: the conveyor's
version is an action, a policy row or a gate in its own registry (D80, AP-10).

## 2. Blog authoring — the reference pipeline

The fleet runs blog authoring as a chain of single-purpose roles with a checked dossier between the
steps. The conveyor's blog plans (B01–B10) describe the same chain; the fleet is where the shape is
worked out.

| Step | Fleet reference (by role) | Conveyor plan / project |
|---|---|---|
| Commission | a commissioner agent claims one unclaimed backlog row and emits a brief (slug, series, research question, sources, artefacts, dependencies) | B02 — commissioning and claim; BLOG-PROGRAMME |
| Research | a researcher agent writes a dossier of source claims, conveyor artefacts with dates, and open questions; a ledger check must be green | B03/B04 — research and the dossier model |
| Visuals | an illustrator agent writes a figure manifest plus committed source and renders offline; provenance, caption and licence are recorded | B04/B09 — figures and provenance; M5A for media |
| Draft | a writer agent writes the article from the dossier and the template against the manifest (title, description, a falsifiable claim, series, audience, evidence level, sources, dates, share text, canonical, OG asset) | B05/B09 — divergent authoring and the content contract |
| Review | a fresh, read-only editor agent checks the draft against the spec and returns PASS/FAIL/UNVERIFIABLE per row; it never edits | B06 — review and validation; T6's separation of duties |
| Publish | the static site repository: a PR runs i18n and dist-drift checks, a build commits `dist/`, a merge deploys the image; no CMS | B07 — publish and retrieval verification; W1's publish seam |
| Prove retrieval | a post-publish knowledge refresh ingests the sitemap and a retrieval check proves the article is findable | B07/B08; C1's instruments |

**What is generic** (a tenant-parameterisable contract the conveyor should carry as rows): role
separation, the dossier schema, the manifest and its checker, the evidence discipline, the fresh-agent
review, figure provenance, and the publish-plus-retrieval gate. **What is house-specific** and must
be tenant configuration, never core code: the seven-beat structure and house thesis, the taxonomy and
research-question register, the source registry, branding, and the chat RAG binding.

## 3. What each project cites

- **BLOG-PROGRAMME** — the pipeline above as the reference for B02–B07; the dossier and manifest are
  the model for the content contract (B09), measured by the retrieval proof.
- **M4 marketing** — the briefing and review roles as the campaign-content pattern; content still
  runs through M5A.
- **M5A content creation** — the figure/provenance discipline for stills and audio.
- **W1 web presence** — the publish → dist → deploy → retrieval claim as the acceptance shape of the
  publish seam; W1 owns content publication into the shared harness, not the harness.
- **T6/T13/T5** — the delivery machinery table as the model for unit claims, gate evidence and
  measured improvement.

## 4. What the fleet does not settle

The fleet is a reference, not a specification. Where it and SPEC_V2 disagree, SPEC_V2 governs; where
the fleet carries a capability the conveyor has not planned, the gap is a project decision, not an
import. No fleet credential, prompt held privately, or script is copied into this repository; an
adoption is a decision with its reason recorded.
