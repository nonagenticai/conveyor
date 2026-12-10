#!/usr/bin/env bash
# programme_acceptance.sh — validates a recorded S07 acceptance receipt (REL.5, #2115 P3.1).
#
#   bash scripts/ci/tests/programme_acceptance.sh [--self-test | <receipt.md>]
#
# With no argument the newest receipt matching `docs/evidence/*s07*acceptance*.md` is validated.
# The live run itself is deployment-gated: the S07 acceptance run needs the conveyor-e2e
# environment at the S07 baseline. With no receipt recorded the gate prints that prerequisite
# and exits 2 (residual) — never 0. A receipt that exists but is short exits 1, naming the
# missing section.
#
# A complete receipt carries, from one run:
#   ## Revision                — the revision the run executed at;
#   ## Targets                 — six gate test targets, each PASS;
#   ## EXPLAIN                 — an EXPLAIN (ANALYZE, BUFFERS) block using both GIN indexes;
#   ## search_eval             — BASELINE=ab, BASELINE=c and GRID=1, with the §5.6 pgvector decision;
#   ## S07-artefact-standard   — the re-run after the seven A–D artefacts were published;
#   ## Lesson                  — the S07 lesson;
#   ## §10.3 correction        — `outline`/`outline_node` do not exist; 0011 dropped them.
#
# @verify=REL.5 — the six targets, the EXPLAIN block, the three search_eval invocations with the
# §5.6 decision, the artefact-standard re-run, the lesson and the §10.3 correction are all
# required of one recorded S07 run.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

section() { # section FILE HEADING-REGEX — body lines until the next '## ' heading
  awk -v h="$2" '$0 ~ h { on = 1; next } /^## / { if (on) exit } on { print }' "$1"
}

fail=0
bad() { echo "FAIL: $1" >&2; fail=1; }

validate() { # validate FILE — exit 0 when the receipt is complete, 1 otherwise
  local file=$1 rc=0 body
  if [ ! -s "$file" ]; then
    echo "FAIL: S07 acceptance receipt missing or empty: $file" >&2
    return 1
  fi

  # revision
  if ! grep -qE '^## Revision' "$file"; then
    echo "FAIL: missing section: Revision" >&2
    rc=1
  elif ! section "$file" '^## Revision' | grep -qE '[0-9a-f]{7,40}'; then
    echo "FAIL: section Revision names no revision" >&2
    rc=1
  fi

  # six targets, each PASS
  if ! grep -qE '^## Targets' "$file"; then
    echo "FAIL: missing section: Targets" >&2
    rc=1
  else
    body=$(section "$file" '^## Targets')
    local n
    n=$(printf '%s\n' "$body" | grep -cE '^\| [1-6] \|.*PASS' || true)
    if [ "${n:-0}" -lt 6 ]; then
      echo "FAIL: section Targets records ${n:-0} of the six targets as PASS" >&2
      rc=1
    fi
  fi

  # the EXPLAIN block uses both GIN indexes
  if ! grep -qE '^## EXPLAIN' "$file"; then
    echo "FAIL: missing section: EXPLAIN" >&2
    rc=1
  else
    body=$(section "$file" '^## EXPLAIN')
    if ! printf '%s\n' "$body" | grep -qF 'EXPLAIN (ANALYZE, BUFFERS)'; then
      echo "FAIL: section EXPLAIN carries no EXPLAIN (ANALYZE, BUFFERS) block" >&2
      rc=1
    fi
    if [ "$(printf '%s\n' "$body" | grep -ci 'gin' || true)" -lt 2 ]; then
      echo "FAIL: section EXPLAIN does not show both GIN indexes used" >&2
      rc=1
    fi
  fi

  # the three search_eval invocations and the §5.6 pgvector decision
  if ! grep -qE '^## search_eval' "$file"; then
    echo "FAIL: missing section: search_eval" >&2
    rc=1
  else
    body=$(section "$file" '^## search_eval')
    for token in 'BASELINE=ab' 'BASELINE=c' 'GRID=1' '§5.6' 'pgvector'; do
      if ! printf '%s\n' "$body" | grep -qF "$token"; then
        echo "FAIL: section search_eval does not record $token" >&2
        rc=1
      fi
    done
  fi

  # S07-artefact-standard re-run after the seven A–D artefacts
  if ! grep -qE '^## S07-artefact-standard' "$file"; then
    echo "FAIL: missing section: S07-artefact-standard" >&2
    rc=1
  else
    body=$(section "$file" '^## S07-artefact-standard')
    if ! printf '%s\n' "$body" | grep -qi 'seven' \
       || { ! printf '%s\n' "$body" | grep -qF 'A–D' \
            && ! printf '%s\n' "$body" | grep -qF 'A-D'; }; then
      echo "FAIL: section S07-artefact-standard does not record the re-run over the seven A–D artefacts" >&2
      rc=1
    fi
  fi

  # the S07 lesson
  if ! grep -qE '^## Lesson' "$file"; then
    echo "FAIL: missing section: Lesson" >&2
    rc=1
  elif ! section "$file" '^## Lesson' | grep -qF 'Lesson:'; then
    echo "FAIL: section Lesson records no lesson" >&2
    rc=1
  fi

  # the §10.3 correction
  if ! grep -qE '^## §10\.3' "$file"; then
    echo "FAIL: missing section: §10.3 correction" >&2
    rc=1
  else
    body=$(section "$file" '^## §10\.3')
    for token in 'outline_node' '0011' 'dropped'; do
      if ! printf '%s\n' "$body" | grep -qF "$token"; then
        echo "FAIL: section §10.3 correction does not record $token" >&2
        rc=1
      fi
    done
    if ! printf '%s\n' "$body" | grep -qE 'do(es)? not exist'; then
      echo "FAIL: section §10.3 correction does not state that outline/outline_node do not exist" >&2
      rc=1
    fi
  fi

  return "$rc"
}

if [ "${1:-}" = "--self-test" ]; then
  fix=scripts/ci/tests/fixtures/programme_acceptance
  st=0
  out=""; rc=0
  out=$(validate "$fix/complete.md" 2>&1) || rc=$?
  if [ "$rc" -ne 0 ]; then
    echo "FAIL: self-test: the complete fixture was refused: $out" >&2
    st=1
  else
    echo "ok: self-test: a complete receipt passes"
  fi
  out=""; rc=0
  out=$(validate "$fix/short.md" 2>&1) || rc=$?
  if [ "$rc" -ne 1 ]; then
    echo "FAIL: self-test: the short receipt must be refused with exit 1 (got $rc)" >&2
    st=1
  elif ! printf '%s\n' "$out" | grep -q 'missing section: EXPLAIN'; then
    echo "FAIL: self-test: the short receipt is refused for the wrong reason: $out" >&2
    st=1
  else
    echo "ok: self-test: a short receipt is refused, naming its missing section"
  fi
  if [ "$st" -ne 0 ]; then
    exit 1
  fi
  echo "programme_acceptance: self-test ok"
  exit 0
fi

receipt="${1:-}"
if [ -z "$receipt" ]; then
  matches=$(find docs/evidence -maxdepth 1 -type f -iname '*s07*acceptance*.md' 2>/dev/null || true)
  if [ -n "$matches" ]; then
    # shellcheck disable=SC2086
    receipt=$(ls -1t $matches | head -1)
  fi
fi

if [ -z "$receipt" ]; then
  cat >&2 <<'EOF'
RESIDUAL (exit 2): no S07 acceptance receipt is recorded.
Deployment prerequisite: the S07 acceptance run executes on the deployed conveyor-e2e
environment at the S07 baseline; it records properties (a)-(g), the six gate targets with the
EXPLAIN block, the three search_eval invocations with the §5.6 pgvector decision, the
S07-artefact-standard re-run, the lesson and the §10.3 correction. Record the receipt under
docs/evidence/ (name it *S07*acceptance*.md) and re-run this gate.
EOF
  exit 2
fi

if validate "$receipt"; then
  echo "programme_acceptance: ok ($receipt)"
else
  exit 1
fi
