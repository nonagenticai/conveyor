#!/usr/bin/env bash
# conveyor#3182 — the PF-1 v5 principles output page successor (AP-01…AP-33), the verify-claims
# re-measurement record and a fresh verifier receipt, offline and prepared-live-pending.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/principles_page_successor.sh PF5PAGE.1
#   bash scripts/ci/tests/principles_page_successor.sh PF5PAGE.2
#   bash scripts/ci/tests/principles_page_successor.sh PF5PAGE.3
# Reads committed files only: no network, no clock, no database, no live writes. The live
# publish (documents.*) and the live verify-claims re-measurement are live-pending; the
# prepared successor is asserted, the v4 page body/id are asserted untouched, and the v4
# receipt history stays green.
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=PF5PAGE.1 the prepared successor principles page under docs/architecture/principles/
#   carries all 33 AP-01…AP-33 entries in the v5 catalogue shape (fields matching
#   docs/architecture/principles/catalogue.v5.json), keeps the v4 page document id and body
#   hash unchanged, and is marked prepared-live-pending with no publish claim.
# @verify=PF5PAGE.2 verify-claims was observed offline (--check and --summary for the documents
#   actions), the stale v4 page and category claims plus the live re-measurement are recorded
#   honestly as live-pending, and the prepared successor carries no retired principle-series
#   claim and no stale v4 page claim.
# @verify=PF5PAGE.3 the prepared fresh verifier receipt names the successor fields (document id
#   and content hash live-pending, successor links to the v4 page and the v5 artefact/snapshot)
#   and the v5 receipt assertions, the v4 receipt test and PU3.7 still pass.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
case "$scenario" in
  PF5PAGE.1 | PF5PAGE.2 | PF5PAGE.3) ;;
  *)
    echo "usage: bash scripts/ci/tests/principles_page_successor.sh PF5PAGE.1|PF5PAGE.2|PF5PAGE.3" >&2
    exit 2
    ;;
esac

exec python3 -I - "$scenario" <<'PY'
import copy
import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path

TAG = sys.argv[1]
ROOT = Path.cwd()
ERRORS: list[str] = []

SNAP = "docs/architecture/principles/catalogue.v5.json"
PAGE = "docs/architecture/principles/successor-page.v5.md"
META = "docs/architecture/principles/successor-page.v5.json"
EVID = "docs/evidence/architecture-links/principles-v5-page-successor.prepared.json"
REISSUE_M = "docs/evidence/architecture-links/principles-v5-reissue.measure.json"
REISSUE_R = "docs/evidence/architecture-links/principles-v5-reissue.md"
V4_EVIDENCE = "docs/evidence/reauthor/2026-12-14/ready-batch-01/publish.json.evidence.md"
V4_REAUTH = "docs/evidence/reauthor/2026-12-14/ready-batch-01/reauth.json"
CLAIMS = "docs/evidence/claims.json"

V4_DOC = "01a2757c-9199-7578-9358-31365340f499"
V4_BODY_SHA = "83fc7282b494333658c7c7d3c0ded1bae26dec68a6b8f32d2322ea2d6c477629"
V5_ID = "01a29265-dc42-7a32-9421-fda93f18518e"
V4_CATALOGUE_ID = "01a26a20-e88e-71d6-87b4-8aaacace8015"
PLATFORM = "01a1d039-0d39-79ce-84b6-1173b94bc67f"
SNAP_SHA = "fa01db2eb8efc0519da27ffe33fe43989f9bb67c1b88aadeaf1b202885bde238"
LINK_ID = "01a29266-239f-7392-a020-3f4e66ee4d76"
IDS = [f"AP-{i:02d}" for i in range(1, 34)]

# Built from pieces so this harness carries no retired principle-series literal itself.
LEGACY_P = re.compile(r"(?<![\w-])" + "P" + r"-?\d{1,2}(?![\w.-])")
LEGACY_DP = re.compile(r"(?<![\w-])" + "DP" + r"-\d{1,2}(?![\w.])")


def error(message: str) -> None:
    ERRORS.append(message)


def read(path: str) -> str:
    return (ROOT / path).read_text(encoding="utf-8")


def jread(path: str):
    try:
        return json.loads(read(path))
    except (OSError, json.JSONDecodeError) as exc:
        error(f"{path}: unreadable JSON ({exc})")
        return None


def sha256_text(text: str) -> str:
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def run(cmd: list[str]):
    proc = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True)
    return proc.returncode, (proc.stdout + proc.stderr).strip()


def extract_v4_body(evidence_text: str):
    """The v4 principles page body as recorded in the #2414 publish evidence."""
    for match in re.finditer(r"== write: documents\.publish ==\n(\{.*?\n\})\n", evidence_text, re.S):
        if V4_DOC not in match.group(1):
            continue
        try:
            record = json.loads(match.group(1))
        except json.JSONDecodeError:
            continue
        if record.get("id") == V4_DOC:
            return record.get("body"), record.get("content_hash")
    return None, None


def v4_body_problems(body_text, pinned_hash: str, reauth_hash: str) -> list[str]:
    problems = []
    if body_text is None:
        problems.append("v4 page body is absent from the #2414 publish evidence")
        return problems
    actual = sha256_text(body_text)
    if actual != V4_BODY_SHA:
        problems.append(f"v4 page body hash {actual} differs from the recorded {V4_BODY_SHA} (v4 body edited)")
    if pinned_hash != V4_BODY_SHA:
        problems.append(f"prepared metadata pins v4 hash {pinned_hash!r}, not {V4_BODY_SHA}")
    if reauth_hash != V4_BODY_SHA:
        problems.append(f"#2414 reauth record names v4 body hash {reauth_hash!r}, not {V4_BODY_SHA}")
    return problems


def entry_sections(body: str) -> dict[str, tuple[str, str]]:
    heads = list(re.finditer(r"^### (AP-\d{2}) — (.+)$", body, re.M))
    sections: dict[str, tuple[str, str]] = {}
    for index, match in enumerate(heads):
        end = heads[index + 1].start() if index + 1 < len(heads) else len(body)
        tail = re.search(r"^## ", body[match.end():], re.M)
        if tail:
            end = min(end, match.end() + tail.start())
        sections[match.group(1)] = (match.group(2).strip(), body[match.end():end])
    return sections


def page_shape_problems(catalog, body: str) -> list[str]:
    problems = []
    for heading in ("## Principles", "## Approval", "## Application"):
        if heading not in body:
            problems.append(f"page body omits the required heading {heading!r}")
    if not body.startswith("# Architecture principles"):
        problems.append("page body does not start with the Architecture principles title")
    sections = entry_sections(body)
    found = list(sections)
    if found != IDS:
        missing = [i for i in IDS if i not in sections]
        extra = [i for i in found if i not in IDS]
        problems.append(f"page body entries are not AP-01…AP-33 in order (missing={missing}, extra={extra})")
    for entry in catalog.get("entries") or []:
        eid = entry["id"]
        if eid not in sections:
            continue
        name, section = sections[eid]
        if name != entry["short_name"]:
            problems.append(f"{eid}: heading short name {name!r} differs from catalogue {entry['short_name']!r}")
        for field in ("uid", "category", "statement", "rationale", "implications", "enforcement"):
            if str(entry.get(field) or "") not in section:
                problems.append(f"{eid}: page body omits the v5 catalogue field {field}")
        for link in entry.get("derivation") or []:
            needle = f"{link['benefit']} ({link['goal']}) — {link['note']}"
            if needle not in section:
                problems.append(f"{eid}: page body omits derivation {needle!r}")
        for item in entry.get("realization") or []:
            needle = f"`{item['evidence']}` — {item['note']}"
            if needle not in section:
                problems.append(f"{eid}: page body omits realization {needle!r}")
    return problems


def live_pending_problems(meta, evidence) -> list[str]:
    problems = []
    if meta.get("status") != "prepared-live-pending" or meta.get("live_pending") is not True:
        problems.append("prepared successor metadata is not marked prepared-live-pending")
    if meta.get("published") is not False:
        problems.append("prepared successor metadata claims published=true without a live publish")
    if meta.get("published_document_id") is not None or meta.get("published_content_hash") is not None:
        problems.append("prepared successor metadata names a live document id/hash without a live publish")
    prep = evidence.get("prepared_successor") or {}
    if prep.get("status") != "prepared-live-pending" or prep.get("published") is not False:
        problems.append("prepared evidence is not marked prepared-live-pending / unpublished")
    if prep.get("published_document_id") is not None or prep.get("published_content_hash") is not None:
        problems.append("prepared evidence names a published successor id/hash without a live publish")
    linkage = evidence.get("successor_linkage") or {}
    if linkage.get("new_document_id") is not None or linkage.get("content_hash") is not None:
        problems.append("successor linkage names a live successor id/hash without a live publish")
    receipt = evidence.get("receipt") or {}
    if receipt.get("status") != "live-pending" or receipt.get("live_pending") is not True:
        problems.append("fresh verifier receipt is not marked live-pending")
    fresh = receipt.get("fresh_verifier") or {}
    if fresh.get("status") != "live-pending" or fresh.get("verdict") is not None:
        problems.append("fresh verifier claims a verdict without a recorded live read-back")
    doc = receipt.get("successor_document") or {}
    if doc.get("document_id") is not None or doc.get("content_hash") is not None:
        problems.append("receipt names a live successor document id/hash without a live publish")
    for step in evidence.get("live_sequence") or []:
        if step.get("status") != "live-pending":
            problems.append(f"live sequence step {step.get('step')} is not live-pending")
    return problems


def stale_v4_claim_problems(body: str, meta, evidence) -> list[str]:
    problems = []
    for label, regex in (("legacy P-id", LEGACY_P), ("legacy data-principle id", LEGACY_DP)):
        hits = regex.findall(body)
        if hits:
            problems.append(f"prepared page body carries a retired {label}: {sorted(set(hits))[:5]}")
    if meta.get("published_document_id") == V4_DOC:
        problems.append("prepared successor claims the v4 page document id as its published successor")
    if (meta.get("successor") or {}).get("new_document_id") == V4_DOC:
        problems.append("prepared successor names the v4 page as the new document")
    prep = evidence.get("prepared_successor") or {}
    if prep.get("published_document_id") == V4_DOC:
        problems.append("prepared evidence claims the v4 page document id as its published successor")
    linkage = evidence.get("successor_linkage") or {}
    if linkage.get("new_document_id") == V4_DOC:
        problems.append("successor linkage names the v4 page as the new document")
    receipt = evidence.get("receipt") or {}
    if (receipt.get("successor_document") or {}).get("document_id") == V4_DOC:
        problems.append("fresh verifier receipt names the v4 page as the successor document")
    if (receipt.get("verify_claims_receipt") or {}).get("page_claim_id") == "output:" + V4_DOC:
        problems.append("receipt claims the retired v4 page output claim was re-measured as the successor")
    return problems


def validate_successor(catalog, body, meta, evidence, v4_body_text, v4_pinned, v4_reauth_hash) -> list[str]:
    problems = []
    problems += page_shape_problems(catalog, body)
    actual_sha = sha256_text(body)
    actual_bytes = len(body.encode("utf-8"))
    prep = evidence.get("prepared_successor") or {}
    if meta.get("schema") != "architecture-principles-page-successor/v1":
        problems.append("successor metadata schema is not architecture-principles-page-successor/v1")
    for label, value in (
        ("metadata", meta.get("body_sha256")),
        ("prepared evidence", prep.get("body_sha256")),
        ("receipt", (evidence.get("receipt") or {}).get("successor_document", {}).get("prepared_body_sha256")),
    ):
        if value != actual_sha:
            problems.append(f"{label} body_sha256 {value!r} differs from the successor page body {actual_sha}")
    if meta.get("body_bytes") != actual_bytes or prep.get("body_bytes") != actual_bytes:
        problems.append("successor metadata/evidence body_bytes differs from the successor page body")
    if meta.get("body_file") != PAGE or meta.get("title") != "Architecture principles" \
            or meta.get("category") != "architecture-principles":
        problems.append("successor metadata body_file/title/category is not the architecture-principles page")
    if meta.get("required_headings") != ["Principles", "Approval", "Application"]:
        problems.append("successor metadata required_headings is not Principles/Approval/Application")
    cat = meta.get("catalogue") or {}
    if cat.get("artifact_id") != V5_ID or cat.get("snapshot_sha256") != SNAP_SHA \
            or cat.get("entries") != IDS or cat.get("entry_count") != 33:
        problems.append("successor metadata catalogue block does not name PF-1 v5 AP-01…AP-33 and its snapshot hash")
    v5 = evidence.get("v5_artefact") or {}
    if v5.get("id") != V5_ID or v5.get("snapshot_sha256") != SNAP_SHA or v5.get("project_id") != PLATFORM \
            or v5.get("entries") != 33:
        problems.append("prepared evidence v5_artefact block differs from the approved v5 catalogue")
    source = meta.get("source_document") or {}
    if source.get("document_id") != V4_DOC or source.get("content_hash") != V4_BODY_SHA \
            or source.get("body_untouched") is not True:
        problems.append("successor metadata does not pin the unchanged v4 page document id and body hash")
    successor = meta.get("successor") or {}
    reauthor = successor.get("meta_reauthor_of") or {}
    if successor.get("source_document_id") != V4_DOC or reauthor.get("document_id") != V4_DOC \
            or reauthor.get("sha256") != actual_sha or reauthor.get("category") != "architecture-principles":
        problems.append("successor linkage does not name the v4 page source and the reauthor_of metadata")
    hist = evidence.get("v4_history") or {}
    if hist.get("document_id") != V4_DOC or hist.get("content_hash") != V4_BODY_SHA \
            or hist.get("body_untouched") is not True:
        problems.append("prepared evidence v4_history does not record the unchanged v4 page")
    problems += v4_body_problems(v4_body_text, v4_pinned, v4_reauth_hash)
    problems += live_pending_problems(meta, evidence)
    return problems


def verify_claims_problems(evidence, body, meta, ledger) -> list[str]:
    problems = []
    vc = evidence.get("verify_claims") or {}
    if vc.get("status") != "offline-checked-live-pending" or vc.get("live_pending") is not True:
        problems.append("verify_claims block is not marked offline-checked-live-pending")
    checks = vc.get("offline_checks") or []
    names = [c.get("command", "") for c in checks]
    if not any("verify-claims.py --check" in c.get("command", "") and c.get("exit") == 0 for c in checks):
        problems.append("offline verify-claims --check measurement is not recorded with exit 0")
    if not any("--summary" in n and "--domain documents" in n for n in names):
        problems.append("offline verify-claims documents-action summary is not recorded")
    requires = " ".join(vc.get("requires_live_environment") or [])
    for token in ("documents.publish", "--outputs --live", "--actions --live"):
        if token not in requires:
            problems.append(f"verify_claims.requires_live_environment does not name {token!r}")
    page_claims = vc.get("page_and_action_claims") or {}
    page = page_claims.get("page_output_claim") or {}
    # U3.3 (2026-12-25): page existence proves the page, not the claim — the measured row is
    # UNPROVEN until a behavioural proof (scenario run, live probe, command receipt, CI merge
    # SHA) is recorded.
    if page.get("id") != "output:" + V4_DOC or page.get("verdict") != "UNPROVEN":
        problems.append("page_output_claim does not record the v4 page output claim measured from the ledger")
    if "page existence proves the page" not in str(page.get("reason") or ""):
        problems.append("page_output_claim reason does not name the page-existence proof rule")
    category = page_claims.get("category_claim") or {}
    if category.get("id") != "output-category:architecture-principles" \
            or category.get("verdict") != "UNPROVEN" or category.get("sample") != 2:
        problems.append("category_claim does not record the architecture-principles category claim")
    acts = page_claims.get("documents_actions") or {}
    if acts.get("count") != 17 or acts.get("proven") != 16 or len(acts.get("unproven") or []) != 1:
        problems.append("documents_actions does not record 17 action claims (16 PROVEN, 1 UNPROVEN)")
    # Re-measure offline instead of trusting the recorded literal: run verify-claims --summary for
    # the documents action family and compare its verdict counts with the recorded evidence.
    rc, out = run(["python3", "-I", "scripts/verify-claims.py", "--summary", "--domain", "documents"])
    if rc != 0:
        problems.append(f"offline verify-claims --summary --domain documents exited {rc}")
    else:
        action_row = None
        for line in out.splitlines():
            parts = line.split()
            if len(parts) >= 6 and parts[0] == "action":
                action_row = parts[1:6]
                break
        if action_row is None:
            problems.append("verify-claims --summary --domain documents printed no action verdict row")
        else:
            try:
                proven, honest_empty, unproven, false_n, missing_n = (int(x) for x in action_row)
            except ValueError:
                problems.append(f"verify-claims action row is not numeric: {action_row!r}")
            else:
                total = proven + honest_empty + unproven + false_n + missing_n
                if (total != acts.get("count") or proven != acts.get("proven")
                        or unproven != len(acts.get("unproven") or [])):
                    problems.append(
                        "verify-claims documents action summary drifted from the recorded "
                        f"evidence (live: {total} total / {proven} PROVEN / {unproven} UNPROVEN)"
                    )
    stale = vc.get("stale_claims_found") or []
    stale_ids = {row.get("id") for row in stale}
    if "output:" + V4_DOC not in stale_ids or "output-category:architecture-principles" not in stale_ids:
        problems.append("stale_claims_found does not name the v4 page claim and the category claim")
    if vc.get("stale_v4_series_claim_in_page") is not False:
        problems.append("verify_claims block does not record the retired series absent from the page")
    receipt_vc = (evidence.get("receipt") or {}).get("verify_claims_receipt") or {}
    if receipt_vc.get("status") != "live-pending" or receipt_vc.get("page_claim_id") is not None \
            or receipt_vc.get("page_claim_verdict") is not None:
        problems.append("verify_claims receipt is not live-pending with null live fields")
    step7 = [s for s in evidence.get("live_sequence") or [] if s.get("action") == "verify-claims"]
    if len(step7) != 1 or step7[0].get("status") != "live-pending":
        problems.append("live_sequence does not record the verify-claims re-measure as live-pending")
    problems += stale_v4_claim_problems(body, meta, evidence)
    # The ledger itself is read-only here; the v4 page claim is UNPROVEN on page existence
    # (U3.3) and remains recorded until the live re-measure.
    rows = {row.get("id"): row for row in (ledger or {}).get("rows") or []}
    page_row = rows.get("output:" + V4_DOC)
    if page_row is None or page_row.get("verdict") != "UNPROVEN":
        problems.append("claims ledger has no UNPROVEN output row for the v4 page document")
    elif "page existence proves the page" not in str(page_row.get("reason") or ""):
        problems.append("claims ledger v4 page output row does not name the page-existence rule")
    else:
        evidence_block = page_row.get("evidence") or {}
        if page.get("evidence_recorded_at") != evidence_block.get("recorded_at"):
            problems.append("page_output_claim recorded_at does not match the claims ledger row")
        if page.get("evidence_sha256") != evidence_block.get("sha256"):
            problems.append("page_output_claim sha256 does not match the claims ledger row")
    if not len((ledger or {}).get("rows") or []):
        problems.append("claims ledger is empty")
    # The category claim's recorded sample must match the ledger's category observation detail.
    cat_row = rows.get("output-category:architecture-principles")
    cat_block = (cat_row or {}).get("evidence") or {}
    cat_detail = cat_block.get("detail") or {}
    if cat_row is None or cat_row.get("verdict") != "UNPROVEN":
        problems.append("claims ledger has no UNPROVEN category claim for architecture-principles")
    elif cat_detail.get("sample") != category.get("sample"):
        problems.append("category_claim sample does not match the claims ledger detail")
    return problems


def receipt_problems(evidence) -> list[str]:
    problems = []
    receipt = evidence.get("receipt")
    if not isinstance(receipt, dict):
        return ["prepared evidence has no fresh verifier receipt block"]
    if receipt.get("schema") != "architecture-principles-page-successor-verifier-receipt/v1":
        problems.append("receipt schema is not architecture-principles-page-successor-verifier-receipt/v1")
    if receipt.get("issue") != 3182:
        problems.append("receipt issue is not 3182")
    if receipt.get("status") != "live-pending" or receipt.get("live_pending") is not True:
        problems.append("receipt status is not live-pending")
    required_paths = [
        ("fresh_verifier", ("status", "verdict", "verifier", "verified_at")),
        ("successor_document", ("document_id", "content_hash", "title", "category",
                                "prepared_body_sha256", "prepared_body_file", "version", "published_at")),
        ("successor_links", ("source_document_id", "source_body_sha256", "relation",
                             "meta_reauthor_of_document_id", "principle_artefact_id",
                             "principle_snapshot_sha256", "derivation_link_id",
                             "v4_catalogue_superseded_by")),
        ("verify_claims_receipt", ("status", "page_claim_id", "page_claim_verdict")),
        ("v4_history_unchanged", ("document_id", "content_hash", "receipt_test")),
    ]
    for block, keys in required_paths:
        value = receipt.get(block)
        if not isinstance(value, dict):
            problems.append(f"receipt omits the {block} block")
            continue
        for key in keys:
            if key not in value:
                problems.append(f"receipt {block} omits successor field {key!r}")
    fresh = receipt.get("fresh_verifier") or {}
    if fresh.get("status") != "live-pending" or fresh.get("verdict") is not None:
        problems.append("fresh_verifier receipt claims a verdict instead of live-pending")
    doc = receipt.get("successor_document") or {}
    if doc.get("document_id") is not None or doc.get("content_hash") is not None:
        problems.append("receipt names a live successor document id/content hash without a live publish")
    if doc.get("prepared_body_sha256") != sha256_text(read(PAGE)):
        problems.append("receipt prepared_body_sha256 differs from the prepared successor page")
    links = receipt.get("successor_links") or {}
    if links.get("source_document_id") != V4_DOC or links.get("source_body_sha256") != V4_BODY_SHA \
            or links.get("meta_reauthor_of_document_id") != V4_DOC:
        problems.append("receipt successor_links do not name the v4 page source document")
    if links.get("principle_artefact_id") != V5_ID or links.get("principle_snapshot_sha256") != SNAP_SHA \
            or links.get("derivation_link_id") != LINK_ID or links.get("v4_catalogue_superseded_by") != V5_ID:
        problems.append("receipt successor_links do not name the v5 artefact, snapshot or derivation link")
    vc = receipt.get("verify_claims_receipt") or {}
    if vc.get("status") != "live-pending" or vc.get("page_claim_id") is not None \
            or vc.get("page_claim_verdict") is not None:
        problems.append("receipt verify_claims_receipt is not live-pending")
    hist = receipt.get("v4_history_unchanged") or {}
    if hist.get("document_id") != V4_DOC or hist.get("content_hash") != V4_BODY_SHA:
        problems.append("receipt v4_history_unchanged does not pin the v4 page id and body hash")
    return problems


catalog = jread(SNAP)
page_body = read(PAGE) if (ROOT / PAGE).is_file() else ""
meta = jread(META)
evidence = jread(EVID)
evidence_text = read(V4_EVIDENCE) if (ROOT / V4_EVIDENCE).is_file() else ""
v4_body_text, v4_pinned = extract_v4_body(evidence_text)
reauth = jread(V4_REAUTH)
v4_reauth_hash = None
if isinstance(reauth, dict):
    hits = [item for item in reauth.get("items") or [] if item.get("document_id") == V4_DOC]
    if hits:
        v4_reauth_hash = hits[0].get("body_sha256")
ledger = jread(CLAIMS)

if not isinstance(catalog, dict):
    catalog = {}
if not isinstance(meta, dict):
    meta = {}
if not isinstance(evidence, dict):
    evidence = {}
if not isinstance(ledger, dict):
    ledger = {}

if TAG == "PF5PAGE.1":
    for msg in validate_successor(catalog, page_body, meta, evidence, v4_body_text, v4_pinned, v4_reauth_hash):
        error(msg)
    # Negative fixture: a missing AP entry in the page body must be refused.
    lines = page_body.splitlines(keepends=True)
    dropped = []
    skip = False
    for line in lines:
        if line.startswith("### AP-17 — "):
            skip = True
        elif skip and (line.startswith("### ") or line.startswith("## ")):
            skip = False
        if not skip:
            dropped.append(line)
    bad_page = "".join(dropped)
    if not page_shape_problems(catalog, bad_page):
        error("negative fixture: page_shape_problems accepted a page missing AP-17")
    # Negative fixture: an edited v4 page body (hash drift) must be refused.
    edited = (v4_body_text or "").replace("retrospective", "edited", 1)
    if v4_body_text is not None and not v4_body_problems(edited, v4_pinned, v4_reauth_hash):
        error("negative fixture: v4_body_problems accepted an edited v4 page body")
    if v4_body_text is not None:
        mutated_meta = copy.deepcopy(meta)
        mutated_meta["source_document"]["content_hash"] = "0" * 64
        if not validate_successor(catalog, page_body, mutated_meta, evidence,
                                  v4_body_text, v4_pinned, v4_reauth_hash):
            error("negative fixture: validate_successor accepted a changed v4 page body hash")
    # Negative fixture: claiming a publish without a recorded live receipt must be refused.
    claimed = copy.deepcopy(meta)
    claimed["published"] = True
    claimed["published_document_id"] = "01a2ffff-0000-7000-8000-000000000000"
    claimed["published_content_hash"] = "f" * 64
    if not live_pending_problems(claimed, evidence):
        error("negative fixture: live_pending_problems accepted a publish claim without live evidence")
    if not ERRORS:
        print("ok: PF5PAGE.1 the prepared principles page successor carries all 33 AP-01…AP-33 "
              "v5 entries, the v4 page body/id are untouched, and publish is live-pending")

elif TAG == "PF5PAGE.2":
    for msg in verify_claims_problems(evidence, page_body, meta, ledger):
        error(msg)
    rc, out = run([sys.executable, "-I", "scripts/verify-claims.py", "--check"])
    if rc != 0:
        error(f"verify-claims --check failed offline (exit {rc}): {out[:400]}")
    # Negative fixture: a stale v4 page claim in the prepared successor must be refused.
    bad_meta = copy.deepcopy(meta)
    bad_meta["published_document_id"] = V4_DOC
    if not stale_v4_claim_problems(page_body, bad_meta, evidence):
        error("negative fixture: stale_v4_claim_problems accepted the v4 page as the successor document")
    bad_body = page_body + "\nRetired citation: SPEC " + "P" + "4" + " is the old dual-control id.\n"
    if not stale_v4_claim_problems(bad_body, meta, evidence):
        error("negative fixture: stale_v4_claim_problems accepted a retired principle-series citation")
    if not ERRORS:
        print("ok: PF5PAGE.2 verify-claims offline check and documents-action summary are recorded, "
              "the stale v4 page/category claims and live re-measure are live-pending, no retired "
              "principle-series claim remains in the successor page")

elif TAG == "PF5PAGE.3":
    for msg in receipt_problems(evidence):
        error(msg)
    # Negative fixture: a receipt missing successor fields must be refused.
    bad_evidence = copy.deepcopy(evidence)
    receipt = bad_evidence.get("receipt") or {}
    (receipt.get("successor_document") or {}).pop("content_hash", None)
    (receipt.get("successor_links") or {}).pop("principle_artefact_id", None)
    (receipt.get("successor_links") or {}).pop("derivation_link_id", None)
    missing = receipt_problems(bad_evidence)
    for field in ("content_hash", "principle_artefact_id", "derivation_link_id"):
        if not any(field in msg for msg in missing):
            error(f"negative fixture: receipt_problems did not report the missing {field} field")
    # The v5 re-issue measurement keeps the approved facts (v4 history untouched, live successor still pending).
    measure = jread(REISSUE_M)
    if isinstance(measure, dict):
        v5 = measure.get("v5") or {}
        v4 = measure.get("v4") or {}
        if v5.get("id") != V5_ID or v5.get("status") != "approved" or v5.get("entries") != 33:
            error(f"{REISSUE_M}: approved v5 facts changed")
        if v5.get("document_id") != V4_DOC:
            error(f"{REISSUE_M}: existing recorded page document id is no longer {V4_DOC}")
        if v4.get("id") != V4_CATALOGUE_ID or v4.get("status") != "superseded" or v4.get("superseded_by_id") != V5_ID:
            error(f"{REISSUE_M}: v4 supersession facts changed")
    receipt_text = read(REISSUE_R) if (ROOT / REISSUE_R).is_file() else ""
    for token in (V5_ID, V4_DOC, "AP-01", "AP-33", "TRUE"):
        if token not in receipt_text:
            error(f"{REISSUE_R}: receipt no longer names {token}")
    rc, out = run(["bash", "scripts/ci/tests/architecture_reissue_evidence.sh"])
    if rc != 0:
        error(f"architecture_reissue_evidence.sh failed (exit {rc}): {out[-500:]}")
    rc, out = run(["bash", "scripts/ci/tests/arch_principles_derivation.sh", "PU3.7"])
    if rc != 0:
        error(f"PU3.7 failed (exit {rc}): {out[-500:]}")
    if not ERRORS:
        print("ok: PF5PAGE.3 the prepared fresh verifier receipt carries the successor fields "
              "(document id/hash live-pending) and successor links, and the v5/v4 receipt assertions "
              "and PU3.7 still pass")

if ERRORS:
    for message in ERRORS:
        print(f"FAIL: {message}")
    print("principles_page_successor: FAIL", file=sys.stderr)
    sys.exit(1)
PY
