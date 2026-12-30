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

Each `documents.compose` writes a draft — creation is never publication (conveyor#2083) — and
each draft is then published through the governed sequence in `publish_gate.py`: under an
approved `documents.publish` decision the publish succeeds and `published_at` is asserted;
with none the gate is opened (or reused) for `document/<id>`, the shared AWAIT line names the
approval, and the document is recorded as awaiting. A person decides; this script never
decides.

Whoever prepares a PI plan cannot approve it (409 `requester_is_approver`), so the run names two
active tenant members: `--preparer-id` performs every act except `cadences.approve_plan`, and
`--approver-id` performs that one. The same id twice is refused before the first act.

The approval runs as a service, so it is a rule's decision and needs `--delegation-ref`, the
published decision document it acts under. That id replaces the one in the recorded input, and
the stored decision is read back: anything but `rule` under that document fails the run.

Usage:
    python3 scripts/tranche-readiness-apply.py --tranche 12 \
      --preparer-id <uuid> --approver-id <uuid> --delegation-ref <uuid> \
      --inputs docs/evidence/record/inputs/tr12 \
      --bin /tmp/tr12r/conveyor \
      --out docs/evidence/rework/tranche-12/cadences-exec.json
    python3 scripts/tranche-readiness-apply.py --self-test

Environment (as `programme-record.py --local-bin`): `DATABASE_MIGRATE_URL`,
`APP_KEY`, `TENANT` (default `nonagentic`). The record must not already carry the
period's cadence rows; step 0 runs on a record without them.

Exit: 0 the ten acts applied and read back — a document left awaiting its publish decision is
recorded in `--out`, not a failure; 1 an act refused or the read-back disagrees; 2 usage or an
unreadable input. This is execution, not evidence: the real run happens on the private copy
that carries the tranche's authorisation.
"""

from __future__ import annotations

import argparse
import contextlib
import io
import json
import os
import subprocess
import sys
import tempfile
import uuid
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
import delegated_approval  # noqa: E402 - the rule-decision check shared with the other scripts
import publish_gate  # noqa: E402 - the governed publish sequence shared with the other scripts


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


def two_people(preparer: str | None, approver: str | None) -> tuple[str, str]:
    """The plan's preparer and its approver, as two different member ids."""
    if not preparer or not approver:
        raise Refused(
            "name both --preparer-id and --approver-id: whoever prepares a PI plan cannot "
            "approve it"
        )
    try:
        ids = (str(uuid.UUID(preparer)), str(uuid.UUID(approver)))
    except ValueError as error:
        raise Refused(f"--preparer-id and --approver-id must be member ids: {error}") from error
    if ids[0] == ids[1]:
        raise Refused(
            "--preparer-id and --approver-id name the same member: whoever prepares a PI plan "
            "cannot approve it"
        )
    return ids


class Binary:
    """One act through the branch-built binary, on the record its env names.

    The approver performs `cadences.approve_plan`; the preparer performs everything else.
    """

    def __init__(
        self, binary: str, tenant: str, preparer: str | None, approver: str | None
    ) -> None:
        self.binary = binary
        self.tenant = tenant
        self.preparer, self.approver = two_people(preparer, approver)

    def argv(self, action: str, if_match: int | None = None) -> list[str]:
        actor = self.approver if action == "cadences.approve_plan" else self.preparer
        argv = [
            self.binary, "admin", "action", "invoke",
            "--tenant", self.tenant,
            "--name", action,
            "--input", "/dev/stdin",
            "--actor-id", actor,
        ]
        if if_match is not None:
            argv += ["--if-match", str(if_match)]
        return argv

    def invoke(self, action: str, payload: dict, if_match: int | None = None) -> dict:
        argv = self.argv(action, if_match)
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


def attempt(transport, action: str, payload: dict, if_match: int | None = None) -> dict:
    """One act that may be refused: the engine's own `(status, detail)`, or the refusal.

    The transport's refusal text embeds the operator CLI's `<action> refused (<status>):
    <detail>` line (the shape `publish_gate.engine_refusal` parses); an error that names no
    status is not a gate refusal and is re-raised unchanged.
    """
    try:
        return transport.invoke(action, payload, if_match=if_match)
    except Refused as error:
        refused = publish_gate.engine_refusal(str(error))
        if refused is None:
            raise
        raise publish_gate.Refused(*refused) from error


def publish_document(transport, document: dict, *, key: str, period: str) -> dict:
    """Publish one composed draft through the governed sequence (conveyor#2083).

    The publish attempt IS the approved-gate check: a 409 naming the missing decision opens
    (or reuses) the `documents.publish` request for `document/<id>`, the shared AWAIT line is
    printed and the document is returned as awaiting. A publish that succeeds keeps the
    original assertion — it must report `published_at`. A person decides; never this script.
    """
    document_id = str(document["id"])
    description = f"Publish the tranche readiness {key} document for {period} ({document_id})."

    def publish() -> dict:
        return attempt(
            transport, "documents.publish", {"id": document_id, "publish": True},
            if_match=document.get("version"),
        )

    def request_approval(payload: dict) -> dict:
        return attempt(transport, "approvals.request", payload)

    try:
        outcome, row = publish_gate.governed_publish(
            document_id,
            publish=publish,
            list_approvals=lambda payload: transport.invoke("approvals.list", payload),
            request_approval=request_approval,
            key=period, category=key, description=description,
            not_before=document.get("updated_at"),
        )
    except publish_gate.Refused as refused:
        raise Refused(f"documents.publish: {refused}") from refused
    if outcome == "published" and not row.get("published_at"):
        raise Refused(f"documents.publish: {document_id} returned no published_at")
    state: dict = {"id": document_id, "status": outcome}
    if outcome == "awaiting":
        state["approval_id"] = str(row.get("approval_id"))
    else:
        state["published_at"] = row.get("published_at")
    return state


def apply_acts(transport, inputs: Path, period: str, approver: str, delegation: str) -> dict:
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
    publishes: dict[str, dict] = {}
    for key, name in (("pi-plan", "document_pi-plan"), ("pi-objectives", "document_pi-objectives")):
        payload = load(inputs / f"{name}_{period}.json")
        # conveyor#2083: creation is never publication. The recorded inputs were composed
        # public; the replay strips the flag (a compose carrying it is refused 409
        # `publish_requires_gate`) and the governed publish below is the one path public.
        payload.pop("publishable", None)
        document = act("documents.compose", payload)
        if not document.get("id"):
            raise Refused("a documents.compose returned no id")
        documents[key] = document
        publishes[key] = publish_document(transport, document, key=key, period=period)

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
    approve["delegation_ref"] = delegation
    approved = act("cadences.approve_plan", approve)
    problem = delegated_approval.rule_decision_problem(
        lambda payload: transport.invoke("approvals.list", payload),
        approved.get("approval_id"), approver, delegation,
    )
    if problem:
        raise Refused(f"cadences.approve_plan: {problem}")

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
        "documents": publishes,
        "acts": order,
    }


class FakeTransport:
    """The self-test's record: canned rows, and the publish gate the engine enforces.

    `documents.compose` refuses `publishable: true` (409 `publish_requires_gate`) and always
    creates a draft; `documents.publish` refuses a draft with no approved
    `documents.publish` gate for `document/<id>`. `approved=True` models the approver's
    decision already recorded for a new row (the state a publish attempt finds after the
    gate was decided); `publish_reports=False` models a publish that returns no
    `published_at`, so the kept assertion is proven to fire.
    """

    def __init__(
        self, *, approved: bool = False, publish_reports: bool = True, stored_kind: str = "rule"
    ) -> None:
        self.stored_kind = stored_kind
        self.calls: list[tuple[str, dict, int | None]] = []
        self.minted = 0
        self.documents: dict[str, dict] = {}
        self.approvals: list[dict] = []
        self.approved = approved
        self.publish_reports = publish_reports

    def _id(self, number: int) -> str:
        return f"00000000-0000-7000-8000-{number:012d}"

    def invoke(self, action: str, payload: dict, if_match: int | None = None) -> dict:
        self.calls.append((action, payload, if_match))
        if action == "cadences.create":
            self.minted += 1
            return {"id": self._id(self.minted), "version": 1}
        if action == "documents.compose":
            if payload.get("publishable"):
                raise Refused(
                    "documents.compose refused (409): publish_requires_gate: create the "
                    "output as a draft, request publish, and publish under the approved "
                    "`documents.publish` decision"
                )
            self.minted += 1
            document_id = self._id(self.minted)
            self.documents[document_id] = {
                "id": document_id,
                "version": 1,
                "updated_at": "2026-01-01T00:00:00Z",
                "published_at": None,
            }
            if self.approved:
                self.approvals.append(
                    {
                        "id": f"approval-{len(self.approvals) + 1}",
                        "gate": publish_gate.GATE,
                        "kind": "gate",
                        "target": publish_gate.target_for(document_id),
                        "status": "approved",
                        "created_at": "2026-01-01T00:00:01Z",
                    }
                )
            return dict(self.documents[document_id])
        if action == "documents.publish":
            document = self.documents.get(str(payload.get("id")))
            if document is None:
                raise Refused(f"documents.publish refused (404): no document {payload.get('id')}")
            target = publish_gate.target_for(document["id"])
            decided = any(
                row.get("gate") == publish_gate.GATE
                and row.get("target") == target
                and row.get("status") == "approved"
                for row in self.approvals
            )
            if payload.get("publish") and not decided:
                raise Refused(
                    "documents.publish refused (409): documents.publish: document "
                    f"{document['id']} has no completed approving decision; an approved "
                    f"`documents.publish` gate for `{target}` is required"
                )
            document["version"] = int(document["version"]) + 1
            if self.publish_reports:
                document["published_at"] = "2026-01-01T00:00:02Z"
            return dict(document)
        if action == "approvals.list":
            status = payload.get("status")
            items = [
                dict(row) for row in self.approvals
                if status is None or row.get("status") == status
            ]
            return {"items": items, "next_cursor": None}
        if action == "approvals.request":
            target = payload.get("target")
            if any(
                row.get("target") == target and row.get("status") == "pending"
                for row in self.approvals
            ):
                raise Refused("approvals.request refused (409): a pending gate exists")
            row = {
                "id": f"approval-{len(self.approvals) + 1}",
                "gate": payload.get("gate"),
                "kind": payload.get("kind"),
                "target": target,
                "status": "pending",
                "created_at": "2026-01-01T00:00:01Z",
            }
            self.approvals.append(row)
            return dict(row)
        if action == "cadences.update":
            return {"id": payload.get("id"), "version": 2}
        if action == "lessons.propose":
            return {"id": self._id(999), "independent_count": 2}
        if action == "cadences.approve_plan":
            self.approvals.append(
                {
                    "id": self._id(998),
                    "gate": "cadences.approve_plan",
                    "status": "approved",
                    "decisions": [
                        {
                            "approver_id": self._id(2),
                            "decision": "approve",
                            "decided_by_kind": self.stored_kind,
                            "via": {"delegation_ref": payload.get("delegation_ref")},
                        }
                    ],
                }
            )
            return {"approval_id": self._id(998)}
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
        # ── the awaiting path: compose a draft, refuse the publish, open the gate ─────────
        fake = FakeTransport()
        people = (fake._id(2), fake._id(3))  # the approver and the delegation
        with contextlib.redirect_stdout(io.StringIO()) as printed:
            result = apply_acts(fake, inputs, "tranche-1", *people)
        ids = result["ids"]
        assert result["tranche"] == 1
        assert ids["pi"] != "old-pi" and ids["refinement"] != "old-refinement"
        assert ids["lesson"] and ids["plan_approval"]
        actions = [call[0] for call in fake.calls]
        assert actions == [
            "cadences.create", "cadences.create", "cadences.create", "cadences.create",
            "documents.compose", "documents.publish", "approvals.list", "approvals.request",
            "documents.compose", "documents.publish", "approvals.list", "approvals.request",
            "cadences.update", "cadences.update", "cadences.approve_plan", "approvals.list",
            "lessons.propose", "cadences.list",
        ], actions
        # The recorded inputs name `publishable: true`; the replay must strip it, and the
        # fake (like the engine) refuses a compose that carries it.
        composed = [call[1] for call in fake.calls if call[0] == "documents.compose"]
        assert len(composed) == 2
        assert all("publishable" not in payload for payload in composed), composed
        try:
            fake.invoke("documents.compose", {**composed[0], "publishable": True})
        except Refused as error:
            assert "publish_requires_gate" in str(error), error
        else:
            raise AssertionError("a public-at-creation compose was accepted")
        # The publish attempt is made with the draft's If-Match; the gate carries the id.
        publish_calls = [call for call in fake.calls if call[0] == "documents.publish"]
        assert [call[2] for call in publish_calls] == [1, 1], publish_calls
        documents = result["documents"]
        assert set(documents) == {"pi-plan", "pi-objectives"}
        gates = [row for row in fake.approvals if row["status"] == "pending"]
        assert len(gates) == 2, gates
        for name, state in documents.items():
            assert state["status"] == "awaiting", state
            assert state["id"] == ids[name]
            gate = next(row for row in gates if row["id"] == state["approval_id"])
            assert gate["gate"] == publish_gate.GATE and gate["target"] == (
                publish_gate.target_for(state["id"])
            ), gate
            expected = publish_gate.awaiting_message("tranche-1", name, state["approval_id"])
            assert expected in printed.getvalue(), (expected, printed.getvalue())
        assert not any(doc["published_at"] for doc in fake.documents.values())
        assert not [call[0] for call in fake.calls if call[0] == "approvals.decide"]
        # The ten recorded acts and their substitutions are unchanged by the governed path.
        acts = [row["action"] for row in result["acts"]]
        assert acts == [
            "cadences.create", "cadences.create", "cadences.create", "cadences.create",
            "documents.compose", "documents.compose", "cadences.update", "cadences.update",
            "cadences.approve_plan", "lessons.propose",
        ], acts
        updates = [call for call in fake.calls if call[0] == "cadences.update"]
        assert [call[2] for call in updates] == [1, 1], updates
        pi_meta = updates[0][1]
        assert pi_meta["id"] == ids["pi"]
        assert pi_meta["meta"]["pi_plan"]["refinement"]["cadence_id"] == ids["refinement"]
        assert pi_meta["meta"]["documents"] == {
            "pi-plan": ids["pi-plan"], "pi-objectives": ids["pi-objectives"],
        }
        approve = next(call[1] for call in fake.calls if call[0] == "cadences.approve_plan")
        assert approve["cadence_id"] == ids["pi"]
        assert approve["delegation_ref"] == people[1], "the option replaces the recorded id"
        lesson = next(call[1] for call in fake.calls if call[0] == "lessons.propose")
        assert lesson["cadence_id"] == ids["retro"]
        assert all(item["kind"] == "card" and item.get("id") for item in lesson["evidence"])

        # ── the approved path: the decision is on record before the publish attempt ──────
        approved_fake = FakeTransport(approved=True)
        approved = apply_acts(approved_fake, inputs, "tranche-1", *people)
        approved_actions = [call[0] for call in approved_fake.calls]
        assert approved_actions == [
            "cadences.create", "cadences.create", "cadences.create", "cadences.create",
            "documents.compose", "documents.publish",
            "documents.compose", "documents.publish",
            "cadences.update", "cadences.update", "cadences.approve_plan", "approvals.list",
            "lessons.propose", "cadences.list",
        ], approved_actions
        for name, state in approved["documents"].items():
            assert state["status"] == "published", state
            assert state["published_at"], state
            assert approved_fake.documents[state["id"]]["published_at"], state
        assert not [call[0] for call in approved_fake.calls if call[0] == "approvals.request"]
        assert not [call[0] for call in approved_fake.calls if call[0] == "approvals.decide"]

        # ── the kept assertion: a publish that reports no publication is refused ─────────
        bare = FakeTransport(approved=True, publish_reports=False)
        try:
            apply_acts(bare, inputs, "tranche-1", *people)
        except Refused as error:
            assert "published_at" in str(error), error
        else:
            raise AssertionError("a publish that returned no published_at was accepted")

        # ── the approval must be stored as a rule's, under the named delegation ──────────
        for kind in ("human", "service"):
            wrong = FakeTransport(approved=True, stored_kind=kind)
            try:
                apply_acts(wrong, inputs, "tranche-1", *people)
            except Refused as error:
                assert f"as {kind!r}" in str(error), error
            else:
                raise AssertionError(f"an approval stored as {kind} was accepted")
            assert "lessons.propose" not in [call[0] for call in wrong.calls]
        assert "not found" in (
            delegated_approval.rule_decision_problem(lambda _: {"items": []}, "x", *people) or ""
        )
        for reference in (None, "", "not-an-id"):
            try:
                delegated_approval.require_delegation(reference)
            except ValueError as error:
                assert "--delegation-ref" in str(error), error
            else:
                raise AssertionError(f"a run without a delegation was accepted: {reference!r}")

        # ── two people: the approver approves the plan and performs nothing else ──────────
        preparer, approver = fake._id(1), fake._id(2)
        binary = Binary("conveyor", "t", preparer, approver)
        for action in sorted(set(actions)):
            argv = binary.argv(action, 1)
            expected = approver if action == "cadences.approve_plan" else preparer
            assert argv[argv.index("--actor-id") + 1] == expected, argv
        for pair in ((preparer, preparer), (preparer, None), (None, approver), ("x", approver)):
            try:
                Binary("conveyor", "t", *pair)
            except Refused as error:
                assert "--approver-id" in str(error), error
            else:
                raise AssertionError(f"a run without two people was accepted: {pair}")

        print(
            "self-test: the ten acts, the id substitutions, the draft-only compose and both "
            "governed publish outcomes (gate awaiting, approved publish) hold"
        )
        return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--tranche", type=int, help="the tranche number (12 -> period tranche-12)")
    parser.add_argument("--inputs", type=Path, help="the committed readiness inputs directory")
    parser.add_argument("--bin", dest="binary", default=os.environ.get("PROGRAMME_RECORD_BIN"))
    parser.add_argument("--tenant", default=os.environ.get("TENANT") or "nonagentic")
    parser.add_argument("--preparer-id", help="the member who prepares the plan")
    parser.add_argument("--approver-id", help="another member, who approves the plan")
    parser.add_argument("--delegation-ref", help="the published decision the approval acts under")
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
        f"documents.compose {name} (draft; the recorded publishable flag is stripped)"
        for name in ("pi-plan", "pi-objectives")
    ] + [
        f"documents.publish {name} (governed: publish under an approved decision, "
        "or request the gate and await)"
        for name in ("pi-plan", "pi-objectives")
    ] + [
        f"cadences.update {period}/pi/meta (ids remapped)",
        f"cadences.update {period}/refinement/meta (ids remapped)",
        f"cadences.approve_plan {period} (new pi id; performed by --approver-id under --delegation-ref)",
        f"lessons.propose {period}/k1 (new retro id)",
        f"cadences.list {period} (read-back)",
    ]
    if args.dry_run:
        print("\n".join(plan))
        return 0
    if not args.binary:
        parser.error("--bin (or PROGRAMME_RECORD_BIN) is required to apply the plan")

    try:
        transport = Binary(args.binary, args.tenant, args.preparer_id, args.approver_id)
        delegation = delegated_approval.require_delegation(args.delegation_ref)
        result = apply_acts(transport, args.inputs, period, transport.approver, delegation)
    except (Refused, ValueError) as error:
        print(f"tranche-readiness-apply: {error}", file=sys.stderr)
        return 1
    write(args.out, result)
    awaiting = sorted(
        name for name, state in result["documents"].items() if state["status"] == "awaiting"
    )
    pending = (
        f"; {len(awaiting)} document(s) await the publish decision ({', '.join(awaiting)})"
        if awaiting else ""
    )
    print(
        f"tranche-readiness-apply: {period} — ten acts applied, "
        f"{len(result['ids'])} ids written to {args.out}{pending}"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
