#!/usr/bin/env python3
# LIVE.2 — the multi-repository rewrite scenario through coding actions and tools.call.
# The @verify tag for LIVE.2 lives only in scripts/ci/tests/coding_live_proof.sh (#3008).
"""conveyor#2785 LIVE.2 — the multi-repository rewrite scenario runs through the broker.

Drives the deployed conveyor through its operator action path only (no shell, no bash, no
coding `command` job): creates a run on an authorised project/card, then calls the coding
toolkit through `tools.call`:

  1. `coding.workspace_create` from a Rust target repo;
  2. `coding.workspace_import` of two Python services under protected read-only roots;
  3. a protected-root write refused `path_protected` (no revision bump);
  4. search/symbols/read against the protected roots;
  5. a target edit, a multi-slice `evaluate` job, and `repo_create` + `github_op` delivery;
  6. PR feedback through `coding.github_call`;
  7. the round-4 coding surface: `coding_capabilities.get` (including
     `runner_capabilities.analyze_blocks`, the duplication block thresholds and
     `coding.duplication/5`), the five workspace intelligence routes, the round-3 workspace
     reads/history/checkpoint/restore/delete, the batch code-intelligence job kinds (`graph`,
     `diagram`, `architecture`, `traceability`, `impact`), `test` options (`list_tests` and
     `coverage`) on Rust and Python fixtures, bounded `parity_schema` and CLI
     `parity_behaviour` jobs, the bounded GitHub gateway ops (`pulls_files`, `commits_files`,
     `commits_compare`, `pulls_commits_list`) and the static job operations (`jobs.list`,
     `jobs.events`, `jobs.files`, `jobs.cancel`).

It then reads the run row (`run.external_ref`) and the `tool_call` ledger row from the conveyor
database (read-only SELECT) and writes the evidence JSON. On success it prints
`ok: CONV.COD.5` beside the LIVE.2 PASS line.

    python3 -I scripts/ci/tests/coding_live_proof.py \
        --evidence docs/evidence/coding-live-proof.json

Environment:
  CONVEYOR_KUBECTL   kubectl command (default `kubectl`; prefix with ssh/sudo for a remote
                     control plane)
  CONVEYOR_SSH       ssh command for read-only psql queries (operator-supplied; default `ssh`)
  TENANT             tenant slug (default `nonagentic`)
  ACTOR_ID           member uuid to act as (default georgiedekker member)
  EVIDENCE_FILE      default docs/evidence/coding-live-proof.json
  PROJECT_KEY        project to run the proof on (default CODING-DRILL)
  CARD_TYPE          card type code for the run (default rewrite_slice)
  PROCESS_KEY        published process to start the proof run with (default <CARD_TYPE>.DOING)
  TARGET_REPO/SOURCE_A/SOURCE_B  fixture repositories (conveyor-coding sandbox)
"""

from __future__ import annotations

import argparse
import json
import os
import shlex
import subprocess
import sys
import time
from datetime import UTC, datetime
from pathlib import Path

TERMINAL = {"succeeded", "failed", "cancelled", "unsupported", "timed_out"}

def redact_private(text: str) -> str:
    """Redact private identifiers echoed in fixture patches using the repo's shared rules."""
    import importlib.util

    spec = importlib.util.spec_from_file_location(
        "private_refs", Path("scripts/private_refs.py")
    )
    if spec is None or spec.loader is None:
        raise RuntimeError("scripts/private_refs.py is unavailable")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.redact_text(text)


def check_evidence(evidence_path: Path) -> int:
    """CI-runnable check of the committed LIVE.2 evidence record (no live transport).

    The live broker proof was executed against the deployed conveyor and its record committed;
    scenario attestation runs this at the PR head to assert the record carries every fact the
    scenario claims: the bash-free run, the path_protected refusal, the coding job external_ref,
    the tool_call ledger and the round-4 job kinds.
    """
    try:
        doc = json.loads(Path(evidence_path).read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        print(f"FAIL: LIVE.2 evidence unreadable: {error}", file=sys.stderr)
        return 1
    errors: list[str] = []
    if doc.get("unit") != "conveyor#2785" or doc.get("verify") != "LIVE.2":
        errors.append("evidence does not name conveyor#2785 LIVE.2")
    if doc.get("tenant") != "nonagentic":
        errors.append("evidence tenant is not nonagentic")
    if doc.get("passed") is not True or doc.get("no_command_job") is not True:
        errors.append("evidence did not record a passing bash-free proof")
    for field in (
        "run_id",
        "card_id",
        "process_key",
        "workspace_id",
        "evaluate_job_id",
        "external_ref",
        "repo",
        "finished_at",
    ):
        if not str(doc.get(field) or "").strip():
            errors.append(f"evidence lacks {field}")
    external_ref = str(doc.get("external_ref") or "")
    if external_ref and (len(external_ref) != 36 or external_ref.count("-") != 4):
        errors.append(f"external_ref {external_ref!r} is not a coding job id")
    steps = {
        row.get("name"): row
        for row in doc.get("steps") or []
        if isinstance(row, dict)
    }
    required_steps = (
        "run_create",
        "capabilities_get",
        "workspace_create",
        "import_source_a",
        "import_source_b",
        "protected_apply_refused",
        "workspace_checkpoint",
        "apply_target_edit",
        "workspace_restore",
        "workspace_delete",
    )
    missing_steps = [name for name in required_steps if name not in steps]
    if missing_steps:
        errors.append(f"evidence lacks steps: {', '.join(missing_steps)}")
    refusal = ((steps.get("protected_apply_refused") or {}).get("response") or {})
    if refusal.get("refused") != "path_protected":
        errors.append("evidence does not record the path_protected refusal")
    jobs = doc.get("jobs") or []
    failed_jobs = [
        job.get("name")
        for job in jobs
        if not isinstance(job, dict) or job.get("status") != "succeeded"
    ]
    if not jobs or failed_jobs:
        errors.append(f"evidence jobs did not all succeed: {failed_jobs or 'none recorded'}")
    calls = doc.get("tool_calls") or []
    if not calls or any(not call.get("name") or not call.get("tool") for call in calls):
        errors.append("evidence has no complete tool_call ledger rows")
    refused_calls = [call for call in calls if call.get("ok") is False]
    if len(refused_calls) != 1 or refused_calls[0].get("name") != "protected_apply_refused":
        errors.append("evidence's only refused tool call is not the protected-root edit")
    if int(doc.get("tool_call_rows") or 0) < len(calls):
        errors.append("evidence tool_call_rows is smaller than its tool_calls list")
    required_kinds = {
        "evaluate",
        "repo_create",
        "github_op",
        "graph",
        "diagram",
        "architecture",
        "traceability",
        "impact",
        "test",
        "parity_schema",
        "parity_behaviour",
    }
    missing_kinds = sorted(required_kinds - set(doc.get("kinds") or []))
    if missing_kinds:
        errors.append(f"evidence lacks job kinds: {', '.join(missing_kinds)}")
    if errors:
        for error in errors:
            print(f"FAIL: LIVE.2 {error}", file=sys.stderr)
        return 1
    print(
        f"ok: LIVE.2 the committed #2785 broker proof evidence is complete: "
        f"{len(calls)} tool_call rows, external_ref {external_ref}, "
        f"path_protected refusal recorded, {len(jobs)} jobs succeeded"
    )
    return 0


class Proof:
    def __init__(self, args: argparse.Namespace):
        self.args = args
        self.tenant = args.tenant
        self.actor = args.actor_id
        self.kubectl = shlex.split(args.kubectl)
        self.ssh = shlex.split(args.ssh)
        self.run_token = datetime.now(UTC).strftime("%Y%m%d%H%M%S")
        self.evidence: dict = {
            "unit": "conveyor#2785",
            "verify": "LIVE.2",
            "tenant": self.tenant,
            "started_at": datetime.now(UTC).isoformat(),
            "steps": [],
            "tool_calls": [],
        }
        self.steps = self.evidence["steps"]

    # ── operator transport ────────────────────────────────────────────────────────────
    def invoke(self, action: str, payload: dict, idempotency_key: str | None = None):
        cmd = [
            *self.kubectl,
            "-n",
            "conveyor",
            "exec",
            "-i",
            "deploy/conveyor",
            "-c",
            "conveyor",
            "--",
            "conveyor",
            "admin",
            "action",
            "invoke",
            "--tenant",
            self.tenant,
            "--name",
            action,
            "--input",
            "/dev/stdin",
        ]
        if self.actor:
            cmd += ["--actor-id", self.actor]
        if idempotency_key:
            cmd += ["--idempotency-key", idempotency_key]
        # The admin CLI unwraps a top-level "input" key as its `{input: …}` envelope, which
        # would silently strip `tools.call`'s own `input` field; always send the envelope.
        proc = subprocess.run(
            cmd,
            input=json.dumps({"input": payload}),
            text=True,
            capture_output=True,
            timeout=180,
        )
        stdout = proc.stdout.strip()
        # Tracing log lines (single-line JSON starting with a timestamp) can share stdout with
        # the action result; strip them before parsing, but keep them in `raw` because an
        # upstream refusal's body (e.g. `path_protected`) is logged there, never echoed in the
        # error detail.
        result_text = "\n".join(
            line for line in stdout.splitlines() if not line.startswith('{"timestamp"')
        ).strip()
        parsed = None
        if result_text:
            try:
                parsed = json.loads(result_text)
            except json.JSONDecodeError:
                parsed = None
        stderr = (proc.stderr or "").strip()
        raw = "\n".join(part for part in (stderr, stdout) if part)
        return proc.returncode == 0, parsed, raw

    def ok(self, action: str, payload: dict, idempotency_key: str | None = None):
        ok, body, raw = self.invoke(action, payload, idempotency_key)
        if not ok:
            raise RuntimeError(f"{action} failed: {raw[:1000]}")
        return body if body is not None else raw

    def record(self, name: str, action: str, payload: dict, response, extra: dict | None = None):
        entry = {"name": name, "action": action, "response": self.excerpt(response)}
        if extra:
            entry.update(extra)
        self.steps.append(entry)
        print(f"  ok {name} ({action})", flush=True)

    def excerpt(self, value):
        text = json.dumps(value) if not isinstance(value, str) else value
        return value if len(text) <= 1500 else {"truncated": True, "preview": text[:1500]}

    def db_scalar(self, sql: str) -> str:
        # ssh joins its arguments with spaces and hands them to the remote shell, so the SQL
        # must arrive as one shell-quoted remote command rather than as bare argv tokens.
        remote = "sudo -u postgres psql -d conveyor -Atc " + shlex.quote(sql)
        proc = subprocess.run(
            [*self.ssh, remote],
            text=True,
            capture_output=True,
            timeout=60,
        )
        if proc.returncode != 0:
            raise RuntimeError(f"db query failed: {proc.stderr.strip()[:500]}")
        return proc.stdout.strip()

    # ── broker tools.call ─────────────────────────────────────────────────────────────
    def tool(
        self,
        name: str,
        tool: str,
        payload: dict,
        idempotency_key: str | None = None,
        expect_ok=True,
    ):
        args = {"run_id": self.run_id, "tool": f"coding.{tool}", "input": payload}
        ok, body, raw = self.invoke("tools.call", args, idempotency_key)
        self.evidence["tool_calls"].append({"name": name, "tool": f"coding.{tool}", "ok": ok})
        if not ok:
            if expect_ok:
                raise RuntimeError(f"tools.call coding.{tool} ({name}) failed: {raw[:1000]}")
            return None, raw
        if body is None:
            raise RuntimeError(f"tools.call coding.{tool} returned non-JSON: {raw[:500]}")
        return body, raw

    def unwrap(self, body):
        if (
            isinstance(body, dict)
            and set(body) == {"output"}
            and isinstance(body["output"], dict | list)
        ):
            return body["output"]
        return body

    def wait_job(self, job_id: str, timeout: int) -> dict:
        deadline = time.monotonic() + timeout
        while True:
            body, _ = self.tool("job_status", "jobs_get", {"id": job_id})
            job = self.unwrap(body)
            status = job.get("status") if isinstance(job, dict) else None
            if status in TERMINAL:
                if status != "succeeded":
                    raise RuntimeError(
                        f"coding job {job_id} ended {status}: {json.dumps(job)[:800]}"
                    )
                return job
            if time.monotonic() >= deadline:
                raise RuntimeError(f"coding job {job_id} did not finish in {timeout}s")
            time.sleep(5)

    def create_job(self, name: str, payload: dict, timeout: int | None = None) -> dict:
        created = self.unwrap(
            self.tool(
                name,
                "jobs_create",
                payload,
                f"broker-proof-{self.run_token}-{name}-create",
            )[0]
        )
        job_id = created.get("id") if isinstance(created, dict) else None
        if not job_id:
            raise RuntimeError(f"{name}: jobs_create returned no id: {created}")
        job = self.wait_job(job_id, timeout if timeout is not None else self.args.job_timeout)
        self.evidence.setdefault("jobs", []).append(
            {
                "name": name,
                "id": job_id,
                "kind": payload.get("kind"),
                "status": job.get("status"),
            }
        )
        return job

    # ── scenario ──────────────────────────────────────────────────────────────────────
    def run(self):
        args = self.args
        expected_tools = [
            tool["key"]
            for tool in json.loads(Path("seed/toolkits/coding.json").read_text())["tools"]
        ]
        if "github_call" not in expected_tools:
            raise RuntimeError("seed/toolkits/coding.json has no github_call tool")
        if "jobs_artifacts" not in expected_tools:
            raise RuntimeError("seed/toolkits/coding.json has no jobs_artifacts tool")

        # 1. Published toolkit has every tool the seed declares.
        rows = []
        cursor = None
        while True:
            page = {"limit": 200}
            if cursor:
                page["cursor"] = cursor
            batch = self.ok("tools.list", {"page": page})
            rows.extend(batch.get("items", []))
            cursor = batch.get("next_cursor")
            if not cursor:
                break
        coding_tools = sorted(
            row["tool"]
            for row in rows
            if row.get("toolkit") == "coding" and row.get("status") == "published"
        )
        missing_tools = sorted(set(expected_tools) - set(coding_tools))
        if missing_tools:
            raise RuntimeError(f"published coding toolkit lacks tools: {missing_tools}")
        if "jobs_artifacts" not in coding_tools:
            raise RuntimeError("published coding toolkit lacks jobs_artifacts")
        self.evidence["tools"] = {"expected": len(expected_tools), "published": len(coding_tools)}

        # 2. Resolve the probe project and an authorised tranche.
        programmes = self.ok("programmes.list", {"limit": 50}).get("items", [])
        active = [p for p in programmes if p.get("status") == "active"]
        if not active:
            raise RuntimeError("no active programme in this tenant")
        programme_id = active[0]["id"]
        matrix = self.ok("programmes.stream_matrix", {"programme_id": programme_id})
        project = None
        for cell in matrix.get("cells", []):
            for candidate in cell.get("projects", []):
                if candidate.get("key") == args.project_key:
                    project = dict(
                        candidate, stream_id=cell["stream_id"], tranche_id=cell["tranche_id"]
                    )
        for candidate in matrix.get("unassigned", []):
            if candidate.get("key") == args.project_key:
                project = dict(candidate, stream_id=None, tranche_id=None)
        if project is None:
            raise RuntimeError(
                f"project {args.project_key!r} not found in programme {programme_id}"
            )
        detail = self.ok("projects.get", {"id": project["id"]})
        proj = detail.get("project", detail)
        boards = detail.get("boards", [])
        if not boards:
            raise RuntimeError(f"project {args.project_key} has no board")
        if proj.get("status") != "active":
            raise RuntimeError(f"project {args.project_key} is {proj.get('status')}, not active")

        tranches = self.ok("tranches.list", {"programme_id": programme_id}).get("items", [])
        by_id = {t["id"]: t for t in tranches}
        current_tranche = by_id.get(project.get("tranche_id"))
        if not current_tranche or current_tranche.get("state") != "authorised":
            authorised = [
                t for t in tranches if t.get("state") == "authorised" and t.get("authorised_at")
            ]
            if not authorised:
                raise RuntimeError("no authorised tranche in the programme; live proof needs one")
            target_tranche = authorised[0]
            stream_id = project.get("stream_id")
            if not stream_id:
                for cell in matrix.get("cells", []):
                    if cell.get("tranche_id") == target_tranche["id"]:
                        stream_id = cell["stream_id"]
                        break
            if not stream_id:
                raise RuntimeError("no stream cell for the authorised tranche")
            assigned = self.ok(
                "programmes.project_assign",
                {
                    "project_id": project["id"],
                    "stream_id": stream_id,
                    "tranche_id": target_tranche["id"],
                },
            )
            self.record("project_assign", "programmes.project_assign", {}, assigned)
            current_tranche = target_tranche
        self.evidence["project"] = {
            "id": project["id"],
            "key": project["key"],
            "tranche_id": current_tranche["id"],
            "tranche_state": current_tranche.get("state"),
        }

        # 3. Card + run (cancelled promptly so no model call is spent; the broker only needs the
        # run's capability-agent binding). The run starts through the published process for the
        # card type: the live card types carry no capability_id of their own, so `runs.create`
        # resolves no executor, while the process names both the capability and its process
        # agent — the same path the board's Start run uses, which records the agent whose
        # enabled role grant is the coding binding.
        board = self.ok("boards.get", {"id": boards[0]["id"]})
        lists = [entry["list"] for entry in board.get("lists", [])]
        intake = next((lst for lst in lists if lst.get("kind") == "intake"), None) or lists[0]
        card = self.ok(
            "cards.create",
            {
                "board_id": boards[0]["id"],
                "list_id": intake["id"],
                "name": f"no-bash proof {self.run_token}",
                "description": "conveyor#2785 LIVE.2 broker no-bash proof card",
                "card_type_code": args.card_type,
            },
        )
        card_id = card["id"]
        process_key = args.process_key or f"{args.card_type}.DOING"
        run = self.ok(
            "process_runs.start", {"card_id": card_id, "process_key": process_key}
        )
        self.run_id = run["id"]
        self.evidence["run_id"] = self.run_id
        self.evidence["card_id"] = card_id
        self.evidence["process_key"] = process_key
        self.record(
            "run_create",
            "process_runs.start",
            {"card_id": card_id, "process_key": process_key},
            run,
        )
        try:
            self.ok("runs.cancel", {"id": self.run_id, "reason": "LIVE.2 proof run; card only"})
        except RuntimeError as error:
            self.steps.append({"name": "run_cancel", "warning": str(error)[:400]})

        agent_id = self.db_scalar(
            f"SELECT COALESCE(capability_agent_id::text, '') FROM run "
            f"WHERE tenant_id = (SELECT id FROM tenant WHERE slug = '{self.tenant}') "
            f"AND id = '{self.run_id}'"
        )
        if not agent_id:
            raise RuntimeError(f"run {self.run_id} resolved no capability agent")
        self.evidence["capability_agent_id"] = agent_id
        bindings = self.ok(
            "tool_bindings.list",
            {"capability_agent_id": agent_id, "enabled": True, "page": {"limit": 100}},
        ).get("items", [])
        coding_binding = next((b for b in bindings if b.get("toolkit_key") == "coding"), None)
        if coding_binding is None:
            raise RuntimeError(f"agent {agent_id} has no enabled coding binding")
        self.evidence["binding"] = {
            "id": coding_binding.get("id"),
            "toolkit_key": "coding",
            "ceiling": coding_binding.get("effect_ceiling"),
        }

        # 1b. Round-4 capabilities document: every toolchain profile is advertised, and the
        # analyze duplication contract is exposed (runner_capabilities.analyze_blocks plus the
        # coding.duplication/5 artifact schema and the block thresholds). This runs after the
        # run exists because the broker's `tools.call` needs a run whose capability agent
        # carries the coding binding.
        caps_body, _ = self.tool("capabilities_get", "capabilities_get", {})
        caps = self.unwrap(caps_body)
        caps_text = json.dumps(caps)
        profiles = ("rust", "python", "js", "go", "c", "java", "csharp")
        for profile in profiles:
            if profile not in caps_text:
                raise RuntimeError(
                    f"coding capabilities omit profile {profile}: {caps_text[:400]}"
                )
        if not isinstance(caps, dict):
            raise RuntimeError(f"coding capabilities returned no document: {caps_text[:400]}")
        runner = caps.get("runner_capabilities") or {}
        for flag in ("analyze_options", "analyze_blocks"):
            if runner.get(flag) is not True:
                raise RuntimeError(
                    f"coding capabilities omit runner_capabilities.{flag}: {caps_text[:400]}"
                )
        if "coding.duplication/5" not in (caps.get("schemas") or []):
            raise RuntimeError("coding capabilities omit schema coding.duplication/5")
        duplication = next(
            (
                family
                for family in caps.get("analyze_families") or []
                if isinstance(family, dict) and family.get("name") == "duplication"
            ),
            None,
        )
        if duplication is None:
            raise RuntimeError("coding capabilities omit the duplication analyze family")
        thresholds = {
            entry.get("name"): entry.get("value")
            for entry in duplication.get("thresholds") or []
            if isinstance(entry, dict)
        }
        for name, expected in (("block_min_tokens", 30), ("block_min_lines", 3)):
            if thresholds.get(name) != expected:
                raise RuntimeError(
                    f"coding capabilities omit duplication threshold {name}={expected}: "
                    f"{thresholds}"
                )
        self.record("capabilities_get", "tools.call coding.capabilities_get", {}, caps_body)
        self.evidence["capabilities"] = {
            "profiles": list(profiles),
            "analyze_options": True,
            "analyze_blocks": True,
            "schemas": ["coding.duplication/5"],
        }

        # 4. Workspace: Rust target + two protected Python sources.
        ws_body, _ = self.tool(
            "workspace_create",
            "workspace_create",
            {
                "name": f"broker-no-bash-proof-{self.run_token}",
                "from": {"kind": "git", "repo": args.target_repo, "ref": args.target_ref},
            },
            f"broker-proof-{self.run_token}-ws-create",
        )
        ws = self.unwrap(ws_body)
        ws_id = ws["id"]
        revision = ws["revision"]
        self.evidence["workspace_id"] = ws_id
        self.record("workspace_create", "tools.call coding.workspace_create", {}, ws_body)

        for name, repo, root in (
            ("import_source_a", args.source_a, "sources/a"),
            ("import_source_b", args.source_b, "sources/b"),
        ):
            imported, _ = self.tool(
                name,
                "workspace_import",
                {
                    "id": ws_id,
                    "from": {"kind": "git", "repo": repo, "ref": args.source_ref},
                    "prefix": root,
                    "read_only": True,
                    "expected_revision": revision,
                },
                f"broker-proof-{self.run_token}-{name}",
            )
            body = self.unwrap(imported)
            revision = body["revision"]
            self.record(name, "tools.call coding.workspace_import", {}, imported)

        status_body, _ = self.tool("workspace_status", "workspace_status", {"id": ws_id})
        status = self.unwrap(status_body)
        roots = {entry["root"]: entry for entry in status.get("roots", [])}
        for root in ("sources/a", "sources/b"):
            if roots.get(root, {}).get("read_only") is not True:
                raise RuntimeError(f"root {root} is not read_only: {roots.get(root)}")
        revision = status["revision"]

        # 5. Protected-root write refused path_protected.
        _, raw = self.tool(
            "protected_apply_refused",
            "workspace_apply",
            {
                "id": ws_id,
                "expected_revision": revision,
                "ops": [{"op": "write", "path": "sources/a/hack.py", "text": "x = 1\n"}],
            },
            f"broker-proof-{self.run_token}-protected",
            expect_ok=False,
        )
        if "path_protected" not in raw:
            raise RuntimeError(f"protected apply was not refused path_protected: {raw[:500]}")
        self.record(
            "protected_apply_refused",
            "tools.call coding.workspace_apply",
            {},
            {"refused": "path_protected"},
        )
        after = self.unwrap(
            self.tool("workspace_status_after_refusal", "workspace_status", {"id": ws_id})[0]
        )
        if after["revision"] != revision:
            raise RuntimeError("a refused protected apply changed the workspace revision")

        # 6. Search/symbols/read over the protected root.
        search = self.unwrap(
            self.tool(
                "search_source_a",
                "workspace_search",
                {
                    "id": ws_id,
                    "pattern": "def |class ",
                    "regex": True,
                    "path_prefix": "sources/a",
                    "max_results": 5,
                },
            )[0]
        )
        hits = search.get("hits", [])
        if not hits:
            raise RuntimeError("search under sources/a returned no hits")
        outline = self.unwrap(
            self.tool(
                "symbols_source_a", "workspace_symbols", {"id": ws_id, "path_prefix": "sources/a"}
            )[0]
        )
        if not outline.get("symbols"):
            raise RuntimeError("symbols under sources/a returned no symbols")
        read = self.unwrap(
            self.tool("read_source_a", "workspace_read", {"id": ws_id, "path": hits[0]["path"]})[0]
        )
        if not read.get("files") or not read["files"][0].get("text"):
            raise RuntimeError("read of a source file returned no text")
        self.record(
            "read_search_symbols",
            "tools.call coding.workspace_*",
            {},
            {"hit": hits[0]["path"], "symbols": len(outline["symbols"])},
        )

        # 6b. Round-3 workspace surface: list, tree, blob, revisions, checkpoint.
        ws_list = self.unwrap(
            self.tool("workspace_list", "workspace_list", {"limit": 200})[0]
        )
        if ws_id not in json.dumps(ws_list):
            raise RuntimeError(f"workspace_list does not include the proof workspace: {ws_list}")
        self.record("workspace_list", "tools.call coding.workspace_list", {}, ws_list)

        tree = self.unwrap(
            self.tool(
                "workspace_tree",
                "workspace_tree",
                {"id": ws_id, "prefix": "sources/a", "limit": 50},
            )[0]
        )
        tree_paths = [entry.get("path", "") for entry in tree.get("entries", [])]
        if not tree_paths or not all(path.startswith("sources/a/") for path in tree_paths):
            raise RuntimeError(f"workspace_tree omitted sources/a entries: {tree_paths[:10]}")
        self.record("workspace_tree", "tools.call coding.workspace_tree", {}, tree)

        blob = self.unwrap(
            self.tool(
                "workspace_blob",
                "workspace_blob",
                {"id": ws_id, "path": hits[0]["path"], "offset": 0, "length": 128},
            )[0]
        )
        if not blob.get("data") or blob.get("path") != hits[0]["path"]:
            raise RuntimeError(f"workspace_blob returned no data: {blob}")
        self.record("workspace_blob", "tools.call coding.workspace_blob", {}, blob)

        revisions = self.unwrap(
            self.tool(
                "workspace_revisions", "workspace_revisions", {"id": ws_id, "limit": 50}
            )[0]
        )
        revs = revisions.get("revisions", [])
        if not revs or not any(entry.get("revision") == revision for entry in revs):
            raise RuntimeError(
                f"workspace_revisions omitted revision {revision}: {json.dumps(revisions)[:400]}"
            )
        self.record("workspace_revisions", "tools.call coding.workspace_revisions", {}, revisions)

        checkpoint = self.unwrap(
            self.tool(
                "workspace_checkpoint",
                "workspace_checkpoint",
                {"id": ws_id, "revision": revision, "label": f"proof-{self.run_token}"},
                f"broker-proof-{self.run_token}-ws-checkpoint",
            )[0]
        )
        if checkpoint.get("label") != f"proof-{self.run_token}":
            raise RuntimeError(f"workspace_checkpoint returned the wrong label: {checkpoint}")
        checkpoint_revision = checkpoint.get("revision")
        if not isinstance(checkpoint_revision, int):
            raise RuntimeError(f"workspace_checkpoint returned no revision: {checkpoint}")
        self.record("workspace_checkpoint", "tools.call coding.workspace_checkpoint", {}, checkpoint)

        # 7. Edit target, evaluate (multi-slice), create repo, deliver, PR feedback.
        edit = self.unwrap(
            self.tool(
                "apply_target_edit",
                "workspace_apply",
                {
                    "id": ws_id,
                    "expected_revision": revision,
                    "ops": [
                        {
                            "op": "write",
                            "path": "tests/proof_broker_marker.rs",
                            "text": (
                                "#[test]\nfn proof_broker_marker() {\n"
                                "    assert_eq!(2 + 2, 4);\n}\n"
                            ),
                        }
                    ],
                },
                f"broker-proof-{self.run_token}-edit",
            )[0]
        )
        revision = edit["revision"]
        self.record("apply_target_edit", "tools.call coding.workspace_apply", {}, edit)

        # 7b. Diff and the five workspace intelligence routes over the edited workspace.
        diff = self.unwrap(self.tool("workspace_diff", "workspace_diff", {"id": ws_id})[0])
        if "proof_broker_marker" not in json.dumps(diff):
            raise RuntimeError(f"workspace_diff omitted the edited file: {json.dumps(diff)[:400]}")
        self.record("workspace_diff", "tools.call coding.workspace_diff", {}, diff)

        for name, tool_name, payload in [
            ("workspace_graph", "workspace_graph", {"id": ws_id, "analyses": ["cycles"]}),
            (
                "workspace_diagrams",
                "workspace_diagrams",
                {
                    "id": ws_id,
                    "diagrams": [{"kind": "package", "formats": ["mermaid"]}],
                },
            ),
            ("workspace_architecture", "workspace_architecture", {"id": ws_id}),
            (
                "workspace_traceability",
                "workspace_traceability",
                {
                    "id": ws_id,
                    "anchors": [{"id": "LIVE.2", "verify": ["LIVE.2"]}],
                },
            ),
            (
                "workspace_impact",
                "workspace_impact",
                {
                    "id": ws_id,
                    "paths": ["tests/proof_broker_marker.rs"],
                    "include_workspace_diff": True,
                },
            ),
        ]:
            response = self.unwrap(self.tool(name, tool_name, payload)[0])
            if response in (None, {}, []):
                raise RuntimeError(f"coding.{tool_name} returned an empty report")
            self.record(name, f"tools.call coding.{tool_name}", {}, response)

        evaluate_create = self.unwrap(
            self.tool(
                "job_create_evaluate",
                "jobs_create",
                {
                    "kind": "evaluate",
                    "input": {
                        "sources": [
                            {
                                "name": "target",
                                "profile": "rust",
                                "source": {"kind": "workspace", "id": ws_id, "revision": revision},
                            },
                            {
                                "name": "source-a",
                                "profile": "python",
                                "root": "sources/a",
                                "source": {"kind": "workspace", "id": ws_id, "revision": revision},
                            },
                            {
                                "name": "source-b",
                                "profile": "python",
                                "root": "sources/b",
                                "source": {"kind": "workspace", "id": ws_id, "revision": revision},
                            },
                        ],
                        "evaluate": {
                            "target": "target",
                            "expected_revision": revision,
                            "kind": "test",
                            "changes": [
                                {
                                    "op": "write",
                                    "path": "tests/proof_broker_eval.rs",
                                    "text": (
                                        "#[test]\nfn proof_broker_eval_ok() {\n"
                                        "    assert!(true);\n}\n"
                                    ),
                                }
                            ],
                        },
                    },
                    "idempotency_key": f"broker-proof-{self.run_token}-evaluate",
                },
                f"broker-proof-{self.run_token}-evaluate-create",
            )[0]
        )
        evaluate_job_id = evaluate_create["id"]
        evaluate_job = self.wait_job(evaluate_job_id, args.job_timeout)
        eval_result = evaluate_job.get("result") or {}
        failed = [c for c in eval_result.get("checks", []) if c.get("status") != "passed"]
        if failed:
            raise RuntimeError(f"evaluate checks failed: {failed}")
        slices = {c.get("source") for c in eval_result.get("checks", []) if c.get("source")}
        for expected in ("target", "source-a", "source-b"):
            if expected not in slices:
                raise RuntimeError(f"evaluate missing slice {expected}: {sorted(slices)}")

        # 7c. Round-4 batch code-intelligence job kinds over the pinned workspace.
        for kind, intelligence in [
            ("graph", {"analyses": ["cycles"]}),
            ("diagram", {"diagrams": [{"kind": "package", "formats": ["mermaid"]}]}),
            ("architecture", {}),
            ("traceability", {"anchors": [{"id": "LIVE.2", "verify": ["LIVE.2"]}]}),
            ("impact", {"paths": ["tests/proof_broker_marker.rs"]}),
        ]:
            job = self.create_job(
                f"job_{kind}",
                {
                    "kind": kind,
                    "input": {
                        "profile": "rust",
                        "source": {"kind": "workspace", "id": ws_id, "revision": revision},
                        "intelligence": intelligence,
                    },
                    "idempotency_key": f"broker-proof-{self.run_token}-{kind}",
                },
                args.job_timeout,
            )
            result = job.get("result") or {}
            if not isinstance(result, dict) or not result:
                raise RuntimeError(f"{kind} job returned an empty result: {json.dumps(job)[:500]}")
            self.record(f"job_{kind}", f"jobs_create {kind}", {}, result)

        # 7d. Test options (list_tests, coverage) on the Rust target and a Python fixture.
        rust_source = {"kind": "workspace", "id": ws_id, "revision": revision}
        for option in ("list_tests", "coverage"):
            job = self.create_job(
                f"rust_{option}",
                {
                    "kind": "test",
                    "input": {
                        "profile": "rust",
                        "source": rust_source,
                        "options": {option: True},
                    },
                    "idempotency_key": f"broker-proof-{self.run_token}-rust-{option}",
                },
                args.job_timeout,
            )
            result = job.get("result") or {}
            report = result.get(option)
            if not isinstance(report, dict):
                raise RuntimeError(
                    f"rust {option} returned no {option} report: {json.dumps(result)[:500]}"
                )
            if option == "list_tests":
                if not report.get("names") or report.get("reason"):
                    raise RuntimeError(f"rust list_tests returned no names: {report}")
            elif report.get("computed") is not True:
                raise RuntimeError(f"rust coverage did not compute: {report}")
            self.record(f"rust_{option}", f"jobs_create test options.{option}", {}, result)

        py_ws_body, _ = self.tool(
            "python_workspace_create",
            "workspace_create",
            {
                "name": f"broker-proof-python-{self.run_token}",
                "from": {"kind": "git", "repo": args.source_a, "ref": args.source_ref},
            },
            f"broker-proof-{self.run_token}-py-ws-create",
        )
        py_ws = self.unwrap(py_ws_body)
        py_ws_id = py_ws["id"]
        py_ws_revision = py_ws.get("revision", 0)
        self.record("python_workspace_create", "tools.call coding.workspace_create", {}, py_ws_body)
        py_source = {"kind": "workspace", "id": py_ws_id, "revision": py_ws_revision}
        for option in ("list_tests", "coverage"):
            job = self.create_job(
                f"python_{option}",
                {
                    "kind": "test",
                    "input": {
                        "profile": "python",
                        "source": py_source,
                        "options": {option: True},
                    },
                    "idempotency_key": f"broker-proof-{self.run_token}-python-{option}",
                },
                args.job_timeout,
            )
            result = job.get("result") or {}
            report = result.get(option)
            if not isinstance(report, dict):
                raise RuntimeError(
                    f"python {option} returned no {option} report: {json.dumps(result)[:500]}"
                )
            if option == "list_tests":
                if not report.get("names") or report.get("reason"):
                    raise RuntimeError(f"python list_tests returned no names: {report}")
            elif report.get("computed") is not True:
                raise RuntimeError(f"python coverage did not compute: {report}")
            self.record(f"python_{option}", f"jobs_create test options.{option}", {}, result)

        # 7e. Rewrite parity: parity_schema over inline schema.sql trees and CLI parity_behaviour.
        schema_sql = "CREATE TABLE proof_item (id bigint PRIMARY KEY, name text NOT NULL);\n"
        schema_job = self.create_job(
            "parity_schema",
            {
                "kind": "parity_schema",
                "input": {
                    "sources": [
                        {
                            "name": "target",
                            "profile": "rust",
                            "source": {
                                "kind": "inline",
                                "files": [{"path": "schema.sql", "text": schema_sql}],
                            },
                        },
                        {
                            "name": "origin",
                            "profile": "rust",
                            "source": {
                                "kind": "inline",
                                "files": [{"path": "schema.sql", "text": schema_sql}],
                            },
                        },
                    ],
                    "parity": {
                        "target": "target",
                        "schema": {"mapping": {}, "ignore": {}},
                    },
                },
                "idempotency_key": f"broker-proof-{self.run_token}-parity-schema",
            },
            args.job_timeout,
        )
        schema_result = schema_job.get("result") or {}
        schema_report = schema_result.get("parity_schema")
        if (
            not isinstance(schema_report, dict)
            or schema_report.get("computed") is not True
            or schema_report.get("equal") is not True
        ):
            raise RuntimeError(
                f"parity_schema did not compute an equal schema: {json.dumps(schema_result)[:600]}"
            )
        self.record("parity_schema", "jobs_create parity_schema", {}, schema_result)

        greeting = "import sys\nprint('hello', ' '.join(sys.argv[1:]))\n"
        behaviour_job = self.create_job(
            "parity_behaviour",
            {
                "kind": "parity_behaviour",
                "input": {
                    "sources": [
                        {
                            "name": "target",
                            "profile": "python",
                            "source": {
                                "kind": "inline",
                                "files": [{"path": "main.py", "text": greeting}],
                            },
                        },
                        {
                            "name": "origin",
                            "profile": "python",
                            "source": {
                                "kind": "inline",
                                "files": [{"path": "main.py", "text": greeting}],
                            },
                        },
                    ],
                    "parity": {
                        "target": "target",
                        "behaviour": {
                            "cases": [
                                {
                                    "name": "greet",
                                    "args": ["world"],
                                    "expected_exit": 0,
                                    "expected_stdout": "hello world\n",
                                }
                            ],
                            "sides": {
                                "target": {"kind": "cli", "start": ["python3", "main.py"]},
                                "origin": {"kind": "cli", "start": ["python3", "main.py"]},
                            },
                        },
                    },
                },
                "idempotency_key": f"broker-proof-{self.run_token}-parity-behaviour",
            },
            args.job_timeout,
        )
        behaviour_result = behaviour_job.get("result") or {}
        behaviour_report = behaviour_result.get("parity_behaviour")
        if (
            not isinstance(behaviour_report, dict)
            or behaviour_report.get("computed") is not True
            or behaviour_report.get("equal") is not True
        ):
            raise RuntimeError(
                f"parity_behaviour did not compute equal CLI cases: "
                f"{json.dumps(behaviour_result)[:600]}"
            )
        self.record("parity_behaviour", "jobs_create parity_behaviour", {}, behaviour_result)

        repo_name = f"conveyor-coding/broker-proof-{self.run_token}"
        repo_create = self.unwrap(
            self.tool(
                "job_create_repo_create",
                "jobs_create",
                {
                    "kind": "repo_create",
                    "input": {
                        "repo_create": {
                            "repo": repo_name,
                            "private": True,
                            "description": "conveyor#2785 LIVE.2 broker proof",
                        }
                    },
                    "idempotency_key": f"broker-proof-{self.run_token}-repo-create",
                },
                f"broker-proof-{self.run_token}-repo-create-create",
            )[0]
        )
        repo_job = self.wait_job(repo_create["id"], 300)
        default_branch = (repo_job.get("result") or {}).get("default_branch") or "main"

        deliver = self.unwrap(
            self.tool(
                "job_create_deliver",
                "jobs_create",
                {
                    "kind": "github_op",
                    "input": {
                        "source": {"kind": "workspace", "id": ws_id, "revision": revision},
                        "output": {
                            "repo": repo_name,
                            "base": default_branch,
                            "branch_prefix": "coding/broker-proof",
                            "title": (
                                "Broker no-bash proof: Rust target from protected Python sources"
                            ),
                            "body": "Delivered by conveyor#2785 LIVE.2 through tools.call only.",
                            "commit_message": f"proof: broker no-bash slice ({self.run_token})",
                        },
                    },
                    "idempotency_key": f"broker-proof-{self.run_token}-deliver",
                },
                f"broker-proof-{self.run_token}-deliver-create",
            )[0]
        )
        deliver_job = self.wait_job(deliver["id"], 300)
        delivered = deliver_job.get("result") or {}
        pr_number = delivered.get("pr_number")
        pr_url = delivered.get("pr_url")
        if not pr_number or not pr_url:
            raise RuntimeError(f"delivery returned no PR: {delivered}")

        pr = self.unwrap(
            self.tool(
                "gateway_pulls_get",
                "github_call",
                {"op": "pulls_get", "repo": repo_name, "pull_number": pr_number},
                f"broker-proof-{self.run_token}-pr-get",
            )[0]
        )
        if pr.get("state") != "open":
            raise RuntimeError(f"delivered PR is not open: {pr.get('state')}")
        files = self.unwrap(
            self.tool(
                "gateway_pulls_list_files",
                "github_call",
                {
                    "op": "pulls_list_files",
                    "repo": repo_name,
                    "pull_number": pr_number,
                    "per_page": 100,
                },
                f"broker-proof-{self.run_token}-pr-files",
            )[0]
        )
        names = [entry.get("filename", "") for entry in files]
        if any(name.startswith("sources/") for name in names):
            raise RuntimeError(f"protected sources leaked into the PR: {names}")
        if "tests/proof_broker_marker.rs" not in names:
            raise RuntimeError(f"broker edit missing from PR files: {names[:20]}")

        # 7f. Round-4 bounded GitHub gateway operations against the delivered PR.
        head_sha = delivered.get("head_sha")
        if not head_sha:
            raise RuntimeError(f"delivery returned no head_sha: {delivered}")
        pulls_files = self.unwrap(
            self.tool(
                "gateway_pulls_files",
                "github_call",
                {"op": "pulls_files", "repo": repo_name, "pull_number": pr_number},
                f"broker-proof-{self.run_token}-pr-files-bounded",
            )[0]
        )
        if "proof_broker_marker" not in json.dumps(pulls_files):
            raise RuntimeError(
                f"pulls_files omitted the marker file: {json.dumps(pulls_files)[:400]}"
            )
        self.record("gateway_pulls_files", "tools.call coding.github_call", {}, pulls_files)
        for name, payload in [
            (
                "gateway_commits_files",
                {"op": "commits_files", "repo": repo_name, "sha": head_sha},
            ),
            (
                "gateway_commits_compare",
                {
                    "op": "commits_compare",
                    "repo": repo_name,
                    "base": default_branch,
                    "head": head_sha,
                },
            ),
        ]:
            response = self.unwrap(
                self.tool(
                    name,
                    "github_call",
                    payload,
                    f"broker-proof-{self.run_token}-{name}",
                )[0]
            )
            if "proof_broker_marker" not in json.dumps(response):
                raise RuntimeError(f"{name} omitted the marker file: {json.dumps(response)[:400]}")
            self.record(name, "tools.call coding.github_call", {}, response)
        pr_commits = self.unwrap(
            self.tool(
                "gateway_pulls_commits_list",
                "github_call",
                {"op": "pulls_commits_list", "repo": repo_name, "pull_number": pr_number},
                f"broker-proof-{self.run_token}-pr-commits",
            )[0]
        )
        if head_sha not in json.dumps(pr_commits):
            raise RuntimeError(
                f"pulls_commits_list omitted the delivered head sha: {json.dumps(pr_commits)[:400]}"
            )
        self.record("gateway_pulls_commits_list", "tools.call coding.github_call", {}, pr_commits)

        comment = self.unwrap(
            self.tool(
                "gateway_pulls_comment",
                "github_call",
                {
                    "op": "pulls_comment",
                    "repo": repo_name,
                    "pull_number": pr_number,
                    "body": f"LIVE.2 broker no-bash proof run {self.run_token}",
                },
                f"broker-proof-{self.run_token}-pr-comment",
            )[0]
        )

        # 8. Static job operations and workspace history/cleanup. `jobs.list` is cursor-paged
        # (oldest first), and a busy tenant carries more than one 200-job page.
        jobs_page = None
        cursor = None
        for _ in range(50):
            page_payload = {"limit": 200}
            if cursor:
                page_payload["after"] = cursor
            page = self.unwrap(self.tool("jobs_list", "jobs_list", page_payload)[0])
            jobs_page = page
            if deliver["id"] in json.dumps(page.get("jobs", [])):
                break
            cursor = page.get("next")
            if not cursor:
                break
        if deliver["id"] not in json.dumps(jobs_page):
            raise RuntimeError(f"jobs_list omitted the delivery job: {json.dumps(jobs_page)[:400]}")
        self.record("jobs_list", "tools.call coding.jobs_list", {}, jobs_page)

        events = self.unwrap(
            self.tool(
                "jobs_events", "jobs_events", {"id": evaluate_job_id, "limit": 100}
            )[0]
        )
        if not isinstance(events, dict) or "events" not in events:
            raise RuntimeError(f"jobs_events returned no event page: {events}")
        self.record("jobs_events", "tools.call coding.jobs_events", {}, events)

        job_files = self.unwrap(
            self.tool(
                "jobs_files", "jobs_files", {"id": deliver["id"], "limit": 100}
            )[0]
        )
        if not isinstance(job_files, dict) or "files" not in job_files:
            raise RuntimeError(f"jobs_files returned no files page: {job_files}")
        self.record("jobs_files", "tools.call coding.jobs_files", {}, job_files)

        cancelled = self.unwrap(
            self.tool(
                "jobs_cancel",
                "jobs_cancel",
                {"id": evaluate_job_id},
                f"broker-proof-{self.run_token}-jobs-cancel",
            )[0]
        )
        if cancelled.get("id") != evaluate_job_id:
            raise RuntimeError(f"jobs_cancel returned another job: {cancelled}")
        self.record("jobs_cancel", "tools.call coding.jobs_cancel", {}, cancelled)

        restored = self.unwrap(
            self.tool(
                "workspace_restore",
                "workspace_restore",
                {
                    "id": ws_id,
                    "expected_revision": revision,
                    "revision": checkpoint_revision,
                },
                f"broker-proof-{self.run_token}-ws-restore",
            )[0]
        )
        if restored.get("id") != ws_id:
            raise RuntimeError(f"workspace_restore returned another workspace: {restored}")
        self.record("workspace_restore", "tools.call coding.workspace_restore", {}, restored)

        for label, workspace_id in (
            ("workspace_delete", ws_id),
            ("python_workspace_delete", py_ws_id),
        ):
            deleted = self.unwrap(
                self.tool(
                    label,
                    "workspace_delete",
                    {"id": workspace_id},
                    f"broker-proof-{self.run_token}-{label}",
                )[0]
            )
            if deleted.get("deleted") is not True:
                raise RuntimeError(f"{label} did not delete {workspace_id}: {deleted}")
            self.record(label, "tools.call coding.workspace_delete", {}, deleted)
        remaining = self.unwrap(
            self.tool("workspace_list_after_delete", "workspace_list", {"limit": 200})[0]
        )
        remaining_ids = [entry.get("id") for entry in remaining.get("workspaces", [])]
        if ws_id in remaining_ids or py_ws_id in remaining_ids:
            raise RuntimeError("deleted workspace still appears in workspace_list")
        self.record(
            "workspace_list_after_delete",
            "tools.call coding.workspace_list",
            {},
            remaining,
        )

        # 9. Evidence from the conveyor database: the run's external_ref is a coding job id and
        # the tool_call ledger carries the broker calls.
        tenant_sql = f"(SELECT id FROM tenant WHERE slug = '{self.tenant}')"
        external_ref = self.db_scalar(
            "SELECT COALESCE(external_ref, '') FROM run "
            f"WHERE tenant_id = {tenant_sql} AND id = '{self.run_id}'"
        )
        if external_ref not in {evaluate_job_id, repo_create["id"], deliver["id"]}:
            raise RuntimeError(
                f"run.external_ref {external_ref!r} is not a coding job id of this proof "
                f"({evaluate_job_id}, {repo_create['id']}, {deliver['id']})"
            )
        tool_call_rows = int(
            self.db_scalar(
                "SELECT count(*) FROM tool_call "
                f"WHERE tenant_id = {tenant_sql} AND run_id = '{self.run_id}'"
            )
            or "0"
        )
        if tool_call_rows < len(self.evidence["tool_calls"]):
            raise RuntimeError(
                f"tool_call ledger has {tool_call_rows} rows for "
                f"{len(self.evidence['tool_calls'])} calls"
            )

        self.evidence.update(
            {
                "workspace_revision": revision,
                "evaluate_job_id": evaluate_job_id,
                "repo": repo_name,
                "pr": {"number": pr_number, "url": pr_url, "files": names},
                "comment": {"id": comment.get("id"), "url": comment.get("html_url")},
                "external_ref": external_ref,
                "tool_call_rows": tool_call_rows,
                "kinds": [
                    "evaluate",
                    "repo_create",
                    "github_op",
                    "graph",
                    "diagram",
                    "architecture",
                    "traceability",
                    "impact",
                    "test",
                    "parity_schema",
                    "parity_behaviour",
                ],
                "no_command_job": True,
                "finished_at": datetime.now(UTC).isoformat(),
                "passed": True,
            }
        )

    def write(self):
        path = Path(self.args.evidence)
        path.parent.mkdir(parents=True, exist_ok=True)
        if not self.evidence.get("finished_at"):
            self.evidence["finished_at"] = datetime.now(UTC).isoformat()
        path.write_text(
            redact_private(json.dumps(self.evidence, indent=2)) + "\n", encoding="utf-8"
        )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--evidence",
        default=os.environ.get("EVIDENCE_FILE", "docs/evidence/coding-live-proof.json"),
    )
    parser.add_argument("--kubectl", default=os.environ.get("CONVEYOR_KUBECTL", "kubectl"))
    parser.add_argument("--ssh", default=os.environ.get("CONVEYOR_SSH", "ssh"))
    parser.add_argument("--tenant", default=os.environ.get("TENANT", "nonagentic"))
    parser.add_argument(
        "--actor-id", default=os.environ.get("ACTOR_ID", "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e")
    )
    parser.add_argument("--project-key", default=os.environ.get("PROJECT_KEY", "CODING-DRILL"))
    parser.add_argument("--card-type", default=os.environ.get("CARD_TYPE", "rewrite_slice"))
    parser.add_argument("--process-key", default=os.environ.get("PROCESS_KEY") or None)
    parser.add_argument(
        "--target-repo",
        default=os.environ.get("TARGET_REPO", "conveyor-coding/py2rs-fixture-svc-rs"),
    )
    parser.add_argument("--target-ref", default="main")
    parser.add_argument(
        "--source-a", default=os.environ.get("SOURCE_A", "conveyor-coding/py2rs-fixture-svc")
    )
    parser.add_argument(
        "--source-b",
        default=os.environ.get("SOURCE_B", "conveyor-coding/aa-feature-capstone-fixture"),
    )
    parser.add_argument("--source-ref", default="main")
    parser.add_argument("--job-timeout", type=int, default=1800)
    parser.add_argument(
        "--check-evidence",
        action="store_true",
        help="assert the committed evidence record (no live transport); the PR-head proof",
    )
    args = parser.parse_args()

    if args.check_evidence:
        return check_evidence(Path(args.evidence))

    proof = Proof(args)
    try:
        proof.run()
    except Exception as error:
        proof.evidence["passed"] = False
        proof.evidence["error"] = str(error)
        proof.write()
        print(f"FAILED: {error}", file=sys.stderr)
        return 1
    proof.write()
    print(f"PASS: LIVE.2 evidence written to {args.evidence}")
    print("ok: CONV.COD.5 the #2785 live wiring and no-bash broker proof harness passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
