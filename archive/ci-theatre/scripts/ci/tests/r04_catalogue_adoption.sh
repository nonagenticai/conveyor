#!/usr/bin/env bash
# conveyor#3298 — R-04 (owner decision 2026-12-19): adopt the full capability catalogue,
# the 7 L1 default capability domains and the one-definition/two-usages rule, adoption date
# 2026-12-19. The 2026-12-27 owner decisions (#4163) moved the live capability model to 24
# defined / 24 active (C-11 opened with M3 on 2026-12-27 per DEC-M3-DEFERRAL; C-23 Research
# per OD-34; C-24 HR staffing per OD-36): capability-model.md §2 and the A2 trace matrix
# carry C-01…C-24 active. The signed 2026-12-19 decision record and TRACEABILITY keep the
# R-04/R-11 wording (22 defined, 21 active, C-11 DEFERRED until M3) as the record of that
# date; the committed code catalogue (capability_catalogue.rs CATALOGUE and
# model/tools.rs ACTIVE_CAPABILITY_KEYS) carries the post-#4163 24-active set (C-01…C-24).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/r04_catalogue_adoption.sh R04.1
#   bash scripts/ci/tests/r04_catalogue_adoption.sh R04.2
# Reads committed files only: no network, no clock, no database, no cargo compile, no live row.
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=R04.1 the committed 2026-12-19 decision record and TRACEABILITY (b) carry the
#                 R-04/R-11 record (22 defined C-01…C-22, 21 active ids C-01…C-10 and
#                 C-12…C-22, C-11 DEFERRED until M3), the 7 L1 default domains, the
#                 one-definition/two-usages rule and adoption date 2026-12-19; the
#                 capability-model.md projection and the code catalogue carry the post-#4163
#                 24-capability model (24 defined / 24 active C-01…C-24, C-11 opened with M3 on
#                 2026-12-27, C-23 Research and C-24 HR staffing) and agree with the A2 trace
#                 matrix on the 24 labels and domains; the 24 active code entries agree with
#                 capability-model §2 and TRACEABILITY (b) on stages, direct goals and AP
#                 principles (0 mismatches; C-23/C-24 goals from the A2 trace matrix objectives).
# @verify=R04.2 the evidence pack (README.md + evidence.json) is present and valid against
#                 committed sources (24 defined / 24 active capabilities, C-11 active, C-23/C-24
#                 included), records each acceptance bullet with status and line citations, and
#                 the checker is fail-closed: tampered copies where C-11 is DEFERRED in the
#                 model, active in the decision/TRACEABILITY, C-11 missing from the code
#                 catalogue or the active keys, the adoption date is changed, the evidence
#                 citations/status are tampered, or the @verify tags are removed each fail.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
case "$scenario" in
  R04.1 | R04.2) ;;
  *)
    echo "usage: bash scripts/ci/tests/r04_catalogue_adoption.sh R04.1|R04.2" >&2
    exit 2
    ;;
esac

python3 -I - "$scenario" <<'PY'
import copy
import json
import re
import sys
from pathlib import Path

SCENARIO = sys.argv[1]
ROOT = Path.cwd()

ACTIVE_IDS = [f"C-{n:02d}" for n in range(1, 11)] + [f"C-{n:02d}" for n in range(12, 23)]
ALL_IDS = [f"C-{n:02d}" for n in range(1, 23)]
MODEL_IDS = [f"C-{n:02d}" for n in range(1, 25)]
SEVEN = [
    "strategy_architecture",
    "programme_benefits",
    "organisation_governance",
    "delivery_operations",
    "market_content",
    "measurement_data",
    "platform_tools",
]
SEVEN_LABELS = {
    "strategy_architecture": "Strategy & architecture",
    "programme_benefits": "Programme & benefits",
    "organisation_governance": "Organisation & governance",
    "delivery_operations": "Delivery & operations",
    "market_content": "Market & content",
    "measurement_data": "Measurement & data",
    "platform_tools": "Platform & tools",
}

PATHS = {
    "decision": "docs/conveyor-strategy-architecture-2026-12-19/00-decisions/02-capability-catalogue-decision.md",
    "register": "docs/conveyor-strategy-architecture-2026-12-19/DECISION-REGISTER.md",
    "trace": "docs/conveyor-strategy-architecture-2026-12-19/TRACEABILITY.md",
    "model": "docs/plans/architecture/capability-model.md",
    "test": "crates/actions/tests/capability_catalogue.rs",
    "tools": "crates/actions/src/model/tools.rs",
    "domains_rs": "crates/store/src/capability_domain.rs",
    "portfolio_rs": "crates/store/src/capability_portfolio.rs",
    "documents_rs": "crates/actions/src/model/documents.rs",
    "mig_0268": "migrations/0288_capability_domain_vocabulary.sql",
    "mig_0274": "migrations/0284_drop_business_capability.sql",
    "seed_cap": "seed/capability.json",
    "future_state": "docs/plans/architecture/future-state.md",
    "a2": "docs/plans/architecture/a2-trace-matrix.json",
    "evidence_json": "docs/evidence/architecture-preliminary/r04-capability-catalogue-adoption/evidence.json",
    "readme": "docs/evidence/architecture-preliminary/r04-capability-catalogue-adoption/README.md",
}
ABSENT = {"seed_catalogue": "seed/capability-catalogue.json"}


def load_sources():
    texts = {}
    for key, rel in PATHS.items():
        if key in ("evidence_json", "readme"):
            continue
        p = ROOT / rel
        if not p.is_file():
            texts[key] = ""
        else:
            texts[key] = p.read_text(encoding="utf-8", errors="ignore")
    return texts


def expand_codes(chunk):
    out = set()
    for m in re.finditer(r"(C-\d{2})\s*…\s*(C-\d{2})", chunk):
        a, b = int(m.group(1)[2:]), int(m.group(2)[2:])
        out.update(f"C-{n:02d}" for n in range(a, b + 1))
    for m in re.finditer(r"\bC-(\d{2})\b", chunk):
        out.add(f"C-{int(m.group(1)):02d}")
    return out


def decision_labels(decision):
    if "### 3a." not in decision or "### 3b." not in decision:
        return {}
    sec = decision.split("### 3a.", 1)[1].split("### 3b.", 1)[0]
    labels = {}
    for line in sec.splitlines():
        m = re.match(r"\|\s*\*\*(C-\d{2})\*\*\s*\|\s*\*\*(.+?)\*\*", line)
        if m:
            labels[m.group(1)] = m.group(2).strip()
    return labels


def decision_rows(decision):
    if "### 3a." not in decision or "### 3b." not in decision:
        return {}
    sec = decision.split("### 3a.", 1)[1].split("### 3b.", 1)[0]
    rows = {}
    for line in sec.splitlines():
        m = re.match(r"\|\s*\*\*(C-\d{2})\*\*\s*\|", line)
        if m:
            rows[m.group(1)] = line
    return rows


def decision_domains(decision):
    if "**L1 → L2 map.**" not in decision:
        return {}
    text = decision.split("**L1 → L2 map.**", 1)[1].split("### 3a.", 1)[0]
    parts = re.split(r"`([a-z_]+)`:", text)
    mapping = {}
    for i in range(1, len(parts) - 1, 2):
        name = parts[i]
        body = parts[i + 1].split(".", 1)[0]
        if name in SEVEN:
            for code in expand_codes(body):
                mapping[code] = name
    return mapping


def trace_rows(trace):
    if "## (b)" not in trace or "## (c)" not in trace:
        return {}
    sec = trace.split("## (b)", 1)[1].split("## (c)", 1)[0]
    rows = {}
    for line in sec.splitlines():
        if not line.startswith("|"):
            continue
        cells = [c.strip() for c in re.split(r"(?<!\\)\|", line.strip().strip("|"))]
        if len(cells) >= 6 and re.fullmatch(r"C-\d{2}", cells[0]):
            rows[cells[0]] = {
                "domain_cell": cells[1],
                "vs": cells[2],
                "motivation": cells[3],
                "ap": cells[4],
                "consumer": cells[5],
            }
    return rows


def trace_stages(vs):
    out = set()
    for m in re.finditer(r"ST-(\d{2})\s*[–-]\s*ST-(\d{2})", vs):
        a, b = int(m.group(1)), int(m.group(2))
        out.update(f"ST-{n:02d}" for n in range(a, b + 1))
    for m in re.finditer(r"\bST-(\d{2})\b", vs):
        out.add(f"ST-{int(m.group(1)):02d}")
    return sorted(out)


def trace_goals(motivation):
    head = motivation.split(";", 1)[0]
    return sorted(set(re.findall(r"\bGO-\d{2}\b", head)))


def code_catalogue(test):
    m = re.search(r"const CATALOGUE: \[CatalogueDefinition; (\d+)\] = \[(.*?)\n\];", test, re.S)
    if not m:
        return None, {}
    declared = int(m.group(1))
    block = m.group(2)
    entries = re.findall(r"CatalogueDefinition \{(.*?)\n    \}", block, re.S)
    parsed = {}
    for e in entries:
        def field(name):
            fm = re.search(r"\b" + name + r":\s*\"([^\"]*)\"", e)
            return fm.group(1) if fm else None

        def arr(name):
            am = re.search(r"\b" + name + r":\s*&\[(.*?)\]", e, re.S)
            return re.findall(r"\"([^\"]*)\"", am.group(1)) if am else []

        code = field("code")
        if code:
            parsed[code] = {
                "domain": field("domain"),
                "label": field("label"),
                "stages": arr("stages"),
                "goals": arr("goals"),
                "principles": arr("principles"),
            }
    return declared, parsed


def normalise_model_label(value):
    value = value.strip()
    value = re.sub(r"\s*—\s*\*\*DEFERRED\*\*.*$", "", value)
    value = value.replace("*(NEW)*", "").replace("**", "")
    return value.strip()


def model_rows(model):
    if "## 2. Capability catalogue" not in model or "## 3." not in model:
        return {}, ""
    sec = model.split("## 2. Capability catalogue", 1)[1].split("## 3.", 1)[0]
    rows = {}
    for line in sec.splitlines():
        m = re.match(r"\|\s*\*\*(C-\d{2})\*\*\s*\|\s*([^|]+?)\s*\|", line)
        if m:
            rows[m.group(1)] = normalise_model_label(m.group(2))
    return rows, sec


def model_domains(model):
    if "## 2. Capability catalogue" not in model or "## 3." not in model:
        return {}
    sec = model.split("## 2. Capability catalogue", 1)[1].split("## 3.", 1)[0]
    if "L1 default capability domains" not in sec:
        return {}
    text = sec.split("L1 default capability domains", 1)[1]
    mapping = {}
    for m in re.finditer(r"`([a-z_]+)`\s*\(([^)]*)\)", text):
        name, body = m.group(1), m.group(2)
        if name in SEVEN:
            for code in expand_codes(body):
                mapping[code] = name
    return mapping


def a2_capabilities(text):
    try:
        data = json.loads(text)
    except (json.JSONDecodeError, TypeError):
        return {}
    caps = data.get("capabilities") if isinstance(data, dict) else None
    if not isinstance(caps, dict):
        return {}
    out = {}
    for code, row in caps.items():
        if isinstance(row, dict):
            out[code] = {
                "name": row.get("name"),
                "domain": row.get("domain"),
                "state": row.get("state"),
                "objectives": sorted(str(o) for o in (row.get("objectives") or [])),
            }
    return out


def catalogue_errors(texts):
    """Validate the committed catalogue sources; returns a list of error strings."""
    errs = []

    def add(message):
        errs.append(message)

    decision = texts.get("decision", "")
    register = texts.get("register", "")
    trace = texts.get("trace", "")
    model = texts.get("model", "")
    test = texts.get("test", "")
    tools = texts.get("tools", "")
    domains_rs = texts.get("domains_rs", "")
    portfolio_rs = texts.get("portfolio_rs", "")
    documents_rs = texts.get("documents_rs", "")
    mig_0268 = texts.get("mig_0268", "")
    mig_0274 = texts.get("mig_0274", "")
    seed_cap = texts.get("seed_cap", "")
    future_state = texts.get("future_state", "")

    for key, rel in PATHS.items():
        if key in ("evidence_json", "readme"):
            continue
        if not texts.get(key):
            add(f"missing or empty source: {rel}")

    # ── decision source ──────────────────────────────────────────────────────────────────
    for needle in (
        "**L2 = 22 capabilities**",
        "**21 are active seeded rows**",
        "`C-01…C-10`, `C-12…C-22`",
        "**C-11 is DEFERRED and not seeded active until M3 opens**",
        "excluded from the 21 active rows and planning reads",
        "**L1 = 7 capability domains**",
    ):
        if needle not in decision:
            add(f"decision source does not state {needle!r}")
    for dom in SEVEN:
        if f"`{dom}`" not in decision:
            add(f"decision source does not name the L1 default domain {dom}")

    if "### 3d." in decision:
        s3d = decision.split("### 3d.", 1)[1].split("## 4.", 1)[0]
    else:
        s3d = ""
        add("decision source lacks §3d")
    for needle in ("one definition (`capability`), two usages", "meta.catalogue_id='business'", "no second table"):
        if needle not in s3d:
            add(f"decision §3d does not state {needle!r}")

    d_labels = decision_labels(decision)
    d_rows = decision_rows(decision)
    d_domains = decision_domains(decision)
    if sorted(d_labels) != ALL_IDS:
        add(f"decision §3a defines {len(d_labels)} labelled capabilities, expected 22 C-01…C-22")
    if len(d_rows) != 22:
        add(f"decision §3a carries {len(d_rows)} capability rows, expected 22")
    for cid in ALL_IDS:
        row = d_rows.get(cid, "")
        if cid == "C-11":
            if "DEFERRED" not in row or "not seeded active" not in row or "M3" not in row:
                add("decision §3a C-11 row is not marked DEFERRED / not seeded active until M3")
        elif "DEFERRED" in row.upper():
            add(f"decision §3a row {cid} is marked DEFERRED; only C-11 may be deferred")
    if sorted(d_domains) != ALL_IDS:
        add(f"decision L1→L2 map carries {len(d_domains)} capability ids, expected 22")
    if set(d_domains.values()) != set(SEVEN):
        add("decision L1→L2 map does not cover exactly the seven L1 default domains")

    # ── TRACEABILITY (b) ─────────────────────────────────────────────────────────────────
    t_rows = trace_rows(trace)
    if sorted(t_rows) != ALL_IDS:
        add(f"TRACEABILITY (b) carries {len(t_rows)} capability rows, expected 22")
    if "`C-11` is DEFERRED and not seeded active" not in trace:
        add("TRACEABILITY (b) does not state C-11 is DEFERRED and not seeded active")
    for cid in ALL_IDS:
        row = t_rows.get(cid)
        if not row:
            continue
        domain = row["domain_cell"].split()[0]
        if cid == "C-11":
            if "DEFERRED" not in row["domain_cell"]:
                add("TRACEABILITY (b) C-11 domain cell is not marked DEFERRED")
            if "DEFERRED, not seeded active" not in row["consumer"]:
                add("TRACEABILITY (b) C-11 consumer cell is not marked DEFERRED, not seeded active")
            if "excluded from the 21 active rows/planning reads" not in row["consumer"]:
                add("TRACEABILITY (b) C-11 consumer cell does not exclude C-11 from active rows/planning reads")
        elif "DEFERRED" in row["domain_cell"]:
            add(f"TRACEABILITY (b) {cid} is marked DEFERRED; only C-11 may be deferred")
        if d_domains.get(cid) and domain != d_domains[cid]:
            add(f"TRACEABILITY (b) domain for {cid} is {domain!r}, decision L1→L2 map says {d_domains[cid]!r}")

    # ── capability-model.md §2 (post-#4163: 24 defined / 24 active, C-11 active) ─────────
    a2 = a2_capabilities(texts.get("a2", ""))
    m_rows, m_sec = model_rows(model)
    if sorted(m_rows) != MODEL_IDS:
        add(f"capability-model §2 carries {len(m_rows)} capability rows, expected 24")
    for needle in ("24 defined", "24 active", "`C-01…C-24`", "C-11` opened with M3 on 2026-12-27"):
        if needle not in m_sec:
            add(f"capability-model §2 does not state {needle!r}")
    if "DEFERRED" in m_sec:
        add("capability-model §2 still marks a capability DEFERRED; C-11 opened with M3 on 2026-12-27")
    c11_rows = [line for line in m_sec.splitlines() if re.match(r"^\|\s*\*\*C-11\*\*\s*\|", line)]
    if not c11_rows or "DEFERRED" in c11_rows[0]:
        add("capability-model §2 C-11 row is missing or still marked DEFERRED")
    for dom in SEVEN:
        if f"`{dom}`" not in m_sec:
            add(f"capability-model §2 does not name the L1 default domain {dom}")
    if len(a2) != 24:
        add(f"a2-trace-matrix.json carries {len(a2)} capabilities, expected 24")
    m_domains = model_domains(model)
    if set(m_domains) != set(MODEL_IDS):
        add(f"capability-model L1→L2 map carries {len(m_domains)} capability ids, expected 24")
    for cid in MODEL_IDS:
        if cid in m_rows and cid in a2 and m_rows[cid] != a2[cid]["name"]:
            add(f"capability-model label for {cid} is {m_rows[cid]!r}, A2 trace matrix says {a2[cid]['name']!r}")
        if cid in a2 and m_domains.get(cid) != a2[cid]["domain"]:
            add(f"capability-model domain for {cid} is {m_domains.get(cid)!r}, A2 trace matrix says {a2[cid]['domain']!r}")
        if cid in d_labels and cid in m_rows and m_rows[cid] != d_labels[cid]:
            add(f"capability-model label for {cid} is {m_rows[cid]!r}, decision §3a says {d_labels[cid]!r}")

    # ── DECISION-REGISTER (R-04, R-11, §1a, sign-off) ────────────────────────────────────
    reg_r04 = next((ln for ln in register.splitlines() if re.match(r"\|\s*\*\*R-04\*\*\s*\|", ln)), "")
    reg_r11 = next((ln for ln in register.splitlines() if re.match(r"\|\s*\*\*R-11\*\*\s*\|", ln)), "")
    if not reg_r04:
        add("DECISION-REGISTER.md has no R-04 row")
    else:
        for needle in (
            "C-01…C-22", "22 defined, 21 active seeded", "C-11", "7 L1 default domains",
            "one definition, two usages", "2026-12-19",
        ):
            if needle not in reg_r04:
                add(f"DECISION-REGISTER R-04 row does not state {needle!r}")
    if not reg_r11:
        add("DECISION-REGISTER.md has no R-11 row")
    else:
        for needle in ("C-11", "M3 opens", "C-01…C-10", "C-12…C-22", "22", "DEFERRED"):
            if needle not in reg_r11:
                add(f"DECISION-REGISTER R-11 row does not state {needle!r}")
    if "Adoption date` = `2026-12-19`" not in register:
        add("DECISION-REGISTER.md does not record adoption date 2026-12-19 for every row")
    if "| R-04 | Owner | 2026-12-19 | 2026-12-19 |" not in register:
        add("DECISION-REGISTER.md §3 sign-off does not record R-04 Owner 2026-12-19 / 2026-12-19")
    if "Adopt the full catalogue after analysis" not in register:
        add("DECISION-REGISTER.md §1a does not record the owner outcome R-04")
    if "Exclude `C-11` until M3 opens" not in register:
        add("DECISION-REGISTER.md §1a does not record the owner outcome R-11")
    if "No seed import" not in register or "the database is the truth" not in register:
        add("DECISION-REGISTER.md §1a does not record the R-14 owner deviation (no seed import; database is the truth)")

    # ── code: capability_catalogue.rs CATALOGUE (24 active, post-#4163) ─────────────────
    declared, cat = code_catalogue(test)
    if declared != 24:
        add(f"capability_catalogue.rs CATALOGUE declares {declared}, expected 24")
    if sorted(cat) != MODEL_IDS:
        add(f"capability_catalogue.rs CATALOGUE carries {sorted(cat)}, expected the 24 active ids")
    if "C-11" not in cat:
        add("capability_catalogue.rs CATALOGUE must define C-11 active (M3 opened 2026-12-27)")
    for cid, entry in cat.items():
        if cid in m_rows and entry["label"] != m_rows[cid]:
            add(f"code catalogue label for {cid} is {entry['label']!r}, capability-model §2 says {m_rows[cid]!r}")
        if cid in m_domains and entry["domain"] != m_domains[cid]:
            add(f"code catalogue domain for {cid} is {entry['domain']!r}, capability-model L1→L2 map says {m_domains[cid]!r}")
        trow = t_rows.get(cid)
        if trow:
            if sorted(entry["stages"]) != trace_stages(trow["vs"]):
                add(f"code catalogue stages for {cid} are {sorted(entry['stages'])}, TRACEABILITY (b) says {trace_stages(trow['vs'])}")
            if sorted(entry["goals"]) != trace_goals(trow["motivation"]):
                add(f"code catalogue goals for {cid} are {sorted(entry['goals'])}, TRACEABILITY (b) says {trace_goals(trow['motivation'])}")
            trace_aps = sorted(set(re.findall(r"\bAP-\d{2}\b", trow["ap"])))
            if sorted(entry["principles"]) != trace_aps:
                add(f"code catalogue principles for {cid} are {sorted(entry['principles'])}, TRACEABILITY (b) says {trace_aps}")
        else:
            objectives = sorted((a2.get(cid) or {}).get("objectives", []))
            if not objectives:
                add(f"code catalogue {cid} has neither a TRACEABILITY (b) row nor A2 trace matrix objectives")
            elif sorted(entry["goals"]) != objectives:
                add(f"code catalogue goals for {cid} are {sorted(entry['goals'])}, A2 trace matrix objectives say {objectives}")
        if not entry["stages"] or not entry["principles"]:
            add(f"code catalogue {cid} carries no stages or no principles")

    for needle in (
        '"catalogue_id": "business"',
        '"catalogue_version": "2026-12-19"',
        "assert_eq!(ids.len(), 24",
        "is an active row",
        "no seed/capability-catalogue.json exists",
        "assert_eq!(rows.len(), 20",
        "!code.starts_with(\"C-\")",
    ):
        if needle not in test:
            add(f"capability_catalogue.rs test does not carry {needle!r}")

    # ── code: active key list, documents, domains, portfolio read ─────────────────────────
    am = re.search(r"const ACTIVE_CAPABILITY_KEYS:\s*\[&str;\s*(\d+)\]\s*=\s*\[(.*?)\];", tools, re.S)
    if not am:
        add("model/tools.rs has no ACTIVE_CAPABILITY_KEYS declaration")
    else:
        count = int(am.group(1))
        keys = re.findall(r"\"([^\"]+)\"", am.group(2))
        if count != 24 or len(keys) != 24:
            add(f"model/tools.rs ACTIVE_CAPABILITY_KEYS declares {count}/{len(keys)} keys, expected 24")
        if sorted(keys) != sorted(cid.lower() for cid in MODEL_IDS):
            add("model/tools.rs ACTIVE_CAPABILITY_KEYS does not equal the 24 active ids c-01…c-24")
        if "c-11" not in keys:
            add("model/tools.rs ACTIVE_CAPABILITY_KEYS omits c-11 (C-11 opened with M3 on 2026-12-27)")
    if "C-11 opened with M3 on 2026-12-27" not in tools:
        add("model/tools.rs does not document C-11 opened with M3 on 2026-12-27")
    if "Expected active capability elements (24, C-01..C-24)." not in documents_rs:
        add("model/documents.rs does not expect 24 active capability elements (C-01..C-24)")

    dm = re.search(r"pub const DOMAIN_CODES:\s*\[\(&str, &str\);\s*(\d+)\]\s*=\s*\[(.*?)\];", domains_rs, re.S)
    if not dm:
        add("capability_domain.rs has no DOMAIN_CODES declaration")
    else:
        count = int(dm.group(1))
        pairs = re.findall(r"\(\s*\"([^\"]+)\"\s*,\s*\"([^\"]+)\"\s*\)", dm.group(2))
        if count != 7 or len(pairs) != 7:
            add(f"capability_domain.rs DOMAIN_CODES declares {count}/{len(pairs)} domains, expected 7")
        if [p[0] for p in pairs] != SEVEN:
            add(f"capability_domain.rs DOMAIN_CODES codes are {[p[0] for p in pairs]}, expected {SEVEN}")
        for code, label in pairs:
            if SEVEN_LABELS.get(code) != label:
                add(f"capability_domain.rs domain {code} label is {label!r}, expected {SEVEN_LABELS.get(code)!r}")

    for code in SEVEN:
        if f"'{code}'" not in mig_0268:
            add(f"migration 0288 does not seed the default domain {code}")
        if f"'{SEVEN_LABELS[code]}'" not in mig_0268:
            add(f"migration 0288 does not seed the label for {code}")
    if "ON CONFLICT (tenant_id, code) DO NOTHING" not in mig_0268:
        add("migration 0288 does not seed the defaults with ON CONFLICT (tenant_id, code) DO NOTHING")
    if re.search(r"\bC-\d{2}\b", mig_0268):
        add("migration 0288 inserts a C-## capability row")
    if "DROP TABLE business_capability;" not in mig_0274:
        add("migration 0284 does not drop the retired duplicate business_capability table")

    if not portfolio_rs:
        add("capability_portfolio.rs is missing")
    else:
        for needle in (
            "AND c.status = 'active'",
            "AND c.meta->>'catalogue_id' = 'business'",
            "C-01`…`C-24",
        ):
            if needle not in portfolio_rs:
                add(f"capability_portfolio.rs planning read lacks {needle!r}")

    # ── seed: no catalogue seed file; 20-row agent vocabulary only ────────────────────────
    if (ROOT / ABSENT["seed_catalogue"]).exists():
        add("seed/capability-catalogue.json exists; the database is the truth (R-14 deviation)")
    try:
        seed = json.loads(seed_cap)
        rows = seed.get("capabilities") or []
        if len(rows) != 20:
            add(f"seed/capability.json carries {len(rows)} capabilities, expected 20")
        for row in rows:
            code = str(row.get("code", ""))
            if code.startswith("C-"):
                add(f"seed/capability.json carries a catalogue C-ID {code}")
            if isinstance(row.get("meta"), dict) and "catalogue_id" in row["meta"]:
                add(f"seed/capability.json row {code} carries catalogue_id")
    except (json.JSONDecodeError, TypeError) as exc:
        add(f"seed/capability.json is unreadable: {exc}")
    if "catalogue_id" in seed_cap:
        add("seed/capability.json contains catalogue_id; the agent vocabulary stays separate")

    if "one capability definition, two usages" not in future_state:
        add("future-state.md does not record the one capability definition, two usages")

    # ── no migration seeds a C-## capability row ─────────────────────────────────────────
    migrations_dir = ROOT / "migrations"
    if not migrations_dir.is_dir():
        add("migrations directory is missing")
    else:
        for mig in sorted(migrations_dir.glob("*.sql")):
            raw = mig.read_text(encoding="utf-8", errors="ignore")
            stripped = "\n".join(line.split("--", 1)[0] for line in raw.splitlines())
            if re.search(r"\bC-\d{2}\b", stripped):
                add(f"migration {mig.name} carries a C-## token in SQL; the catalogue is not seeded by migration")
    return errs


def citation_errors(citation, label):
    errs = []
    if not isinstance(citation, dict):
        return [f"{label} citation is not an object"]
    path = citation.get("path")
    line = citation.get("line")
    quote = citation.get("quote_contains")
    if not isinstance(path, str) or not path:
        return [f"{label} citation lacks a path"]
    if not isinstance(line, int) or line < 1:
        return [f"{label} citation for {path} lacks a positive line"]
    if not isinstance(quote, str) or not quote:
        return [f"{label} citation for {path}:{line} lacks quote_contains"]
    target = ROOT / path
    if not target.is_file():
        return [f"{label} citation path {path} is missing"]
    lines = target.read_text(encoding="utf-8", errors="ignore").splitlines()
    if line > len(lines):
        return [f"{label} citation {path}:{line} is past the file end ({len(lines)} lines)"]
    if quote not in lines[line - 1]:
        return [f"{label} citation {path}:{line} does not contain {quote!r}"]
    return errs


def evidence_errors(evidence, readme, texts):
    errs = []

    def add(message):
        errs.append(message)

    if not isinstance(evidence, dict):
        return ["evidence.json is not a JSON object"]
    if evidence.get("schema") != "r04-capability-catalogue-adoption/v1":
        add(f"evidence schema is {evidence.get('schema')!r}")
    if evidence.get("issue") != 3298:
        add(f"evidence issue is {evidence.get('issue')!r}, expected 3298")
    if evidence.get("parent_issue") != 3117:
        add(f"evidence parent_issue is {evidence.get('parent_issue')!r}, expected 3117")
    if evidence.get("status") != "satisfied-by-committed-source":
        add(f"evidence status is {evidence.get('status')!r}")
    if evidence.get("live_written") is not False:
        add("evidence live_written must be false")
    if evidence.get("live_status") != "live-pending":
        add("evidence live_status must be live-pending")
    if evidence.get("measured_at") != "2026-12-28":
        add(f"evidence measured_at is {evidence.get('measured_at')!r}")

    cat = evidence.get("catalogue") or {}
    if cat.get("defined") != 24 or cat.get("active") != 24 or cat.get("deferred") != 0:
        add("evidence catalogue counts are not 24 defined / 24 active / 0 deferred")
    if cat.get("all_ids") != MODEL_IDS:
        add("evidence catalogue.all_ids is not C-01…C-24")
    if cat.get("active_ids") != MODEL_IDS:
        add("evidence catalogue.active_ids is not the 24 active ids")
    if cat.get("deferred_id") is not None:
        add("evidence catalogue.deferred_id is not null (no capability is deferred post-#4163)")
    if cat.get("l1_default_domains") != SEVEN:
        add("evidence catalogue.l1_default_domains is not the seven L1 default domains")
    adoption = cat.get("adoption") or {}
    if adoption.get("register_id") != "R-04" or adoption.get("adoption_date") != "2026-12-19":
        add("evidence adoption is not R-04 with adoption date 2026-12-19")
    if "DEC-M3-DEFERRAL" not in str(adoption.get("m3_deferral", "")):
        add("evidence adoption does not record DEC-M3-DEFERRAL superseding R-11")
    rule = cat.get("one_definition_two_usages") or {}
    if "one definition" not in str(rule.get("rule", "")).lower() or "two usages" not in str(rule.get("rule", "")).lower():
        add("evidence one_definition_two_usages does not state the rule")

    d_labels = decision_labels(texts.get("decision", ""))
    d_domains = decision_domains(texts.get("decision", ""))
    a2 = a2_capabilities(texts.get("a2", ""))
    entries = cat.get("entries")
    if not isinstance(entries, list) or len(entries) != 24:
        add("evidence catalogue.entries does not carry 24 entries")
    else:
        if [e.get("id") for e in entries] != MODEL_IDS:
            add("evidence catalogue.entries ids are not C-01…C-24 in order")
        for e in entries:
            cid = e.get("id")
            if e.get("status") != "active":
                add(f"evidence {cid} status must be active")
            if cid in a2:
                if e.get("label") != a2[cid]["name"]:
                    add(f"evidence label for {cid} is {e.get('label')!r}, A2 trace matrix says {a2[cid]['name']!r}")
                if e.get("domain") != a2[cid]["domain"]:
                    add(f"evidence domain for {cid} is {e.get('domain')!r}, A2 trace matrix says {a2[cid]['domain']!r}")
            if cid in d_labels and e.get("label") != d_labels[cid]:
                add(f"evidence label for {cid} is {e.get('label')!r}, decision §3a says {d_labels[cid]!r}")
            if cid in d_domains and e.get("domain") != d_domains[cid]:
                add(f"evidence domain for {cid} is {e.get('domain')!r}, decision L1→L2 map says {d_domains[cid]!r}")

    acceptance = evidence.get("acceptance")
    if not isinstance(acceptance, list) or len(acceptance) != 4:
        add("evidence.acceptance does not carry the four acceptance bullets")
    else:
        seen = set()
        for item in acceptance:
            aid = item.get("id")
            if aid in seen:
                add(f"evidence acceptance id {aid!r} is duplicated")
            seen.add(aid)
            if item.get("status") != "satisfied-by-committed-source":
                add(f"evidence acceptance {aid} status is {item.get('status')!r}; the measured status is satisfied-by-committed-source or a gap must be recorded")
            checks = item.get("checks")
            if not isinstance(checks, list) or not checks or not all(isinstance(c, str) and c for c in checks):
                add(f"evidence acceptance {aid} has no checks")
            cites = item.get("citations")
            if not isinstance(cites, list) or not cites:
                add(f"evidence acceptance {aid} has no citations")
            else:
                for idx, citation in enumerate(cites):
                    errs.extend(citation_errors(citation, f"acceptance {aid} citation[{idx}]"))
        if seen != {"A1", "A2", "A3", "A4"}:
            add(f"evidence acceptance ids are {sorted(seen)}, expected A1…A4")

    agreement = evidence.get("agreement") or {}
    for key in ("label_mismatches", "domain_mismatches", "stage_goal_principle_mismatches"):
        if agreement.get(key) != 0:
            add(f"evidence agreement.{key} is not 0")
    status = evidence.get("c11_status") or {}
    if status.get("seed_catalogue_file") != "absent (seed/capability-catalogue.json does not exist)":
        add("evidence c11_status does not record the absent catalogue seed")
    if status.get("migration_c_id_rows") != 0:
        add("evidence c11_status does not record no migration C-## row")
    if status.get("c11_in_active_keys") is not True:
        add("evidence c11_status does not record c-11 in ACTIVE_CAPABILITY_KEYS")
    if status.get("active_catalogue_entries_in_test") != 24:
        add("evidence c11_status does not record the 24 active code entries")
    if "active row" not in str(status.get("c11_get_status", "")):
        add("evidence c11_status does not record C-11 is an active row in the catalogue test")

    live = evidence.get("live_pending")
    if not isinstance(live, list) or not live:
        add("evidence.live_pending is empty")
    else:
        for idx, item in enumerate(live):
            if item.get("status") != "live-pending":
                add(f"evidence live_pending[{idx}] is not marked live-pending")
            errs.extend(citation_errors(item.get("citation"), f"live_pending[{idx}]"))
        joined = " ".join(str(item.get("item", "")) for item in live).lower()
        if "architecture_artifact" not in joined:
            add("evidence live_pending does not note the absence of a live architecture_artifact adoption row")

    if not isinstance(evidence.get("observations"), list) or not evidence.get("observations"):
        add("evidence.observations is empty")

    harness = evidence.get("harness") or {}
    scenarios = harness.get("scenarios") or []
    ids = [s.get("id") for s in scenarios if isinstance(s, dict)]
    if ids != ["R04.1", "R04.2"]:
        add(f"evidence harness scenarios are {ids}, expected R04.1 and R04.2")
    for s in scenarios:
        if isinstance(s, dict):
            if s.get("exit_code") != 0:
                add(f"evidence harness scenario {s.get('id')} exit_code is not 0")
            if "r04_catalogue_adoption.sh" not in str(s.get("command", "")):
                add(f"evidence harness scenario {s.get('id')} command does not name the harness")

    if not isinstance(readme, str) or not readme:
        add("README.md is missing")
    else:
        for needle in (
            "@verify=R04.1",
            "@verify=R04.2",
            "bash scripts/ci/tests/r04_catalogue_adoption.sh R04.1",
            "bash scripts/ci/tests/r04_catalogue_adoption.sh R04.2",
            "satisfied-by-committed-source",
            "live-pending",
            "conveyor#3298",
        ):
            if needle not in readme:
                add(f"README.md does not carry {needle!r}")
    return errs


def ensure_fails(errors, label):
    if not errors:
        return f"negative fixture: {label} was accepted by the checker"
    return None


def main():
    errors = []
    texts = load_sources()

    if SCENARIO == "R04.1":
        errors.extend(catalogue_errors(texts))
        if not errors:
            print(
                "ok: R04.1 capability-model.md and the code catalogue carry the post-#4163 24 defined / "
                "24 active model (C-11 opened with M3 2026-12-27, C-23 Research, C-24 HR staffing) and "
                "agree with the A2 trace matrix; the 2026-12-19 decision record and TRACEABILITY keep "
                "R-04/R-11 (22 defined / 21 active / C-11 DEFERRED, 7 L1 domains, adoption 2026-12-19) "
                "and the 24 active code entries agree with capability-model §2 and TRACEABILITY (b)"
            )
        else:
            for message in errors:
                print(f"FAIL: {message}")
            raise SystemExit(1)
        return

    # SCENARIO == "R04.2": evidence pack + fail-closed negative fixtures.
    base_errors = catalogue_errors(texts)
    errors.extend(base_errors)

    ev_path = ROOT / PATHS["evidence_json"]
    readme_path = ROOT / PATHS["readme"]
    evidence = None
    readme = ""
    if not ev_path.is_file():
        errors.append(f"missing evidence pack file: {PATHS['evidence_json']}")
    else:
        try:
            evidence = json.loads(ev_path.read_text(encoding="utf-8"))
        except json.JSONDecodeError as exc:
            errors.append(f"evidence.json is not JSON: {exc}")
    if not readme_path.is_file():
        errors.append(f"missing evidence pack file: {PATHS['readme']}")
    else:
        readme = readme_path.read_text(encoding="utf-8")

    if evidence is not None:
        errors.extend(evidence_errors(evidence, readme, texts))

    # ── fail-closed negative fixtures ────────────────────────────────────────────────────
    # 1. C-11 active in the decision (§3 prose + §3a row).
    tampered = dict(texts)
    dec = tampered["decision"]
    dec = dec.replace("**C-11 is DEFERRED and not seeded active until M3 opens**", "**C-11 is active**")
    dec = dec.replace("excluded from the 21 active rows and planning reads", "included in the 21 active rows and planning reads")
    dec = re.sub(
        r"(\|\s*\*\*C-11\*\*\s*\|[^\n]*?)\*\*DEFERRED\*\*[^\n]*",
        r"\1**active** — defined in the catalogue and seeded active",
        dec,
    )
    tampered["decision"] = dec
    errs = catalogue_errors(tampered)
    problem = ensure_fails(errs, "a decision where C-11 is active")
    if problem:
        errors.append(problem)

    # 2. C-11 active in TRACEABILITY (b).
    tampered = dict(texts)
    tr = tampered["trace"]
    tr = tr.replace("| C-11 | market_content (DEFERRED) |", "| C-11 | market_content |")
    tr = tr.replace("**DEFERRED, not seeded active** (merqi ruling 26); no consumer until M3 opens (O-11); excluded from the 21 active rows/planning reads", "active; seeded and included in the 21 active rows")
    tr = tr.replace("`C-11` is DEFERRED and not seeded active.", "`C-11` is active.")
    tampered["trace"] = tr
    errs = catalogue_errors(tampered)
    problem = ensure_fails(errs, "a TRACEABILITY where C-11 is active")
    if problem:
        errors.append(problem)

    # 2b. C-11 DEFERRED in capability-model.md §2.
    tampered = dict(texts)
    md = tampered["model"]
    md = md.replace("| **C-11** | Sales |", "| **C-11** | Sales — **DEFERRED** |", 1)
    tampered["model"] = md
    errs = catalogue_errors(tampered)
    problem = ensure_fails(errs, "a capability model where C-11 is DEFERRED")
    if problem:
        errors.append(problem)

    # 2c. C-23 removed from capability-model.md §2.
    tampered = dict(texts)
    tampered["model"] = tampered["model"].replace("**C-23**", "**X-23**", 1)
    errs = catalogue_errors(tampered)
    problem = ensure_fails(errs, "a capability model missing C-23")
    if problem:
        errors.append(problem)

    # 3. C-11 missing from the code catalogue (23 entries).
    tampered = dict(texts)
    code = tampered["test"]
    code = code.replace("const CATALOGUE: [CatalogueDefinition; 24] = [", "const CATALOGUE: [CatalogueDefinition; 23] = [")
    code = re.sub(r'    CatalogueDefinition \{\n        code: "C-11",.*?\n    \},\n', "", code, count=1, flags=re.S)
    tampered["test"] = code
    errs = catalogue_errors(tampered)
    problem = ensure_fails(errs, "a code catalogue missing C-11")
    if problem:
        errors.append(problem)

    # 4. c-11 removed from ACTIVE_CAPABILITY_KEYS (23 keys).
    tampered = dict(texts)
    tools = tampered["tools"]
    tools = tools.replace(
        "const ACTIVE_CAPABILITY_KEYS: [&str; 24] = [",
        "const ACTIVE_CAPABILITY_KEYS: [&str; 23] = [",
        1,
    )
    tools = tools.replace(' "c-11",', "", 1)
    tampered["tools"] = tools
    errs = catalogue_errors(tampered)
    problem = ensure_fails(errs, "ACTIVE_CAPABILITY_KEYS without c-11")
    if problem:
        errors.append(problem)

    # 5. Adoption date changed in the register sign-off row.
    tampered = dict(texts)
    tampered["register"] = tampered["register"].replace(
        "| R-04 | Owner | 2026-12-19 | 2026-12-19 |",
        "| R-04 | Owner | 2026-12-19 | 2026-12-20 |",
    )
    errs = catalogue_errors(tampered)
    problem = ensure_fails(errs, "a register with a changed adoption date")
    if problem:
        errors.append(problem)

    # 6. Evidence tampering: removed citations, wrong counts, non-satisfied status.
    if isinstance(evidence, dict):
        tampered_ev = copy.deepcopy(evidence)
        if isinstance(tampered_ev.get("acceptance"), list) and tampered_ev["acceptance"]:
            tampered_ev["acceptance"][0]["citations"] = []
        errs = evidence_errors(tampered_ev, readme, texts)
        problem = ensure_fails(errs, "evidence without citations")
        if problem:
            errors.append(problem)

        tampered_ev = copy.deepcopy(evidence)
        if isinstance(tampered_ev.get("catalogue"), dict):
            tampered_ev["catalogue"]["defined"] = 21
        errs = evidence_errors(tampered_ev, readme, texts)
        problem = ensure_fails(errs, "evidence with 21 defined capabilities")
        if problem:
            errors.append(problem)

        tampered_ev = copy.deepcopy(evidence)
        if isinstance(tampered_ev.get("acceptance"), list) and tampered_ev["acceptance"]:
            tampered_ev["acceptance"][0]["status"] = "local-gap-without-evidence"
        errs = evidence_errors(tampered_ev, readme, texts)
        problem = ensure_fails(errs, "evidence with an unrecorded acceptance status")
        if problem:
            errors.append(problem)

        tampered_readme = readme.replace("@verify=R04.1", "")
        errs = evidence_errors(evidence, tampered_readme, texts)
        problem = ensure_fails(errs, "a README without the R04.1 @verify tag")
        if problem:
            errors.append(problem)

    if errors:
        for message in errors:
            print(f"FAIL: {message}")
        raise SystemExit(1)
    print(
        "ok: R04.2 evidence pack present and valid against committed sources (24 defined / 24 active, "
        "C-11 active); fail-closed negative fixtures (C-11 DEFERRED in the model, missing C-23, C-11 "
        "active in decision/TRACEABILITY, C-11 missing from the code catalogue / active keys, changed "
        "adoption date, tampered evidence citations/counts/status, missing @verify tag) all fail as required"
    )


try:
    main()
except SystemExit:
    raise
except Exception as exc:  # fail closed on any unexpected checker error
    print(f"FAIL: {SCENARIO} checker crashed: {exc}")
    raise SystemExit(1)
PY
