# Statement Of Intent — Governance, modelling, render and export

## Intended use

The record the section derives from, or an explicit absence.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:43:08.259748+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S08 lands RM's governance surface on S03's spine \u2014 portfolio registers and TOC trees as actions over existing tables \u2014 and its architecture surface on one flattened model shape for ArchiMate and UML. R1 closes by scoping: a curated profile validated against live RM data, fr's render map and n8n operations.",
        "Measures of effectiveness": "`docs/plans/slices/S08-governance-modelling.md` \u00a77: the Part A round-trip creates principle\u2192ADR\u2192TOC\u2192register\u2192deliverable\u2192capability\u2192stakeholder with events and cross-tenant 0; a cyclic TOC move is 422; no S08-owned `principles.*`/`decisions.*` action exists; three models \u00d7 SVG/PNG/PDF are checked-in bytes plus `manifest.json`, and two separate render processes `diff -r` empty; out-of-profile kind is 422; XMI export\u2192import gives an equal canonical multiset and a byte-identical re-export; validation runs post-commit; retention prunes 51 revisions to 50, keeps the published one, and prunes a 91-day-old validation run. Targets: `portfolio_roundtrip`, `model_profile`, `model_render`, `s08_models`, `s08_portfolio`, `golden`, `xmi_roundtrip`, `prune`.",
        "Ownership": "S08 is the owning programme project and a fresh session is its executor. Profiles are curated and versioned (`conveyor-archimate-3.2-v1`, `conveyor-uml-2.5.1-v1`), principles/ADRs stay S07's, and rendering determinism is a contract keyed on `(content_hash, view, format, RENDERER_VERSION)`."
      },
      "created_at": "2026-12-04T05:43:03.898841+00:00",
      "enacting_actions": [],
      "id": "01a23f93-da5c-7917-b942-bba28d3bbfb3",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S08",
      "updated_at": "2026-12-04T05:43:08.259748+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Ownership

The record the section derives from, or an explicit absence.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:43:08.259748+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S08 lands RM's governance surface on S03's spine \u2014 portfolio registers and TOC trees as actions over existing tables \u2014 and its architecture surface on one flattened model shape for ArchiMate and UML. R1 closes by scoping: a curated profile validated against live RM data, fr's render map and n8n operations.",
        "Measures of effectiveness": "`docs/plans/slices/S08-governance-modelling.md` \u00a77: the Part A round-trip creates principle\u2192ADR\u2192TOC\u2192register\u2192deliverable\u2192capability\u2192stakeholder with events and cross-tenant 0; a cyclic TOC move is 422; no S08-owned `principles.*`/`decisions.*` action exists; three models \u00d7 SVG/PNG/PDF are checked-in bytes plus `manifest.json`, and two separate render processes `diff -r` empty; out-of-profile kind is 422; XMI export\u2192import gives an equal canonical multiset and a byte-identical re-export; validation runs post-commit; retention prunes 51 revisions to 50, keeps the published one, and prunes a 91-day-old validation run. Targets: `portfolio_roundtrip`, `model_profile`, `model_render`, `s08_models`, `s08_portfolio`, `golden`, `xmi_roundtrip`, `prune`.",
        "Ownership": "S08 is the owning programme project and a fresh session is its executor. Profiles are curated and versioned (`conveyor-archimate-3.2-v1`, `conveyor-uml-2.5.1-v1`), principles/ADRs stay S07's, and rendering determinism is a contract keyed on `(content_hash, view, format, RENDERER_VERSION)`."
      },
      "created_at": "2026-12-04T05:43:03.898841+00:00",
      "enacting_actions": [],
      "id": "01a23f93-da5c-7917-b942-bba28d3bbfb3",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S08",
      "updated_at": "2026-12-04T05:43:08.259748+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

The record the section derives from, or an explicit absence.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:43:08.259748+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S08 lands RM's governance surface on S03's spine \u2014 portfolio registers and TOC trees as actions over existing tables \u2014 and its architecture surface on one flattened model shape for ArchiMate and UML. R1 closes by scoping: a curated profile validated against live RM data, fr's render map and n8n operations.",
        "Measures of effectiveness": "`docs/plans/slices/S08-governance-modelling.md` \u00a77: the Part A round-trip creates principle\u2192ADR\u2192TOC\u2192register\u2192deliverable\u2192capability\u2192stakeholder with events and cross-tenant 0; a cyclic TOC move is 422; no S08-owned `principles.*`/`decisions.*` action exists; three models \u00d7 SVG/PNG/PDF are checked-in bytes plus `manifest.json`, and two separate render processes `diff -r` empty; out-of-profile kind is 422; XMI export\u2192import gives an equal canonical multiset and a byte-identical re-export; validation runs post-commit; retention prunes 51 revisions to 50, keeps the published one, and prunes a 91-day-old validation run. Targets: `portfolio_roundtrip`, `model_profile`, `model_render`, `s08_models`, `s08_portfolio`, `golden`, `xmi_roundtrip`, `prune`.",
        "Ownership": "S08 is the owning programme project and a fresh session is its executor. Profiles are curated and versioned (`conveyor-archimate-3.2-v1`, `conveyor-uml-2.5.1-v1`), principles/ADRs stay S07's, and rendering determinism is a contract keyed on `(content_hash, view, format, RENDERER_VERSION)`."
      },
      "created_at": "2026-12-04T05:43:03.898841+00:00",
      "enacting_actions": [],
      "id": "01a23f93-da5c-7917-b942-bba28d3bbfb3",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S08",
      "updated_at": "2026-12-04T05:43:08.259748+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
