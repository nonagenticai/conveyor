---
document_id: "01a27598-897e-76a0-abe2-7e2cc43fe7ba"
version: 1
title: "Project Brief — S14 (retrospective, 2026-11-30)"
project: "S14"
unit: ""
category: "project-brief"
published_at: "2026-12-14T17:42:48.927540+00:00"
---

# S14 — Cutover — deploy, seed, rehearse, decommission fr / RM / Planka

**Track:** v1 · **Tranche:** 11 · **Measured status:** partial · **Plan:** `docs/plans/slices/S14-cutover.md`
**Dependencies:** S00, S06b, S12, S13 · **Issues:** #8 (closed), #29 (open)

## Outcome

One live native service carries the agent platform's conveyor path; the legacy fr, requirements and Planka surfaces are absent by object; a rollback has been rehearsed with a runbook that records both digests.

## Boundary

In: repository and CI, namespace and service on 8930, database roles and PgBouncer, ingress host and tunnel, Keycloak realm and clients, licence key, seed, rehearsals, agent registration, decommission, runbook. Out: data migration (D7), the agent's code, the licences and billing services, and the n8n flow layer retired at S13.

## Reuse sources

The estate's Rust service archetype, the PgBouncer pattern, the istio hostNetwork ingress, the Keycloak realm pattern and the Cloudflare tunnel. The programme's own rows are the only data; the seed is the only writer.

## Inception units

The analysis and architecture inception documents are published on this project with the plan as their source; the artefacts are the seven A–D set bound in the standard's order.

## Dependencies

S00 supplies the contract and native map, S06b the agent task surface, S12 the UI that exercises it, S13 the flow dispositions. Each delivered in an earlier tranche.

## Acceptance

The native harness passes, the parity map resolves every used id, `/health` answers 200, the andon pair behaves, and the legacy namespaces, services and hosts are absent. The rollback is accepted on the runbook and its rehearsal record.

## Capabilities

Cutover (replace the legacy surface with one native service) and rollback (return to the last digest in bounded time). Both are proved by instruments, not by narrative.

## Plan

The cutover executed 2026-11-18 (GitOps #5333); the n8n namespace and database were measured absent on 2026-11-19. The remaining unit is #29, the plan rewrite for independent deployment and coexistence; it is why the project stays active in tranche 11.
