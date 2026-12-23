# conveyor proof toolchain

One reproducible container pin for extracting pure Rust functions to Lean:
a Rust nightly with `rustc-dev` (Charon is a rustc driver), OCaml/opam (Aeneas),
Lean (Aeneas' Lean backend), Charon and Aeneas at one mutually-pinned set.

## Pins

| Component | Pin | Where it comes from |
|---|---|---|
| Ubuntu | `mirror.gcr.io/library/ubuntu:24.04@sha256:b70dd3c4c01054b2d52f59986b17a9b070612a0a8eee1bc8a8dde885bd120e18` (2026-12-17) | base image; multi-arch OCI index digest (`crane digest`) |
| Aeneas | `b89ab1eb38812ae8d668fae9974bbb92ca3eb37f` (2026-12-11) | chosen upstream commit |
| Charon | `f981ec142c425fd41aa6b1087112af0cb55c9409` (2026-12-11) | that Aeneas commit's `charon-pin` |
| Lean | `leanprover/lean4:v4.36.0` | that Aeneas commit's `backends/lean/lean-toolchain` |
| Rust nightly | `nightly-2026-11-25` | that Charon commit's `charon/rust-toolchain` |
| mathlib | `v4.36.0`, rev `fc4f59e577feb1a4956671bc04ac18aaaf8cd842` | Aeneas `backends/lean/lake-manifest.json` |
| OCaml | `5.3.0` | Aeneas `README.md` build instructions |

The Charon commit is the one named by the Aeneas `charon-pin`; the two are not
mixed. Measured 2026-12-11.

## Two commands

From the repo root:

```bash
bash proof/scripts/build.sh   # build the image (toolchains + Charon/Aeneas binaries)
bash proof/scripts/check.sh   # resolve mathlib and run `lake build` on the host mount
```

`build.sh` prints the local image digest. `check.sh` runs the image with the
repo's `proof/` directory bind-mounted at `/proof`, copies the image's Aeneas
Lean backend sources into `proof/aeneas-lean`, then runs `lake update`,
`lake exe cache get` and `lake build`. `proof/lakefile.lean` requires the
`aeneas` package from that copied directory; `proof/Proof.lean` imports
`ProofCore` and proves `PROOF-ORDER` over the extracted `Step.requires`, the three wave-1
statements (`WAVE1-RUN-STATUS`, `WAVE1-APPROVAL`, `WAVE1-VERSION`) and the three wave-2
statements (`WAVE2-EFFECT`, `WAVE2-SCOPE`, `WAVE2-WIP`). It also proves the first acceptance
scenario theorem, `svc_10_2_holds`: the extracted `board::decide_move` kernel refines the
normative `Conveyor.Domain.Board` theory and discharges the compiled AS-10 `cards.move`
contract; `proof/scripts/verify-slice.sh svc_10_2_holds` checks its standard-axiom footprint.

## Where the Lean toolchain and package cache live

On the **host**, not in the image. The Docker Desktop VM here is 36.6 GB with
roughly 4–9 GB free, already holding ~20 GB of estate images. mathlib's cache is
9,117 files; decompressing it inside the image exhausted the VM
(`No space left on device`, 4,631 failures). Even materialising the Lean
toolchain as an image layer ran the VM out of space during extraction. So the
image deliberately contains **no Lean toolchain, no mathlib cache and no built
Lean library** — only the Rust/OCaml/elan toolchains, the Charon and Aeneas
binaries, and the Aeneas Lean backend sources at `/opt/aeneas/backends/lean`.

Because `proof/` is bind-mounted and `ELAN_HOME` is redirected under it, the
Lean toolchain (`proof/.elan`), the mathlib checkout (`proof/.lake/packages`),
its cache and every `.olean` land on the host disk, which has hundreds of GB
free. The first `check.sh` run downloads the toolchain and mathlib and is slow;
later runs reuse `proof/.elan` and `proof/.lake`.

## Boundary

Extraction proves pure decision logic only. I/O, database access and the clock
are not modelled by this toolchain and remain execution evidence.

## Extraction

`crates/proof-core` (`conveyor-proof-core`, no dependencies) is translated to
Lean by Charon → Aeneas. The generated sources are committed so a theorem can
be stated over the extracted definition rather than a hand copy. Nothing is
built into the image; both commands run with the worktree bind-mounted.

Run from the repo root (the `$PWD` mount is the worktree, `/work` inside):

```bash
# 1. Charon: extract the shipped crate to `.llbc`. The extraction is scoped to
#    the items named by the link descriptors under `proof/links/*.toml` (the
#    legacy wave leaves plus each scenario's kernel; see "Dropped" below).
docker run --rm -v "$PWD:/work" -w /work conveyor-proof:local bash -lc 'cd /work && \
  charon cargo --preset=aeneas \
    --dest-file /work/proof/extracted/proof_core.llbc \
    --start-from "conveyor_proof_core::Step::requires" \
    --start-from "conveyor_proof_core::Step::ALL" \
    --start-from "conveyor_proof_core::Step::REQUIRED_FOR_CLOSURE" \
    --start-from "conveyor_proof_core::Step::as_str" \
    -- -p conveyor-proof-core'

# 2. Aeneas: translate the `.llbc` into Lean, written beside it on the host mount.
docker run --rm \
  -e HOME=/proof/home -e XDG_CACHE_HOME=/proof/.cache -e TMPDIR=/proof/.tmp \
  -v "$PWD/proof:/proof" -w /proof conveyor-proof:local \
  bash -lc 'aeneas -backend lean extracted/proof_core.llbc'
```

`proof/scripts/extract.sh` runs exactly these two commands. The `--start-from`
list comes from the link descriptors under `proof/links/*.toml` via
`python3 scripts/proof/links.py --start-from` (descriptors in filename order,
items in declared order); the legacy delivery/wave leaves live in
`proof/links/legacy.toml` and each proved scenario has its own descriptor
(`proof/links/<verify>.toml`: verify id, theorem, source file, theory module
and extraction items). `links.py` checks that every item's last `::` segment is
declared as `pub fn|const|enum|struct` in its descriptor's source file, and
extraction fails fast with a named error
(`<descriptor>: item <item> is absent from <source>`) before any Docker call or
`lake build` when an item is renamed or removed — no item is skipped or
silently dropped. `python3 scripts/proof/links.py --check` validates the
descriptors and declarations on their own. A new proved kernel is added by
writing a descriptor, not by editing `extract.sh`.

Charon drives `charon-driver` on the image's `nightly-2026-11-25` (the
toolchain the Charon build needs); the workspace's `rust-toolchain.toml`
(`1.100.0`) is what cargo auto-installs for the ordinary compile step first.

### Output

| Path | What |
|---|---|
| `proof/extracted/proof_core.llbc` | Charon's LLBC, 560 KB |
| `proof/extracted/ProofCore.lean` | Aeneas' Lean translation, 581 lines |

The file is `module`-level and imports only `Aeneas`; the Lean module is
`ProofCore`. `lakefile.lean` declares a default-target `lean_lib «ProofExtracted»`
with `srcDir := "extracted"`, so `lake build` elaborates it and it is imported
as `import ProofCore` (not `extracted.ProofCore`).

`lake build` result: `Build completed successfully (3619 jobs)`, with
`ProofCore` built in 9.0 s (wave 2). `lake env lean` on a scratch file importing
`ProofCore` checks `Step.requires` and reduces `Step.requires Step.Branch` /
`Step.requires Step.Deploy` by `rfl`.

### Extracted API

Inside `namespace conveyor_proof_core`:

```lean
@[discriminant isize]
inductive Step where
| Branch : Step
| PullRequest : Step
| Ci : Step
| Merge : Step
| RollbackPlan : Step
| Deploy : Step
| LiveVerify : Step
| RollbackExercise : Step

def Step.requires (self : Step) : Result (Slice Step)   -- Aeneas.Std.Result / Aeneas.Std.Slice
def Step.ALL : Array Step 8#usize
def Step.REQUIRED_FOR_CLOSURE : Array Step 7#usize
def Step.as_str (self : Step) : Result Str
```

`Step` is a plain Lean inductive with eight nullary constructors. `ALL` and
`REQUIRED_FOR_CLOSURE` are emitted as fixed-size `Array`s (`8#usize` / `7#usize`),
marked `@[global_simps, irreducible]`; their element lists match the Rust
constants. `requires` is a total `match` returning `Result (Slice Step)`; the
`Result` wrapper is Aeneas' standard monadic translation, not a Rust error path.
The `[]` arm becomes `Array.to_slice (Std.Array.empty Step)`.

Wave 1 (#2422) adds `RunStatus` (`may_transition_to`, `is_terminal`), `ApprovalStatus`,
`DecisionKind`, `DecideRefusal` and `decide`, and `AppliedVersionCase` and `tolerated`.
Wave 2 (#2579) adds:

```lean
inductive Effect where | Read | Write | Publish | Send | Spend | Destructive
def Effect.rank (self : Effect) : Result U8
def ceiling_permits (ceiling requested : Effect) : Result Bool

inductive Role where | Admin | Member | Viewer | KataExecutor
inductive Scope where  -- 84 constructors
def Scope.granted_to (self : Scope) (role : Role) : Result Bool

inductive WipLimit where | Unlimited | Capped (U32)
inductive WipSlots where | Unlimited | Remaining (U32)
def wip_slots (limit : WipLimit) (busy : U32) : Result WipSlots
```

The Lean spellings of payload constructors and the `U32` scalar follow the pinned
Aeneas output in `extracted/ProofCore.lean`; the generated `Spec.lean` `#check`s pin the three
linked declarations (`ceiling_permits`, `Scope.granted_to`, `wip_slots`).

### Dropped / opaque

The extraction is `--start-from`-scoped to the proved items declared in
`proof/links/*.toml` (`legacy.toml`: `Step`, wave 1's `RunStatus`/`ApprovalStatus`/`DecisionKind`/
`decide`/`tolerated`, and wave 2's `Effect::rank`, `ceiling_permits`, `Role::ALL`/`as_str`/
`is_admin`/`is_kata_executor`, `Scope::granted_to`, `wip_slots`; scenario descriptors:
`board::decide_move` and `approval::decide_separation`) because a whole-crate extraction does not
elaborate against the pinned Aeneas Lean library:

- `impl FromStr for Step`, `Role::parse` and `Scope::parse` call `Iterator::find`, and Aeneas
  emits `core.iter.traits.iterator.Iterator.find.default` as an external axiom. The pinned
  `aeneas-lean` model has no `find` field on its `Iterator` structure, so `lake build` fails
  with `'find' is not a field of structure core.iter.traits.iterator.Iterator`. Not starting
  those items removes the reference; the trait impls (`FromStr`, `Debug`, `Display`, `Clone`,
  `Copy`, `Hash`, `Eq`, `Ord`) and the two `parse` helpers are consequently **not** translated.
  `Effect::parse` and `Scope::as_str` are likewise not started (the theorem does not need them).
- The wave-2 `Scope::granted_to` match is translated in full: all 84 `Scope` constructors and
  the four `Role` constructors are finite case splits, which is what lets the theorem quantify
  over every pair.
- No axioms or `opaque` definitions remain in the committed `ProofCore.lean`;
  it is all definitions over `Aeneas.Std` primitives.
- `Display`/`Debug`/`FromStr`/`parse` string handling is not modelled here and is not
  part of the decision function the theorems cover.

## The theorem: PROOF-ORDER

`proof/Proof.lean` states and proves one theorem over the extracted definition
(not over a hand copy of it):

```lean
theorem requires_precedes (s : Step) (sl : Slice Step)
    (h : Step.requires s = Result.ok sl) :
    ∀ p, p ∈ sl.val → stepIndex p < stepIndex s
```

with `def stepIndex : Step → Nat` naming the delivery order (`Branch` = 0 …
`RollbackExercise` = 7). `stepIndex` is the *statement*: it says which order the
code is required to respect; it does not model `Step.requires`. The theorem says
every predecessor `requires` returns strictly precedes the step itself.

The link to the shipped code is compiler-enforced, not documentary:

```lean
#check (Step.requires : Step → Result (Slice Step))
```

A rename or signature change in `crates/proof-core` makes this `#check` fail
elaboration, so `lake build` fails rather than silently proving a theorem about
a stale translation. `proof/scripts/extract.sh` regenerates
`extracted/ProofCore.lean` (Charon → Aeneas) with the two commands above.

## Control scripts

Two scripts prove the theorem is both linked and non-vacuous. Both temporarily
mutate the shipped source, re-extract, build, then restore. **Contract:** the
source is backed up before mutation and restored on EXIT/INT/TERM; the
translation is regenerated from the restored source; and each script ends with a
`git diff --exit-code` over the restored tree — `crates/proof-core` for
`negative-control.sh`, and `crates/proof-core` plus
`proof/extracted/ProofCore.lean` for `mutation-check.sh` — so the branch's source
and its Lean translation are byte-identical to what was checked out.
`mutation-check.sh` restores the committed `.llbc` from git instead of comparing
it: the binary embeds Charon's `target_information` (`aarch64` on a developer
host, `x86_64` on GitHub's `ubuntu-latest`), so a fresh extraction differs across
architectures even for identical Rust source. The binary is not a reproducibility
surface; the translation is.

| Script | Mutation | Assertion |
|---|---|---|
| `proof/scripts/negative-control.sh` (P2) | rename `pub fn requires` → `requires_renamed` (and `decide_move`, `decide_separation`) | extraction **fails** with the named descriptor/item error before `lake build` |
| `proof/scripts/mutation-check.sh` (P4) | one mutation per extracted decision (`Ci` requires `Merge`; wave 1's `run`, `approval`, `version`; wave 2's `effect` `<=`→`<`, `scope` `EvalsApprove` Admin→false, `wip` capped returns `cap`) | the corresponding statement is violated, so `lake build` **fails** |

Wave 2's mutations mutate `ceiling_permits` (`<=` becomes `<`), `Scope::granted_to` (the literal
`EvalsApprove` Admin arm becomes false) and `wip_slots` (the capped `saturating_sub(busy)` becomes
`cap`), then re-extract and rebuild exactly as the earlier controls do.

Each script exits 0 only when the mutated build fails *and* the restored build
is green *and* the restored `git diff` is empty for the source (and, for
`mutation-check.sh`, the translation).

## The BDD → Lean pipeline

A committed Gherkin scenario tagged `@verify=<id>` becomes a machine statement
when, and only when, the vocabulary binds it. The chain is deterministic end to
end:

```
proof/features/*.feature
  │  cargo run -p conveyor-spec-ir -- build
  ▼
proof/generated/spec.ir.json          (+ proof/vocabulary.toml)
  │  cargo run -p conveyor-spec-ir -- emit-lean
  ▼
proof/generated/Spec.lean + proof/generated/manifest.json
  │  bash proof/scripts/check.sh      →   lake build
  ▼
evidence: the generated `#check` pins each link, the hand theorem in
          Proof.lean proves the generated `def`, the manifest records the grade
```

`Proof.lean` is the only hand-written theorem layer. It imports `Spec`; the
generated file supplies the `def` (`ProofOrder` for `PROOF-ORDER`) and one
`#check` per distinct link, so a rename or signature change in the extracted
Lean breaks elaboration rather than proving a theorem about a stale copy.

### Vocabulary schema

`proof/vocabulary.toml` binds exact step text to a typed action and a
`@verify` id to a Lean `Prop`. Matching is byte-for-byte after trimming; v1 has
no pattern, outline placeholder or whitespace-insensitive form.

| Table | Key | Value |
|---|---|---|
| `[[step]]` | `id` | a dotted atom naming the step's typed action |
| `[[step]]` | `text` | the scenario step's exact text after trimming (one line); a step matches only this string |
| `[[obligation]]` | `verify` | the `@verify=<id>` it binds; it must match a committed scenario |
| `[[obligation]]` | `statement` | a Lean `Prop` expression (a multiline string is allowed) |
| `[[obligation]]` | `prologue` | optional Lean declarations the statement needs (multiline string) |
| `[[obligation.link]]` | `backend` | how the statement is tied to its subject: `extracted`, `traced` or `model` |
| `[[obligation.link]]` | `name` | the linked Lean declaration, e.g. `Step.requires` |
| `[[obligation.link]]` | `type` | that declaration's Lean type, e.g. `Step → Result (Slice Step)` |

A scenario is `formal` only when every one of its steps matches a `[[step]]`
**and** an `[[obligation]]` exists for its `@verify` id. A step with no entry is
never dropped: it is reported `formal=false` with the reason (no `[[step]]` in
the vocabulary matches its text), and `report` prints that per-scenario line
and the totals.

### Link backends and grades

| Backend | What the statement is tied to | Plane | Evidence |
|---|---|---|---|
| `extracted` | a shipped Rust function through Charon → Aeneas (`Step.requires`; `RunStatus.may_transition_to` and `is_terminal`; `conveyor_proof_core::decide`; `conveyor_proof_core::tolerated`; `Effect.rank` and `conveyor_proof_core::ceiling_permits`; `Scope.granted_to`; `conveyor_proof_core::wip_slots`) | plane 2 | `lake build` |
| `traced` | any language, through a recorded JSON-Lines trace of the observed run checked against `proof/trace/TraceModel.lean` (#2580); proves the observed run conforms, **not** the program | plane 1 | `lake env lean` / `lean4.check` over the trace certificate (`bash proof/tests/test_trace.sh`, `crates/actions/tests/proof_trace.rs`) |
| `model` | a hand-written Lean definition | plane 1 | `lake build` over the model |

The trace tier is built: a `kind: "trace"` facts document carries the events, the scenario's
requirement predicates and the `TraceModel.lean` digest; `proofs.record` derives
`link_grade = traced` from the facts kind (never from a caller field) and the rendered per-run
theorem is closed by `by decide`. Its scope is honest: it certifies that the **observed** run's
recorded events satisfy the requirements, not that every run or the implementation does. The
producer is `scripts/proof/trace.py`; see `proof/trace/README.md`.

`link_grade` on a certificate (`proof.link_grade`,
`migrations/0173_proof_link_grade.sql`) is a **separate axis**: `extracted`,
`traced` or `assumed` (`model` grades as `assumed`). An `assumed` policy
changes nothing; a stricter `proof_policy.required_link_grade` refuses weaker
evidence with `422 gate_evidence_proof_link_grade`. It is distinct from the
corpus's Instance / Universal / Bundle grades in `docs/spec/lean/README.md`,
which say what a hand-written certificate proves; `link_grade` says how
strongly its statement is tied to the code.

### Determinism

Both generated artefacts are checked, never trusted:

```bash
cargo run -p conveyor-spec-ir -- build --check
cargo run -p conveyor-spec-ir -- emit-lean --check
```

`proof.yml` re-runs both on a change to the spec inputs (`proof/features/**`,
`proof/vocabulary.toml`, `crates/spec-ir/**`, `scripts/proof/**`, `Cargo.toml`,
`Cargo.lock`), then runs `git diff --exit-code proof/generated`. A change that
alters `spec.ir.json`, `Spec.lean` or `manifest.json` without regenerating them
fails the job.

### Honesty boundary

Plane 2 evidence is not a gate-admissible `proof` row until a Lean 4.36 +
Aeneas prover image exists (cross-repo, out of scope here). The manifest is
evidence for CI and readers, not a certificate. An unlinked scenario is a
**named gap** — a `-- GAP <verify>: <reason>` comment in the generated Lean and
an entry in the manifest's `gaps` list — never a `def … : Prop`, which would
read like evidence without being any.

## Publication

The recorded evidence is published as one contract, so a reader sees what was proved, how
strongly it is linked to the code, and what is not proved — without reading `proof/` or
querying a database (#2423).

| Surface | What it carries | Produced by |
|---|---|---|
| `docs/design/data/proofs.json` | each certificate's subject, specification digest, theorem, verdict, trust, link grade, link and certificate digest — no Lean source or canonical facts body; the digests travel in their place | `conveyor snapshot` (the pack's DB-derived half) |
| `docs/design/data/extraction.json` | the proof manifests flattened: verify id, theorem, statement, link, grade, evidence command, digests, CI identity, and the named `gaps` | `scripts/proof/extraction-index.py` (a build output, no database, no clock) |
| `proofs.catalogue` | `{certificates, extractions, gaps}`: the tenant's certificates newest-first and bounded, plus the installed index's extractions and gaps | `crates/actions/src/proof/mod.rs` |

The extraction index is **derived, never authored**. The gate generates it, then checks it:
`scripts/ci/build-design-pack.sh` runs `scripts/proof/extraction-index.py` to write
`docs/design/data/extraction.json` before the pack's manifest rehash, and
`python3 scripts/proof/extraction-index.py --check` then regenerates the bytes in memory and
fails an absent or hand-edited file. On a clean checkout `--check` alone is therefore correctly
red — the index is a gitignored build output — and its "absent" refusal names the generator to
run. A scenario the pipeline could not formalise stays under `gaps` with its reason and is never
promoted into `extractions`; a gap is a publishable absence, not a weaker proof. The catalogue
reads the installed index from the site root (`CONVEYOR_WEB_ROOT`, else `/srv/site`) and, when
it is absent, publishes an empty extraction list plus one named gap rather than an error that
would hide the absence.

The two certificate surfaces deliberately differ in shape. The public pack's `proofs.json`
carries digests only — no `lean_source` or `facts_canonical` body — because it is served on the
unauthenticated design site. `proofs.catalogue` returns the same full `ProofOut` the tenant
already reads from `proofs.list`, including the recorded source and canonical facts, under the
`approvals:read` scope: an authenticated, tenant-scoped read, not a public payload.

`link_grade` here is the same evidence-metadata axis the certificate table records (`extracted`,
`traced`, `assumed`). Two mechanisms bound it, and publication changes neither:

- **Record time.** `proofs.record` refuses a facts document that claims `extracted`
  (`422 proof_link_grade_not_produced`): no producer on this plane extracts code, so a
  hand-written model's certificate may not masquerade as code-level evidence. Extraction is the
  cross-repo `lake build`, recorded by that path.
- **Gate time.** A policy's `required_link_grade` floor compares grades with
  `satisfies(self >= required)`, so an `extracted` floor *admits* an `extracted` certificate (and
  refuses weaker `assumed`/`traced` rows). It never rejects a row for being extracted.

Publication is read-only — `proofs.json` and `proofs.catalogue` render recorded rows and compute
no verdict — so it adds no gate and changes none.

## Acceptance contracts (#2649)

`docs/plans/proof-bridge.md` is the design for taking the service acceptance Gherkin as the
input instead of hand-written `[[obligation]]` rows. `conveyor-spec-ir contracts` compiles the
177 `@verify=svc-*` scenarios across the 44 `docs/plans/architecture/services/AS-*.md` documents through
`proof/bindings/*.toml` into `proof/contracts/contracts.json` and
`proof/lean/Conveyor/Scenarios.lean`; every scenario is either a contract or a named gap, and
`--check` fails on a stale or hand-edited output. The generated Lean carries the
`Scenario.WellFormed` structural proposition only; domain theory and semantic obligations arrive
with the Rust bridge slice. `proof/scripts/verify-lean.py` is the verifier control that refuses
`sorry`, custom axioms and per-proof native axioms by reading `#print axioms`.

`proof/scripts/verify-slice.sh <theorem>` runs that verifier in the pinned proof image and writes
`proof/verifier/<theorem>.json`: the verdict, the theorem name, the standard axioms, the checker
identity and sha256 digests of `proof/Proof.lean`, `proof/extracted/ProofCore.lean`,
`proof/lean/Conveyor/Domain/Board.lean`, the generated Lean and the verifier itself. The
standalone certificate check (`python3 scripts/proof/certificate.py --check`) consumes that
fresh record: the certificate's `axioms` must equal the recorded `#print axioms` list, the
record must be valid and its digests must match the tree (a stale record is refused), and the
theorem must be an exact declaration in `proof/Proof.lean` (not a substring). The certificate
also carries `proof_digest` alongside `theory_digest` and `extracted_digest`. `verify-slice.sh`
ends by running the same standalone check over `proof/certificates/*.json`, and `proof.yml`
requires the committed verifier record to equal the fresh output.

## Declared links, generated rules and the approvals kernel (#2912)

`proof/links/*.toml` (`conveyor-extraction-link/v1`) are the extraction descriptors:
`legacy.toml` carries the wave leaves, `svc-10.2.toml` and `svc-08.2.toml` carry each proved
scenario's verify id, theorem, theory module, source file and Charon `--start-from` items.
`scripts/proof/links.py --check` validates them and `proof/scripts/extract.sh` reads them; an
absent or renamed item is a named extraction error (`<descriptor>: item <item> is absent from
<source>`), never a skip. `scripts/proof/extraction-index.py` records the descriptors in the
generated index's `links` array.

`crates/spec-ir rules` compiles a total ordered decision table (`proof/rules/<name>.toml`,
`conveyor.decision-table/v1`) into a pure-core Lean module
(`proof/lean/Conveyor/Rules/<Name>.lean` with a total `decide` and exhaustive `vectors`), the
canonical runtime JSON + vectors, and a generated pure-Python module (`scripts/ci/<name>_rules.py`).
`scripts/proof/rules_runtime.py --check <name>` verifies the three agree. `verify_route` in
`scripts/ci/issue_contract.py` is the first non-Rust consumer: the table replaces the hand-written
branch chain while the detail templates stay in Python, and `proof/Proof.lean` proves
`verify_route_holds` over the generated vectors. Its certificate uses schema
`conveyor.generated-rules-certificate/v1` (`proof/certificates/verify_route.json`).

`crates/proof-core/src/approval.rs::decide_separation` is the extracted `approvals.decide`
separation kernel (implementer before requester; D77 sole-holder human waiver);
`crates/store/src/approval.rs` calls it with no duplicate copy. `Conveyor.Domain.Approval` states
the normative theory, `spec-ir contracts` lowers the merged `svc-08.2` contract (`409 conflict`,
`row_count 0 approval_decision`) to `svc_08_2_semantics`, and `proof/Proof.lean` proves
`svc_08_2_holds` over the extracted kernel. `proof/certificates/svc-08.2.json` names its own
`theory`/`implementation` paths; `proof/verifier/<theorem>.json` records every theorem
(`svc_10_2_holds`, `svc_08_2_holds`, `verify_route_holds`). `scripts/ci/tests/proof_rules.sh`
harnesses the five `@verify` ids (`BRIDGE-LINKS-1`, `BRIDGE-RULES-1`, `BRIDGE-RULES-2`,
`BRIDGE-KERNEL-2`, `BRIDGE-CLASS-5`).

## S5 rollout and ingestion (`#3002`)

`scripts/proof/ingest.py` is the verifier-record-backed producer path over the committed proof
tree: `--check` re-runs `scripts/proof/certificate.py` on every `proof/certificates/*.json`
(fresh `proof/verifier/` record, tree digests, exact theorem, standard axioms) and emits
`link_grade: extracted` only for a verified `grade: refined` certificate, with its verifier
record under `link`; a stale or missing record lands under `refused` with no grade. `--status`
prints the honest repo-visible proofs surface (classification counts, verified/refused
certificates, pilot trace state). The engine still refuses a caller-authored `extracted` facts
claim (`422 proof_link_grade_not_produced`) until the prover image imports extracted modules;
`proofs.record` is not written by this script. The seeded `T6` development project carries a
real `proof_policy` pinned to `docs/SPEC_V2.md` (`required: true`, computed by
`seed_programme`), so `development_projects.close` refuses a required unit without a valid
certificate and reports an advisory one in `closure.dod`. The measured classification stays
proved 2 / extraction-wall 173 / contradicted 0 / spec-mismatch 1 / traced 0 / unformalised 1
(`svc-12.4`, a named binding gap).
