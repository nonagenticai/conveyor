#!/usr/bin/env bash
# Wave E.4 / WP-M2 — client-tenant (B/C) strategy + brand content packages + cross-tenant
# grounding (offline static harness).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_tenant_bc_content.sh WVE.4.1
#   bash scripts/ci/tests/merqi_tenant_bc_content.sh WVE.4.2
#   bash scripts/ci/tests/merqi_tenant_bc_content.sh WVE.4.3
#   bash scripts/ci/tests/merqi_tenant_bc_content.sh WVE.4.4
#   bash scripts/ci/tests/merqi_tenant_bc_content.sh        # runs all four scenarios
#
# Reads committed source and docs only — no network, no clock, no database, no compile. Each
# scenario prints one `ok: <id>` / `FAIL: <id>` line and exits non-zero on failure; unknown
# scenario exits 2.
#
# @verify=WVE.4.1 tenant B (raisemytickets / raisemyticket) and tenant C (commonpractice)
#                 strategy + brand content packages in docs/plans/merqi/M8/tenant-b/ and
#                 docs/plans/merqi/M8/tenant-c/ cover positioning, ICP, personas, evidence-backed
#                 claims, messaging and brand identity (name, voice, visuals, narrative, PVI
#                 candidate identity); every claim resolves to an existing published repository
#                 document and section with its verbatim quote; brand facts resolve to recorded
#                 sources with unavailable fields recorded as GAPs; manifests match file hashes;
#                 negative fixtures (missing cited section, missing path, fabricated quote,
#                 copied sibling/tenant-A citation, unrecorded colour, missing placement, missing
#                 element, claimed approval, wrong tenant identity) are refused.
# @verify=WVE.4.2 one tenant cannot read another tenant's campaign, lead or conversation rows:
#                 both packages declare tenant-scoped isolation with no shared data; the RLS
#                 migrations enable + force tenant_isolation on campaign, lead, sales_transition,
#                 lead_qualification, lead_handover, strategy_set/claim/brand tables and
#                 conversation/conversation_turn; the source-complete test file covers
#                 WVE.4.2; the Wave E.4 definition records the boundary; negative fixtures
#                 (shared data true, cross-tenant reads allowed, RLS table dropped, FORCE RLS
#                 removed) are refused.
# @verify=WVE.4.3 commonpractice (tenant C) is the second strategy subject through the same
#                 strategy.* actions: the five strategy actions exist in strategy.rs and the
#                 action registry, no forked commonpractice/raisemyticket action exists, the
#                 provisioning source names the canonical tenant and site slugs, both packages
#                 map to the same five actions and the Wave E.4 definition records the reuse;
#                 negative fixtures (forked client action, removed strategy action, missing
#                 provisioning slug, wrong subject, forked authoring action) are refused.
# @verify=WVE.4.4 no client-tenant campaign is claimed live before the tenant A proof: both
#                 packages' evidence records mark documents.*/strategy.* authoring and person
#                 approval of every claim and the brand identity live-pending, with no approval
#                 row, live row or agent self-approval claimed; the Wave E.4 definition records
#                 the local packages and the live-pending blockers (#3164, #3337, Wave D tenant A
#                 proof, owner approval); negative fixtures (approved claim, non-null approval_id,
#                 missing claim approval, approved identity, done authoring act, agent
#                 self-approval, approved package claim, claimed live run, live status done,
#                 wave-e claimed live, non-live evidence row) are refused.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$tag" <<'PY'
import copy
import hashlib
import json
import re
import sys
from pathlib import Path

ROOT = Path.cwd()
TAG = sys.argv[1] if len(sys.argv) > 1 else ""

PUBLISHED_ROOT_DOCS = {
    "README.md",
    "CONTRIBUTING.md",
    "SECURITY.md",
    "CODE_OF_CONDUCT.md",
}

TENANTS = {
    "B": {
        "key": "B",
        "dir": "docs/plans/merqi/M8/tenant-b",
        "schema_tag": "tenant-b",
        "role": "B",
        "subject": "raisemytickets",
        "tenant_slug": "raisemyticket",
        "site_slug": "raisemytickets",
        "claim_prefix": "B",
        "claim_min": 8,
        "wiki": "tenant B",
        "display": "raisemytickets",
    },
    "C": {
        "key": "C",
        "dir": "docs/plans/merqi/M8/tenant-c",
        "schema_tag": "tenant-c",
        "role": "C",
        "subject": "commonpractice",
        "tenant_slug": "commonpractice",
        "site_slug": "commonpractice",
        "claim_prefix": "C",
        "claim_min": 8,
        "wiki": "tenant C",
        "display": "commonpractice",
    },
}

WAVE_E_REL = "docs/plans/merqi/wave-e/client-tenant-campaigns.md"
RUST_TEST_REL = "crates/actions/tests/merqi_tenant_bc.rs"
STRATEGY_SRC_REL = "crates/actions/src/strategy.rs"
ACTIONS_REL = "docs/design/data/actions.json"
PROVISIONING_REL = "crates/store/src/provisioning.rs"
MIGRATIONS_DIR = "migrations"

STATUS = "local-definitions-live-pending"
BAD_NON_NULL_KEYS = ("approval_id", "approved_by", "approved_at")
BAD_STATUS_VALUES = {
    "approved",
    "done",
    "invoked",
    "complete",
    "completed",
    "shipped",
    "delivered",
}
REQUIRED_ACTIONS = {
    "documents.compose",
    "documents.request_publish",
    "documents.publish",
    "strategy.set_create",
    "strategy.claim_add",
    "strategy.brand_identity_set",
    "strategy.claim_use",
}
STRATEGY_ACTIONS = [
    "strategy.artefact_get",
    "strategy.artefact_list",
    "strategy.artefact_set",
    "strategy.brand_fact_by_research",
    "strategy.brand_fact_cite_research",
    "strategy.brand_fact_research",
    "strategy.brand_identity_set",
    "strategy.claim_add",
    "strategy.claim_by_research",
    "strategy.claim_cite_research",
    "strategy.claim_research",
    "strategy.claim_use",
    "strategy.icp_get",
    "strategy.icp_list",
    "strategy.icp_match",
    "strategy.icp_set",
    "strategy.persona_set",
    "strategy.segment_set",
    "strategy.set_create",
    "strategy.set_get",
    "strategy.set_list",
]
# The five strategy actions the tenant B/C content packages were authored against; the shared
# strategy.* family grew in session 23 (ICP/artefacts), so packages are required to map these
# five (all of which must remain in STRATEGY_ACTIONS), not every new read/write.
PACKAGE_STRATEGY_ACTIONS = [
    "strategy.brand_identity_set",
    "strategy.claim_add",
    "strategy.claim_use",
    "strategy.set_create",
    "strategy.set_get",
]
RLS_TABLES = [
    "campaign",
    "lead",
    "sales_transition",
    "lead_qualification",
    "lead_handover",
    "strategy_set",
    "strategy_claim",
    "strategy_brand_fact",
    "strategy_brand_identity",
    "conversation",
    "conversation_turn",
]
WAVE_E_HEADINGS = [
    "## Ruling 26 status",
    "## What exists at HEAD",
    "## What is absent or designed",
    "## Local definition",
    "## Acceptance criteria",
    "## Dependencies and blockers",
    "## Live-pending",
    "## Non-claims",
]
WAVE_E_DEP_TOKENS = [
    "wave d", "m8", "tenant a", "tenant c", "commonpractice", "ruling 27",
    "campaign.create", "#3337",
]
FORBIDDEN_LIVE_PATTERNS = [
    (re.compile(r"(?i)live[_ ]?(?:status|run|acceptance)\s*[:=]\s*(?:done|complete|completed|passed|green|achieved)\b"),
     "live status claimed done"),
    (re.compile(r"(?i)\bclaimed\s*[:=]\s*true\b"), "live claimed true"),
    (re.compile(r"(?i)\bstatus\s*[:=]\s*`?(?:done|complete|completed|shipped|delivered|approved)\b"),
     "status claimed done"),
    (re.compile(r"(?i)\bno live-pending\b"), "live-pending dropped"),
]


def norm(text):
    return re.sub(r"\s+", " ", text).strip()


def load_json(path, label, errs):
    if not path.is_file():
        errs.append(f"{label}: missing file {path.relative_to(ROOT)}")
        return None
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (json.JSONDecodeError, UnicodeDecodeError, OSError) as exc:
        errs.append(f"{label}: unreadable JSON {path.relative_to(ROOT)}: {exc}")
        return None


def safe_path(rel, label, errs, published_doc=False):
    if not isinstance(rel, str) or not rel.strip():
        errs.append(f"{label}: path is empty or not a string")
        return None
    rel = rel.strip()
    p = Path(rel)
    if p.is_absolute() or ".." in p.parts:
        errs.append(f"{label}: path escapes the repository: {rel}")
        return None
    full = (ROOT / p).resolve()
    try:
        full.relative_to(ROOT)
    except ValueError:
        errs.append(f"{label}: path escapes the repository: {rel}")
        return None
    if not full.is_file():
        errs.append(f"{label}: missing path {rel}")
        return None
    if published_doc:
        if full.suffix != ".md" or not (
            full.relative_to(ROOT).parts[0] == "docs" or rel in PUBLISHED_ROOT_DOCS
        ):
            errs.append(f"{label}: not a published repository document (.md under docs/ or a root public doc): {rel}")
            return None
        if rel.startswith("docs/plans/merqi/M8/tenant-"):
            errs.append(f"{label}: copied/package-local source citation is not allowed: {rel}")
            return None
    return full


def section_text(text, heading):
    lines = text.splitlines()
    start = None
    level = None
    for i, line in enumerate(lines):
        m = re.match(r"^(#{1,6})\s+(.*?)\s*$", line)
        if not m:
            continue
        if start is None:
            if m.group(2).strip() == heading:
                start = i
                level = len(m.group(1))
        elif len(m.group(1)) <= level:
            return "\n".join(lines[start + 1 : i])
    if start is not None:
        return "\n".join(lines[start + 1 :])
    return None


def check_resolution(rel, section, quotes, label, errs, published_doc=True):
    full = safe_path(rel, label, errs, published_doc=published_doc)
    if full is None:
        return
    try:
        text = full.read_text(encoding="utf-8")
    except (UnicodeDecodeError, OSError) as exc:
        errs.append(f"{label}: unreadable file {rel}: {exc}")
        return
    scope = text
    if section is not None:
        if not isinstance(section, str) or not section.strip():
            errs.append(f"{label}: section is empty or not a string")
            return
        body = section_text(text, section.strip())
        if body is None:
            errs.append(f"{label}: missing section {section!r} in {rel}")
            return
        scope = body
    if not isinstance(quotes, list) or not quotes:
        errs.append(f"{label}: no evidence quotes supplied")
        return
    nscope = norm(scope)
    for quote in quotes:
        if not isinstance(quote, str) or not quote.strip():
            errs.append(f"{label}: empty evidence quote")
        elif norm(quote) not in nscope:
            errs.append(f"{label}: evidence quote does not resolve in {rel}"
                        + (f" § {section}" if section else "")
                        + f": {quote[:90]!r}")


def summary_from_bf(bf):
    out = {
        "name": None,
        "name_variants": [],
        "tagline_variants": [],
        "recorded_colours": [],
        "typography": [],
        "voice_ids": [],
    }
    if not isinstance(bf, dict):
        return out
    facts = bf.get("facts") if isinstance(bf.get("facts"), dict) else {}
    name = facts.get("name") if isinstance(facts.get("name"), dict) else {}
    out["name"] = name.get("value")
    out["name_variants"] = name.get("variants") if isinstance(name.get("variants"), list) else []
    tagline = facts.get("tagline") if isinstance(facts.get("tagline"), dict) else {}
    variants = tagline.get("variants") if isinstance(tagline.get("variants"), list) else []
    out["tagline_variants"] = [
        v.get("value") for v in variants if isinstance(v, dict) and isinstance(v.get("value"), str)
    ]
    visuals = facts.get("visuals") if isinstance(facts.get("visuals"), dict) else {}
    colours = visuals.get("recorded_colours") if isinstance(visuals.get("recorded_colours"), list) else []
    for entry in colours:
        if isinstance(entry, dict) and isinstance(entry.get("value"), str):
            out["recorded_colours"].append(entry.get("value"))
    typo = visuals.get("typography") if isinstance(visuals.get("typography"), dict) else {}
    if isinstance(typo.get("families"), list):
        out["typography"] = [f for f in typo.get("families") if isinstance(f, str)]
    rules = facts.get("voice_rules") if isinstance(facts.get("voice_rules"), list) else []
    out["voice_ids"] = [r.get("id") for r in rules if isinstance(r, dict) and isinstance(r.get("id"), str)]
    return out


def validate_brand_facts(key, bf):
    cfg = TENANTS[key]
    errs = []
    if not isinstance(bf, dict):
        return ["brand-facts.json: top-level value is not an object"]
    for field, expected in (
        ("schema", f"merqi/{cfg['schema_tag']}-brand-facts/v1"),
        ("version", 1),
        ("status", STATUS),
    ):
        if bf.get(field) != expected:
            errs.append(f"brand-facts.json: {field} is {bf.get(field)!r}, expected {expected!r}")
    if bf.get("subject") != cfg["subject"]:
        errs.append(f"brand-facts.json: subject must be {cfg['subject']!r}")
    tenant = bf.get("tenant") if isinstance(bf.get("tenant"), dict) else {}
    if (
        tenant.get("role") != cfg["role"]
        or tenant.get("slug") != cfg["tenant_slug"]
        or tenant.get("site_slug") != cfg["site_slug"]
    ):
        errs.append(
            "brand-facts.json: tenant must be "
            f"{{role: {cfg['role']!r}, slug: {cfg['tenant_slug']!r}, site_slug: {cfg['site_slug']!r}}}"
        )
    facts = bf.get("facts")
    if not isinstance(facts, dict):
        errs.append("brand-facts.json: facts object missing")
        return errs
    if not isinstance(bf.get("live_pending"), list) or not bf.get("live_pending"):
        errs.append("brand-facts.json: live_pending notes missing")
    gaps = bf.get("gaps")
    if not isinstance(gaps, list) or not gaps:
        errs.append("brand-facts.json: gaps list missing (unavailable fields must be recorded honestly)")
    else:
        for i, gap in enumerate(gaps):
            if not isinstance(gap, dict):
                errs.append(f"brand-facts.json: gaps[{i}] is not an object")
                continue
            if gap.get("status") not in ("unavailable", "live-pending"):
                errs.append(f"brand-facts.json: gaps[{i}].status must be unavailable or live-pending")
            if not isinstance(gap.get("reason"), str) or not gap.get("reason").strip():
                errs.append(f"brand-facts.json: gaps[{i}].reason missing")

    name = facts.get("name") if isinstance(facts.get("name"), dict) else {}
    if name.get("value") != cfg["subject"]:
        errs.append(f"brand-facts.json: facts.name.value must be {cfg['subject']!r}")
    variants = name.get("variants") if isinstance(name.get("variants"), list) else []
    if not variants or not all(isinstance(v, str) and v.strip() for v in variants):
        errs.append("brand-facts.json: facts.name.variants must be a non-empty string list")
    name_ev = name.get("evidence")
    if not isinstance(name_ev, list) or not name_ev:
        errs.append("brand-facts.json: facts.name.evidence missing")
    else:
        for i, ev in enumerate(name_ev):
            if not isinstance(ev, dict):
                errs.append(f"brand-facts.json: name evidence {i} is not an object")
                continue
            check_resolution(
                ev.get("path"),
                ev.get("section"),
                ev.get("quotes"),
                f"brand-facts.json name evidence {i}",
                errs,
                published_doc=False,
            )

    tagline = facts.get("tagline") if isinstance(facts.get("tagline"), dict) else {}
    if "live-pending" not in str(tagline.get("status", "")).lower():
        errs.append("brand-facts.json: tagline status must record live-pending canonical selection")
    t_variants = tagline.get("variants")
    if not isinstance(t_variants, list):
        errs.append("brand-facts.json: tagline variants missing")
    else:
        for i, v in enumerate(t_variants):
            if not isinstance(v, dict):
                errs.append(f"brand-facts.json: tagline variant {i} is not an object")
                continue
            if not isinstance(v.get("value"), str) or not v.get("value").strip():
                errs.append(f"brand-facts.json: tagline variant {i} has no value")
            check_resolution(
                v.get("path"),
                v.get("section"),
                [v.get("quote")],
                f"brand-facts.json tagline variant {i}",
                errs,
                published_doc=False,
            )
        if not t_variants:
            gap_text = json.dumps(gaps).lower() if isinstance(gaps, list) else ""
            if "tagline" not in gap_text or "unavailable" not in gap_text:
                errs.append("brand-facts.json: empty tagline variants require an unavailable tagline GAP")

    visuals = facts.get("visuals") if isinstance(facts.get("visuals"), dict) else {}
    for theme in ("light", "dark"):
        block = visuals.get(theme)
        if not isinstance(block, dict):
            errs.append(f"brand-facts.json: visuals.{theme} missing")
            continue
        status = block.get("status")
        if status == "unavailable":
            if not isinstance(block.get("reason"), str) or not block.get("reason").strip():
                errs.append(f"brand-facts.json: visuals.{theme}.reason missing for unavailable palette")
            if block.get("tokens") != {}:
                errs.append(f"brand-facts.json: visuals.{theme}.tokens must stay empty when unavailable")
        else:
            tokens = block.get("tokens")
            if not isinstance(tokens, dict) or not tokens:
                errs.append(f"brand-facts.json: visuals.{theme}.tokens missing")
            else:
                for token, ev in tokens.items():
                    if not isinstance(ev, dict):
                        errs.append(f"brand-facts.json: visuals.{theme}.{token} is not an object")
                        continue
                    value = ev.get("value")
                    if not isinstance(value, str) or not re.match(r"^#[0-9A-Fa-f]{6}$", value):
                        errs.append(f"brand-facts.json: visuals.{theme}.{token} value is not a hex colour: {value!r}")
                    check_resolution(
                        ev.get("path"), ev.get("section"), [ev.get("quote")],
                        f"brand-facts.json visuals.{theme}.{token}", errs, published_doc=False,
                    )
    mark = visuals.get("brand_mark")
    if not isinstance(mark, dict):
        errs.append("brand-facts.json: visuals.brand_mark missing")
    elif mark.get("status") == "unavailable":
        if mark.get("value") not in (None, ""):
            errs.append("brand-facts.json: unavailable brand_mark must have null value")
        if not isinstance(mark.get("reason"), str) or not mark.get("reason").strip():
            errs.append("brand-facts.json: visuals.brand_mark.reason missing")
    else:
        if not isinstance(mark.get("value"), str) or not mark.get("value").strip():
            errs.append("brand-facts.json: visuals.brand_mark.value missing")
        check_resolution(
            mark.get("path"), mark.get("section"), [mark.get("quote")],
            "brand-facts.json visuals.brand_mark", errs, published_doc=False,
        )
    typo = visuals.get("typography")
    if not isinstance(typo, dict):
        errs.append("brand-facts.json: visuals.typography missing")
    elif typo.get("status") == "unavailable":
        if typo.get("families") != []:
            errs.append("brand-facts.json: unavailable typography must have empty families")
        if not isinstance(typo.get("reason"), str) or not typo.get("reason").strip():
            errs.append("brand-facts.json: visuals.typography.reason missing")
    else:
        families = typo.get("families")
        if not isinstance(families, list) or not families:
            errs.append("brand-facts.json: visuals.typography.families missing")
        else:
            for i, family in enumerate(families):
                if not isinstance(family, dict):
                    errs.append(f"brand-facts.json: typography {i} is not an object")
                    continue
                if not isinstance(family.get("family"), str) or not family.get("family").strip():
                    errs.append(f"brand-facts.json: typography {i} family missing")
                for j, ev in enumerate(family.get("evidence") or []):
                    if isinstance(ev, dict):
                        check_resolution(
                            ev.get("path"), ev.get("section"), [ev.get("quote")],
                            f"brand-facts.json typography {i} evidence {j}", errs, published_doc=False,
                        )
                    else:
                        errs.append(f"brand-facts.json: typography {i} evidence {j} is not an object")
    colours = visuals.get("recorded_colours")
    if not isinstance(colours, list):
        errs.append("brand-facts.json: visuals.recorded_colours missing")
    else:
        for i, entry in enumerate(colours):
            if not isinstance(entry, dict):
                errs.append(f"brand-facts.json: recorded_colours[{i}] is not an object")
                continue
            value = entry.get("value")
            if not isinstance(value, str) or not re.match(r"^#[0-9A-Fa-f]{6}$", value):
                errs.append(f"brand-facts.json: recorded_colours[{i}].value is not a hex colour: {value!r}")
            if not isinstance(entry.get("token"), str) or not entry.get("token").strip():
                errs.append(f"brand-facts.json: recorded_colours[{i}].token missing")
            check_resolution(
                entry.get("path"), entry.get("section"), [entry.get("quote")],
                f"brand-facts.json recorded_colours[{i}]", errs, published_doc=False,
            )
            quote = entry.get("quote")
            if isinstance(value, str) and isinstance(quote, str) and value.lower() not in quote.lower():
                errs.append(f"brand-facts.json: recorded_colours[{i}] value {value} not in its cited quote")

    rules = facts.get("voice_rules")
    if not isinstance(rules, list) or not rules:
        errs.append("brand-facts.json: facts.voice_rules missing")
    else:
        seen = set()
        for i, rule in enumerate(rules):
            if not isinstance(rule, dict):
                errs.append(f"brand-facts.json: voice rule {i} is not an object")
                continue
            rid = rule.get("id")
            if not isinstance(rid, str) or not rid.strip() or rid in seen:
                errs.append(f"brand-facts.json: voice rule {i} has missing or duplicate id")
            else:
                seen.add(rid)
            if not isinstance(rule.get("rule"), str) or not rule.get("rule").strip():
                errs.append(f"brand-facts.json: voice rule {rid or i} has no rule text")
            check_resolution(
                rule.get("path"), rule.get("section"), rule.get("quotes"),
                f"brand-facts.json voice rule {rid or i}", errs, published_doc=True,
            )
    return errs


def validate_package(key, pkg, bf, strategy_md, readme_md):
    cfg = TENANTS[key]
    errs = []
    if not isinstance(pkg, dict):
        return ["strategy-set.json: top-level value is not an object"]
    summary = summary_from_bf(bf)
    for field, expected in (
        ("schema", f"merqi/{cfg['schema_tag']}-strategy-set/v1"),
        ("version", 1),
        ("status", STATUS),
    ):
        if pkg.get(field) != expected:
            errs.append(f"strategy-set.json: {field} is {pkg.get(field)!r}, expected {expected!r}")
    subject = pkg.get("subject") if isinstance(pkg.get("subject"), dict) else {}
    if (
        subject.get("name") != cfg["subject"]
        or subject.get("tenant_role") != cfg["role"]
        or subject.get("tenant_slug") != cfg["tenant_slug"]
        or subject.get("site_slug") != cfg["site_slug"]
    ):
        errs.append(
            "strategy-set.json: subject must name "
            f"{cfg['subject']} in tenant {cfg['role']} ({cfg['tenant_slug']}, site {cfg['site_slug']})"
        )
    live_status = pkg.get("live_status") if isinstance(pkg.get("live_status"), dict) else {}
    if live_status.get("authoring") != "live-pending" or live_status.get("person_approval") != "live-pending":
        errs.append("strategy-set.json: live_status.authoring and person_approval must be live-pending")
    if live_status.get("agent_self_approval") != "not claimed" or live_status.get("approval_rows_claimed") is not False:
        errs.append("strategy-set.json: live_status must mark agent self-approval not claimed and approval_rows_claimed false")

    claims = pkg.get("claims")
    claim_ids = []
    claim_by_id = {}
    prefix = cfg["claim_prefix"]
    if not isinstance(claims, list) or len(claims) < cfg["claim_min"]:
        errs.append(f"strategy-set.json: claims must be an evidence-backed list (>= {cfg['claim_min']})")
        claims = []
    for index, claim in enumerate(claims):
        label = f"claim[{index}]"
        if not isinstance(claim, dict):
            errs.append(f"{label}: is not an object")
            continue
        cid = claim.get("id")
        if not isinstance(cid, str) or not re.match(rf"^{prefix}-\d{{2}}$", cid):
            errs.append(f"{label}: id must match {prefix}-NN")
        elif cid in claim_by_id:
            errs.append(f"{label}: duplicate claim id {cid}")
        else:
            claim_ids.append(cid)
            claim_by_id[cid] = claim
        if not isinstance(claim.get("text"), str) or not claim.get("text").strip():
            errs.append(f"{cid or label}: text missing")
        if claim.get("status") != "prepared":
            errs.append(f"{cid or label}: status must be 'prepared', not {claim.get('status')!r}")
        if claim.get("approval_status") != "live-pending":
            errs.append(f"{cid or label}: approval_status must be 'live-pending', not {claim.get('approval_status')!r}")
        for bad_key in BAD_NON_NULL_KEYS:
            if claim.get(bad_key) is not None:
                errs.append(f"{cid or label}: {bad_key} must not be claimed (live-pending)")
        if claim.get("approved") not in (None, False):
            errs.append(f"{cid or label}: approved must not be true (live-pending)")
        source = claim.get("source") if isinstance(claim.get("source"), dict) else {}
        path = source.get("path")
        section = source.get("section")
        quotes = source.get("evidence_quotes")
        check_resolution(path, section, quotes, f"{cid or label} citation", errs, published_doc=True)
        source_ref = claim.get("source_ref")
        if not isinstance(source_ref, str) or not source_ref.strip():
            errs.append(f"{cid or label}: source_ref missing")
        else:
            if isinstance(path, str) and path not in source_ref:
                errs.append(f"{cid or label}: source_ref does not name the cited path")
            if isinstance(section, str) and norm(section) not in norm(source_ref):
                errs.append(f"{cid or label}: source_ref does not name the cited section")
    claim_id_set = set(claim_ids)

    def check_refs(refs, label, allow_empty=False):
        if not isinstance(refs, list):
            errs.append(f"{label}: claim reference list missing")
            return set()
        if not refs and not allow_empty:
            errs.append(f"{label}: claim reference list is empty")
        out = set()
        for ref in refs:
            if ref not in claim_id_set:
                errs.append(f"{label}: unknown claim reference {ref!r}")
            else:
                out.add(ref)
        return out

    all_refs = set()

    positioning = pkg.get("positioning") if isinstance(pkg.get("positioning"), dict) else {}
    for field in ("statement", "market", "category", "value_proposition", "differentiator"):
        if not isinstance(positioning.get(field), str) or not positioning.get(field).strip():
            errs.append(f"positioning.{field}: missing")
    all_refs |= check_refs(positioning.get("derived_from_claims"), "positioning.derived_from_claims")
    if not isinstance(positioning.get("live_pending"), list) or not positioning.get("live_pending"):
        errs.append("positioning.live_pending: notes missing")

    icp = pkg.get("icp") if isinstance(pkg.get("icp"), dict) else {}
    if not isinstance(icp.get("label"), str) or not icp.get("label").strip():
        errs.append("icp.label: missing")
    first = icp.get("first_subject") if isinstance(icp.get("first_subject"), dict) else {}
    if (
        first.get("tenant_slug") != cfg["tenant_slug"]
        or first.get("subject") != cfg["subject"]
        or first.get("tenant_role") != cfg["role"]
        or first.get("site_slug") != cfg["site_slug"]
    ):
        errs.append(
            f"icp.first_subject: must name {cfg['subject']} in tenant {cfg['tenant_slug']} (site {cfg['site_slug']})"
        )
    all_refs |= check_refs(first.get("claim_refs"), "icp.first_subject.claim_refs")
    tenants = icp.get("current_tenants")
    if not isinstance(tenants, list) or not tenants:
        errs.append("icp.current_tenants: missing")
    else:
        for i, entry in enumerate(tenants):
            if not isinstance(entry, dict) or not isinstance(entry.get("slug"), str) or not isinstance(entry.get("industry"), str):
                errs.append(f"icp.current_tenants[{i}]: slug and industry required")
            elif isinstance(entry.get("claim_refs"), list):
                all_refs |= check_refs(entry.get("claim_refs"), f"icp.current_tenants[{i}].claim_refs")
            else:
                errs.append(f"icp.current_tenants[{i}]: claim_refs missing")
    apps = icp.get("product_applications")
    if not isinstance(apps, list) or not apps:
        errs.append("icp.product_applications: missing")
    else:
        for i, entry in enumerate(apps):
            if not isinstance(entry, dict) or not isinstance(entry.get("name"), str):
                errs.append(f"icp.product_applications[{i}]: name required")
            elif isinstance(entry.get("claim_refs"), list):
                all_refs |= check_refs(entry.get("claim_refs"), f"icp.product_applications[{i}].claim_refs")
            else:
                errs.append(f"icp.product_applications[{i}]: claim_refs missing")
    signals = icp.get("fit_signals")
    if not isinstance(signals, list) or not signals:
        errs.append("icp.fit_signals: missing")
    else:
        for i, entry in enumerate(signals):
            if not isinstance(entry, dict) or not isinstance(entry.get("signal"), str) or not entry.get("signal").strip():
                errs.append(f"icp.fit_signals[{i}]: signal text missing")
            elif isinstance(entry.get("claim_refs"), list):
                all_refs |= check_refs(entry.get("claim_refs"), f"icp.fit_signals[{i}].claim_refs")
            else:
                errs.append(f"icp.fit_signals[{i}]: claim_refs missing")
    if not isinstance(icp.get("live_pending"), list) or not icp.get("live_pending"):
        errs.append("icp.live_pending: notes missing")

    personas = pkg.get("personas")
    persona_ids = []
    if not isinstance(personas, list) or len(personas) < 3:
        errs.append("personas: need at least three personas")
        personas = []
    for i, persona in enumerate(personas):
        label = f"persona[{i}]"
        if not isinstance(persona, dict):
            errs.append(f"{label}: is not an object")
            continue
        pid = persona.get("id")
        if not isinstance(pid, str) or not re.match(r"^PER-\d{2}$", pid) or pid in persona_ids:
            errs.append(f"{label}: id must be a unique PER-NN")
        else:
            persona_ids.append(pid)
        for field in ("name", "role_basis"):
            if not isinstance(persona.get(field), str) or not persona.get(field).strip():
                errs.append(f"{pid or label}: {field} missing")
        needs = persona.get("needs")
        if not isinstance(needs, list) or not needs or not all(isinstance(n, str) and n.strip() for n in needs):
            errs.append(f"{pid or label}: needs list missing or empty")
        all_refs |= check_refs(persona.get("message_claims"), f"{pid or label}.message_claims")
        evidence = persona.get("evidence") if isinstance(persona.get("evidence"), dict) else {}
        check_resolution(
            evidence.get("path"), evidence.get("section"), evidence.get("quotes"),
            f"{pid or label} evidence", errs, published_doc=True,
        )

    messaging = pkg.get("messaging") if isinstance(pkg.get("messaging"), dict) else {}
    hierarchy = messaging.get("hierarchy") if isinstance(messaging.get("hierarchy"), dict) else {}
    primary = hierarchy.get("primary") if isinstance(hierarchy.get("primary"), dict) else {}
    if not isinstance(primary.get("message"), str) or not primary.get("message").strip():
        errs.append("messaging.hierarchy.primary.message: missing")
    all_refs |= check_refs(primary.get("derived_from_claims"), "messaging.hierarchy.primary.derived_from_claims")
    supporting = hierarchy.get("supporting")
    if not isinstance(supporting, list) or not supporting:
        errs.append("messaging.hierarchy.supporting: missing")
    else:
        for i, item in enumerate(supporting):
            if not isinstance(item, dict) or not isinstance(item.get("message"), str) or not item.get("message").strip():
                errs.append(f"messaging.hierarchy.supporting[{i}]: message missing")
            else:
                all_refs |= check_refs(item.get("derived_from_claims"), f"messaging.hierarchy.supporting[{i}].derived_from_claims")
    placements = messaging.get("placements")
    placed_personas = set()
    placement_ids = set()
    if not isinstance(placements, list) or not placements:
        errs.append("messaging.placements: missing")
    else:
        for i, placement in enumerate(placements):
            label = f"placement[{i}]"
            if not isinstance(placement, dict):
                errs.append(f"{label}: is not an object")
                continue
            plid = placement.get("id")
            if not isinstance(plid, str) or not plid.strip() or plid in placement_ids:
                errs.append(f"{label}: id must be unique")
            else:
                placement_ids.add(plid)
            for field in ("placement", "surface", "message"):
                if not isinstance(placement.get(field), str) or not placement.get(field).strip():
                    errs.append(f"{plid or label}: {field} missing")
            pids = placement.get("persona_ids")
            if not isinstance(pids, list) or not pids:
                errs.append(f"{plid or label}: persona_ids missing")
            else:
                for pid in pids:
                    if pid not in persona_ids:
                        errs.append(f"{plid or label}: unknown persona {pid!r}")
                    else:
                        placed_personas.add(pid)
            all_refs |= check_refs(placement.get("derived_from_claims"), f"{plid or label}.derived_from_claims")
            pevs = placement.get("placement_evidence")
            if not isinstance(pevs, list) or not pevs:
                errs.append(f"{plid or label}: placement_evidence missing")
            else:
                for j, ev in enumerate(pevs):
                    if not isinstance(ev, dict):
                        errs.append(f"{plid or label} placement_evidence[{j}]: is not an object")
                        continue
                    check_resolution(
                        ev.get("path"), ev.get("section"), ev.get("quotes"),
                        f"{plid or label} placement_evidence[{j}]", errs, published_doc=True,
                    )
    if not isinstance(messaging.get("live_pending"), list) or not messaging.get("live_pending"):
        errs.append("messaging.live_pending: notes missing")
    missing_personas = set(persona_ids) - placed_personas
    if missing_personas:
        errs.append(f"messaging.placements: personas without a placement: {sorted(missing_personas)}")

    brand = pkg.get("brand_identity") if isinstance(pkg.get("brand_identity"), dict) else {}
    if brand.get("name") != summary["name"] or not brand.get("name"):
        errs.append(f"brand_identity.name: {brand.get('name')!r} does not match recorded fact {summary['name']!r}")
    if sorted(brand.get("name_recorded_variants") or []) != sorted(summary["name_variants"]):
        errs.append("brand_identity.name_recorded_variants: does not match recorded name variants")
    voice = brand.get("voice") if isinstance(brand.get("voice"), dict) else {}
    attributes = voice.get("attributes")
    if not isinstance(attributes, list) or not attributes:
        errs.append("brand_identity.voice.attributes: missing")
    else:
        rule_ids = []
        for i, attr in enumerate(attributes):
            if not isinstance(attr, dict) or not isinstance(attr.get("rule_id"), str) or not isinstance(attr.get("attribute"), str):
                errs.append(f"brand_identity.voice.attributes[{i}]: rule_id and attribute required")
            elif attr.get("rule_id") in rule_ids:
                errs.append(f"brand_identity.voice.attributes[{i}]: duplicate rule_id {attr.get('rule_id')}")
            else:
                rule_ids.append(attr.get("rule_id"))
        if sorted(rule_ids) != sorted(summary["voice_ids"]):
            errs.append("brand_identity.voice.attributes: rule_ids must match brand-facts.json facts.voice_rules")
    terms = voice.get("brand_voice_terms") if isinstance(voice.get("brand_voice_terms"), dict) else {}
    if terms.get("required_terms") != [] or terms.get("forbidden_terms") != []:
        errs.append("brand_identity.voice.brand_voice_terms: term lists must stay empty (no recorded vocabulary; not invented)")
    if "live-pending" not in str(voice.get("note", "")).lower():
        errs.append("brand_identity.voice.note: must mark term lists live-pending")

    visuals = brand.get("visuals") if isinstance(brand.get("visuals"), dict) else {}
    if visuals.get("palette_light") != {}:
        errs.append("brand_identity.visuals.palette_light: must be empty (no published light palette recorded; GAP)")
    if visuals.get("palette_dark") != {}:
        errs.append("brand_identity.visuals.palette_dark: must be empty (no published dark palette recorded; GAP)")
    if visuals.get("brand_mark") is not None:
        errs.append("brand_identity.visuals.brand_mark: must be null (no published brand mark recorded; GAP)")
    if visuals.get("typography") != []:
        errs.append("brand_identity.visuals.typography: must be empty (no published typography recorded; GAP)")
    recorded_in_pkg = [c.get("value") for c in visuals.get("recorded_colours") or [] if isinstance(c, dict)]
    if recorded_in_pkg != summary["recorded_colours"]:
        errs.append("brand_identity.visuals.recorded_colours: must match recorded brand-facts.json colours")
    tagline = visuals.get("tagline") if isinstance(visuals.get("tagline"), dict) else {}
    if "live-pending" not in str(tagline.get("status", "")).lower():
        errs.append("brand_identity.visuals.tagline.status: must mark canonical selection live-pending")
    if sorted(set(tagline.get("variants") or [])) != sorted(set(summary["tagline_variants"])):
        errs.append("brand_identity.visuals.tagline.variants: does not match recorded brand-facts.json tagline variants")
    unavailable = visuals.get("unavailable") if isinstance(visuals.get("unavailable"), dict) else {}
    for field in ("light_palette", "dark_palette", "brand_mark", "typography"):
        if not isinstance(unavailable.get(field), str) or "GAP" not in unavailable.get(field):
            errs.append(f"brand_identity.visuals.unavailable.{field}: must record the GAP honestly")

    narrative = brand.get("narrative")
    if not isinstance(narrative, str) or not narrative.strip():
        errs.append("brand_identity.narrative: missing")
    all_refs |= check_refs(brand.get("narrative_derived_from_claims"), "brand_identity.narrative_derived_from_claims")

    pvi = brand.get("perceived_value_index") if isinstance(brand.get("perceived_value_index"), dict) else {}
    if pvi.get("candidate") is not True:
        errs.append("brand_identity.perceived_value_index.candidate: must be true")
    if pvi.get("approval_status") != "live-pending":
        errs.append("brand_identity.perceived_value_index.approval_status: must be live-pending")
    candidate = pvi.get("candidate_identity") if isinstance(pvi.get("candidate_identity"), dict) else {}
    for field in ("subject", "name", "value_proposition", "differentiator"):
        if not isinstance(candidate.get(field), str) or not candidate.get(field).strip():
            errs.append(f"brand_identity.perceived_value_index.candidate_identity.{field}: missing")
    all_refs |= check_refs(candidate.get("proof_claims"), "brand_identity.perceived_value_index.candidate_identity.proof_claims")
    scoring = pvi.get("scoring") if isinstance(pvi.get("scoring"), dict) else {}
    if scoring.get("status") != "live-pending" or scoring.get("score") is not None or scoring.get("definition") is not None:
        errs.append("brand_identity.perceived_value_index.scoring: must be live-pending with null definition and score")
    if "no score is invented" not in str(scoring.get("note", "")).lower():
        errs.append("brand_identity.perceived_value_index.scoring.note: must state no score is invented")

    facts_in = brand.get("brand_facts") if isinstance(brand.get("brand_facts"), dict) else {}
    palette_in = facts_in.get("palette")
    if not isinstance(palette_in, list) or palette_in != summary["recorded_colours"]:
        errs.append("brand_identity.brand_facts.palette: must equal the recorded colours in brand-facts.json (empty if none recorded)")
    if facts_in.get("typography") != summary["typography"]:
        errs.append("brand_identity.brand_facts.typography: must equal recorded typography families")
    voice_in = facts_in.get("voice") if isinstance(facts_in.get("voice"), dict) else {}
    if voice_in.get("required_terms") != [] or voice_in.get("forbidden_terms") != []:
        errs.append("brand_identity.brand_facts.voice: term lists must stay empty (not invented)")
    provenance = brand.get("brand_facts_provenance") if isinstance(brand.get("brand_facts_provenance"), dict) else {}
    if provenance.get("source") not in ("caller", "analyse.brand"):
        errs.append("brand_identity.brand_facts_provenance.source: must be caller or analyse.brand")
    note = provenance.get("note")
    if not isinstance(note, str) or not note.strip():
        errs.append("brand_identity.brand_facts_provenance.note: missing")
    elif "gap" not in note.lower() or "analyse.brand extraction has run" not in note.lower():
        errs.append("brand_identity.brand_facts_provenance.note: must record GAPs and that no analyse.brand extraction has run")
    if brand.get("approval_status") != "live-pending":
        errs.append("brand_identity.approval_status: must be live-pending")

    unused = sorted(claim_id_set - all_refs)
    if unused:
        errs.append(f"strategy-set.json: claims not referenced by any element: {unused}")

    if not isinstance(strategy_md, str):
        errs.append("strategy.md: unreadable")
    else:
        for heading in (
            "## Positioning",
            "## ICP",
            "## Personas",
            "## Evidence-backed claims",
            "## Messaging",
            "## Brand identity",
        ):
            if not any(line.strip() == heading for line in strategy_md.splitlines()):
                errs.append(f"strategy.md: missing required heading {heading!r}")
        if "live-pending" not in strategy_md.lower():
            errs.append("strategy.md: does not mark live-pending status")
        for cid in claim_ids:
            if cid not in strategy_md:
                errs.append(f"strategy.md: does not render claim {cid}")
        for claim in claims:
            if not isinstance(claim, dict):
                continue
            source = claim.get("source") if isinstance(claim.get("source"), dict) else {}
            path = source.get("path")
            if isinstance(path, str) and path not in strategy_md:
                errs.append(f"strategy.md: does not cite source path {path}")
    if not isinstance(readme_md, str):
        errs.append("README.md: unreadable")
    else:
        for needle in (
            "merqi_tenant_bc_content.sh",
            "## Grounding rule",
            "live-pending",
            cfg["tenant_slug"],
            cfg["site_slug"],
            cfg["subject"],
            "WVE.4.1",
            "WVE.4.4",
            "GAP",
        ):
            if needle not in readme_md:
                errs.append(f"README.md: missing {needle!r}")
    return errs


def validate_manifest(key, manifest):
    cfg = TENANTS[key]
    errs = []
    if not isinstance(manifest, dict):
        return ["manifest.json: top-level value is not an object"]
    for field, expected in (
        ("schema", f"merqi/{cfg['schema_tag']}-strategy-content-package/v1"),
        ("version", 1),
        ("status", STATUS),
    ):
        if manifest.get(field) != expected:
            errs.append(f"manifest.json: {field} is {manifest.get(field)!r}, expected {expected!r}")
    if manifest.get("subject") != cfg["subject"]:
        errs.append(f"manifest.json: subject must be {cfg['subject']!r}")
    tenant = manifest.get("tenant") if isinstance(manifest.get("tenant"), dict) else {}
    if (
        tenant.get("role") != cfg["role"]
        or tenant.get("slug") != cfg["tenant_slug"]
        or tenant.get("site_slug") != cfg["site_slug"]
    ):
        errs.append(
            "manifest.json: tenant must be "
            f"{{role: {cfg['role']!r}, slug: {cfg['tenant_slug']!r}, site_slug: {cfg['site_slug']!r}}}"
        )
    if manifest.get("package") != cfg["dir"]:
        errs.append(f"manifest.json: package must be {cfg['dir']!r}")
    files = manifest.get("files")
    seen = set()
    if not isinstance(files, list) or not files:
        errs.append("manifest.json: files list missing")
        return errs
    pkg = ROOT / cfg["dir"]
    for i, entry in enumerate(files):
        if not isinstance(entry, dict):
            errs.append(f"manifest.json: files[{i}] is not an object")
            continue
        rel = entry.get("path")
        if not isinstance(rel, str) or not rel.strip():
            errs.append(f"manifest.json: files[{i}].path missing")
            continue
        if rel in seen:
            errs.append(f"manifest.json: duplicate file entry {rel}")
        seen.add(rel)
        full = pkg / rel
        if not full.is_file():
            errs.append(f"manifest.json: listed file missing: {rel}")
            continue
        digest = hashlib.sha256(full.read_bytes()).hexdigest()
        if entry.get("sha256") != digest:
            errs.append(f"manifest.json: sha256 mismatch for {rel} (recorded {str(entry.get('sha256'))[:12]}, actual {digest[:12]})")
    required = {"README.md", "strategy.md", "strategy-set.json", "brand-facts.json", "evidence.md", "evidence.json"}
    missing = sorted(required - seen)
    if missing:
        errs.append(f"manifest.json: does not list required package files: {missing}")
    return errs


def validate_boundary(key, ev):
    cfg = TENANTS[key]
    errs = []
    if not isinstance(ev, dict):
        return ["evidence.json: top-level value is not an object"]
    boundary = ev.get("tenant_boundary") if isinstance(ev.get("tenant_boundary"), dict) else {}
    if (
        boundary.get("tenant_role") != cfg["role"]
        or boundary.get("tenant_slug") != cfg["tenant_slug"]
        or boundary.get("site_slug") != cfg["site_slug"]
    ):
        errs.append("evidence.json: tenant_boundary must name the package tenant role/slug/site_slug")
    if boundary.get("shared_data_with_other_tenants") is not False:
        errs.append("evidence.json: tenant_boundary.shared_data_with_other_tenants must be false (no shared data across tenants)")
    reads = str(boundary.get("cross_tenant_reads", "")).lower()
    if "row-level security" not in reads or "refused" not in reads:
        errs.append("evidence.json: tenant_boundary.cross_tenant_reads must state reads are refused by row-level security")
    tables = boundary.get("rls_tables")
    if not isinstance(tables, list) or not tables:
        errs.append("evidence.json: tenant_boundary.rls_tables missing")
    else:
        missing = sorted(set(RLS_TABLES) - set(tables))
        if missing:
            errs.append(f"evidence.json: tenant_boundary.rls_tables missing {missing}")
    return errs


def validate_evidence(key, pkg, ev, md_text):
    cfg = TENANTS[key]
    errs = []
    if not isinstance(ev, dict):
        return ["evidence.json: top-level value is not an object"]
    for field, expected in (
        ("schema", f"merqi/{cfg['schema_tag']}-strategy-evidence/v1"),
        ("version", 1),
        ("status", STATUS),
        ("package", cfg["dir"]),
    ):
        if ev.get(field) != expected:
            errs.append(f"evidence.json: {field} is {ev.get(field)!r}, expected {expected!r}")
    subj = ev.get("subject") if isinstance(ev.get("subject"), dict) else {}
    if (
        subj.get("tenant_role") != cfg["role"]
        or subj.get("tenant_slug") != cfg["tenant_slug"]
        or subj.get("site_slug") != cfg["site_slug"]
        or subj.get("subject") != cfg["subject"]
    ):
        errs.append(f"evidence.json: subject must be tenant {cfg['role']} ({cfg['tenant_slug']}, site {cfg['site_slug']}) / {cfg['subject']}")
    errs.extend(validate_boundary(key, ev))

    live_run = ev.get("live_run")
    if not isinstance(live_run, dict):
        errs.append("evidence.json: live_run object missing")
    else:
        if live_run.get("status") != "live-pending":
            errs.append(f"evidence.json: live_run.status must be live-pending, not {live_run.get('status')!r}")
        if live_run.get("claimed") is not False:
            errs.append("evidence.json: live_run.claimed must be false (no live run claimed)")
        if not isinstance(live_run.get("clause"), str) or "campaign.create" not in live_run.get("clause", ""):
            errs.append("evidence.json: live_run.clause must name campaign.create")
        pending = live_run.get("pending_on")
        if not isinstance(pending, list) or not pending:
            errs.append("evidence.json: live_run.pending_on missing")
        else:
            ids = {p.get("id") for p in pending if isinstance(p, dict)}
            for required in ("wave-d-tenant-a", "#3164", "#3337", "owner-approval"):
                if required not in ids:
                    errs.append(f"evidence.json: live_run.pending_on missing blocker {required!r}")

    claim_ids = []
    if isinstance(pkg, dict) and isinstance(pkg.get("claims"), list):
        claim_ids = [c.get("id") for c in pkg["claims"] if isinstance(c, dict) and isinstance(c.get("id"), str)]
    if not claim_ids:
        errs.append("strategy-set.json: no claim ids found for approval coverage")

    acts = ev.get("live_authoring")
    actions = []
    if not isinstance(acts, list) or not acts:
        errs.append("evidence.json: live_authoring acts missing")
        acts = []
    for i, act in enumerate(acts):
        label = f"live_authoring[{i}]"
        if not isinstance(act, dict):
            errs.append(f"{label}: is not an object")
            continue
        aid = act.get("id") or label
        action = act.get("action")
        if not isinstance(action, str) or not action.strip():
            errs.append(f"{aid}: action missing")
        else:
            actions.append(action)
            if not (action.startswith("documents.") or action.startswith("strategy.")):
                errs.append(f"{aid}: action {action!r} is not documents.* or strategy.*")
        if not isinstance(act.get("scope"), str) or not act.get("scope").strip():
            errs.append(f"{aid}: scope missing")
        if act.get("status") != "live-pending":
            errs.append(f"{aid}: status must be live-pending, not {act.get('status')!r}")
        if act.get("owner_act") is not True:
            errs.append(f"{aid}: owner_act must be true")
        if act.get("claimed_at") is not None:
            errs.append(f"{aid}: claimed_at must be null (live-pending)")
        if action == "strategy.claim_add":
            listed = act.get("claim_ids")
            if not isinstance(listed, list) or sorted(listed) != sorted(claim_ids):
                errs.append("evidence.json: strategy.claim_add claim_ids must equal the package claim ids")
    if not any(a.startswith("documents.") for a in actions):
        errs.append("evidence.json: live_authoring must mark documents.* authoring")
    if not any(a.startswith("strategy.") for a in actions):
        errs.append("evidence.json: live_authoring must mark strategy.* authoring")
    for required_action in sorted(REQUIRED_ACTIONS):
        if required_action not in actions:
            errs.append(f"evidence.json: live_authoring does not mark required action {required_action}")

    approvals = ev.get("person_approvals")
    if not isinstance(approvals, dict):
        errs.append("evidence.json: person_approvals missing")
        approvals = {}
    requirement = str(approvals.get("requirement", "")).lower()
    for word in ("human", "distinct", "agent"):
        if word not in requirement:
            errs.append(f"evidence.json: person_approvals.requirement must state {word!r} rule")
    if approvals.get("approver_kind") != "human" or approvals.get("requester_differs_from_approver") is not True:
        errs.append("evidence.json: person_approvals must require a human approver distinct from the requester")
    claim_approvals = approvals.get("claims") if isinstance(approvals.get("claims"), list) else []
    seen = {}
    for i, entry in enumerate(claim_approvals):
        label = f"person_approvals.claims[{i}]"
        if not isinstance(entry, dict):
            errs.append(f"{label}: is not an object")
            continue
        cid = entry.get("claim_id")
        if not isinstance(cid, str) or not cid.strip():
            errs.append(f"{label}: claim_id missing")
            continue
        if cid in seen:
            errs.append(f"{label}: duplicate approval entry for {cid}")
        seen[cid] = entry
        if entry.get("gate") != "strategy.claim.approve":
            errs.append(f"{cid}: gate must be strategy.claim.approve")
        if not isinstance(entry.get("target"), str) or "strategy_claim/" not in entry.get("target", ""):
            errs.append(f"{cid}: target must name strategy_claim/<claim-id>")
        req = str(entry.get("approver_requirement", "")).lower()
        if "human" not in req or "distinct" not in req:
            errs.append(f"{cid}: approver_requirement must be a human principal distinct from requester")
        if entry.get("status") != "live-pending":
            errs.append(f"{cid}: approval status must be live-pending, not {entry.get('status')!r}")
        for bad_key in BAD_NON_NULL_KEYS:
            if entry.get(bad_key) is not None:
                errs.append(f"{cid}: {bad_key} must be null (no approval row claimed)")
    if set(seen) != set(claim_ids):
        missing = sorted(set(claim_ids) - set(seen))
        extra = sorted(set(seen) - set(claim_ids))
        if missing:
            errs.append(f"evidence.json: claims without a live-pending person approval entry: {missing}")
        if extra:
            errs.append(f"evidence.json: approval entries for unknown claims: {extra}")
    identity = approvals.get("brand_identity")
    if not isinstance(identity, dict):
        errs.append("evidence.json: person_approvals.brand_identity missing")
    else:
        if identity.get("gate") != "strategy.brand_identity.approve":
            errs.append("brand identity approval gate must be strategy.brand_identity.approve")
        if not isinstance(identity.get("target"), str) or "strategy_brand_identity/" not in identity.get("target", ""):
            errs.append("brand identity approval target must name strategy_brand_identity/<identity-id>")
        req = str(identity.get("approver_requirement", "")).lower()
        if "human" not in req or "distinct" not in req:
            errs.append("brand identity approver_requirement must be a human principal distinct from requester")
        if identity.get("status") != "live-pending":
            errs.append(f"brand identity approval status must be live-pending, not {identity.get('status')!r}")
        for bad_key in BAD_NON_NULL_KEYS:
            if identity.get(bad_key) is not None:
                errs.append(f"brand identity approval {bad_key} must be null (no approval row claimed)")

    nas = ev.get("no_agent_self_approval")
    if not isinstance(nas, dict):
        errs.append("evidence.json: no_agent_self_approval missing")
    else:
        if nas.get("claimed") is not False:
            errs.append("evidence.json: no_agent_self_approval.claimed must be false")
        if nas.get("approver_kind") != "human":
            errs.append("evidence.json: no_agent_self_approval.approver_kind must be human")
        if nas.get("requester_differs_from_approver") is not True:
            errs.append("evidence.json: no_agent_self_approval must record requester differs from approver")
        if not isinstance(nas.get("statement"), str) or "no agent self-approval is claimed" not in nas.get("statement", "").lower():
            errs.append("evidence.json: no_agent_self_approval.statement must state no agent self-approval is claimed")

    not_claimed = ev.get("not_claimed")
    if not isinstance(not_claimed, list) or not not_claimed:
        errs.append("evidence.json: not_claimed list missing")
    else:
        joined = " ".join(str(x).lower() for x in not_claimed)
        for phrase in ("approval row", "agent self-approval", "no live"):
            if phrase not in joined:
                errs.append(f"evidence.json: not_claimed must include {phrase!r}")

    decisions = ev.get("live_pending_decisions")
    if not isinstance(decisions, list) or not decisions:
        errs.append("evidence.json: live_pending_decisions missing")
    else:
        seen_ids = set()
        for i, item in enumerate(decisions):
            if not isinstance(item, dict) or item.get("status") != "live-pending":
                errs.append(f"live_pending_decisions[{i}]: must be live-pending")
            elif item.get("id") in seen_ids:
                errs.append(f"live_pending_decisions[{i}]: duplicate id {item.get('id')}")
            elif isinstance(item.get("id"), str):
                seen_ids.add(item.get("id"))

    def scan(obj, path):
        if isinstance(obj, dict):
            for k, v in obj.items():
                if k in BAD_NON_NULL_KEYS and v is not None:
                    errs.append(f"{path}.{k}: must not be claimed (value {v!r})")
                if k in ("status", "approval_status") and isinstance(v, str) and v.strip().lower() in BAD_STATUS_VALUES:
                    errs.append(f"{path}.{k}: must not be {v!r} (live-pending only)")
                if k == "approver_kind" and isinstance(v, str) and "agent" in v.lower():
                    errs.append(f"{path}.{k}: agent approver is forbidden")
                if k == "claimed" and v is True:
                    errs.append(f"{path}.{k}: must not claim true (live-pending only)")
                if k == "shared_data_with_other_tenants" and v is not False:
                    errs.append(f"{path}.{k}: shared data across tenants is forbidden")
                scan(v, f"{path}.{k}")
        elif isinstance(obj, list):
            for i, item in enumerate(obj):
                scan(item, f"{path}[{i}]")
    scan(ev, "evidence")
    if isinstance(pkg, dict):
        scan(pkg, "strategy-set")
        for i, claim in enumerate(pkg.get("claims") or []):
            if not isinstance(claim, dict):
                continue
            if claim.get("approval_status") != "live-pending":
                errs.append(f"strategy-set claim[{i}] {claim.get('id')}: approval_status must be live-pending")
        brand = pkg.get("brand_identity") if isinstance(pkg.get("brand_identity"), dict) else {}
        if brand.get("approval_status") != "live-pending":
            errs.append("strategy-set brand_identity: approval_status must be live-pending")

    if not isinstance(md_text, str):
        errs.append("evidence.md: unreadable")
    else:
        low = md_text.lower()
        for needle in (
            "live-pending",
            "documents.",
            "strategy.",
            "no approval row",
            "no agent self-approval is claimed",
            "approvals.request",
            "approvals.decide",
            "strategy.claim.approve",
            "strategy.brand_identity.approve",
            "documents.compose",
            "documents.publish",
            "strategy.set_create",
            "strategy.claim_add",
            "strategy.brand_identity_set",
            "no live",
            cfg["tenant_slug"],
            cfg["subject"],
            "#3337",
            "wave d",
            "owner approval",
            "gap",
        ):
            if needle not in low:
                errs.append(f"evidence.md: missing required phrase {needle!r}")
        for cid in claim_ids:
            if cid not in md_text:
                errs.append(f"evidence.md: does not record claim {cid}")
            row = next(
                (ln for ln in md_text.splitlines() if ln.strip().startswith(f"| {cid} |")),
                None,
            )
            if row is None:
                errs.append(f"evidence.md: no approval table row for claim {cid}")
            elif not row.strip().endswith("| live-pending |"):
                errs.append(f"evidence.md: approval row for claim {cid} is not live-pending")
        identity_row = next(
            (ln for ln in md_text.splitlines() if ln.strip().startswith("| Brand identity |")),
            None,
        )
        if identity_row is None:
            errs.append("evidence.md: no approval table row for the brand identity")
        elif not identity_row.strip().endswith("| live-pending |"):
            errs.append("evidence.md: brand identity approval row is not live-pending")
        for pattern, label in FORBIDDEN_LIVE_PATTERNS:
            if pattern.search(md_text):
                errs.append(f"evidence.md: forbidden live claim ({label})")
    return errs


def check_rls(migrations_text):
    """Every tenant-scoped table must exist with ENABLE + FORCE tenant_isolation policies."""
    errs = []
    for table in RLS_TABLES:
        if not re.search(rf"CREATE TABLE\s+{table}\b", migrations_text):
            errs.append(f"migrations: CREATE TABLE {table} not found")
        if not re.search(rf"ALTER TABLE\s+{table}\s+ENABLE\s+ROW LEVEL SECURITY\s*;", migrations_text):
            errs.append(f"migrations: {table} does not ENABLE ROW LEVEL SECURITY")
        if not re.search(rf"ALTER TABLE\s+{table}\s+FORCE\s+ROW LEVEL SECURITY\s*;", migrations_text):
            errs.append(f"migrations: {table} does not FORCE ROW LEVEL SECURITY")
        if not re.search(rf"CREATE POLICY\s+tenant_isolation\s+ON\s+{table}\b", migrations_text):
            errs.append(f"migrations: {table} has no tenant_isolation policy")
    return errs


def check_strategy_source(text):
    errs = []
    found = sorted(set(re.findall(r'name\s*=\s*"(strategy\.[a-z_]+)"', text)))
    if found != STRATEGY_ACTIONS:
        errs.append(f"strategy.rs: strategy actions are {found}, expected {STRATEGY_ACTIONS}")
    if '"strategy.' in text and 'GATE_CLAIM_APPROVE' not in text:
        errs.append("strategy.rs: claim approval gate missing")
    return errs


def check_actions_namespace(names):
    errs = []
    strategy_names = sorted(n for n in names if n.startswith("strategy."))
    if strategy_names != STRATEGY_ACTIONS:
        errs.append(f"actions.json: strategy.* actions are {strategy_names}, expected {STRATEGY_ACTIONS}")
    forked = sorted(
        n for n in names
        if n.startswith(("commonpractice.", "raisemyticket.", "raisemytickets."))
    )
    if forked:
        errs.append(f"actions.json: forked client-tenant actions exist: {forked}")
    return errs


def check_provisioning(text):
    errs = []
    for slug in ("commonpractice", "merqi", "raisemyticket", "raisemytickets"):
        if slug not in text:
            errs.append(f"provisioning.rs: canonical slug {slug!r} missing")
    return errs


def validate_wave_e_text(text):
    errs = []
    if not isinstance(text, str) or not text.strip():
        return ["client-tenant-campaigns.md: missing or empty"]
    if not text.startswith("---\n") or "\nlive_status: live-pending" not in text.split("\n---\n", 1)[0]:
        errs.append("client-tenant-campaigns.md: frontmatter live_status must be live-pending")
    if "\nstatus: draft" not in text.split("\n---\n", 1)[0]:
        errs.append("client-tenant-campaigns.md: frontmatter status must be draft")
    for heading in WAVE_E_HEADINGS:
        if not re.search(rf"(?m)^{re.escape(heading)}\s*$", text):
            errs.append(f"client-tenant-campaigns.md: missing required section {heading!r}")
    low = " ".join(text.lower().split())
    for token in WAVE_E_DEP_TOKENS:
        if token not in low:
            errs.append(f"client-tenant-campaigns.md: missing token {token!r}")
    for needle in (
        "docs/plans/merqi/m8/tenant-b/",
        "docs/plans/merqi/m8/tenant-c/",
        "scripts/ci/tests/merqi_tenant_bc_content.sh",
        "crates/actions/tests/merqi_tenant_bc.rs",
        "no live state claimed",
        "local definitions",
        "row-level security",
        "no cross-tenant sharing",
        "owner approval",
        "wave d",
        "tenant a",
    ):
        if needle not in low:
            errs.append(f"client-tenant-campaigns.md: missing package/live-pending record {needle!r}")
    if "@verify=WVE.4.1" not in text or "@verify=WVE.4.4" not in text:
        errs.append("client-tenant-campaigns.md: acceptance scenarios WVE.4.1/WVE.4.4 missing")
    if "scripts/ci/tests/merqi_wave_e_definitions.sh" not in text:
        errs.append("client-tenant-campaigns.md: Wave E definitions verify line missing")
    for pattern, label in FORBIDDEN_LIVE_PATTERNS:
        if pattern.search(text):
            errs.append(f"client-tenant-campaigns.md: forbidden live claim ({label})")
    return errs


def validate_rust_test(text):
    errs = []
    if not isinstance(text, str) or not text.strip():
        return ["merqi_tenant_bc.rs: missing or empty"]
    for scenario in ("WVE.4.1", "WVE.4.2", "WVE.4.3", "WVE.4.4"):
        if f"@verify={scenario}" not in text:
            errs.append(f"merqi_tenant_bc.rs: missing @verify={scenario} scenario")
    for token in (
        "campaign.create",
        "realises",
        "strategy.set_create",
        "strategy.claim_add",
        "strategy.brand_identity_set",
        "strategy.claim_use",
        "commonpractice",
        "raisemyticket",
        "conversation",
        "lead",
        "begin_scoped",
        "live-pending",
    ):
        if token not in text:
            errs.append(f"merqi_tenant_bc.rs: missing required token {token!r}")
    return errs


def expect_refused(label, fn, errors_out):
    try:
        result = fn()
    except Exception as exc:  # a malformed mutation must be refused, not crash the harness
        errors_out.append(f"negative fixture {label!r} raised {type(exc).__name__}: {exc}")
        return 0
    if result:
        return len(result)
    errors_out.append(f"negative fixture {label!r} was not refused")
    return 0


def load_package(key, errs):
    cfg = TENANTS[key]
    d = ROOT / cfg["dir"]
    readme = (d / "README.md").read_text(encoding="utf-8") if (d / "README.md").is_file() else None
    strategy_md = (d / "strategy.md").read_text(encoding="utf-8") if (d / "strategy.md").is_file() else None
    evidence_md = (d / "evidence.md").read_text(encoding="utf-8") if (d / "evidence.md").is_file() else None
    if readme is None:
        errs.append(f"{key}: README.md missing")
    if strategy_md is None:
        errs.append(f"{key}: strategy.md missing")
    if evidence_md is None:
        errs.append(f"{key}: evidence.md missing")
    pkg = load_json(d / "strategy-set.json", f"{key} strategy-set.json", errs)
    bf = load_json(d / "brand-facts.json", f"{key} brand-facts.json", errs)
    manifest = load_json(d / "manifest.json", f"{key} manifest.json", errs)
    ev = load_json(d / "evidence.json", f"{key} evidence.json", errs)
    return {
        "readme": readme,
        "strategy_md": strategy_md,
        "evidence_md": evidence_md,
        "pkg": pkg,
        "bf": bf,
        "manifest": manifest,
        "ev": ev,
    }


def all_migrations_text():
    parts = []
    for path in sorted((ROOT / MIGRATIONS_DIR).glob("*.sql")):
        parts.append(path.read_text(encoding="utf-8"))
    return "\n".join(parts)


def actions_names():
    data = json.loads((ROOT / ACTIONS_REL).read_text(encoding="utf-8"))
    raw = data.get("actions") if isinstance(data, dict) else data
    names = []
    for entry in raw if isinstance(raw, list) else []:
        name = entry.get("name") if isinstance(entry, dict) else entry
        if isinstance(name, str):
            names.append(name)
    return names


if TAG == "WVE.4.1":
    errs = []
    loaded = {}
    for key in ("B", "C"):
        data = load_package(key, errs)
        loaded[key] = data
        if data["bf"] is not None:
            errs.extend(validate_brand_facts(key, data["bf"]))
        if data["pkg"] is not None and data["bf"] is not None:
            errs.extend(validate_package(
                key, data["pkg"], data["bf"], data["strategy_md"] or "", data["readme"] or ""
            ))
        if data["manifest"] is not None:
            errs.extend(validate_manifest(key, data["manifest"]))

    refused = 0
    for key in ("B", "C"):
        data = loaded[key]
        pkg, bf = data["pkg"], data["bf"]
        if pkg is None or bf is None:
            continue
        fixtures = []
        bad = copy.deepcopy(pkg)
        bad["claims"][0]["source"]["section"] = "No such section in the tree"
        fixtures.append(("missing cited section", bad, bf))
        bad = copy.deepcopy(pkg)
        bad["claims"][0]["source"]["path"] = "docs/NO-SUCH-PUBLISHED-DOC.md"
        fixtures.append(("missing cited path", bad, bf))
        bad = copy.deepcopy(pkg)
        bad["claims"][0]["source"]["evidence_quotes"] = ["a quote that appears nowhere in the cited section"]
        fixtures.append(("fabricated evidence quote", bad, bf))
        bad = copy.deepcopy(pkg)
        bad["claims"][0]["source"]["path"] = "docs/plans/merqi/M8/tenant-a/strategy.md"
        bad["claims"][0]["source"]["section"] = "Positioning"
        bad["claims"][0]["source"]["evidence_quotes"] = ["conveyor"]
        fixtures.append(("copied sibling/tenant-A citation", bad, bf))
        bad = copy.deepcopy(pkg)
        bad["brand_identity"]["brand_facts"]["palette"].append("#000000")
        fixtures.append(("unrecorded brand colour", bad, bf))
        bad = copy.deepcopy(bf)
        bad["facts"]["visuals"]["recorded_colours"].append({
            "token": "invented",
            "value": "#123456",
            "path": "docs/SPEC_V2.md",
            "section": "0.4 Product applications and tenants",
            "quote": "no colour here",
        })
        fixtures.append(("unrecorded colour in brand facts", pkg, bad))
        bad = copy.deepcopy(pkg)
        bad["messaging"]["placements"] = []
        fixtures.append(("missing messaging placements", bad, bf))
        bad = copy.deepcopy(pkg)
        bad["positioning"]["statement"] = ""
        fixtures.append(("missing positioning element", bad, bf))
        bad = copy.deepcopy(pkg)
        bad["claims"][0]["approval_status"] = "approved"
        fixtures.append(("claimed claim approval", bad, bf))
        bad = copy.deepcopy(pkg)
        bad["subject"]["tenant_slug"] = "wrong-tenant"
        fixtures.append(("wrong tenant identity", bad, bf))
        bad = copy.deepcopy(bf)
        bad["gaps"] = []
        fixtures.append(("missing GAP record", pkg, bad))
        for name, mutated_pkg, mutated_bf in fixtures:
            out = []
            expect_refused(
                f"{key} {name}",
                lambda p=mutated_pkg, b=mutated_bf: validate_brand_facts(key, b)
                + validate_package(key, p, b, data["strategy_md"] or "", data["readme"] or ""),
                out,
            )
            errs.extend(out)
            if not out:
                refused += 1
    if errs:
        print("FAIL: WVE.4.1 tenant B/C strategy + brand content package grounding checks failed")
        for err in errs:
            print(f"  - {err}", file=sys.stderr)
        raise SystemExit(1)
    print(
        "ok: WVE.4.1 tenant B (raisemytickets) and tenant C (commonpractice) packages cover "
        "positioning, ICP, personas, messaging and brand identity; "
        f"{len(loaded['B']['pkg']['claims'])} B claims and {len(loaded['C']['pkg']['claims'])} C claims "
        "resolve to published repository documents and sections; brand facts resolve with honest GAPs; "
        f"{refused} negative fixtures refused"
    )

elif TAG == "WVE.4.2":
    errs = []
    loaded = {}
    for key in ("B", "C"):
        data = load_package(key, errs)
        loaded[key] = data
        if data["ev"] is not None:
            errs.extend(validate_boundary(key, data["ev"]))
            if data["pkg"] is not None:
                errs.extend(validate_evidence(key, data["pkg"], data["ev"], data["evidence_md"] or ""))
    migrations = all_migrations_text()
    errs.extend(check_rls(migrations))
    wave_e = (ROOT / WAVE_E_REL).read_text(encoding="utf-8") if (ROOT / WAVE_E_REL).is_file() else ""
    wave_low = " ".join(wave_e.lower().split())
    if "row-level security" not in wave_low:
        errs.append("client-tenant-campaigns.md: must record row-level security for cross-tenant reads")
    if "no cross-tenant sharing" not in wave_low:
        errs.append("client-tenant-campaigns.md: must record no cross-tenant sharing")
    rust = (ROOT / RUST_TEST_REL).read_text(encoding="utf-8") if (ROOT / RUST_TEST_REL).is_file() else ""
    errs.extend(validate_rust_test(rust))

    refused = 0
    ev_b = loaded["B"]["ev"]
    pkg_b = loaded["B"]["pkg"]
    if ev_b is not None and pkg_b is not None:
        fixtures = []
        bad = copy.deepcopy(ev_b)
        bad["tenant_boundary"]["shared_data_with_other_tenants"] = True
        fixtures.append(("shared data across tenants", bad))
        bad = copy.deepcopy(ev_b)
        bad["tenant_boundary"]["cross_tenant_reads"] = "allowed by caller"
        fixtures.append(("cross-tenant reads allowed", bad))
        bad = copy.deepcopy(ev_b)
        bad["tenant_boundary"]["rls_tables"] = [t for t in bad["tenant_boundary"]["rls_tables"] if t != "conversation"]
        fixtures.append(("rls_tables missing conversation", bad))
        for name, mutated_ev in fixtures:
            out = []
            expect_refused(name, lambda e=mutated_ev: validate_boundary("B", e), out)
            errs.extend(out)
            if not out:
                if not validate_boundary("B", mutated_ev):
                    errs.append(f"negative fixture {name!r} was not refused")
                else:
                    refused += 1
    bad_migrations = migrations.replace("ALTER TABLE campaign FORCE ROW LEVEL SECURITY;", "")
    if bad_migrations != migrations:
        got = check_rls(bad_migrations)
        if not got:
            errs.append("negative fixture 'FORCE RLS removed for campaign' was not refused")
        else:
            refused += 1
    else:
        errs.append("negative fixture setup: campaign FORCE RLS statement not found in migrations")
    bad_wave = wave_e.replace("row-level security", "caller scope").replace("no cross-tenant\n  sharing", "shared")
    bad_wave_low = " ".join(bad_wave.lower().split())
    got = []
    if "row-level security" not in bad_wave_low:
        got.append("rls missing")
    if "no cross-tenant sharing" not in bad_wave_low:
        got.append("no cross-tenant sharing missing")
    if not got:
        errs.append("negative fixture 'wave-e isolation record dropped' was not refused")
    else:
        refused += 1
    if errs:
        print("FAIL: WVE.4.2 cross-tenant campaign/lead/conversation isolation checks failed")
        for err in errs:
            print(f"  - {err}", file=sys.stderr)
        raise SystemExit(1)
    print(
        "ok: WVE.4.2 tenant B/C packages and evidence declare tenant-scoped isolation with no shared data; "
        f"RLS ENABLE+FORCE tenant_isolation verified on {len(RLS_TABLES)} tables across migrations; "
        f"source-complete test covers WVE.4.2; {refused} negative fixtures refused"
    )

elif TAG == "WVE.4.3":
    errs = []
    loaded = {}
    for key in ("B", "C"):
        data = load_package(key, errs)
        loaded[key] = data
        if data["bf"] is not None:
            errs.extend(validate_brand_facts(key, data["bf"]))
        if data["pkg"] is not None and data["bf"] is not None:
            errs.extend(validate_package(
                key, data["pkg"], data["bf"], data["strategy_md"] or "", data["readme"] or ""
            ))
        if data["ev"] is not None and data["pkg"] is not None:
            errs.extend(validate_evidence(key, data["pkg"], data["ev"], data["evidence_md"] or ""))
        if data["pkg"] is not None:
            serialized = json.dumps(data["pkg"], ensure_ascii=False)
            for action in PACKAGE_STRATEGY_ACTIONS:
                if action not in STRATEGY_ACTIONS:
                    errs.append(f"PACKAGE_STRATEGY_ACTIONS names {action} which is not in STRATEGY_ACTIONS")
                if action not in serialized:
                    errs.append(f"{key} strategy-set.json: does not map to the shared strategy action {action}")
    strategy_src = (ROOT / STRATEGY_SRC_REL).read_text(encoding="utf-8")
    errs.extend(check_strategy_source(strategy_src))
    names = actions_names()
    errs.extend(check_actions_namespace(names))
    provisioning = (ROOT / PROVISIONING_REL).read_text(encoding="utf-8")
    errs.extend(check_provisioning(provisioning))
    wave_e = (ROOT / WAVE_E_REL).read_text(encoding="utf-8") if (ROOT / WAVE_E_REL).is_file() else ""
    wave_low = " ".join(wave_e.lower().split())
    for token in ("ruling 27", "ruling 31", "commonpractice", "same procedures", "same actions"):
        if token not in wave_low:
            errs.append(f"client-tenant-campaigns.md: missing no-fork/reuse token {token!r}")
    rust = (ROOT / RUST_TEST_REL).read_text(encoding="utf-8") if (ROOT / RUST_TEST_REL).is_file() else ""
    if "strategy.set_create" not in rust or "commonpractice" not in rust:
        errs.append("merqi_tenant_bc.rs: does not cover commonpractice through strategy.* actions")

    refused = 0
    bad_src = strategy_src.replace('name = "strategy.claim_add",', "")
    if bad_src != strategy_src:
        if not check_strategy_source(bad_src):
            errs.append("negative fixture 'strategy action removed from source' was not refused")
        else:
            refused += 1
    else:
        errs.append("negative fixture setup: strategy.claim_add declaration not found")
    if not check_actions_namespace(names + ["commonpractice.strategy_set_create"]):
        errs.append("negative fixture 'forked client action' was not refused")
    else:
        refused += 1
    bad_prov = provisioning.replace("raisemyticket", "removed_slug")
    if not check_provisioning(bad_prov):
        errs.append("negative fixture 'provisioning slug removed' was not refused")
    else:
        refused += 1
    pkg_c, bf_c, ev_c = loaded["C"]["pkg"], loaded["C"]["bf"], loaded["C"]["ev"]
    if pkg_c is not None and bf_c is not None:
        bad_pkg = copy.deepcopy(pkg_c)
        bad_pkg["subject"]["name"] = "conveyor"
        got = validate_package("C", bad_pkg, bf_c, loaded["C"]["strategy_md"] or "", loaded["C"]["readme"] or "")
        if not got:
            errs.append("negative fixture 'commonpractice subject replaced' was not refused")
        else:
            refused += 1
    if ev_c is not None and pkg_c is not None:
        bad_ev = copy.deepcopy(ev_c)
        bad_ev["live_authoring"][3]["action"] = "commonpractice.strategy_set_create"
        got = validate_evidence("C", pkg_c, bad_ev, loaded["C"]["evidence_md"] or "")
        if not got:
            errs.append("negative fixture 'forked authoring action' was not refused")
        else:
            refused += 1
    if errs:
        print("FAIL: WVE.4.3 commonpractice second strategy subject / same strategy.* actions checks failed")
        for err in errs:
            print(f"  - {err}", file=sys.stderr)
        raise SystemExit(1)
    print(
        "ok: WVE.4.3 commonpractice is the second strategy subject through the same five strategy.* "
        "actions with tenant isolation; canonical provisioning slugs present; no separate strategy "
        f"capability or forked procedure exists; {refused} negative fixtures refused"
    )

elif TAG == "WVE.4.4":
    errs = []
    loaded = {}
    for key in ("B", "C"):
        data = load_package(key, errs)
        loaded[key] = data
        if data["bf"] is not None:
            errs.extend(validate_brand_facts(key, data["bf"]))
        if data["pkg"] is not None and data["bf"] is not None:
            errs.extend(validate_package(
                key, data["pkg"], data["bf"], data["strategy_md"] or "", data["readme"] or ""
            ))
        if data["ev"] is not None and data["pkg"] is not None:
            errs.extend(validate_evidence(key, data["pkg"], data["ev"], data["evidence_md"] or ""))
        if data["manifest"] is not None:
            errs.extend(validate_manifest(key, data["manifest"]))
    wave_e = (ROOT / WAVE_E_REL).read_text(encoding="utf-8") if (ROOT / WAVE_E_REL).is_file() else ""
    errs.extend(validate_wave_e_text(wave_e))
    for key in ("B", "C"):
        data = loaded[key]
        for label, text in (
            ("README.md", data["readme"] or ""),
            ("strategy.md", data["strategy_md"] or ""),
            ("evidence.md", data["evidence_md"] or ""),
        ):
            for pattern, why in FORBIDDEN_LIVE_PATTERNS:
                if pattern.search(text):
                    errs.append(f"{key} {label}: forbidden live claim ({why})")

    refused = 0
    ev_b, pkg_b = loaded["B"]["ev"], loaded["B"]["pkg"]
    if ev_b is not None and pkg_b is not None:
        fixtures = []
        bad = copy.deepcopy(ev_b)
        bad["person_approvals"]["claims"][0]["status"] = "approved"
        fixtures.append(("approved claim approval", bad, pkg_b, loaded["B"]["evidence_md"] or ""))
        bad = copy.deepcopy(ev_b)
        bad["person_approvals"]["claims"][0]["approval_id"] = "00000000-0000-0000-0000-000000000000"
        fixtures.append(("approval_id claimed on a claim", bad, pkg_b, loaded["B"]["evidence_md"] or ""))
        bad = copy.deepcopy(ev_b)
        bad["person_approvals"]["claims"].pop()
        fixtures.append(("missing claim approval entry", bad, pkg_b, loaded["B"]["evidence_md"] or ""))
        bad = copy.deepcopy(ev_b)
        bad["person_approvals"]["brand_identity"]["status"] = "approved"
        fixtures.append(("approved brand identity", bad, pkg_b, loaded["B"]["evidence_md"] or ""))
        bad = copy.deepcopy(ev_b)
        bad["live_authoring"][0]["status"] = "done"
        fixtures.append(("authoring act marked done", bad, pkg_b, loaded["B"]["evidence_md"] or ""))
        bad = copy.deepcopy(ev_b)
        bad["no_agent_self_approval"]["claimed"] = True
        fixtures.append(("agent self-approval claimed", bad, pkg_b, loaded["B"]["evidence_md"] or ""))
        bad_pkg = copy.deepcopy(pkg_b)
        bad_pkg["claims"][0]["approval_status"] = "approved"
        fixtures.append(("package claim marked approved", ev_b, bad_pkg, loaded["B"]["evidence_md"] or ""))
        bad = copy.deepcopy(ev_b)
        bad["live_run"]["claimed"] = True
        fixtures.append(("live run claimed true", bad, pkg_b, loaded["B"]["evidence_md"] or ""))
        bad = copy.deepcopy(ev_b)
        bad["live_run"]["status"] = "live"
        fixtures.append(("live run status live", bad, pkg_b, loaded["B"]["evidence_md"] or ""))
        bad_md = (loaded["B"]["evidence_md"] or "").replace(
            "| B-01 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-01>` | human principal, distinct from requester | live-pending |",
            "| B-01 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-01>` | human principal, distinct from requester | approved |",
            1,
        )
        if bad_md != (loaded["B"]["evidence_md"] or ""):
            fixtures.append(("evidence.md claim row approved", ev_b, pkg_b, bad_md))
        for name, mutated_ev, mutated_pkg, mutated_md in fixtures:
            got = validate_evidence("B", mutated_pkg, mutated_ev, mutated_md)
            if not got:
                errs.append(f"negative fixture {name!r} was not refused")
            else:
                refused += 1
        if bad_md == (loaded["B"]["evidence_md"] or ""):
            errs.append("negative fixture setup: B-01 evidence.md row not found")
    bad_wave = wave_e.replace("live_status: live-pending", "live_status: done", 1)
    if not validate_wave_e_text(bad_wave):
        errs.append("negative fixture 'wave-e live_status done' was not refused")
    else:
        refused += 1
    bad_wave = wave_e.replace("## Live-pending", "## Live-pending\n\nclaimed: true", 1)
    if not validate_wave_e_text(bad_wave):
        errs.append("negative fixture 'wave-e claimed live' was not refused")
    else:
        refused += 1
    if errs:
        print("FAIL: WVE.4.4 live-pending authoring and no live client-tenant campaign claim checks failed")
        for err in errs:
            print(f"  - {err}", file=sys.stderr)
        raise SystemExit(1)
    print(
        "ok: WVE.4.4 tenant B/C documents.* / strategy.* authoring and person approval of all "
        f"{len(loaded['B']['pkg']['claims'])} B claims + {len(loaded['C']['pkg']['claims'])} C claims and the brand identities "
        "are recorded as live-pending; no tenant B or C campaign live run is claimed; "
        f"blocked by Wave D tenant A proof (#3164, #3337) and owner approval; {refused} negative fixtures refused"
    )

else:
    print(f"unknown scenario {TAG!r}", file=sys.stderr)
    raise SystemExit(2)
PY
  then
    fail=1
  fi
}

case "$scenario" in
  WVE.4.1 | WVE.4.2 | WVE.4.3 | WVE.4.4) run_check "$scenario" ;;
  "" | WVE.4)
    run_check WVE.4.1
    run_check WVE.4.2
    run_check WVE.4.3
    run_check WVE.4.4
    ;;
  *)
    echo "usage: bash scripts/ci/tests/merqi_tenant_bc_content.sh WVE.4.1|WVE.4.2|WVE.4.3|WVE.4.4" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  exit 1
fi
