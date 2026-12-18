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


if __name__ == "__main__":
    unittest.main()
