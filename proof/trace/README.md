# The trace tier — language-neutral conformance evidence

A **trace** is a JSON-Lines record of one observed scenario run. The trace tier turns that record
into a kernel-checked Lean certificate graded **`traced`** through the same
`proofs.render` → `lean4.check` → `proofs.record` path every other certificate uses. It needs no
Aeneas extraction and no Rust-only leaf, so any language can produce evidence through its public
port-level observations.

**Honesty boundary.** A traced certificate proves that **the observed run** — the events as
recorded — conforms to the scenario's requirement predicates under `TraceModel.lean`. It does
**not** prove the program: the event emitter's faithfulness is assumed, exactly as every
certificate assumes its observation path. A traced row is weaker than an `extracted` row
(`assumed < traced < extracted`), so a gate policy whose `required_link_grade` is `extracted`
refuses it.

## Wire format

One JSON object per line, UTF-8, language-neutral:

```json
{"seq":1,"kind":"request","fields":{"action":"cards.move","from_kind":"waiting","to_kind":"done"}}
{"seq":2,"kind":"refusal","fields":{"action":"cards.move","status":"409","code":"card-move-not-allowed"}}
{"seq":3,"kind":"state","fields":{"subject":"card","before":"waiting","after":"waiting"}}
```

- `seq` is a non-negative integer; a well-formed trace numbers its events `1..n` in line order.
- `kind` is a non-empty string naming the port-level event. The model names three shapes the
  predicates understand:
  - `refusal` — a refused call; fields `status` (the HTTP status as a decimal string) and `code`
    (the typed refusal slug).
  - `state` — an observation of a subject's state; fields `subject`, `before`, `after`.
  - any other kind (e.g. `request`) is recorded and can be counted or required by `seq`.
- `fields` is an object of **string values** only. Numbers/booleans are written as strings
  (`"409"`), which keeps the wire format free of a language's integer/float spellings and makes
  tampering a one-byte comparison.

## Requirement vocabulary and the Lean model

`proof/trace/TraceModel.lean` is pure core Lean (no Mathlib import, no `native_decide`). It
defines `Event`, `Requirement`, and:

```lean
def conforms (requirements : List Requirement) (events : List Event) : Bool
```

A requirement is a JSON object with a `predicate` and its arguments:

| `predicate` | Arguments | Holds when |
|---|---|---|
| `refused_with` | `seq`, `status` (int), `code` | the event at `seq` has kind `refusal`, `status` equals the decimal spelling of `status`, and `code` equals `code` |
| `state_unchanged` | `seq`, `subject`, `state` | the event at `seq` has kind `state`, its `subject` equals `subject`, and its `before` and `after` both equal `state` |
| `event_recorded` | `seq`, `kind` | the event at `seq` has kind `kind` |
| `one_event_recorded` | `kind` | exactly one event in the trace has kind `kind` |
| `zero_events_recorded` | `kind` | no event in the trace has kind `kind` |

Every string argument of a requirement must be non-empty (`code`, `subject`, `state`, `kind`),
and the `requirements` and `events` lists must both be non-empty; this is enforced in the
renderer, the producer and the model's `wellFormed`/list checks, so `conforms` is never
vacuously true. `conforms` is true only when the events are sequenced exactly `1..n` in order,
both lists are non-empty, every requirement is well formed, and every requirement holds. The
renderer emits the model, the event and requirement literals, and a per-run theorem
`theorem <name> : conforms traceRequirements traceEvents = true := by decide`; the Lean kernel
reduces it. Dropping a required event or changing a field makes `by decide` fail.

## Facts document and grade

The facts document carries:

```json
{
  "kind": "trace",
  "spec_sha256": "<64 lower-case hex>",
  "model_sha256": "<sha256 of proof/trace/TraceModel.lean>",
  "verify": "svc-10.2",
  "events": [ ... ],
  "requirements": [ ... ]
}
```

`crates/actions/src/proof/render.rs` validates the shape (a malformed document is refused with
`proof_facts_invalid`/`proof_facts_incomplete`; a trace with an empty `requirements` list, an
empty `events` list, or an empty requirement string argument is refused as vacuous), embeds
`TraceModel.lean` verbatim, and emits the
theorem. `proofs.record` derives `link_grade = traced` from `kind = "trace"` — never from the
caller. `trust` is **not** derived by the engine: it is the caller's declaration in the record
input (`kernel` or `native`), and the engine checks only that the value is one of those and
refuses `kernel` when the checked source contains `native_decide`; the kernel claim rests on the
prover's `valid` verdict from the Lean check that ran. The
grade floor orders `assumed < traced < extracted`, so a policy requiring `extracted` refuses a
traced certificate with `422 gate_evidence_proof_link_grade`.

## Producer CLI

`scripts/proof/trace.py` is stdlib-only and language-neutral. It validates the trace and
scenario descriptor, builds the facts document, and either drives the engine or renders and
checks the Lean source locally:

```bash
# facts document (canonical JSON)
python3 scripts/proof/trace.py facts \
  --trace proof/trace/pilot/svc-10.2.jsonl \
  --scenario proof/trace/pilot/svc-10.2.scenario.json

# render the Lean source for `lake env lean`/`lean` in the proof image (no cluster needed)
python3 scripts/proof/trace.py render --trace ... --scenario ... --out /tmp/trace.lean

# render and check with a Lean binary (or `--lean-cmd "lake env lean"`)
python3 scripts/proof/trace.py check --trace ... --scenario ... --lean-cmd lean

# certify through a live engine: proofs.render → lean4.check → proofs.record
CONVEYOR_BASE_URL=https://... CONVEYOR_TOKEN_FILE=~/.conveyor/tenant.token \
python3 scripts/proof/trace.py certify --trace ... --scenario ... \
  --subject-type card --subject-id <uuid>
```

A scenario descriptor is:

```json
{
  "verify": "svc-10.2",
  "spec_name": "docs/SPEC_V2.md",
  "requirements": [
    {"predicate": "refused_with", "seq": 2, "status": 409, "code": "card-move-not-allowed"},
    {"predicate": "state_unchanged", "seq": 3, "subject": "card", "state": "waiting"}
  ]
}
```

`verify` must name a committed `@verify=<id>` tag under `proof/features/` or `docs/plans/`; a
wrong verify id is refused before any facts are produced. `spec_sha256` defaults to the SHA-256
of `docs/SPEC_V2.md` (a descriptor may pin it explicitly).

## Pilot and controls

The pilot is `svc-10.2` from `docs/plans/architecture/services/AS-10-board-and-card.md`: an
invalid `cards.move` is refused `409 card-move-not-allowed` and the card keeps its state.

- `proof/trace/pilot/svc-10.2.jsonl` is the pilot trace. There is no shipped emitter in the board
  handler yet: `crates/actions/tests/proof_trace.rs` drives the real HTTP board stack (Postgres,
  registry, `cards.move` handler), observes the 409 status/slug and the card's unchanged lane
  state, composes this JSON-Lines text from those observations, and pins the composed text
  byte-for-byte to this file.
- `proof/trace/pilot/svc-10.2.facts.json` is the deterministic canonical facts document for that
  trace, generated by `scripts/proof/trace.py facts` and pinned by
  `scripts/proof/tests/test_s5_rollout.py`. It is ingestion input, not a certificate: no traced
  proof row is committed on this tree (the engine lookup still refuses `extracted` claims and no
  live engine/Lean run is claimed here).
- `proof/tests/test_trace.sh` checks `@verify=TRACE-SCHEMA` and `@verify=TRACE-CONTROLS`: the
  clean trace is accepted by `TraceModel.conforms`, a dropped event and a tampered field are
  rejected by the Lean kernel, malformed JSONL is refused, and a wrong verify id is refused.
  This script runs a real Lean binary, so it is where kernel acceptance and rejection of the
  rendered source are demonstrated.
- `crates/actions/tests/proof_trace.rs` checks `@verify=TRACE-GRADE`: the rendered source is
  checked and recorded through the actions, the stored certificate carries `link_grade = traced`
  and `trust = kernel` (the caller's declaration, checked for consistency with the source by the
  engine), and a gate policy requiring `extracted` refuses it. Its prover is the test stub,
  which answers `valid: true` unless a test refutes a source; it proves the action wiring,
  source bytes, derived grade and refusal semantics, not kernel validity of the Lean source.
