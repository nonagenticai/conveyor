#!/usr/bin/env python3
"""Rework one project through the retrospective MSP/TOGAF/SAFe lifecycle.

One project per invocation. Every write goes through `scripts/programme-record.py` (the deployed
engine's action layer, or a branch-built binary for the actions and categories the deployed image
does not serve yet); every step reads the live record first and skips what is already there, so a
re-run resumes rather than duplicating. Nothing here writes SQL, a seed or a timestamp.

The content (charter, Statement of Architecture Work, the A–D artefacts, the delivery contract,
the Phase-G review, the closure record and the closure review) comes from a JSON file authored
for the project — this runner never invents it.

Usage:
    python3 scripts/rework-project.py --project S00 --content /tmp/rework-content-S00.json
    python3 scripts/rework-project.py --project S00 --content ... --dry-run

Environment: CONVEYOR_SSH_KEY, CONVEYOR_HOST (the deployed transport), PROGRAMME_RECORD_BIN and
SNAPSHOT_DATABASE_URL (the branch binary and the read-only database for the review read-back),
TENANT (default nonagentic), CONVEYOR_E2E and CONVEYOR_APPROVER (the two delegated identities).
`PROGRAMME_RECORD_LOCAL_BIN` is bound to `PROGRAMME_RECORD_BIN` when unset: the harness's reads
otherwise fall back to the deployed transport, which would read the live record while every act is
written to the snapshot's record.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
from private_refs import redact  # noqa: E402
from derive_rework_register import publish_beside  # noqa: E402
from rework_register import RegisterError, build as build_rework_register  # noqa: E402
import publish_gate  # noqa: E402 - the governed publish sequence shared with the other scripts

HARNESS = ROOT / "scripts" / "programme-record.py"
PROGRAMME = "01a1d039-0d24-7d16-ae52-4841e96ccfac"
DELEGATION = "01a1ff1f-e4ba-72dc-9c1a-13049933cf14"
TRANCHE_ZERO = "01a1e9e0-ced2-7769-b12f-f6fba0997914"
DEMO_CADENCE = "01a1ff21-7354-7777-996b-4c8cb12f25e9"
# The adopted profile's seven A–D artefacts, in the order the content file carries them
# (`scripts/rework-content-check.py` refuses any other order). The key binds each row to the
# standard's `artifact_type`, which is what makes the artefact resolvable by the conformance
# audit; a row without the binding is invisible to it.
ARTEFACT_KEYS = [
    "stakeholder_map",
    "driver_goal_objective",
    "requirements_catalog",
    "solution_concept",
    "business_capability_map",
    "data_entity_catalog",
    "technology_standards",
]
# The programme (architecture) track also carries E–H (owner tailoring 2026-11-24; migration
# 0102). They follow the seven A–D artefacts in the standard's seeded order.
ARCHITECTURE_ARTEFACT_KEYS = [
    "gap_analysis",
    "candidate_solutions",
    "project_context_diagram",
    "benefits_diagram",
    "implementation_migration_plan",
    "compliance_review",
    "architecture_change_request",
    "architecture_requirement",
]
BIN = os.environ.get("PROGRAMME_RECORD_BIN", "")
# One factory run must read and write the same record. The harness (`programme-record.py`) takes
# its transport from PROGRAMME_RECORD_LOCAL_BIN and falls back to the deployed SSH→kubectl path;
# binding it to the binary keeps a replay run's reads off the live record. Measured on the
# tranche-9 execution rehearsal, 2026-11-28: without it the first read went to the deployed
# transport while every act was written to the copy.
if BIN and not os.environ.get("PROGRAMME_RECORD_LOCAL_BIN"):
    os.environ["PROGRAMME_RECORD_LOCAL_BIN"] = BIN
E2E = os.environ.get("CONVEYOR_E2E", "01a1e607-17d9-77d3-98d3-a43a87c4633d")
APPROVER = os.environ.get("CONVEYOR_APPROVER", "01a1e8a7-8b23-76a9-9114-aafb95f7a545")
TENANT = os.environ.get("TENANT", "nonagentic")


def fail(message: str) -> "NoReturn":  # noqa: F821 - a deliberate abort
    print(f"rework: {message}", file=sys.stderr)
    raise SystemExit(1)


def now() -> str:
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


class DryValue(dict):
    """A dry-run result: any field is the placeholder, so the flow can be inspected whole."""

    def __getitem__(self, key):  # noqa: D105 - a stub
        return "dry-run"

    def get(self, key, default=None):  # noqa: D105 - a stub
        return "dry-run"


class Runner:
    def __init__(
        self,
        project: str,
        content: dict,
        evidence: Path,
        dry_run: bool,
        demo_cadence: str = DEMO_CADENCE,
        delegation: str = DELEGATION,
        tranche_label: str = "tranche 0",
        acts_path: Path | None = None,
        today: str | None = None,
        keep_active: bool = False,
        closure_asset: str | None = None,
    ) -> None:
        self.project = project
        self.content = content
        self.evidence = evidence
        self.dry_run = dry_run
        self.demo_cadence = demo_cadence
        self.delegation = delegation
        self.tranche_label = tranche_label
        self.acts_path = acts_path or evidence
        self.today = today or datetime.now(timezone.utc).strftime("%Y-%m-%d")
        self.keep_active = keep_active
        self.closure_asset = closure_asset
        self.transcript = evidence.parent / "transcript.jsonl"
        self.snapshot = ""
        self.baseline_approval: str | None = None
        self.board = ""
        self.programme_id = ""
        self.head = subprocess.run(
            ["git", "rev-parse", "HEAD"], cwd=ROOT, capture_output=True, text=True
        ).stdout.strip()
        self.acts = 0
        # Documents whose publish gate this run opened: the project cannot close until the
        # approver decides each one and a re-run publishes it (conveyor#2083 P1).
        self.awaiting_documents: list[str] = []
        # Closing gates this run opened or found open: a person decides them (#4616).
        self.awaiting_closure: list[str] = []

    # ── labels ──────────────────────────────────────────────────────────────────────

    def reopen_reason(self) -> str:
        return f"the retrospective MSP/TOGAF/SAFe rework of {self.tranche_label} (#526)"

    def reopen_cost(self) -> str:
        return f"the measured retrospective rework cost of {self.tranche_label} (#526)"

    def reopen_scope(self) -> str:
        return f"the record acts of the retrospective rework of {self.tranche_label} (#526)"

    def close_reason(self) -> str:
        return f"the retrospective rework of {self.tranche_label} (#526)"

    def acts_ref(self) -> str:
        try:
            return str(self.acts_path.relative_to(ROOT))
        except ValueError:
            return str(self.acts_path)

    def closes_project(self) -> bool:
        """A project with an open issue is reworked but never closed (#526's demotion policy)."""
        return not self.keep_active

    # ── transport ───────────────────────────────────────────────────────────────────

    def _write_argv(
        self,
        action: str,
        payload: dict,
        *,
        actor: str = E2E,
        read_action: str | None = None,
        read_input: dict | None = None,
        read_id_from_output: str | None = None,
        read_match: list[str] | None = None,
        if_match: int | None = None,
        approval_id: str | None = None,
        use_snapshot: bool = False,
        snapshot_command: str | None = None,
        local: bool = False,
    ) -> list[str]:
        argv = [
            sys.executable, "-I", str(HARNESS), "--quiet",
            "--action", action,
            "--input", json.dumps(payload),
            "--evidence", str(self.evidence),
            "--actor-id", actor,
        ]
        if read_action:
            argv += ["--read-action", read_action]
        if read_input:
            argv += ["--read-input", json.dumps(read_input)]
        if read_id_from_output:
            argv += ["--read-id-from-output", read_id_from_output]
        for item in read_match or []:
            argv += ["--read-match", item]
        if if_match is not None:
            argv += ["--if-match", str(if_match)]
        if approval_id:
            argv += ["--approval-id", approval_id]
        if use_snapshot:
            if not self.snapshot:
                fail(f"{self.project}: a snapshot is required for {action}")
            argv += ["--snapshot", self.snapshot]
        if snapshot_command:
            argv += ["--snapshot-command", snapshot_command]
        if local:
            if not BIN:
                fail("PROGRAMME_RECORD_BIN is required for a branch-only action")
            argv += ["--local-bin", BIN]
        return argv

    def _record(self, action: str, payload: dict, actor: str, result: dict) -> None:
        self.acts += 1
        with self.transcript.open("a", encoding="utf-8") as handle:
            handle.write(
                json.dumps(
                    redact(
                        {
                            "at": now(),
                            "act": self.acts,
                            "action": action,
                            "actor": "e2e" if actor == E2E else "approver",
                            "input": payload,
                            "result_id": result.get("id") or result.get("baseline_id"),
                        }
                    ),
                    sort_keys=True,
                )
                + "\n"
            )
        print(f"  {self.acts:02d} {action} ok")

    def invoke(
        self,
        action: str,
        payload: dict,
        *,
        actor: str = E2E,
        read_action: str | None = None,
        read_input: dict | None = None,
        read_id_from_output: str | None = None,
        read_match: list[str] | None = None,
        if_match: int | None = None,
        approval_id: str | None = None,
        use_snapshot: bool = False,
        snapshot_command: str | None = None,
        local: bool = False,
    ) -> dict:
        argv = self._write_argv(
            action, payload, actor=actor, read_action=read_action,
            read_input=read_input, read_id_from_output=read_id_from_output,
            read_match=read_match, if_match=if_match, approval_id=approval_id,
            use_snapshot=use_snapshot, snapshot_command=snapshot_command, local=local,
        )
        if self.dry_run:
            print(f"DRY {action} input={json.dumps(payload)[:160]}")
            return DryValue()
        completed = subprocess.run(argv, cwd=ROOT, capture_output=True, text=True)
        if completed.returncode != 0:
            fail(
                f"{action} refused at act {self.acts + 1}: "
                f"{completed.stderr.strip()[:600]}{completed.stdout.strip()[:300]}"
            )
        result = json.loads(completed.stdout)
        self._record(action, payload, actor, result)
        return result

    def attempt(self, action: str, payload: dict, **kwargs) -> tuple[int, str, str]:
        """One write that may be refused: `(exit, stdout, stderr)`, never a failed run.

        The governed publish reads the engine's 409 as a request-and-stop, not as a failure
        of the batch; every other write keeps failing loudly through [`invoke`]. A successful
        attempt is recorded exactly like an invoke (act count, transcript, log line).
        """
        actor = kwargs.get("actor", E2E)
        argv = self._write_argv(action, payload, **kwargs)
        if self.dry_run:
            print(f"DRY {action} input={json.dumps(payload)[:160]}")
            return 0, json.dumps({"dry_run": True}), ""
        completed = subprocess.run(argv, cwd=ROOT, capture_output=True, text=True)
        if completed.returncode == 0:
            try:
                result = json.loads(completed.stdout)
            except json.JSONDecodeError:
                result = {}
            self._record(action, payload, actor, result if isinstance(result, dict) else {})
        return completed.returncode, completed.stdout, completed.stderr

    # ── reads ───────────────────────────────────────────────────────────────────────

    def _read(self, action: str, payload: dict) -> dict:
        argv = [
            sys.executable, "-I", str(HARNESS), "--check", "--quiet",
            "--action", action, "--input", json.dumps(payload),
        ]
        completed = subprocess.run(argv, cwd=ROOT, capture_output=True, text=True)
        if completed.returncode != 0:
            fail(f"read {action} failed: {completed.stderr.strip()[:400]}")
        return json.loads(completed.stdout)

    def governed_publish(self, document: dict, *, category: str) -> str:
        """Publish one draft, or open its gate and stop for the approver (conveyor#2083 P1).

        The attempt is the approved-gate check; a 409 naming the missing decision opens (or
        reuses) the `documents.publish` request for `document/<id>` and records the document
        as awaiting. A person decides; a re-run's publish finds the approved gate by that
        target. This never decides its own gate.
        """
        document_id = str(document["id"])
        description = (
            f"Publish the {category} output {document_id} for {self.project} (retrospective "
            f"rework, issue #526): the close gate reads the published row."
        )

        def publish() -> dict:
            code, out, err = self.attempt(
                "documents.publish", {"id": document_id, "publish": True},
                read_input={"id": document_id}, if_match=document.get("version", 1),
            )
            if code != 0:
                refused = publish_gate.engine_refusal(err or out)
                if refused is None:
                    fail(f"documents.publish refused: {(err or out).strip()[:600]}")
                raise publish_gate.Refused(*refused)
            return json.loads(out)

        def request_approval(payload: dict) -> dict:
            code, out, err = self.attempt(
                "approvals.request", payload,
                read_action="approvals.list", read_input={"status": "pending"},
                read_id_from_output="id",
            )
            if code != 0:
                refused = publish_gate.engine_refusal(err or out)
                if refused is None:
                    fail(f"approvals.request refused: {(err or out).strip()[:600]}")
                raise publish_gate.Refused(*refused)
            return json.loads(out)

        try:
            outcome, _row = publish_gate.governed_publish(
                document_id,
                publish=publish,
                list_approvals=lambda payload: self._read("approvals.list", payload),
                request_approval=request_approval,
                key=self.project, category=category, description=description,
                not_before=document.get("updated_at"),
            )
        except publish_gate.Refused as refused:
            fail(f"documents.publish: {refused}")
        if outcome == "awaiting":
            label = f"{category} {document_id}"
            if label not in self.awaiting_documents:
                self.awaiting_documents.append(label)
        return outcome

    def snapshot_now(self, label: str) -> str:
        database = os.environ.get("SNAPSHOT_DATABASE_URL")
        if not database:
            fail("SNAPSHOT_DATABASE_URL is required to build the review read-back snapshot")
        directory = Path(
            f"{Path.home()}/conveyor-evidence/rework-{self.project}-{label}-"
            f"{datetime.now(timezone.utc).strftime('%Y%m%dT%H%M%SZ')}"
        )
        (directory / "data").mkdir(parents=True, exist_ok=True)
        (directory / "docs").mkdir(parents=True, exist_ok=True)
        completed = subprocess.run(
            [
                BIN, "snapshot", "--tenant", TENANT,
                "--out", str(directory / "data"),
                "--outputs-dir", str(directory / "docs"),
                "--git-sha", self.head,
                "--database-url", database,
            ],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        if completed.returncode != 0:
            fail(f"snapshot failed: {completed.stderr.strip()[:400]}")
        # The verifier and the card discharge read this snapshot's own register; a snapshot
        # taken with the binary carries none.
        try:
            publish_beside(directory / "data")
        except RegisterError as error:
            fail(f"the snapshot's rework register failed: {error}")
        self.snapshot_root = str(directory)
        self.snapshot = str(directory / "data")
        return self.snapshot

    def snapshot_json(self, name: str) -> dict:
        return json.loads((Path(self.snapshot) / name).read_text(encoding="utf-8"))

    def artefact_keys(self) -> list[str]:
        """The project's artefact set: A–D for delivery, A–H for the architecture track.

        Same rule as the generator and the audit: `meta.adm_profile` wins when it names an
        architecture profile; otherwise `meta.track == "programme"` (owner tailoring 2026-11-24).
        """
        keys = list(ARTEFACT_KEYS)
        for row in self.snapshot_json("programme.json").get("projects") or []:
            if row.get("key") != self.project:
                continue
            meta = row.get("meta") or {}
            named = str(meta.get("adm_profile") or "").strip().lower()
            architecture = (
                "architecture" in named or named in {"programme", "a-h", "ah"}
                if named
                else str(meta.get("track") or "").strip().lower() == "programme"
            )
            if architecture:
                keys += ARCHITECTURE_ARTEFACT_KEYS
            break
        return keys

    # ── rework cards ────────────────────────────────────────────────────────────────
    #
    # The audit materialises every open gap as a card on the owning project's board
    # (`scripts/materialise-rework.py`), and `projects.close` refuses while a P0 card is open
    # (`crates/actions/src/programme.rs`). Nothing moved those cards when the factory performed
    # their work, so a project whose receipt was clear could not close. The discharge is the
    # missing driver: the card's own Definition of Done is the audit's clearance of its package,
    # read from a snapshot taken after the factory's writes.

    def board_cards(self, board_id: str) -> list[dict]:
        cards: list[dict] = []
        cursor = None
        for _ in range(50):  # a board with more than 10 000 cards is not a real board
            page: dict = {"limit": 200}
            if cursor:
                page["cursor"] = cursor
            document = self._read("cards.list", {"board_id": board_id, "page": page})
            cards.extend(document.get("items") or [])
            cursor = document.get("next_cursor")
            if not cursor:
                break
        return cards

    def owned_rework_cards(self) -> list[dict]:
        """The project's open rework cards, wherever the register materialised them.

        A package is materialised on its `apply_to` project's board — `owner_project` names the
        subject the close gate reads, so DESIGN-PUBLISH's cards sit on PLATFORM's board. The
        snapshot projects the cards but not their meta, so the cards are listed live; the
        boards are exactly the ones carrying a `Conformance rework` lane.
        """
        work = self.snapshot_json("work.json")
        lanes = work.get("lists") or []
        kinds_by_id = {
            str(lane.get("id")): str(lane.get("kind") or "") for lane in lanes
        }
        lanes_by_board: dict[str, dict[str, dict]] = {}
        board_ids = set()
        for lane in lanes:
            board_id = str(lane.get("board_id") or "")
            lanes_by_board.setdefault(board_id, {}).setdefault(
                str(lane.get("kind") or ""), lane
            )
            if str(lane.get("name") or "") == "Conformance rework":
                board_ids.add(board_id)
        found: list[dict] = []
        for board_id in sorted(board_ids):
            active = lanes_by_board.get(board_id, {}).get("active")
            done = lanes_by_board.get(board_id, {}).get("done")
            if active is None or done is None:
                continue
            for card in self.board_cards(board_id):
                meta = card.get("meta") or {}
                key = str(meta.get("rework_key") or "")
                if not key or str(meta.get("owner_project") or "") != self.project:
                    continue
                if kinds_by_id.get(str(card.get("list_id") or ""), "") not in {
                    "intake", "active", "waiting",
                }:
                    continue
                found.append({"card": card, "key": key, "active": active, "done": done})
        return found

    def approved_card_done(self, card_id: str) -> str | None:
        approvals = self._read(
            "approvals.list", {"card_id": card_id, "status": "approved"}
        ).get("items") or []
        for approval in approvals:
            if approval.get("gate") == "card_done":
                return str(approval.get("id"))
        return None

    def discharge_card(self, card: dict, key: str, active: dict, done: dict) -> None:
        """Comment the evidence, approve the Definition of Done, move intake→active→done."""
        card_id = str(card["id"])
        body = (
            f"Rework package `{key}` is cleared. The factory rebuilt the conformance register "
            f"from its post-write snapshot and the fresh standards findings; the register "
            f"carries no package for this key, and the package's own acceptance rule is the "
            f"gap's disappearance from that audit. The card's Definition of Done is met by the "
            f"record, not by this comment. Cleared by the retrospective rework of "
            f"{self.tranche_label} (#526)."
        )
        approval = self.approved_card_done(card_id)
        if approval is None:
            payload: dict = {
                "card_id": card_id,
                "gate": "card_done",
                "kind": "card_dod",
                "description": body,
            }
            if key.startswith("closed_without_closure_review") and self.closure_asset:
                payload["evidence"] = [
                    {"kind": "governed_asset", "id": self.closure_asset}
                ]
            else:
                payload["require_evidence"] = True
                payload["evidence_waiver_reason"] = (
                    f"the rework package {key} is a materialised view of its audit finding; "
                    f"the fresh audit of the project's post-write record reports no open "
                    f"package for this key, and that clearance is the card's Definition of Done"
                )
            approval = str(
                self.invoke(
                    "approvals.request",
                    payload,
                    read_action="approvals.list",
                    read_input={"card_id": card_id},
                    read_match=["gate=card_done", "status=pending"],
                )["id"]
            )
            self.decide(approval, "approve the card's Definition of Done")
        self.invoke(
            "cards.comment",
            {"id": card_id, "body": body},
            read_action="cards.get",
            read_input={"id": card_id},
        )
        version = int(card.get("version") or 1)
        moved = card
        if str(card.get("list_id") or "") != str(active["id"]):
            moved = self.invoke(
                "cards.move",
                {"id": card_id, "list_id": str(active["id"])},
                read_action="cards.get",
                read_input={"id": card_id},
                if_match=version,
            )
            version = int(moved.get("version") or version + 1)
        self.invoke(
            "cards.move",
            {"id": card_id, "list_id": str(done["id"])},
            read_action="cards.get",
            read_input={"id": card_id},
            if_match=version,
        )

    def discharge_rework_cards(self) -> int:
        """Discharge every rework card whose package the fresh audit no longer reports open.

        The rule is the one `derive_rework_register.py --check` applies: a key absent from the register's
        packages is cleared. A card whose package is still open — or suppressed, which ADR 0012
        counts as unresolved — stays exactly where it is.
        """
        candidates = self.owned_rework_cards()
        if not candidates:
            print("  card discharge: no open rework card owned by the project")
            return 0
        if self.dry_run:
            print(f"  card discharge: dry run over {len(candidates)} card(s)")
            return 0
        snapshot = self.snapshot_now("discharge")
        try:
            register = build_rework_register(
                Path(snapshot), Path(snapshot).parent / "docs"
            )
        except RegisterError as error:
            fail(f"{self.project}: the discharge register failed: {error}")
        # Every absent key is discharged, so a register that lists nothing would clear every card
        # at once. Even an audit that found 0 does not decide that here: a person does.
        if not register.get("packages"):
            fail(
                f"{self.project}: the register lists no package at all; refusing to discharge "
                f"{len(candidates)} card(s) from it"
            )
        open_keys = {str(package.get("key")) for package in register["packages"]}
        cleared = 0
        for candidate in candidates:
            if candidate["key"] in open_keys:
                continue
            self.discharge_card(
                candidate["card"], candidate["key"], candidate["active"], candidate["done"]
            )
            cleared += 1
            print(f"  card cleared: {candidate['key']}")
        print(f"  card discharge: {cleared} card(s) cleared of {len(open_keys)} open package(s)")
        return cleared

    # ── lifecycle ───────────────────────────────────────────────────────────────────

    def project_row(self) -> dict:
        return json.loads(
            subprocess.run(
                [
                    sys.executable, "-I", str(HARNESS), "--check", "--quiet",
                    "--action", "projects.get",
                    "--input", json.dumps({"id": self.project_id}),
                ],
                cwd=ROOT, capture_output=True, text=True, check=True,
            ).stdout
        )["project"]

    def gate_approved(self, gates: list, name: str) -> bool:
        return any(
            gate.get("gate") == name and gate.get("status") == "approved" for gate in gates
        )

    def run(self) -> None:
        self.snapshot_now("pre")
        project = next(
            row for row in self.snapshot_json("programme.json")["projects"]
            if row.get("key") == self.project
        )
        self.project_id = project["id"]
        self.programme_id = str(
            next(
                (
                    row.get("id")
                    for row in self.snapshot_json("programme.json").get("programme") or []
                ),
                "",
            )
        )
        board = self._read("architecture.board_list", {})
        self.board = board["items"][0]["id"]

        # 1. reopen a closed project, citing the delegation the rework runs under
        if project["status"] == "closed":
            # A reopen is legal only for a project the retrospective judged "rework"; the
            # verdict is a programme-owned key, so the factory records it first (measured on
            # T19: `projects.reopen` refused with meta.viability absent).
            row = self.project_row()
            if not (row.get("meta") or {}).get("viability"):
                self.invoke(
                    "projects.programme_meta",
                    {"id": self.project_id, "meta": {"viability": "rework"}},
                    if_match=row["version"],
                )
            self.invoke(
                "projects.reopen",
                {
                    "id": self.project_id,
                    "reason": self.reopen_reason(),
                    "decision_ref": self.delegation,
                    "cost": self.reopen_cost(),
                    "scope": self.reopen_scope(),
                },
            )
        else:
            print("  reopen: not needed")

        # 2. charter (the U5a batch may already have one)
        pm = self._read("pm.get", {"project_id": self.project_id})
        charter_gates = pm.get("gates") or []
        if not pm.get("charter_asset_id") or not self.gate_approved(charter_gates, "charter"):
            charter = self.invoke(
                "projects.charter",
                {"project_id": self.project_id, "charter": self.content["charter"]},
                read_input={"project_id": self.project_id},
            )
            self.decide(charter["approval_id"], "approve the charter")
        else:
            print("  charter: already approved")

        # 3. declare the closure outputs the project publishes
        row = self.project_row()
        meta = dict(row.get("meta") or {})
        if not self.closes_project():
            # A project that stays active cannot publish a closure review, so a declaration left
            # by an earlier close would keep the mandatory closure-review artefact open (measured
            # on T18, 2026-11-28: the row declared closure-review but the rework keeps it active).
            print("  closure outputs: not applicable (the project stays active)")
            if meta.get("closure_outputs"):
                self.invoke(
                    "projects.programme_meta",
                    {"id": self.project_id, "meta": {"closure_outputs": []}},
                    if_match=row["version"],
                )
        elif set(meta.get("closure_outputs") or []) != {"closure-review"}:
            self.invoke(
                "projects.programme_meta",
                {"id": self.project_id, "meta": {"closure_outputs": ["closure-review"]}},
                if_match=row["version"],
            )
        else:
            print(f"  closure outputs: already {meta['closure_outputs']}")

        # 4. the Statement of Architecture Work
        contracts = self._read(
            "architecture.contracts_list", {"project_id": self.project_id}
        ).get("items", [])
        soaw = next(
            (c for c in contracts
             if c.get("kind") == "statement_of_architecture_work"
             and c.get("status") in ("live", "draft")),
            None,
        )
        if soaw is None:
            requested = self.invoke(
                "architecture.contracts_request",
                {
                    "project_id": self.project_id,
                    "kind": "statement_of_architecture_work",
                    "phase_code": "a",
                    "title": self.content["soaw"]["title"],
                    "purpose": "govern the architecture work for the project",
                    "scope": "the statement of architecture work",
                    "review_date": "2027-01-15",
                    "body": self.content["soaw"]["body"],
                },
                read_action="architecture.contracts_get",
                read_id_from_output="id",
            )
            soaw = self.approve_contract(
                requested["id"], "approve the Statement of Architecture Work", version=1
            )
        elif soaw.get("status") == "draft":
            soaw = self.approve_contract(
                soaw["id"], "approve the Statement of Architecture Work",
                version=soaw.get("version", 1),
            )
        else:
            print("  SoAW: already live")

        # 5. the project's artefacts (A–D; plus E–H on the architecture track)
        existing = self._read(
            "architecture.artifacts_list", {"project_id": self.project_id}
        ).get("items", [])
        titles = {
            row.get("title"): row
            for row in existing
            if row.get("status") not in ("superseded", "archived")
        }
        standard = {
            row.get("key"): row.get("id")
            for row in (self.snapshot_json("architecture.json").get("standard") or [])
        }
        artefact_keys = self.artefact_keys()
        required = len(artefact_keys)
        if len(self.content["artifacts"]) != required:
            fail(f"the content must carry the {required} artefacts in the standard order")
        artefact_ids: dict[str, str] = {}
        snapshot_documents = {
            str(row.get("id")): row.get("document_id")
            for row in (self.snapshot_json("architecture.json").get("artifacts") or [])
        }
        snapshot_entries = {
            str(row.get("id")): len(row.get("entries") or [])
            for row in (self.snapshot_json("architecture.json").get("artifacts") or [])
        }
        def has_instance_document(row: dict) -> bool:
            # The standard's artefact-instance rule resolves the `Document` section from a
            # document of category `architecture-artifact-instance`. A v1 row's document has no
            # category at all, so reusing it by id leaves the section unresolved and the package
            # open while the row exists (measured on S00, 2026-11-26: the package stayed open
            # after the artefacts were bound).
            document = snapshot_documents.get(str(row.get("id"))) or row.get("document_id")
            item = (
                next(
                    (doc for doc in self._published_outputs() if str(doc.get("id")) == str(document)),
                    None,
                )
                if document
                else None
            )
            return item is not None and str(item.get("category") or "") == (
                "architecture-artifact-instance"
            )

        for index, artefact in enumerate(self.content["artifacts"]):
            key = artefact_keys[index]
            row = titles.get(artefact["title"])
            if row is None:
                # A pre-rework row of the standard type is the row the standard counts: T19F's
                # live gate created its seven artefacts under its own titles, so a title-only
                # match authored a second artefact per type and left the original's instance
                # package open. Repair the row of the standard type instead of duplicating it,
                # preferring one the standard still reports as undocumented.
                type_id = str(standard.get(key) or "")
                candidates = [
                    candidate
                    for candidate in existing
                    if str(candidate.get("artifact_type_id") or "") == type_id
                    and candidate.get("status") not in ("superseded", "archived")
                ]
                row = next(
                    (candidate for candidate in candidates if not has_instance_document(candidate)),
                    candidates[0] if candidates else None,
                )
            if row is not None:
                meta = dict(row.get("meta") or {})
                document_id = snapshot_documents.get(str(row.get("id"))) or row.get("document_id")
                # The standard's artefact-instance rule resolves the `Document` section from a
                # document of category `architecture-artifact-instance`. A v1 row's document has
                # no category at all, so reusing it by id leaves the section unresolved and the
                # package open while the row exists (measured on S00, 2026-11-26: the package
                # stayed open after the artefacts were bound). The repair therefore requires an
                # instance document, not merely some document.
                document_row = (
                    next(
                        (
                            item
                            for item in self._published_outputs()
                            if str(item.get("id")) == str(document_id)
                        ),
                        None,
                    )
                    if document_id
                    else None
                )
                instance_document = (
                    document_row is not None
                    and str(document_row.get("category") or "")
                    == "architecture-artifact-instance"
                )
                # The close and phase gates resolve an approved artefact by its standard type,
                # not by `meta.artifact_key` (measured on S00, 2026-11-26: a re-versioned row
                # carried the meta key but no type, so `projects.close` named every artefact
                # missing while the row existed). Both bindings must hold before a row counts as
                # present; otherwise the repair re-versions it and sets the type below.
                expected_type = standard.get(key)
                needs_key = (
                    meta.get("artifact_key") != key
                    or str(row.get("artifact_type_id") or "") != str(expected_type or "")
                    or not instance_document
                )
                # A supersede copies the row but not its entries: a re-versioned artefact whose
                # pack carries entries and whose row has none is repaired in place (measured on
                # T9's seven artefacts, 2026-11-25: every Entries section resolved to zero).
                needs_entries = (
                    bool(artefact.get("entries"))
                    and snapshot_entries.get(str(row.get("id")), 0) == 0
                )
                if not needs_key and document_id and not needs_entries:
                    artefact_ids[artefact["title"]] = str(row["id"])
                    print(f"  artefact: {artefact['title']} already present")
                    continue
                # An approved artefact is immutable; the repair is a new version that carries
                # the standard key and the published document it sits under. The document is
                # published first, so the new row pins a real body from its first version, and a
                # v1 document without the instance category is replaced rather than reused.
                document_id = (
                    document_id if instance_document else self.publish_artefact_document(artefact)
                )
                draft = self.invoke(
                    "architecture.artifacts_supersede",
                    {"id": row["id"]},
                    read_action="architecture.artifacts_get",
                    read_id_from_output="id",
                    if_match=row.get("version", 1),
                )
                meta = dict(draft.get("meta") or {}) if not self.dry_run else {}
                meta.update(
                    {
                        "retrospective": True,
                        "delegation_ref": self.delegation,
                        "artifact_key": key,
                    }
                )
                draft = self.invoke(
                    "architecture.artifacts_update",
                    {
                        "id": draft["id"],
                        "artifact_type_id": expected_type,
                        "meta": meta,
                        "document_id": document_id,
                        "entries": artefact.get("entries") or [],
                    },
                    read_action="architecture.artifacts_get",
                    read_input={"id": draft["id"]},
                    if_match=draft.get("version", 1),
                )
                self.invoke(
                    "architecture.artifacts_approve",
                    {"id": draft["id"]},
                    actor=APPROVER,
                    if_match=draft.get("version", 1),
                )
                artefact_ids[artefact["title"]] = str(draft["id"])
                print(f"  artefact: {artefact['title']} re-versioned, bound and documented")
                continue
            document_id = self.publish_artefact_document(artefact)
            created = self.invoke(
                "architecture.artifacts_create",
                dict(
                    artefact,
                    project_id=self.project_id,
                    artifact_type_id=standard.get(key),
                    document_id=document_id,
                    meta={
                        "retrospective": True,
                        "delegation_ref": self.delegation,
                        "artifact_key": key,
                    },
                ),
                read_action="architecture.artifacts_get",
                read_id_from_output="id",
            )
            self.invoke(
                "architecture.artifacts_approve",
                {"id": created["id"]},
                actor=APPROVER,
                if_match=1,
            )
            artefact_ids[artefact["title"]] = str(created["id"])
        self.ensure_artefact_links(artefact_ids)
        self.ensure_documents()

        # 5b. every live row of a required standard type carries an instance document, not only
        # the row this pack names: T19F's live gate created its seven artefacts under its own
        # titles, so a title match documented the pack's row and left the original's package open.
        # Repair each undocumented row with the pack's content for its type.
        #
        # The view read at step 5 is stale here: a row the main loop just re-versioned and
        # documented still reads as undocumented in it, so the repair superseded it a second
        # time and the record refused 412 "the architecture artefact moved" (measured on T13,
        # 2026-11-28). Re-read the record and the published outputs before the repair, so only
        # rows this run has not touched are repaired.
        self.snapshot_now("artefacts")
        existing = self._read(
            "architecture.artifacts_list", {"project_id": self.project_id}
        ).get("items", [])
        snapshot_documents = {
            str(row.get("id")): row.get("document_id")
            for row in (self.snapshot_json("architecture.json").get("artifacts") or [])
        }
        repaired: dict[str, str] = {}
        for index, artefact in enumerate(self.content["artifacts"]):
            key = artefact_keys[index]
            type_id = str(standard.get(key) or "")
            for row in existing:
                if (
                    str(row.get("artifact_type_id") or "") != type_id
                    or row.get("status") in ("superseded", "archived")
                    or has_instance_document(row)
                ):
                    continue
                content = dict(artefact, title=str(row.get("title") or artefact["title"]))
                document_id = self.publish_artefact_document(content)
                draft = self.invoke(
                    "architecture.artifacts_supersede",
                    {"id": row["id"]},
                    read_action="architecture.artifacts_get",
                    read_id_from_output="id",
                    if_match=row.get("version", 1),
                )
                # A dry run's supersede returns the placeholder, never a row: the repair's
                # meta starts empty there (measured on T16, 2026-11-28 — the dry run crashed
                # in dict("dry-run") and could not preflight a project with existing rows).
                meta = {} if isinstance(draft, DryValue) else dict(draft.get("meta") or {})
                meta.update(
                    {
                        "retrospective": True,
                        "delegation_ref": self.delegation,
                        "artifact_key": key,
                    }
                )
                draft = self.invoke(
                    "architecture.artifacts_update",
                    {
                        "id": draft["id"],
                        "artifact_type_id": type_id,
                        "meta": meta,
                        "document_id": document_id,
                        "entries": artefact.get("entries") or [],
                    },
                    read_action="architecture.artifacts_get",
                    read_input={"id": draft["id"]},
                    if_match=draft.get("version", 1),
                )
                self.invoke(
                    "architecture.artifacts_approve",
                    {"id": draft["id"]},
                    actor=APPROVER,
                    if_match=draft.get("version", 1),
                )
                repaired[str(row["id"])] = str(draft["id"])
                print(f"  artefact: documented the pre-rework row {row.get('title')}")
        # A supersede copies neither entries nor links. The instance's Links section is resolved
        # from the links incident to the row, so a repaired row with no links stays partial
        # (measured on T19F: seven documented drafts, all partial on an empty Links section).
        # Carry every link incident to a repaired row onto its successor; a resumed run finds the
        # successor by the type and title the supersede copied.
        for row in existing:
            if row.get("status") != "superseded" or str(row.get("id")) in repaired:
                continue
            successor = next(
                (
                    candidate
                    for candidate in existing
                    if candidate is not row
                    and candidate.get("status") not in ("superseded", "archived")
                    and str(candidate.get("artifact_type_id") or "")
                    == str(row.get("artifact_type_id") or "")
                    and str(candidate.get("title") or "") == str(row.get("title") or "")
                ),
                None,
            )
            if successor is not None:
                repaired[str(row["id"])] = str(successor["id"])
        if repaired:
            links = self.snapshot_json("architecture.json").get("links") or []
            edges = {
                (str(link.get("from_artifact_id")), str(link.get("to_artifact_id")))
                for link in links
            }
            for link in links:
                source = repaired.get(str(link.get("from_artifact_id")))
                target = repaired.get(str(link.get("to_artifact_id")))
                if source is None and target is None:
                    continue
                source = source or str(link.get("from_artifact_id"))
                target = target or str(link.get("to_artifact_id"))
                if (source, target) in edges:
                    continue
                self.invoke(
                    "architecture.artifacts_link",
                    {
                        "from_artifact_id": source,
                        "to_artifact_id": target,
                        "kind": str(link.get("kind") or "derivation"),
                    },
                    read_action="architecture.artifacts_links",
                    read_input={"id": source},
                    read_match=[f"to_artifact_id={target}"],
                )
                edges.add((source, target))
                print("  artefact: carried the superseded row's links onto the repair")

        # 6. the delivery contract
        delivery = [
            c for c in contracts
            if c.get("kind") == "delivery_contract" and c.get("status") in ("live", "draft")
        ]
        if not delivery:
            delivery = [
                candidate for candidate in self._read(
                    "architecture.contracts_list", {"project_id": self.project_id}
                ).get("items", [])
                if candidate.get("kind") == "delivery_contract"
                and candidate.get("status") in ("live", "draft")
            ]
        live = next((c for c in delivery if c.get("status") == "live"), None)
        draft = next((c for c in delivery if c.get("status") == "draft"), None)
        pack_body = self.content["delivery_contract"]["body"] or {}

        def supersede_live() -> None:
            # The store refuses to approve a draft while a live sibling of the same
            # (project, kind, phase) exists, and an approved row is never edited: the replacement
            # is a superseding revision (measured on T19F, whose live gate left a live delivery
            # contract the factory's first pass could not revise).
            self.invoke(
                "architecture.contracts_supersede",
                {"id": live["id"]},
                if_match=live.get("version", 1),
                read_action="architecture.contracts_get",
                read_input={"id": live["id"]},
            )

        if live is None and draft is None:
            requested = self.invoke(
                "architecture.contracts_request",
                {
                    "project_id": self.project_id,
                    "kind": "delivery_contract",
                    "phase_code": "f",
                    "title": self.content["delivery_contract"]["title"],
                    "purpose": "govern the delivery for the project",
                    "scope": "the delivery contract",
                    "review_date": "2027-01-15",
                    "body": pack_body,
                },
                read_action="architecture.contracts_get",
                read_id_from_output="id",
            )
            contract = self.approve_contract(
                requested["id"], "approve the delivery contract", version=1
            )
        elif live is not None and draft is not None:
            # A refused first pass left its revision pending: supersede the live row and approve
            # the draft it already created rather than authoring a second one.
            supersede_live()
            contract = self.approve_contract(
                draft["id"], "approve the delivery contract revision",
                version=draft.get("version", 1),
            )
            print("  delivery contract: approved the pending revision over the superseded row")
        elif draft is not None:
            contract = self.approve_contract(
                draft["id"], "approve the delivery contract",
                version=draft.get("version", 1),
            )
        else:
            # A live contract whose body lacks a field the standard's page reads is repaired by
            # a superseding revision, never by editing an approved row: the packs author
            # commitments/compliance/approval, and the record's contract must carry them for the
            # page's sections to resolve (measured 2026-11-25: every member's Commitments empty).
            live_body = live.get("body") or {}
            missing = [name for name in pack_body if name not in live_body]
            if missing:
                supersede_live()
                requested = self.invoke(
                    "architecture.contracts_request",
                    {
                        "project_id": self.project_id,
                        "kind": "delivery_contract",
                        "phase_code": "f",
                        "title": self.content["delivery_contract"]["title"],
                        "purpose": "govern the delivery for the project",
                        "scope": "the delivery contract",
                        "review_date": "2027-01-15",
                        "body": pack_body,
                        "supersedes_id": live["id"],
                    },
                    read_action="architecture.contracts_get",
                    read_id_from_output="id",
                )
                contract = self.approve_contract(
                    requested["id"],
                    "approve the delivery contract revision",
                    version=1,
                )
                print("  delivery contract: revised to carry the authored body")
            else:
                contract = live
                print("  delivery contract: already live")

        # 6b. the six-section project register, before the baseline freezes it (§8.4)
        self.ensure_registers()

        # 6c. the programme's governed decision records (the licensing frame, the blueprint
        # states, the options and programme appraisals, the solution intent) that the MSP
        # standards' sections source, and the programme's shared configuration.
        self.ensure_assets()

        # 6d. the benefit realization records: one per profile, the row all five
        # benefit-transition sections and both evaluation sections resolve from (§8.3).
        self.ensure_benefit_transitions()

        # 7. baseline with the project's one WBS deliverable
        baselines = [
            b for b in self.snapshot_json("msp.json").get("project_baselines", [])
            if b.get("project_id") == self.project_id
            and str(b.get("kind") or "scope") == "scope"
        ]
        deliverable = None
        if baselines:
            nodes = [
                n for n in self.snapshot_json("msp.json").get("wbs_nodes", [])
                if n.get("project_id") == self.project_id and n.get("kind") == "deliverable"
            ]
            deliverable = nodes[0]["id"] if nodes else None
            print("  baseline: already taken")
        else:
            plan = self.invoke(
                "projects.baseline",
                {
                    "project_id": self.project_id,
                    "baseline_kind": "scope",
                    "wbs": [
                        {
                            "kind": "deliverable",
                            "title": self.content["wbs_deliverable"]["title"],
                            "business_value": self.content["wbs_deliverable"]["business_value"],
                            "time_criticality": self.content["wbs_deliverable"]["time_criticality"],
                            "risk_reduction": self.content["wbs_deliverable"]["risk_reduction"],
                            "job_size": self.content["wbs_deliverable"]["job_size"],
                        }
                    ],
                },
                read_action="baselines.get",
                read_id_from_output="baseline_id",
            )
            deliverable = plan["wbs_ids"][0]
            # The baseline's approval is deferred until the deliverable is accepted: once an
            # approved scope baseline exists, every `wbs.*` mutation needs an approved change
            # request (`409 rebaseline_requires_change`, v1-p5-4), and this tenant has no PM
            # process or job binding through which `changes.request` could open one. Accepting
            # the deliverable before the baseline freezes the scope is also the truer order:
            # the baseline records the accepted scope.
            self.baseline_approval = plan["approval_id"]

        # 7b. the schedule and cost baselines the PMP baseline rule reads
        self.ensure_extra_baselines()

        # 8. publish the retrospective closure review output
        # A review published before the last reopening does not count at the close request
        # (`409 closure_review_stale`), so it is not the review this run reports as published.
        reopened = reopened_at(self.project_row())
        outputs = self._published_outputs()
        if not self.closes_project():
            print("  closure-review output: not applicable (the project stays active)")
        elif not reopened and any(
            row.get("category") == "closure-review"
            and row.get("project_id") == self.project_id
            and "retrospective" in (row.get("title") or "")
            for row in outputs
        ):
            print("  closure-review output: already published")
        else:
            # A draft left by an earlier run (its gate still pending) is the row this run
            # publishes: the same body is never composed into a second draft.
            rows = self._read(
                "documents.list", {"project_id": self.project_id, "category": "closure-review"}
            ).get("items") or []
            review = closure_review_row(rows, reopened)
            if review is not None and not isinstance(review, DryValue):
                sha = hashlib.sha256(self.content["closure_review"].encode()).hexdigest()
                if review.get("content_hash") not in (None, sha):
                    review = self.invoke(
                        "documents.update",
                        {"id": review["id"], "title": review.get("title"),
                         "body": self.content["closure_review"]},
                        read_action="documents.get",
                        read_input={"id": review["id"]},
                        if_match=review.get("version", 1),
                    )
            if review is None:
                review = self.invoke(
                    "documents.compose",
                    {
                        "title": f"Closure review — {self.project} (retrospective, {self.today})",
                        "project_id": self.project_id,
                        "body": self.content["closure_review"],
                        "category": "closure-review",
                    },
                    read_action="documents.get",
                    read_id_from_output="id",
                )
            if not review.get("published_at") or isinstance(review, DryValue):
                if self.governed_publish(review, category="closure-review") == "published":
                    print("  closure-review output: published")
            else:
                print("  closure-review output: already published")

        # 8b. the project's other expected outputs (the close gate requires every declared one)
        expected = (self.project_row().get("meta") or {}).get("expected_outputs") or []
        for category in expected:
            body = self.content.get(
                "spec_output" if category == "spec" else f"{category.replace('-', '_')}_output"
            )
            if not body:
                fail(f"{category}: no body in the content file")
            self.ensure_output(category, body)

        # 9. the Phase-G compliance review, read back from a fresh snapshot
        if self.dry_run:
            reviews = []
        else:
            self.snapshot_now("review")
            reviews = [
                r for r in self.snapshot_json("architecture.json").get("compliance_reviews", [])
                if r.get("project_id") == self.project_id
                and r.get("contract_id") == contract["id"]
            ]
        if not reviews:
            self.invoke(
                "architecture.reviews_record",
                {
                    "project_id": self.project_id,
                    "contract_id": contract["id"],
                    "level": self.content["review"]["level"],
                    "findings": self.content["review"]["findings"],
                    "evidence": dict(
                        self.content["review"]["evidence"],
                        delegation_ref=self.delegation,
                        manifest=f"acceptance/programme/{self.project}.toml",
                        sha=self.head,
                    ),
                    "delegation_ref": self.delegation,
                },
                actor=APPROVER,
                use_snapshot=True,
                snapshot_command=f"scripts/snapshot-live.sh {self.snapshot_root}",
            )
        else:
            print("  Phase-G review: already recorded")

        # 10. accept the WBS deliverable with the evidence and credit the demo
        if not deliverable:
            node = None
        elif self.dry_run:
            node = DryValue()
        else:
            node = self._read("wbs.get", {"id": deliverable})
        if node and node.get("status") != "accepted":
            wbs = self.content["wbs_deliverable"]
            change_id = None if self.dry_run else self.ensure_change()
            payload = {
                "id": deliverable,
                "status": "accepted",
                    "evidence": [
                        f"acceptance/programme/{self.project}.toml",
                        f"docs/evidence/rework/{self.project}.json",
                        self.acts_ref(),
                    ],
                    "business_value": wbs["business_value"],
                    "time_criticality": wbs["time_criticality"],
                    "risk_reduction": wbs["risk_reduction"],
                "job_size": wbs["job_size"],
            }
            if change_id:
                payload["change_id"] = change_id
            self.invoke(
                "wbs.update",
                payload,
                read_action="wbs.get",
                read_input={"id": deliverable},
                if_match=node.get("version", 1),
            )
        if deliverable and not self.dry_run:
            self.invoke(
                "cadences.credit_demo",
                {"cadence_id": self.demo_cadence, "deliverable_id": deliverable},
                read_action="cadences.credit_list",
                read_input={"cadence_id": self.demo_cadence},
                read_match=[f"deliverable_id={deliverable}"],
                local=True,
            )

        # 10b. approve the scope baseline now that its deliverable is accepted
        approval = self.baseline_approval
        if approval is None and not self.dry_run:
            pending = [
                gate
                for gate in self._read(
                    "approvals.list", {"project_id": self.project_id, "status": "pending"}
                ).get("items", [])
                if gate.get("gate") == "baseline"
            ]
            approval = pending[0]["id"] if pending else None
        if approval:
            self.decide(approval, "approve the project baseline")
        else:
            print("  baseline approval: none pending")

        # 10c. every project carries at least one approved change. The standard's change-control
        # and project-registers documents read a `change` row, and the close gate names
        # change-control among its mandatory artefacts. The acceptance path opens one when it
        # rewrites the frozen plan; a project whose deliverable was already accepted records the
        # retrospective rework itself as the change (measured on S05/S07/S09/T19, 2026-11-25).
        changes = [
            row
            for row in self._read(
                "registers.list", {"project_id": self.project_id}
            ).get("items", [])
            if row.get("kind") == "change"
        ]
        if changes:
            print(f"  change control: {len(changes)} change row(s) present")
            # The composer refuses a register row with an empty code (`EMPTY_REGISTER_CODE`),
            # and a change row is a register row: `changes.request` writes none, so a row an
            # earlier run created is named here (measured on S07/S09, tr4 repair 2026-11-26:
            # project-registers and change-control stayed refused on the empty code).
            for row in changes:
                self.name_change(str(row["id"]))
        else:
            baseline = None
            for row in self._read(
                "baselines.list", {"project_id": self.project_id}
            ).get("items", []):
                if str(row.get("kind") or "scope") == "scope" and row.get("approved_by"):
                    baseline = row
                    break
            if baseline is None:
                fail(f"{self.project}: no approved scope baseline for the retrospective change")
            change = self.invoke(
                "changes.request",
                {
                    "project_id": self.project_id,
                    "baseline_id": baseline["id"],
                    "title": f"The retrospective rework of {self.project}",
                    "body": (
                        "The retrospective MSP/TOGAF/SAFe rework changed this project's record: "
                        "its artefacts were re-versioned with documents and links, its register "
                        "was written, and its schedule and cost baselines were taken. This change "
                        "records that rework against the frozen scope baseline."
                    ),
                    "impact": {"scope": "the retrospective rework's record acts"},
                },
                read_action="registers.get",
                read_id_from_output="change_id",
            )
            self.name_change(str(change["change_id"]))
            self.decide(
                change["approval_id"],
                "approve the change that records the retrospective rework",
            )

        # 10e. the pack's declarative record corrections: the probe rows retired, the
        # ownerless risks backfilled, the empty work packages completed, a tranche's review
        # date set, the programme's shared configuration written. Every write is a product
        # action with a read-back, and the approved change above authorises the WBS edits.
        self.ensure_record_fixes()

        # 10d. discharge the project's own rework cards whose packages this run cleared.
        # The close gate reads the board, not the register: without this the project stays
        # open on its own P0 card even when the receipt's product check is green
        # (measured 2026-11-26 on DESIGN-PUBLISH).
        self.discharge_rework_cards()

        # 11. closure request -> a person's decision -> the close gate -> a person's decision -> close
        row = self.project_row()
        if not self.closes_project():
            print("  closure: not applicable (the project stays active)")
        elif self.awaiting_documents:
            # The close gate reads published documents; a publish that waits on a person's
            # decision means the project cannot close in this run (conveyor#2083 P1).
            print(
                f"  closure: deferred — {len(self.awaiting_documents)} document(s) await the "
                f"approver; re-run after each decision"
            )
        elif row["status"] != "closed":
            self.close_project(row)

        print(f"{self.project}: {self.acts} acts recorded")
        if not self.dry_run:
            total = (
                sum(1 for _ in self.transcript.open(encoding="utf-8"))
                if self.transcript.exists()
                else self.acts
            )
            with Path(self.acts_path).open("a", encoding="utf-8") as page:
                page.write(
                    f"\n{self.project}: {total} acts in `transcript.jsonl`; "
                    f"the last run recorded {self.acts}.\n"
                )
        if self.awaiting_closure:
            print(
                f"rework: the closure awaits a person ({', '.join(self.awaiting_closure)}); "
                f"re-run after the decision"
            )
            if not self.dry_run:
                raise SystemExit(3)
        if self.awaiting_documents:
            # Not a failed act: the batch did its part and waits on a person's decision.
            # Exit 3 marks the run incomplete so a driver resumes it after the approvals.
            print(
                f"rework: {len(self.awaiting_documents)} document(s) await the approver "
                f"({', '.join(self.awaiting_documents)}); re-run after each decision"
            )
            raise SystemExit(3)

    def ensure_registers(self) -> None:
        """Write the project register the PMP rule reads (§8.4).

        The content authors the rows; this runner only writes them. A risk's owner is the
        pack's `meta.owner` role when no queue job owns the work (owner's 2026-11-25
        decision: backfill and keep the risk managed); probability, impact, review date and
        a link stay mandatory. On resume the live list is read first — `registers.create` is
        not idempotent.
        """
        rows = self.content.get("registers") or {}
        if not rows:
            print("  registers: none in the content")
            return
        existing = self._read(
            "registers.list", {"project_id": self.project_id}
        ).get("items", [])
        by_key = {
            (row.get("kind"), row.get("title")): row for row in existing
        }
        for kind, items in rows.items():
            for item in items:
                title = str(item.get("title") or "").strip()
                if not title:
                    fail(f"registers: a {kind} row has no title")
                present = by_key.get((kind, title))
                if present is not None:
                    # A row written by an earlier run can carry an empty code; the
                    # standard's project-registers document refuses it (`EMPTY_REGISTER_CODE`)
                    # and the close gate then refuses the project. The pack is the authority
                    # for its authored code, so an empty live code is filled from it
                    # (measured on S02/S03/T1/T11, 2026-11-26).
                    code = str(item.get("code") or "").strip()
                    if code and not str(present.get("code") or "").strip():
                        self.invoke(
                            "registers.update",
                            {"id": present["id"], "code": code},
                            read_action="registers.get",
                            read_input={"id": present["id"]},
                            if_match=present.get("version", 1),
                        )
                        print(f"  register {kind}: {title} code set to {code}")
                    else:
                        print(f"  register {kind}: {title} already present")
                    continue
                self.invoke(
                    "registers.create",
                    {"project_id": self.project_id, "kind": kind, **item},
                    read_action="registers.list",
                    read_input={"project_id": self.project_id},
                    read_match=[f"kind={kind}", f"title={title}"],
                )

    # ── the programme's governed decision records ──────────────────────────────────

    def ensure_assets(self) -> None:
        """Write the pack's programme governed assets and the shared configuration.

        The MSP standards' sections that name a record no row carries — the licensing frame,
        the blueprint's states, the options and the programme appraisal, the solution intent —
        source a governed asset by kind and key. Composing the asset here is what makes the
        source real: an absent record is not a section. The assets are ADR-kind decision
        records, the one governed kind the generic family composes without a new migration.
        """
        rows = self.content.get("assets") or []
        if rows:
            existing = {
                str(row.get("key")): row
                for row in self._read("governed_assets.list", {}).get("items") or []
            }
            for item in rows:
                kind = str(item.get("kind") or "adr").strip()
                title = str(item.get("title") or "").strip()
                body = str(item.get("body") or "")
                if not title or not body.strip():
                    fail("assets: every asset needs a title and a body")
                found = next(
                    (row for row in existing.values() if str(row.get("title")) == title),
                    None,
                )
                if found is None:
                    asset = self.invoke(
                        "governed_assets.compose",
                        {
                            "kind": kind,
                            "title": title,
                            "body": body,
                            "project_id": self.project_id,
                        },
                        read_action="governed_assets.get",
                        read_id_from_output="id",
                    )
                else:
                    asset = found
                    print(f"  governed asset {title}: already present")
                status = str(asset.get("status") or "")
                if status == "draft":
                    self.invoke(
                        "governed_assets.submit",
                        {"id": asset["id"]},
                        read_action="governed_assets.get",
                        read_input={"id": asset["id"]},
                    )
                    status = "in_review"
                if status == "in_review":
                    self.invoke(
                        "governed_assets.approve",
                        {"id": asset["id"]},
                        read_action="governed_assets.get",
                        read_input={"id": asset["id"]},
                    )
        shared = self.content.get("programme_shared_config")
        if shared:
            self.write_shared_config(shared)

    def write_shared_config(self, shared: dict) -> None:
        """Set the programme's shared configuration (§8.2), if the pack carries one."""
        row = next(
            (r for r in self.snapshot_json("programme.json").get("programme") or []),
            None,
        )
        if row is None:
            fail(f"{self.project}: no programme row to carry shared_config")
        if row.get("shared_config") == shared:
            print("  programme shared_config: already set")
            return
        self.invoke(
            "programmes.update",
            {"id": row["id"], "shared_config": shared},
            read_action="programmes.get",
            read_input={"id": row["id"]},
            if_match=row.get("version", 1),
        )

    # ── benefit realization records (SPEC_V2 §8.3) ─────────────────────────────────

    def ensure_benefit_transitions(self) -> None:
        """Write one realization record per benefit profile the pack names.

        The benefit-transition and benefit-evaluation standards resolve all seven of their
        sections from `msp.json#/benefit_transitions`; an empty table makes fourteen
        mandatory artefacts absent however good their prose. The row is the measurement
        record: the baseline, the readiness, the enactment, the post reading and the
        legacy retirement, with the evidence behind each date.
        """
        rows = self.content.get("benefit_transitions") or []
        if not rows:
            print("  benefit transitions: none in the content")
            return
        benefits = self._read(
            "benefits.list", {"programme_id": self.programme_id}
        ).get("items") or []
        by_ref = {str(row.get("reference") or ""): row for row in benefits}
        existing = {
            str(row.get("benefit_id")): row
            for row in self._read(
                "benefits.transition_list", {"programme_id": self.programme_id}
            ).get("items") or []
        }
        for item in rows:
            reference = str(item.get("reference") or "").strip()
            benefit = by_ref.get(reference)
            if benefit is None:
                fail(f"benefit transition {reference}: no benefit profile with that reference")
            payload = {
                "benefit_id": benefit["id"],
                "baseline_measured_at": item.get("baseline_measured_at"),
                "readiness": item.get("readiness"),
                "enacted_at": item.get("enacted_at"),
                "post_measured_at": item.get("post_measured_at"),
                "retired_at": item.get("retired_at"),
                "evidence": item.get("evidence"),
            }
            current = existing.get(str(benefit["id"]))
            if current is None:
                self.invoke(
                    "benefits.transition_upsert",
                    payload,
                    read_action="benefits.transition_list",
                    read_input={"programme_id": self.programme_id},
                    read_match=[f"benefit_id={benefit['id']}"],
                )
            else:
                print(f"  benefit transition {reference}: already present")
                self.invoke(
                    "benefits.transition_upsert",
                    payload,
                    read_action="benefits.transition_list",
                    read_input={"programme_id": self.programme_id},
                    read_match=[f"benefit_id={benefit['id']}"],
                    if_match=current.get("version", 1),
                )

    # ── declarative record corrections ─────────────────────────────────────────────

    def ensure_record_fixes(self) -> None:
        """Apply the pack's `record_fixes` through the product actions.

        The vocabulary is small and typed — a register row retired or backfilled, a work
        package completed, a tranche's review date set — because a free-form action list
        would let the pack write anything the factory has not verified. Every write reads
        the row back; the approved change the rework already recorded authorises the WBS
        edits against the frozen scope baseline.
        """
        fixes = self.content.get("record_fixes") or []
        if not fixes:
            print("  record fixes: none in the content")
            return
        project_ids = {
            str(row.get("key")): str(row.get("id"))
            for row in self.snapshot_json("programme.json").get("projects") or []
        }
        change_id: str | None = None
        for fix in fixes:
            kind = str(fix.get("kind") or "")
            match = fix.get("match") or {}
            if kind == "register":
                project_key = str(fix.get("project") or self.project)
                project_id = project_ids.get(project_key)
                if not project_id:
                    fail(f"record fix: no project {project_key}")
                rows = self._read(
                    "registers.list", {"project_id": project_id}
                ).get("items") or []
                row = next(
                    (
                        r for r in rows
                        if all(str(r.get(k)) == str(v) for k, v in match.items())
                    ),
                    None,
                )
                if row is None:
                    fail(f"record fix: no register row matches {match}")
                payload = {"id": row["id"], **(fix.get("set") or {})}
                self.invoke(
                    "registers.update",
                    payload,
                    read_action="registers.get",
                    read_input={"id": row["id"]},
                    if_match=row.get("version", 1),
                )
            elif kind == "wbs":
                rows = self._read(
                    "wbs.list", {"project_id": self.project_id}
                ).get("items") or []
                row = next(
                    (
                        r for r in rows
                        if all(str(r.get(k)) == str(v) for k, v in match.items())
                    ),
                    None,
                )
                if row is None:
                    fail(f"record fix: no WBS node matches {match}")
                if change_id is None:
                    # The WBS gate reads an APPROVED `change` gate whose meta names the change;
                    # a row's own status is never an approval (`change_is_approved_tx`). A
                    # pre-existing change whose approval predates that link authorises nothing
                    # (measured 2026-11-26 on PLATFORM), so the factory resolves a linked
                    # approval and, when there is none, opens and decides one.
                    change_id = self.approved_change()
                payload = {"id": row["id"], "change_id": change_id, **{
                    key: fix[key] for key in ("acceptance", "evidence", "status") if key in fix
                }}
                if str(row.get("kind") or "") == "work_package" and not row.get("card_id"):
                    # Migration 0097: a work_package node owes its card. The row predates the
                    # rule, and an UPDATE re-validates it, so the plan half grows the card it
                    # should have carried from birth.
                    payload["card_id"] = self.ensure_work_package_card(
                        str(row.get("title") or f"{self.project} work package")
                    )
                self.invoke(
                    "wbs.update",
                    payload,
                    read_action="wbs.get",
                    read_input={"id": row["id"]},
                    if_match=row.get("version", 1),
                )
            elif kind == "lesson":
                finding_key = str(fix.get("finding_key") or f"L-{self.project}-1")
                existing = self._read(
                    "programme_lessons.list", {"programme_id": self.programme_id}
                ).get("items") or []
                if any(str(row.get("finding_key")) == finding_key for row in existing):
                    print(f"  lesson {finding_key}: already present")
                    continue
                self.invoke(
                    "programme_lessons.propose",
                    {
                        "programme_id": self.programme_id,
                        "cadence_id": fix.get("cadence_id"),
                        "finding_key": finding_key,
                        "statement": str(fix.get("statement") or ""),
                        "evidence": fix.get("evidence") or [],
                        "meta": fix.get("meta") or {},
                    },
                    read_action="programme_lessons.list",
                    read_input={"programme_id": self.programme_id},
                    read_match=[f"finding_key={finding_key}"],
                )
            elif kind == "tranche":
                rows = self._read(
                    "tranches.list", {"programme_id": self.programme_id}
                ).get("items") or []
                row = next(
                    (r for r in rows if str(r.get("number")) == str(fix.get("number"))),
                    None,
                )
                if row is None:
                    fail(f"record fix: no tranche {fix.get('number')}")
                payload = {"id": row["id"], "review_at": fix.get("review_at")}
                self.invoke(
                    "tranches.update",
                    payload,
                    read_action="tranches.list",
                    read_input={"programme_id": self.programme_id},
                    if_match=row.get("version", 1),
                )
            else:
                fail(f"record fix: unknown kind {kind!r}")

    def approved_change(self) -> str:
        """The change id an approved `change` gate authorises, or a newly approved change.

        The WBS guard joins the change row to an `approval` with `gate='change'`,
        `status='approved'` and `meta.change_id` naming it; a change row's own status is never
        an approval. A change created before that link existed authorises nothing, so the
        factory opens one through `changes.request` — the action writes the link — and decides
        its gate.
        """
        changes = {
            str(row.get("id"))
            for row in self._read(
                "registers.list", {"project_id": self.project_id}
            ).get("items") or []
            if row.get("kind") == "change"
        }
        for approval in self.snapshot_json("work.json").get("approvals") or []:
            meta = approval.get("meta") or {}
            change = str(meta.get("change_id") or "")
            if (
                change
                and change in changes
                and approval.get("gate") == "change"
                and approval.get("status") == "approved"
            ):
                return change
        baseline = next(
            (
                row.get("id")
                for row in self.snapshot_json("msp.json").get("project_baselines") or []
                if row.get("project_id") == self.project_id
                and str(row.get("kind") or "scope") == "scope"
                and row.get("approved_by")
            ),
            None,
        )
        if not baseline:
            fail(f"{self.project}: no approved scope baseline for the record-fix change")
        created = self.invoke(
            "changes.request",
            {
                "project_id": self.project_id,
                "baseline_id": baseline,
                "title": "The retrospective rework's record fixes",
                "body": (
                    "The retrospective rework completes the project's record: its work packages "
                    "carry acceptance and evidence, its register rows are owned and dated, and "
                    "the probe rows are retired. This change authorises those edits against the "
                    "approved scope baseline."
                ),
                "impact": {"scope": "the record fixes' WBS acceptance and evidence"},
            },
            read_action="registers.get",
            read_id_from_output="change_id",
        )
        self.decide(created["approval_id"], "approve the record-fix change")
        return str(created["change_id"])

    def ensure_work_package_card(self, title: str) -> str:
        """Create the card a work_package node owes, on the project board's intake lane.

        Migration 0097's `wbs_node_work_package_card_required` refuses a work_package without a
        card; the plan's older nodes predate it. The card is the executors' handle on the work,
        so the fix is to create it, not to exempt the row.
        """
        boards = [
            board
            for board in self.snapshot_json("work.json").get("boards") or []
            if str(board.get("project_id")) == self.project_id
        ]
        if not boards:
            fail(f"{self.project}: no kanban board for the work-package card")
        board_id = str(boards[0]["id"])
        lanes = [
            lane
            for lane in self.snapshot_json("work.json").get("lists") or []
            if str(lane.get("board_id")) == board_id
            and str(lane.get("kind")) == "intake"
        ]
        if not lanes:
            fail(f"{self.project}: the board has no intake lane for the work-package card")
        lane = next(
            (row for row in lanes if str(row.get("name")) == "Intake"), lanes[0]
        )
        card = self.invoke(
            "cards.create",
            {
                "board_id": board_id,
                "list_id": lane["id"],
                "name": title[:190],
                "description": (
                    f"The work package '{title}' of the standing platform's plan. The card is the "
                    "executor's handle on the work; the WBS node carries the acceptance and the "
                    "evidence."
                ),
                "card_type_code": "development_chore",
                "meta": {"work_package": title},
            },
            read_action="cards.get",
            read_id_from_output="id",
        )
        return str(card["id"])

    def ensure_extra_baselines(self) -> None:
        """Take the schedule and cost baselines the PMP baseline rule reads.

        The plan already exists; the two baselines freeze the same WBS with an empty insert,
        so no duplicate node is written. Each take opens its own approval, decided by the
        distinct approver. A resumed run reads the pre-run snapshot's kinds and skips one
        that already exists.
        """
        existing = {
            str(row.get("kind") or "scope")
            for row in self.snapshot_json("msp.json").get("project_baselines", [])
            if row.get("project_id") == self.project_id
        }
        for kind in ("schedule", "cost"):
            if kind in existing:
                print(f"  {kind} baseline: already taken")
                continue
            taken = self.invoke(
                "projects.baseline",
                {"project_id": self.project_id, "baseline_kind": kind, "wbs": []},
                read_action="baselines.get",
                read_id_from_output="baseline_id",
            )
            self.decide(taken["approval_id"], f"approve the {kind} baseline")

    def documents_only(self) -> None:
        """Publish the content file's authored documents, without the lifecycle.

        The campaign route (#930): the content file carries the category bodies, and the record
        already holds the project and its lifecycle. Nothing is reopened, chartered, contracted
        or closed; the project id comes from the committed snapshot, so no live snapshot is
        needed to start.
        """
        data = json.loads(
            (ROOT / "docs" / "design" / "data" / "programme.json").read_text(encoding="utf-8")
        )
        project = next(
            (row for row in data.get("projects") or [] if row.get("key") == self.project),
            None,
        )
        if project is None:
            fail(f"{self.project}: no project row in the committed snapshot")
        self.project_id = str(project["id"])
        self.ensure_documents()

    def ensure_documents(self) -> None:
        """Publish the pack's authored category documents.

        The close gate reads a published document for every mandatory category the output
        standard binds, and four TOGAF categories (benefits-diagram, candidate-solutions,
        project-context-diagram, gap-analysis) resolve their template headings from a document
        of their own category — no other row in the record can satisfy them. The pack authors
        those bodies; this publishes one per (project, category), never a second body, because
        the publisher's own lookup refuses two bodies for one category.
        """
        documents = self.content.get("documents") or []
        for document in documents:
            category = str(document.get("category") or "").strip()
            title = str(document.get("title") or "").strip()
            body = str(document.get("body") or "")
            if not category or not title or not body.strip():
                fail("documents: every document needs a title, a category and a body")
            existing = self._read(
                "documents.list", {"project_id": self.project_id, "category": category}
            ).get("items") or []
            present = next(
                (row for row in existing if str(row.get("category") or "") == category), None
            )
            if present is not None:
                # A row that exists is not a row that is published. The close gate reads
                # `published_at`; an unpublished row left behind by an earlier pass counted as
                # "already present" and made the project unclosable while the pack's own body
                # was never applied (measured on SPEC-V2, 2026-11-26).
                if present.get("published_at"):
                    print(f"  document {category}: already present and published")
                    continue
                # An unpublished row is a draft. The pack is the authority for its body — the
                # publisher refuses a draft that is missing a required section, and the draft an
                # earlier pass left may be stale (SPEC-V2's project-brief had no `Plan`). A draft
                # whose body already matches is NOT rewritten: the content edit would make an
                # already-open publish gate stale (conveyor#2083), turning a re-run into a
                # second gate request for the same body.
                sha = hashlib.sha256(body.encode()).hexdigest()
                if present.get("content_hash") not in (None, sha):
                    present = self.invoke(
                        "documents.update",
                        {"id": present["id"], "title": title, "body": body},
                        read_action="documents.get",
                        read_input={"id": present["id"]},
                        if_match=present.get("version", 1),
                    )
                    print(f"  document {category}: draft body replaced by the pack's")
                if self.governed_publish(present, category=category) == "published":
                    print(f"  document {category}: published (draft carried the pack's body)")
                continue
            doc = self.invoke(
                "documents.compose",
                {
                    "title": title,
                    "project_id": self.project_id,
                    "body": body,
                    "category": category,
                },
                read_action="documents.get",
                read_id_from_output="id",
            )
            if self.governed_publish(doc, category=category) == "published":
                print(f"  document {category}: published")

    def publish_artefact_document(self, artefact: dict) -> str:
        """Compose and publish the artefact's own document, once.

        The standard's artefact-instance rule reads `document_id` off the artefact row; a
        published body is what makes the metadata inspectable. A resumed run reuses the
        published document of the same title from the pre-run outputs index.
        """
        title = str(artefact["title"])
        for row in self._published_outputs():
            if (
                row.get("title") == title
                and row.get("category") == "architecture-artifact-instance"
            ):
                return str(row["id"])
        body = str(artefact.get("body") or "")
        if not body.strip():
            fail(f"artefact {title}: no body to publish")
        category = "architecture-artifact-instance"
        # A draft left by an earlier run (its gate still pending) is the row this run
        # publishes; composing again would create a second body for one artefact.
        live = self._read(
            "documents.list", {"project_id": self.project_id, "category": category}
        ).get("items") or []
        existing = next((row for row in live if row.get("title") == title), None)
        if existing is not None:
            if not existing.get("published_at"):
                sha = hashlib.sha256(body.encode()).hexdigest()
                if existing.get("content_hash") not in (None, sha):
                    existing = self.invoke(
                        "documents.update",
                        {"id": existing["id"], "title": title, "body": body},
                        read_action="documents.get",
                        read_input={"id": existing["id"]},
                        if_match=existing.get("version", 1),
                    )
                self.governed_publish(existing, category=category)
            return str(existing["id"])
        doc = self.invoke(
            "documents.compose",
            {
                "title": title,
                "project_id": self.project_id,
                "body": body,
                "category": category,
            },
            read_action="documents.get",
            read_id_from_output="id",
        )
        self.governed_publish(doc, category=category)
        return str(doc["id"])

    def ensure_artefact_links(self, ids_by_title: dict[str, str]) -> None:
        """Create the pack's declared artefact edges (§8.1); an orphan artefact is refused."""
        for artefact in self.content["artifacts"]:
            source = ids_by_title.get(str(artefact["title"]))
            if not source:
                fail(f"artefact {artefact['title']}: no created id to link from")
            for link in artefact.get("links") or []:
                target_title = str(link.get("to") or "")
                target = ids_by_title.get(target_title)
                if not target:
                    fail(
                        f"artefact {artefact['title']}: link target {target_title!r} "
                        "is not an artefact of this pack"
                    )
                self.invoke(
                    "architecture.artifacts_link",
                    {
                        "from_artifact_id": source,
                        "to_artifact_id": target,
                        "kind": str(link.get("kind") or "derivation"),
                    },
                    read_action="architecture.artifacts_links",
                    read_input={"id": source},
                    read_match=[f"to_artifact_id={target}"],
                )

    def _published_outputs(self) -> list[dict]:
        path = Path(self.snapshot).parent / "docs" / "outputs.js"
        if not path.exists():
            return []
        text = path.read_text(encoding="utf-8")
        document = json.loads(text[text.find("{"): text.rfind("}") + 1])
        return document.get("outputs", [])

    def ensure_output(self, category: str, body: str) -> None:
        """Publish a declared output, or correct a published body that the rework changed.

        A rework must not leave a stale public claim. A project-brief or evidence page written
        for the pre-rework state stays public unless its body is corrected; skipping it because
        a row exists would leave the record contradicting the closure. The product lets an admin
        edit a published row, but unpublish -> update -> publish keeps publication a recorded
        decision and re-runs the category's required-heading gate on the new body. Every publish
        is the governed transition: with no approving decision yet the gate is opened and this
        run stops that output (conveyor#2083).
        """
        live = self._read(
            "documents.list", {"project_id": self.project_id, "category": category}
        ).get("items") or []
        published = next((row for row in live if row.get("published_at")), None)
        draft = next((row for row in live if not row.get("published_at")), None)
        if published is None and draft is None:
            doc = self.invoke(
                "documents.compose",
                {
                    "title": f"{category.replace('-', ' ').title()} — {self.project} "
                             f"(retrospective, {self.today})",
                    "project_id": self.project_id,
                    "body": body,
                    "category": category,
                },
                read_action="documents.get",
                read_id_from_output="id",
            )
            if self.governed_publish(doc, category=category) == "published":
                print(f"  {category} output: published")
            return
        row = self._read("documents.get", {"id": (published or draft)["id"]})
        if (row.get("body") or "").strip() == body.strip():
            if row.get("published_at"):
                print(f"  {category} output: current")
                return
            # The draft already carries the pack's body; only the decision is missing.
            if self.governed_publish(row, category=category) == "published":
                print(f"  {category} output: published")
            return
        if row.get("published_at"):
            row = self.invoke(
                "documents.publish",
                {"id": row["id"], "publish": False},
                read_input={"id": row["id"]},
                if_match=row.get("version", 1),
            )
        row = self.invoke(
            "documents.update",
            {"id": row["id"], "body": body},
            read_action="documents.get",
            read_input={"id": row["id"]},
            if_match=row.get("version", 1),
        )
        if self.governed_publish(row, category=category) == "published":
            print(f"  {category} output: body corrected and republished")

    def name_change(self, change_id: str) -> None:
        """Name a change row with the code the standard's composer requires.

        `changes.request` writes an empty code by design (a change row is a register row,
        and the composer refuses an empty code: EMPTY_REGISTER_CODE). The factory names a
        change as soon as it creates or finds it, so a first run can close without
        depending on a second pass.
        """
        change_id = str(change_id)
        row = self._read("registers.get", {"id": change_id})
        output = row.get("output") if isinstance(row.get("output"), dict) else row
        if str(output.get("code") or "").strip():
            return
        self.invoke(
            "registers.update",
            {"id": change_id, "code": f"CH-{self.project}-{change_id[-6:]}"},
            read_action="registers.get",
            read_input={"id": change_id},
            if_match=int(output.get("version") or 1),
        )

    def ensure_change(self) -> str | None:
        """The approved change a post-baseline acceptance needs (v1-p5-4, v1-change-1).

        Reads the project's baselines; when an approved scope baseline exists, opens the one
        change that authorises this acceptance on the direct route (the baseline, not a PM job
        binding) and approves it under the delegation. No approved baseline returns None and
        the `wbs.update` needs no change.
        """
        items = self._read("baselines.list", {"project_id": self.project_id}).get("items", [])
        # The direct route's change must name the SCOPE baseline: a schedule or cost baseline
        # (added by this rework) is refused `baseline_not_scope` (measured on the tr4 batch).
        approved = [
            row for row in items
            if row.get("approved_by") and str(row.get("kind") or "scope") == "scope"
        ]
        if not approved:
            return None
        baseline = max(approved, key=lambda row: row.get("taken_at") or "")
        change = self.invoke(
            "changes.request",
            {
                "project_id": self.project_id,
                "baseline_id": baseline["id"],
                "title": f"Accept the retrospective WBS deliverable for {self.project}",
                "body": (
                    "The scope baseline freezes the plan; recording the deliverable's "
                    "acceptance with its evidence is the one change this record makes to it."
                ),
                "impact": {"scope": "the WBS deliverable's acceptance evidence"},
            },
            read_action="registers.get",
            read_id_from_output="change_id",
        )
        # The composer refuses a register row with an empty code (`EMPTY_REGISTER_CODE`), and a
        # change row is a register row: `changes.request` writes none, so the factory names it
        # before the gate decides. Measured on S07/S09, tr4 batch 2026-11-26: `project-registers`
        # and `change-control` were refused on the empty code and the close then refused the two
        # missing mandatory documents.
        self.name_change(str(change["change_id"]))
        self.decide(change["approval_id"], "approve the change that authorises the acceptance")
        return str(change["change_id"])

    def await_person(self, approval_id: str, gate: str) -> None:
        """Leave a closing gate to a person: a delegation alone does not decide one (#4616)."""
        self.awaiting_closure.append(f"{gate} {approval_id}")
        print(
            f"AWAIT {self.project} {gate}: approval {approval_id} is open; a person decides it; "
            f"re-run after the decision"
        )

    def close_project(self, row: dict) -> None:
        """Request the closure, then the destructive close, and close on a person's decisions.

        Each request stops the run until it is decided; a re-run continues from the record.
        """
        approvals = self._read(
            "approvals.list", {"project_id": self.project_id}
        ).get("items", [])
        # A reopen voids the earlier closure decision: the close gate only counts a closure
        # approval taken after `reopened_at` (`assert_project_can_close` reads `since`).
        # Without this, a resumed run sees the first run's approval, skips the request and
        # the close is refused `closure_gate_missing`.
        since = reopened_at(row)

        def current(approval: dict, since: str | None) -> bool:
            return at_or_after(approval.get("decided_at") or approval.get("created_at"), since)

        approved_closure = [
            approval
            for approval in approvals
            if approval.get("gate") == "closure"
            and approval.get("status") == "approved"
            and current(approval, since)
        ]
        # The destructive gate needs a typed, live evidence reference: the closure asset the
        # closure gate approved (a draft asset is refused, so that request waits for the
        # decision). `proposed_input` pins the exact close call it authorises.
        closure_asset = None

        def waiting(gate: str) -> dict | None:
            """The pending request for this gate, so that a re-run opens no second one."""
            return next(
                (
                    approval
                    for approval in approvals
                    if approval.get("gate") == gate
                    and approval.get("status") == "pending"
                    and current(approval, since)
                ),
                None,
            )

        pending_closure = waiting("closure")
        if approved_closure:
            print("  closure gate: already approved")
            # The closure asset that gate approved is the evidence. `approvals.list` does
            # not project `meta.closure_asset_id`, but the snapshot's approval row carries
            # it (step 9 refreshed the snapshot), so a resumed run reads the record instead
            # of demanding an operator id. The live gate id is the key: the newest approval
            # the close action will read is the one whose decision names the asset.
            closure_asset = self.closure_asset
            if not closure_asset:
                snapshots = {
                    str(row.get("id")): row
                    for row in self.snapshot_json("work.json").get("approvals") or []
                }
                for approval in approved_closure:
                    asset = (snapshots.get(str(approval.get("id"))) or {}).get("meta") or {}
                    if asset.get("closure_asset_id"):
                        closure_asset = str(asset["closure_asset_id"])
                        break
        elif pending_closure:
            self.await_person(pending_closure["id"], "closure")
            return
        else:
            closure = self.invoke(
                "projects.close_request",
                {
                    "id": self.project_id,
                    "closure": self.content["closure"],
                    "delegation_ref": self.delegation,
                    "evidence": {
                        "manifest": f"acceptance/programme/{self.project}.toml",
                        "sha": self.head,
                        "retrospective": True,
                    },
                },
                read_input={"id": self.project_id},
            )
            self.await_person(closure["approval_id"], "closure")
            return
        if not closure_asset:
            fail(
                f"{self.project}: the approved closure gate names no closure_asset_id; pass "
                "--closure-asset, the destructive gate has no typed evidence to name"
            )
        approved_close = [
            approval
            for approval in approvals
            if approval.get("gate") == "projects.close"
            and approval.get("status") == "approved"
            and current(approval, since)
        ]
        if approved_close:
            # A resumed run must not open a second gate for the same close: the first
            # one is decided and names the same target.
            print("  destructive gate: already approved")
            gate = approved_close[0]
        elif pending_close := waiting("projects.close"):
            self.await_person(pending_close["id"], "projects.close")
            return
        else:
            gate = self.invoke(
                "approvals.request",
                {
                    "project_id": self.project_id,
                    "gate": "projects.close",
                    "kind": "action",
                    "action": "projects.close",
                    "input": {"id": self.project_id},
                    "proposed_input": {
                        "id": self.project_id,
                        "reason": self.close_reason(),
                    },
                    "description": f"Close {self.project} after the retrospective rework",
                    "evidence": [{"kind": "governed_asset", "id": closure_asset}],
                },
                read_action="approvals.list",
                read_match=["gate=projects.close", "status=pending"],
            )
            self.await_person(gate["id"], "projects.close")
            return
        closed = self.invoke(
            "projects.close",
            {"id": self.project_id, "reason": self.close_reason()},
            approval_id=gate["id"],
            read_action="projects.get",
            read_input={"id": self.project_id},
        )
        print(f"  closed {self.project}: {closed.get('id') or closed.get('project', {}).get('id')}")

    def decision_payload(self, approval_id: str, note: str) -> dict:
        """The approvals.decide input, citing the published delegation.

        Without `delegation_ref` the decision writer records the admin CLI's
        actor kind (`service`) — the machine approving its own record. Every
        gate this recorder decides is the assistant's rule decision under the
        owner's published delegation, so the reference is not optional here.
        The two closing gates are not among them (`await_person`).
        """
        return {
            "approval_id": approval_id,
            "decision": "approve",
            "note": note,
            "delegation_ref": self.delegation,
        }

    def decide(self, approval_id: str, note: str) -> dict:
        self.invoke(
            "approvals.decide",
            self.decision_payload(approval_id, note),
            actor=APPROVER,
            read_match=[f"id={approval_id}"],
        )
        return {}

    def board_decision_payload(self, contract_id: str, note: str) -> dict:
        """The architecture.board_decide input that approves one contract.

        `delegation_ref` is the ACTION's input, not only evidence: the writer records the
        `approval_decision` row (its `decided_by_kind` and `via.delegation_ref`) only when the
        top-level field is present (`crates/store/src/architecture.rs`). Passing it inside
        `evidence` alone leaves an approved approval with no decision record — measured
        2026-12-03: all 34 live T1–T17 contracts had none.
        """
        return {
            "body_id": self.board,
            "decision": "approved",
            "evidence": {
                "delegation_ref": self.delegation,
                "manifest": f"acceptance/programme/{self.project}.toml",
                "sha": self.head,
                "note": note,
            },
            "subject_kind": "contract",
            "subject_id": contract_id,
            "delegation_ref": self.delegation,
        }

    def approve_contract(self, contract_id: str, note: str, version: int = 1) -> dict:
        decision = self.invoke(
            "architecture.board_decide",
            self.board_decision_payload(contract_id, note),
            actor=APPROVER,
            read_action="architecture.board_get",
            read_input={"key": "conveyor-architecture-board"},
        )
        return self.invoke(
            "architecture.contracts_approve",
            {
                "id": contract_id,
                "approval_id": decision["approval_id"],
                "delegation_ref": self.delegation,
            },
            actor=APPROVER,
            read_action="architecture.contracts_get",
            read_input={"id": contract_id},
            if_match=version,
        )


def reopened_at(project: dict) -> str | None:
    """When the project was last reopened, as `projects.reopen` recorded it."""
    return (project.get("meta") or {}).get("reopened_at") or project.get("reopened_at")


def at_or_after(at: str | None, since: str | None) -> bool:
    """Whether a fact at `at` belongs to the lifecycle that began at `since`."""
    if not since:
        return True
    if not at:
        return False
    try:
        return datetime.fromisoformat(str(at).replace("Z", "+00:00")) >= datetime.fromisoformat(
            str(since).replace("Z", "+00:00")
        )
    except ValueError:
        return True


def closure_review_row(rows: list[dict], since: str | None) -> dict | None:
    """The retrospective closure review this run continues: one published since the reopening, or
    a draft, which is published now. An older published review is history and is left alone."""
    return next(
        (
            row
            for row in rows
            if "retrospective" in (row.get("title") or "")
            and (not row.get("published_at") or at_or_after(row["published_at"], since))
        ),
        None,
    )


def self_test() -> None:
    """The tranche label, the demo cadence and the acts path reach every payload."""

    def runner(**kwargs) -> Runner:
        return Runner(
            "S00",
            {},
            ROOT / "docs" / "evidence" / "rework" / "S00" / "acts.md",
            True,
            **kwargs,
        )

    default = runner()
    if default.demo_cadence != DEMO_CADENCE or "tranche 0" not in default.reopen_reason():
        raise SystemExit("self-test: the default shape is no longer tranche 0")

    second = runner(
        demo_cadence="demo-cadence-1",
        tranche_label="tranche 1",
        acts_path=ROOT / "docs" / "evidence" / "rework" / "tranche-1" / "acts.md",
        today="2026-11-22",
    )
    for text in (
        second.reopen_reason(),
        second.reopen_cost(),
        second.reopen_scope(),
        second.close_reason(),
    ):
        if "tranche 0" in text or "tranche 1" not in text:
            raise SystemExit(f"self-test: {text!r} names the wrong tranche")
    if second.acts_ref() != "docs/evidence/rework/tranche-1/acts.md":
        raise SystemExit(f"self-test: acts_ref {second.acts_ref()!r} names the wrong tranche")
    old = {"id": "old", "title": "Closure review (retrospective)",
           "published_at": "2026-11-20T00:00:00Z"}
    new = {**old, "id": "new", "published_at": "2026-12-02T00:00:00Z"}
    draft = {**old, "id": "draft", "published_at": None}
    since = "2026-12-01T00:00:00+00:00"
    for rows, reopened, expected in (
        ([old], None, "old"), ([old], since, None), ([old, new], since, "new"),
        ([old, draft], since, "draft"),
    ):
        row = closure_review_row(rows, reopened)
        if (row or {}).get("id") != expected:
            raise SystemExit(f"self-test: the review continued after {reopened} is {row}")
    if second.today != "2026-11-22":
        raise SystemExit("self-test: the date is not the one passed")
    if not second.closes_project():
        raise SystemExit("self-test: a project without --keep-active must close")
    if runner(keep_active=True).closes_project():
        raise SystemExit("self-test: --keep-active did not stop the closure")
    payload = default.decision_payload("01a2", "approved in the self-test")
    if payload.get("delegation_ref") != default.delegation:
        raise SystemExit(
            "self-test: a gate decision must cite the published delegation, not decide as service"
        )
    if payload.get("decision") != "approve" or payload.get("approval_id") != "01a2":
        raise SystemExit(f"self-test: the decision payload lost its shape: {payload}")

    # The board decision that approves a contract cites the delegation as the ACTION's input.
    # The store writes the `approval_decision` row only for the top-level field; a reference
    # that lives only in `evidence` records no decided_by_kind and no via.delegation_ref
    # (measured 2026-12-03: all 34 live T1–T17 contracts had no decision row).
    board = default.board_decision_payload("01a3", "approved in the self-test")
    if board.get("delegation_ref") != default.delegation:
        raise SystemExit(
            "self-test: a contract decision must pass the delegation as the action input, "
            "not only inside evidence"
        )
    if board.get("evidence", {}).get("delegation_ref") != default.delegation:
        raise SystemExit(f"self-test: the board evidence lost the delegation: {board}")
    if board.get("subject_kind") != "contract" or board.get("subject_id") != "01a3":
        raise SystemExit(f"self-test: the board decision payload lost its shape: {board}")

    # The artefact repair loop must re-read the record before it repairs. The view read at step
    # 5 is stale for every row the main loop just documented, and the second supersede is
    # refused 412 "the architecture artefact moved" (measured on T13, 2026-11-28).
    import inspect

    source = inspect.getsource(Runner.run)
    repair_at = source.find("repaired: dict[str, str] = {}")
    refresh_at = source.find('snapshot_now("artefacts")', 0, repair_at)
    if repair_at < 0 or refresh_at < 0:
        raise SystemExit(
            "self-test: the artefact repair loop no longer re-reads the record before repairing"
        )

    # The discharge: only a card whose package the fresh register no longer carries moves.
    class FakeRunner(Runner):
        def __init__(self, *, dry_run: bool) -> None:
            super().__init__(
                "S00", {}, ROOT / "docs" / "evidence" / "rework" / "S00" / "acts.md", dry_run
            )
            self.project_id = "p1"
            self.snapshot = "/tmp/self-test-snap/data"
            self.invoked: list[tuple[str, dict]] = []
            self.move_if_matches: list[int | None] = []

        def snapshot_json(self, name: str) -> dict:
            if name != "work.json":
                return {}
            return {
                "boards": [{"id": "b1", "project_id": "p1", "position": 0}],
                "lists": [
                    {"id": "l-intake", "board_id": "b1", "kind": "intake",
                     "name": "Conformance rework"},
                    {"id": "l-active", "board_id": "b1", "kind": "active", "name": "Active"},
                    {"id": "l-done", "board_id": "b1", "kind": "done", "name": "Done"},
                ],
            }

        def board_cards(self, board_id: str) -> list[dict]:
            return [
                {"id": "c-open", "list_id": "l-intake",
                 "meta": {"rework_key": "open:1", "owner_project": "S00"}},
                {"id": "c-clear", "list_id": "l-intake",
                 "meta": {"rework_key": "clear:1", "owner_project": "S00"}},
                {"id": "c-done", "list_id": "l-done",
                 "meta": {"rework_key": "clear:2", "owner_project": "S00"}},
                {"id": "c-other", "list_id": "l-intake",
                 "meta": {"rework_key": "clear:3", "owner_project": "OTHER"}},
            ]

        def snapshot_now(self, label: str) -> str:
            return "/tmp/self-test-snap/data"

        def _read(self, action: str, payload: dict) -> dict:
            if action == "approvals.list":
                return {"items": []}
            raise SystemExit(f"self-test: unexpected read {action}")

        def invoke(self, action: str, payload: dict, **kwargs) -> dict:
            self.invoked.append((action, payload))
            if action == "cards.move":
                self.move_if_matches.append(kwargs.get("if_match"))
            if action == "approvals.request":
                return {"id": "gate-1"}
            if action == "cards.move":
                return {"id": payload.get("id"), "version": 2}
            return {"id": payload.get("id")}

        def decide(self, approval_id: str, note: str) -> dict:
            self.invoked.append(("approvals.decide", {"approval_id": approval_id}))
            return {}

    original_build = globals()["build_rework_register"]
    globals()["build_rework_register"] = lambda *args, **kwargs: {
        "packages": [{"key": "open:1", "status": "open"}]
    }
    try:
        fake = FakeRunner(dry_run=False)
        cleared = fake.discharge_rework_cards()
        if cleared != 1:
            raise SystemExit(f"self-test: the discharge cleared {cleared} cards, not one")
        actions = [action for action, _ in fake.invoked]
        if actions != [
            "approvals.request", "approvals.decide", "cards.comment",
            "cards.move", "cards.move",
        ]:
            raise SystemExit(f"self-test: the discharge sequence is {actions}")
        request = fake.invoked[0][1]
        if not request.get("evidence_waiver_reason") or not request.get("require_evidence"):
            raise SystemExit("self-test: the discharge waiver is not carried")
        moves = [payload["list_id"] for action, payload in fake.invoked if action == "cards.move"]
        if moves != ["l-active", "l-done"]:
            raise SystemExit(f"self-test: the discharge moved to {moves}")
        if fake.move_if_matches != [1, 2]:
            raise SystemExit(
                f"self-test: the moves did not carry the card version: {fake.move_if_matches}"
            )
        if any(payload.get("id") == "c-open" for _, payload in fake.invoked):
            raise SystemExit("self-test: an open package's card was discharged")

        dry = FakeRunner(dry_run=True)
        if dry.discharge_rework_cards() != 0 or dry.invoked:
            raise SystemExit("self-test: a dry run wrote a card")
    finally:
        globals()["build_rework_register"] = original_build

    # A row that exists is not a row that is published: an unpublished draft takes the pack's
    # body and is published; a published row is left alone. The publish is governed
    # (conveyor#2083): the attempt is refused until an approved gate exists, the request is
    # opened once, and a re-run after the decision publishes — the runner never decides.
    class DocsRunner(Runner):
        def __init__(self, rows: list[dict], gates: list[dict] | None = None) -> None:
            super().__init__(
                "S00", {}, ROOT / "docs" / "evidence" / "rework" / "S00" / "acts.md", False
            )
            self.project_id = "p1"
            self.rows = rows
            self.gates = gates if gates is not None else []
            self.invoked: list[tuple[str, dict]] = []
            self.content = {
                "documents": [
                    {"category": cat, "title": f"{cat} title", "body": f"# {cat}\n\nbody"}
                    for cat in ("project-brief", "gap-analysis")
                ]
            }

        def _read(self, action: str, payload: dict) -> dict:
            if action == "documents.list":
                return {
                    "items": [row for row in self.rows if row.get("category") == payload["category"]]
                }
            if action == "approvals.list":
                status = payload.get("status")
                return {
                    "items": [gate for gate in self.gates
                              if status is None or gate.get("status") == status],
                    "next_cursor": None,
                }
            raise SystemExit(f"self-test: unexpected read {action}")

        def attempt(self, action: str, payload: dict, **kwargs) -> tuple[int, str, str]:
            self.invoked.append((action, payload))
            if action == "documents.publish":
                target = f"document/{payload['id']}"
                if any(gate.get("target") == target and gate.get("status") == "approved"
                       for gate in self.gates):
                    return 0, json.dumps(
                        {"id": payload["id"], "published_at": "2026-12-05T00:00:02Z"}
                    ), ""
                return 1, "", (
                    f"documents.publish refused (409): documents.publish: document "
                    f"{payload['id']} has no completed approving decision"
                )
            if action == "approvals.request":
                gate = {
                    "id": f"gate-{len(self.gates) + 1}",
                    "gate": payload["gate"],
                    "target": payload["target"],
                    "status": "pending",
                    "created_at": "2026-12-05T00:00:01Z",
                }
                self.gates.append(gate)
                return 0, json.dumps({"id": gate["id"]}), ""
            raise SystemExit(f"self-test: unexpected attempt {action}")

        def invoke(self, action: str, payload: dict, **kwargs) -> dict:
            self.invoked.append((action, payload))
            if action in ("documents.update", "documents.compose"):
                body = str(payload.get("body") or "")
                for row in self.rows:
                    if row.get("id") == payload.get("id"):
                        row.update(body=body, content_hash=hashlib.sha256(body.encode()).hexdigest(),
                                   version=int(row.get("version") or 1) + 1,
                                   updated_at="2026-12-05T00:00:00Z")
                        return dict(row)
                row = {
                    "id": f"new-{payload.get('category')}",
                    "category": payload.get("category"), "body": body, "version": 1,
                    "content_hash": hashlib.sha256(body.encode()).hexdigest(),
                    "updated_at": "2026-12-05T00:00:00Z", "published_at": None,
                }
                self.rows.append(row)
                return dict(row)
            return {"id": payload.get("id")}

    gates: list[dict] = []
    docs = DocsRunner(
        [
            {"id": "d1", "category": "project-brief", "version": 4,
             "content_hash": "stale", "published_at": None},
            {"id": "d2", "category": "gap-analysis", "version": 1,
             "published_at": "2026-11-26T00:00:00Z"},
        ],
        gates,
    )
    docs.ensure_documents()
    acts = [(action, payload.get("id")) for action, payload in docs.invoked]
    if acts != [("documents.update", "d1"), ("documents.publish", "d1"),
                ("approvals.request", None)]:
        raise SystemExit(
            f"self-test: the draft was not updated and stopped at its gate: {acts}"
        )
    if docs.invoked[0][1].get("body") != "# project-brief\n\nbody":
        raise SystemExit("self-test: the pack's body was not applied to the draft")
    if any(payload.get("id") == "d2" for _, payload in docs.invoked):
        raise SystemExit("self-test: an already-published row was written again")
    if len(gates) != 1 or gates[0].get("status") != "pending":
        raise SystemExit(f"self-test: the publish gate was not opened once: {gates}")
    if any(action == "approvals.decide" for action, _ in docs.invoked):
        raise SystemExit("self-test: the runner decided its own publish gate")

    # The approver decides; the re-run publishes the same draft without rewriting it (an edit
    # after the decision would make the gate stale) and without opening a second gate.
    gates[0]["status"] = "approved"
    rerun = DocsRunner(docs.rows, gates)
    rerun.ensure_documents()
    acts = [(action, payload.get("id")) for action, payload in rerun.invoked]
    if acts != [("documents.publish", "d1")]:
        raise SystemExit(f"self-test: the approved re-run did not publish the same draft: {acts}")
    if len(gates) != 1:
        raise SystemExit(f"self-test: the approved gate was requested again: {gates}")

    # A missing category is composed as a draft (never public at creation), and its publish
    # stops at a fresh gate; both categories are recorded as awaiting the approver.
    compose_gates: list[dict] = []
    fresh = DocsRunner([], compose_gates)
    fresh.ensure_documents()
    actions = [action for action, _ in fresh.invoked]
    if actions != ["documents.compose", "documents.publish", "approvals.request"] * 2:
        raise SystemExit(f"self-test: the composed draft sequence is {actions}")
    if any("publishable" in payload for action, payload in fresh.invoked
           if action == "documents.compose"):
        raise SystemExit("self-test: a compose still asks for public at creation")
    if len(fresh.awaiting_documents) != 2 or len(compose_gates) != 2:
        raise SystemExit(
            f"self-test: the awaiting documents are {fresh.awaiting_documents} / {compose_gates}"
        )

    # The close opens its two gates one after the other and decides neither: each run stops at the
    # open gate, a re-run opens no second one, and the project closes on the decided approval.
    class CloseRunner(Runner):
        def __init__(self, approvals: list[dict]) -> None:
            super().__init__(
                "S00", {"closure": {}}, ROOT / "docs" / "evidence" / "rework" / "S00" / "acts.md",
                False, closure_asset="asset-1",
            )
            self.project_id = "p1"
            self.approvals = approvals
            self.invoked: list[tuple[str, str | None]] = []

        def _read(self, action: str, payload: dict) -> dict:
            return {"items": self.approvals}

        def invoke(self, action: str, payload: dict, **kwargs) -> dict:
            self.invoked.append((action, kwargs.get("approval_id")))
            if action == "projects.close_request":
                return {"approval_id": "gate-1", "closure_asset_id": "asset-1"}
            return {"id": "gate-2" if action == "approvals.request" else "p1"}

    closure = {"id": "gate-1", "gate": "closure", "status": "pending"}
    close = {"id": "gate-2", "gate": "projects.close", "status": "pending"}
    for approvals, acts, awaited in (
        ([], [("projects.close_request", None)], ["closure gate-1"]),
        ([closure], [], ["closure gate-1"]),
        ([{**closure, "status": "approved"}], [("approvals.request", None)],
         ["projects.close gate-2"]),
        ([{**closure, "status": "approved"}, close], [], ["projects.close gate-2"]),
        ([{**closure, "status": "approved"}, {**close, "status": "approved"}],
         [("projects.close", "gate-2")], []),
    ):
        closing = CloseRunner(approvals)
        closing.close_project({"status": "active"})
        if closing.invoked != acts or closing.awaiting_closure != awaited:
            raise SystemExit(
                f"self-test: the close over {approvals} did {closing.invoked} and awaits "
                f"{closing.awaiting_closure}"
            )
    print("rework-project: self-test ok")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--project")
    parser.add_argument("--content", type=Path)
    parser.add_argument("--dry-run", action="store_true")
    parser.add_argument(
        "--documents-only",
        action="store_true",
        help="publish the content file's authored documents and stop; run no lifecycle step",
    )
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument(
        "--tranche-label",
        default="tranche 0",
        help="the tranche this batch reworks, e.g. 'tranche 1' (issue #526)",
    )
    parser.add_argument(
        "--demo-cadence",
        default=DEMO_CADENCE,
        help="the demo cadence row this tranche's deliverables are credited to",
    )
    parser.add_argument(
        "--acts",
        type=Path,
        help="the batch acts page (default docs/evidence/rework/<KEY>/acts.md)",
    )
    parser.add_argument(
        "--keep-active",
        action="store_true",
        help="rework but do not close: a project with an open issue is never closed (#526)",
    )
    parser.add_argument(
        "--closure-asset",
        help="the approved closure governed_asset a resumed run names as the destructive "
        "gate's typed evidence (the id the earlier run's close_request created)",
    )
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return
    if not args.project or not args.content:
        parser.error("--project and --content are required")
    content = json.loads(args.content.read_text(encoding="utf-8"))
    evidence = ROOT / "docs" / "evidence" / "rework" / args.project / "acts.md"
    evidence.parent.mkdir(parents=True, exist_ok=True)
    if not evidence.exists():
        today = datetime.now(timezone.utc).strftime("%Y-%m-%d")
        evidence.write_text(
            f"# {args.project} — retrospective rework acts ({today})\n\n"
            f"Delegation: `{DELEGATION}`. {args.tranche_label.capitalize()}.\n\n",
            encoding="utf-8",
        )
    runner = Runner(
        args.project,
        content,
        evidence,
        args.dry_run,
        demo_cadence=args.demo_cadence,
        tranche_label=args.tranche_label,
        acts_path=args.acts,
        keep_active=args.keep_active,
        closure_asset=args.closure_asset,
    )
    if args.documents_only:
        runner.documents_only()
        return
    runner.run()


if __name__ == "__main__":
    main()
