#!/usr/bin/env bash
# T10 (#3134) — SAFe 6.0 cadence and MSP tranche/benefit live-governance verifier.
#
# Usage:
#   bash scripts/ci/tests/t10_live_governance.sh T10P1.1
#   ... one of T10P1.1..T10P1.5, T10P2.1..T10P2.5
#   bash scripts/ci/tests/t10_live_governance.sh --all
#
# Offline (always, in preflight/ci-public): verifies that every scenario is bound in
# docs/evidence/t10/plan.json to its proving Rust integration test in
# crates/actions/tests/t10_live_governance.rs (present, annotated, asserting, not ignored),
# to its source implementation markers, and to the declared gate clauses of
# acceptance/programme/T10.toml; it also runs check-t10-cadence-gate.py --self-test.
# The Rust tests themselves compile and run in preflight.yml / ci-public.yml.
#
# Live evidence: when docs/evidence/t10/live/ contains read-backs, every scenario asserts
# the live-record outcome from those files (snapshot + action read-backs). When the
# directory is absent or empty the scenario reports the live read-back as pending and
# exits 0; set T10_REQUIRE_LIVE=1 to make pending live evidence a failure (the lead's
# serialised live window runs this after recording the read-backs).
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"

exec python3 -I - "$@" <<'PY'
from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
import tomllib
import uuid
from pathlib import Path

ROOT = Path.cwd()
PLAN_PATH = ROOT / "docs" / "evidence" / "t10" / "plan.json"
LIVE_DIR = ROOT / "docs" / "evidence" / "t10" / "live"
MANIFEST = ROOT / "acceptance" / "programme" / "T10.toml"
TEST_FILE = "crates/actions/tests/t10_live_governance.rs"
GATE_SCRIPT = "scripts/check-t10-cadence-gate.py"
ALL_IDS = [
    "T10P1.1",
    "T10P1.2",
    "T10P1.3",
    "T10P1.4",
    "T10P1.5",
    "T10P2.1",
    "T10P2.2",
    "T10P2.3",
    "T10P2.4",
    "T10P2.5",
]
REQUIRE_LIVE = os.environ.get("T10_REQUIRE_LIVE", "").strip() in ("1", "true", "yes")


class CheckFailure(Exception):
    pass


def require(condition: bool, message: str) -> None:
    if not condition:
        raise CheckFailure(message)


def read_text(rel: str) -> str:
    path = ROOT / rel
    require(path.is_file(), f"{rel} is missing")
    return path.read_text(encoding="utf-8")


def load_json_file(path: Path) -> object:
    require(path.is_file(), f"{path.relative_to(ROOT)} is missing")
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as error:
        raise CheckFailure(f"{path.relative_to(ROOT)} is not JSON: {error}")


def is_uuid(value: object) -> bool:
    if not isinstance(value, str):
        return False
    try:
        uuid.UUID(value)
        return True
    except ValueError:
        return False


def is_git_sha(value: object) -> bool:
    return isinstance(value, str) and bool(re.fullmatch(r"[0-9a-fA-F]{40}", value))


def nonempty_text(value: object) -> bool:
    return isinstance(value, str) and bool(value.strip())


def present_value(value: object) -> bool:
    if value is None:
        return False
    if isinstance(value, str):
        return bool(value.strip()) and value.strip().lower() != "not measured"
    if isinstance(value, (list, dict)):
        return bool(value)
    return True


def typed_evidence(evidence: object) -> bool:
    if isinstance(evidence, (dict, str)):
        evidence = [evidence]
    require(isinstance(evidence, list) and len(evidence) > 0, "evidence must be a non-empty array")
    for item in evidence:
        if isinstance(item, str):
            require(bool(item.strip()), "evidence contains a blank string")
        elif isinstance(item, dict):
            require(
                any(isinstance(v, str) and bool(v.strip()) for v in item.values()),
                "evidence object carries no non-empty string value",
            )
        else:
            raise CheckFailure(f"evidence item is not typed: {item!r}")
    return True


def unwrap_output(value: object) -> object:
    if isinstance(value, dict):
        if "output" in value and isinstance(value["output"], (dict, list)):
            return unwrap_output(value["output"])
        if "result" in value and isinstance(value["result"], (dict, list)) and "items" not in value:
            return unwrap_output(value["result"])
    return value


def items_of(value: object) -> list[dict]:
    value = unwrap_output(value)
    if isinstance(value, list):
        require(all(isinstance(row, dict) for row in value), "list read-back has a non-object row")
        return value
    if isinstance(value, dict):
        for key in ("items", "approvals", "results"):
            rows = value.get(key)
            if isinstance(rows, list):
                require(all(isinstance(row, dict) for row in rows), f"{key} has a non-object row")
                return rows
    raise CheckFailure("read-back carries no items array")


def load_live(name: str) -> object:
    return load_json_file(LIVE_DIR / name)


def live_present() -> bool:
    if not LIVE_DIR.is_dir():
        return False
    return any(path.is_file() for path in LIVE_DIR.iterdir())


def load_health() -> dict:
    data = load_live("programme-health.json")
    data = unwrap_output(data)
    if isinstance(data, dict) and isinstance(data.get("programme_health"), dict):
        data = data["programme_health"]
    require(isinstance(data, dict), "programme_health must be a JSON object")
    require(isinstance(data.get("governance"), dict), "programme_health.governance is missing")
    require(isinstance(data.get("benefits"), dict), "programme_health.benefits is missing")
    return data


def approval_target(approval: dict) -> list[str]:
    targets: list[str] = []
    if isinstance(approval.get("target"), str):
        targets.append(approval["target"])
        if approval["target"].startswith("benefit/"):
            targets.append(approval["target"].split("/", 1)[1])
    meta = approval.get("meta")
    if isinstance(meta, dict):
        for key in ("target", "benefit_id", "cadence_id"):
            value = meta.get(key)
            if isinstance(value, str):
                targets.append(value)
                if key == "benefit_id":
                    targets.append(f"benefit/{value}")
    return targets


def approved_decisions(approval: dict) -> list[dict]:
    decisions = approval.get("decisions")
    if not isinstance(decisions, list):
        return []
    return [row for row in decisions if isinstance(row, dict) and row.get("decision") == "approve"]


def approval_is_approved_without_self(approval: dict) -> bool:
    if approval.get("status") != "approved":
        return False
    decisions = approved_decisions(approval)
    if not decisions:
        return False
    requested_by = approval.get("requested_by")
    if isinstance(requested_by, str):
        for decision in decisions:
            if decision.get("approver_id") == requested_by:
                return False
    return True


# ── structural (offline) proof checks ──────────────────────────────────────────────────


def check_structural(scenario: str, plan: dict) -> None:
    entry = plan["scenarios"][scenario]
    proof = entry["proof"]
    require(proof["file"] == TEST_FILE, f"{scenario}: proof must be in {TEST_FILE}")
    source = read_text(TEST_FILE)
    name = proof["test"]
    match = re.search(rf"(?m)^(?:pub\s+)?async\s+fn\s+{re.escape(name)}\s*\(", source)
    require(match is not None, f"{scenario}: proving test {name} is not defined in {TEST_FILE}")
    before = source[max(0, match.start() - 500) : match.start()]
    require(re.search(r"#\[\s*tokio::test\b", before), f"{scenario}: {name} is not a tokio test")
    require(not re.search(r"#\[\s*ignore\b", before), f"{scenario}: {name} is ignored")
    end = source.find("\n}", match.start())
    body = source[match.start() : end if end >= 0 else len(source)]
    require(
        re.search(r"(?<![A-Za-z0-9_])(?:debug_)?assert(?:_eq|_ne|_matches)?\s*!", body)
        is not None,
        f"{scenario}: {name} carries no assertion",
    )

    for marker in entry.get("source_markers", []):
        text = read_text(marker["file"])
        require(
            marker["contains"] in text,
            f"{scenario}: {marker['file']} is missing marker {marker['contains']!r}",
        )
    for marker in entry.get("forbid_markers", []):
        text = read_text(marker["file"])
        require(
            marker["contains"] not in text,
            f"{scenario}: {marker['file']} still contains forbidden {marker['contains']!r}",
        )

    manifest = tomllib.loads(read_text("acceptance/programme/T10.toml"))
    project = manifest.get("project", {})
    gate_checks = project.get("gate_checks") or []
    require(
        "T10-live-governance" in gate_checks,
        "acceptance/programme/T10.toml gate_checks does not bind T10-live-governance",
    )
    rows = [row for row in manifest.get("check", []) if row.get("id") == "T10-live-governance"]
    require(len(rows) == 1, "acceptance/programme/T10.toml must have one T10-live-governance check")
    require(
        rows[0].get("kind") == "command"
        and "t10_live_governance.sh" in str(rows[0].get("command", "")),
        "T10-live-governance is not a command check running t10_live_governance.sh",
    )
    clause = entry.get("gate_clause")
    if clause is not None:
        clauses = [part.strip() for part in str(project.get("gate") or "").split(";") if part.strip()]
        require(clause in clauses, f"{scenario}: gate clause {clause!r} is not in T10.toml gate")

    for name_file in entry.get("live_readbacks", []):
        require(name_file in plan["live_readback_contract"], f"{scenario}: unknown read-back {name_file}")


def check_gate_self_test() -> None:
    completed = subprocess.run(
        [sys.executable, "-I", GATE_SCRIPT, "--self-test"],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    require(
        completed.returncode == 0,
        f"check-t10-cadence-gate.py --self-test failed: {completed.stdout}{completed.stderr}",
    )


# ── live read-back checks ──────────────────────────────────────────────────────────────


def check_p1_1() -> str:
    cadences = items_of(load_live("cadences-list.json"))
    pis = [row for row in cadences if row.get("kind") == "pi"]
    require(len(pis) == 19, f"expected 19 PI cadences in the live read-back, saw {len(pis)}")
    msp = load_live("msp.json")
    require(isinstance(msp, dict), "msp.json is not an object")
    msp_pis = {row.get("id"): row for row in msp.get("cadences", []) if row.get("kind") == "pi"}
    require(len(msp_pis) == 19, f"expected 19 PI cadences in msp.json, saw {len(msp_pis)}")
    approvals = items_of(load_live("approvals.json"))
    approved_pi = [
        row
        for row in approvals
        if row.get("gate") == "cadences.approve_plan" and row.get("status") == "approved"
    ]
    for pi in pis:
        cid = pi.get("id")
        require(is_uuid(cid), f"PI cadence id is not a UUID: {pi}")
        require(pi.get("state") == "materialised", f"PI {cid} is {pi.get('state')!r}, not materialised")
        require(nonempty_text(pi.get("starts_on")), f"PI {cid} has no starts_on")
        require(nonempty_text(pi.get("ends_on")), f"PI {cid} has no ends_on")
        require(is_uuid(pi.get("tranche_id")), f"PI {cid} has no tranche_id")
        meta = pi.get("meta") if isinstance(pi.get("meta"), dict) else {}
        require(is_uuid(meta.get("board_id")), f"PI {cid} has no meta.board_id")
        require(nonempty_text(meta.get("card_type_code")), f"PI {cid} has no meta.card_type_code")
        snapshot_row = msp_pis.get(cid)
        require(snapshot_row is not None, f"PI {cid} is missing from msp.json")
        require(snapshot_row.get("state") == "materialised", f"snapshot PI {cid} is not materialised")
        matches = [
            row
            for row in approved_pi
            if cid in approval_target(row)
            and approval_is_approved_without_self(row)
            and any(
                d.get("decided_by_kind") == "human"
                for d in approved_decisions(row)
            )
        ]
        require(
            matches,
            f"PI {cid} has no approved human cadences.approve_plan gate with decisions",
        )
    return "19 PI cadences materialised with timebox/tranche/board metadata and 19 human approvals"


def check_p1_2() -> str:
    msp = load_live("msp.json")
    arch = load_live("architecture.json")
    require(isinstance(msp, dict), "msp.json is not an object")
    require(isinstance(arch, dict), "architecture.json is not an object")
    concepts = [
        "pi_objectives",
        "pi_risks",
        "pi_confidence_votes",
        "teams",
        "tranche_teams",
        "features",
        "epics",
        "strategic_themes",
        "value_stream_budgets",
    ]
    for concept in concepts:
        rows = msp.get(concept)
        require(isinstance(rows, list) and len(rows) > 0, f"msp.{concept} is empty")
    nfrs = arch.get("nonfunctional_requirements")
    require(isinstance(nfrs, list) and len(nfrs) > 0, "architecture.nonfunctional_requirements is empty")
    pi_ids = {row.get("id") for row in msp.get("cadences", []) if row.get("kind") == "pi"}
    require(all(is_uuid(row.get("cadence_id")) and row.get("cadence_id") in pi_ids for row in msp["pi_objectives"]), "a PI objective is not linked to a PI cadence")
    require(all(is_uuid(row.get("cadence_id")) and row.get("cadence_id") in pi_ids for row in msp["pi_risks"]), "a PI risk is not linked to a PI cadence")
    require(all(is_uuid(row.get("cadence_id")) and row.get("cadence_id") in pi_ids for row in msp["pi_confidence_votes"]), "a PI confidence vote is not linked to a PI cadence")
    tranche_ids = {row.get("id") for row in msp.get("tranches", [])}
    team_ids = {row.get("id") for row in msp.get("teams", [])}
    require(any(is_uuid(row.get("tranche_id")) and row.get("team_id") in team_ids for row in msp["tranche_teams"]), "tranche_teams does not link a team to a tranche")
    require(all(row.get("tranche_id") in tranche_ids for row in msp["tranche_teams"]), "a tranche_team references an unknown tranche")
    require(all(row.get("tranche_id") in tranche_ids for row in msp["features"]), "a feature references an unknown tranche")
    require(all(row.get("epic_id") in {e.get("id") for e in msp.get("epics", [])} or row.get("epic_id") is None for row in msp["features"]), "a feature references an unknown epic")
    require(all(row.get("team_id") in team_ids or row.get("team_id") is None for row in msp["features"]), "a feature references an unknown team")
    require(all(is_uuid(row.get("portfolio_id")) for row in msp["epics"]), "an epic has no portfolio_id")
    require(all(is_uuid(row.get("portfolio_id")) for row in msp["strategic_themes"]), "a strategic theme has no portfolio_id")
    stream_ids = {row.get("id") for row in msp.get("value_streams", [])}
    require(all(row.get("value_stream_id") in stream_ids for row in msp["value_stream_budgets"]), "a value_stream_budget references an unknown value stream")
    feature_ids = {row.get("id") for row in msp.get("features", [])}
    for nfr in nfrs:
        scope_ids = [nfr.get(k) for k in ("programme_id", "project_id", "feature_id") if nfr.get(k)]
        require(len(scope_ids) == 1, f"NFR {nfr.get('id')} does not name exactly one scope")
        if nfr.get("feature_id"):
            require(nfr.get("feature_id") in feature_ids, f"NFR {nfr.get('id')} references an unknown feature")
    return "all ten SAFe concepts populated and linked on the live snapshot/read-backs"


def check_p1_3() -> str:
    msp = load_live("msp.json")
    require(isinstance(msp, dict), "msp.json is not an object")
    credits = msp.get("demo_credits")
    require(isinstance(credits, list) and len(credits) >= 216, f"demo_credits has {len(credits) if isinstance(credits, list) else 'no'} rows, expected at least 216")
    wbs = {row.get("id"): row for row in msp.get("wbs_nodes", [])}
    demo_cadences = {row.get("id") for row in msp.get("cadences", []) if row.get("kind") == "demo"}
    for credit in credits:
        require(is_uuid(credit.get("id")), f"demo credit id is not a UUID: {credit}")
        require(credit.get("cadence_id") in demo_cadences, f"demo credit {credit.get('id')} names a non-demo cadence")
        deliverable = wbs.get(credit.get("deliverable_id"))
        require(deliverable is not None, f"demo credit {credit.get('id')} names an unknown deliverable")
        require(deliverable.get("status") == "accepted", f"demo credit {credit.get('id')} credits an unaccepted deliverable")
        typed_evidence(credit.get("evidence"))
        require(typed_evidence(deliverable.get("evidence")), f"deliverable {deliverable.get('id')} evidence is untyped")
    approvals = items_of(load_live("approvals.json"))
    approved_ids = {row.get("id") for row in approvals if row.get("gate") == "cadences.demo"}
    for credit in credits:
        require(credit.get("id") in approved_ids, f"demo credit {credit.get('id')} is not a cadences.demo approval row")
    credit_lists = load_live("credit-lists.json")
    require(isinstance(credit_lists, dict), "credit-lists.json must map cadence_id to credit_list output")
    by_cadence: dict[str, list[dict]] = {}
    for credit in credits:
        by_cadence.setdefault(credit["cadence_id"], []).append(credit)
    for cadence_id, snapshot_credits in by_cadence.items():
        require(cadence_id in credit_lists, f"credit-lists.json has no read-back for demo cadence {cadence_id}")
        action_credits = items_of(credit_lists[cadence_id])
        snapshot_map = {row.get("id"): row for row in snapshot_credits}
        action_map = {row.get("id"): row for row in action_credits}
        require(set(snapshot_map) == set(action_map), f"credit_list for {cadence_id} disagrees with snapshot ids")
        for credit_id, snap in snapshot_map.items():
            act = action_map[credit_id]
            require(act.get("cadence_id") == snap.get("cadence_id") == cadence_id, f"credit {credit_id} cadence differs")
            require(act.get("deliverable_id") == snap.get("deliverable_id"), f"credit {credit_id} deliverable differs")
            require(act.get("evidence") == snap.get("evidence"), f"credit {credit_id} evidence differs")
    return f"{len(credits)} demo credits reconcile snapshot and cadences.credit_list on cadences.demo approvals"


def check_p1_4() -> str:
    msp = load_live("msp.json")
    require(isinstance(msp, dict), "msp.json is not an object")
    retros = [row for row in msp.get("cadences", []) if row.get("kind") == "retro"]
    require(len(retros) >= 15, f"expected at least 15 retro cadences, saw {len(retros)}")
    closed = {row.get("id") for row in retros if row.get("state") == "closed"}
    require(len(closed) == len(retros), f"retro cadences not closed: {[r.get('id') for r in retros if r.get('state') != 'closed']}")
    lessons = msp.get("lessons", [])
    require(isinstance(lessons, list), "live snapshot lessons is not an array")
    # The snapshot carries every lesson row: retro lessons (source retro) and programme
    # proposals (source propose) are the retro record; execution lessons are raised by failed
    # runs and carry no retro. Only the retro-derived lessons must belong to a closed retro.
    retro_lessons = [row for row in lessons if row.get("source") in ("retro", "propose")]
    require(len(retro_lessons) >= 15, "live snapshot carries no retro lessons")
    orphans = [row.get("id") for row in retro_lessons if not row.get("cadence_id") or row.get("cadence_id") not in closed]
    require(not orphans, f"retro lessons not attached to a closed retro: {orphans}")
    return f"{len(retros)} retros closed; {len(retro_lessons)} retro lessons all belong to closed retros"


def check_p1_5() -> str:
    msp = load_live("msp.json")
    require(isinstance(msp, dict), "msp.json is not an object")
    refinements = [row for row in msp.get("cadences", []) if row.get("kind") == "refinement"]
    require(len(refinements) >= 1, "live snapshot has no refinement cadence")
    stale = [row.get("id") for row in refinements if row.get("state") != "materialised"]
    require(not stale, f"refinement cadences are not materialised: {stale}")
    return f"{len(refinements)} refinement cadences materialised; shared implementation proved by the Rust test"


def validate_review_evidence(evidence: object, label: str) -> None:
    require(isinstance(evidence, dict), f"{label}: evidence is not an object")
    for key in ("baselines", "benefit_status", "risk_register", "blueprint_alignment"):
        ids = evidence.get(key)
        require(isinstance(ids, list) and len(ids) > 0, f"{label}: evidence.{key} is missing/empty")
        require(all(is_uuid(item) for item in ids), f"{label}: evidence.{key} contains a non-UUID id")
    flat = evidence.get("snapshot_sha")
    nested = None
    if isinstance(evidence.get("snapshot"), dict):
        nested = evidence["snapshot"].get("git_sha")
    require(is_git_sha(flat) or is_git_sha(nested), f"{label}: evidence has no pinned snapshot_sha")


def check_p2_1() -> str:
    msp = load_live("msp.json")
    art = load_live("artefacts.json")
    require(isinstance(msp, dict) and isinstance(art, dict), "msp.json/artefacts.json must be objects")
    reviews = msp.get("tranche_reviews")
    require(isinstance(reviews, list) and len(reviews) >= 17, f"expected at least 17 tranche reviews, saw {len(reviews) if isinstance(reviews, list) else 'no'}")
    docs = {row.get("id"): row for row in art.get("documents", []) if isinstance(row, dict)}
    action_reviews = items_of(load_live("tranche-review-list.json"))
    action_by_id = {row.get("id"): row for row in action_reviews}
    require(len(action_reviews) >= 17, f"tranche review read-back has {len(action_reviews)} rows, expected at least 17")
    approvals = items_of(load_live("approvals.json"))
    tranches: set[str] = set()
    for review in reviews:
        rid = review.get("id")
        tranche_id = review.get("tranche_id")
        require(is_uuid(rid) and is_uuid(tranche_id), f"review has no UUID id/tranche_id: {review}")
        tranches.add(tranche_id)
        validate_review_evidence(review.get("evidence"), f"review {rid}")
        doc_id = review.get("document_id")
        require(is_uuid(doc_id), f"review {rid} carries no document_id")
        doc = docs.get(doc_id)
        require(doc is not None, f"review {rid} document {doc_id} is missing from artefacts")
        require(doc.get("published_at"), f"review {rid} document {doc_id} is not published (the snapshot carries active published documents only)")
        require(doc.get("category") == "tranche-review", f"review {rid} document {doc_id} category is {doc.get('category')!r}")
        action_row = action_by_id.get(rid)
        require(action_row is not None, f"tranche-review-list.json is missing review {rid}")
        require(action_row.get("document_id") == doc_id, f"action review {rid} document_id differs from snapshot")
        validate_review_evidence(action_row.get("evidence"), f"action review {rid}")
    for tranche_id in tranches:
        target = f"tranche/{tranche_id}/review"
        matches = [
            row
            for row in approvals
            if row.get("gate") == "tranches.review"
            and target in approval_target(row)
            and approval_is_approved_without_self(row)
        ]
        require(matches, f"reviewed tranche {tranche_id} has no approved tranches.review gate with a distinct approver")
    return f"{len(reviews)} tranche reviews carry 4-class UUID evidence, pinned sha, published document and approved gates"


def benefit_missing_groups(profile: dict) -> list[str]:
    missing: list[str] = []
    if not nonempty_text(profile.get("reference")):
        missing.append("identification_and_purpose: reference")
    if not nonempty_text(profile.get("description")):
        missing.append("identification_and_purpose: description")
    if not nonempty_text(profile.get("category")):
        missing.append("identification_and_purpose: category")
    if not (isinstance(profile.get("objectives"), list) and profile["objectives"]):
        missing.append("identification_and_purpose: objectives")
    if not nonempty_text(profile.get("observable_outcome")):
        missing.append("identification_and_purpose: observable_outcome")
    if not (isinstance(profile.get("kpis"), list) and profile["kpis"]):
        missing.append("performance: kpis")
    if not present_value(profile.get("baseline")):
        missing.append("performance: baseline")
    if not present_value(profile.get("target")):
        missing.append("performance: target")
    if not nonempty_text(profile.get("measurement_method")):
        missing.append("performance: measurement_method")
    if not present_value(profile.get("cost")):
        missing.append("cost: cost")
    if not (isinstance(profile.get("capabilities"), list) and profile["capabilities"]):
        missing.append("conditions: capabilities")
    if not (isinstance(profile.get("preconditions"), list) and profile["preconditions"]):
        missing.append("conditions: preconditions")
    if not (isinstance(profile.get("risks"), list) and profile["risks"]):
        missing.append("uncertainty_and_dependencies: risks")
    if not is_uuid(profile.get("owner_job_id")):
        missing.append("responsibility_and_attribution: owner_job_id")
    if not is_uuid(profile.get("benefit_owner_job_id")):
        missing.append("responsibility_and_attribution: benefit_owner_job_id")
    if not nonempty_text(profile.get("operational_area")):
        missing.append("responsibility_and_attribution: operational_area")
    return missing


def check_p2_2() -> str:
    msp = load_live("msp.json")
    require(isinstance(msp, dict), "msp.json is not an object")
    profiles = msp.get("benefit_profiles")
    require(isinstance(profiles, list) and len(profiles) >= 13, f"expected at least 13 benefit profiles, saw {len(profiles) if isinstance(profiles, list) else 'no'}")
    register = {row.get("id"): row for row in msp.get("register_items", []) if isinstance(row, dict)}
    benefit_rows = {rid for rid, row in register.items() if row.get("kind") == "benefit"}
    for profile in profiles:
        pid = profile.get("id")
        reg_id = profile.get("register_item_id")
        require(is_uuid(reg_id) and reg_id in benefit_rows, f"benefit {profile.get('reference')} is not linked to a kind='benefit' register row")
        missing = benefit_missing_groups(profile)
        require(not missing, f"benefit {profile.get('reference')} is incomplete: {missing}")
    action_items = items_of(load_live("benefits-list.json"))
    action_by_id = {row.get("id"): row for row in action_items}
    approvals = items_of(load_live("approvals.json"))
    for profile in profiles:
        pid = profile.get("id")
        row = action_by_id.get(pid)
        require(row is not None, f"benefits.list read-back is missing profile {profile.get('reference')}")
        require(row.get("register_item_id") == profile.get("register_item_id"), f"benefits.list register_item_id differs for {profile.get('reference')}")
        require(row.get("status") == profile.get("status"), f"benefits.list status differs for {profile.get('reference')}")
        if profile.get("status") in ("active", "realized"):
            matches = [
                a
                for a in approvals
                if a.get("gate") == "benefit_profile"
                and pid in approval_target(a)
                and approval_is_approved_without_self(a)
            ]
            require(matches, f"active/realized benefit {profile.get('reference')} has no approved benefit_profile gate")
    return f"{len(profiles)} benefit profiles are six-group complete, register-linked and approval-gated"


def check_p2_3() -> str:
    msp = load_live("msp.json")
    art = load_live("artefacts.json")
    require(isinstance(msp, dict) and isinstance(art, dict), "msp.json/artefacts.json must be objects")
    transitions = msp.get("benefit_transitions")
    require(isinstance(transitions, list) and len(transitions) >= 13, f"expected at least 13 benefit transitions, saw {len(transitions) if isinstance(transitions, list) else 'no'}")
    unmeasured = [row.get("id") for row in transitions if not row.get("baseline_measured_at")]
    require(not unmeasured, f"transitions with an unmeasured baseline: {unmeasured}")
    plans = [a for a in art.get("governed_assets", []) if isinstance(a, dict) and a.get("kind") == "benefits_realization_plan"]
    require(plans, "no benefits_realization_plan governed asset in artefacts.json")
    for plan in plans:
        if plan.get("status") == "approved":
            meta = plan.get("meta") if isinstance(plan.get("meta"), dict) else {}
            require(is_uuid(meta.get("post_closure_owner")), f"approved realization plan {plan.get('id')} has no post_closure_owner job id")
    require(any(plan.get("status") == "approved" for plan in plans), "no approved benefits_realization_plan asset")
    readback = unwrap_output(load_live("realization-plan.json"))
    require(isinstance(readback, dict), "realization-plan.json must be an action output object")
    rb_transitions = readback.get("transitions")
    require(isinstance(rb_transitions, list) and len(rb_transitions) > 0, "realization-plan action read-back has no transitions")
    require(all(row.get("baseline_state") == "measured" for row in rb_transitions), "realization-plan read-back still reports a missing baseline")
    return f"{len(transitions)} transitions measured; approved realization plan names a post-closure job"


def status_agrees(status: str, state: str) -> bool:
    if state == "realised":
        return status in ("realized", "active")
    if state == "retired":
        return status in ("retired", "closed")
    return status not in ("realized", "retired")


def check_p2_4() -> str:
    msp = load_live("msp.json")
    require(isinstance(msp, dict), "msp.json is not an object")
    rows = msp.get("benefit_realisation")
    require(isinstance(rows, list) and len(rows) >= 13, f"expected at least 13 benefit_realisation rows, saw {len(rows) if isinstance(rows, list) else 'no'}")
    profiles = {row.get("id"): row for row in msp.get("benefit_profiles", []) if isinstance(row, dict)}
    for row in rows:
        status = row.get("profile_status")
        state = row.get("state")
        require(status is not None, f"benefit_realisation {row.get('reference')} has no profile_status")
        require(status_agrees(status, state), f"benefit {row.get('reference')} status {status!r} disagrees with realisation state {state!r}")
        require(row.get("status_disagreement") is False, f"snapshot marks status disagreement for {row.get('reference')}")
        profile = next((p for p in profiles.values() if p.get("reference") == row.get("reference")), None)
        require(profile is not None, f"benefit_realisation {row.get('reference')} has no profile")
        require(profile.get("status") == status, f"benefit {row.get('reference')} profile status disagrees with realisation row")
    health = load_health()
    require(health["benefits"].get("status_disagreements") == 0, f"programme_health reports {health['benefits'].get('status_disagreements')} status disagreements")
    metrics = unwrap_output(load_live("metrics-programme.json"))
    require(isinstance(metrics, dict), "metrics-programme.json must be an object")
    require(metrics.get("benefit_status_disagreements") == [], f"metrics.programme reports disagreements: {metrics.get('benefit_status_disagreements')}")
    for row in metrics.get("benefits", []):
        require(row.get("status_disagreement") is False, f"metrics row {row.get('reference')} reports a disagreement")
    return f"{len(rows)} benefit profiles agree with their realisation rows and metrics/snapshot report zero disagreements"


def check_p2_5() -> str:
    health = load_health()
    governance = health["governance"]
    gates = governance.get("gates")
    broken_gates = governance.get("broken_gates")
    require(isinstance(gates, list) and gates, "programme_health.governance.gates is empty")
    require(isinstance(broken_gates, list), "programme_health.governance.broken_gates is not an array")
    expected_broken = sorted(
        row["gate"]
        for row in gates
        if int(row.get("decided", 0)) > 0
        and int(row.get("rejected", 0)) == 0
        and int(row.get("refused", 0)) == 0
    )
    require(sorted(str(x) for x in broken_gates) == expected_broken, f"broken_gates {broken_gates} != expected {expected_broken}")
    require(governance.get("broken") == len(expected_broken), "governance.broken count disagrees with broken_gates")
    for row in gates:
        expected_status = "broken" if row["gate"] in expected_broken else "ok"
        require(row.get("status") == expected_status, f"gate {row['gate']} status {row.get('status')} != {expected_status}")
    require(expected_broken, "no gate with decided approvals was reported broken")
    by_gate = {row["gate"]: row for row in gates}
    for gate in ("tranches.review", "benefit_profile"):
        row = by_gate.get(gate)
        require(row is not None, f"governance report has no row for {gate}")
        require(
            gate in expected_broken or int(row.get("refused", 0)) > 0 or int(row.get("rejected", 0)) > 0,
            f"gate {gate} appears healthy without a recorded refusal/rejection",
        )
    return f"governance memo marks {len(expected_broken)} never-refused gate(s) broken and clears on refusals/rejections"


LIVE_CHECKS = {
    "T10P1.1": check_p1_1,
    "T10P1.2": check_p1_2,
    "T10P1.3": check_p1_3,
    "T10P1.4": check_p1_4,
    "T10P1.5": check_p1_5,
    "T10P2.1": check_p2_1,
    "T10P2.2": check_p2_2,
    "T10P2.3": check_p2_3,
    "T10P2.4": check_p2_4,
    "T10P2.5": check_p2_5,
}


def run_scenario(scenario: str, plan: dict, gate_checked: bool) -> tuple[bool, str]:
    check_structural(scenario, plan)
    if not gate_checked:
        check_gate_self_test()
    if not live_present():
        if REQUIRE_LIVE:
            return False, "live read-backs are required (T10_REQUIRE_LIVE=1) but docs/evidence/t10/live/ is empty"
        return True, "offline proof verified; live read-back pending (docs/evidence/t10/live/)"
    missing = [
        name
        for name in plan["scenarios"][scenario].get("live_readbacks", [])
        if not (LIVE_DIR / name).is_file()
    ]
    require(not missing, f"{scenario}: live read-backs missing: {missing}")
    summary = LIVE_CHECKS[scenario]()
    return True, summary


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description="T10 live-governance scenario verifier")
    parser.add_argument("scenario", nargs="?", help="T10P1.1..T10P2.5 or --all")
    parser.add_argument("--all", action="store_true", help="verify all ten scenarios")
    args = parser.parse_args(argv)
    if args.all:
        requested = ALL_IDS
    elif args.scenario:
        if args.scenario not in ALL_IDS:
            print(f"unknown scenario {args.scenario!r}; expected one of {', '.join(ALL_IDS)}", file=sys.stderr)
            return 2
        requested = [args.scenario]
    else:
        parser.error("a scenario id or --all is required")

    plan = load_json_file(PLAN_PATH)
    require(isinstance(plan, dict), "plan.json must be an object")
    require(set(plan.get("scenarios", {})) == set(ALL_IDS), "plan.json scenarios must be exactly T10P1.1..T10P2.5")

    failures = 0
    gate_checked = False
    for scenario in requested:
        try:
            ok, summary = run_scenario(scenario, plan, gate_checked)
            gate_checked = True
        except (CheckFailure, OSError) as error:
            print(f"FAIL: {scenario}: {error}", file=sys.stderr)
            failures += 1
            continue
        if not ok:
            print(f"FAIL: {scenario}: {summary}", file=sys.stderr)
            failures += 1
            continue
        print(f"ok: {scenario} — {summary}")
    return 1 if failures else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
PY
