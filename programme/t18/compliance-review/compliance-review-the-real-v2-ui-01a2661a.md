---
document_id: "01a2661a-5ee1-73cc-b17e-7e24042359e6"
version: 1
title: "Compliance Review — The real V2 UI"
project: "T18"
unit: "artefact:T18:compliance-review:83d2a3b8114d05ed"
category: "compliance-review"
published_at: "2026-12-11T18:00:27.258252+00:00"
---

# Compliance Review — The real V2 UI

## Relationship

Exactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22404-d57c-7a8a-85d2-fd8b4583732d",
      "created_at": "2026-11-28T21:17:57.532338+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T18.toml",
        "coverage_record": "docs/evidence/v2-coverage.json (stale; build-v2-coverage.py --check exits 1)",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "e2e_specs": "apps/web/e2e/",
        "manifest": "acceptance/programme/T18.toml",
        "old_review": "docs/evidence/rework/T18.json (verdict red, generated 2026-11-24T21:07:28Z)",
        "route_table": "apps/web/src/app.rs",
        "sha": "74d8925966045cbefe2d6e7fa8c3cb062f1092f3",
        "snapshot": "/tmp/conv526-w1-snap/data"
      },
      "findings": "This retrospective Phase-G review records the level consistent for T18 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The project has no prior Phase-G review row in the snapshot, so the old verdict is the project-acceptance record docs/evidence/rework/T18.json generated 2026-11-24T21:07:28Z, verdict red: its fifteen-check manifest acceptance/programme/T18.toml failed on the baseline, contract, review, WSJF, demo-credit, product-finding, coverage, artefact-standard and rework-resolution checks and passed only the project-active, waiver, PI-cadence, PI-plan, PI-objective and lessons checks. That red record measures the pre-rework state and is the reason this pack exists; it is not evidence that the delivered screens are wrong. The delivered construction is real: apps/web/src/app.rs registers /portfolio, /portfolio/:programme_id, /programme, /organisation, /procedures, /authoring, /plan, /improve, /operations, /execution, /design/adm and /tools, with /tools and /design/adm rendering ToolsGate and AdmGate; apps/web/e2e carries shell, portfolio, programme, organisation, procedures, authoring, plan, improve, operations, execution and admin specs; and issues #559, #562, #563, #564 and #629 are closed. The remaining limits are explicit: issue #565 (T18-4) and issue #566 (T18-5) are open and issue #630 (T18-3c) is blocked; Tools has no destination spec and the architecture destination has no `adm.spec.ts` (the existing `admin.spec.ts` covers /settings/admin, not the ADM rail); docs/evidence/v2-coverage.json is stale, reporting seven destination rows as exists and four as extend (Architecture, Improve, Operations, Tools) while build-v2-coverage.py --check exits 1; the T12 organisation loop has no spec; and no project baseline, delivery contract, Phase-G review, project-brief, inception-analysis, architecture-design or evidence output was published before this pack. The level is consistent, not compliant or conformant: the evidence supports that the project is active and its construction has advanced, but it does not support the \u00a712 gate, which is why this pack supplies the governance record and closes nothing.",
      "id": "01a22405-9da8-7c93-bcfe-025abd6c4ad6",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a20c80-b734-748a-b299-879ea19be681",
      "reviewed_at": "2026-11-28T21:17:57.532338+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T21:17:57.532338+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22404-d57c-7a8a-85d2-fd8b4583732d",
      "created_at": "2026-11-28T21:17:57.532338+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T18.toml",
        "coverage_record": "docs/evidence/v2-coverage.json (stale; build-v2-coverage.py --check exits 1)",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "e2e_specs": "apps/web/e2e/",
        "manifest": "acceptance/programme/T18.toml",
        "old_review": "docs/evidence/rework/T18.json (verdict red, generated 2026-11-24T21:07:28Z)",
        "route_table": "apps/web/src/app.rs",
        "sha": "74d8925966045cbefe2d6e7fa8c3cb062f1092f3",
        "snapshot": "/tmp/conv526-w1-snap/data"
      },
      "findings": "This retrospective Phase-G review records the level consistent for T18 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The project has no prior Phase-G review row in the snapshot, so the old verdict is the project-acceptance record docs/evidence/rework/T18.json generated 2026-11-24T21:07:28Z, verdict red: its fifteen-check manifest acceptance/programme/T18.toml failed on the baseline, contract, review, WSJF, demo-credit, product-finding, coverage, artefact-standard and rework-resolution checks and passed only the project-active, waiver, PI-cadence, PI-plan, PI-objective and lessons checks. That red record measures the pre-rework state and is the reason this pack exists; it is not evidence that the delivered screens are wrong. The delivered construction is real: apps/web/src/app.rs registers /portfolio, /portfolio/:programme_id, /programme, /organisation, /procedures, /authoring, /plan, /improve, /operations, /execution, /design/adm and /tools, with /tools and /design/adm rendering ToolsGate and AdmGate; apps/web/e2e carries shell, portfolio, programme, organisation, procedures, authoring, plan, improve, operations, execution and admin specs; and issues #559, #562, #563, #564 and #629 are closed. The remaining limits are explicit: issue #565 (T18-4) and issue #566 (T18-5) are open and issue #630 (T18-3c) is blocked; Tools has no destination spec and the architecture destination has no `adm.spec.ts` (the existing `admin.spec.ts` covers /settings/admin, not the ADM rail); docs/evidence/v2-coverage.json is stale, reporting seven destination rows as exists and four as extend (Architecture, Improve, Operations, Tools) while build-v2-coverage.py --check exits 1; the T12 organisation loop has no spec; and no project baseline, delivery contract, Phase-G review, project-brief, inception-analysis, architecture-design or evidence output was published before this pack. The level is consistent, not compliant or conformant: the evidence supports that the project is active and its construction has advanced, but it does not support the \u00a712 gate, which is why this pack supplies the governance record and closes nothing.",
      "id": "01a22405-9da8-7c93-bcfe-025abd6c4ad6",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a20c80-b734-748a-b299-879ea19be681",
      "reviewed_at": "2026-11-28T21:17:57.532338+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T21:17:57.532338+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```

## Findings

The evidence for each finding, against the contract.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22404-d57c-7a8a-85d2-fd8b4583732d",
      "created_at": "2026-11-28T21:17:57.532338+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T18.toml",
        "coverage_record": "docs/evidence/v2-coverage.json (stale; build-v2-coverage.py --check exits 1)",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "e2e_specs": "apps/web/e2e/",
        "manifest": "acceptance/programme/T18.toml",
        "old_review": "docs/evidence/rework/T18.json (verdict red, generated 2026-11-24T21:07:28Z)",
        "route_table": "apps/web/src/app.rs",
        "sha": "74d8925966045cbefe2d6e7fa8c3cb062f1092f3",
        "snapshot": "/tmp/conv526-w1-snap/data"
      },
      "findings": "This retrospective Phase-G review records the level consistent for T18 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The project has no prior Phase-G review row in the snapshot, so the old verdict is the project-acceptance record docs/evidence/rework/T18.json generated 2026-11-24T21:07:28Z, verdict red: its fifteen-check manifest acceptance/programme/T18.toml failed on the baseline, contract, review, WSJF, demo-credit, product-finding, coverage, artefact-standard and rework-resolution checks and passed only the project-active, waiver, PI-cadence, PI-plan, PI-objective and lessons checks. That red record measures the pre-rework state and is the reason this pack exists; it is not evidence that the delivered screens are wrong. The delivered construction is real: apps/web/src/app.rs registers /portfolio, /portfolio/:programme_id, /programme, /organisation, /procedures, /authoring, /plan, /improve, /operations, /execution, /design/adm and /tools, with /tools and /design/adm rendering ToolsGate and AdmGate; apps/web/e2e carries shell, portfolio, programme, organisation, procedures, authoring, plan, improve, operations, execution and admin specs; and issues #559, #562, #563, #564 and #629 are closed. The remaining limits are explicit: issue #565 (T18-4) and issue #566 (T18-5) are open and issue #630 (T18-3c) is blocked; Tools has no destination spec and the architecture destination has no `adm.spec.ts` (the existing `admin.spec.ts` covers /settings/admin, not the ADM rail); docs/evidence/v2-coverage.json is stale, reporting seven destination rows as exists and four as extend (Architecture, Improve, Operations, Tools) while build-v2-coverage.py --check exits 1; the T12 organisation loop has no spec; and no project baseline, delivery contract, Phase-G review, project-brief, inception-analysis, architecture-design or evidence output was published before this pack. The level is consistent, not compliant or conformant: the evidence supports that the project is active and its construction has advanced, but it does not support the \u00a712 gate, which is why this pack supplies the governance record and closes nothing.",
      "id": "01a22405-9da8-7c93-bcfe-025abd6c4ad6",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a20c80-b734-748a-b299-879ea19be681",
      "reviewed_at": "2026-11-28T21:17:57.532338+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T21:17:57.532338+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22404-d57c-7a8a-85d2-fd8b4583732d",
      "created_at": "2026-11-28T21:17:57.532338+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T18.toml",
        "coverage_record": "docs/evidence/v2-coverage.json (stale; build-v2-coverage.py --check exits 1)",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "e2e_specs": "apps/web/e2e/",
        "manifest": "acceptance/programme/T18.toml",
        "old_review": "docs/evidence/rework/T18.json (verdict red, generated 2026-11-24T21:07:28Z)",
        "route_table": "apps/web/src/app.rs",
        "sha": "74d8925966045cbefe2d6e7fa8c3cb062f1092f3",
        "snapshot": "/tmp/conv526-w1-snap/data"
      },
      "findings": "This retrospective Phase-G review records the level consistent for T18 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The project has no prior Phase-G review row in the snapshot, so the old verdict is the project-acceptance record docs/evidence/rework/T18.json generated 2026-11-24T21:07:28Z, verdict red: its fifteen-check manifest acceptance/programme/T18.toml failed on the baseline, contract, review, WSJF, demo-credit, product-finding, coverage, artefact-standard and rework-resolution checks and passed only the project-active, waiver, PI-cadence, PI-plan, PI-objective and lessons checks. That red record measures the pre-rework state and is the reason this pack exists; it is not evidence that the delivered screens are wrong. The delivered construction is real: apps/web/src/app.rs registers /portfolio, /portfolio/:programme_id, /programme, /organisation, /procedures, /authoring, /plan, /improve, /operations, /execution, /design/adm and /tools, with /tools and /design/adm rendering ToolsGate and AdmGate; apps/web/e2e carries shell, portfolio, programme, organisation, procedures, authoring, plan, improve, operations, execution and admin specs; and issues #559, #562, #563, #564 and #629 are closed. The remaining limits are explicit: issue #565 (T18-4) and issue #566 (T18-5) are open and issue #630 (T18-3c) is blocked; Tools has no destination spec and the architecture destination has no `adm.spec.ts` (the existing `admin.spec.ts` covers /settings/admin, not the ADM rail); docs/evidence/v2-coverage.json is stale, reporting seven destination rows as exists and four as extend (Architecture, Improve, Operations, Tools) while build-v2-coverage.py --check exits 1; the T12 organisation loop has no spec; and no project baseline, delivery contract, Phase-G review, project-brief, inception-analysis, architecture-design or evidence output was published before this pack. The level is consistent, not compliant or conformant: the evidence supports that the project is active and its construction has advanced, but it does not support the \u00a712 gate, which is why this pack supplies the governance record and closes nothing.",
      "id": "01a22405-9da8-7c93-bcfe-025abd6c4ad6",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a20c80-b734-748a-b299-879ea19be681",
      "reviewed_at": "2026-11-28T21:17:57.532338+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T21:17:57.532338+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```

## Waivers

Each accepted deviation with its owner, reason, cost, risk and reassessment date.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "kind": "waiver_status",
      "title": "None recorded \u2014 0 waivers for this project",
      "waivers": 0
    }
  ],
  "source": "computed:waiver_status"
}
```

## Decision

The outcome and the conditions that attach to it.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "conditions": "none recorded",
      "decision": "consistent",
      "findings": "This retrospective Phase-G review records the level consistent for T18 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The project has no prior Phase-G review row in the snapshot, so the old verdict is the project-acceptance record docs/evidence/rework/T18.json generated 2026-11-24T21:07:28Z, verdict red: its fifteen-check manifest acceptance/programme/T18.toml failed on the baseline, contract, review, WSJF, demo-credit, product-finding, coverage, artefact-standard and rework-resolution checks and passed only the project-active, waiver, PI-cadence, PI-plan, PI-objective and lessons checks. That red record measures the pre-rework state and is the reason this pack exists; it is not evidence that the delivered screens are wrong. The delivered construction is real: apps/web/src/app.rs registers /portfolio, /portfolio/:programme_id, /programme, /organisation, /procedures, /authoring, /plan, /improve, /operations, /execution, /design/adm and /tools, with /tools and /design/adm rendering ToolsGate and AdmGate; apps/web/e2e carries shell, portfolio, programme, organisation, procedures, authoring, plan, improve, operations, execution and admin specs; and issues #559, #562, #563, #564 and #629 are closed. The remaining limits are explicit: issue #565 (T18-4) and issue #566 (T18-5) are open and issue #630 (T18-3c) is blocked; Tools has no destination spec and the architecture destination has no `adm.spec.ts` (the existing `admin.spec.ts` covers /settings/admin, not the ADM rail); docs/evidence/v2-coverage.json is stale, reporting seven destination rows as exists and four as extend (Architecture, Improve, Operations, Tools) while build-v2-coverage.py --check exits 1; the T12 organisation loop has no spec; and no project baseline, delivery contract, Phase-G review, project-brief, inception-analysis, architecture-design or evidence output was published before this pack. The level is consistent, not compliant or conformant: the evidence supports that the project is active and its construction has advanced, but it does not support the \u00a712 gate, which is why this pack supplies the governance record and closes nothing.",
      "id": "01a22405-9da8-7c93-bcfe-025abd6c4ad6",
      "kind": "governing_review",
      "level": "consistent",
      "phase_h_outcome": null,
      "reviewed_at": "2026-11-28T21:17:57.532338+00:00",
      "reviewed_by_name": "conveyor-approver",
      "title": "governing review 01a22405-9da8-7c93-bcfe-025abd6c4ad6: consistent governs; phase-H outcome not recorded (a phase-G decision is its level)"
    }
  ],
  "source": "computed:governing_review"
}
```

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22404-d57c-7a8a-85d2-fd8b4583732d",
      "created_at": "2026-11-28T21:17:57.532338+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T18.toml",
        "coverage_record": "docs/evidence/v2-coverage.json (stale; build-v2-coverage.py --check exits 1)",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "e2e_specs": "apps/web/e2e/",
        "manifest": "acceptance/programme/T18.toml",
        "old_review": "docs/evidence/rework/T18.json (verdict red, generated 2026-11-24T21:07:28Z)",
        "route_table": "apps/web/src/app.rs",
        "sha": "74d8925966045cbefe2d6e7fa8c3cb062f1092f3",
        "snapshot": "/tmp/conv526-w1-snap/data"
      },
      "findings": "This retrospective Phase-G review records the level consistent for T18 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The project has no prior Phase-G review row in the snapshot, so the old verdict is the project-acceptance record docs/evidence/rework/T18.json generated 2026-11-24T21:07:28Z, verdict red: its fifteen-check manifest acceptance/programme/T18.toml failed on the baseline, contract, review, WSJF, demo-credit, product-finding, coverage, artefact-standard and rework-resolution checks and passed only the project-active, waiver, PI-cadence, PI-plan, PI-objective and lessons checks. That red record measures the pre-rework state and is the reason this pack exists; it is not evidence that the delivered screens are wrong. The delivered construction is real: apps/web/src/app.rs registers /portfolio, /portfolio/:programme_id, /programme, /organisation, /procedures, /authoring, /plan, /improve, /operations, /execution, /design/adm and /tools, with /tools and /design/adm rendering ToolsGate and AdmGate; apps/web/e2e carries shell, portfolio, programme, organisation, procedures, authoring, plan, improve, operations, execution and admin specs; and issues #559, #562, #563, #564 and #629 are closed. The remaining limits are explicit: issue #565 (T18-4) and issue #566 (T18-5) are open and issue #630 (T18-3c) is blocked; Tools has no destination spec and the architecture destination has no `adm.spec.ts` (the existing `admin.spec.ts` covers /settings/admin, not the ADM rail); docs/evidence/v2-coverage.json is stale, reporting seven destination rows as exists and four as extend (Architecture, Improve, Operations, Tools) while build-v2-coverage.py --check exits 1; the T12 organisation loop has no spec; and no project baseline, delivery contract, Phase-G review, project-brief, inception-analysis, architecture-design or evidence output was published before this pack. The level is consistent, not compliant or conformant: the evidence supports that the project is active and its construction has advanced, but it does not support the \u00a712 gate, which is why this pack supplies the governance record and closes nothing.",
      "id": "01a22405-9da8-7c93-bcfe-025abd6c4ad6",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a20c80-b734-748a-b299-879ea19be681",
      "reviewed_at": "2026-11-28T21:17:57.532338+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T21:17:57.532338+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```
