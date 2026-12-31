#!/usr/bin/env python3
"""Read-only diagnostic for stored content/studio document markers and top-level shapes.

The content and studio actions parse their stored documents through strict Rust structs
(`#[serde(deny_unknown_fields)]` and required fields). A document written by an older schema
(or hand-edited metadata) then fails serde and surfaces as a check finding. This diagnostic
validates the marker and top-level keys of a stored-document export against the current
structs' required and allowed keys, without mutating anything.

The registry below mirrors the strict structs at the baseline (2026-12-28):

  site.page_spec/1            crates/actions/src/site/page_spec.rs:PageSpec
  site.page_spec/2            crates/actions/src/site/page_spec.rs:ContentSpec
  content.qa_report/1         crates/actions/src/content/qa.rs (meta.qa_report)
  content.evidence_ledger/1   crates/actions/src/content/evidence.rs:EvidenceLedger
  content.figure_plan/1       crates/actions/src/content/figures.rs:FigurePlan
  content.delivery/1          crates/actions/src/content/delivery.rs:DeliveryRecord
  content.newsletter_issue/1  crates/actions/src/content/newsletter.rs:NewsletterIssue
  content.architecture_audit/1 crates/actions/src/content/evidence.rs:ArchitectureAudit
  studio.project/1            crates/actions/src/studio/project.rs:ProjectSettings
  studio.timeline/1           crates/actions/src/studio/timeline.rs:TimelineBody
  studio.proposal/1           crates/actions/src/studio/proposal.rs:ProposalBody
  studio.render-plan/1        apps/media/src/timeline/plan.rs:Plan
  content.checklist/1         crates/actions/src/content/checks.rs:CHECKLIST_VERSION

Only top-level keys are checked; nested shapes are the Rust structs' authority. `documents.list`
omits document bodies, so body markers (`studio.timeline/1`, `studio.proposal/1`,
`studio.render-plan/1`) are checked when the export carries `body`.

Usage:
  python3 scripts/ci/content_schema_diagnostic.py --self-test
  python3 scripts/ci/content_schema_diagnostic.py --input export.json

Exit 0 when no drift is found; 1 when drift is reported (or the self-test fails); 2 bad usage.
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

CHECKLIST_VERSION = "content.checklist/1"

# marker -> {"location": "meta"|"body", "key": meta key for meta markers,
#            "required": [...], "allowed": [...]}
MARKERS: dict[str, dict] = {
    "site.page_spec/1": {
        "location": "meta",
        "key": "page_spec",
        "required": ["schema", "tenant", "domain", "locale", "brief", "sections", "review_status"],
        "allowed": [
            "schema", "tenant", "domain", "locale", "brief", "sections", "assets",
            "review_status",
        ],
    },
    "site.page_spec/2": {
        "location": "meta",
        "key": "page_spec",
        "required": [
            "schema", "tenant", "domain", "channel", "locale", "i18n", "brief", "target",
            "blocks", "review_status",
        ],
        "allowed": [
            "schema", "tenant", "domain", "channel", "locale", "i18n", "brief", "evidence",
            "figure_plan_document_id", "target", "blocks", "assets", "links", "review_status",
        ],
    },
    "content.qa_report/1": {
        "location": "meta",
        "key": "qa_report",
        "required": [
            "schema", "page_plan_sha", "source_commit", "status", "delivery_eligible", "checks",
        ],
        "allowed": [
            "schema", "page_plan_sha", "source_commit", "profile", "viewports", "checks",
            "status", "delivery_eligible", "report_json_sha256", "screenshots_zip_sha256",
            "build_outputs_sha256", "artifacts", "caveats", "source_status", "summary",
            "checklist_version",
        ],
    },
    "content.evidence_ledger/1": {
        "location": "meta",
        "key": "evidence_ledger",
        "required": ["schema"],
        "allowed": [
            "schema", "tenant", "content_hash", "sources", "claims", "decisions", "benchmarks",
            "leaderboards", "open_questions", "audit_trace",
        ],
    },
    "content.figure_plan/1": {
        "location": "meta",
        "key": "figure_plan",
        "required": ["schema", "figures"],
        "allowed": ["schema", "tenant", "figures"],
    },
    "content.delivery/1": {
        "location": "meta",
        "key": "content_delivery",
        "required": [
            "schema", "tenant", "repository_id", "base", "branch", "plan_sha",
            "plan_document_id", "files", "status", "requires_approval", "created_at",
        ],
        "allowed": [
            "schema", "tenant", "repository_id", "base", "branch", "plan_sha",
            "plan_document_id", "commit_sha", "pr_number", "pr_url", "files",
            "build_outputs_sha256", "status", "requires_approval", "open_pr_approval_id",
            "merge_approval_id", "merge_queue_position", "merge_state", "merge_commit_sha",
            "retention_policy", "created_by", "created_at",
        ],
    },
    "content.newsletter_issue/1": {
        "location": "meta",
        "key": "newsletter_issue",
        "required": ["schema", "tenant", "subject", "plain_text", "consent_policy"],
        "allowed": [
            "schema", "tenant", "subject", "recipients", "audience_rule", "plain_text",
            "html_body", "consent_policy", "caveats",
        ],
    },
    "content.architecture_audit/1": {
        "location": "meta",
        "key": "architecture_audit",
        "required": ["schema", "tenant"],
        "allowed": ["schema", "tenant", "target_commits", "decisions", "corrections", "open_questions"],
    },
    "studio.project/1": {
        "location": "studio",
        "key": "studio",
        "required": ["schema"],
        "allowed": [
            "schema", "fps", "width", "height", "sample_rate", "loudness_lufs",
            "true_peak_db", "default_transition", "segment_max_ticks", "captions",
        ],
    },
    "studio.timeline/1": {
        "location": "body",
        "required": ["schema", "timebase", "duration_ticks", "tracks"],
        "allowed": ["schema", "timebase", "duration_ticks", "tracks"],
    },
    "studio.proposal/1": {
        "location": "body",
        "required": [
            "schema", "timeline", "proposer", "intent", "patch", "rationale", "created_at",
        ],
        "allowed": [
            "schema", "timeline", "proposer", "intent", "patch", "rationale", "affected_range",
            "created_at",
        ],
    },
    "studio.render-plan/1": {
        "location": "body",
        "required": ["schema", "segments"],
        "allowed": ["schema", "settings", "sources", "segments"],
    },
    "studio.caption-transcript/1": {
        "location": "body",
        "required": ["schema", "language", "word_timing", "cues"],
        "allowed": ["schema", "language", "word_timing", "cues"],
    },
}

# meta keys that carry a stored marker object; a document with one of these and no known schema
# is drift.
META_MARKER_KEYS = sorted(
    {spec["key"] for spec in MARKERS.values() if spec["location"] == "meta"}
)
STUDIO_META_SCHEMAS = {
    "studio.project/1",
    "studio.timeline/1",
    "studio.render-plan/1",
    "studio.caption-transcript/1",
    "studio.preview/1",
    "studio.render-report/1",
    "studio.conflict/1",
}
BODY_SCHEMAS = {
    marker for marker, spec in MARKERS.items() if spec["location"] == "body"
}


def _check_shape(
    value: object,
    marker: str,
    location: str,
    doc_id: str,
    findings: list[dict],
) -> None:
    spec = MARKERS[marker]
    if not isinstance(value, dict):
        findings.append(
            {
                "document_id": doc_id,
                "location": location,
                "marker": marker,
                "issue": "not_an_object",
                "detail": f"{location} is {type(value).__name__}, expected an object",
            }
        )
        return
    missing = [key for key in spec["required"] if key not in value]
    unknown = sorted(set(value) - set(spec["allowed"]))
    if missing:
        findings.append(
            {
                "document_id": doc_id,
                "location": location,
                "marker": marker,
                "issue": "missing_keys",
                "detail": ", ".join(missing),
            }
        )
    if unknown:
        findings.append(
            {
                "document_id": doc_id,
                "location": location,
                "marker": marker,
                "issue": "unknown_keys",
                "detail": ", ".join(unknown),
            }
        )


def _check_checklist_versions(value: object, doc_id: str, path: str, findings: list[dict]) -> None:
    if isinstance(value, dict):
        for key, child in value.items():
            child_path = f"{path}.{key}" if path else key
            if key == "checklist_version" and child != CHECKLIST_VERSION:
                findings.append(
                    {
                        "document_id": doc_id,
                        "location": child_path,
                        "marker": CHECKLIST_VERSION,
                        "issue": "wrong_checklist_version",
                        "detail": f"found {child!r}",
                    }
                )
            else:
                _check_checklist_versions(child, doc_id, child_path, findings)
    elif isinstance(value, list):
        for index, child in enumerate(value):
            _check_checklist_versions(child, doc_id, f"{path}[{index}]", findings)


def validate_document(document: dict) -> list[dict]:
    """Return the drift findings for one stored document."""
    findings: list[dict] = []
    doc_id = str(document.get("id", "<unknown>"))
    meta = document.get("meta")
    if not isinstance(meta, dict):
        meta = {}

    for key in META_MARKER_KEYS:
        if key not in meta:
            continue
        value = meta[key]
        if not isinstance(value, dict):
            findings.append(
                {
                    "document_id": doc_id,
                    "location": f"meta.{key}",
                    "marker": None,
                    "issue": "not_an_object",
                    "detail": f"meta.{key} is {type(value).__name__}, expected an object",
                }
            )
            continue
        marker = value.get("schema")
        if not isinstance(marker, str) or not marker.strip():
            findings.append(
                {
                    "document_id": doc_id,
                    "location": f"meta.{key}",
                    "marker": None,
                    "issue": "missing_marker",
                    "detail": "schema is missing or empty",
                }
            )
            continue
        spec = MARKERS.get(marker)
        if spec is None or spec.get("location") != "meta" or spec.get("key") != key:
            findings.append(
                {
                    "document_id": doc_id,
                    "location": f"meta.{key}",
                    "marker": marker,
                    "issue": "unknown_marker",
                    "detail": f"meta.{key}.schema is {marker!r}",
                }
            )
            continue
        _check_shape(value, marker, f"meta.{key}", doc_id, findings)

    studio = meta.get("studio")
    if isinstance(studio, dict) and "schema" in studio:
        marker = studio.get("schema")
        # `meta.studio` carries discriminators for several studio documents: a project card's
        # settings (`studio.project/1`) and a timeline/render-plan document's named versions and
        # last operation. Only the project settings share the body shape; the timeline and
        # render-plan bodies are checked through `body`.
        if marker == "studio.project/1":
            _check_shape(studio, marker, "meta.studio", doc_id, findings)
        elif marker not in STUDIO_META_SCHEMAS:
            findings.append(
                {
                    "document_id": doc_id,
                    "location": "meta.studio",
                    "marker": marker,
                    "issue": "unknown_marker",
                    "detail": f"meta.studio.schema is {marker!r}",
                }
            )

    body = document.get("body")
    if isinstance(body, str) and body.lstrip().startswith("{"):
        try:
            parsed = json.loads(body)
        except json.JSONDecodeError:
            parsed = None
        if isinstance(parsed, dict):
            marker = parsed.get("schema")
            if isinstance(marker, str) and marker in BODY_SCHEMAS:
                _check_shape(parsed, marker, "body", doc_id, findings)

    _check_checklist_versions(meta, doc_id, "meta", findings)
    return findings


def validate_export(document: object) -> list[dict]:
    """Validate a documents.list-shaped export (a list or an object with `items`)."""
    if isinstance(document, dict):
        items = document.get("items", [])
    elif isinstance(document, list):
        items = document
    else:
        return [
            {
                "document_id": "<export>",
                "location": "",
                "marker": None,
                "issue": "bad_export",
                "detail": "expected a list or an object with an `items` array",
            }
        ]
    findings: list[dict] = []
    for item in items if isinstance(items, list) else []:
        if isinstance(item, dict):
            findings.extend(validate_document(item))
    return findings


def self_test() -> int:
    """Positive fixtures for every marker, then one drift fixture per marker."""
    failures: list[str] = []

    def doc(doc_id: str, meta: dict, body: str | None = None) -> dict:
        return {"id": doc_id, "title": doc_id, "meta": meta, "body": body}

    positive: list[dict] = []
    positive.append(
        doc("p1", {"page_spec": {key: None for key in MARKERS["site.page_spec/1"]["allowed"]}
                   | {"schema": "site.page_spec/1"}})
    )
    positive.append(
        doc("p2", {"page_spec": {key: None for key in MARKERS["site.page_spec/2"]["allowed"]}
                   | {"schema": "site.page_spec/2"}})
    )
    positive.append(
        doc("qa", {"qa_report": {key: None for key in MARKERS["content.qa_report/1"]["allowed"]}
                   | {"schema": "content.qa_report/1", "checklist_version": CHECKLIST_VERSION}})
    )
    positive.append(
        doc("ev", {"evidence_ledger": {"schema": "content.evidence_ledger/1", "tenant": "dev-a"}})
    )
    positive.append(
        doc("fig", {"figure_plan": {"schema": "content.figure_plan/1", "figures": []}})
    )
    positive.append(
        doc("del", {"content_delivery": {
            key: None for key in MARKERS["content.delivery/1"]["allowed"]
        } | {"schema": "content.delivery/1"}})
    )
    positive.append(
        doc("news", {"newsletter_issue": {
            key: None for key in MARKERS["content.newsletter_issue/1"]["allowed"]
        } | {"schema": "content.newsletter_issue/1"}})
    )
    positive.append(
        doc("audit", {"architecture_audit": {"schema": "content.architecture_audit/1", "tenant": "dev-a"}})
    )
    positive.append(
        doc("proj", {"studio": {"schema": "studio.project/1"}})
    )
    positive.append(
        doc("tl", {"studio": {"schema": "studio.timeline/1"}},
            json.dumps({"schema": "studio.timeline/1", "timebase": {}, "duration_ticks": 0, "tracks": []}))
    )
    positive.append(
        doc("prop", {}, json.dumps({
            "schema": "studio.proposal/1", "timeline": {}, "proposer": {}, "intent": "x",
            "patch": [], "rationale": "y", "created_at": "z",
        }))
    )
    positive.append(
        doc("rp", {}, json.dumps({"schema": "studio.render-plan/1", "segments": []}))
    )
    positive.append(doc("rp-meta", {"studio": {"schema": "studio.render-plan/1"}}))
    positive.append(
        doc("cap", {"studio": {"schema": "studio.caption-transcript/1"}},
            json.dumps({
                "schema": "studio.caption-transcript/1", "language": "en",
                "word_timing": False, "cues": [],
            }))
    )

    clean = validate_export({"items": positive})
    if clean:
        failures.append(f"positive fixtures reported drift: {clean}")

    for marker, spec in MARKERS.items():
        if spec["location"] == "meta":
            original = {key: None for key in spec["allowed"]}
            original["schema"] = marker
            for required in spec["required"]:
                value = dict(original)
                value.pop(required, None)
                findings = validate_document(doc(f"drift-{marker}", {spec["key"]: value}))
                if required == "schema":
                    reported = any(f["issue"] == "missing_marker" for f in findings)
                else:
                    reported = any(
                        f["issue"] == "missing_keys" and f["marker"] == marker for f in findings
                    )
                if not reported:
                    failures.append(f"missing {required} on {marker} was not reported")
        elif spec["location"] == "body":
            original = {key: None for key in spec["allowed"]}
            original["schema"] = marker
            for required in spec["required"]:
                if required == "schema":
                    # A body without a schema is not recognised as a body marker at all.
                    continue
                value = dict(original)
                value.pop(required, None)
                findings = validate_document(doc(f"drift-{marker}", {}, json.dumps(value)))
                if not any(
                    f["issue"] == "missing_keys" and f["marker"] == marker for f in findings
                ):
                    failures.append(f"missing {required} on {marker} was not reported")
        else:  # studio meta
            original = {"schema": marker}
            for required in spec["required"]:
                if required == "schema":
                    continue
                value = dict(original)
                value.pop(required, None)
                findings = validate_document(doc(f"drift-{marker}", {"studio": value}))
                if not any(
                    f["issue"] == "missing_keys" and f["marker"] == marker for f in findings
                ):
                    failures.append(f"missing {required} on {marker} was not reported")

    unknown = validate_document(doc("unknown", {"page_spec": {"schema": "site.page_spec/9"}}))
    if not any(f["issue"] == "unknown_marker" for f in unknown):
        failures.append("an unknown marker was not reported")

    missing_marker = validate_document(doc("missing", {"page_spec": {"tenant": "dev-a"}}))
    if not any(f["issue"] == "missing_marker" for f in missing_marker):
        failures.append("a missing marker was not reported")

    extra_key = validate_document(
        doc("extra", {"evidence_ledger": {"schema": "content.evidence_ledger/1", "bogus": 1}})
    )
    if not any(f["issue"] == "unknown_keys" for f in extra_key):
        failures.append("an unknown top-level key was not reported")

    wrong_checklist = validate_document(
        doc("checklist", {"qa_report": {
            "schema": "content.qa_report/1", "page_plan_sha": "x", "source_commit": "y",
            "status": "pass", "delivery_eligible": True, "checks": [],
            "checklist_version": "content.checklist/0",
        }})
    )
    if not any(f["issue"] == "wrong_checklist_version" for f in wrong_checklist):
        failures.append("a wrong checklist_version was not reported")

    if failures:
        for failure in failures:
            print(f"FAIL: {failure}", file=sys.stderr)
        return 1
    print(f"ok: content_schema_diagnostic self-test — {len(MARKERS)} markers, positive and drift fixtures")
    return 0


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true", help="run the built-in fixture matrix")
    parser.add_argument("--input", type=Path, help="a documents.list-shaped JSON export")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    if args.input is None:
        parser.error("pass --self-test or --input PATH")
    try:
        document = json.loads(args.input.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        print(f"content_schema_diagnostic: cannot read {args.input}: {error}", file=sys.stderr)
        return 2
    findings = validate_export(document)
    for finding in findings:
        print(
            f"{finding['document_id']}: {finding['location']} [{finding['marker']}] "
            f"{finding['issue']}: {finding['detail']}"
        )
    if findings:
        print(f"drift: {len(findings)} finding(s)", file=sys.stderr)
        return 1
    print("ok: no stored document marker or shape drift")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
