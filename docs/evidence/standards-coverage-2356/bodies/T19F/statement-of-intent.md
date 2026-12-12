# Statement Of Intent — Decision-forum governance (follow-on)

## Intended use

The record the section derives from, or an explicit absence.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:45:54.607089+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "T19F closes two seams T19 left open: a `meeting_type` policy could only be created implicitly and never changed, and the T9 board and T10 cadence were bound to a forum only by convention. It adds the versioned policy authoring route through T17, an explicit meeting-type binding on `governance_body` and `programme_cadence`, a board-sitting entry that uses T19's own outcome arithmetic, and an idempotent cadence materialisation.",
        "Measures of effectiveness": "`docs/plans/T19F-meeting-bindings.md` \u00a75: the P1\u2013P3 Verify commands must pass \u2014 `meetings_authoring` (`policy_publish_versions_meeting_type`, `policy_publish_requires_review`, `a_reused_asset_key_is_refused`, `type_list_and_get_read_versions`); `meetings_binding` (`board_sitting_uses_close_item`, `a_body_without_a_type_refuses_a_sitting`, `a_quorum_miss_defers_inquorate`, `the_direct_board_decide_path_still_works`, `cadence_materialise_is_idempotent`, `a_cadence_without_a_type_is_refused`, `the_cadence_item_resolves`). P4 requires `node docs/design/scripts/check-v2.cjs` and `npx playwright test apps/web/e2e/meetings.spec.ts`; P5 requires `python3 scripts/governance-chain.py --project T19F --check`, `python3 scripts/t19f-live-gate-check.py --check` and `CONFORMANCE_STRICT=1 docs/design/scripts/publish-data.sh`, with the migration ledger at 68 and the strict publish green.",
        "Ownership": "T19F is the owning V2 delivery project (plan #682, implementation #683, proof #684); a policy change is a new immutable `meeting_type` version through the tenant's authoring route with human review, the board's standing type is explicit, and the direct `architecture.board_decide` path is unchanged."
      },
      "created_at": "2026-12-04T05:45:50.360269+00:00",
      "enacting_actions": [],
      "id": "01a23f96-6499-7e59-ab04-b215131dedb8",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 T19F",
      "updated_at": "2026-12-04T05:45:54.607089+00:00",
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
      "approved_at": "2026-12-04T05:45:54.607089+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "T19F closes two seams T19 left open: a `meeting_type` policy could only be created implicitly and never changed, and the T9 board and T10 cadence were bound to a forum only by convention. It adds the versioned policy authoring route through T17, an explicit meeting-type binding on `governance_body` and `programme_cadence`, a board-sitting entry that uses T19's own outcome arithmetic, and an idempotent cadence materialisation.",
        "Measures of effectiveness": "`docs/plans/T19F-meeting-bindings.md` \u00a75: the P1\u2013P3 Verify commands must pass \u2014 `meetings_authoring` (`policy_publish_versions_meeting_type`, `policy_publish_requires_review`, `a_reused_asset_key_is_refused`, `type_list_and_get_read_versions`); `meetings_binding` (`board_sitting_uses_close_item`, `a_body_without_a_type_refuses_a_sitting`, `a_quorum_miss_defers_inquorate`, `the_direct_board_decide_path_still_works`, `cadence_materialise_is_idempotent`, `a_cadence_without_a_type_is_refused`, `the_cadence_item_resolves`). P4 requires `node docs/design/scripts/check-v2.cjs` and `npx playwright test apps/web/e2e/meetings.spec.ts`; P5 requires `python3 scripts/governance-chain.py --project T19F --check`, `python3 scripts/t19f-live-gate-check.py --check` and `CONFORMANCE_STRICT=1 docs/design/scripts/publish-data.sh`, with the migration ledger at 68 and the strict publish green.",
        "Ownership": "T19F is the owning V2 delivery project (plan #682, implementation #683, proof #684); a policy change is a new immutable `meeting_type` version through the tenant's authoring route with human review, the board's standing type is explicit, and the direct `architecture.board_decide` path is unchanged."
      },
      "created_at": "2026-12-04T05:45:50.360269+00:00",
      "enacting_actions": [],
      "id": "01a23f96-6499-7e59-ab04-b215131dedb8",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 T19F",
      "updated_at": "2026-12-04T05:45:54.607089+00:00",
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
      "approved_at": "2026-12-04T05:45:54.607089+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "T19F closes two seams T19 left open: a `meeting_type` policy could only be created implicitly and never changed, and the T9 board and T10 cadence were bound to a forum only by convention. It adds the versioned policy authoring route through T17, an explicit meeting-type binding on `governance_body` and `programme_cadence`, a board-sitting entry that uses T19's own outcome arithmetic, and an idempotent cadence materialisation.",
        "Measures of effectiveness": "`docs/plans/T19F-meeting-bindings.md` \u00a75: the P1\u2013P3 Verify commands must pass \u2014 `meetings_authoring` (`policy_publish_versions_meeting_type`, `policy_publish_requires_review`, `a_reused_asset_key_is_refused`, `type_list_and_get_read_versions`); `meetings_binding` (`board_sitting_uses_close_item`, `a_body_without_a_type_refuses_a_sitting`, `a_quorum_miss_defers_inquorate`, `the_direct_board_decide_path_still_works`, `cadence_materialise_is_idempotent`, `a_cadence_without_a_type_is_refused`, `the_cadence_item_resolves`). P4 requires `node docs/design/scripts/check-v2.cjs` and `npx playwright test apps/web/e2e/meetings.spec.ts`; P5 requires `python3 scripts/governance-chain.py --project T19F --check`, `python3 scripts/t19f-live-gate-check.py --check` and `CONFORMANCE_STRICT=1 docs/design/scripts/publish-data.sh`, with the migration ledger at 68 and the strict publish green.",
        "Ownership": "T19F is the owning V2 delivery project (plan #682, implementation #683, proof #684); a policy change is a new immutable `meeting_type` version through the tenant's authoring route with human review, the board's standing type is explicit, and the direct `architecture.board_decide` path is unchanged."
      },
      "created_at": "2026-12-04T05:45:50.360269+00:00",
      "enacting_actions": [],
      "id": "01a23f96-6499-7e59-ab04-b215131dedb8",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 T19F",
      "updated_at": "2026-12-04T05:45:54.607089+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
