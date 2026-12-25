# Proof bridge — BDD → contract → domain theory → Lean

Status: design (2026-12-15, #2649). Scope: the path from service acceptance Gherkin to a
machine-checked Lean certificate, for any language, Rust first.

## Problem

The proof tier proves pure leaves extracted with Charon → Aeneas, and the trace tier checks
hand-written predicates over one observed run. Neither originally took the service acceptance
criteria (`docs/plans/architecture/services/AS-*.md`, 44 documents with 177 `@verify=svc-*`
scenarios) as input: `proof/vocabulary.toml` matched exact sentences and carried a hand-written
Lean statement per scenario. The computed classification on this tree
(`proof/classification.json`, `scripts/proof/bridge-report.py --check`) is **proved 2**
(`svc-08.2`, `svc-10.2`), **extraction-wall 174**, **contradicted 0**, **spec-mismatch 1**
(`svc-41.4`), **traced 0**, unimplemented 0, unformalised 0 — all 177 scenarios compile to
contracts. The trace tier exists and the
`svc-10.2` pilot trace is recorded, but no traced certificate row is claimed here; `svc-10.2`
is classified `proved` at the stronger `extracted` grade.

## The four objects

1. **Acceptance contract** — a Gherkin scenario compiled to typed clause data by
   `crates/spec-ir` (`contracts` command). Steps match parameterised bindings under
   `proof/bindings/*.toml`; an unmatched step is a named `unformalised` gap.
2. **Domain theory** — pure-core Lean per bounded context: state, action, outcome, effects,
   refusal table, invariants. Authored from the AS/SPEC documents, never from implementation
   code; only bridge modules may import extracted code.
3. **Bridge link** — per-language adapter evidence: `rust-aeneas` (program-level refinement of
   a pure decision kernel), `generated-rules` (a checked decision table emitted as code),
   `trace-observer` (observed run, `traced`). No adapter yields a program-level grade without a
   verifier-checked theorem.
4. **Certificate** — scenario, contract/theory hashes, link and implementation digests,
   theorem, axiom list, checker identity and grade. There are two vocabularies and they must
   not be conflated: the acceptance-certificate document carries `grade: refined` for a
   verifier-checked theorem (Aeneas or generated-rules); the `proof.link_grade` column and
   `proof_policy.required_link_grade` use the ordered schema vocabulary
   **`assumed < traced < extracted`** (`migrations/0173_proof_link_grade.sql`). `refined` is
   not a proof-row grade: a verifier-record-backed refined certificate maps to `extracted` only
   through the verified ingestion path (`scripts/proof/ingest.py`).

## Contract IR v1 (`proof/contracts/contracts.json`)

```json
{
  "schema": "conveyor.acceptance-contracts/v1",
  "sources": [{"path": "docs/plans/architecture/services/AS-10-board-and-card.md", "sha256": "…", "scenarios": 4}],
  "contracts": [{
    "verify": "svc-10.2",
    "service": "AS-10",
    "feature": "Board and card",
    "scenario": "an invalid transition is refused",
    "source": "docs/plans/architecture/services/AS-10-board-and-card.md",
    "verification": "cargo test -p conveyor-actions --test board",
    "action": "cards.move",
    "given": [{"kind": "precondition", "name": "card_unmovable", "args": {"target": "requested"}}],
    "then": [{"kind": "clause", "name": "refused", "args": {"status": "409"}},
             {"kind": "clause", "name": "row_unchanged", "args": {"entity": "card"}}]
  }],
  "gaps": [{"verify": "svc-10.1", "service": "AS-10", "scenario": "…", "reason": "no binding for given step \"…\""}]
}
```

Deterministic: sources sorted by path, contracts and gaps by `verify`, two-space JSON with a
trailing newline, no timestamps or absolute paths. One row per `@verify` id, either in
`contracts` or in `gaps`. A scenario may carry several When steps (`And` after `When` inherits
`When`, e.g. `svc-06.1` and `svc-29.1`); `action` is the first action (kept for compatibility)
and `actions` lists every resolved When action in authored order (`actions[0] == action`).

## Bindings (`proof/bindings/*.toml`)

```toml
[[step]]
kind = "when"                      # given | when | then
pattern = "{action} is invoked"    # anchored segments; {name} captures non-empty text
[step.params]
action = "action"                  # action | int | entity | string
[step.emit]
kind = "when"
action = "{action}"
```

- Matching is anchored: the whole trimmed step text. Exact patterns win over parameterised
  ones; two equally specific matches are an error.
- `And`/`But` inherit the preceding Given/When/Then kind.
- Substitution is into the `emit` value; an undeclared placeholder, a parameter that does not
  parse as its type, or a contract with no action / no Then clause is a compile error.
- Adding a binding is a reviewed spec change; it never changes a scenario id.

## Lean obligations

`proof/lean/Conveyor/Contract.lean` defines the generic `Clause`/`Scenario` kernel and the
structural proposition `Scenario.WellFormed` (S0: the contract names an action and carries
well-formed Given/Then clauses). A compiled contract emits
`proof/lean/Conveyor/Scenarios.lean`, importing only `Conveyor.Contract` (domain theories and
bridge modules are separate layers; CI checks import direction). S1 adds the Board domain
theory that gives clauses their normative semantics and the theorem shape
`∀ s a i, c.pre s a i → c.post s a i (Impl.action s a i)`, composed from a spec lemma and an
implementation-refinement theorem. A leaf theorem alone never marks a scenario proved.

## Bridge adapters

- **rust-aeneas**: handler decision logic is a pure `decide : State → Actor → Input → Decision`
  (`refuse Code | plan (List Effect)`), used by the runtime. Link descriptors under
  `proof/links/*.toml` generate the Charon `--start-from` list; Aeneas emits Lean; the adapter
  proves `Impl.action` refines `Spec.action`. The refusal-code → status table and the generic
  effect executor are generated from the theory; the executor/DB/HTTP boundary is a declared
  trusted runtime, exercised by observations.
- **generated-rules**: a total decision table compiled to Lean and to target-language data +
  a small interpreter, with generated vectors. Language-neutral for pure policy logic.
- **trace-observer**: JSONL events from the running app (HTTP capture + DB snapshots), with
  requirement predicates derived from the contract; grade `traced`, proves the observed run.

## Verifier and certificate

One pinned Lean version and `Conveyor.Proof` library across `proof/` CI and the HTTP checker.
The verifier runs a real build, requires the named theorem, rejects `sorry`/`admit`, reads
`#print axioms` and refuses anything outside the standard kernel axioms (no custom axioms, no
per-proof native axioms), and returns the axiom list + toolchain/library digests. Today's
`lean4-prover` accepts `sorry` and custom axioms as valid and cannot import Aeneas; producing a
`refined` certificate requires that fix (separate repo unit).

`proof/scripts/verify-slice.sh <theorem>` writes the verifier record
`proof/verifier/<theorem>.json` (verdict, axioms, checker identity and sha256 digests of
`proof/Proof.lean`, `proof/extracted/ProofCore.lean`, `proof/lean/Conveyor/Domain/Board.lean`,
the generated Lean and the verifier). `scripts/proof/certificate.py --check` accepts only a
fresh record whose axioms equal the certificate's `axioms` list and whose digests match the
tree, and requires an exact theorem declaration (not a substring). The standalone check and
`verify-slice.sh` run the same certificate check, so a hand-edited axiom list or proof cannot
pass as `refined`.

## Computed classification

Each contract is `proved`, `traced`, `contradicted` (code violates the criterion; generated
witness), `unimplemented` (no action/handler), `extraction-wall` (no adapter covers it),
`unformalised` (binding/theory gap) or `spec-mismatch` (theory does not entail the contract).
The committed classification is `proof/classification.json`; `scripts/proof/bridge-report.py
--check` recomputes it and fails a stale or hand-edited file. Measured here: proved 2
(`svc-08.2`, `svc-10.2`), extraction-wall 174, contradicted 0 (`svc-31.2` is now
extraction-wall), spec-mismatch 1 (`svc-41.4`), traced 0, unimplemented 0, unformalised 0.
The last named binding gap (`svc-12.4`) is closed: its when step names `ops.k8s_scale`. A
`traced` status is reserved for a
scenario whose only certificate is a trace certificate; the pilot's `svc-10.2` already carries
the stronger extracted proof, so it stays `proved` and the `traced` count is zero.

## Build order

S0 (#2649) contract compiler + Lean contract kernel + verifier controls · S1 Rust vertical
slice (first proven `svc-*`) · S2 effects + observed runs · S3 classification over the 177
corpus · S4 generated-rules and a non-Rust demonstration (#2912: `proof/links/*.toml`
descriptors drive extraction, `spec-ir rules` compiles decision tables to Lean and Python,
`verify_route` is emitted from the table and certified, and `svc-08.2` is proved over the
extracted `approval::decide_separation` kernel) · S5 rollout and gate policies.

## S5 — gate policy rollout and certificate path

S5 makes the proof gate policy live and visible instead of advisory by default.

- **Policy on the seeded unit.** A chartered `development_project` may carry `proof_policy`
  (`spec_name`, `spec_sha256`, `required`, `required_link_grade`), written by
  `development_projects.charter` into the `proof_policy` row. The seeded project carrying a
  required policy is chartered through that action (`support::proof::charter_unit(...,
  required=true)`); no production seed file attaches a policy to the `seed/programme.json`
  projects — `development_projects.charter` is the one seeding action. `spec_sha256` is frozen
  at charter, and `required` may be toggled only in the safe direction (the implementer may
  tighten, never loosen).
- **A required policy refuses close without a certificate.**
  `development_projects.close` resolves `proof_policy` through the same `lean_proof` gate arm a
  PM gate uses. Advisory mode (`required: false`) records `lean_proof: "missing"` in the
  closure `dod`; required mode refuses with `422 gate_evidence_missing` naming `lean_proof` and
  the policy pin until a proven certificate exists over the engine-derived current
  `facts_sha256`, the pinned `spec_sha256`, intact certificate and facts digests, and a
  `proof.link_grade` at or above `required_link_grade` (default `assumed`).
- **Canonical link-grade vocabulary.** `proof.link_grade` is `assumed | traced | extracted`,
  ordered `assumed < traced < extracted`. `assumed` is the default and the grade of every
  hand-written model; `traced` is derived by `proofs.record` from a facts document with
  `kind = "trace"` (the observed-run trace tier; never from a caller field); `extracted` is
  code-level evidence and is not produced on this action plane. The acceptance-certificate
  schema's `grade: "refined"` (with `method` `aeneas` or `generated-rules`) is a separate
  attribute of `proof/certificates/*.json`, not a link grade.
- **Honest ingestion.** `proofs.record` refuses any facts document claiming `extracted`
  (`link_grade`, `grade` or `backend` at top level or under `link`) with
  `422 proof_link_grade_not_produced`; extraction is admitted only through the cross-repo
  producer record (`proof/verifier/<theorem>.json` checked by
  `scripts/proof/certificate.py --check` over the extracted Aeneas tree), which no action on
  this plane writes. A caller's grade claim cannot upgrade a stored row: `proofs.record`
  derives the stored `link_grade` from the facts `kind`.
- **Proof surfaces show the gap.** `proofs.catalogue` appends one named `policy_gap` entry to
  its `gaps` array for every development project whose `proof_policy.required` is true and has
  no valid certificate — the same evaluation the close refuses with. The entry carries
  `verify: "PROOF-POLICY"`, `classification: "policy_gap"`, the refusal `code`, the
  `development_project_id`, the pinned `spec_name`/`spec_sha256`, `required_link_grade` and a
  `reason`. `proofs.list` with `subject_type: "unit"` returns no row until a certificate
  exists, and the catalogue gap clears once a valid certificate is recorded.

### S5 scope, acceptance and recorded blockers (#3002, rollup #2446)

Status: the repo-actionable subset is implemented on this tree; the prover-image and live
deployment pieces are recorded blockers, not claims.

**Scope.**

1. **Gate policy on a unit.** A development charter can pin `proof_policy`
   (`docs/SPEC_V2.md` + digest + `required` + `required_link_grade` floor).
   `development_projects.close` resolves the unit's Definition of done against the engine's
   rows (`proofs.attest` facts → newest proven certificate over the same facts/spec). Required
   refuses a close with `422 gate_evidence_missing` when no valid certificate exists and
   refuses weaker evidence with `422 gate_evidence_proof_link_grade`; advisory records the
   outcome in `closure.dod` and lets the close proceed. The specification pin is frozen at
   charter and only a principal other than the implementer may loosen `required`.
2. **Seeded project policy.** `seed_programme` (`crates/store/src/seed_programme.rs`) charters
   the seeded `T6` ("Development project", issue #80) for a tenant that has a member and pins
   a real `proof_policy` (`docs/SPEC_V2.md`, digest computed from the embedded spec bytes,
   `required: true`, floor `assumed`). It is idempotent, never rewrites a charter or policy
   that already exists, and skips with a warning when the tenant has no member to implement it.
3. **Certificate and trace ingestion.** `scripts/proof/ingest.py` verifies every
   `proof/certificates/*.json` through `scripts/proof/certificate.py` (fresh verifier record
   in `proof/verifier/`, tree digests, exact theorem declaration, standard axioms only). Only
   a verified `grade: refined` certificate is emitted with `link_grade: extracted`, backed by
   its verifier-record link document; a stale or missing record lands under `refused` with no
   grade. The trace producer `scripts/proof/trace.py` drives
   `proofs.render` → `lean4.check` → `proofs.record` and requires the engine to return
   `link_grade = traced`; it refuses any other answer instead of claiming a trace.
4. **Proof surfaces.** Recorded surfaces are `proofs.catalogue` (tenant certificates +
   installed extraction index), the pack's `proofs.json`, `proof/classification.json` /
   `scripts/proof/bridge-report.py`, and `scripts/proof/ingest.py --status`. F (studio proofs pane
   in `docs/design/`) and G (the product `/proofs` screen) remain scoped follow-ons
   (#3026, #3027); this change does not touch the studio JS.

**Acceptance commands.**

- `bash scripts/ci/tests/proof_policy.sh` (attests `REM.3` offline: plan truth, certificate
  ingestion, certificate checks and the current classification; wired in
  `.github/workflows/proof.yml` alongside `python3 scripts/proof/tests/test_s5_rollout.py` and
  `python3 scripts/proof/ingest.py --check`);
- `python3 -m pytest scripts/proof/tests` (offline: plan/classification consistency, verifier
  ingestion controls, trace producer controls; `test_conformance.test_witness_suite_passes`
  is the CI-side witness run);
- `cargo test -p conveyor-actions --test pm_gate_unit_proof --test proof_seed_policy` in the
  PR CI Rust suite (the nextest shards of `ci-public.yml`) — required refusal, advisory
  reporting and the seeded `T6` policy. `preflight.yml` is the compile gate only (fmt and
  clippy, no test suite), so the Rust tests never run there.

**Recorded blockers (not claimed as delivered).**

- **C — prover image.** The HTTP prover (`nonagenticai/lean4-prover`) still lacks Lean 4.36 +
  Aeneas, so it cannot import extracted modules and `proofs.record` still refuses a
  caller-authored `extracted` facts claim with `422 proof_link_grade_not_produced`. Extracted
  proof-tree certificates are verified and linked by `scripts/proof/ingest.py`, not yet
  written as `proof` rows through the prover path.
- **Traced certificate row.** The `svc-10.2` pilot trace is real (the Rust board test emits
  and pins it) and its facts/render path is tested with a stub engine, but no Lean run or live
  engine exists on this branch, so no traced certificate row is committed and `traced` stays 0.
- **Live deployed evidence.** Migration application (`0081`, `0173`) and the live refusal
  drill against a deployed engine are deployment evidence, not measured here.
