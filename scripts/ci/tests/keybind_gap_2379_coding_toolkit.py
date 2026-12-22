#!/usr/bin/env python3
"""Dedicated offline check for conveyor#2379 CODET.4/CODET.5 — the coding toolkit surface.

# @verify=CODET.4
# @verify=CODET.5

Closed issue #2379 is the deployment-gated publish/provision unit: the coding toolkit republishes
above v2 carrying the typed create schema (CODET.4), and a fresh agent bound to that toolkit
provisions a repository through a git-source check job answered 202 and polled to success
(CODET.5).  Offline, this test exercises the shipped contract the live run depends on: the
published coding toolkit manifest's typed `jobs_create`/`jobs_get` tools, the closed typed
`CodingJobInput`/`CodingJobKind`, the action routes, the repo-agent coding grants, and the
idempotent fresh-binding drill (`test_apply_agent_wiring.py`, executed).  The live deployment run
ids themselves are not reproducible without the estate and are recorded on the issue.
"""

from __future__ import annotations

import json
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]


def main() -> int:
    errors: list[str] = []

    # The idempotent binding drill: a stale binding is retired and recreated at the latest
    # published toolkit version (executed offline, 26 unit tests).
    apply_test = subprocess.run(
        [sys.executable, "-I", "scripts/ci/tests/test_apply_agent_wiring.py"],
        cwd=str(ROOT),
        capture_output=True,
        text=True,
    )
    if apply_test.returncode != 0:
        errors.append(
            f"test_apply_agent_wiring.py exited {apply_test.returncode}: "
            f"{(apply_test.stderr or apply_test.stdout).strip()[-300:]}"
        )

    toolkit = json.loads((ROOT / "seed/toolkits/coding.json").read_text(encoding="utf-8"))
    if toolkit.get("key") != "coding" or toolkit.get("status") != "published":
        errors.append("seed/toolkits/coding.json is not the published coding toolkit")
    if toolkit.get("service") != "coding":
        errors.append("the coding toolkit does not name the coding service")
    tools = {tool.get("key"): tool for tool in toolkit.get("tools", []) if isinstance(tool, dict)}
    jobs_create = tools.get("jobs_create")
    if not jobs_create or jobs_create.get("action") != "coding_jobs.create":
        errors.append(f"the coding toolkit has no jobs_create -> coding_jobs.create: {jobs_create}")
    else:
        if jobs_create.get("idempotency") != "required":
            errors.append("jobs_create does not declare its required idempotency key")
        verify = jobs_create.get("verify") or {}
        if verify.get("read_back") != "jobs_get" or jobs_create.get("verification") != "jobs_get":
            errors.append("jobs_create does not verify through the jobs_get read-back")
    jobs_get = tools.get("jobs_get")
    if not jobs_get or jobs_get.get("action") != "coding_jobs.get":
        errors.append(f"the coding toolkit has no jobs_get -> coding_jobs.get: {jobs_get}")

    external = (ROOT / "crates/actions/src/integrations/external.rs").read_text(encoding="utf-8")
    for needle, label in (
        ("struct CodingJobCreateIn", "the typed create body struct CodingJobCreateIn"),
        ("input: CodingJobInput", "CodingJobCreateIn.input typed as CodingJobInput"),
        ("enum CodingJobKind", "the typed CodingJobKind enum"),
        ("    Check,", "the check job kind"),
        ("    Test,", "the test job kind"),
        ("struct CodingJobInput", "the typed CodingJobInput struct"),
        ("name: \"coding_jobs.create\"", "the coding_jobs.create action"),
        ("path: \"/api/jobs\"", "the POST /api/jobs route"),
        ("name: \"coding_jobs.get\"", "the coding_jobs.get action"),
        ("path: \"/api/jobs/status\"", "the POST /api/jobs/status poll route"),
        ("SchemaRef::Compiled(coding_job_create_input)", "the compiled create input schema"),
        ("#[serde(deny_unknown_fields)]", "the closed input contract"),
    ):
        if needle not in external:
            errors.append(f"external.rs lacks {label}: {needle!r}")

    # CODET.5 — a fresh repo-touching agent carries the coding grant with the settle/create/read
    # tools, including jobs_create and jobs_get, and a git source is a typed source discriminator.
    grants = json.loads((ROOT / "seed/agent-grants.json").read_text(encoding="utf-8"))
    coding_grants = [
        grant
        for grant in grants.get("grants", [])
        if isinstance(grant, dict) and grant.get("toolkit_key") == "coding"
    ]
    if not coding_grants:
        errors.append("seed/agent-grants.json has no coding grant for a repo-touching agent")
    for grant in coding_grants:
        expected = set(grant.get("expected_tools") or [])
        if granter := grant.get("agent_key"):
            if "jobs_create" not in expected:
                errors.append(f"coding grant {granter} does not include jobs_create")
            if granter != "code_duplication_analysis" and "jobs_get" not in expected:
                errors.append(f"coding grant {granter} does not include jobs_get")
    if 'kind: CodingSource' not in external and 'enum CodingSource' not in external:
        errors.append("external.rs lacks the typed CodingSource discriminator")
    if "Git {" not in external:
        errors.append("external.rs lacks the git source variant")
    if "\"kind\": \"git\"" not in external:
        errors.append("external.rs lacks the git-source schema example")

    if errors:
        for error in errors:
            print(f"FAIL: CODET.4/CODET.5: {error}", file=sys.stderr)
        return 1
    print(
        "keybind_gap_2379_coding_toolkit: CODET.4 CODET.5 ok — the published coding toolkit "
        "carries the typed jobs_create/jobs_get contract, /api/jobs routes and repo-agent coding "
        "grants; the fresh-binding drill retires and recreates at the latest version"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
