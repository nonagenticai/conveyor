#!/usr/bin/env python3
"""Unit tests for scripts/ci/queue_sweep.py — fail-closed superseded-generation selection.

# @verify=ci-flow.group-once.1 an older generation proven covered by a newer head is selected; newest/current/non-ancestor/unreadable are not
# @verify=ci-flow.group-once.2 dry-run cancels nothing; apply cancels only selected runs and exits non-zero on a failed cancel
# @verify=ci-flow.group-once.3 queue-alarm.yml wires the sweep job for merge_group workflow_run events
# @verify=ci-flow.group-once.4 03-DELIVERY.md records the live HEADGREEN ruleset tuple, the sweep and one validation per group

The fixtures are the recorded live shapes: `fixtures/queue_batch/merge_group_run.json` (the
two cumulative generations of the 2026-12-15 pilot) and `fixtures/queue_batch/compare.json`.
The CLI cases use a fake `gh` that records every invocation, so a dry-run proves it issued no
cancel call and an apply proves only the selected ids were cancelled.
"""

from __future__ import annotations

import contextlib
import importlib.util
import io
import json
import os
import stat
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
MODULE = HERE.parent / "queue_sweep.py"
spec = importlib.util.spec_from_file_location("queue_sweep", MODULE)
qs = importlib.util.module_from_spec(spec)
sys.modules["queue_sweep"] = qs
spec.loader.exec_module(qs)

FIX = HERE / "fixtures" / "queue_batch"

A = "a" * 40
B = "b" * 40
C = "c" * 40
D = "d" * 40
E = "e" * 40


def run(rid, head, *, status="in_progress", name="ci", event="merge_group",
        branch=None, created="2026-12-16T01:00:00Z", conclusion=None):
    return {
        "id": rid,
        "event": event,
        "name": name,
        "head_sha": head,
        "head_branch": branch if branch is not None
        else f"gh-readonly-queue/main/pr-{rid}-{A[:12]}",
        "status": status,
        "conclusion": conclusion,
        "created_at": created,
    }


def proves_ahead(older, newer, *, merge_base=None, status="ahead"):
    return {
        "status": status,
        "ahead_by": 1,
        "behind_by": 0,
        "merge_base_commit": {"sha": merge_base if merge_base is not None else older},
        "base_commit": {"sha": older},
        "commits": [{"sha": newer}],
    }


def ruleset_payload(strategy="HEADGREEN", build=1, *, drop_merge_queue=False):
    rules = []
    if not drop_merge_queue:
        rules.append({
            "type": "merge_queue",
            "parameters": {
                "grouping_strategy": strategy,
                "max_entries_to_build": build,
                "merge_method": "SQUASH",
            },
        })
    return {"id": 27178695, "name": "main", "rules": rules}


class SelectSuperseded(unittest.TestCase):
    def test_only_older_proven_ancestor_is_selected(self):
        """one older proven generation selected; all guards hold."""
        runs = [
            run(101, A, status="in_progress", created="2026-12-16T01:00:00Z"),
            run(102, C, status="queued", created="2026-12-16T01:01:00Z"),
            run(103, D, status="in_progress", created="2026-12-16T01:02:00Z"),
            run(104, E, status="in_progress", created="2026-12-16T01:03:00Z"),
            # newest head (two workflow runs at the same newest head)
            run(200, B, status="in_progress", name="ci", created="2026-12-16T02:00:00Z"),
            run(201, B, status="queued", name="web", created="2026-12-16T02:00:01Z"),
            # terminal runs at the old head cannot be cancelled / are not worth cancelling
            run(105, A, status="completed", conclusion="failure",
                created="2026-12-16T01:04:00Z"),
            run(106, A, status="completed", conclusion="success",
                created="2026-12-16T01:05:00Z"),
            # a push run at the old head is never a merge_group candidate
            run(107, A, status="in_progress", event="push",
                branch="main", created="2026-12-16T01:06:00Z"),
            # other queue base / unknown workflow are ignored
            run(108, A, status="in_progress",
                branch="gh-readonly-queue/other/pr-108-" + A[:12],
                created="2026-12-16T01:07:00Z"),
            run(109, A, status="in_progress", name="delivery",
                created="2026-12-16T01:08:00Z"),
        ]
        seen: list[tuple[str, str]] = []

        def compare_fn(older, newer):
            seen.append((older, newer))
            if older == A and newer == B:
                return proves_ahead(A, B)
            if older == C and newer == B:
                return {"status": "diverged", "merge_base_commit": {"sha": "0" * 40}}
            if older == D and newer == B:
                return {"status": "behind", "merge_base_commit": {"sha": D}}
            if older == E and newer == B:
                raise RuntimeError("compare API unavailable")
            return None

        selected = qs.select_superseded(runs, 999, compare_fn)
        self.assertEqual([r["id"] for r in selected], [101])
        self.assertTrue(seen and all(n == B for _o, n in seen), seen)
        self.assertIn((A, B), seen)
        self.assertTrue(all(o != B for o, _n in seen), seen)
        # the current run id at an otherwise-provable older head is never selected
        current = qs.select_superseded(runs, 101, compare_fn)
        self.assertEqual(current, [])
        # newest head is never selected even if compare were called for it
        self.assertNotIn(200, [r["id"] for r in selected])
        self.assertNotIn(201, [r["id"] for r in selected])

    def test_unreadable_compare_payloads_fail_closed(self):
        runs = [
            run(101, A, created="2026-12-16T01:00:00Z"),
            run(102, C, created="2026-12-16T01:01:00Z"),
            run(103, D, created="2026-12-16T01:02:00Z"),
            run(200, B, status="queued", created="2026-12-16T02:00:00Z"),
        ]

        def compare_fn(older, newer):
            return {A: None, C: [], D: {"status": "ahead",
                                        "merge_base_commit": {"sha": E}}}[older]

        selected = qs.select_superseded(runs, None, compare_fn)
        self.assertEqual(selected, [])

    def test_compare_proof_accepts_only_proven_containment(self):
        """compare proof matrix fails closed on ambiguity."""
        self.assertTrue(qs.compare_proves_ancestor(proves_ahead(A, B), A))
        self.assertTrue(qs.compare_proves_ancestor(
            {"status": "identical", "merge_base_commit": {"sha": A}}, A))
        self.assertTrue(qs.compare_proves_ancestor(
            {"merge_base_commit": {"sha": A}}, A))
        # status ahead without a merge base still explicitly proves the older is behind the newer
        self.assertTrue(qs.compare_proves_ancestor({"status": "ahead", "behind_by": 0}, A))
        # contradictions and malformed payloads prove nothing
        self.assertFalse(qs.compare_proves_ancestor(proves_ahead(A, B, merge_base=C), A))
        self.assertFalse(qs.compare_proves_ancestor(proves_ahead(A, B, status="diverged"), A))
        self.assertFalse(qs.compare_proves_ancestor(proves_ahead(A, B, status="behind"), A))
        self.assertFalse(qs.compare_proves_ancestor(
            {"status": "ahead", "behind_by": 1, "merge_base_commit": {"sha": A}}, A))
        self.assertFalse(qs.compare_proves_ancestor(
            {"status": "ahead", "ahead_by": 0, "merge_base_commit": {"sha": A}}, A))
        self.assertFalse(qs.compare_proves_ancestor(None, A))
        self.assertFalse(qs.compare_proves_ancestor([], A))
        self.assertFalse(qs.compare_proves_ancestor("ahead", A))
        self.assertFalse(qs.compare_proves_ancestor(
            {"merge_base_commit": {"sha": C}}, A))
        self.assertFalse(qs.compare_proves_ancestor(
            {"merge_base_commit": "not-a-dict"}, A))
        self.assertFalse(qs.compare_proves_ancestor({"status": "ahead"}, ""))

    def test_fixture_chain_selects_the_older_generation_only(self):
        """the recorded queue_batch fixture drives the sweep."""
        recorded = json.loads((FIX / "merge_group_run.json").read_text())
        compare = json.loads((FIX / "compare.json").read_text())
        older_head = compare["commits"][0]["sha"]
        newer_head = compare["commits"][1]["sha"]
        self.assertEqual(older_head, recorded["measured_group_runs"][0]["head_sha"])
        self.assertEqual(newer_head, recorded["measured_group_runs"][1]["head_sha"])
        older = {
            "id": recorded["measured_group_runs"][0]["id"],
            "event": "merge_group",
            "name": "ci",
            "head_sha": older_head,
            "head_branch": "gh-readonly-queue/main/pr-2677-" + "0" * 40,
            "status": "in_progress",
            "conclusion": None,
            "created_at": "2026-12-15T13:00:00Z",
        }
        newer = {
            "id": recorded["id"],
            "event": "merge_group",
            "name": "ci",
            "head_sha": newer_head,
            "head_branch": recorded["head_branch"],
            "status": "queued",
            "conclusion": None,
            "created_at": "2026-12-15T13:05:00Z",
        }

        def compare_fn(old, new):
            if (old, new) == (older_head, newer_head):
                return {
                    "status": "ahead",
                    "merge_base_commit": {"sha": older_head},
                    "commits": [compare["commits"][1]],
                }
            return None

        selected = qs.select_superseded([newer, older], None, compare_fn)
        self.assertEqual([r["id"] for r in selected],
                         [recorded["measured_group_runs"][0]["id"]])

    def test_selection_order_is_deterministic(self):
        runs = [
            run(200, B, status="queued", created="2026-12-16T02:00:00Z"),
            run(30, C, created="2026-12-16T01:30:00Z"),
            run(10, A, created="2026-12-16T01:00:00Z"),
            run(20, D, created="2026-12-16T01:10:00Z"),
        ]

        def compare_fn(old, new):
            return proves_ahead(old, new) if new == B else None

        first = qs.select_superseded(runs, None, compare_fn)
        second = qs.select_superseded(list(reversed(runs)), None, compare_fn)
        self.assertEqual([r["id"] for r in first], [10, 20, 30])
        self.assertEqual([r["id"] for r in first], [r["id"] for r in second])

    def test_newest_generation_failed_cancelled_or_terminal_blocks_supersede(self):
        """a failed/cancelled/terminal newest generation never supersedes an older active one."""
        def compare_fn(old, new):
            return proves_ahead(old, new)

        older = run(101, A, status="in_progress", created="2026-12-16T01:00:00Z")
        for kwargs in (
            {"status": "completed", "conclusion": "failure"},
            {"status": "completed", "conclusion": "cancelled"},
            {"status": "completed", "conclusion": "timed_out"},
            {"status": "completed", "conclusion": None},
            {"status": "unknown", "conclusion": None},
        ):
            newest = run(200, B, created="2026-12-16T02:00:00Z", **kwargs)
            self.assertEqual(
                qs.select_superseded([older, newest], None, compare_fn), [], kwargs
            )
        # a failed sibling workflow run at the newest head blocks even when ci is active
        mixed = [
            older,
            run(200, B, name="ci", status="in_progress",
                created="2026-12-16T02:00:00Z"),
            run(201, B, name="web", status="completed", conclusion="failure",
                created="2026-12-16T02:01:00Z"),
        ]
        self.assertEqual(qs.select_superseded(mixed, None, compare_fn), [])
        # active or successful newest generations still supersede the older active one
        for status, conclusion in (
            ("queued", None),
            ("in_progress", None),
            ("completed", "success"),
        ):
            newest = run(200, B, status=status, conclusion=conclusion,
                         created="2026-12-16T02:00:00Z")
            selected = qs.select_superseded([older, newest], None, compare_fn)
            self.assertEqual([r["id"] for r in selected], [101], (status, conclusion))

    def test_ruleset_gate_requires_headgreen_build_1_and_fails_closed(self):
        """only the HEADGREEN/build 1 target tuple opens the sweep gate."""
        allowed, detail = qs.ruleset_sweep_gate(ruleset_payload())
        self.assertTrue(allowed, detail)
        self.assertIn("HEADGREEN", detail)
        for payload in (
            ruleset_payload("ALLGREEN", 3),
            ruleset_payload("ALLGREEN", 1),
            ruleset_payload("HEADGREEN", 3),
            ruleset_payload("HEADGREEN", True),
            ruleset_payload(drop_merge_queue=True),
            {"rules": [{"type": "merge_queue", "parameters": None}]},
            {"rules": "not-a-list"},
            {},
            None,
            [],
            "x",
        ):
            allowed, why = qs.ruleset_sweep_gate(payload)
            self.assertFalse(allowed, payload)
            self.assertTrue(why)
        allowed, why = qs.ruleset_sweep_gate(ruleset_payload("ALLGREEN", 3))
        self.assertIn("ALLGREEN", why)
        self.assertIn("max_entries_to_build=3", why)

    def test_cancel_error_nonfatal_classification(self):
        for detail in (
            "gh: Cannot cancel a workflow run that is completed. (HTTP 409)",
            "gh: Cannot cancel a workflow run that is already being cancelled.",
            "run is already cancelling",
            "HTTP 409 Conflict",
        ):
            self.assertTrue(qs.cancel_error_is_nonfatal(detail), detail)
        for detail in (
            "simulated cancel failure for 101",
            "gh: HTTP 403 Forbidden",
            "gh exited 1",
            "",
        ):
            self.assertFalse(qs.cancel_error_is_nonfatal(detail), detail)


FAKE_GH = r'''#!/usr/bin/env python3
import os, sys
from pathlib import Path
state = Path(os.environ["FAKE_STATE"])
args = sys.argv[1:]
with open(state / "calls.log", "a") as fh:
    fh.write(" ".join(args) + "\n")
if args and args[0] == "api":
    endpoint = args[1] if len(args) > 1 else ""
    if endpoint.startswith("repos/test/repo/actions/runs?"):
        sys.stdout.write((state / "runs.json").read_text())
        sys.exit(0)
    if endpoint.startswith("repos/test/repo/rulesets/"):
        fixture = state / "ruleset.json"
        if fixture.is_file():
            sys.stdout.write(fixture.read_text())
            sys.exit(0)
        sys.stderr.write("fake gh: no ruleset fixture\n")
        sys.exit(1)
    if endpoint.startswith("repos/test/repo/compare/"):
        pair = endpoint.split("/compare/", 1)[1].replace("...", "_")
        fixture = state / ("compare_" + pair + ".json")
        if fixture.is_file():
            sys.stdout.write(fixture.read_text())
            sys.exit(0)
        sys.stderr.write("fake gh: no compare fixture for " + pair + "\n")
        sys.exit(1)
    if "-X" in args and "POST" in args:
        endpoint = [a for a in args if "/actions/runs/" in a][0]
        rid = endpoint.split("/actions/runs/", 1)[1].split("/", 1)[0]
        nonfatal_file = state / "nonfatal_ids"
        nonfatals = nonfatal_file.read_text().split() if nonfatal_file.is_file() else []
        if rid in nonfatals:
            sys.stderr.write(
                "gh: Cannot cancel a workflow run that is already being cancelled. (HTTP 409)\n")
            sys.exit(1)
        fail_file = state / "fail_ids"
        fails = fail_file.read_text().split() if fail_file.is_file() else []
        if rid in fails:
            sys.stderr.write("simulated cancel failure for " + rid + "\n")
            sys.exit(1)
        sys.stdout.write("{}\n")
        sys.exit(0)
sys.stderr.write("fake gh: unhandled " + " ".join(args) + "\n")
sys.exit(1)
'''


class CLI(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(prefix="queue-sweep-test-")
        self.addCleanup(self.tmp.cleanup)
        self.base = Path(self.tmp.name)
        self.state = self.base / "state"
        self.bin = self.base / "bin"
        self.state.mkdir()
        self.bin.mkdir()
        gh = self.bin / "gh"
        gh.write_text(FAKE_GH)
        gh.chmod(gh.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
        self.write_ruleset(ruleset_payload())

    def write_runs(self, runs):
        (self.state / "runs.json").write_text(json.dumps({"workflow_runs": runs}))

    def write_ruleset(self, payload):
        (self.state / "ruleset.json").write_text(json.dumps(payload))

    def write_compare(self, older, newer, payload):
        (self.state / f"compare_{older}_{newer}.json").write_text(json.dumps(payload))

    def calls(self):
        path = self.state / "calls.log"
        if not path.is_file():
            return []
        return [line for line in path.read_text().splitlines() if line.strip()]

    def invoke(self, *extra):
        env = dict(os.environ)
        env["PATH"] = f"{self.bin}:{env.get('PATH', '')}"
        env["FAKE_STATE"] = str(self.state)
        env.pop("GITHUB_RUN_ID", None)
        env.pop("GITHUB_REPOSITORY", None)
        env.pop("QUEUE_SWEEP_RULESET_ID", None)
        out, err = io.StringIO(), io.StringIO()
        with mock.patch.dict(os.environ, env, clear=True):
            with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
                rc = qs.main(["--repo", "test/repo", *extra])
        return rc, out.getvalue(), err.getvalue()

    def test_dry_run_prints_plan_and_calls_no_cancel(self):
        """dry-run issues zero cancel calls and prints the plan."""
        self.write_runs([
            run(101, A, created="2026-12-16T01:00:00Z"),
            run(200, B, status="queued", created="2026-12-16T02:00:00Z"),
        ])
        self.write_compare(A, B, proves_ahead(A, B))
        rc, out, err = self.invoke()
        self.assertEqual(rc, 0, err)
        self.assertIn("dry-run: would cancel run 101", out)
        self.assertIn("dry-run only", out)
        calls = self.calls()
        self.assertFalse(any("/cancel" in c for c in calls), calls)
        self.assertTrue(any("compare/" + A + "..." + B in c for c in calls), calls)

    def test_apply_cancels_only_selected_and_failed_cancel_exits_nonzero(self):
        """apply cancels selected only; a failed cancel exits 1."""
        self.write_runs([
            run(101, A, created="2026-12-16T01:00:00Z"),
            run(102, C, status="queued", created="2026-12-16T01:01:00Z"),
            run(200, B, status="queued", created="2026-12-16T02:00:00Z"),
            run(301, A, event="push", branch="main", status="in_progress",
                created="2026-12-16T01:05:00Z"),
        ])
        self.write_compare(A, B, proves_ahead(A, B))
        self.write_compare(C, B, {"status": "diverged",
                                  "merge_base_commit": {"sha": D}})
        (self.state / "fail_ids").write_text("101\n")

        rc, out, err = self.invoke("--apply")
        self.assertEqual(rc, 1)
        self.assertIn("cancel failed for run 101", err)
        cancels = [c for c in self.calls() if "/cancel" in c]
        self.assertEqual(len(cancels), 1, cancels)
        self.assertIn("/actions/runs/101/cancel", cancels[0])
        self.assertNotIn("200", cancels[0])
        self.assertFalse(any("301" in c or "102" in c for c in cancels), cancels)

        # With the failure removed, the same selection exits 0 and cancels 101 only.
        (self.state / "fail_ids").unlink()
        (self.state / "calls.log").unlink()
        rc, out, err = self.invoke("--apply")
        self.assertEqual(rc, 0, err)
        self.assertIn("cancelled run 101", out)
        cancels = [c for c in self.calls() if "/cancel" in c]
        self.assertEqual(len(cancels), 1, cancels)
        self.assertIn("/actions/runs/101/cancel", cancels[0])

    def test_current_run_id_is_never_cancelled_and_nothing_selected(self):
        """the trigger/current run id is never selected."""
        self.write_runs([
            run(101, A, created="2026-12-16T01:00:00Z"),
            run(200, B, status="queued", created="2026-12-16T02:00:00Z"),
        ])
        self.write_compare(A, B, proves_ahead(A, B))
        rc, out, err = self.invoke("--run-id", "101", "--apply")
        self.assertEqual(rc, 0, err)
        self.assertEqual([c for c in self.calls() if "/cancel" in c], [])
        self.assertIn("no superseded merge-group runs", out)

    def test_unverified_older_run_is_never_cancelled(self):
        """unreadable compare means no cancel at all."""
        self.write_runs([
            run(101, A, created="2026-12-16T01:00:00Z"),
            run(200, B, status="queued", created="2026-12-16T02:00:00Z"),
        ])
        # No compare fixture → fake gh exits 1 → compare returns None → fail closed.
        rc, out, err = self.invoke("--apply")
        self.assertEqual(rc, 0, err)
        self.assertEqual([c for c in self.calls() if "/cancel" in c], [])

    def test_ruleset_gate_refuses_allgreen_and_unreadable_ruleset(self):
        """no cancel under ALLGREEN/build 3; unreadable ruleset fails closed; HEADGREEN/1 runs."""
        self.write_runs([
            run(101, A, created="2026-12-16T01:00:00Z"),
            run(200, B, status="queued", created="2026-12-16T02:00:00Z"),
        ])
        self.write_compare(A, B, proves_ahead(A, B))
        self.write_ruleset(ruleset_payload("ALLGREEN", 3))

        rc, out, err = self.invoke("--apply")
        self.assertEqual(rc, 0, err)
        self.assertIn("gated", out)
        self.assertIn("ALLGREEN", out)
        self.assertIn("no cancel", out)
        self.assertFalse(any("/cancel" in c for c in self.calls()))

        (self.state / "calls.log").unlink()
        rc, out, err = self.invoke()
        self.assertEqual(rc, 0, err)
        self.assertIn("gated", out)
        self.assertNotIn("dry-run: would cancel", out)
        self.assertFalse(any("/cancel" in c for c in self.calls()))

        # Unreadable live ruleset fails closed: exit 2, no cancel request.
        (self.state / "ruleset.json").unlink()
        rc, out, err = self.invoke("--apply")
        self.assertEqual(rc, 2)
        self.assertIn("cannot read live ruleset", err)
        self.assertFalse(any("/cancel" in c for c in self.calls()))

        # The target tuple opens the gate and cancels the proven older generation.
        self.write_ruleset(ruleset_payload("HEADGREEN", 1))
        rc, out, err = self.invoke("--apply")
        self.assertEqual(rc, 0, err)
        self.assertIn("cancelled run 101", out)
        cancels = [c for c in self.calls() if "/cancel" in c]
        self.assertEqual(len(cancels), 1, cancels)
        self.assertIn("/actions/runs/101/cancel", cancels[0])

    def test_already_completed_or_cancelling_cancel_is_nonfatal(self):
        """a concurrent sweep's already-cancelling 409 does not redden the job."""
        self.write_runs([
            run(101, A, created="2026-12-16T01:00:00Z"),
            run(102, C, status="queued", created="2026-12-16T01:01:00Z"),
            run(200, B, status="queued", created="2026-12-16T02:00:00Z"),
        ])
        self.write_compare(A, B, proves_ahead(A, B))
        self.write_compare(C, B, proves_ahead(C, B))
        (self.state / "nonfatal_ids").write_text("101\n")
        rc, out, err = self.invoke("--apply")
        self.assertEqual(rc, 0, err)
        self.assertIn("run 101 already completed or cancelling; non-fatal", out)
        self.assertIn("cancelled run 102", out)
        cancels = [c for c in self.calls() if "/cancel" in c]
        self.assertEqual(len(cancels), 2, cancels)


class DeliveryRecord(unittest.TestCase):
    """ci-flow.group-once.4: the CI budget records the live HEADGREEN/build-1 ruleset."""

    def test_ci_budget_records_the_live_headgreen_build_one_ruleset(self):
        doc = (ROOT / "docs/plans/03-DELIVERY.md").read_text(encoding="utf-8")
        section = doc.split("## CI budget", 1)[1].split("\n## ", 1)[0]
        for token in (
            "Ruleset 27178695",
            "**HEADGREEN**",
            "`max_entries_to_build: 1`",
            "2026-12-27",
            "ADR-0043-5",
            "rollback",
            "ALLGREEN",
            "`max_entries_to_build: 3`",
        ):
            self.assertIn(token, section)
        self.assertNotIn("change is deferred while the queue is non-empty", section)


if __name__ == "__main__":
    unittest.main(verbosity=2)
