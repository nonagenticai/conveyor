#!/usr/bin/env python3
"""#2856 — DESIGN-PUBLISH acceptance: executable gate, provenance claim, project proof.

@verify=DESIGN-PUBLISH.1 — the declared gate is discharged by an executable capability check
@verify=DESIGN-PUBLISH.2 — the recorded provenance claim is what the outputs measure
@verify=DESIGN-PUBLISH.3 — the project is proven, and its status says so

The tags are the PR contract's bindings. `.2` passes on an open gap that is recorded as open and
fails when the record and the outputs disagree. `.3` fails while the project is not proven. Neither
needs another check to be red. The `*RuleTests` classes drive both rules in both directions on
fixtures, without the design pack.

`.2` and `.3` judge the design-pack snapshot that is installed, and print which one. They do not read
the live record: what only the live record can answer is printed as open.
"""

from __future__ import annotations

import copy
import html
import importlib.util
import json
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[3]


def ensure_design_pack() -> None:
    """Materialise the published design-pack bundle in a clean checkout.

    The scenario-attest job checks out only the head commit; docs/design/data and
    docs/design/docs are build outputs and absent there. Install the published
    pinned design-pack bundle (docs/evidence/design-pack-snapshot-pin.json) and
    repin the manifest to the branch's own tracked inputs (actions.json,
    issues.json) — the installer keeps those two files as the branch's own and
    carries the bundle's manifest entries, and build-design-pack.sh repins them
    before check-data.cjs reads the index — so the assertions read the real index
    and pages instead of failing on a missing or half-materialised build artefact.
    """
    pack = ROOT / "docs" / "design"
    if (pack / "docs" / "outputs.js").is_file() and (pack / "data" / "manifest.json").is_file():
        return
    installer = ROOT / "scripts" / "ci" / "install-design-pack-pin.sh"
    completed = subprocess.run(
        ["bash", str(installer)],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if completed.returncode != 0:
        raise AssertionError(
            "materialise the design pack failed (exit %s): %s"
            % (completed.returncode, (completed.stderr or completed.stdout)[-800:])
        )
    repin = subprocess.run(
        [
            sys.executable,
            "-I",
            str(ROOT / "docs" / "design" / "scripts" / "repin-manifest.py"),
            "--data-dir",
            str(pack / "data"),
        ],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if repin.returncode != 0:
        raise AssertionError(
            "repin the design-pack manifest failed (exit %s): %s"
            % (repin.returncode, (repin.stderr or repin.stdout)[-800:])
        )


class PackTestCase(unittest.TestCase):
    """A test that reads the design pack; the rule tests run without it."""

    @classmethod
    def setUpClass(cls) -> None:
        ensure_design_pack()


KEY = "DESIGN-PUBLISH"
ISSUE = 2856
PROJECT_ID = "01a1d039-0d39-7414-b43c-450de170ffe1"
CHECK_ID = "DESIGN-PUBLISH-capability-gate"
SCRIPT = ROOT / "scripts" / "check-design-publish-gate.py"
MANIFEST = ROOT / "acceptance" / "programme" / (KEY + ".toml")
RECEIPT = ROOT / "docs" / "evidence" / "rework" / (KEY + ".json")
EVIDENCE_DIR = ROOT / "docs" / "evidence" / "rework" / KEY
GAP = EVIDENCE_DIR / "p2-provenance-gap.json"
PROVENANCE = EVIDENCE_DIR / "output-provenance.json"
LIVE = EVIDENCE_DIR / "2026-12-16-projects-get.json"
REOPEN = EVIDENCE_DIR / "projects-reopen.json"
REVIEW_REPAIR = EVIDENCE_DIR / "review-repair.md"
STATUS_REOPEN = EVIDENCE_DIR / "status-reopen.md"
PACK_INDEX = ROOT / "docs" / "design" / "docs" / "outputs.js"
PIN = ROOT / "docs" / "evidence" / "design-pack-snapshot-pin.json"
VERIFIER = ROOT / "scripts" / "verify-project.py"
CHECK_OUTPUTS = ROOT / "docs" / "design" / "scripts" / "check-outputs.cjs"
REPIN = ROOT / "docs" / "design" / "scripts" / "repin-manifest.py"
PACK = ROOT / "docs" / "design"
PLAN = ROOT / "docs" / "plans" / "architecture" / "a3-remediation-plan.json"
# The two DESIGN-PUBLISH work packages the project board carries (ADR 0043): each names its
# requirement, its declared output and the scenarios this module tags. The delivery of the
# project is the delivery of these two work packages.
DESIGN_PUBLISH_WORK_PACKAGES = {
    "dbe8b400-3893-5e04-a21b-a28ad65028ce": {
        "output": "DESIGN-PUBLISH:architecture-design",
        "requirement": "RQ-02",
        "anchor": 3899,
    },
    "337326c8-b0c4-58ca-a4e7-acfe3d6cbb92": {
        "output": "DESIGN-PUBLISH:project-brief",
        "requirement": "RQ-02",
        "anchor": 3900,
    },
}
DESIGN_PUBLISH_SCENARIOS = ("DESIGN-PUBLISH.1", "DESIGN-PUBLISH.2", "DESIGN-PUBLISH.3")


def design_publish_work_packages() -> dict:
    """The DESIGN-PUBLISH work_package nodes of the A3 plan, keyed by id."""
    plan = json.loads(PLAN.read_text(encoding="utf-8"))
    return {
        str(node.get("id")): node
        for node in plan.get("wbs_nodes") or []
        if isinstance(node, dict)
        and node.get("kind") == "work_package"
        and str(node.get("project_id")) == PROJECT_ID
    }


PLACEHOLDER = re.compile(
    r"\b(TODO|TBD|FIXME|lorem ipsum|gate unrecorded|placeholder output)\b", re.IGNORECASE
)


def load_by_path(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    # Register before exec: dataclasses resolves the module via sys.modules while the class
    # body runs (Python <= 3.14 raises AttributeError on a module absent from sys.modules).
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def parse_outputs_index(text: str) -> dict | None:
    start = text.rfind("window.CONVEYOR_OUTPUTS")
    if start < 0:
        return None
    body = text[text.index("=", start) + 1 :]
    end = body.rfind(";")
    if end >= 0:
        body = body[:end]
    return json.loads(body.strip())


def visible_text(page: str) -> str:
    stripped = re.sub(
        r"<script\b[^>]*>.*?</script[^>]*>|<style\b[^>]*>.*?</style[^>]*>",
        " ",
        page,
        flags=re.S | re.I,
    )
    return re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", stripped))).strip()


def load_toml(path: Path) -> dict:
    import tomllib

    return tomllib.loads(path.read_text(encoding="utf-8"))


def load_verifier():
    """The repository's own verifier, so the negative fixture is its real gate rule."""
    import importlib.util

    spec = importlib.util.spec_from_file_location(
        "verify_project", ROOT / "scripts" / "verify-project.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def load_checker():
    import importlib.util

    spec = importlib.util.spec_from_file_location("check_design_publish_gate", SCRIPT)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def status_rule(status: str, p1_pass: bool, p2_pass: bool, gaps_recorded: bool = True) -> bool:
    """Closed only when P1 and P2 pass; otherwise the row stays held open with gaps recorded."""
    if status == "closed":
        return p1_pass and p2_pass
    if status in ("active", "draft", "paused"):
        return bool(gaps_recorded)
    return False


def output_problems(outputs: list[dict], pages: dict[str, str]) -> list[str]:
    """P2's pure rule: gate, commit, real owner and no placeholder content."""
    problems: list[str] = []
    for entry in outputs:
        provenance = entry.get("provenance") or {}
        ident = str(entry.get("id"))
        if not isinstance(provenance.get("gate"), str) or not provenance["gate"].strip():
            problems.append(f"{ident}: no recorded gate")
        if not isinstance(provenance.get("commit"), str) or not provenance["commit"].strip():
            problems.append(f"{ident}: no recorded commit")
        owner = provenance.get("owner")
        if not owner or owner in ("FR Test", "conveyor-e2e"):
            problems.append(f"{ident}: owner {owner!r} is not a real author")
        page = pages.get(ident, "")
        if PLACEHOLDER.search(page):
            problems.append(f"{ident}: placeholder or unrecorded gate content")
    return problems


# What P2 counts, and what an output needs for P2 to be closed.
RETROSPECTIVE = re.compile(r"\bretrospective\b", re.IGNORECASE)
SUBSTANTIVE_WORDS = 120
CLAIMED_COUNTS = (
    "outputs",
    "gate_recorded",
    "commit_recorded",
    "retrospective_titled",
    "attachment_only_rendered_svg",
    "placeholder_marker_pages",
    "renders_unrecorded_commit_pages",
)
# These two read the recorded runs of DESIGN-PUBLISH.3 itself, and `gate` only repeats the others.
# A rule that asked them would wait for its own answer.
OWN_RESULT_CHECKS = (f"{KEY}-scenario-proof", f"{KEY}-scope-coverage", "gate")
# `programme-record.py --check` asks the live engine, which CI cannot reach.
LIVE_CHECKS = (f"{KEY}-charter",)


def measure_provenance(outputs: list[dict], pages: dict[str, str]) -> dict:
    """What P2 is, read from the outputs and their pages. Nothing here is a recorded claim."""
    problems = output_problems(outputs, pages)
    counts = dict.fromkeys(CLAIMED_COUNTS, 0)
    counts["outputs"] = len(outputs)
    for entry in outputs:
        provenance = entry.get("provenance") or {}
        page = pages.get(str(entry.get("id")))
        if page is None:
            problems.append(f"{entry.get('id')}: no published page")
            page = ""
        counts["gate_recorded"] += bool(str(provenance.get("gate") or "").strip())
        counts["commit_recorded"] += bool(str(provenance.get("commit") or "").strip())
        counts["retrospective_titled"] += bool(RETROSPECTIVE.search(str(entry.get("title"))))
        counts["attachment_only_rendered_svg"] += bool(
            entry.get("attachments") and len(visible_text(page).split()) < SUBSTANTIVE_WORDS
        )
        counts["placeholder_marker_pages"] += bool(PLACEHOLDER.search(page))
        counts["renders_unrecorded_commit_pages"] += 'data-provenance-commit="unrecorded"' in page
    closed = (
        bool(outputs)
        and not problems
        and not any(counts[name] for name in CLAIMED_COUNTS[3:])
    )
    return {**counts, "state": "CLOSED" if closed else "OPEN", "problems": problems}


def claim_problems(claim: dict, measured: dict) -> list[str]:
    """Where the recorded P2 claim and the measured outputs disagree. An honest OPEN is no problem."""
    problems = [
        f"the record claims {name}={claim.get(name)!r}, the outputs measure {measured[name]!r}"
        for name in ("state", *CLAIMED_COUNTS)
        if claim.get(name) != measured[name]
    ]
    if measured["state"] == "OPEN" and not re.search(r"#\d+", str(claim.get("owner") or "")):
        problems.append("the gap is open and the record names no issue that owns it")
    return problems


def proof_problems(required: list[str], results: dict[str, dict], provenance: dict) -> list[str]:
    """Why the project is not proven: every gate check that is not a pass, and an open P2."""
    problems = []
    for identifier in required:
        if identifier in OWN_RESULT_CHECKS:
            continue
        row = results.get(identifier)
        if row is None:
            problems.append(f"{identifier} did not run")
        elif row.get("result") != "pass":
            problems.append(f"{identifier}: {row.get('result')}: {str(row.get('detail'))[:300]}")
    if not required:
        problems.append("the manifest declares no gate checks")
    if provenance.get("state") != "CLOSED":
        counts = ", ".join(f"{name}={provenance.get(name)}" for name in CLAIMED_COUNTS)
        problems.append(f"P2 provenance is {provenance.get('state')}: {counts}")
    return problems


def project_problems(
    row: dict, required: list[str], results: dict[str, dict], provenance: dict, verdict: str
) -> list[str]:
    """DESIGN-PUBLISH.3: the project is proven, and neither its status nor its receipt overclaims."""
    problems = proof_problems(required, results, provenance)
    proven = not problems
    meta = row.get("meta") or {}
    gaps_recorded = proven or bool(meta.get("reopen_reason") and meta.get("reopen_scope"))
    if not status_rule(str(row.get("status")), proven, proven, gaps_recorded):
        problems.append(f"status {row.get('status')!r} is false for a project that is not proven")
    if verdict == "green" and not proven:
        problems.append("the committed receipt says green for a project that is not proven")
    return problems


def snapshot_name() -> str:
    """The installed snapshot, for every result that was judged against it; it must be the pinned one."""
    manifest = json.loads((PACK / "data" / "manifest.json").read_text(encoding="utf-8"))
    bundle = "no pin"
    if PIN.is_file():
        pin = json.loads(PIN.read_text(encoding="utf-8"))
        if pin["generated_at"] != manifest["generated_at"]:
            raise AssertionError(
                f"the installed design pack is of {manifest['generated_at']}, "
                f"the pin names {pin['generated_at']}"
            )
        bundle = f"bundle {pin['bundle_commit'][:12]}"
    return f"{bundle}, git_sha {manifest['git_sha'][:12]}, generated {manifest['generated_at']}"


def published_outputs() -> tuple[list[dict], dict[str, str]]:
    """The DESIGN-PUBLISH outputs of the installed snapshot and the pages that exist for them."""
    index = parse_outputs_index(PACK_INDEX.read_text(encoding="utf-8")) or {}
    mine = [o for o in index.get("outputs") or [] if o.get("project_id") == PROJECT_ID]
    pages = {
        str(entry["id"]): (PACK / entry["path"]).read_text(encoding="utf-8", errors="replace")
        for entry in mine
        if (PACK / entry["path"]).is_file()
    }
    return mine, pages


def measured_checks(receipt: dict) -> dict[str, dict]:
    """Every gate check judged now; a check that needs the live engine keeps its recorded result."""
    results = {c["id"]: c for c in receipt.get("checks", []) if c["id"] in LIVE_CHECKS}
    with tempfile.TemporaryDirectory() as tmp:
        for arguments in (["--kind", "snapshot"], ["--kind", "command", "--exclude",
                          ",".join((*LIVE_CHECKS, *OWN_RESULT_CHECKS))]):
            done = subprocess.run(
                [sys.executable, "-I", str(VERIFIER), "--project", KEY, "--snapshot",
                 str(PACK / "data"), "--evidence-dir", tmp, *arguments],
                cwd=ROOT, capture_output=True, text=True,
            )
            written = Path(tmp) / f"{KEY}.json"
            if not written.is_file():
                raise AssertionError(f"verify-project wrote no receipt: {done.stdout}{done.stderr}")
            for check in json.loads(written.read_text(encoding="utf-8"))["checks"]:
                results.setdefault(check["id"], check)
            written.unlink()
    return results


class CapabilityManifestTests(PackTestCase):
    def test_manifest_discharges_the_gate(self):
        """@verify=DESIGN-PUBLISH.1 — the manifest carries an executable check that exits 0."""
        manifest = load_toml(MANIFEST)
        project = manifest.get("project", {})
        self.assertEqual(project.get("key"), KEY)
        self.assertTrue(str(project.get("gate") or "").strip())
        self.assertIn(CHECK_ID, project.get("gate_checks") or [])
        rows = [r for r in manifest["check"] if r.get("id") == CHECK_ID]
        self.assertEqual(len(rows), 1)
        check = rows[0]
        self.assertEqual(check.get("kind"), "command")
        self.assertIn("scripts/check-design-publish-gate.py", check.get("command", ""))

        completed = subprocess.run(
            [sys.executable, "-I", str(SCRIPT), "--self-test"],
            cwd=str(ROOT),
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stdout + completed.stderr)
        self.assertIn("self-test OK", completed.stdout)

        module = load_checker()
        self.assertEqual(module.mapping_problems(), [])
        self.assertEqual(module.binding_problems(), [])
        if (ROOT / "docs" / "design" / "data" / "programme.json").is_file():
            live = subprocess.run(
                [sys.executable, "-I", str(SCRIPT)],
                cwd=str(ROOT),
                capture_output=True,
                text=True,
            )
            self.assertEqual(live.returncode, 0, live.stdout + live.stderr)
            self.assertIn("PASS project=DESIGN-PUBLISH", live.stdout)

        verifier = load_verifier()
        required, detail = verifier.gate_problem(
            {"project": {"key": KEY, "gate": "x", "gate_checks": []}}, {"status": "active"}, []
        )
        self.assertTrue(required)
        self.assertIn("no executable checks", detail)
        required, detail = verifier.gate_problem(manifest, {"status": "active"}, [])
        self.assertTrue(required)
        self.assertIn("did not run", detail)
        all_pass = [
            {"id": identifier, "result": "pass"} for identifier in project["gate_checks"]
        ]
        self.assertEqual(
            verifier.gate_problem(manifest, {"status": "active"}, all_pass), (True, None)
        )
        capability_fail = [
            {
                "id": identifier,
                "result": "fail" if identifier == CHECK_ID else "pass",
            }
            for identifier in project["gate_checks"]
        ]
        required, detail = verifier.gate_problem(manifest, {"status": "active"}, capability_fail)
        self.assertTrue(required)
        self.assertIn(CHECK_ID, detail)

        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        self.assertEqual(receipt.get("project"), KEY)
        self.assertEqual(receipt.get("manifest"), f"acceptance/programme/{KEY}.toml")
        self.assertRegex(str(receipt.get("snapshot", {}).get("git_sha")), r"^[0-9a-f]{40}$")
        by_id = {r["id"]: r for r in receipt.get("checks", [])}
        self.assertEqual(by_id[CHECK_ID]["result"], "pass")
        self.assertEqual(by_id["DESIGN-PUBLISH-contract"]["result"], "pass")
        self.assertEqual(by_id["DESIGN-PUBLISH-review"]["result"], "pass")
        self.assertEqual(by_id["DESIGN-PUBLISH-capability-gate"]["exit"], 0)

        # The two DESIGN-PUBLISH work packages are declared by the A3 plan with their requirement,
        # their declared output and their requirement and declared output; the project is declared `no behavioural scenario yet` (its scenario rows are administrative audit rows), so its work packages carry no behavioural scenario trace — the delivery identity of the
        # project board (ADR 0043).
        nodes = design_publish_work_packages()
        plan = json.loads(PLAN.read_text(encoding="utf-8"))
        project = next(p for p in plan["projects"] if p["key"] == "DESIGN-PUBLISH")
        self.assertEqual(project.get("scenario_status"), "no behavioural scenario yet")
        self.assertEqual(project.get("scenario_ids"), [])
        self.assertEqual(set(nodes), set(DESIGN_PUBLISH_WORK_PACKAGES))
        for wp_id, expected in DESIGN_PUBLISH_WORK_PACKAGES.items():
            node = nodes[wp_id]
            self.assertEqual(node.get("outputs"), [expected["output"]], wp_id)
            self.assertEqual(node.get("requirements"), [expected["requirement"]], wp_id)
            self.assertEqual(node.get("scenarios"), [], wp_id)
            self.assertIn(node.get("status"), ("open", "accepted"), wp_id)


class PackMaterialisationTests(PackTestCase):
    def test_manifest_repin_rule_refuses_a_stale_manifest_and_accepts_the_repinned_one(self):
        """@verify=DPPACK.1 — the materialised manifest attests the tree; a stale entry is refused."""
        # Positive: the materialised pack's manifest attests every data file on disk. The pinned
        # installer keeps the branch's own tracked actions.json and issues.json and carries the
        # bundle's manifest entries, so a clean-checkout materialisation that stops after the
        # install fails here and in the capability gate's check-data.cjs.
        self.assertTrue(
            (PACK / "data" / "manifest.json").is_file(), "the design pack is not materialised"
        )
        current = subprocess.run(
            [sys.executable, "-I", str(REPIN), "--data-dir", str(PACK / "data"), "--check"],
            cwd=str(ROOT),
            capture_output=True,
            text=True,
        )
        self.assertEqual(current.returncode, 0, current.stdout + current.stderr)

        # Negative fixture: a manifest entry whose sha256 disagrees with the file on disk is
        # refused by --check naming the changed file, passes after the repin rewrites it, and is
        # refused again when the file changes after the repin. The copied script resolves its
        # repository root from its own path, so the fixture stays inside the temp tree.
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            scripts = root / "docs" / "design" / "scripts"
            data = root / "docs" / "design" / "data"
            scripts.mkdir(parents=True)
            data.mkdir(parents=True)
            repin = scripts / "repin-manifest.py"
            repin.write_text(REPIN.read_text(encoding="utf-8"), encoding="utf-8")
            sample = data / "sample.json"
            sample.write_text('{"a": 1}\n', encoding="utf-8")
            manifest = {
                "schema": "design-snapshot/v1",
                "files": [
                    {
                        "path": "sample.json",
                        "sha256": "0" * 64,
                        "bytes": len(sample.read_bytes()),
                        "records": 0,
                    }
                ],
            }
            (data / "manifest.json").write_text(json.dumps(manifest), encoding="utf-8")

            def run_repin(*args):
                return subprocess.run(
                    [sys.executable, "-I", str(repin), "--data-dir", str(data), *args],
                    cwd=str(root),
                    capture_output=True,
                    text=True,
                )

            stale = run_repin("--check")
            self.assertEqual(stale.returncode, 1, stale.stdout + stale.stderr)
            self.assertIn("sample.json", stale.stdout + stale.stderr)

            rewritten = run_repin()
            self.assertEqual(rewritten.returncode, 0, rewritten.stdout + rewritten.stderr)
            self.assertIn("1 changed", rewritten.stdout)
            fixed = run_repin("--check")
            self.assertEqual(fixed.returncode, 0, fixed.stdout + fixed.stderr)

            sample.write_text('{"a": 2}\n', encoding="utf-8")
            drifted = run_repin("--check")
            self.assertEqual(drifted.returncode, 1, drifted.stdout + drifted.stderr)
            self.assertIn("sample.json", drifted.stdout + drifted.stderr)


def sound_outputs() -> tuple[list[dict], dict[str, str]]:
    """Two outputs that close P2."""
    rows = [
        {
            "id": name,
            "title": f"Architecture Design {name}",
            "attachments": [],
            "provenance": {"gate": f"gate-{name}", "commit": "a" * 40, "owner": "georgiedekker"},
        }
        for name in ("o1", "o2")
    ]
    return rows, {row["id"]: "<main>" + "real body " * 100 + "</main>" for row in rows}


def recorded(measured: dict) -> dict:
    return {**{k: v for k, v in measured.items() if k != "problems"}, "owner": "#2918"}


class ProvenanceRuleTests(unittest.TestCase):
    """The rule of DESIGN-PUBLISH.2 in both directions. No design pack."""

    def test_sound_outputs_are_closed_and_every_defect_opens_the_gap(self):
        rows, pages = sound_outputs()
        self.assertEqual(measure_provenance(rows, pages)["state"], "CLOSED")
        self.assertEqual(measure_provenance([], {})["state"], "OPEN", "no output proves nothing")
        defects = {
            "no gate": lambda r, p: r[0]["provenance"].update(gate=""),
            "no commit": lambda r, p: r[0]["provenance"].update(commit=""),
            "test owner": lambda r, p: r[0]["provenance"].update(owner="FR Test"),
            "retrospective": lambda r, p: r[0].update(title="Brief (retrospective, #1468)"),
            "attachment only": lambda r, p: (r[0].update(attachments=[{}]), p.update(o1="<p>svg</p>")),
            "placeholder": lambda r, p: p.update(o1="<main>TODO placeholder output</main>"),
            "unrecorded page": lambda r, p: p.update(
                o1=p["o1"] + '<dl data-provenance-commit="unrecorded"></dl>'
            ),
            "no page": lambda r, p: p.pop("o1"),
        }
        for name, break_it in defects.items():
            with self.subTest(name):
                bad_rows, bad_pages = copy.deepcopy(rows), dict(pages)
                break_it(bad_rows, bad_pages)
                self.assertEqual(measure_provenance(bad_rows, bad_pages)["state"], "OPEN")

    def test_a_true_claim_is_accepted_open_or_closed(self):
        rows, pages = sound_outputs()
        closed = measure_provenance(rows, pages)
        rows[0]["title"] += " (retrospective)"
        opened = measure_provenance(rows, pages)
        self.assertEqual((closed["state"], opened["state"]), ("CLOSED", "OPEN"))
        self.assertEqual(claim_problems(recorded(closed), closed), [])
        self.assertEqual(claim_problems(recorded(opened), opened), [])

    def test_a_false_claim_is_refused_in_both_directions(self):
        rows, pages = sound_outputs()
        closed = measure_provenance(rows, pages)
        rows[0]["title"] += " (retrospective)"
        opened = measure_provenance(rows, pages)
        self.assertTrue(claim_problems(recorded(closed), opened), "a closed claim on an open gap")
        self.assertTrue(claim_problems(recorded(opened), closed), "an open claim on a closed gap")
        for name in CLAIMED_COUNTS:
            with self.subTest(name):
                wrong = recorded(opened)
                wrong[name] += 1
                self.assertEqual(len(claim_problems(wrong, opened)), 1)
        self.assertTrue(claim_problems({**recorded(opened), "owner": "nobody"}, opened))


class ProvenanceGapTests(PackTestCase):
    def test_the_recorded_gap_is_what_the_outputs_measure(self):
        """@verify=DESIGN-PUBLISH.2 — the recorded P2 claim agrees with the published outputs."""
        judged = snapshot_name()
        outputs, pages = published_outputs()
        measured = measure_provenance(outputs, pages)
        print(f"DESIGN-PUBLISH.2: snapshot: {judged}: P2 measures {measured['state']}")
        print("DESIGN-PUBLISH.2: open: the live outputs were not read")
        gap = json.loads(GAP.read_text(encoding="utf-8"))
        self.assertEqual(gap["project"], KEY)
        self.assertEqual(claim_problems(gap, measured), [], judged)

        evidence = json.loads(PROVENANCE.read_text(encoding="utf-8"))
        self.assertEqual(
            sorted(row["id"] for row in evidence["outputs"]),
            sorted(entry["id"] for entry in outputs),
            judged,
        )
        self.assertEqual(evidence["assertions"]["problems"], measured["problems"], judged)

        manifest = load_toml(MANIFEST)
        self.assertNotIn("allow", manifest, "an [[allow]] block is refused")
        if measured["state"] == "OPEN":
            for row in manifest.get("check", []):
                text = (str(row.get("id")) + " " + str(row.get("description"))).lower()
                self.assertNotIn("provenance", text, "the manifest must not claim P2 discharged")

        for arguments in (["--self-test"], []):
            done = subprocess.run(
                ["node", str(CHECK_OUTPUTS), *arguments], cwd=ROOT, capture_output=True, text=True
            )
            self.assertEqual(done.returncode, 0, done.stdout + done.stderr)


class StatusRuleTests(unittest.TestCase):
    """The rule of DESIGN-PUBLISH.3 in both directions. No design pack."""

    REQUIRED = [f"{KEY}-contract", f"{KEY}-wsjf", *OWN_RESULT_CHECKS]
    GAPS = {"reopen_reason": "P2 is open", "reopen_scope": "#2918"}

    def judge(self, status="active", meta=None, verdict="red", provenance="CLOSED", **results):
        rows = {name: {"result": "pass"} for name in self.REQUIRED[:2]}
        rows.update({f"{KEY}-{name}": row for name, row in results.items()})
        rows = {name: row for name, row in rows.items() if row is not None}
        return project_problems(
            {"status": status, "meta": meta or {}}, self.REQUIRED, rows, {"state": provenance}, verdict
        )

    def test_a_proven_project_passes_whatever_the_receipt_still_says(self):
        for status in ("active", "closed"):
            for verdict in ("red", "green"):
                with self.subTest(status=status, verdict=verdict):
                    self.assertEqual(self.judge(status, verdict=verdict), [])

    def test_an_unproven_project_fails_and_the_reason_is_named(self):
        failed = {"result": "fail", "detail": "every value input is zero"}
        self.assertEqual(
            self.judge(meta=self.GAPS, wsjf=failed),
            [f"{KEY}-wsjf: fail: every value input is zero"],
        )
        self.assertEqual(self.judge(meta=self.GAPS, wsjf=None), [f"{KEY}-wsjf did not run"])
        self.assertEqual(len(self.judge(meta=self.GAPS, provenance="OPEN")), 1)
        self.assertTrue(project_problems({"status": "active"}, [], {}, {"state": "CLOSED"}, "red"))

    def test_a_false_status_or_receipt_adds_its_own_reason(self):
        honest = self.judge(meta=self.GAPS, provenance="OPEN")
        self.assertEqual(len(self.judge("closed", self.GAPS, provenance="OPEN")), len(honest) + 1)
        self.assertEqual(len(self.judge(provenance="OPEN")), len(honest) + 1, "gaps not recorded")
        self.assertEqual(
            len(self.judge(meta=self.GAPS, verdict="green", provenance="OPEN")), len(honest) + 1
        )

    def test_its_own_recorded_result_is_never_asked(self):
        own = {name.removeprefix(f"{KEY}-"): {"result": "fail"} for name in OWN_RESULT_CHECKS[:2]}
        self.assertEqual(self.judge(**own), [])


class StatusTruthTests(PackTestCase):
    def test_the_project_is_proven_and_its_status_says_so(self):
        """@verify=DESIGN-PUBLISH.3 — red while the project is not proven, with every reason named."""
        judged = snapshot_name()
        programme = json.loads((PACK / "data" / "programme.json").read_text(encoding="utf-8"))
        row = next(p for p in programme["projects"] if p["id"] == PROJECT_ID)
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        required = load_toml(MANIFEST)["project"]["gate_checks"]
        results = measured_checks(receipt)
        print(f"DESIGN-PUBLISH.3: snapshot: {judged}: status {row['status']}")
        for name in LIVE_CHECKS:
            print(
                f"DESIGN-PUBLISH.3: open: {name} needs the live record and was not run; the receipt of "
                f"{receipt['generated_at']} has {results.get(name, {}).get('result')}"
            )
        for check in receipt["checks"]:
            now = results.get(check["id"], check)["result"]
            if check["id"] not in OWN_RESULT_CHECKS and now != check["result"]:
                print(
                    f"DESIGN-PUBLISH.3: note: {check['id']} is {now} now, "
                    f"{check['result']} in the committed receipt"
                )
        problems = project_problems(
            row, required, results, measure_provenance(*published_outputs()), receipt["verdict"]
        )
        # design_publish_proof.sh shows only the last line of a red run.
        print(f"DESIGN-PUBLISH.3: snapshot {judged}: {'; '.join(problems) or 'proven'}")
        self.assertEqual(problems, [], f"DESIGN-PUBLISH is not proven on snapshot {judged}")

    def test_the_reopening_is_on_record(self):
        readback = json.loads(LIVE.read_text(encoding="utf-8"))
        row = readback.get("project", readback)
        self.assertEqual((row.get("id"), row.get("key")), (PROJECT_ID, KEY))
        meta = row.get("meta") or {}
        for field in ("reopen_reason", "reopen_scope", "reopen_cost", "reopened_at"):
            self.assertTrue(meta.get(field), field)
        self.assertEqual(meta.get("reopen_decision_ref"), "01a2757d-b30b-7256-990c-b6bed029befa")
        self.assertIn("projects.reopen", REOPEN.read_text(encoding="utf-8"))
        self.assertIn("projects.reopen", STATUS_REOPEN.read_text(encoding="utf-8"))
        repair = REVIEW_REPAIR.read_text(encoding="utf-8")
        self.assertIn("01a28000-7164-7445-8fb6-4b981f2125eb", repair)
        self.assertIn("01a2757d-b30b-7256-990c-b6bed029befa", repair)

    def test_a_package_acceptance_needs_a_merged_pr_and_a_passing_receipt(self):
        # ADR 0043 acceptance: a work_package_acceptance/v1 record for each DESIGN-PUBLISH work
        # package is admitted only with a merged PR that names it, that PR's merge SHA and a
        # passing receipt for every DESIGN-PUBLISH scenario at that SHA; a failed or stale
        # receipt is refused.
        lineage = load_by_path(
            "work_package_lineage", ROOT / "scripts" / "ci" / "work_package_lineage.py"
        )
        plan = json.loads(PLAN.read_text(encoding="utf-8"))
        open_record = copy.deepcopy(plan)
        for node in open_record.get("wbs_nodes") or []:
            if isinstance(node, dict) and node.get("kind") == "work_package":
                node["status"] = "open"
        merge_sha = "a" * 40
        scenarios = "\n".join(
            f"  @verify={sid}\n  Scenario: s{sid}\n    Given a\n    When b\n    Then c"
            for sid in DESIGN_PUBLISH_SCENARIOS
        )
        for wp_id, expected in DESIGN_PUBLISH_WORK_PACKAGES.items():
            anchor = expected["anchor"]
            pr_body = (
                f"Closes #{anchor}\n\n## Acceptance criteria\n\n```gherkin\nFeature: f\n"
                + scenarios
                + "\n```\n"
            )
            pr = {
                "number": anchor,
                "state": "MERGED",
                "merged_at": "2026-12-28T00:00:00Z",
                "merge_commit_sha": merge_sha,
                "labels": [f"wp:{wp_id}"],
                "head_ref": f"wp/DESIGN-PUBLISH-{wp_id[:8]}-delivery",
                "body": pr_body,
            }
            acceptance = {
                "work_package_id": wp_id,
                "status": "accepted",
                "evidence": {
                    "pr_number": anchor,
                    "merge_sha": merge_sha,
                    "scenarios": {
                        sid: {"result": "pass", "sha": merge_sha}
                        for sid in DESIGN_PUBLISH_SCENARIOS
                    },
                },
            }
            verdict = lineage.acceptance_verdict(open_record, acceptance, [pr], None)
            self.assertTrue(verdict["ready"], (wp_id, verdict["gaps"]))
            failed = copy.deepcopy(acceptance)
            failed["evidence"]["scenarios"]["DESIGN-PUBLISH.2"]["result"] = "fail"
            self.assertFalse(
                lineage.acceptance_verdict(open_record, failed, [pr], None)["ready"], wp_id
            )
            stale = copy.deepcopy(acceptance)
            stale["evidence"]["scenarios"]["DESIGN-PUBLISH.3"]["sha"] = "b" * 40
            self.assertFalse(
                lineage.acceptance_verdict(open_record, stale, [pr], None)["ready"], wp_id
            )
            unmerged = dict(pr, state="OPEN", merged_at=None)
            self.assertFalse(
                lineage.acceptance_verdict(open_record, acceptance, [unmerged], None)["ready"],
                wp_id,
            )


if __name__ == "__main__":
    unittest.main(verbosity=2)
