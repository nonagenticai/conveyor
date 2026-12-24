#!/usr/bin/env python3
# LIVE.2 — the multi-repository rewrite scenario through coding actions and tools.call.
# The @verify tag for LIVE.2 lives only in scripts/ci/tests/coding_live_proof.sh (#3008).
# The live proof runs a real `/6` duplication analyze, fetches and stores
# the verified report artifact, asserts stored SHA/provenance/discovery and keeps the jobs_list
# broker response under 1 MiB with the summary projection and a bounded filtered query.
# `--duplication-rollout` runs or reads a live code_duplication_analysis
# card and asserts its stored evidence records the coding job id, artifact document id/sha,
# engine `/6`, provenance and discovery completeness / budget-incomplete disclosure.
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
     `coding.duplication/6` and the exhaustive modes), the five workspace intelligence routes,
     the round-3 workspace
     reads/history/checkpoint/restore/delete, the batch code-intelligence job kinds (`graph`,
     `diagram`, `architecture`, `traceability`, `impact`), `test` options (`list_tests` and
     `coverage`) on Rust and Python fixtures, bounded `parity_schema` and CLI
     `parity_behaviour` jobs, the bounded GitHub gateway ops (`pulls_files`, `commits_files`,
     `commits_compare`, `pulls_commits_list`) and the static job operations (`jobs.list`,
     `jobs.events`, `jobs.files`, `jobs.cancel`).

The duplication path also runs a real exhaustive `coding.duplication/6` analyze, fetches the
complete report artifact through `coding_jobs.artifacts`, stores it through the process-level
verified-artifact action and proves the stored SHA equals the job result manifest; a second
tight-budget analyze asserts the budget-incomplete disclosure (no `exhaustive` claim, cursor and
budget_exhausted recorded). The `jobs_list` step uses the coding list summary projection with a
bounded, filtered query so one broker response stays under the 1 MiB cap.

`--duplication-rollout` runs (or reads with `--duplication-run-id`/`--duplication-card-id`) a live
`code_duplication_analysis` card and asserts its stored evidence.

It then reads the run row (`run.external_ref`) and the `tool_call` ledger row from the conveyor
database (read-only SELECT) and writes the evidence JSON. On success it prints
`ok: CONV.COD.5` beside the LIVE.2 PASS line.

    python3 -I scripts/ci/tests/coding_live_proof.py \
        --evidence docs/evidence/coding-live-proof.json
    python3 -I scripts/ci/tests/coding_live_proof.py --duplication-rollout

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
  DUPLICATION_STORE_ACTION  process-level verified artifact store action
                     (default `documents.store_artifact`)
  DUPLICATION_REPO_URL / DUPLICATION_REF / DUPLICATION_SCOPE_JSON  rollout card meta
"""

from __future__ import annotations

import argparse
import base64
import hashlib
import json
import os
import re
import shlex
import subprocess
import sys
import time
from datetime import UTC, datetime
from pathlib import Path

TERMINAL = {"succeeded", "failed", "cancelled", "unsupported", "timed_out"}
RUN_TERMINAL = {"succeeded", "failed", "cancelled"}

# The broker refuses a destination body larger than 1 MiB. The live proof must never raise it;
# the jobs list step instead asks for the coding summary projection in bounded, filtered pages.
BROKER_MAX_RESPONSE_BYTES = 1024 * 1024
JOBS_LIST_PAGE_LIMIT = 50
JOBS_LIST_MAX_PAGES = 40
JOBS_LIST_KIND = "github_op"
JOBS_LIST_STATUS = "succeeded"

DUPLICATION_SCHEMA = "coding.duplication/6"
DUPLICATION_ENGINE_NAME = "coding-duplication"
DUPLICATION_ENGINE_VERSION = "6.0.0"
DUPLICATION_ARTIFACT_KIND = "duplication_report"
DUPLICATION_FETCH_ACTION = "coding_jobs.artifacts"
# Assumed name of the process-level verified-artifact store action; override with
# --duplication-store-action or DUPLICATION_STORE_ACTION once the documents action lands.
DUPLICATION_STORE_ACTION = "documents.store_artifact"
GIT_SHA_RE = re.compile(r"^[0-9a-f]{40}$")
SHA256_RE = re.compile(r"^[0-9a-f]{64}$")


def jobs_list_request(
    cursor: str | None = None,
    *,
    kind: str | None = JOBS_LIST_KIND,
    status: str | None = JOBS_LIST_STATUS,
    limit: int = JOBS_LIST_PAGE_LIMIT,
) -> dict:
    """Build one bounded, filtered `coding.jobs_list` request (summary projection)."""
    if not isinstance(limit, int) or not 1 <= limit <= 200:
        raise ValueError(f"jobs_list limit must be 1..=200, got {limit!r}")
    payload: dict = {"limit": limit}
    if kind:
        payload["kind"] = kind
    if status:
        payload["status"] = status
    if cursor:
        payload["after"] = cursor
    return payload


def jobs_list_page_is_bounded(page: dict, *, max_bytes: int = BROKER_MAX_RESPONSE_BYTES) -> int:
    """Assert one `coding.jobs_list` page is summary-only and under the broker cap.

    The coding service's fixed list projection omits every job's `result`; a row that carries
    one is a full-result leak and would breach the 1 MiB broker response cap on a busy tenant.
    Returns the compact serialized byte size of the page.
    """
    if not isinstance(page, dict) or not isinstance(page.get("jobs"), list):
        raise RuntimeError(f"coding.jobs_list returned no jobs page: {str(page)[:200]}")
    for row in page["jobs"]:
        if not isinstance(row, dict):
            raise RuntimeError("coding.jobs_list returned a non-object row")
        if "result" in row:
            raise RuntimeError(
                f"coding.jobs_list leaked a full result for job {row.get('id')}; "
                "the summary projection must omit result"
            )
    size = len(json.dumps(page, separators=(",", ":"), ensure_ascii=False).encode("utf-8"))
    if size >= max_bytes:
        raise RuntimeError(
            f"coding.jobs_list page serialized to {size} bytes; the broker cap is {max_bytes}"
        )
    return size


def find_job_in_list_pages(
    fetch_page,
    job_id: str,
    *,
    kind: str | None = JOBS_LIST_KIND,
    status: str | None = JOBS_LIST_STATUS,
    limit: int = JOBS_LIST_PAGE_LIMIT,
    max_pages: int = JOBS_LIST_MAX_PAGES,
) -> tuple[dict, dict, int]:
    """Page through the coding summary projection until `job_id` appears.

    Each request is bounded and filtered; every page is asserted summary-only and under the
    broker cap. At most `max_pages` requests are made. Returns (page, row, max_page_bytes).
    """
    if not isinstance(max_pages, int) or max_pages < 1:
        raise ValueError(f"max_pages must be >= 1, got {max_pages!r}")
    cursor = None
    largest = 0
    for _ in range(max_pages):
        page = fetch_page(
            jobs_list_request(cursor, kind=kind, status=status, limit=limit)
        )
        largest = max(largest, jobs_list_page_is_bounded(page))
        for row in page.get("jobs", []):
            if row.get("id") == job_id:
                return page, row, largest
        next_cursor = page.get("next")
        if not next_cursor:
            break
        if next_cursor == cursor:
            raise RuntimeError(f"coding.jobs_list repeated cursor {next_cursor!r}")
        cursor = next_cursor
    raise RuntimeError(
        f"coding.jobs_list omitted job {job_id} after {max_pages} bounded pages "
        f"(kind={kind!r}, status={status!r})"
    )


def _as_object(value):
    if isinstance(value, str):
        try:
            value = json.loads(value)
        except json.JSONDecodeError:
            return None
    return value if isinstance(value, dict) else None


def duplication_family(job: dict) -> dict:
    """Extract the duplication family report from a terminal analyze job document."""
    result = _as_object(job.get("result")) or {}
    for analysis in result.get("analysis") or []:
        if not isinstance(analysis, dict):
            continue
        for family in analysis.get("families") or []:
            if not isinstance(family, dict) or family.get("family") != "duplication":
                continue
            duplication = _as_object(family.get("duplication"))
            if duplication is not None:
                return duplication
    raise RuntimeError(
        f"terminal analyze job carries no duplication family: {json.dumps(result)[:400]}"
    )


def assert_duplication_engine(duplication: dict, *, mode: str | None = "exhaustive") -> dict:
    engine = duplication.get("engine") or {}
    if not isinstance(engine, dict):
        raise RuntimeError(f"duplication report engine is not an object: {engine!r}")
    if engine.get("name") != DUPLICATION_ENGINE_NAME:
        raise RuntimeError(f"duplication engine is {engine.get('name')!r}, not coding-duplication")
    if engine.get("contract") != DUPLICATION_SCHEMA:
        raise RuntimeError(
            f"duplication engine contract is {engine.get('contract')!r}, not {DUPLICATION_SCHEMA}"
        )
    if str(engine.get("version")) != DUPLICATION_ENGINE_VERSION:
        raise RuntimeError(
            f"duplication engine version is {engine.get('version')!r}, "
            f"not {DUPLICATION_ENGINE_VERSION}"
        )
    if mode is not None and duplication.get("mode") != mode:
        raise RuntimeError(
            f"duplication mode is {duplication.get('mode')!r}, expected {mode!r}"
        )
    return engine


def _result_source_kind(result: dict) -> str | None:
    """Return the single source kind recorded on a terminal job result."""
    source = result.get("source")
    if isinstance(source, dict) and isinstance(source.get("kind"), str):
        return source["kind"]
    sources = result.get("sources")
    if isinstance(sources, list) and len(sources) == 1:
        only = sources[0]
        if isinstance(only, dict) and isinstance(only.get("kind"), str):
            return only["kind"]
    return None


def assert_provenance(job: dict) -> dict:
    """Assert honest provenance by source kind.

    A git source records the checked-out 40-hex commit with `job_result`; an uploaded source
    records no commit and asserts `client_head`; an inline source carries no commit and no commit
    provenance. The coding worker rewrites a workspace source to `upload` and reports
    `upload`/`client_head`, so a terminal result whose source kind is `workspace` is refused.
    A commit value is never a branch or tag name.
    """
    result = _as_object(job.get("result")) or {}
    provenance = result.get("provenance") or {}
    if not isinstance(provenance, dict):
        raise RuntimeError(f"terminal job carries no provenance: {json.dumps(result)[:300]}")
    kind = _result_source_kind(result)
    resolved = provenance.get("resolved_commit")
    commit_provenance = provenance.get("commit_provenance")
    if resolved is not None and (
        not isinstance(resolved, str) or not GIT_SHA_RE.fullmatch(resolved)
    ):
        raise RuntimeError(
            f"provenance.resolved_commit {resolved!r} is not a 40-hex commit SHA"
        )
    if kind == "git":
        if resolved is None:
            raise RuntimeError("git job provenance records no resolved_commit")
        if commit_provenance != "job_result":
            raise RuntimeError(
                "git job provenance commit_provenance is "
                f"{commit_provenance!r}, not job_result"
            )
    elif kind == "upload":
        if resolved is not None:
            raise RuntimeError("uploaded source provenance invented a resolved_commit")
        if commit_provenance != "client_head":
            raise RuntimeError(
                "upload provenance commit_provenance is "
                f"{commit_provenance!r}, not client_head"
            )
    elif kind == "inline":
        if resolved is not None:
            raise RuntimeError(f"{kind} source provenance invented a resolved_commit")
        if commit_provenance is not None:
            raise RuntimeError(
                f"{kind} source provenance commit_provenance is "
                f"{commit_provenance!r}, not None"
            )
    elif kind == "workspace":
        raise RuntimeError(
            "workspace sources are reported by the coding worker as upload with "
            f"commit_provenance client_head, not a workspace terminal source: {provenance!r}"
        )
    else:
        raise RuntimeError(
            f"terminal job has an unrecognised or missing source kind: {kind!r}"
        )
    engines = provenance.get("engines") or []
    if isinstance(engines, list):
        for engine in engines:
            if (
                isinstance(engine, dict)
                and engine.get("family") == "duplication"
                and engine.get("contract") != DUPLICATION_SCHEMA
            ):
                raise RuntimeError(
                    f"provenance engine contract is {engine.get('contract')!r}, "
                    f"not {DUPLICATION_SCHEMA}"
                )
    return provenance


def assert_discovery(
    duplication: dict,
    *,
    expect_complete: bool,
    require_budget: bool = False,
) -> dict:
    """Assert discovery completeness and budget-incomplete disclosure for `/6`."""
    discovery = duplication.get("discovery")
    if not isinstance(discovery, dict):
        raise RuntimeError("duplication report lacks a discovery block")
    complete = discovery.get("complete")
    budget_exhausted = discovery.get("budget_exhausted")
    cursor = discovery.get("cursor")
    if not isinstance(complete, bool):
        raise RuntimeError(f"discovery.complete is not a boolean: {complete!r}")
    if not isinstance(budget_exhausted, bool):
        raise RuntimeError(
            f"discovery.budget_exhausted is not a boolean: {budget_exhausted!r}"
        )
    if expect_complete:
        if complete is not True:
            raise RuntimeError(f"discovery is incomplete: {discovery}")
        if budget_exhausted is not False:
            raise RuntimeError(f"complete discovery reports budget_exhausted={budget_exhausted}")
        if cursor not in (None, ""):
            raise RuntimeError(f"complete discovery carries a cursor {cursor!r}")
        for stage in ("enumeration", "representation", "candidates", "verification", "clustering"):
            block = discovery.get(stage)
            if not isinstance(block, dict) or block.get("complete") is not True:
                raise RuntimeError(f"complete discovery stage {stage} is not complete: {block!r}")
    else:
        if complete is not False:
            raise RuntimeError(f"expected incomplete discovery, got complete={complete}")
        if require_budget and budget_exhausted is not True:
            raise RuntimeError("budget-exhausted probe did not report budget_exhausted=true")
        if budget_exhausted and (not isinstance(cursor, str) or not cursor.strip()):
            raise RuntimeError("budget-exhausted discovery lacks a non-empty resume cursor")
        verification = discovery.get("verification") or {}
        if not isinstance(verification, dict) or verification.get("complete") is not False:
            raise RuntimeError(
                f"incomplete discovery claims verification complete: {verification!r}"
            )
        if int(verification.get("pairs_remaining") or 0) <= 0:
            raise RuntimeError(
                f"incomplete discovery reports no remaining pairs: {verification!r}"
            )
    sampling = duplication.get("sampling") or {}
    if isinstance(sampling, dict):
        if (
            expect_complete
            and duplication.get("mode") == "exhaustive"
            and sampling.get("exhaustive") is not True
        ):
            raise RuntimeError("complete exhaustive discovery must mark sampling.exhaustive true")
        if not expect_complete and sampling.get("exhaustive") is True:
            raise RuntimeError("incomplete discovery must never claim sampling.exhaustive true")
    return discovery


def duplication_artifact_manifest(duplication: dict) -> dict:
    manifest = duplication.get("artifact")
    if not isinstance(manifest, dict):
        raise RuntimeError("duplication report carries no artifact manifest")
    if manifest.get("format") != DUPLICATION_SCHEMA:
        raise RuntimeError(
            f"artifact manifest format is {manifest.get('format')!r}, not {DUPLICATION_SCHEMA}"
        )
    sha = manifest.get("sha256")
    if not isinstance(sha, str) or not SHA256_RE.fullmatch(sha.lower()):
        raise RuntimeError(f"artifact manifest sha256 is not 64 hex: {sha!r}")
    engine = manifest.get("engine") or {}
    if not isinstance(engine, dict) or engine.get("contract") != DUPLICATION_SCHEMA:
        raise RuntimeError(f"artifact manifest engine is not {DUPLICATION_SCHEMA}: {engine!r}")
    return manifest


def assert_duplication_artifact_document(
    artifact: dict,
    manifest: dict,
    *,
    expect_complete: bool = True,
) -> dict:
    """Assert the fetched `/6` artifact payload matches its manifest and discovery state."""
    if not isinstance(artifact, dict):
        raise RuntimeError("coding_jobs.artifacts returned no JSON object")
    if artifact.get("format") != DUPLICATION_SCHEMA:
        raise RuntimeError(
            f"artifact format is {artifact.get('format')!r}, not {DUPLICATION_SCHEMA}"
        )
    engine = artifact.get("engine") or {}
    if not isinstance(engine, dict) or engine.get("contract") != DUPLICATION_SCHEMA:
        raise RuntimeError(f"artifact engine contract is not {DUPLICATION_SCHEMA}: {engine!r}")
    if "discovery" in artifact:
        assert_discovery(artifact, expect_complete=expect_complete)
    if (
        expect_complete
        and manifest.get("complete") is True
        and artifact.get("complete") is not True
    ):
        raise RuntimeError("complete artifact manifest but artifact payload is not complete")
    clusters = artifact.get("clusters")
    if (
        isinstance(clusters, list)
        and isinstance(manifest.get("clusters"), int)
        and len(clusters) != manifest["clusters"]
    ):
        raise RuntimeError(
            f"artifact holds {len(clusters)} clusters, manifest says {manifest['clusters']}"
        )
    return artifact


def duplication_store_payload(
    job_id: str,
    *,
    title: str | None = None,
    project_id: str | None = None,
    card_id: str | None = None,
    artifact_kind: str = DUPLICATION_ARTIFACT_KIND,
) -> dict:
    """The one place the assumed process-level store action input is built.

    Align this action name/payload with the integrated documents store action; the live proof
    logic around it only depends on the returned document id/sha/bytes.
    """
    payload: dict = {
        "job_id": job_id,
        "kind": artifact_kind,
        "title": title or f"Code duplication report artifact {job_id}",
        "category": "evidence",
    }
    if project_id:
        payload["project_id"] = project_id
    if card_id:
        payload["card_id"] = card_id
    return payload


def store_result_fields(body) -> dict:
    out = _as_object(body) or {}
    if isinstance(out.get("output"), dict) and "document_id" not in out and "id" not in out:
        out = out["output"]
    document = out.get("document") if isinstance(out.get("document"), dict) else {}
    meta = out.get("meta") if isinstance(out.get("meta"), dict) else {}
    doc_meta = document.get("meta") if isinstance(document.get("meta"), dict) else {}
    doc_id = out.get("document_id") or out.get("id") or document.get("id")
    sha = (
        out.get("sha256")
        or out.get("content_hash")
        or document.get("content_hash")
        or meta.get("sha256")
        or doc_meta.get("sha256")
    )
    size = (
        out.get("bytes")
        if isinstance(out.get("bytes"), int)
        else out.get("size_bytes")
        if isinstance(out.get("size_bytes"), int)
        else document.get("size_bytes")
        if isinstance(document.get("size_bytes"), int)
        else meta.get("size_bytes")
    )
    if not doc_id:
        raise RuntimeError(f"artifact store returned no document id: {out}")
    if not sha:
        raise RuntimeError(f"artifact store returned no sha256: {out}")
    return {
        "document_id": str(doc_id),
        "sha256": str(sha).lower(),
        "bytes": int(size) if isinstance(size, int) else None,
        "raw": out,
    }


def _walk_dicts(value):
    if isinstance(value, dict):
        yield value
        for item in value.values():
            yield from _walk_dicts(item)
    elif isinstance(value, list):
        for item in value:
            yield from _walk_dicts(item)


def _deep_find(sources, keys: tuple[str, ...]):
    for source in sources:
        for mapping in _walk_dicts(source):
            for key in keys:
                if key in mapping:
                    return key, mapping[key]
    return None


def _all_scalars(sources):
    values = []

    def walk(value):
        if isinstance(value, dict):
            for item in value.values():
                walk(item)
        elif isinstance(value, list):
            for item in value:
                walk(item)
        else:
            values.append(value)

    for source in sources:
        walk(source)
    return values


def extract_discovery_fields(sources):
    """Find discovery completeness/budget/cursor in card meta or step outputs."""
    for source in sources:
        for mapping in _walk_dicts(source):
            if isinstance(mapping.get("discovery_complete"), bool):
                return {
                    "complete": mapping["discovery_complete"],
                    "budget_exhausted": bool(
                        mapping.get(
                            "discovery_budget_exhausted",
                            mapping.get("budget_exhausted", False),
                        )
                    ),
                    "cursor": mapping.get("discovery_cursor", mapping.get("cursor")),
                    "mode": mapping.get("mode") or mapping.get("duplication_mode"),
                }
            nested = _as_object(mapping.get("discovery"))
            if nested is not None and isinstance(nested.get("complete"), bool):
                return {
                    "complete": nested["complete"],
                    "budget_exhausted": bool(nested.get("budget_exhausted", False)),
                    "cursor": nested.get("cursor"),
                    "mode": nested.get("mode")
                    or mapping.get("mode")
                    or mapping.get("duplication_mode"),
                }
    return None


def duplication_complete_fixture() -> list[dict]:
    """A tiny Python tree with exact cross-file duplicates for a complete `/6` analyze."""
    common = (
        "def summarize(values):\n"
        "    total = 0\n"
        "    for value in values:\n"
        "        total += value\n"
        "    return total\n"
        "\n"
        "def label(name, count):\n"
        "    text = f'{name}: {count}'\n"
        "    return text\n"
    )
    return [
        {"path": "app/report.py", "text": common},
        {
            "path": "app/report_copy.py",
            "text": common.replace("summarize", "summarize_copy").replace("label", "label_copy"),
        },
    ]


def duplication_near_fixture() -> list[dict]:
    """A small near-duplicate corpus with several verification pairs for the budget probe."""

    def function(name: str, extra: str) -> str:
        return (
            f"def {name}(values):\n"
            "    total = 0\n"
            "    for value in values:\n"
            "        if value > 0:\n"
            "            total += value\n"
            "        else:\n"
            "            total -= value\n"
            f"{extra}"
            "    return total\n"
        )

    return [
        {
            "path": "app/alpha.py",
            "text": function("alpha", "")
            + "\n"
            + function("gamma", "    total = max(total, 0)\n"),
        },
        {
            "path": "app/beta.py",
            "text": function("beta", "    total = min(total, 1000)\n")
            + "\n"
            + function("delta", "    total = abs(total)\n"),
        },
    ]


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


def check_rollout_evidence(doc: dict) -> int:
    """Assert the committed/local CODDUP6.ROLLOUT evidence (no live transport)."""
    errors: list[str] = []
    if doc.get("unit") != "conveyor#3061" or doc.get("verify") != "CODDUP6.ROLLOUT":
        errors.append("evidence does not name conveyor#3061 CODDUP6.ROLLOUT")
    if doc.get("passed") is not True:
        errors.append("evidence did not record a passing duplication rollout")
    job_id = str(doc.get("coding_job_id") or "")
    if len(job_id) != 36 or job_id.count("-") != 4:
        errors.append(f"coding_job_id {job_id!r} is not a coding job id")
    doc_id = str(doc.get("artifact_document_id") or "")
    if not doc_id:
        errors.append("evidence lacks artifact_document_id")
    sha = str(doc.get("artifact_sha256") or "").lower()
    if not SHA256_RE.fullmatch(sha):
        errors.append(f"artifact_sha256 {sha!r} is not 64 hex")
    if str(doc.get("artifact_content_hash") or "").lower() != sha:
        errors.append("artifact_document content_hash differs from artifact_sha256")
    engine = doc.get("engine") or {}
    if not isinstance(engine, dict) or engine.get("contract") != DUPLICATION_SCHEMA:
        errors.append(f"engine contract is not {DUPLICATION_SCHEMA}: {engine}")
    discovery = doc.get("discovery")
    if not isinstance(discovery, dict) or not isinstance(discovery.get("complete"), bool):
        errors.append("evidence lacks discovery completeness")
    else:
        meta_discovery = doc.get("meta_discovery")
        if not isinstance(meta_discovery, dict):
            errors.append("evidence lacks recorded meta discovery disclosure")
        elif meta_discovery.get("complete") != discovery.get("complete"):
            errors.append("meta discovery completeness differs from the coding job result")
        elif (
            discovery.get("complete") is False
            and discovery.get("budget_exhausted") is True
            and (
                meta_discovery.get("budget_exhausted") is not True
                or not str(meta_discovery.get("cursor") or "").strip()
            )
        ):
            errors.append(
                "budget-exhausted discovery is not disclosed with cursor in card meta"
            )
    provenance = doc.get("provenance")
    if not isinstance(provenance, dict):
        errors.append("evidence lacks provenance")
    else:
        resolved = provenance.get("resolved_commit")
        if resolved is not None and (
            not isinstance(resolved, str) or not GIT_SHA_RE.fullmatch(resolved)
        ):
            errors.append(f"resolved_commit {resolved!r} is not a commit SHA")
        if resolved is None and provenance.get("commit_provenance") != "client_head":
            errors.append("null resolved_commit without commit_provenance client_head")
    if errors:
        for error in errors:
            print(f"FAIL: CODDUP6.ROLLOUT {error}", file=sys.stderr)
        return 1
    print(
        f"ok: CODDUP6.ROLLOUT card evidence records job {job_id}, artifact document {doc_id} "
        f"sha256 {sha}, engine {DUPLICATION_SCHEMA}, discovery complete={discovery.get('complete')}"
    )
    return 0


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
    if isinstance(doc, dict) and doc.get("verify") == "CODDUP6.ROLLOUT":
        return check_rollout_evidence(doc)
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
    # Optional until the live evidence is refreshed: assert the duplication path when present,
    # and assert the bounded jobs_list page/query when recorded.
    if "jobs_list_page_bytes" in doc:
        size = doc.get("jobs_list_page_bytes")
        if not isinstance(size, int) or not 0 < size < BROKER_MAX_RESPONSE_BYTES:
            errors.append(f"jobs_list_page_bytes {size!r} is not under the 1 MiB broker cap")
    if "jobs_list_query" in doc:
        query = doc.get("jobs_list_query")
        if not isinstance(query, dict) or not query.get("kind") or not query.get("status"):
            errors.append(f"jobs_list_query is not filtered: {query!r}")
        elif not isinstance(query.get("limit"), int) or not 1 <= query["limit"] <= 200:
            errors.append(f"jobs_list_query limit is not bounded: {query!r}")
    duplication = doc.get("duplication")
    if duplication is not None:
        if not isinstance(duplication, dict):
            errors.append("duplication evidence is not an object")
        else:
            try:
                assert_duplication_engine(duplication, mode="exhaustive")
                assert_discovery(duplication, expect_complete=True)
                artifact = duplication.get("artifact") or {}
                manifest_sha = str(artifact.get("sha256") or "").lower()
                if not SHA256_RE.fullmatch(manifest_sha):
                    errors.append(f"duplication artifact sha256 {manifest_sha!r} is not 64 hex")
                if str(artifact.get("document_sha256") or "").lower() != manifest_sha:
                    errors.append("duplication stored document sha differs from artifact sha")
                if not artifact.get("document_id"):
                    errors.append("duplication evidence lacks stored artifact document_id")
                budget = duplication.get("budget_incomplete") or {}
                assert_discovery(
                    {
                        "mode": budget.get("mode") or "exhaustive",
                        "discovery": budget.get("discovery") or {},
                        "sampling": budget.get("sampling"),
                    },
                    expect_complete=False,
                    require_budget=True,
                )
            except RuntimeError as error:
                errors.append(f"duplication evidence invalid: {error}")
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

    def wait_run(self, run_id: str, timeout: int) -> dict:
        deadline = time.monotonic() + timeout
        while True:
            detail = self.unwrap(self.ok("runs.get", {"id": run_id}))
            run = detail.get("run") if isinstance(detail, dict) else None
            status = run.get("status") if isinstance(run, dict) else None
            if status in RUN_TERMINAL:
                if status != "succeeded":
                    failures = [
                        f"step {step.get('position')}: {step.get('error')}"
                        for step in (detail.get("steps") or [])
                        if isinstance(step, dict) and step.get("error")
                    ]
                    raise RuntimeError(
                        f"duplication card run {run_id} ended {status}: "
                        f"{failures[:4] or json.dumps(run)[:500]}"
                    )
                return detail
            if time.monotonic() >= deadline:
                raise RuntimeError(f"duplication card run {run_id} did not finish in {timeout}s")
            time.sleep(5)

    def deliver_bounded_jobs_list(self, job_id: str) -> dict:
        """Walk the coding summary projection in bounded, filtered pages (never >1 MiB)."""
        page, _row, largest = find_job_in_list_pages(
            lambda payload: self.unwrap(self.tool("jobs_list", "jobs_list", payload)[0]),
            job_id,
        )
        self.evidence["jobs_list_page_bytes"] = largest
        self.evidence["jobs_list_query"] = jobs_list_request()
        return page

    def resolve_project(self, project_key: str):
        programmes = self.ok("programmes.list", {"limit": 50}).get("items", [])
        active = [p for p in programmes if p.get("status") == "active"]
        if not active:
            raise RuntimeError("no active programme in this tenant")
        programme_id = active[0]["id"]
        matrix = self.ok("programmes.stream_matrix", {"programme_id": programme_id})
        project = None
        for cell in matrix.get("cells", []):
            for candidate in cell.get("projects", []):
                if candidate.get("key") == project_key:
                    project = dict(
                        candidate, stream_id=cell["stream_id"], tranche_id=cell["tranche_id"]
                    )
        for candidate in matrix.get("unassigned", []):
            if candidate.get("key") == project_key:
                project = dict(candidate, stream_id=None, tranche_id=None)
        if project is None:
            raise RuntimeError(f"project {project_key!r} not found in programme {programme_id}")
        detail = self.ok("projects.get", {"id": project["id"]})
        proj = detail.get("project", detail)
        boards = detail.get("boards", [])
        if not boards:
            raise RuntimeError(f"project {project_key} has no board")
        if proj.get("status") != "active":
            raise RuntimeError(f"project {project_key} is {proj.get('status')}, not active")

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
        return project, proj, boards, current_tranche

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
        project, proj, boards, current_tranche = self.resolve_project(args.project_key)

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

        # 1b. Round-4/6 capabilities document: every toolchain profile is advertised, and the
        # analyze duplication contract is exposed (runner_capabilities.analyze_blocks plus
        # analyze_exhaustive, the coding.duplication/6 artifact schema (and legacy /5), the
        # duplication modes and the block thresholds). This runs after the run exists because
        # the broker's `tools.call` needs a run whose capability agent carries the coding binding.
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
        for flag in ("analyze_options", "analyze_blocks", "analyze_exhaustive"):
            if runner.get(flag) is not True:
                raise RuntimeError(
                    f"coding capabilities omit runner_capabilities.{flag}: {caps_text[:400]}"
                )
        schemas = caps.get("schemas") or []
        for schema in ("coding.duplication/5", DUPLICATION_SCHEMA):
            if schema not in schemas:
                raise RuntimeError(f"coding capabilities omit schema {schema}")
        modes = caps.get("duplication_modes") or []
        for mode in ("bounded", "exhaustive"):
            if mode not in modes:
                raise RuntimeError(
                    f"coding capabilities omit duplication mode {mode!r}: {modes}"
                )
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
            "analyze_exhaustive": True,
            "duplication_modes": list(modes),
            "schemas": ["coding.duplication/5", DUPLICATION_SCHEMA],
        }

        # 1c. Duplication /6 live path: a real exhaustive analyze with a full artifact fetched
        # through coding_jobs.artifacts and stored by the process-level verified-artifact
        # action, then a tight-budget exhaustive analyze proving incomplete disclosure.
        duplication_job = self.create_job(
            "duplication_exhaustive",
            {
                "kind": "analyze",
                "input": {
                    "profile": "python",
                    "source": {"kind": "inline", "files": duplication_complete_fixture()},
                    "analyze": {
                        "families": ["duplication"],
                        "scope": {
                            "path_prefix": "app",
                            "include": ["**/*.py"],
                            "languages": ["python"],
                        },
                        "duplication": {
                            "mode": "exhaustive",
                            "config": "off",
                            "granularity": "both",
                            "report": "artifact",
                            "kinds": ["exact", "normalized", "near"],
                            "min_tokens": 5,
                        },
                    },
                },
                "idempotency_key": f"broker-proof-{self.run_token}-duplication-exhaustive",
            },
            args.job_timeout,
        )
        duplication_job_id = duplication_job.get("id") or self.evidence["jobs"][-1]["id"]
        dup_report = duplication_family(duplication_job)
        dup_engine = assert_duplication_engine(dup_report, mode="exhaustive")
        dup_provenance = assert_provenance(duplication_job)
        dup_discovery = assert_discovery(dup_report, expect_complete=True)
        manifest = duplication_artifact_manifest(dup_report)
        manifest_sha = manifest["sha256"].lower()

        fetch_payload = {"id": duplication_job_id, "kind": DUPLICATION_ARTIFACT_KIND}
        artifact = self.unwrap(
            self.tool("duplication_artifact_fetch", "jobs_artifacts", fetch_payload)[0]
        )
        assert_duplication_artifact_document(artifact, manifest, expect_complete=True)
        self.record(
            "duplication_artifact_fetch",
            "tools.call coding.jobs_artifacts",
            fetch_payload,
            {
                "format": artifact.get("format"),
                "clusters_total": artifact.get("clusters_total"),
                "sha256": manifest_sha,
                "uncompressed_bytes": manifest.get("uncompressed_bytes"),
            },
        )

        store_action = (
            args.duplication_store_action
            or os.environ.get("DUPLICATION_STORE_ACTION")
            or DUPLICATION_STORE_ACTION
        )
        stored_body = self.ok(
            store_action,
            duplication_store_payload(
                duplication_job_id,
                project_id=project["id"],
                card_id=card_id,
            ),
        )
        stored = store_result_fields(stored_body)
        if stored["sha256"] != manifest_sha:
            raise RuntimeError(
                f"artifact store returned sha256 {stored['sha256']}, manifest is {manifest_sha}"
            )
        downloaded = self.unwrap(
            self.ok("documents.download", {"id": stored["document_id"]})
        )
        stored_bytes = base64.b64decode(downloaded.get("content_base64") or "")
        stored_sha = hashlib.sha256(stored_bytes).hexdigest()
        if stored_sha != manifest_sha:
            raise RuntimeError(
                f"stored artifact document {stored['document_id']} bytes hash {stored_sha}, "
                f"manifest is {manifest_sha}"
            )
        if str(downloaded.get("content_hash") or "").lower() != manifest_sha:
            raise RuntimeError(
                f"stored artifact document content_hash {downloaded.get('content_hash')!r} "
                f"does not equal manifest {manifest_sha}"
            )
        if downloaded.get("content_type") != "application/json":
            raise RuntimeError(
                f"stored artifact content_type is {downloaded.get('content_type')!r}, "
                "not application/json"
            )
        expected_bytes = manifest.get("uncompressed_bytes")
        if isinstance(expected_bytes, int) and len(stored_bytes) != expected_bytes:
            raise RuntimeError(
                f"stored artifact has {len(stored_bytes)} bytes, manifest says {expected_bytes}"
            )
        self.record(
            "duplication_artifact_store",
            store_action,
            {"job_id": duplication_job_id, "kind": DUPLICATION_ARTIFACT_KIND},
            {
                "document_id": stored["document_id"],
                "sha256": stored["sha256"],
                "bytes": len(stored_bytes),
                "content_type": downloaded.get("content_type"),
            },
        )

        budget_job = self.create_job(
            "duplication_budget_incomplete",
            {
                "kind": "analyze",
                "input": {
                    "profile": "python",
                    "source": {"kind": "inline", "files": duplication_near_fixture()},
                    "analyze": {
                        "families": ["duplication"],
                        "scope": {
                            "path_prefix": "app",
                            "include": ["**/*.py"],
                            "languages": ["python"],
                        },
                        "duplication": {
                            "mode": "exhaustive",
                            "config": "off",
                            "granularity": "symbol",
                            "report": "inline",
                            "kinds": ["near"],
                            "min_tokens": 5,
                            "min_similarity_bp": 3000,
                            "budget": {"max_pairs_verified": 1},
                        },
                    },
                },
                "idempotency_key": f"broker-proof-{self.run_token}-duplication-budget",
            },
            args.job_timeout,
        )
        budget_job_id = budget_job.get("id") or self.evidence["jobs"][-1]["id"]
        budget_report = duplication_family(budget_job)
        assert_duplication_engine(budget_report, mode="exhaustive")
        assert_provenance(budget_job)
        budget_discovery = assert_discovery(
            budget_report, expect_complete=False, require_budget=True
        )
        budget_cursor = budget_discovery.get("cursor")
        self.record(
            "duplication_budget_incomplete",
            "jobs_create analyze (exhaustive budget)",
            {"job_id": budget_job_id, "max_pairs_verified": 1},
            {
                "mode": budget_report.get("mode"),
                "discovery": {
                    "complete": budget_discovery.get("complete"),
                    "budget_exhausted": budget_discovery.get("budget_exhausted"),
                    "cursor": budget_cursor,
                },
                "sampling": budget_report.get("sampling"),
            },
        )
        self.evidence["duplication"] = {
            "engine": dup_engine,
            "mode": dup_report.get("mode"),
            "discovery": dup_discovery,
            "sampling": dup_report.get("sampling"),
            "provenance": dup_provenance,
            "artifact": {
                "job_id": duplication_job_id,
                "format": manifest.get("format"),
                "sha256": manifest_sha,
                "clusters": manifest.get("clusters"),
                "locations": manifest.get("locations"),
                "uncompressed_bytes": manifest.get("uncompressed_bytes"),
                "document_id": stored["document_id"],
                "document_sha256": stored["sha256"],
                "document_content_type": downloaded.get("content_type"),
            },
            "budget_incomplete": {
                "job_id": budget_job_id,
                "mode": budget_report.get("mode"),
                "discovery": budget_discovery,
                "cursor": budget_cursor,
                "sampling": budget_report.get("sampling"),
            },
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
        self.record(
            "workspace_checkpoint", "tools.call coding.workspace_checkpoint", {}, checkpoint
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
        # (oldest first), so walk the summary projection with a bounded, filtered query; every
        # single broker response must stay under the 1 MiB cap.
        jobs_page = self.deliver_bounded_jobs_list(deliver["id"])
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
                    "analyze",
                ],
                "no_command_job": True,
                "finished_at": datetime.now(UTC).isoformat(),
                "passed": True,
            }
        )

    # ── duplication rollout (CODDUP6.ROLLOUT) ─────────────────────────────────────────────
    def _duplication_card_meta(self) -> dict:
        args = self.args
        repo_url = args.duplication_repo_url or f"https://github.com/{args.target_repo}"
        ref = args.duplication_ref or args.target_ref
        scope_raw = args.duplication_scope or '{"include": ["**/*.rs"], "languages": ["rust"]}'
        scope = json.loads(scope_raw)
        if not isinstance(scope, dict):
            raise RuntimeError("--duplication-scope must be a JSON object")
        return {
            "source": {"kind": "git", "url": repo_url, "ref": ref},
            "scope": scope,
        }

    def run_duplication_rollout(self):
        """CODDUP6.ROLLOUT — assert a live code_duplication_analysis card's stored evidence."""
        args = self.args
        self.evidence.update(
            {
                "unit": "conveyor#3061",
                "verify": "CODDUP6.ROLLOUT",
                "tenant": self.tenant,
                "started_at": datetime.now(UTC).isoformat(),
                "steps": [],
                "tool_calls": [],
            }
        )
        self.steps = self.evidence["steps"]
        process_key = args.duplication_process_key or "code_duplication_analysis.DOING"
        if args.duplication_run_id or args.duplication_card_id:
            card_id = args.duplication_card_id
            run_id = args.duplication_run_id
            if not run_id and card_id:
                listed = self.unwrap(
                    self.ok("runs.list", {"card_id": card_id, "page": {"limit": 5}})
                )
                items = listed.get("items", []) if isinstance(listed, dict) else listed
                if not items:
                    raise RuntimeError(f"card {card_id} has no process run")
                run_id = items[0]["id"]
            detail = self.wait_run(run_id, args.rollout_timeout)
            run = detail.get("run") or {}
            card_id = card_id or run.get("card_id")
            if not card_id:
                raise RuntimeError(f"run {run_id} names no card")
            self.run_id = run_id
            self.evidence["reused_run"] = True
        else:
            project, _proj, boards, _tranche = self.resolve_project(args.project_key)
            board = self.ok("boards.get", {"id": boards[0]["id"]})
            lists = [entry["list"] for entry in board.get("lists", [])]
            # The DOING process finishes with cards.move -> waiting, which the project-type matrix
            # permits from the active lane (not from intake); create the card in active.
            landing = next((lst for lst in lists if lst.get("kind") == "active"), None)
            if landing is None:
                landing = next(
                    (lst for lst in lists if lst.get("kind") == "intake"), None
                ) or lists[0]
            meta = self._duplication_card_meta()
            card = self.unwrap(
                self.ok(
                    "cards.create",
                    {
                        "board_id": boards[0]["id"],
                        "list_id": landing["id"],
                        "name": f"duplication rollout {self.run_token}",
                        "description": "conveyor#3061 CODDUP6.ROLLOUT live duplication card",
                        "card_type_code": "code_duplication_analysis",
                        "meta": meta,
                    },
                )
            )
            card_id = card["id"]
            budget = args.duplication_cost_budget_usd
            if not isinstance(budget, (int, float)) or not 0 < budget < 1_000_000_000:
                raise RuntimeError(
                    "--duplication-cost-budget-usd must be a finite positive number: "
                    f"{budget!r}"
                )
            run_inputs = {"limits": {"cost_budget_usd": budget}}
            started = self.unwrap(
                self.ok(
                    "process_runs.start",
                    {
                        "card_id": card_id,
                        "process_key": process_key,
                        "inputs": run_inputs,
                    },
                )
            )
            run_id = started["id"]
            self.run_id = run_id
            self.evidence.update(
                {
                    "project": {"id": project["id"], "key": project.get("key")},
                    "card_meta": meta,
                    "run_inputs": run_inputs,
                }
            )
            self.record(
                "card_run_create",
                "process_runs.start",
                {
                    "card_id": card_id,
                    "process_key": process_key,
                    "inputs": run_inputs,
                },
                started,
            )
            detail = self.wait_run(run_id, args.rollout_timeout)

        run = detail.get("run") or {}
        if run.get("status") != "succeeded":
            raise RuntimeError(f"duplication card run {run_id} is {run.get('status')!r}")
        self.evidence.update({"run_id": run_id, "card_id": card_id, "process_key": process_key})

        tenant_sql = f"(SELECT id FROM tenant WHERE slug = '{self.tenant}')"
        job_id = self.db_scalar(
            "SELECT COALESCE(external_ref, '') FROM run "
            f"WHERE tenant_id = {tenant_sql} AND id = '{run_id}'"
        )
        if not job_id or len(job_id) != 36 or job_id.count("-") != 4:
            raise RuntimeError(
                f"duplication card run {run_id} recorded no coding job id in run.external_ref: "
                f"{job_id!r}"
            )
        # The operator path calls internal actions only; coding_jobs.get is external. The run's
        # step 2 already polled the job and recorded its terminal document in the step output.
        job = None
        for step in detail.get("steps") or []:
            if (
                isinstance(step, dict)
                and step.get("position") == 2
                and step.get("action") == "coding_jobs.get"
            ):
                job = step.get("output")
                break
        if not isinstance(job, dict) or job.get("id") != job_id:
            raise RuntimeError(
                f"duplication card run {run_id} carried no step-2 coding job document for {job_id}"
            )
        if job.get("status") != "succeeded":
            raise RuntimeError(
                f"duplication coding job {job_id} is not succeeded: {json.dumps(job)[:400]}"
            )
        dup_report = duplication_family(job)
        engine = assert_duplication_engine(dup_report, mode="exhaustive")
        provenance = assert_provenance(job)
        result_discovery = dup_report.get("discovery") or {}
        result_complete = result_discovery.get("complete") is True
        result_budget = result_discovery.get("budget_exhausted") is True
        assert_discovery(
            dup_report,
            expect_complete=result_complete,
            require_budget=result_budget,
        )
        manifest = duplication_artifact_manifest(dup_report)
        manifest_sha = manifest["sha256"].lower()

        page = self.unwrap(
            self.ok("documents.list", {"card_id": card_id, "page": {"limit": 200}})
        )
        card_docs = page.get("items", []) if isinstance(page, dict) else page
        if not isinstance(card_docs, list) or not card_docs:
            raise RuntimeError(f"duplication card {card_id} has no stored evidence documents")

        def match_artifact(docs):
            return next(
                (
                    doc
                    for doc in docs
                    if isinstance(doc, dict)
                    and str(doc.get("content_hash") or "").lower() == manifest_sha
                ),
                None,
            )

        artifact_doc = match_artifact(card_docs)
        project_id = run.get("project_id")
        if artifact_doc is None and project_id:
            project_page = self.unwrap(
                self.ok("documents.list", {"project_id": project_id, "page": {"limit": 200}})
            )
            project_docs = (
                project_page.get("items", [])
                if isinstance(project_page, dict)
                else project_page
            )
            if isinstance(project_docs, list):
                seen_ids = {doc.get("id") for doc in card_docs if isinstance(doc, dict)}
                card_docs.extend(
                    doc
                    for doc in project_docs
                    if isinstance(doc, dict) and doc.get("id") not in seen_ids
                )
                artifact_doc = match_artifact(card_docs)
        if artifact_doc is None:
            listed = [
                (doc.get("id"), doc.get("content_hash"))
                for doc in card_docs
                if isinstance(doc, dict)
            ]
            raise RuntimeError(
                f"duplication card {card_id} has no stored artifact document whose content_hash "
                f"equals the manifest sha {manifest_sha}: {listed}"
            )
        download = self.unwrap(self.ok("documents.download", {"id": artifact_doc["id"]}))
        stored_bytes = base64.b64decode(download.get("content_base64") or "")
        stored_sha = hashlib.sha256(stored_bytes).hexdigest()
        if stored_sha != manifest_sha:
            raise RuntimeError(
                f"stored artifact document {artifact_doc['id']} bytes hash {stored_sha}, "
                f"manifest is {manifest_sha}"
            )
        if download.get("content_type") != "application/json":
            raise RuntimeError(
                f"stored artifact document content_type is {download.get('content_type')!r}, "
                "not application/json"
            )
        expected_bytes = manifest.get("uncompressed_bytes")
        if isinstance(expected_bytes, int) and len(stored_bytes) != expected_bytes:
            raise RuntimeError(
                f"stored artifact document has {len(stored_bytes)} bytes, "
                f"manifest says {expected_bytes}"
            )

        meta_sources = [
            doc.get("meta")
            for doc in card_docs
            if isinstance(doc, dict) and isinstance(doc.get("meta"), dict)
        ]
        meta_text = json.dumps(meta_sources)
        for token in (DUPLICATION_SCHEMA, DUPLICATION_ENGINE_NAME, DUPLICATION_ENGINE_VERSION):
            if token not in meta_text:
                raise RuntimeError(
                    f"duplication card {card_id} evidence meta lacks {token!r}: "
                    f"{meta_text[:600]}"
                )
        scalars = [str(value) for value in _all_scalars(meta_sources)]
        if job_id not in scalars:
            raise RuntimeError(
                f"duplication card {card_id} evidence meta records no coding job id {job_id}"
            )
        if str(artifact_doc["id"]) not in scalars:
            raise RuntimeError(
                f"duplication card {card_id} evidence meta records no stored artifact document "
                f"id {artifact_doc['id']}"
            )
        if manifest_sha not in scalars:
            raise RuntimeError(
                f"duplication card {card_id} evidence meta records no artifact sha {manifest_sha}"
            )

        resolved = _deep_find(meta_sources, ("resolved_commit",))
        if resolved is None:
            raise RuntimeError(
                f"duplication card {card_id} evidence meta records no resolved_commit field"
            )
        resolved_meta = resolved[1]
        commit_source = _deep_find(meta_sources, ("commit_provenance",))
        if resolved_meta in (None, "", "null"):
            if commit_source is None or commit_source[1] != "client_head":
                raise RuntimeError(
                    "evidence meta resolved_commit is absent but commit_provenance is not "
                    f"client_head: {commit_source}"
                )
        else:
            if not isinstance(resolved_meta, str) or not GIT_SHA_RE.fullmatch(resolved_meta):
                raise RuntimeError(
                    f"evidence meta recorded resolved_commit {resolved_meta!r}, not a commit SHA"
                )
            expected_commit = provenance.get("resolved_commit")
            if expected_commit and resolved_meta != expected_commit:
                raise RuntimeError(
                    f"evidence meta resolved_commit {resolved_meta} differs from job result "
                    f"provenance {expected_commit}"
                )

        meta_discovery = extract_discovery_fields(meta_sources)
        if meta_discovery is None:
            raise RuntimeError(
                f"duplication card {card_id} evidence meta records no discovery completeness"
            )
        if meta_discovery["complete"] != result_complete:
            raise RuntimeError(
                f"evidence meta discovery.complete={meta_discovery['complete']} differs from "
                f"the coding job result discovery.complete={result_complete}"
            )
        if result_budget:
            if meta_discovery["budget_exhausted"] is not True:
                raise RuntimeError(
                    "budget-exhausted result is not disclosed as budget_exhausted in card meta"
                )
            if not isinstance(meta_discovery.get("cursor"), str) or not meta_discovery[
                "cursor"
            ].strip():
                raise RuntimeError("budget-exhausted card meta records no resume cursor")
            sampling = _deep_find(meta_sources, ("exhaustive",))
            if sampling is not None and sampling[1] is True:
                raise RuntimeError(
                    "budget-incomplete card meta claims exhaustive=true"
                )

        self.evidence.update(
            {
                "coding_job_id": job_id,
                "engine": engine,
                "mode": dup_report.get("mode"),
                "discovery": result_discovery,
                "meta_discovery": meta_discovery,
                "provenance": provenance,
                "artifact_document_id": str(artifact_doc["id"]),
                "artifact_sha256": manifest_sha,
                "artifact_content_hash": artifact_doc.get("content_hash"),
                "artifact_uncompressed_bytes": manifest.get("uncompressed_bytes"),
                "documents": [
                    {
                        "id": doc.get("id"),
                        "kind": doc.get("kind"),
                        "title": doc.get("title"),
                        "content_hash": doc.get("content_hash"),
                        "category": doc.get("category"),
                        "content_type": doc.get("content_type"),
                    }
                    for doc in card_docs
                    if isinstance(doc, dict)
                ],
                "run_steps": [
                    {
                        "position": step.get("position"),
                        "action": step.get("action"),
                        "status": step.get("status"),
                    }
                    for step in detail.get("steps") or []
                    if isinstance(step, dict)
                ],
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
        default=None,
        help="evidence JSON path (default docs/evidence/coding-live-proof.json, or "
        "docs/evidence/duplication-rollout.json with --duplication-rollout)",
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
        "--duplication-store-action",
        default=os.environ.get("DUPLICATION_STORE_ACTION") or None,
        help="process-level verified artifact store action (default documents.store_artifact)",
    )
    parser.add_argument("--duplication-rollout", action="store_true")
    parser.add_argument("--duplication-run-id", default=os.environ.get("DUPLICATION_RUN_ID"))
    parser.add_argument("--duplication-card-id", default=os.environ.get("DUPLICATION_CARD_ID"))
    parser.add_argument(
        "--duplication-process-key", default=os.environ.get("DUPLICATION_PROCESS_KEY")
    )
    parser.add_argument("--duplication-repo-url", default=os.environ.get("DUPLICATION_REPO_URL"))
    parser.add_argument("--duplication-ref", default=os.environ.get("DUPLICATION_REF"))
    parser.add_argument("--duplication-scope", default=os.environ.get("DUPLICATION_SCOPE_JSON"))
    parser.add_argument(
        "--duplication-cost-budget-usd",
        type=float,
        default=float(os.environ.get("DUPLICATION_COST_BUDGET_USD", "1.0")),
        help="spend ceiling declared on the live duplication card run (default 1.0 USD)",
    )
    parser.add_argument("--rollout-timeout", type=int, default=1800)
    parser.add_argument(
        "--check-evidence",
        action="store_true",
        help="assert the committed evidence record (no live transport); the PR-head proof",
    )
    args = parser.parse_args()
    if args.evidence is None:
        if args.duplication_rollout:
            args.evidence = os.environ.get(
                "DUPLICATION_EVIDENCE_FILE", "docs/evidence/duplication-rollout.json"
            )
        else:
            args.evidence = os.environ.get(
                "EVIDENCE_FILE", "docs/evidence/coding-live-proof.json"
            )

    if args.check_evidence:
        return check_evidence(Path(args.evidence))

    proof = Proof(args)
    try:
        if args.duplication_rollout:
            proof.run_duplication_rollout()
        else:
            proof.run()
    except Exception as error:
        proof.evidence["passed"] = False
        proof.evidence["error"] = str(error)
        proof.write()
        print(f"FAILED: {error}", file=sys.stderr)
        return 1
    proof.write()
    if args.duplication_rollout:
        print(f"PASS: CODDUP6.ROLLOUT evidence written to {args.evidence}")
        print(
            "ok: CODDUP6.ROLLOUT the code_duplication_analysis card recorded its coding job id, "
            "verified artifact document sha, engine coding.duplication/6, provenance and "
            "discovery completeness"
        )
    else:
        print(f"PASS: LIVE.2 evidence written to {args.evidence}")
        print("ok: CONV.COD.5 the #2785 live wiring and no-bash broker proof harness passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
