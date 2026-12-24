---
document_id: "01a26628-4793-731a-8218-5d79f1d94369"
version: 1
title: "Statement of Architecture Work — S14 Cutover (retrospective, 2026-11-28)"
project: "S14"
unit: ""
category: "statement-of-architecture-work"
published_at: "2026-12-11T18:06:51.290164+00:00"
---

# Statement of Architecture Work — S14 Cutover (retrospective, 2026-11-28)

## Assignment

The sponsoring group assigns S14 the cutover of the programme's conveyor capability: create the service in its own repository, deploy it, seed it, switch the agent's registration, prove it against the signed contract, decommission the legacy chain, and rehearse a rollback. The architect answers to the SRO and the Architecture Board.

## Scope

In scope: the repository and its CI, the namespace, service, database roles and PgBouncer entry, the ingress host and its tunnel, the Keycloak realm and its two clients, the licence key, the seed, the rehearsals, the agent registration, the decommission and the runbook. Out of scope: any data migration, the agent's code, the licences and billing services, and the n8n flow layer retired at S13.

## Responsibilities

The programme architect owns this statement, the seven artefacts and the Phase-G review. The release manager owns the deployed digest and the live probes. The platform engineer runs the migrate, seed and rollback rehearsals. The sponsoring group decides the go/no-go and the archived-repo rename; the SRO is accountable for the live service.

## Acceptance criteria

The native harness passes, the parity map resolves every used id, `/health` answers 200, the andon pair behaves, and the legacy namespaces, services and hosts are absent. The rollback is accepted when the runbook is rehearsed and records both digests; the closure review is a separate decision and is not claimed while #29 is open.

## Contract

This statement is the architecture contract the Phase-G review reads. It binds the project to the estate's service, database, ingress and identity standards, and it forbids the two shortcuts the analysis refused: a data migration and a re-pointed legacy host.
