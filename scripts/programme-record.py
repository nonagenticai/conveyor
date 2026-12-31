#!/usr/bin/env python3
"""Record a conveyor governance act, read the row back, and refuse unverified claims.

One command performs a write through the deployed engine, reads the affected row (or list)
back, and exits non-zero when the read-back fails.  A write is any action that is not
read-only.  A write requires --evidence PATH (which must exist before anything is invoked)
and a resolvable read-back action; when either is missing nothing is invoked.

Transport (copied from scripts/ops-live-proof.sh):

  ssh -i "$CONVEYOR_SSH_KEY" -o ConnectTimeout=10 "$CONVEYOR_HOST" \
    sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n "$CONVEYOR_NAMESPACE" \
    exec -i "$CONVEYOR_DEPLOY" -- conveyor admin action invoke \
    --tenant "$TENANT" --name ACTION --input /dev/stdin \
    [--approval-id UUID] [--actor-id UUID]

JSON goes in on stdin; pretty JSON comes out on stdout.

Environment (real transport):
  CONVEYOR_SSH_KEY, CONVEYOR_HOST   required
  CONVEYOR_NAMESPACE                default conveyor
  CONVEYOR_DEPLOY                   default deploy/conveyor
  TENANT                            default nonagentic
  CONVEYOR_SSH_ACCEPT_NEW=1         opt in to StrictHostKeyChecking=accept-new for an ephemeral
                                    CI runner with no known_hosts entry; absent or any other
                                    value keeps StrictHostKeyChecking=yes (no TOFU on operator
                                    machines)

`--local-bin PATH` (or PROGRAMME_RECORD_LOCAL_BIN) runs `PATH admin action invoke` in-process
instead of in the pod, for actions or output categories the deployed image does not serve yet;
the process reads DATABASE_MIGRATE_URL and APP_KEY from the environment.

PROGRAMME_RECORD_CMD (or --command) replaces the transport with a stub command; --self-test
uses that hook and never touches the estate. `--quiet` prints only the action's JSON, so a
script can read a created id; the read-back still runs and still refuses an unverified write.

Read-back map (write -> read), used when --read-action is not given:
  tranches.authorise        -> tranches.list            (needs programme_id)
  programmes.baseline       -> programmes.baselines_list
  projects.programme_meta   -> projects.get
  architecture.board_decide -> architecture.board_get
  approvals.decide          -> approvals.list
  documents.publish         -> documents.get
  documents.create          -> documents.get            (read id from the write output)
  documents.update          -> documents.get
  pm.plan                   -> pm.get
  pm.close                  -> pm.get
  projects.reopen           -> projects.get
  projects.charter          -> pm.get
  projects.baseline         -> baselines.get            (read id from the write output)
  projects.close            -> projects.get
  architecture.contracts_request  -> architecture.contracts_get
  architecture.contracts_approve  -> architecture.contracts_get
  architecture.artifacts_create   -> architecture.artifacts_get
  architecture.artifacts_approve  -> architecture.artifacts_get
  architecture.reviews_record     -> architecture.reviews_get
  benefits.measure                -> benefits.measurement_list  (needs benefit_id)
  benefits.update                 -> benefits.get               (needs id)
  benefits.transition_upsert      -> benefits.transition_list   (needs programme_id)

When the deployed engine cannot yet serve a review read action, pass `--snapshot DIR`
(built with `conveyor snapshot --out DIR` AFTER the write, against the live database) and
the review is read back from `DIR/architecture.json`'s `compliance_reviews`; the output
prints the snapshot's `generated_at` (unless `--quiet` is given) so the evidence names the
snapshot that proved the row.

A create whose read input is the created row's id needs no --read-id-from-output: the
READBACK_ID_FROM_OUTPUT table supplies the field, unless --read-input (or an explicit
--read-id-from-output) overrides it.

Tranche exit gate pre-check (reporting only; the engine is authoritative): #4677/#4597
currently refuses every `tranches.review` continue/close and `tranches.authorise` in the
engine until the engine exit gate is built. The script-side gate below remains the operator's
pre-check and requires `--gate-snapshot DIR` (a fresh snapshot, built BEFORE the write)
and `--gate-head-sha SHA` (the fresh head the snapshot must be at, for example
`$(git rev-parse origin/main)`), and run `scripts/check-tranche-exit.py`'s shared gate
(`scripts/tranche_exit_gate.py`) over the reviewed tranche — resolved by `input.id` for a
review and by `input.review_id` for an authorisation. The snapshot manifest must carry a
non-empty `git_sha` equal to `--gate-head-sha` and a non-empty `generated_at`; every member
receipt must carry a non-empty `snapshot.git_sha` equal to that head, `verdict: green`, and at
least one passing check. A red, stale, malformed or checkless receipt, or a missing receipt,
makes the command exit non-zero naming the blocking members and invoke no transport. A
`pause` or `stop` review authorises nothing and is recorded without the gate. Receipts are
read from the repository default `docs/evidence/rework` or, for snapshot fixtures, the
snapshot's own `evidence/` directory; `--gate-evidence-dir DIR` is refused for any other path.

Enforcement boundary: this gate runs only on the `scripts/programme-record.py` write path.
Direct HTTP/MCP action invocations (`tranches.review`/`tranches.authorise`) and
`scripts/promote-record.py --apply` journal replay bypass it until the engine boundary checks
the same exit.

Python 3 stdlib only; no shell strings, no network libraries.
"""

import argparse
import json
import os
from pathlib import Path
import shlex
import subprocess
import sys
import tempfile
import uuid

SCRIPTS = Path(__file__).resolve().parent
if str(SCRIPTS) not in sys.path:
    sys.path.insert(0, str(SCRIPTS))
import tranche_exit_gate as tranche_gate  # noqa: E402

DEFAULT_NAMESPACE = "conveyor"
DEFAULT_GATE_EVIDENCE = Path(__file__).resolve().parent.parent / "docs" / "evidence" / "rework"
HEX_SHA_CHARS = frozenset("0123456789abcdefABCDEF")
DEFAULT_DEPLOY = "deploy/conveyor"
DEFAULT_CONTAINER = "conveyor"
DEFAULT_TENANT = "nonagentic"
DEFAULT_READ_ACTION = "programmes.list"

READBACK_MAP = {
    "tranches.authorise": "tranches.list",
    "tranches.update": "tranches.list",
    "programmes.baseline": "programmes.baselines_list",
    "programmes.baseline_approve": "programmes.baselines_list",
    "projects.programme_meta": "projects.get",
    "architecture.board_decide": "architecture.board_get",
    "approvals.decide": "approvals.list",
    "documents.publish": "documents.get",
    "documents.compose": "documents.get",
    "documents.create": "documents.get",
    "documents.update": "documents.get",
    "registers.create": "registers.get",
    "registers.update": "registers.get",
    "benefits.measure": "benefits.measurement_list",
    "benefits.update": "benefits.get",
    "benefits.transition_upsert": "benefits.transition_list",
    "pm.plan": "pm.get",
    "pm.close": "pm.get",
    "projects.close_request": "projects.get",
    "projects.close": "projects.get",
    "projects.reopen": "projects.get",
    "projects.charter": "pm.get",
    "projects.baseline": "baselines.get",
    "architecture.contracts_request": "architecture.contracts_get",
    "architecture.contracts_approve": "architecture.contracts_get",
    "architecture.artifacts_create": "architecture.artifacts_get",
    "architecture.artifacts_approve": "architecture.artifacts_get",
    "architecture.reviews_record": "architecture.reviews_get",
    "cadences.create": "cadences.list",
    "cadences.update": "cadences.list",
    "cadences.credit_demo": "cadences.credit_list",
    "lessons.propose": "programme_lessons.list",
    "wbs.create": "wbs.get",
    "wbs.update": "wbs.get",
    "tranches.review": "tranches.review_list",
}

# A create whose read-back is the row it just made. The write output's field is the read
# input's `id`; --read-input and an explicit --read-id-from-output both override this.
READBACK_ID_FROM_OUTPUT = {
    "documents.create": "id",
    "documents.compose": "id",
    "registers.create": "id",
    "wbs.create": "id",
    "projects.baseline": "baseline_id",
    "architecture.contracts_request": "id",
    "architecture.artifacts_create": "id",
    "architecture.reviews_record": "id",
}

# A read-back that needs identifiers different from the write's input.
READBACK_REQUIRED_INPUT = {
    "tranches.list": ("programme_id",),
    "benefits.measurement_list": ("benefit_id",),
    "benefits.get": ("id",),
    "benefits.transition_list": ("programme_id",),
}

# A write whose row is read back from the product's own snapshot of the live database,
# because the deployed engine serves no read action for it yet. The directory must be
# built AFTER the write; the value is (snapshot file, collection).
READBACK_SNAPSHOT = {
    "architecture.reviews_record": ("architecture.json", "compliance_reviews"),
}

# Explicit allowlist; the suffix rule below keeps list/get actions read-only without
# having to enumerate every read action in the registry.
READ_ONLY_ACTIONS = {
    "documents.download",
    "tranches.list",
    "programmes.list",
    "programmes.get",
    "programmes.baselines_list",
    # The stream matrix is a read (effect read); the reset runner reads it to prove the
    # BLOG-PROGRAMME/CODING-DRILL membership fix and to skip an already-fixed swap.
    "programmes.stream_matrix",
    "projects.get",
    "architecture.board_get",
    # The plural reads do not end in `list`/`get`, so the suffix rule below misses them.
    "architecture.artifacts_links",
    "architecture.artifacts_entries",
    # The authoring reads do not end in `list`/`get` either (`authoring.assets`,
    # `authoring.intakes` are the route's plural reads).
    "authoring.assets",
    "authoring.intakes",
    "approvals.list",
    "documents.get",
    "pm.get",
}


def fail(message, code=1):
    print(f"FAILED: {message}", file=sys.stderr)
    raise SystemExit(code)


def is_read_only(action):
    if action in READ_ONLY_ACTIONS:
        return True
    method = action.rsplit(".", 1)[-1]
    return method.endswith("list") or method.endswith("get")


def load_json_arg(raw, label):
    if raw.startswith("@"):
        path = raw[1:]
        try:
            with open(path, encoding="utf-8") as handle:
                text = handle.read()
        except OSError as error:
            fail(f"{label}: cannot read {path}: {error}", 2)
    else:
        text = raw
    try:
        value = json.loads(text)
    except ValueError as error:
        fail(f"{label}: not JSON: {error}", 2)
    if not isinstance(value, dict):
        fail(f"{label}: must be a JSON object", 2)
    return value


def uuid_arg(raw, label):
    if raw is None:
        return None
    try:
        uuid.UUID(raw)
    except ValueError:
        fail(f"{label}: not a UUID: {raw!r}", 2)
    return raw


def shell_join(command):
    return " ".join(shlex.quote(part) for part in command)


class Transport:
    """Builds the argv for the deployed CLI, a local binary, or the self-test stub."""

    def __init__(self, command=None, local_bin=None):
        self.command = command or os.environ.get("PROGRAMME_RECORD_CMD")
        self.local_bin = local_bin or os.environ.get("PROGRAMME_RECORD_LOCAL_BIN")
        self.tenant = os.environ.get("TENANT") or DEFAULT_TENANT

    def build(self, action, approval_id=None, actor_id=None, if_match=None):
        args = [
            "admin", "action", "invoke",
            "--tenant", self.tenant,
            "--name", action,
            "--input", "/dev/stdin",
        ]
        if approval_id:
            args += ["--approval-id", approval_id]
        if actor_id:
            args += ["--actor-id", actor_id]
        if if_match is not None:
            args += ["--if-match", str(if_match)]
        if self.local_bin:
            # A branch-built binary runs the same action layer against the live database
            # (`DATABASE_MIGRATE_URL`, `APP_KEY`); used only for actions and output categories
            # the deployed image does not serve yet.
            return [self.local_bin] + args
        tail = ["conveyor"] + args
        if self.command:
            return shlex.split(self.command) + tail
        key = os.environ.get("CONVEYOR_SSH_KEY")
        host = os.environ.get("CONVEYOR_HOST")
        if not key:
            fail("CONVEYOR_SSH_KEY is required for the real transport", 2)
        if not host:
            fail("CONVEYOR_HOST is required for the real transport", 2)
        namespace = os.environ.get("CONVEYOR_NAMESPACE") or DEFAULT_NAMESPACE
        deploy = os.environ.get("CONVEYOR_DEPLOY") or DEFAULT_DEPLOY
        # The deployment carries the app container plus a migrate init container; without `-c`
        # kubectl prints "Defaulted container ... out of: ..." on every call, and a factory's
        # first `rework:` line then carries that notice instead of the real refusal — which hid
        # `closure_mandatory_artefacts_missing` from rework-batch's resumable path (2026-11-29).
        container = os.environ.get("CONVEYOR_CONTAINER") or DEFAULT_CONTAINER
        # accept-new trusts the host key on first contact, which is only safe on an ephemeral
        # CI runner with no known_hosts entry for the tailnet host. It is opt-in here
        # (CONVEYOR_SSH_ACCEPT_NEW=1, set only on the walk-corpus step); operator machines keep
        # StrictHostKeyChecking=yes so a fresh host key in known_hosts is never TOFU-accepted.
        host_key = (
            "accept-new"
            if (os.environ.get("CONVEYOR_SSH_ACCEPT_NEW") or "").strip().lower()
            in ("1", "true", "yes")
            else "yes"
        )
        options = [
            "-i",
            key,
            "-o",
            "ConnectTimeout=10",
            "-o",
            f"StrictHostKeyChecking={host_key}",
        ]
        if os.environ.get("CONVEYOR_SSH_NO_MUX"):
            # A run that opens many channels concurrently must not saturate one shared
            # ControlMaster connection (sshd MaxSessions 10): each call opens its own
            # connection. Default behaviour keeps the operator's connection reuse.
            options += ["-o", "ControlMaster=no", "-o", "ControlPath=none"]
        return [
            "ssh", *options, host,
            "sudo", "KUBECONFIG=/etc/rancher/k3s/k3s.yaml",
            "kubectl", "-n", namespace, "exec", "-i", "-c", container, deploy, "--",
        ] + tail


def is_log_record(value):
    """A binary log record: a JSON object carrying `timestamp`, `level` and `fields`."""
    return isinstance(value, dict) and all(
        key in value for key in ("timestamp", "level", "fields")
    )


def parse_action_output(output):
    """The action's JSON value from transport output that may carry log lines.

    The deployed binary logs single-line JSON records to stdout ahead of (or after) the
    action payload (a WARN "slow statement" line hid `model_views.list` on 2026-12-09).
    A payload that is the whole output of any JSON type parses first; otherwise the first
    `{` or `[` at a line start that decodes to a value which is not a log record is the
    payload. No such value is a refusal, never a guess.
    """
    decoder = json.JSONDecoder()
    stripped = output.strip()
    if stripped:
        try:
            value = json.loads(stripped)
        except ValueError:
            pass
        else:
            if not is_log_record(value):
                return value
    offset = 0
    for line in output.splitlines(keepends=True):
        content = line.lstrip()
        if content[:1] in ("{", "["):
            start = offset + (len(line) - len(content))
            try:
                value, _ = decoder.raw_decode(output, start)
            except ValueError:
                pass
            else:
                if not is_log_record(value):
                    return value
        offset += len(line)
    raise ValueError("no action JSON in transport output")


def execute(transport, action, payload, approval_id=None, actor_id=None, if_match=None):
    command = transport.build(
        action, approval_id=approval_id, actor_id=actor_id, if_match=if_match
    )
    stdin = json.dumps(payload, separators=(",", ":")) + "\n"
    if isinstance(payload, dict) and "input" in payload:
        # The admin CLI unwraps a top-level "input" as its envelope; an action whose own input
        # carries that key (`approvals.request`) must be wrapped so the key survives.
        stdin = json.dumps({"input": payload}, separators=(",", ":")) + "\n"
    env = None
    if transport.local_bin:
        # The binary logs to stdout; RUST_LOG=error keeps it quiet, and parse_action_output
        # tolerates any log line that still gets through.
        env = dict(os.environ)
        env.setdefault("RUST_LOG", "error")
    try:
        completed = subprocess.run(
            command,
            input=stdin,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            env=env,
        )
    except OSError as error:
        fail(f"{action}: cannot run transport: {error}")
    if completed.returncode != 0:
        if completed.stderr:
            sys.stderr.write(completed.stderr)
        if completed.stdout.strip():
            sys.stderr.write(completed.stdout)
        fail(f"{action}: transport exited {completed.returncode}")
    try:
        return parse_action_output(completed.stdout)
    except ValueError:
        fail(f"{action}: transport output is not JSON: {completed.stdout[:500]!r}")


def require_evidence(path):
    if not path:
        fail("a write requires --evidence PATH; the path must exist before the action runs")
    if not os.path.exists(path):
        fail(f"evidence path does not exist: {path}")


def tranche_exit_gate_check(
    action, payload, gate_snapshot, gate_evidence_dir, gate_head_sha,
    gate_main_ref=None, gate_floor_sha=None,
):
    """Refuse a passing tranche review/authorisation unless check-tranche-exit exits 0.

    Returns None when the action is not gated (a pause/stop review authorises nothing).
    Otherwise resolves the reviewed tranche from the snapshot, judges its member receipts at
    the review's accepted snapshot sha (`evidence.snapshot_sha`, 40-hex) — falling back to
    `--gate-head-sha` when the payload carries none — instead of requiring the tip of main,
    and fails before any transport call when the exit is unmet, the accepted sha is not an
    ancestor of main or is before the round floor (when `--gate-main-ref` / `--gate-floor-sha`
    are given), or the snapshot cannot resolve the tranche.
    """
    tranche_id = None
    review_id = None
    if action == "tranches.review":
        decision = str(payload.get("decision") or "").strip()
        if decision not in tranche_gate.GATED_REVIEW_DECISIONS:
            return None
        tranche_id = payload.get("id")
        if not tranche_id:
            fail("tranches.review needs input.id (the tranche) to run the tranche-exit gate")
    elif action == "tranches.authorise":
        review_id = payload.get("review_id")
        if not review_id:
            fail("tranches.authorise needs input.review_id to run the tranche-exit gate")
    else:
        return None
    if not gate_snapshot:
        fail(
            f"{action}: a passing tranche review/authorisation requires --gate-snapshot DIR "
            "(the snapshot the exit gate judges) and exits 0 from scripts/check-tranche-exit.py"
        )
    evidence_block = payload.get("evidence") if isinstance(payload.get("evidence"), dict) else {}
    nested = (
        evidence_block.get("snapshot")
        if isinstance(evidence_block.get("snapshot"), dict)
        else {}
    )
    # #4677: adjudicate at the review's accepted snapshot sha, not at the fresh tip of main.
    accepted = str(
        evidence_block.get("snapshot_sha") or nested.get("git_sha") or gate_head_sha or ""
    ).strip()
    if not accepted:
        fail(
            f"{action}: a passing tranche review/authorisation requires the review's accepted "
            "snapshot sha (evidence.snapshot_sha) or --gate-head-sha SHA"
        )
    if len(accepted) != 40 or any(character not in HEX_SHA_CHARS for character in accepted):
        fail(
            f"{action}: the accepted snapshot sha {accepted!r} is not a 40-character hex commit id"
        )
    snapshot = Path(gate_snapshot)
    if not snapshot.is_dir():
        fail(f"{action}: --gate-snapshot {gate_snapshot} is not a directory")
    default_evidence = DEFAULT_GATE_EVIDENCE.resolve()
    bundled_evidence = (snapshot / "evidence").resolve()
    if gate_evidence_dir:
        evidence = Path(gate_evidence_dir).resolve()
        if evidence not in (default_evidence, bundled_evidence):
            fail(
                f"{action}: --gate-evidence-dir must be the repository default "
                f"{default_evidence} or the snapshot's own evidence/ directory "
                f"{bundled_evidence}; refusing {gate_evidence_dir}"
            )
    else:
        evidence = default_evidence
    try:
        number = tranche_gate.resolve_tranche_number(
            snapshot,
            tranche_id=None if review_id else str(tranche_id),
            review_id=str(review_id) if review_id else None,
        )
    except ValueError as error:
        fail(f"{action}: {error}")
    try:
        report = tranche_gate.judge_snapshot(
            snapshot,
            evidence,
            number,
            expect_sha=accepted,
            main_ref=gate_main_ref or None,
            floor_sha=gate_floor_sha or None,
        )
    except (OSError, ValueError, KeyError) as error:
        fail(f"{action}: tranche-exit gate cannot read the snapshot {snapshot}: {error}")
    if not report["ready"]:
        fail(
            f"{action}: tranche {number} exit unmet — "
            + "; ".join(report["blocking"])
            + " (run: python3 scripts/check-tranche-exit.py --tranche "
            + str(number)
            + " --snapshot "
            + str(snapshot)
            + " --expect-sha "
            + accepted
            + ")"
        )
    return report


def resolve_readback(action, write_input, read_action_arg, read_input_arg):
    read_action = read_action_arg or READBACK_MAP.get(action)
    if not read_action:
        fail(f"{action}: no read-back mapping; pass --read-action (cannot verify the write)")
    if read_input_arg is not None:
        read_input = load_json_arg(read_input_arg, "--read-input")
    else:
        read_input = dict(write_input)
    missing = [key for key in READBACK_REQUIRED_INPUT.get(read_action, ()) if key not in read_input]
    if missing:
        fail(
            f"{action}: read-back {read_action} needs {', '.join(missing)}; "
            "pass --read-input JSON"
        )
    return read_action, read_input


def load_snapshot_row(snapshot_dir, filename, collection, row_id):
    """The row the product's own snapshot shows, or None when it is absent."""
    path = os.path.join(snapshot_dir, filename)
    try:
        with open(path, encoding="utf-8") as handle:
            document = json.load(handle)
    except OSError as error:
        fail(f"snapshot: cannot read {path}: {error}")
    except ValueError as error:
        fail(f"snapshot: {path} is not JSON: {error}")
    if not isinstance(document, dict):
        fail(f"snapshot: {path} must be a JSON object")
    rows = document.get(collection)
    if not isinstance(rows, list):
        fail(f"snapshot: {path} has no {collection} list")
    for row in rows:
        if isinstance(row, dict) and row.get("id") == row_id:
            return row
    return None


def snapshot_generated_at(snapshot_dir):
    """When the snapshot was built; evidence must show which snapshot proved the row."""
    path = os.path.join(snapshot_dir, "programme.json")
    try:
        with open(path, encoding="utf-8") as handle:
            document = json.load(handle)
    except (OSError, ValueError):
        return None
    if isinstance(document, dict):
        return document.get("generated_at")
    return None


def has_row(value):
    """A read-back row exists: non-null, non-empty, and not an empty list/get payload."""
    if value is None:
        return False
    if isinstance(value, bool):
        return value
    if isinstance(value, (str, list, dict)) and not value:
        return False
    if isinstance(value, dict):
        if value.get("ok") is False:
            return False
        for key in ("items", "rows", "results"):
            candidate = value.get(key)
            if isinstance(candidate, (list, dict)):
                return bool(candidate)
    return True


def match_row(value, pairs):
    """The one row in a list read-back that matches every FIELD=VALUE pair."""
    rows = None
    if isinstance(value, dict):
        for key in ("items", "rows", "results"):
            if isinstance(value.get(key), list):
                rows = value[key]
                break
    elif isinstance(value, list):
        rows = value
    if rows is None:
        return None, "the read-back is not a list; --read-match cannot apply"
    for row in rows:
        if isinstance(row, dict) and all(
            str(row.get(field)) == expected for field, expected in pairs
        ):
            return row, None
    rendered = ", ".join(f"{field}={expected}" for field, expected in pairs)
    return None, f"no row matches {rendered}"


def print_result(kind, action, value):
    print(f"== {kind}: {action} ==")
    print(json.dumps(value, indent=2))


def print_plan(label, action, payload, command, evidence=None):
    print(f"== dry-run {label}: {action} ==")
    if evidence is not None:
        print(f"evidence: {evidence}")
    print(f"command: {shell_join(command)}")
    print(f"input: {json.dumps(payload, separators=(',', ':'))}")


def run_check(args, transport):
    action = args.action or DEFAULT_READ_ACTION
    if not is_read_only(action):
        fail(f"--check is read-only and refuses the write action {action}")
    payload = load_json_arg(args.input, "--input") if args.input else {}
    actor_id = uuid_arg(args.actor_id, "--actor-id")
    command = transport.build(action, actor_id=actor_id)
    if args.dry_run:
        print_plan("check", action, payload, command)
        return 0
    result = execute(transport, action, payload, actor_id=actor_id)
    if args.quiet:
        print(json.dumps(result, separators=(",", ":")))
    else:
        print_result("check", action, result)
    return 0


def run_record(args, transport):
    action = args.action
    if action is None:
        fail("--action NAME is required (or use --check)", 2)
    if not args.input:
        fail("--input JSON|@FILE is required", 2)
    payload = load_json_arg(args.input, "--input")
    actor_id = uuid_arg(args.actor_id, "--actor-id")
    approval_id = uuid_arg(args.approval_id, "--approval-id")
    if_match = args.if_match

    if is_read_only(action):
        command = transport.build(action, actor_id=actor_id)
        if args.dry_run:
            print_plan("read", action, payload, command)
            return 0
        result = execute(transport, action, payload, actor_id=actor_id)
        if args.quiet:
            print(json.dumps(result, separators=(",", ":")))
        else:
            print_result("read", action, result)
        return 0

    require_evidence(args.evidence)
    tranche_exit_gate_check(
        action,
        payload,
        args.gate_snapshot,
        args.gate_evidence_dir,
        args.gate_head_sha,
        args.gate_main_ref,
        args.gate_floor_sha,
    )
    snapshot_source = READBACK_SNAPSHOT.get(action) if args.snapshot else None
    if snapshot_source:
        read_action = f"snapshot:{snapshot_source[1]}"
        read_input = {}
    else:
        read_action, read_input = resolve_readback(
            action, payload, args.read_action, args.read_input
        )
    read_id_field = args.read_id_from_output
    if read_id_field is None and args.read_input is None:
        read_id_field = READBACK_ID_FROM_OUTPUT.get(action)

    if args.dry_run:
        planned_read = (
            {"id": f"<from write output: {read_id_field}>"}
            if read_id_field
            else read_input
        )
        print_plan(
            "write", action, payload,
            transport.build(
                action, approval_id=approval_id, actor_id=actor_id, if_match=if_match
            ),
            evidence=args.evidence,
        )
        if snapshot_source:
            print(f"== dry-run read-back: {read_action} ==")
            print(f"snapshot: {args.snapshot}")
            return 0
        print_plan(
            "read-back", read_action, planned_read,
            transport.build(read_action, actor_id=actor_id),
        )
        return 0

    write_result = execute(
        transport, action, payload, approval_id=approval_id, actor_id=actor_id,
        if_match=if_match,
    )
    if args.quiet:
        print(json.dumps(write_result, separators=(",", ":")))
    else:
        print_result("write", action, write_result)
    created_id = None
    created_match: list[str] = []
    if read_id_field:
        created_id = write_result.get(read_id_field)
        if not isinstance(created_id, str) or not created_id:
            fail(f"the write returned no {read_id_field!r}; cannot read it back")
        if args.read_input is None:
            read_input = {"id": created_id}
        else:
            # The read action's schema is its own (a list read takes the parent id, not the
            # child's); the created id is proved by matching it in the rows returned.
            created_match = [f"id={created_id}"]
    if snapshot_source:
        if not created_id:
            fail(f"{action}: a snapshot read-back needs the created id (--read-id-from-output)")
        filename, collection = snapshot_source
        if args.snapshot_command:
            refreshed = subprocess.run(
                shlex.split(args.snapshot_command), capture_output=True, text=True
            )
            if refreshed.returncode != 0:
                fail(
                    f"{action}: --snapshot-command exited {refreshed.returncode}: "
                    f"{refreshed.stderr.strip()[:400]}"
                )
        row = load_snapshot_row(args.snapshot, filename, collection, created_id)
        if not has_row(row):
            fail(
                f"snapshot read-back found no {collection} row {created_id}; "
                f"the {action} write is unverified"
            )
        generated_at = snapshot_generated_at(args.snapshot)
        if not generated_at:
            fail(f"snapshot {args.snapshot} has no generated_at; rebuild it and retry")
        if not args.quiet:
            print(f"snapshot: {args.snapshot} generated_at={generated_at}")
            print_result("read-back", read_action, row)
        return 0
    read_result = execute(transport, read_action, read_input, actor_id=actor_id)
    if args.read_match or created_match:
        pairs = []
        for item in list(args.read_match or []) + created_match:
            if "=" not in item:
                fail(f"--read-match needs FIELD=VALUE, got {item!r}", 2)
            field, expected = item.split("=", 1)
            pairs.append((field.strip(), expected))
        row, error = match_row(read_result, pairs)
        if error:
            fail(f"read-back {read_action}: {error}; the {action} write is unverified")
        read_result = row
    if not has_row(read_result):
        fail(f"read-back {read_action} returned no row; the {action} write is unverified")
    if not args.quiet:
        print_result("read-back", read_action, read_result)
    return 0


SELF_TEST_STUB = """#!/usr/bin/env python3
import json
import os
import sys

argv = sys.argv[1:]
raw = sys.stdin.read()
try:
    payload = json.loads(raw) if raw.strip() else {}
except ValueError:
    payload = None

log = os.environ.get("PROGRAMME_RECORD_LOG")
if log:
    with open(log, "a", encoding="utf-8") as handle:
        handle.write(json.dumps({"argv": argv, "input": payload}) + "\\n")

name = argv[argv.index("--name") + 1] if "--name" in argv else None
stdout_log = os.environ.get("PROGRAMME_RECORD_STDOUT_LOG")
if stdout_log in ("before", "only"):
    print(json.dumps({
        "timestamp": "2026-12-09T00:00:00Z",
        "level": "WARN",
        "fields": {"elapsed_ms": 5120, "statement": name},
    }))
if stdout_log == "only":
    sys.exit(0)
if name == "tranches.review" and os.environ.get("PROGRAMME_RECORD_ENGINE_REFUSE") == "tranches.review":
    decision = payload.get("decision") if isinstance(payload, dict) else None
    if decision in ("continue", "close"):
        print("tranche_exit_gate_unavailable: #4677/#4597: the engine tranche exit gate is not built yet; tranche closing/continuing is refused until it exists", file=sys.stderr)
        sys.exit(1)
if name and os.environ.get("PROGRAMME_RECORD_EMPTY") == name:
    print("null")
elif name == "documents.compose":
    print(json.dumps({"id": "doc-1", "title": "composed"}))
elif name and name.endswith(".list") and os.environ.get("PROGRAMME_RECORD_LIST"):
    print(json.dumps({"items": [{"id": "row-1", "kind": "pi", "period": "tranche-0"}]}))
else:
    print(json.dumps({"ok": True, "id": "row-1", "baseline_id": "row-1", "action": name, "input": payload}))
"""


def self_test():
    script = os.path.abspath(__file__)
    workdir = tempfile.mkdtemp(prefix="programme-record-selftest-")
    stub = os.path.join(workdir, "transport-stub.py")
    log = os.path.join(workdir, "calls.jsonl")
    evidence = os.path.join(workdir, "evidence.txt")
    with open(stub, "w", encoding="utf-8") as handle:
        handle.write(SELF_TEST_STUB)
    with open(evidence, "w", encoding="utf-8") as handle:
        handle.write("self-test evidence\n")

    cleared = (
        "CONVEYOR_SSH_KEY", "CONVEYOR_HOST", "CONVEYOR_NAMESPACE", "CONVEYOR_DEPLOY",
        "TENANT", "PROGRAMME_RECORD_CMD", "PROGRAMME_RECORD_LOG", "PROGRAMME_RECORD_EMPTY",
        "PROGRAMME_RECORD_STDOUT_LOG", "PROGRAMME_RECORD_ENGINE_REFUSE", "CONVEYOR_SSH_ACCEPT_NEW",
    )
    failures = []
    total = 0

    def child(argv, extra_env):
        env = {key: value for key, value in os.environ.items() if key not in cleared}
        env.update(extra_env)
        return subprocess.run(
            [sys.executable, "-I", script, *argv],
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            env=env,
            cwd=workdir,
        )

    def calls():
        if not os.path.exists(log):
            return []
        with open(log, encoding="utf-8") as handle:
            return [json.loads(line) for line in handle if line.strip()]

    def actions():
        found = []
        for call in calls():
            argv = call["argv"]
            found.append(argv[argv.index("--name") + 1])
        return found

    def run_case(name, argv, extra_env, should_pass, verify=None):
        nonlocal total
        total += 1
        if os.path.exists(log):
            os.remove(log)
        completed = child(argv, extra_env)
        problems = []
        if should_pass and completed.returncode != 0:
            problems.append(f"exit {completed.returncode}, expected 0")
        if not should_pass and completed.returncode == 0:
            problems.append("exit 0, expected non-zero")
        if verify:
            try:
                problems.extend(verify(completed))
            except Exception as error:  # a broken assertion is a failure
                problems.append(f"verification raised {error!r}")
        if problems:
            failures.append(name)
            print(f"FAIL {name}")
            for problem in problems:
                print(f"  - {problem}")
            print(f"  stdout: {completed.stdout.strip()[:1500]}")
            print(f"  stderr: {completed.stderr.strip()[:1500]}")
        else:
            print(f"PASS {name}")

    fake_env = {
        "PROGRAMME_RECORD_CMD": shlex.join([sys.executable, "-I", stub]),
        "PROGRAMME_RECORD_LOG": log,
    }
    real_env = {"CONVEYOR_SSH_KEY": "/keys/none", "CONVEYOR_HOST": "ops@example.invalid"}

    # The tranche-exit gate fixture: a fresh snapshot at gate_head with generated_at, tranche 0
    # (member M1), a continue review R, and one passing receipt in the snapshot's evidence/ dir.
    gate_head = "a" * 40
    gate_old = "b" * 40
    gate_snapshot = os.path.join(workdir, "gate-snapshot")
    gate_evidence = os.path.join(gate_snapshot, "evidence")
    os.makedirs(gate_evidence)

    def write_gate_manifest(manifest):
        with open(os.path.join(gate_snapshot, "manifest.json"), "w", encoding="utf-8") as handle:
            json.dump(manifest, handle)

    write_gate_manifest(
        {"git_sha": gate_head, "generated_at": "2026-12-25T00:00:00Z"}
    )
    with open(os.path.join(gate_snapshot, "programme.json"), "w", encoding="utf-8") as handle:
        json.dump(
            {"projects": [{"key": "M1", "status": "active", "meta": {"tranche": 0}}]},
            handle,
        )
    with open(os.path.join(gate_snapshot, "msp.json"), "w", encoding="utf-8") as handle:
        json.dump(
            {
                "tranches": [{"id": "tranche-1", "number": 0, "state": "in_review"}],
                "tranche_reviews": [
                    {
                        "id": "review-1",
                        "tranche_id": "tranche-1",
                        "decision": "continue",
                    }
                ],
            },
            handle,
        )

    def gate_receipt(verdict="green", sha=gate_head, checks=None, snapshot=None):
        receipt = {
            "project": "M1",
            "verdict": verdict,
            "snapshot": {"git_sha": sha} if snapshot is None else snapshot,
            "checks": (
                [{"id": "M1-project", "result": "pass"}] if checks is None else checks
            ),
        }
        with open(os.path.join(gate_evidence, "M1.json"), "w", encoding="utf-8") as handle:
            json.dump(receipt, handle)

    gate_receipt()
    gate_argv = [
        "--gate-snapshot",
        gate_snapshot,
        "--gate-head-sha",
        gate_head,
        "--gate-evidence-dir",
        gate_evidence,
    ]
    write_input = '{"review_id":"review-1","programme_id":"p1","note":"write"}'
    read_input = '{"programme_id":"p1","note":"read"}'
    write_argv = [
        "--action", "tranches.authorise",
        "--input", write_input,
        "--read-input", read_input,
        "--evidence", evidence,
        *gate_argv,
    ]

    run_case(
        "evidence-missing refusal makes no call",
        ["--action", "tranches.authorise", "--input", write_input, "--read-input", read_input],
        fake_env,
        False,
        lambda completed: (
            [] if "evidence" in (completed.stdout + completed.stderr).lower()
            else ["refusal does not mention evidence"]
        ) + ([] if not os.path.exists(log) else ["the transport was called"]),
    )

    def verify_dry_run(completed):
        problems = []
        if os.path.exists(log):
            problems.append("the stub transport was called")
        for needle in (
            "command:",
            "evidence:",
            "--name tranches.authorise",
            "--name tranches.list",
            '"programme_id":"p1"',
            '"note":"write"',
            '"note":"read"',
        ):
            if needle not in completed.stdout:
                problems.append(f"dry-run output is missing {needle!r}")
        planned = child(write_argv + ["--dry-run"], real_env)
        if planned.returncode != 0:
            problems.append(f"real dry-run exited {planned.returncode}: {planned.stderr.strip()}")
        for needle in (
            "ssh -i /keys/none",
            "-o ConnectTimeout=10",
            "-o StrictHostKeyChecking=yes",
            "ops@example.invalid",
            "sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml",
            "kubectl -n conveyor exec -i -c conveyor deploy/conveyor --",
            "conveyor admin action invoke",
            "--tenant nonagentic",
            "--name tranches.authorise",
            "--input /dev/stdin",
        ):
            if needle not in planned.stdout:
                problems.append(f"real transport command is missing {needle!r}")
        if "accept-new" in planned.stdout:
            problems.append("the default operator transport must not accept a new host key")
        return problems

    run_case(
        "dry-run prints and calls nothing",
        write_argv + ["--dry-run"],
        fake_env,
        True,
        verify_dry_run,
    )

    def verify_accept_new(completed):
        problems = []
        if "StrictHostKeyChecking=accept-new" not in completed.stdout:
            problems.append("the CI opt-in did not pass StrictHostKeyChecking=accept-new")
        if "StrictHostKeyChecking=yes" in completed.stdout:
            problems.append("the CI opt-in still passed StrictHostKeyChecking=yes")
        if os.path.exists(log):
            problems.append("the stub transport was called")
        return problems

    run_case(
        "dry-run accepts a new SSH host key only with CONVEYOR_SSH_ACCEPT_NEW=1",
        write_argv + ["--dry-run"],
        dict(real_env, CONVEYOR_SSH_ACCEPT_NEW="1"),
        True,
        verify_accept_new,
    )

    def verify_write(completed):
        problems = []
        if actions() != ["tranches.authorise", "tranches.list"]:
            problems.append(f"calls were {actions()!r}")
        else:
            recorded = calls()
            if recorded[0]["input"] != json.loads(write_input):
                problems.append("the write did not receive --input")
            if recorded[1]["input"] != json.loads(read_input):
                problems.append("the read-back did not receive --read-input")
        for needle in ("== write: tranches.authorise ==", "== read-back: tranches.list =="):
            if needle not in completed.stdout:
                problems.append(f"stdout is missing {needle!r}")
        return problems

    run_case(
        "write with read-back prints both",
        write_argv,
        fake_env,
        True,
        verify_write,
    )

    # Tranche exit gate: stale, red, checkless, malformed or missing member receipts, invalid
    # snapshot manifests, a wrong expected head, a missing head flag and an external evidence
    # directory all refuse the passing act before any transport call; a green fresh receipt
    # with a passing check admits it; a pause review authorises nothing.
    def refused(completed, needle, message):
        text = (completed.stdout + completed.stderr).lower()
        return ([] if needle.lower() in text else [message]) + (
            [] if not os.path.exists(log) else ["the transport was called"]
        )

    gate_receipt(sha=gate_old)
    run_case(
        "tranche-exit gate refuses authorise on a stale receipt",
        write_argv,
        fake_env,
        False,
        lambda completed: refused(
            completed, "stale", "refusal does not name the stale member"
        ),
    )

    gate_receipt(verdict="red")
    continue_argv = [
        "--action", "tranches.review",
        "--input", '{"id":"tranche-1","decision":"continue"}',
        "--read-input", '{"programme_id":"p1"}',
        "--evidence", evidence,
        *gate_argv,
    ]
    run_case(
        "tranche-exit gate refuses a continue review on a red member",
        continue_argv,
        fake_env,
        False,
        lambda completed: refused(
            completed, "red", "refusal does not name the red member"
        ),
    )

    gate_receipt(checks=[])
    run_case(
        "tranche-exit gate refuses a green receipt with no checks",
        continue_argv,
        fake_env,
        False,
        lambda completed: refused(
            completed, "checks", "refusal does not name the missing checks"
        ),
    )

    gate_receipt(snapshot="not-an-object")
    run_case(
        "tranche-exit gate refuses a malformed receipt without a traceback",
        continue_argv,
        fake_env,
        False,
        lambda completed: refused(
            completed, "malformed", "refusal does not name the malformed receipt"
        ),
    )

    gate_receipt(sha="")
    run_case(
        "tranche-exit gate refuses a receipt with no snapshot sha",
        continue_argv,
        fake_env,
        False,
        lambda completed: refused(
            completed, "snapshot.git_sha", "refusal does not name the missing snapshot sha"
        ),
    )

    os.remove(os.path.join(gate_evidence, "M1.json"))
    run_case(
        "tranche-exit gate refuses on a missing receipt",
        continue_argv,
        fake_env,
        False,
        lambda completed: refused(
            completed, "missing", "refusal does not name the missing receipt"
        ),
    )

    gate_receipt()
    write_gate_manifest({"git_sha": gate_head})
    run_case(
        "tranche-exit gate refuses a manifest with no generated_at",
        write_argv,
        fake_env,
        False,
        lambda completed: refused(
            completed, "generated_at", "refusal does not name the missing generated_at"
        ),
    )
    write_gate_manifest({"generated_at": "2026-12-25T00:00:00Z"})
    run_case(
        "tranche-exit gate refuses a manifest with no git_sha",
        write_argv,
        fake_env,
        False,
        lambda completed: refused(
            completed, "git_sha", "refusal does not name the missing git_sha"
        ),
    )
    write_gate_manifest(
        {"git_sha": gate_head, "generated_at": "2026-12-25T00:00:00Z"}
    )

    wrong_head_argv = [
        gate_old if part == gate_head else part for part in write_argv
    ]
    run_case(
        "tranche-exit gate refuses a snapshot at another head than --gate-head-sha",
        wrong_head_argv,
        fake_env,
        False,
        lambda completed: refused(
            completed, gate_old, "refusal does not name the expected head mismatch"
        ),
    )

    missing_head_argv = []
    skip = False
    for part in write_argv:
        if skip:
            skip = False
            continue
        if part == "--gate-head-sha":
            skip = True
            continue
        missing_head_argv.append(part)
    run_case(
        "tranche-exit gate requires --gate-head-sha for a passing act",
        missing_head_argv,
        fake_env,
        False,
        lambda completed: refused(
            completed, "gate-head-sha", "refusal does not name --gate-head-sha"
        ),
    )

    other_evidence = os.path.join(workdir, "other-evidence")
    os.makedirs(other_evidence, exist_ok=True)
    gate_receipt()
    with open(os.path.join(other_evidence, "M1.json"), "w", encoding="utf-8") as handle:
        json.dump(
            {
                "project": "M1",
                "verdict": "green",
                "snapshot": {"git_sha": gate_head},
                "checks": [{"id": "M1-project", "result": "pass"}],
            },
            handle,
        )
    external_evidence_argv = [
        "--action",
        "tranches.authorise",
        "--input",
        write_input,
        "--read-input",
        read_input,
        "--evidence",
        evidence,
        "--gate-snapshot",
        gate_snapshot,
        "--gate-head-sha",
        gate_head,
        "--gate-evidence-dir",
        other_evidence,
    ]
    run_case(
        "tranche-exit gate refuses an evidence directory outside the repo default and snapshot",
        external_evidence_argv,
        fake_env,
        False,
        lambda completed: refused(
            completed, "gate-evidence-dir", "refusal does not name --gate-evidence-dir"
        ),
    )

    run_case(
        "tranche-exit gate requires --gate-snapshot for a passing act",
        [
            "--action", "tranches.authorise",
            "--input", write_input,
            "--read-input", read_input,
            "--evidence", evidence,
        ],
        fake_env,
        False,
        lambda completed: refused(
            completed, "gate-snapshot", "refusal does not name --gate-snapshot"
        ),
    )

    gate_receipt(verdict="red")
    pause_argv = [
        "--action", "tranches.review",
        "--input", '{"id":"tranche-1","decision":"pause"}',
        "--read-input", '{"programme_id":"p1"}',
        "--evidence", evidence,
    ]
    run_case(
        "a pause review authorises nothing and is recorded without the gate",
        pause_argv,
        fake_env,
        True,
        lambda completed: (
            [] if actions() == ["tranches.review", "tranches.review_list"]
            else [f"calls were {actions()!r}"]
        ),
    )
    gate_receipt()

    def verify_engine_refusal(completed):
        text = completed.stdout + completed.stderr
        problems = []
        if "tranche_exit_gate_unavailable" not in text:
            problems.append("the CLI did not surface the engine's typed refusal")
        if "#4677/#4597" not in text:
            problems.append("the refusal does not name the issue")
        if "tranches.review_list" in actions():
            problems.append("a read-back ran after the refusal")
        return problems

    for decision in ("continue", "close"):
        cli_argv = [
            "--action", "tranches.review",
            "--input", json.dumps({"id": "tranche-1", "decision": decision}),
            "--read-input", '{"programme_id":"p1"}',
            "--evidence", evidence,
            *gate_argv,
        ]
        run_case(
            f"engine exit gate refuses a {decision} review through the CLI",
            cli_argv,
            dict(fake_env, PROGRAMME_RECORD_ENGINE_REFUSE="tranches.review"),
            False,
            verify_engine_refusal,
        )

    def verify_quiet_read(completed):
        problems = []
        if "== " in completed.stdout:
            problems.append("--quiet printed a section header")
        try:
            value = json.loads(completed.stdout.strip())
        except ValueError:
            problems.append(f"--quiet output is not one JSON value: {completed.stdout[:200]!r}")
        else:
            if value.get("action") != "tranches.list":
                problems.append("--quiet output is not the read payload")
        return problems

    run_case(
        "a quiet read prints only the payload",
        ["--action", "tranches.list", "--input", read_input, "--quiet"],
        fake_env,
        True,
        verify_quiet_read,
    )

    def verify_log_prefixed(completed):
        problems = []
        if actions() != ["tranches.authorise", "tranches.list"]:
            problems.append(f"calls were {actions()!r}")
        if "== write: tranches.authorise ==" not in completed.stdout:
            problems.append("stdout is missing the write section")
        if '"action": "tranches.authorise"' not in completed.stdout:
            problems.append("the printed value is not the action payload")
        if '"level": "WARN"' in completed.stdout:
            problems.append("the log record was printed as the action payload")
        return problems

    run_case(
        "a leading log line does not shadow the action payload",
        write_argv,
        dict(fake_env, PROGRAMME_RECORD_STDOUT_LOG="before"),
        True,
        verify_log_prefixed,
    )

    run_case(
        "a log line with no action payload is refused",
        write_argv,
        dict(fake_env, PROGRAMME_RECORD_STDOUT_LOG="only"),
        False,
        lambda completed: (
            [] if "transport output is not JSON" in (completed.stdout + completed.stderr)
            else ["the refusal does not say the output is not JSON"]
        ),
    )

    def verify_if_match(completed):
        problems = []
        recorded = calls()
        if len(recorded) != 2:
            problems.append(f"calls were {actions()!r}")
        else:
            write = recorded[0]["argv"]
            read = recorded[1]["argv"]
            if "--if-match" not in write:
                problems.append("the write did not carry --if-match")
            elif write[write.index("--if-match") + 1] != "7":
                problems.append("the write carried the wrong version")
            if "--if-match" in read:
                problems.append("the read-back carried --if-match")
        return problems

    run_case(
        "if-match is passed to the write only",
        write_argv + ["--if-match", "7"],
        fake_env,
        True,
        verify_if_match,
    )

    def verify_created_id(completed):
        problems = []
        if actions() != ["documents.compose", "documents.get"]:
            problems.append(f"calls were {actions()!r}")
        elif calls()[1]["input"] != {"id": "doc-1"}:
            problems.append(f"the read-back input was {calls()[1]['input']!r}")
        return problems

    run_case(
        "read-back id comes from the write output",
        [
            "--action", "documents.compose",
            "--input", '{"title":"t","body":"body"}',
            "--evidence", evidence,
        ],
        fake_env,
        True,
        verify_created_id,
    )

    run_case(
        "write with no mapping refuses",
        ["--action", "ops.unmapped", "--input", "{}", "--evidence", evidence],
        fake_env,
        False,
        lambda completed: (
            [] if "read-back" in (completed.stdout + completed.stderr).lower()
            and "mapping" in (completed.stdout + completed.stderr).lower()
            else ["refusal does not explain the missing read-back"]
        ) + ([] if not os.path.exists(log) else ["the transport was called"]),
    )

    run_case(
        "check refuses a write action",
        ["--check", "--action", "tranches.authorise", "--input", '{"programme_id":"p1"}'],
        fake_env,
        False,
        lambda completed: (
            [] if "read-only" in (completed.stdout + completed.stderr).lower()
            else ["refusal does not say read-only"]
        ) + ([] if not os.path.exists(log) else ["the transport was called"]),
    )

    run_case(
        "check invokes a read action",
        ["--check", "--action", "tranches.list", "--input", '{"programme_id":"p1"}'],
        fake_env,
        True,
        lambda completed: (
            [] if actions() == ["tranches.list"] else [f"calls were {actions()!r}"]
        ) + (
            [] if "== check: tranches.list ==" in completed.stdout
            else ["stdout is missing the check header"]
        ),
    )

    run_case(
        "check uses the default read action",
        ["--check"],
        fake_env,
        True,
        lambda completed: (
            [] if actions() == [DEFAULT_READ_ACTION] else [f"calls were {actions()!r}"]
        ) + (
            [] if f"== check: {DEFAULT_READ_ACTION} ==" in completed.stdout
            else ["stdout is missing the check header"]
        ),
    )

    empty_env = dict(fake_env)
    empty_env["PROGRAMME_RECORD_EMPTY"] = "tranches.list"
    run_case(
        "read-back with no row fails",
        write_argv,
        empty_env,
        False,
        lambda completed: (
            [] if "== write: tranches.authorise ==" in completed.stdout
            else ["the write output was not printed"]
        ) + (
            [] if "unverified" in (completed.stdout + completed.stderr).lower()
            else ["failure does not say the claim is unverified"]
        ),
    )

    list_env = dict(fake_env)
    list_env["PROGRAMME_RECORD_LIST"] = "1"

    def verify_list_readback(completed):
        problems = []
        reads = [
            call for call in calls()
            if call["argv"][call["argv"].index("--name") + 1] == "cadences.list"
        ]
        if not reads:
            problems.append("the list read-back never ran")
        elif reads[0]["input"] != {"programme_id": "p1"}:
            problems.append(f"the read input was {reads[0]['input']!r}")
        return problems

    run_case(
        "a list read-back keeps its own input and matches the created id",
        [
            "--action", "cadences.create",
            "--input", '{"programme_id":"p1","kind":"pi","period":"tranche-1"}',
            "--read-action", "cadences.list",
            "--read-input", '{"programme_id":"p1"}',
            "--read-id-from-output", "id",
            "--evidence", evidence,
            "--quiet",
        ],
        list_env,
        True,
        verify_list_readback,
    )

    def verify_local_bin(completed):
        problems = []
        if "command: /opt/conveyor admin action invoke" not in completed.stdout:
            problems.append("the local binary was not planned as the transport")
        if "ssh -i" in completed.stdout:
            problems.append("the local-binary plan still used ssh")
        return problems

    run_case(
        "local binary transport is planned without ssh",
        write_argv + ["--local-bin", "/opt/conveyor", "--dry-run"],
        fake_env,
        True,
        verify_local_bin,
    )

    def verify_quiet(completed):
        problems = []
        if actions() != ["tranches.authorise", "tranches.list"]:
            problems.append(f"calls were {actions()!r}")
        body = completed.stdout.strip()
        if not body.startswith("{"):
            problems.append(f"stdout is not JSON: {body[:120]!r}")
        if "==" in completed.stdout:
            problems.append("--quiet printed a section header")
        return problems

    run_case(
        "--quiet prints only the JSON",
        write_argv + ["--quiet"],
        fake_env,
        True,
        verify_quiet,
    )

    def verify_wrapped(completed):
        problems = []
        if not calls():
            problems.append("the transport was not called")
        else:
            inner = calls()[0]["input"].get("input", {})
            if inner.get("gate") != "projects.close":
                problems.append(f"the nested input was not preserved: {calls()[0]['input']!r}")
        return problems

    run_case(
        "an input field is wrapped in the admin envelope",
        [
            "--action", "approvals.request",
            "--input",
            '{"gate":"projects.close","kind":"action","action":"projects.close","input":{"id":"p1"}}',
            "--evidence", evidence,
            "--read-action", "approvals.list",
            "--read-input", "{}",
            "--read-id-from-output", "id",
        ],
        dict(fake_env, PROGRAMME_RECORD_LIST="1"),
        True,
        verify_wrapped,
    )

    # A list read-back proves the created row when it matches the row's own fields.
    list_env = dict(fake_env)
    list_env["PROGRAMME_RECORD_LIST"] = "1"
    cadence_argv = [
        "--action", "cadences.create",
        "--input", '{"programme_id":"p1","kind":"pi","period":"tranche-0"}',
        "--evidence", evidence,
    ]
    run_case(
        "read-match finds the created row",
        cadence_argv + ["--read-match", "kind=pi", "--read-match", "period=tranche-0"],
        list_env,
        True,
        lambda completed: (
            [] if '"kind": "pi"' in completed.stdout
            else ["the matched row was not printed"]
        ),
    )
    run_case(
        "read-match refuses a missing row",
        cadence_argv + ["--read-match", "period=tranche-9"],
        list_env,
        False,
        lambda completed: (
            [] if "unverified" in (completed.stdout + completed.stderr).lower()
            else ["failure does not say the claim is unverified"]
        ),
    )

    # The deployed engine serves no review read action yet; a review reads back from the
    # product's own snapshot of the live database when --snapshot is given.
    snapshot_dir = os.path.join(workdir, "snapshot")
    os.makedirs(snapshot_dir)
    with open(os.path.join(snapshot_dir, "architecture.json"), "w", encoding="utf-8") as handle:
        json.dump({"compliance_reviews": [{"id": "row-1", "level": "compliant"}]}, handle)
    with open(os.path.join(snapshot_dir, "programme.json"), "w", encoding="utf-8") as handle:
        json.dump({"generated_at": "2026-11-21T00:00:00Z"}, handle)
    review_argv = [
        "--action", "architecture.reviews_record",
        "--input", '{"project_id":"p","contract_id":"c","level":"compliant","delegation_ref":"d"}',
        "--evidence", evidence,
        "--snapshot", snapshot_dir,
    ]

    def verify_snapshot_readback(completed):
        problems = []
        if actions() != ["architecture.reviews_record"]:
            problems.append(f"calls were {actions()!r}")
        for needle in ("snapshot:", "generated_at=2026-11-21T00:00:00Z", '"id": "row-1"'):
            if needle not in completed.stdout:
                problems.append(f"stdout is missing {needle!r}")
        return problems

    run_case(
        "a review reads back from the snapshot",
        review_argv,
        fake_env,
        True,
        verify_snapshot_readback,
    )

    empty_snapshot = os.path.join(workdir, "snapshot-empty")
    os.makedirs(empty_snapshot)
    with open(os.path.join(empty_snapshot, "architecture.json"), "w", encoding="utf-8") as handle:
        json.dump({"compliance_reviews": []}, handle)
    with open(os.path.join(empty_snapshot, "programme.json"), "w", encoding="utf-8") as handle:
        json.dump({"generated_at": "2026-11-21T00:00:00Z"}, handle)
    run_case(
        "a snapshot with no row fails",
        [empty_snapshot if part == snapshot_dir else part for part in review_argv],
        fake_env,
        False,
        lambda completed: (
            [] if "unverified" in (completed.stdout + completed.stderr).lower()
            else ["failure does not say the claim is unverified"]
        ),
    )

    # A write whose row cannot be read in the same transaction refreshes the snapshot first.
    writer = os.path.join(workdir, "snapshot-writer.py")
    with open(writer, "w", encoding="utf-8") as handle:
        handle.write(
            "import json, os, sys\n"
            "d = sys.argv[1]\n"
            "os.makedirs(d, exist_ok=True)\n"
            "json.dump({'compliance_reviews': [{'id': 'row-1'}]}, "
            "open(os.path.join(d, 'architecture.json'), 'w'))\n"
            "json.dump({'generated_at': '2026-11-21T00:00:00Z'}, "
            "open(os.path.join(d, 'programme.json'), 'w'))\n"
        )
    fresh_dir = os.path.join(workdir, "snapshot-fresh")
    refreshed_argv = [
        fresh_dir if part == snapshot_dir else part for part in review_argv
    ] + ["--snapshot-command", shlex.join([sys.executable, "-I", writer, fresh_dir])]
    run_case(
        "snapshot-command refreshes the read-back",
        refreshed_argv,
        fake_env,
        True,
        lambda completed: (
            [] if '"id": "row-1"' in completed.stdout
            else ["the refreshed row was not printed"]
        ),
    )

    # The lifecycle's writes must each resolve a read-back; a create whose read input is the
    # row it made reads the id from the write output unless --read-input overrides it.
    lifecycle = {
        "projects.close": "projects.get",
        "projects.close_request": "projects.get",
        "projects.reopen": "projects.get",
        "projects.baseline": "baselines.get",
        "pm.plan": "pm.get",
        "architecture.contracts_request": "architecture.contracts_get",
        "architecture.contracts_approve": "architecture.contracts_get",
        "architecture.artifacts_create": "architecture.artifacts_get",
        "architecture.artifacts_approve": "architecture.artifacts_get",
        "architecture.reviews_record": "architecture.reviews_get",
        "documents.create": "documents.get",
        "documents.compose": "documents.get",
        "documents.update": "documents.get",
    }
    mapping_failures = []
    for write_action, read_action in lifecycle.items():
        if os.path.exists(log):
            os.remove(log)
        completed = child(
            [
                "--action", write_action,
                "--input", '{"id":"00000000-0000-0000-0000-000000000001"}',
                "--evidence", evidence,
            ],
            fake_env,
        )
        if completed.returncode != 0:
            mapping_failures.append(
                f"{write_action}: exit {completed.returncode}: "
                f"{completed.stderr.strip()[:200]}"
            )
            continue
        calls_for_action = actions()
        if calls_for_action != [write_action, read_action]:
            mapping_failures.append(f"{write_action}: calls were {calls_for_action!r}")
            continue
        if write_action in READBACK_ID_FROM_OUTPUT:
            expected_id = "doc-1" if write_action == "documents.compose" else "row-1"
            if calls()[1]["input"] != {"id": expected_id}:
                mapping_failures.append(
                    f"{write_action}: read input was {calls()[1]['input']!r}"
                )
    total += 1
    if mapping_failures:
        failures.append("lifecycle mappings")
        print("FAIL lifecycle mappings")
        for problem in mapping_failures:
            print(f"  - {problem}")
    else:
        print("PASS lifecycle mappings")

    # Every action this harness names must exist in the product's registry. The read-back map
    # and the read-only allowlist are hand-maintained; a typo used to surface only at the live
    # engine, after the write (approvals.get, 2026-11-22).
    registry_path = os.path.join(
        os.path.dirname(os.path.dirname(os.path.abspath(__file__))),
        "docs", "design", "data", "actions.json",
    )
    named = (
        set(READBACK_MAP)
        | set(READBACK_MAP.values())
        | set(READ_ONLY_ACTIONS)
        | set(lifecycle)
        | set(lifecycle.values())
    )
    total += 1
    try:
        with open(registry_path, encoding="utf-8") as handle:
            registry = set(json.load(handle)["actions"])
    except (OSError, ValueError, KeyError) as error:
        failures.append("registry resolution")
        print("FAIL registry resolution")
        print(f"  - cannot read {registry_path}: {error}")
    else:
        missing = sorted(named - registry)
        if missing:
            failures.append("registry resolution")
            print("FAIL registry resolution")
            for action in missing:
                print(f"  - {action} is not a registered action")
        else:
            print(f"PASS registry resolution ({len(named)} actions)")

    print()
    if failures:
        print(f"SELF-TEST FAILED: {len(failures)} of {total} cases: {', '.join(failures)}")
        return 1
    print(f"SELF-TEST OK: {total} cases passed")
    return 0


def main(argv=None):
    parser = argparse.ArgumentParser(
        description="Record a conveyor governance act and read it back.",
        epilog="Read-back map and transport are documented in the module docstring.",
    )
    parser.add_argument("--action", metavar="NAME", help="action to invoke")
    parser.add_argument("--input", metavar="JSON|@FILE", help="action input")
    parser.add_argument("--read-action", metavar="NAME", help="read-back action")
    parser.add_argument("--read-input", metavar="JSON|@FILE", help="read-back input")
    parser.add_argument(
        "--read-match",
        action="append",
        default=[],
        metavar="FIELD=VALUE",
        help="require a row in a list read-back to match (repeatable)",
    )
    parser.add_argument(
        "--snapshot",
        metavar="DIR",
        help="read the created row from this snapshot (built after the write)",
    )
    parser.add_argument(
        "--snapshot-command",
        metavar="CMD",
        help="run this command after the write to refresh --snapshot before the read-back",
    )
    parser.add_argument("--evidence", metavar="PATH", help="required for a write")
    parser.add_argument(
        "--gate-snapshot",
        metavar="DIR",
        help=(
            "fresh snapshot the tranche-exit gate judges before a passing tranches.review "
            "(continue/close) or tranches.authorise write; required for those acts"
        ),
    )
    parser.add_argument(
        "--gate-head-sha",
        metavar="SHA",
        help=(
            "fallback accepted snapshot sha when the review payload carries no "
            "evidence.snapshot_sha; a passing tranches.review (continue/close) or "
            "tranches.authorise requires the review's accepted snapshot sha"
        ),
    )
    parser.add_argument(
        "--gate-main-ref",
        metavar="REF",
        help=(
            "main ref the accepted snapshot sha must be an ancestor of (e.g. origin/main); "
            "when omitted the ancestry rule is not checked"
        ),
    )
    parser.add_argument(
        "--gate-floor-sha",
        metavar="SHA",
        help=(
            "the tranche round-floor commit the accepted snapshot sha must be at or after; "
            "when omitted the floor rule is not checked"
        ),
    )
    parser.add_argument(
        "--gate-evidence-dir",
        metavar="DIR",
        help=(
            "acceptance receipts directory for the tranche-exit gate; only the repository "
            "default docs/evidence/rework or the snapshot's own evidence/ directory is accepted"
        ),
    )
    parser.add_argument("--approval-id", metavar="UUID", help="approved gate for the write")
    parser.add_argument("--actor-id", metavar="UUID", help="act as this actor")
    parser.add_argument(
        "--read-id-from-output",
        metavar="FIELD",
        help="read the row back by the id this field carries in the write output",
    )
    parser.add_argument(
        "--if-match", type=int, metavar="VERSION", help="the row version the write is made against"
    )
    parser.add_argument("--dry-run", action="store_true", help="print the plan; invoke nothing")
    parser.add_argument(
        "--quiet",
        action="store_true",
        help="print only the action's JSON on stdout (the read-back still runs)",
    )
    parser.add_argument("--check", action="store_true", help="read-only probe")
    parser.add_argument("--self-test", action="store_true", help="run the fake-transport tests")
    parser.add_argument("--command", metavar="CMD", help="transport override (self-test hook)")
    parser.add_argument(
        "--local-bin",
        metavar="PATH",
        help="run the action in a locally built binary (needs DATABASE_MIGRATE_URL and APP_KEY)",
    )
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()

    transport = Transport(command=args.command, local_bin=args.local_bin)
    if args.check:
        return run_check(args, transport)
    return run_record(args, transport)


if __name__ == "__main__":
    sys.exit(main())
