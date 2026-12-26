# Re-author governance outputs — the governed batch

Every write this run made through `scripts/programme-record.py` (the deployed engine's operator path: ssh + `conveyor admin action invoke`, as the tenant's service actor) and the row each write read back.

```
== write: documents.compose ==
{
  "body": "# Tranche review \u2014 tranche 10 addendum: T20 membership and T20 U6's T12 re-run accountable-seat copy\n\nThis is an addendum to the tranche-10 review record, published 2026-12-21 for conveyor#3193. It records T20's tranche-10 membership and the tranche-review copy of T12's re-run for T20 U6. It records no tranche decision and changes no existing review row.\n\n## Evidence\n\n- **T20 membership.** `seed/programme.json` carries T20 with `meta.tranche: 10`; `seed/programme-definition.json` tranche 10's exit text names S12, T5 and T20. The live T20 project row is `01a249bc-6380-7de8-bf09-8367397aa880` (active, ADM phase G).\n- **Existing tranche-10 record (unchanged).** Tranche 10 (`01a1e9e1-28de-7da4-a03d-3147cb34a775`) is `closed`; its review `01a22b81-b988-7e56-9e59-663baf15b359` (decision `continue`, reviewed 2026-11-30T08:10:51Z, version 1) and the published review document `01a275b0-2610-775b-a8b8-403254fd28e1` (\"Tranche review \u2014 tranche 10 (2026-11-30)\") are unchanged by this addendum. The live tranche row's exit criteria still name S12 and T5 only; T20's membership is recorded here and in the seed, and updating the live tranche row is left to the owner's change-control path.\n- **T20 U6's T12 re-run copy.** T20 re-ran T12's organisation-loop acceptance with the organisation chart in place. The re-run executed `apps/server/tests/organisation_loop.rs::architecture_and_benefits_acceptance` and `apps/server/tests/organisation_loop.rs::architecture_and_benefits_acceptance_one_human`; receipt in CI run `50740124212` (`ci`, event `merge_group`, conclusion `success`, head SHA `ae6c9ae6f5c7578a2adb97c3ff9ebd357b03ff42`, the unit's base `origin/main`; the delivery unit changes no Rust source, manifest or build input), job `checks-shard (3)`, per-test lines: `PASS ... conveyor-server::organisation_loop architecture_and_benefits_acceptance_one_human` and `PASS ... conveyor-server::organisation_loop architecture_and_benefits_acceptance`.\n- **Repository copy and receipt.** `docs/evidence/t20/tranche-review/tranche-review-copy.md` and `docs/evidence/t20/tranche-review/t12-rerun-receipt.json` (with `ci-run-50740124212.json`).\n- **Source of the resolution table.** `docs/plans/T12/evidence.md` \u00a7\"T20 re-run \u2014 the loop's benefits name their accountable seat\".\n\n## Benefit status\n\nThe benefit status is **unmeasured**. T20's U7 adds `benefits.accountable_seat`, a resolution instrument, not a measurement: no baseline, target, measurement or realization claim is made here; B7 remains unmeasured and the benefit stays unmeasured.\n\n| Benefit | Accountable seat | Resolution |\n|---|---|---|\n| `B-LOOP` \u2014 the loop's operational improvement | the programme's accountable seat, held by `dev:alice` | `raci` \u2014 the programme's `A` |\n| `B-LOOP-SOLE` \u2014 the one-human tenant's benefit | the sole human's change-chain seat | `chain`, depth 0 \u2014 the seat itself holds `approve` |\n\nThe live half was **not exercised in this re-run** (owner ruling 2026-11-24): the re-run is the harness acceptance, claims no live benefit delta and does not close T12 or issue #88. The live half was exercised later (issue #1471, PR #1638); its readings are recorded under **Correction (2026-12-11)** in `docs/plans/T12/evidence.md`.\n\n## Risk and issue register\n\n- The 2026-11-30 tranche-10 review predates the live T20 project row (created 2026-12-06T05:03:21Z) and the live tranche row names only S12 and T5; T20's membership is recorded from the seed in this copy, and the live tranche-row text remains the owner's change-control path.\n- Tranche 10 is closed: a second review is refused (`review_tranche_tx`, `TrancheNotReviewable`) and `tranches.review` requires an active published `tranche-review` document and a distinct approver. Any re-review is the sponsoring group's act through `tranches.review`, never a session-written decision.\n- T12's acceptance remains open on its two recorded items (#3132): the rollback exercise receipt (#3136) and the live benefit-clause verdict (#3134). This copy changes neither T12's acceptance nor its live-half readings.\n- B7 / the benefit remains unmeasured; no value, target, measurement date, benefit owner or realization percentage is asserted here.\n\n## Decision\n\nNo tranche decision is recorded by this addendum. The existing tranche-10 review `01a22b81-b988-7e56-9e59-663baf15b359` (decision `continue`, 2026-11-30T08:10:51Z) stands unchanged; this document records T20 U6's T12 re-run accountable-seat copy and T20's tranche-10 membership only. A re-review, if desired, remains the sponsoring group's `tranches.review` act through its distinct approver.\n",
  "card_id": null,
  "category": "tranche-review",
  "content_hash": "8743cd7e2047762b17508fb3596f212a3e17cab46582fcb3f952c36b4973fed5",
  "content_type": "text/markdown",
  "created_at": "2026-12-25T11:05:53.657501Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2ace0-f552-7749-9939-282e4ed355b7",
  "kind": "document",
  "meta": {
    "category": "tranche-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "tranche-review",
      "claim_id": "output:01a29783-8ccc-722c-acdf-0780c3a02efe",
      "document_id": "01a29783-8ccc-722c-acdf-0780c3a02efe",
      "sha256": "8743cd7e2047762b17508fb3596f212a3e17cab46582fcb3f952c36b4973fed5"
    },
    "sha256": "8743cd7e2047762b17508fb3596f212a3e17cab46582fcb3f952c36b4973fed5",
    "size_bytes": 4601,
    "unit": "tranche-10"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4601,
  "status": "active",
  "title": "Tranche review \u2014 tranche 10 addendum: T20 U6's T12 re-run accountable-seat copy",
  "unit": "tranche-10",
  "updated_at": "2026-12-25T11:05:53.657501Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Tranche review \u2014 tranche 10 addendum: T20 membership and T20 U6's T12 re-run accountable-seat copy\n\nThis is an addendum to the tranche-10 review record, published 2026-12-21 for conveyor#3193. It records T20's tranche-10 membership and the tranche-review copy of T12's re-run for T20 U6. It records no tranche decision and changes no existing review row.\n\n## Evidence\n\n- **T20 membership.** `seed/programme.json` carries T20 with `meta.tranche: 10`; `seed/programme-definition.json` tranche 10's exit text names S12, T5 and T20. The live T20 project row is `01a249bc-6380-7de8-bf09-8367397aa880` (active, ADM phase G).\n- **Existing tranche-10 record (unchanged).** Tranche 10 (`01a1e9e1-28de-7da4-a03d-3147cb34a775`) is `closed`; its review `01a22b81-b988-7e56-9e59-663baf15b359` (decision `continue`, reviewed 2026-11-30T08:10:51Z, version 1) and the published review document `01a275b0-2610-775b-a8b8-403254fd28e1` (\"Tranche review \u2014 tranche 10 (2026-11-30)\") are unchanged by this addendum. The live tranche row's exit criteria still name S12 and T5 only; T20's membership is recorded here and in the seed, and updating the live tranche row is left to the owner's change-control path.\n- **T20 U6's T12 re-run copy.** T20 re-ran T12's organisation-loop acceptance with the organisation chart in place. The re-run executed `apps/server/tests/organisation_loop.rs::architecture_and_benefits_acceptance` and `apps/server/tests/organisation_loop.rs::architecture_and_benefits_acceptance_one_human`; receipt in CI run `50740124212` (`ci`, event `merge_group`, conclusion `success`, head SHA `ae6c9ae6f5c7578a2adb97c3ff9ebd357b03ff42`, the unit's base `origin/main`; the delivery unit changes no Rust source, manifest or build input), job `checks-shard (3)`, per-test lines: `PASS ... conveyor-server::organisation_loop architecture_and_benefits_acceptance_one_human` and `PASS ... conveyor-server::organisation_loop architecture_and_benefits_acceptance`.\n- **Repository copy and receipt.** `docs/evidence/t20/tranche-review/tranche-review-copy.md` and `docs/evidence/t20/tranche-review/t12-rerun-receipt.json` (with `ci-run-50740124212.json`).\n- **Source of the resolution table.** `docs/plans/T12/evidence.md` \u00a7\"T20 re-run \u2014 the loop's benefits name their accountable seat\".\n\n## Benefit status\n\nThe benefit status is **unmeasured**. T20's U7 adds `benefits.accountable_seat`, a resolution instrument, not a measurement: no baseline, target, measurement or realization claim is made here; B7 remains unmeasured and the benefit stays unmeasured.\n\n| Benefit | Accountable seat | Resolution |\n|---|---|---|\n| `B-LOOP` \u2014 the loop's operational improvement | the programme's accountable seat, held by `dev:alice` | `raci` \u2014 the programme's `A` |\n| `B-LOOP-SOLE` \u2014 the one-human tenant's benefit | the sole human's change-chain seat | `chain`, depth 0 \u2014 the seat itself holds `approve` |\n\nThe live half was **not exercised in this re-run** (owner ruling 2026-11-24): the re-run is the harness acceptance, claims no live benefit delta and does not close T12 or issue #88. The live half was exercised later (issue #1471, PR #1638); its readings are recorded under **Correction (2026-12-11)** in `docs/plans/T12/evidence.md`.\n\n## Risk and issue register\n\n- The 2026-11-30 tranche-10 review predates the live T20 project row (created 2026-12-06T05:03:21Z) and the live tranche row names only S12 and T5; T20's membership is recorded from the seed in this copy, and the live tranche-row text remains the owner's change-control path.\n- Tranche 10 is closed: a second review is refused (`review_tranche_tx`, `TrancheNotReviewable`) and `tranches.review` requires an active published `tranche-review` document and a distinct approver. Any re-review is the sponsoring group's act through `tranches.review`, never a session-written decision.\n- T12's acceptance remains open on its two recorded items (#3132): the rollback exercise receipt (#3136) and the live benefit-clause verdict (#3134). This copy changes neither T12's acceptance nor its live-half readings.\n- B7 / the benefit remains unmeasured; no value, target, measurement date, benefit owner or realization percentage is asserted here.\n\n## Decision\n\nNo tranche decision is recorded by this addendum. The existing tranche-10 review `01a22b81-b988-7e56-9e59-663baf15b359` (decision `continue`, 2026-11-30T08:10:51Z) stands unchanged; this document records T20 U6's T12 re-run accountable-seat copy and T20's tranche-10 membership only. A re-review, if desired, remains the sponsoring group's `tranches.review` act through its distinct approver.\n",
  "card_id": null,
  "category": "tranche-review",
  "content_hash": "8743cd7e2047762b17508fb3596f212a3e17cab46582fcb3f952c36b4973fed5",
  "content_type": "text/markdown",
  "created_at": "2026-12-25T11:05:53.657501Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2ace0-f552-7749-9939-282e4ed355b7",
  "kind": "document",
  "meta": {
    "category": "tranche-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "tranche-review",
      "claim_id": "output:01a29783-8ccc-722c-acdf-0780c3a02efe",
      "document_id": "01a29783-8ccc-722c-acdf-0780c3a02efe",
      "sha256": "8743cd7e2047762b17508fb3596f212a3e17cab46582fcb3f952c36b4973fed5"
    },
    "sha256": "8743cd7e2047762b17508fb3596f212a3e17cab46582fcb3f952c36b4973fed5",
    "size_bytes": 4601,
    "unit": "tranche-10"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4601,
  "status": "active",
  "title": "Tranche review \u2014 tranche 10 addendum: T20 U6's T12 re-run accountable-seat copy",
  "unit": "tranche-10",
  "updated_at": "2026-12-25T11:05:53.657501Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Tranche review \u2014 tranche 10 addendum: T20 membership and T20 U6's T12 re-run accountable-seat copy\n\nThis is an addendum to the tranche-10 review record, published 2026-12-21 for conveyor#3193. It records T20's tranche-10 membership and the tranche-review copy of T12's re-run for T20 U6. It records no tranche decision and changes no existing review row.\n\n## Evidence\n\n- **T20 membership.** `seed/programme.json` carries T20 with `meta.tranche: 10`; `seed/programme-definition.json` tranche 10's exit text names S12, T5 and T20. The live T20 project row is `01a249bc-6380-7de8-bf09-8367397aa880` (active, ADM phase G).\n- **Existing tranche-10 record (unchanged).** Tranche 10 (`01a1e9e1-28de-7da4-a03d-3147cb34a775`) is `closed`; its review `01a22b81-b988-7e56-9e59-663baf15b359` (decision `continue`, reviewed 2026-11-30T08:10:51Z, version 1) and the published review document `01a275b0-2610-775b-a8b8-403254fd28e1` (\"Tranche review \u2014 tranche 10 (2026-11-30)\") are unchanged by this addendum. The live tranche row's exit criteria still name S12 and T5 only; T20's membership is recorded here and in the seed, and updating the live tranche row is left to the owner's change-control path.\n- **T20 U6's T12 re-run copy.** T20 re-ran T12's organisation-loop acceptance with the organisation chart in place. The re-run executed `apps/server/tests/organisation_loop.rs::architecture_and_benefits_acceptance` and `apps/server/tests/organisation_loop.rs::architecture_and_benefits_acceptance_one_human`; receipt in CI run `50740124212` (`ci`, event `merge_group`, conclusion `success`, head SHA `ae6c9ae6f5c7578a2adb97c3ff9ebd357b03ff42`, the unit's base `origin/main`; the delivery unit changes no Rust source, manifest or build input), job `checks-shard (3)`, per-test lines: `PASS ... conveyor-server::organisation_loop architecture_and_benefits_acceptance_one_human` and `PASS ... conveyor-server::organisation_loop architecture_and_benefits_acceptance`.\n- **Repository copy and receipt.** `docs/evidence/t20/tranche-review/tranche-review-copy.md` and `docs/evidence/t20/tranche-review/t12-rerun-receipt.json` (with `ci-run-50740124212.json`).\n- **Source of the resolution table.** `docs/plans/T12/evidence.md` \u00a7\"T20 re-run \u2014 the loop's benefits name their accountable seat\".\n\n## Benefit status\n\nThe benefit status is **unmeasured**. T20's U7 adds `benefits.accountable_seat`, a resolution instrument, not a measurement: no baseline, target, measurement or realization claim is made here; B7 remains unmeasured and the benefit stays unmeasured.\n\n| Benefit | Accountable seat | Resolution |\n|---|---|---|\n| `B-LOOP` \u2014 the loop's operational improvement | the programme's accountable seat, held by `dev:alice` | `raci` \u2014 the programme's `A` |\n| `B-LOOP-SOLE` \u2014 the one-human tenant's benefit | the sole human's change-chain seat | `chain`, depth 0 \u2014 the seat itself holds `approve` |\n\nThe live half was **not exercised in this re-run** (owner ruling 2026-11-24): the re-run is the harness acceptance, claims no live benefit delta and does not close T12 or issue #88. The live half was exercised later (issue #1471, PR #1638); its readings are recorded under **Correction (2026-12-11)** in `docs/plans/T12/evidence.md`.\n\n## Risk and issue register\n\n- The 2026-11-30 tranche-10 review predates the live T20 project row (created 2026-12-06T05:03:21Z) and the live tranche row names only S12 and T5; T20's membership is recorded from the seed in this copy, and the live tranche-row text remains the owner's change-control path.\n- Tranche 10 is closed: a second review is refused (`review_tranche_tx`, `TrancheNotReviewable`) and `tranches.review` requires an active published `tranche-review` document and a distinct approver. Any re-review is the sponsoring group's act through `tranches.review`, never a session-written decision.\n- T12's acceptance remains open on its two recorded items (#3132): the rollback exercise receipt (#3136) and the live benefit-clause verdict (#3134). This copy changes neither T12's acceptance nor its live-half readings.\n- B7 / the benefit remains unmeasured; no value, target, measurement date, benefit owner or realization percentage is asserted here.\n\n## Decision\n\nNo tranche decision is recorded by this addendum. The existing tranche-10 review `01a22b81-b988-7e56-9e59-663baf15b359` (decision `continue`, 2026-11-30T08:10:51Z) stands unchanged; this document records T20 U6's T12 re-run accountable-seat copy and T20's tranche-10 membership only. A re-review, if desired, remains the sponsoring group's `tranches.review` act through its distinct approver.\n",
  "card_id": null,
  "category": "tranche-review",
  "content_hash": "8743cd7e2047762b17508fb3596f212a3e17cab46582fcb3f952c36b4973fed5",
  "content_type": "text/markdown",
  "created_at": "2026-12-25T11:05:53.657501Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2ace0-f552-7749-9939-282e4ed355b7",
  "kind": "document",
  "meta": {
    "category": "tranche-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "tranche-review",
      "claim_id": "output:01a29783-8ccc-722c-acdf-0780c3a02efe",
      "document_id": "01a29783-8ccc-722c-acdf-0780c3a02efe",
      "sha256": "8743cd7e2047762b17508fb3596f212a3e17cab46582fcb3f952c36b4973fed5"
    },
    "sha256": "8743cd7e2047762b17508fb3596f212a3e17cab46582fcb3f952c36b4973fed5",
    "size_bytes": 4601,
    "unit": "tranche-10"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-25T11:05:58.652524Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4601,
  "status": "active",
  "title": "Tranche review \u2014 tranche 10 addendum: T20 U6's T12 re-run accountable-seat copy",
  "unit": "tranche-10",
  "updated_at": "2026-12-25T11:05:58.652524Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Tranche review \u2014 tranche 10 addendum: T20 membership and T20 U6's T12 re-run accountable-seat copy\n\nThis is an addendum to the tranche-10 review record, published 2026-12-21 for conveyor#3193. It records T20's tranche-10 membership and the tranche-review copy of T12's re-run for T20 U6. It records no tranche decision and changes no existing review row.\n\n## Evidence\n\n- **T20 membership.** `seed/programme.json` carries T20 with `meta.tranche: 10`; `seed/programme-definition.json` tranche 10's exit text names S12, T5 and T20. The live T20 project row is `01a249bc-6380-7de8-bf09-8367397aa880` (active, ADM phase G).\n- **Existing tranche-10 record (unchanged).** Tranche 10 (`01a1e9e1-28de-7da4-a03d-3147cb34a775`) is `closed`; its review `01a22b81-b988-7e56-9e59-663baf15b359` (decision `continue`, reviewed 2026-11-30T08:10:51Z, version 1) and the published review document `01a275b0-2610-775b-a8b8-403254fd28e1` (\"Tranche review \u2014 tranche 10 (2026-11-30)\") are unchanged by this addendum. The live tranche row's exit criteria still name S12 and T5 only; T20's membership is recorded here and in the seed, and updating the live tranche row is left to the owner's change-control path.\n- **T20 U6's T12 re-run copy.** T20 re-ran T12's organisation-loop acceptance with the organisation chart in place. The re-run executed `apps/server/tests/organisation_loop.rs::architecture_and_benefits_acceptance` and `apps/server/tests/organisation_loop.rs::architecture_and_benefits_acceptance_one_human`; receipt in CI run `50740124212` (`ci`, event `merge_group`, conclusion `success`, head SHA `ae6c9ae6f5c7578a2adb97c3ff9ebd357b03ff42`, the unit's base `origin/main`; the delivery unit changes no Rust source, manifest or build input), job `checks-shard (3)`, per-test lines: `PASS ... conveyor-server::organisation_loop architecture_and_benefits_acceptance_one_human` and `PASS ... conveyor-server::organisation_loop architecture_and_benefits_acceptance`.\n- **Repository copy and receipt.** `docs/evidence/t20/tranche-review/tranche-review-copy.md` and `docs/evidence/t20/tranche-review/t12-rerun-receipt.json` (with `ci-run-50740124212.json`).\n- **Source of the resolution table.** `docs/plans/T12/evidence.md` \u00a7\"T20 re-run \u2014 the loop's benefits name their accountable seat\".\n\n## Benefit status\n\nThe benefit status is **unmeasured**. T20's U7 adds `benefits.accountable_seat`, a resolution instrument, not a measurement: no baseline, target, measurement or realization claim is made here; B7 remains unmeasured and the benefit stays unmeasured.\n\n| Benefit | Accountable seat | Resolution |\n|---|---|---|\n| `B-LOOP` \u2014 the loop's operational improvement | the programme's accountable seat, held by `dev:alice` | `raci` \u2014 the programme's `A` |\n| `B-LOOP-SOLE` \u2014 the one-human tenant's benefit | the sole human's change-chain seat | `chain`, depth 0 \u2014 the seat itself holds `approve` |\n\nThe live half was **not exercised in this re-run** (owner ruling 2026-11-24): the re-run is the harness acceptance, claims no live benefit delta and does not close T12 or issue #88. The live half was exercised later (issue #1471, PR #1638); its readings are recorded under **Correction (2026-12-11)** in `docs/plans/T12/evidence.md`.\n\n## Risk and issue register\n\n- The 2026-11-30 tranche-10 review predates the live T20 project row (created 2026-12-06T05:03:21Z) and the live tranche row names only S12 and T5; T20's membership is recorded from the seed in this copy, and the live tranche-row text remains the owner's change-control path.\n- Tranche 10 is closed: a second review is refused (`review_tranche_tx`, `TrancheNotReviewable`) and `tranches.review` requires an active published `tranche-review` document and a distinct approver. Any re-review is the sponsoring group's act through `tranches.review`, never a session-written decision.\n- T12's acceptance remains open on its two recorded items (#3132): the rollback exercise receipt (#3136) and the live benefit-clause verdict (#3134). This copy changes neither T12's acceptance nor its live-half readings.\n- B7 / the benefit remains unmeasured; no value, target, measurement date, benefit owner or realization percentage is asserted here.\n\n## Decision\n\nNo tranche decision is recorded by this addendum. The existing tranche-10 review `01a22b81-b988-7e56-9e59-663baf15b359` (decision `continue`, 2026-11-30T08:10:51Z) stands unchanged; this document records T20 U6's T12 re-run accountable-seat copy and T20's tranche-10 membership only. A re-review, if desired, remains the sponsoring group's `tranches.review` act through its distinct approver.\n",
  "card_id": null,
  "category": "tranche-review",
  "content_hash": "8743cd7e2047762b17508fb3596f212a3e17cab46582fcb3f952c36b4973fed5",
  "content_type": "text/markdown",
  "created_at": "2026-12-25T11:05:53.657501Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2ace0-f552-7749-9939-282e4ed355b7",
  "kind": "document",
  "meta": {
    "category": "tranche-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "tranche-review",
      "claim_id": "output:01a29783-8ccc-722c-acdf-0780c3a02efe",
      "document_id": "01a29783-8ccc-722c-acdf-0780c3a02efe",
      "sha256": "8743cd7e2047762b17508fb3596f212a3e17cab46582fcb3f952c36b4973fed5"
    },
    "sha256": "8743cd7e2047762b17508fb3596f212a3e17cab46582fcb3f952c36b4973fed5",
    "size_bytes": 4601,
    "unit": "tranche-10"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-25T11:05:58.652524Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4601,
  "status": "active",
  "title": "Tranche review \u2014 tranche 10 addendum: T20 U6's T12 re-run accountable-seat copy",
  "unit": "tranche-10",
  "updated_at": "2026-12-25T11:05:58.652524Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-25T11:06:03.575766Z",
  "decisions": [],
  "description": "Re-author the tranche-review output 01a29783-8ccc-722c-acdf-0780c3a02efe as a new version with the same body (sha256 8743cd7e2047), then publish 01a2ace0-f552-7749-9939-282e4ed355b7 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2ace1-1c9c-7cea-8bfa-347d7f506567",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2ace0-f552-7749-9939-282e4ed355b7",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2ace0-f552-7749-9939-282e4ed355b7",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-25T11:06:03.575766Z",
  "decisions": [],
  "description": "Re-author the tranche-review output 01a29783-8ccc-722c-acdf-0780c3a02efe as a new version with the same body (sha256 8743cd7e2047), then publish 01a2ace0-f552-7749-9939-282e4ed355b7 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2ace1-1c9c-7cea-8bfa-347d7f506567",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2ace0-f552-7749-9939-282e4ed355b7",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2ace0-f552-7749-9939-282e4ed355b7",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Tranche 1 review \u2014 continue and authorise tranche 2\n\n## Evidence\n\nTranche 1 was authorised on 2026-11-21T01:11:46Z by review 01a1ed84-e111-7082-9fa8-7fe77ccc9024 and reviewed on 2026-11-21T19:51:16Z; the live tranche row carries state closed with exit criteria \"every project in tranche 1 (S02, T1, T11) meets its acceptance with published evidence, and the review records continue, pause or stop\". The tranche's projects are S02 (Skeleton \u2014 workspace, tenancy, auth, jobs, SSE), T1 (Plan spine) and T11 (Metrics, metering and maturity). At this review's date the three projects were recorded closed with published closure reviews; the current measured coverage reads all three unproven because each published closure review lists an open item, so the record of the decision is kept beside the present measured state.\n\n## Benefit status\n\nThis review makes no new benefit measurement claim. The tranche 1 projects were planning-infrastructure slices; any benefit profiles and measurements that name them stay in the live benefit record, and the review does not restate or invent a baseline, target or realization value for them.\n\n## Risk and issue register\n\nThe open items carried by the published closure reviews are the risk record read here: S02's review names the shard proof of jobs_lease_two_workers and the deployed-image identity; T1's and T11's reviews record that no contemporaneous charter, Statement of Architecture Work, delivery contract, Phase-G review or closure review was authored before the 2026-11-17 close, and that the records were assembled retrospectively. Each item stays open until discharged by its own closure review in the live register.\n\n## Decision\n\nContinue and authorise tranche 2. The live record shows tranche 2 authorised at 2026-11-21T19:51:16Z by review 01a1ffa9-c06f-7921-9d6b-611d871ce6cc with its first review recorded, and tranche 1 closed. The decision is the record of the 2026-11-21 review; the later reopened status of S02, T1 and T11 is tracked by their published closure reviews and is not reversed here.\n",
  "card_id": null,
  "category": "tranche-review",
  "content_hash": "137b1e7ba4e31f02809f23c54c0866a77a9c98022a071e1880a494a39bf368ec",
  "content_type": "text/markdown",
  "created_at": "2026-12-25T11:06:10.052651Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2ace1-3562-7486-a694-a13760f0a4b7",
  "kind": "document",
  "meta": {
    "category": "tranche-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "tranche-review",
      "claim_id": "output:01a29792-4362-726f-bdb3-8c7a9d1eb9dc",
      "document_id": "01a29792-4362-726f-bdb3-8c7a9d1eb9dc",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-25/p0-outputs/body-01a29792-4362-726f-bdb3-8c7a9d1eb9dc.md",
        "rationale": "authored from the live tranche 1 row (authorised_at 2026-11-21T01:11:46Z, review_at 2026-11-21T19:51:16Z, state closed, exit criteria S02/T1/T11) and the current measured coverage; validated against check_authored",
        "sha256": "137b1e7ba4e31f02809f23c54c0866a77a9c98022a071e1880a494a39bf368ec",
        "source": "worklist:docs/evidence/reauthor/2026-12-25/p0-outputs"
      },
      "sha256": "137b1e7ba4e31f02809f23c54c0866a77a9c98022a071e1880a494a39bf368ec"
    },
    "sha256": "137b1e7ba4e31f02809f23c54c0866a77a9c98022a071e1880a494a39bf368ec",
    "size_bytes": 2058
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2058,
  "status": "active",
  "title": "Tranche 1 review \u2014 continue and authorise tranche 2",
  "unit": null,
  "updated_at": "2026-12-25T11:06:10.052651Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Tranche 1 review \u2014 continue and authorise tranche 2\n\n## Evidence\n\nTranche 1 was authorised on 2026-11-21T01:11:46Z by review 01a1ed84-e111-7082-9fa8-7fe77ccc9024 and reviewed on 2026-11-21T19:51:16Z; the live tranche row carries state closed with exit criteria \"every project in tranche 1 (S02, T1, T11) meets its acceptance with published evidence, and the review records continue, pause or stop\". The tranche's projects are S02 (Skeleton \u2014 workspace, tenancy, auth, jobs, SSE), T1 (Plan spine) and T11 (Metrics, metering and maturity). At this review's date the three projects were recorded closed with published closure reviews; the current measured coverage reads all three unproven because each published closure review lists an open item, so the record of the decision is kept beside the present measured state.\n\n## Benefit status\n\nThis review makes no new benefit measurement claim. The tranche 1 projects were planning-infrastructure slices; any benefit profiles and measurements that name them stay in the live benefit record, and the review does not restate or invent a baseline, target or realization value for them.\n\n## Risk and issue register\n\nThe open items carried by the published closure reviews are the risk record read here: S02's review names the shard proof of jobs_lease_two_workers and the deployed-image identity; T1's and T11's reviews record that no contemporaneous charter, Statement of Architecture Work, delivery contract, Phase-G review or closure review was authored before the 2026-11-17 close, and that the records were assembled retrospectively. Each item stays open until discharged by its own closure review in the live register.\n\n## Decision\n\nContinue and authorise tranche 2. The live record shows tranche 2 authorised at 2026-11-21T19:51:16Z by review 01a1ffa9-c06f-7921-9d6b-611d871ce6cc with its first review recorded, and tranche 1 closed. The decision is the record of the 2026-11-21 review; the later reopened status of S02, T1 and T11 is tracked by their published closure reviews and is not reversed here.\n",
  "card_id": null,
  "category": "tranche-review",
  "content_hash": "137b1e7ba4e31f02809f23c54c0866a77a9c98022a071e1880a494a39bf368ec",
  "content_type": "text/markdown",
  "created_at": "2026-12-25T11:06:10.052651Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2ace1-3562-7486-a694-a13760f0a4b7",
  "kind": "document",
  "meta": {
    "category": "tranche-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "tranche-review",
      "claim_id": "output:01a29792-4362-726f-bdb3-8c7a9d1eb9dc",
      "document_id": "01a29792-4362-726f-bdb3-8c7a9d1eb9dc",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-25/p0-outputs/body-01a29792-4362-726f-bdb3-8c7a9d1eb9dc.md",
        "rationale": "authored from the live tranche 1 row (authorised_at 2026-11-21T01:11:46Z, review_at 2026-11-21T19:51:16Z, state closed, exit criteria S02/T1/T11) and the current measured coverage; validated against check_authored",
        "sha256": "137b1e7ba4e31f02809f23c54c0866a77a9c98022a071e1880a494a39bf368ec",
        "source": "worklist:docs/evidence/reauthor/2026-12-25/p0-outputs"
      },
      "sha256": "137b1e7ba4e31f02809f23c54c0866a77a9c98022a071e1880a494a39bf368ec"
    },
    "sha256": "137b1e7ba4e31f02809f23c54c0866a77a9c98022a071e1880a494a39bf368ec",
    "size_bytes": 2058
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2058,
  "status": "active",
  "title": "Tranche 1 review \u2014 continue and authorise tranche 2",
  "unit": null,
  "updated_at": "2026-12-25T11:06:10.052651Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Tranche 1 review \u2014 continue and authorise tranche 2\n\n## Evidence\n\nTranche 1 was authorised on 2026-11-21T01:11:46Z by review 01a1ed84-e111-7082-9fa8-7fe77ccc9024 and reviewed on 2026-11-21T19:51:16Z; the live tranche row carries state closed with exit criteria \"every project in tranche 1 (S02, T1, T11) meets its acceptance with published evidence, and the review records continue, pause or stop\". The tranche's projects are S02 (Skeleton \u2014 workspace, tenancy, auth, jobs, SSE), T1 (Plan spine) and T11 (Metrics, metering and maturity). At this review's date the three projects were recorded closed with published closure reviews; the current measured coverage reads all three unproven because each published closure review lists an open item, so the record of the decision is kept beside the present measured state.\n\n## Benefit status\n\nThis review makes no new benefit measurement claim. The tranche 1 projects were planning-infrastructure slices; any benefit profiles and measurements that name them stay in the live benefit record, and the review does not restate or invent a baseline, target or realization value for them.\n\n## Risk and issue register\n\nThe open items carried by the published closure reviews are the risk record read here: S02's review names the shard proof of jobs_lease_two_workers and the deployed-image identity; T1's and T11's reviews record that no contemporaneous charter, Statement of Architecture Work, delivery contract, Phase-G review or closure review was authored before the 2026-11-17 close, and that the records were assembled retrospectively. Each item stays open until discharged by its own closure review in the live register.\n\n## Decision\n\nContinue and authorise tranche 2. The live record shows tranche 2 authorised at 2026-11-21T19:51:16Z by review 01a1ffa9-c06f-7921-9d6b-611d871ce6cc with its first review recorded, and tranche 1 closed. The decision is the record of the 2026-11-21 review; the later reopened status of S02, T1 and T11 is tracked by their published closure reviews and is not reversed here.\n",
  "card_id": null,
  "category": "tranche-review",
  "content_hash": "137b1e7ba4e31f02809f23c54c0866a77a9c98022a071e1880a494a39bf368ec",
  "content_type": "text/markdown",
  "created_at": "2026-12-25T11:06:10.052651Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2ace1-3562-7486-a694-a13760f0a4b7",
  "kind": "document",
  "meta": {
    "category": "tranche-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "tranche-review",
      "claim_id": "output:01a29792-4362-726f-bdb3-8c7a9d1eb9dc",
      "document_id": "01a29792-4362-726f-bdb3-8c7a9d1eb9dc",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-25/p0-outputs/body-01a29792-4362-726f-bdb3-8c7a9d1eb9dc.md",
        "rationale": "authored from the live tranche 1 row (authorised_at 2026-11-21T01:11:46Z, review_at 2026-11-21T19:51:16Z, state closed, exit criteria S02/T1/T11) and the current measured coverage; validated against check_authored",
        "sha256": "137b1e7ba4e31f02809f23c54c0866a77a9c98022a071e1880a494a39bf368ec",
        "source": "worklist:docs/evidence/reauthor/2026-12-25/p0-outputs"
      },
      "sha256": "137b1e7ba4e31f02809f23c54c0866a77a9c98022a071e1880a494a39bf368ec"
    },
    "sha256": "137b1e7ba4e31f02809f23c54c0866a77a9c98022a071e1880a494a39bf368ec",
    "size_bytes": 2058
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-25T11:06:14.397163Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2058,
  "status": "active",
  "title": "Tranche 1 review \u2014 continue and authorise tranche 2",
  "unit": null,
  "updated_at": "2026-12-25T11:06:14.397163Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Tranche 1 review \u2014 continue and authorise tranche 2\n\n## Evidence\n\nTranche 1 was authorised on 2026-11-21T01:11:46Z by review 01a1ed84-e111-7082-9fa8-7fe77ccc9024 and reviewed on 2026-11-21T19:51:16Z; the live tranche row carries state closed with exit criteria \"every project in tranche 1 (S02, T1, T11) meets its acceptance with published evidence, and the review records continue, pause or stop\". The tranche's projects are S02 (Skeleton \u2014 workspace, tenancy, auth, jobs, SSE), T1 (Plan spine) and T11 (Metrics, metering and maturity). At this review's date the three projects were recorded closed with published closure reviews; the current measured coverage reads all three unproven because each published closure review lists an open item, so the record of the decision is kept beside the present measured state.\n\n## Benefit status\n\nThis review makes no new benefit measurement claim. The tranche 1 projects were planning-infrastructure slices; any benefit profiles and measurements that name them stay in the live benefit record, and the review does not restate or invent a baseline, target or realization value for them.\n\n## Risk and issue register\n\nThe open items carried by the published closure reviews are the risk record read here: S02's review names the shard proof of jobs_lease_two_workers and the deployed-image identity; T1's and T11's reviews record that no contemporaneous charter, Statement of Architecture Work, delivery contract, Phase-G review or closure review was authored before the 2026-11-17 close, and that the records were assembled retrospectively. Each item stays open until discharged by its own closure review in the live register.\n\n## Decision\n\nContinue and authorise tranche 2. The live record shows tranche 2 authorised at 2026-11-21T19:51:16Z by review 01a1ffa9-c06f-7921-9d6b-611d871ce6cc with its first review recorded, and tranche 1 closed. The decision is the record of the 2026-11-21 review; the later reopened status of S02, T1 and T11 is tracked by their published closure reviews and is not reversed here.\n",
  "card_id": null,
  "category": "tranche-review",
  "content_hash": "137b1e7ba4e31f02809f23c54c0866a77a9c98022a071e1880a494a39bf368ec",
  "content_type": "text/markdown",
  "created_at": "2026-12-25T11:06:10.052651Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2ace1-3562-7486-a694-a13760f0a4b7",
  "kind": "document",
  "meta": {
    "category": "tranche-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "tranche-review",
      "claim_id": "output:01a29792-4362-726f-bdb3-8c7a9d1eb9dc",
      "document_id": "01a29792-4362-726f-bdb3-8c7a9d1eb9dc",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-25/p0-outputs/body-01a29792-4362-726f-bdb3-8c7a9d1eb9dc.md",
        "rationale": "authored from the live tranche 1 row (authorised_at 2026-11-21T01:11:46Z, review_at 2026-11-21T19:51:16Z, state closed, exit criteria S02/T1/T11) and the current measured coverage; validated against check_authored",
        "sha256": "137b1e7ba4e31f02809f23c54c0866a77a9c98022a071e1880a494a39bf368ec",
        "source": "worklist:docs/evidence/reauthor/2026-12-25/p0-outputs"
      },
      "sha256": "137b1e7ba4e31f02809f23c54c0866a77a9c98022a071e1880a494a39bf368ec"
    },
    "sha256": "137b1e7ba4e31f02809f23c54c0866a77a9c98022a071e1880a494a39bf368ec",
    "size_bytes": 2058
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-25T11:06:14.397163Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2058,
  "status": "active",
  "title": "Tranche 1 review \u2014 continue and authorise tranche 2",
  "unit": null,
  "updated_at": "2026-12-25T11:06:14.397163Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-25T11:06:18.486333Z",
  "decisions": [],
  "description": "Re-author the tranche-review output 01a29792-4362-726f-bdb3-8c7a9d1eb9dc as a new version with the same body (sha256 137b1e7ba4e3), then publish 01a2ace1-3562-7486-a694-a13760f0a4b7 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2ace1-56e9-7677-ae15-bddb8961cb72",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2ace1-3562-7486-a694-a13760f0a4b7",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2ace1-3562-7486-a694-a13760f0a4b7",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-25T11:06:18.486333Z",
  "decisions": [],
  "description": "Re-author the tranche-review output 01a29792-4362-726f-bdb3-8c7a9d1eb9dc as a new version with the same body (sha256 137b1e7ba4e3), then publish 01a2ace1-3562-7486-a694-a13760f0a4b7 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2ace1-56e9-7677-ae15-bddb8961cb72",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2ace1-3562-7486-a694-a13760f0a4b7",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2ace1-3562-7486-a694-a13760f0a4b7",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Tranche review \u2014 tranche 16\n\nThe end-of-tranche review of tranche 16 of the conveyor buildout programme, decided by the programme owner on 2026-12-21.\n\n## Evidence\n\n- Programme: conveyor buildout `01a1d039-0d24-7d16-ae52-4841e96ccfac`; tranche 16 `01a249bc-72eb-7056-b6d7-b7f0cfcdfbe6` (\"Tranche 16\", planned, v2, review date 2027-01-15); tranche 17 `01a29281-cf55-7e8a-82bb-903f1b6a28e5` (\"Tranche 17 \u2014 Architecture buildout\", planned, v1).\n- Member project of tranche 16: w2v cutover and decommission `01a27f47-3740-7b2d-84ea-b5c6a7b1fe2f` (draft, tranche 16) \u2014 its recorded gate is that the old applications are retired and the drop register is signed with live probes passing.\n- Tranche 17 \u2014 Architecture buildout: five projects under membership tranche 17 \u2014 ARCH-PRELIM `01a29281-ea0a-765f-8ef6-2b5f0d015b7e`, ARCH-PRINCIPLES `01a29282-42d1-725f-b781-b520b50b6b6b`, ARCH-DATA `01a29282-637c-76e6-8ce2-c2f8c39a71f4`, ARCH-MODEL `01a29282-86e1-788b-8aaf-0b0dae1aa37d`, ARCH-BIZ `01a29282-a9f9-7212-8798-0311e8be4fc7` (all draft, awaiting activation). Its entry criteria record: the owner-authorised architecture buildout follows the 2026-12-19 architecture decisions (#3100) and the TOGAF architecture capability precedence; the 29 architecture units are opened and wave 1 (#3146\u2013#3149) is in flight.\n- Approved programme baselines: boundary `01a1fba9-d095-757c-91ed-afd21ecfa960`, governance `01a1fba9-9afd-72e3-b41b-dc4287153c35`, management `01a1fba9-308c-7cde-9d00-edb7f483f3af`.\n- Prior record: tranche 15 was authorised on 2026-12-15 by the tranche-14 continue review `01a27956-49c7-70ef-96a9-f24b3e79e6a3`.\n- Owner decision 2026-12-21: the TOGAF architecture capability is the most important part of the conveyor application (MSP and SAFe follow it); the architecture buildout proceeds as tranche 17 \u2014 Architecture buildout. The owner directs the tranche 16 review decision `continue`: tranche 16 closes on this review and tranche 17 is authorised.\n- Snapshot: `79fceed7904298b708171a343386509e145b8464` (origin/main at review time).\n\n## Benefit status\n\nThe programme's benefit profiles are recorded; this review makes no new benefit measurement claim. Profiles cited: 01a24254-95b3-7965-a84b-7db46e35d455 (B-LOOP), 01a1e9de-4e4f-757e-a8c8-bf3522e5adcf (B1), 01a1e9df-0308-7fdc-8492-32db1e582a2d (B2), 01a1e9df-0c4b-7807-b35c-5810ec418d45 (B3), 01a1e9df-1592-79a5-839e-037d8fe4251b (B4), 01a1e9df-1e42-7199-87e1-23c577c62f8e (B5), 01a1e9df-27b8-7827-ae4e-6d48ca5904e8 (B6), 01a20c80-c0c3-7788-9cc2-bb18a102a2f7 (B7), 01a21af9-cfcd-73ab-8eff-39cab33f7525 (B8), 01a27f47-4863-7268-b892-d3468bebd96b (B9), 01a27f47-4899-7328-aeee-80f416ff1699 (B10), 01a27f47-48cc-7737-a4fd-3c90e580de5d (B11), 01a27f47-48ff-7731-8531-75c4fb1eac5c (B12).\n\n## Risk and issue register\n\nThe open programme risk and issue register rows were reviewed. Risk rows cited: 01a1ffa9-032a-7792-98c3-a85aa9bad193 (V2 acceptance (#88/T12) remains open), 01a1ffa9-1b48-7f8b-974a-c8d8e5366922 (the six benefit baselines are placeholders), 01a1ffa9-3907-7c8d-a6c0-819281d6c050 (tranches 5 and 10-13 cannot deliver on proposed projects), 01a22220-5b1a-76e8-961c-9af58f47756b (a projection reads a second source and the four surfaces drift apart), 01a22220-624e-723c-a4be-4bdeca90e3cb (an approved imported action is executable by a tenant that should not see it).\n\n## Blueprint alignment\n\nLive delivery contracts cited: 01a2800d-66b0-7f9d-9681-d975ced7f458 (P0 programme definition, reissued under the published standing delegation), 01a27ffa-0dc5-71cd-acde-b593a99528e0 (T9 TOGAF ADM capability, reissued under the published standing delegation), 01a27ffe-d487-75b9-af5a-285e781ad0b0 (S04 action registry, reissued under the published standing delegation).\n\n## Decision\n\n**Continue.** Tranche 16 closes on this recorded review and tranche 17 \u2014 Architecture buildout is authorised. The w2v cutover and decommission project remains draft. The architecture buildout's 11 milestones and 28 work packages proceed under the authorised tranche: entry criteria met by the owner-authorised architecture decisions (#3100); the review of tranche 17 records continue, pause or stop on its exit criteria.\n",
  "card_id": null,
  "category": "tranche-review",
  "content_hash": "b8d65a04716334503b21a51af39e6ec1308220826e60747c725068504df67231",
  "content_type": "text/markdown",
  "created_at": "2026-12-25T11:06:24.214245Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2ace1-6cb4-749c-b896-cc6487aebc65",
  "kind": "document",
  "meta": {
    "category": "tranche-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "tranche-review",
      "claim_id": "output:01a29a56-7c1e-765f-a5d1-26d1741f3d59",
      "document_id": "01a29a56-7c1e-765f-a5d1-26d1741f3d59",
      "sha256": "b8d65a04716334503b21a51af39e6ec1308220826e60747c725068504df67231"
    },
    "sha256": "b8d65a04716334503b21a51af39e6ec1308220826e60747c725068504df67231",
    "size_bytes": 4184,
    "unit": "tranche-16"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4184,
  "status": "active",
  "title": "Tranche 16 review \u2014 continue (Tranche 17 \u2014 Architecture buildout authorised)",
  "unit": "tranche-16",
  "updated_at": "2026-12-25T11:06:24.214245Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Tranche review \u2014 tranche 16\n\nThe end-of-tranche review of tranche 16 of the conveyor buildout programme, decided by the programme owner on 2026-12-21.\n\n## Evidence\n\n- Programme: conveyor buildout `01a1d039-0d24-7d16-ae52-4841e96ccfac`; tranche 16 `01a249bc-72eb-7056-b6d7-b7f0cfcdfbe6` (\"Tranche 16\", planned, v2, review date 2027-01-15); tranche 17 `01a29281-cf55-7e8a-82bb-903f1b6a28e5` (\"Tranche 17 \u2014 Architecture buildout\", planned, v1).\n- Member project of tranche 16: w2v cutover and decommission `01a27f47-3740-7b2d-84ea-b5c6a7b1fe2f` (draft, tranche 16) \u2014 its recorded gate is that the old applications are retired and the drop register is signed with live probes passing.\n- Tranche 17 \u2014 Architecture buildout: five projects under membership tranche 17 \u2014 ARCH-PRELIM `01a29281-ea0a-765f-8ef6-2b5f0d015b7e`, ARCH-PRINCIPLES `01a29282-42d1-725f-b781-b520b50b6b6b`, ARCH-DATA `01a29282-637c-76e6-8ce2-c2f8c39a71f4`, ARCH-MODEL `01a29282-86e1-788b-8aaf-0b0dae1aa37d`, ARCH-BIZ `01a29282-a9f9-7212-8798-0311e8be4fc7` (all draft, awaiting activation). Its entry criteria record: the owner-authorised architecture buildout follows the 2026-12-19 architecture decisions (#3100) and the TOGAF architecture capability precedence; the 29 architecture units are opened and wave 1 (#3146\u2013#3149) is in flight.\n- Approved programme baselines: boundary `01a1fba9-d095-757c-91ed-afd21ecfa960`, governance `01a1fba9-9afd-72e3-b41b-dc4287153c35`, management `01a1fba9-308c-7cde-9d00-edb7f483f3af`.\n- Prior record: tranche 15 was authorised on 2026-12-15 by the tranche-14 continue review `01a27956-49c7-70ef-96a9-f24b3e79e6a3`.\n- Owner decision 2026-12-21: the TOGAF architecture capability is the most important part of the conveyor application (MSP and SAFe follow it); the architecture buildout proceeds as tranche 17 \u2014 Architecture buildout. The owner directs the tranche 16 review decision `continue`: tranche 16 closes on this review and tranche 17 is authorised.\n- Snapshot: `79fceed7904298b708171a343386509e145b8464` (origin/main at review time).\n\n## Benefit status\n\nThe programme's benefit profiles are recorded; this review makes no new benefit measurement claim. Profiles cited: 01a24254-95b3-7965-a84b-7db46e35d455 (B-LOOP), 01a1e9de-4e4f-757e-a8c8-bf3522e5adcf (B1), 01a1e9df-0308-7fdc-8492-32db1e582a2d (B2), 01a1e9df-0c4b-7807-b35c-5810ec418d45 (B3), 01a1e9df-1592-79a5-839e-037d8fe4251b (B4), 01a1e9df-1e42-7199-87e1-23c577c62f8e (B5), 01a1e9df-27b8-7827-ae4e-6d48ca5904e8 (B6), 01a20c80-c0c3-7788-9cc2-bb18a102a2f7 (B7), 01a21af9-cfcd-73ab-8eff-39cab33f7525 (B8), 01a27f47-4863-7268-b892-d3468bebd96b (B9), 01a27f47-4899-7328-aeee-80f416ff1699 (B10), 01a27f47-48cc-7737-a4fd-3c90e580de5d (B11), 01a27f47-48ff-7731-8531-75c4fb1eac5c (B12).\n\n## Risk and issue register\n\nThe open programme risk and issue register rows were reviewed. Risk rows cited: 01a1ffa9-032a-7792-98c3-a85aa9bad193 (V2 acceptance (#88/T12) remains open), 01a1ffa9-1b48-7f8b-974a-c8d8e5366922 (the six benefit baselines are placeholders), 01a1ffa9-3907-7c8d-a6c0-819281d6c050 (tranches 5 and 10-13 cannot deliver on proposed projects), 01a22220-5b1a-76e8-961c-9af58f47756b (a projection reads a second source and the four surfaces drift apart), 01a22220-624e-723c-a4be-4bdeca90e3cb (an approved imported action is executable by a tenant that should not see it).\n\n## Blueprint alignment\n\nLive delivery contracts cited: 01a2800d-66b0-7f9d-9681-d975ced7f458 (P0 programme definition, reissued under the published standing delegation), 01a27ffa-0dc5-71cd-acde-b593a99528e0 (T9 TOGAF ADM capability, reissued under the published standing delegation), 01a27ffe-d487-75b9-af5a-285e781ad0b0 (S04 action registry, reissued under the published standing delegation).\n\n## Decision\n\n**Continue.** Tranche 16 closes on this recorded review and tranche 17 \u2014 Architecture buildout is authorised. The w2v cutover and decommission project remains draft. The architecture buildout's 11 milestones and 28 work packages proceed under the authorised tranche: entry criteria met by the owner-authorised architecture decisions (#3100); the review of tranche 17 records continue, pause or stop on its exit criteria.\n",
  "card_id": null,
  "category": "tranche-review",
  "content_hash": "b8d65a04716334503b21a51af39e6ec1308220826e60747c725068504df67231",
  "content_type": "text/markdown",
  "created_at": "2026-12-25T11:06:24.214245Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2ace1-6cb4-749c-b896-cc6487aebc65",
  "kind": "document",
  "meta": {
    "category": "tranche-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "tranche-review",
      "claim_id": "output:01a29a56-7c1e-765f-a5d1-26d1741f3d59",
      "document_id": "01a29a56-7c1e-765f-a5d1-26d1741f3d59",
      "sha256": "b8d65a04716334503b21a51af39e6ec1308220826e60747c725068504df67231"
    },
    "sha256": "b8d65a04716334503b21a51af39e6ec1308220826e60747c725068504df67231",
    "size_bytes": 4184,
    "unit": "tranche-16"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4184,
  "status": "active",
  "title": "Tranche 16 review \u2014 continue (Tranche 17 \u2014 Architecture buildout authorised)",
  "unit": "tranche-16",
  "updated_at": "2026-12-25T11:06:24.214245Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Tranche review \u2014 tranche 16\n\nThe end-of-tranche review of tranche 16 of the conveyor buildout programme, decided by the programme owner on 2026-12-21.\n\n## Evidence\n\n- Programme: conveyor buildout `01a1d039-0d24-7d16-ae52-4841e96ccfac`; tranche 16 `01a249bc-72eb-7056-b6d7-b7f0cfcdfbe6` (\"Tranche 16\", planned, v2, review date 2027-01-15); tranche 17 `01a29281-cf55-7e8a-82bb-903f1b6a28e5` (\"Tranche 17 \u2014 Architecture buildout\", planned, v1).\n- Member project of tranche 16: w2v cutover and decommission `01a27f47-3740-7b2d-84ea-b5c6a7b1fe2f` (draft, tranche 16) \u2014 its recorded gate is that the old applications are retired and the drop register is signed with live probes passing.\n- Tranche 17 \u2014 Architecture buildout: five projects under membership tranche 17 \u2014 ARCH-PRELIM `01a29281-ea0a-765f-8ef6-2b5f0d015b7e`, ARCH-PRINCIPLES `01a29282-42d1-725f-b781-b520b50b6b6b`, ARCH-DATA `01a29282-637c-76e6-8ce2-c2f8c39a71f4`, ARCH-MODEL `01a29282-86e1-788b-8aaf-0b0dae1aa37d`, ARCH-BIZ `01a29282-a9f9-7212-8798-0311e8be4fc7` (all draft, awaiting activation). Its entry criteria record: the owner-authorised architecture buildout follows the 2026-12-19 architecture decisions (#3100) and the TOGAF architecture capability precedence; the 29 architecture units are opened and wave 1 (#3146\u2013#3149) is in flight.\n- Approved programme baselines: boundary `01a1fba9-d095-757c-91ed-afd21ecfa960`, governance `01a1fba9-9afd-72e3-b41b-dc4287153c35`, management `01a1fba9-308c-7cde-9d00-edb7f483f3af`.\n- Prior record: tranche 15 was authorised on 2026-12-15 by the tranche-14 continue review `01a27956-49c7-70ef-96a9-f24b3e79e6a3`.\n- Owner decision 2026-12-21: the TOGAF architecture capability is the most important part of the conveyor application (MSP and SAFe follow it); the architecture buildout proceeds as tranche 17 \u2014 Architecture buildout. The owner directs the tranche 16 review decision `continue`: tranche 16 closes on this review and tranche 17 is authorised.\n- Snapshot: `79fceed7904298b708171a343386509e145b8464` (origin/main at review time).\n\n## Benefit status\n\nThe programme's benefit profiles are recorded; this review makes no new benefit measurement claim. Profiles cited: 01a24254-95b3-7965-a84b-7db46e35d455 (B-LOOP), 01a1e9de-4e4f-757e-a8c8-bf3522e5adcf (B1), 01a1e9df-0308-7fdc-8492-32db1e582a2d (B2), 01a1e9df-0c4b-7807-b35c-5810ec418d45 (B3), 01a1e9df-1592-79a5-839e-037d8fe4251b (B4), 01a1e9df-1e42-7199-87e1-23c577c62f8e (B5), 01a1e9df-27b8-7827-ae4e-6d48ca5904e8 (B6), 01a20c80-c0c3-7788-9cc2-bb18a102a2f7 (B7), 01a21af9-cfcd-73ab-8eff-39cab33f7525 (B8), 01a27f47-4863-7268-b892-d3468bebd96b (B9), 01a27f47-4899-7328-aeee-80f416ff1699 (B10), 01a27f47-48cc-7737-a4fd-3c90e580de5d (B11), 01a27f47-48ff-7731-8531-75c4fb1eac5c (B12).\n\n## Risk and issue register\n\nThe open programme risk and issue register rows were reviewed. Risk rows cited: 01a1ffa9-032a-7792-98c3-a85aa9bad193 (V2 acceptance (#88/T12) remains open), 01a1ffa9-1b48-7f8b-974a-c8d8e5366922 (the six benefit baselines are placeholders), 01a1ffa9-3907-7c8d-a6c0-819281d6c050 (tranches 5 and 10-13 cannot deliver on proposed projects), 01a22220-5b1a-76e8-961c-9af58f47756b (a projection reads a second source and the four surfaces drift apart), 01a22220-624e-723c-a4be-4bdeca90e3cb (an approved imported action is executable by a tenant that should not see it).\n\n## Blueprint alignment\n\nLive delivery contracts cited: 01a2800d-66b0-7f9d-9681-d975ced7f458 (P0 programme definition, reissued under the published standing delegation), 01a27ffa-0dc5-71cd-acde-b593a99528e0 (T9 TOGAF ADM capability, reissued under the published standing delegation), 01a27ffe-d487-75b9-af5a-285e781ad0b0 (S04 action registry, reissued under the published standing delegation).\n\n## Decision\n\n**Continue.** Tranche 16 closes on this recorded review and tranche 17 \u2014 Architecture buildout is authorised. The w2v cutover and decommission project remains draft. The architecture buildout's 11 milestones and 28 work packages proceed under the authorised tranche: entry criteria met by the owner-authorised architecture decisions (#3100); the review of tranche 17 records continue, pause or stop on its exit criteria.\n",
  "card_id": null,
  "category": "tranche-review",
  "content_hash": "b8d65a04716334503b21a51af39e6ec1308220826e60747c725068504df67231",
  "content_type": "text/markdown",
  "created_at": "2026-12-25T11:06:24.214245Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2ace1-6cb4-749c-b896-cc6487aebc65",
  "kind": "document",
  "meta": {
    "category": "tranche-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "tranche-review",
      "claim_id": "output:01a29a56-7c1e-765f-a5d1-26d1741f3d59",
      "document_id": "01a29a56-7c1e-765f-a5d1-26d1741f3d59",
      "sha256": "b8d65a04716334503b21a51af39e6ec1308220826e60747c725068504df67231"
    },
    "sha256": "b8d65a04716334503b21a51af39e6ec1308220826e60747c725068504df67231",
    "size_bytes": 4184,
    "unit": "tranche-16"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-25T11:06:27.943239Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4184,
  "status": "active",
  "title": "Tranche 16 review \u2014 continue (Tranche 17 \u2014 Architecture buildout authorised)",
  "unit": "tranche-16",
  "updated_at": "2026-12-25T11:06:27.943239Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Tranche review \u2014 tranche 16\n\nThe end-of-tranche review of tranche 16 of the conveyor buildout programme, decided by the programme owner on 2026-12-21.\n\n## Evidence\n\n- Programme: conveyor buildout `01a1d039-0d24-7d16-ae52-4841e96ccfac`; tranche 16 `01a249bc-72eb-7056-b6d7-b7f0cfcdfbe6` (\"Tranche 16\", planned, v2, review date 2027-01-15); tranche 17 `01a29281-cf55-7e8a-82bb-903f1b6a28e5` (\"Tranche 17 \u2014 Architecture buildout\", planned, v1).\n- Member project of tranche 16: w2v cutover and decommission `01a27f47-3740-7b2d-84ea-b5c6a7b1fe2f` (draft, tranche 16) \u2014 its recorded gate is that the old applications are retired and the drop register is signed with live probes passing.\n- Tranche 17 \u2014 Architecture buildout: five projects under membership tranche 17 \u2014 ARCH-PRELIM `01a29281-ea0a-765f-8ef6-2b5f0d015b7e`, ARCH-PRINCIPLES `01a29282-42d1-725f-b781-b520b50b6b6b`, ARCH-DATA `01a29282-637c-76e6-8ce2-c2f8c39a71f4`, ARCH-MODEL `01a29282-86e1-788b-8aaf-0b0dae1aa37d`, ARCH-BIZ `01a29282-a9f9-7212-8798-0311e8be4fc7` (all draft, awaiting activation). Its entry criteria record: the owner-authorised architecture buildout follows the 2026-12-19 architecture decisions (#3100) and the TOGAF architecture capability precedence; the 29 architecture units are opened and wave 1 (#3146\u2013#3149) is in flight.\n- Approved programme baselines: boundary `01a1fba9-d095-757c-91ed-afd21ecfa960`, governance `01a1fba9-9afd-72e3-b41b-dc4287153c35`, management `01a1fba9-308c-7cde-9d00-edb7f483f3af`.\n- Prior record: tranche 15 was authorised on 2026-12-15 by the tranche-14 continue review `01a27956-49c7-70ef-96a9-f24b3e79e6a3`.\n- Owner decision 2026-12-21: the TOGAF architecture capability is the most important part of the conveyor application (MSP and SAFe follow it); the architecture buildout proceeds as tranche 17 \u2014 Architecture buildout. The owner directs the tranche 16 review decision `continue`: tranche 16 closes on this review and tranche 17 is authorised.\n- Snapshot: `79fceed7904298b708171a343386509e145b8464` (origin/main at review time).\n\n## Benefit status\n\nThe programme's benefit profiles are recorded; this review makes no new benefit measurement claim. Profiles cited: 01a24254-95b3-7965-a84b-7db46e35d455 (B-LOOP), 01a1e9de-4e4f-757e-a8c8-bf3522e5adcf (B1), 01a1e9df-0308-7fdc-8492-32db1e582a2d (B2), 01a1e9df-0c4b-7807-b35c-5810ec418d45 (B3), 01a1e9df-1592-79a5-839e-037d8fe4251b (B4), 01a1e9df-1e42-7199-87e1-23c577c62f8e (B5), 01a1e9df-27b8-7827-ae4e-6d48ca5904e8 (B6), 01a20c80-c0c3-7788-9cc2-bb18a102a2f7 (B7), 01a21af9-cfcd-73ab-8eff-39cab33f7525 (B8), 01a27f47-4863-7268-b892-d3468bebd96b (B9), 01a27f47-4899-7328-aeee-80f416ff1699 (B10), 01a27f47-48cc-7737-a4fd-3c90e580de5d (B11), 01a27f47-48ff-7731-8531-75c4fb1eac5c (B12).\n\n## Risk and issue register\n\nThe open programme risk and issue register rows were reviewed. Risk rows cited: 01a1ffa9-032a-7792-98c3-a85aa9bad193 (V2 acceptance (#88/T12) remains open), 01a1ffa9-1b48-7f8b-974a-c8d8e5366922 (the six benefit baselines are placeholders), 01a1ffa9-3907-7c8d-a6c0-819281d6c050 (tranches 5 and 10-13 cannot deliver on proposed projects), 01a22220-5b1a-76e8-961c-9af58f47756b (a projection reads a second source and the four surfaces drift apart), 01a22220-624e-723c-a4be-4bdeca90e3cb (an approved imported action is executable by a tenant that should not see it).\n\n## Blueprint alignment\n\nLive delivery contracts cited: 01a2800d-66b0-7f9d-9681-d975ced7f458 (P0 programme definition, reissued under the published standing delegation), 01a27ffa-0dc5-71cd-acde-b593a99528e0 (T9 TOGAF ADM capability, reissued under the published standing delegation), 01a27ffe-d487-75b9-af5a-285e781ad0b0 (S04 action registry, reissued under the published standing delegation).\n\n## Decision\n\n**Continue.** Tranche 16 closes on this recorded review and tranche 17 \u2014 Architecture buildout is authorised. The w2v cutover and decommission project remains draft. The architecture buildout's 11 milestones and 28 work packages proceed under the authorised tranche: entry criteria met by the owner-authorised architecture decisions (#3100); the review of tranche 17 records continue, pause or stop on its exit criteria.\n",
  "card_id": null,
  "category": "tranche-review",
  "content_hash": "b8d65a04716334503b21a51af39e6ec1308220826e60747c725068504df67231",
  "content_type": "text/markdown",
  "created_at": "2026-12-25T11:06:24.214245Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2ace1-6cb4-749c-b896-cc6487aebc65",
  "kind": "document",
  "meta": {
    "category": "tranche-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "tranche-review",
      "claim_id": "output:01a29a56-7c1e-765f-a5d1-26d1741f3d59",
      "document_id": "01a29a56-7c1e-765f-a5d1-26d1741f3d59",
      "sha256": "b8d65a04716334503b21a51af39e6ec1308220826e60747c725068504df67231"
    },
    "sha256": "b8d65a04716334503b21a51af39e6ec1308220826e60747c725068504df67231",
    "size_bytes": 4184,
    "unit": "tranche-16"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-25T11:06:27.943239Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4184,
  "status": "active",
  "title": "Tranche 16 review \u2014 continue (Tranche 17 \u2014 Architecture buildout authorised)",
  "unit": "tranche-16",
  "updated_at": "2026-12-25T11:06:27.943239Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-25T11:06:32.064409Z",
  "decisions": [],
  "description": "Re-author the tranche-review output 01a29a56-7c1e-765f-a5d1-26d1741f3d59 as a new version with the same body (sha256 b8d65a047163), then publish 01a2ace1-6cb4-749c-b896-cc6487aebc65 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2ace1-8bff-729d-9bec-30855610e32b",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2ace1-6cb4-749c-b896-cc6487aebc65",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2ace1-6cb4-749c-b896-cc6487aebc65",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-25T11:06:32.064409Z",
  "decisions": [],
  "description": "Re-author the tranche-review output 01a29a56-7c1e-765f-a5d1-26d1741f3d59 as a new version with the same body (sha256 b8d65a047163), then publish 01a2ace1-6cb4-749c-b896-cc6487aebc65 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2ace1-8bff-729d-9bec-30855610e32b",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2ace1-6cb4-749c-b896-cc6487aebc65",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2ace1-6cb4-749c-b896-cc6487aebc65",
  "version": 1
}
```
