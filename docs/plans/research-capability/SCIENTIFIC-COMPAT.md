# apps/scientific evidence-review ↔ research-primitive compatibility map

Owner direction (2026-12-22): the `apps/scientific` evidence-review family is **kept and
enhanced**, never retired. The research capability (`crates/store/src/research_*.rs`,
`crates/actions/src/research.rs`, migrations 0239–0247) is the tenant-scoped kernel for new
work; `apps/scientific` stays the scientific compute + evidence-review HTTP surface and must
remain compatible with it.

This map is checked by `crates/store/tests/research_profiles.rs`
(`scientific_evidence_review_families_are_mapped`): every route family in
`apps/scientific/src/router/mod.rs` must appear below. The **Status** column is one of:

- **covered** — a research primitive implements the same behaviour; the app route can delegate
  to it or keep serving a compatible view;
- **partial** — the primitive covers the core fact but not the full app shape; the gap is named;
- **app-only** — no research primitive yet; the gap is the R9-B work list.

No runtime change to `apps/scientific` is made by R9-A; the partial/app-only rows are the R9-B
work list.

## Evidence-review route families

| Family | apps/scientific surface | Research primitive | Status | Gap / note |
|---|---|---|---|---|
| `reviews` | review identity + lifecycle (`draft → configured → active → paused → closed → archived`) | `research_profile` + `project` (research project type) | partial | No review lifecycle state machine in the kernel; a review is a research project + pinned profile. R9-B: map review states onto project phases or keep the app as the review-lifecycle owner. |
| `state-history` | append-only review state history | `audit_event` / append-only research rows | partial | Research rows are append-only facts; there is no per-review history projection. |
| `protocol-versions` | create, list, lock a protocol version | `research.protocol_create`, `research.protocol_version`, `research.protocol_lock`, `research.protocol_get`, `research.protocol_list` | covered | Lock is a human-only approval gate (`research.protocol.lock`). |
| `activate` | activate a review | `research_profile_activate` / project phases | partial | Lifecycle move on the review identity; no kernel equivalent on a research project. |
| `pause` | pause a review | — | app-only | Review lifecycle control; R9-B decision: keep in the app. |
| `resume` | resume a review | — | app-only | Review lifecycle control; R9-B decision: keep in the app. |
| `close` | close a review | `research.output_publish` gate / project closure | partial | Publication is gated; closing a review has no kernel action. |
| `reopen` | reopen a closed review | — | app-only | Review lifecycle control. |
| `archive` | archive a review | — | app-only | Review lifecycle control. |
| `flow` | computed PRISMA flow, rebuild, audit | `research.flow` | covered | Flow is computed from decisions, never cached truth. |
| `exports` | create/list/verify/get sealed exports | `research.output_prepare`, `research.output_compile`, `research.output_publish`, `research.output_get`, `research.snapshot_verify` | partial | Outputs are hash-pinned documents + manifest; no portable sealed export bundle route yet. R9-B: export bundle over a published output. |
| `deduplication-runs` | dedupe run records | `research.dedupe_cluster` | partial | Kernel proposes clusters append-only; no separate run resource. |
| `duplicate-clusters` | list clusters, resolve survivorship, resolution chain | `research.dedupe_cluster`, `research.dedupe_resolve`, `research.dedupe_list` | covered | Resolutions are append-only and supersede prior ones. |
| `assignments` | create screening assignments | `research.screen_assign` | covered | Seat-held reviewers; blinded reads. |
| `screening` | screening queue and stage list | `research.screen_assign`, `research.screen_decisions` | partial | Kernel returns own-assignment decisions; no aggregate queue/stage projection action. R9-B: a reviewer queue read over assignments. |
| `decisions` | record and list blinded screening decisions | `research.screen_decide`, `research.screen_decisions` | covered | Machine exclusion only under an active policy. |
| `conflicts` | list conflicts, unblind, adjudicate | `research.screen_conflicts`, `research.screen_unblind`, `research.screen_adjudicate` | covered | Consensus reconciles; adjudication by an unblinded non-reviewer seat. |
| `imports` | record imports | `research.source_register`, `research.source_resolve` | partial | Single bibliographic source registration; no bulk import batch/quarantine staging. R9-B: import batch + quarantine rows over `research_source`. |
| `records` | imported record list/get | `research.source_get`, `research.source_register` | partial | Records are `research_source` rows; no per-import record view. |
| `quarantine` | rejected import records | — | app-only | No kernel quarantine table; refused import rows stay app-side. |
| `corpus-versions` | create/list corpus versions and members | `research.corpus_create`, `research.corpus_add`, `research.corpus_seal`, `research.corpus_get` | covered | Sealed versions have hash-pinned members and refuse writes. |
| `research-objects` | create/list/revise research objects | `research.evidence_capture`, `research.evidence_get`, `research.evidence_list`, `research.observation_propose`, `research.observation_supersede` | partial | Evidence rows are append-only; revision is a new observation/claim rather than an object revision chain. |
| `acceptances` | decide/list acceptance of evidence objects | `research.claim_accept`, `research.observation_accept`, `research.claim_reject`, `research.observation_reject` | covered | Human-only approval gates (`research.claim.accept`, `research.observation.accept`). |
| `assertions` | record an assertion | `research.claim_propose` (evidence or `expert_assertion` with `basis_text`) | covered | Acceptance is the human-only claim gate. |
| `evidence-snapshots` | create/list/get evidence snapshots | `research.manifest_build`, `research.snapshot_verify`, `research.output_prepare` | partial | Kernel snapshots are output/manifest pinned by content hash; no standalone per-review snapshot action. |
| `review-jobs` | job status and cancel | cards / `run` | app-only | Research orchestration is cards + runs; no review-job resource. R9-B: map import/export jobs onto runs. |
| `stats` | meta-analysis, confidence interval, trend | `research.analysis_run` (engine `stats`, `conveyor_scientific::stats`) | covered | Deterministic result body is a hash-pinned document. |
| `formal` | formal translation, verification, proofs | `research.analysis_run` (engines `formal`, `lean4`) | covered | Unconfigured backend is `503 analysis_executor_unavailable`. |
| `verify` | RAGAS-style verification | — | app-only | No research primitive; keep app-only or retire later by owner decision. |
| `pipeline` | pipeline status/history/anomalies | — | app-only | Graph-backed pipeline was not ported; keep app-only. |
| `cache` | statistics cache stats/invalidate/clear | — | app-only | Compute cache, not a research fact. |

## Compatibility rules

1. The `ahtapol-hta` seeded profile (`seed_organisation.rs`,
   `migrate --research-profiles --tenant <slug>`) declares the PICOTS/PRISMA screening
   frameworks, the RoB/GRADE/AGREE/applicability appraisal frameworks, the economic-model
   inputs, Polish/English templates and dual-control sign-off publication that the evidence-review
   contract uses; the vocabularies must stay a superset of the app's closed vocabularies.
2. The research kernel never branches on a profile name; the app's evidence-review contract is a
   consumer view over the same `research_*` rows once a route is `covered`.
3. `apps/scientific` keeps its captured OpenAPI contract (`apps/scientific/contract/`) unchanged
   by this lane; compatibility work adds rows to `covered`/`partial` here first.
