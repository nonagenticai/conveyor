#!/usr/bin/env python3
"""merge_proven.py — is a merged SHA proven by a green merge-queue run at that exact SHA?

Push-main gating (#2684): when the merge queue proved the merged tree, a push to `main` skips
the gate jobs it already ran (`checks-fast`, `checks-lint`, `policy`, `design-pack`, `design-precheck`,
`secret-scan`, `no-private-refs`) and only builds/publishes. This helper is the fail-closed
lookup behind `classify`'s `merge_proven` output: it prints `true` ONLY when every classic
required context on `main` is green at `--sha` in the `merge_group` runs at that head SHA:

  * the queue aggregate run and green: `checks` success, `policy`, `secret-scan`,
    `no-private-refs`, `checks-fast` success; `image` and `service-image` success or skipped
    (the merge queue skips both at job level by design, #2674/#2844 — a red, cancelled or
    missing job is NOT proven); `design-pack` / `design-precheck` success or skipped;
  * `checks-merge` success and every planned `checks-shard` job success (or all skipped on the
    generated-only queue path); the planned set comes from the single
    `shard-plan (full)` marker job — a missing/unknown marker, a missing planned shard, an
    extra/unplanned shard or a red planned shard is not proven (#2805, #1893 eight shards);
  * `checks-fast` and `checks-lint` (clippy, the served-spec lock) success (or skipped only on
    the generated-only path);
  * the sibling `web` and `walk` merge_group runs at the same head SHA: both run conclusions
    success and their `web-gate` and `walk-gate` jobs success (required contexts that never
    live in the `ci` run; the #2794 hole measured 2026-12-16).

The live required set is the classic branch protection on `main` (nine contexts, measured
2026-12-14; ruleset 27178695 contributes only the merge queue).

Anything absent, red, at another SHA, or unreadable prints `false`. Exit 0 for both answers;
exit 2 only for an unreadable run (the caller treats that as false).

    python3 scripts/ci/merge_proven.py --repo owner/name --sha <sha>
    python3 scripts/ci/merge_proven.py --repo owner/name --sha <sha> \\
        --run-json ci.json --web-run-json web.json --walk-run-json walk.json
    python3 scripts/ci/merge_proven.py --self-test
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from conveyor_ci import verdict

# The canonical live required set (classic protection on `main`, measured 2026-12-14):
# no-private-refs, image, secret-scan, service-image, walk-gate, web-gate, design-pack,
# checks-fast and checks. `image`, `service-image`, `secret-scan`, `no-private-refs`,
# `design-pack`, `checks-fast` and `checks` run inside the `ci` workflow; `web-gate` and
# `walk-gate` are separate sibling workflows (`web.yml`, `walk.yml`).
REQUIRED_CONTEXTS = (
    "no-private-refs",
    "image",
    "secret-scan",
    "service-image",
    "walk-gate",
    "web-gate",
    "design-pack",
    "checks-fast",
    "checks",
)
ALWAYS_SUCCESS = (
    "policy",
    "secret-scan",
    "no-private-refs",
    "checks-fast",
    "checks-lint",
    "checks-build",
    "checks-doc",
    "checks-merge",
)
# The merge queue skips both jobs at job level by design (#2674): their proof is the PR build
# and the push-main build, never a queue re-run. `success` stays accepted if the queue ever
# runs them; `failure`, `cancelled` or a missing job is unproven (#2844).
DESIGNED_SKIP = ("image", "service-image")
PATH_GATED = ("design-pack", "design-precheck")
# Required context -> the workflow display name that reports it (`name:` in web.yml / walk.yml).
SIBLING_CONTEXTS = {"web-gate": "web", "walk-gate": "walk"}


def _job(jobs: list[dict], name: str) -> dict | None:
    return next((j for j in jobs if str(j.get("name", "")).strip() == name), None)


def evaluate_sibling_run(
    context: str, run_record: dict | None, sha: str
) -> list[str]:
    """Reasons the sibling required context is not proven by its merge_group run at `sha`."""
    workflow = SIBLING_CONTEXTS[context]
    if run_record is None:
        return [f"no merge_group {workflow} run at {sha or '?'}: {context} not proven"]
    reasons: list[str] = []
    head = run_record.get("head_sha") or ""
    if head != sha:
        reasons.append(
            f"merge_group {workflow} run for {context} is at {head or '?'}, not {sha or '?'}"
        )
    if run_record.get("conclusion") != "success":
        reasons.append(
            f"merge_group {workflow} run for {context} conclusion is "
            f"{run_record.get('conclusion')!r}, not 'success'"
        )
    job = _job(run_record.get("jobs") or [], context)
    if job is None:
        reasons.append(f"no {context} job in the merge_group {workflow} run")
    elif job.get("conclusion") != "success":
        reasons.append(
            f"{context} finished {job.get('conclusion')!r} in the merge_group {workflow} run"
        )
    return reasons


def evaluate_proof(
    run_record: dict | None,
    sha: str,
    sibling_runs: dict[str, dict | None] | None = None,
) -> tuple[bool, list[str]]:
    """(proven, reasons). Pure: no network, no clock. Any missing/red input -> false."""
    if not sha:
        return False, ["no SHA given"]
    if run_record is None:
        return False, [f"no merge_group ci run at {sha}"]
    reasons: list[str] = []
    head = run_record.get("head_sha") or ""
    if head != sha:
        reasons.append(f"merge_group run is at {head or '?'}, not {sha}")
    if run_record.get("conclusion") != "success":
        reasons.append(
            f"merge_group run conclusion is {run_record.get('conclusion')!r}, not 'success'"
        )
    jobs = run_record.get("jobs") or []
    shards = verdict.select_shards(jobs)
    _, queue_reasons = verdict._evaluate_merge_queue(run_record, sha)
    reasons.extend(queue_reasons)
    if not shards:
        reasons.append("no checks-shard job in the merge_group run")
    generated_only = bool(shards) and all(s["conclusion"] == "skipped" for s in shards)

    checks = _job(jobs, "checks")
    if checks is None:
        reasons.append("no checks aggregate in the merge_group run")
    elif checks["conclusion"] != "success":
        reasons.append(f"checks finished {checks['conclusion']!r} in the merge_group run")

    for name in ALWAYS_SUCCESS:
        job = _job(jobs, name)
        if job is None:
            reasons.append(f"no {name} job in the merge_group run")
            continue
        if (
            name in ("checks-fast", "checks-lint", "checks-build", "checks-doc")
            and generated_only
            and job["conclusion"] == "skipped"
        ):
            continue
        if job["conclusion"] != "success":
            reasons.append(f"{name} finished {job['conclusion']!r} in the merge_group run")

    for name in DESIGNED_SKIP:
        job = _job(jobs, name)
        if job is None:
            reasons.append(f"no {name} job in the merge_group run")
            continue
        if job["conclusion"] not in ("success", "skipped"):
            reasons.append(f"{name} finished {job['conclusion']!r} in the merge_group run")

    for name in PATH_GATED:
        job = _job(jobs, name)
        if job is None:
            # Path-gated jobs are always created by the workflow (skipped when not needed).
            reasons.append(f"no {name} job in the merge_group run")
            continue
        if job["conclusion"] not in ("success", "skipped"):
            reasons.append(f"{name} finished {job['conclusion']!r} in the merge_group run")

    siblings = sibling_runs or {}
    for context in SIBLING_CONTEXTS:
        reasons.extend(evaluate_sibling_run(context, siblings.get(context), sha))
    return (not reasons), reasons


def _page(jobs: list[dict], name: str, conclusion: str) -> None:
    jobs.append({"name": name, "conclusion": conclusion})


def _green_run(sha: str = "a" * 40) -> dict:
    jobs: list[dict] = []
    for name in ("checks", "policy", "secret-scan", "no-private-refs", "checks-fast",
                 "checks-lint", "checks-merge", "checks-build", "checks-doc",
                 "image", "service-image", "design-pack", "design-precheck"):
        _page(jobs, name, "success")
    _page(jobs, "shard-plan (full)", "success")
    for n in range(1, 9):
        _page(jobs, f"checks-shard ({n})", "success")
    return {"id": 1, "head_sha": sha, "status": "completed", "conclusion": "success", "jobs": jobs}


def _green_sibling_run(sha: str, context: str, run_id: int) -> dict:
    return {
        "id": run_id,
        "head_sha": sha,
        "status": "completed",
        "conclusion": "success",
        "jobs": [
            {"name": "classify", "conclusion": "success"},
            {"name": context, "conclusion": "success"},
        ],
    }


def _replace_job(run: dict, name: str, conclusion: str) -> dict:
    return {
        **run,
        "jobs": [
            {**j, "conclusion": conclusion} if j["name"] == name else j for j in run["jobs"]
        ],
    }


def _drop_job(run: dict, name: str) -> dict:
    return {**run, "jobs": [j for j in run["jobs"] if j["name"] != name]}


def self_test() -> int:
    sha = "a" * 40
    ok = _green_run(sha)
    web = _green_sibling_run(sha, "web-gate", 2)
    walk = _green_sibling_run(sha, "walk-gate", 3)
    siblings = {"web-gate": web, "walk-gate": walk}
    docs_only = {
        **ok,
        "jobs": [
            {"name": j["name"], "conclusion": "skipped"}
            if (j["name"] in ("checks-fast", "checks-lint", "checks-build", "checks-doc", "design-pack",
                              "design-precheck", "image", "service-image")
                or j["name"].startswith("checks-shard"))
            else ({"name": j["name"], "conclusion": "success"}
                  if j["name"] == "shard-plan (full)" else j)
            for j in ok["jobs"]
        ],
    }
    docs_only["jobs"] = [
        {"name": "shard-plan (docs-only)", "conclusion": "skipped"}
        if j["name"] == "shard-plan (full)" else j
        for j in docs_only["jobs"]
    ]
    docs_only_no_marker = _drop_job(docs_only, "shard-plan (docs-only)")
    docs_only_unknown_marker = {
        **docs_only,
        "jobs": [
            {**j, "name": "shard-plan (docs-only-typo)"}
            if j["name"] == "shard-plan (docs-only)" else j
            for j in docs_only["jobs"]
        ],
    }
    docs_only_red_shard = _replace_job(docs_only, "checks-shard (1)", "failure")
    no_marker = _drop_job(ok, "shard-plan (full)")
    unknown_marker = {
        **ok,
        "jobs": [
            {**j, "name": "shard-plan (affected:9)"}
            if j["name"] == "shard-plan (full)" else j
            for j in ok["jobs"]
        ],
    }
    extra_shard = {
        **ok,
        "jobs": ok["jobs"] + [{"name": "checks-shard (9)", "conclusion": "success"}],
    }
    cases: list[tuple[str, dict | None, dict, str, bool, str]] = [
        ("a green queue run with green siblings at the same sha is proven",
         ok, siblings, sha, True, ""),
        ("a docs-only queue run with the skipped docs-only marker is proven",
         docs_only, siblings, sha, True, ""),
        ("a docs-only skipped run without the docs-only marker is not proven",
         docs_only_no_marker, siblings, sha, False, "shard-plan"),
        ("a docs-only skipped run with an unknown marker is not proven",
         docs_only_unknown_marker, siblings, sha, False, "shard-plan"),
        ("a docs-only skipped run with a red shard is not proven",
         docs_only_red_shard, siblings, sha, False, "checks-shard"),
        ("no run is not proven", None, siblings, sha, False, ""),
        ("a red run conclusion is not proven", {**ok, "conclusion": "failure"},
         siblings, sha, False, ""),
        ("a cancelled merge_group run conclusion is not proven",
         {**ok, "conclusion": "cancelled"}, siblings, sha, False, "cancelled"),
        ("a cancelled required context is not proven",
         _replace_job(ok, "checks", "cancelled"), siblings, sha, False,
         "checks finished 'cancelled'"),
        ("a run at another sha is not proven", ok, siblings, "b" * 40, False, ""),
        ("no checks aggregate is not proven",
         {**ok, "jobs": [j for j in ok["jobs"] if j["name"] != "checks"]},
         siblings, sha, False, "checks"),
        ("a red checks-fast is not proven", _replace_job(ok, "checks-fast", "failure"),
         siblings, sha, False, "checks-fast"),
        ("a red checks-lint is not proven", _replace_job(ok, "checks-lint", "failure"),
         siblings, sha, False, "checks-lint"),
        ("a missing checks-lint is not proven", _drop_job(ok, "checks-lint"),
         siblings, sha, False, "checks-lint"),
        ("a skipped checks-lint outside generated-only is not proven",
         _replace_job(ok, "checks-lint", "skipped"), siblings, sha, False, "checks-lint"),
        ("a red checks-build is not proven", _replace_job(ok, "checks-build", "failure"),
         siblings, sha, False, "checks-build"),
        ("a red checks-doc is not proven", _replace_job(ok, "checks-doc", "failure"),
         siblings, sha, False, "checks-doc"),
        ("a skipped checks-fast outside generated-only is not proven",
         _replace_job(ok, "checks-fast", "skipped"), siblings, sha, False, "checks-fast"),
        ("a skipped checks-build outside generated-only is not proven",
         _replace_job(ok, "checks-build", "skipped"), siblings, sha, False, "checks-build"),
        ("a skipped checks-doc outside generated-only is not proven",
         _replace_job(ok, "checks-doc", "skipped"), siblings, sha, False, "checks-doc"),
        ("a red policy is not proven", _replace_job(ok, "policy", "failure"),
         siblings, sha, False, "policy"),
        ("a failed shard is not proven",
         _replace_job(ok, "checks-shard (1)", "failure"), siblings, sha, False, "checks-shard"),
        ("a subset of shards is not proven",
         _drop_job(ok, "checks-shard (8)"), siblings, sha, False, "checks-shard"),
        ("a missing plan marker is not proven",
         no_marker, siblings, sha, False, "shard-plan"),
        ("an unknown plan marker is not proven",
         unknown_marker, siblings, sha, False, "shard-plan"),
        ("an unplanned extra shard is not proven",
         extra_shard, siblings, sha, False, "checks-shard (9)"),
        ("a red secret-scan is not proven",
         _replace_job(ok, "secret-scan", "failure"), siblings, sha, False, "secret-scan"),
        ("a red no-private-refs is not proven",
         _replace_job(ok, "no-private-refs", "failure"), siblings, sha, False, "no-private-refs"),
        ("a red design-pack is not proven",
         _replace_job(ok, "design-pack", "failure"), siblings, sha, False, "design-pack"),
        ("a red image is not proven", _replace_job(ok, "image", "failure"),
         siblings, sha, False, "image"),
        ("a missing image is not proven", _drop_job(ok, "image"),
         siblings, sha, False, "image"),
        ("a red service-image is not proven",
         _replace_job(ok, "service-image", "failure"), siblings, sha, False, "service-image"),
        ("a skipped image is proven (designed merge_group skip)",
         _replace_job(ok, "image", "skipped"), siblings, sha, True, ""),
        ("a skipped service-image is proven (designed merge_group skip)",
         _replace_job(ok, "service-image", "skipped"), siblings, sha, True, ""),
        ("a cancelled image is not proven",
         _replace_job(ok, "image", "cancelled"), siblings, sha, False, "image"),
        ("a missing service-image is not proven",
         _drop_job(ok, "service-image"), siblings, sha, False, "service-image"),
        ("a red web-gate at the same sha is not proven",
         ok, {**siblings, "web-gate": _replace_job(web, "web-gate", "failure")},
         sha, False, "web-gate"),
        ("a red walk-gate at the same sha is not proven",
         ok, {**siblings, "walk-gate": _replace_job(walk, "walk-gate", "failure")},
         sha, False, "walk-gate"),
        ("a missing web run is not proven", ok, {"walk-gate": walk}, sha, False, "web-gate"),
        ("a missing walk run is not proven", ok, {"web-gate": web}, sha, False, "walk-gate"),
        ("a web run at another sha is not proven",
         ok, {**siblings, "web-gate": {**web, "head_sha": "b" * 40}},
         sha, False, "web-gate"),
        ("a failed web run conclusion is not proven",
         ok, {**siblings, "web-gate": {**web, "conclusion": "failure"}},
         sha, False, "web"),
        ("a skipped web-gate is not proven",
         ok, {**siblings, "web-gate": _replace_job(web, "web-gate", "skipped")},
         sha, False, "web-gate"),
        ("a missing web-gate job is not proven",
         ok, {**siblings, "web-gate": _drop_job(web, "web-gate")},
         sha, False, "web-gate"),
    ]
    failed = 0
    for name, run, sib, at, expected, must_name in cases:
        got, reasons = evaluate_proof(run, at, sib)
        named = " ".join(reasons)
        if got != expected or (must_name and must_name not in named):
            print(f"FAIL: {name}: expected {expected} naming {must_name!r}, got {got} ({reasons})")
            failed += 1
    skipped = "skipped"
    generated = {**ok, "jobs": [
        {**j, "conclusion": skipped}
        if (j["name"] in ("checks-fast", "checks-lint", "checks-build", "checks-doc")
            or j["name"].startswith("checks-shard")) else j
        for j in ok["jobs"]]}
    got, reasons = evaluate_proof(generated, sha, siblings)
    if not got:
        print(f"FAIL: generated-only queue skip must be proven: {reasons}")
        failed += 1
    empty = _green_run(sha)
    empty["jobs"] = [j for j in empty["jobs"] if not j["name"].startswith("checks-shard")]
    if evaluate_proof(empty, sha, siblings)[0]:
        print("FAIL: a run with no checks-shard job must not be proven")
        failed += 1
    covered = (
        set(ALWAYS_SUCCESS)
        | set(DESIGNED_SKIP)
        | {"checks", *PATH_GATED}
        | set(SIBLING_CONTEXTS)
    )
    missing = [name for name in REQUIRED_CONTEXTS if name not in covered]
    if missing:
        print(f"FAIL: the proof does not cover required context(s): {missing}")
        failed += 1
    total = len(cases) + 3
    print(f"merge_proven self-test: {total - failed}/{total} ok")
    return 1 if failed else 0


def _record_from_json(data: dict) -> dict:
    return {
        "id": data.get("id", "recorded"),
        "head_sha": data.get("head_sha") or "",
        "status": data.get("status"),
        "conclusion": data.get("conclusion"),
        "jobs": verdict.flatten_jobs(data.get("jobs") or []),
    }


def _load_json_record(path: str) -> dict:
    return _record_from_json(json.loads(Path(path).read_text(encoding="utf-8")))


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo", default="nonagenticai/conveyor")
    ap.add_argument("--sha")
    ap.add_argument("--run-json", metavar="PATH")
    ap.add_argument("--web-run-json", metavar="PATH",
                    help="offline: the merge_group web run record")
    ap.add_argument("--walk-run-json", metavar="PATH",
                    help="offline: the merge_group walk run record")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args(argv)
    if args.self_test:
        return self_test()
    if not args.sha:
        print("merge_proven: --sha is required", file=sys.stderr)
        return 2
    sibling_runs: dict[str, dict | None] = {}
    try:
        if args.run_json:
            run_record = _load_json_record(args.run_json)
            offline_flags = {"web-gate": args.web_run_json, "walk-gate": args.walk_run_json}
            for context, flag in offline_flags.items():
                sibling_runs[context] = _load_json_record(flag) if flag else None
        else:
            run_record = verdict.load_merge_group_run(args.repo, args.sha)
            for context, workflow in SIBLING_CONTEXTS.items():
                sibling_runs[context] = verdict.load_merge_group_run(
                    args.repo, args.sha, workflow
                )
    except Exception as exc:  # fail closed on any API/parse error
        print("false")
        print(f"merge_proven: {exc}", file=sys.stderr)
        return 2
    proven, reasons = evaluate_proof(run_record, args.sha, sibling_runs)
    print("true" if proven else "false")
    for reason in reasons:
        print(f"not proven: {reason}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
