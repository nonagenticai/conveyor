---
document_id: "01a2757d-141e-7215-ac99-42232ec44c74"
version: 1
title: "Architecture Design — T7 Operations (retrospective, 2026-11-27)"
project: "T7"
unit: "T7"
category: "architecture-design"
published_at: "2026-12-14T17:03:27.958416+00:00"
---

# Architecture design

## Context and boundary

T7 owns the operations job family and the `/operations` console. It owns the five incident actions, the four write verbs behind the destructive gate, the Kubernetes read family and the incident card's meta lifecycle. It owns no tool binding (T13), no agent tool surface (the ops writes are not agent-reachable by design) and no second ops service. The boundary is the same as the plan's §12 T7 and the destructive gate is the reason the writes are not agent-reachable.

## Aggregates, tables and actions

Reads: `ops.pods`, `ops.deployments`, `ops.events`, `ops.logs`, `ops.flux_status`, `ops.ci_status` and the host family (`ops.host_status`, `ops.host_logs`, `ops.host_restart_unit`). Writes: restart, scale, rollback and the flag flip, each behind the destructive gate. Incident: `ops.incident`, `ops.triage`, `ops.mitigate`, `ops.postmortem`, `ops.resolve`, with the incident card's meta carrying the lifecycle. The host destination comes from `host_registry`, never from the caller.

## Decisions

The reads reach the cluster through the worker's service-account token, with closed inputs (namespace and label selector, never a URL). The write verbs are gated by an approved approval naming the exact operation. The host family uses a fixed-verb agent. The direction the v1-p102-2 finding names, ops verbs as tenant-bound toolkit operations dispatched through the broker with one `tool_call` row and a namespace binding, is the recorded gap this design states rather than claims as done.

## Acceptance

The §12 T7 gate, carried by `acceptance/programme/T7.toml` with 17 checks and evidenced by the executed suite (31 tests): triage, the approved mitigation and read-back, the postmortem and resolution, the refused unapproved write, the callable four verbs, the policy quorum, the systematic kata and the RLS/read family. The deploy-bound live proof is recorded as not run on this box.

## Architecture artefacts

The A-D corpus this pack authors: the requirements matrix, the catalogues and the diagrams, linked to the project and the review. They are the retrospective record of the design at the 2026-11-27 snapshot, and the pack's artefact index names each one.
