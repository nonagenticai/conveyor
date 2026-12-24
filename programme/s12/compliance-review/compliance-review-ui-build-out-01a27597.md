---
document_id: "01a27597-fb43-713e-9232-88c89312b269"
version: 1
title: "Compliance Review — UI build-out"
project: "S12"
unit: "artefact:S12:compliance-review:e24569978e8660ac"
category: "compliance-review"
published_at: "2026-12-14T17:42:08.691491+00:00"
---

# Compliance Review — UI build-out

## Relationship

Exactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22b5a-934e-7e56-b818-034eb537bd5d",
      "created_at": "2026-11-30T07:30:05.164591+00:00",
      "evidence": {
        "audit": "the per-spec empty/error/happy table read at 9ef678e0f (the audit begun in #965)",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "harness": "apps/web/playwright.config.ts; oidc.setup.ts",
        "manifest": "acceptance/programme/S12.toml",
        "parity": "scripts/check-parity.py --require-native \u2014 signed, 1300 rows, native map present",
        "sha": "3b18ffbd6e910c8402fe31ba7d2e5cf767d4b753",
        "suite": "apps/web/e2e/*.spec.ts (52 files at 9ef678e0f; 22 for the declared screens)"
      },
      "findings": [
        {
          "code": "PG-1",
          "note": "The gate's coverage half is met: the parity contract is signed and its native map present; check-parity --require-native is green."
        },
        {
          "code": "PG-2",
          "note": "The gate's state half is met at `9ef678e0f`: #965 (PR #973) repaired the three happy-path-only specs, the six missing an empty state, the two missing a rendered refusal and added screen 16's dedicated eval-run.spec.ts. Four empty tests are dev-auth-gated \u2014 the gate command's own mode."
        },
        {
          "code": "PG-3",
          "note": "The record's closed row has no published closure review and no declared closure outputs; this pack authors the closure and its review, and the factory's steps 3/8/11 declare, publish and decide them."
        }
      ],
      "id": "01a22b5c-66cd-7d6c-a741-e4f9339e9778",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "reviewed_at": "2026-11-30T07:30:05.164591+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T07:30:05.164591+00:00",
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
      "contract_id": "01a22b5a-934e-7e56-b818-034eb537bd5d",
      "created_at": "2026-11-30T07:30:05.164591+00:00",
      "evidence": {
        "audit": "the per-spec empty/error/happy table read at 9ef678e0f (the audit begun in #965)",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "harness": "apps/web/playwright.config.ts; oidc.setup.ts",
        "manifest": "acceptance/programme/S12.toml",
        "parity": "scripts/check-parity.py --require-native \u2014 signed, 1300 rows, native map present",
        "sha": "3b18ffbd6e910c8402fe31ba7d2e5cf767d4b753",
        "suite": "apps/web/e2e/*.spec.ts (52 files at 9ef678e0f; 22 for the declared screens)"
      },
      "findings": [
        {
          "code": "PG-1",
          "note": "The gate's coverage half is met: the parity contract is signed and its native map present; check-parity --require-native is green."
        },
        {
          "code": "PG-2",
          "note": "The gate's state half is met at `9ef678e0f`: #965 (PR #973) repaired the three happy-path-only specs, the six missing an empty state, the two missing a rendered refusal and added screen 16's dedicated eval-run.spec.ts. Four empty tests are dev-auth-gated \u2014 the gate command's own mode."
        },
        {
          "code": "PG-3",
          "note": "The record's closed row has no published closure review and no declared closure outputs; this pack authors the closure and its review, and the factory's steps 3/8/11 declare, publish and decide them."
        }
      ],
      "id": "01a22b5c-66cd-7d6c-a741-e4f9339e9778",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "reviewed_at": "2026-11-30T07:30:05.164591+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T07:30:05.164591+00:00",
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
      "contract_id": "01a22b5a-934e-7e56-b818-034eb537bd5d",
      "created_at": "2026-11-30T07:30:05.164591+00:00",
      "evidence": {
        "audit": "the per-spec empty/error/happy table read at 9ef678e0f (the audit begun in #965)",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "harness": "apps/web/playwright.config.ts; oidc.setup.ts",
        "manifest": "acceptance/programme/S12.toml",
        "parity": "scripts/check-parity.py --require-native \u2014 signed, 1300 rows, native map present",
        "sha": "3b18ffbd6e910c8402fe31ba7d2e5cf767d4b753",
        "suite": "apps/web/e2e/*.spec.ts (52 files at 9ef678e0f; 22 for the declared screens)"
      },
      "findings": [
        {
          "code": "PG-1",
          "note": "The gate's coverage half is met: the parity contract is signed and its native map present; check-parity --require-native is green."
        },
        {
          "code": "PG-2",
          "note": "The gate's state half is met at `9ef678e0f`: #965 (PR #973) repaired the three happy-path-only specs, the six missing an empty state, the two missing a rendered refusal and added screen 16's dedicated eval-run.spec.ts. Four empty tests are dev-auth-gated \u2014 the gate command's own mode."
        },
        {
          "code": "PG-3",
          "note": "The record's closed row has no published closure review and no declared closure outputs; this pack authors the closure and its review, and the factory's steps 3/8/11 declare, publish and decide them."
        }
      ],
      "id": "01a22b5c-66cd-7d6c-a741-e4f9339e9778",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "reviewed_at": "2026-11-30T07:30:05.164591+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T07:30:05.164591+00:00",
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
      "contract_id": "01a22b5a-934e-7e56-b818-034eb537bd5d",
      "created_at": "2026-11-30T07:30:05.164591+00:00",
      "evidence": {
        "audit": "the per-spec empty/error/happy table read at 9ef678e0f (the audit begun in #965)",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "harness": "apps/web/playwright.config.ts; oidc.setup.ts",
        "manifest": "acceptance/programme/S12.toml",
        "parity": "scripts/check-parity.py --require-native \u2014 signed, 1300 rows, native map present",
        "sha": "3b18ffbd6e910c8402fe31ba7d2e5cf767d4b753",
        "suite": "apps/web/e2e/*.spec.ts (52 files at 9ef678e0f; 22 for the declared screens)"
      },
      "findings": [
        {
          "code": "PG-1",
          "note": "The gate's coverage half is met: the parity contract is signed and its native map present; check-parity --require-native is green."
        },
        {
          "code": "PG-2",
          "note": "The gate's state half is met at `9ef678e0f`: #965 (PR #973) repaired the three happy-path-only specs, the six missing an empty state, the two missing a rendered refusal and added screen 16's dedicated eval-run.spec.ts. Four empty tests are dev-auth-gated \u2014 the gate command's own mode."
        },
        {
          "code": "PG-3",
          "note": "The record's closed row has no published closure review and no declared closure outputs; this pack authors the closure and its review, and the factory's steps 3/8/11 declare, publish and decide them."
        }
      ],
      "id": "01a22b5c-66cd-7d6c-a741-e4f9339e9778",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "reviewed_at": "2026-11-30T07:30:05.164591+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T07:30:05.164591+00:00",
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
      "findings": [
        {
          "code": "PG-1",
          "note": "The gate's coverage half is met: the parity contract is signed and its native map present; check-parity --require-native is green."
        },
        {
          "code": "PG-2",
          "note": "The gate's state half is met at `9ef678e0f`: #965 (PR #973) repaired the three happy-path-only specs, the six missing an empty state, the two missing a rendered refusal and added screen 16's dedicated eval-run.spec.ts. Four empty tests are dev-auth-gated \u2014 the gate command's own mode."
        },
        {
          "code": "PG-3",
          "note": "The record's closed row has no published closure review and no declared closure outputs; this pack authors the closure and its review, and the factory's steps 3/8/11 declare, publish and decide them."
        }
      ],
      "id": "01a22b5c-66cd-7d6c-a741-e4f9339e9778",
      "kind": "governing_review",
      "level": "consistent",
      "phase_h_outcome": null,
      "reviewed_at": "2026-11-30T07:30:05.164591+00:00",
      "reviewed_by_name": "conveyor-approver",
      "title": "governing review 01a22b5c-66cd-7d6c-a741-e4f9339e9778: consistent governs; phase-H outcome not recorded (a phase-G decision is its level)"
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
      "contract_id": "01a22b5a-934e-7e56-b818-034eb537bd5d",
      "created_at": "2026-11-30T07:30:05.164591+00:00",
      "evidence": {
        "audit": "the per-spec empty/error/happy table read at 9ef678e0f (the audit begun in #965)",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "harness": "apps/web/playwright.config.ts; oidc.setup.ts",
        "manifest": "acceptance/programme/S12.toml",
        "parity": "scripts/check-parity.py --require-native \u2014 signed, 1300 rows, native map present",
        "sha": "3b18ffbd6e910c8402fe31ba7d2e5cf767d4b753",
        "suite": "apps/web/e2e/*.spec.ts (52 files at 9ef678e0f; 22 for the declared screens)"
      },
      "findings": [
        {
          "code": "PG-1",
          "note": "The gate's coverage half is met: the parity contract is signed and its native map present; check-parity --require-native is green."
        },
        {
          "code": "PG-2",
          "note": "The gate's state half is met at `9ef678e0f`: #965 (PR #973) repaired the three happy-path-only specs, the six missing an empty state, the two missing a rendered refusal and added screen 16's dedicated eval-run.spec.ts. Four empty tests are dev-auth-gated \u2014 the gate command's own mode."
        },
        {
          "code": "PG-3",
          "note": "The record's closed row has no published closure review and no declared closure outputs; this pack authors the closure and its review, and the factory's steps 3/8/11 declare, publish and decide them."
        }
      ],
      "id": "01a22b5c-66cd-7d6c-a741-e4f9339e9778",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "reviewed_at": "2026-11-30T07:30:05.164591+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T07:30:05.164591+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```
