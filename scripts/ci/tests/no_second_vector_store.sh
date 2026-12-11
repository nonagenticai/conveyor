#!/usr/bin/env bash
# conveyor#2093 (STRATA.4) — the no-second-vector-store gate.
#
# S15 property (i): the conveyor has no second vector store. `strata_rag` owns retrieval and
# embeddings; a `vector` column, a pgvector extension or an ANN index inside the conveyor is a
# second store by definition.
#
# The gate the plan named was a grep over plan prose, which matched the word "grep" rather than a
# real column. This gate scans **SQL and migrations only**, strips SQL comments first, so a
# comment that merely mentions `vector(...)` is not a store, and a real column is caught.
#
# @verify=STRATA.4
#
# Usage:
#   bash scripts/ci/tests/no_second_vector_store.sh            # scan the repository
#   bash scripts/ci/tests/no_second_vector_store.sh --self-test # prove the fixtures pass/fail
set -euo pipefail

root="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"

py=python3
command -v python3.14 >/dev/null 2>&1 && py=python3.14

# Exit 0 when `$1` carries no second vector store, 1 when it does. Only `*.sql` is read; comments
# are stripped before the type is judged, so prose cannot trip the gate and a real column cannot
# hide behind one.
scan() {
  "$py" -I - "$1" <<'PY'
import pathlib
import re
import sys

root = pathlib.Path(sys.argv[1])
line_comment = re.compile(r"--[^\n]*")
block_comment = re.compile(r"/\*.*?\*/", re.S)

# pgvector's own type, extension and index methods. `\bvector` cannot match inside `tsvector`
# (Postgres full-text, not a second store); the extension and index patterns catch a store whose
# columns are added elsewhere.
needles = (
    re.compile(r"(?i)(?<!ts)\bvector\s*\("),
    re.compile(r"(?i)\b(?:halfvec|sparsevec)\b"),
    re.compile(r"(?i)\bcreate\s+extension\s+(?:if\s+not\s+exists\s+)?vector\b"),
    re.compile(r"(?i)\busing\s+(?:hnsw|ivfflat)\b"),
)

hits = []
for path in sorted(root.rglob("*.sql")):
    if not path.is_file():
        continue
    text = path.read_text(encoding="utf-8", errors="replace")
    text = block_comment.sub(" ", text)
    text = line_comment.sub("", text)
    if any(pattern.search(text) for pattern in needles):
        hits.append(str(path))

for hit in hits:
    print(f"no_second_vector_store: a second vector store in {hit}", file=sys.stderr)
sys.exit(1 if hits else 0)
PY
}

self_test() {
  local dir
  dir="$(mktemp -d)"
  trap 'rm -rf "$dir"' RETURN

  # A real vector column must fail the gate.
  mkdir -p "$dir/real"
  cat >"$dir/real/0001_store.sql" <<'SQL'
CREATE TABLE embedding (id uuid PRIMARY KEY, chunk text, value vector(1536));
SQL
  if scan "$dir/real"; then
    echo "self-test: a real vector column passed the gate" >&2
    return 1
  fi

  # Prose only — a comment naming `vector(...)` — must pass.
  mkdir -p "$dir/comment"
  cat >"$dir/comment/0001_comment.sql" <<'SQL'
-- No second store: the plan's vector(1536) grep must not match this comment.
/* halfvec(1024) and USING hnsw appear in prose, not in a column. */
CREATE TABLE note (id uuid PRIMARY KEY, body text);
SQL
  if ! scan "$dir/comment"; then
    echo "self-test: a comment-only fixture failed the gate" >&2
    return 1
  fi

  # Postgres full-text `tsvector` is not a vector store and must pass.
  mkdir -p "$dir/fulltext"
  cat >"$dir/fulltext/0001_fts.sql" <<'SQL'
CREATE TABLE document (id uuid PRIMARY KEY, body tsvector);
SQL
  if ! scan "$dir/fulltext"; then
    echo "self-test: a tsvector column failed the gate" >&2
    return 1
  fi

  echo "no_second_vector_store: self-test passed"
}

if [[ "${1:-}" == "--self-test" ]]; then
  self_test
  exit 0
fi

scan "$root"
echo "no_second_vector_store: no second vector store in SQL and migrations"
