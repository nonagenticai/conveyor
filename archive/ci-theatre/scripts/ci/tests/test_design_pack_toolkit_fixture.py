#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Acceptance harness for conveyor#3438 — design-pack toolkit fixture, narrative and DPT3.1.

@verify=DPTFIX-1.1 every seed toolkit has a matching design-pack fixture row and narrative count
@verify=DPTFIX-1.2 the DPT3.1 harness passes against the seed and runs in the design-pack data checks

The fixture, ribbon and STUDIO-SPEC narrative are checked against the committed seed/toolkits
manifests (no hard-coded count pair), and the DPT3.1 readiness harness is run both on the tree
and on temporary mutated copies whose fixture row changes status or tool count.

Usage:
    python3 -I scripts/ci/tests/test_design_pack_toolkit_fixture.py DPTFIX-1.1
    python3 -I scripts/ci/tests/test_design_pack_toolkit_fixture.py DPTFIX-1.2
Exit 0 when every check for the scenario passes, 1 otherwise.
"""
from __future__ import annotations

import json
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]

ROW_RE = (
    r'\{\s*key:\s*"([^"]+)",\s*version:\s*(\d+),\s*service:\s*"([^"]+)",\s*'
    r'status:\s*"([^"]+)",\s*probe:\s*"([^"]+)",\s*ops:\s*(\d+),\s*'
    r'licence:\s*"([^"]+)",\s*note:\s*"([^"]*)"\s*\}'
)
RIBBON_RE = r'ribbon\("V2 tool estate[^"]*(?:\\"[^"]*)*"\)'
DPT31_COMMAND = "bash scripts/ci/tests/design_pack_readiness_truth.sh DPT3.1"


def seed_manifests(root: Path) -> dict[str, dict]:
    seed: dict[str, dict] = {}
    for path in sorted((root / "seed/toolkits").glob("*.json")):
        data = json.loads(path.read_text(encoding="utf-8"))
        seed[data["key"]] = {
            "service": data["service"],
            "status": data["status"],
            "ops": len(data.get("tools", [])),
        }
    return seed


def parse_fixture(v2: str):
    block = re.search(r"toolkits:\s*\[(.*?)\n\s*\],", v2, re.S)
    if not block:
        return None, ["v2.js F.toolkits fixture not found"]
    rows = re.findall(ROW_RE, block.group(1))
    errors = []
    key_count = block.group(1).count("key:")
    if key_count != len(rows):
        errors.append(f"v2.js F.toolkits has {key_count} key rows but {len(rows)} parsed")
    keys = [row[0] for row in rows]
    dupes = sorted({key for key in keys if keys.count(key) > 1})
    if dupes:
        errors.append(f"v2.js F.toolkits has duplicate keys: {dupes}")
    fixture = {
        row[0]: {
            "version": int(row[1]),
            "service": row[2],
            "status": row[3],
            "ops": int(row[5]),
        }
        for row in rows
    }
    return fixture, errors


def fixture_errors(fixture: dict, seed: dict) -> list[str]:
    errors = []
    if set(fixture) != set(seed):
        errors.append(
            f"v2.js fixture keys ({len(fixture)}) differ from seed ({len(seed)}): "
            f"{sorted(set(fixture) ^ set(seed))}"
        )
    for key in sorted(set(fixture) & set(seed)):
        fv, sv = fixture[key], seed[key]
        if (fv["status"], fv["service"], fv["ops"]) != (sv["status"], sv["service"], sv["ops"]):
            errors.append(f"v2.js fixture {key} is {fv}, seed is {sv}")
    return errors


def narrative_errors(v2: str, spec: str, seed: dict) -> list[str]:
    errors = []
    published = sorted(key for key, value in seed.items() if value["status"] == "published")
    drafts = sorted(key for key, value in seed.items() if value["status"] == "draft")
    unknown = sorted(key for key, value in seed.items() if value["status"] not in ("published", "draft"))
    if unknown:
        errors.append(f"seed manifests carry an unknown status: {unknown}")
    if "jeveration" not in published:
        errors.append("seed has no published jeveration manifest (#3439 / #3572)")
    ribbon_match = re.search(RIBBON_RE, v2)
    if not ribbon_match:
        errors.append("v2.js tools ribbon not found")
    else:
        ribbon = ribbon_match.group(0)
        for needle in ("/tools", f"{len(published)} published", f"{len(drafts)} draft", "github@1", *drafts):
            if needle not in ribbon:
                errors.append(f"v2.js tools ribbon lacks {needle!r}")
    if "## Tool estate" not in spec:
        errors.append("STUDIO-SPEC lacks a ## Tool estate section")
        return errors
    section = spec.split("## Tool estate", 1)[1].split("\n## ", 1)[0]
    for needle in (
        "docs/evidence/t14/toolkit-catalogue.json",
        f"{len(published)} published",
        f"{len(drafts)} draft",
        "37 `github.*`",
    ):
        if needle not in section:
            errors.append(f"STUDIO-SPEC Tool estate lacks {needle!r}")
    for key in sorted(seed):
        if f"`{key}`" not in section:
            errors.append(f"STUDIO-SPEC Tool estate does not name {key!r}")
    for match in re.finditer(r"(\d+)\s+published", section):
        if int(match.group(1)) != len(published):
            errors.append(
                f"STUDIO-SPEC Tool estate states {match.group(0)!r}, seed has {len(published)} published"
            )
    for match in re.finditer(r"(\d+)\s+draft", section):
        if int(match.group(1)) != len(drafts):
            errors.append(
                f"STUDIO-SPEC Tool estate states {match.group(0)!r}, seed has {len(drafts)} draft"
            )
    return errors


def scenario_1() -> tuple[list[str], str]:
    errors: list[str] = []
    v2 = (ROOT / "docs/design/v2.js").read_text(encoding="utf-8")
    spec = (ROOT / "docs/design/STUDIO-SPEC.md").read_text(encoding="utf-8")
    seed = seed_manifests(ROOT)
    if not seed:
        errors.append("no seed/toolkits manifests found")
        return errors, ""
    fixture, parse_errors = parse_fixture(v2)
    errors.extend(parse_errors)
    if fixture is not None:
        errors.extend(fixture_errors(fixture, seed))
    errors.extend(narrative_errors(v2, spec, seed))

    # Mutation control: the row comparison refuses a status or tool-count drift.
    if fixture:
        shared = sorted(set(fixture) & set(seed))
        if shared:
            key = shared[0]
            for label, mutate in (
                (
                    "status",
                    lambda row: row.__setitem__(
                        "status", "draft" if row["status"] == "published" else "published"
                    ),
                ),
                ("tool count", lambda row: row.__setitem__("ops", row["ops"] + 1)),
            ):
                mutated = {k: dict(v) for k, v in fixture.items()}
                mutate(mutated[key])
                if not fixture_errors(mutated, seed):
                    errors.append(
                        f"mutation control: fixture row {key} {label} mismatch was not refused"
                    )
        else:
            errors.append("mutation control: no shared key between fixture and seed")

    published = sum(1 for value in seed.values() if value["status"] == "published")
    drafts = sum(1 for value in seed.values() if value["status"] == "draft")
    message = (
        f"{len(seed)} seed toolkits ({published} published, {drafts} draft) match the v2.js "
        "fixture, ribbon and STUDIO-SPEC Tool estate; mutation controls refused"
    )
    return errors, message


def replace_fixture_field(v2: str, key: str, field: str, value: str) -> tuple[str, bool]:
    match = re.search(r"(toolkits:\s*\[)(.*?)(\n\s*\],)", v2, re.S)
    if not match:
        return v2, False
    block = match.group(2)
    if field == "status":
        pattern = re.compile(
            r'(\{\s*key:\s*"' + re.escape(key) + r'",\s*version:\s*\d+,\s*service:\s*"[^"]+",\s*status:\s*")[^"]+(")'
        )
        new_block, count = pattern.subn(lambda m: m.group(1) + value + m.group(2), block, count=1)
    elif field == "ops":
        pattern = re.compile(
            r'(\{\s*key:\s*"' + re.escape(key) + r'",\s*version:\s*\d+,\s*service:\s*"[^"]+",\s*'
            r'status:\s*"[^"]+",\s*probe:\s*"[^"]+",\s*ops:\s*)\d+'
        )
        new_block, count = pattern.subn(lambda m: m.group(1) + value, block, count=1)
    else:
        return v2, False
    if count != 1:
        return v2, False
    return v2[: match.start(2)] + new_block + v2[match.end(2) :], True


def copy_tree_for_dpt31(tmp: Path) -> None:
    for rel in (
        "docs/design/v2.js",
        "docs/design/STUDIO-SPEC.md",
        "seed/tenant-tool-bindings.json",
        "scripts/ci/tests/design_pack_readiness_truth.sh",
    ):
        dest = tmp / rel
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(ROOT / rel, dest)
    shutil.copytree(ROOT / "seed/toolkits", tmp / "seed/toolkits")


def scenario_2() -> tuple[list[str], str]:
    errors: list[str] = []

    # 1. DPT3.1 passes on the committed seed and fixture.
    result = subprocess.run(
        ["bash", "scripts/ci/tests/design_pack_readiness_truth.sh", "DPT3.1"],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        errors.append(f"DPT3.1 exited {result.returncode}: {(result.stdout + result.stderr).strip()}")
    elif "ok: DPT3.1" not in result.stdout:
        errors.append("DPT3.1 exited 0 without an ok: DPT3.1 line")

    # 2. The design-pack data list (one source) carries the DPT3.1 invocation.
    listed = subprocess.run(
        ["bash", "scripts/ci/design-pack.sh", "--list", "--data"],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if listed.returncode != 0:
        errors.append(
            f"design-pack.sh --list --data exited {listed.returncode}: {listed.stderr.strip()}"
        )
    else:
        lines = [line.strip() for line in listed.stdout.splitlines()]
        hits = lines.count(DPT31_COMMAND)
        if hits != 1:
            errors.append(f"design-pack data list names DPT3.1 {hits} times, want 1 ({DPT31_COMMAND!r})")

    # 3. Mutation control: DPT3.1 refuses a fixture row whose status or tool count drifts from the seed.
    v2_text = (ROOT / "docs/design/v2.js").read_text(encoding="utf-8")
    fixture, parse_errors = parse_fixture(v2_text)
    seed = seed_manifests(ROOT)
    if parse_errors or not fixture:
        errors.extend(parse_errors or ["fixture unavailable for mutation control"])
    elif not seed:
        errors.append("no seed/toolkits manifests found for mutation control")
    else:
        published = sorted(k for k, v in seed.items() if v["status"] == "published")
        if not published:
            errors.append("mutation control: seed has no published toolkit to mutate")
        else:
            key = published[0]
            with tempfile.TemporaryDirectory() as tmpdir:
                tmp = Path(tmpdir)
                copy_tree_for_dpt31(tmp)
                harness = tmp / "scripts/ci/tests/design_pack_readiness_truth.sh"
                baseline = subprocess.run(
                    ["bash", str(harness), "DPT3.1"],
                    cwd=tmp,
                    capture_output=True,
                    text=True,
                )
                if baseline.returncode != 0:
                    errors.append(
                        "mutation control: copied tree baseline DPT3.1 exited "
                        f"{baseline.returncode}: {(baseline.stdout + baseline.stderr).strip()}"
                    )
                for field, value, label in (
                    ("status", "draft", "status"),
                    ("ops", str(seed[key]["ops"] + 1), "tool count"),
                ):
                    mutated, changed = replace_fixture_field(v2_text, key, field, value)
                    if not changed:
                        errors.append(f"mutation control could not rewrite {key} {label}")
                        continue
                    (tmp / "docs/design/v2.js").write_text(mutated, encoding="utf-8")
                    run = subprocess.run(
                        ["bash", str(harness), "DPT3.1"],
                        cwd=tmp,
                        capture_output=True,
                        text=True,
                    )
                    combined = run.stdout + run.stderr
                    if run.returncode == 0:
                        errors.append(f"mutation control: DPT3.1 accepted mutated {key} {label}")
                    elif key not in combined:
                        errors.append(
                            f"mutation control: DPT3.1 refused mutated {key} {label} without "
                            f"naming {key}: {combined[:300]}"
                        )
                    (tmp / "docs/design/v2.js").write_text(v2_text, encoding="utf-8")

    message = (
        "DPT3.1 exits 0 on the seed, refuses a mutated fixture status and tool count, and "
        "scripts/ci/design-pack.sh --data invokes it"
    )
    return errors, message


SCENARIOS = {
    "DPTFIX-1.1": scenario_1,
    "DPTFIX-1.2": scenario_2,
}


def main(argv: list[str]) -> int:
    if len(argv) != 2 or argv[1] not in SCENARIOS:
        print("usage: test_design_pack_toolkit_fixture.py DPTFIX-1.1|DPTFIX-1.2", file=sys.stderr)
        return 2
    scenario = argv[1]
    errors, message = SCENARIOS[scenario]()
    if errors:
        for error in errors:
            print(f"FAIL {scenario}: {error}", file=sys.stderr)
        return 1
    print(f"ok {scenario}: {message}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
