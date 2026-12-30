---
document: BLOG-PROGRAMME/architecture-analysis
version: 1
status: draft
project: BLOG-PROGRAMME
category: architecture-analysis
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
artifact_kind: architecture-analysis
phase: g
plateau: hld
---

# BLOG-PROGRAMME — the conveyor-native blog programme — Architecture analysis

## Capability and boundary

The project delivers **C-10 Marketing** and owns the application service **AS-32 Blog**
(`docs/plans/architecture/services/AS-32-blog.md`), layer application, business service BS-10,
providers `apps/server` (R-A01) and `crates/actions` (R-A05). The A3 plan records the boundary as
"owns AS-32", canonical component `AS-32`, canonical interfaces none.

## Architecture contract (A3 plan)

| Field | Value |
|---|---|
| ADM phase / plateau | g / hld (proposed default; delivery project governed at ADM Phase G) |
| Mandatory artefacts | `compliance_review` |
| Compliance gate | phase g, artefact `compliance_review`, status `pending-baseline (A4)` |
| Requirements | CON-01, RQ-08, RQ-13 |
| Deliverable | `a84b6841-10c7-5f67-81c2-cefe3840fe26` carrying 18 declared outputs |

## Components and data

- **Actions:** the 38-action `blog.*` family — commissioning (`blog.commission_check`,
  `blog.start`, `blog.claim_map`, `blog.claims_query`, `blog.rq`), research/dossier
  (`blog.research_plan`, `blog.research_compose`, `blog.dossier_slice`, `blog.dossier_merge`,
  `blog.dossier_export`, `blog.dossier_validate`), authoring/contract (`blog.beat_slices`,
  `blog.framings_plan`, `blog.cores_compose`, `blog.contract_build`, `blog.contract_check`,
  `blog.check_shape`, `blog.check`, `blog.index_check`, `blog.split_refuse`), vocabulary and
  metrics (`blog.vocabulary_load`, `blog.vocabulary_fetch`, `blog.spec_bundle`,
  `blog.manifest_parse`, `blog.metrics`), render (`blog.render`, `blog.og_render`), review
  (`blog.review_plan`, `blog.review_target`, `blog.review_converge`, `blog.review_fix`,
  `blog.review_certify`, `blog.review_recheck`, `blog.check_merge_plan`) and publication
  (`blog.publish`, `blog.pr_status`, `blog.verify_start`, `blog.verify_retrieval`).
- **Data:** five typed evidence tables in `migrations/0167_blog_evidence.sql`; the blog evidence
  rows are authoritative at the gate.
- **Workflows:** `blog.research`, `blog.divergent_authoring`, `blog.review`
  (`seed/processes/workflows/catalogue.yaml`).
- **Model-backed register:** `docs/architecture/blog-programme/manifest.json` binds 8 models to
  11 artefact files and 5 process artefacts. On 2026-12-30 the live record holds 34 typed artefact
  rows (19 approved, 15 superseded; phases a 4, b 17, c 10, d 1, e 2): 29 diagrams, 4 catalogs and
  1 matrix.

## Integration

The publish step targets the estate website repository through one pull request and never merges;
post-publication retrieval is verified at the merge SHA. The programme relates to T6 (verification
ladder and separation of duties), T13 (tool and credential governance) and W1 (publish → dist →
deploy → retrieval acceptance shape). The programme row's `depends_on` is empty; those edges are
relations, not construction blockers.

## Constraints

- One article is one project; every step is a registered action, a named workflow or a typed
  evidence row; no CMS and no runtime dependency on the owner's private development fleet.
- Local Rust compilation is withheld; CI's checks-shard executes the pinned seam tests.
