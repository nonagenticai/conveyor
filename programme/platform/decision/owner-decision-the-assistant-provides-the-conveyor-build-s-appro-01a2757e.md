---
document_id: "01a2757e-5905-778d-bf46-25155d50a106"
version: 1
title: "Owner decision - the assistant provides the conveyor build's approvals (2026-11-22)"
project: "PLATFORM"
unit: "programme"
category: "decision"
published_at: "2026-12-14T17:04:44.057570+00:00"
---

## Context

The conveyor programme's gates each require a deciding actor. The owner directed on 2026-11-22 that the approvals for the conveyor's own build are provided by the assistant, so the build is not blocked on the owner's interactive sign-in at every gate. The product's human gate exists so a machine cannot grade its own homework; this delegation is therefore recorded truthfully as a rule acting under this published decision, never as a human decision.

## Decision

The owner delegates the approvals for the conveyor build to the assistant for the duration of this build. Scope: all gates in this build. Every decision taken under this delegation is recorded as decided_by_kind='rule' with via.delegation_ref naming this document. The delegation expires on 2027-02-18.

## Consequences

- A delegated decision is visibly a rule decision, not a human one; the audit can separate the two.
- A gate that requires a person accepts a rule decision only by this named, published delegation; a rule decision with no reference, an unpublished reference, or an agent/service decision remains refused.
- After 2027-02-18 the delegation expires and the gates require a fresh decision.
- The human gate's evidence standard is unchanged: every decision still records its approver, note and the delegation reference.

## Evidence

- This decision document is the delegation; its id is the delegation_ref.
- The directive: the owner's 2026-11-22 message to the retrospective-rework session ("you approve! and continue"), recorded in issue #526.
- The mechanism: crates/actions/src/control/approvals.rs validates the delegation and records decided_by_kind='rule'; crates/actions/src/spine/mod.rs lets tranches.resume accept a rule decision under a published decision; spine_gates 18/18.
