#!/usr/bin/env bash
# @verify=ARCHI.1 — the S08 Archi 5.12.1 round trip is recorded and self-consistent.
#
# The round trip itself is operator-only (Archi.app plus the live record), so CI asserts the
# committed evidence, and the live verifier runs when its operator transport env is present
# (CONVEYOR_SSH_KEY + CONVEYOR_HOST). Every hash and every count below is recomputed from the
# committed documents; none is trusted from prose.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

DOC="docs/evidence/standards-authoring/archimate/2026-12-10-s08-archi-roundtrip.md"
DIR="docs/evidence/standards-authoring/archimate"
fail=0
pass() { echo "PASS $*"; }
bad() { echo "FAIL $*"; fail=1; }

[ -f "$DOC" ] && pass "evidence document present" || bad "evidence document missing"
grep -q 'Archi 5\.12\.1' "$DOC" && pass "Archi build named" || bad "Archi build not named"
grep -q '^## Imported multiset' "$DOC" && pass "multiset section present" || bad "multiset section missing"
grep -q '`unsupported\[\]` is `\[\]`' "$DOC" && pass "unsupported[] recorded empty" || bad "unsupported[] not recorded"
if grep -q 'the_archi_5_12_round_trip_preserves_the_s08_models' crates/render/tests/xmi_roundtrip.rs; then
  pass "round-trip codec test present"
else
  bad "round-trip codec test missing"
fi

python3 -I - "$DOC" "$DIR" <<'PY' || fail=1
import hashlib
import re
import sys
import xml.etree.ElementTree as ET
from collections import Counter

doc_path, dir_path = sys.argv[1], sys.argv[2]
doc = open(doc_path, encoding="utf-8").read()
XSI = "{http://www.w3.org/2001/XMLSchema-instance}type"
ok = True


def show(cond, label):
    global ok
    print(("PASS " if cond else "FAIL ") + label)
    ok = ok and cond


# 1. The document's sha256 table equals the committed files.
expected = {
    name: digest
    for name, digest in re.findall(r"\| `(s08-[\w.-]+\.xmi)` \| `([0-9a-f]{64})` \|", doc)
}
show(len(expected) == 4, f"document pins four XMI hashes (found {len(expected)})")
for name, digest in sorted(expected.items()):
    actual = hashlib.sha256(open(f"{dir_path}/{name}", "rb").read()).hexdigest()
    show(actual == digest, f"{name} sha256 matches the document")


# 2. The multiset table equals the XMIs, and the two halves agree.
def counts(path):
    root = ET.parse(path).getroot()
    elements, relationships = Counter(), Counter()
    for node in root.iter():
        kind = node.get(XSI)
        if not kind:
            continue
        tag = node.tag.split("}")[-1]
        if tag == "element":
            elements[kind] += 1
        elif tag == "relationship":
            relationships[kind] += 1
    return elements, relationships


def render(counter):
    return "; ".join(f"{name} {counter[name]}" for name in sorted(counter)), sum(counter.values())


rows = {}
for name in (
    "s08-a-psa.conveyor.xmi",
    "s08-a-psa.archi.xmi",
    "s08-b-hld.conveyor.xmi",
    "s08-b-hld.archi.xmi",
):
    elements, relationships = counts(f"{dir_path}/{name}")
    elements_text, elements_total = render(elements)
    relationships_text, relationships_total = render(relationships)
    rows[name] = (elements_text, relationships_text)
    show(
        f"| `{name}` | `{elements_text}` ({elements_total}) | `{relationships_text}` ({relationships_total}) |" in doc,
        f"{name} multiset row matches the document",
    )
show(rows["s08-a-psa.conveyor.xmi"] == rows["s08-a-psa.archi.xmi"], "a_psa conveyor and Archi multisets agree")
show(rows["s08-b-hld.conveyor.xmi"] == rows["s08-b-hld.archi.xmi"], "b_hld conveyor and Archi multisets agree")
sys.exit(0 if ok else 1)
PY

if [ -n "${CONVEYOR_SSH_KEY:-}" ] && [ -n "${CONVEYOR_HOST:-}" ]; then
  if python3 -I scripts/model-artefacts.py --verify --project S08; then
    pass "live verifier: verify S08 ok"
  else
    bad "live verifier failed"
  fi
else
  echo "SKIP live verifier (CONVEYOR_SSH_KEY/CONVEYOR_HOST unset; the committed evidence is asserted)"
fi

exit "$fail"
