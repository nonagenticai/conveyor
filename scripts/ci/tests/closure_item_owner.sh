#!/usr/bin/env bash
# closure_item_owner.sh — every open closure-review item has an OPEN owner (#3042).
#
#   bash scripts/ci/tests/closure_item_owner.sh
#   bash scripts/ci/tests/closure_item_owner.sh CLO.1
#   bash scripts/ci/tests/closure_item_owner.sh CLO.2
#   bash scripts/ci/tests/closure_item_owner.sh CLO.3
#   bash scripts/ci/tests/closure_item_owner.sh CLOWN.REMAINDER.1
#   bash scripts/ci/tests/closure_item_owner.sh CLOWN.REMAINDER.2
#
# #3042: a closure-review item pointed at a CLOSED issue has no route to delivery. The carrier
# ledger (`docs/evidence/closure-open-items.json`) is checked against the offline issue registry
# first and the offline owners supplement
# (`docs/evidence/closure-open-owners.json`, for owner units newer than the registry snapshot)
# second: every `issue:<n>` carrier must resolve OPEN; 12 of the 16 distinct P1 items are carried by
# four distinct OPEN unit issues and the four T9 items are recorded as delivered (#3067), so T9 no
# longer counts as a fifth owner; and the server-side close gate's delivery path is witnessed
# statically in the Rust close test (the compile verdict is preflight). A carrier CLOSED in the
# registry or absent from both sources is refused.
#
# @verify=CLO.1 — no open item is carried by a closed issue: the ledger check exits 0 on the real
#                 ledger + registry, every issue:<n> carrier resolves OPEN, and a temp ledger
#                 carrying a CLOSED issue is refused (exit 1), naming it.
# @verify=CLO.2 — each open P1 grouping is owned: 9 legacy exact (P1) item texts resolve to three
#                 distinct OPEN unit issues, none to a closed carrier; the T4 superseding review
#                 leaves no open item; the conformance closure-debt P1 items carry explicit
#                 historical dispositions; the four T9 P1 items (and the two P2 ones) carry a
#                 delivered record (#3067) that names its commit and an existing test function;
#                 a record without a commit, without a test, or naming an absent test or commit
#                 is refused.
# @verify=CLO.3 — the closure gate gets past the open-items assertion: a new Rust test in
#                 crates/actions/tests/programme_close.rs proves the refusal then the clean
#                 close, and assert_project_can_close calls the open-items assertion.
# @verify=CLOWN.REMAINDER.1 (#3069) — every remaining closure-review item's issue carrier resolves
#                 OPEN in the registry/owners supplement; the catch-all unit #3069 is OPEN and
#                 carries the remaining reviews (#3069), so no item points at a closed carrier.
# @verify=CLOWN.REMAINDER.2 (#3069) — the S03 P1 item v1-s03-1 is carried by OPEN #3069, not its
#                 former closed carrier #2091, in the S03 review generation that records it.
set -uo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$root"
# #3332: exempt the automated issue-registry refresh PR (head ref automation/issue-registry-*).
# Its refreshed registry snapshot is not closure evidence; closure checks run everywhere else.
if bash "$root/scripts/ci/registry-pr-exempt.sh"; then
  echo "closure_item_owner: exempt automation/issue-registry-* registry refresh PR (#3332)"
  exit 0
fi

ledger="docs/evidence/closure-open-items.json"
registry=""
owners="docs/evidence/closure-open-owners.json"
close_test="crates/actions/tests/programme_close.rs"
programme="crates/actions/src/programme.rs"

want="${1:-all}"
case "$want" in
  all|CLO.1|CLO.2|CLO.3|CLOWN.REMAINDER.1|CLOWN.REMAINDER.2) ;;
  *)
    echo "usage: bash scripts/ci/tests/closure_item_owner.sh [CLO.1|CLO.2|CLO.3|CLOWN.REMAINDER.1|CLOWN.REMAINDER.2]" >&2
    exit 2
    ;;
esac

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1" >&2; fail=1; }

clo1() {
  local tmp rc out info review closed
  if [ ! -s "$ledger" ]; then
    bad "CLO.1 the carrier ledger $ledger is missing or empty"
    return
  fi
  if [ ! -s "$owners" ]; then
    bad "CLO.1 the owners supplement $owners is missing or empty"
    return
  fi

  rc=0
  out="$(python3 -I scripts/closure-open-items.py --check 2>&1)" || rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "CLO.1 closure-open-items.py --check exited $rc"
    printf '%s\n' "$out" >&2
    return
  fi

  # Independent assertion: do not trust the generator's own state reading; resolve every
  # issue:<n> carrier against the raw registry first and the owners supplement second.
  if ! python3 -I - "$ledger" "$registry" "$owners" <<'PY'
import json
import os
import sys

ledger = json.load(open(sys.argv[1], encoding="utf-8"))
registry = json.load(open(sys.argv[2], encoding="utf-8")) if os.path.exists(sys.argv[2]) else {"issues": []}
owners = json.load(open(sys.argv[3], encoding="utf-8"))
registry_states = {row["number"]: row.get("state") for row in registry["issues"]}
owner_states = {row["number"]: row.get("state") for row in owners["issues"]}

def resolve(number):
    if number in registry_states:
        return registry_states[number], "registry"
    if number in owner_states:
        return owner_states[number], "owners supplement"
    return None, None

problems = []
carriers = set()
for row in ledger.get("reviews", []):
    for item in row.get("items", []):
        carrier = item.get("carrier", "")
        if isinstance(carrier, str) and carrier.startswith("issue:"):
            number = int(carrier.split(":", 1)[1])
            carriers.add(number)
            state, source = resolve(number)
            if state is None:
                problems.append(
                    f"{row['review']} :: {carrier} absent from registry and owners supplement"
                )
            elif str(state).strip().upper() != "OPEN":
                problems.append(
                    f"{row['review']} :: {carrier} is {state} in the {source}, not OPEN"
                )
if not carriers:
    problems.append("the ledger carries no issue:<n> carrier; the check would be vacuous")
if problems:
    print("\n".join(problems[:20]))
    raise SystemExit(1)
print(f"{len(carriers)} distinct issue carrier(s) all resolve OPEN")
PY
  then
    bad "CLO.1 an issue:<n> carrier in the ledger does not resolve OPEN in the registry or owners supplement"
    return
  fi

  # Negative fixture: a temp ledger whose first issue carrier is re-pointed at a CLOSED issue
  # must make --check exit 1 and name that carrier.
  tmp="$(mktemp -d "${TMPDIR:-/tmp}/closure-owner-clo1.XXXXXX")"
  reg_eff="$tmp/effective-registry.json"
  if [ -s "$registry" ]; then cp "$registry" "$reg_eff"; else printf '{"issues":[]}\n' > "$reg_eff"; fi
  if ! python3 -I - "$ledger" "$reg_eff" "$tmp/closed.json" "$tmp/info" <<'PY'
import json
import sys

seed = json.load(open(sys.argv[1], encoding="utf-8"))
registry = json.load(open(sys.argv[2], encoding="utf-8"))
closed = next(
    (row["number"] for row in registry["issues"]
     if str(row.get("state") or "").strip().upper() != "OPEN"),
    None,
)
if closed is None:
    closed = 999999
    registry["issues"].append({"number": closed, "state": "CLOSED"})
    with open(sys.argv[2], "w", encoding="utf-8") as handle:
        json.dump(registry, handle)
entry = next(
    (item, row["review"])
    for row in seed["reviews"]
    for item in row["items"]
    if isinstance(item.get("carrier"), str) and item["carrier"].startswith("issue:")
)
item, review = entry
item["carrier"] = f"issue:{closed}"
with open(sys.argv[3], "w", encoding="utf-8") as handle:
    json.dump(seed, handle)
with open(sys.argv[4], "w", encoding="utf-8") as handle:
    handle.write(f"{review}\nissue:{closed}\n")
PY
  then
    rm -rf "$tmp"
    bad "CLO.1 could not build the CLOSED-carrier negative fixture"
    return
  fi
  review="$(sed -n 1p "$tmp/info")"
  closed="$(sed -n 2p "$tmp/info")"
  rc=0
  out="$(python3 -I scripts/closure-open-items.py --check \
    --seed "$tmp/closed.json" --outputs "$tmp/no-outputs" \
    --registry "$reg_eff" --owners "$owners" 2>&1)" || rc=$?
  rm -rf "$tmp"
  if [ "$rc" -ne 1 ]; then
    bad "CLO.1 a temp ledger with the CLOSED carrier $closed exited $rc, not 1"
  elif ! grep -qF "$closed" <<<"$out" || ! grep -qF "$review" <<<"$out"; then
    bad "CLO.1 the CLOSED-carrier refusal did not name $review and $closed"
    printf '%s\n' "$out" >&2
  else
    ok "CLO.1 every issue carrier resolves OPEN (the ledger check exits 0) and a CLOSED carrier $closed is refused"
  fi
}

clo2() {
  # 12 of the 16 exact `(P1)` item texts must each be carried by one of 4 distinct OPEN unit issues
  # in the registry (or the owners supplement for units newer than the registry snapshot), and none
  # by a closed carrier. The T9 items are delivered: each must carry a `historical:` record that
  # names the commit and the test. `clo2_check LEDGER` is the check; the mutated ledgers below
  # prove that it refuses an incomplete record.
  clo2_check() {
    python3 -I - "$1" "$registry" "$owners" <<'PY'
import json
import os
import re
import subprocess
import sys

ledger = json.load(open(sys.argv[1], encoding="utf-8"))
registry = json.load(open(sys.argv[2], encoding="utf-8")) if os.path.exists(sys.argv[2]) else {"issues": []}
owners = json.load(open(sys.argv[3], encoding="utf-8"))
rows = {row["number"]: row for row in registry["issues"]}
for row in owners["issues"]:
    rows.setdefault(row["number"], row)

def labels_of(row):
    names = set()
    for label in row.get("labels", []) or []:
        if isinstance(label, str):
            names.add(label)
        elif isinstance(label, dict) and label.get("name"):
            names.add(label["name"])
    return names

groups = {
    "T10": ["v1-p83-1", "v1-p83-2", "v1-p83-3", "v1-p83-4", "v1-p83-5"],
    "T2": ["v1-t2-3", "v1-t2-6"],
    "S07": ["Artefact standard (P1)", "Lessons (P1)"],
}
resolved_t4 = ["v1-p6-2", "v1-p6-4", "v1-p6-5"]
delivered = ["v1-p81-4", "v1-p81-5", "v1-w2a-3", "v1-w2a-4", "v1-p81-6", "v1-w2a-6"]
record = re.compile(
    r"historical:(?P<item>\S+) is delivered by commit (?P<commit>[0-9a-f]{7,40}) "
    r"and tested by (?P<path>crates/\S+\.rs)::(?P<test>\w+)(?!\w)"
)

def record_problem(token, carrier):
    match = record.match(carrier) if isinstance(carrier, str) else None
    if match is None or match["item"] != token:
        return "is not a delivered record with a commit and a test"
    found = subprocess.run(
        ["git", "cat-file", "-e", match["commit"] + "^{commit}"], capture_output=True
    )
    if found.returncode != 0:
        return f"names commit {match['commit']}, which is not in this repository"
    if not os.path.exists(match["path"]):
        return f"names {match['path']}, which does not exist"
    source = open(match["path"], encoding="utf-8").read()
    if not re.search(
        r"#\[(?:tokio::)?test\b[^\n]*\]\n(?:async )?fn " + re.escape(match["test"]) + r"\(", source
    ):
        return f"names {match['test']}, which is no test in {match['path']}"
    return None

texts = {}
p1_texts = {}
strict_texts = {}
for row in ledger.get("reviews", []):
    for item in row.get("items", []):
        text = item.get("text", "")
        texts.setdefault(text, set()).add(item.get("carrier"))
        if "(P1)" in text:
            p1_texts.setdefault(text, set()).add(item.get("carrier"))
        if "(P1," in text:
            strict_texts.setdefault(text, set()).add(item.get("carrier"))
problems = []

closed_numbers = {
    number for number, row in rows.items()
    if str(row.get("state") or "").strip().upper() != "OPEN"
}

def carrier_unit(text, carrier):
    if not isinstance(carrier, str) or not carrier.startswith("issue:"):
        problems.append(f"{text[:40]!r}: carrier {carrier!r} is not issue:<n>")
        return None
    number = int(carrier.split(":", 1)[1])
    row = rows.get(number)
    if row is None:
        problems.append(
            f"#{number} ({text[:40]!r}) is absent from the registry and owners supplement"
        )
        return None
    if str(row.get("state") or "").strip().upper() != "OPEN":
        problems.append(f"#{number} ({text[:40]!r}) is {row.get('state')}, not OPEN")
        return None
    if "unit" not in labels_of(row):
        problems.append(f"#{number} ({text[:40]!r}) is not a unit issue")
        return None
    if number in closed_numbers:
        problems.append(f"#{number} is a closed carrier")
    return number

group_numbers = {}
legacy_p1 = set()
for group, tokens in groups.items():
    matched = [t for t in p1_texts if any(tok in t for tok in tokens)]
    legacy_p1.update(matched)
    if len(matched) != len(tokens):
        problems.append(f"{group}: expected {len(tokens)} item(s), matched {len(matched)}")
    numbers = set()
    for text in matched:
        for carrier in p1_texts[text]:
            number = carrier_unit(text, carrier)
            if number is not None:
                numbers.add(number)
    if len(numbers) != 1:
        problems.append(f"{group}: expected one open unit carrier, got {sorted(numbers)}")
    else:
        group_numbers[group] = next(iter(numbers))
# The T4 superseding closure review (2026-12-29) records its three former P1 items as discharged
# on current evidence; no open item remains for this bundle.
t4_open = [t for t in p1_texts if any(tok in t for tok in resolved_t4)]
if t4_open:
    problems.append(f"T4: expected the superseding review to leave no open item, matched {len(t4_open)}")
for token in delivered:
    carriers = [c for text, found in texts.items() if text.startswith(token + " ") for c in found]
    if not carriers:
        problems.append(f"{token}: no item names it")
    for carrier in carriers:
        problem = record_problem(token, carrier)
        if problem:
            problems.append(f"{token}: carrier {str(carrier)[:80]!r} {problem}")
    legacy_p1.update(text for text in texts if text.startswith(token + " ") and "(P1)" in text)
if len(set(group_numbers.values())) != len(groups):
    problems.append(
        f"expected {len(groups)} distinct OPEN unit carriers, got {sorted(set(group_numbers.values()))}"
    )

# The conformance closure-debt reviews added on the 2026-12-29/30 live record list the audit gaps
# and standards findings carried by the rework register and standards findings ledger; their P1
# items are historical dispositions, not open issue carriers.
other_p1 = set(p1_texts) - legacy_p1
if not other_p1:
    problems.append("expected the conformance closure-debt P1 items in the live record")
for text in sorted(other_p1):
    for carrier in p1_texts[text]:
        if not (isinstance(carrier, str) and carrier.startswith("historical:") and len(carrier) > len("historical:")):
            problems.append(
                f"{text[:40]!r}: carrier {str(carrier)[:80]!r} is not a historical disposition"
            )

# The strict `(P1,` package item v1-s03-1 is owned by the catch-all open unit #3069; the other
# strict `(P1,` items are the conformance closure-debt historical dispositions.
s03_texts = {text: carriers for text, carriers in strict_texts.items() if "v1-s03-1" in text}
if len(s03_texts) != 1:
    problems.append(f"expected 1 distinct strict (P1,) package item v1-s03-1, found {len(s03_texts)}")
for text, carriers in s03_texts.items():
    for carrier in carriers:
        number = carrier_unit(text, carrier)
        if number is not None and number in set(group_numbers.values()):
            problems.append(
                f"strict (P1,) item carried by a P1 group unit #{number}, not the catch-all"
            )
for text, carriers in strict_texts.items():
    if "v1-s03-1" in text:
        continue
    for carrier in carriers:
        if not (isinstance(carrier, str) and carrier.startswith("historical:")):
            problems.append(
                f"strict (P1,) item {text[:40]!r}: carrier {str(carrier)[:80]!r} is not a historical disposition"
            )

if problems:
    print("\n".join(problems[:20]))
    raise SystemExit(1)
print(f"{len(group_numbers)} distinct OPEN unit carriers: {group_numbers}; {len(other_p1)} historical conformance P1 item(s); delivered: {delivered}")
PY
  }
  if ! clo2_check "$ledger"; then
    bad "CLO.2 a P1 item text has neither an OPEN unit issue nor a delivered record with a commit and a test"
    return
  fi

  # Negative arms: each spoils one part of the v1-w2a-4 record and must be refused, naming it.
  local tmp arm rc out
  tmp="$(mktemp -d "${TMPDIR:-/tmp}/closure-owner-clo2.XXXXXX")"
  for arm in bare no-commit absent-commit no-test absent-test; do
    if ! python3 -I - "$ledger" "$tmp/$arm.json" "$arm" <<'PY'
import json
import re
import sys

ledger = json.load(open(sys.argv[1], encoding="utf-8"))
item = next(
    item
    for row in ledger["reviews"]
    for item in row["items"]
    if item["text"].startswith("v1-w2a-4 ")
)
carrier = item["carrier"]
item["carrier"] = {
    "bare": "historical:v1-w2a-4",
    "no-commit": re.sub(r"by commit [0-9a-f]+ ", "", carrier),
    "absent-commit": re.sub(r"by commit [0-9a-f]+", "by commit " + "0" * 40, carrier),
    "no-test": re.sub(r"\.rs::\w+", ".rs", carrier),
    "absent-test": re.sub(r"\.rs::\w+", ".rs::no_such_test", carrier),
}[sys.argv[3]]
if item["carrier"] == carrier:
    raise SystemExit("the mutation did not change the record")
json.dump(ledger, open(sys.argv[2], "w", encoding="utf-8"))
PY
    then
      bad "CLO.2 could not build the $arm fixture"
      rm -r "$tmp"
      return
    fi
    rc=0
    out="$(clo2_check "$tmp/$arm.json" 2>&1)" || rc=$?
    if [ "$rc" -ne 1 ] || ! grep -qF "v1-w2a-4: carrier" <<<"$out"; then
      bad "CLO.2 the $arm record was not refused by name (exit $rc)"
      printf '%s\n' "$out" >&2
      rm -r "$tmp"
      return
    fi
  done
  rm -r "$tmp"
  ok "CLO.2 9 exact legacy P1 item texts are carried by 3 distinct OPEN unit issues, the T4 items are discharged by their superseding review, the conformance closure-debt P1 items are historical, the T9 items carry a commit and an existing test, and 5 incomplete records are refused"
}

clo3() {
  local tmp rc out
  if [ ! -s "$close_test" ] || [ ! -s "$programme" ]; then
    bad "CLO.3 the Rust close test or programme module is missing"
    return
  fi
  witness_check() { # path-to-close-test
    python3 -I - "$1" "$programme" <<'PY'
import re
import sys


def function_body(source, name):
    idx = source.find("fn " + name)
    if idx < 0:
        return None
    brace = source.find("{", idx)
    if brace < 0:
        return None
    depth = 0
    for pos in range(brace, len(source)):
        char = source[pos]
        if char == "{":
            depth += 1
        elif char == "}":
            depth -= 1
            if depth == 0:
                return source[brace : pos + 1]
    return None


close_source = open(sys.argv[1], encoding="utf-8").read()
programme_source = open(sys.argv[2], encoding="utf-8").read()
problems = []
body = function_body(
    close_source, "closure_open_item_delivered_by_clean_review_closes_project"
)
if body is None:
    problems.append("the CLO.3 Rust test function is absent")
else:
    if "closure_open_items_present" not in body:
        problems.append("the CLO.3 Rust test has no closure_open_items_present refusal assertion")
    if not re.search(r'"closed"', body):
        problems.append('the CLO.3 Rust test has no "closed" success assertion')
    if "documents.update" not in body:
        problems.append("the CLO.3 Rust test does not deliver via documents.update")
programme_body = function_body(programme_source, "assert_project_can_close")
if programme_body is None:
    problems.append("assert_project_can_close is absent from programme.rs")
elif "assert_closure_reviews_carry_no_open_items" not in programme_body:
    problems.append(
        "assert_project_can_close does not call assert_closure_reviews_carry_no_open_items"
    )
if problems:
    print("; ".join(problems))
    raise SystemExit(1)
PY
  }

  rc=0
  out="$(witness_check "$close_test" 2>&1)" || rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "CLO.3 the Rust close-gate witness failed: $out"
    return
  fi

  # Fail-closed negative arm: a mutated temp copy without the refusal or success assertion
  # must be refused by the same witness.
  tmp="$(mktemp -d "${TMPDIR:-/tmp}/closure-owner-clo3.XXXXXX")"
  python3 -I - "$close_test" "$tmp/refusal.rs" "$tmp/success.rs" <<'PY'
import sys

source = open(sys.argv[1], encoding="utf-8").read()
start = source.find("fn closure_open_item_delivered_by_clean_review_closes_project")
if start < 0:
    raise SystemExit("missing test")
brace = source.find("{", start)
depth = 0
end = None
for pos in range(brace, len(source)):
    if source[pos] == "{":
        depth += 1
    elif source[pos] == "}":
        depth -= 1
        if depth == 0:
            end = pos + 1
            break
if end is None:
    raise SystemExit("unbalanced test body")
body = source[brace:end]
mutated_refusal = body.replace("closure_open_items_present", "closure_open_items_removed", 1)
mutated_success = body.replace('"closed"', '"open"', 1)
if mutated_refusal == body or mutated_success == body:
    raise SystemExit("mutation did not change the test body")
open(sys.argv[2], "w", encoding="utf-8").write(
    source[:brace] + mutated_refusal + source[end:]
)
open(sys.argv[3], "w", encoding="utf-8").write(
    source[:brace] + mutated_success + source[end:]
)
PY
  for arm in refusal success; do
    rc=0
    out="$(witness_check "$tmp/$arm.rs" 2>&1)" || rc=$?
    if [ "$rc" -eq 0 ]; then
      bad "CLO.3 the negative mutated-temp-copy arm ($arm) was accepted"
      rm -rf "$tmp"
      return
    fi
  done
  rm -rf "$tmp"
  ok "CLO.3 the Rust close-gate test proves the closure_open_items_present refusal then the closed success; the mutated copies are refused"
}


clown_remainder_1() {
  local rc=0 out
  out="$(python3 -I scripts/closure-open-items.py --check 2>&1)" || rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "CLOWN.REMAINDER.1 closure-open-items.py --check exited $rc"
    printf '%s\n' "$out" >&2
    return
  fi
  if python3 -I - "$ledger" "$registry" "$owners" <<'PY'
import json
import os
import sys

ledger = json.load(open(sys.argv[1], encoding="utf-8"))
registry = json.load(open(sys.argv[2], encoding="utf-8")) if os.path.exists(sys.argv[2]) else {"issues": []}
owners = json.load(open(sys.argv[3], encoding="utf-8"))
states = {row["number"]: row.get("state") for row in registry["issues"]}
for row in owners["issues"]:
    states.setdefault(row["number"], row.get("state"))

def state_of(number):
    value = states.get(number)
    return str(value).strip().upper() if value is not None else None

problems = []
catch_all = 3069
if state_of(catch_all) != "OPEN":
    problems.append(f"catch-all #{catch_all} is {state_of(catch_all)}, not OPEN")
carried = 0
catch_all_items = 0
for row in ledger.get("reviews", []):
    for item in row.get("items", []):
        carrier = item.get("carrier", "")
        if isinstance(carrier, str) and carrier.startswith("issue:"):
            number = int(carrier.split(":", 1)[1])
            carried += 1
            if number == catch_all:
                catch_all_items += 1
            if state_of(number) != "OPEN":
                problems.append(f"{row.get('review')} :: {carrier} is {state_of(number)}, not OPEN")
if carried == 0:
    problems.append("no closure-review item is carried by an issue; the check would be vacuous")
if catch_all_items == 0:
    problems.append(f"catch-all #{catch_all} carries no closure-review item")
if problems:
    print("\n".join(problems[:20]))
    raise SystemExit(1)
print(f"{carried} closure-review item(s) carried by OPEN issues; catch-all #{catch_all} carries {catch_all_items}")
PY
  then
    ok "CLOWN.REMAINDER.1 every remaining closure-review item resolves to an OPEN carrier (catch-all #3069 OPEN)"
  else
    bad "CLOWN.REMAINDER.1 a closure-review item is not carried by an open carrier"
  fi
}

clown_remainder_2() {
  if python3 -I - "$ledger" "$registry" "$owners" <<'PY'
import json
import os
import sys

ledger = json.load(open(sys.argv[1], encoding="utf-8"))
registry = json.load(open(sys.argv[2], encoding="utf-8")) if os.path.exists(sys.argv[2]) else {"issues": []}
owners = json.load(open(sys.argv[3], encoding="utf-8"))
states = {row["number"]: row.get("state") for row in registry["issues"]}
for row in owners["issues"]:
    states.setdefault(row["number"], row.get("state"))

def state_of(number):
    value = states.get(number)
    return str(value).strip().upper() if value is not None else None

problems = []
s03_reviews = [row for row in ledger.get("reviews", []) if "S03" in (row.get("title") or "")]
if not s03_reviews:
    problems.append("no S03 closure review is recorded in the ledger")
matches = []
for row in s03_reviews:
    for item in row.get("items", []):
        if "v1-s03-1" in (item.get("text") or ""):
            matches.append((row.get("review"), item.get("carrier")))
if not matches:
    problems.append("the S03 v1-s03-1 item is not carried in the ledger")
for review, carrier in matches:
    if carrier != "issue:3069":
        problems.append(f"{review}: v1-s03-1 carrier is {carrier!r}, not issue:3069")
if state_of(3069) != "OPEN":
    problems.append(f"catch-all #3069 is {state_of(3069)}, not OPEN")
if state_of(2091) == "OPEN":
    problems.append("former carrier #2091 is unexpectedly OPEN; the fixture assumption is stale")
if problems:
    print("\n".join(problems[:20]))
    raise SystemExit(1)
print(f"{len(matches)} S03 v1-s03-1 record(s) carried by OPEN #3069 (former carrier #2091 closed)")
PY
  then
    ok "CLOWN.REMAINDER.2 the S03 P1 item v1-s03-1 is carried by this OPEN catch-all unit (#3069), not closed #2091"
  else
    bad "CLOWN.REMAINDER.2 v1-s03-1 is not carried by OPEN #3069"
  fi
}

[ "$want" = "all" ] || [ "$want" = "CLO.1" ] && clo1
[ "$want" = "all" ] || [ "$want" = "CLO.2" ] && clo2
[ "$want" = "all" ] || [ "$want" = "CLO.3" ] && clo3
[ "$want" = "all" ] || [ "$want" = "CLOWN.REMAINDER.1" ] && clown_remainder_1
[ "$want" = "all" ] || [ "$want" = "CLOWN.REMAINDER.2" ] && clown_remainder_2

exit "$fail"
