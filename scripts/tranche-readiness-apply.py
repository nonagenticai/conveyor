#!/usr/bin/env python3
"""Apply a tranche's committed readiness inputs to a record, remapping their ids.

Tranche readiness is ten acts in a fixed order: four `cadences.create`, two
`documents.compose`, two `cadences.update`, `cadences.approve_plan` and
`lessons.propose`. The committed inputs under `docs/evidence/record/inputs/tr<N>/`
carry the *preparation* record's ids; a second record mints new ones, so a naive
replay targets rows that do not exist (measured 2026-11-28: four of the ten inputs
embed ids, and `lessons.propose` additionally requires `{kind:"card"|"run", id}`
evidence, not the path shape an earlier engine accepted).

This applier runs the ten acts against one record, substitutes every id the new
record returned, reads the rows back, and writes the mapping to `--out` so the
execution records what it minted.

Usage:
    python3 scripts/tranche-readiness-apply.py --tranche 12 \
      --inputs docs/evidence/record/inputs/tr12 \
      --bin /tmp/tr12r/conveyor \
      --out docs/evidence/rework/tranche-12/cadences-exec.json
    python3 scripts/tranche-readiness-apply.py --self-test

Environment (as `programme-record.py --local-bin`): `DATABASE_MIGRATE_URL`,
`APP_KEY`, `TENANT` (default `nonagentic`). The record must not already carry the
period's cadence rows; step 0 runs on a record without them.

Exit: 0 all ten acts applied and read back; 1 an act refused or the read-back
disagrees; 2 usage or an unreadable input. This is execution, not evidence: the
real run happens on the private copy that carries the tranche's authorisation.
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path


class Refused(Exception):
    """An act or a read-back the record refused."""


def load(path: Path) -> dict:
    try:
        return json.loads(path.read_text())
    except (OSError, json.JSONDecodeError) as error:
        raise Refused(f"cannot read {path}: {error}") from error


def write(path: Path, value: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=1, sort_keys=True) + "\n")


class Binary:
    """One act through the branch-built binary, on the record its env names."""

    def __init__(self, binary: str, tenant: str) -> None:
        self.binary = binary
        self.tenant = tenant

    def invoke(self, action: str, payload: dict, if_match: int | None = None) -> dict:
        argv = [
            self.binary, "admin", "action", "invoke",
            "--tenant", self.tenant,
            "--name", action,
            "--input", "/dev/stdin",
        ]
        if if_match is not None:
            argv += ["--if-match", str(if_match)]
        completed = subprocess.run(
            argv, input=json.dumps(payload), capture_output=True, text=True, check=False
        )
        if completed.returncode != 0:
            detail = (completed.stderr.strip() or completed.stdout.strip())[:500]
            raise Refused(f"{action} refused: {detail}")
        try:
            return json.loads(completed.stdout)
        except json.JSONDecodeError as error:
            raise Refused(f"{action} returned no JSON: {error}") from error


def apply_acts(transport, inputs: Path, period: str) -> dict:
    """The ten acts, with every minted id substituted into the later payloads."""
    created: dict[str, dict] = {}
    order: list[dict] = []

    def act(action: str, payload: dict, if_match: int | None = None) -> dict:
        result = transport.invoke(action, payload, if_match=if_match)
        order.append({"action": action, "id": result.get("id"), "version": result.get("version")})
        return result

    for kind in ("pi", "refinement", "demo", "retro"):
        created[kind] = act("cadences.create", load(inputs / f"cadence_{period}_{kind}.json"))
    if any(not row.get("id") for row in created.values()):
        raise Refused("a cadences.create returned no id")

    documents: dict[str, dict] = {}
    for key, name in (("pi-plan", "document_pi-plan"), ("pi-objectives", "document_pi-objectives")):
        documents[key] = act("documents.compose", load(inputs / f"{name}_{period}.json"))
    if any(not row.get("id") or not row.get("published_at") for row in documents.values()):
        raise Refused("a documents.compose returned no published id")

    pi_meta = load(inputs / f"cadence_{period}_pi_meta.json")
    pi_meta["id"] = created["pi"]["id"]
    pi_meta["meta"]["pi_plan"]["refinement"]["cadence_id"] = created["refinement"]["id"]
    pi_meta["meta"]["documents"] = {
        "pi-plan": documents["pi-plan"]["id"],
        "pi-objectives": documents["pi-objectives"]["id"],
    }
    act("cadences.update", pi_meta, if_match=created["pi"].get("version"))

    refinement_meta = load(inputs / f"cadence_{period}_refinement_meta.json")
    refinement_meta["id"] = created["refinement"]["id"]
    act("cadences.update", refinement_meta, if_match=created["refinement"].get("version"))

    approve = load(inputs / f"pi-plan_{period}.json")
    approve["cadence_id"] = created["pi"]["id"]
    approved = act("cadences.approve_plan", approve)

    lesson = load(inputs / f"lesson_{period}_k1.json")
    lesson["cadence_id"] = created["retro"]["id"]
    proposed = act("lessons.propose", lesson)
    if int(proposed.get("independent_count") or 0) < 2:
        raise Refused(
            "lessons.propose resolved fewer than two independent evidence refs; "
            "the evidence must name two live cards or runs"
        )

    programme_id = load(inputs / f"cadence_{period}_pi.json")["programme_id"]
    listed = transport.invoke("cadences.list", {"programme_id": programme_id})
    rows = {
        row.get("kind"): row
        for row in listed.get("items") or []
        if row.get("period") == period
    }
    if sorted(rows) != ["demo", "pi", "refinement", "retro"]:
        raise Refused(f"the read-back found {sorted(rows)} for {period}, not all four cadences")
    if not (rows["pi"].get("meta") or {}).get("pi_plan"):
        raise Refused("the pi row's read-back carries no meta.pi_plan")
    if not (rows["pi"].get("meta") or {}).get("documents"):
        raise Refused("the pi row's read-back carries no meta.documents")
    if not (rows["refinement"].get("meta") or {}).get("refinement"):
        raise Refused("the refinement row's read-back carries no meta.refinement")

    return {
        "tranche": int(period.removeprefix("tranche-")),
        "period": period,
        "programme_id": programme_id,
        "ids": {
            "pi": created["pi"]["id"],
            "refinement": created["refinement"]["id"],
            "demo": created["demo"]["id"],
            "retro": created["retro"]["id"],
            "pi-plan": documents["pi-plan"]["id"],
            "pi-objectives": documents["pi-objectives"]["id"],
            "plan_approval": approved.get("approval_id"),
            "lesson": proposed.get("id"),
            "lesson_independent_count": proposed.get("independent_count"),
        },
        "acts": order,
    }


class FakeTransport:
    """The self-test's record: canned rows, and a wall it fails against."""

    def __init__(self) -> None:
        self.calls: list[tuple[str, dict, int | None]] = []
        self.minted = 0

    def invoke(self, action: str, payload: dict, if_match: int | None = None) -> dict:
        self.calls.append((action, payload, if_match))
        if action in ("cadences.create", "documents.compose"):
            self.minted += 1
            row = {"id": f"00000000-0000-7000-8000-{self.minted:012d}", "version": 1}
            if action == "documents.compose":
                row["published_at"] = "2026-01-01T00:00:00Z"
            return row
        if action == "cadences.update":
            return {"id": payload.get("id"), "version": 2}
        if action == "lessons.propose":
            return {"id": f"00000000-0000-7000-8000-{999:012d}", "independent_count": 2}
        if action == "cadences.approve_plan":
            return {"approval_id": f"00000000-0000-7000-8000-{998:012d}"}
        if action == "cadences.list":
            rows = []
            for kind in ("pi", "refinement", "demo", "retro"):
                rows.append(
                    {
                        "kind": kind,
                        "period": "tranche-1",
                        "id": f"fake-{kind}",
                        "meta": {
                            "pi": {"pi_plan": {"scope": ["T15"]}, "documents": {"pi-plan": "x"}},
                            "refinement": {"refinement": {"period": "tranche-1"}},
                        }.get(kind, {}),
                    }
                )
            return {"items": rows}
        raise Refused(f"the self-test did not expect {action}")


def self_test() -> int:
    """Prove the substitution and the order without a record."""
    with tempfile.TemporaryDirectory() as tmp:
        inputs = Path(tmp)
        base_meta = {
            "programme_id": "01a1d039-0d24-7d16-ae52-4841e96ccfac",
            "period": "tranche-1",
            "meta": {"tranche_number": 1},
        }
        for kind in ("pi", "refinement", "demo", "retro"):
            write(inputs / f"cadence_tranche-1_{kind}.json", {**base_meta, "kind": kind})
        for name in ("pi-plan", "pi-objectives"):
            write(
                inputs / f"document_{name}_tranche-1.json",
                {"title": name, "category": name, "unit": "tranche-1", "publishable": True},
            )
        write(
            inputs / "cadence_tranche-1_pi_meta.json",
            {
                "id": "old-pi",
                "meta": {
                    "pi_plan": {"refinement": {"cadence_id": "old-refinement"}},
                    "documents": {"pi-plan": "old-plan", "pi-objectives": "old-objectives"},
                },
            },
        )
        write(
            inputs / "cadence_tranche-1_refinement_meta.json",
            {"id": "old-refinement", "meta": {"refinement": {"period": "tranche-1"}}},
        )
        write(
            inputs / "pi-plan_tranche-1.json",
            {"cadence_id": "old-pi", "decision": "approve", "delegation_ref": "d"},
        )
        write(
            inputs / "lesson_tranche-1_k1.json",
            {
                "cadence_id": "old-retro",
                "finding_key": "k1",
                "statement": "s",
                "evidence": [
                    {"kind": "card", "id": "01a1d3e7-b34b-7ba6-b2a1-8db7796effa2"},
                    {"kind": "card", "id": "01a20ecc-c417-7f7d-b801-1e4f070a3d77"},
                ],
            },
        )
        fake = FakeTransport()
        result = apply_acts(fake, inputs, "tranche-1")
        ids = result["ids"]
        assert result["tranche"] == 1
        assert ids["pi"] != "old-pi" and ids["refinement"] != "old-refinement"
        assert ids["lesson"] and ids["plan_approval"]
        actions = [call[0] for call in fake.calls]
        assert actions[:10] == [
            "cadences.create", "cadences.create", "cadences.create", "cadences.create",
            "documents.compose", "documents.compose", "cadences.update", "cadences.update",
            "cadences.approve_plan", "lessons.propose",
        ], actions
        pi_meta = fake.calls[6][1]
        assert pi_meta["id"] == ids["pi"]
        assert pi_meta["meta"]["pi_plan"]["refinement"]["cadence_id"] == ids["refinement"]
        assert pi_meta["meta"]["documents"] == {
            "pi-plan": ids["pi-plan"], "pi-objectives": ids["pi-objectives"],
        }
        assert fake.calls[6][2] == 1 and fake.calls[7][2] == 1
        approve = fake.calls[8][1]
        assert approve["cadence_id"] == ids["pi"]
        lesson = fake.calls[9][1]
        assert lesson["cadence_id"] == ids["retro"]
        assert all(item["kind"] == "card" and item.get("id") for item in lesson["evidence"])
        print("self-test: the ten acts, the id substitutions and the read-back hold")
        return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--tranche", type=int, help="the tranche number (12 -> period tranche-12)")
    parser.add_argument("--inputs", type=Path, help="the committed readiness inputs directory")
    parser.add_argument("--bin", dest="binary", default=os.environ.get("PROGRAMME_RECORD_BIN"))
    parser.add_argument("--tenant", default=os.environ.get("TENANT") or "nonagentic")
    parser.add_argument("--out", type=Path, help="where to write the minted ids")
    parser.add_argument("--dry-run", action="store_true", help="print the plan; invoke nothing")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()

    if args.self_test:
        return self_test()
    if not args.tranche or not args.inputs or not args.out:
        parser.error("--tranche, --inputs and --out are required (or --self-test)")

    period = f"tranche-{args.tranche}"
    plan = [
        f"cadences.create {period}/{kind}" for kind in ("pi", "refinement", "demo", "retro")
    ] + [
        f"documents.compose {name}" for name in ("pi-plan", "pi-objectives")
    ] + [
        f"cadences.update {period}/pi/meta (ids remapped)",
        f"cadences.update {period}/refinement/meta (ids remapped)",
        f"cadences.approve_plan {period} (new pi id)",
        f"lessons.propose {period}/k1 (new retro id)",
        f"cadences.list {period} (read-back)",
    ]
    if args.dry_run:
        print("\n".join(plan))
        return 0
    if not args.binary:
        parser.error("--bin (or PROGRAMME_RECORD_BIN) is required to apply the plan")

    try:
        result = apply_acts(Binary(args.binary, args.tenant), args.inputs, period)
    except Refused as error:
        print(f"tranche-readiness-apply: {error}", file=sys.stderr)
        return 1
    write(args.out, result)
    print(
        f"tranche-readiness-apply: {period} — ten acts applied, "
        f"{len(result['ids'])} ids written to {args.out}"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
