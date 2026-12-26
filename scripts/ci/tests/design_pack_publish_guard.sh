#!/usr/bin/env bash
# Guard fixture for .github/workflows/design-pack-publish.yml (#2636).
#
#   @verify=CI-HK.3 the publish job runs only for refs/heads/main on push, workflow_dispatch and
#             schedule; a branch workflow_dispatch (run 49321056864) cannot move design-pack-live
#   @verify=CIHIST.1.1 the publish job's checkout keeps full history (fetch-depth: 0) for DBT.2
#   @verify=CIHIST.1.2 a shallow publisher checkout (fetch-depth: 2) is refused
#   @verify=retiredguard.1 the DBT.2 scripts scan finds no retired R-16 seed-script reference
#   @verify=retiredguard.2 the PU3.4 scripts scan finds no retired-generator literal
#   @verify=retiredguard.3 the workflow guard checks (CI-HK.3, CIHIST.1.1, CIHIST.1.2) pass
#   @verify=retiredguard.4 no file under scripts/ outside the scanner harnesses names the token
#
# Evaluates the publish job's `if:` expression with a tiny boolean parser over recorded contexts,
# so a mutation control that restores the permissive branch-dispatch condition is actually
# refused rather than grepped. Runs offline in seconds.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

workflow=.github/workflows/design-pack-publish.yml
tmpd=$(mktemp -d)
trap 'rm -rf "$tmpd"' EXIT
fail=0
ok() { echo "ok: CI-HK.3 $1"; }
bad() { echo "FAIL: CI-HK.3 $1"; fail=1; }

check_file() { # <workflow-path> -> exit 0 when the guard admits main and refuses every other ref
  python3 - "$1" <<'PY'
import re
import sys
from pathlib import Path

path = Path(sys.argv[1])
lines = path.read_text(encoding="utf-8").splitlines()


def publish_job_if(lines: list[str]) -> str | None:
    start = None
    for i, line in enumerate(lines):
        if re.match(r"^  design-pack-publish:\s*$", line):
            start = i + 1
            break
    if start is None:
        return None
    block: list[str] = []
    for line in lines[start:]:
        if re.match(r"^  [A-Za-z0-9_-]+:\s*$", line):
            break
        block.append(line)
    for line in block:
        m = re.match(r"^    if:\s*(.*?)\s*$", line)
        if m:
            return m.group(1)
    return None


TOKEN = re.compile(r"\s*(&&|\|\||==|!=|!|\(|\)|'[^']*'|\"[^\"]*\"|[A-Za-z_][A-Za-z0-9_.-]*)")


def tokenize(text: str) -> list[str]:
    tokens: list[str] = []
    pos = 0
    while pos < len(text):
        m = TOKEN.match(text, pos)
        if not m:
            raise ValueError(f"unsupported token near {text[pos:]!r}")
        tokens.append(m.group(1))
        pos = m.end()
    return tokens


class Parser:
    def __init__(self, tokens: list[str], ctx: dict[str, object]) -> None:
        self.tokens = tokens
        self.pos = 0
        self.ctx = ctx

    def peek(self) -> str | None:
        return self.tokens[self.pos] if self.pos < len(self.tokens) else None

    def take(self) -> str:
        tok = self.peek()
        if tok is None:
            raise ValueError("unexpected end of expression")
        self.pos += 1
        return tok

    def parse(self) -> object:
        value = self.or_expr()
        if self.peek() is not None:
            raise ValueError(f"unexpected trailing token {self.peek()!r}")
        return value

    def or_expr(self) -> object:
        left = self.and_expr()
        while self.peek() == "||":
            self.take()
            right = self.and_expr()
            left = bool(left) or bool(right)
        return left

    def and_expr(self) -> object:
        left = self.not_expr()
        while self.peek() == "&&":
            self.take()
            right = self.not_expr()
            left = bool(left) and bool(right)
        return left

    def not_expr(self) -> object:
        if self.peek() == "!":
            self.take()
            return not bool(self.not_expr())
        return self.compare()

    def compare(self) -> object:
        left = self.primary()
        tok = self.peek()
        if tok in ("==", "!="):
            self.take()
            right = self.primary()
            return (left == right) if tok == "==" else (left != right)
        return left

    def primary(self) -> object:
        tok = self.take()
        if tok == "(":
            value = self.or_expr()
            if self.take() != ")":
                raise ValueError("missing closing parenthesis")
            return value
        if tok.startswith("'") and tok.endswith("'"):
            return tok[1:-1]
        if tok.startswith('"') and tok.endswith('"'):
            return tok[1:-1]
        if tok in self.ctx:
            return self.ctx[tok]
        if tok == "true":
            return True
        if tok == "false":
            return False
        raise ValueError(f"unknown identifier {tok!r}")


def evaluate(expr: str, event: str, ref: str, private: bool) -> bool:
    text = expr.strip()
    if text.startswith("${{") and text.endswith("}}"):
        text = text[3:-2].strip()
    ctx = {
        "github.event.repository.private": private,
        "github.ref": ref,
        "github.event_name": event,
    }
    return bool(Parser(tokenize(text), ctx).parse())


expr = publish_job_if(lines)
if expr is None:
    print("design-pack-publish job carries no if: guard", file=sys.stderr)
    sys.exit(1)

cases = [
    ("main push runs", "push", "refs/heads/main", False, True),
    ("main workflow_dispatch runs", "workflow_dispatch", "refs/heads/main", False, True),
    ("main schedule runs", "schedule", "refs/heads/main", False, True),
    ("branch workflow_dispatch refused", "workflow_dispatch", "refs/heads/issue/2414-reauthor-population", False, False),
    ("branch push refused", "push", "refs/heads/issue/2636-ci-housekeeping", False, False),
    ("branch schedule refused", "schedule", "refs/heads/issue/2636-ci-housekeeping", False, False),
    ("private repository refused", "pull_request", "refs/heads/main", True, False),
]
for label, event, ref, private, expected in cases:
    try:
        got = evaluate(expr, event, ref, private)
    except ValueError as exc:
        print(f"{label}: cannot evaluate {expr!r}: {exc}", file=sys.stderr)
        sys.exit(1)
    if got is not expected:
        print(f"{label}: guard evaluated to {got}, expected {expected} ({expr})", file=sys.stderr)
        sys.exit(1)
    print(label)
PY
}

if check_file "$workflow" >"$tmpd/cases.out" 2>"$tmpd/cases.err"; then
  while IFS= read -r line; do ok "$line"; done <"$tmpd/cases.out"
else
  bad "publish guard: $(tr '\n' ' ' <"$tmpd/cases.err")"
fi

mutate_if() { # <out-path> <mode>
  python3 - "$workflow" "$1" "$2" <<'PY'
import re
import sys
from pathlib import Path

src = Path(sys.argv[1]).read_text(encoding="utf-8").splitlines()
out = Path(sys.argv[2])
mode = sys.argv[3]
lines: list[str] = []
in_publish = False
replaced = False
for line in src:
    if re.match(r"^  design-pack-publish:\s*$", line):
        in_publish = True
        lines.append(line)
        continue
    if in_publish and re.match(r"^  [A-Za-z0-9_-]+:\s*$", line):
        in_publish = False
    if in_publish and re.match(r"^    if:\s*", line):
        replaced = True
        if mode == "permissive":
            lines.append("    if: ${{ !github.event.repository.private && (github.event_name != 'push' || github.ref == 'refs/heads/main') }}")
        elif mode == "missing":
            pass
        elif mode == "private-ignored":
            lines.append("    if: ${{ github.ref == 'refs/heads/main' }}")
        else:
            raise SystemExit(f"unknown mutation mode {mode}")
        continue
    lines.append(line)
if not replaced and mode != "missing":
    raise SystemExit("publish if: not found for mutation")
out.write_text("\n".join(lines) + "\n", encoding="utf-8")
PY
}

for mode in permissive missing private-ignored; do
  mutant="$tmpd/mutant-$mode.yml"
  mutate_if "$mutant" "$mode"
  if check_file "$mutant" >/dev/null 2>&1; then
    bad "mutation control ($mode) was not refused"
  else
    ok "mutation control ($mode) refused"
  fi
done

# #3646: the publish job's checkout keeps full history. db_not_seed_refactor.sh DBT.2 runs
# `git log --diff-filter=D --` over the retired R-16 seed script and asserts the deletion commit
# 5a7d02ddd5 exists; a fetch-depth: 2 clone lacks it and redded design-pack-publish on main
# (run 51713154865, 2026-12-25).
check_history() { # <workflow-path> -> exit 0 when the publish job's checkout has fetch-depth: 0
  python3 - "$1" <<'PY'
import re
import sys
from pathlib import Path

path = Path(sys.argv[1])
lines = path.read_text(encoding="utf-8").splitlines()
start = None
for i, line in enumerate(lines):
    if re.match(r"^  design-pack-publish:\s*$", line):
        start = i + 1
        break
if start is None:
    print("design-pack-publish job is missing", file=sys.stderr)
    sys.exit(1)
job: list[str] = []
for line in lines[start:]:
    if re.match(r"^  [A-Za-z0-9_-]+:\s*$", line):
        break
    job.append(line)

depth = None
in_checkout = False
for line in job:
    if re.match(r"^\s*- (uses|name):", line):
        in_checkout = bool(re.search(r"uses:\s*actions/checkout@", line))
        continue
    if in_checkout:
        m = re.match(r"^\s*fetch-depth:\s*(\S+)\s*$", line)
        if m:
            depth = m.group(1)
            break
if depth != "0":
    print(
        f"the publish job's checkout fetch-depth is {depth!r}, not '0' (full history); "
        "DBT.2 cannot resolve the retired R-16 seed script deletion commit in a shallow clone",
        file=sys.stderr,
    )
    sys.exit(1)
PY
}

if check_history "$workflow" >/dev/null 2>"$tmpd/hist.err"; then
  echo "ok: CIHIST.1.1 the publish job's checkout keeps full history (fetch-depth: 0)"
else
  echo "FAIL: CIHIST.1.1 $(tr '\n' ' ' <"$tmpd/hist.err")"
  fail=1
fi

python3 - "$workflow" "$tmpd/mutant-shallow.yml" <<'PY'
import re
import sys
from pathlib import Path

src = Path(sys.argv[1]).read_text(encoding="utf-8")
out = src.replace("fetch-depth: 0", "fetch-depth: 2", 1)
if out == src:
    raise SystemExit("mutation anchor fetch-depth: 0 not found")
Path(sys.argv[2]).write_text(out, encoding="utf-8")
PY
if check_history "$tmpd/mutant-shallow.yml" >/dev/null 2>&1; then
  echo "FAIL: CIHIST.1.2 mutation control (shallow fetch-depth: 2) was not refused"
  fail=1
else
  echo "ok: CIHIST.1.2 mutation control (shallow fetch-depth: 2) refused"
fi

# #3761: the retired R-16 seed script must not be named again under scripts/ — its literal in a
# comment or message reds design-data in every merge_group (db_not_seed_refactor.sh DBT.2
# scan_script_refs; arch_principles_derivation.sh PU3.4 scripts scan). The literal is assembled
# from pieces so this fixture itself stays clean.
check_retired_name() { # <dbt2|pu34|outside> -> exit 0 when clean, prints offenders to stderr
  python3 - "$1" <<'PY'
import sys
from pathlib import Path

mode = sys.argv[1]
needle = "build-" + "programme-seed"
root = Path.cwd()
base = root / "scripts"
scanner = (base / "ci/tests/db_not_seed_refactor.sh").resolve()
arch = (base / "ci/tests/arch_principles_derivation.sh").resolve()
offenders = []
for path in sorted(base.rglob("*")):
    if not path.is_file():
        continue
    resolved = path.resolve()
    if resolved == scanner:
        continue
    if mode == "pu34" and path.suffix not in {".sh", ".py"}:
        continue
    if mode == "outside" and resolved == arch:
        continue
    try:
        text = path.read_text(encoding="utf-8", errors="ignore")
    except OSError:
        continue
    if needle in text:
        offenders.append(str(path.relative_to(root)))
if offenders:
    print("; ".join(offenders), file=sys.stderr)
    sys.exit(1)
PY
}

for mode in dbt2 pu34 outside; do
  if check_retired_name "$mode" 2>"$tmpd/$mode.err"; then
    case "$mode" in
      dbt2)
        echo "ok: retiredguard.1 scripts/ carries no retired R-16 seed-script reference (DBT.2 scan_script_refs predicate)"
        ;;
      pu34)
        echo "ok: retiredguard.2 scripts/**/*.sh|*.py carries no retired-generator literal (PU3.4 scan predicate)"
        ;;
      outside)
        echo "ok: retiredguard.4 no file under scripts/ outside the two scanner harnesses names the retired R-16 seed script"
        ;;
    esac
  else
    case "$mode" in
      dbt2) echo "FAIL: retiredguard.1 $(tr '\n' ' ' <"$tmpd/$mode.err")" ;;
      pu34) echo "FAIL: retiredguard.2 $(tr '\n' ' ' <"$tmpd/$mode.err")" ;;
      outside) echo "FAIL: retiredguard.4 $(tr '\n' ' ' <"$tmpd/$mode.err")" ;;
    esac
    fail=1
  fi
done

if [ "$fail" -ne 0 ]; then
  echo "FAIL: retiredguard.3 design_pack_publish_guard checks failed"
  echo "design_pack_publish_guard: FAILED"
  exit 1
fi
echo "ok: retiredguard.3 CI-HK.3, CIHIST.1.1 and CIHIST.1.2 workflow guard checks passed"
echo "design_pack_publish_guard: OK"
