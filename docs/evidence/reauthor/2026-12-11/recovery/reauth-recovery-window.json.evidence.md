# Re-author governance outputs — the governed batch

Every write this run made through `scripts/programme-record.py` (the deployed engine's operator path: ssh + `conveyor admin action invoke`, as the tenant's service actor) and the row each write read back.

```
== write: documents.compose ==
{
  "body": "# Conformance ledger v3 \u2014 accepted (U5a)\n\n## Context\n\nThe U5a batch of the #526 retrospective rework ran the MSP/TOGAF conformance audit against a live snapshot. The audit instrument is `scripts/audit-programme-conformance.py` against the rules in `governance/conformance.json`; its strict gate treats the ledger header as the acceptance \u2014 \"a baseline without one is a list, not an accepted record\" \u2014 and requires the header to name who accepted the ledger, who approved it, the acceptance document, the delegation and the snapshot. The prior register, taken at snapshot `a33e6562`, carried 22 P0 gaps, 131 P1 gaps and 12 P2 gaps. The batch's own 12 entries (1 P0 + 11 P1) sat in the register. The U5a act regenerated the ledger from the live snapshot at `main@5dfd3fa0` and accepted it.\n\n## Decision\n\nThe conformance ledger v3 is accepted: 146 P0/P1 entries \u2014 27 P0 and 119 P1 \u2014 taken from the live snapshot at `main@5dfd3fa0` (manifest sha256 `a71ec6ab\u2026`, 170 outputs). Every entry carries disposition `rework`, owner `programme owner` and expiry `2027-02-18`, with the reason \"accepted in the U5a ledger act (2026-11-21); rework before 2027-02-18 under the standing delegation\". The ledger header records `accepted_at` 2026-11-21T11:08:14Z, `accepted_by` conveyor-e2e, `approver` conveyor-approver, `acceptance_ref` `01a1fdca-949a-7129-ab76-e6f7868826be` and `delegation_ref` `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`. The strict audit is green at the accepting commit.\n\n## Consequences\n\nThe committed ledger is the acceptance baseline. The strict gate fails on a P0/P1 gap the ledger does not carry, on a gap whose severity worsens, and on an entry with no owner, no valid disposition or a past expiry. The entries are dispositions to rework, not fixes: the batch's own 12 entries are deleted as P9 fixes them, the new SAFe rules add honest entries, and the viability gate requires the unwaived count at zero. Each entry expires 2027-02-18, so the acceptance is time-bound and must be renewed or burned down.\n\n## Evidence\n\n- Commit `3f55f29068` (\"#526 U5a: the lifecycle reads back; the ledger accepted\") records: \"Conformance ledger v3: 146 P0/P1 entries from the live snapshot at main@5dfd3fa0, accepted by conveyor-e2e under the standing delegation (document 01a1fdca-949a-7129-ab76-e6f7868826be); strict audit green.\"\n- `docs/evidence/conformance-baseline.json` at that commit is version 3 with the header above and the snapshot block (`git_sha` `5dfd3fa0`, `generated_at` 2026-11-21T11:06:22Z, `manifest_sha256` `a71ec6abd972908e6a23439eadec713848ec519d9c216706aa70939847fa382c`, `outputs` 170).\n- The gap register at the same commit (`docs/evidence/conformance-gap-register.md`) reads P0 27, P1 119, P2 3.\n- Issue #526's P1a row records \"ledger v3 committed: 146 P0/P1 (27 P0/119 P1), accepted by conveyor-e2e under delegation 01a1fb9f\u2026 (acceptance 01a1fdca\u2026), strict green\"; its Plan / audit source names the adopted rework plan (2026-11-21), U5a row, and the instrument files.\n- The information strategy composed 2026-12-04 from the programme record lists the document: \"| Conformance ledger v3 \u2014 accepted (U5a) | decision | 526 | 01a1fdca-949a-7129-ab76-e6f7868826be |\" (`docs/evidence/asset-authoring/p0/journal.jsonl`, `governed_assets.compose` entry).\n\n## Links\n\n- Issue #526; audit instrument `scripts/audit-programme-conformance.py`; standard `governance/conformance.json`.\n- Ledger `docs/evidence/conformance-baseline.json` (version 3 at commit `3f55f29068`); gap register `docs/evidence/conformance-gap-register.md` (same commit).\n- `docs/evidence/record/inputs/programme/compose-programme-strategies.json`; `docs/evidence/asset-authoring/p0/journal.jsonl`.\n- Acceptance document: `01a1fdca-949a-7129-ab76-e6f7868826be` (this document).\n\n## Gap\n\n- The original body was never committed. Its recorded identity is sha256 `71659846bc6780e283f8cba80639b9b62fd74ed21b2e3af8eb4331601821af0c`, 2552 bytes, status 200, as read at commit `9150ff2a49` and recorded 2026-12-10 (`docs/evidence/claims.json`). This body was authored 2026-12-11 from the recorded facts above; it is not a recovery of those bytes.\n- The record carries no authored narrative beyond the ledger header, the per-entry reasons, the commit message and the #526 rows; no alternatives discussion is recorded, so none is stated.\n- The repository's current `docs/evidence/conformance-baseline.json` has since been re-accepted (2026-12-07, acceptance ref \"#1725 (M5T S14; a shrink-only ratchet: the two T20 entries resolved at the main merge)\"); the U5a acceptance recorded here is historical.\n",
  "card_id": null,
  "category": "decision",
  "content_hash": "4a3922f44505643401889dc141725aebd813e5713b46a519813373cf727d32b9",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T17:12:03.491803Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a26617-2901-7136-8d0b-f16b34dddbe2",
  "kind": "document",
  "meta": {
    "category": "decision",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "decision",
      "claim_id": "output:01a1fdca-949a-7129-ab76-e6f7868826be",
      "document_id": "01a1fdca-949a-7129-ab76-e6f7868826be",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/recovery/bodies/01a1fdca-949a-7129-ab76-e6f7868826be.md",
        "rationale": "authored 2026-12-11 from recorded facts; the original body was never committed",
        "sha256": "4a3922f44505643401889dc141725aebd813e5713b46a519813373cf727d32b9",
        "source": "commit 3f55f29068; docs/evidence/conformance-baseline.json (v3 at that commit); docs/evidence/conformance-gap-register.md (same commit); issue #526 body (P1a ledger row, plan/audit source); docs/evidence/asset-authoring/p0/journal.jsonl; docs/evidence/record/inputs/programme/compose-programme-strategies.json"
      },
      "sha256": "4a3922f44505643401889dc141725aebd813e5713b46a519813373cf727d32b9"
    },
    "sha256": "4a3922f44505643401889dc141725aebd813e5713b46a519813373cf727d32b9",
    "size_bytes": 4586,
    "unit": "526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4586,
  "status": "active",
  "title": "Conformance ledger v3 \u2014 accepted (U5a)",
  "unit": "526",
  "updated_at": "2026-12-11T17:12:03.491803Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Conformance ledger v3 \u2014 accepted (U5a)\n\n## Context\n\nThe U5a batch of the #526 retrospective rework ran the MSP/TOGAF conformance audit against a live snapshot. The audit instrument is `scripts/audit-programme-conformance.py` against the rules in `governance/conformance.json`; its strict gate treats the ledger header as the acceptance \u2014 \"a baseline without one is a list, not an accepted record\" \u2014 and requires the header to name who accepted the ledger, who approved it, the acceptance document, the delegation and the snapshot. The prior register, taken at snapshot `a33e6562`, carried 22 P0 gaps, 131 P1 gaps and 12 P2 gaps. The batch's own 12 entries (1 P0 + 11 P1) sat in the register. The U5a act regenerated the ledger from the live snapshot at `main@5dfd3fa0` and accepted it.\n\n## Decision\n\nThe conformance ledger v3 is accepted: 146 P0/P1 entries \u2014 27 P0 and 119 P1 \u2014 taken from the live snapshot at `main@5dfd3fa0` (manifest sha256 `a71ec6ab\u2026`, 170 outputs). Every entry carries disposition `rework`, owner `programme owner` and expiry `2027-02-18`, with the reason \"accepted in the U5a ledger act (2026-11-21); rework before 2027-02-18 under the standing delegation\". The ledger header records `accepted_at` 2026-11-21T11:08:14Z, `accepted_by` conveyor-e2e, `approver` conveyor-approver, `acceptance_ref` `01a1fdca-949a-7129-ab76-e6f7868826be` and `delegation_ref` `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`. The strict audit is green at the accepting commit.\n\n## Consequences\n\nThe committed ledger is the acceptance baseline. The strict gate fails on a P0/P1 gap the ledger does not carry, on a gap whose severity worsens, and on an entry with no owner, no valid disposition or a past expiry. The entries are dispositions to rework, not fixes: the batch's own 12 entries are deleted as P9 fixes them, the new SAFe rules add honest entries, and the viability gate requires the unwaived count at zero. Each entry expires 2027-02-18, so the acceptance is time-bound and must be renewed or burned down.\n\n## Evidence\n\n- Commit `3f55f29068` (\"#526 U5a: the lifecycle reads back; the ledger accepted\") records: \"Conformance ledger v3: 146 P0/P1 entries from the live snapshot at main@5dfd3fa0, accepted by conveyor-e2e under the standing delegation (document 01a1fdca-949a-7129-ab76-e6f7868826be); strict audit green.\"\n- `docs/evidence/conformance-baseline.json` at that commit is version 3 with the header above and the snapshot block (`git_sha` `5dfd3fa0`, `generated_at` 2026-11-21T11:06:22Z, `manifest_sha256` `a71ec6abd972908e6a23439eadec713848ec519d9c216706aa70939847fa382c`, `outputs` 170).\n- The gap register at the same commit (`docs/evidence/conformance-gap-register.md`) reads P0 27, P1 119, P2 3.\n- Issue #526's P1a row records \"ledger v3 committed: 146 P0/P1 (27 P0/119 P1), accepted by conveyor-e2e under delegation 01a1fb9f\u2026 (acceptance 01a1fdca\u2026), strict green\"; its Plan / audit source names the adopted rework plan (2026-11-21), U5a row, and the instrument files.\n- The information strategy composed 2026-12-04 from the programme record lists the document: \"| Conformance ledger v3 \u2014 accepted (U5a) | decision | 526 | 01a1fdca-949a-7129-ab76-e6f7868826be |\" (`docs/evidence/asset-authoring/p0/journal.jsonl`, `governed_assets.compose` entry).\n\n## Links\n\n- Issue #526; audit instrument `scripts/audit-programme-conformance.py`; standard `governance/conformance.json`.\n- Ledger `docs/evidence/conformance-baseline.json` (version 3 at commit `3f55f29068`); gap register `docs/evidence/conformance-gap-register.md` (same commit).\n- `docs/evidence/record/inputs/programme/compose-programme-strategies.json`; `docs/evidence/asset-authoring/p0/journal.jsonl`.\n- Acceptance document: `01a1fdca-949a-7129-ab76-e6f7868826be` (this document).\n\n## Gap\n\n- The original body was never committed. Its recorded identity is sha256 `71659846bc6780e283f8cba80639b9b62fd74ed21b2e3af8eb4331601821af0c`, 2552 bytes, status 200, as read at commit `9150ff2a49` and recorded 2026-12-10 (`docs/evidence/claims.json`). This body was authored 2026-12-11 from the recorded facts above; it is not a recovery of those bytes.\n- The record carries no authored narrative beyond the ledger header, the per-entry reasons, the commit message and the #526 rows; no alternatives discussion is recorded, so none is stated.\n- The repository's current `docs/evidence/conformance-baseline.json` has since been re-accepted (2026-12-07, acceptance ref \"#1725 (M5T S14; a shrink-only ratchet: the two T20 entries resolved at the main merge)\"); the U5a acceptance recorded here is historical.\n",
  "card_id": null,
  "category": "decision",
  "content_hash": "4a3922f44505643401889dc141725aebd813e5713b46a519813373cf727d32b9",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T17:12:03.491803Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a26617-2901-7136-8d0b-f16b34dddbe2",
  "kind": "document",
  "meta": {
    "category": "decision",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "decision",
      "claim_id": "output:01a1fdca-949a-7129-ab76-e6f7868826be",
      "document_id": "01a1fdca-949a-7129-ab76-e6f7868826be",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/recovery/bodies/01a1fdca-949a-7129-ab76-e6f7868826be.md",
        "rationale": "authored 2026-12-11 from recorded facts; the original body was never committed",
        "sha256": "4a3922f44505643401889dc141725aebd813e5713b46a519813373cf727d32b9",
        "source": "commit 3f55f29068; docs/evidence/conformance-baseline.json (v3 at that commit); docs/evidence/conformance-gap-register.md (same commit); issue #526 body (P1a ledger row, plan/audit source); docs/evidence/asset-authoring/p0/journal.jsonl; docs/evidence/record/inputs/programme/compose-programme-strategies.json"
      },
      "sha256": "4a3922f44505643401889dc141725aebd813e5713b46a519813373cf727d32b9"
    },
    "sha256": "4a3922f44505643401889dc141725aebd813e5713b46a519813373cf727d32b9",
    "size_bytes": 4586,
    "unit": "526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4586,
  "status": "active",
  "title": "Conformance ledger v3 \u2014 accepted (U5a)",
  "unit": "526",
  "updated_at": "2026-12-11T17:12:03.491803Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Conformance ledger v3 \u2014 accepted (U5a)\n\n## Context\n\nThe U5a batch of the #526 retrospective rework ran the MSP/TOGAF conformance audit against a live snapshot. The audit instrument is `scripts/audit-programme-conformance.py` against the rules in `governance/conformance.json`; its strict gate treats the ledger header as the acceptance \u2014 \"a baseline without one is a list, not an accepted record\" \u2014 and requires the header to name who accepted the ledger, who approved it, the acceptance document, the delegation and the snapshot. The prior register, taken at snapshot `a33e6562`, carried 22 P0 gaps, 131 P1 gaps and 12 P2 gaps. The batch's own 12 entries (1 P0 + 11 P1) sat in the register. The U5a act regenerated the ledger from the live snapshot at `main@5dfd3fa0` and accepted it.\n\n## Decision\n\nThe conformance ledger v3 is accepted: 146 P0/P1 entries \u2014 27 P0 and 119 P1 \u2014 taken from the live snapshot at `main@5dfd3fa0` (manifest sha256 `a71ec6ab\u2026`, 170 outputs). Every entry carries disposition `rework`, owner `programme owner` and expiry `2027-02-18`, with the reason \"accepted in the U5a ledger act (2026-11-21); rework before 2027-02-18 under the standing delegation\". The ledger header records `accepted_at` 2026-11-21T11:08:14Z, `accepted_by` conveyor-e2e, `approver` conveyor-approver, `acceptance_ref` `01a1fdca-949a-7129-ab76-e6f7868826be` and `delegation_ref` `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`. The strict audit is green at the accepting commit.\n\n## Consequences\n\nThe committed ledger is the acceptance baseline. The strict gate fails on a P0/P1 gap the ledger does not carry, on a gap whose severity worsens, and on an entry with no owner, no valid disposition or a past expiry. The entries are dispositions to rework, not fixes: the batch's own 12 entries are deleted as P9 fixes them, the new SAFe rules add honest entries, and the viability gate requires the unwaived count at zero. Each entry expires 2027-02-18, so the acceptance is time-bound and must be renewed or burned down.\n\n## Evidence\n\n- Commit `3f55f29068` (\"#526 U5a: the lifecycle reads back; the ledger accepted\") records: \"Conformance ledger v3: 146 P0/P1 entries from the live snapshot at main@5dfd3fa0, accepted by conveyor-e2e under the standing delegation (document 01a1fdca-949a-7129-ab76-e6f7868826be); strict audit green.\"\n- `docs/evidence/conformance-baseline.json` at that commit is version 3 with the header above and the snapshot block (`git_sha` `5dfd3fa0`, `generated_at` 2026-11-21T11:06:22Z, `manifest_sha256` `a71ec6abd972908e6a23439eadec713848ec519d9c216706aa70939847fa382c`, `outputs` 170).\n- The gap register at the same commit (`docs/evidence/conformance-gap-register.md`) reads P0 27, P1 119, P2 3.\n- Issue #526's P1a row records \"ledger v3 committed: 146 P0/P1 (27 P0/119 P1), accepted by conveyor-e2e under delegation 01a1fb9f\u2026 (acceptance 01a1fdca\u2026), strict green\"; its Plan / audit source names the adopted rework plan (2026-11-21), U5a row, and the instrument files.\n- The information strategy composed 2026-12-04 from the programme record lists the document: \"| Conformance ledger v3 \u2014 accepted (U5a) | decision | 526 | 01a1fdca-949a-7129-ab76-e6f7868826be |\" (`docs/evidence/asset-authoring/p0/journal.jsonl`, `governed_assets.compose` entry).\n\n## Links\n\n- Issue #526; audit instrument `scripts/audit-programme-conformance.py`; standard `governance/conformance.json`.\n- Ledger `docs/evidence/conformance-baseline.json` (version 3 at commit `3f55f29068`); gap register `docs/evidence/conformance-gap-register.md` (same commit).\n- `docs/evidence/record/inputs/programme/compose-programme-strategies.json`; `docs/evidence/asset-authoring/p0/journal.jsonl`.\n- Acceptance document: `01a1fdca-949a-7129-ab76-e6f7868826be` (this document).\n\n## Gap\n\n- The original body was never committed. Its recorded identity is sha256 `71659846bc6780e283f8cba80639b9b62fd74ed21b2e3af8eb4331601821af0c`, 2552 bytes, status 200, as read at commit `9150ff2a49` and recorded 2026-12-10 (`docs/evidence/claims.json`). This body was authored 2026-12-11 from the recorded facts above; it is not a recovery of those bytes.\n- The record carries no authored narrative beyond the ledger header, the per-entry reasons, the commit message and the #526 rows; no alternatives discussion is recorded, so none is stated.\n- The repository's current `docs/evidence/conformance-baseline.json` has since been re-accepted (2026-12-07, acceptance ref \"#1725 (M5T S14; a shrink-only ratchet: the two T20 entries resolved at the main merge)\"); the U5a acceptance recorded here is historical.\n",
  "card_id": null,
  "category": "decision",
  "content_hash": "4a3922f44505643401889dc141725aebd813e5713b46a519813373cf727d32b9",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T17:12:03.491803Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a26617-2901-7136-8d0b-f16b34dddbe2",
  "kind": "document",
  "meta": {
    "category": "decision",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "decision",
      "claim_id": "output:01a1fdca-949a-7129-ab76-e6f7868826be",
      "document_id": "01a1fdca-949a-7129-ab76-e6f7868826be",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/recovery/bodies/01a1fdca-949a-7129-ab76-e6f7868826be.md",
        "rationale": "authored 2026-12-11 from recorded facts; the original body was never committed",
        "sha256": "4a3922f44505643401889dc141725aebd813e5713b46a519813373cf727d32b9",
        "source": "commit 3f55f29068; docs/evidence/conformance-baseline.json (v3 at that commit); docs/evidence/conformance-gap-register.md (same commit); issue #526 body (P1a ledger row, plan/audit source); docs/evidence/asset-authoring/p0/journal.jsonl; docs/evidence/record/inputs/programme/compose-programme-strategies.json"
      },
      "sha256": "4a3922f44505643401889dc141725aebd813e5713b46a519813373cf727d32b9"
    },
    "sha256": "4a3922f44505643401889dc141725aebd813e5713b46a519813373cf727d32b9",
    "size_bytes": 4586,
    "unit": "526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-11T17:12:06.658231Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4586,
  "status": "active",
  "title": "Conformance ledger v3 \u2014 accepted (U5a)",
  "unit": "526",
  "updated_at": "2026-12-11T17:12:06.658231Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Conformance ledger v3 \u2014 accepted (U5a)\n\n## Context\n\nThe U5a batch of the #526 retrospective rework ran the MSP/TOGAF conformance audit against a live snapshot. The audit instrument is `scripts/audit-programme-conformance.py` against the rules in `governance/conformance.json`; its strict gate treats the ledger header as the acceptance \u2014 \"a baseline without one is a list, not an accepted record\" \u2014 and requires the header to name who accepted the ledger, who approved it, the acceptance document, the delegation and the snapshot. The prior register, taken at snapshot `a33e6562`, carried 22 P0 gaps, 131 P1 gaps and 12 P2 gaps. The batch's own 12 entries (1 P0 + 11 P1) sat in the register. The U5a act regenerated the ledger from the live snapshot at `main@5dfd3fa0` and accepted it.\n\n## Decision\n\nThe conformance ledger v3 is accepted: 146 P0/P1 entries \u2014 27 P0 and 119 P1 \u2014 taken from the live snapshot at `main@5dfd3fa0` (manifest sha256 `a71ec6ab\u2026`, 170 outputs). Every entry carries disposition `rework`, owner `programme owner` and expiry `2027-02-18`, with the reason \"accepted in the U5a ledger act (2026-11-21); rework before 2027-02-18 under the standing delegation\". The ledger header records `accepted_at` 2026-11-21T11:08:14Z, `accepted_by` conveyor-e2e, `approver` conveyor-approver, `acceptance_ref` `01a1fdca-949a-7129-ab76-e6f7868826be` and `delegation_ref` `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`. The strict audit is green at the accepting commit.\n\n## Consequences\n\nThe committed ledger is the acceptance baseline. The strict gate fails on a P0/P1 gap the ledger does not carry, on a gap whose severity worsens, and on an entry with no owner, no valid disposition or a past expiry. The entries are dispositions to rework, not fixes: the batch's own 12 entries are deleted as P9 fixes them, the new SAFe rules add honest entries, and the viability gate requires the unwaived count at zero. Each entry expires 2027-02-18, so the acceptance is time-bound and must be renewed or burned down.\n\n## Evidence\n\n- Commit `3f55f29068` (\"#526 U5a: the lifecycle reads back; the ledger accepted\") records: \"Conformance ledger v3: 146 P0/P1 entries from the live snapshot at main@5dfd3fa0, accepted by conveyor-e2e under the standing delegation (document 01a1fdca-949a-7129-ab76-e6f7868826be); strict audit green.\"\n- `docs/evidence/conformance-baseline.json` at that commit is version 3 with the header above and the snapshot block (`git_sha` `5dfd3fa0`, `generated_at` 2026-11-21T11:06:22Z, `manifest_sha256` `a71ec6abd972908e6a23439eadec713848ec519d9c216706aa70939847fa382c`, `outputs` 170).\n- The gap register at the same commit (`docs/evidence/conformance-gap-register.md`) reads P0 27, P1 119, P2 3.\n- Issue #526's P1a row records \"ledger v3 committed: 146 P0/P1 (27 P0/119 P1), accepted by conveyor-e2e under delegation 01a1fb9f\u2026 (acceptance 01a1fdca\u2026), strict green\"; its Plan / audit source names the adopted rework plan (2026-11-21), U5a row, and the instrument files.\n- The information strategy composed 2026-12-04 from the programme record lists the document: \"| Conformance ledger v3 \u2014 accepted (U5a) | decision | 526 | 01a1fdca-949a-7129-ab76-e6f7868826be |\" (`docs/evidence/asset-authoring/p0/journal.jsonl`, `governed_assets.compose` entry).\n\n## Links\n\n- Issue #526; audit instrument `scripts/audit-programme-conformance.py`; standard `governance/conformance.json`.\n- Ledger `docs/evidence/conformance-baseline.json` (version 3 at commit `3f55f29068`); gap register `docs/evidence/conformance-gap-register.md` (same commit).\n- `docs/evidence/record/inputs/programme/compose-programme-strategies.json`; `docs/evidence/asset-authoring/p0/journal.jsonl`.\n- Acceptance document: `01a1fdca-949a-7129-ab76-e6f7868826be` (this document).\n\n## Gap\n\n- The original body was never committed. Its recorded identity is sha256 `71659846bc6780e283f8cba80639b9b62fd74ed21b2e3af8eb4331601821af0c`, 2552 bytes, status 200, as read at commit `9150ff2a49` and recorded 2026-12-10 (`docs/evidence/claims.json`). This body was authored 2026-12-11 from the recorded facts above; it is not a recovery of those bytes.\n- The record carries no authored narrative beyond the ledger header, the per-entry reasons, the commit message and the #526 rows; no alternatives discussion is recorded, so none is stated.\n- The repository's current `docs/evidence/conformance-baseline.json` has since been re-accepted (2026-12-07, acceptance ref \"#1725 (M5T S14; a shrink-only ratchet: the two T20 entries resolved at the main merge)\"); the U5a acceptance recorded here is historical.\n",
  "card_id": null,
  "category": "decision",
  "content_hash": "4a3922f44505643401889dc141725aebd813e5713b46a519813373cf727d32b9",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T17:12:03.491803Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a26617-2901-7136-8d0b-f16b34dddbe2",
  "kind": "document",
  "meta": {
    "category": "decision",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "decision",
      "claim_id": "output:01a1fdca-949a-7129-ab76-e6f7868826be",
      "document_id": "01a1fdca-949a-7129-ab76-e6f7868826be",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/recovery/bodies/01a1fdca-949a-7129-ab76-e6f7868826be.md",
        "rationale": "authored 2026-12-11 from recorded facts; the original body was never committed",
        "sha256": "4a3922f44505643401889dc141725aebd813e5713b46a519813373cf727d32b9",
        "source": "commit 3f55f29068; docs/evidence/conformance-baseline.json (v3 at that commit); docs/evidence/conformance-gap-register.md (same commit); issue #526 body (P1a ledger row, plan/audit source); docs/evidence/asset-authoring/p0/journal.jsonl; docs/evidence/record/inputs/programme/compose-programme-strategies.json"
      },
      "sha256": "4a3922f44505643401889dc141725aebd813e5713b46a519813373cf727d32b9"
    },
    "sha256": "4a3922f44505643401889dc141725aebd813e5713b46a519813373cf727d32b9",
    "size_bytes": 4586,
    "unit": "526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-11T17:12:06.658231Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4586,
  "status": "active",
  "title": "Conformance ledger v3 \u2014 accepted (U5a)",
  "unit": "526",
  "updated_at": "2026-12-11T17:12:06.658231Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-11T17:12:09.815337Z",
  "decisions": [],
  "description": "Re-author the decision output 01a1fdca-949a-7129-ab76-e6f7868826be as a new version with the same body (sha256 4a3922f44505), then publish 01a26617-2901-7136-8d0b-f16b34dddbe2 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a26617-423e-7ee9-9fa9-85b4a868d621",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a26617-2901-7136-8d0b-f16b34dddbe2",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a26617-2901-7136-8d0b-f16b34dddbe2",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-11T17:12:09.815337Z",
  "decisions": [],
  "description": "Re-author the decision output 01a1fdca-949a-7129-ab76-e6f7868826be as a new version with the same body (sha256 4a3922f44505), then publish 01a26617-2901-7136-8d0b-f16b34dddbe2 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a26617-423e-7ee9-9fa9-85b4a868d621",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a26617-2901-7136-8d0b-f16b34dddbe2",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a26617-2901-7136-8d0b-f16b34dddbe2",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Statement of Architecture Work \u2014 P0 programme definition (retrospective, 2026-11-26)\n\n## Assignment\n\nRework P0 by the reconstituted TOGAF and MSP lifecycle: author the 15 mandatory artefacts (the seven A\u2013D rows the record already carries and the eight E\u2013H rows this rework adds), the four Phase-E category documents, the five register kinds, the delivery contract, the WBS deliverable and the Phase-G review, then re-close the project through the one gate and republish the 21 declared outputs. The work is retrospective and dated 2026-11-26.\n\n## Scope\n\nThe definition set on the programme record: 21 output categories, the 15-artefact architecture set, the benefits map and the seven benefit profiles, the tranche plan and the governance records. The record already carries the SoAW `01a1fdd2-5041-7f80-8032-3305751d498c`, the delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b`, the approved scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc` and the compliant review `01a1fdd7-8227-7441-8f43-385bd3e186fa`; the rework adds the E\u2013H set and the documents and registers the standard requires.\n\n## Responsibilities\n\nThe programme architect authors the set under the #526 delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the Architecture Board reviews the A\u2013D artefacts and the delivery contract. The requester `01a1e607-17d9-77d3-98d3-a43a87c4633d` and the approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545` are distinct, and the closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda` is decided by an approver other than its requester.\n\n## Acceptance criteria\n\nscripts/verify-project.py --project P0 on a fresh snapshot is green with zero failures, the strict conformance audit carries no P0/P1 entry for P0, the closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda` is decided by a distinct approver, and every one of the 21 declared outputs is published.\n\n## Contract\n\nBuilt on the approved scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc` and complemented by the delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b` approved by board decision `01a1fdd4-cac3-7767-9b0f-4c15d064d6f6`. It is retrospective, dated 2026-11-26, and it does not restate a delivery project's contract.\n",
  "card_id": null,
  "category": "statement-of-architecture-work",
  "content_hash": "554e77f39ac0fbde1ca510a4ac0ba75f888c57296bcb9ca1c10fb0ed47c05b08",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T17:12:14.688915Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a26617-54ba-718a-8e3d-5d27b75bebd9",
  "kind": "document",
  "meta": {
    "category": "statement-of-architecture-work",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "statement-of-architecture-work",
      "claim_id": "output:01a1fdd7-3199-73d9-a0b7-cef83e50ef8f",
      "document_id": "01a1fdd7-3199-73d9-a0b7-cef83e50ef8f",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/recovery/bodies/01a1fdd7-3199-73d9-a0b7-cef83e50ef8f.md",
        "rationale": "the pack's authored SoAW fields, rendered under their template headings; every sentence is a verbatim field value",
        "sha256": "554e77f39ac0fbde1ca510a4ac0ba75f888c57296bcb9ca1c10fb0ed47c05b08",
        "source": "docs/evidence/rework/tranche-0/rework-content-P0.json#soaw (title + body.assignment/scope/responsibilities/acceptance_criteria/contract)"
      },
      "sha256": "554e77f39ac0fbde1ca510a4ac0ba75f888c57296bcb9ca1c10fb0ed47c05b08"
    },
    "sha256": "554e77f39ac0fbde1ca510a4ac0ba75f888c57296bcb9ca1c10fb0ed47c05b08",
    "size_bytes": 2203,
    "unit": "526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2203,
  "status": "active",
  "title": "Statement of Architecture Work \u2014 P0 (retrospective, U5a)",
  "unit": "526",
  "updated_at": "2026-12-11T17:12:14.688915Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Statement of Architecture Work \u2014 P0 programme definition (retrospective, 2026-11-26)\n\n## Assignment\n\nRework P0 by the reconstituted TOGAF and MSP lifecycle: author the 15 mandatory artefacts (the seven A\u2013D rows the record already carries and the eight E\u2013H rows this rework adds), the four Phase-E category documents, the five register kinds, the delivery contract, the WBS deliverable and the Phase-G review, then re-close the project through the one gate and republish the 21 declared outputs. The work is retrospective and dated 2026-11-26.\n\n## Scope\n\nThe definition set on the programme record: 21 output categories, the 15-artefact architecture set, the benefits map and the seven benefit profiles, the tranche plan and the governance records. The record already carries the SoAW `01a1fdd2-5041-7f80-8032-3305751d498c`, the delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b`, the approved scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc` and the compliant review `01a1fdd7-8227-7441-8f43-385bd3e186fa`; the rework adds the E\u2013H set and the documents and registers the standard requires.\n\n## Responsibilities\n\nThe programme architect authors the set under the #526 delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the Architecture Board reviews the A\u2013D artefacts and the delivery contract. The requester `01a1e607-17d9-77d3-98d3-a43a87c4633d` and the approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545` are distinct, and the closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda` is decided by an approver other than its requester.\n\n## Acceptance criteria\n\nscripts/verify-project.py --project P0 on a fresh snapshot is green with zero failures, the strict conformance audit carries no P0/P1 entry for P0, the closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda` is decided by a distinct approver, and every one of the 21 declared outputs is published.\n\n## Contract\n\nBuilt on the approved scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc` and complemented by the delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b` approved by board decision `01a1fdd4-cac3-7767-9b0f-4c15d064d6f6`. It is retrospective, dated 2026-11-26, and it does not restate a delivery project's contract.\n",
  "card_id": null,
  "category": "statement-of-architecture-work",
  "content_hash": "554e77f39ac0fbde1ca510a4ac0ba75f888c57296bcb9ca1c10fb0ed47c05b08",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T17:12:14.688915Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a26617-54ba-718a-8e3d-5d27b75bebd9",
  "kind": "document",
  "meta": {
    "category": "statement-of-architecture-work",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "statement-of-architecture-work",
      "claim_id": "output:01a1fdd7-3199-73d9-a0b7-cef83e50ef8f",
      "document_id": "01a1fdd7-3199-73d9-a0b7-cef83e50ef8f",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/recovery/bodies/01a1fdd7-3199-73d9-a0b7-cef83e50ef8f.md",
        "rationale": "the pack's authored SoAW fields, rendered under their template headings; every sentence is a verbatim field value",
        "sha256": "554e77f39ac0fbde1ca510a4ac0ba75f888c57296bcb9ca1c10fb0ed47c05b08",
        "source": "docs/evidence/rework/tranche-0/rework-content-P0.json#soaw (title + body.assignment/scope/responsibilities/acceptance_criteria/contract)"
      },
      "sha256": "554e77f39ac0fbde1ca510a4ac0ba75f888c57296bcb9ca1c10fb0ed47c05b08"
    },
    "sha256": "554e77f39ac0fbde1ca510a4ac0ba75f888c57296bcb9ca1c10fb0ed47c05b08",
    "size_bytes": 2203,
    "unit": "526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2203,
  "status": "active",
  "title": "Statement of Architecture Work \u2014 P0 (retrospective, U5a)",
  "unit": "526",
  "updated_at": "2026-12-11T17:12:14.688915Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Statement of Architecture Work \u2014 P0 programme definition (retrospective, 2026-11-26)\n\n## Assignment\n\nRework P0 by the reconstituted TOGAF and MSP lifecycle: author the 15 mandatory artefacts (the seven A\u2013D rows the record already carries and the eight E\u2013H rows this rework adds), the four Phase-E category documents, the five register kinds, the delivery contract, the WBS deliverable and the Phase-G review, then re-close the project through the one gate and republish the 21 declared outputs. The work is retrospective and dated 2026-11-26.\n\n## Scope\n\nThe definition set on the programme record: 21 output categories, the 15-artefact architecture set, the benefits map and the seven benefit profiles, the tranche plan and the governance records. The record already carries the SoAW `01a1fdd2-5041-7f80-8032-3305751d498c`, the delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b`, the approved scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc` and the compliant review `01a1fdd7-8227-7441-8f43-385bd3e186fa`; the rework adds the E\u2013H set and the documents and registers the standard requires.\n\n## Responsibilities\n\nThe programme architect authors the set under the #526 delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the Architecture Board reviews the A\u2013D artefacts and the delivery contract. The requester `01a1e607-17d9-77d3-98d3-a43a87c4633d` and the approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545` are distinct, and the closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda` is decided by an approver other than its requester.\n\n## Acceptance criteria\n\nscripts/verify-project.py --project P0 on a fresh snapshot is green with zero failures, the strict conformance audit carries no P0/P1 entry for P0, the closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda` is decided by a distinct approver, and every one of the 21 declared outputs is published.\n\n## Contract\n\nBuilt on the approved scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc` and complemented by the delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b` approved by board decision `01a1fdd4-cac3-7767-9b0f-4c15d064d6f6`. It is retrospective, dated 2026-11-26, and it does not restate a delivery project's contract.\n",
  "card_id": null,
  "category": "statement-of-architecture-work",
  "content_hash": "554e77f39ac0fbde1ca510a4ac0ba75f888c57296bcb9ca1c10fb0ed47c05b08",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T17:12:14.688915Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a26617-54ba-718a-8e3d-5d27b75bebd9",
  "kind": "document",
  "meta": {
    "category": "statement-of-architecture-work",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "statement-of-architecture-work",
      "claim_id": "output:01a1fdd7-3199-73d9-a0b7-cef83e50ef8f",
      "document_id": "01a1fdd7-3199-73d9-a0b7-cef83e50ef8f",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/recovery/bodies/01a1fdd7-3199-73d9-a0b7-cef83e50ef8f.md",
        "rationale": "the pack's authored SoAW fields, rendered under their template headings; every sentence is a verbatim field value",
        "sha256": "554e77f39ac0fbde1ca510a4ac0ba75f888c57296bcb9ca1c10fb0ed47c05b08",
        "source": "docs/evidence/rework/tranche-0/rework-content-P0.json#soaw (title + body.assignment/scope/responsibilities/acceptance_criteria/contract)"
      },
      "sha256": "554e77f39ac0fbde1ca510a4ac0ba75f888c57296bcb9ca1c10fb0ed47c05b08"
    },
    "sha256": "554e77f39ac0fbde1ca510a4ac0ba75f888c57296bcb9ca1c10fb0ed47c05b08",
    "size_bytes": 2203,
    "unit": "526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-11T17:12:18.521908Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2203,
  "status": "active",
  "title": "Statement of Architecture Work \u2014 P0 (retrospective, U5a)",
  "unit": "526",
  "updated_at": "2026-12-11T17:12:18.521908Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Statement of Architecture Work \u2014 P0 programme definition (retrospective, 2026-11-26)\n\n## Assignment\n\nRework P0 by the reconstituted TOGAF and MSP lifecycle: author the 15 mandatory artefacts (the seven A\u2013D rows the record already carries and the eight E\u2013H rows this rework adds), the four Phase-E category documents, the five register kinds, the delivery contract, the WBS deliverable and the Phase-G review, then re-close the project through the one gate and republish the 21 declared outputs. The work is retrospective and dated 2026-11-26.\n\n## Scope\n\nThe definition set on the programme record: 21 output categories, the 15-artefact architecture set, the benefits map and the seven benefit profiles, the tranche plan and the governance records. The record already carries the SoAW `01a1fdd2-5041-7f80-8032-3305751d498c`, the delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b`, the approved scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc` and the compliant review `01a1fdd7-8227-7441-8f43-385bd3e186fa`; the rework adds the E\u2013H set and the documents and registers the standard requires.\n\n## Responsibilities\n\nThe programme architect authors the set under the #526 delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the Architecture Board reviews the A\u2013D artefacts and the delivery contract. The requester `01a1e607-17d9-77d3-98d3-a43a87c4633d` and the approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545` are distinct, and the closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda` is decided by an approver other than its requester.\n\n## Acceptance criteria\n\nscripts/verify-project.py --project P0 on a fresh snapshot is green with zero failures, the strict conformance audit carries no P0/P1 entry for P0, the closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda` is decided by a distinct approver, and every one of the 21 declared outputs is published.\n\n## Contract\n\nBuilt on the approved scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc` and complemented by the delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b` approved by board decision `01a1fdd4-cac3-7767-9b0f-4c15d064d6f6`. It is retrospective, dated 2026-11-26, and it does not restate a delivery project's contract.\n",
  "card_id": null,
  "category": "statement-of-architecture-work",
  "content_hash": "554e77f39ac0fbde1ca510a4ac0ba75f888c57296bcb9ca1c10fb0ed47c05b08",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T17:12:14.688915Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a26617-54ba-718a-8e3d-5d27b75bebd9",
  "kind": "document",
  "meta": {
    "category": "statement-of-architecture-work",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "statement-of-architecture-work",
      "claim_id": "output:01a1fdd7-3199-73d9-a0b7-cef83e50ef8f",
      "document_id": "01a1fdd7-3199-73d9-a0b7-cef83e50ef8f",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/recovery/bodies/01a1fdd7-3199-73d9-a0b7-cef83e50ef8f.md",
        "rationale": "the pack's authored SoAW fields, rendered under their template headings; every sentence is a verbatim field value",
        "sha256": "554e77f39ac0fbde1ca510a4ac0ba75f888c57296bcb9ca1c10fb0ed47c05b08",
        "source": "docs/evidence/rework/tranche-0/rework-content-P0.json#soaw (title + body.assignment/scope/responsibilities/acceptance_criteria/contract)"
      },
      "sha256": "554e77f39ac0fbde1ca510a4ac0ba75f888c57296bcb9ca1c10fb0ed47c05b08"
    },
    "sha256": "554e77f39ac0fbde1ca510a4ac0ba75f888c57296bcb9ca1c10fb0ed47c05b08",
    "size_bytes": 2203,
    "unit": "526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-11T17:12:18.521908Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2203,
  "status": "active",
  "title": "Statement of Architecture Work \u2014 P0 (retrospective, U5a)",
  "unit": "526",
  "updated_at": "2026-12-11T17:12:18.521908Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-11T17:12:21.835856Z",
  "decisions": [],
  "description": "Re-author the statement-of-architecture-work output 01a1fdd7-3199-73d9-a0b7-cef83e50ef8f as a new version with the same body (sha256 554e77f39ac0), then publish 01a26617-54ba-718a-8e3d-5d27b75bebd9 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a26617-7134-7b6f-83a8-362be2c94084",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a26617-54ba-718a-8e3d-5d27b75bebd9",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a26617-54ba-718a-8e3d-5d27b75bebd9",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-11T17:12:21.835856Z",
  "decisions": [],
  "description": "Re-author the statement-of-architecture-work output 01a1fdd7-3199-73d9-a0b7-cef83e50ef8f as a new version with the same body (sha256 554e77f39ac0), then publish 01a26617-54ba-718a-8e3d-5d27b75bebd9 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a26617-7134-7b6f-83a8-362be2c94084",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a26617-54ba-718a-8e3d-5d27b75bebd9",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a26617-54ba-718a-8e3d-5d27b75bebd9",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Compliance review \u2014 P0 (Phase G, retrospective)\n\n## Relationship\n\nThe Phase-G review `01a1fdd7-8227-7441-8f43-385bd3e186fa` records the level compliant and cites the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; no active waiver exists. The 2026-11-25 acceptance record is red on the artefact standard, with closure outputs undeclared and several mandatory packages open; this pack is the remediation for that set.\n\n## Findings\n\nThis retrospective Phase-G review, dated 2026-11-26, carries the level the record supports: the live delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b` was approved by board decision `01a1fdd4-cac3-7767-9b0f-4c15d064d6f6` with an approver distinct from its requester, the scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc` is approved, and the prior review `01a1fdd7-8227-7441-8f43-385bd3e186fa` is compliant and cites the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. Against that, the 2026-11-25 acceptance record is red on the artefact standard: closure outputs are undeclared and the E\u2013H artefacts are absent. The finding is that the governance record is sound while the artefact set is incomplete; this pack authors the missing bodies and the delivery records, and it does not claim the red cleared until the batch re-runs.\n\n## Waivers\n\nNo active waiver exists.\n\n## Decision\n\ncompliant\n",
  "card_id": null,
  "category": "compliance-review",
  "content_hash": "5f86161391418e47cd77487339e2e9377f2c88797987af988585094176aa15e8",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T17:12:26.635729Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a26617-8368-713f-bbaf-bb0f79e256f0",
  "kind": "document",
  "meta": {
    "category": "compliance-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "compliance-review",
      "claim_id": "output:01a1fdd7-a5f1-76c9-b0c6-a86f157458f6",
      "document_id": "01a1fdd7-a5f1-76c9-b0c6-a86f157458f6",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/recovery/bodies/01a1fdd7-a5f1-76c9-b0c6-a86f157458f6.md",
        "rationale": "the authored review fields under the template headings; Relationship/waiver sentence and Decision level are verbatim authored text",
        "sha256": "5f86161391418e47cd77487339e2e9377f2c88797987af988585094176aa15e8",
        "source": "docs/evidence/rework/tranche-0/rework-content-P0.json#review (level, findings, evidence) + #delivery_contract.body.compliance"
      },
      "sha256": "5f86161391418e47cd77487339e2e9377f2c88797987af988585094176aa15e8"
    },
    "sha256": "5f86161391418e47cd77487339e2e9377f2c88797987af988585094176aa15e8",
    "size_bytes": 1363,
    "unit": "526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1363,
  "status": "active",
  "title": "Compliance review \u2014 P0 (Phase G, retrospective)",
  "unit": "526",
  "updated_at": "2026-12-11T17:12:26.635729Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Compliance review \u2014 P0 (Phase G, retrospective)\n\n## Relationship\n\nThe Phase-G review `01a1fdd7-8227-7441-8f43-385bd3e186fa` records the level compliant and cites the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; no active waiver exists. The 2026-11-25 acceptance record is red on the artefact standard, with closure outputs undeclared and several mandatory packages open; this pack is the remediation for that set.\n\n## Findings\n\nThis retrospective Phase-G review, dated 2026-11-26, carries the level the record supports: the live delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b` was approved by board decision `01a1fdd4-cac3-7767-9b0f-4c15d064d6f6` with an approver distinct from its requester, the scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc` is approved, and the prior review `01a1fdd7-8227-7441-8f43-385bd3e186fa` is compliant and cites the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. Against that, the 2026-11-25 acceptance record is red on the artefact standard: closure outputs are undeclared and the E\u2013H artefacts are absent. The finding is that the governance record is sound while the artefact set is incomplete; this pack authors the missing bodies and the delivery records, and it does not claim the red cleared until the batch re-runs.\n\n## Waivers\n\nNo active waiver exists.\n\n## Decision\n\ncompliant\n",
  "card_id": null,
  "category": "compliance-review",
  "content_hash": "5f86161391418e47cd77487339e2e9377f2c88797987af988585094176aa15e8",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T17:12:26.635729Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a26617-8368-713f-bbaf-bb0f79e256f0",
  "kind": "document",
  "meta": {
    "category": "compliance-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "compliance-review",
      "claim_id": "output:01a1fdd7-a5f1-76c9-b0c6-a86f157458f6",
      "document_id": "01a1fdd7-a5f1-76c9-b0c6-a86f157458f6",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/recovery/bodies/01a1fdd7-a5f1-76c9-b0c6-a86f157458f6.md",
        "rationale": "the authored review fields under the template headings; Relationship/waiver sentence and Decision level are verbatim authored text",
        "sha256": "5f86161391418e47cd77487339e2e9377f2c88797987af988585094176aa15e8",
        "source": "docs/evidence/rework/tranche-0/rework-content-P0.json#review (level, findings, evidence) + #delivery_contract.body.compliance"
      },
      "sha256": "5f86161391418e47cd77487339e2e9377f2c88797987af988585094176aa15e8"
    },
    "sha256": "5f86161391418e47cd77487339e2e9377f2c88797987af988585094176aa15e8",
    "size_bytes": 1363,
    "unit": "526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1363,
  "status": "active",
  "title": "Compliance review \u2014 P0 (Phase G, retrospective)",
  "unit": "526",
  "updated_at": "2026-12-11T17:12:26.635729Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Compliance review \u2014 P0 (Phase G, retrospective)\n\n## Relationship\n\nThe Phase-G review `01a1fdd7-8227-7441-8f43-385bd3e186fa` records the level compliant and cites the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; no active waiver exists. The 2026-11-25 acceptance record is red on the artefact standard, with closure outputs undeclared and several mandatory packages open; this pack is the remediation for that set.\n\n## Findings\n\nThis retrospective Phase-G review, dated 2026-11-26, carries the level the record supports: the live delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b` was approved by board decision `01a1fdd4-cac3-7767-9b0f-4c15d064d6f6` with an approver distinct from its requester, the scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc` is approved, and the prior review `01a1fdd7-8227-7441-8f43-385bd3e186fa` is compliant and cites the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. Against that, the 2026-11-25 acceptance record is red on the artefact standard: closure outputs are undeclared and the E\u2013H artefacts are absent. The finding is that the governance record is sound while the artefact set is incomplete; this pack authors the missing bodies and the delivery records, and it does not claim the red cleared until the batch re-runs.\n\n## Waivers\n\nNo active waiver exists.\n\n## Decision\n\ncompliant\n",
  "card_id": null,
  "category": "compliance-review",
  "content_hash": "5f86161391418e47cd77487339e2e9377f2c88797987af988585094176aa15e8",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T17:12:26.635729Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a26617-8368-713f-bbaf-bb0f79e256f0",
  "kind": "document",
  "meta": {
    "category": "compliance-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "compliance-review",
      "claim_id": "output:01a1fdd7-a5f1-76c9-b0c6-a86f157458f6",
      "document_id": "01a1fdd7-a5f1-76c9-b0c6-a86f157458f6",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/recovery/bodies/01a1fdd7-a5f1-76c9-b0c6-a86f157458f6.md",
        "rationale": "the authored review fields under the template headings; Relationship/waiver sentence and Decision level are verbatim authored text",
        "sha256": "5f86161391418e47cd77487339e2e9377f2c88797987af988585094176aa15e8",
        "source": "docs/evidence/rework/tranche-0/rework-content-P0.json#review (level, findings, evidence) + #delivery_contract.body.compliance"
      },
      "sha256": "5f86161391418e47cd77487339e2e9377f2c88797987af988585094176aa15e8"
    },
    "sha256": "5f86161391418e47cd77487339e2e9377f2c88797987af988585094176aa15e8",
    "size_bytes": 1363,
    "unit": "526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-11T17:12:29.898081Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1363,
  "status": "active",
  "title": "Compliance review \u2014 P0 (Phase G, retrospective)",
  "unit": "526",
  "updated_at": "2026-12-11T17:12:29.898081Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Compliance review \u2014 P0 (Phase G, retrospective)\n\n## Relationship\n\nThe Phase-G review `01a1fdd7-8227-7441-8f43-385bd3e186fa` records the level compliant and cites the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; no active waiver exists. The 2026-11-25 acceptance record is red on the artefact standard, with closure outputs undeclared and several mandatory packages open; this pack is the remediation for that set.\n\n## Findings\n\nThis retrospective Phase-G review, dated 2026-11-26, carries the level the record supports: the live delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b` was approved by board decision `01a1fdd4-cac3-7767-9b0f-4c15d064d6f6` with an approver distinct from its requester, the scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc` is approved, and the prior review `01a1fdd7-8227-7441-8f43-385bd3e186fa` is compliant and cites the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. Against that, the 2026-11-25 acceptance record is red on the artefact standard: closure outputs are undeclared and the E\u2013H artefacts are absent. The finding is that the governance record is sound while the artefact set is incomplete; this pack authors the missing bodies and the delivery records, and it does not claim the red cleared until the batch re-runs.\n\n## Waivers\n\nNo active waiver exists.\n\n## Decision\n\ncompliant\n",
  "card_id": null,
  "category": "compliance-review",
  "content_hash": "5f86161391418e47cd77487339e2e9377f2c88797987af988585094176aa15e8",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T17:12:26.635729Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a26617-8368-713f-bbaf-bb0f79e256f0",
  "kind": "document",
  "meta": {
    "category": "compliance-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "compliance-review",
      "claim_id": "output:01a1fdd7-a5f1-76c9-b0c6-a86f157458f6",
      "document_id": "01a1fdd7-a5f1-76c9-b0c6-a86f157458f6",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/recovery/bodies/01a1fdd7-a5f1-76c9-b0c6-a86f157458f6.md",
        "rationale": "the authored review fields under the template headings; Relationship/waiver sentence and Decision level are verbatim authored text",
        "sha256": "5f86161391418e47cd77487339e2e9377f2c88797987af988585094176aa15e8",
        "source": "docs/evidence/rework/tranche-0/rework-content-P0.json#review (level, findings, evidence) + #delivery_contract.body.compliance"
      },
      "sha256": "5f86161391418e47cd77487339e2e9377f2c88797987af988585094176aa15e8"
    },
    "sha256": "5f86161391418e47cd77487339e2e9377f2c88797987af988585094176aa15e8",
    "size_bytes": 1363,
    "unit": "526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-11T17:12:29.898081Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1363,
  "status": "active",
  "title": "Compliance review \u2014 P0 (Phase G, retrospective)",
  "unit": "526",
  "updated_at": "2026-12-11T17:12:29.898081Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-11T17:12:33.168376Z",
  "decisions": [],
  "description": "Re-author the compliance-review output 01a1fdd7-a5f1-76c9-b0c6-a86f157458f6 as a new version with the same body (sha256 5f8616139141), then publish 01a26617-8368-713f-bbaf-bb0f79e256f0 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a26617-9d7e-7022-9a0c-96b028bcafa5",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a26617-8368-713f-bbaf-bb0f79e256f0",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a26617-8368-713f-bbaf-bb0f79e256f0",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-11T17:12:33.168376Z",
  "decisions": [],
  "description": "Re-author the compliance-review output 01a1fdd7-a5f1-76c9-b0c6-a86f157458f6 as a new version with the same body (sha256 5f8616139141), then publish 01a26617-8368-713f-bbaf-bb0f79e256f0 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a26617-9d7e-7022-9a0c-96b028bcafa5",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a26617-8368-713f-bbaf-bb0f79e256f0",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a26617-8368-713f-bbaf-bb0f79e256f0",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Closure review \u2014 P0 programme definition (retrospective, 2026-11-26)\n\n## Outcome vs acceptance\n\nThe charter's outcome is the published 21-category definition set with the 15-artefact architecture set and the governance records; the acceptance the record carries matches it. The SoAW, the delivery contract and the scope baseline are approved, the Phase-G review is compliant, and the closure gate was decided by an approver other than its requester. The 2026-11-25 acceptance record was red on the artefact standard; this review records both states.\n\n## Evidence\n\nThe evidence is the SoAW `01a1fdd2-5041-7f80-8032-3305751d498c`, the delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b` with board decision `01a1fdd4-cac3-7767-9b0f-4c15d064d6f6`, the approved scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc`, the Phase-G review `01a1fdd7-8227-7441-8f43-385bd3e186fa` and the closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda`, together with the acts and transcript this rework writes and the acceptance record docs/evidence/rework/P0.json. Each acceptance line names a check that actually ran on a fresh snapshot.\n\n## Open items\n\nThe mandatory artefact packages were red at the 2026-11-25 acceptance record: the eight E\u2013H artefacts and the four Phase-E category documents did not exist. This content pack supplies them, but the packages clear only when the batch applies the pack and the acceptance record is regenerated. The benefit baselines are measured; no transition or post-transition measurement is claimed by this project.\n\n## Decision\n\nThe retrospective decision is to re-close on the record the snapshot carries while stating the open item, and to let the rework batch apply this content pack so the artefact packages clear on a regenerated acceptance record. The decision level is compliant, as the Phase-G review `01a1fdd7-8227-7441-8f43-385bd3e186fa` records; it is dated 2026-11-26 and does not assert that the red package state or any benefit realisation is repaired.",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "be81c6d4c832ddb92428d578b4c0561480905ceed5d0cc7a031df98a94db7219",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T17:12:38.004783Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a26617-afd1-76be-9ccb-b576363da7ea",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a1fdd7-ce52-715c-8eb6-06a4c5c3b92e",
      "document_id": "01a1fdd7-ce52-715c-8eb6-06a4c5c3b92e",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/recovery/bodies/01a1fdd7-ce52-715c-8eb6-06a4c5c3b92e.md",
        "rationale": "the pack's authored closure-review markdown, byte-for-byte",
        "sha256": "be81c6d4c832ddb92428d578b4c0561480905ceed5d0cc7a031df98a94db7219",
        "source": "docs/evidence/rework/tranche-0/rework-content-P0.json#closure_review"
      },
      "sha256": "be81c6d4c832ddb92428d578b4c0561480905ceed5d0cc7a031df98a94db7219"
    },
    "sha256": "be81c6d4c832ddb92428d578b4c0561480905ceed5d0cc7a031df98a94db7219",
    "size_bytes": 1998,
    "unit": "526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1998,
  "status": "active",
  "title": "Closure review \u2014 P0 (retrospective, U5a)",
  "unit": "526",
  "updated_at": "2026-12-11T17:12:38.004783Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Closure review \u2014 P0 programme definition (retrospective, 2026-11-26)\n\n## Outcome vs acceptance\n\nThe charter's outcome is the published 21-category definition set with the 15-artefact architecture set and the governance records; the acceptance the record carries matches it. The SoAW, the delivery contract and the scope baseline are approved, the Phase-G review is compliant, and the closure gate was decided by an approver other than its requester. The 2026-11-25 acceptance record was red on the artefact standard; this review records both states.\n\n## Evidence\n\nThe evidence is the SoAW `01a1fdd2-5041-7f80-8032-3305751d498c`, the delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b` with board decision `01a1fdd4-cac3-7767-9b0f-4c15d064d6f6`, the approved scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc`, the Phase-G review `01a1fdd7-8227-7441-8f43-385bd3e186fa` and the closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda`, together with the acts and transcript this rework writes and the acceptance record docs/evidence/rework/P0.json. Each acceptance line names a check that actually ran on a fresh snapshot.\n\n## Open items\n\nThe mandatory artefact packages were red at the 2026-11-25 acceptance record: the eight E\u2013H artefacts and the four Phase-E category documents did not exist. This content pack supplies them, but the packages clear only when the batch applies the pack and the acceptance record is regenerated. The benefit baselines are measured; no transition or post-transition measurement is claimed by this project.\n\n## Decision\n\nThe retrospective decision is to re-close on the record the snapshot carries while stating the open item, and to let the rework batch apply this content pack so the artefact packages clear on a regenerated acceptance record. The decision level is compliant, as the Phase-G review `01a1fdd7-8227-7441-8f43-385bd3e186fa` records; it is dated 2026-11-26 and does not assert that the red package state or any benefit realisation is repaired.",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "be81c6d4c832ddb92428d578b4c0561480905ceed5d0cc7a031df98a94db7219",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T17:12:38.004783Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a26617-afd1-76be-9ccb-b576363da7ea",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a1fdd7-ce52-715c-8eb6-06a4c5c3b92e",
      "document_id": "01a1fdd7-ce52-715c-8eb6-06a4c5c3b92e",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/recovery/bodies/01a1fdd7-ce52-715c-8eb6-06a4c5c3b92e.md",
        "rationale": "the pack's authored closure-review markdown, byte-for-byte",
        "sha256": "be81c6d4c832ddb92428d578b4c0561480905ceed5d0cc7a031df98a94db7219",
        "source": "docs/evidence/rework/tranche-0/rework-content-P0.json#closure_review"
      },
      "sha256": "be81c6d4c832ddb92428d578b4c0561480905ceed5d0cc7a031df98a94db7219"
    },
    "sha256": "be81c6d4c832ddb92428d578b4c0561480905ceed5d0cc7a031df98a94db7219",
    "size_bytes": 1998,
    "unit": "526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1998,
  "status": "active",
  "title": "Closure review \u2014 P0 (retrospective, U5a)",
  "unit": "526",
  "updated_at": "2026-12-11T17:12:38.004783Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Closure review \u2014 P0 programme definition (retrospective, 2026-11-26)\n\n## Outcome vs acceptance\n\nThe charter's outcome is the published 21-category definition set with the 15-artefact architecture set and the governance records; the acceptance the record carries matches it. The SoAW, the delivery contract and the scope baseline are approved, the Phase-G review is compliant, and the closure gate was decided by an approver other than its requester. The 2026-11-25 acceptance record was red on the artefact standard; this review records both states.\n\n## Evidence\n\nThe evidence is the SoAW `01a1fdd2-5041-7f80-8032-3305751d498c`, the delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b` with board decision `01a1fdd4-cac3-7767-9b0f-4c15d064d6f6`, the approved scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc`, the Phase-G review `01a1fdd7-8227-7441-8f43-385bd3e186fa` and the closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda`, together with the acts and transcript this rework writes and the acceptance record docs/evidence/rework/P0.json. Each acceptance line names a check that actually ran on a fresh snapshot.\n\n## Open items\n\nThe mandatory artefact packages were red at the 2026-11-25 acceptance record: the eight E\u2013H artefacts and the four Phase-E category documents did not exist. This content pack supplies them, but the packages clear only when the batch applies the pack and the acceptance record is regenerated. The benefit baselines are measured; no transition or post-transition measurement is claimed by this project.\n\n## Decision\n\nThe retrospective decision is to re-close on the record the snapshot carries while stating the open item, and to let the rework batch apply this content pack so the artefact packages clear on a regenerated acceptance record. The decision level is compliant, as the Phase-G review `01a1fdd7-8227-7441-8f43-385bd3e186fa` records; it is dated 2026-11-26 and does not assert that the red package state or any benefit realisation is repaired.",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "be81c6d4c832ddb92428d578b4c0561480905ceed5d0cc7a031df98a94db7219",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T17:12:38.004783Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a26617-afd1-76be-9ccb-b576363da7ea",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a1fdd7-ce52-715c-8eb6-06a4c5c3b92e",
      "document_id": "01a1fdd7-ce52-715c-8eb6-06a4c5c3b92e",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/recovery/bodies/01a1fdd7-ce52-715c-8eb6-06a4c5c3b92e.md",
        "rationale": "the pack's authored closure-review markdown, byte-for-byte",
        "sha256": "be81c6d4c832ddb92428d578b4c0561480905ceed5d0cc7a031df98a94db7219",
        "source": "docs/evidence/rework/tranche-0/rework-content-P0.json#closure_review"
      },
      "sha256": "be81c6d4c832ddb92428d578b4c0561480905ceed5d0cc7a031df98a94db7219"
    },
    "sha256": "be81c6d4c832ddb92428d578b4c0561480905ceed5d0cc7a031df98a94db7219",
    "size_bytes": 1998,
    "unit": "526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-11T17:12:41.452418Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1998,
  "status": "active",
  "title": "Closure review \u2014 P0 (retrospective, U5a)",
  "unit": "526",
  "updated_at": "2026-12-11T17:12:41.452418Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Closure review \u2014 P0 programme definition (retrospective, 2026-11-26)\n\n## Outcome vs acceptance\n\nThe charter's outcome is the published 21-category definition set with the 15-artefact architecture set and the governance records; the acceptance the record carries matches it. The SoAW, the delivery contract and the scope baseline are approved, the Phase-G review is compliant, and the closure gate was decided by an approver other than its requester. The 2026-11-25 acceptance record was red on the artefact standard; this review records both states.\n\n## Evidence\n\nThe evidence is the SoAW `01a1fdd2-5041-7f80-8032-3305751d498c`, the delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b` with board decision `01a1fdd4-cac3-7767-9b0f-4c15d064d6f6`, the approved scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc`, the Phase-G review `01a1fdd7-8227-7441-8f43-385bd3e186fa` and the closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda`, together with the acts and transcript this rework writes and the acceptance record docs/evidence/rework/P0.json. Each acceptance line names a check that actually ran on a fresh snapshot.\n\n## Open items\n\nThe mandatory artefact packages were red at the 2026-11-25 acceptance record: the eight E\u2013H artefacts and the four Phase-E category documents did not exist. This content pack supplies them, but the packages clear only when the batch applies the pack and the acceptance record is regenerated. The benefit baselines are measured; no transition or post-transition measurement is claimed by this project.\n\n## Decision\n\nThe retrospective decision is to re-close on the record the snapshot carries while stating the open item, and to let the rework batch apply this content pack so the artefact packages clear on a regenerated acceptance record. The decision level is compliant, as the Phase-G review `01a1fdd7-8227-7441-8f43-385bd3e186fa` records; it is dated 2026-11-26 and does not assert that the red package state or any benefit realisation is repaired.",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "be81c6d4c832ddb92428d578b4c0561480905ceed5d0cc7a031df98a94db7219",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T17:12:38.004783Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a26617-afd1-76be-9ccb-b576363da7ea",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a1fdd7-ce52-715c-8eb6-06a4c5c3b92e",
      "document_id": "01a1fdd7-ce52-715c-8eb6-06a4c5c3b92e",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/recovery/bodies/01a1fdd7-ce52-715c-8eb6-06a4c5c3b92e.md",
        "rationale": "the pack's authored closure-review markdown, byte-for-byte",
        "sha256": "be81c6d4c832ddb92428d578b4c0561480905ceed5d0cc7a031df98a94db7219",
        "source": "docs/evidence/rework/tranche-0/rework-content-P0.json#closure_review"
      },
      "sha256": "be81c6d4c832ddb92428d578b4c0561480905ceed5d0cc7a031df98a94db7219"
    },
    "sha256": "be81c6d4c832ddb92428d578b4c0561480905ceed5d0cc7a031df98a94db7219",
    "size_bytes": 1998,
    "unit": "526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-11T17:12:41.452418Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1998,
  "status": "active",
  "title": "Closure review \u2014 P0 (retrospective, U5a)",
  "unit": "526",
  "updated_at": "2026-12-11T17:12:41.452418Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-11T17:12:44.638483Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a1fdd7-ce52-715c-8eb6-06a4c5c3b92e as a new version with the same body (sha256 be81c6d4c832), then publish 01a26617-afd1-76be-9ccb-b576363da7ea under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a26617-ca51-72a5-aad8-d8ebf5c4abf1",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a26617-afd1-76be-9ccb-b576363da7ea",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a26617-afd1-76be-9ccb-b576363da7ea",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-11T17:12:44.638483Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a1fdd7-ce52-715c-8eb6-06a4c5c3b92e as a new version with the same body (sha256 be81c6d4c832), then publish 01a26617-afd1-76be-9ccb-b576363da7ea under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a26617-ca51-72a5-aad8-d8ebf5c4abf1",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a26617-afd1-76be-9ccb-b576363da7ea",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a26617-afd1-76be-9ccb-b576363da7ea",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Closure evidence \u2014 P0 (retrospective, U5a)\n\n## Claim\n\nThe programme-definition project P0 is re-closed through its one closure gate on the record the snapshot carries \u2014 a board-approved delivery contract, an approved scope baseline, a compliant Phase-G review and a closure gate decided by an approver distinct from its requester \u2014 retrospectively and dated 2026-11-26, with one item kept open: the artefact packages that were red at the 2026-11-25 acceptance record and that the content pack supplies the content for.\n\n## Evidence\n\n# Closure \u2014 P0 programme definition (retrospective, 2026-11-26)\n\nThe programme-definition project P0 is re-closed through the one gate on the record the snapshot carries: the board-approved delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b`, the approved scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc`, the compliant Phase-G review `01a1fdd7-8227-7441-8f43-385bd3e186fa` and the closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda` decided by an approver distinct from its requester. This statement is retrospective and dated 2026-11-26. It records the closure and keeps one item open: the artefact packages that were red at the 2026-11-25 acceptance record and that this content pack supplies the content for.\n\n## Verification\n\n- Byte check: extract the `closure` key from `docs/evidence/rework/tranche-0/rework-content-P0.json` and compare it with the bytes under Evidence; they are identical.\n- Record check: the statement names the delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b`, the scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc`, the Phase-G review `01a1fdd7-8227-7441-8f43-385bd3e186fa` and the closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda`. The pack's acceptance record `docs/evidence/rework/P0.json` checks the same closure gate and reads \"latest closure gate 01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda decided by a distinct approver\", and checks the same scope baseline, \"approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545, taken by 01a1e607-17d9-77d3-98d3-a43a87c4633d\".\n- Acceptance check: `docs/evidence/rework/P0.json` (schema `project-acceptance/v1`, manifest `acceptance/programme/P0.toml`, generated 2026-12-11T06:26:23Z from snapshot `ce94b75bb`) reads verdict `green` with 19 checks, 0 failures and 0 warnings; its gate reads \"The definition set is published; the charter and scope baseline are approved; the closure review and close gate are recorded.\"\n- Re-runnable check: `python3 scripts/verify-project.py --project P0 --snapshot <fresh>` is the project's acceptance run; `docs/evidence/rework/P0.md` records it green (15 checks, 0 failures) at `d7293f96`.\n\n## Links\n\n- `docs/evidence/rework/tranche-0/rework-content-P0.json` (the `closure` key).\n- `docs/evidence/rework/P0.json` (the acceptance record); `docs/evidence/rework/P0.md` (the rework note).\n- Issue #526 (the U5a retrospective rework).\n- Records named in the statement: delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b`, scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc`, Phase-G review `01a1fdd7-8227-7441-8f43-385bd3e186fa`, closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda`.\n- This document: `01a1fddc-0c1a-779f-85fb-b25f53c9b396`.\n\n## Gap\n\n- The original body was never committed. Its recorded identity is sha256 `6d8dcd4f13823b2eb1dc53b6629a734622772ef1953182969c0b2ec5d1d09d21`, 2560 bytes, status 200, as read at commit `9150ff2a49` and recorded 2026-12-10 (`docs/evidence/claims.json`). This body was authored 2026-12-11 from the pack and the recorded facts; it is not a recovery of those bytes.\n- The closure statement keeps one item open: the artefact packages that were red at the 2026-11-25 acceptance record. This evidence records that state and makes no claim that the red was cleared. The pack supplies the content, and its acceptance record generated 2026-12-11 reads green, but the record does not state when or by which acceptance the red cleared.\n- The acceptance record generated 2026-12-11 checks a live delivery contract `01a23cf4-16b0-71c3-89af-1b1986f6d4de` (board decision `01a23cf4-2945-7649-8df0-b7f9edf8d614`) and a review `01a2420d-f6ef-7a68-89b3-0c9a5a393121`, not the contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b` and review `01a1fdd7-8227-7441-8f43-385bd3e186fa` the closure statement names. The record does not date that supersession, so this body asserts neither that the later records superseded the named ones nor that both sets were ever live together.\n- The record carries no authored narrative for this document other than the closure text; the Claim and Verification sections summarize the pack and the named records.\n",
  "card_id": null,
  "category": "evidence",
  "content_hash": "2426392ddda350e7721dc12cbcdc62adb776c16a627b8ea6abd8a4596231d8f1",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T17:12:49.450415Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a26617-dc82-7721-bd33-7bea2383c9a6",
  "kind": "document",
  "meta": {
    "category": "evidence",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "evidence",
      "claim_id": "output:01a1fddc-0c1a-779f-85fb-b25f53c9b396",
      "document_id": "01a1fddc-0c1a-779f-85fb-b25f53c9b396",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/recovery/bodies/01a1fddc-0c1a-779f-85fb-b25f53c9b396.md",
        "rationale": "authored 2026-12-11 from recorded facts; the original body was never committed",
        "sha256": "2426392ddda350e7721dc12cbcdc62adb776c16a627b8ea6abd8a4596231d8f1",
        "source": "docs/evidence/rework/tranche-0/rework-content-P0.json#closure (verbatim); docs/evidence/rework/P0.json; docs/evidence/rework/P0.md; issue #526"
      },
      "sha256": "2426392ddda350e7721dc12cbcdc62adb776c16a627b8ea6abd8a4596231d8f1"
    },
    "sha256": "2426392ddda350e7721dc12cbcdc62adb776c16a627b8ea6abd8a4596231d8f1",
    "size_bytes": 4628,
    "unit": "526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4628,
  "status": "active",
  "title": "Closure evidence \u2014 P0 (retrospective, U5a)",
  "unit": "526",
  "updated_at": "2026-12-11T17:12:49.450415Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Closure evidence \u2014 P0 (retrospective, U5a)\n\n## Claim\n\nThe programme-definition project P0 is re-closed through its one closure gate on the record the snapshot carries \u2014 a board-approved delivery contract, an approved scope baseline, a compliant Phase-G review and a closure gate decided by an approver distinct from its requester \u2014 retrospectively and dated 2026-11-26, with one item kept open: the artefact packages that were red at the 2026-11-25 acceptance record and that the content pack supplies the content for.\n\n## Evidence\n\n# Closure \u2014 P0 programme definition (retrospective, 2026-11-26)\n\nThe programme-definition project P0 is re-closed through the one gate on the record the snapshot carries: the board-approved delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b`, the approved scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc`, the compliant Phase-G review `01a1fdd7-8227-7441-8f43-385bd3e186fa` and the closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda` decided by an approver distinct from its requester. This statement is retrospective and dated 2026-11-26. It records the closure and keeps one item open: the artefact packages that were red at the 2026-11-25 acceptance record and that this content pack supplies the content for.\n\n## Verification\n\n- Byte check: extract the `closure` key from `docs/evidence/rework/tranche-0/rework-content-P0.json` and compare it with the bytes under Evidence; they are identical.\n- Record check: the statement names the delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b`, the scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc`, the Phase-G review `01a1fdd7-8227-7441-8f43-385bd3e186fa` and the closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda`. The pack's acceptance record `docs/evidence/rework/P0.json` checks the same closure gate and reads \"latest closure gate 01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda decided by a distinct approver\", and checks the same scope baseline, \"approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545, taken by 01a1e607-17d9-77d3-98d3-a43a87c4633d\".\n- Acceptance check: `docs/evidence/rework/P0.json` (schema `project-acceptance/v1`, manifest `acceptance/programme/P0.toml`, generated 2026-12-11T06:26:23Z from snapshot `ce94b75bb`) reads verdict `green` with 19 checks, 0 failures and 0 warnings; its gate reads \"The definition set is published; the charter and scope baseline are approved; the closure review and close gate are recorded.\"\n- Re-runnable check: `python3 scripts/verify-project.py --project P0 --snapshot <fresh>` is the project's acceptance run; `docs/evidence/rework/P0.md` records it green (15 checks, 0 failures) at `d7293f96`.\n\n## Links\n\n- `docs/evidence/rework/tranche-0/rework-content-P0.json` (the `closure` key).\n- `docs/evidence/rework/P0.json` (the acceptance record); `docs/evidence/rework/P0.md` (the rework note).\n- Issue #526 (the U5a retrospective rework).\n- Records named in the statement: delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b`, scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc`, Phase-G review `01a1fdd7-8227-7441-8f43-385bd3e186fa`, closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda`.\n- This document: `01a1fddc-0c1a-779f-85fb-b25f53c9b396`.\n\n## Gap\n\n- The original body was never committed. Its recorded identity is sha256 `6d8dcd4f13823b2eb1dc53b6629a734622772ef1953182969c0b2ec5d1d09d21`, 2560 bytes, status 200, as read at commit `9150ff2a49` and recorded 2026-12-10 (`docs/evidence/claims.json`). This body was authored 2026-12-11 from the pack and the recorded facts; it is not a recovery of those bytes.\n- The closure statement keeps one item open: the artefact packages that were red at the 2026-11-25 acceptance record. This evidence records that state and makes no claim that the red was cleared. The pack supplies the content, and its acceptance record generated 2026-12-11 reads green, but the record does not state when or by which acceptance the red cleared.\n- The acceptance record generated 2026-12-11 checks a live delivery contract `01a23cf4-16b0-71c3-89af-1b1986f6d4de` (board decision `01a23cf4-2945-7649-8df0-b7f9edf8d614`) and a review `01a2420d-f6ef-7a68-89b3-0c9a5a393121`, not the contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b` and review `01a1fdd7-8227-7441-8f43-385bd3e186fa` the closure statement names. The record does not date that supersession, so this body asserts neither that the later records superseded the named ones nor that both sets were ever live together.\n- The record carries no authored narrative for this document other than the closure text; the Claim and Verification sections summarize the pack and the named records.\n",
  "card_id": null,
  "category": "evidence",
  "content_hash": "2426392ddda350e7721dc12cbcdc62adb776c16a627b8ea6abd8a4596231d8f1",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T17:12:49.450415Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a26617-dc82-7721-bd33-7bea2383c9a6",
  "kind": "document",
  "meta": {
    "category": "evidence",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "evidence",
      "claim_id": "output:01a1fddc-0c1a-779f-85fb-b25f53c9b396",
      "document_id": "01a1fddc-0c1a-779f-85fb-b25f53c9b396",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/recovery/bodies/01a1fddc-0c1a-779f-85fb-b25f53c9b396.md",
        "rationale": "authored 2026-12-11 from recorded facts; the original body was never committed",
        "sha256": "2426392ddda350e7721dc12cbcdc62adb776c16a627b8ea6abd8a4596231d8f1",
        "source": "docs/evidence/rework/tranche-0/rework-content-P0.json#closure (verbatim); docs/evidence/rework/P0.json; docs/evidence/rework/P0.md; issue #526"
      },
      "sha256": "2426392ddda350e7721dc12cbcdc62adb776c16a627b8ea6abd8a4596231d8f1"
    },
    "sha256": "2426392ddda350e7721dc12cbcdc62adb776c16a627b8ea6abd8a4596231d8f1",
    "size_bytes": 4628,
    "unit": "526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4628,
  "status": "active",
  "title": "Closure evidence \u2014 P0 (retrospective, U5a)",
  "unit": "526",
  "updated_at": "2026-12-11T17:12:49.450415Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Closure evidence \u2014 P0 (retrospective, U5a)\n\n## Claim\n\nThe programme-definition project P0 is re-closed through its one closure gate on the record the snapshot carries \u2014 a board-approved delivery contract, an approved scope baseline, a compliant Phase-G review and a closure gate decided by an approver distinct from its requester \u2014 retrospectively and dated 2026-11-26, with one item kept open: the artefact packages that were red at the 2026-11-25 acceptance record and that the content pack supplies the content for.\n\n## Evidence\n\n# Closure \u2014 P0 programme definition (retrospective, 2026-11-26)\n\nThe programme-definition project P0 is re-closed through the one gate on the record the snapshot carries: the board-approved delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b`, the approved scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc`, the compliant Phase-G review `01a1fdd7-8227-7441-8f43-385bd3e186fa` and the closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda` decided by an approver distinct from its requester. This statement is retrospective and dated 2026-11-26. It records the closure and keeps one item open: the artefact packages that were red at the 2026-11-25 acceptance record and that this content pack supplies the content for.\n\n## Verification\n\n- Byte check: extract the `closure` key from `docs/evidence/rework/tranche-0/rework-content-P0.json` and compare it with the bytes under Evidence; they are identical.\n- Record check: the statement names the delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b`, the scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc`, the Phase-G review `01a1fdd7-8227-7441-8f43-385bd3e186fa` and the closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda`. The pack's acceptance record `docs/evidence/rework/P0.json` checks the same closure gate and reads \"latest closure gate 01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda decided by a distinct approver\", and checks the same scope baseline, \"approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545, taken by 01a1e607-17d9-77d3-98d3-a43a87c4633d\".\n- Acceptance check: `docs/evidence/rework/P0.json` (schema `project-acceptance/v1`, manifest `acceptance/programme/P0.toml`, generated 2026-12-11T06:26:23Z from snapshot `ce94b75bb`) reads verdict `green` with 19 checks, 0 failures and 0 warnings; its gate reads \"The definition set is published; the charter and scope baseline are approved; the closure review and close gate are recorded.\"\n- Re-runnable check: `python3 scripts/verify-project.py --project P0 --snapshot <fresh>` is the project's acceptance run; `docs/evidence/rework/P0.md` records it green (15 checks, 0 failures) at `d7293f96`.\n\n## Links\n\n- `docs/evidence/rework/tranche-0/rework-content-P0.json` (the `closure` key).\n- `docs/evidence/rework/P0.json` (the acceptance record); `docs/evidence/rework/P0.md` (the rework note).\n- Issue #526 (the U5a retrospective rework).\n- Records named in the statement: delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b`, scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc`, Phase-G review `01a1fdd7-8227-7441-8f43-385bd3e186fa`, closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda`.\n- This document: `01a1fddc-0c1a-779f-85fb-b25f53c9b396`.\n\n## Gap\n\n- The original body was never committed. Its recorded identity is sha256 `6d8dcd4f13823b2eb1dc53b6629a734622772ef1953182969c0b2ec5d1d09d21`, 2560 bytes, status 200, as read at commit `9150ff2a49` and recorded 2026-12-10 (`docs/evidence/claims.json`). This body was authored 2026-12-11 from the pack and the recorded facts; it is not a recovery of those bytes.\n- The closure statement keeps one item open: the artefact packages that were red at the 2026-11-25 acceptance record. This evidence records that state and makes no claim that the red was cleared. The pack supplies the content, and its acceptance record generated 2026-12-11 reads green, but the record does not state when or by which acceptance the red cleared.\n- The acceptance record generated 2026-12-11 checks a live delivery contract `01a23cf4-16b0-71c3-89af-1b1986f6d4de` (board decision `01a23cf4-2945-7649-8df0-b7f9edf8d614`) and a review `01a2420d-f6ef-7a68-89b3-0c9a5a393121`, not the contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b` and review `01a1fdd7-8227-7441-8f43-385bd3e186fa` the closure statement names. The record does not date that supersession, so this body asserts neither that the later records superseded the named ones nor that both sets were ever live together.\n- The record carries no authored narrative for this document other than the closure text; the Claim and Verification sections summarize the pack and the named records.\n",
  "card_id": null,
  "category": "evidence",
  "content_hash": "2426392ddda350e7721dc12cbcdc62adb776c16a627b8ea6abd8a4596231d8f1",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T17:12:49.450415Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a26617-dc82-7721-bd33-7bea2383c9a6",
  "kind": "document",
  "meta": {
    "category": "evidence",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "evidence",
      "claim_id": "output:01a1fddc-0c1a-779f-85fb-b25f53c9b396",
      "document_id": "01a1fddc-0c1a-779f-85fb-b25f53c9b396",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/recovery/bodies/01a1fddc-0c1a-779f-85fb-b25f53c9b396.md",
        "rationale": "authored 2026-12-11 from recorded facts; the original body was never committed",
        "sha256": "2426392ddda350e7721dc12cbcdc62adb776c16a627b8ea6abd8a4596231d8f1",
        "source": "docs/evidence/rework/tranche-0/rework-content-P0.json#closure (verbatim); docs/evidence/rework/P0.json; docs/evidence/rework/P0.md; issue #526"
      },
      "sha256": "2426392ddda350e7721dc12cbcdc62adb776c16a627b8ea6abd8a4596231d8f1"
    },
    "sha256": "2426392ddda350e7721dc12cbcdc62adb776c16a627b8ea6abd8a4596231d8f1",
    "size_bytes": 4628,
    "unit": "526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-11T17:12:52.657698Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4628,
  "status": "active",
  "title": "Closure evidence \u2014 P0 (retrospective, U5a)",
  "unit": "526",
  "updated_at": "2026-12-11T17:12:52.657698Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Closure evidence \u2014 P0 (retrospective, U5a)\n\n## Claim\n\nThe programme-definition project P0 is re-closed through its one closure gate on the record the snapshot carries \u2014 a board-approved delivery contract, an approved scope baseline, a compliant Phase-G review and a closure gate decided by an approver distinct from its requester \u2014 retrospectively and dated 2026-11-26, with one item kept open: the artefact packages that were red at the 2026-11-25 acceptance record and that the content pack supplies the content for.\n\n## Evidence\n\n# Closure \u2014 P0 programme definition (retrospective, 2026-11-26)\n\nThe programme-definition project P0 is re-closed through the one gate on the record the snapshot carries: the board-approved delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b`, the approved scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc`, the compliant Phase-G review `01a1fdd7-8227-7441-8f43-385bd3e186fa` and the closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda` decided by an approver distinct from its requester. This statement is retrospective and dated 2026-11-26. It records the closure and keeps one item open: the artefact packages that were red at the 2026-11-25 acceptance record and that this content pack supplies the content for.\n\n## Verification\n\n- Byte check: extract the `closure` key from `docs/evidence/rework/tranche-0/rework-content-P0.json` and compare it with the bytes under Evidence; they are identical.\n- Record check: the statement names the delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b`, the scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc`, the Phase-G review `01a1fdd7-8227-7441-8f43-385bd3e186fa` and the closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda`. The pack's acceptance record `docs/evidence/rework/P0.json` checks the same closure gate and reads \"latest closure gate 01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda decided by a distinct approver\", and checks the same scope baseline, \"approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545, taken by 01a1e607-17d9-77d3-98d3-a43a87c4633d\".\n- Acceptance check: `docs/evidence/rework/P0.json` (schema `project-acceptance/v1`, manifest `acceptance/programme/P0.toml`, generated 2026-12-11T06:26:23Z from snapshot `ce94b75bb`) reads verdict `green` with 19 checks, 0 failures and 0 warnings; its gate reads \"The definition set is published; the charter and scope baseline are approved; the closure review and close gate are recorded.\"\n- Re-runnable check: `python3 scripts/verify-project.py --project P0 --snapshot <fresh>` is the project's acceptance run; `docs/evidence/rework/P0.md` records it green (15 checks, 0 failures) at `d7293f96`.\n\n## Links\n\n- `docs/evidence/rework/tranche-0/rework-content-P0.json` (the `closure` key).\n- `docs/evidence/rework/P0.json` (the acceptance record); `docs/evidence/rework/P0.md` (the rework note).\n- Issue #526 (the U5a retrospective rework).\n- Records named in the statement: delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b`, scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc`, Phase-G review `01a1fdd7-8227-7441-8f43-385bd3e186fa`, closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda`.\n- This document: `01a1fddc-0c1a-779f-85fb-b25f53c9b396`.\n\n## Gap\n\n- The original body was never committed. Its recorded identity is sha256 `6d8dcd4f13823b2eb1dc53b6629a734622772ef1953182969c0b2ec5d1d09d21`, 2560 bytes, status 200, as read at commit `9150ff2a49` and recorded 2026-12-10 (`docs/evidence/claims.json`). This body was authored 2026-12-11 from the pack and the recorded facts; it is not a recovery of those bytes.\n- The closure statement keeps one item open: the artefact packages that were red at the 2026-11-25 acceptance record. This evidence records that state and makes no claim that the red was cleared. The pack supplies the content, and its acceptance record generated 2026-12-11 reads green, but the record does not state when or by which acceptance the red cleared.\n- The acceptance record generated 2026-12-11 checks a live delivery contract `01a23cf4-16b0-71c3-89af-1b1986f6d4de` (board decision `01a23cf4-2945-7649-8df0-b7f9edf8d614`) and a review `01a2420d-f6ef-7a68-89b3-0c9a5a393121`, not the contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b` and review `01a1fdd7-8227-7441-8f43-385bd3e186fa` the closure statement names. The record does not date that supersession, so this body asserts neither that the later records superseded the named ones nor that both sets were ever live together.\n- The record carries no authored narrative for this document other than the closure text; the Claim and Verification sections summarize the pack and the named records.\n",
  "card_id": null,
  "category": "evidence",
  "content_hash": "2426392ddda350e7721dc12cbcdc62adb776c16a627b8ea6abd8a4596231d8f1",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T17:12:49.450415Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a26617-dc82-7721-bd33-7bea2383c9a6",
  "kind": "document",
  "meta": {
    "category": "evidence",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "evidence",
      "claim_id": "output:01a1fddc-0c1a-779f-85fb-b25f53c9b396",
      "document_id": "01a1fddc-0c1a-779f-85fb-b25f53c9b396",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/recovery/bodies/01a1fddc-0c1a-779f-85fb-b25f53c9b396.md",
        "rationale": "authored 2026-12-11 from recorded facts; the original body was never committed",
        "sha256": "2426392ddda350e7721dc12cbcdc62adb776c16a627b8ea6abd8a4596231d8f1",
        "source": "docs/evidence/rework/tranche-0/rework-content-P0.json#closure (verbatim); docs/evidence/rework/P0.json; docs/evidence/rework/P0.md; issue #526"
      },
      "sha256": "2426392ddda350e7721dc12cbcdc62adb776c16a627b8ea6abd8a4596231d8f1"
    },
    "sha256": "2426392ddda350e7721dc12cbcdc62adb776c16a627b8ea6abd8a4596231d8f1",
    "size_bytes": 4628,
    "unit": "526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-11T17:12:52.657698Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4628,
  "status": "active",
  "title": "Closure evidence \u2014 P0 (retrospective, U5a)",
  "unit": "526",
  "updated_at": "2026-12-11T17:12:52.657698Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-11T17:12:55.880169Z",
  "decisions": [],
  "description": "Re-author the evidence output 01a1fddc-0c1a-779f-85fb-b25f53c9b396 as a new version with the same body (sha256 2426392ddda3), then publish 01a26617-dc82-7721-bd33-7bea2383c9a6 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a26617-f62e-7135-bea9-a00af5dbfcbc",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a26617-dc82-7721-bd33-7bea2383c9a6",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a26617-dc82-7721-bd33-7bea2383c9a6",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-11T17:12:55.880169Z",
  "decisions": [],
  "description": "Re-author the evidence output 01a1fddc-0c1a-779f-85fb-b25f53c9b396 as a new version with the same body (sha256 2426392ddda3), then publish 01a26617-dc82-7721-bd33-7bea2383c9a6 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a26617-f62e-7135-bea9-a00af5dbfcbc",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a26617-dc82-7721-bd33-7bea2383c9a6",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a26617-dc82-7721-bd33-7bea2383c9a6",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Decision \u2014 the agent-layer toolkit estate is reconciled and the #450 manifests are retired\n\n## Context\n\nThe live agent/toolkit estate had drifted from the seed. Issue #1610's measured baseline (measured 2026-12-05, re-measured at claim 2026-12-06) records: 8 live toolkits (4 published, 4 draft) against the seed's 9; `artifacts`, `billing` and `worker_management` live as drafts and unseeded; `tool_promotion` 0 rows; `tool_source` 0 rows; 3 runs `running` since 2026-11-19; `job_catalogue` 17 draft of 26. The three live-only drafts are the manifests #450 removed. Part P4 of #1610 required that `tool_promotion` and `tool_source` either carry rows or be recorded as deliberately dormant, with the live decision document as the AGEST.4 evidence; the repository ADR 0028 belongs to #1608, so this unit's decision record is the live document.\n\n## Decision\n\nThe agent-layer toolkit estate is reconciled and its residue decided.\n\n- The three live-only draft toolkits `artifacts`, `billing` and `worker_management` are the manifests #450 removed; they are retired by this decision. The live rows read `artifacts v1 retired`, `billing v1 retired` and `worker_management v1 retired` at deployed `62cf5bda4` (2026-12-06T15:2xZ), and `tools.retire` returned calls 0 for each.\n- `tool_promotion` and `tool_source` are deliberately dormant: no toolkit is promoted by the platform and no external source is registered. No rows are invented for either table. A later consumer of platform promotion or an external source opens its own decision.\n- The estate reconciliation this decision records: `toolkits.publish` applied the embedded seed's nine keys (coding/speech/transcription/image_gen/retrieval published v2; scientific and ops published v1; lean4 and webscraper created draft); the three stale runs were cancelled; all 17 draft roles were activated through their `job_activation` gates; the harness role skills are documented harness-only.\n\n## Consequences\n\n- Nothing depends on `tool_promotion` or `tool_source` until a toolkit needs platform promotion or an external source, and the decision is revisited then.\n- The #450 residue retirement is authorised by this document. The read had selected no `created_at` while `ToolkitRow` requires it, and the handler refused a draft version with a 409, so a draft residue could not be retired until PR #1648 fixed both; the rows read retired after that rollout.\n- The estate reconciliation leaves no stale running run, no uninstalled published seed toolkit and no draft role without a disposition. The repeat-cap day-window proof is carried by #1643: the guard merged 2026-12-05 and deployed 2026-12-06T05:0xZ, so its 24-hour window cannot be recorded in #1610.\n\n## Evidence\n\n- Issue #1610 and PR #1648 (merged 2026-12-06T09:17:03Z at `6111ca6f7230b7aebdf986b11ca750c0533775be`) record the live receipts: this decision document was published 2026-12-06T05:09:58Z and records `tool_promotion`/`tool_source` deliberately dormant; `toolkits.publish` applied the seed's nine keys; the three #450 residue rows retired live at deployed `62cf5bda4` (2026-12-06T15:2xZ); the 17 `job_activation` gates were approved by `conveyor-approver` (`decided_by_kind=human`) and `job_catalogue.list` reads 26 active, 0 draft; `runs.list {\"status\":\"running\"}` returns `[]` after the three cancellations finished 2026-12-06T05:07:47\u201352Z.\n- The authoring standard's test `crates/actions/tests/authoring_standard.rs::a_dormancy_decision_needs_the_category_headings` (`@verify=AGEST.4`) pins the category gate: an incomplete dormancy record missing Consequences and Evidence is refused with a 409 `output_incomplete`, and the complete four-heading record publishes; its fixture carries the dormancy statement and cites this document `01a249c2-3204-708c-b3b2-ba0d36bdbec4` as the live record.\n- The live title recorded by the outputs probe (2026-12-10) is \"Decision \u2014 the agent-layer toolkit estate is reconciled and the #450 manifests are retired\" (`docs/evidence/claims.json`).\n\n## Links\n\n- Issue #1610; PR #1648 (merge commit `6111ca6f7`).\n- `crates/actions/tests/authoring_standard.rs` (`a_dormancy_decision_needs_the_category_headings`, `@verify=AGEST.4`).\n- `docs/evidence/units/2026-12-08-certified/snapshot.json` (the #1610 and #1648 bodies as recorded).\n- `docs/evidence/claims.json`.\n- This document: `01a249c2-3204-708c-b3b2-ba0d36bdbec4`.\n\n## Gap\n\n- The original body was never committed. Its recorded identity is sha256 `e3b01f893fef4653bcbf9d629bb08f6427235ab854408d4ed0e7dd20df97a0e7`, 2570 bytes, status 200, as read at commit `9150ff2a49` and recorded 2026-12-10 (`docs/evidence/claims.json`). This body was authored 2026-12-11 from the recorded facts; it is not a recovery of those bytes.\n- The record does not carry a separate alternatives discussion for this decision, so none is stated.\n- The live receipts are recorded on #1610 and in PR #1648 and are live, not repo-reproducible; the repository test binds the category gate, not the live rows.\n",
  "card_id": null,
  "category": "decision",
  "content_hash": "5ebd854e7a85b9a7316e3d2ba72881f03164ac93800e2c54c032dac8e6aaa27d",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T17:13:01.009710Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a26618-09ba-721b-bcdc-7a0394f41cf2",
  "kind": "document",
  "meta": {
    "category": "decision",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "decision",
      "claim_id": "output:01a249c2-3204-708c-b3b2-ba0d36bdbec4",
      "document_id": "01a249c2-3204-708c-b3b2-ba0d36bdbec4",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/recovery/bodies/01a249c2-3204-708c-b3b2-ba0d36bdbec4.md",
        "rationale": "authored 2026-12-11 from recorded facts; the original body was never committed",
        "sha256": "5ebd854e7a85b9a7316e3d2ba72881f03164ac93800e2c54c032dac8e6aaa27d",
        "source": "issue #1610 and PR #1648; crates/actions/tests/authoring_standard.rs (a_dormancy_decision_needs_the_category_headings); docs/evidence/units/2026-12-08-certified/snapshot.json; docs/evidence/claims.json"
      },
      "sha256": "5ebd854e7a85b9a7316e3d2ba72881f03164ac93800e2c54c032dac8e6aaa27d"
    },
    "sha256": "5ebd854e7a85b9a7316e3d2ba72881f03164ac93800e2c54c032dac8e6aaa27d",
    "size_bytes": 4990,
    "unit": "#1610"
  },
  "parent_document_id": null,
  "project_id": null,
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4990,
  "status": "active",
  "title": "Decision \u2014 the agent-layer toolkit estate is reconciled and the #450 manifests are retired",
  "unit": "#1610",
  "updated_at": "2026-12-11T17:13:01.009710Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Decision \u2014 the agent-layer toolkit estate is reconciled and the #450 manifests are retired\n\n## Context\n\nThe live agent/toolkit estate had drifted from the seed. Issue #1610's measured baseline (measured 2026-12-05, re-measured at claim 2026-12-06) records: 8 live toolkits (4 published, 4 draft) against the seed's 9; `artifacts`, `billing` and `worker_management` live as drafts and unseeded; `tool_promotion` 0 rows; `tool_source` 0 rows; 3 runs `running` since 2026-11-19; `job_catalogue` 17 draft of 26. The three live-only drafts are the manifests #450 removed. Part P4 of #1610 required that `tool_promotion` and `tool_source` either carry rows or be recorded as deliberately dormant, with the live decision document as the AGEST.4 evidence; the repository ADR 0028 belongs to #1608, so this unit's decision record is the live document.\n\n## Decision\n\nThe agent-layer toolkit estate is reconciled and its residue decided.\n\n- The three live-only draft toolkits `artifacts`, `billing` and `worker_management` are the manifests #450 removed; they are retired by this decision. The live rows read `artifacts v1 retired`, `billing v1 retired` and `worker_management v1 retired` at deployed `62cf5bda4` (2026-12-06T15:2xZ), and `tools.retire` returned calls 0 for each.\n- `tool_promotion` and `tool_source` are deliberately dormant: no toolkit is promoted by the platform and no external source is registered. No rows are invented for either table. A later consumer of platform promotion or an external source opens its own decision.\n- The estate reconciliation this decision records: `toolkits.publish` applied the embedded seed's nine keys (coding/speech/transcription/image_gen/retrieval published v2; scientific and ops published v1; lean4 and webscraper created draft); the three stale runs were cancelled; all 17 draft roles were activated through their `job_activation` gates; the harness role skills are documented harness-only.\n\n## Consequences\n\n- Nothing depends on `tool_promotion` or `tool_source` until a toolkit needs platform promotion or an external source, and the decision is revisited then.\n- The #450 residue retirement is authorised by this document. The read had selected no `created_at` while `ToolkitRow` requires it, and the handler refused a draft version with a 409, so a draft residue could not be retired until PR #1648 fixed both; the rows read retired after that rollout.\n- The estate reconciliation leaves no stale running run, no uninstalled published seed toolkit and no draft role without a disposition. The repeat-cap day-window proof is carried by #1643: the guard merged 2026-12-05 and deployed 2026-12-06T05:0xZ, so its 24-hour window cannot be recorded in #1610.\n\n## Evidence\n\n- Issue #1610 and PR #1648 (merged 2026-12-06T09:17:03Z at `6111ca6f7230b7aebdf986b11ca750c0533775be`) record the live receipts: this decision document was published 2026-12-06T05:09:58Z and records `tool_promotion`/`tool_source` deliberately dormant; `toolkits.publish` applied the seed's nine keys; the three #450 residue rows retired live at deployed `62cf5bda4` (2026-12-06T15:2xZ); the 17 `job_activation` gates were approved by `conveyor-approver` (`decided_by_kind=human`) and `job_catalogue.list` reads 26 active, 0 draft; `runs.list {\"status\":\"running\"}` returns `[]` after the three cancellations finished 2026-12-06T05:07:47\u201352Z.\n- The authoring standard's test `crates/actions/tests/authoring_standard.rs::a_dormancy_decision_needs_the_category_headings` (`@verify=AGEST.4`) pins the category gate: an incomplete dormancy record missing Consequences and Evidence is refused with a 409 `output_incomplete`, and the complete four-heading record publishes; its fixture carries the dormancy statement and cites this document `01a249c2-3204-708c-b3b2-ba0d36bdbec4` as the live record.\n- The live title recorded by the outputs probe (2026-12-10) is \"Decision \u2014 the agent-layer toolkit estate is reconciled and the #450 manifests are retired\" (`docs/evidence/claims.json`).\n\n## Links\n\n- Issue #1610; PR #1648 (merge commit `6111ca6f7`).\n- `crates/actions/tests/authoring_standard.rs` (`a_dormancy_decision_needs_the_category_headings`, `@verify=AGEST.4`).\n- `docs/evidence/units/2026-12-08-certified/snapshot.json` (the #1610 and #1648 bodies as recorded).\n- `docs/evidence/claims.json`.\n- This document: `01a249c2-3204-708c-b3b2-ba0d36bdbec4`.\n\n## Gap\n\n- The original body was never committed. Its recorded identity is sha256 `e3b01f893fef4653bcbf9d629bb08f6427235ab854408d4ed0e7dd20df97a0e7`, 2570 bytes, status 200, as read at commit `9150ff2a49` and recorded 2026-12-10 (`docs/evidence/claims.json`). This body was authored 2026-12-11 from the recorded facts; it is not a recovery of those bytes.\n- The record does not carry a separate alternatives discussion for this decision, so none is stated.\n- The live receipts are recorded on #1610 and in PR #1648 and are live, not repo-reproducible; the repository test binds the category gate, not the live rows.\n",
  "card_id": null,
  "category": "decision",
  "content_hash": "5ebd854e7a85b9a7316e3d2ba72881f03164ac93800e2c54c032dac8e6aaa27d",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T17:13:01.009710Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a26618-09ba-721b-bcdc-7a0394f41cf2",
  "kind": "document",
  "meta": {
    "category": "decision",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "decision",
      "claim_id": "output:01a249c2-3204-708c-b3b2-ba0d36bdbec4",
      "document_id": "01a249c2-3204-708c-b3b2-ba0d36bdbec4",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/recovery/bodies/01a249c2-3204-708c-b3b2-ba0d36bdbec4.md",
        "rationale": "authored 2026-12-11 from recorded facts; the original body was never committed",
        "sha256": "5ebd854e7a85b9a7316e3d2ba72881f03164ac93800e2c54c032dac8e6aaa27d",
        "source": "issue #1610 and PR #1648; crates/actions/tests/authoring_standard.rs (a_dormancy_decision_needs_the_category_headings); docs/evidence/units/2026-12-08-certified/snapshot.json; docs/evidence/claims.json"
      },
      "sha256": "5ebd854e7a85b9a7316e3d2ba72881f03164ac93800e2c54c032dac8e6aaa27d"
    },
    "sha256": "5ebd854e7a85b9a7316e3d2ba72881f03164ac93800e2c54c032dac8e6aaa27d",
    "size_bytes": 4990,
    "unit": "#1610"
  },
  "parent_document_id": null,
  "project_id": null,
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4990,
  "status": "active",
  "title": "Decision \u2014 the agent-layer toolkit estate is reconciled and the #450 manifests are retired",
  "unit": "#1610",
  "updated_at": "2026-12-11T17:13:01.009710Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Decision \u2014 the agent-layer toolkit estate is reconciled and the #450 manifests are retired\n\n## Context\n\nThe live agent/toolkit estate had drifted from the seed. Issue #1610's measured baseline (measured 2026-12-05, re-measured at claim 2026-12-06) records: 8 live toolkits (4 published, 4 draft) against the seed's 9; `artifacts`, `billing` and `worker_management` live as drafts and unseeded; `tool_promotion` 0 rows; `tool_source` 0 rows; 3 runs `running` since 2026-11-19; `job_catalogue` 17 draft of 26. The three live-only drafts are the manifests #450 removed. Part P4 of #1610 required that `tool_promotion` and `tool_source` either carry rows or be recorded as deliberately dormant, with the live decision document as the AGEST.4 evidence; the repository ADR 0028 belongs to #1608, so this unit's decision record is the live document.\n\n## Decision\n\nThe agent-layer toolkit estate is reconciled and its residue decided.\n\n- The three live-only draft toolkits `artifacts`, `billing` and `worker_management` are the manifests #450 removed; they are retired by this decision. The live rows read `artifacts v1 retired`, `billing v1 retired` and `worker_management v1 retired` at deployed `62cf5bda4` (2026-12-06T15:2xZ), and `tools.retire` returned calls 0 for each.\n- `tool_promotion` and `tool_source` are deliberately dormant: no toolkit is promoted by the platform and no external source is registered. No rows are invented for either table. A later consumer of platform promotion or an external source opens its own decision.\n- The estate reconciliation this decision records: `toolkits.publish` applied the embedded seed's nine keys (coding/speech/transcription/image_gen/retrieval published v2; scientific and ops published v1; lean4 and webscraper created draft); the three stale runs were cancelled; all 17 draft roles were activated through their `job_activation` gates; the harness role skills are documented harness-only.\n\n## Consequences\n\n- Nothing depends on `tool_promotion` or `tool_source` until a toolkit needs platform promotion or an external source, and the decision is revisited then.\n- The #450 residue retirement is authorised by this document. The read had selected no `created_at` while `ToolkitRow` requires it, and the handler refused a draft version with a 409, so a draft residue could not be retired until PR #1648 fixed both; the rows read retired after that rollout.\n- The estate reconciliation leaves no stale running run, no uninstalled published seed toolkit and no draft role without a disposition. The repeat-cap day-window proof is carried by #1643: the guard merged 2026-12-05 and deployed 2026-12-06T05:0xZ, so its 24-hour window cannot be recorded in #1610.\n\n## Evidence\n\n- Issue #1610 and PR #1648 (merged 2026-12-06T09:17:03Z at `6111ca6f7230b7aebdf986b11ca750c0533775be`) record the live receipts: this decision document was published 2026-12-06T05:09:58Z and records `tool_promotion`/`tool_source` deliberately dormant; `toolkits.publish` applied the seed's nine keys; the three #450 residue rows retired live at deployed `62cf5bda4` (2026-12-06T15:2xZ); the 17 `job_activation` gates were approved by `conveyor-approver` (`decided_by_kind=human`) and `job_catalogue.list` reads 26 active, 0 draft; `runs.list {\"status\":\"running\"}` returns `[]` after the three cancellations finished 2026-12-06T05:07:47\u201352Z.\n- The authoring standard's test `crates/actions/tests/authoring_standard.rs::a_dormancy_decision_needs_the_category_headings` (`@verify=AGEST.4`) pins the category gate: an incomplete dormancy record missing Consequences and Evidence is refused with a 409 `output_incomplete`, and the complete four-heading record publishes; its fixture carries the dormancy statement and cites this document `01a249c2-3204-708c-b3b2-ba0d36bdbec4` as the live record.\n- The live title recorded by the outputs probe (2026-12-10) is \"Decision \u2014 the agent-layer toolkit estate is reconciled and the #450 manifests are retired\" (`docs/evidence/claims.json`).\n\n## Links\n\n- Issue #1610; PR #1648 (merge commit `6111ca6f7`).\n- `crates/actions/tests/authoring_standard.rs` (`a_dormancy_decision_needs_the_category_headings`, `@verify=AGEST.4`).\n- `docs/evidence/units/2026-12-08-certified/snapshot.json` (the #1610 and #1648 bodies as recorded).\n- `docs/evidence/claims.json`.\n- This document: `01a249c2-3204-708c-b3b2-ba0d36bdbec4`.\n\n## Gap\n\n- The original body was never committed. Its recorded identity is sha256 `e3b01f893fef4653bcbf9d629bb08f6427235ab854408d4ed0e7dd20df97a0e7`, 2570 bytes, status 200, as read at commit `9150ff2a49` and recorded 2026-12-10 (`docs/evidence/claims.json`). This body was authored 2026-12-11 from the recorded facts; it is not a recovery of those bytes.\n- The record does not carry a separate alternatives discussion for this decision, so none is stated.\n- The live receipts are recorded on #1610 and in PR #1648 and are live, not repo-reproducible; the repository test binds the category gate, not the live rows.\n",
  "card_id": null,
  "category": "decision",
  "content_hash": "5ebd854e7a85b9a7316e3d2ba72881f03164ac93800e2c54c032dac8e6aaa27d",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T17:13:01.009710Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a26618-09ba-721b-bcdc-7a0394f41cf2",
  "kind": "document",
  "meta": {
    "category": "decision",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "decision",
      "claim_id": "output:01a249c2-3204-708c-b3b2-ba0d36bdbec4",
      "document_id": "01a249c2-3204-708c-b3b2-ba0d36bdbec4",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/recovery/bodies/01a249c2-3204-708c-b3b2-ba0d36bdbec4.md",
        "rationale": "authored 2026-12-11 from recorded facts; the original body was never committed",
        "sha256": "5ebd854e7a85b9a7316e3d2ba72881f03164ac93800e2c54c032dac8e6aaa27d",
        "source": "issue #1610 and PR #1648; crates/actions/tests/authoring_standard.rs (a_dormancy_decision_needs_the_category_headings); docs/evidence/units/2026-12-08-certified/snapshot.json; docs/evidence/claims.json"
      },
      "sha256": "5ebd854e7a85b9a7316e3d2ba72881f03164ac93800e2c54c032dac8e6aaa27d"
    },
    "sha256": "5ebd854e7a85b9a7316e3d2ba72881f03164ac93800e2c54c032dac8e6aaa27d",
    "size_bytes": 4990,
    "unit": "#1610"
  },
  "parent_document_id": null,
  "project_id": null,
  "publish_requested_at": "2026-12-11T17:13:04.376030Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4990,
  "status": "active",
  "title": "Decision \u2014 the agent-layer toolkit estate is reconciled and the #450 manifests are retired",
  "unit": "#1610",
  "updated_at": "2026-12-11T17:13:04.376030Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Decision \u2014 the agent-layer toolkit estate is reconciled and the #450 manifests are retired\n\n## Context\n\nThe live agent/toolkit estate had drifted from the seed. Issue #1610's measured baseline (measured 2026-12-05, re-measured at claim 2026-12-06) records: 8 live toolkits (4 published, 4 draft) against the seed's 9; `artifacts`, `billing` and `worker_management` live as drafts and unseeded; `tool_promotion` 0 rows; `tool_source` 0 rows; 3 runs `running` since 2026-11-19; `job_catalogue` 17 draft of 26. The three live-only drafts are the manifests #450 removed. Part P4 of #1610 required that `tool_promotion` and `tool_source` either carry rows or be recorded as deliberately dormant, with the live decision document as the AGEST.4 evidence; the repository ADR 0028 belongs to #1608, so this unit's decision record is the live document.\n\n## Decision\n\nThe agent-layer toolkit estate is reconciled and its residue decided.\n\n- The three live-only draft toolkits `artifacts`, `billing` and `worker_management` are the manifests #450 removed; they are retired by this decision. The live rows read `artifacts v1 retired`, `billing v1 retired` and `worker_management v1 retired` at deployed `62cf5bda4` (2026-12-06T15:2xZ), and `tools.retire` returned calls 0 for each.\n- `tool_promotion` and `tool_source` are deliberately dormant: no toolkit is promoted by the platform and no external source is registered. No rows are invented for either table. A later consumer of platform promotion or an external source opens its own decision.\n- The estate reconciliation this decision records: `toolkits.publish` applied the embedded seed's nine keys (coding/speech/transcription/image_gen/retrieval published v2; scientific and ops published v1; lean4 and webscraper created draft); the three stale runs were cancelled; all 17 draft roles were activated through their `job_activation` gates; the harness role skills are documented harness-only.\n\n## Consequences\n\n- Nothing depends on `tool_promotion` or `tool_source` until a toolkit needs platform promotion or an external source, and the decision is revisited then.\n- The #450 residue retirement is authorised by this document. The read had selected no `created_at` while `ToolkitRow` requires it, and the handler refused a draft version with a 409, so a draft residue could not be retired until PR #1648 fixed both; the rows read retired after that rollout.\n- The estate reconciliation leaves no stale running run, no uninstalled published seed toolkit and no draft role without a disposition. The repeat-cap day-window proof is carried by #1643: the guard merged 2026-12-05 and deployed 2026-12-06T05:0xZ, so its 24-hour window cannot be recorded in #1610.\n\n## Evidence\n\n- Issue #1610 and PR #1648 (merged 2026-12-06T09:17:03Z at `6111ca6f7230b7aebdf986b11ca750c0533775be`) record the live receipts: this decision document was published 2026-12-06T05:09:58Z and records `tool_promotion`/`tool_source` deliberately dormant; `toolkits.publish` applied the seed's nine keys; the three #450 residue rows retired live at deployed `62cf5bda4` (2026-12-06T15:2xZ); the 17 `job_activation` gates were approved by `conveyor-approver` (`decided_by_kind=human`) and `job_catalogue.list` reads 26 active, 0 draft; `runs.list {\"status\":\"running\"}` returns `[]` after the three cancellations finished 2026-12-06T05:07:47\u201352Z.\n- The authoring standard's test `crates/actions/tests/authoring_standard.rs::a_dormancy_decision_needs_the_category_headings` (`@verify=AGEST.4`) pins the category gate: an incomplete dormancy record missing Consequences and Evidence is refused with a 409 `output_incomplete`, and the complete four-heading record publishes; its fixture carries the dormancy statement and cites this document `01a249c2-3204-708c-b3b2-ba0d36bdbec4` as the live record.\n- The live title recorded by the outputs probe (2026-12-10) is \"Decision \u2014 the agent-layer toolkit estate is reconciled and the #450 manifests are retired\" (`docs/evidence/claims.json`).\n\n## Links\n\n- Issue #1610; PR #1648 (merge commit `6111ca6f7`).\n- `crates/actions/tests/authoring_standard.rs` (`a_dormancy_decision_needs_the_category_headings`, `@verify=AGEST.4`).\n- `docs/evidence/units/2026-12-08-certified/snapshot.json` (the #1610 and #1648 bodies as recorded).\n- `docs/evidence/claims.json`.\n- This document: `01a249c2-3204-708c-b3b2-ba0d36bdbec4`.\n\n## Gap\n\n- The original body was never committed. Its recorded identity is sha256 `e3b01f893fef4653bcbf9d629bb08f6427235ab854408d4ed0e7dd20df97a0e7`, 2570 bytes, status 200, as read at commit `9150ff2a49` and recorded 2026-12-10 (`docs/evidence/claims.json`). This body was authored 2026-12-11 from the recorded facts; it is not a recovery of those bytes.\n- The record does not carry a separate alternatives discussion for this decision, so none is stated.\n- The live receipts are recorded on #1610 and in PR #1648 and are live, not repo-reproducible; the repository test binds the category gate, not the live rows.\n",
  "card_id": null,
  "category": "decision",
  "content_hash": "5ebd854e7a85b9a7316e3d2ba72881f03164ac93800e2c54c032dac8e6aaa27d",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T17:13:01.009710Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a26618-09ba-721b-bcdc-7a0394f41cf2",
  "kind": "document",
  "meta": {
    "category": "decision",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "decision",
      "claim_id": "output:01a249c2-3204-708c-b3b2-ba0d36bdbec4",
      "document_id": "01a249c2-3204-708c-b3b2-ba0d36bdbec4",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/recovery/bodies/01a249c2-3204-708c-b3b2-ba0d36bdbec4.md",
        "rationale": "authored 2026-12-11 from recorded facts; the original body was never committed",
        "sha256": "5ebd854e7a85b9a7316e3d2ba72881f03164ac93800e2c54c032dac8e6aaa27d",
        "source": "issue #1610 and PR #1648; crates/actions/tests/authoring_standard.rs (a_dormancy_decision_needs_the_category_headings); docs/evidence/units/2026-12-08-certified/snapshot.json; docs/evidence/claims.json"
      },
      "sha256": "5ebd854e7a85b9a7316e3d2ba72881f03164ac93800e2c54c032dac8e6aaa27d"
    },
    "sha256": "5ebd854e7a85b9a7316e3d2ba72881f03164ac93800e2c54c032dac8e6aaa27d",
    "size_bytes": 4990,
    "unit": "#1610"
  },
  "parent_document_id": null,
  "project_id": null,
  "publish_requested_at": "2026-12-11T17:13:04.376030Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4990,
  "status": "active",
  "title": "Decision \u2014 the agent-layer toolkit estate is reconciled and the #450 manifests are retired",
  "unit": "#1610",
  "updated_at": "2026-12-11T17:13:04.376030Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-11T17:13:07.701318Z",
  "decisions": [],
  "description": "Re-author the decision output 01a249c2-3204-708c-b3b2-ba0d36bdbec4 as a new version with the same body (sha256 5ebd854e7a85), then publish 01a26618-09ba-721b-bcdc-7a0394f41cf2 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a26618-2465-75b7-8489-7d3eb75d4a5a",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a26618-09ba-721b-bcdc-7a0394f41cf2",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a26618-09ba-721b-bcdc-7a0394f41cf2",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-11T17:13:07.701318Z",
  "decisions": [],
  "description": "Re-author the decision output 01a249c2-3204-708c-b3b2-ba0d36bdbec4 as a new version with the same body (sha256 5ebd854e7a85), then publish 01a26618-09ba-721b-bcdc-7a0394f41cf2 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a26618-2465-75b7-8489-7d3eb75d4a5a",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a26618-09ba-721b-bcdc-7a0394f41cf2",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a26618-09ba-721b-bcdc-7a0394f41cf2",
  "version": 1
}
```
