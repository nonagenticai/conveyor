#!/usr/bin/env bash
# The pre-merge validation contract (#1675). Seven scenarios:
#
#   @verify=PRE.1  a body edit triggers a lightweight pr-contract pass without cancelling the
#                  code suite (#3561 supersedes the old "a body edit is not a trigger" rule);
#                  the live PR body is read and its digest printed
#   @verify=PRE.2  the pack job proves the publish commit and the fetch pins one SHA; the dry run
#                  does not read the live record and the publish does (#4451)
#   @verify=PRE.3  DESIGN_PACK_REPORT_ALL=1 reports every failing gate; the default is fail-fast
#   @verify=PRE.4  the walk trigger is main's: manifest/dependency changes still run the suite
#   @verify=PRE.5  design-pack-publish triggers on every input its build reads
#   @verify=PRE.6  publish-data.sh names the publisher dispatch, never a direct push
#   @verify=PRE.7  the walk job's browser install runs on a Playwright-supported image (#2202)
#
# Cheap by design: it reads the workflows and scripts, and executes only run_list from
# design-pack.sh and control_snapshot.py against a stub gh and curl. It runs in the design-pack --data list.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1" >&2; fail=1; }
chk_eq() { if [ "$2" = "$3" ]; then ok "$1"; else bad "$1 (want '$2', got '$3')"; fi; }
chk_has() { if grep -qF -- "$2" "$3"; then ok "$1"; else bad "$1 (absent: '$2' in $3)"; fi; }
chk_absent() { if grep -q -- "$2" "$3"; then bad "$1 (present: '$2' in $3)"; else ok "$1"; fi; }

ci=.github/workflows/ci-public.yml
walk=.github/workflows/walk.yml
publisher=.github/workflows/design-pack-publish.yml
publish_data=docs/design/scripts/publish-data.sh
fetch_pack=scripts/ci/fetch-design-pack.sh

# ── PRE.1 — a body edit is a lightweight trigger that never cancels the suite; the body is
# read live (#3561 supersedes the exclusion contract) ────────────────────────────────────────
types_line=$(sed -n '/^  pull_request:/,/^  merge_group:/p' "$ci" | sed -n 's/^    types: //p')
chk_eq "PRE.1 pull_request types include a body edit" "[opened, synchronize, reopened, edited]" "$types_line"
chk_has "PRE.1 an edited run never cancels the suite" "cancel-in-progress: \${{ github.event_name == 'pull_request' && github.event.action != 'edited' }}" "$ci"
chk_has "PRE.1 an edited run gets its own concurrency group" "github.event.action == 'edited' && github.run_id || 'pr'" "$ci"
chk_has "PRE.1 pr-contract reads the live body" 'gh api "repos/${REPO}/pulls/${PR_NUMBER}" --jq .body' "$ci"
chk_has "PRE.1 the job prints the body digest" 'pr-contract: live body ${body_sha}' "$ci"
chk_absent "PRE.1 the event payload is not the body source" 'github.event.pull_request.body' "$ci"

# ── PRE.2 — the pack job proves the publish commit; the fetch pins one SHA ────────────────────
chk_has "PRE.2 the pack job runs the ref builder" 'build-design-pack-ref.sh' "$ci"
chk_has "PRE.2 the ref builder's SHA is printed" 'publish would commit' "$ci"
chk_has "PRE.2 the dry run writes the control snapshot" 'control_snapshot.py --out docs/design/docs/control.json' "$ci"
# #4451: a slow or absent live site must not reach a pull request's run, and the publish must keep
# its measurement. Both workflows' own commands run here; the stub curl records and answers nothing.
snapshot_commands() { sed -n 's/^ *\(python3 scripts\/ci\/control_snapshot\.py .*\)$/\1/p' "$1"; }
stubs="$(mktemp -d "${TMPDIR:-/tmp}/snapshot-stubs.XXXXXX")"
printf '#!/bin/sh\nexit 1\n' > "$stubs/gh"
printf '#!/bin/sh\necho "$*" >> "%s/curl.log"\nexit 28\n' "$stubs" > "$stubs/curl"
chmod +x "$stubs/gh" "$stubs/curl"
for row in "dry-run|$ci|0|not measured" "publish|$publisher|1|did not answer"; do
  IFS='|' read -r name workflow reads reason <<< "$row"
  command="$(snapshot_commands "$workflow")"
  chk_eq "PRE.2 the $name workflow has one snapshot command" "1" "$(grep -c . <<< "$command" || true)"
  : > "$stubs/curl.log"
  command="${command/docs\/design\/docs\/control.json/$stubs/$name.json}"
  PATH="$stubs:$PATH" bash -c "$command" > /dev/null 2>&1 || bad "PRE.2 the $name snapshot command failed"
  chk_eq "PRE.2 the $name snapshot reads the live record $reads time(s)" "$reads" \
    "$(grep -c 'https://conveyor.nonagentic.ai/' "$stubs/curl.log" || true)"
  chk_eq "PRE.2 the $name agreement is unknown and says why" "True" "$(python3 -I -c '
import json, sys
body = json.load(open(sys.argv[1], encoding="utf-8"))
agreement = body["agreement"]
print(agreement["ok"] is None and sys.argv[2] in agreement["reason"]
      and "record agreement: " + agreement["reason"] in body["errors"])' "$stubs/$name.json" "$reason" 2>&1 | tail -1)"
done
rm -rf "$stubs"
chk_has "PRE.2 the dry run says it pushed nothing" 'nothing pushed' "$ci"
chk_has "PRE.2 the dry run carries a git identity" 'GIT_AUTHOR_NAME: design pack publisher' "$ci"
chk_has "PRE.2 fetch resolves the ref to a commit" 'ref_sha="$(git rev-parse "$ref^{commit}")"' "$fetch_pack"
chk_has "PRE.2 the archive reads the pinned SHA" 'candidates=("$ref_sha")' "$fetch_pack"
chk_has "PRE.2 the fetch log names the full SHA" 'pack from $source ($(git rev-parse "$source^{commit}"))' "$fetch_pack"

# ── PRE.3 — report all, then exit 1; the default stays fail-fast ──────────────────────────────
run_fn="$(mktemp "${TMPDIR:-/tmp}/run-list.XXXXXX")"
trap 'rm -f "$run_fn"' EXIT
sed -n -e '/^timed() {$/,/^}$/p' -e '/^run_list() {$/,/^}$/p' scripts/ci/design-pack.sh > "$run_fn"
if [ ! -s "$run_fn" ]; then
  bad "PRE.3 run_list could not be extracted from design-pack.sh"
else
  set +e
  # The design-pack CI job exports DESIGN_PACK_REPORT_ALL=1 (#1675), so the "default" run
  # must clear it explicitly and prove fail-fast with the variable genuinely unset.
  out_fast=$(env -u DESIGN_PACK_REPORT_ALL bash -c 'source "$1"; run_list test "false one" "false two"' _ "$run_fn" 2>&1); rc_fast=$?
  out_all=$(DESIGN_PACK_REPORT_ALL=1 bash -c 'source "$1"; run_list test "false one" "false two"' _ "$run_fn" 2>&1); rc_all=$?
  set -e
  chk_eq "PRE.3 the default exits 1" "1" "$rc_fast"
  chk_eq "PRE.3 the default stops at the first failure" "1" "$(printf '%s\n' "$out_fast" | grep -cE '^==> [^[]' || true)"
  chk_eq "PRE.3 report-all exits 1" "1" "$rc_all"
  chk_eq "PRE.3 report-all runs both failures" "2" "$(printf '%s\n' "$out_all" | grep -cE '^==> [^[]' || true)"
  if printf '%s\n' "$out_all" | grep -qF -- '— false one' && printf '%s\n' "$out_all" | grep -qF -- '— false two'; then
    ok "PRE.3 report-all names both failures"
  else
    bad "PRE.3 report-all did not name both failures"
  fi
fi

# ── PRE.4 — the walk trigger is main's; proposal D's narrowing was reverted ──────────────────
chk_has "PRE.4 walk classifies Cargo.toml" 'Cargo\.toml$' "$walk"
chk_has "PRE.4 walk classifies Cargo.lock" 'Cargo\.lock$' "$walk"
chk_has "PRE.4 walk classifies Dockerfile" 'Dockerfile$' "$walk"
chk_has "PRE.4 walk sources still classify" 'apps/walk/' "$walk"
chk_has "PRE.4 walk-world sources still classify" 'crates/walk-world/' "$walk"

# ── PRE.5 — the publisher triggers on every input its build reads ─────────────────────────────
# #2028: the hand-typed list drifted — build-design-pack.sh copied a template and read the output
# standard's seed, and neither was listed, so a change to either published no pack. The inputs are
# derived here: every repo-relative path in the commands `--data` runs, every read-position path
# literal in the three shell scripts the publish executes, and control_snapshot.py's sibling
# agreement script and local imports. Each input must match a paths entry; an entry without a
# wildcard must name a file in the tree. `**` spans path segments, `*` does not; matching is
# anchored. Offline and deterministic, like the rest of this file.
#
# @verify=PUBTRIG.1 — every derived input matches a paths entry (the coverage assertion below).
# @verify=PUBTRIG.2 — an uncovered input fails the check and is named.
# @verify=PUBTRIG.3 — the nightly schedule entry is present.
chk_has "PRE.5 the publisher push carries paths" '    paths:' "$publisher"
chk_has "PRE.5 the publisher carries the nightly schedule" 'cron: "17 4 * * *"' "$publisher"
chk_has "PRE.5 the manual dispatch is kept" 'workflow_dispatch:' "$publisher"
chk_has "PRE.5 the one writer still leases" '--force-with-lease' "$publisher"

if pre5_out="$(python3 -I - "$publisher" <<'PY'
import io
import re
import subprocess
import sys
import tokenize
from pathlib import Path

WORKFLOW = Path(sys.argv[1])
PREFIXES = ("scripts", "docs", "seed", "governance", "crates", "apps", "migrations")
PATH_TOKEN = re.compile(
    r"(?<![A-Za-z0-9_./%-])((?:" + "|".join(PREFIXES) + r")/[A-Za-z0-9_./-]*)"
)
MIN_INPUTS = 40  # a derivation that loses its sources must not pass vacuously
CANARIES = (
    "scripts/build-coverage.py",             # the --data command list
    "seed/output-standard.json",             # a build-design-pack.sh heredoc literal
    "scripts/ci/check-record-agreement.sh",  # control_snapshot.py's sibling script
    "scripts/ci/wip.py",                     # control_snapshot.py's local import
)


def normalise(token):
    return token.rstrip("/.,;:")


def output_spans(text):
    """The argument spans the build writes: --out targets, cp destinations, mkdir/rm targets."""
    spans = []
    for match in re.finditer(r"--out[=\s]+\"?([^\s\"']+)", text):
        spans.append(match.span(1))
    for match in re.finditer(r"\bcp\s+(?:-[A-Za-z]+\s+)*(\S+)\s+(\S+)", text):
        spans.append(match.span(2))
    for match in re.finditer(r"\bmkdir\s+-p\s+([^;\n]+)", text):
        base = match.start(1)
        for arg in re.finditer(r"\S+", match.group(1)):
            spans.append((base + arg.start(), base + arg.end()))
    for match in re.finditer(r"\brm\s+-[rf]+\s+(\S+)", text):
        spans.append(match.span(1))
    return spans


def inputs_in(text):
    """Every repo-relative path in a read position; a token only ever written is not an input."""
    spans = output_spans(text)
    found = set()
    for match in PATH_TOKEN.finditer(text):
        if any(start <= match.start() and match.end() <= end for start, end in spans):
            continue
        token = normalise(match.group(1))
        if token:
            found.add(token)
    return found


def shell_without_comments(text):
    return "\n".join(line for line in text.splitlines() if not line.lstrip().startswith("#"))


def python_without_comments(text):
    pieces = []
    for token in tokenize.generate_tokens(io.StringIO(text).readline):
        if token.type == tokenize.COMMENT:
            continue
        pieces.append("\n" if token.type in (tokenize.NL, tokenize.NEWLINE) else token.string + " ")
    return "".join(pieces)


def workflow_paths(path):
    entries, in_paths = [], False
    for line in path.read_text(encoding="utf-8").splitlines():
        if re.fullmatch(r"\s{4}paths:\s*", line):
            in_paths = True
            continue
        if not in_paths or not line.strip():
            continue
        if not line.startswith("      "):
            break
        match = re.fullmatch(r"\s{6}-\s+[\"']?([^\"']+?)[\"']?\s*", line)
        if match:
            entries.append(match.group(1))
    return entries


def glob_regex(entry):
    pattern, index = [], 0
    while index < len(entry):
        char = entry[index]
        if char == "*":
            if entry.startswith("**", index):
                pattern.append(".*")
                index += 2
                continue
            pattern.append("[^/]*")
            index += 1
            continue
        if char == "?":
            pattern.append("[^/]")
            index += 1
            continue
        pattern.append(re.escape(char))
        index += 1
    return re.compile("^" + "".join(pattern) + "$")


inputs = set()
listing = subprocess.run(
    ["bash", "scripts/ci/design-pack.sh", "--list", "--data"],
    capture_output=True, text=True, check=False,
)
if listing.returncode != 0:
    sys.exit(f"design-pack.sh --list --data failed (exit {listing.returncode})")
inputs |= inputs_in(listing.stdout)

for script in (
    "scripts/ci/build-design-pack.sh",
    "scripts/ci/fetch-design-pack.sh",
    "scripts/ci/build-design-pack-ref.sh",
):
    inputs |= inputs_in(shell_without_comments(Path(script).read_text(encoding="utf-8")))

snapshot = python_without_comments(
    Path("scripts/ci/control_snapshot.py").read_text(encoding="utf-8")
)
inputs |= inputs_in(snapshot)
for match in re.finditer(
    r"Path\s*\(\s*__file__\s*\)\s*\.\s*resolve\s*\(\s*\)\s*\.\s*parent\s*/\s*[\"']([^\"']+)[\"']",
    snapshot,
):
    inputs.add("scripts/ci/" + match.group(1))
for match in re.finditer(r"^(?:import|from)\s+([A-Za-z_][A-Za-z0-9_]*)", snapshot, re.MULTILINE):
    sibling = Path("scripts/ci") / (match.group(1) + ".py")
    if sibling.is_file():
        inputs.add(sibling.as_posix())

problems = []
if len(inputs) < MIN_INPUTS:
    problems.append(f"the derivation found only {len(inputs)} inputs (expected at least {MIN_INPUTS})")
for canary in CANARIES:
    if canary not in inputs:
        problems.append(f"the derivation lost its canary {canary}")

entries = workflow_paths(WORKFLOW)
if not entries:
    problems.append(f"no paths: entries parsed from {WORKFLOW}")
patterns = [glob_regex(entry) for entry in entries]

tracked = subprocess.run(["git", "ls-files", "-z"], capture_output=True, text=True, check=False)
if tracked.returncode != 0:
    problems.append(f"git ls-files failed (exit {tracked.returncode})")
tree = set(tracked.stdout.split("\0"))
for entry in entries:
    if "*" not in entry and "?" not in entry and entry not in tree:
        problems.append(f"paths entry names no file in the tree: {entry}")

for name in sorted(inputs):
    # A directory input is covered when the filter covers the files under it.
    if not any(pattern.match(name) or pattern.match(name + "/_probe") for pattern in patterns):
        problems.append(f"uncovered input: {name}")

if problems:
    print("\n".join(problems))
    sys.exit(1)
print(f"{len(inputs)} inputs covered by {len(entries)} paths entries")
PY
)"; then
  ok "PRE.5 the paths filter covers every derived input ($pre5_out)"
else
  while IFS= read -r line; do
    [ -n "$line" ] && bad "PRE.5 $line"
  done <<< "$pre5_out"
  [ -n "$pre5_out" ] || bad "PRE.5 the input derivation failed"
fi

# ── PRE.6 — publish-data.sh names the dispatch, never a direct push ───────────────────────────
chk_absent "PRE.6 no direct ref push is printed" 'git push --force' "$publish_data"
chk_absent "PRE.6 the working-tree ref build is gone" 'build-design-pack-ref.sh' "$publish_data"
chk_absent "PRE.6 the lease read is gone" 'lease_base' "$publish_data"
chk_has "PRE.6 the sanctioned dispatch is printed" 'gh workflow run design-pack-publish.yml -R nonagenticai/conveyor --ref main' "$publish_data"

# ── PRE.7 — the walk job's browser install runs on a Playwright-supported image (#2202) ────────
# ubuntu-latest moved to ubuntu-26.04, whose archive intermittently omits the font/xfont packages
# `npx playwright install --with-deps chromium` needs, so the install exits 100 and the required
# walk-gate fails a walk PR (measured 2026-12-10: runs 48652149458, 48652127148). The walk job
# pins ubuntu-24.04 and keeps --with-deps, so the suite's font coverage is unchanged. The two
# tags bind the issue's WALKAPT scenarios to this regression guard.
#   @verify=WALKAPT.1  the walk job runs on ubuntu-24.04 and still installs --with-deps chromium
#   @verify=WALKAPT.2  the walk job is not on ubuntu-latest (the pin is what the gate reads)
walk_job="$(mktemp "${TMPDIR:-/tmp}/walk-job.XXXXXX")"
trap 'rm -f "$run_fn" "$walk_job"' EXIT
awk '/^  walk-gate:[[:space:]]*$/{f=1; next} f && /^  [A-Za-z0-9_-]+:[[:space:]]*$/{exit} f' "$walk" > "$walk_job"
chk_has "PRE.7 the walk job pins a supported image" 'runs-on: ubuntu-24.04' "$walk_job"
chk_has "PRE.7 the walk job keeps font coverage (--with-deps)" 'npx playwright install --with-deps chromium' "$walk_job"
chk_absent "PRE.7 the walk job is not on ubuntu-latest" 'runs-on: ubuntu-latest' "$walk_job"

if [ "$fail" -ne 0 ]; then
  echo "pre_merge_validation: FAILED" >&2
  exit 1
fi
echo "pre_merge_validation: OK (PRE.1-PRE.7)"
