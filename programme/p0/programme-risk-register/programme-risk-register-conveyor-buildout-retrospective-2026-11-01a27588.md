---
document_id: "01a27588-3594-7239-9c19-f13f423a4c1c"
version: 1
title: "Programme Risk Register — conveyor buildout (retrospective, 2026-11-22)"
project: "P0"
unit: ""
category: "programme-risk-register"
published_at: "2026-12-14T17:30:55.542287+00:00"
---

# Programme Risk Register — conveyor buildout

Seventeen risk records are held against the programme: fourteen coded R1–R14 and three recorded without a code. All seventeen are open.

## Register

The register holds seventeen risks, all status `open`. The fourteen coded risks use `H` or `M` for probability and carry a review date of 2026-11-29; the three uncoded risks use `high` and carry no review date or owner job id.

| Code | Title | Probability | Impact | Severity | Review date | Owner job id |
|---|---|---|---|---|---|---|
| — | V2 acceptance (#88/T12) remains open | high | 5 | high | — | — |
| — | The six benefit baselines are placeholders | high | 4 | high | — | — |
| — | Tranches 5 and 10-13 cannot deliver on proposed projects | high | 4 | medium | — | — |
| R1 | Scope vs capacity: 538 packages + 480 artefacts + 13 tranches | H | 5 | high | 2026-11-29 | 01a1db6b-4f17-7e76-838d-590d71578ad1 |
| R2 | Record theatre: sections resolve thinly, registers look operated but are not | M | 3 | medium | 2026-11-29 | 01a1db6b-4f13-7822-8c9a-09e67d5670e0 |
| R3 | Instrument self-deception: a check passes by construction | M | 3 | medium | 2026-11-29 | 01a1db6b-4f1b-7180-86f8-f991cb9b78d0 |
| R4 | Live transport/pool: SSH forward, branch binary, one writer | M | 3 | medium | 2026-11-29 | 01a1db6b-4f17-71cf-b84b-73a675ff91f2 |
| R5 | Shared binary/target race | M | 3 | medium | 2026-11-29 | 01a1db6b-4f0f-7b77-ab6f-5b49038bef37 |
| R6 | Register staleness: allocation from an old snapshot | H | 3 | high | 2026-11-29 | 01a1db6b-4f17-7e76-838d-590d71578ad1 |
| R7 | Provenance residual: historical service decisions | M | 5 | medium | 2026-11-29 | 01a1db6b-4f17-7e76-838d-590d71578ad1 |
| R8 | Standard completeness: a tailored profile omits a clause | M | 5 | medium | 2026-11-29 | 01a1db6b-4efe-73bf-9e8b-004de1b88c50 |
| R9 | Peers/shared main: overlapping files and pending SPEC edits | H | 3 | high | 2026-11-29 | 01a1db6b-4f17-7e76-838d-590d71578ad1 |
| R10 | v1 quality unknown: the verdict may find real work | H | 5 | high | 2026-11-29 | 01a1db6b-4f0c-7bd5-940f-3674a1ddf7fd |
| R11 | Nullable project_id: a consumer returns zero rows silently | M | 5 | medium | 2026-11-29 | 01a1db6b-4ef7-7e90-accc-c4d025595477 |
| R12 | Seed quality: wrong statuses or duplicate ADR ids | M | 5 | medium | 2026-11-29 | 01a1db6b-4f0e-7ded-9a2c-42628510422a |
| R13 | Evidence theatre: the plan claims progress it cannot read back | H | 5 | high | 2026-11-29 | 01a1db6b-4f17-7e76-838d-590d71578ad1 |
| R14 | CI/agent budget: an agent burst or a probe run | M | 3 | medium | 2026-11-29 | 01a1db6b-4f11-75a6-bec6-675c8fd11224 |

_`—` marks a field the record does not carry. The three risks without a code also carry neither an owner job id nor a review date; every coded risk carries both._

_Source: msp.json#/register_items_

## Categories

The risk items carry no category attribute, so no category grouping is recorded. The only grouping key present is the `relates_to` link target: each of the fourteen coded risks names a benefit (B1, B3 or B5); the three uncoded risks link to issue, acceptance or evidence records and name no benefit.

| Code | Title | Related benefit |
|---|---|---|
| — | V2 acceptance (#88/T12) remains open | — |
| — | The six benefit baselines are placeholders | — |
| — | Tranches 5 and 10-13 cannot deliver on proposed projects | — |
| R1 | Scope vs capacity: 538 packages + 480 artefacts + 13 tranches | benefit/B3 |
| R2 | Record theatre: sections resolve thinly, registers look operated but are not | benefit/B3 |
| R3 | Instrument self-deception: a check passes by construction | benefit/B1 |
| R4 | Live transport/pool: SSH forward, branch binary, one writer | benefit/B5 |
| R5 | Shared binary/target race | benefit/B3 |
| R6 | Register staleness: allocation from an old snapshot | benefit/B1 |
| R7 | Provenance residual: historical service decisions | benefit/B1 |
| R8 | Standard completeness: a tailored profile omits a clause | benefit/B5 |
| R9 | Peers/shared main: overlapping files and pending SPEC edits | benefit/B5 |
| R10 | v1 quality unknown: the verdict may find real work | benefit/B3 |
| R11 | Nullable project_id: a consumer returns zero rows silently | benefit/B1 |
| R12 | Seed quality: wrong statuses or duplicate ADR ids | benefit/B1 |
| R13 | Evidence theatre: the plan claims progress it cannot read back | benefit/B3 |
| R14 | CI/agent budget: an agent burst or a probe run | benefit/B5 |

_`—` marks a row whose links carry no benefit target. No row carries a category value._

_Source: msp.json#/register_items_

## Owners and review dates

Fourteen risks carry an owner job id and a review date of 2026-11-29. The three uncoded risks carry neither an owner job id nor a review date.

| Code | Title | Owner job id | Review date |
|---|---|---|---|
| — | V2 acceptance (#88/T12) remains open | — | — |
| — | The six benefit baselines are placeholders | — | — |
| — | Tranches 5 and 10-13 cannot deliver on proposed projects | — | — |
| R1 | Scope vs capacity: 538 packages + 480 artefacts + 13 tranches | 01a1db6b-4f17-7e76-838d-590d71578ad1 | 2026-11-29 |
| R2 | Record theatre: sections resolve thinly, registers look operated but are not | 01a1db6b-4f13-7822-8c9a-09e67d5670e0 | 2026-11-29 |
| R3 | Instrument self-deception: a check passes by construction | 01a1db6b-4f1b-7180-86f8-f991cb9b78d0 | 2026-11-29 |
| R4 | Live transport/pool: SSH forward, branch binary, one writer | 01a1db6b-4f17-71cf-b84b-73a675ff91f2 | 2026-11-29 |
| R5 | Shared binary/target race | 01a1db6b-4f0f-7b77-ab6f-5b49038bef37 | 2026-11-29 |
| R6 | Register staleness: allocation from an old snapshot | 01a1db6b-4f17-7e76-838d-590d71578ad1 | 2026-11-29 |
| R7 | Provenance residual: historical service decisions | 01a1db6b-4f17-7e76-838d-590d71578ad1 | 2026-11-29 |
| R8 | Standard completeness: a tailored profile omits a clause | 01a1db6b-4efe-73bf-9e8b-004de1b88c50 | 2026-11-29 |
| R9 | Peers/shared main: overlapping files and pending SPEC edits | 01a1db6b-4f17-7e76-838d-590d71578ad1 | 2026-11-29 |
| R10 | v1 quality unknown: the verdict may find real work | 01a1db6b-4f0c-7bd5-940f-3674a1ddf7fd | 2026-11-29 |
| R11 | Nullable project_id: a consumer returns zero rows silently | 01a1db6b-4ef7-7e90-accc-c4d025595477 | 2026-11-29 |
| R12 | Seed quality: wrong statuses or duplicate ADR ids | 01a1db6b-4f0e-7ded-9a2c-42628510422a | 2026-11-29 |
| R13 | Evidence theatre: the plan claims progress it cannot read back | 01a1db6b-4f17-7e76-838d-590d71578ad1 | 2026-11-29 |
| R14 | CI/agent budget: an agent burst or a probe run | 01a1db6b-4f11-75a6-bec6-675c8fd11224 | 2026-11-29 |

_`—` marks a field the record does not carry._

_Source: msp.json#/register_items_

## Escalations

No risk row carries an escalation target, an escalation date or a decision sought, and the `response` field is null on all seventeen rows. The register therefore records no escalation to the programme board, the sponsoring group or the SRO.

| Code | Title | Status | Response |
|---|---|---|---|
| — | V2 acceptance (#88/T12) remains open | open | — |
| — | The six benefit baselines are placeholders | open | — |
| — | Tranches 5 and 10-13 cannot deliver on proposed projects | open | — |
| R1 | Scope vs capacity: 538 packages + 480 artefacts + 13 tranches | open | — |
| R2 | Record theatre: sections resolve thinly, registers look operated but are not | open | — |
| R3 | Instrument self-deception: a check passes by construction | open | — |
| R4 | Live transport/pool: SSH forward, branch binary, one writer | open | — |
| R5 | Shared binary/target race | open | — |
| R6 | Register staleness: allocation from an old snapshot | open | — |
| R7 | Provenance residual: historical service decisions | open | — |
| R8 | Standard completeness: a tailored profile omits a clause | open | — |
| R9 | Peers/shared main: overlapping files and pending SPEC edits | open | — |
| R10 | v1 quality unknown: the verdict may find real work | open | — |
| R11 | Nullable project_id: a consumer returns zero rows silently | open | — |
| R12 | Seed quality: wrong statuses or duplicate ADR ids | open | — |
| R13 | Evidence theatre: the plan claims progress it cannot read back | open | — |
| R14 | CI/agent budget: an agent burst or a probe run | open | — |

_`—` marks the null response field. No escalation attribute is carried by the record._

_Source: msp.json#/register_items_
