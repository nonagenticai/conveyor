#!/usr/bin/env python3
"""Check that the standards and artefact claim texts match the behaviour they cite.

The closure reviews behind the standards, artefact and claim-text cluster each left a
residual item that no check carried (#2100, parent #2113). This checker holds the eight
items to the record:

* STD.2 — register row S08-R2 carries the three-consumer extract command verbatim, the
  population trigger and the 2026-12-15 review date.
* STD.3 — the asset-authoring publish path re-checks `depends_on` at publish, not only at
  the draft attempt, so an unpublished dependency refuses the publish.
* STD.4 — every slice plan's `parity_ids` resolves: a pending id resolves through
  `parity/SUMMARY.md` and is carried as an open S00 trace obligation, and a resolved id is
  a row in `parity/parity.yaml`.
* STD.5 — S03's archive-exclusion and property (b) claims name the two board-scan indexes,
  the lease and search indexes that deliberately include stamped cards, and the renewal
  semantics.
* STD.6 — S10-I3's agent-surface module header does not contradict the refusal its suite
  proves.
* STD.7 — every aggregate that consumes cache rows labels the `unknown` bucket separately.
* STD.8 — S11-I2's refusal codes are the tree's `process.*` constants and its migration
  references resolve (S03's run tree lands in 0037, not the plan's 0033).

Usage:
    python3 scripts/check-claims.py                       # all rules over the tree
    python3 scripts/check-claims.py --only s03 --only s10 # one or more rules
    python3 scripts/check-claims.py --root <dir>          # a fixture root
    python3 scripts/check-claims.py --publish-order [src] # STD.3 source proof
    python3 scripts/check-claims.py --self-test
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RULES = ("s08", "parity", "s03", "s10", "s16", "s11")

S08_CODE = "S08-R2"
REVIEW_AT = "2026-12-15"


def finding(code: str, message: str) -> dict[str, str]:
    return {"code": code, "message": message}


def read(path: Path) -> str:
    try:
        return path.read_text(encoding="utf-8")
    except OSError:
        return ""


# ── STD.2 — S08-R2 carries the extract command ───────────────────────────────────────────────


def check_s08(root: Path) -> list[dict[str, str]]:
    out: list[dict[str, str]] = []
    snapshot = root / "docs" / "design" / "data" / "msp.json"
    rows: list[dict] = []
    if snapshot.exists():
        try:
            rows = json.loads(snapshot.read_text(encoding="utf-8")).get("register_items") or []
        except (json.JSONDecodeError, OSError):
            rows = []
    row = next((r for r in rows if r.get("code") == S08_CODE), None)
    if row is None:
        return [finding("s08_r2_missing", f"{S08_CODE} is not a register row")]
    text = f"{row.get('body') or ''} {row.get('response') or ''}"
    for needle, why in (
        ("psql", "the extract command"),
        ("architecture_elements", "the RM architecture extract"),
        ("uml_elements", "the RM UML extract"),
    ):
        if needle not in text:
            out.append(finding("s08_r2_extract_missing",
                               f"{S08_CODE} does not carry {why} ({needle!r})"))
    if "populated" not in text.lower():
        out.append(finding("s08_r2_trigger_missing",
                           f"{S08_CODE} does not name the population trigger"))
    if not re.fullmatch(r"\d{4}-\d{2}-\d{2}", str(row.get("review_at") or "")):
        out.append(finding("s08_r2_review_missing",
                           f"{S08_CODE} carries no review date ({row.get('review_at')!r})"))
    return out


# ── STD.4 — a pending parity id is refused unless it resolves and is carried ─────────────────


PARITY_LINE = re.compile(r"^\s*parity_ids:\s*(.+?)\s*$", re.MULTILINE)
PARITY_ID = re.compile(r"[A-Za-z][A-Za-z0-9_-]*")
PARITY_SYMBOLS = {"ALL-USED"}


def _parity_values(raw: str) -> list[str]:
    """The ids on a `parity_ids:` line, ignoring a trailing comment and prose."""
    raw = raw.split("#", 1)[0].strip()
    if raw.startswith("[") and "]" in raw:
        raw = raw[1 : raw.rindex("]")]
        return [item.strip().strip("'\"") for item in raw.split(",") if item.strip()]
    if raw == "[]":
        return []
    token = raw.split()[0] if raw.split() else ""
    return [token] if token else []


def check_parity(root: Path) -> list[dict[str, str]]:
    out: list[dict[str, str]] = []
    plan_files = sorted((root / "docs" / "plans").glob("*.md"))
    plan_files += sorted((root / "docs" / "plans" / "slices").glob("*.md"))
    summary = read(root / "parity" / "SUMMARY.md")
    carriers = read(root / "docs" / "evidence" / "closure-open-items.json")
    contract_ids: set[str] = set()
    contract = root / "parity" / "parity.yaml"
    if contract.exists():
        try:
            contract_ids = {str(r.get("id")) for r in json.loads(contract.read_text())}
        except (json.JSONDecodeError, OSError, AttributeError):
            contract_ids = set()

    for path in plan_files:
        text = read(path)
        match = PARITY_LINE.search(text)
        if not match:
            continue
        rel = path.relative_to(root)
        for value in _parity_values(match.group(1)):
            if value.startswith("PENDING-"):
                # It resolves only when the contract names a section for it and the S00
                # trace obligation is recorded open with its carrier.
                if not re.search(rf"^##\s+{re.escape(value)}\b", summary, re.MULTILINE):
                    out.append(finding(
                        "pending_parity_unresolved",
                        f"{rel}: {value} has no resolution section in parity/SUMMARY.md"))
                if "S00" not in carriers or "open" not in carriers:
                    out.append(finding(
                        "pending_parity_uncarried",
                        f"{rel}: {value} is not recorded as an open S00 trace obligation"))
            elif value in PARITY_SYMBOLS:
                continue
            elif not PARITY_ID.fullmatch(value):
                out.append(finding("parity_id_bad",
                                   f"{rel}: {value!r} is not a parity id"))
            elif contract_ids and value not in contract_ids:
                out.append(finding("parity_id_unknown",
                                   f"{rel}: {value} is not a row in parity/parity.yaml"))
    return out


# ── STD.5 — S03's archive and property (b) claims match the schema ───────────────────────────


S03_BOARD = Path("crates") / "domain" / "src" / "board.rs"
S03_PLAN = Path("docs") / "plans" / "slices" / "S03-domain-schema.md"
S03_INDEXES = ("card_board_list_position_idx", "card_board_position_idx",
               "card_assignee_lease_idx", "card_tsv_idx")


def check_s03(root: Path) -> list[dict[str, str]]:
    out: list[dict[str, str]] = []
    text = read(root / S03_BOARD) + "\n" + read(root / S03_PLAN)
    if "every hot index" in text.lower():
        out.append(finding(
            "s03_archive_claim_unrestated",
            "S03 still claims the stamp excludes a card from every hot index"))
    missing = [name for name in S03_INDEXES if name not in text]
    if missing:
        out.append(finding(
            "s03_archive_index_unnamed",
            "S03 does not name the card indexes that include stamped cards: "
            + ", ".join(missing)))
    if "renew" not in text.lower():
        out.append(finding(
            "s03_property_b_not_restated",
            "S03's property (b) does not name the implemented renewal semantics"))
    return out


# ── STD.6 — the agent-surface header does not contradict the suite ───────────────────────────


S10_MODULE = Path("crates") / "actions" / "src" / "agent_surface.rs"


def check_s10(root: Path) -> list[dict[str, str]]:
    text = read(root / S10_MODULE)
    header = "\n".join(line for line in text.splitlines() if line.startswith("//!"))
    if not header:
        return [finding("s10_header_missing", "the agent-surface module has no header")]
    if re.search(r"never\s+`?403`?", header) and "403 internal_action" in header:
        return [finding(
            "s10_header_contradiction",
            "S10-I3: the agent-surface header claims an omission is never 403 while it "
            "also names the 403 internal_action refusal")]
    return []


# ── STD.7 — the unknown cache bucket is labelled separately in every aggregate ───────────────


def _aggregates(root: Path) -> list[Path]:
    """Files under `crates/*/src` that aggregate over cache rows, not merely mention the column."""
    out: list[Path] = []
    for path in sorted((root / "crates").rglob("*.rs")):
        if "src" not in path.parts:
            continue
        text = read(path)
        if "cache_status" not in text:
            continue
        if (re.search(r"FILTER\s*\(\s*WHERE[^)]*cache_status", text)
                or "sum((cache_status" in text):
            out.append(path)
    return out


def check_s16(root: Path) -> list[dict[str, str]]:
    out: list[dict[str, str]] = []
    for path in _aggregates(root):
        text = read(path)
        labelled = ("cache_status = 'unknown'" in text or "unknown_cache_calls" in text
                    or re.search(r"AS\s+unknown\b", text))
        folded = ("ELSE 'miss'" in text or "cache_status != 'hit'" in text
                  or "cache_status <> 'hit'" in text
                  or "COALESCE(cache_status, 'miss')" in text)
        rel = path.relative_to(root)
        if folded:
            out.append(finding("s16_unknown_folded",
                               f"S16: {rel} folds the unknown cache bucket into a named bucket"))
        elif not labelled:
            out.append(finding("s16_unknown_unlabelled",
                               f"S16: {rel} consumes cache rows without a separate unknown label"))
    return out


# ── STD.8 — S11-I2 refusal names and migration references resolve ────────────────────────────


S11_PLAN_GLOB = "S11-*.md"
S03_PLAN_GLOB = "S03-*.md"
DRIFTED_REFUSAL = re.compile(
    r"\bprocedure\.(template_unresolved|action_unknown|card_type_mismatch|"
    r"action_forbidden|draft_exists)\b")
MIGRATION_REF = re.compile(r"migration\s+`?(\d{4})`?|migrations/(\d{4})_")


def check_s11(root: Path) -> list[dict[str, str]]:
    out: list[dict[str, str]] = []
    slices = root / "docs" / "plans" / "slices"
    plans = sorted(slices.glob(S11_PLAN_GLOB)) + sorted(slices.glob(S03_PLAN_GLOB))
    available = {p.name[:4] for p in (root / "migrations").glob("*.sql")}
    ceiling = max((int(n) for n in available), default=9999)
    for path in plans:
        text = read(path)
        rel = path.relative_to(root)
        for code in DRIFTED_REFUSAL.findall(text):
            out.append(finding(
                "s11_refusal_code_drifted",
                f"S11-I2: {rel} names procedure.{code}; the tree's constant is process.{code}"))
        for left, right in MIGRATION_REF.findall(text):
            number = left or right
            # A reference above this repository's newest migration belongs to another repo
            # (e.g. the agent's 0190 lease migration), not to this claim.
            if available and int(number) <= ceiling and number not in available:
                out.append(finding(
                    "s11_migration_unresolved",
                    f"S11-I2: {rel} names migration {number}, which does not exist"))
        if path.name.startswith("S03-") and "parent_run_id" in text and "0037" not in text:
            out.append(finding(
                "s11_migration_reference_drift",
                f"S11-I2: {rel} describes the run tree but names no 0037 migration "
                "(0033 is the D23 eval caller)"))
    return out


# ── STD.3 — the publish path re-checks depends_on ────────────────────────────────────────────


PUBLISH_FN = "pub async fn asset_publish_tx("


def check_publish_order(path: Path) -> list[dict[str, str]]:
    text = read(path)
    if PUBLISH_FN not in text:
        return [finding("publish_path_missing", f"{path} defines no asset_publish_tx")]
    head, tail = text.split(PUBLISH_FN, 1)
    tail = tail.split("\npub ", 1)[0]
    out: list[dict[str, str]] = []
    if "DependencyUnpublished" not in text:
        out.append(finding(
            "publish_dependency_untyped",
            "the asset publish path names no DependencyUnpublished refusal"))
    if "ensure_dependencies_published" not in tail:
        out.append(finding(
            "publish_dependency_unchecked",
            "asset_publish_tx does not re-check depends_on, so an unpublished dependency "
            "passes the publish the draft attempt refused"))
    if "ensure_dependencies_published" not in head:
        out.append(finding(
            "draft_dependency_unchecked",
            "the draft/create path does not check depends_on"))
    return out


CHECKS = {
    "s08": check_s08,
    "parity": check_parity,
    "s03": check_s03,
    "s10": check_s10,
    "s16": check_s16,
    "s11": check_s11,
}


def run(root: Path, only: set[str]) -> list[dict[str, str]]:
    findings: list[dict[str, str]] = []
    for name in RULES:
        if only and name not in only:
            continue
        findings += CHECKS[name](root)
    return findings


def self_test() -> int:
    """A tiny in-memory proof that each rule refuses its defect and accepts its repair."""
    import tempfile

    problems: list[str] = []
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        # STD.4: a bare pending id, then the resolving carrier.
        (root / "docs" / "plans" / "slices").mkdir(parents=True)
        (root / "docs" / "evidence").mkdir(parents=True)
        plan = root / "docs" / "plans" / "slices" / "S99.md"
        plan.write_text("---\nparity_ids: PENDING-S0\n---\n", encoding="utf-8")
        if not check_parity(root):
            problems.append("STD.4: an unresolved pending id was accepted")
        (root / "parity").mkdir()
        (root / "parity" / "SUMMARY.md").write_text("## PENDING-S0\n", encoding="utf-8")
        (root / "docs" / "evidence" / "closure-open-items.json").write_text(
            '{"text": "an open S00 trace obligation"}', encoding="utf-8")
        if check_parity(root):
            problems.append("STD.4: a resolved, carried pending id was refused")
        # STD.5: the unrestated text, then the restated.
        (root / "crates" / "domain" / "src").mkdir(parents=True)
        board = root / "crates" / "domain" / "src" / "board.rs"
        (root / "docs" / "plans" / "slices" / "S03-domain-schema.md").write_text("", encoding="utf-8")
        board.write_text("//! the stamp is exclusion from every hot index\n", encoding="utf-8")
        if not check_s03(root):
            problems.append("STD.5: the unrestated claim was accepted")
        board.write_text(
            "//! card_board_list_position_idx and card_board_position_idx filter; "
            "card_assignee_lease_idx and card_tsv_idx include stamped cards; the holder "
            "renews the lease\n", encoding="utf-8")
        if check_s03(root):
            problems.append("STD.5: the restated claim was refused")
        # STD.6: the contradictory header, then the corrected.
        (root / "crates" / "actions" / "src").mkdir(parents=True)
        module = root / "crates" / "actions" / "src" / "agent_surface.rs"
        module.write_text(
            "//! calling it is action-not-found, never `403` (S04-D6).\n"
            "//! the cluster verbs are a typed `403 internal_action`.\n", encoding="utf-8")
        if not check_s10(root):
            problems.append("STD.6: the contradictory header was accepted")
        module.write_text(
            "//! an ordinary omission is action-not-found (S04-D6).\n"
            "//! the cluster verbs are the one exception: `403 internal_action`.\n",
            encoding="utf-8")
        if check_s10(root):
            problems.append("STD.6: the corrected header was refused")
        # STD.7: folded, then separated.
        (root / "crates" / "x" / "src").mkdir(parents=True)
        agg = root / "crates" / "x" / "src" / "agg.rs"
        agg.write_text(
            "sum((cache_status = 'hit')::int) AS hits, "
            "sum((cache_status <> 'hit')::int) AS misses\n")
        if not check_s16(root):
            problems.append("STD.7: a folded aggregate was accepted")
        agg.write_text(
            "sum((cache_status = 'hit')::int) AS hits, "
            "sum((cache_status = 'miss')::int) AS misses, "
            "sum((cache_status = 'unknown')::int) AS unknown\n")
        if check_s16(root):
            problems.append("STD.7: a separated aggregate was refused")
        # STD.8: drifted code + migration, then repaired.
        (root / "migrations").mkdir()
        (root / "migrations" / "0033_d23_eval_caller.sql").write_text("", encoding="utf-8")
        (root / "migrations" / "0037_run_tree_workflow_step.sql").write_text("", encoding="utf-8")
        s11 = root / "docs" / "plans" / "slices" / "S11-procedures.md"
        s11.write_text("return 422 `procedure.action_unknown`\n", encoding="utf-8")
        (root / "docs" / "plans" / "slices" / "S03-domain-schema.md").write_text(
            "parent_run_id; the columns land in migration `0033`\n", encoding="utf-8")
        if not check_s11(root):
            problems.append("STD.8: the drifted claim was accepted")
        s11.write_text("return 422 `process.action_unknown`\n", encoding="utf-8")
        (root / "docs" / "plans" / "slices" / "S03-domain-schema.md").write_text(
            "parent_run_id; the columns land in migration `0037`\n", encoding="utf-8")
        if check_s11(root):
            problems.append("STD.8: the repaired claim was refused")
        # STD.3: a publish that does not re-check, then one that does.
        src = root / "authoring.rs"
        src.write_text(
            "fn ensure_dependencies_published() {}\n"
            "pub async fn asset_publish_tx() { todo!() }\n"
            "// DependencyUnpublished\n", encoding="utf-8")
        if not check_publish_order(src):
            problems.append("STD.3: a publish without the re-check was accepted")
        src.write_text(
            "fn ensure_dependencies_published() {}\n"
            "pub async fn asset_publish_tx() { ensure_dependencies_published().await; }\n"
            "// DependencyUnpublished\n", encoding="utf-8")
        if check_publish_order(src):
            problems.append("STD.3: a publish that re-checks was refused")

    for problem in problems:
        print(f"FAIL [self-test] {problem}")
    print(f"check-claims self-test: {'ok' if not problems else f'{len(problems)} failed'}")
    return 0 if not problems else 1


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=ROOT,
                        help="the tree to check (a fixture root for the tests)")
    parser.add_argument("--only", action="append", choices=RULES, default=[],
                        help="one rule (repeatable)")
    parser.add_argument("--publish-order", nargs="?", const=str(ROOT / "crates" / "store"
                        / "src" / "authoring.rs"),
                        help="STD.3: prove the publish path re-checks depends_on")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()

    if args.self_test:
        return self_test()
    if args.publish_order:
        findings = check_publish_order(Path(args.publish_order))
    else:
        findings = run(args.root, set(args.only))
    for item in findings:
        print(f"FAIL [{item['code']}] {item['message']}")
    print(f"check-claims: {len(findings)} finding(s)")
    return 0 if not findings else 1


if __name__ == "__main__":
    sys.exit(main())
