#!/usr/bin/env bash
# conveyor#3155 — WP-2: RCDA procedure drafts publication and architecture runway backlog harness.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/rcda_procedure_publication.sh            # both scenarios
#   bash scripts/ci/tests/rcda_procedure_publication.sh RCDAP.1
#   bash scripts/ci/tests/rcda_procedure_publication.sh RCDAP.2
# Reads committed files only: no network, no clock, no database, no cargo compile. Each
# scenario also refuses a tampered in-memory copy with a named error (fail-closed).
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=RCDAP.1 PR-ARCH-09 (RCDA decision cycle) and PR-ARCH-10 (architecture runway) are
#                  authored in docs/plans/procedures/architecture-and-pm-procedures.md with steps,
#                  gates, outputs, failure branches, unique Gherkin @verify tags, consistent
#                  catalogue/totals and resolving action names; the publication evidence records
#                  the live read-back (2026-12-29): PR-ARCH-09 01a2b152-84a1-7759-917e-26ec5586cc5a
#                  and PR-ARCH-10 01a2b152-9999-719e-8a9a-492a60d45341 published 2026-12-26
#                  (procedures.get: status published, version 1, lock_version 2), naming the
#                  governed T17 route, the human review gate and the publish actions; rcda-practice
#                  records the live published state.
# @verify=RCDAP.2 the architecture-runway instruments exist (0145 architecture enabler_kind, 0148
#                  NFR columns/checks, runway/features/trace actions, trace_link END_TYPES and
#                  end_table admitting feature and architecture_artifact); the integration test
#                  crates/actions/tests/architecture_runway.rs is instrument proof (ephemeral
#                  Postgres, local) exercising the enabler, the measurable NFR, the
#                  feature -> architecture_artifact trace round-trip and the refusal cases; the
#                  runway evidence records the live read-back (2026-12-29): feature RUNWAY-ART16
#                  01a2c1cc-239d-79d0-a109-975638e8a28b, artefact 01a2c1cc-38c8-7fdf-b830-013635a1cc3d,
#                  NFR NFR-ART16-UNIQUE-GROUP 01a2c1cc-4eb6-7282-b42c-6ecea02d7fbc and trace link
#                  01a2c1cc-5619-71bf-90d3-05a59535662c, cites the recorded concern and carries the
#                  exact invoked payloads.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

check_rcdap1() {
  if ! python3 -I - <<'PY'
import json
import re
import sys
from pathlib import Path

PROCEDURES = Path("docs/plans/procedures/architecture-and-pm-procedures.md")
ACTIONS = Path("docs/design/data/actions.json")
PUBLICATION = Path(
    "docs/evidence/architecture-preliminary/rcda-procedures-publication-prepared.md"
)
PRACTICE = Path("docs/plans/architecture/preliminary/rcda-practice.md")

read_errors = []


def read(path):
    if not path.is_file():
        read_errors.append(f"missing file: {path}")
        return ""
    return path.read_text(encoding="utf-8")


def frontmatter(text):
    if not text.startswith("---\n"):
        return {}
    end = text.find("\n---", 4)
    if end < 0:
        return {}
    fields = {}
    for line in text[4:end].splitlines():
        key, sep, value = line.partition(":")
        if sep and not line.startswith((" ", "\t")):
            fields[key.strip()] = value.strip()
    return fields


procedures = read(PROCEDURES)
registry_text = read(ACTIONS)
publication = read(PUBLICATION)
practice = read(PRACTICE)

def validate(procedures, registry_text, publication, practice):
    errors = []
    names = set()
    registry_version = None
    if registry_text:
        try:
            registry = json.loads(registry_text)
            names = set(registry["actions"])
            registry_version = registry.get("version")
        except (json.JSONDecodeError, KeyError, TypeError) as error:
            errors.append(f"docs/design/data/actions.json unreadable: {error}")

    if procedures:
        low = procedures.lower()
        if "publishes itself" not in low:
            errors.append("architecture-and-pm-procedures.md lost the 'publishes itself' phrase")
        for proc_id in (
            "01a2b152-84a1-7759-917e-26ec5586cc5a",
            "01a2b152-9999-719e-8a9a-492a60d45341",
        ):
            if proc_id not in procedures:
                errors.append(f"architecture-and-pm-procedures.md does not record published procedure id {proc_id}")
        for phrase in ("2026-12-26", "published", "lock_version 2"):
            if phrase not in low:
                errors.append(f"architecture-and-pm-procedures.md does not record the live state phrase {phrase!r}")
        for stale in ("none is published", "no procedure row is published by this lane", "are drafted, not published"):
            if stale in low:
                errors.append(f"architecture-and-pm-procedures.md still claims the stale pending state: {stale!r}")

        sections = re.split(r"^### (PR-ARCH-\d+) — ", procedures, flags=re.M)
        section_bodies = {}
        for i in range(1, len(sections), 2):
            section_bodies[sections[i]] = sections[i + 1]

        for proc in ("PR-ARCH-09", "PR-ARCH-10"):
            body = section_bodies.get(proc)
            if body is None:
                errors.append(f"procedure {proc} section is missing from architecture-and-pm-procedures.md")
                continue
            for heading in (
                "**Trigger.**",
                "**Inputs.**",
                "**Steps.**",
                "**Gates and approvals.**",
                "**Outputs and evidence.**",
                "**Failure branches.**",
            ):
                if heading not in body:
                    errors.append(f"{proc} is missing {heading}")
            steps_block = ""
            if "**Steps.**" in body:
                steps_block = body.split("**Steps.**", 1)[1].split("**Gates and approvals.**", 1)[0]
            step_lines = re.findall(r"^(\d+)\. ", steps_block, re.M)
            if len(step_lines) < 3:
                errors.append(f"{proc} has {len(step_lines)} numbered steps, expected at least 3")
            elif [int(n) for n in step_lines] != list(range(1, len(step_lines) + 1)):
                errors.append(f"{proc} step numbering is not sequential from 1")
            tags = re.findall(rf"@verify=(proc-{proc}-\d+)", body)
            if not tags:
                errors.append(f"{proc} carries no @verify=proc-{proc}-n tag")
            expected_tags = [f"proc-{proc}-{n}" for n in range(1, len(tags) + 1)]
            if tags != expected_tags:
                errors.append(f"{proc} @verify tags are not sequential from 1: {tags}")
            if "Feature:" not in body:
                errors.append(f"{proc} has no Gherkin Feature:")
            if "Scenario:" not in body:
                errors.append(f"{proc} has no Gherkin Scenario:")
            if "Given " not in body or "When " not in body or "Then " not in body:
                errors.append(f"{proc} Gherkin is missing Given/When/Then")
            verify_path = f"Verify: crates/actions/tests/pr-arch-{proc[-2:]}.rs::"
            if verify_path not in body:
                errors.append(f"{proc} Verify line does not name {verify_path[8:]}")
            if "Verify: to create" in body:
                errors.append(f"{proc} still carries a source-draft 'Verify: to create' line")

        all_tags = re.findall(r"@verify=(proc-PR-ARCH-\d+-\d+)", procedures)
        if len(all_tags) != len(set(all_tags)):
            dupes = sorted({t for t in all_tags if all_tags.count(t) > 1})
            errors.append(f"duplicate @verify tags in architecture-and-pm-procedures.md: {dupes}")
        for proc in ("PR-ARCH-09", "PR-ARCH-10"):
            if not any(t.startswith(f"proc-{proc}-") for t in all_tags):
                errors.append(f"no unique @verify tag for {proc}")

        catalogue = {}
        for match in re.finditer(r"^\|\s*\*\*(PR-ARCH-\d+)\*\*\s*\|(.*)$", procedures, re.M):
            parts = [p.strip() for p in match.group(2).split("|")]
            if len(parts) < 7:
                errors.append(f"catalogue row {match.group(1)} has too few columns")
                continue
            try:
                steps = int(parts[4])
            except ValueError:
                errors.append(f"catalogue row {match.group(1)} has a non-numeric step count {parts[4]!r}")
                continue
            catalogue[match.group(1)] = steps
        if set(catalogue) != set(section_bodies):
            errors.append(
                "procedure catalogue ids differ from procedure sections: "
                f"catalogue={sorted(catalogue)} sections={sorted(section_bodies)}"
            )
        for proc in ("PR-ARCH-09", "PR-ARCH-10"):
            if proc not in catalogue:
                errors.append(f"{proc} has no catalogue row")
                continue
            body = section_bodies.get(proc, "")
            if "**Steps.**" in body:
                block_text = body.split("**Steps.**", 1)[1].split("**Gates and approvals.**", 1)[0]
                actual = len(re.findall(r"^\d+\. ", block_text, re.M))
                if actual != catalogue[proc]:
                    errors.append(f"{proc} catalogue claims {catalogue[proc]} steps but the section has {actual}")

        total = re.search(
            r"Total:\s*(\d+)\s+procedures,\s*(\d+)\s+steps,\s*(\d+)\s+scenarios", procedures
        )
        if not total:
            errors.append("architecture-and-pm-procedures.md has no 'Total: N procedures, N steps, N scenarios' line")
        else:
            declared = tuple(int(x) for x in total.groups())
            computed = (len(catalogue), sum(catalogue.values()), len(all_tags))
            if declared != computed:
                errors.append(f"procedures totals {declared} disagree with the catalogue/tags {computed}")

        number_words = {
            1: "One", 2: "Two", 3: "Three", 4: "Four", 5: "Five", 6: "Six", 7: "Seven",
            8: "Eight", 9: "Nine", 10: "Ten", 11: "Eleven", 12: "Twelve", 13: "Thirteen",
            14: "Fourteen", 15: "Fifteen", 16: "Sixteen", 17: "Seventeen", 18: "Eighteen",
            19: "Nineteen", 20: "Twenty",
        }
        intro_block = procedures.split("## 1.", 1)[0]
        if len(catalogue) in number_words:
            expected_intro = f"{number_words[len(catalogue)]} procedure drafts"
            if expected_intro not in intro_block:
                errors.append(f"intro does not declare {expected_intro!r} to match the catalogue")
        for stale in ("Twelve procedure drafts", "84 steps", "47 scenarios"):
            if stale in procedures:
                errors.append(f"procedures document still carries a stale count {stale!r}")

        # Every backticked action name resolves in actions.json, unless its line is marked to create.
        for line in procedures.splitlines():
            for token in re.findall(r"`([a-z][a-z0-9_]*(?:\.[a-z][a-z0-9_]+)+)`", line):
                if token in names:
                    continue
                if "to create" in line.lower():
                    continue
                errors.append(f"action name {token!r} does not resolve in actions.json")
        decl = re.search(r"\((\d+) actions, version (\d+)\)", procedures)
        if decl and names:
            if int(decl.group(1)) != len(names):
                errors.append(
                    f"procedures document declares {decl.group(1)} actions but actions.json has {len(names)}"
                )
            if registry_version is not None and int(decl.group(2)) != int(registry_version):
                errors.append(
                    f"procedures document declares actions version {decl.group(2)} but actions.json version is {registry_version}"
                )

    if publication:
        low = publication.lower()
        fm = frontmatter(publication)
        if fm.get("status") != "published":
            errors.append(
                f"rcda-procedures-publication-prepared.md frontmatter status is {fm.get('status')!r}, expected 'published'"
            )
        if fm.get("owner") != "programme-architect":
            errors.append(
                f"rcda-procedures-publication-prepared.md owner is {fm.get('owner')!r}, expected 'programme-architect'"
            )
        if not fm.get("reviewer"):
            errors.append("rcda-procedures-publication-prepared.md has no reviewer")
        for needle in (
            "authoring.intake",
            "authoring.draft",
            "procedures.validate",
            "authoring.review",
            "procedures.review_source",
            "approvals.request",
            "approvals.decide",
            "authoring.publish",
            "procedures.publish",
            "procedures.get",
            "procedures.list",
            "human review gate",
            "PR-ARCH-09",
            "PR-ARCH-10",
            "published",
            "2026-12-26",
            "lock_version 2",
            "live read-back 2026-12-29",
            "draft authored (local, checked)",
            "01a2b152-84a1-7759-917e-26ec5586cc5a",
            "01a2b152-9999-719e-8a9a-492a60d45341",
        ):
            if needle not in publication.lower() and needle not in publication:
                errors.append(f"rcda-procedures-publication-prepared.md is missing {needle!r}")
        for stale in (
            "status: pending",
            "no procedure row exists",
            "no `procedures.publish` call occurred",
            "published-in-tenant (human review gate, live-pending)",
            "live-pending, not satisfied",
            "nothing is published",
        ):
            if stale in low:
                errors.append(f"rcda-procedures-publication-prepared.md still claims the stale pending state: {stale!r}")
        if "human review gate" not in low:
            errors.append("rcda-procedures-publication-prepared.md does not keep the human review gate")
        for proc in ("PR-ARCH-09", "PR-ARCH-10"):
            if not re.search(rf"^\s*\|\s*{proc}\b.*\|\s*published\s*\|", publication, re.M):
                errors.append(
                    f"rcda-procedures-publication-prepared.md completion row for {proc} is not published"
                )
        for action in (
            "authoring.intake", "authoring.draft", "procedures.validate", "authoring.review",
            "procedures.review_source", "approvals.request", "approvals.decide", "authoring.publish",
            "procedures.publish", "procedures.get", "procedures.list",
        ):
            if action not in names:
                errors.append(f"publication route action {action} missing from actions.json")

    if practice:
        low = practice.lower()
        for phrase, label in (
            ("concerns", "RCDA.1 cycle step"),
            ("prioriti", "RCDA.1 cycle step"),
            ("research", "RCDA.1 cycle step"),
            ("decide", "RCDA.1 cycle step"),
            ("architectural decision", "RCDA.1 cycle step"),
            ("c-02", "RCDA.1 owning capability"),
            ("c-19", "RCDA.1 owning capability"),
            ("owning unit", "RCDA.1 owning unit"),
            ("procedure map", "RCDA.1 procedure map"),
            ("board", "RCDA.1 governance gate"),
            ("architecture runway", "RCDA.2 runway practice"),
            ("product backlog", "RCDA.2 backlog practice"),
            ("sprint backlog", "RCDA.2 backlog practice"),
            ("user features", "RCDA.2 alongside-user-features practice"),
            ("enabler", "RCDA.2 enabler feature"),
            ("enabler_kind", "RCDA.2 enabler kind"),
            ("nonfunctional_requirement", "RCDA.2 measurable NFR"),
            ("architecture_artifact", "RCDA.2 enabler trace"),
            ("rcda-procedures-publication-prepared.md", "RCDA publication evidence pointer"),
            ("rcda-runway-backlog-prepared.md", "RCDA runway evidence pointer"),
        ):
            if phrase not in low:
                errors.append(f"rcda-practice.md lost {label} phrase {phrase!r}")
        if "PR-ARCH-09" not in practice or "PR-ARCH-10" not in practice:
            errors.append("rcda-practice.md no longer names PR-ARCH-09 and PR-ARCH-10")
        for needle in (
            "published",
            "2026-12-26",
            "01a2b152-84a1-7759-917e-26ec5586cc5a",
            "01a2b152-9999-719e-8a9a-492a60d45341",
            "01a2c1cc-239d-79d0-a109-975638e8a28b",
            "01a2c1cc-38c8-7fdf-b830-013635a1cc3d",
            "01a2c1cc-4eb6-7282-b42c-6ecea02d7fbc",
            "01a2c1cc-5619-71bf-90d3-05a59535662c",
            "live read-back 2026-12-29",
        ):
            if needle.lower() not in low:
                errors.append(f"rcda-practice.md does not record the live state {needle!r}")
        for stale in ("live-pending", "not published in the tenant", "no procedure row is published"):
            if stale in low:
                errors.append(f"rcda-practice.md still claims the stale pending state: {stale!r}")
        if "PR-ARCH-01" not in procedures:
            errors.append("the procedures document lost PR-ARCH-01")
    return errors


errors = read_errors + validate(procedures, registry_text, publication, practice)

# Fail-closed negative fixtures: tampered in-memory copies must be refused with named errors.
tampered_procedures = procedures.replace("**Trigger.**", "**Tigger.**")
if tampered_procedures == procedures:
    print("FAIL: RCDAP.1 negative fixture could not tamper the procedures document")
    sys.exit(1)
tamper_errors = validate(tampered_procedures, registry_text, publication, practice)
expected = "is missing **Trigger.**"
if not any(expected in error for error in tamper_errors):
    print(f"FAIL: RCDAP.1 negative fixture (missing procedure heading) was not refused with {expected!r}: {tamper_errors[:5]}")
    sys.exit(1)
tampered_publication = publication.replace("status: published", "status: pending", 1)
if tampered_publication != publication:
    publication_errors = validate(procedures, registry_text, tampered_publication, practice)
    expected_pub = "frontmatter status is 'pending', expected 'published'"
    if not any(expected_pub in error for error in publication_errors):
        print(f"FAIL: RCDAP.1 negative fixture (pending status claim) was not refused with {expected_pub!r}: {publication_errors[:5]}")
        sys.exit(1)

if errors:
    for error in errors:
        print("FAIL:", error)
    sys.exit(1)
print(
    "ok: RCDAP.1 PR-ARCH-09/10 published 2026-12-26 with consistent catalogue/totals/tags and "
    "resolving actions; publication evidence records the live read-back (2026-12-29) and the "
    "T17 route and human review gate; rcda-practice.md updated with its RCDA phrase checks intact"
)
PY
  then fail=1; fi
}

check_rcdap2() {
  if ! python3 -I - <<'PY'
import json
import re
import sys
from pathlib import Path

MIGRATION_WORK_ITEMS = Path("migrations/0145_safe_work_items.sql")
MIGRATION_RUNWAY = Path("migrations/0148_safe_runway.sql")
RUNWAY_RS = Path("crates/actions/src/governance/runway.rs")
FEATURES_RS = Path("crates/actions/src/portfolio/features.rs")
TRACE_RS = Path("crates/store/src/trace_link.rs")
ACTIONS = Path("docs/design/data/actions.json")
TEST = Path("crates/actions/tests/architecture_runway.rs")
EVIDENCE = Path("docs/evidence/architecture-preliminary/rcda-runway-backlog-prepared.md")

read_errors = []


def read(path):
    if not path.is_file():
        read_errors.append(f"missing file: {path}")
        return ""
    return path.read_text(encoding="utf-8")


def frontmatter(text):
    if not text.startswith("---\n"):
        return {}
    end = text.find("\n---", 4)
    if end < 0:
        return {}
    fields = {}
    for line in text[4:end].splitlines():
        key, sep, value = line.partition(":")
        if sep and not line.startswith((" ", "\t")):
            fields[key.strip()] = value.strip()
    return fields


work_items = read(MIGRATION_WORK_ITEMS)
runway_sql = read(MIGRATION_RUNWAY)
runway_rs = read(RUNWAY_RS)
features_rs = read(FEATURES_RS)
trace_rs = read(TRACE_RS)
registry_text = read(ACTIONS)
test = read(TEST)
evidence = read(EVIDENCE)
def validate(work_items, runway_sql, runway_rs, features_rs, trace_rs, registry_text, test, evidence):
    errors = []

    # 1. The instruments exist: architecture enabler_kind, NFR columns/checks, runway/features/trace
    #    actions and the trace_link ends.
    if work_items:
        if not re.search(
            r"enabler_kind\s+text\s+CHECK\s*\(\s*enabler_kind\s+IN\s*\([^)]*'architecture'",
            work_items,
            re.S,
        ):
            errors.append("migrations/0145_safe_work_items.sql enabler_kind CHECK does not admit 'architecture'")
    if runway_sql:
        if "CREATE TABLE nonfunctional_requirement" not in runway_sql:
            errors.append("migrations/0148_safe_runway.sql does not create nonfunctional_requirement")
        for column in ("programme_id", "project_id", "feature_id", "quality_attribute", "target", "measurement"):
            if column not in runway_sql:
                errors.append(f"nonfunctional_requirement is missing column {column}")
        if "num_nonnulls(programme_id, project_id, feature_id) = 1" not in runway_sql:
            errors.append("nonfunctional_requirement one-scope CHECK is missing")
        for check in ("nonfunctional_requirement_target_not_blank", "nonfunctional_requirement_measurement_not_blank"):
            if check not in runway_sql:
                errors.append(f"nonfunctional_requirement is missing {check}")
    if runway_rs:
        for action in (
            "nonfunctional_requirements.create",
            "nonfunctional_requirements.get",
            "nonfunctional_requirements.list",
            "nonfunctional_requirements.update",
        ):
            if f'name = "{action}"' not in runway_rs:
                errors.append(f"crates/actions/src/governance/runway.rs has no {action}")
    if features_rs:
        if 'name = "features.create"' not in features_rs:
            errors.append("crates/actions/src/portfolio/features.rs has no features.create")
        if "ENABLER_KINDS" not in features_rs or '"architecture"' not in features_rs:
            errors.append("features.rs ENABLER_KINDS does not name architecture")
        if "validate_enabler_kind" not in features_rs:
            errors.append("features.rs does not validate enabler_kind")

    end_match = re.search(
        r"pub\s+const\s+END_TYPES:\s*\[&str;\s*(\d+)\]\s*=\s*\[(.*?)\];",
        trace_rs,
        re.S,
    )
    if not end_match:
        errors.append("crates/store/src/trace_link.rs has no END_TYPES const")
    else:
        end_types = re.findall(r'"([^"]+)"', end_match.group(2))
        for end in ("feature", "architecture_artifact"):
            if end not in end_types:
                errors.append(f"trace_link END_TYPES does not admit {end}")
    table_match = re.search(
        r"fn\s+end_table\(end_type:\s*&str\)\s*->\s*Option<&'static\s+str>\s*\{(.*?)\n\}",
        trace_rs,
        re.S,
    )
    if not table_match:
        errors.append("crates/store/src/trace_link.rs has no end_table function")
    else:
        arms = dict(re.findall(r'"([^"]+)"\s*=>\s*Some\("([^"]+)"\)', table_match.group(1)))
        if arms.get("feature") != "feature":
            errors.append("trace_link end_table does not map feature -> feature")
        if arms.get("architecture_artifact") != "architecture_artifact":
            errors.append("trace_link end_table does not map architecture_artifact -> architecture_artifact")

    names = set()
    if registry_text:
        try:
            registry = json.loads(registry_text)
            names = set(registry["actions"])
        except (json.JSONDecodeError, KeyError, TypeError) as error:
            errors.append(f"docs/design/data/actions.json unreadable: {error}")
    for action in (
        "features.create",
        "features.get",
        "features.list",
        "nonfunctional_requirements.create",
        "nonfunctional_requirements.get",
        "nonfunctional_requirements.list",
        "nonfunctional_requirements.update",
        "trace_links.create",
        "trace_links.list",
        "architecture.artifacts_create",
        "architecture.artifacts_get",
    ):
        if action not in names:
            errors.append(f"docs/design/data/actions.json is missing {action}")

    # 2. The integration test exists and exercises the enabler, NFR, trace round-trip and refusals.
    if test:
        for needle in (
            "async fn architecture_runway_enabler_nfr_and_artifact_trace()",
            "features.create",
            "features.get",
            "features.list",
            "enabler_kind",
            '"architecture"',
            "architecture.artifacts_create",
            "nonfunctional_requirements.create",
            "nonfunctional_requirements.list",
            "feature_id",
            "quality_attribute",
            "target",
            "measurement",
            "trace_links.create",
            "trace_links.list",
            "from_type",
            "to_type",
            "architecture_artifact",
            "blank_target",
            "blank_measurement",
            "multi_scope",
            "unknown_artifact",
            '"scope"',
            "422",
            "404",
            "Uuid::now_v7()",
        ):
            if needle not in test:
                errors.append(f"crates/actions/tests/architecture_runway.rs does not exercise {needle!r}")

    # 3. Runway evidence records the live read-back (2026-12-29), grounded in a recorded concern,
    #    with the exact invoked payloads.
    if evidence:
        low = evidence.lower()
        fm = frontmatter(evidence)
        if fm.get("status") != "executed":
            errors.append(
                f"rcda-runway-backlog-prepared.md frontmatter status is {fm.get('status')!r}, expected 'executed'"
            )
        if fm.get("owner") != "programme-architect":
            errors.append(
                f"rcda-runway-backlog-prepared.md owner is {fm.get('owner')!r}, expected 'programme-architect'"
            )
        if not fm.get("reviewer"):
            errors.append("rcda-runway-backlog-prepared.md has no reviewer")
        for needle in (
            "executed",
            "live read-back 2026-12-29",
            "01a2c1cc-239d-79d0-a109-975638e8a28b",
            "01a2c1cc-38c8-7fdf-b830-013635a1cc3d",
            "01a2c1cc-4eb6-7282-b42c-6ecea02d7fbc",
            "01a2c1cc-5619-71bf-90d3-05a59535662c",
            "01a1e9e0-ced2-7769-b12f-f6fba0997914",
            "01a29281-ea0a-765f-8ef6-2b5f0d015b7e",
            "01a1f2c1-1399-75fe-b9ec-33018daf4067",
            "RUNWAY-ART16",
            "NFR-ART16-UNIQUE-GROUP",
            "instrument proof",
            "ephemeral postgres",
            "duplicate-group-20261210T194219Z.json",
            "01a1f2ca-fdf6-7698-b685-e1e94dd454be",
            "01a1f2c2-3e8c-730f-906d-cd2baf65722a",
            "ART.16",
            "enabler_kind",
            "architecture",
            "nonfunctional_requirement",
            "quality_attribute",
            "target",
            "measurement",
            "features.create",
            "features.get",
            "architecture.artifacts_create",
            "nonfunctional_requirements.create",
            "nonfunctional_requirements.list",
            "trace_links.create",
            "trace_links.list",
        ):
            if needle not in evidence and needle.lower() not in low:
                errors.append(f"rcda-runway-backlog-prepared.md is missing {needle!r}")
        for stale in (
            "status: pending",
            "live-pending",
            "not recorded live",
            "live calls pending",
            "no live receipt",
            "the completion table below stays pending",
        ):
            if stale in low:
                errors.append(f"rcda-runway-backlog-prepared.md still claims the stale pending state: {stale!r}")
        blocks = re.findall(r"```json\s*\n(.*?)\n```", evidence, re.S)
        if len(blocks) < 4:
            errors.append(f"rcda-runway-backlog-prepared.md has {len(blocks)} JSON payload blocks, expected 4")
        payloads = []
        for block in blocks:
            try:
                payloads.append(json.loads(block))
            except json.JSONDecodeError as error:
                errors.append(f"rcda-runway-backlog-prepared.md has invalid JSON payload: {error}")
        if not any(
            isinstance(p, dict) and p.get("enabler_kind") == "architecture" and p.get("key") and p.get("tranche_id")
            for p in payloads
        ):
            errors.append("runway evidence has no features.create payload with enabler_kind architecture")
        if not any(
            isinstance(p, dict)
            and p.get("feature_id")
            and p.get("quality_attribute")
            and str(p.get("target", "")).strip()
            and str(p.get("measurement", "")).strip()
            for p in payloads
        ):
            errors.append("runway evidence has no nonfunctional_requirements.create payload with scope, attribute, target and measurement")
        if not any(
            isinstance(p, dict)
            and p.get("project_id")
            and p.get("artifact_type_id")
            and p.get("phase_code")
            and p.get("title")
            and p.get("artifact_kind")
            for p in payloads
        ):
            errors.append("runway evidence has no architecture.artifacts_create payload")
        if not any(
            isinstance(p, dict)
            and p.get("from_type") == "feature"
            and p.get("to_type") == "architecture_artifact"
            and p.get("from_id")
            and p.get("to_id")
            for p in payloads
        ):
            errors.append("runway evidence has no trace_links.create payload from feature to architecture_artifact")
    return errors


errors = read_errors + validate(work_items, runway_sql, runway_rs, features_rs, trace_rs, registry_text, test, evidence)

# Fail-closed negative fixture: a tampered integration-test copy must be refused with the named
# missing-proof error.
tampered_test = test.replace("async fn architecture_runway_enabler_nfr_and_artifact_trace()", "async fn tampered_test()", 1)
if tampered_test == test:
    print("FAIL: RCDAP.2 negative fixture could not tamper the integration test")
    sys.exit(1)
tamper_errors = validate(work_items, runway_sql, runway_rs, features_rs, trace_rs, registry_text, tampered_test, evidence)
expected = "does not exercise 'async fn architecture_runway_enabler_nfr_and_artifact_trace()'"
if not any(expected in error for error in tamper_errors):
    print(f"FAIL: RCDAP.2 negative fixture (missing integration test) was not refused with {expected!r}: {tamper_errors[:5]}")
    sys.exit(1)

if errors:
    for error in errors:
        print("FAIL:", error)
    sys.exit(1)
print(
    "ok: RCDAP.2 architecture-runway instruments present; integration test "
    "crates/actions/tests/architecture_runway.rs is instrument proof (ephemeral Postgres, local) "
    "exercising the enabler/NFR/trace round-trip and refusals; runway evidence records the live "
    "read-back (2026-12-29): RUNWAY-ART16 feature, artefact, NFR and trace link"
)
PY
  then fail=1; fi
}

case "$scenario" in
  RCDAP.1) check_rcdap1 ;;
  RCDAP.2) check_rcdap2 ;;
  "") check_rcdap1; check_rcdap2 ;;
  *)
    echo "usage: bash scripts/ci/tests/rcda_procedure_publication.sh [RCDAP.1|RCDAP.2]" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "rcda_procedure_publication: FAIL" >&2
  exit 1
fi
