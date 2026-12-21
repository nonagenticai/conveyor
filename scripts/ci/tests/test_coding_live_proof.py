#!/usr/bin/env python3
"""Regression tests for the coding live-proof helpers (no cluster, kubectl or SSH).

Covers the bounded summary-projection jobs_list walk (the broker cap is never raised) and the
`coding.duplication/6` live assertions (engine/provenance/discovery/budget-incomplete disclosure).
"""

from __future__ import annotations

import importlib.util
import pathlib
import sys
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[3]
sys.dont_write_bytecode = True


def load(name: str, path: pathlib.Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


PROOF = load("coding_live_proof", ROOT / "scripts" / "ci" / "tests" / "coding_live_proof.py")


def summary_page(ids: list[str], *, next_cursor: str | None = None, **row_extra) -> dict:
    page = {
        "jobs": [
            {"id": job_id, "kind": "github_op", "status": "succeeded", **row_extra}
            for job_id in ids
        ]
    }
    if next_cursor is not None:
        page["next"] = next_cursor
    return page


COMPLETE_DISCOVERY = {
    "complete": True,
    "budget_exhausted": False,
    "cursor": None,
    "enumeration": {"complete": True},
    "representation": {"complete": True},
    "candidates": {"complete": True},
    "verification": {"complete": True, "pairs_verified": 2, "pairs_remaining": 0},
    "clustering": {"complete": True},
}

COMPLETE_DUPLICATION = {
    "engine": {
        "name": "coding-duplication",
        "version": "6.0.0",
        "contract": "coding.duplication/6",
    },
    "mode": "exhaustive",
    "discovery": COMPLETE_DISCOVERY,
    "sampling": {"exhaustive": True, "seeds_total": 4, "seeds_attempted": 4},
}


class JobsListBoundTests(unittest.TestCase):
    def test_jobs_list_page_is_bounded(self) -> None:
        """The request is filtered and bounded; summary rows stay under the 1 MiB broker cap."""
        self.assertEqual(PROOF.BROKER_MAX_RESPONSE_BYTES, 1024 * 1024)
        request = PROOF.jobs_list_request()
        self.assertEqual(request["kind"], "github_op")
        self.assertEqual(request["status"], "succeeded")
        self.assertLessEqual(request["limit"], PROOF.JOBS_LIST_PAGE_LIMIT)
        self.assertNotIn("after", request)
        self.assertEqual(PROOF.jobs_list_request("cursor-1")["after"], "cursor-1")
        with self.assertRaises(ValueError):
            PROOF.jobs_list_request(limit=0)
        with self.assertRaises(ValueError):
            PROOF.jobs_list_request(limit=201)

        page = summary_page([f"job-{index}" for index in range(50)])
        size = PROOF.jobs_list_page_is_bounded(page)
        self.assertLess(size, PROOF.BROKER_MAX_RESPONSE_BYTES)

        with self.assertRaisesRegex(RuntimeError, "full result"):
            PROOF.jobs_list_page_is_bounded(
                summary_page(["job-1"], result={"blob": "x" * 10})
            )
        oversized = {
            "jobs": [
                {
                    "id": f"job-{index}",
                    "kind": "github_op",
                    "status": "succeeded",
                    "context": "x" * 60000,
                }
                for index in range(20)
            ]
        }
        with self.assertRaisesRegex(RuntimeError, "broker cap"):
            PROOF.jobs_list_page_is_bounded(oversized)

    def test_bounded_pagination_finds_the_job_with_the_filter(self) -> None:
        pages = {
            None: summary_page(["a", "b"], next_cursor="b"),
            "b": summary_page(["c", "deliver"], next_cursor=None),
        }
        seen: list[dict] = []

        def fetch(payload: dict) -> dict:
            seen.append(payload)
            return pages[payload.get("after")]

        page, row, largest = PROOF.find_job_in_list_pages(fetch, "deliver")
        self.assertEqual(row["id"], "deliver")
        self.assertIn("deliver", [item["id"] for item in page["jobs"]])
        self.assertLess(largest, PROOF.BROKER_MAX_RESPONSE_BYTES)
        self.assertEqual(
            seen,
            [
                {"limit": PROOF.JOBS_LIST_PAGE_LIMIT, "kind": "github_op", "status": "succeeded"},
                {
                    "limit": PROOF.JOBS_LIST_PAGE_LIMIT,
                    "kind": "github_op",
                    "status": "succeeded",
                    "after": "b",
                },
            ],
        )

        # A page carrying result is refused; a missing target fails within max_pages.
        with self.assertRaisesRegex(RuntimeError, "full result"):
            PROOF.find_job_in_list_pages(
                lambda _payload: summary_page(["deliver"], result={"x": 1}), "deliver"
            )
        calls = []

        def endless(payload: dict) -> dict:
            calls.append(payload)
            return summary_page(["x"], next_cursor="same")

        with self.assertRaisesRegex(RuntimeError, "repeated cursor"):
            PROOF.find_job_in_list_pages(endless, "deliver")
        with self.assertRaisesRegex(RuntimeError, "omitted"):
            PROOF.find_job_in_list_pages(
                lambda payload: summary_page(
                    ["x"], next_cursor=f"n-{payload.get('after') or 'start'}"
                ),
                "deliver",
                max_pages=2,
            )


class DuplicationProofAssertionTests(unittest.TestCase):
    # @verify=CODDUP6.LIVE
    def test_engine_and_artifact_manifest(self) -> None:
        engine = PROOF.assert_duplication_engine(COMPLETE_DUPLICATION)
        self.assertEqual(engine["contract"], "coding.duplication/6")
        with self.assertRaisesRegex(RuntimeError, "contract"):
            PROOF.assert_duplication_engine(
                {
                    **COMPLETE_DUPLICATION,
                    "engine": {
                        **COMPLETE_DUPLICATION["engine"],
                        "contract": "coding.duplication/5",
                    },
                }
            )
        with self.assertRaisesRegex(RuntimeError, "version"):
            PROOF.assert_duplication_engine(
                {
                    **COMPLETE_DUPLICATION,
                    "engine": {**COMPLETE_DUPLICATION["engine"], "version": "5.0.0"},
                }
            )
        with self.assertRaisesRegex(RuntimeError, "mode"):
            PROOF.assert_duplication_engine(COMPLETE_DUPLICATION, mode="bounded")

        manifest = {
            "format": "coding.duplication/6",
            "engine": COMPLETE_DUPLICATION["engine"],
            "sha256": "a" * 64,
            "clusters": 1,
            "locations": 2,
            "complete": True,
        }
        self.assertEqual(
            PROOF.duplication_artifact_manifest({"artifact": manifest})["sha256"],
            "a" * 64,
        )
        artifact = {
            "format": "coding.duplication/6",
            "engine": COMPLETE_DUPLICATION["engine"],
            "complete": True,
            "discovery": COMPLETE_DISCOVERY,
            "sampling": COMPLETE_DUPLICATION["sampling"],
            "clusters": [{"cluster_id": "c1"}],
        }
        PROOF.assert_duplication_artifact_document(artifact, manifest)
        with self.assertRaisesRegex(RuntimeError, "clusters"):
            PROOF.assert_duplication_artifact_document(
                {**artifact, "clusters": []}, manifest
            )

    def test_complete_and_budget_incomplete_discovery_disclosure(self) -> None:
        self.assertEqual(
            PROOF.assert_discovery(COMPLETE_DUPLICATION, expect_complete=True),
            COMPLETE_DISCOVERY,
        )
        broken_stage = {
            **COMPLETE_DUPLICATION,
            "discovery": {**COMPLETE_DISCOVERY, "verification": {"complete": False}},
        }
        with self.assertRaisesRegex(RuntimeError, "stage verification"):
            PROOF.assert_discovery(broken_stage, expect_complete=True)

        incomplete = {
            "engine": COMPLETE_DUPLICATION["engine"],
            "mode": "exhaustive",
            "sampling": {"exhaustive": False},
            "discovery": {
                "complete": False,
                "budget_exhausted": True,
                "cursor": "pair-ordinal:1",
                "verification": {
                    "complete": False,
                    "pairs_verified": 1,
                    "pairs_remaining": 3,
                },
            },
        }
        discovery = PROOF.assert_discovery(
            incomplete, expect_complete=False, require_budget=True
        )
        self.assertEqual(discovery["cursor"], "pair-ordinal:1")
        self.assertEqual(
            PROOF.extract_discovery_fields(
                [
                    {
                        "discovery_complete": False,
                        "discovery_budget_exhausted": True,
                        "discovery_cursor": "c",
                    }
                ]
            ),
            {"complete": False, "budget_exhausted": True, "cursor": "c", "mode": None},
        )
        self.assertEqual(
            PROOF.extract_discovery_fields(
                [
                    {
                        "discovery": {
                            "complete": True,
                            "budget_exhausted": False,
                            "cursor": None,
                        },
                        "mode": "exhaustive",
                    }
                ]
            ),
            {"complete": True, "budget_exhausted": False, "cursor": None, "mode": "exhaustive"},
        )

        lying_sampling = {**incomplete, "sampling": {"exhaustive": True}}
        with self.assertRaisesRegex(RuntimeError, "sampling.exhaustive"):
            PROOF.assert_discovery(lying_sampling, expect_complete=False, require_budget=True)
        no_cursor = {**incomplete, "discovery": {**incomplete["discovery"], "cursor": None}}
        with self.assertRaisesRegex(RuntimeError, "cursor"):
            PROOF.assert_discovery(no_cursor, expect_complete=False, require_budget=True)
        not_budget = {
            **incomplete,
            "discovery": {**incomplete["discovery"], "budget_exhausted": False},
        }
        with self.assertRaisesRegex(RuntimeError, "budget_exhausted"):
            PROOF.assert_discovery(not_budget, expect_complete=False, require_budget=True)

    def test_provenance_accepts_sha_or_client_head_and_refuses_a_branch(self) -> None:
        def job(resolved, commit_provenance, kind="git"):
            return {
                "result": {
                    "source": {"kind": kind, "files": 0},
                    "provenance": {
                        "resolved_commit": resolved,
                        "commit_provenance": commit_provenance,
                        "engines": [
                            {
                                "family": "duplication",
                                "contract": "coding.duplication/6",
                            }
                        ],
                    },
                }
            }

        sha = "0123456789abcdef0123456789abcdef01234567"
        self.assertEqual(PROOF.assert_provenance(job(sha, "job_result"))["resolved_commit"], sha)
        self.assertEqual(
            PROOF.assert_provenance(job(None, "client_head", "upload"))["commit_provenance"],
            "client_head",
        )
        inline = job(None, None, "inline")
        self.assertIsNone(PROOF.assert_provenance(inline)["resolved_commit"])
        # The coding worker rewrites workspace sources to upload with client_head; a terminal
        # result reporting kind workspace is outside that contract.
        with self.assertRaisesRegex(RuntimeError, "workspace.*upload"):
            PROOF.assert_provenance(job(None, None, "workspace"))
        with self.assertRaisesRegex(RuntimeError, "workspace.*upload"):
            PROOF.assert_provenance(job(None, "client_head", "workspace"))
        with self.assertRaisesRegex(RuntimeError, "40-hex"):
            PROOF.assert_provenance(job("release/not-a-sha", "job_result"))
        with self.assertRaisesRegex(RuntimeError, "resolved_commit"):
            PROOF.assert_provenance(job(None, "job_result"))
        with self.assertRaisesRegex(RuntimeError, "job_result"):
            PROOF.assert_provenance(job(sha, "client_head"))
        with self.assertRaisesRegex(RuntimeError, "client_head"):
            PROOF.assert_provenance(job(None, None, "upload"))
        with self.assertRaisesRegex(RuntimeError, "invented"):
            PROOF.assert_provenance(job(sha, "job_result", "inline"))
        with self.assertRaisesRegex(RuntimeError, "not None"):
            PROOF.assert_provenance(job(None, "client_head", "inline"))

    def test_store_payload_and_result_fields_are_aligned(self) -> None:
        payload = PROOF.duplication_store_payload(
            "job-1", project_id="p1", card_id="c1"
        )
        self.assertEqual(payload["job_id"], "job-1")
        self.assertEqual(payload["kind"], "duplication_report")
        self.assertEqual(payload["card_id"], "c1")
        stored = PROOF.store_result_fields(
            {"output": {"document_id": "doc-1", "sha256": "A" * 64, "bytes": 12}}
        )
        self.assertEqual(stored["document_id"], "doc-1")
        self.assertEqual(stored["sha256"], "a" * 64)
        self.assertEqual(stored["bytes"], 12)
        from_doc = PROOF.store_result_fields(
            {"document": {"id": "doc-2", "content_hash": "b" * 64, "size_bytes": 5}}
        )
        self.assertEqual(from_doc["document_id"], "doc-2")
        self.assertEqual(from_doc["sha256"], "b" * 64)

    # @verify=CODDUP6.ROLLOUT
    def test_rollout_evidence_check_accepts_a_complete_record(self) -> None:
        doc = {
            "unit": "conveyor#3061",
            "verify": "CODDUP6.ROLLOUT",
            "passed": True,
            "coding_job_id": "11111111-1111-4111-8111-111111111111",
            "artifact_document_id": "22222222-2222-4222-8222-222222222222",
            "artifact_sha256": "a" * 64,
            "artifact_content_hash": "a" * 64,
            "engine": COMPLETE_DUPLICATION["engine"],
            "discovery": COMPLETE_DISCOVERY,
            "meta_discovery": {"complete": True, "budget_exhausted": False, "cursor": None},
            "provenance": {
                "resolved_commit": "0123456789abcdef0123456789abcdef01234567",
                "commit_provenance": "job_result",
            },
        }
        import contextlib
        import io

        def quiet_check(record: dict) -> int:
            with (
                contextlib.redirect_stdout(io.StringIO()),
                contextlib.redirect_stderr(io.StringIO()),
            ):
                return PROOF.check_rollout_evidence(record)

        self.assertEqual(quiet_check(doc), 0)
        budget_doc = {
            **doc,
            "discovery": {
                "complete": False,
                "budget_exhausted": True,
                "cursor": "pair-ordinal:1",
            },
            "meta_discovery": {
                "complete": False,
                "budget_exhausted": True,
                "cursor": "pair-ordinal:1",
            },
        }
        self.assertEqual(quiet_check(budget_doc), 0)
        hidden = {
            **budget_doc,
            "meta_discovery": {
                "complete": False,
                "budget_exhausted": False,
                "cursor": None,
            },
        }
        self.assertEqual(quiet_check(hidden), 1)


if __name__ == "__main__":
    unittest.main()
