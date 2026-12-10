#!/usr/bin/env bash
# @verify=STRATA.4
# S15 property (i): the conveyor has exactly one vector store (strata_rag). Its own Postgres
# carries no vector extension, column or index.
#
# The plan's gate was a bare `grep -rn "pgvector\|hnsw\|embedding" crates/ migrations/`, which
# now matches prose: comments explain why pgvector is deferred and the word `embedding` names a
# model. This standing test narrows the same property to what the database actually executes —
# it strips SQL comments and flags only real constructs (an extension, a `vector(...)` column, an
# hnsw/ivfflat index) in migrations/ and any SQL under crates/.
#
# The fixtures are the test: a comment-only file carrying every literal must pass, and a
# migration that creates a vector column or an hnsw index must fail. A scanner that cannot tell
# prose from DDL proves nothing.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

scan() { python3 -I - "$@" <<'PY'
import os
import re
import sys

# Real constructs only. A comment naming any of these is prose, not a store.
FLAGS = [
    ("pgvector", re.compile(r"\bpgvector\b", re.I)),
    ("vector extension", re.compile(r"\bcreate\s+extension\b[^;]*\bvector\b", re.I | re.S)),
    ("vector column", re.compile(r"\b(?:halfvec|sparsevec|vector)\s*\(", re.I)),
    ("hnsw index", re.compile(r"\busing\s+hnsw\b", re.I)),
    ("ivfflat index", re.compile(r"\busing\s+ivfflat\b", re.I)),
]


def strip_comments(text: str) -> str:
    """Blank `--` line comments and `/* ... */` block comments, preserving lines."""
    out: list[str] = []
    index, length = 0, len(text)
    in_block = False
    while index < length:
        if in_block:
            if text.startswith("*/", index):
                out.append("  ")
                index += 2
                in_block = False
            else:
                out.append("\n" if text[index] == "\n" else " ")
                index += 1
        elif text.startswith("--", index):
            end = text.find("\n", index)
            if end < 0:
                out.append(" " * (length - index))
                index = length
            else:
                out.append(" " * (end - index))
                index = end
        elif text.startswith("/*", index):
            out.append("  ")
            index += 2
            in_block = True
        else:
            out.append(text[index])
            index += 1
    return "".join(out)


def expand(argument: str) -> list[str]:
    if os.path.isdir(argument):
        found: list[str] = []
        for root, dirs, files in os.walk(argument):
            dirs[:] = [d for d in dirs if d not in (".git", "target", "node_modules")]
            for name in files:
                if name.endswith(".sql"):
                    found.append(os.path.join(root, name))
        return sorted(found)
    return [argument]


paths: list[str] = []
for argument in sys.argv[1:]:
    paths.extend(expand(argument))

hits: list[tuple[str, int, str, str]] = []
for path in paths:
    try:
        text = open(path, encoding="utf-8").read()
    except (OSError, UnicodeDecodeError):
        continue
    for lineno, line in enumerate(strip_comments(text).splitlines(), 1):
        for name, pattern in FLAGS:
            if pattern.search(line):
                hits.append((path, lineno, name, line.strip()))

for path, lineno, name, line in hits:
    print(f"{path}:{lineno}: {name}: {line}")
sys.exit(1 if hits else 0)
PY
}

# 1. The real tree: every migration and every SQL file under crates/.
if real=$(scan migrations crates); then
  :
else
  printf '%s\n' "$real"
  echo "FAIL: a second vector store exists (extension, column or index) in migrations/ or crates/"
  exit 1
fi

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# 2. A fixture carrying every literal only in comments must pass.
cat > "$tmp/comment_only.sql" <<'SQL'
-- The plan defers pgvector until the S07 eval set proves an FTS baseline.
/* CREATE EXTENSION vector; CREATE TABLE chunk (embedding vector(1536));
   CREATE INDEX chunk_ix ON chunk USING hnsw (embedding vector_cosine_ops); */
CREATE TABLE document (id uuid PRIMARY KEY, title text NOT NULL);
SQL
if scan "$tmp/comment_only.sql" >/dev/null; then
  :
else
  echo "FAIL: the scanner refused a comment-only fixture (prose is not a store)"
  exit 1
fi

# 3. A fixture migration that creates a vector column must fail.
cat > "$tmp/vector_column.sql" <<'SQL'
-- a migration the gate must catch
CREATE TABLE chunk (id uuid PRIMARY KEY, embedding vector(1536));
SQL
if scan "$tmp/vector_column.sql" >/dev/null; then
  echo "FAIL: the scanner missed a vector column"
  exit 1
fi

# 4. A fixture migration that creates an hnsw index must fail.
cat > "$tmp/vector_index.sql" <<'SQL'
CREATE INDEX chunk_embedding_ix ON chunk USING hnsw (embedding vector_cosine_ops);
SQL
if scan "$tmp/vector_index.sql" >/dev/null; then
  echo "FAIL: the scanner missed an hnsw index"
  exit 1
fi

# 5. A fixture migration that installs the extension must fail.
cat > "$tmp/vector_extension.sql" <<'SQL'
CREATE EXTENSION IF NOT EXISTS vector;
SQL
if scan "$tmp/vector_extension.sql" >/dev/null; then
  echo "FAIL: the scanner missed the vector extension"
  exit 1
fi

echo "no_second_vector_store: OK (no vector extension, column or index in migrations/ or crates/; all four fixtures behave)"
