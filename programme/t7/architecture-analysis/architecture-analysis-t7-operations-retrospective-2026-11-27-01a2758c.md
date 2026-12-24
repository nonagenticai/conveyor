---
document_id: "01a2758c-e0bb-7232-b0a2-9030fbac9bb1"
version: 1
title: "Architecture Analysis — T7 Operations (retrospective, 2026-11-27)"
project: "T7"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:35:23.431410+00:00"
---

# Architecture and analysis pack

## Current state

At the 2026-11-27 snapshot T7 holds the operations job family: the five incident actions (`ops.incident`, `ops.triage`, `ops.mitigate`, `ops.postmortem`, `ops.resolve`), the four cluster write verbs behind the destructive gate, the Kubernetes read family and the `/operations` console. The acceptance record (`docs/evidence/record/evidence/T7-acceptance.md`, 31 tests, 2026-11-24) evidences triage, the approved mitigation and read-back, the postmortem and resolution, the refused unapproved write, the callable four verbs, the policy quorum, the systemic kata and the RLS/read family. The live cluster proof `scripts/ops-live-proof.sh` is deploy-bound and was not executed on this box; the manifest's gate is the executed suite, as the acceptance record states.

## Options considered

The read family reaches the estate's Kubernetes API through the worker's service-account token, with every input closed to a namespace and a selector and no caller-supplied URL. Routing the same verbs as tenant-bound toolkit operations through the broker was considered and is the direction the v1-p102-2 finding names: it would give one `tool_call` row per call and a namespace binding per tenant. The fixed-verb host agent was chosen for bare-metal over a generic command path, so the destination comes from `host_registry`, never from the caller.

## Risks

The destructive write family is the first risk: an approved approval naming the exact operation is the gate, and an unapproved write must be refused before it reaches the cluster. The live proof's absence from this box is the second: the gate is the executed suite, and the deploy-bound proof is recorded as not run rather than claimed. The third is the read credential: the worker's token is the only pod template that carries it, and the serve container must not.

## Dependency map

S06 supplies approvals and the incident card's meta lifecycle; S05 supplies the cards and comments the incident uses; T13's toolkit and broker are the direction the ops binding finding names; the cluster and the host agent are the external systems. The manifest carries 17 checks and the gate binaries named in the charter.
