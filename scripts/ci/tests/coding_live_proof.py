#!/usr/bin/env python3
"""conveyor#2785 LIVE.2 — the multi-repository rewrite scenario runs through the broker.

Drives the deployed conveyor through its operator action path only (no shell, no bash, no
coding `command` job): creates a run on an authorised project/card, then calls the coding
toolkit through `tools.call`:

  1. `coding.workspace_create` from a Rust target repo;
  2. `coding.workspace_import` of two Python services under protected read-only roots;
  3. a protected-root write refused `path_protected` (no revision bump);
  4. search/symbols/read against the protected roots;
  5. a target edit, a multi-slice `evaluate` job, and `repo_create` + `github_op` delivery;
  6. PR feedback through `coding.github_call`.

It then reads the run row (`run.external_ref`) and the `tool_call` ledger row from the conveyor
database (read-only SELECT) and writes the evidence JSON.

    python3 -I scripts/ci/tests/coding_live_proof.py \
        --evidence docs/evidence/coding-live-proof.json

Environment:
  CONVEYOR_KUBECTL   kubectl command (default `kubectl`; prefix with ssh/sudo for a remote
                     control plane)
  CONVEYOR_SSH       ssh command for read-only psql queries (default `ssh -i ~/.ssh/strato-vps
                     admin@100.81.177.99`)
  TENANT             tenant slug (default `nonagentic`)
  ACTOR_ID           member uuid to act as (default georgiedekker member)
  EVIDENCE_FILE      default docs/evidence/coding-live-proof.json
  PROJECT_KEY        project to run the proof on (default CODING-DRILL)
  CARD_TYPE          card type code for the run (default rewrite_slice)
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
        proc = subprocess.run(
            cmd, input=json.dumps(payload), text=True, capture_output=True, timeout=180
        )
        stdout = proc.stdout.strip()
        parsed = None
        if stdout:
            try:
                parsed = json.loads(stdout)
            except json.JSONDecodeError:
                parsed = None
        return proc.returncode == 0, parsed, (proc.stderr or "").strip() or stdout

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
        proc = subprocess.run(
            [*self.ssh, "sudo", "-u", "postgres", "psql", "-d", "conveyor", "-Atc", sql],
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

    # ── scenario ──────────────────────────────────────────────────────────────────────
    def run(self):
        args = self.args
        expected_tools = [
            tool["key"]
            for tool in json.loads(Path("seed/toolkits/coding.json").read_text())["tools"]
        ]
        if "github_call" not in expected_tools:
            raise RuntimeError("seed/toolkits/coding.json has no github_call tool")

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
        # run's capability-agent binding).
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
        run = self.ok("runs.create", {"card_id": card_id})
        self.run_id = run["id"]
        self.evidence["run_id"] = self.run_id
        self.evidence["card_id"] = card_id
        self.record("run_create", "runs.create", {"card_id": card_id}, run)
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

        # 8. Evidence from the conveyor database: the run's external_ref is a coding job id and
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
                "kinds": ["evaluate", "repo_create", "github_op"],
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
        path.write_text(json.dumps(self.evidence, indent=2) + "\n", encoding="utf-8")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--evidence",
        default=os.environ.get("EVIDENCE_FILE", "docs/evidence/coding-live-proof.json"),
    )
    parser.add_argument("--kubectl", default=os.environ.get("CONVEYOR_KUBECTL", "kubectl"))
    parser.add_argument(
        "--ssh",
        default=os.environ.get(
            "CONVEYOR_SSH",
            "ssh -i " + os.path.expanduser("~/.ssh/strato-vps") + " admin@100.81.177.99",
        ),
    )
    parser.add_argument("--tenant", default=os.environ.get("TENANT", "nonagentic"))
    parser.add_argument(
        "--actor-id", default=os.environ.get("ACTOR_ID", "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e")
    )
    parser.add_argument("--project-key", default=os.environ.get("PROJECT_KEY", "CODING-DRILL"))
    parser.add_argument("--card-type", default=os.environ.get("CARD_TYPE", "rewrite_slice"))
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
    args = parser.parse_args()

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
    return 0


if __name__ == "__main__":
    sys.exit(main())
