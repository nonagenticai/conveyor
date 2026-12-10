#!/usr/bin/env bash
# no_second_vector_store.sh — S15 property (i): the property holds and is asserted, not assumed.
#
# The property: no vector extension, column or index exists in `crates/` or `migrations/` — the
# strata read is the only knowledge store. The plan's original check was the grep at
# docs/plans/slices/S15-capability-knowledge-memory.md:
#
#   test -z "$(grep -rn "pgvector\|hnsw\|embedding" crates/ migrations/ | grep -v '^Binary')"
#
# That literal now matches prose in comments and tests, so it is not a gate. This test strips
# comments and matches DDL signatures only:
#
#   * CREATE EXTENSION … vector;
#   * a `vector(n)` column type (pgvector);
#   * an index method USING hnsw / USING ivfflat;
#   * an `embedding vector` column declaration.
#
# It carries its own failure-path self-test: a fixture comment mentioning the words passes; a
# fixture migration creating the extension, a vector column or an hnsw index fails; a Rust
# comment passes while a Rust SQL string fails.
#
# Run: bash scripts/ci/tests/no_second_vector_store.sh
#
# @verify=STRATA.4 — the gate ignores prose and catches a real store
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

# check ROOT — exit 0 when ROOT/migrations and ROOT/crates carry no vector-store DDL; exit 1 with
# one line per finding. Reads the tree, never the network.
check() {
  local root=$1
  python3 -I - "$root" <<'PY'
import pathlib
import re
import sys

root = pathlib.Path(sys.argv[1])
patterns = [
    ("extension", re.compile(r'create\s+extension\s+(?:if\s+not\s+exists\s+)?"?vector"?', re.I)),
    ("column",    re.compile(r'\bvector\s*\(\s*\d+\s*\)', re.I)),
    ("index",     re.compile(r'using\s+(?:hnsw|ivfflat)\b', re.I)),
    ("embedding", re.compile(r'\bembedding\s+vector\b', re.I)),
]

BLOCK = re.compile(r'/\*.*?\*/', re.S)
LINE = re.compile(r'--[^\n]*')
RUST_LINE = re.compile(r'//[^\n]*')

def clean(text, suffix):
    text = BLOCK.sub('', text)
    return LINE.sub('', text) if suffix == '.sql' else RUST_LINE.sub('', text)

findings = 0
for base in ("migrations", "crates"):
    directory = root / base
    if not directory.is_dir():
        continue
    for path in sorted(directory.rglob("*")):
        if path.suffix not in (".sql", ".rs") or not path.is_file():
            continue
        if "target" in path.parts:
            continue
        text = clean(path.read_text(encoding="utf-8", errors="replace"), path.suffix)
        for number, line in enumerate(text.splitlines(), start=1):
            for kind, pattern in patterns:
                if pattern.search(line):
                    print(f"{path}:{number}: {kind}: {line.strip()}")
                    findings += 1
                    break

if findings:
    print(f"no_second_vector_store: FAILED — {findings} vector-store DDL line(s)", file=sys.stderr)
    sys.exit(1)
sys.exit(0)
PY
}

fail=0
ok() { echo "ok: $1"; }

# 1) the real tree must be clean.
if check "$(git rev-parse --show-toplevel)"; then
  ok "no vector extension, column or index in migrations/ or crates/"
else
  fail=1
fi

# 2) failure-path self-tests on fixtures (never committed).
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/prose/migrations" "$tmp/prose/crates/x/src" \
         "$tmp/extension/migrations" "$tmp/column/migrations" "$tmp/index/migrations" \
         "$tmp/rust/migrations" "$tmp/rust/crates/x/src"

cat > "$tmp/prose/migrations/0001.sql" <<'SQL'
-- CREATE EXTENSION vector; a comment mentioning pgvector, hnsw and embedding is prose.
CREATE TABLE note (body text); -- the embedding vector is not stored here
SQL
cat > "$tmp/prose/crates/x/src/lib.rs" <<'RS'
// The embedding vector is computed in memory; pgvector and hnsw are not used.
fn embed() -> Vec<f32> { vec![0.0] }
RS

cat > "$tmp/extension/migrations/0001.sql" <<'SQL'
CREATE EXTENSION IF NOT EXISTS vector;
SQL
cat > "$tmp/column/migrations/0001.sql" <<'SQL'
ALTER TABLE note ADD COLUMN embedding vector(1536);
SQL
cat > "$tmp/index/migrations/0001.sql" <<'SQL'
CREATE INDEX note_embedding ON note USING hnsw (embedding);
SQL
cat > "$tmp/rust/crates/x/src/lib.rs" <<'RS'
async fn migrate(db: &mut PgConnection) {
    sqlx::query("CREATE EXTENSION IF NOT EXISTS vector").execute(db).await.unwrap();
}
RS

if check "$tmp/prose"; then
  ok "self-test: a comment mentioning the words passes"
else
  echo "FAIL: self-test refused prose-only fixtures" >&2
  fail=1
fi

for fixture in extension column index rust; do
  if out=$(check "$tmp/$fixture" 2>&1); then
    echo "FAIL: self-test did not catch the $fixture fixture" >&2
    fail=1
  elif printf '%s\n' "$out" | grep -q 'vector-store DDL'; then
    ok "self-test: the $fixture fixture is refused"
  else
    echo "FAIL: self-test failed for the wrong reason ($fixture): $out" >&2
    fail=1
  fi
done

# 3) the gate is wired: the S15 plan names this file as property (i)'s assertion.
plan=docs/plans/slices/S15-capability-knowledge-memory.md
if grep -q 'no_second_vector_store.sh' "$plan"; then
  ok "S15 property (i) names this gate"
else
  echo "FAIL: $plan does not name no_second_vector_store.sh as property (i)'s assertion" >&2
  fail=1
fi

if [ "$fail" -ne 0 ]; then
  echo "no_second_vector_store: FAILED" >&2
  exit 1
fi
echo "no_second_vector_store: ok"
