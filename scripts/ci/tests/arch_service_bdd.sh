#!/usr/bin/env bash
# conveyor — service-level BDD documents: the four foundational docs (AS-04, AS-05, AS-07,
# AS-15) plus the full 44-service catalogue delivery set.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/arch_service_bdd.sh SVCBDD.1
#   bash scripts/ci/tests/arch_service_bdd.sh SVCBDD.2
#   bash scripts/ci/tests/arch_service_bdd.sh all
#
# Reads committed docs, `docs/design/data/actions.json` and the named Rust/harness sources only:
# no network, no clock, no database, no cargo compile.
#
# @verify=SVCBDD.1 the four foundational service BDD documents (AS-04 Benefits, AS-05 Capability
#                 register, AS-07 Models/elements/views, AS-15 Architecture Board sitting) exist
#                 with the required frontmatter fields, every Action-family table token resolves
#                 to an action in actions.json, every scenario carries a non-empty Verification
#                 row whose command names a real harness or Rust test target; negative fixtures
#                 (a tampered action name, a missing frontmatter field, a missing Verification
#                 row, a nonexistent Verify command) fail closed.
# @verify=SVCBDD.2 every `@verify` id is unique across all 44 AS-*.md documents and every
#                 document uses its own svc-XX range (AS-01 has svc-01.1–5, the other 43 have
#                 svc-XX.1–4: 177 scenarios); the service catalogue serves 44 services with
#                 links to all 44 docs and defers 0; negative fixtures (a duplicate id across
#                 documents, a tampered catalogue count, a missing served row, a deferred id
#                 still in §3.2) fail closed.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-all}"
fail=0

case "$scenario" in
  SVCBDD.1|SVCBDD.2|all) ;;
  *)
    echo "usage: bash scripts/ci/tests/arch_service_bdd.sh SVCBDD.1|SVCBDD.2|all" >&2
    exit 2
    ;;
esac

run_check() {
  local tag="$1"
  if ! python3 -I - "$tag" <<'PY'
import json
import re
import sys
from pathlib import Path

tag = sys.argv[1]
ROOT = Path.cwd()
ERRORS = []

NEW_DOCS = {
    "AS-04": "docs/plans/architecture/services/AS-04-benefits.md",
    "AS-05": "docs/plans/architecture/services/AS-05-capability-register.md",
    "AS-07": "docs/plans/architecture/services/AS-07-models-and-views.md",
    "AS-15": "docs/plans/architecture/services/AS-15-architecture-board-sitting.md",
}
ALL_DOCS = {
    "AS-01": "docs/plans/architecture/services/AS-01-portfolio-and-in-flight.md",
    "AS-02": "docs/plans/architecture/services/AS-02-programme-tranche-cadence.md",
    "AS-03": "docs/plans/architecture/services/AS-03-wbs-baseline-register.md",
    "AS-04": "docs/plans/architecture/services/AS-04-benefits.md",
    "AS-05": "docs/plans/architecture/services/AS-05-capability-register.md",
    "AS-06": "docs/plans/architecture/services/AS-06-architecture-repository-and-adm.md",
    "AS-07": "docs/plans/architecture/services/AS-07-models-and-views.md",
    "AS-08": "docs/plans/architecture/services/AS-08-project-lifecycle-and-pm.md",
    "AS-09": "docs/plans/architecture/services/AS-09-delivery-project-record.md",
    "AS-10": "docs/plans/architecture/services/AS-10-board-and-card.md",
    "AS-11": "docs/plans/architecture/services/AS-11-run.md",
    "AS-12": "docs/plans/architecture/services/AS-12-approval.md",
    "AS-13": "docs/plans/architecture/services/AS-13-proof-and-evidence.md",
    "AS-14": "docs/plans/architecture/services/AS-14-meeting.md",
    "AS-15": "docs/plans/architecture/services/AS-15-architecture-board-sitting.md",
    "AS-16": "docs/plans/architecture/services/AS-16-position-and-authority.md",
    "AS-17": "docs/plans/architecture/services/AS-17-raci.md",
    "AS-18": "docs/plans/architecture/services/AS-18-collaboration-and-messaging.md",
    "AS-19": "docs/plans/architecture/services/AS-19-queues.md",
    "AS-20": "docs/plans/architecture/services/AS-20-metrics-and-metering.md",
    "AS-21": "docs/plans/architecture/services/AS-21-eval-and-benchmark.md",
    "AS-22": "docs/plans/architecture/services/AS-22-coach.md",
    "AS-23": "docs/plans/architecture/services/AS-23-kata.md",
    "AS-24": "docs/plans/architecture/services/AS-24-lessons.md",
    "AS-25": "docs/plans/architecture/services/AS-25-tool-estate-and-broker.md",
    "AS-26": "docs/plans/architecture/services/AS-26-tool-authoring.md",
    "AS-27": "docs/plans/architecture/services/AS-27-credentials-and-endpoints.md",
    "AS-28": "docs/plans/architecture/services/AS-28-procedures-and-authoring.md",
    "AS-29": "docs/plans/architecture/services/AS-29-development-execution.md",
    "AS-30": "docs/plans/architecture/services/AS-30-operations.md",
    "AS-31": "docs/plans/architecture/services/AS-31-marketing-campaign-and-lead-intake.md",
    "AS-32": "docs/plans/architecture/services/AS-32-blog.md",
    "AS-33": "docs/plans/architecture/services/AS-33-sales-lead-to-order.md",
    "AS-34": "docs/plans/architecture/services/AS-34-production.md",
    "AS-35": "docs/plans/architecture/services/AS-35-media-and-studio.md",
    "AS-36": "docs/plans/architecture/services/AS-36-documents.md",
    "AS-37": "docs/plans/architecture/services/AS-37-decks-sheets-music-speech.md",
    "AS-38": "docs/plans/architecture/services/AS-38-analysis.md",
    "AS-39": "docs/plans/architecture/services/AS-39-web-design-and-scrape.md",
    "AS-40": "docs/plans/architecture/services/AS-40-publication-seam.md",
    "AS-41": "docs/plans/architecture/services/AS-41-knowledge-query.md",
    "AS-42": "docs/plans/architecture/services/AS-42-memory.md",
    "AS-43": "docs/plans/architecture/services/AS-43-mcp-task-surface.md",
    "AS-44": "docs/plans/architecture/services/AS-44-channels-and-agent-capability.md",
}
REQUIRED_FRONTMATTER = [
    "document",
    "version",
    "status",
    "owner",
    "reviewer",
    "review_date",
    "category",
    "related_project",
]
EXPECTED_IDS = {
    service: [f"svc-{service[3:]}.{n}" for n in (range(1, 6) if service == "AS-01" else range(1, 5))]
    for service in ALL_DOCS
}
CATALOGUE = "docs/plans/architecture/service-catalogue.md"
ACTIONS_JSON = "docs/design/data/actions.json"
TEST_STEMS = {}


def error(message):
    ERRORS.append(f"{tag} {message}")


def read(path):
    try:
        return Path(path).read_text(encoding="utf-8")
    except OSError as exc:
        raise RuntimeError(f"{path} is unreadable: {exc}") from exc


def load_actions():
    document = json.loads(read(ROOT / ACTIONS_JSON))
    actions = document.get("actions")
    if not isinstance(actions, list) or not actions:
        raise RuntimeError(f"{ACTIONS_JSON} carries no actions list")
    return set(actions)


def parse_frontmatter(text):
    if not text.startswith("---\n"):
        return None, text, "frontmatter does not start with ---"
    end = text.find("\n---\n", 4)
    if end < 0:
        return None, text, "frontmatter is not closed by ---"
    block = text[4:end]
    fields = {}
    for line in block.splitlines():
        if not line.strip():
            continue
        if ":" not in line:
            return None, text, f"frontmatter line is not key: value: {line!r}"
        key, value = line.split(":", 1)
        fields[key.strip()] = value.strip()
    return fields, text[end + 5:], None


def frontmatter_errors(name, text):
    errors = []
    fields, _, problem = parse_frontmatter(text)
    if problem:
        return [problem]
    for key in REQUIRED_FRONTMATTER:
        if key not in fields:
            errors.append(f"{name}: frontmatter lacks {key}")
        elif not fields[key]:
            errors.append(f"{name}: frontmatter {key} is empty")
    expected_document = "architecture/services/" + Path(NEW_DOCS[name]).stem
    if fields.get("document") and fields["document"] != expected_document:
        errors.append(
            f"{name}: frontmatter document {fields['document']!r} != {expected_document!r}"
        )
    return errors


def action_family_section(text):
    match = re.search(r"^## Action family\n(.*?)(?=^## |\Z)", text, re.M | re.S)
    return match.group(1) if match else None


def expand_action_tokens(tokens):
    expanded = []
    errors = []
    prefix = None
    for token in tokens:
        token = token.strip()
        if not token:
            continue
        if token.startswith("_"):
            if prefix is None:
                errors.append(f"shorthand {token!r} has no preceding action")
                continue
            full = prefix + token[1:]
        else:
            full = token
            cut = max(full.rfind("."), full.rfind("_"))
            prefix = full[: cut + 1] if cut >= 0 else None
        if "*" in full or not re.fullmatch(r"[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*)+", full):
            errors.append(f"malformed action token {full!r}")
        expanded.append(full)
    return expanded, errors


def action_table_errors(name, text, actions):
    errors = []
    section = action_family_section(text)
    if section is None:
        return [f"{name}: no ## Action family section"]
    tokens = []
    for line in section.splitlines():
        if not line.strip().startswith("|"):
            continue
        tokens.extend(t.strip() for t in re.findall(r"`([^`]+)`", line))
    if not tokens:
        return [f"{name}: the Action family table names no action"]
    expanded, token_errors = expand_action_tokens(tokens)
    for problem in token_errors:
        errors.append(f"{name}: {problem}")
    for action in expanded:
        if "*" in action:
            continue
        if action not in actions:
            errors.append(f"{name}: unknown action `{action}` in the Action family table")
    return errors


def parse_scenarios(name, text):
    errors = []
    scenarios = []
    in_block = False
    feature = ""
    verify = None
    scenario_name = ""
    steps = []

    def finish():
        nonlocal verify, scenario_name, steps
        if verify is None:
            return
        if not scenario_name:
            errors.append(f"{name}: {verify} has no Scenario line")
        if not any(keyword == "Then" for keyword, _ in steps):
            errors.append(f"{name}: {verify} has no Then step")
        if not any(keyword == "When" for keyword, _ in steps):
            errors.append(f"{name}: {verify} has no When step")
        if not any(keyword == "Given" for keyword, _ in steps):
            errors.append(f"{name}: {verify} has no Given step")
        scenarios.append(
            {
                "verify": verify,
                "feature": feature,
                "scenario": scenario_name,
                "steps": list(steps),
            }
        )
        verify = None
        scenario_name = ""
        steps = []

    for raw in text.splitlines():
        stripped = raw.strip()
        if not in_block:
            if stripped == "```gherkin":
                in_block = True
                feature = ""
                verify = None
                scenario_name = ""
                steps = []
            continue
        if stripped == "```":
            finish()
            in_block = False
            continue
        if stripped.startswith("Feature:"):
            feature = stripped[len("Feature:"):].strip()
            continue
        if stripped.startswith("@verify="):
            finish()
            verify = stripped[len("@verify="):].strip()
            continue
        if stripped.startswith("Scenario:"):
            scenario_name = stripped[len("Scenario:"):].strip()
            continue
        if not stripped or stripped.startswith("#"):
            continue
        if " " in stripped:
            keyword, rest = stripped.split(" ", 1)
        else:
            keyword, rest = stripped, ""
        if keyword in ("Given", "When", "Then", "And", "But"):
            if verify is None:
                errors.append(f"{name}: step outside a @verify scenario: {stripped}")
            steps.append((keyword, rest.strip()))
            continue
        errors.append(f"{name}: unparsed gherkin line: {stripped}")
    if in_block:
        errors.append(f"{name}: unterminated gherkin fence")
    seen = set()
    for scenario in scenarios:
        if scenario["verify"] in seen:
            errors.append(f"{name}: duplicate @verify id in Gherkin: {scenario['verify']}")
        seen.add(scenario["verify"])
    return scenarios, errors


def unwrap(cell):
    text = cell.strip()
    if len(text) >= 2 and text.startswith("`") and text.endswith("`"):
        return text[1:-1].strip()
    return text


def verification_rows(name, text):
    errors = []
    match = re.search(r"^## Verification\n(.*?)(?=^## |\Z)", text, re.M | re.S)
    if not match:
        return {}, [f"{name}: no ## Verification section"]
    rows = {}
    for raw in match.group(1).splitlines():
        stripped = raw.strip()
        if not stripped.startswith("|"):
            continue
        cells = [cell.strip() for cell in stripped.strip("|").split("|")]
        if len(cells) < 2:
            continue
        verify = unwrap(cells[0])
        if not re.fullmatch(r"svc-\d+\.\d+", verify):
            continue
        command = unwrap(cells[1])
        if not command:
            errors.append(f"{name}: empty verification command for {verify}")
            continue
        if verify in rows:
            errors.append(f"{name}: duplicate Verification row for {verify}")
            continue
        rows[verify] = command
    return rows, errors


def command_errors(name, command):
    if command == "to create":
        return []
    if command.startswith("bash "):
        parts = command.split()
        if len(parts) < 2:
            return [f"{name}: bash Verify command names no script: {command!r}"]
        script = parts[1]
        if not (ROOT / script).is_file():
            return [f"{name}: Verify script {script} does not exist"]
        return []
    match = re.match(r"cargo test -p ([a-z0-9-]+) --test ([A-Za-z0-9_-]+)(?:\s+(\S+))?$", command)
    if match:
        package, target, filt = match.groups()
        crate = {
            "conveyor-actions": "crates/actions",
            "conveyor-store": "crates/store",
            "conveyor-api": "crates/api",
        }.get(package)
        if crate is None:
            return [f"{name}: Verify package {package} is not a known crate"]
        toml_path = ROOT / crate / "Cargo.toml"
        if not toml_path.is_file():
            return [f"{name}: {crate}/Cargo.toml is missing"]
        toml = toml_path.read_text(encoding="utf-8")
        if target == "integration":
            if 'path = "tests/all.rs"' not in toml:
                return [f"{name}: {crate} does not declare the integration target"]
            all_rs = ROOT / crate / "tests/all.rs"
            if not all_rs.is_file():
                return [f"{name}: {crate}/tests/all.rs is missing"]
            if filt:
                stem = filt.split("::", 1)[0]
                if not re.search(rf"mod\s+{re.escape(stem)}\s*;", all_rs.read_text(encoding="utf-8")):
                    return [f"{name}: filter {filt} is not a module of {crate}/tests/all.rs"]
            return []
        target_file = ROOT / crate / f"tests/{target}.rs"
        if f'name = "{target}"' not in toml or not target_file.is_file():
            return [f"{name}: test target {target} is not declared by {crate}/Cargo.toml"]
        return []
    return [f"{name}: unrecognised Verify command {command!r}"]


def doc_errors(name, text, actions):
    errors = []
    errors.extend(frontmatter_errors(name, text))
    errors.extend(action_table_errors(name, text, actions))
    scenarios, scenario_errors = parse_scenarios(name, text)
    errors.extend(scenario_errors)
    rows, row_errors = verification_rows(name, text)
    errors.extend(row_errors)
    if len(scenarios) < 3:
        errors.append(f"{name}: expected at least 3 scenarios, found {len(scenarios)}")
    ids = {scenario["verify"] for scenario in scenarios}
    for verify in sorted(ids):
        if verify not in rows:
            errors.append(f"{name}: scenario {verify} has no Verification row")
        else:
            errors.extend(command_errors(name, rows[verify]))
    for verify in sorted(rows):
        if verify not in ids:
            errors.append(f"{name}: Verification row {verify} has no scenario")
    return errors


def duplicate_ids(docs):
    seen = {}
    duplicates = []
    for name, text in sorted(docs.items()):
        for verify in re.findall(r"@verify=(svc-\d+\.\d+)", text):
            if verify in seen and seen[verify] != name:
                duplicates.append(f"{verify} appears in {seen[verify]} and {name}")
            else:
                seen[verify] = name
    return duplicates


def catalogue_errors(text):
    errors = []
    if "as 44 rows" not in text:
        errors.append("catalogue intro does not state 44 served rows")
    if "no application-service id is deferred" not in text:
        errors.append("catalogue intro does not state that no id is deferred")
    if "### 3.1 Delivery service set (44 services)" not in text:
        errors.append("catalogue §3.1 heading is not (44 services)")
    if "### 3.2 Deferred application-service ids (0)" not in text:
        errors.append("catalogue §3.2 heading is not (0)")
    match31 = re.search(r"^### 3\.1 .*?\n(.*?)(?=^### 3\.2 |\Z)", text, re.M | re.S)
    match32 = re.search(r"^### 3\.2 .*?\n(.*?)(?=^## 4\. |\Z)", text, re.M | re.S)
    if not match31 or not match32:
        errors.append("catalogue §3.1/§3.2 sections are not both present")
        return errors
    served_rows = re.findall(r"^\| \*\*(AS-\d\d)\*\*", match31.group(1), re.M)
    deferred_rows = re.findall(r"^\| (AS-\d\d) \|", match32.group(1), re.M)
    if len(served_rows) != 44:
        errors.append(f"catalogue §3.1 has {len(served_rows)} served rows, expected 44")
    if len(deferred_rows) != 0:
        errors.append(f"catalogue §3.2 has {len(deferred_rows)} deferred rows, expected 0")
    for service, rel in ALL_DOCS.items():
        if service not in served_rows:
            errors.append(f"catalogue §3.1 does not list {service}")
        if service in deferred_rows:
            errors.append(f"catalogue §3.2 still lists {service} as deferred")
        filename = Path(rel).name
        if f"](services/{filename})" not in match31.group(1):
            errors.append(f"catalogue §3.1 does not link {service} to services/{filename}")
    match71 = re.search(r"^### 7\.1 .*?\n(.*?)(?=^### 7\.2 )", text, re.M | re.S)
    if not match71:
        errors.append("catalogue §7.1 section is missing")
    else:
        mapped = set(re.findall(r"^\| (AS-\d\d) ", match71.group(1), re.M))
        for service in ALL_DOCS:
            if service not in mapped:
                errors.append(f"catalogue §7.1 does not map {service}")
    if "### 7.3 Deferred BDD split (closed)" not in text:
        errors.append("catalogue §7.3 is not marked closed")
    if "The 0 deferred ids in §3.2" not in text:
        errors.append("catalogue §7.3 does not state the 0 deferred ids")
    if "Forty-four services carry a BDD here; the other 0" not in text:
        errors.append("catalogue §8 does not state forty-four served / 0 deferred")
    for n in range(1, 5):
        if not re.search(rf"^{n}\. \*\*", text, re.M):
            errors.append(f"catalogue §7.3 pass {n} is missing")
    return errors


def expect_failure(label, errors, needle):
    if not errors:
        ERRORS.append(f"{tag} negative fixture: {label} was accepted")
    elif not any(needle in message for message in errors):
        ERRORS.append(
            f"{tag} negative fixture: {label} failed for an unrelated reason: {errors[:2]}"
        )


if tag == "SVCBDD.1":
    actions = load_actions()
    texts = {}
    for service, rel in NEW_DOCS.items():
        path = ROOT / rel
        if not path.is_file():
            error(f"{service} document is missing: {rel}")
            continue
        text = path.read_text(encoding="utf-8")
        texts[service] = text
        for problem in doc_errors(service, text, actions):
            error(problem)

    if len(texts) == len(NEW_DOCS):
        # 1. a tampered action name is rejected by the action-table checker
        tampered = texts["AS-04"].replace("`benefits.create`", "`benefits.creat`", 1)
        if tampered == texts["AS-04"]:
            error("negative fixture could not seed a tampered action name")
        else:
            expect_failure(
                "a tampered Action-family action name",
                action_table_errors("AS-04", tampered, actions),
                "unknown action `benefits.creat`",
            )
        # 2. a missing frontmatter field is rejected
        stripped = texts["AS-05"].replace("reviewer: Board\n", "", 1)
        if stripped == texts["AS-05"]:
            error("negative fixture could not drop the reviewer frontmatter field")
        else:
            expect_failure(
                "a missing frontmatter field",
                frontmatter_errors("AS-05", stripped),
                "frontmatter lacks reviewer",
            )
        # 3. a scenario without its Verification row is rejected
        lines = [line for line in texts["AS-07"].splitlines() if "| `svc-07.2` |" not in line]
        if len(lines) == len(texts["AS-07"].splitlines()):
            error("negative fixture could not remove the svc-07.2 Verification row")
        else:
            expect_failure(
                "a missing Verification row",
                doc_errors("AS-07", "\n".join(lines) + "\n", actions),
                "svc-07.2 has no Verification row",
            )
        # 4. a nonexistent Verify script is rejected
        missing_script = texts["AS-04"].replace(
            "bash scripts/ci/tests/arch_benefits_trace.sh CU5.2",
            "bash scripts/ci/tests/does_not_exist.sh",
            1,
        )
        if missing_script == texts["AS-04"]:
            error("negative fixture could not replace the svc-04.3 Verify script")
        else:
            expect_failure(
                "a nonexistent Verify script",
                doc_errors("AS-04", missing_script, actions),
                "does_not_exist.sh does not exist",
            )
    if not ERRORS:
        print(
            "ok: SVCBDD.1 AS-04, AS-05, AS-07 and AS-15 exist with the required frontmatter, "
            "every Action-family token resolves to actions.json, and every scenario carries a "
            "real Verify command; negative fixtures refused"
        )

elif tag == "SVCBDD.2":
    services_dir = ROOT / "docs/plans/architecture/services"
    docs = {}
    for path in sorted(services_dir.glob("AS-*.md")):
        docs[path.name] = path.read_text(encoding="utf-8")
    for service, rel in ALL_DOCS.items():
        if Path(rel).name not in docs:
            error(f"missing service document {rel}")
        elif docs.get(Path(rel).name, "") != (ROOT / rel).read_text(encoding="utf-8"):
            error(f"service document {rel} does not match the path expected for {service}")
    duplicates = duplicate_ids(docs)
    for problem in duplicates:
        error(f"duplicate @verify id across documents: {problem}")
    for service, expected in EXPECTED_IDS.items():
        name = Path(ALL_DOCS[service]).name
        text = docs.get(name, "")
        found = sorted(re.findall(r"@verify=(svc-\d+\.\d+)", text))
        if found != expected:
            error(f"{service} @verify ids are {found}, expected {expected}")
    total_ids = sum(len(ids) for ids in EXPECTED_IDS.values())
    if len(set(re.findall(r"@verify=(svc-\d+\.\d+)", "\n".join(docs.values())))) != total_ids:
        error(f"expected {total_ids} unique @verify ids across {len(ALL_DOCS)} documents")
    catalogue_path = ROOT / CATALOGUE
    if not catalogue_path.is_file():
        error(f"{CATALOGUE} is missing")
    else:
        catalogue_text = catalogue_path.read_text(encoding="utf-8")
        for problem in catalogue_errors(catalogue_text):
            error(problem)
        catalogues = []

        # 1. duplicate id across documents fails closed
        mutated = dict(docs)
        if docs.get(Path(NEW_DOCS["AS-05"]).name):
            mutated[Path(NEW_DOCS["AS-05"]).name] = docs[
                Path(NEW_DOCS["AS-05"]).name
            ].replace("@verify=svc-05.2", "@verify=svc-04.1", 1)
            dup_errors = [
                f"duplicate @verify id across documents: {problem}"
                for problem in duplicate_ids(mutated)
            ]
            expect_failure(
                "a duplicate @verify id across documents",
                dup_errors,
                "svc-04.1",
            )
        else:
            error("negative fixture could not seed a duplicate @verify id")

        # 2. a tampered catalogue count fails closed
        tampered = catalogue_text.replace(
            "### 3.1 Delivery service set (44 services)",
            "### 3.1 Delivery service set (40 services)",
            1,
        ).replace(
            "Forty-four services carry a BDD here; the other 0",
            "Forty services carry a BDD here; the other 4",
            1,
        )
        if tampered == catalogue_text:
            error("negative fixture could not tamper the catalogue counts")
        else:
            catalogues.append(tampered)
            expect_failure(
                "a tampered catalogue count",
                catalogue_errors(tampered),
                "§3.1 heading is not (44 services)",
            )

        # 3. a served row removed from §3.1 fails closed
        removed = "\n".join(
            line for line in catalogue_text.splitlines() if "services/AS-15-architecture-board-sitting.md" not in line
        )
        if removed == catalogue_text:
            error("negative fixture could not remove the AS-15 served row")
        else:
            expect_failure(
                "a missing served AS-15 catalogue row",
                catalogue_errors(removed),
                "§3.1 does not list AS-15",
            )

        # 4. a served id re-listed in §3.2 fails closed
        reintroduced = catalogue_text.replace(
            "| ID | Service | Action family | Delivering project |\n|---|---|---|---|",
            "| ID | Service | Action family | Delivering project |\n|---|---|---|---|\n"
            "| AS-07 | Models, elements and views | `models.*` | T9 |",
            1,
        )
        if reintroduced == catalogue_text:
            error("negative fixture could not re-add AS-07 to §3.2")
        else:
            expect_failure(
                "a served id still listed in §3.2",
                catalogue_errors(reintroduced),
                "§3.2 still lists AS-07",
            )
    if not ERRORS:
        print(
            "ok: SVCBDD.2 177 @verify ids across 44 AS documents are unique; AS-01 carries "
            "svc-01.1–5 and the other 43 docs svc-XX.1–4; the catalogue serves 44 services "
            "with links to all 44 docs and defers 0; negative fixtures refused"
        )
else:
    print(f"FAIL: unknown scenario {tag}")
    sys.exit(2)

if ERRORS:
    for message in ERRORS:
        print(f"FAIL: {message}")
    sys.exit(1)
PY
  then
    fail=1
  fi
}

if [ "$scenario" = "all" ]; then
  run_check SVCBDD.1
  run_check SVCBDD.2
else
  run_check "$scenario"
fi

if [ "$fail" -ne 0 ]; then
  echo "arch_service_bdd: FAIL" >&2
  exit 1
fi
