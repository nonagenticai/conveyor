---
document_id: "01a27598-7aa8-7375-a529-3a4cee6eb411"
version: 1
title: "Architecture Design — S14 Cutover (retrospective, 2026-11-28)"
project: "S14"
unit: ""
category: "architecture-design"
published_at: "2026-12-14T17:42:45.927156+00:00"
---

# Architecture Design — S14 Cutover (retrospective, 2026-11-28)

## Context and boundary

S14 is the cutover of the programme's own service from the legacy chain to conveyor. Inside: the deployment shape, the seed, the agent registration, the parity proof, the decommission and the rollback runbook. Outside: any data migration, the agent's own code, the licences and billing services, and the n8n flows themselves (retired at S13).

## Aggregates, tables and actions

The cutover adds no table and no action. It reads the existing aggregates — project, run, approval, document — and its only writes are the seed and the ordinary programme acts. The andon pair (`andon.engage`, `andon.release`) and `runs.create`'s 409 are S06's, exercised here as the live proof.

## Decisions

D7 (no data migration), D8 (freeze and one writer), D13 (one Keycloak realm with two clients), D16 (new host; the old one serves until decommission). The point of no return is `dropdb`, not the switch: scaling and re-pointing are reversible, dropping is not.

## Acceptance

The acceptance is the native harness plus the parity map: `scripts/acceptance.py` runs the contexts and probes; `scripts/check-parity.py --require-native` refuses a used id with no disposition. The `/health` 200 and the andon pair are the live proofs; the object-absence reads are the decommission proof.

## Architecture artefacts

The seven A–D artefacts record the seats, the decisions, the requirements, the concept, the two capabilities, the data rows and the standards. They are published as documents and bound to this project; the design's links are the artefact chain, not an appendix.
