#!/usr/bin/env python3
"""Derive the tranche-12 review evidence from a snapshot data dir.

Adapted from `docs/evidence/tranche-review/inputs/tr5/evidence.py` (same validated classes and
strictness; the tranche number and members are parameters here). The review row
(`tranches.review`) validates its evidence strictly
(`crates/domain/src/spine.rs::tranche_review_has_evidence` and
`crates/store/src/spine.rs::resolve_tranche_review_evidence_tx`):

  - `baselines`      non-empty array of UUID strings, each an approved
                     management|governance|boundary `programme_baseline` row of the programme;
  - `benefit_status` non-empty array of UUID strings, each a `benefit_profile` (or measurement)
                     of the programme;
  - `risk_register`  non-empty array of UUID strings, each a `risk` `project_register_item`
                     whose project belongs to the programme.

Anything else is descriptive context and rides under `detail` (the validator ignores it).
Exit 2 when a class is empty — a review with an empty class would be refused.

Usage:
    evidence.py SNAPSHOT [--tranche 12] [--members T15] [--exit EXIT_JSON] [--audit AUDIT_JSON]

`--exit` is the JSON written by `scripts/check-tranche-exit.py --json-out`; when given, its
member states ride under `detail.exit`. Never pass a stale exit: the review consumes an exit at
the same snapshot sha as the evidence — a mismatched sha, a wrong tranche or a non-ready exit is
refused here, not 409ed at the live act.

`--audit` is the `conformance-gap-register.json` written by
`scripts/audit-programme-conformance.py --report`; when given, the member zero-open counts ride
under `detail.zero_open` and any open member package is refused (the review premise).
"""
import argparse
import hashlib
import json
import re
import sys
from pathlib import Path


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("snapshot", help="snapshot data dir (programme.json, msp.json, manifest.json)")
    parser.add_argument("--tranche", type=int, default=12)
    parser.add_argument("--members", default="T15", help="comma-separated member project keys")
    parser.add_argument("--exit", dest="exit_json", default=None,
                        help="check-tranche-exit.py --json-out file at the same snapshot sha")
    parser.add_argument("--audit", dest="audit_json", default=None,
                        help="audit-programme-conformance.py --report output "
                             "(conformance-gap-register.json) at the same snapshot sha")
    args = parser.parse_args()

    snap = Path(args.snapshot)
    members = [m for m in args.members.split(",") if m]
    tranche = args.tranche

    prog = json.loads((snap / "programme.json").read_text())
    msp = json.loads((snap / "msp.json").read_text())
    manifest_bytes = (snap / "manifest.json").read_bytes()
    manifest = json.loads(manifest_bytes)
    # `tranches.review` 422s unless the evidence pins a 40-hex sha (the store's `is_git_sha`).
    # A snapshot stamped with anything else can never be reviewed, so fail before the live act.
    manifest_sha = manifest.get("git_sha")
    if not isinstance(manifest_sha, str) or not re.fullmatch(r"[0-9a-f]{40}", manifest_sha):
        print("evidence: manifest git_sha is not a 40-hex sha: %r" % (manifest_sha,),
              file=sys.stderr)
        return 2

    row = prog["programme"]
    if isinstance(row, list):
        if not row:
            print("evidence: programme.json carries no programme row", file=sys.stderr)
            return 2
        row = row[0]
    programme_id = row["id"]
    id2key = {p["id"]: p["key"] for p in prog["projects"]}

    # ── the three validated classes ─────────────────────────────────────────────────────
    baseline_ids = [
        b["id"] for b in msp.get("programme_baselines", [])
        if b.get("programme_id") == programme_id
        and b.get("kind") in ("management", "governance", "boundary")
        and b.get("approved_by")
    ]
    benefit_ids = [
        p["id"] for p in msp.get("benefit_profiles", [])
        if p.get("programme_id") == programme_id
    ]
    # The store resolves a cited risk by `project.programme_id`
    # (`resolve_tranche_review_evidence_tx`), so the class is the programme's risk register;
    # the members' own register rows ride under `detail.risk.member_register`. A member-only
    # filter refuses a review whose members carry no `risk` rows (measured on tranche 5,
    # 2026-11-29).
    programme_project_ids = {p["id"] for p in prog["projects"]}
    risk_ids = [
        r["id"] for r in msp.get("register_items", [])
        if r.get("kind") == "risk" and r.get("project_id") in programme_project_ids
    ]
    for name, ids in (("baselines", baseline_ids), ("benefit_status", benefit_ids),
                      ("risk_register", risk_ids)):
        if not ids:
            print("evidence class %r is empty; the review would be refused" % name,
                  file=sys.stderr)
            return 2

    # ── descriptive context (not validated) ────────────────────────────────────────────
    project_baselines = {k: [] for k in members}
    for b in msp.get("project_baselines", []):
        key = id2key.get(b.get("project_id"))
        if key in project_baselines:
            project_baselines[key].append({"id": b["id"], "kind": b.get("kind"),
                                           "approved": bool(b.get("approved_by"))})

    profiles = msp.get("benefit_profiles", [])
    realisation = msp.get("benefit_realisation") or []
    items = msp.get("register_items", [])
    risks = [x for x in items if x.get("kind") == "risk"]
    member_register = {key: {} for key in members}
    for x in items:
        key = id2key.get(x.get("project_id"))
        if key in member_register:
            kind = str(x.get("kind"))
            member_register[key][kind] = member_register[key].get(kind, 0) + 1

    tranches = msp.get("tranches", [])

    def tranche_row(number: int) -> dict:
        found = next((t for t in tranches if t.get("number") == number), {})
        return {"id": found.get("id"), "state": found.get("state"), "number": found.get("number")}

    cadences = [c for c in msp.get("cadences", []) if c.get("period") == "tranche-%d" % tranche]

    detail = {
        "project_baselines": project_baselines,
        "benefit": {
            "profiles": len(profiles),
            "active": [p.get("reference") for p in profiles if p.get("status") == "active"],
            "draft": [p.get("reference") for p in profiles if p.get("status") == "draft"],
            "measurements": sum(1 for r in realisation if r.get("latest_post")),
            "realisation_rows": len(realisation),
        },
        "risk": {
            "rows": len(items),
            "risks": len(risks),
            "open": sum(1 for x in items if x.get("status") == "open"),
            "member_register": member_register,
        },
        "programme_id": programme_id,
        "tranche_%d" % tranche: tranche_row(tranche),
        "tranche_%d" % (tranche + 1): tranche_row(tranche + 1),
        "cadences": [{"id": c.get("id"), "kind": c.get("kind"), "state": c.get("state")}
                     for c in cadences],
    }
    if args.exit_json:
        exit_doc = json.loads(Path(args.exit_json).read_text())
        if exit_doc.get("snapshot_sha") != manifest_sha:
            print("evidence: the exit was measured at %r, the snapshot is %r; the review must "
                  "consume one snapshot"
                  % (exit_doc.get("snapshot_sha"), manifest_sha), file=sys.stderr)
            return 2
        if exit_doc.get("tranche") != tranche:
            print("evidence: the exit is for tranche %r, not %r"
                  % (exit_doc.get("tranche"), tranche), file=sys.stderr)
            return 2
        if exit_doc.get("ready") is not True:
            print("evidence: the exit is not ready (%r); the review premise fails"
                  % (exit_doc.get("ready"),), file=sys.stderr)
            return 2
        detail["exit"] = {
            "snapshot_sha": exit_doc.get("snapshot_sha"),
            "ready": exit_doc.get("ready"),
            "members": {m.get("key"): {"state": m.get("state"), "reason": m.get("reason")}
                        for m in exit_doc.get("members", [])},
        }

    # The review's premise is a zero-open member register at the same snapshot (owner decision
    # 2026-11-27: any severity). Count the audit report's gaps whose subject is the member key;
    # the audit's member-scoped rules (mandatory_artefacts, contract_missing,
    # project_in_unauthorised_tranche, ...) name the project key as the subject.
    if args.audit_json:
        audit = json.loads(Path(args.audit_json).read_text())
        audit_sha = (audit.get("snapshot") or {}).get("git_sha")
        if audit_sha != manifest_sha:
            print("evidence: the audit was measured at %r, the snapshot is %r; the review must "
                  "consume one snapshot" % (audit_sha, manifest_sha), file=sys.stderr)
            return 2
        gaps = audit.get("gaps")
        if not isinstance(gaps, list):
            print("evidence: the audit is not calculated: %s; zero open is unknown"
                  % (audit.get("reason") or "it has no gap list"), file=sys.stderr)
            return 2
        zero_open = {m: sum(1 for g in gaps if g.get("subject") == m) for m in members}
        open_members = {m: n for m, n in zero_open.items() if n}
        if open_members:
            print("evidence: open audit packages at %s: %s; the review premise is zero open"
                  % (manifest_sha,
                     ", ".join("%s=%d" % (m, n) for m, n in sorted(open_members.items()))),
                  file=sys.stderr)
            return 2
        zero_open["measured_by"] = "audit-programme-conformance.py --snapshot <fresh> --report"
        zero_open["programme_counts"] = audit.get("counts") or {}
        detail["zero_open"] = zero_open

    print(json.dumps({
        "snapshot_sha": manifest_sha,
        "snapshot_manifest_sha256": hashlib.sha256(manifest_bytes).hexdigest(),
        "snapshot_migration": manifest.get("migration"),
        "baselines": baseline_ids,
        "benefit_status": benefit_ids,
        "risk_register": risk_ids,
        "detail": detail,
    }, indent=1))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
