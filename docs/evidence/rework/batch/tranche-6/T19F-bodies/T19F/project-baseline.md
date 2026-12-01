# Project Baseline — Decision-forum governance (follow-on)

## Scope

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:55:20.441335+00:00",
      "id": "01a22872-7915-7078-81c6-532c8b9bcf86",
      "kind": "scope",
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
        "register": [
          {
            "code": "T19F-B3",
            "id": "01a22872-7126-77e4-982d-6cc2f8439e00",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One meeting per cadence slot, without a stronger scheduling contract"
          },
          {
            "code": "T19F-B2",
            "id": "01a22872-69af-7ea1-bfce-7f7cd881f6d3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Board decisions are bound to the forum that took them"
          },
          {
            "code": "T19F-B1",
            "id": "01a22872-6318-711f-88cd-6e8ba17dbf4e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Forum policy changes without mutating history"
          },
          {
            "code": "T19F-D2",
            "id": "01a22872-5c70-7583-844a-3f0122b35652",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T19F is the last delivery member of tranche 6"
          },
          {
            "code": "T19F-D1",
            "id": "01a22872-5606-7e0a-a980-0d61e6d115cf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T19F depends on T19 and T17 and on the tranche-5 authority"
          },
          {
            "code": "T19F-A3",
            "id": "01a22872-4ff8-7e6e-b123-0185b7e597fe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "T19's uq_meeting_live remains the slot rule"
          },
          {
            "code": "T19F-A2",
            "id": "01a22872-49e6-704b-b81b-d207996dc1c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The direct architecture.board_decide path stays unchanged"
          },
          {
            "code": "T19F-A1",
            "id": "01a22872-436d-7826-b7d0-678493c1863f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T19F"
          },
          {
            "code": "T19F-I2",
            "id": "01a22872-3d40-7326-91ed-0327a149898b",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Closure is deferred to the tranche-6 review by the plan's own \u00a710"
          },
          {
            "code": "T19F-I1",
            "id": "01a22872-369f-7096-9ae5-45934db7675e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record carried no lifecycle set for T19F; this pack supplies it retrospectively"
          },
          {
            "code": "T19F-R2",
            "id": "01a22872-3031-7394-8e59-ecd04920293a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate depends on the record the transport reaches, not on a hermetic fixture"
          },
          {
            "code": "T19F-R1",
            "id": "01a22872-28e6-7c75-9e52-eb6e92969297",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate's approval lookup does not page, so a busy record can hide the sitting's row"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22872-790a-7458-bb0c-cdcfa4cfff33",
            "job_size": 14,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 6,
            "title": "Decision-forum governance \u2014 versioned policy, bound board sittings and cadence materialisation"
          }
        ]
      },
      "taken_at": "2026-11-29T17:55:20.441335+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:55:20.441335+00:00",
      "id": "01a22872-7915-7078-81c6-532c8b9bcf86",
      "kind": "scope",
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
        "register": [
          {
            "code": "T19F-B3",
            "id": "01a22872-7126-77e4-982d-6cc2f8439e00",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One meeting per cadence slot, without a stronger scheduling contract"
          },
          {
            "code": "T19F-B2",
            "id": "01a22872-69af-7ea1-bfce-7f7cd881f6d3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Board decisions are bound to the forum that took them"
          },
          {
            "code": "T19F-B1",
            "id": "01a22872-6318-711f-88cd-6e8ba17dbf4e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Forum policy changes without mutating history"
          },
          {
            "code": "T19F-D2",
            "id": "01a22872-5c70-7583-844a-3f0122b35652",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T19F is the last delivery member of tranche 6"
          },
          {
            "code": "T19F-D1",
            "id": "01a22872-5606-7e0a-a980-0d61e6d115cf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T19F depends on T19 and T17 and on the tranche-5 authority"
          },
          {
            "code": "T19F-A3",
            "id": "01a22872-4ff8-7e6e-b123-0185b7e597fe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "T19's uq_meeting_live remains the slot rule"
          },
          {
            "code": "T19F-A2",
            "id": "01a22872-49e6-704b-b81b-d207996dc1c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The direct architecture.board_decide path stays unchanged"
          },
          {
            "code": "T19F-A1",
            "id": "01a22872-436d-7826-b7d0-678493c1863f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T19F"
          },
          {
            "code": "T19F-I2",
            "id": "01a22872-3d40-7326-91ed-0327a149898b",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Closure is deferred to the tranche-6 review by the plan's own \u00a710"
          },
          {
            "code": "T19F-I1",
            "id": "01a22872-369f-7096-9ae5-45934db7675e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record carried no lifecycle set for T19F; this pack supplies it retrospectively"
          },
          {
            "code": "T19F-R2",
            "id": "01a22872-3031-7394-8e59-ecd04920293a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate depends on the record the transport reaches, not on a hermetic fixture"
          },
          {
            "code": "T19F-R1",
            "id": "01a22872-28e6-7c75-9e52-eb6e92969297",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate's approval lookup does not page, so a busy record can hide the sitting's row"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22872-790a-7458-bb0c-cdcfa4cfff33",
            "job_size": 14,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 6,
            "title": "Decision-forum governance \u2014 versioned policy, bound board sittings and cadence materialisation"
          }
        ]
      },
      "taken_at": "2026-11-29T17:55:20.441335+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:55:22.537075+00:00",
      "id": "01a22872-8145-7f25-80b2-0505ed64d41d",
      "kind": "schedule",
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
        "register": [
          {
            "code": "T19F-B3",
            "id": "01a22872-7126-77e4-982d-6cc2f8439e00",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One meeting per cadence slot, without a stronger scheduling contract"
          },
          {
            "code": "T19F-B2",
            "id": "01a22872-69af-7ea1-bfce-7f7cd881f6d3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Board decisions are bound to the forum that took them"
          },
          {
            "code": "T19F-B1",
            "id": "01a22872-6318-711f-88cd-6e8ba17dbf4e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Forum policy changes without mutating history"
          },
          {
            "code": "T19F-D2",
            "id": "01a22872-5c70-7583-844a-3f0122b35652",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T19F is the last delivery member of tranche 6"
          },
          {
            "code": "T19F-D1",
            "id": "01a22872-5606-7e0a-a980-0d61e6d115cf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T19F depends on T19 and T17 and on the tranche-5 authority"
          },
          {
            "code": "T19F-A3",
            "id": "01a22872-4ff8-7e6e-b123-0185b7e597fe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "T19's uq_meeting_live remains the slot rule"
          },
          {
            "code": "T19F-A2",
            "id": "01a22872-49e6-704b-b81b-d207996dc1c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The direct architecture.board_decide path stays unchanged"
          },
          {
            "code": "T19F-A1",
            "id": "01a22872-436d-7826-b7d0-678493c1863f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T19F"
          },
          {
            "code": "T19F-I2",
            "id": "01a22872-3d40-7326-91ed-0327a149898b",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Closure is deferred to the tranche-6 review by the plan's own \u00a710"
          },
          {
            "code": "T19F-I1",
            "id": "01a22872-369f-7096-9ae5-45934db7675e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record carried no lifecycle set for T19F; this pack supplies it retrospectively"
          },
          {
            "code": "T19F-R2",
            "id": "01a22872-3031-7394-8e59-ecd04920293a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate depends on the record the transport reaches, not on a hermetic fixture"
          },
          {
            "code": "T19F-R1",
            "id": "01a22872-28e6-7c75-9e52-eb6e92969297",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate's approval lookup does not page, so a busy record can hide the sitting's row"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22872-790a-7458-bb0c-cdcfa4cfff33",
            "job_size": 14,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 6,
            "title": "Decision-forum governance \u2014 versioned policy, bound board sittings and cadence materialisation"
          }
        ]
      },
      "taken_at": "2026-11-29T17:55:22.537075+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:55:26.2709+00:00",
      "id": "01a22872-8fd7-77d9-93ca-b50edc7872ca",
      "kind": "cost",
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
        "register": [
          {
            "code": "T19F-B3",
            "id": "01a22872-7126-77e4-982d-6cc2f8439e00",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One meeting per cadence slot, without a stronger scheduling contract"
          },
          {
            "code": "T19F-B2",
            "id": "01a22872-69af-7ea1-bfce-7f7cd881f6d3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Board decisions are bound to the forum that took them"
          },
          {
            "code": "T19F-B1",
            "id": "01a22872-6318-711f-88cd-6e8ba17dbf4e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Forum policy changes without mutating history"
          },
          {
            "code": "T19F-D2",
            "id": "01a22872-5c70-7583-844a-3f0122b35652",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T19F is the last delivery member of tranche 6"
          },
          {
            "code": "T19F-D1",
            "id": "01a22872-5606-7e0a-a980-0d61e6d115cf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T19F depends on T19 and T17 and on the tranche-5 authority"
          },
          {
            "code": "T19F-A3",
            "id": "01a22872-4ff8-7e6e-b123-0185b7e597fe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "T19's uq_meeting_live remains the slot rule"
          },
          {
            "code": "T19F-A2",
            "id": "01a22872-49e6-704b-b81b-d207996dc1c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The direct architecture.board_decide path stays unchanged"
          },
          {
            "code": "T19F-A1",
            "id": "01a22872-436d-7826-b7d0-678493c1863f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T19F"
          },
          {
            "code": "T19F-I2",
            "id": "01a22872-3d40-7326-91ed-0327a149898b",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Closure is deferred to the tranche-6 review by the plan's own \u00a710"
          },
          {
            "code": "T19F-I1",
            "id": "01a22872-369f-7096-9ae5-45934db7675e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record carried no lifecycle set for T19F; this pack supplies it retrospectively"
          },
          {
            "code": "T19F-R2",
            "id": "01a22872-3031-7394-8e59-ecd04920293a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate depends on the record the transport reaches, not on a hermetic fixture"
          },
          {
            "code": "T19F-R1",
            "id": "01a22872-28e6-7c75-9e52-eb6e92969297",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate's approval lookup does not page, so a busy record can hide the sitting's row"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22872-790a-7458-bb0c-cdcfa4cfff33",
            "job_size": 14,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 6,
            "title": "Decision-forum governance \u2014 versioned policy, bound board sittings and cadence materialisation"
          }
        ]
      },
      "taken_at": "2026-11-29T17:55:26.2709+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Schedule

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:55:22.537075+00:00",
      "id": "01a22872-8145-7f25-80b2-0505ed64d41d",
      "kind": "schedule",
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
        "register": [
          {
            "code": "T19F-B3",
            "id": "01a22872-7126-77e4-982d-6cc2f8439e00",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One meeting per cadence slot, without a stronger scheduling contract"
          },
          {
            "code": "T19F-B2",
            "id": "01a22872-69af-7ea1-bfce-7f7cd881f6d3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Board decisions are bound to the forum that took them"
          },
          {
            "code": "T19F-B1",
            "id": "01a22872-6318-711f-88cd-6e8ba17dbf4e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Forum policy changes without mutating history"
          },
          {
            "code": "T19F-D2",
            "id": "01a22872-5c70-7583-844a-3f0122b35652",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T19F is the last delivery member of tranche 6"
          },
          {
            "code": "T19F-D1",
            "id": "01a22872-5606-7e0a-a980-0d61e6d115cf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T19F depends on T19 and T17 and on the tranche-5 authority"
          },
          {
            "code": "T19F-A3",
            "id": "01a22872-4ff8-7e6e-b123-0185b7e597fe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "T19's uq_meeting_live remains the slot rule"
          },
          {
            "code": "T19F-A2",
            "id": "01a22872-49e6-704b-b81b-d207996dc1c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The direct architecture.board_decide path stays unchanged"
          },
          {
            "code": "T19F-A1",
            "id": "01a22872-436d-7826-b7d0-678493c1863f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T19F"
          },
          {
            "code": "T19F-I2",
            "id": "01a22872-3d40-7326-91ed-0327a149898b",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Closure is deferred to the tranche-6 review by the plan's own \u00a710"
          },
          {
            "code": "T19F-I1",
            "id": "01a22872-369f-7096-9ae5-45934db7675e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record carried no lifecycle set for T19F; this pack supplies it retrospectively"
          },
          {
            "code": "T19F-R2",
            "id": "01a22872-3031-7394-8e59-ecd04920293a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate depends on the record the transport reaches, not on a hermetic fixture"
          },
          {
            "code": "T19F-R1",
            "id": "01a22872-28e6-7c75-9e52-eb6e92969297",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate's approval lookup does not page, so a busy record can hide the sitting's row"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22872-790a-7458-bb0c-cdcfa4cfff33",
            "job_size": 14,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 6,
            "title": "Decision-forum governance \u2014 versioned policy, bound board sittings and cadence materialisation"
          }
        ]
      },
      "taken_at": "2026-11-29T17:55:22.537075+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:55:20.441335+00:00",
      "id": "01a22872-7915-7078-81c6-532c8b9bcf86",
      "kind": "scope",
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
        "register": [
          {
            "code": "T19F-B3",
            "id": "01a22872-7126-77e4-982d-6cc2f8439e00",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One meeting per cadence slot, without a stronger scheduling contract"
          },
          {
            "code": "T19F-B2",
            "id": "01a22872-69af-7ea1-bfce-7f7cd881f6d3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Board decisions are bound to the forum that took them"
          },
          {
            "code": "T19F-B1",
            "id": "01a22872-6318-711f-88cd-6e8ba17dbf4e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Forum policy changes without mutating history"
          },
          {
            "code": "T19F-D2",
            "id": "01a22872-5c70-7583-844a-3f0122b35652",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T19F is the last delivery member of tranche 6"
          },
          {
            "code": "T19F-D1",
            "id": "01a22872-5606-7e0a-a980-0d61e6d115cf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T19F depends on T19 and T17 and on the tranche-5 authority"
          },
          {
            "code": "T19F-A3",
            "id": "01a22872-4ff8-7e6e-b123-0185b7e597fe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "T19's uq_meeting_live remains the slot rule"
          },
          {
            "code": "T19F-A2",
            "id": "01a22872-49e6-704b-b81b-d207996dc1c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The direct architecture.board_decide path stays unchanged"
          },
          {
            "code": "T19F-A1",
            "id": "01a22872-436d-7826-b7d0-678493c1863f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T19F"
          },
          {
            "code": "T19F-I2",
            "id": "01a22872-3d40-7326-91ed-0327a149898b",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Closure is deferred to the tranche-6 review by the plan's own \u00a710"
          },
          {
            "code": "T19F-I1",
            "id": "01a22872-369f-7096-9ae5-45934db7675e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record carried no lifecycle set for T19F; this pack supplies it retrospectively"
          },
          {
            "code": "T19F-R2",
            "id": "01a22872-3031-7394-8e59-ecd04920293a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate depends on the record the transport reaches, not on a hermetic fixture"
          },
          {
            "code": "T19F-R1",
            "id": "01a22872-28e6-7c75-9e52-eb6e92969297",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate's approval lookup does not page, so a busy record can hide the sitting's row"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22872-790a-7458-bb0c-cdcfa4cfff33",
            "job_size": 14,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 6,
            "title": "Decision-forum governance \u2014 versioned policy, bound board sittings and cadence materialisation"
          }
        ]
      },
      "taken_at": "2026-11-29T17:55:20.441335+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:55:22.537075+00:00",
      "id": "01a22872-8145-7f25-80b2-0505ed64d41d",
      "kind": "schedule",
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
        "register": [
          {
            "code": "T19F-B3",
            "id": "01a22872-7126-77e4-982d-6cc2f8439e00",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One meeting per cadence slot, without a stronger scheduling contract"
          },
          {
            "code": "T19F-B2",
            "id": "01a22872-69af-7ea1-bfce-7f7cd881f6d3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Board decisions are bound to the forum that took them"
          },
          {
            "code": "T19F-B1",
            "id": "01a22872-6318-711f-88cd-6e8ba17dbf4e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Forum policy changes without mutating history"
          },
          {
            "code": "T19F-D2",
            "id": "01a22872-5c70-7583-844a-3f0122b35652",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T19F is the last delivery member of tranche 6"
          },
          {
            "code": "T19F-D1",
            "id": "01a22872-5606-7e0a-a980-0d61e6d115cf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T19F depends on T19 and T17 and on the tranche-5 authority"
          },
          {
            "code": "T19F-A3",
            "id": "01a22872-4ff8-7e6e-b123-0185b7e597fe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "T19's uq_meeting_live remains the slot rule"
          },
          {
            "code": "T19F-A2",
            "id": "01a22872-49e6-704b-b81b-d207996dc1c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The direct architecture.board_decide path stays unchanged"
          },
          {
            "code": "T19F-A1",
            "id": "01a22872-436d-7826-b7d0-678493c1863f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T19F"
          },
          {
            "code": "T19F-I2",
            "id": "01a22872-3d40-7326-91ed-0327a149898b",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Closure is deferred to the tranche-6 review by the plan's own \u00a710"
          },
          {
            "code": "T19F-I1",
            "id": "01a22872-369f-7096-9ae5-45934db7675e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record carried no lifecycle set for T19F; this pack supplies it retrospectively"
          },
          {
            "code": "T19F-R2",
            "id": "01a22872-3031-7394-8e59-ecd04920293a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate depends on the record the transport reaches, not on a hermetic fixture"
          },
          {
            "code": "T19F-R1",
            "id": "01a22872-28e6-7c75-9e52-eb6e92969297",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate's approval lookup does not page, so a busy record can hide the sitting's row"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22872-790a-7458-bb0c-cdcfa4cfff33",
            "job_size": 14,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 6,
            "title": "Decision-forum governance \u2014 versioned policy, bound board sittings and cadence materialisation"
          }
        ]
      },
      "taken_at": "2026-11-29T17:55:22.537075+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:55:26.2709+00:00",
      "id": "01a22872-8fd7-77d9-93ca-b50edc7872ca",
      "kind": "cost",
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
        "register": [
          {
            "code": "T19F-B3",
            "id": "01a22872-7126-77e4-982d-6cc2f8439e00",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One meeting per cadence slot, without a stronger scheduling contract"
          },
          {
            "code": "T19F-B2",
            "id": "01a22872-69af-7ea1-bfce-7f7cd881f6d3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Board decisions are bound to the forum that took them"
          },
          {
            "code": "T19F-B1",
            "id": "01a22872-6318-711f-88cd-6e8ba17dbf4e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Forum policy changes without mutating history"
          },
          {
            "code": "T19F-D2",
            "id": "01a22872-5c70-7583-844a-3f0122b35652",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T19F is the last delivery member of tranche 6"
          },
          {
            "code": "T19F-D1",
            "id": "01a22872-5606-7e0a-a980-0d61e6d115cf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T19F depends on T19 and T17 and on the tranche-5 authority"
          },
          {
            "code": "T19F-A3",
            "id": "01a22872-4ff8-7e6e-b123-0185b7e597fe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "T19's uq_meeting_live remains the slot rule"
          },
          {
            "code": "T19F-A2",
            "id": "01a22872-49e6-704b-b81b-d207996dc1c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The direct architecture.board_decide path stays unchanged"
          },
          {
            "code": "T19F-A1",
            "id": "01a22872-436d-7826-b7d0-678493c1863f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T19F"
          },
          {
            "code": "T19F-I2",
            "id": "01a22872-3d40-7326-91ed-0327a149898b",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Closure is deferred to the tranche-6 review by the plan's own \u00a710"
          },
          {
            "code": "T19F-I1",
            "id": "01a22872-369f-7096-9ae5-45934db7675e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record carried no lifecycle set for T19F; this pack supplies it retrospectively"
          },
          {
            "code": "T19F-R2",
            "id": "01a22872-3031-7394-8e59-ecd04920293a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate depends on the record the transport reaches, not on a hermetic fixture"
          },
          {
            "code": "T19F-R1",
            "id": "01a22872-28e6-7c75-9e52-eb6e92969297",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate's approval lookup does not page, so a busy record can hide the sitting's row"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22872-790a-7458-bb0c-cdcfa4cfff33",
            "job_size": 14,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 6,
            "title": "Decision-forum governance \u2014 versioned policy, bound board sittings and cadence materialisation"
          }
        ]
      },
      "taken_at": "2026-11-29T17:55:26.2709+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Cost

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:55:26.2709+00:00",
      "id": "01a22872-8fd7-77d9-93ca-b50edc7872ca",
      "kind": "cost",
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
        "register": [
          {
            "code": "T19F-B3",
            "id": "01a22872-7126-77e4-982d-6cc2f8439e00",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One meeting per cadence slot, without a stronger scheduling contract"
          },
          {
            "code": "T19F-B2",
            "id": "01a22872-69af-7ea1-bfce-7f7cd881f6d3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Board decisions are bound to the forum that took them"
          },
          {
            "code": "T19F-B1",
            "id": "01a22872-6318-711f-88cd-6e8ba17dbf4e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Forum policy changes without mutating history"
          },
          {
            "code": "T19F-D2",
            "id": "01a22872-5c70-7583-844a-3f0122b35652",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T19F is the last delivery member of tranche 6"
          },
          {
            "code": "T19F-D1",
            "id": "01a22872-5606-7e0a-a980-0d61e6d115cf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T19F depends on T19 and T17 and on the tranche-5 authority"
          },
          {
            "code": "T19F-A3",
            "id": "01a22872-4ff8-7e6e-b123-0185b7e597fe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "T19's uq_meeting_live remains the slot rule"
          },
          {
            "code": "T19F-A2",
            "id": "01a22872-49e6-704b-b81b-d207996dc1c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The direct architecture.board_decide path stays unchanged"
          },
          {
            "code": "T19F-A1",
            "id": "01a22872-436d-7826-b7d0-678493c1863f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T19F"
          },
          {
            "code": "T19F-I2",
            "id": "01a22872-3d40-7326-91ed-0327a149898b",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Closure is deferred to the tranche-6 review by the plan's own \u00a710"
          },
          {
            "code": "T19F-I1",
            "id": "01a22872-369f-7096-9ae5-45934db7675e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record carried no lifecycle set for T19F; this pack supplies it retrospectively"
          },
          {
            "code": "T19F-R2",
            "id": "01a22872-3031-7394-8e59-ecd04920293a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate depends on the record the transport reaches, not on a hermetic fixture"
          },
          {
            "code": "T19F-R1",
            "id": "01a22872-28e6-7c75-9e52-eb6e92969297",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate's approval lookup does not page, so a busy record can hide the sitting's row"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22872-790a-7458-bb0c-cdcfa4cfff33",
            "job_size": 14,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 6,
            "title": "Decision-forum governance \u2014 versioned policy, bound board sittings and cadence materialisation"
          }
        ]
      },
      "taken_at": "2026-11-29T17:55:26.2709+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:55:20.441335+00:00",
      "id": "01a22872-7915-7078-81c6-532c8b9bcf86",
      "kind": "scope",
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
        "register": [
          {
            "code": "T19F-B3",
            "id": "01a22872-7126-77e4-982d-6cc2f8439e00",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One meeting per cadence slot, without a stronger scheduling contract"
          },
          {
            "code": "T19F-B2",
            "id": "01a22872-69af-7ea1-bfce-7f7cd881f6d3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Board decisions are bound to the forum that took them"
          },
          {
            "code": "T19F-B1",
            "id": "01a22872-6318-711f-88cd-6e8ba17dbf4e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Forum policy changes without mutating history"
          },
          {
            "code": "T19F-D2",
            "id": "01a22872-5c70-7583-844a-3f0122b35652",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T19F is the last delivery member of tranche 6"
          },
          {
            "code": "T19F-D1",
            "id": "01a22872-5606-7e0a-a980-0d61e6d115cf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T19F depends on T19 and T17 and on the tranche-5 authority"
          },
          {
            "code": "T19F-A3",
            "id": "01a22872-4ff8-7e6e-b123-0185b7e597fe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "T19's uq_meeting_live remains the slot rule"
          },
          {
            "code": "T19F-A2",
            "id": "01a22872-49e6-704b-b81b-d207996dc1c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The direct architecture.board_decide path stays unchanged"
          },
          {
            "code": "T19F-A1",
            "id": "01a22872-436d-7826-b7d0-678493c1863f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T19F"
          },
          {
            "code": "T19F-I2",
            "id": "01a22872-3d40-7326-91ed-0327a149898b",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Closure is deferred to the tranche-6 review by the plan's own \u00a710"
          },
          {
            "code": "T19F-I1",
            "id": "01a22872-369f-7096-9ae5-45934db7675e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record carried no lifecycle set for T19F; this pack supplies it retrospectively"
          },
          {
            "code": "T19F-R2",
            "id": "01a22872-3031-7394-8e59-ecd04920293a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate depends on the record the transport reaches, not on a hermetic fixture"
          },
          {
            "code": "T19F-R1",
            "id": "01a22872-28e6-7c75-9e52-eb6e92969297",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate's approval lookup does not page, so a busy record can hide the sitting's row"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22872-790a-7458-bb0c-cdcfa4cfff33",
            "job_size": 14,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 6,
            "title": "Decision-forum governance \u2014 versioned policy, bound board sittings and cadence materialisation"
          }
        ]
      },
      "taken_at": "2026-11-29T17:55:20.441335+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:55:22.537075+00:00",
      "id": "01a22872-8145-7f25-80b2-0505ed64d41d",
      "kind": "schedule",
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
        "register": [
          {
            "code": "T19F-B3",
            "id": "01a22872-7126-77e4-982d-6cc2f8439e00",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One meeting per cadence slot, without a stronger scheduling contract"
          },
          {
            "code": "T19F-B2",
            "id": "01a22872-69af-7ea1-bfce-7f7cd881f6d3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Board decisions are bound to the forum that took them"
          },
          {
            "code": "T19F-B1",
            "id": "01a22872-6318-711f-88cd-6e8ba17dbf4e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Forum policy changes without mutating history"
          },
          {
            "code": "T19F-D2",
            "id": "01a22872-5c70-7583-844a-3f0122b35652",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T19F is the last delivery member of tranche 6"
          },
          {
            "code": "T19F-D1",
            "id": "01a22872-5606-7e0a-a980-0d61e6d115cf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T19F depends on T19 and T17 and on the tranche-5 authority"
          },
          {
            "code": "T19F-A3",
            "id": "01a22872-4ff8-7e6e-b123-0185b7e597fe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "T19's uq_meeting_live remains the slot rule"
          },
          {
            "code": "T19F-A2",
            "id": "01a22872-49e6-704b-b81b-d207996dc1c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The direct architecture.board_decide path stays unchanged"
          },
          {
            "code": "T19F-A1",
            "id": "01a22872-436d-7826-b7d0-678493c1863f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T19F"
          },
          {
            "code": "T19F-I2",
            "id": "01a22872-3d40-7326-91ed-0327a149898b",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Closure is deferred to the tranche-6 review by the plan's own \u00a710"
          },
          {
            "code": "T19F-I1",
            "id": "01a22872-369f-7096-9ae5-45934db7675e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record carried no lifecycle set for T19F; this pack supplies it retrospectively"
          },
          {
            "code": "T19F-R2",
            "id": "01a22872-3031-7394-8e59-ecd04920293a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate depends on the record the transport reaches, not on a hermetic fixture"
          },
          {
            "code": "T19F-R1",
            "id": "01a22872-28e6-7c75-9e52-eb6e92969297",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate's approval lookup does not page, so a busy record can hide the sitting's row"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22872-790a-7458-bb0c-cdcfa4cfff33",
            "job_size": 14,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 6,
            "title": "Decision-forum governance \u2014 versioned policy, bound board sittings and cadence materialisation"
          }
        ]
      },
      "taken_at": "2026-11-29T17:55:22.537075+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:55:26.2709+00:00",
      "id": "01a22872-8fd7-77d9-93ca-b50edc7872ca",
      "kind": "cost",
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
        "register": [
          {
            "code": "T19F-B3",
            "id": "01a22872-7126-77e4-982d-6cc2f8439e00",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One meeting per cadence slot, without a stronger scheduling contract"
          },
          {
            "code": "T19F-B2",
            "id": "01a22872-69af-7ea1-bfce-7f7cd881f6d3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Board decisions are bound to the forum that took them"
          },
          {
            "code": "T19F-B1",
            "id": "01a22872-6318-711f-88cd-6e8ba17dbf4e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Forum policy changes without mutating history"
          },
          {
            "code": "T19F-D2",
            "id": "01a22872-5c70-7583-844a-3f0122b35652",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T19F is the last delivery member of tranche 6"
          },
          {
            "code": "T19F-D1",
            "id": "01a22872-5606-7e0a-a980-0d61e6d115cf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T19F depends on T19 and T17 and on the tranche-5 authority"
          },
          {
            "code": "T19F-A3",
            "id": "01a22872-4ff8-7e6e-b123-0185b7e597fe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "T19's uq_meeting_live remains the slot rule"
          },
          {
            "code": "T19F-A2",
            "id": "01a22872-49e6-704b-b81b-d207996dc1c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The direct architecture.board_decide path stays unchanged"
          },
          {
            "code": "T19F-A1",
            "id": "01a22872-436d-7826-b7d0-678493c1863f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T19F"
          },
          {
            "code": "T19F-I2",
            "id": "01a22872-3d40-7326-91ed-0327a149898b",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Closure is deferred to the tranche-6 review by the plan's own \u00a710"
          },
          {
            "code": "T19F-I1",
            "id": "01a22872-369f-7096-9ae5-45934db7675e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record carried no lifecycle set for T19F; this pack supplies it retrospectively"
          },
          {
            "code": "T19F-R2",
            "id": "01a22872-3031-7394-8e59-ecd04920293a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate depends on the record the transport reaches, not on a hermetic fixture"
          },
          {
            "code": "T19F-R1",
            "id": "01a22872-28e6-7c75-9e52-eb6e92969297",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate's approval lookup does not page, so a busy record can hide the sitting's row"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22872-790a-7458-bb0c-cdcfa4cfff33",
            "job_size": 14,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 6,
            "title": "Decision-forum governance \u2014 versioned policy, bound board sittings and cadence materialisation"
          }
        ]
      },
      "taken_at": "2026-11-29T17:55:26.2709+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Approval

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "card_id": null,
      "created_at": "2026-11-29T17:55:20.441335+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22872-791b-73a2-b502-80fa6c1373a4",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22872-7915-7078-81c6-532c8b9bcf86",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T17:56:22.934782+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T17:55:22.537075+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22872-814f-7608-8187-777fb3729471",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22872-8145-7f25-80b2-0505ed64d41d",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T17:55:24.440552+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T17:55:26.2709+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22872-8fde-72e7-bb1a-8208ed1c99f4",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22872-8fd7-77d9-93ca-b50edc7872ca",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T17:55:27.863764+00:00",
      "version": 2
    }
  ],
  "source": "work.json#/approvals"
}
```

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:55:20.441335+00:00",
      "id": "01a22872-7915-7078-81c6-532c8b9bcf86",
      "kind": "scope",
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
        "register": [
          {
            "code": "T19F-B3",
            "id": "01a22872-7126-77e4-982d-6cc2f8439e00",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One meeting per cadence slot, without a stronger scheduling contract"
          },
          {
            "code": "T19F-B2",
            "id": "01a22872-69af-7ea1-bfce-7f7cd881f6d3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Board decisions are bound to the forum that took them"
          },
          {
            "code": "T19F-B1",
            "id": "01a22872-6318-711f-88cd-6e8ba17dbf4e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Forum policy changes without mutating history"
          },
          {
            "code": "T19F-D2",
            "id": "01a22872-5c70-7583-844a-3f0122b35652",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T19F is the last delivery member of tranche 6"
          },
          {
            "code": "T19F-D1",
            "id": "01a22872-5606-7e0a-a980-0d61e6d115cf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T19F depends on T19 and T17 and on the tranche-5 authority"
          },
          {
            "code": "T19F-A3",
            "id": "01a22872-4ff8-7e6e-b123-0185b7e597fe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "T19's uq_meeting_live remains the slot rule"
          },
          {
            "code": "T19F-A2",
            "id": "01a22872-49e6-704b-b81b-d207996dc1c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The direct architecture.board_decide path stays unchanged"
          },
          {
            "code": "T19F-A1",
            "id": "01a22872-436d-7826-b7d0-678493c1863f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T19F"
          },
          {
            "code": "T19F-I2",
            "id": "01a22872-3d40-7326-91ed-0327a149898b",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Closure is deferred to the tranche-6 review by the plan's own \u00a710"
          },
          {
            "code": "T19F-I1",
            "id": "01a22872-369f-7096-9ae5-45934db7675e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record carried no lifecycle set for T19F; this pack supplies it retrospectively"
          },
          {
            "code": "T19F-R2",
            "id": "01a22872-3031-7394-8e59-ecd04920293a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate depends on the record the transport reaches, not on a hermetic fixture"
          },
          {
            "code": "T19F-R1",
            "id": "01a22872-28e6-7c75-9e52-eb6e92969297",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate's approval lookup does not page, so a busy record can hide the sitting's row"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22872-790a-7458-bb0c-cdcfa4cfff33",
            "job_size": 14,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 6,
            "title": "Decision-forum governance \u2014 versioned policy, bound board sittings and cadence materialisation"
          }
        ]
      },
      "taken_at": "2026-11-29T17:55:20.441335+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:55:22.537075+00:00",
      "id": "01a22872-8145-7f25-80b2-0505ed64d41d",
      "kind": "schedule",
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
        "register": [
          {
            "code": "T19F-B3",
            "id": "01a22872-7126-77e4-982d-6cc2f8439e00",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One meeting per cadence slot, without a stronger scheduling contract"
          },
          {
            "code": "T19F-B2",
            "id": "01a22872-69af-7ea1-bfce-7f7cd881f6d3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Board decisions are bound to the forum that took them"
          },
          {
            "code": "T19F-B1",
            "id": "01a22872-6318-711f-88cd-6e8ba17dbf4e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Forum policy changes without mutating history"
          },
          {
            "code": "T19F-D2",
            "id": "01a22872-5c70-7583-844a-3f0122b35652",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T19F is the last delivery member of tranche 6"
          },
          {
            "code": "T19F-D1",
            "id": "01a22872-5606-7e0a-a980-0d61e6d115cf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T19F depends on T19 and T17 and on the tranche-5 authority"
          },
          {
            "code": "T19F-A3",
            "id": "01a22872-4ff8-7e6e-b123-0185b7e597fe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "T19's uq_meeting_live remains the slot rule"
          },
          {
            "code": "T19F-A2",
            "id": "01a22872-49e6-704b-b81b-d207996dc1c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The direct architecture.board_decide path stays unchanged"
          },
          {
            "code": "T19F-A1",
            "id": "01a22872-436d-7826-b7d0-678493c1863f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T19F"
          },
          {
            "code": "T19F-I2",
            "id": "01a22872-3d40-7326-91ed-0327a149898b",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Closure is deferred to the tranche-6 review by the plan's own \u00a710"
          },
          {
            "code": "T19F-I1",
            "id": "01a22872-369f-7096-9ae5-45934db7675e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record carried no lifecycle set for T19F; this pack supplies it retrospectively"
          },
          {
            "code": "T19F-R2",
            "id": "01a22872-3031-7394-8e59-ecd04920293a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate depends on the record the transport reaches, not on a hermetic fixture"
          },
          {
            "code": "T19F-R1",
            "id": "01a22872-28e6-7c75-9e52-eb6e92969297",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate's approval lookup does not page, so a busy record can hide the sitting's row"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22872-790a-7458-bb0c-cdcfa4cfff33",
            "job_size": 14,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 6,
            "title": "Decision-forum governance \u2014 versioned policy, bound board sittings and cadence materialisation"
          }
        ]
      },
      "taken_at": "2026-11-29T17:55:22.537075+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:55:26.2709+00:00",
      "id": "01a22872-8fd7-77d9-93ca-b50edc7872ca",
      "kind": "cost",
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
        "register": [
          {
            "code": "T19F-B3",
            "id": "01a22872-7126-77e4-982d-6cc2f8439e00",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One meeting per cadence slot, without a stronger scheduling contract"
          },
          {
            "code": "T19F-B2",
            "id": "01a22872-69af-7ea1-bfce-7f7cd881f6d3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Board decisions are bound to the forum that took them"
          },
          {
            "code": "T19F-B1",
            "id": "01a22872-6318-711f-88cd-6e8ba17dbf4e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Forum policy changes without mutating history"
          },
          {
            "code": "T19F-D2",
            "id": "01a22872-5c70-7583-844a-3f0122b35652",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T19F is the last delivery member of tranche 6"
          },
          {
            "code": "T19F-D1",
            "id": "01a22872-5606-7e0a-a980-0d61e6d115cf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T19F depends on T19 and T17 and on the tranche-5 authority"
          },
          {
            "code": "T19F-A3",
            "id": "01a22872-4ff8-7e6e-b123-0185b7e597fe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "T19's uq_meeting_live remains the slot rule"
          },
          {
            "code": "T19F-A2",
            "id": "01a22872-49e6-704b-b81b-d207996dc1c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The direct architecture.board_decide path stays unchanged"
          },
          {
            "code": "T19F-A1",
            "id": "01a22872-436d-7826-b7d0-678493c1863f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T19F"
          },
          {
            "code": "T19F-I2",
            "id": "01a22872-3d40-7326-91ed-0327a149898b",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Closure is deferred to the tranche-6 review by the plan's own \u00a710"
          },
          {
            "code": "T19F-I1",
            "id": "01a22872-369f-7096-9ae5-45934db7675e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record carried no lifecycle set for T19F; this pack supplies it retrospectively"
          },
          {
            "code": "T19F-R2",
            "id": "01a22872-3031-7394-8e59-ecd04920293a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate depends on the record the transport reaches, not on a hermetic fixture"
          },
          {
            "code": "T19F-R1",
            "id": "01a22872-28e6-7c75-9e52-eb6e92969297",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live gate's approval lookup does not page, so a busy record can hide the sitting's row"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22872-790a-7458-bb0c-cdcfa4cfff33",
            "job_size": 14,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 6,
            "title": "Decision-forum governance \u2014 versioned policy, bound board sittings and cadence materialisation"
          }
        ]
      },
      "taken_at": "2026-11-29T17:55:26.2709+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
