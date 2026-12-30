#!/usr/bin/env python3
"""#2785 — the grants loop of scripts/ci/apply-agent-wiring.py stays version-honest.

@verify=AGWIRE.3.3 — a stale binding pinned to an older toolkit version is retired and
recreated at the latest published version; an already-latest binding is untouched; the
resolved tool set comes from the binding's pinned version only; a wrong ceiling still fails.

@verify=WIRE.2 — a `pending_live: true` declaration is recorded as pending (with its sorted
expected_tools and skipped reason) without creating or retiring a binding or mutating the
agent, while the active grants in the same declaration still apply at the latest version.
"""

from __future__ import annotations

import contextlib
import copy
import importlib.util
import io
import pathlib
import sys
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[3]


def load(name: str, path: pathlib.Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return module


WIRING = load("apply_agent_wiring", ROOT / "scripts" / "ci" / "apply-agent-wiring.py")


class FakeConveyor:
    """An in-memory action surface the grants loop can drive without a cluster."""

    def __init__(self, tools: list[dict], agents: dict[str, dict], bindings: list[dict]):
        self.tools = tools
        self.agents = {row["id"]: copy.deepcopy(row) for row in agents.values()}
        self.bindings = copy.deepcopy(bindings)
        self.calls: list[tuple[str, dict]] = []
        self.next_id = 1

    def __call__(self, action: str, payload: dict) -> dict:
        self.calls.append((action, copy.deepcopy(payload)))
        if action == "tools.list":
            page = payload.get("page") or {}
            cursor = page.get("cursor")
            limit = page.get("limit", 50)
            offset = int(cursor) if cursor is not None else 0
            rows = self.tools[offset : offset + limit]
            next_offset = offset + len(rows)
            next_cursor = str(next_offset) if next_offset < len(self.tools) else None
            return {"output": {"items": rows, "next_cursor": next_cursor}}
        if action == "capability_agents.get":
            agent = self.agents[payload["agent_id"]]
            return {"output": copy.deepcopy(agent)}
        if action == "capability_agents.update":
            agent = self.agents[payload["agent_id"]]
            if payload.get("_version") != agent["version"]:
                raise AssertionError("stale _version on capability_agents.update")
            if "allowed_actions" in payload:
                agent["allowed_actions"] = list(payload["allowed_actions"])
            if "params" in payload:
                agent["params"] = dict(payload["params"])
            agent["version"] += 1
            return {"output": copy.deepcopy(agent)}
        if action == "tool_bindings.list":
            items = [
                row
                for row in self.bindings
                if row.get("capability_agent_id") == payload.get("capability_agent_id")
                and (payload.get("enabled") is None or row.get("enabled") is payload.get("enabled"))
            ]
            return {"output": {"items": copy.deepcopy(items)}}
        if action == "tool_bindings.retire":
            binding = next(row for row in self.bindings if row["id"] == payload["id"])
            if payload.get("_version") != binding["version"]:
                raise AssertionError("stale _version on tool_bindings.retire")
            binding["enabled"] = False
            binding["version"] += 1
            return {"output": copy.deepcopy(binding)}
        if action == "tool_bindings.create":
            toolkit = payload["toolkit_key"]
            versions = [row["toolkit_version"] for row in self.tools if row["toolkit"] == toolkit]
            if "toolkit_version" in payload:
                version = payload["toolkit_version"]
            else:
                version = max(versions)
            binding = {
                "id": f"binding-{self.next_id}",
                "capability_agent_id": payload["capability_agent_id"],
                "toolkit_key": toolkit,
                "toolkit_version": version,
                "effect_ceiling": payload.get("effect_ceiling", "read"),
                "enabled": True,
                "version": 1,
            }
            self.next_id += 1
            self.bindings.append(binding)
            return {"output": copy.deepcopy(binding)}
        raise AssertionError(f"unexpected action {action}")

    def actions(self) -> list[str]:
        return [action for action, _ in self.calls]


def tools_for(toolkit: str, version: int, tools: dict[str, str]) -> list[dict]:
    return [
        {
            "toolkit": toolkit,
            "toolkit_version": version,
            "tool": tool,
            "effect": effect,
        }
        for tool, effect in sorted(tools.items())
    ]


def grant(toolkit: str, ceiling: str, expected_tools: list[str]) -> dict:
    return {
        "grants": [
            {
                "agent_key": "architect",
                "toolkit_key": toolkit,
                "effect_ceiling": ceiling,
                "expected_tools": expected_tools,
                "credential_alias": None,
                "namespace": None,
            }
        ]
    }


def agents() -> dict[str, dict]:
    return {
        "architect": {
            "id": "agent-1",
            "key": "architect",
            "allowed_actions": ["tools.call"],
            "version": 1,
        }
    }


def binding(
    toolkit: str,
    version: int,
    ceiling: str = "write",
    binding_id: str = "binding-old",
    row_version: int = 7,
) -> dict:
    return {
        "id": binding_id,
        "capability_agent_id": "agent-1",
        "toolkit_key": toolkit,
        "toolkit_version": version,
        "effect_ceiling": ceiling,
        "enabled": True,
        "version": row_version,
    }


def run(
    fake: FakeConveyor,
    declaration: dict,
    agents_map: dict[str, dict] | None = None,
) -> tuple[list[dict], str]:
    stderr = io.StringIO()
    with contextlib.redirect_stderr(stderr):
        recorded = WIRING.apply_grants(
            fake, agents() if agents_map is None else agents_map, declaration
        )
    return recorded, stderr.getvalue()


class ApplyAgentWiringGrantTests(unittest.TestCase):
    def test_stale_binding_is_retired_and_recreated_at_latest(self) -> None:
        """@verify=COD-DUP5-REBIND — a stale pinned coding binding is retired and recreated at
        the latest published toolkit version with the grant's expected tools."""
        tools = tools_for("coding", 1, {"legacy": "read"}) + tools_for(
            "coding", 2, {"jobs_get": "read", "jobs_create": "write"}
        )
        fake = FakeConveyor(tools, agents(), [binding("coding", 1, "write")])
        declaration = grant("coding", "write", ["jobs_create", "jobs_get"])

        recorded, _ = run(fake, declaration)

        self.assertEqual(fake.actions().count("tool_bindings.retire"), 1)
        self.assertEqual(fake.actions().count("tool_bindings.create"), 1)
        retire = next(payload for action, payload in fake.calls if action == "tool_bindings.retire")
        self.assertEqual(retire, {"id": "binding-old", "_version": 7})
        create = next(payload for action, payload in fake.calls if action == "tool_bindings.create")
        self.assertEqual(create["toolkit_key"], "coding")
        self.assertEqual(create["toolkit_version"], 2)
        self.assertEqual(create["effect_ceiling"], "write")
        self.assertEqual(recorded[0]["toolkit_version"], 2)
        self.assertEqual(recorded[0]["resolved_tools"], ["jobs_create", "jobs_get"])
        old = next(row for row in fake.bindings if row["id"] == "binding-old")
        self.assertFalse(old["enabled"])
        enabled = [row for row in fake.bindings if row["enabled"]]
        self.assertEqual(len(enabled), 1)
        self.assertEqual(enabled[0]["toolkit_version"], 2)

        # Idempotent: a second pass keeps the latest binding untouched.
        prior_calls = len(fake.calls)
        recorded_again, _ = run(fake, declaration)
        self.assertEqual(fake.actions()[prior_calls:], ["tools.list", "capability_agents.get", "tool_bindings.list"])
        self.assertEqual(recorded_again[0]["binding_id"], recorded[0]["binding_id"])

    def test_already_latest_binding_is_untouched(self) -> None:
        tools = tools_for("coding", 2, {"jobs_get": "read"})
        latest_binding = binding("coding", 2, "read", binding_id="binding-latest", row_version=4)
        fake = FakeConveyor(tools, agents(), [latest_binding])
        declaration = grant("coding", "read", ["jobs_get"])

        recorded, _ = run(fake, declaration)

        self.assertEqual(fake.actions(), ["tools.list", "capability_agents.get", "tool_bindings.list"])
        self.assertEqual(recorded[0]["binding_id"], "binding-latest")
        self.assertEqual(recorded[0]["toolkit_version"], 2)

    def test_resolved_tools_come_from_pinned_version_only(self) -> None:
        # Version 1 carries a tool that version 2 dropped: aggregating across versions would
        # resolve both and false-pass against the declaration, which names only version 2's set.
        tools = tools_for("coding", 1, {"dropped_tool": "read", "legacy_write": "write"}) + tools_for(
            "coding", 2, {"new_read": "read"}
        )
        fake = FakeConveyor(tools, agents(), [binding("coding", 2, "write", binding_id="binding-v2")])
        declaration = grant("coding", "write", ["new_read"])

        recorded, _ = run(fake, declaration)

        self.assertEqual(recorded[0]["resolved_tools"], ["new_read"])
        self.assertNotIn("tool_bindings.create", fake.actions())
        self.assertNotIn("tool_bindings.retire", fake.actions())

    def test_ceiling_mismatch_still_fails_without_mutation(self) -> None:
        tools = tools_for("coding", 2, {"jobs_get": "read"})
        fake = FakeConveyor(tools, agents(), [binding("coding", 2, "read", binding_id="binding-latest")])
        declaration = grant("coding", "write", ["jobs_get"])

        with self.assertRaises(SystemExit) as caught:
            run(fake, declaration)

        self.assertEqual(caught.exception.code, 1)
        self.assertNotIn("tool_bindings.retire", fake.actions())
        self.assertNotIn("tool_bindings.create", fake.actions())

    def test_missing_binding_is_created_at_latest(self) -> None:
        tools = tools_for("coding", 1, {"old": "read"}) + tools_for("coding", 2, {"new": "read"})
        fake = FakeConveyor(tools, agents(), [])
        declaration = grant("coding", "read", ["new"])

        recorded, _ = run(fake, declaration)

        create = next(payload for action, payload in fake.calls if action == "tool_bindings.create")
        self.assertEqual(create["toolkit_version"], 2)
        self.assertEqual(recorded[0]["toolkit_version"], 2)
        self.assertEqual(recorded[0]["resolved_tools"], ["new"])

    def test_tool_catalogue_pages_are_followed(self) -> None:
        tools = tools_for("coding", 1, {"old": "read"}) + tools_for(
            "coding", 2, {"new_a": "read", "new_b": "read"}
        )
        fake = FakeConveyor(tools, agents(), [])
        # Force pagination: three rows, limit 2 -> page 1 holds only version 1 rows.
        fake.tools = tools
        original = fake.__call__

        def paged(action: str, payload: dict) -> dict:
            if action == "tools.list":
                fake.calls.append((action, copy.deepcopy(payload)))
                page = payload.get("page") or {}
                limit = 2
                cursor = page.get("cursor")
                offset = int(cursor) if cursor is not None else 0
                rows = fake.tools[offset : offset + limit]
                next_offset = offset + len(rows)
                next_cursor = str(next_offset) if next_offset < len(fake.tools) else None
                return {"output": {"items": rows, "next_cursor": next_cursor}}
            return original(action, payload)

        declaration = grant("coding", "read", ["new_a", "new_b"])
        recorded = WIRING.apply_grants(paged, agents(), declaration)

        self.assertEqual(recorded[0]["toolkit_version"], 2)
        self.assertEqual(recorded[0]["resolved_tools"], ["new_a", "new_b"])

    def test_created_binding_at_wrong_version_fails_clearly(self) -> None:
        tools = tools_for("coding", 1, {"old": "read"}) + tools_for("coding", 2, {"new": "read"})
        fake = FakeConveyor(tools, agents(), [])
        original = fake.__call__

        def stale_create(action: str, payload: dict) -> dict:
            if action == "tool_bindings.create":
                payload = dict(payload)
                payload["toolkit_version"] = 1
            return original(action, payload)

        declaration = grant("coding", "read", ["new"])
        stderr = io.StringIO()
        with contextlib.redirect_stderr(stderr):
            with self.assertRaises(SystemExit) as caught:
                WIRING.apply_grants(stale_create, agents(), declaration)
        self.assertEqual(caught.exception.code, 1)
        self.assertIn("latest published version", stderr.getvalue())

    def test_pending_live_grant_is_recorded_pending_without_touching_bindings(self) -> None:
        """@verify=WIRE.2 — pending_live recorded pending; active coding grant still applies."""
        tools = (
            tools_for("coding", 1, {"legacy": "read"})
            + tools_for("coding", 2, {"jobs_get": "read", "jobs_create": "write"})
            + tools_for("media_production", 1, {"media_analyse": "read", "media_render": "spend"})
        )
        architect = agents()["architect"]
        media_producer = {
            "id": "agent-media",
            "key": "media_producer",
            "allowed_actions": ["studio.run"],
            "version": 3,
        }
        agent_map = {"architect": architect, "media_producer": media_producer}
        fake = FakeConveyor(tools, agent_map, [])
        declaration = {
            "grants": [
                {
                    "agent_key": "architect",
                    "toolkit_key": "coding",
                    "effect_ceiling": "write",
                    "expected_tools": ["jobs_create", "jobs_get"],
                    "credential_alias": None,
                    "namespace": None,
                },
                {
                    "agent_key": "media_producer",
                    "toolkit_key": "media_production",
                    "effect_ceiling": "spend",
                    "expected_tools": ["media_render", "media_analyse"],
                    "credential_alias": None,
                    "namespace": None,
                    "pending_live": True,
                },
            ]
        }

        recorded, _ = run(fake, declaration, agent_map)

        by_agent = {row["agent_key"]: row for row in recorded}
        self.assertEqual(
            by_agent["media_producer"],
            {
                "agent_key": "media_producer",
                "agent_id": "agent-media",
                "toolkit_key": "media_production",
                "effect_ceiling": "spend",
                "expected_tools": ["media_analyse", "media_render"],
                "pending_live": True,
                "skipped": "the toolkit is draft until its dated live serve-route receipt exists",
            },
        )
        # No binding was created or retired for the pending toolkit (or at all).
        self.assertEqual(
            sorted(
                (action, payload.get("toolkit_key"))
                for action, payload in fake.calls
                if action in ("tool_bindings.create", "tool_bindings.retire")
            ),
            [("tool_bindings.create", "coding")],
        )
        self.assertEqual([row["toolkit_key"] for row in fake.bindings], ["coding"])
        # The pending grant did not mutate its agent.
        self.assertEqual(
            fake.agents["agent-media"],
            {
                "id": "agent-media",
                "key": "media_producer",
                "allowed_actions": ["studio.run"],
                "version": 3,
            },
        )
        self.assertNotIn("capability_agents.update", fake.actions())
        # The active coding grant still applied at the latest published version.
        active = by_agent["architect"]
        self.assertEqual(active["toolkit_version"], 2)
        self.assertEqual(active["resolved_tools"], ["jobs_create", "jobs_get"])
        create = next(payload for action, payload in fake.calls if action == "tool_bindings.create")
        self.assertEqual(create["toolkit_key"], "coding")
        self.assertEqual(create["toolkit_version"], 2)


class FakeConvener:
    """An in-memory action surface for the convener-wiring loop (same pattern as FakeConveyor)."""

    def __init__(
        self,
        jobs: list[dict],
        bindings: list[dict],
        approvals: list[dict] | None = None,
    ):
        self.jobs = copy.deepcopy(jobs)
        self.bindings = copy.deepcopy(bindings)
        self.approvals = copy.deepcopy(approvals or [])
        self.calls: list[tuple[str, dict]] = []
        self.next_id = 1
        self.clock = 0

    def _tick(self) -> str:
        self.clock += 1
        return f"2026-12-18T10:{self.clock // 60:02d}:{self.clock % 60:02d}Z"

    def __call__(self, action: str, payload: dict) -> dict:
        self.calls.append((action, copy.deepcopy(payload)))
        if action == "job_bindings.list":
            items = [row for row in self.bindings if row.get("job_id") == payload["job_id"]]
            # `job_bindings.list` is newest first, like the store's created_at DESC order.
            items.sort(key=lambda row: row.get("created_at") or "", reverse=True)
            return {"output": copy.deepcopy(items)}
        if action == "job_bindings.create":
            binding_id = f"binding-{self.next_id}"
            self.next_id += 1
            binding = {
                "id": binding_id,
                "job_id": payload["job_id"],
                "release_id": payload["release_id"],
                "release_hash": "release-hash",
                "executor_kind": payload["executor_kind"],
                "status": "draft",
                "meta": copy.deepcopy(payload.get("meta") or {}),
                "created_at": self._tick(),
            }
            for field in ("process_id", "capability_agent_id", "capability_id"):
                if payload.get(field):
                    binding[field] = payload[field]
            self.bindings.append(binding)
            # The action opens the activation gate; this script never decides it.
            self.approvals.insert(
                0,
                {
                    "id": f"approval-{len(self.approvals) + 1}",
                    "gate": "job_bindings.create",
                    "status": "pending",
                    "description": (
                        f"Activate job binding {binding_id} — "
                        f"{payload['executor_kind']} on release release-hash"
                    ),
                },
            )
            return {"output": copy.deepcopy(binding)}
        if action == "approvals.list":
            if "page" in payload:
                raise AssertionError(
                    "approvals.list flattens PageIn; a nested `page` is ignored by the action"
                )
            items = list(self.approvals)
            if payload.get("status") is not None:
                items = [row for row in items if row.get("status") == payload["status"]]
            cursor = payload.get("cursor")
            limit = payload.get("limit", 50)
            offset = int(cursor) if cursor is not None else 0
            page = items[offset : offset + limit]
            next_offset = offset + len(page)
            next_cursor = str(next_offset) if next_offset < len(items) else None
            return {"output": {"items": copy.deepcopy(page), "next_cursor": next_cursor}}
        if action == "job_catalogue.list":
            if "page" in payload:
                raise AssertionError(
                    "job_catalogue.list flattens PageIn; a nested `page` is ignored by the action"
                )
            return {"output": {"items": copy.deepcopy(self.jobs)}}
        raise AssertionError(f"unexpected action {action}")

    def actions(self) -> list[str]:
        return [action for action, _ in self.calls]


def convener_agents() -> dict[str, dict]:
    return {
        "project_manager": {
            "key": "project_manager",
            "convener_meeting_types": ["project_definition"],
        }
    }


def convener_jobs() -> list[dict]:
    return [{"id": "job-pm", "key": "project_manager", "status": "active"}]


def convener_binding(
    binding_id: str = "binding-old",
    *,
    status: str = "active",
    meta: dict | None = None,
    created_at: str = "2026-12-18T09:00:00Z",
    capability_agent_id: str | None = "agent-pm",
) -> dict:
    row = {
        "id": binding_id,
        "job_id": "job-pm",
        "release_id": "release-1",
        "release_hash": "release-hash",
        "executor_kind": "internal_agent",
        "status": status,
        "meta": copy.deepcopy(meta) if meta is not None else {},
        "created_at": created_at,
    }
    if capability_agent_id is not None:
        row["capability_agent_id"] = capability_agent_id
    return row


def convener_gate(
    binding_id: str,
    *,
    approval_id: str = "approval-gate",
    status: str = "pending",
    gate: str = "job_bindings.create",
) -> dict:
    return {
        "id": approval_id,
        "gate": gate,
        "status": status,
        "description": f"Activate job binding {binding_id} — internal_agent on release release-hash",
    }


def wire(fake: FakeConvener, role_agents: dict[str, dict] | None = None) -> list[dict]:
    return WIRING.apply_convener_wiring(
        fake,
        convener_agents() if role_agents is None else role_agents,
        fake.jobs,
    )


class ConvenerMetaTests(unittest.TestCase):
    def test_meta_convenes_canonical_shapes(self) -> None:
        self.assertTrue(
            WIRING.meta_convenes({"convener_meeting_types": ["project_definition"]}, ["project_definition"])
        )
        self.assertTrue(
            WIRING.meta_convenes({"convener_meeting_types": "project_definition"}, ["project_definition"])
        )
        self.assertTrue(
            WIRING.meta_convenes({"convener_meeting_types": "*"}, ["project_definition"])
        )
        self.assertTrue(
            WIRING.meta_convenes({"convener_meeting_types": ["other", "*"]}, ["project_definition"])
        )
        self.assertFalse(
            WIRING.meta_convenes({"convener_meeting_types": ["other"]}, ["project_definition"])
        )
        self.assertFalse(WIRING.meta_convenes(None, ["project_definition"]))
        self.assertFalse(WIRING.meta_convenes({"authority": 7}, ["project_definition"]))

    def test_meta_convenes_rejects_blank_or_non_string_types_even_with_wildcard(self) -> None:
        """@verify: the store rejects a blank looked-up kind before the wildcard check."""
        for meta in [
            {"convener_meeting_types": "*"},
            {"convener_meeting_types": ["*"]},
            {"convener_meeting_types": "project_definition"},
            {"authority": "*"},
        ]:
            for kind in ["", "   ", None, 7]:
                with self.subTest(meta=meta, kind=kind):
                    self.assertFalse(WIRING.meta_convenes(meta, [kind]))
        # One blank kind in the list fails the whole check, even when the rest match.
        self.assertFalse(
            WIRING.meta_convenes(
                {"convener_meeting_types": "*"},
                ["project_definition", "   "],
            )
        )

    def test_meta_convenes_legacy_authority_fallback(self) -> None:
        """@verify: legacy `meta.authority` names the meeting type only when canonical is absent."""
        self.assertTrue(
            WIRING.meta_convenes({"authority": "project_definition"}, ["project_definition"])
        )
        self.assertTrue(
            WIRING.meta_convenes(
                {"authority": ["cards.create", "project_definition"]}, ["project_definition"]
            )
        )
        self.assertTrue(WIRING.meta_convenes({"authority": "*"}, ["project_definition"]))
        self.assertFalse(
            WIRING.meta_convenes({"authority": ["cards.create"]}, ["project_definition"])
        )
        # When the canonical field is present, the legacy authority is authoritative-ignored.
        self.assertFalse(
            WIRING.meta_convenes(
                {
                    "convener_meeting_types": ["other"],
                    "authority": ["project_definition"],
                },
                ["project_definition"],
            )
        )
        # Present-but-empty canonical also blocks the fallback, like the store.
        self.assertFalse(
            WIRING.meta_convenes(
                {"convener_meeting_types": [], "authority": "project_definition"},
                ["project_definition"],
            )
        )

    def test_merged_convener_meta_unions_and_preserves_other_keys(self) -> None:
        original = {
            "authority": ["cards.create", "project_requests.definition_start"],
            "meta_role": "pm",
            "department_scope": ["project office"],
            "convener_meeting_types": ["other_meeting", "project_definition"],
        }
        merged = WIRING.merged_convener_meta(original, ["project_definition", "second_meeting"])
        self.assertEqual(
            merged,
            {
                "authority": ["cards.create", "project_requests.definition_start"],
                "meta_role": "pm",
                "department_scope": ["project office"],
                "convener_meeting_types": [
                    "other_meeting",
                    "project_definition",
                    "second_meeting",
                ],
            },
        )
        # The caller's meta is not mutated.
        self.assertEqual(
            original["convener_meeting_types"], ["other_meeting", "project_definition"]
        )

    def test_merged_convener_meta_handles_string_and_absent_shapes(self) -> None:
        self.assertEqual(
            WIRING.merged_convener_meta(
                {"convener_meeting_types": "legacy_meeting", "meta_role": "pm"},
                ["project_definition"],
            ),
            {"convener_meeting_types": ["legacy_meeting", "project_definition"], "meta_role": "pm"},
        )
        self.assertEqual(
            WIRING.merged_convener_meta({"meta_role": "pm"}, ["project_definition", "x"]),
            {"meta_role": "pm", "convener_meeting_types": ["project_definition", "x"]},
        )
        self.assertEqual(
            WIRING.merged_convener_meta(None, ["project_definition"]),
            {"convener_meeting_types": ["project_definition"]},
        )
        # Duplicate declared types are not repeated.
        self.assertEqual(
            WIRING.merged_convener_meta(
                {"convener_meeting_types": "project_definition"},
                ["project_definition", "project_definition"],
            ),
            {"convener_meeting_types": ["project_definition"]},
        )

    def test_meta_convenes_compares_names_trimmed(self) -> None:
        """@verify: padded meeting-type names match on both sides (CD-5.7)."""
        # Hand-written padded meta (canonical list and string shapes).
        self.assertTrue(
            WIRING.meta_convenes(
                {"convener_meeting_types": ["  project_definition  "]},
                ["project_definition"],
            )
        )
        self.assertTrue(
            WIRING.meta_convenes(
                {"convener_meeting_types": " project_definition "},
                [" project_definition "],
            )
        )
        # Legacy authority padded on both sides.
        self.assertTrue(
            WIRING.meta_convenes(
                {"authority": ["cards.create", " programme_definition "]},
                ["programme_definition"],
            )
        )
        # Blank entries never match.
        self.assertFalse(
            WIRING.meta_convenes({"convener_meeting_types": ["   "]}, ["project_definition"])
        )

    def test_merged_convener_meta_unions_legacy_authority_meeting_types(self) -> None:
        """@verify: legacy `meta.authority` meeting types join the canonical list (CD-5.8)."""
        original = {
            "authority": [
                "cards.create",
                "project_requests.definition_start",
                "project_definition",
                "programme_definition",
                "project_definition",
            ],
            "meta_role": "pm",
        }
        merged = WIRING.merged_convener_meta(original, ["project_definition", "second_meeting"])
        self.assertEqual(
            merged,
            {
                "authority": [
                    "cards.create",
                    "project_requests.definition_start",
                    "project_definition",
                    "programme_definition",
                    "project_definition",
                ],
                "meta_role": "pm",
                "convener_meeting_types": [
                    "project_definition",
                    "programme_definition",
                    "second_meeting",
                ],
            },
        )
        # Legacy authority is preserved untouched and the caller's dict is not mutated.
        self.assertEqual(
            original["authority"],
            [
                "cards.create",
                "project_requests.definition_start",
                "project_definition",
                "programme_definition",
                "project_definition",
            ],
        )
        # Deterministic order when canonical is absent: legacy authority names, then declared.
        self.assertEqual(
            WIRING.merged_convener_meta({"authority": " programme_definition "}, ["project_definition"]),
            {
                "convener_meeting_types": ["programme_definition", "project_definition"],
                "authority": " programme_definition ",
            },
        )
        # When canonical is present it is authoritative: legacy authority names are NOT harvested,
        # preserving order existing canonical then declared.
        self.assertEqual(
            WIRING.merged_convener_meta(
                {
                    "convener_meeting_types": ["other_meeting"],
                    "authority": " programme_definition ",
                },
                ["project_definition"],
            ),
            {
                "convener_meeting_types": ["other_meeting", "project_definition"],
                "authority": " programme_definition ",
            },
        )
        # Legacy wildcard authority (canonical absent) is carried into the canonical wildcard.
        self.assertEqual(
            WIRING.merged_convener_meta({"authority": "*"}, ["project_definition"]),
            {"authority": "*", "convener_meeting_types": ["*", "project_definition"]},
        )

    def test_merged_convener_meta_canonical_list_is_not_widened_by_legacy_authority(self) -> None:
        """@verify: a dual-key binding keeps only its canonical list (authority: "*" ignored)."""
        self.assertEqual(
            WIRING.merged_convener_meta(
                {
                    "convener_meeting_types": ["project_definition"],
                    "authority": "*",
                },
                ["project_definition"],
            ),
            {
                "convener_meeting_types": ["project_definition"],
                "authority": "*",
            },
        )
        # A present-but-empty canonical list still blocks the legacy wildcard harvest.
        merged_empty = WIRING.merged_convener_meta(
            {"convener_meeting_types": [], "authority": "*"},
            ["project_definition"],
        )
        self.assertEqual(
            merged_empty,
            {"convener_meeting_types": ["project_definition"], "authority": "*"},
        )
        self.assertFalse(WIRING.meta_convenes(merged_empty, ["unrelated_meeting"]))

    def test_merged_convener_meta_does_not_widen_a_malformed_canonical_value(self) -> None:
        """@verify: a present-but-malformed canonical value is never widened to a declared list."""
        for malformed in (7, {"x": 1}, None, True):
            meta = {"convener_meeting_types": malformed, "authority": "*"}
            merged = WIRING.merged_convener_meta(meta, ["project_definition"])
            self.assertEqual(merged, meta)
            self.assertFalse(WIRING.meta_convenes(merged, ["project_definition"]))

    def test_script_produced_meta_and_hand_written_padded_meta_convene(self) -> None:
        """@verify: script-produced (merged) and hand-written padded meta convene (CD-5.7)."""
        produced = WIRING.merged_convener_meta(
            {"authority": ["cards.create", " programme_definition "]},
            ["project_definition"],
        )
        self.assertEqual(
            produced["convener_meeting_types"],
            ["programme_definition", "project_definition"],
        )
        self.assertTrue(WIRING.meta_convenes(produced, ["project_definition", "programme_definition"]))
        self.assertFalse(WIRING.meta_convenes(produced, ["unrelated_meeting"]))
        produced_canonical = WIRING.merged_convener_meta(
            {"convener_meeting_types": [" project_definition "]},
            [" programme_definition "],
        )
        self.assertEqual(
            produced_canonical["convener_meeting_types"],
            ["project_definition", "programme_definition"],
        )
        self.assertTrue(
            WIRING.meta_convenes(
                produced_canonical,
                ["project_definition", " programme_definition "],
            )
        )
        # Hand-written padded meta (canonical list and legacy authority) stays accepted.
        hand_written = {
            "convener_meeting_types": [" project_definition ", "  programme_definition"],
        }
        self.assertTrue(WIRING.meta_convenes(hand_written, ["project_definition"]))
        self.assertTrue(WIRING.meta_convenes(hand_written, ["programme_definition"]))
        self.assertTrue(
            WIRING.meta_convenes({"authority": " project_definition "}, ["project_definition"])
        )


class ApplyConvenerWiringTests(unittest.TestCase):
    def test_noop_when_active_binding_already_convenes(self) -> None:
        fake = FakeConvener(
            convener_jobs(),
            [
                convener_binding(
                    "binding-live",
                    meta={
                        "authority": ["cards.create"],
                        "meta_role": "pm",
                        "convener_meeting_types": ["project_definition"],
                    },
                )
            ],
        )

        recorded = wire(fake)

        self.assertEqual(
            recorded,
            [
                {
                    "agent_key": "project_manager",
                    "job_key": "project_manager",
                    "status": "active",
                    "binding_id": "binding-live",
                    "convener_meeting_types": ["project_definition"],
                }
            ],
        )
        self.assertNotIn("job_bindings.create", fake.actions())
        self.assertEqual(fake.actions(), ["job_bindings.list"])

    def test_legacy_authority_binding_is_treated_as_already_convening(self) -> None:
        fake = FakeConvener(
            convener_jobs(),
            [convener_binding("binding-legacy", meta={"authority": "project_definition"})],
        )

        recorded = wire(fake)

        self.assertEqual(recorded[0]["status"], "active")
        self.assertEqual(recorded[0]["binding_id"], "binding-legacy")
        self.assertNotIn("job_bindings.create", fake.actions())

    def test_successor_is_created_with_merged_meta_and_gate_reported(self) -> None:
        fake = FakeConvener(
            convener_jobs(),
            [
                convener_binding(
                    "binding-active",
                    meta={
                        "authority": ["cards.create", "surfaces.show"],
                        "meta_role": "pm",
                        "department_scope": ["project office"],
                        "convener_meeting_types": ["other_meeting"],
                    },
                )
            ],
        )

        recorded = wire(fake)

        create = next(payload for action, payload in fake.calls if action == "job_bindings.create")
        self.assertEqual(create["job_id"], "job-pm")
        self.assertEqual(create["release_id"], "release-1")
        self.assertEqual(create["executor_kind"], "internal_agent")
        self.assertEqual(create["capability_agent_id"], "agent-pm")
        self.assertEqual(
            create["meta"],
            {
                "authority": ["cards.create", "surfaces.show"],
                "meta_role": "pm",
                "department_scope": ["project office"],
                "convener_meeting_types": ["other_meeting", "project_definition"],
            },
        )
        self.assertNotIn("status", create)
        self.assertEqual(
            recorded,
            [
                {
                    "agent_key": "project_manager",
                    "job_key": "project_manager",
                    "status": "pending_activation",
                    "binding_id": "binding-1",
                    "supersedes": "binding-active",
                    "approval_id": "approval-1",
                    "convener_meeting_types": ["project_definition"],
                }
            ],
        )
        # The old active binding is untouched and the successor draft opened its gate.
        old = next(row for row in fake.bindings if row["id"] == "binding-active")
        self.assertEqual(old["status"], "active")
        self.assertEqual(old["meta"]["convener_meeting_types"], ["other_meeting"])

        # Idempotent: the second run reuses the pending successor/gate, creating nothing.
        created_count = fake.actions().count("job_bindings.create")
        again = wire(fake)
        self.assertEqual(fake.actions().count("job_bindings.create"), created_count)
        self.assertEqual(again, recorded)

    def test_successor_carries_legacy_authority_meeting_types_into_canonical(self) -> None:
        fake = FakeConvener(
            convener_jobs(),
            [
                convener_binding(
                    "binding-legacy",
                    meta={
                        "authority": [
                            "cards.create",
                            "project_requests.definition_start",
                            " programme_definition ",
                        ]
                    },
                )
            ],
        )

        recorded = wire(fake)

        create = next(payload for action, payload in fake.calls if action == "job_bindings.create")
        self.assertEqual(
            create["meta"],
            {
                "authority": [
                    "cards.create",
                    "project_requests.definition_start",
                    " programme_definition ",
                ],
                "convener_meeting_types": ["programme_definition", "project_definition"],
            },
        )
        self.assertEqual(recorded[0]["status"], "pending_activation")
        self.assertEqual(recorded[0]["supersedes"], "binding-legacy")

    def test_successor_does_not_harvest_legacy_wildcard_when_canonical_list_is_present(self) -> None:
        fake = FakeConvener(
            convener_jobs(),
            [
                convener_binding(
                    "binding-dual",
                    meta={
                        "authority": "*",
                        "convener_meeting_types": ["other_meeting"],
                    },
                )
            ],
        )

        recorded = wire(fake)

        create = next(payload for action, payload in fake.calls if action == "job_bindings.create")
        self.assertEqual(
            create["meta"],
            {
                "authority": "*",
                "convener_meeting_types": ["other_meeting", "project_definition"],
            },
        )
        self.assertEqual(recorded[0]["status"], "pending_activation")
        self.assertEqual(recorded[0]["supersedes"], "binding-dual")

    def test_no_active_binding_is_recorded_without_inventing_one(self) -> None:
        fake = FakeConvener(
            convener_jobs(),
            [
                convener_binding(
                    "binding-draft-other",
                    status="draft",
                    meta={"convener_meeting_types": ["other_meeting"]},
                )
            ],
        )

        recorded = wire(fake)

        self.assertEqual(
            recorded,
            [
                {
                    "agent_key": "project_manager",
                    "job_key": "project_manager",
                    "status": "no_active_binding",
                    "binding_id": None,
                    "convener_meeting_types": ["project_definition"],
                }
            ],
        )
        self.assertNotIn("job_bindings.create", fake.actions())
        self.assertEqual(fake.actions(), ["job_bindings.list"])

    def test_pending_gate_is_reused_idempotently(self) -> None:
        fake = FakeConvener(
            convener_jobs(),
            [
                convener_binding(
                    "binding-active",
                    meta={"meta_role": "pm"},
                    created_at="2026-12-18T09:00:00Z",
                ),
                convener_binding(
                    "binding-pending",
                    status="draft",
                    meta={"meta_role": "pm", "convener_meeting_types": ["project_definition"]},
                    created_at="2026-12-18T09:10:00Z",
                ),
            ],
            # A newer, different binding's pending gate must not be matched.
            approvals=[
                convener_gate("binding-other", approval_id="approval-other", status="pending"),
                convener_gate("binding-pending", approval_id="approval-pending", status="pending"),
            ],
        )

        first = wire(fake)
        second = wire(fake)

        expected = [
            {
                "agent_key": "project_manager",
                "job_key": "project_manager",
                "status": "pending_activation",
                "binding_id": "binding-pending",
                "supersedes": "binding-active",
                "approval_id": "approval-pending",
                "convener_meeting_types": ["project_definition"],
            }
        ]
        self.assertEqual(first, expected)
        self.assertEqual(second, expected)
        self.assertNotIn("job_bindings.create", fake.actions())
        # Every approvals.list call uses the flattened PageIn shape.
        approval_calls = [payload for action, payload in fake.calls if action == "approvals.list"]
        self.assertTrue(approval_calls)
        for payload in approval_calls:
            self.assertNotIn("page", payload)
            self.assertEqual(payload.get("limit"), 200)

    def test_rejected_gate_is_reported_and_not_respawned(self) -> None:
        fake = FakeConvener(
            convener_jobs(),
            [
                convener_binding(
                    "binding-active",
                    meta={"meta_role": "pm"},
                    created_at="2026-12-18T09:00:00Z",
                ),
                convener_binding(
                    "binding-rejected",
                    status="draft",
                    meta={"meta_role": "pm", "convener_meeting_types": ["project_definition"]},
                    created_at="2026-12-18T09:10:00Z",
                ),
            ],
            approvals=[
                convener_gate("binding-other", approval_id="approval-other", status="pending"),
                convener_gate("binding-rejected", approval_id="approval-rejected", status="rejected"),
            ],
        )

        first = wire(fake)
        second = wire(fake)

        expected = [
            {
                "agent_key": "project_manager",
                "job_key": "project_manager",
                "status": "binding_gate_rejected",
                "binding_id": "binding-rejected",
                "supersedes": "binding-active",
                "approval_id": "approval-rejected",
                "convener_meeting_types": ["project_definition"],
            }
        ]
        self.assertEqual(first, expected)
        self.assertEqual(second, expected)
        self.assertNotIn("job_bindings.create", fake.actions())
        # Only the two seeded bindings remain; no successor was respawned after rejection.
        self.assertEqual(
            sorted(row["id"] for row in fake.bindings),
            ["binding-active", "binding-rejected"],
        )


if __name__ == "__main__":
    unittest.main()
