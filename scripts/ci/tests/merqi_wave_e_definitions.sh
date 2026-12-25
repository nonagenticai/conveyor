#!/usr/bin/env bash
# Wave E deferred-capability local definitions (ruling 26 lifted 2026-12-22, local build-out only).
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_wave_e_definitions.sh WVE.1
#   bash scripts/ci/tests/merqi_wave_e_definitions.sh WVE.2
#   bash scripts/ci/tests/merqi_wave_e_definitions.sh WVE.3
#   bash scripts/ci/tests/merqi_wave_e_definitions.sh WVE.4
#   bash scripts/ci/tests/merqi_wave_e_definitions.sh WVE.5
#   bash scripts/ci/tests/merqi_wave_e_definitions.sh WVE.6
#   bash scripts/ci/tests/merqi_wave_e_definitions.sh WVE.7
#   bash scripts/ci/tests/merqi_wave_e_definitions.sh WVE.8
#   bash scripts/ci/tests/merqi_wave_e_definitions.sh            # runs all eight scenarios
#
# Reads committed source and docs only: no network, no clock, no database, no cargo compile.
# Each scenario prints one `ok: WVE.<n> ...` / `FAIL: WVE.<n> ...` line and exits non-zero on
# failure; unknown scenario exits 2.
#
# @verify=WVE.1 conversational-sdr.md defines the conversational SDR locally (transcript store
#                 conversations.*, lead.capture/qualify/handover seams, agent site channel
#                 external), cites HEAD vs absent, has Gherkin @verify scenarios, required
#                 dependencies/blockers, live-pending honesty and non-claims; negative fixtures
#                 (missing item, invented shipped capability, live claimed done, missing @verify,
#                 missing section, missing blocker, ungrounded path) are refused.
# @verify=WVE.2 sales-pipeline.md defines the M3 sales pipeline locally over the #2719 surface
#                 (sales.advance/sales.approve, campaign.*, lead.*), M3 brief acceptance and
#                 M2/M5A dependencies; live-pending; negative fixtures refused.
# @verify=WVE.3 proposals-pricing-contracts.md defines proposals/pricing/contracts locally over
#                 documents.*, approvals.*, strategy.claim_use and email.send, truthfully naming
#                 the studio.proposal_decide and architecture-contract name collisions and the
#                 absent pricing/proposal/sales-contract actions; live-pending; negative
#                 fixtures refused.
# @verify=WVE.4 client-tenant-campaigns.md defines B/C client-tenant campaigns as reuse of the
#                 tenant A procedures (ruling 27, commonpractice tenant C, campaign.create strict
#                 anchors, tenant RLS); live-pending; negative fixtures refused.
# @verify=WVE.5 locales.md defines the remaining seven locales (ar de es fr he nl pl) over
#                 site.plan locale rows, site.publish/site.verify markers and the page-spec
#                 en_only/catalogs policy, recording absent i18n catalogs; live-pending; negative
#                 fixtures refused.
# @verify=WVE.6 u7-merqi-site-retirement.md defines merqi-site retirement (U7) from the measured
#                 site-parity inventory and D12 rulings 10/20, with no live retirement act; U7
#                 dependencies/blockers named; live-pending; negative fixtures refused.
# @verify=WVE.7 u8-gtm-engine.md defines the GTM engine (U8) as a governed procedures/runs loop
#                 over existing strategy/research/analyse/produce/site/blog/lead/campaign actions,
#                 absent gtm.* and output-standard GTM category, ruling 26 boundary; live-pending;
#                 negative fixtures refused.
# @verify=WVE.8 README.md carries the scope, the ruling 26 lift note (owner 2026-12-22, local
#                 build-out only, no live writes), the seven Wave E items, the M7 pointer
#                 (docs/plans/merqi/M7/, not authored here), and the book boundary/exclusion
#                 (ruling 29, no book plan); negative fixtures (missing item, book plan authored,
#                 book boundary dropped, M7 pointer dropped, live claimed done, missing heading)
#                 are refused.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$ROOT" "$tag" <<'PY'
import copy
import json
import re
import sys
from pathlib import Path

ROOT = Path(sys.argv[1])
TAG = sys.argv[2]

README_REL = "docs/plans/merqi/wave-e/README.md"
ACTIONS_REL = "docs/design/data/actions.json"
WAVE_DIR = "docs/plans/merqi/wave-e"

ITEMS = {
    "WVE.1": {
        "rel": f"{WAVE_DIR}/conversational-sdr.md",
        "doc": "merqi/wave-e/conversational-sdr",
        "deps": [
            "ruling 26", "owner approval", "agent", "conversations.", "lead.",
            "#3164", "#3337", "M4",
        ],
    },
    "WVE.2": {
        "rel": f"{WAVE_DIR}/sales-pipeline.md",
        "doc": "merqi/wave-e/sales-pipeline",
        "deps": [
            "M2", "M5A", "ruling 26", "M3", "sales.advance", "sales.approve",
            "#3164", "#3337",
        ],
    },
    "WVE.3": {
        "rel": f"{WAVE_DIR}/proposals-pricing-contracts.md",
        "doc": "merqi/wave-e/proposals-pricing-contracts",
        "deps": [
            "M3", "M2", "M8", "documents.", "approvals.", "ruling 26", "#3164",
        ],
    },
    "WVE.4": {
        "rel": f"{WAVE_DIR}/client-tenant-campaigns.md",
        "doc": "merqi/wave-e/client-tenant-campaigns",
        "deps": [
            "Wave D", "M8", "tenant A", "tenant C", "commonpractice",
            "ruling 27", "campaign.create", "#3337",
        ],
    },
    "WVE.5": {
        "rel": f"{WAVE_DIR}/locales.md",
        "doc": "merqi/wave-e/locales",
        "deps": [
            "W1", "U7", "site.plan", "site.publish", "site.verify",
            "en_only", "catalogs", "ar", "de", "es", "fr", "he", "nl", "pl", "#3164",
        ],
    },
    "WVE.6": {
        "rel": f"{WAVE_DIR}/u7-merqi-site-retirement.md",
        "doc": "merqi/wave-e/u7-merqi-site-retirement",
        "deps": [
            "U7", "U4", "U5", "W1", "merqi-site", "websites", "locales", "D12",
        ],
    },
    "WVE.7": {
        "rel": f"{WAVE_DIR}/u8-gtm-engine.md",
        "doc": "merqi/wave-e/u8-gtm-engine",
        "deps": [
            "M8", "Wave D", "M4", "ruling 26", "ruling 27", "strategy.",
            "research.", "#3164", "#3337",
        ],
    },
}

ITEM_HEADINGS = [
    "## Ruling 26 status",
    "## What exists at HEAD",
    "## What is absent or designed",
    "## Local definition",
    "## Acceptance criteria",
    "## Dependencies and blockers",
    "## Live-pending",
    "## Non-claims",
]

README_HEADINGS = [
    "## Ruling 26 lift note",
    "## Scope",
    "## Out of scope",
    "## Live-pending",
    "## Non-claims",
]

PATH_PREFIXES = (
    "docs/",
    "crates/",
    "apps/",
    "migrations/",
    "scripts/",
    "seed/",
    "acceptance/",
)

# Document schema labels that look dotted but are not action names.
SCHEMA_TOKENS = {"site.page_spec"}

ACTION_RE = re.compile(r"^[a-z][a-z0-9_]*\.[a-z][a-z0-9_]*$")
WILDCARD_ACTION_RE = re.compile(r"^([a-z][a-z0-9_]*)\.\*$")
PATH_RE = re.compile(r"^(?:docs|crates|apps|migrations|scripts|seed|acceptance)/")

FORBIDDEN_LIVE_PATTERNS = [
    (re.compile(r"(?i)live[_ ]?(?:status|run|acceptance)\s*[:=]\s*(?:done|complete|completed|passed|green|achieved)\b"),
     "live status claimed done"),
    (re.compile(r"(?i)\bclaimed\s*[:=]\s*true\b"), "live claimed true"),
    (re.compile(r"(?i)\bwave e\b[^.\n]{0,40}\b(?:is|was)\s+(?:done|complete|completed)\b"),
     "wave E claimed done"),
    (re.compile(r"(?i)\b(?:all|every) live (?:acts?|writes?|checks?) (?:are |were )?(?:done|complete|completed)\b"),
     "live acts claimed done"),
    (re.compile(r"(?i)\bno live-pending\b"), "live-pending dropped"),
    (re.compile(r"(?i)\bstatus\s*[:=]\s*`?(?:done|complete|completed|shipped|delivered)\b"),
     "status claimed done"),
]

# Shared in-memory definitions replaceable by negative fixtures.
class Texts(dict):
    pass


def load_actions(errors):
    rel = ROOT / ACTIONS_REL
    try:
        data = json.loads(rel.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        errors.append(f"{ACTIONS_REL} is unreadable: {exc}")
        return set()
    raw = data.get("actions") if isinstance(data, dict) else data
    names = set()
    for entry in raw if isinstance(raw, list) else []:
        if isinstance(entry, dict):
            name = entry.get("name")
        else:
            name = entry
        if isinstance(name, str):
            names.add(name)
    if not names:
        errors.append(f"{ACTIONS_REL} names no actions")
    return names


def load_texts(errors):
    texts = Texts()
    rels = [README_REL] + [spec["rel"] for spec in ITEMS.values()]
    for rel in rels:
        path = ROOT / rel
        if not path.is_file():
            texts[rel] = None
            continue
        try:
            texts[rel] = path.read_text(encoding="utf-8")
        except OSError as exc:
            errors.append(f"{rel} is unreadable: {exc}")
            texts[rel] = None
    return texts


def parse_frontmatter(text):
    if not text or not text.startswith("---\n"):
        return None
    end = text.find("\n---\n", 4)
    if end < 0:
        return None
    fm = {}
    for line in text[4:end].splitlines():
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        if ":" not in line:
            continue
        key, value = line.split(":", 1)
        fm[key.strip()] = value.strip()
    return fm


def split_sections(text):
    sections = {}
    current = None
    buf = []
    for line in (text or "").splitlines():
        if line.startswith("## "):
            if current is not None:
                sections[current] = "\n".join(buf)
            current = line.strip()
            buf = []
        elif current is not None:
            buf.append(line)
    if current is not None:
        sections[current] = "\n".join(buf)
    return sections


def check_frontmatter(rel, text, expected_doc, problems):
    fm = parse_frontmatter(text)
    if fm is None:
        problems.append(f"{rel}: missing or malformed frontmatter")
        return
    expected = {
        "document": expected_doc,
        "status": "draft",
        "owner": "solution-architect",
        "reviewer": "SRO",
        "review_date": "2027-01-15",
        "live_status": "live-pending",
    }
    for key, value in expected.items():
        if fm.get(key) != value:
            problems.append(
                f"{rel}: frontmatter {key} must be {value!r} (got {fm.get(key)!r})"
            )


def check_forbidden_live(rel, text, problems):
    for pattern, label in FORBIDDEN_LIVE_PATTERNS:
        if pattern.search(text or ""):
            problems.append(f"{rel}: forbidden live claim ({label})")


def check_exists_section(rel, exists, actions, problems):
    if not exists or not exists.strip():
        problems.append(f"{rel}: '## What exists at HEAD' is empty")
        return
    path_ok = 0
    action_ok = 0
    for raw in re.findall(r"`([^`\n]+)`", exists):
        token = raw.strip().rstrip(".,;:)")
        if token.startswith(PATH_PREFIXES):
            base = token.split("::", 1)[0]
            base = re.sub(r":\d+(?:-\d+)?$", "", base)
            if not base:
                continue
            if not (ROOT / base).exists():
                problems.append(f"{rel}: cited path does not exist: {base}")
            else:
                path_ok += 1
            continue
        if token in SCHEMA_TOKENS:
            continue
        if ACTION_RE.match(token):
            if token not in actions:
                problems.append(
                    f"{rel}: action token {token!r} is not in {ACTIONS_REL} "
                    f"(invented shipped capability)"
                )
            else:
                action_ok += 1
            continue
        m = WILDCARD_ACTION_RE.match(token)
        if m:
            prefix = m.group(1) + "."
            if not any(name.startswith(prefix) for name in actions):
                problems.append(
                    f"{rel}: action namespace {token!r} has no action in {ACTIONS_REL} "
                    f"(invented shipped capability)"
                )
            else:
                action_ok += 1
    if path_ok == 0:
        problems.append(f"{rel}: '## What exists at HEAD' cites no existing repo path")
    if action_ok == 0:
        problems.append(f"{rel}: '## What exists at HEAD' cites no registered action")


def check_acceptance(rel, item_num, acceptance, problems):
    if not acceptance or not acceptance.strip():
        problems.append(f"{rel}: '## Acceptance criteria' is empty")
        return
    blocks = re.findall(r"```gherkin\s*\n(.*?)```", acceptance, re.S)
    if not blocks:
        problems.append(f"{rel}: no gherkin block in '## Acceptance criteria'")
    seen = []
    scenario_count = 0
    for block in blocks:
        lines = block.splitlines()
        for idx, line in enumerate(lines):
            m = re.match(r"^\s*Scenario(?:\s+Outline)?:\s*(.+?)\s*$", line)
            if not m:
                continue
            scenario_count += 1
            name = m.group(1)
            prev = ""
            for back in range(idx - 1, -1, -1):
                if lines[back].strip():
                    prev = lines[back].strip()
                    break
            tag_m = re.match(r"^@verify=(WVE\.[0-9]+\.[0-9]+)$", prev)
            if not tag_m:
                problems.append(f"{rel}: Scenario {name!r} has no @verify tag")
            else:
                tag = tag_m.group(1)
                if not tag.startswith(f"WVE.{item_num}."):
                    problems.append(
                        f"{rel}: Scenario {name!r} @verify {tag} does not match WVE.{item_num}.*"
                    )
                seen.append(tag)
            body_lines = []
            for nxt in range(idx + 1, len(lines)):
                if re.match(r"^\s*(?:@verify=|Scenario(?:\s+Outline)?:)", lines[nxt]):
                    break
                body_lines.append(lines[nxt])
            body = "\n".join(body_lines)
            for keyword in ("Given", "When", "Then"):
                if not re.search(rf"(?im)^\s*{keyword}\b", body):
                    problems.append(
                        f"{rel}: Scenario {name!r} is missing a {keyword} step"
                    )
    all_tags = re.findall(r"@verify=([^\s`]+)", acceptance)
    if len(all_tags) != len(seen):
        problems.append(f"{rel}: every @verify tag must belong to one Scenario")
    if len(seen) != len(set(seen)):
        problems.append(f"{rel}: duplicate @verify ids")
    if scenario_count < 2:
        problems.append(f"{rel}: fewer than two acceptance scenarios")
    if "Verify:" not in acceptance:
        problems.append(f"{rel}: missing Verify line in '## Acceptance criteria'")
    elif "scripts/ci/tests/merqi_wave_e_definitions.sh" not in acceptance:
        problems.append(f"{rel}: Verify line does not name the Wave E harness")


def validate_item(item_key, texts, actions):
    spec = ITEMS[item_key]
    rel = spec["rel"]
    item_num = int(item_key.split(".", 1)[1])
    text = texts.get(rel)
    problems = []
    if text is None or not text.strip():
        return [f"{rel}: missing or empty Wave E definition"]
    check_frontmatter(rel, text, spec["doc"], problems)
    sections = split_sections(text)
    for heading in ITEM_HEADINGS:
        if heading not in sections:
            problems.append(f"{rel}: missing required section {heading!r}")
        elif not sections[heading].strip():
            problems.append(f"{rel}: required section {heading!r} is empty")

    ruling = sections.get("## Ruling 26 status", "")
    ruling_lower = " ".join(ruling.lower().split())
    for token in ("2026-12-22", "ruling 26", "local", "no live writes", "live-pending"):
        if token not in ruling_lower:
            problems.append(
                f"{rel}: '## Ruling 26 status' missing {token!r}"
            )

    check_exists_section(rel, sections.get("## What exists at HEAD", ""), actions, problems)

    acceptance = sections.get("## Acceptance criteria", "")
    check_acceptance(rel, item_num, acceptance, problems)

    deps = sections.get("## Dependencies and blockers", "")
    deps_lower = " ".join(deps.lower().split())
    for token in spec["deps"]:
        if token.lower() not in deps_lower:
            problems.append(
                f"{rel}: missing dependency/blocker token {token!r} in '## Dependencies and blockers'"
            )

    live = sections.get("## Live-pending", "")
    live_lower = " ".join(live.lower().split())
    if "live-pending" not in live_lower:
        problems.append(f"{rel}: '## Live-pending' does not state live-pending")
    if "no live state claimed" not in live_lower:
        problems.append(f"{rel}: '## Live-pending' does not state no live state claimed")

    nonclaims = sections.get("## Non-claims", "")
    bullets = [ln for ln in nonclaims.splitlines() if ln.strip().startswith("- ")]
    if len(bullets) < 2:
        problems.append(f"{rel}: '## Non-claims' needs at least two explicit non-claims")
    if not re.search(r"(?i)\b(?:not|no)\b", nonclaims):
        problems.append(f"{rel}: '## Non-claims' does not state a negative")

    check_forbidden_live(rel, text, problems)
    return problems


def validate_readme(texts, actions):
    rel = README_REL
    text = texts.get(rel)
    problems = []
    if text is None or not text.strip():
        return [f"{rel}: missing or empty Wave E README"]
    check_frontmatter(rel, text, "merqi/wave-e/README", problems)
    sections = split_sections(text)
    for heading in README_HEADINGS:
        if heading not in sections:
            problems.append(f"{rel}: missing required section {heading!r}")
        elif not sections[heading].strip():
            problems.append(f"{rel}: required section {heading!r} is empty")

    lift = " ".join(sections.get("## Ruling 26 lift note", "").lower().split())
    for token in (
        "owner",
        "2026-12-22",
        "ruling 26",
        "local build-out only",
        "no live writes",
        "no live state claimed",
        "live-pending",
    ):
        if token not in lift:
            problems.append(f"{rel}: '## Ruling 26 lift note' missing {token!r}")

    for key, spec in ITEMS.items():
        fname = Path(spec["rel"]).name
        if fname not in text:
            problems.append(f"{rel}: README does not name Wave E item file {fname!r}")
        item_text = texts.get(spec["rel"])
        if item_text is None or not item_text.strip():
            problems.append(f"{rel}: Wave E item {fname!r} is missing or empty")

    low = text.lower()
    out = sections.get("## Out of scope", "").lower()
    if "ruling 29" not in low:
        problems.append(f"{rel}: book boundary missing ruling 29")
    if "no book plan" not in low or "no book gtm" not in low:
        problems.append(f"{rel}: book boundary missing no book plan / no book GTM")
    if "book" not in out:
        problems.append(f"{rel}: '## Out of scope' does not record the book product")
    for rel_key in list(texts.keys()):
        if Path(rel_key).name.lower().startswith("book") and Path(rel_key).suffix == ".md":
            problems.append(
                f"{rel}: a book plan file exists in {WAVE_DIR} (ruling 29 excludes it)"
            )
    if "M7" not in text or "docs/plans/merqi/M7/" not in text:
        problems.append(f"{rel}: M7 pointer (docs/plans/merqi/M7/) missing")
    if not (ROOT / "docs/plans/merqi/M0/briefs/M7-cutover-decommission.md").is_file():
        problems.append(f"{rel}: M7 brief path is missing at HEAD")

    live = " ".join(sections.get("## Live-pending", "").lower().split())
    if "live-pending" not in live or "no live state claimed" not in live:
        problems.append(f"{rel}: '## Live-pending' is not honestly live-pending")

    nonclaims = sections.get("## Non-claims", "")
    bullets = [ln for ln in nonclaims.splitlines() if ln.strip().startswith("- ")]
    if len(bullets) < 2:
        problems.append(f"{rel}: '## Non-claims' needs at least two explicit non-claims")

    check_forbidden_live(rel, text, problems)
    return problems


def insert_before_heading(text, heading, addition):
    marker = heading
    if marker not in text:
        return text + "\n" + addition + "\n"
    return text.replace(marker, addition + "\n\n" + marker, 1)


def check_negative_fixtures(base_texts, base_problems, fixtures, validate_fn, label):
    """Every mutated defect must add a fresh problem matching the intended reason."""
    accepted = []
    wrong_reason = []
    refused = 0
    baseline = "\n".join(base_problems).lower()
    for name, mutate, expect in fixtures:
        mutated = copy.deepcopy(base_texts)
        mutate(mutated)
        problems = validate_fn(mutated)
        joined = "\n".join(problems)
        if not problems:
            accepted.append(name)
            continue
        new_text = joined.lower()
        if expect.lower() not in new_text:
            wrong_reason.append(f"{name} (expected {expect!r}, got: {joined[:300]})")
            continue
        # Require the defect to add something beyond the clean baseline problems.
        if new_text == baseline:
            wrong_reason.append(f"{name} (no new problem added)")
            continue
        refused += 1
    errs = []
    if accepted:
        errs.append(f"{label}: negative fixtures accepted: {', '.join(accepted)}")
    if wrong_reason:
        errs.append(f"{label}: negative fixtures failed for the wrong reason: {'; '.join(wrong_reason)}")
    return errs, refused


def fail_and_exit(messages):
    for message in messages:
        print(f"FAIL: {TAG} {message}")
    raise SystemExit(1)


if TAG in ITEMS:
    load_errors = []
    actions = load_actions(load_errors)
    texts = load_texts(load_errors)
    spec = ITEMS[TAG]
    rel = spec["rel"]
    base = load_errors + validate_item(TAG, texts, actions)
    if base:
        fail_and_exit(base)

    fixtures = [
        (
            "missing item",
            lambda t, rel=rel: t.__setitem__(rel, None),
            "missing or empty",
        ),
        (
            "invented shipped capability action",
            lambda t, rel=rel: t.__setitem__(
                rel,
                insert_before_heading(
                    t[rel], "## What is absent or designed",
                    "- Invented capability: `website.respond`.",
                ),
            ),
            "not in docs/design/data/actions.json",
        ),
        (
            "invented shipped capability namespace",
            lambda t, rel=rel: t.__setitem__(
                rel,
                insert_before_heading(
                    t[rel], "## What is absent or designed",
                    "- Invented namespace: `website.*`.",
                ),
            ),
            "has no action in",
        ),
        (
            "live claimed done",
            lambda t, rel=rel: t.__setitem__(
                rel, t[rel].replace("live_status: live-pending", "live_status: done", 1)
            ),
            "live_status must be",
        ),
        (
            "live claimed true in live-pending section",
            lambda t, rel=rel: t.__setitem__(
                rel,
                re.sub(
                    r"(## Live-pending\s*\n)(.*?)(\n## )",
                    lambda m: m.group(1) + "Status: done; claimed: true.\n" + m.group(3),
                    t[rel],
                    count=1,
                    flags=re.S,
                ),
            ),
            "forbidden live claim",
        ),
        (
            "missing @verify",
            lambda t, rel=rel: t.__setitem__(
                rel, re.sub(r"^\s*@verify=WVE\.[0-9]+\.[0-9]+\n", "", t[rel], count=1, flags=re.M)
            ),
            "no @verify",
        ),
        (
            "missing required section",
            lambda t, rel=rel: t.__setitem__(
                rel, t[rel].replace("## Non-claims", "## Other notes", 1)
            ),
            "missing required section",
        ),
        (
            "missing dependency blocker",
            lambda t, rel=rel, tok=spec["deps"][0]: t.__setitem__(
                rel,
                re.sub(
                    r"(## Dependencies and blockers\s*\n)(.*?)(?=\n## )",
                    lambda m: m.group(1)
                    + m.group(2).replace(tok, "REMOVED_TOKEN").replace(
                        tok.lower(), "removed_token"
                    )
                    + "\n",
                    t[rel],
                    count=1,
                    flags=re.S,
                ),
            ),
            "missing dependency/blocker token",
        ),
        (
            "ungrounded path",
            lambda t, rel=rel: t.__setitem__(
                rel,
                insert_before_heading(
                    t[rel], "## What is absent or designed",
                    "- Invented path: `crates/actions/src/site/imaginary.rs`.",
                ),
            ),
            "cited path does not exist",
        ),
    ]
    fixture_errors, refused = check_negative_fixtures(
        texts,
        base,
        fixtures,
        lambda t: validate_item(TAG, t, actions),
        TAG,
    )
    if fixture_errors:
        fail_and_exit(fixture_errors)
    print(
        f"ok: {TAG} {Path(rel).name} defines its Wave E item locally "
        f"(HEAD vs absent grounding, Gherkin @verify scenarios, dependencies/blockers, "
        f"live-pending honesty, non-claims); {refused} negative fixtures refused"
    )

elif TAG == "WVE.8":
    load_errors = []
    actions = load_actions(load_errors)
    texts = load_texts(load_errors)
    base = load_errors + validate_readme(texts, actions)
    if base:
        fail_and_exit(base)

    fixtures = [
        (
            "missing item file",
            lambda t: t.__setitem__(f"{WAVE_DIR}/locales.md", None),
            "missing or empty",
        ),
        (
            "missing item link in README",
            lambda t: t.__setitem__(
                README_REL, t[README_REL].replace("locales.md", "locales-missing.md")
            ),
            "does not name wave e item file",
        ),
        (
            "book plan authored",
            lambda t: t.__setitem__(
                f"{WAVE_DIR}/book-plan.md", "# Book plan\n\nThis should not exist.\n"
            ),
            "book plan file exists",
        ),
        (
            "book boundary dropped",
            lambda t: t.__setitem__(
                README_REL,
                t[README_REL]
                .replace("ruling 29", "ruling 30")
                .replace("No book plan and no book GTM are authored here", "recorded"),
            ),
            "book boundary",
        ),
        (
            "M7 pointer dropped",
            lambda t: t.__setitem__(
                README_REL, t[README_REL].replace("docs/plans/merqi/M7/", "elsewhere")
            ),
            "m7 pointer",
        ),
        (
            "live claimed done in README",
            lambda t: t.__setitem__(
                README_REL,
                t[README_REL].replace("live_status: live-pending", "live_status: done", 1),
            ),
            "live_status must be",
        ),
        (
            "missing required heading",
            lambda t: t.__setitem__(
                README_REL, t[README_REL].replace("## Non-claims", "## Other", 1)
            ),
            "missing required section",
        ),
        (
            "ruling 26 lift note dropped",
            lambda t: t.__setitem__(
                README_REL,
                t[README_REL].replace("2026-12-22", "2026-12-21"),
            ),
            "missing '2026-12-22'",
        ),
    ]
    fixture_errors, refused = check_negative_fixtures(
        texts,
        base,
        fixtures,
        lambda t: validate_readme(t, actions),
        "WVE.8",
    )
    if fixture_errors:
        fail_and_exit(fixture_errors)
    print(
        f"ok: WVE.8 README scope, ruling 26 lift note (owner 2026-12-22, local build-out only, "
        f"no live writes), seven Wave E items, M7 pointer and book exclusion (ruling 29, no book "
        f"plan) are defined; {refused} negative fixtures refused"
    )
else:
    print(f"FAIL: {TAG} unknown scenario")
    raise SystemExit(2)
PY
  then
    fail=1
  fi
}

case "$scenario" in
  WVE.1 | WVE.2 | WVE.3 | WVE.4 | WVE.5 | WVE.6 | WVE.7 | WVE.8) run_check "$scenario" ;;
  "")
    run_check WVE.1
    run_check WVE.2
    run_check WVE.3
    run_check WVE.4
    run_check WVE.5
    run_check WVE.6
    run_check WVE.7
    run_check WVE.8
    ;;
  *)
    echo "usage: bash scripts/ci/tests/merqi_wave_e_definitions.sh WVE.1|WVE.2|WVE.3|WVE.4|WVE.5|WVE.6|WVE.7|WVE.8" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "merqi_wave_e_definitions: FAIL" >&2
  exit 1
fi
