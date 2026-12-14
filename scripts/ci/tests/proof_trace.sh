#!/usr/bin/env bash
# The trace tier's schema and control scenarios (conveyor#2580).
#
# Self-contained: no design pack and no Lean toolchain are required. It proves the producer
# contract at the PR head — the canonical facts, the pure-core model invariants, the rendered
# kernel-reduction theorem, malformed/empty-requirement refusals, the wrong-verify-id refusal and
# the missing/tampered control fixtures. Where a Lean binary is present (LEAN, PATH or
# proof/.elan), the kernel checks in proof/tests/test_trace.sh run as well; the proof job runs
# them on every PR touching proof/**.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT"

TRACE_PY="scripts/proof/trace.py"
TRACE_MODEL="proof/trace/TraceModel.lean"
PILOT_TRACE="proof/trace/pilot/svc-10.2.jsonl"
PILOT_SCENARIO="proof/trace/pilot/svc-10.2.scenario.json"

tmp="$(mktemp -d "${TMPDIR:-/tmp}/conveyor-trace-harness.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

resolve_lean() {
  if [[ -n "${LEAN:-}" ]]; then
    printf '%s\n' "${LEAN}"
    return 0
  fi
  if command -v lean >/dev/null 2>&1; then
    command -v lean
    return 0
  fi
  if [[ -d "${ROOT}/proof/.elan/toolchains" ]]; then
    find "${ROOT}/proof/.elan/toolchains" -path '*/bin/lean' -type f 2>/dev/null \
      | sort | head -n 1
    return 0
  fi
  return 0
}

LEAN_BIN="$(resolve_lean)"
trace() { python3 -I "${TRACE_PY}" "$@"; }

schema_ok=1
controls_ok=1

# ── TRACE-SCHEMA ───────────────────────────────────────────────────────────────────────────

if ! trace facts --trace "${PILOT_TRACE}" --scenario "${PILOT_SCENARIO}" \
      --out "${tmp}/facts.json"; then
  schema_ok=0
fi
if ! trace render --trace "${PILOT_TRACE}" --scenario "${PILOT_SCENARIO}" \
      --out "${tmp}/clean.lean"; then
  schema_ok=0
fi

# Malformed JSONL is refused by the producer before it can reach Lean.
printf '{"seq":1,"kind":"request","fields":{}}\nnot-json\n' >"${tmp}/malformed.jsonl"
if trace facts --trace "${tmp}/malformed.jsonl" --scenario "${PILOT_SCENARIO}" \
    >"${tmp}/malformed.out" 2>&1; then
  schema_ok=0
fi

# An empty requirement string argument is vacuous and refused.
printf '{"verify":"svc-10.2","requirements":[{"predicate":"zero_events_recorded","kind":""}]}\n' \
  >"${tmp}/empty.scenario.json"
if trace facts --trace "${PILOT_TRACE}" --scenario "${tmp}/empty.scenario.json" \
    >"${tmp}/empty.out" 2>&1; then
  schema_ok=0
fi

if ! python3 -I - "${tmp}/facts.json" "${tmp}/clean.lean" "${TRACE_MODEL}" \
    "${PILOT_SCENARIO}" <<'PY'
import hashlib, json, pathlib, re, sys

facts = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))
rendered = pathlib.Path(sys.argv[2]).read_text(encoding="utf-8")
model = pathlib.Path(sys.argv[3]).read_text(encoding="utf-8")
scenario = json.loads(pathlib.Path(sys.argv[4]).read_text(encoding="utf-8"))

assert facts["kind"] == "trace", facts
assert facts["verify"] == "svc-10.2", facts
assert facts["model_sha256"] == hashlib.sha256(model.encode("utf-8")).hexdigest()
assert facts["requirements"] == scenario["requirements"]
assert [event["seq"] for event in facts["events"]] == [1, 2, 3]

assert "def conforms" in model
assert "def wellSequenced" in model
assert "def wellFormed" in model
assert not re.search(r"^\s*import\s", model, re.M)
assert not re.search(r"^\s*import\s+Mathlib", model, re.M)
assert "native_decide" not in model
assert "native_decide" not in rendered
assert "sorry" not in model and "axiom" not in model
assert rendered.startswith(model), "the certificate embeds the trace model verbatim"
assert rendered.rstrip().endswith(
    "theorem trace_ok : conforms traceRequirements traceEvents = true := by decide"
)
PY
then
  schema_ok=0
fi

# ── TRACE-CONTROLS ─────────────────────────────────────────────────────────────────────────

# The clean pilot trace certifies facts and renders the kernel-reduction theorem (the producer
# runtime path on a clean trace; the Lean binary itself is exercised below when present).
if ! trace check --trace "${PILOT_TRACE}" --scenario "${PILOT_SCENARIO}" \
      --lean-cmd true >"${tmp}/clean-check.out" 2>&1; then
  controls_ok=0
fi

# Dropping the 409 refusal event leaves a rendered theorem over the shortened trace.
grep -v '"kind":"refusal"' "${PILOT_TRACE}" >"${tmp}/missing.jsonl"
if ! trace render --trace "${tmp}/missing.jsonl" --scenario "${PILOT_SCENARIO}" \
      --out "${tmp}/missing.lean"; then
  controls_ok=0
fi

# Tampering a field renders the observed (tampered) value, so the kernel rejects it.
python3 -I - "${PILOT_TRACE}" "${tmp}/tampered.jsonl" <<'PY'
import pathlib, sys
lines = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8").splitlines()
out = [line.replace('"card-move-not-allowed"', '"card-move-allowed"') for line in lines]
pathlib.Path(sys.argv[2]).write_text("\n".join(out) + "\n", encoding="utf-8")
PY
if ! trace render --trace "${tmp}/tampered.jsonl" --scenario "${PILOT_SCENARIO}" \
      --out "${tmp}/tampered.lean"; then
  controls_ok=0
fi

# A wrong verify id is refused by the producer's runtime paths.
python3 -I - "${PILOT_SCENARIO}" "${tmp}/wrong.scenario.json" <<'PY'
import json, pathlib, sys
scenario = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))
scenario["verify"] = "svc-10.999"
pathlib.Path(sys.argv[2]).write_text(json.dumps(scenario, indent=2) + "\n", encoding="utf-8")
PY
if trace facts --trace "${PILOT_TRACE}" --scenario "${tmp}/wrong.scenario.json" \
    >"${tmp}/wrong-facts.out" 2>&1; then
  controls_ok=0
elif ! grep -q "verify id" "${tmp}/wrong-facts.out"; then
  controls_ok=0
fi
if trace check --trace "${PILOT_TRACE}" --scenario "${tmp}/wrong.scenario.json" \
    --lean-cmd true >"${tmp}/wrong-check.out" 2>&1; then
  controls_ok=0
elif ! grep -q "verify id" "${tmp}/wrong-check.out"; then
  controls_ok=0
fi

if ! python3 -I - "${tmp}/clean.lean" "${tmp}/missing.lean" "${tmp}/tampered.lean" <<'PY'
import pathlib, sys

clean, missing, tampered = (pathlib.Path(p).read_text(encoding="utf-8") for p in sys.argv[1:])
assert clean != missing and clean != tampered and missing != tampered
clean_events = clean.split("def traceRequirements", 1)[0]
assert 'kind := "refusal"' in clean_events
assert '"status", "409"' in clean_events
missing_events = missing.split("def traceRequirements", 1)[0]
assert 'kind := "refusal"' not in missing_events
tampered_events = tampered.split("def traceRequirements", 1)[0]
assert '"code", "card-move-allowed"' in tampered_events
assert '"code", "card-move-not-allowed"' not in tampered_events
for source in (clean, missing, tampered):
    assert source.rstrip().endswith(":= by decide")
PY
then
  controls_ok=0
fi

# Where Lean is present, run the kernel acceptance/rejection controls too.
if [[ -n "${LEAN_BIN}" && -x "${LEAN_BIN}" ]]; then
  if ! LEAN="${LEAN_BIN}" bash proof/tests/test_trace.sh >"${tmp}/test_trace.log" 2>&1; then
    schema_ok=0
    controls_ok=0
  fi
fi

if [[ "${schema_ok}" -eq 1 ]]; then
  echo "ok: TRACE-SCHEMA"
else
  echo "FAIL: TRACE-SCHEMA"
fi
if [[ "${controls_ok}" -eq 1 ]]; then
  echo "ok: TRACE-CONTROLS"
else
  echo "FAIL: TRACE-CONTROLS"
fi

if [[ "${schema_ok}" -ne 1 || "${controls_ok}" -ne 1 ]]; then
  exit 1
fi
