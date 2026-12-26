# apps/scientific evidence-review ↔ research-primitive compatibility map

Owner direction (2026-12-22): the `apps/scientific` evidence-review family is **kept and
enhanced**, never retired. The research capability (`crates/store/src/research_*.rs`,
`crates/actions/src/research.rs`, migrations 0247 onward — lane migrations 0247–0266 and
0272–0276, then 0277 onward for R20) is the tenant-scoped kernel for new
work; `apps/scientific` stays the scientific compute + evidence-review HTTP surface and must
remain compatible with it.

This map is checked by `crates/store/tests/research_profiles.rs`
(`scientific_evidence_review_families_are_mapped`): every route family in
`apps/scientific/src/router/mod.rs` must appear below. The **Status** column is one of:

- **covered** — a research primitive implements the same behaviour; the app route can delegate
  to it or keep serving a compatible view;
- **partial** — the primitive covers the core fact but not the full app shape; the gap is named;
- **app-only** — no research primitive; the app keeps the fact;
- **app-only by design** — the owner decided the app owns this fact and the kernel does not.

R9-B (2026-12-22) closed the earlier `partial`/`app-only` gap list: `research.screen_queue`
(0256), `research.import_create|import_get|quarantine_list` (0256) and
`research.output_export|export_verify` (0256). Owner decision for R9-B: `apps/scientific` owns
the review lifecycle (`draft → configured → active → paused → closed → archived`) and review
jobs; a kernel review is a research project + pinned profile. The two apps stay on their own
Postgres databases; no HTTP client couples them.

R12 (2026-12-23) closed the remaining four `partial` rows: `stages` (`research.screen_stages`,
a projection over the screening assignments/decisions), `research-objects`
(`research.object_revise`, routing to the existing observation/claim supersession gates),
`evidence-snapshots` (`research.evidence_snapshot|evidence_snapshot_get|evidence_snapshot_list`,
0257) and `deduplication-runs` (`research.dedupe_run|dedupe_runs`, 0257). Every evidence-review
route family is now `covered` or `app-only by design`.

## Evidence-review route families

| Family | apps/scientific surface | Research primitive | Status | Gap / note |
|---|---|---|---|---|
| `reviews` | review identity + lifecycle (`draft → configured → active → paused → closed → archived`) | `research_profile` + `project` (research project type) | app-only by design | `apps/scientific` owns the review lifecycle (owner decision 2026-12-22); the kernel models a review as a research project + pinned profile. |
| `state-history` | append-only review state history | `audit_event` / append-only research rows | app-only by design | The app owns the per-review state history; kernel research rows are append-only facts. |
| `protocol-versions` | create, list, lock a protocol version | `research.protocol_create`, `research.protocol_version`, `research.protocol_lock`, `research.protocol_get`, `research.protocol_list` | covered | Lock is a human-only approval gate (`research.protocol.lock`). |
| `activate` | activate a review | — | app-only by design | Review lifecycle control; owned by the app (owner decision 2026-12-22). |
| `pause` | pause a review | — | app-only by design | Review lifecycle control; owned by the app. |
| `resume` | resume a review | — | app-only by design | Review lifecycle control; owned by the app. |
| `close` | close a review | — | app-only by design | Review lifecycle control; owned by the app (publication stays gated by `research.output_publish`). |
| `reopen` | reopen a closed review | — | app-only by design | Review lifecycle control; owned by the app. |
| `archive` | archive a review | — | app-only by design | Review lifecycle control; owned by the app. |
| `flow` | computed PRISMA flow, rebuild, audit | `research.flow` | covered | Flow is computed from decisions, never cached truth. |
| `exports` | create/list/verify/get sealed exports | `research.output_export`, `research.output_export_list`, `research.export_verify` | covered | R9-B: sealed export bundle over a published `research_output` — `research_export` pins the JSON document, the canonical bundle manifest and its content hash; `export_verify` reports `verified` / `drifted` / `output_missing`. R18-D adds the list read (`research.output_export_list`, optional `output_id`, newest first) for the compat list/get pair. |
| `deduplication-runs` | dedupe run records | `research.dedupe_cluster`, `research.dedupe_run`, `research.dedupe_runs` | covered | R12: `research.dedupe_run` records one append-only pass over a protocol version — the configuration, its content hash and the candidate/cluster counts the clusters hold — and `research.dedupe_runs` lists them newest first; clusters stay proposals resolved through `research.dedupe_resolve`. |
| `duplicate-clusters` | list clusters, resolve survivorship, resolution chain | `research.dedupe_cluster`, `research.dedupe_resolve`, `research.dedupe_list` | covered | Resolutions are append-only and supersede prior ones. |
| `assignments` | create screening assignments | `research.screen_assign` | covered | Seat-held reviewers; blinded reads. |
| `screening` | screening queue and stage list | `research.screen_queue`, `research.screen_assign`, `research.screen_decisions` | covered | R9-B: `research.screen_queue` projects the protocol version's assignments with per-stage pending/decided counts; another seat's decision content is blinded unless the screening is complete, the viewer recorded it, or the conflict is unblinded/adjudicated (holding the seat does not unblind another member's decision — R18-D aligns this row with the predicate). R20-B: while blinded the queue is own-assignments-only, returns no aggregate counts (`stages` empty, `blinded: true`) and answers not-found for a seat the viewer does not hold. |
| `stages` | list a review's screening stages (`review_stages`: stage key, reviewers required) | `research.screen_policy_get`, `research.screen_queue`, `research.screen_stages` | covered | R12: `research.screen_stages` returns the protocol version's stages in declared order with reviewers required and per-stage total/decided/pending counts, plus whether screening is complete. R20-B: counts are withheld as zero with `blinded: true` until the screening completes. |
| `decisions` | record and list blinded screening decisions | `research.screen_decide`, `research.screen_decisions` | covered | Machine exclusion only under an active policy. |
| `conflicts` | list conflicts, unblind, adjudicate | `research.screen_conflicts`, `research.screen_unblind`, `research.screen_adjudicate` | covered | Consensus reconciles; adjudication by an unblinded non-reviewer seat. |
| `imports` | record imports | `research.import_create` | covered | R9-B: one transactional import batch over `research_source` — valid records become `research_source` rows, invalid records sit in `research_import_record` with a closed-set quarantine reason. |
| `records` | imported record list/get | `research.import_get` | covered | R9-B: every submitted record is a `research_import_record` (imported with its `research_source_id`, or quarantined with its raw payload and hash). |
| `quarantine` | rejected import records | `research.quarantine_list` | covered | R9-B: quarantine is a record status (`research_import_record.status = 'quarantined'`, reasons `missing_title | missing_identifier | invalid_identifier | duplicate_in_batch | denied_identifier | invalid_record | rights_denied`); the research action denylist refuses a denied identifier in an input first. |
| `corpus-versions` | create/list corpus versions and members | `research.corpus_create`, `research.corpus_add`, `research.corpus_seal`, `research.corpus_get` | covered | Sealed versions have hash-pinned members and refuse writes. |
| `research-objects` | create/list/revise research objects | `research.evidence_capture`, `research.evidence_get`, `research.evidence_list`, `research.observation_propose`, `research.observation_supersede`, `research.object_revise` | covered | R12: `research.object_revise` supersedes an accepted observation or claim with an accepted successor through the existing human-only supersession gate (`research.observation.supersede` / `research.claim.supersede`) and writes nothing until the gate is decided; evidence rows stay append-only. |
| `acceptances` | decide/list acceptance of evidence objects | `research.claim_accept`, `research.observation_accept`, `research.claim_reject`, `research.observation_reject` | covered | Human-only approval gates (`research.claim.accept`, `research.observation.accept`). |
| `assertions` | record an assertion | `research.claim_propose` (evidence or `expert_assertion` with `basis_text`) | covered | Acceptance is the human-only claim gate. |
| `evidence-snapshots` | create/list/get evidence snapshots | `research.evidence_snapshot`, `research.evidence_snapshot_get`, `research.evidence_snapshot_list`, `research.manifest_build`, `research.snapshot_verify`, `research.output_prepare` | covered | R12: `research.evidence_snapshot` pins a protocol version's accepted evidence spine (accepted observations, accepted claims and the evidence rows they rest on) in a canonical manifest with its content hash (0257, append-only, forced RLS); `evidence_snapshot_get` and `evidence_snapshot_list` read the pinned snapshots back. R20-F adds the gates ledger to the manifest: `gates_evaluated` (`screening_complete`, `protocol_pinned`, `evidence_present`), their `gates` status, `fully_gated`, and the protocol and latest sealed corpus pins. |
| `review-jobs` | job status and cancel | — | app-only by design | `apps/scientific` owns review jobs (owner decision 2026-12-22); kernel orchestration is cards + runs. |
| `stats` | meta-analysis, confidence interval, trend | `research.analysis_run` (engine recorded as `conveyor-scientific`; calls `conveyor_scientific::stats` in-process) | covered | Deterministic result body is a hash-pinned document. The `scientific_stats.*` actions exist separately; `analysis_run` does not invoke them through the broker. |
| `formal` | formal translation, verification, proofs | `research.analysis_run` (the engine recorded is the invoked action: `scientific_formal.translate`, `scientific_formal.verify`, `lean4.check`, `lean4.prove`) | covered | Unconfigured backend is `503 analysis_executor_unavailable`. |
| `verify` | RAGAS-style verification | — | app-only by design | Compute verdict over a model output, not a research fact; stays in the app. |
| `pipeline` | pipeline status/history/anomalies | — | app-only by design | Graph-backed pipeline was not ported; stays in the app. |
| `cache` | statistics cache stats/invalidate/clear | — | app-only by design | Compute cache, not a research fact. |

## Compatibility rules

1. The `ahtapol-hta` seeded profile (`seed_organisation.rs`,
   `migrate --research-profiles --tenant <slug>`) declares the PICOTS/PRISMA screening
   frameworks, a `screening` block whose `decisions` cover the app's closed decision vocabulary
   (`include | exclude | uncertain` in `apps/scientific/migrations/0001_evidence_review.sql`),
   the RoB/GRADE/AGREE/applicability appraisal frameworks, the economic-model inputs,
   Polish/English templates and dual-control sign-off publication that the evidence-review
   contract uses; the vocabularies must stay a superset of the app's closed vocabularies
   (checked by `ahtapol_profile_screening_vocabulary_covers_the_evidence_review_contract`).
2. The research kernel never branches on a profile name; the app's evidence-review contract is a
   consumer view over the same `research_*` rows once a route is `covered`.
3. `apps/scientific` keeps its captured OpenAPI contract (`apps/scientific/contract/`) unchanged
   by this lane; compatibility work adds rows to `covered`/`partial` here first.
4. The two apps stay on their own Postgres databases: no HTTP client couples `apps/scientific`
   to the conveyor kernel in this lane (owner decision 2026-12-22).


## Canonical-hash profile (R20-R)

Every research hash — the evidence-snapshot manifest, the analysis manifest, the output
manifest and the compiled artifact — is computed with the released
`conveyor.research.canonical_hash` profile **version 1** and records its pin
(`"hash_profile": {"id": "conveyor.research.canonical_hash", "version": 1}`):

- the canonical form is the RFC 8785 subset of `conveyor_domain::compare::canonical_json`
  (object keys sorted by UTF-16 code unit, no whitespace, `serde_json` string escaping and
  number rendering) hashed with SHA-256 lowercase hex;
- `crates/store/src/research_hash_profile.rs` carries six conformance fixtures whose exact
  canonical JSON and digest are recomputed by `run_conformance_fixtures()` — a canonicaliser
  change that moves a fixture is a profile version change, never a silent edit;
- `research.hash_profile_get` returns the profile definition and fixtures;
  `research.hash_profile_verify` verifies a value against an expected hash and re-runs the
  fixtures (an unknown profile id or version is refused with `422 invalid_value`).

A consumer (`apps/scientific` or any later verifier) that recomputes a research hash must pin
the same profile id and version and carry the same canonicalisation.
