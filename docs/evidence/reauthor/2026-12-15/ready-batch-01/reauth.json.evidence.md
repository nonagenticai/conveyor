# Re-author governance outputs — the governed batch

Every write this run made through `scripts/programme-record.py` (the deployed engine's operator path: ssh + `conveyor admin action invoke`, as the tenant's service actor) and the row each write read back.

```
== write: documents.compose ==
{
  "body": "# Tranche review \u2014 tranche 14\n\nThe end-of-tranche review of tranche 14 of the conveyor buildout programme, decided by the programme owner on 2026-12-15.\n\n## Evidence\n\n- Programme: conveyor buildout `01a1d039-0d24-7d16-ae52-4841e96ccfac`; tranche 14 `01a249bc-72b2-7dbc-9d64-14e3fb7f962e` (planned), review date 2026-12-06.\n- Member projects: M0 `01a249bc-6ac5-7a1d-afc3-1dca46207ebf` (active) \u2014 Programme registration, merqi consolidation increment; its recorded gate is that the definition set is published and adopted at the tranche-14 review and that no M1\u2013M7 unit is claimed before it. M2 `01a260f9-567f-7bf9-a803-d62df315f434` (paused) \u2014 Full capability design, content workspace and fabric orchestration; depends on M0.\n- Approved programme baselines: boundary `01a1fba9-d095-757c-91ed-afd21ecfa960`, governance `01a1fba9-9afd-72e3-b41b-dc4287153c35`, management `01a1fba9-308c-7cde-9d00-edb7f483f3af`.\n- Prior record: tranche 13 closed on 2026-12-03 by its terminal close review `01a23bfb-3aff-705d-9a29-cf93f04d48dc`.\n- Conformance audit at the fresh live snapshot of 2026-12-15: the SPEC_V2 decision register is complete to D86 (seven spec rows applied on 2026-12-15); the nine owner-decided rework packages remain tracked in #2487.\n\n## Benefit status\n\nThe programme's benefit profiles are recorded; this review makes no new benefit measurement claim. Profiles cited: 01a24254-95b3-7965-a84b-7db46e35d455, 01a1e9de-4e4f-757e-a8c8-bf3522e5adcf, 01a1e9df-0308-7fdc-8492-32db1e582a2d, 01a1e9df-0c4b-7807-b35c-5810ec418d45, 01a1e9df-1592-79a5-839e-037d8fe4251b, 01a1e9df-1e42-7199-87e1-23c577c62f8e, 01a1e9df-27b8-7827-ae4e-6d48ca5904e8, 01a20c80-c0c3-7788-9cc2-bb18a102a2f7, 01a21af9-cfcd-73ab-8eff-39cab33f7525.\n\n## Risk and issue register\n\nThe open programme risk and issue register rows were reviewed; neither tranche-14 project carries an unowned blocker. Risk rows cited: 01a2275c-e500-7d69-8f0c-9706aeca454a, 01a22778-20f4-720c-b25e-6dd03cc1047a, 01a22778-2be7-7c27-a6ce-9da58de8f069, 01a22778-355c-7cb8-bc17-575c24ee9635, 01a2275e-94b8-7ce3-be68-c60c2d56c160.\n\n## Decision\n\n**Continue.** Tranche 14 closes on this recorded review and tranche 15 is authorised. M0 remains active under its recorded gate: its definition set is published and adopted at this review, and no M1\u2013M7 unit is claimed before it. M2 remains paused pending M0. Condition: no M1\u2013M7 unit is claimed before M0's definition set is adopted.\n",
  "card_id": null,
  "category": "tranche-review",
  "content_hash": "a42f5c1afb2c97a7a0f48f57a99e4234058b1e8c1398b6d72b1d9a96515fe9d7",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:28:43.738722Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27af6-cab5-745c-bb7d-a94bac975291",
  "kind": "document",
  "meta": {
    "category": "tranche-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "tranche-review",
      "claim_id": "output:01a27955-12d1-739e-a0cb-12ec4b80819b",
      "document_id": "01a27955-12d1-739e-a0cb-12ec4b80819b",
      "sha256": "a42f5c1afb2c97a7a0f48f57a99e4234058b1e8c1398b6d72b1d9a96515fe9d7"
    },
    "sha256": "a42f5c1afb2c97a7a0f48f57a99e4234058b1e8c1398b6d72b1d9a96515fe9d7",
    "size_bytes": 2433,
    "unit": "tranche-14"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2433,
  "status": "active",
  "title": "Tranche 14 review \u2014 continue (merqi consolidation increment authorised)",
  "unit": "tranche-14",
  "updated_at": "2026-12-15T18:28:43.738722Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Tranche review \u2014 tranche 14\n\nThe end-of-tranche review of tranche 14 of the conveyor buildout programme, decided by the programme owner on 2026-12-15.\n\n## Evidence\n\n- Programme: conveyor buildout `01a1d039-0d24-7d16-ae52-4841e96ccfac`; tranche 14 `01a249bc-72b2-7dbc-9d64-14e3fb7f962e` (planned), review date 2026-12-06.\n- Member projects: M0 `01a249bc-6ac5-7a1d-afc3-1dca46207ebf` (active) \u2014 Programme registration, merqi consolidation increment; its recorded gate is that the definition set is published and adopted at the tranche-14 review and that no M1\u2013M7 unit is claimed before it. M2 `01a260f9-567f-7bf9-a803-d62df315f434` (paused) \u2014 Full capability design, content workspace and fabric orchestration; depends on M0.\n- Approved programme baselines: boundary `01a1fba9-d095-757c-91ed-afd21ecfa960`, governance `01a1fba9-9afd-72e3-b41b-dc4287153c35`, management `01a1fba9-308c-7cde-9d00-edb7f483f3af`.\n- Prior record: tranche 13 closed on 2026-12-03 by its terminal close review `01a23bfb-3aff-705d-9a29-cf93f04d48dc`.\n- Conformance audit at the fresh live snapshot of 2026-12-15: the SPEC_V2 decision register is complete to D86 (seven spec rows applied on 2026-12-15); the nine owner-decided rework packages remain tracked in #2487.\n\n## Benefit status\n\nThe programme's benefit profiles are recorded; this review makes no new benefit measurement claim. Profiles cited: 01a24254-95b3-7965-a84b-7db46e35d455, 01a1e9de-4e4f-757e-a8c8-bf3522e5adcf, 01a1e9df-0308-7fdc-8492-32db1e582a2d, 01a1e9df-0c4b-7807-b35c-5810ec418d45, 01a1e9df-1592-79a5-839e-037d8fe4251b, 01a1e9df-1e42-7199-87e1-23c577c62f8e, 01a1e9df-27b8-7827-ae4e-6d48ca5904e8, 01a20c80-c0c3-7788-9cc2-bb18a102a2f7, 01a21af9-cfcd-73ab-8eff-39cab33f7525.\n\n## Risk and issue register\n\nThe open programme risk and issue register rows were reviewed; neither tranche-14 project carries an unowned blocker. Risk rows cited: 01a2275c-e500-7d69-8f0c-9706aeca454a, 01a22778-20f4-720c-b25e-6dd03cc1047a, 01a22778-2be7-7c27-a6ce-9da58de8f069, 01a22778-355c-7cb8-bc17-575c24ee9635, 01a2275e-94b8-7ce3-be68-c60c2d56c160.\n\n## Decision\n\n**Continue.** Tranche 14 closes on this recorded review and tranche 15 is authorised. M0 remains active under its recorded gate: its definition set is published and adopted at this review, and no M1\u2013M7 unit is claimed before it. M2 remains paused pending M0. Condition: no M1\u2013M7 unit is claimed before M0's definition set is adopted.\n",
  "card_id": null,
  "category": "tranche-review",
  "content_hash": "a42f5c1afb2c97a7a0f48f57a99e4234058b1e8c1398b6d72b1d9a96515fe9d7",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:28:43.738722Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27af6-cab5-745c-bb7d-a94bac975291",
  "kind": "document",
  "meta": {
    "category": "tranche-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "tranche-review",
      "claim_id": "output:01a27955-12d1-739e-a0cb-12ec4b80819b",
      "document_id": "01a27955-12d1-739e-a0cb-12ec4b80819b",
      "sha256": "a42f5c1afb2c97a7a0f48f57a99e4234058b1e8c1398b6d72b1d9a96515fe9d7"
    },
    "sha256": "a42f5c1afb2c97a7a0f48f57a99e4234058b1e8c1398b6d72b1d9a96515fe9d7",
    "size_bytes": 2433,
    "unit": "tranche-14"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2433,
  "status": "active",
  "title": "Tranche 14 review \u2014 continue (merqi consolidation increment authorised)",
  "unit": "tranche-14",
  "updated_at": "2026-12-15T18:28:43.738722Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# PI plan \u2014 conveyor buildout, tranche 14\n\nThe programme increment carried by tranche 14: programme registration for the merqi consolidation increment (M0) and its dependent full capability design (M2, paused).\n\n## Objectives\n\n- Adopt M0's definition set at the tranche-14 end-of-tranche review; no M1\u2013M7 unit is claimed before it.\n- Keep M2 paused in tranche 14 pending M0's gate (M2 depends on M0).\n- Record the tranche-14 end-of-tranche review decision `continue` (owner decision 2026-12-15), closing tranche 14 and authorising tranche 15.\n\n## Plan\n\n- M0 `01a249bc-6ac5-7a1d-afc3-1dca46207ebf` (active, tranche 14): Programme registration \u2014 merqi consolidation increment; plan `docs/plans/merqi/M0-programme-registration.md`; gate: definition set published and adopted at the tranche-14 review; no M1\u2013M7 unit is claimed before it.\n- M2 `01a260f9-567f-7bf9-a803-d62df315f434` (paused, tranche 14): Full capability design \u2014 content workspace and fabric orchestration; plan `docs/plans/merqi/M0/briefs/M2-target-architecture.md`; typed dependency on M0.\n\n## WSJF order\n\n- M0 is the first candidate: it gates every M1\u2013M7 unit and carries the programme registration deliverable (definition set).\n- M2 follows M0; it is paused and is not selected for delivery until M0's definition set is adopted.\n\n## Capacity and WIP\n\n- WIP at this increment: two tranche-14 projects (M0 active, M2 paused); placement of CODING-DRILL and WEBSITE-PROSPECTS in tranche 14 is recorded by the owner (2026-12-15).\n\n## Evidence\n\n- Live tranche 14 row `01a249bc-72b2-7dbc-9d64-14e3fb7f962e` \u2014 state `closed`, review `01a27956-49c7-70ef-96a9-f24b3e79e6a3` (`continue`, 2026-12-15T10:53:46Z), document `01a27955-12d1-739e-a0cb-12ec4b80819b`.\n- Approved programme baselines: boundary `01a1fba9-d095-757c-91ed-afd21ecfa960`, governance `01a1fba9-9afd-72e3-b41b-dc4287153c35`, management `01a1fba9-308c-7cde-9d00-edb7f483f3af`.\n- Owner decisions 2026-12-15 (#2487): tranche 14 review continue; CODING-DRILL and WEBSITE-PROSPECTS placed in tranche 14; one approved ADR per project.\n\n## Dependencies\n\n- M2 depends on M0 (`needs`).\n- Both projects are in the conveyor buildout programme `01a1d039-0d24-7d16-ae52-4841e96ccfac`.\n\n## Backlog refinement\n\n- The tranche-14 refinement record is the item set above; M0's definition set adoption is the gate for the merqi M1\u2013M7 backlog.\n",
  "card_id": null,
  "category": "pi-plan",
  "content_hash": "c10ed0cad8ddf29df7372f0d3440f11aecd09741e1747f12878661ee13804517",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:28:43.785338Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27af6-caef-705f-b649-3880a9773e9c",
  "kind": "document",
  "meta": {
    "category": "pi-plan",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "pi-plan",
      "claim_id": "output:01a27957-5356-7671-a755-269a53f65193",
      "document_id": "01a27957-5356-7671-a755-269a53f65193",
      "sha256": "c10ed0cad8ddf29df7372f0d3440f11aecd09741e1747f12878661ee13804517"
    },
    "sha256": "c10ed0cad8ddf29df7372f0d3440f11aecd09741e1747f12878661ee13804517",
    "size_bytes": 2362,
    "unit": "tranche-14"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2362,
  "status": "active",
  "title": "PI Plan \u2014 conveyor buildout, tranche 14",
  "unit": "tranche-14",
  "updated_at": "2026-12-15T18:28:43.785338Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# PI plan \u2014 conveyor buildout, tranche 14\n\nThe programme increment carried by tranche 14: programme registration for the merqi consolidation increment (M0) and its dependent full capability design (M2, paused).\n\n## Objectives\n\n- Adopt M0's definition set at the tranche-14 end-of-tranche review; no M1\u2013M7 unit is claimed before it.\n- Keep M2 paused in tranche 14 pending M0's gate (M2 depends on M0).\n- Record the tranche-14 end-of-tranche review decision `continue` (owner decision 2026-12-15), closing tranche 14 and authorising tranche 15.\n\n## Plan\n\n- M0 `01a249bc-6ac5-7a1d-afc3-1dca46207ebf` (active, tranche 14): Programme registration \u2014 merqi consolidation increment; plan `docs/plans/merqi/M0-programme-registration.md`; gate: definition set published and adopted at the tranche-14 review; no M1\u2013M7 unit is claimed before it.\n- M2 `01a260f9-567f-7bf9-a803-d62df315f434` (paused, tranche 14): Full capability design \u2014 content workspace and fabric orchestration; plan `docs/plans/merqi/M0/briefs/M2-target-architecture.md`; typed dependency on M0.\n\n## WSJF order\n\n- M0 is the first candidate: it gates every M1\u2013M7 unit and carries the programme registration deliverable (definition set).\n- M2 follows M0; it is paused and is not selected for delivery until M0's definition set is adopted.\n\n## Capacity and WIP\n\n- WIP at this increment: two tranche-14 projects (M0 active, M2 paused); placement of CODING-DRILL and WEBSITE-PROSPECTS in tranche 14 is recorded by the owner (2026-12-15).\n\n## Evidence\n\n- Live tranche 14 row `01a249bc-72b2-7dbc-9d64-14e3fb7f962e` \u2014 state `closed`, review `01a27956-49c7-70ef-96a9-f24b3e79e6a3` (`continue`, 2026-12-15T10:53:46Z), document `01a27955-12d1-739e-a0cb-12ec4b80819b`.\n- Approved programme baselines: boundary `01a1fba9-d095-757c-91ed-afd21ecfa960`, governance `01a1fba9-9afd-72e3-b41b-dc4287153c35`, management `01a1fba9-308c-7cde-9d00-edb7f483f3af`.\n- Owner decisions 2026-12-15 (#2487): tranche 14 review continue; CODING-DRILL and WEBSITE-PROSPECTS placed in tranche 14; one approved ADR per project.\n\n## Dependencies\n\n- M2 depends on M0 (`needs`).\n- Both projects are in the conveyor buildout programme `01a1d039-0d24-7d16-ae52-4841e96ccfac`.\n\n## Backlog refinement\n\n- The tranche-14 refinement record is the item set above; M0's definition set adoption is the gate for the merqi M1\u2013M7 backlog.\n",
  "card_id": null,
  "category": "pi-plan",
  "content_hash": "c10ed0cad8ddf29df7372f0d3440f11aecd09741e1747f12878661ee13804517",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:28:43.785338Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27af6-caef-705f-b649-3880a9773e9c",
  "kind": "document",
  "meta": {
    "category": "pi-plan",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "pi-plan",
      "claim_id": "output:01a27957-5356-7671-a755-269a53f65193",
      "document_id": "01a27957-5356-7671-a755-269a53f65193",
      "sha256": "c10ed0cad8ddf29df7372f0d3440f11aecd09741e1747f12878661ee13804517"
    },
    "sha256": "c10ed0cad8ddf29df7372f0d3440f11aecd09741e1747f12878661ee13804517",
    "size_bytes": 2362,
    "unit": "tranche-14"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2362,
  "status": "active",
  "title": "PI Plan \u2014 conveyor buildout, tranche 14",
  "unit": "tranche-14",
  "updated_at": "2026-12-15T18:28:43.785338Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# PI objectives \u2014 conveyor buildout, tranche 14\n\nThe objectives carried by tranche 14, recorded at its end-of-tranche review.\n\n## Objectives\n\n- M0's definition set is published and adopted at the tranche-14 review, and no M1\u2013M7 unit is claimed before it.\n- M2 remains paused in tranche 14 pending M0's gate.\n- The tranche-14 end-of-tranche review decision `continue` is recorded, closing tranche 14 and authorising tranche 15.\n\n## Business value\n\n- Enabling value only: the tranche records the programme registration definition set (M0) that authorises the merqi M1\u2013M7 increment; no direct benefit is claimed by this increment.\n\n## Measurement\n\n- Acceptance is the tranche-14 review record `01a27956-49c7-70ef-96a9-f24b3e79e6a3` decided `continue` against the published tranche-review document `01a27955-12d1-739e-a0cb-12ec4b80819b`, and the conformance audit on a fresh live snapshot.\n\n## Evidence\n\n- Tranche 14 `01a249bc-72b2-7dbc-9d64-14e3fb7f962e`: state `closed`, review date 2026-12-15T10:53:46Z.\n- Tranche 15 `01a249bc-72cf-700f-b323-eea5181a52b8`: state `authorised`, authorisation review `01a27956-49c7-70ef-96a9-f24b3e79e6a3`.\n- Tranche-14 projects: M0 `01a249bc-6ac5-7a1d-afc3-1dca46207ebf` (active); M2 `01a260f9-567f-7bf9-a803-d62df315f434` (paused).\n\n## Risks\n\n- M0's gate is assumed met at this review; if the definition set is not adopted, no M1\u2013M7 unit is claimed.\n",
  "card_id": null,
  "category": "pi-objectives",
  "content_hash": "8834e45b16b1508d7c5b96550974aa954d7f099454dd270aaf753416e0d02229",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:28:43.897354Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27af6-cb61-72ca-8652-f055097f9fdd",
  "kind": "document",
  "meta": {
    "category": "pi-objectives",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "pi-objectives",
      "claim_id": "output:01a27957-5a37-766a-9872-ba947130ed92",
      "document_id": "01a27957-5a37-766a-9872-ba947130ed92",
      "sha256": "8834e45b16b1508d7c5b96550974aa954d7f099454dd270aaf753416e0d02229"
    },
    "sha256": "8834e45b16b1508d7c5b96550974aa954d7f099454dd270aaf753416e0d02229",
    "size_bytes": 1390,
    "unit": "tranche-14"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1390,
  "status": "active",
  "title": "PI objectives \u2014 conveyor buildout, tranche 14",
  "unit": "tranche-14",
  "updated_at": "2026-12-15T18:28:43.897354Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# PI objectives \u2014 conveyor buildout, tranche 14\n\nThe objectives carried by tranche 14, recorded at its end-of-tranche review.\n\n## Objectives\n\n- M0's definition set is published and adopted at the tranche-14 review, and no M1\u2013M7 unit is claimed before it.\n- M2 remains paused in tranche 14 pending M0's gate.\n- The tranche-14 end-of-tranche review decision `continue` is recorded, closing tranche 14 and authorising tranche 15.\n\n## Business value\n\n- Enabling value only: the tranche records the programme registration definition set (M0) that authorises the merqi M1\u2013M7 increment; no direct benefit is claimed by this increment.\n\n## Measurement\n\n- Acceptance is the tranche-14 review record `01a27956-49c7-70ef-96a9-f24b3e79e6a3` decided `continue` against the published tranche-review document `01a27955-12d1-739e-a0cb-12ec4b80819b`, and the conformance audit on a fresh live snapshot.\n\n## Evidence\n\n- Tranche 14 `01a249bc-72b2-7dbc-9d64-14e3fb7f962e`: state `closed`, review date 2026-12-15T10:53:46Z.\n- Tranche 15 `01a249bc-72cf-700f-b323-eea5181a52b8`: state `authorised`, authorisation review `01a27956-49c7-70ef-96a9-f24b3e79e6a3`.\n- Tranche-14 projects: M0 `01a249bc-6ac5-7a1d-afc3-1dca46207ebf` (active); M2 `01a260f9-567f-7bf9-a803-d62df315f434` (paused).\n\n## Risks\n\n- M0's gate is assumed met at this review; if the definition set is not adopted, no M1\u2013M7 unit is claimed.\n",
  "card_id": null,
  "category": "pi-objectives",
  "content_hash": "8834e45b16b1508d7c5b96550974aa954d7f099454dd270aaf753416e0d02229",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:28:43.897354Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27af6-cb61-72ca-8652-f055097f9fdd",
  "kind": "document",
  "meta": {
    "category": "pi-objectives",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "pi-objectives",
      "claim_id": "output:01a27957-5a37-766a-9872-ba947130ed92",
      "document_id": "01a27957-5a37-766a-9872-ba947130ed92",
      "sha256": "8834e45b16b1508d7c5b96550974aa954d7f099454dd270aaf753416e0d02229"
    },
    "sha256": "8834e45b16b1508d7c5b96550974aa954d7f099454dd270aaf753416e0d02229",
    "size_bytes": 1390,
    "unit": "tranche-14"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1390,
  "status": "active",
  "title": "PI objectives \u2014 conveyor buildout, tranche 14",
  "unit": "tranche-14",
  "updated_at": "2026-12-15T18:28:43.897354Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# PI objectives \u2014 conveyor buildout, tranche 14\n\nThe objectives carried by tranche 14, recorded at its end-of-tranche review.\n\n## Objectives\n\n- M0's definition set is published and adopted at the tranche-14 review, and no M1\u2013M7 unit is claimed before it.\n- M2 remains paused in tranche 14 pending M0's gate.\n- The tranche-14 end-of-tranche review decision `continue` is recorded, closing tranche 14 and authorising tranche 15.\n\n## Business value\n\n- Enabling value only: the tranche records the programme registration definition set (M0) that authorises the merqi M1\u2013M7 increment; no direct benefit is claimed by this increment.\n\n## Measurement\n\n- Acceptance is the tranche-14 review record `01a27956-49c7-70ef-96a9-f24b3e79e6a3` decided `continue` against the published tranche-review document `01a27955-12d1-739e-a0cb-12ec4b80819b`, and the conformance audit on a fresh live snapshot.\n\n## Evidence\n\n- Tranche 14 `01a249bc-72b2-7dbc-9d64-14e3fb7f962e`: state `closed`, review date 2026-12-15T10:53:46Z.\n- Tranche 15 `01a249bc-72cf-700f-b323-eea5181a52b8`: state `authorised`, authorisation review `01a27956-49c7-70ef-96a9-f24b3e79e6a3`.\n- Tranche-14 projects: M0 `01a249bc-6ac5-7a1d-afc3-1dca46207ebf` (active); M2 `01a260f9-567f-7bf9-a803-d62df315f434` (paused).\n\n## Risks\n\n- M0's gate is assumed met at this review; if the definition set is not adopted, no M1\u2013M7 unit is claimed.\n",
  "card_id": null,
  "category": "pi-objectives",
  "content_hash": "8834e45b16b1508d7c5b96550974aa954d7f099454dd270aaf753416e0d02229",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:28:43.897354Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27af6-cb61-72ca-8652-f055097f9fdd",
  "kind": "document",
  "meta": {
    "category": "pi-objectives",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "pi-objectives",
      "claim_id": "output:01a27957-5a37-766a-9872-ba947130ed92",
      "document_id": "01a27957-5a37-766a-9872-ba947130ed92",
      "sha256": "8834e45b16b1508d7c5b96550974aa954d7f099454dd270aaf753416e0d02229"
    },
    "sha256": "8834e45b16b1508d7c5b96550974aa954d7f099454dd270aaf753416e0d02229",
    "size_bytes": 1390,
    "unit": "tranche-14"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-15T18:28:47.612114Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1390,
  "status": "active",
  "title": "PI objectives \u2014 conveyor buildout, tranche 14",
  "unit": "tranche-14",
  "updated_at": "2026-12-15T18:28:47.612114Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# PI objectives \u2014 conveyor buildout, tranche 14\n\nThe objectives carried by tranche 14, recorded at its end-of-tranche review.\n\n## Objectives\n\n- M0's definition set is published and adopted at the tranche-14 review, and no M1\u2013M7 unit is claimed before it.\n- M2 remains paused in tranche 14 pending M0's gate.\n- The tranche-14 end-of-tranche review decision `continue` is recorded, closing tranche 14 and authorising tranche 15.\n\n## Business value\n\n- Enabling value only: the tranche records the programme registration definition set (M0) that authorises the merqi M1\u2013M7 increment; no direct benefit is claimed by this increment.\n\n## Measurement\n\n- Acceptance is the tranche-14 review record `01a27956-49c7-70ef-96a9-f24b3e79e6a3` decided `continue` against the published tranche-review document `01a27955-12d1-739e-a0cb-12ec4b80819b`, and the conformance audit on a fresh live snapshot.\n\n## Evidence\n\n- Tranche 14 `01a249bc-72b2-7dbc-9d64-14e3fb7f962e`: state `closed`, review date 2026-12-15T10:53:46Z.\n- Tranche 15 `01a249bc-72cf-700f-b323-eea5181a52b8`: state `authorised`, authorisation review `01a27956-49c7-70ef-96a9-f24b3e79e6a3`.\n- Tranche-14 projects: M0 `01a249bc-6ac5-7a1d-afc3-1dca46207ebf` (active); M2 `01a260f9-567f-7bf9-a803-d62df315f434` (paused).\n\n## Risks\n\n- M0's gate is assumed met at this review; if the definition set is not adopted, no M1\u2013M7 unit is claimed.\n",
  "card_id": null,
  "category": "pi-objectives",
  "content_hash": "8834e45b16b1508d7c5b96550974aa954d7f099454dd270aaf753416e0d02229",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:28:43.897354Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27af6-cb61-72ca-8652-f055097f9fdd",
  "kind": "document",
  "meta": {
    "category": "pi-objectives",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "pi-objectives",
      "claim_id": "output:01a27957-5a37-766a-9872-ba947130ed92",
      "document_id": "01a27957-5a37-766a-9872-ba947130ed92",
      "sha256": "8834e45b16b1508d7c5b96550974aa954d7f099454dd270aaf753416e0d02229"
    },
    "sha256": "8834e45b16b1508d7c5b96550974aa954d7f099454dd270aaf753416e0d02229",
    "size_bytes": 1390,
    "unit": "tranche-14"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-15T18:28:47.612114Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1390,
  "status": "active",
  "title": "PI objectives \u2014 conveyor buildout, tranche 14",
  "unit": "tranche-14",
  "updated_at": "2026-12-15T18:28:47.612114Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Tranche review \u2014 tranche 14\n\nThe end-of-tranche review of tranche 14 of the conveyor buildout programme, decided by the programme owner on 2026-12-15.\n\n## Evidence\n\n- Programme: conveyor buildout `01a1d039-0d24-7d16-ae52-4841e96ccfac`; tranche 14 `01a249bc-72b2-7dbc-9d64-14e3fb7f962e` (planned), review date 2026-12-06.\n- Member projects: M0 `01a249bc-6ac5-7a1d-afc3-1dca46207ebf` (active) \u2014 Programme registration, merqi consolidation increment; its recorded gate is that the definition set is published and adopted at the tranche-14 review and that no M1\u2013M7 unit is claimed before it. M2 `01a260f9-567f-7bf9-a803-d62df315f434` (paused) \u2014 Full capability design, content workspace and fabric orchestration; depends on M0.\n- Approved programme baselines: boundary `01a1fba9-d095-757c-91ed-afd21ecfa960`, governance `01a1fba9-9afd-72e3-b41b-dc4287153c35`, management `01a1fba9-308c-7cde-9d00-edb7f483f3af`.\n- Prior record: tranche 13 closed on 2026-12-03 by its terminal close review `01a23bfb-3aff-705d-9a29-cf93f04d48dc`.\n- Conformance audit at the fresh live snapshot of 2026-12-15: the SPEC_V2 decision register is complete to D86 (seven spec rows applied on 2026-12-15); the nine owner-decided rework packages remain tracked in #2487.\n\n## Benefit status\n\nThe programme's benefit profiles are recorded; this review makes no new benefit measurement claim. Profiles cited: 01a24254-95b3-7965-a84b-7db46e35d455, 01a1e9de-4e4f-757e-a8c8-bf3522e5adcf, 01a1e9df-0308-7fdc-8492-32db1e582a2d, 01a1e9df-0c4b-7807-b35c-5810ec418d45, 01a1e9df-1592-79a5-839e-037d8fe4251b, 01a1e9df-1e42-7199-87e1-23c577c62f8e, 01a1e9df-27b8-7827-ae4e-6d48ca5904e8, 01a20c80-c0c3-7788-9cc2-bb18a102a2f7, 01a21af9-cfcd-73ab-8eff-39cab33f7525.\n\n## Risk and issue register\n\nThe open programme risk and issue register rows were reviewed; neither tranche-14 project carries an unowned blocker. Risk rows cited: 01a2275c-e500-7d69-8f0c-9706aeca454a, 01a22778-20f4-720c-b25e-6dd03cc1047a, 01a22778-2be7-7c27-a6ce-9da58de8f069, 01a22778-355c-7cb8-bc17-575c24ee9635, 01a2275e-94b8-7ce3-be68-c60c2d56c160.\n\n## Decision\n\n**Continue.** Tranche 14 closes on this recorded review and tranche 15 is authorised. M0 remains active under its recorded gate: its definition set is published and adopted at this review, and no M1\u2013M7 unit is claimed before it. M2 remains paused pending M0. Condition: no M1\u2013M7 unit is claimed before M0's definition set is adopted.\n",
  "card_id": null,
  "category": "tranche-review",
  "content_hash": "a42f5c1afb2c97a7a0f48f57a99e4234058b1e8c1398b6d72b1d9a96515fe9d7",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:28:43.738722Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27af6-cab5-745c-bb7d-a94bac975291",
  "kind": "document",
  "meta": {
    "category": "tranche-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "tranche-review",
      "claim_id": "output:01a27955-12d1-739e-a0cb-12ec4b80819b",
      "document_id": "01a27955-12d1-739e-a0cb-12ec4b80819b",
      "sha256": "a42f5c1afb2c97a7a0f48f57a99e4234058b1e8c1398b6d72b1d9a96515fe9d7"
    },
    "sha256": "a42f5c1afb2c97a7a0f48f57a99e4234058b1e8c1398b6d72b1d9a96515fe9d7",
    "size_bytes": 2433,
    "unit": "tranche-14"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-15T18:28:47.485582Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2433,
  "status": "active",
  "title": "Tranche 14 review \u2014 continue (merqi consolidation increment authorised)",
  "unit": "tranche-14",
  "updated_at": "2026-12-15T18:28:47.485582Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Tranche review \u2014 tranche 14\n\nThe end-of-tranche review of tranche 14 of the conveyor buildout programme, decided by the programme owner on 2026-12-15.\n\n## Evidence\n\n- Programme: conveyor buildout `01a1d039-0d24-7d16-ae52-4841e96ccfac`; tranche 14 `01a249bc-72b2-7dbc-9d64-14e3fb7f962e` (planned), review date 2026-12-06.\n- Member projects: M0 `01a249bc-6ac5-7a1d-afc3-1dca46207ebf` (active) \u2014 Programme registration, merqi consolidation increment; its recorded gate is that the definition set is published and adopted at the tranche-14 review and that no M1\u2013M7 unit is claimed before it. M2 `01a260f9-567f-7bf9-a803-d62df315f434` (paused) \u2014 Full capability design, content workspace and fabric orchestration; depends on M0.\n- Approved programme baselines: boundary `01a1fba9-d095-757c-91ed-afd21ecfa960`, governance `01a1fba9-9afd-72e3-b41b-dc4287153c35`, management `01a1fba9-308c-7cde-9d00-edb7f483f3af`.\n- Prior record: tranche 13 closed on 2026-12-03 by its terminal close review `01a23bfb-3aff-705d-9a29-cf93f04d48dc`.\n- Conformance audit at the fresh live snapshot of 2026-12-15: the SPEC_V2 decision register is complete to D86 (seven spec rows applied on 2026-12-15); the nine owner-decided rework packages remain tracked in #2487.\n\n## Benefit status\n\nThe programme's benefit profiles are recorded; this review makes no new benefit measurement claim. Profiles cited: 01a24254-95b3-7965-a84b-7db46e35d455, 01a1e9de-4e4f-757e-a8c8-bf3522e5adcf, 01a1e9df-0308-7fdc-8492-32db1e582a2d, 01a1e9df-0c4b-7807-b35c-5810ec418d45, 01a1e9df-1592-79a5-839e-037d8fe4251b, 01a1e9df-1e42-7199-87e1-23c577c62f8e, 01a1e9df-27b8-7827-ae4e-6d48ca5904e8, 01a20c80-c0c3-7788-9cc2-bb18a102a2f7, 01a21af9-cfcd-73ab-8eff-39cab33f7525.\n\n## Risk and issue register\n\nThe open programme risk and issue register rows were reviewed; neither tranche-14 project carries an unowned blocker. Risk rows cited: 01a2275c-e500-7d69-8f0c-9706aeca454a, 01a22778-20f4-720c-b25e-6dd03cc1047a, 01a22778-2be7-7c27-a6ce-9da58de8f069, 01a22778-355c-7cb8-bc17-575c24ee9635, 01a2275e-94b8-7ce3-be68-c60c2d56c160.\n\n## Decision\n\n**Continue.** Tranche 14 closes on this recorded review and tranche 15 is authorised. M0 remains active under its recorded gate: its definition set is published and adopted at this review, and no M1\u2013M7 unit is claimed before it. M2 remains paused pending M0. Condition: no M1\u2013M7 unit is claimed before M0's definition set is adopted.\n",
  "card_id": null,
  "category": "tranche-review",
  "content_hash": "a42f5c1afb2c97a7a0f48f57a99e4234058b1e8c1398b6d72b1d9a96515fe9d7",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:28:43.738722Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27af6-cab5-745c-bb7d-a94bac975291",
  "kind": "document",
  "meta": {
    "category": "tranche-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "tranche-review",
      "claim_id": "output:01a27955-12d1-739e-a0cb-12ec4b80819b",
      "document_id": "01a27955-12d1-739e-a0cb-12ec4b80819b",
      "sha256": "a42f5c1afb2c97a7a0f48f57a99e4234058b1e8c1398b6d72b1d9a96515fe9d7"
    },
    "sha256": "a42f5c1afb2c97a7a0f48f57a99e4234058b1e8c1398b6d72b1d9a96515fe9d7",
    "size_bytes": 2433,
    "unit": "tranche-14"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-15T18:28:47.485582Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2433,
  "status": "active",
  "title": "Tranche 14 review \u2014 continue (merqi consolidation increment authorised)",
  "unit": "tranche-14",
  "updated_at": "2026-12-15T18:28:47.485582Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# PI plan \u2014 conveyor buildout, tranche 14\n\nThe programme increment carried by tranche 14: programme registration for the merqi consolidation increment (M0) and its dependent full capability design (M2, paused).\n\n## Objectives\n\n- Adopt M0's definition set at the tranche-14 end-of-tranche review; no M1\u2013M7 unit is claimed before it.\n- Keep M2 paused in tranche 14 pending M0's gate (M2 depends on M0).\n- Record the tranche-14 end-of-tranche review decision `continue` (owner decision 2026-12-15), closing tranche 14 and authorising tranche 15.\n\n## Plan\n\n- M0 `01a249bc-6ac5-7a1d-afc3-1dca46207ebf` (active, tranche 14): Programme registration \u2014 merqi consolidation increment; plan `docs/plans/merqi/M0-programme-registration.md`; gate: definition set published and adopted at the tranche-14 review; no M1\u2013M7 unit is claimed before it.\n- M2 `01a260f9-567f-7bf9-a803-d62df315f434` (paused, tranche 14): Full capability design \u2014 content workspace and fabric orchestration; plan `docs/plans/merqi/M0/briefs/M2-target-architecture.md`; typed dependency on M0.\n\n## WSJF order\n\n- M0 is the first candidate: it gates every M1\u2013M7 unit and carries the programme registration deliverable (definition set).\n- M2 follows M0; it is paused and is not selected for delivery until M0's definition set is adopted.\n\n## Capacity and WIP\n\n- WIP at this increment: two tranche-14 projects (M0 active, M2 paused); placement of CODING-DRILL and WEBSITE-PROSPECTS in tranche 14 is recorded by the owner (2026-12-15).\n\n## Evidence\n\n- Live tranche 14 row `01a249bc-72b2-7dbc-9d64-14e3fb7f962e` \u2014 state `closed`, review `01a27956-49c7-70ef-96a9-f24b3e79e6a3` (`continue`, 2026-12-15T10:53:46Z), document `01a27955-12d1-739e-a0cb-12ec4b80819b`.\n- Approved programme baselines: boundary `01a1fba9-d095-757c-91ed-afd21ecfa960`, governance `01a1fba9-9afd-72e3-b41b-dc4287153c35`, management `01a1fba9-308c-7cde-9d00-edb7f483f3af`.\n- Owner decisions 2026-12-15 (#2487): tranche 14 review continue; CODING-DRILL and WEBSITE-PROSPECTS placed in tranche 14; one approved ADR per project.\n\n## Dependencies\n\n- M2 depends on M0 (`needs`).\n- Both projects are in the conveyor buildout programme `01a1d039-0d24-7d16-ae52-4841e96ccfac`.\n\n## Backlog refinement\n\n- The tranche-14 refinement record is the item set above; M0's definition set adoption is the gate for the merqi M1\u2013M7 backlog.\n",
  "card_id": null,
  "category": "pi-plan",
  "content_hash": "c10ed0cad8ddf29df7372f0d3440f11aecd09741e1747f12878661ee13804517",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:28:43.785338Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27af6-caef-705f-b649-3880a9773e9c",
  "kind": "document",
  "meta": {
    "category": "pi-plan",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "pi-plan",
      "claim_id": "output:01a27957-5356-7671-a755-269a53f65193",
      "document_id": "01a27957-5356-7671-a755-269a53f65193",
      "sha256": "c10ed0cad8ddf29df7372f0d3440f11aecd09741e1747f12878661ee13804517"
    },
    "sha256": "c10ed0cad8ddf29df7372f0d3440f11aecd09741e1747f12878661ee13804517",
    "size_bytes": 2362,
    "unit": "tranche-14"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-15T18:28:47.506609Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2362,
  "status": "active",
  "title": "PI Plan \u2014 conveyor buildout, tranche 14",
  "unit": "tranche-14",
  "updated_at": "2026-12-15T18:28:47.506609Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# PI plan \u2014 conveyor buildout, tranche 14\n\nThe programme increment carried by tranche 14: programme registration for the merqi consolidation increment (M0) and its dependent full capability design (M2, paused).\n\n## Objectives\n\n- Adopt M0's definition set at the tranche-14 end-of-tranche review; no M1\u2013M7 unit is claimed before it.\n- Keep M2 paused in tranche 14 pending M0's gate (M2 depends on M0).\n- Record the tranche-14 end-of-tranche review decision `continue` (owner decision 2026-12-15), closing tranche 14 and authorising tranche 15.\n\n## Plan\n\n- M0 `01a249bc-6ac5-7a1d-afc3-1dca46207ebf` (active, tranche 14): Programme registration \u2014 merqi consolidation increment; plan `docs/plans/merqi/M0-programme-registration.md`; gate: definition set published and adopted at the tranche-14 review; no M1\u2013M7 unit is claimed before it.\n- M2 `01a260f9-567f-7bf9-a803-d62df315f434` (paused, tranche 14): Full capability design \u2014 content workspace and fabric orchestration; plan `docs/plans/merqi/M0/briefs/M2-target-architecture.md`; typed dependency on M0.\n\n## WSJF order\n\n- M0 is the first candidate: it gates every M1\u2013M7 unit and carries the programme registration deliverable (definition set).\n- M2 follows M0; it is paused and is not selected for delivery until M0's definition set is adopted.\n\n## Capacity and WIP\n\n- WIP at this increment: two tranche-14 projects (M0 active, M2 paused); placement of CODING-DRILL and WEBSITE-PROSPECTS in tranche 14 is recorded by the owner (2026-12-15).\n\n## Evidence\n\n- Live tranche 14 row `01a249bc-72b2-7dbc-9d64-14e3fb7f962e` \u2014 state `closed`, review `01a27956-49c7-70ef-96a9-f24b3e79e6a3` (`continue`, 2026-12-15T10:53:46Z), document `01a27955-12d1-739e-a0cb-12ec4b80819b`.\n- Approved programme baselines: boundary `01a1fba9-d095-757c-91ed-afd21ecfa960`, governance `01a1fba9-9afd-72e3-b41b-dc4287153c35`, management `01a1fba9-308c-7cde-9d00-edb7f483f3af`.\n- Owner decisions 2026-12-15 (#2487): tranche 14 review continue; CODING-DRILL and WEBSITE-PROSPECTS placed in tranche 14; one approved ADR per project.\n\n## Dependencies\n\n- M2 depends on M0 (`needs`).\n- Both projects are in the conveyor buildout programme `01a1d039-0d24-7d16-ae52-4841e96ccfac`.\n\n## Backlog refinement\n\n- The tranche-14 refinement record is the item set above; M0's definition set adoption is the gate for the merqi M1\u2013M7 backlog.\n",
  "card_id": null,
  "category": "pi-plan",
  "content_hash": "c10ed0cad8ddf29df7372f0d3440f11aecd09741e1747f12878661ee13804517",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:28:43.785338Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27af6-caef-705f-b649-3880a9773e9c",
  "kind": "document",
  "meta": {
    "category": "pi-plan",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "pi-plan",
      "claim_id": "output:01a27957-5356-7671-a755-269a53f65193",
      "document_id": "01a27957-5356-7671-a755-269a53f65193",
      "sha256": "c10ed0cad8ddf29df7372f0d3440f11aecd09741e1747f12878661ee13804517"
    },
    "sha256": "c10ed0cad8ddf29df7372f0d3440f11aecd09741e1747f12878661ee13804517",
    "size_bytes": 2362,
    "unit": "tranche-14"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-15T18:28:47.506609Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2362,
  "status": "active",
  "title": "PI Plan \u2014 conveyor buildout, tranche 14",
  "unit": "tranche-14",
  "updated_at": "2026-12-15T18:28:47.506609Z",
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
  "created_at": "2026-12-15T18:28:51.147263Z",
  "decisions": [],
  "description": "Re-author the pi-objectives output 01a27957-5a37-766a-9872-ba947130ed92 as a new version with the same body (sha256 8834e45b16b1), then publish 01a27af6-cb61-72ca-8652-f055097f9fdd under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27af6-e83e-7bf4-8518-cb5f05c95fe7",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27af6-cb61-72ca-8652-f055097f9fdd",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27af6-cb61-72ca-8652-f055097f9fdd",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:28:51.147263Z",
  "decisions": [],
  "description": "Re-author the pi-objectives output 01a27957-5a37-766a-9872-ba947130ed92 as a new version with the same body (sha256 8834e45b16b1), then publish 01a27af6-cb61-72ca-8652-f055097f9fdd under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27af6-e83e-7bf4-8518-cb5f05c95fe7",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27af6-cb61-72ca-8652-f055097f9fdd",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27af6-cb61-72ca-8652-f055097f9fdd",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:28:51.255109Z",
  "decisions": [],
  "description": "Re-author the pi-plan output 01a27957-5356-7671-a755-269a53f65193 as a new version with the same body (sha256 c10ed0cad8dd), then publish 01a27af6-caef-705f-b649-3880a9773e9c under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27af6-e8a6-7aa4-a42e-01ce768fcc8b",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27af6-caef-705f-b649-3880a9773e9c",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27af6-caef-705f-b649-3880a9773e9c",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:28:51.255109Z",
  "decisions": [],
  "description": "Re-author the pi-plan output 01a27957-5356-7671-a755-269a53f65193 as a new version with the same body (sha256 c10ed0cad8dd), then publish 01a27af6-caef-705f-b649-3880a9773e9c under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27af6-e8a6-7aa4-a42e-01ce768fcc8b",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27af6-caef-705f-b649-3880a9773e9c",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27af6-caef-705f-b649-3880a9773e9c",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:28:51.254474Z",
  "decisions": [],
  "description": "Re-author the tranche-review output 01a27955-12d1-739e-a0cb-12ec4b80819b as a new version with the same body (sha256 a42f5c1afb2c), then publish 01a27af6-cab5-745c-bb7d-a94bac975291 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27af6-e8a4-7b94-9da4-0bdeb1765fd3",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27af6-cab5-745c-bb7d-a94bac975291",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27af6-cab5-745c-bb7d-a94bac975291",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:28:51.254474Z",
  "decisions": [],
  "description": "Re-author the tranche-review output 01a27955-12d1-739e-a0cb-12ec4b80819b as a new version with the same body (sha256 a42f5c1afb2c), then publish 01a27af6-cab5-745c-bb7d-a94bac975291 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27af6-e8a4-7b94-9da4-0bdeb1765fd3",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27af6-cab5-745c-bb7d-a94bac975291",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27af6-cab5-745c-bb7d-a94bac975291",
  "version": 1
}
```
