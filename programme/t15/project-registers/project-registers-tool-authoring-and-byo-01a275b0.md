---
document_id: "01a275b0-8937-7018-bc74-fb4816ac7218"
version: 1
title: "Project Registers — Tool authoring and BYO"
project: "T15"
unit: "artefact:T15:project-registers:9e86a93cce35bb4d"
category: "project-registers"
published_at: "2026-12-14T17:59:18.624431+00:00"
---

# Project Registers — Tool authoring and BYO

## Risks

This section records the 6 risk row(s) held in the project registers, each with its code, title, severity rating, owner and stated response. A risk row is a register item of kind risk; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **T15-R1** — OpenAPI 3.1 fidelity. severity medium probability medium impact 3 status open review_at 2027-01-15 owner: the T15 project (#86). A 3.1 document the pinned openapiv3 2.2.0 cannot parse could import partially and leave a toolkit with missing operations. The design makes this a typed refusal and a 3.0 fallback, never a silent partial import. Response: The parse-or-refuse fixture is the check; a 3.1 sample either imports with closed schemas or refuses with a typed error naming the unsupported construct.

- **T15-R2** — A binding could widen the ceiling. severity medium probability low impact 4 status open review_at 2027-01-15 owner: the T15 project (#86). A tenant binding that is checked before the job binding could make a read job call a write tool. The design resolves job then tenant and takes the minimum of job, tenant and operation effect; no field may raise it. Response: Refuse the call before the destination when the minimum ceiling is below the tool's effect; the gate suite attempts the widening.

- **T15-R3** — The tool-as-action namespace could leak. severity medium probability low impact 4 status open review_at 2027-01-15 owner: the T15 project (#86). An import that wrote an action_registry row would turn a tenant toolkit into a platform action and bypass the publication gate. Import must write toolkit and draft rows only. Response: The import path is checked to write no action row; the action registry count is the witness.

- **T15-R4** — MCP discovery could widen the bound subset. severity medium probability medium impact 3 status open review_at 2027-01-15 owner: the T15 project (#86). Discovery that proxies the full remote list would make an unbound tool callable and defeat the narrowing. The import persists only the bound operations, pinned by source_hash. Response: The unbound call is refused before the network and a drift is a new import plus a kata.

- **T15-R5** — A credential could reach the call ledger. severity high probability low impact 5 status open review_at 2027-01-15 owner: platform security. A tool_call that recorded the credential would put a secret in an audited row. The binding carries an alias and the call row has no credential field. Response: The alias is resolved at call time and the tool_call schema carries no credential; the BYO test asserts it.

- **T15-R6** — The publication gate could be unconfigurable. severity low probability low impact 3 status open review_at 2027-01-15 owner: the T15 project (#86). An approval_policy row for tools.publish requires the action name to exist in the registry. The action is registered, and the absent-row default is a person. Response: The policy fixtures cover an absent row and a tenant waiver, and the publication test proves both.

```json
{
  "category": "project-registers",
  "count": 6,
  "rows": [
    {
      "baseline_ref": null,
      "body": "A 3.1 document the pinned openapiv3 2.2.0 cannot parse could import partially and leave a toolkit with missing operations. The design makes this a typed refusal and a 3.0 fallback, never a silent partial import.",
      "code": "T15-R1",
      "created_at": "2026-11-30T12:30:26.43282+00:00",
      "id": "01a22c6f-61a1-7535-ad4a-193aa70ce875",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/inception/T15/02-architecture-design.md#decisions"
        ]
      },
      "meta": {
        "owner": "the T15 project (#86)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "response": "The parse-or-refuse fixture is the check; a 3.1 sample either imports with closed schemas or refuses with a typed error naming the unsupported construct.",
      "review_at": "2027-01-15",
      "severity": "medium",
      "status": "open",
      "title": "OpenAPI 3.1 fidelity",
      "updated_at": "2026-11-30T12:30:26.43282+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "A tenant binding that is checked before the job binding could make a read job call a write tool. The design resolves job then tenant and takes the minimum of job, tenant and operation effect; no field may raise it.",
      "code": "T15-R2",
      "created_at": "2026-11-30T12:30:29.472608+00:00",
      "id": "01a22c6f-6d80-792c-b0ae-4f14c5327d8b",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/inception/T15/02-architecture-design.md#decisions"
        ]
      },
      "meta": {
        "owner": "the T15 project (#86)"
      },
      "owner_job_id": null,
      "probability": "low",
      "programme_id": null,
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "response": "Refuse the call before the destination when the minimum ceiling is below the tool's effect; the gate suite attempts the widening.",
      "review_at": "2027-01-15",
      "severity": "medium",
      "status": "open",
      "title": "A binding could widen the ceiling",
      "updated_at": "2026-11-30T12:30:29.472608+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "An import that wrote an action_registry row would turn a tenant toolkit into a platform action and bypass the publication gate. Import must write toolkit and draft rows only.",
      "code": "T15-R3",
      "created_at": "2026-11-30T12:30:32.524925+00:00",
      "id": "01a22c6f-795e-746a-b03f-9e2c3da54556",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/SPEC_V2.md#12"
        ]
      },
      "meta": {
        "owner": "the T15 project (#86)"
      },
      "owner_job_id": null,
      "probability": "low",
      "programme_id": null,
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "response": "The import path is checked to write no action row; the action registry count is the witness.",
      "review_at": "2027-01-15",
      "severity": "medium",
      "status": "open",
      "title": "The tool-as-action namespace could leak",
      "updated_at": "2026-11-30T12:30:32.524925+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "Discovery that proxies the full remote list would make an unbound tool callable and defeat the narrowing. The import persists only the bound operations, pinned by source_hash.",
      "code": "T15-R4",
      "created_at": "2026-11-30T12:30:35.568717+00:00",
      "id": "01a22c6f-8550-7825-8235-9ae66caab372",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/inception/T15/02-architecture-design.md#decisions"
        ]
      },
      "meta": {
        "owner": "the T15 project (#86)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "response": "The unbound call is refused before the network and a drift is a new import plus a kata.",
      "review_at": "2027-01-15",
      "severity": "medium",
      "status": "open",
      "title": "MCP discovery could widen the bound subset",
      "updated_at": "2026-11-30T12:30:35.568717+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "A tool_call that recorded the credential would put a secret in an audited row. The binding carries an alias and the call row has no credential field.",
      "code": "T15-R5",
      "created_at": "2026-11-30T12:30:38.593491+00:00",
      "id": "01a22c6f-911b-75c7-955a-ff569deea7ea",
      "impact": 5,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/SPEC_V2.md#12"
        ]
      },
      "meta": {
        "owner": "platform security"
      },
      "owner_job_id": null,
      "probability": "low",
      "programme_id": null,
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "response": "The alias is resolved at call time and the tool_call schema carries no credential; the BYO test asserts it.",
      "review_at": "2027-01-15",
      "severity": "high",
      "status": "open",
      "title": "A credential could reach the call ledger",
      "updated_at": "2026-11-30T12:30:38.593491+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "An approval_policy row for tools.publish requires the action name to exist in the registry. The action is registered, and the absent-row default is a person.",
      "code": "T15-R6",
      "created_at": "2026-11-30T12:30:41.639903+00:00",
      "id": "01a22c6f-9d01-7132-a339-10ac71e42741",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/SPEC_V2.md#5.4",
          "docs/SPEC_V2.md#12"
        ]
      },
      "meta": {
        "owner": "the T15 project (#86)"
      },
      "owner_job_id": null,
      "probability": "low",
      "programme_id": null,
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "response": "The policy fixtures cover an absent row and a tenant waiver, and the publication test proves both.",
      "review_at": "2027-01-15",
      "severity": "low",
      "status": "open",
      "title": "The publication gate could be unconfigurable",
      "updated_at": "2026-11-30T12:30:41.639903+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Issues

This section records the 2 issue row(s) held in the project registers, each with its code, title, severity, status and narrated body. An issue row is a register item of kind issue recording a gap or finding carried against the project; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **T15-I1** — Promotion is a request, not an admin toggle. status closed owner: the programme architect. toolkits.promote opens a kata or development request. No authoring action stamps a platform version, so a promotion returns requested rather than a new platform version. This is a design refusal, not a delivery gap.

- **T15-I2** — The V1 /tools surface is not evidence for T15. status closed owner: the programme manager. The V1 /tools route is the legacy surface and is not evidence for the V2 authoring front door. The V2 evidence is the merged tool_authoring and byo_tools suites at PR #666.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "toolkits.promote opens a kata or development request. No authoring action stamps a platform version, so a promotion returns requested rather than a new platform version. This is a design refusal, not a delivery gap.",
      "code": "T15-I1",
      "created_at": "2026-11-30T12:30:44.688998+00:00",
      "id": "01a22c6f-a8ec-7ad0-a0d5-9dc829818d45",
      "impact": null,
      "kind": "issue",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/inception/T15/02-architecture-design.md#decisions"
        ]
      },
      "meta": {
        "owner": "the programme architect"
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "closed",
      "title": "Promotion is a request, not an admin toggle",
      "updated_at": "2026-11-30T12:30:44.688998+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The V1 /tools route is the legacy surface and is not evidence for the V2 authoring front door. The V2 evidence is the merged tool_authoring and byo_tools suites at PR #666.",
      "code": "T15-I2",
      "created_at": "2026-11-30T12:30:47.698527+00:00",
      "id": "01a22c6f-b4ad-7a36-826a-8a4b34cb3394",
      "impact": null,
      "kind": "issue",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/T15/evidence.md#gap"
        ]
      },
      "meta": {
        "owner": "the programme manager"
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "closed",
      "title": "The V1 /tools surface is not evidence for T15",
      "updated_at": "2026-11-30T12:30:47.698527+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Assumptions

This section records the 3 assumption row(s) held in the project registers, each with its code, title, status and stated rationale. An assumption row is a register item of kind assumption recording a proposition the project depends on without having proven it; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **T15-A1** — T13's broker and tool tables are the base. status satisfied owner: the programme architect. The authoring front door extends T13's tool, toolkit, tool_binding and tool_call aggregates rather than forking them. The record marks T13 closed and the delivered route uses those rows.

- **T15-A2** — T6's service registration path exists. status satisfied owner: the programme architect. A scaffolded service registers its own OpenAPI through T6's path; T15 does not add a second reader or a second registry. T6 is closed in the record.

- **T15-A3** — approval_policy can carry the approver fields. status satisfied owner: platform security. The design adds approver kind, count and expiry as columns on approval_policy rather than a second policy store. The delivered route uses the single table.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The authoring front door extends T13's tool, toolkit, tool_binding and tool_call aggregates rather than forking them. The record marks T13 closed and the delivered route uses those rows.",
      "code": "T15-A1",
      "created_at": "2026-11-30T12:30:50.746283+00:00",
      "id": "01a22c6f-c094-733c-bb91-f04bf9e4403a",
      "impact": null,
      "kind": "assumption",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/inception/T15/00-project-brief.md#dependencies"
        ]
      },
      "meta": {
        "owner": "the programme architect"
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "satisfied",
      "title": "T13's broker and tool tables are the base",
      "updated_at": "2026-11-30T12:30:50.746283+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "A scaffolded service registers its own OpenAPI through T6's path; T15 does not add a second reader or a second registry. T6 is closed in the record.",
      "code": "T15-A2",
      "created_at": "2026-11-30T12:30:53.708585+00:00",
      "id": "01a22c6f-cc24-71f2-9d66-ad1bf522e699",
      "impact": null,
      "kind": "assumption",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/inception/T15/00-project-brief.md#dependencies"
        ]
      },
      "meta": {
        "owner": "the programme architect"
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "satisfied",
      "title": "T6's service registration path exists",
      "updated_at": "2026-11-30T12:30:53.708585+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The design adds approver kind, count and expiry as columns on approval_policy rather than a second policy store. The delivered route uses the single table.",
      "code": "T15-A3",
      "created_at": "2026-11-30T12:30:56.734119+00:00",
      "id": "01a22c6f-d7fc-798d-83fe-955569a0a3a5",
      "impact": null,
      "kind": "assumption",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/inception/T15/02-architecture-design.md#decisions"
        ]
      },
      "meta": {
        "owner": "platform security"
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "satisfied",
      "title": "approval_policy can carry the approver fields",
      "updated_at": "2026-11-30T12:30:56.734119+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Dependencies

This section records the 4 dependency row(s) held in the project registers, each with its code, title, status and described dependency. A dependency row is a register item of kind dependency naming another project, primitive or instrument the project relies on; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **T15-D1** — T13 — the tool aggregates and broker. status satisfied owner: the programme manager. T13 owns tool, toolkit, tool_binding, tool_call and the call path. The record marks T13 closed in tranche 3; T15 reuses it.

- **T15-D2** — T6 — the approval policy and service registration. status satisfied owner: the programme manager. T6 owns the approval-policy use and the service registration path. The record marks T6 closed in tranche 11; T15 reuses both.

- **T15-D3** — P0 — the programme definition. status satisfied owner: the programme manager. P0 defines the programme, the tranches and the project row. It is closed in the record; T15's tranche 12 sits under it.

- **T15-D4** — #86 — the delivery unit. status closed owner: the programme manager. Issue #86 is T15's delivery unit, closed by PR #666 at merge a2ef9194eb2c. The retrospective pack does not reopen it.

```json
{
  "category": "project-registers",
  "count": 4,
  "rows": [
    {
      "baseline_ref": null,
      "body": "T13 owns tool, toolkit, tool_binding, tool_call and the call path. The record marks T13 closed in tranche 3; T15 reuses it.",
      "code": "T15-D1",
      "created_at": "2026-11-30T12:30:59.757382+00:00",
      "id": "01a22c6f-e3cd-7e0a-8e6e-215241fb8888",
      "impact": null,
      "kind": "dependency",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/inception/T15/00-project-brief.md#dependencies"
        ]
      },
      "meta": {
        "owner": "the programme manager"
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "satisfied",
      "title": "T13 \u2014 the tool aggregates and broker",
      "updated_at": "2026-11-30T12:30:59.757382+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "T6 owns the approval-policy use and the service registration path. The record marks T6 closed in tranche 11; T15 reuses both.",
      "code": "T15-D2",
      "created_at": "2026-11-30T12:31:02.763193+00:00",
      "id": "01a22c6f-ef83-72b1-bb8f-41223a1b3e84",
      "impact": null,
      "kind": "dependency",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/inception/T15/00-project-brief.md#dependencies"
        ]
      },
      "meta": {
        "owner": "the programme manager"
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "satisfied",
      "title": "T6 \u2014 the approval policy and service registration",
      "updated_at": "2026-11-30T12:31:02.763193+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "P0 defines the programme, the tranches and the project row. It is closed in the record; T15's tranche 12 sits under it.",
      "code": "T15-D3",
      "created_at": "2026-11-30T12:31:05.820692+00:00",
      "id": "01a22c6f-fb75-7fbd-a27d-7277cd67aa38",
      "impact": null,
      "kind": "dependency",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/P0-programme-definition.md"
        ]
      },
      "meta": {
        "owner": "the programme manager"
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "satisfied",
      "title": "P0 \u2014 the programme definition",
      "updated_at": "2026-11-30T12:31:05.820692+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "Issue #86 is T15's delivery unit, closed by PR #666 at merge a2ef9194eb2c. The retrospective pack does not reopen it.",
      "code": "T15-D4",
      "created_at": "2026-11-30T12:31:08.838247+00:00",
      "id": "01a22c70-0742-7b8b-8778-8e40b20899a1",
      "impact": null,
      "kind": "dependency",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "https://github.com/nonagenticai/conveyor/issues/86"
        ]
      },
      "meta": {
        "owner": "the programme manager"
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "closed",
      "title": "#86 \u2014 the delivery unit",
      "updated_at": "2026-11-30T12:31:08.838247+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Benefits

This section records the 2 benefit row(s) held in the project registers, each with its code, title, status and described outcome. A benefit row is a register item of kind benefit naming a value the delivered work is expected to realise; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **B2** — Less bespoke tooling. status identified owner: the BCM. The authoring front door and the BYO binding make every service a job uses a toolkit: a tenant publishes a spec or a bound MCP subset instead of bespoke glue. The measure is the tool_call ledger's per-toolkit counts at the review.

- **B6** — Predictable delivery. status identified owner: the BCM. The receipt, the tranche exit and the complete record set are the measurable half of predictable delivery: a tranche that cannot show a green receipt cannot be forecast. The measure is the receipt verdict and the exit at one snapshot sha.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The authoring front door and the BYO binding make every service a job uses a toolkit: a tenant publishes a spec or a bound MCP subset instead of bespoke glue. The measure is the tool_call ledger's per-toolkit counts at the review.",
      "code": "B2",
      "created_at": "2026-11-30T12:31:11.901608+00:00",
      "id": "01a22c70-133a-739d-94e4-92db0f3c09ba",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/P0-programme-definition.md"
        ]
      },
      "meta": {
        "owner": "the BCM"
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "identified",
      "title": "Less bespoke tooling",
      "updated_at": "2026-11-30T12:31:11.901608+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The receipt, the tranche exit and the complete record set are the measurable half of predictable delivery: a tranche that cannot show a green receipt cannot be forecast. The measure is the receipt verdict and the exit at one snapshot sha.",
      "code": "B6",
      "created_at": "2026-11-30T12:31:15.028861+00:00",
      "id": "01a22c70-1f75-7902-9bb1-7c0907db0a5a",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/P0-programme-definition.md"
        ]
      },
      "meta": {
        "owner": "the BCM"
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "identified",
      "title": "Predictable delivery",
      "updated_at": "2026-11-30T12:31:15.028861+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Changes

This section records the 1 change row(s) held in the project registers, each with its code, title, status, baseline reference and described change. A change row is a register item of kind change recording an approved alteration to the project record; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **CH-T15-3e7c8a** — The retrospective rework of T15. status approved baseline_ref 01a22c70-2e1b-7799-93b8-23ff2869ef2d approved_by 01a1e8a7-8b23-76a9-9114-aafb95f7a545. The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": "01a22c70-2e1b-7799-93b8-23ff2869ef2d",
      "body": "The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.",
      "code": "CH-T15-3e7c8a",
      "created_at": "2026-11-30T12:33:01.492393+00:00",
      "id": "01a22c71-c052-7052-9290-882ece3e7c8a",
      "impact": null,
      "kind": "change",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {
        "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
        "impact": {
          "scope": "the retrospective rework's record acts"
        }
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "The retrospective rework of T15",
      "updated_at": "2026-11-30T12:33:09.564588+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```
