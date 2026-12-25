#!/usr/bin/env bash
# conveyor#3337 — M-A: conveyor (tenant A) strategy + brand content package (offline static harness).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_tenant_a_content.sh MA.1
#   bash scripts/ci/tests/merqi_tenant_a_content.sh MA.2
#   bash scripts/ci/tests/merqi_tenant_a_content.sh        # runs both scenarios
#
# Reads committed source and docs only — no network, no clock, no database, no compile. Each
# scenario prints one `ok: <id>` / `FAIL: <id>` line and exits non-zero on failure; unknown scenario exits 2.
#
# @verify=MA.1 the authored conveyor strategy + brand content package in
#                 docs/plans/merqi/M8/tenant-a/ covers positioning, ICP, personas, evidence-backed
#                 claims, messaging per persona/placement and brand identity (name, voice,
#                 visuals, narrative, PVI candidate identity); every claim resolves to an
#                 existing published repository document and section with its evidence quote;
#                 brand identity resolves to recorded brand facts; negative fixtures (missing
#                 cited section, missing path, missing quote, unrecorded colour, missing
#                 element, visual mismatch, claimed approval) are refused.
# @verify=MA.2 the package's evidence record marks live tenant-A authoring (documents.* /
#                 strategy.*) and person approval of every claim and the brand identity as
#                 live-pending owner acts, with no approval row, live row or agent self-approval
#                 claimed; negative fixtures (approved claim, missing claim approval, approved
#                 identity, done authoring act, agent self-approval, approved package claim) are
#                 refused.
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
PKG_REL = "docs/plans/merqi/M8/tenant-a"
PKG = ROOT / PKG_REL
TAG = sys.argv[1] if len(sys.argv) > 1 else ""

PUBLISHED_ROOT_DOCS = {
    "README.md",
    "CONTRIBUTING.md",
    "SECURITY.md",
    "CODE_OF_CONDUCT.md",
}

BAD_NON_NULL_KEYS = ("approval_id", "approved_by", "approved_at")
BAD_STATUS_VALUES = {"approved", "done", "invoked", "complete", "completed"}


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
    """Best-effort recorded-fact values from brand-facts.json (validated separately)."""
    out = {
        "name": None,
        "name_variants": [],
        "tagline_variants": [],
        "light": {},
        "dark": {},
        "mark": {},
        "typography": [],
        "voice_ids": [],
        "palette_union": set(),
        "brand_voice": None,
    }
    if not isinstance(bf, dict):
        return out
    facts = bf.get("facts") if isinstance(bf.get("facts"), dict) else {}
    name = facts.get("name") if isinstance(facts.get("name"), dict) else {}
    out["name"] = name.get("value")
    out["name_variants"] = name.get("variants") if isinstance(name.get("variants"), list) else []
    tagline = facts.get("tagline") if isinstance(facts.get("tagline"), dict) else {}
    variants = tagline.get("variants") if isinstance(tagline.get("variants"), list) else []
    out["tagline_variants"] = [v.get("value") for v in variants if isinstance(v, dict) and isinstance(v.get("value"), str)]
    visuals = facts.get("visuals") if isinstance(facts.get("visuals"), dict) else {}
    for theme in ("light", "dark"):
        block = visuals.get(theme) if isinstance(visuals.get(theme), dict) else {}
        for token, entry in block.items():
            if isinstance(entry, dict) and isinstance(entry.get("value"), str):
                out[theme][token] = entry.get("value")
                out["palette_union"].add(entry.get("value").lower())
    mark = visuals.get("brand_mark") if isinstance(visuals.get("brand_mark"), dict) else {}
    for key, entry in mark.items():
        if isinstance(entry, dict) and isinstance(entry.get("value"), str):
            out["mark"][key] = entry.get("value")
            if key == "background":
                out["palette_union"].add(entry.get("value").lower())
    typo = visuals.get("typography") if isinstance(visuals.get("typography"), list) else []
    out["typography"] = [t.get("family") for t in typo if isinstance(t, dict) and isinstance(t.get("family"), str)]
    rules = facts.get("voice_rules") if isinstance(facts.get("voice_rules"), list) else []
    out["voice_ids"] = [r.get("id") for r in rules if isinstance(r, dict) and isinstance(r.get("id"), str)]
    return out


def validate_brand_facts(bf):
    errs = []
    if not isinstance(bf, dict):
        return ["brand-facts.json: top-level value is not an object"]
    for key, expected in (
        ("schema", "merqi/tenant-a-brand-facts/v1"),
        ("version", 1),
        ("status", "prepared-live-pending"),
    ):
        if bf.get(key) != expected:
            errs.append(f"brand-facts.json: {key} is {bf.get(key)!r}, expected {expected!r}")
    if bf.get("subject") != "conveyor":
        errs.append("brand-facts.json: subject must be 'conveyor'")
    tenant = bf.get("tenant") if isinstance(bf.get("tenant"), dict) else {}
    if tenant.get("role") != "A" or tenant.get("slug") != "nonagentic":
        errs.append("brand-facts.json: tenant must be {role: 'A', slug: 'nonagentic'}")
    facts = bf.get("facts")
    if not isinstance(facts, dict):
        errs.append("brand-facts.json: facts object missing")
        return errs
    if not isinstance(bf.get("live_pending"), list) or not bf.get("live_pending"):
        errs.append("brand-facts.json: live_pending notes missing")

    name = facts.get("name") if isinstance(facts.get("name"), dict) else {}
    if name.get("value") != "conveyor":
        errs.append("brand-facts.json: facts.name.value must be 'conveyor'")
    variants = name.get("variants") if isinstance(name.get("variants"), list) else []
    if "conveyor" not in variants or "Conveyor" not in variants:
        errs.append("brand-facts.json: facts.name.variants must record both 'conveyor' and 'Conveyor'")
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
    if not isinstance(t_variants, list) or not t_variants:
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
                None,
                [v.get("quote")],
                f"brand-facts.json tagline variant {i}",
                errs,
                published_doc=False,
            )

    visuals = facts.get("visuals") if isinstance(facts.get("visuals"), dict) else {}
    for theme in ("light", "dark"):
        block = visuals.get(theme)
        if not isinstance(block, dict) or not block:
            errs.append(f"brand-facts.json: visuals.{theme} palette missing")
            continue
        for token, ev in block.items():
            if not isinstance(ev, dict):
                errs.append(f"brand-facts.json: visuals.{theme}.{token} is not an object")
                continue
            value = ev.get("value")
            if not isinstance(value, str) or not re.match(r"^#[0-9A-Fa-f]{6}$", value):
                errs.append(f"brand-facts.json: visuals.{theme}.{token} value is not a hex colour: {value!r}")
            check_resolution(
                ev.get("path"),
                None,
                [ev.get("quote")],
                f"brand-facts.json visuals.{theme}.{token}",
                errs,
                published_doc=False,
            )
    mark = visuals.get("brand_mark")
    if not isinstance(mark, dict) or not mark:
        errs.append("brand-facts.json: visuals.brand_mark missing")
    else:
        for key, ev in mark.items():
            if not isinstance(ev, dict):
                errs.append(f"brand-facts.json: visuals.brand_mark.{key} is not an object")
                continue
            if not isinstance(ev.get("value"), str) or not ev.get("value").strip():
                errs.append(f"brand-facts.json: visuals.brand_mark.{key} value missing")
            check_resolution(
                ev.get("path"),
                None,
                [ev.get("quote")],
                f"brand-facts.json visuals.brand_mark.{key}",
                errs,
                published_doc=False,
            )
    typography = visuals.get("typography")
    if not isinstance(typography, list) or not typography:
        errs.append("brand-facts.json: visuals.typography missing")
    else:
        for i, entry in enumerate(typography):
            if not isinstance(entry, dict):
                errs.append(f"brand-facts.json: typography {i} is not an object")
                continue
            if not isinstance(entry.get("family"), str) or not entry.get("family").strip():
                errs.append(f"brand-facts.json: typography {i} family missing")
            ev_list = entry.get("evidence")
            if not isinstance(ev_list, list) or not ev_list:
                errs.append(f"brand-facts.json: typography {i} evidence missing")
            else:
                for j, ev in enumerate(ev_list):
                    if not isinstance(ev, dict):
                        errs.append(f"brand-facts.json: typography {i} evidence {j} is not an object")
                        continue
                    check_resolution(
                        ev.get("path"),
                        ev.get("section"),
                        [ev.get("quote")],
                        f"brand-facts.json typography {i} evidence {j}",
                        errs,
                        published_doc=False,
                    )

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
                rule.get("path"),
                rule.get("section"),
                rule.get("quotes"),
                f"brand-facts.json voice rule {rid or i}",
                errs,
                published_doc=True,
            )
    return errs


def validate_pkg_bf(pkg, bf, strategy_md, readme_md):
    """Validate the container, all required elements, claim grounding and brand identity."""
    errs = []
    if not isinstance(pkg, dict):
        return ["strategy-set.json: top-level value is not an object"]
    summary = summary_from_bf(bf)

    for key, expected in (
        ("schema", "merqi/tenant-a-strategy-set/v1"),
        ("version", 1),
        ("status", "prepared-live-pending"),
    ):
        if pkg.get(key) != expected:
            errs.append(f"strategy-set.json: {key} is {pkg.get(key)!r}, expected {expected!r}")
    subject = pkg.get("subject") if isinstance(pkg.get("subject"), dict) else {}
    if subject.get("name") != "conveyor" or subject.get("tenant_role") != "A" or subject.get("tenant_slug") != "nonagentic":
        errs.append("strategy-set.json: subject must name conveyor in tenant A (nonagentic)")
    live_status = pkg.get("live_status") if isinstance(pkg.get("live_status"), dict) else {}
    if live_status.get("authoring") != "live-pending" or live_status.get("person_approval") != "live-pending":
        errs.append("strategy-set.json: live_status.authoring and person_approval must be live-pending")
    if live_status.get("agent_self_approval") != "not claimed" or live_status.get("approval_rows_claimed") is not False:
        errs.append("strategy-set.json: live_status must mark agent self-approval not claimed and approval_rows_claimed false")

    # Claims
    claims = pkg.get("claims")
    claim_ids = []
    claim_by_id = {}
    if not isinstance(claims, list) or len(claims) < 10:
        errs.append("strategy-set.json: claims must be a non-empty evidence-backed claim list (>= 10)")
        claims = []
    for index, claim in enumerate(claims):
        label = f"claim[{index}]"
        if not isinstance(claim, dict):
            errs.append(f"{label}: is not an object")
            continue
        cid = claim.get("id")
        if not isinstance(cid, str) or not re.match(r"^C-\d{2}$", cid):
            errs.append(f"{label}: id must match C-NN")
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
        for key in BAD_NON_NULL_KEYS:
            if claim.get(key) is not None:
                errs.append(f"{cid or label}: {key} must not be claimed (live-pending)")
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

    # Positioning
    positioning = pkg.get("positioning") if isinstance(pkg.get("positioning"), dict) else {}
    for field in ("statement", "market", "category", "value_proposition", "differentiator"):
        if not isinstance(positioning.get(field), str) or not positioning.get(field).strip():
            errs.append(f"positioning.{field}: missing")
    all_refs |= check_refs(positioning.get("derived_from_claims"), "positioning.derived_from_claims")

    # ICP
    icp = pkg.get("icp") if isinstance(pkg.get("icp"), dict) else {}
    if not isinstance(icp.get("label"), str) or not icp.get("label").strip():
        errs.append("icp.label: missing")
    first = icp.get("first_subject") if isinstance(icp.get("first_subject"), dict) else {}
    if first.get("tenant_slug") != "nonagentic" or first.get("subject") != "conveyor":
        errs.append("icp.first_subject: must name conveyor in tenant nonagentic")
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

    # Personas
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
            evidence.get("path"),
            evidence.get("section"),
            evidence.get("quotes"),
            f"{pid or label} evidence",
            errs,
            published_doc=True,
        )

    # Messaging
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
                        ev.get("path"),
                        ev.get("section"),
                        ev.get("quotes"),
                        f"{plid or label} placement_evidence[{j}]",
                        errs,
                        published_doc=True,
                    )
    if isinstance(messaging.get("live_pending"), list) and not messaging.get("live_pending"):
        errs.append("messaging.live_pending: must not be empty if present")
    missing_personas = set(persona_ids) - placed_personas
    if missing_personas:
        errs.append(f"messaging.placements: personas without a placement: {sorted(missing_personas)}")

    # Brand identity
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
    if visuals.get("palette_light") != summary["light"]:
        errs.append("brand_identity.visuals.palette_light: does not match recorded brand-facts.json light palette")
    if visuals.get("palette_dark") != summary["dark"]:
        errs.append("brand_identity.visuals.palette_dark: does not match recorded brand-facts.json dark palette")
    if visuals.get("brand_mark") != summary["mark"]:
        errs.append("brand_identity.visuals.brand_mark: does not match recorded brand-facts.json brand mark")
    if visuals.get("typography") != summary["typography"]:
        errs.append("brand_identity.visuals.typography: does not match recorded brand-facts.json typography")
    tagline = visuals.get("tagline") if isinstance(visuals.get("tagline"), dict) else {}
    if "live-pending" not in str(tagline.get("status", "")).lower():
        errs.append("brand_identity.visuals.tagline.status: must mark canonical selection live-pending")
    if sorted(set(tagline.get("variants") or [])) != sorted(set(summary["tagline_variants"])):
        errs.append("brand_identity.visuals.tagline.variants: does not match recorded brand-facts.json tagline variants")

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
    if not isinstance(facts_in.get("palette"), list) or {c.lower() for c in facts_in.get("palette") if isinstance(c, str)} != summary["palette_union"]:
        errs.append("brand_identity.brand_facts.palette: must equal the recorded palette colours in brand-facts.json")
    if facts_in.get("typography") != summary["typography"]:
        errs.append("brand_identity.brand_facts.typography: must equal recorded typography families")
    voice_in = facts_in.get("voice") if isinstance(facts_in.get("voice"), dict) else {}
    if voice_in.get("required_terms") != [] or voice_in.get("forbidden_terms") != []:
        errs.append("brand_identity.brand_facts.voice: term lists must stay empty (not invented)")
    provenance = brand.get("brand_facts_provenance") if isinstance(brand.get("brand_facts_provenance"), dict) else {}
    if provenance.get("source") not in ("caller", "analyse.brand"):
        errs.append("brand_identity.brand_facts_provenance.source: must be caller or analyse.brand")
    if not isinstance(provenance.get("note"), str) or not provenance.get("note").strip():
        errs.append("brand_identity.brand_facts_provenance.note: missing")
    if brand.get("approval_status") != "live-pending":
        errs.append("brand_identity.approval_status: must be live-pending")

    # Usage: every claim referenced by the package somewhere
    unused = sorted(claim_id_set - all_refs)
    if unused:
        errs.append(f"strategy-set.json: claims not referenced by any element: {unused}")

    # Markdown rendering parity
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
        for needle in ("MA.1", "MA.2", "merqi_tenant_a_content.sh", "## Grounding rule", "tenant A", "nonagentic"):
            if needle not in readme_md:
                errs.append(f"README.md: missing {needle!r}")
    return errs


def validate_manifest(manifest):
    errs = []
    if not isinstance(manifest, dict):
        return ["manifest.json: top-level value is not an object"]
    for key, expected in (
        ("schema", "merqi/tenant-a-strategy-content-package/v1"),
        ("version", 1),
        ("status", "prepared-live-pending"),
    ):
        if manifest.get(key) != expected:
            errs.append(f"manifest.json: {key} is {manifest.get(key)!r}, expected {expected!r}")
    if manifest.get("subject") != "conveyor":
        errs.append("manifest.json: subject must be 'conveyor'")
    tenant = manifest.get("tenant") if isinstance(manifest.get("tenant"), dict) else {}
    if tenant.get("role") != "A" or tenant.get("slug") != "nonagentic":
        errs.append("manifest.json: tenant must be {role: 'A', slug: 'nonagentic'}")
    if manifest.get("package") != PKG_REL:
        errs.append(f"manifest.json: package must be {PKG_REL!r}")
    files = manifest.get("files")
    seen = set()
    if not isinstance(files, list) or not files:
        errs.append("manifest.json: files list missing")
        return errs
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
        full = PKG / rel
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


def validate_pkg_claims_and_brand(pkg, bf, strategy_md, readme_md):
    return validate_pkg_bf(pkg, bf, strategy_md, readme_md)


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


if TAG == "MA.1":
    errs = []
    readme = (PKG / "README.md").read_text(encoding="utf-8") if (PKG / "README.md").is_file() else None
    strategy_md = (PKG / "strategy.md").read_text(encoding="utf-8") if (PKG / "strategy.md").is_file() else None
    pkg = load_json(PKG / "strategy-set.json", "strategy-set.json", errs)
    bf = load_json(PKG / "brand-facts.json", "brand-facts.json", errs)
    manifest = load_json(PKG / "manifest.json", "manifest.json", errs)
    if readme is None:
        errs.append("README.md: missing file")
    if strategy_md is None:
        errs.append("strategy.md: missing file")
    if pkg is not None and bf is not None:
        errs.extend(validate_brand_facts(bf))
        errs.extend(validate_pkg_bf(pkg, bf, strategy_md or "", readme or ""))
    if manifest is not None:
        errs.extend(validate_manifest(manifest))

    negative_refused = 0
    if pkg is not None and bf is not None:
        fixtures = []
        bad = copy.deepcopy(pkg)
        bad["claims"][0]["source"]["section"] = "No such section in the tree"
        fixtures.append(("missing cited section", bad))
        bad = copy.deepcopy(pkg)
        bad["claims"][0]["source"]["path"] = "docs/NO-SUCH-PUBLISHED-DOC.md"
        fixtures.append(("missing cited path", bad))
        bad = copy.deepcopy(pkg)
        bad["claims"][0]["source"]["evidence_quotes"] = ["a quote that appears nowhere in the cited section"]
        fixtures.append(("missing evidence quote", bad))
        bad = copy.deepcopy(pkg)
        bad["brand_identity"]["brand_facts"]["palette"].append("#000000")
        fixtures.append(("unrecorded brand colour", bad))
        bad = copy.deepcopy(pkg)
        bad["messaging"]["placements"] = []
        fixtures.append(("missing messaging placements", bad))
        bad = copy.deepcopy(pkg)
        bad["brand_identity"]["visuals"]["palette_light"]["--bg"] = "#000000"
        fixtures.append(("brand visual mismatch", bad))
        bad = copy.deepcopy(pkg)
        bad["claims"][0]["approval_status"] = "approved"
        fixtures.append(("claimed claim approval", bad))
        caught = 0
        for name, mutated in fixtures:
            before = len(errs)
            out = []
            expect_refused(name, lambda m=mutated: validate_pkg_claims_and_brand(m, bf, strategy_md or "", readme or ""), out)
            errs.extend(out)
            if out:
                continue
            got = validate_pkg_claims_and_brand(mutated, bf, strategy_md or "", readme or "")
            if not got:
                errs.append(f"negative fixture {name!r} was not refused")
            else:
                caught += 1
        negative_refused = caught

    if errs:
        print("FAIL: MA.1 conveyor tenant-A strategy + brand content package failed grounding checks")
        for err in errs:
            print(f"  - {err}", file=sys.stderr)
        raise SystemExit(1)
    print(
        f"ok: MA.1 conveyor tenant-A package covers positioning, ICP, personas, messaging and brand identity; "
        f"{len(pkg['claims'])} claims resolve to published repository documents and sections; "
        f"brand identity is grounded in recorded facts; {negative_refused} negative fixtures refused"
    )

elif TAG == "MA.2":
    errs = []
    pkg = load_json(PKG / "strategy-set.json", "strategy-set.json", errs)
    ev = load_json(PKG / "evidence.json", "evidence.json", errs)
    evidence_md = (PKG / "evidence.md").read_text(encoding="utf-8") if (PKG / "evidence.md").is_file() else None
    if evidence_md is None:
        errs.append("evidence.md: missing file")

    def validate_evidence(pkg_data, evidence, md_text):
        out = []
        if not isinstance(evidence, dict):
            return ["evidence.json: top-level value is not an object"]
        for key, expected in (
            ("schema", "merqi/tenant-a-strategy-evidence/v1"),
            ("version", 1),
            ("status", "prepared-live-pending"),
            ("package", PKG_REL),
        ):
            if evidence.get(key) != expected:
                out.append(f"evidence.json: {key} is {evidence.get(key)!r}, expected {expected!r}")
        subj = evidence.get("subject") if isinstance(evidence.get("subject"), dict) else {}
        if subj.get("tenant_role") != "A" or subj.get("tenant_slug") != "nonagentic" or subj.get("subject") != "conveyor":
            out.append("evidence.json: subject must be tenant A (nonagentic) / conveyor")

        claim_ids = []
        if isinstance(pkg_data, dict) and isinstance(pkg_data.get("claims"), list):
            claim_ids = [c.get("id") for c in pkg_data["claims"] if isinstance(c, dict) and isinstance(c.get("id"), str)]
        if not claim_ids:
            out.append("strategy-set.json: no claim ids found for approval coverage")

        # Live authoring acts
        acts = evidence.get("live_authoring")
        actions = []
        if not isinstance(acts, list) or not acts:
            out.append("evidence.json: live_authoring acts missing")
            acts = []
        for i, act in enumerate(acts):
            label = f"live_authoring[{i}]"
            if not isinstance(act, dict):
                out.append(f"{label}: is not an object")
                continue
            aid = act.get("id") or label
            action = act.get("action")
            if not isinstance(action, str) or not action.strip():
                out.append(f"{aid}: action missing")
            else:
                actions.append(action)
                if not (action.startswith("documents.") or action.startswith("strategy.")):
                    out.append(f"{aid}: action {action!r} is not documents.* or strategy.*")
            if not isinstance(act.get("scope"), str) or not act.get("scope").strip():
                out.append(f"{aid}: scope missing")
            if act.get("status") != "live-pending":
                out.append(f"{aid}: status must be live-pending, not {act.get('status')!r}")
            if act.get("owner_act") is not True:
                out.append(f"{aid}: owner_act must be true")
            if act.get("claimed_at") is not None:
                out.append(f"{aid}: claimed_at must be null (live-pending)")
        if not any(a.startswith("documents.") for a in actions):
            out.append("evidence.json: live_authoring must mark documents.* authoring")
        if not any(a.startswith("strategy.") for a in actions):
            out.append("evidence.json: live_authoring must mark strategy.* authoring")
        for required_action in (
            "documents.compose",
            "documents.request_publish",
            "documents.publish",
            "strategy.set_create",
            "strategy.claim_add",
            "strategy.brand_identity_set",
            "strategy.claim_use",
        ):
            if required_action not in actions:
                out.append(f"evidence.json: live_authoring does not mark required action {required_action}")

        # Person approvals
        approvals = evidence.get("person_approvals")
        if not isinstance(approvals, dict):
            out.append("evidence.json: person_approvals missing")
            approvals = {}
        requirement = str(approvals.get("requirement", "")).lower()
        for word in ("human", "distinct", "agent"):
            if word not in requirement:
                out.append(f"evidence.json: person_approvals.requirement must state {word!r} rule")
        if approvals.get("approver_kind") != "human" or approvals.get("requester_differs_from_approver") is not True:
            out.append("evidence.json: person_approvals must require a human approver distinct from the requester")
        claim_approvals = approvals.get("claims") if isinstance(approvals.get("claims"), list) else []
        seen = {}
        for i, entry in enumerate(claim_approvals):
            label = f"person_approvals.claims[{i}]"
            if not isinstance(entry, dict):
                out.append(f"{label}: is not an object")
                continue
            cid = entry.get("claim_id")
            if not isinstance(cid, str) or not cid.strip():
                out.append(f"{label}: claim_id missing")
                continue
            if cid in seen:
                out.append(f"{label}: duplicate approval entry for {cid}")
            seen[cid] = entry
            if entry.get("gate") != "strategy.claim.approve":
                out.append(f"{cid}: gate must be strategy.claim.approve")
            if not isinstance(entry.get("target"), str) or "strategy_claim/" not in entry.get("target", ""):
                out.append(f"{cid}: target must name strategy_claim/<claim-id>")
            req = str(entry.get("approver_requirement", "")).lower()
            if "human" not in req or "distinct" not in req:
                out.append(f"{cid}: approver_requirement must be a human principal distinct from requester")
            if entry.get("status") != "live-pending":
                out.append(f"{cid}: approval status must be live-pending, not {entry.get('status')!r}")
            for key in BAD_NON_NULL_KEYS:
                if entry.get(key) is not None:
                    out.append(f"{cid}: {key} must be null (no approval row claimed)")
        if set(seen) != set(claim_ids):
            missing = sorted(set(claim_ids) - set(seen))
            extra = sorted(set(seen) - set(claim_ids))
            if missing:
                out.append(f"evidence.json: claims without a live-pending person approval entry: {missing}")
            if extra:
                out.append(f"evidence.json: approval entries for unknown claims: {extra}")
        identity = approvals.get("brand_identity")
        if not isinstance(identity, dict):
            out.append("evidence.json: person_approvals.brand_identity missing")
        else:
            if identity.get("gate") != "strategy.brand_identity.approve":
                out.append("brand identity approval gate must be strategy.brand_identity.approve")
            if not isinstance(identity.get("target"), str) or "strategy_brand_identity/" not in identity.get("target", ""):
                out.append("brand identity approval target must name strategy_brand_identity/<identity-id>")
            req = str(identity.get("approver_requirement", "")).lower()
            if "human" not in req or "distinct" not in req:
                out.append("brand identity approver_requirement must be a human principal distinct from requester")
            if identity.get("status") != "live-pending":
                out.append(f"brand identity approval status must be live-pending, not {identity.get('status')!r}")
            for key in BAD_NON_NULL_KEYS:
                if identity.get(key) is not None:
                    out.append(f"brand identity approval {key} must be null (no approval row claimed)")

        # No agent self-approval / no live approval status anywhere
        nas = evidence.get("no_agent_self_approval")
        if not isinstance(nas, dict):
            out.append("evidence.json: no_agent_self_approval missing")
        else:
            if nas.get("claimed") is not False:
                out.append("evidence.json: no_agent_self_approval.claimed must be false")
            if nas.get("approver_kind") != "human":
                out.append("evidence.json: no_agent_self_approval.approver_kind must be human")
            if nas.get("requester_differs_from_approver") is not True:
                out.append("evidence.json: no_agent_self_approval must record requester differs from approver")
            if not isinstance(nas.get("statement"), str) or "no agent self-approval is claimed" not in nas.get("statement", "").lower():
                out.append("evidence.json: no_agent_self_approval.statement must state no agent self-approval is claimed")

        not_claimed = evidence.get("not_claimed")
        if not isinstance(not_claimed, list) or not not_claimed:
            out.append("evidence.json: not_claimed list missing")
        else:
            joined = " ".join(str(x).lower() for x in not_claimed)
            for phrase in ("approval row", "agent self-approval", "no live"):
                if phrase not in joined:
                    out.append(f"evidence.json: not_claimed must include {phrase!r}")

        decisions = evidence.get("live_pending_decisions")
        if not isinstance(decisions, list) or not decisions:
            out.append("evidence.json: live_pending_decisions missing")
        else:
            seen_ids = set()
            for i, item in enumerate(decisions):
                if not isinstance(item, dict) or item.get("status") != "live-pending":
                    out.append(f"live_pending_decisions[{i}]: must be live-pending")
                elif item.get("id") in seen_ids:
                    out.append(f"live_pending_decisions[{i}]: duplicate id {item.get('id')}")
                elif isinstance(item.get("id"), str):
                    seen_ids.add(item.get("id"))

        # No approval fields non-null, no approved/done/invoked status, no agent approver,
        # and package claims/identity must all remain live-pending.
        def scan(obj, path):
            if isinstance(obj, dict):
                for k, v in obj.items():
                    if k in BAD_NON_NULL_KEYS and v is not None:
                        out.append(f"{path}.{k}: must not be claimed (value {v!r})")
                    if k in ("status", "approval_status") and isinstance(v, str) and v.strip().lower() in BAD_STATUS_VALUES:
                        out.append(f"{path}.{k}: must not be {v!r} (live-pending only)")
                    if k == "approver_kind" and isinstance(v, str) and "agent" in v.lower():
                        out.append(f"{path}.{k}: agent approver is forbidden")
                    scan(v, f"{path}.{k}")
            elif isinstance(obj, list):
                for i, item in enumerate(obj):
                    scan(item, f"{path}[{i}]")
        scan(evidence, "evidence")
        if isinstance(pkg_data, dict):
            scan(pkg_data, "strategy-set")
            for i, claim in enumerate(pkg_data.get("claims") or []):
                if not isinstance(claim, dict):
                    continue
                if claim.get("approval_status") != "live-pending":
                    out.append(f"strategy-set claim[{i}] {claim.get('id')}: approval_status must be live-pending")
            brand = pkg_data.get("brand_identity") if isinstance(pkg_data.get("brand_identity"), dict) else {}
            if brand.get("approval_status") != "live-pending":
                out.append("strategy-set brand_identity: approval_status must be live-pending")

        # Evidence markdown
        if not isinstance(md_text, str):
            out.append("evidence.md: unreadable")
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
                "nonagentic",
                "conveyor",
            ):
                if needle not in low:
                    out.append(f"evidence.md: missing required phrase {needle!r}")
            for cid in claim_ids:
                if cid not in md_text:
                    out.append(f"evidence.md: does not record claim {cid}")
                row = next(
                    (ln for ln in md_text.splitlines() if ln.strip().startswith(f"| {cid} |")),
                    None,
                )
                if row is None:
                    out.append(f"evidence.md: no approval table row for claim {cid}")
                elif not row.strip().endswith("| live-pending |"):
                    out.append(f"evidence.md: approval row for claim {cid} is not live-pending")
            identity_row = next(
                (ln for ln in md_text.splitlines() if ln.strip().startswith("| Brand identity |")),
                None,
            )
            if identity_row is None:
                out.append("evidence.md: no approval table row for the brand identity")
            elif not identity_row.strip().endswith("| live-pending |"):
                out.append("evidence.md: brand identity approval row is not live-pending")
        return out

    if pkg is not None and ev is not None:
        errs.extend(validate_evidence(pkg, ev, evidence_md or ""))

    negative_refused = 0
    if pkg is not None and ev is not None:
        fixtures = []
        bad = copy.deepcopy(ev)
        bad["person_approvals"]["claims"][0]["status"] = "approved"
        fixtures.append(("approved claim approval", bad, pkg))
        bad = copy.deepcopy(ev)
        bad["person_approvals"]["claims"][0]["approval_id"] = "00000000-0000-0000-0000-000000000000"
        fixtures.append(("approval_id claimed on a claim", bad, pkg))
        bad = copy.deepcopy(ev)
        bad["person_approvals"]["claims"].pop()
        fixtures.append(("missing claim approval entry", bad, pkg))
        bad = copy.deepcopy(ev)
        bad["person_approvals"]["brand_identity"]["status"] = "approved"
        fixtures.append(("approved brand identity", bad, pkg))
        bad = copy.deepcopy(ev)
        bad["live_authoring"][0]["status"] = "done"
        fixtures.append(("authoring act marked done", bad, pkg))
        bad = copy.deepcopy(ev)
        bad["no_agent_self_approval"]["claimed"] = True
        fixtures.append(("agent self-approval claimed", bad, pkg))
        bad_pkg = copy.deepcopy(pkg)
        bad_pkg["claims"][0]["approval_status"] = "approved"
        fixtures.append(("package claim marked approved", ev, bad_pkg))
        caught = 0
        for name, mutated_ev, mutated_pkg in fixtures:
            got = validate_evidence(mutated_pkg, mutated_ev, evidence_md or "")
            if not got:
                errs.append(f"negative fixture {name!r} was not refused")
            else:
                caught += 1
        negative_refused = caught

    if errs:
        print("FAIL: MA.2 live-pending authoring and person-approval evidence checks failed")
        for err in errs:
            print(f"  - {err}", file=sys.stderr)
        raise SystemExit(1)
    print(
        f"ok: MA.2 live tenant-A documents.* / strategy.* authoring and person approval of all "
        f"{len(pkg['claims'])} claims and the brand identity are recorded as live-pending owner acts; "
        f"no approval row or agent self-approval is claimed; {negative_refused} negative fixtures refused"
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
  MA.1 | MA.2) run_check "$scenario" ;;
  "")
    run_check MA.1
    run_check MA.2
    ;;
  *)
    echo "usage: bash scripts/ci/tests/merqi_tenant_a_content.sh MA.1|MA.2" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  exit 1
fi
