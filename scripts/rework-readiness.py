#!/usr/bin/env python3
"""Apply a tranche's readiness inputs on a record, minting that record's ids.

The committed inputs under ``docs/evidence/record/inputs/tr<N>/`` were captured from one
application: the pi-meta, plan-approval and lesson payloads embed that record's cadence and
document ids. Replaying them verbatim on another record writes dangling references. This
driver:

  1. lists what the record already carries (cadence rows by kind, the PI documents by
     title/category/unit) and adopts it, so a run interrupted by the known pool-timeout
     trap resumes instead of duplicating rows;
  2. creates the missing cadence rows (pi, refinement, demo, retro), passing If-Match from
     the adopted row's version on every update;
  3. composes the PI documents that are not already present;
  4. rewrites the id-bearing payloads with this record's ids and applies them in dependency
     order: pi meta, refinement meta, plan approval (skipped when the row already left
     ``planned``), lesson;
  5. reads the cadences back, asserts all four ids are present, and writes the state to
     ``--out`` after every act.

Transport: the conveyor binary (``--bin`` or ``$PROGRAMME_RECORD_LOCAL_BIN``) against the
record's database; the caller supplies DATABASE_URL, DATABASE_MIGRATE_URL,
DATABASE_LISTEN_URL and APP_KEY in the environment. ``--dry-run`` prints the plan and
invokes nothing.

Whoever prepares a PI plan cannot approve it (409 ``requester_is_approver``), so a run names two
active tenant members: ``--preparer-id`` performs every act except ``cadences.approve_plan``, and
``--approver-id`` performs that one. The approval runs as a service, so it is a rule's decision
and needs ``--delegation-ref``, the published decision document it acts under. That id replaces
the one in the recorded input, and the run fails unless the decision is stored as ``rule``.

Usage:
  python3 scripts/rework-readiness.py --tranche 11 \
      --preparer-id <uuid> --approver-id <uuid> --delegation-ref <uuid> \
      --inputs docs/evidence/record/inputs/tr11 \
      --out docs/evidence/rework/tranche-11/cadences-exec.json
"""

import argparse
import json
import os
import pathlib
import subprocess
import sys
import tempfile
import uuid

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import delegated_approval  # noqa: E402 - the rule-decision check shared with the other scripts

KINDS = ("pi", "refinement", "demo", "retro")


def require_two_people(preparer, approver):
    """Refuse a run whose PI plan would be approved by the member who prepared it."""
    if not preparer or not approver:
        raise SystemExit("name both --preparer-id and --approver-id: whoever prepares a PI plan "
                         "cannot approve it")
    try:
        same = uuid.UUID(preparer) == uuid.UUID(approver)
    except ValueError as error:
        raise SystemExit(f"--preparer-id and --approver-id must be member ids: {error}")
    if same:
        raise SystemExit("--preparer-id and --approver-id name the same member: whoever prepares "
                         "a PI plan cannot approve it")


def invoke(binary, tenant, action, payload, dry, if_match=None, actor=None):
    if dry:
        print(f"DRY-RUN {action} {json.dumps(payload, ensure_ascii=False)[:160]}")
        return {}
    with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as handle:
        json.dump(payload, handle, ensure_ascii=False)
        path = handle.name
    argv = [binary, "admin", "action", "invoke", "--tenant", tenant, "--name", action,
            "--input", path]
    if actor:
        argv += ["--actor-id", actor]
    if if_match is not None:
        argv += ["--if-match", str(if_match)]
    try:
        proc = subprocess.run(argv, capture_output=True, text=True)
    finally:
        os.unlink(path)
    if proc.returncode != 0:
        raise SystemExit(f"{action} failed ({proc.returncode}): {proc.stderr.strip()[:400]}")
    return json.loads(proc.stdout)


def resolve_evidence(items, snapshot):
    """Resolve a lesson's `rework_key` refs to live card ids from a fresh snapshot."""
    work = None
    for base in (snapshot, os.path.join(snapshot, "data")):
        path = os.path.join(base, "work.json")
        if os.path.exists(path):
            work = json.loads(pathlib.Path(path).read_text())
            break
    if work is None:
        raise SystemExit(f"no work.json under {snapshot}")
    cards = work.get("cards") or []
    resolved = []
    for item in items:
        key = item.get("rework_key")
        if not key:
            resolved.append(item)
            continue
        match = [card for card in cards if card.get("rework_key") == key]
        if not match:
            raise SystemExit(f"the snapshot carries no card with rework_key {key}")
        resolved.append({"kind": "card", "id": match[0]["id"]})
    ids = {item.get("id") for item in resolved if item.get("id")}
    if len(ids) < 2:
        raise SystemExit("the lesson needs two distinct evidence refs")
    return resolved


def write_state(path, state):
    tmp = pathlib.Path(str(path) + ".tmp")
    tmp.write_text(json.dumps(state, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    tmp.replace(path)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--tranche", type=int, required=True)
    parser.add_argument("--inputs", required=True, help="the tr<N> input directory")
    parser.add_argument("--out", required=True, help="the executor state / id map")
    parser.add_argument("--tenant", default="nonagentic")
    parser.add_argument("--bin", default=os.environ.get("PROGRAMME_RECORD_LOCAL_BIN"))
    parser.add_argument("--preparer-id", help="the member who prepares the plan")
    parser.add_argument("--approver-id", help="another member, who approves the plan")
    parser.add_argument("--delegation-ref", help="the published decision the approval acts under")
    parser.add_argument("--snapshot", help="a fresh snapshot dir; resolves lesson card refs")
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args()

    if not args.dry_run and not (args.bin and os.access(args.bin, os.X_OK)):
        raise SystemExit("no record binary: pass --bin or set PROGRAMME_RECORD_LOCAL_BIN")
    if not args.dry_run:
        require_two_people(args.preparer_id, args.approver_id)
        try:
            args.delegation_ref = delegated_approval.require_delegation(args.delegation_ref)
        except ValueError as error:
            raise SystemExit(str(error))

    src = pathlib.Path(args.inputs)
    number = args.tranche
    period = f"tranche-{number}"
    out = pathlib.Path(args.out)

    def payload(name):
        return json.loads((src / name).read_text())

    programme_id = payload(f"cadence_tranche-{number}_pi.json")["programme_id"]

    state = {"tranche": number, "period": period, "inputs": str(src), "tenant": args.tenant,
             "cadences": {}, "documents": {}, "lessons": {}, "actions": []}
    if out.exists():
        state.update(json.loads(out.read_text()))

    def act(action, input_name, output_id):
        state["actions"].append({"action": action, "input": input_name, "id": output_id})
        if not args.dry_run:
            write_state(out, state)

    # ── cadences: adopt what the record carries, create the rest ─────────────────────
    carried = {}
    if not args.dry_run:
        listed = invoke(args.bin, args.tenant, "cadences.list",
                        {"programme_id": programme_id}, False,
                        actor=args.preparer_id).get("items", [])
        carried = {row.get("kind"): row for row in listed if row.get("period") == period}
    for kind in KINDS:
        row = carried.get(kind)
        if row:
            state["cadences"][kind] = {"id": row.get("id"), "version": row.get("version"),
                                       "meta": row.get("meta")}
            act("adopt", f"cadence_tranche-{number}_{kind}.json", row.get("id"))
            print(f"adopt cadence {kind}: {row.get('id')} v{row.get('version')}")
            continue
        name = f"cadence_tranche-{number}_{kind}.json"
        created = invoke(args.bin, args.tenant, "cadences.create", payload(name), args.dry_run,
                         actor=args.preparer_id)
        state["cadences"][kind] = {"id": created.get("id"), "version": created.get("version")}
        act("cadences.create", name, created.get("id"))
        print(f"cadences.create {kind}: {created.get('id')}")

    # ── documents: adopt by title/category/unit, compose the rest ────────────────────
    for path in sorted(src.glob(f"document_*_{period}.json")):
        body = json.loads(path.read_text())
        category = body["category"]
        if not args.dry_run:
            page = invoke(args.bin, args.tenant, "documents.list",
                          {"project_id": body.get("project_id"), "category": category,
                           "unit": body.get("unit"), "limit": 50}, False,
                          actor=args.preparer_id)
            rows = page.get("items", page.get("documents", []))
            match = [d for d in rows if d.get("title") == body.get("title")]
            if match:
                state["documents"][category] = {"id": match[0].get("id"),
                                                "title": match[0].get("title")}
                act("adopt", path.name, match[0].get("id"))
                print(f"adopt document {category}: {match[0].get('id')}")
                continue
        composed = invoke(args.bin, args.tenant, "documents.compose", body, args.dry_run,
                          actor=args.preparer_id)
        state["documents"][category] = {"id": composed.get("id"),
                                        "title": composed.get("title")}
        act("documents.compose", path.name, composed.get("id"))
        print(f"documents.compose {category}: {composed.get('id')}")

    # ── id-bearing payloads, dependency order ────────────────────────────────────────
    pi_id = state["cadences"]["pi"]["id"]

    def apply_update(kind, name, body):
        if state["cadences"][kind].get("meta") == body.get("meta") and not args.dry_run:
            print(f"cadences.update {kind} meta: already applied")
            return
        updated = invoke(args.bin, args.tenant, "cadences.update", body, args.dry_run,
                         if_match=state["cadences"][kind].get("version"),
                         actor=args.preparer_id)
        state["cadences"][kind]["version"] = updated.get(
            "version", state["cadences"][kind].get("version"))
        if updated.get("state"):
            state["cadences"][kind]["state"] = updated.get("state")
        state["cadences"][kind]["meta"] = body.get("meta")
        act("cadences.update", name, state["cadences"][kind]["id"])

    pi_meta = payload(f"cadence_tranche-{number}_pi_meta.json")
    pi_meta["id"] = pi_id
    plan = (pi_meta.get("meta") or {}).get("pi_plan") or {}
    if isinstance(plan.get("refinement"), dict):
        plan["refinement"]["cadence_id"] = state["cadences"]["refinement"]["id"]
    slots = (pi_meta.get("meta") or {}).get("documents") or {}
    for slot in slots:
        if state["documents"].get(slot, {}).get("id"):
            slots[slot] = state["documents"][slot]["id"]
    apply_update("pi", f"cadence_tranche-{number}_pi_meta.json", pi_meta)
    print(f"cadences.update pi meta: {pi_id} v{state['cadences']['pi'].get('version')}")

    refinement_id = state["cadences"]["refinement"]["id"]
    refinement_meta = payload(f"cadence_tranche-{number}_refinement_meta.json")
    refinement_meta["id"] = refinement_id
    apply_update("refinement", f"cadence_tranche-{number}_refinement_meta.json", refinement_meta)
    print(f"cadences.update refinement meta: {refinement_id}")

    if state["cadences"]["pi"].get("state") in (None, "planned"):
        approve = payload(f"pi-plan_{period}.json")
        approve["cadence_id"] = pi_id
        if args.delegation_ref:
            approve["delegation_ref"] = args.delegation_ref
        approved = invoke(args.bin, args.tenant, "cadences.approve_plan", approve, args.dry_run,
                          actor=args.approver_id)
        state["cadences"]["pi"]["state"] = approved.get("state")
        act("cadences.approve_plan", f"pi-plan_{period}.json", pi_id)
        if not args.dry_run:
            problem = delegated_approval.rule_decision_problem(
                lambda body: invoke(args.bin, args.tenant, "approvals.list", body, False,
                                    actor=args.preparer_id),
                approved.get("approval_id"), str(uuid.UUID(args.approver_id)),
                args.delegation_ref)
            if problem:
                raise SystemExit(f"cadences.approve_plan: {problem}")
        print(f"cadences.approve_plan: {pi_id}")
    elif not args.dry_run:
        print(f"cadences.approve_plan: adopted ({state['cadences']['pi'].get('state')})")

    for path in sorted(src.glob(f"lesson_{period}_*.json")):
        lesson = json.loads(path.read_text())
        key = lesson.get("finding_key")
        if state["lessons"].get(key):
            print(f"lessons.propose {key}: adopted ({state['lessons'][key]})")
            continue
        evidence = lesson.get("evidence") or []
        if any(item.get("rework_key") for item in evidence):
            if args.snapshot:
                lesson["evidence"] = resolve_evidence(evidence, args.snapshot)
            elif args.dry_run:
                print("DRY-RUN lesson evidence: rework_key refs need --snapshot")
            else:
                raise SystemExit("lesson evidence carries rework_key refs; pass --snapshot")
        lesson["cadence_id"] = state["cadences"]["retro"]["id"]
        proposed = invoke(args.bin, args.tenant, "lessons.propose", lesson, args.dry_run,
                          actor=args.preparer_id)
        state["lessons"][key] = proposed.get("id")
        act("lessons.propose", path.name, proposed.get("id"))
        print(f"lessons.propose {key}: {proposed.get('id')}")

    if args.dry_run:
        return

    listed = invoke(args.bin, args.tenant, "cadences.list",
                    {"programme_id": programme_id}, False,
                    actor=args.preparer_id).get("items", [])
    rows = [c for c in listed if c.get("period") == period]
    missing = sorted({c["id"] for c in state["cadences"].values()} - {c.get("id") for c in rows})
    if missing:
        raise SystemExit(f"read-back is missing the created cadence id(s): {missing}")
    state["readback"] = [{"id": c.get("id"), "kind": c.get("kind"), "state": c.get("state")}
                         for c in sorted(rows, key=lambda c: str(c.get("kind")))]
    write_state(out, state)
    print(f"wrote {out}: {len(rows)} cadence row(s) at {period}")


if __name__ == "__main__":
    main()
