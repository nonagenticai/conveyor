#!/usr/bin/env python3
"""#2094: offline checks for the recorded release receipts.

A probe is MEASURED (a command and its output at the receipt's revision) or GATED (the missing
prerequisite and the exact command that will run it). A receipt that omits a probe, names a
revision other than the deployed one, or claims MEASURED without a command and output is
refused, naming the mismatch or the absent probe (P1.2 / REL.2).

Modes: release, licence, programme, s09, rollback, self-test.
"""
from __future__ import annotations

import json
import pathlib
import re
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
RECEIPTS = ROOT / "docs/evidence/receipts/2094"

PROBES = [
    "native-acceptance",
    "health-auth",
    "andon",
    "coexistence",
    "rollback",
    "search-eval",
    "acceptance-self-test",
    "agent-importer",
]

STATUSES = ("MEASURED", "GATED", "DECISION-REQUIRED")


class Refusal(Exception):
    pass


def refuse(name: str, message: str) -> None:
    raise Refusal(f"FAIL: {name}: {message}")


def _status(body: str):
    return re.search(r"^\s*[-*]?\s*Status:\s*([A-Z-]+)\b", body, re.M)


def check_body(label: str, body: str, name: str) -> str:
    match = _status(body)
    if not match or match.group(1) not in STATUSES:
        refuse(name, f"{label!r} has no Status ({'|'.join(STATUSES)})")
    status = match.group(1)
    if status == "MEASURED":
        for field in ("Command:", "Output:"):
            if field not in body:
                refuse(name, f"{label!r} is MEASURED without {field.rstrip(':')}")
    elif status == "GATED":
        for field in ("Prerequisite:", "Command:"):
            if field not in body:
                refuse(name, f"{label!r} is GATED without {field.rstrip(':')}")
    return status


def labelled(text: str, kind: str) -> dict[str, str]:
    parts = re.split(rf"<!--\s*{kind}:\s*([a-z0-9.-]+)\s*-->", text)
    return {
        parts[i]: re.split(rf"<!--\s*{kind}:", parts[i + 1])[0]
        for i in range(1, len(parts), 2)
    }


def check_release(receipt: pathlib.Path, deployed: dict, required=PROBES) -> dict[str, str]:
    text = receipt.read_text()
    revision = re.search(r"<!--\s*receipt-revision:\s*([0-9a-f]{40})\s*-->", text)
    if not revision:
        refuse(receipt.name, "no receipt-revision marker")
    if revision.group(1) != deployed["sha"]:
        refuse(receipt.name, f"revision {revision.group(1)} != deployed {deployed['sha']}")
    image = re.search(r"<!--\s*receipt-image:\s*(sha256:[0-9a-f]{64})\s*-->", text)
    if not image:
        refuse(receipt.name, "no receipt-image marker")
    if image.group(1) != deployed["image_digest"]:
        refuse(receipt.name, f"image {image.group(1)} != deployed {deployed['image_digest']}")
    blocks = labelled(text, "probe")
    for probe in required:
        if probe not in blocks:
            refuse(receipt.name, f"missing probe {probe!r}")
        check_body(probe, blocks[probe], receipt.name)
    return {probe: _status(blocks[probe]).group(1) for probe in required}  # type: ignore[union-attr]


def require(path: pathlib.Path, markers, name: str) -> str:
    text = path.read_text()
    for marker in markers:
        if marker not in text:
            refuse(name, f"{path.relative_to(ROOT)} lacks {marker!r}")
    return text


def mode_release() -> None:
    deployed = json.loads((RECEIPTS / "deployed-revision.json").read_text())
    candidates = sorted(RECEIPTS.glob("RELEASE-*.md"))
    if not candidates:
        refuse("release", "no RELEASE-*.md receipt")
    statuses = check_release(candidates[0], deployed)
    measured = sorted(p for p, s in statuses.items() if s == "MEASURED")
    gated = sorted(p for p, s in statuses.items() if s != "MEASURED")
    print(
        f"ok: {candidates[0].name} names {deployed['sha'][:12]} with all {len(PROBES)} probes "
        f"({len(measured)} measured, {len(gated)} gated)"
    )


def mode_licence() -> None:
    require(
        ROOT / "docs/plans/slices/S21-message-construction.md",
        ["\n## Gate\n", "scripts/ci/tests/licence_gated_proofs.sh"],
        "licence",
    )
    findings = json.loads((ROOT / "docs/evidence/v1-conformance-findings.json").read_text())
    row = next((r for r in findings.get("findings", []) if r.get("id") == "v1-p66-1"), None)
    if row is None:
        refuse("licence", "v1-p66-1 row absent")
    marker = "moving_an_unbound_delivery_card_into_active_is_refused"
    if marker not in row.get("resolved_by", {}).get("test", ""):
        refuse("licence", "v1-p66-1 does not name the delivery-card marker test")
    if marker not in (ROOT / "crates/actions/tests/card_handoff.rs").read_text():
        refuse("licence", "the delivery-card marker test is not in the tree")
    blocks = labelled((RECEIPTS / "P2-licence-gated.md").read_text(), "leg")
    for leg in ("model-leg", "router-laya-leg"):
        if leg not in blocks:
            refuse("licence", f"missing licence leg {leg!r}")
        check_body(leg, blocks[leg], "licence")
    print("ok: S21 has a Gate section, v1-p66-1 carries its marker, both licence legs recorded")


def mode_programme() -> None:
    text = (RECEIPTS / "P3-programme-acceptance.md").read_text()
    blocks = labelled(text, "s07-prop")
    missing = [p for p in "abcdefg" if p not in blocks]
    if missing:
        refuse("programme", f"S07 properties missing: {missing}")
    for prop in "abcdefg":
        check_body(f"s07-{prop}", blocks[prop], "programme")
    for command in ("BASELINE=ab", "BASELINE=c", "GRID=1"):
        if command not in text:
            refuse("programme", f"S07 receipt lacks the search_eval invocation {command!r}")
    for marker in ("5.6", "Lesson:"):
        if marker not in text:
            refuse("programme", f"S07 receipt lacks {marker!r}")
    plan = require(
        ROOT / "docs/plans/slices/S07-requirements-search.md",
        ["do not exist", "dropped them"],
        "programme",
    )
    if "outline" not in plan:
        refuse("programme", "S07 plan correction does not name outline/outline_node")
    print("ok: S07 properties a-g recorded, three search_eval runs named, 5.6 decision and 10.3 correction present")


def mode_s09() -> None:
    text = (RECEIPTS / "P3-programme-acceptance.md").read_text()
    blocks = labelled(text, "s09-prop")
    missing = [p for p in "abcdefg" if p not in blocks]
    if missing:
        refuse("s09", f"S09 properties missing: {missing}")
    for prop in "abcdefg":
        check_body(f"s09-{prop}", blocks[prop], "s09")
    # The receipt names the endpoint in the redacted, publishable form produced by
    # `scripts/private_refs.py` (the private host suffix is rewritten to example.com).
    for marker in ("minio.example.com", "bucket policy", "SOPS", "nine linked issues"):
        if marker not in text:
            refuse("s09", f"S09 receipt lacks {marker!r}")
    print("ok: S09 properties a-g recorded, MinIO endpoint/policy and the nine-issue re-verify named")


def mode_rollback() -> None:
    text = (RECEIPTS / "P4-runtime-rollback.md").read_text()
    runtime = labelled(text, "runtime")
    for item in ("router-rehearsal", "ops-live-proof", "t12-p7", "benefit-delta", "t11-threshold"):
        if item not in runtime:
            refuse("rollback", f"runtime proof {item!r} missing")
        check_body(item, runtime[item], "rollback")
    p42 = labelled(text, "p42")
    for item in ("applier", "destructive-migration", "budget-binding"):
        if item not in p42:
            refuse("rollback", f"P4.2 item {item!r} missing")
        check_body(item, p42[item], "rollback")
    if "15 min" not in text and "≤15" not in text:
        refuse("rollback", "the rollback bound (<=15 min) is not recorded")
    print("ok: runtime proofs and P4.2 boundaries recorded; rollback bound present")


def self_test() -> None:
    deployed = {"sha": "a" * 40, "image_digest": "sha256:" + "b" * 64}
    blocks = "".join(
        f"<!-- probe: {probe} -->\n### {probe}\n- Status: MEASURED\n"
        f"- Command: `true`\n- Output: `ok`\n\n"
        for probe in PROBES
    )
    good = (
        f"<!-- receipt-revision: {deployed['sha']} -->\n"
        f"<!-- receipt-image: {deployed['image_digest']} -->\n# R\n\n## Probes\n" + blocks
    )
    with tempfile.TemporaryDirectory() as tmp:
        receipt = pathlib.Path(tmp) / "R.md"

        receipt.write_text(good)
        check_release(receipt, deployed)

        receipt.write_text(good.replace(deployed["sha"], "c" * 40))
        try:
            check_release(receipt, deployed)
            raise AssertionError("a mismatched revision was accepted")
        except Refusal as exc:
            assert "!=" in str(exc), exc

        receipt.write_text(re.sub(r"<!-- probe: andon -->.*?(?=<!-- probe:|$)", "", good, flags=re.S))
        try:
            check_release(receipt, deployed)
            raise AssertionError("a missing probe was accepted")
        except Refusal as exc:
            assert "missing probe 'andon'" in str(exc), exc

        receipt.write_text(good.replace("- Output: `ok`\n", "", 1))
        try:
            check_release(receipt, deployed)
            raise AssertionError("a MEASURED probe without output was accepted")
        except Refusal as exc:
            assert "without Output" in str(exc), exc

    print("self-test: 4/4 — a complete receipt passes; mismatched, short and unsupported receipts are refused")


def main() -> int:
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    handlers = {
        "release": mode_release,
        "licence": mode_licence,
        "programme": mode_programme,
        "s09": mode_s09,
        "rollback": mode_rollback,
        "self-test": self_test,
    }
    if mode not in handlers:
        print(f"usage: {sys.argv[0]} {{{'|'.join(handlers)}}}", file=sys.stderr)
        return 2
    try:
        handlers[mode]()
    except Refusal as exc:
        print(exc, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
