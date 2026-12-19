# FILEPATHS — all files in one location

**Package folder:** `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/`

**GitHub rollup issue:** https://github.com/nonagenticai/conveyor/issues/3100 (#3100)

## Package files (absolute paths)

- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/INDEX.md`
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/ALL-DOCUMENTS.md`
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/00-decisions/01-principles-authoritative.md`
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/00-decisions/02-capability-catalogue-decision.md`
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/00-decisions/03-data-architecture-evolution.md`
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/00-decisions/04-consistency-audit.md`
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/00-decisions/05-final-review-adversarial.md`
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/00-decisions/06-final-review-readiness.md`
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/01-prior/01-strategy-motivation-report-plan.md`
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/01-prior/02-strategy-motivation-analysis.md`
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/01-prior/03-app-capability-analysis.md`
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/02-inputs/01-argument-spec-invariants.md`
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/02-inputs/02-argument-pf1-architecture-principles.md`
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/03-sources/01-deck-togaf-adm-non-agentic.md`
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/03-sources/02-deck-adm-applied-architecture-capability.md`
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/03-sources/03-articles-digest.md`
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/03-sources/04-gemini-model-ideas.md`
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/03-sources/05-repo-evidence.md`
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/04-originals/TOGAF-ADM-Non-Agentic-English-Reviewed.pptx`
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/04-originals/ADM-Applied-on-Architecture-Capability.pptx`

## Original source files (outside the package)
- `/Users/georgedekker/Downloads/TOGAF ADM - Non-Agentic - English - Reviewed.pptx`
- `/Users/georgedekker/Downloads/ADM Applied on Architecture Capability.pptx`
- Working copies: `/Users/georgedekker/Downloads/archimate-*.md` (16 files)
- Pasted Gemini ideas: captured in `03-sources/04-gemini-model-ideas.md` (origin: owner conversation 2026-12-19)
- URL digest: `03-sources/03-articles-digest.md` (8 unique URLs; 7 readable, 1 JS-only)


## Repo plan/spec/source paths (live in repo; baseline origin/main 719bff5352)
Repo root: `/Users/georgedekker/Movies/nonagenticai/conveyor`


**Spec / delivery / conventions**
- `docs/SPEC_V2.md` (§0, §2, §3, §5.8, §8.1–8.6, §10, §13, §14, §15)
- `docs/plans/03-DELIVERY.md` (§ Issue content contract)
- `.github/ISSUE_TEMPLATE/unit.md`
- `.claude/skills/{archimate-modeller,issue-create,bdd-delivery,programme-architect,solution-architect}/SKILL.md`
**Architecture / plans**
- `docs/plans/T9-architecture-capability.md`
- `docs/plans/architecture/capability-model.md`, `programme-architecture.md`, `current-state.md`, `future-state.md`, `plateau-plan.md`, `service-catalogue.md`, `state-by-tranche.md`, `resource-gap-analysis.md`, `data-architecture-review.md`, `data-maturity-roadmap.md`
- `docs/plans/CAPABILITY-PROGRAMME-DOSSIER.md`
- `docs/plans/benefits/BENEFITS-STRATEGY.md`
- `docs/plans/merqi/00-INDEX.md`, `V2-ROADMAP.md`, `M8/strategy-capability.md`, `M0/briefs/M4-marketing-capability.md`, `M2/capability-map.md`
- `docs/plans/00-INDEX.md`
- `docs/design/architecture/data-architecture.md`, `docs/design/architecture/{master-data,data-entities,data-governance,data-lineage-gaps}.json`
- `docs/architecture/p0/models/preliminary_psa.archimate.json`, `docs/architecture/p0/artefacts/{principle_derivation,principle_realization}.json`
**Seeds / data**
- `seed/programme.json`, `seed/programme-definition.json`, `seed/capability.json`, `seed/organisation.json`, `seed/output-standard.json`; NEW `seed/capability-catalogue.json` (to create)
**Code / schema / scripts**
- `crates/domain/src/profile/archimate.rs`
- `crates/store/src/{trace_link.rs,capability.rs,capability_domain.rs,seed_programme.rs,migrate.rs}`, `crates/store/src/architecture.rs`, `crates/store/src/model.rs`
- `crates/actions/src/{architecture.rs,strategy.rs,campaign.rs,model/,capability/}`
- `migrations/0002_domain.sql`, `0009_s08_models.sql`, `0044_plan_spine.sql`, `0054_architecture.sql`, `0144_safe_levels.sql`, `0147_safe_portfolio_governance.sql`, `0187_capability_merge.sql`, `0188_capability_domain_patterns.sql`, `0200_strategy_capability.sql`, `0208_campaign_lead_sales.sql`, `0225_autonomy_ceiling.sql`; proposed NEW `0226_strategy_architecture_join.sql`, `0227_capability_domain_vocabulary.sql`, `0228_drop_business_capability.sql`
- `scripts/check-migration-ledger.py`, `scripts/check-data-architecture.py`, `scripts/check-data-governance.py`, `scripts/build-coverage.py`, `scripts/ci/check-p0-notation.py`, `scripts/ci/build-design-pack.sh`, `scripts/ci/board.py`; NEW `scripts/ci/check-principles.py`
- Tests: `crates/actions/tests/{architecture_phase_review.rs,campaign_lead.rs,approval_policies.rs,safe_work_items.rs,harness_role_skills.rs,skill_allowlists.rs}`
- Repo root: `/Users/georgedekker/Movies/nonagenticai/conveyor` (read-only during this work; baseline `origin/main` `719bff5352`, docs originally measured at `d1e3b86951`)
