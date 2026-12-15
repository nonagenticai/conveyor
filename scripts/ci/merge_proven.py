#!/usr/bin/env python3
"""merge_proven.py — is a merged SHA proven by a green merge-queue run at that exact SHA?

Push-main gating (#2684): when the merge queue proved the merged tree, a push to `main` skips
the gate jobs it already ran (`checks-fast`, `policy`, `design-pack`, `design-precheck`,
`secret-scan`, `no-private-refs`) and only builds/publishes. This helper is the fail-closed
lookup behind `classify`'s `merge_proven` output: it prints `true` ONLY when a `merge_group`
`ci` run at `--sha` completed successfully, at that head SHA, with:

  * the queue aggregate run and green: `checks` success, `policy`, `secret-scan` and
    `no-private-refs` success; `design-pack` / `design-precheck` success or skipped;
  * `checks-merge` success and the four `checks-shard` jobs all success (or all skipped on the
    generated-only queue path);
  * `checks-fast` success (or skipped only on the generated-only path).

Anything absent, red, at another SHA, or unreadable prints `false`. Exit 0 for both answers;
exit 2 only for an unreadable run (the caller treats that as false).

    python3 scripts/ci/merge_proven.py --repo owner/name --sha <sha>
    python3 scripts/ci/merge_proven.py --repo owner/name --sha <sha> --run-json run.json
    python3 scripts/ci/merge_proven.py --self-test
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from conveyor_ci import verdict

ALWAYS_SUCCESS = ("policy", "secret-scan", "no-private-refs", "checks-fast", "checks-merge")
PATH_GATED = ("design-pack", "design-precheck")


def _job(jobs: list[dict], name: str) -> dict | None:
    return next((j for j in jobs if str(j.get("name", "")).strip() == name), None)


def evaluate_proof(run_record: dict | None, sha: str) -> tuple[bool, list[str]]:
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
    elif len(shards) < 4:
        reasons.append(f"only {len(shards)} checks-shard job(s) in the merge_group run")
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
        if name == "checks-fast" and generated_only and job["conclusion"] == "skipped":
            continue
        if job["conclusion"] != "success":
            reasons.append(f"{name} finished {job['conclusion']!r} in the merge_group run")

    for name in PATH_GATED:
        job = _job(jobs, name)
        if job is None:
            # Path-gated jobs are always created by the workflow (skipped when not needed).
            reasons.append(f"no {name} job in the merge_group run")
            continue
        if job["conclusion"] not in ("success", "skipped"):
            reasons.append(f"{name} finished {job['conclusion']!r} in the merge_group run")
    return (not reasons), reasons


def _page(jobs: list[dict], name: str, conclusion: str) -> None:
    jobs.append({"name": name, "conclusion": conclusion})


def _green_run(sha: str = "a" * 40) -> dict:
    jobs: list[dict] = []
    for name in ("checks", "policy", "secret-scan", "no-private-refs", "checks-fast",
                 "checks-merge", "design-pack", "design-precheck"):
        _page(jobs, name, "success")
    for n in range(1, 5):
        _page(jobs, f"checks-shard ({n})", "success")
    return {"id": 1, "head_sha": sha, "status": "completed", "conclusion": "success", "jobs": jobs}


def self_test() -> int:
    sha = "a" * 40
    ok = _green_run(sha)
    cases: list[tuple[str, dict | None, str, bool]] = [
        ("a green queue run at the same sha is proven", ok, sha, True),
        ("no run is not proven", None, sha, False),
        ("a red run conclusion is not proven", {**ok, "conclusion": "failure"}, sha, False),
        ("a run at another sha is not proven", ok, "b" * 40, False),
        ("no checks aggregate is not proven",
         {**ok, "jobs": [j for j in ok["jobs"] if j["name"] != "checks"]}, sha, False),
        ("a red checks-fast is not proven",
         {**ok, "jobs": [{**j, "conclusion": "failure"} if j["name"] == "checks-fast" else j
                          for j in ok["jobs"]]}, sha, False),
        ("a skipped checks-fast outside generated-only is not proven",
         {**ok, "jobs": [{**j, "conclusion": "skipped"} if j["name"] == "checks-fast" else j
                          for j in ok["jobs"]]}, sha, False),
        ("a red policy is not proven",
         {**ok, "jobs": [{**j, "conclusion": "failure"} if j["name"] == "policy" else j
                          for j in ok["jobs"]]}, sha, False),
        ("a failed shard is not proven",
         {**ok, "jobs": [{**j, "conclusion": "failure"} if j["name"] == "checks-shard (1)" else j
                          for j in ok["jobs"]]}, sha, False),
        ("a subset of shards is not proven",
         {**ok, "jobs": [j for j in ok["jobs"] if j["name"] != "checks-shard (4)"]}, sha, False),
        ("a red secret-scan is not proven",
         {**ok, "jobs": [{**j, "conclusion": "failure"} if j["name"] == "secret-scan" else j
                          for j in ok["jobs"]]}, sha, False),
        ("a red no-private-refs is not proven",
         {**ok, "jobs": [{**j, "conclusion": "failure"} if j["name"] == "no-private-refs" else j
                          for j in ok["jobs"]]}, sha, False),
        ("a red design-pack is not proven",
         {**ok, "jobs": [{**j, "conclusion": "failure"} if j["name"] == "design-pack" else j
                          for j in ok["jobs"]]}, sha, False),
    ]
    failed = 0
    for name, run, at, expected in cases:
        got, reasons = evaluate_proof(run, at)
        if got != expected:
            print(f"FAIL: {name}: expected {expected}, got {got} ({reasons})")
            failed += 1
    skipped = "skipped"
    generated = {**ok, "jobs": [
        {**j, "conclusion": skipped}
        if (j["name"] == "checks-fast" or j["name"].startswith("checks-shard")) else j
        for j in ok["jobs"]]}
    got, reasons = evaluate_proof(generated, sha)
    if not got:
        print(f"FAIL: generated-only queue skip must be proven: {reasons}")
        failed += 1
    empty = _green_run(sha)
    empty["jobs"] = [j for j in empty["jobs"] if not j["name"].startswith("checks-shard")]
    if evaluate_proof(empty, sha)[0]:
        print("FAIL: a run with no checks-shard job must not be proven")
        failed += 1
    print(f"merge_proven self-test: {len(cases) + 2 - failed}/{len(cases) + 2} ok")
    return 1 if failed else 0


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo", default="nonagenticai/conveyor")
    ap.add_argument("--sha")
    ap.add_argument("--run-json", metavar="PATH")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args(argv)
    if args.self_test:
        return self_test()
    if not args.sha:
        print("merge_proven: --sha is required", file=sys.stderr)
        return 2
    try:
        if args.run_json:
            data = json.loads(Path(args.run_json).read_text(encoding="utf-8"))
            run_record = {
                "id": data.get("id", "recorded"),
                "head_sha": data.get("head_sha") or "",
                "status": data.get("status"),
                "conclusion": data.get("conclusion"),
                "jobs": verdict.flatten_jobs(data.get("jobs") or []),
            }
        else:
            run_record = verdict.load_merge_group_run(args.repo, args.sha)
    except Exception as exc:  # fail closed on any API/parse error
        print("false")
        print(f"merge_proven: {exc}", file=sys.stderr)
        return 2
    proven, reasons = evaluate_proof(run_record, args.sha)
    print("true" if proven else "false")
    for reason in reasons:
        print(f"not proven: {reason}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
