---
document_id: "01a275a9-ad9a-7434-9097-e645fd71cc0e"
version: 1
title: "Benefit profile — B3 Self-development"
project: "P0"
unit: "P0"
category: "benefit-profile"
published_at: "2026-12-14T17:49:57.986679+00:00"
---

# Benefit profile — B3 Self-development

## Identification and purpose

Reference **B3**. Category: operational. Description: A development project runs lane -> PR -> CI -> merge -> deploy -> live verify, with rollback, through the conveyor.

Objectives: O5 The conveyor develops and operates itself under its own gates. Observable outcome: the improvement is visible in a development run reaches live verification with a recorded rollback; the gates that judge the change are outside the changing project.

## Performance

Affected KPIs: a development run reaches live verification with a recorded rollback; the gates that judge the change are outside the changing project.

**Baseline: not measured.** No instrument records the old practice, so the profile states the
baseline honestly; the measurement is recorded as kata `01a1e9df-c94d-76cf-a390-aa5cb6af7d9e` and the profile is updated when
it is taken (P0 plan §6: a benefit whose baseline was never measured cannot claim an improvement).

Target: one self-development run reaches live verification on evidence; a second is repeatable. Measurement method: The development project's run, CI and deploy records; the lane and PR are the evidence.

Financial value: not expressible at this baseline; it follows from the measured baseline and is set
by the sponsor at acceptance.

## Cost

T6's tranche-11 build plus the CI budget, including the business change the benefit depends on.

The cost is carried by this B3 profile at unit P0 and is bounded by T6's tranche-11 build and the CI budget; the profile records no financial figure because the baseline is not measured, and the value is set by the sponsor at acceptance once the measurement is recorded.

## Conditions

Capability required: Development project (T6) on the PM job (T3) and the plan spine (T1). Preconditions: CI runners and the deploy path; the plan spine and the programme gate.

These conditions bind the B3 benefit to the development project T6 built on the PM job T3 and the plan spine T1, and require CI runners, the deploy path, the plan spine and the programme gate before a self-development run can reach live verification.

## Uncertainty and dependencies

Risks and issues: the CI queue or a flaky gate makes the loop unusable. The enabling project is T6; a slip there puts this benefit
at risk through the benefits map.

The exposure is tracked through the T6 enabling project and the benefits map, and the unmeasured baseline is held in kata `01a1e9df-c94d-76cf-a390-aa5cb6af7d9e` until the run, CI and deploy records supply the measurement.

## Responsibility and attribution

Owner: programme manager (interim); the BCM position is unstaffed. Operational area: the conveyor programme. The benefit row is `01a1e9df-0c4b-7807-b35c-5810ec418d45`; the BCM
attribution is a visible gap until the position is staffed (the skills assessment records it), and
the programme manager is the interim accountable owner.
