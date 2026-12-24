---
document_id: "01a27597-8257-75ca-a867-e2310c5852d4"
version: 1
title: "GEMBA-WALK — Project registers"
project: "GEMBA-WALK"
unit: ""
category: "project-registers"
published_at: "2026-12-14T17:41:38.451403+00:00"
---

# GEMBA-WALK — Project registers

The live register set as the project's record carries it. The rows are the controls the programme
reads at each gate; a change to a row is a register change with a code and an owner, never a silent
edit.

## Risks

| ID | Risk | Owner | Appetite | Mitigation | Review |
|---|---|---|---|---|---|
| R-WALK-1 | parity theatre: a client that looks finished while destinations or actions are omitted | programme architect | low | the frozen census, the instrument and per-destination specs; no credit without a spec | each stage gate |
| R-WALK-2 | two clients drift and a contract change lands in one | programme architect | medium | one census, behavioural trace parity and a contract test per write | every contract change |
| R-WALK-3 | the engine misses bundle, startup or accessibility budgets | platform lead | low | the canvas baseline, the P0 spike and ADR 0022 | P0 |
| R-WALK-4 | the OIDC client is external and blocks the sign-in | owner / ops | — | closed 2026-11-27: `conveyor-game` is delivered and read back (CR-WALK-001) | closed |
| R-WALK-5 | no local Rust builds slow the wasm loop | platform lead | medium | the GitHub-hosted preflight for the compile verdict; the baseline needs no Rust | each build issue |
| R-WALK-6 | the game host leaks an operator surface | programme architect | low | a router-level host gate, a host-aware dispatch, the host matrix and live 404 probes | G0 and every serving change |
| R-WALK-7 | the `azp` allowlist widens the replay guard | platform lead | low | exactly two first-party ids and acceptance/rejection tests | every auth change |
| R-WALK-8 | the Keycloak client drifts or the realm Job is skipped | platform lead | low | the git-managed realm patch and the admin-API read-back | G0 |
| R-WALK-9 | DNS, tunnel or VirtualService lag after the merge | platform lead | medium | the Flux applied revision, the changed objects and `getent`/`curl` | G0 |

## Issues

| ID | Issue | Raised | Owner | Status |
|---|---|---|---|---|
| I-WALK-1 | the inception set is not live until #792 publishes it | 2026-11-26 | programme-manager | closed — published 2026-11-27 |
| I-WALK-2 | `/walk/*` deep links rendered the operator app | 2026-11-26 | delivery (G0) | closed — the 308 and the game host (#813) |
| I-WALK-3 | no walk route, app or spec existed | 2026-11-26 | delivery (G0) | closed — the client and its suite exist (#813) |

## Assumptions

| ID | Assumption | Validation |
|---|---|---|
| A-WALK-1 | the action registry and `actions.describe` are the sole authority for reachability | the census and instrument at P0 |
| A-WALK-2 | the same image and service can serve a second host and the walk tree at its root | met 2026-11-27: the host matrix 14/14 live |
| A-WALK-3 | the git-managed realm patch can create `conveyor-game` idempotently and the API can accept two first-party `azp` values | met 2026-11-27: the second Job run's preflight and the auth tests |
| A-WALK-4 | the Playwright harness can time the same scripted task in both clients | the P0 spike's trace |

## Dependencies

| ID | Dependency | Type | Owner | Status |
|---|---|---|---|---|
| D-WALK-1 | #792 inception publication | blocked-by (build) | programme-manager | delivered 2026-11-27 |
| D-WALK-2 | the game client and host | blocked-by (delivery) | platform lead | delivered (CR-WALK-001) |
| D-WALK-3 | #395 the live delivery contract for the design gate | related | programme-architect | open |
| D-WALK-4 | #526 the programme publish transport | related | programme-manager | open |
| D-WALK-5 | slice-dependent surfaces (T13–T15, T19, T7, T9, T17) | related (W6 audit) | the owning slices | planned |
| D-WALK-6 | the gitops host change: realm patch, tunnel ingress, VirtualService and env | related (delivery) | platform lead | closed — merged and read back |

## Benefits

| ID | Benefit | Profile | Baseline | Status |
|---|---|---|---|---|
| B-WALK-1 | faster, contract-faithful governance tasks in the operator surface | `04-msp-profile.md` §2; live profile B8 | `value: null` — unmeasured until the P6 post-measurement; never zero | draft |

The benefit is enabling: it carries no direct financial value and no token-spend KPI (owner
decision 2026-11-25). The BCM owns the measurement; the SRO accepts the realization.

## Changes

| ID | Change | Decision | Date |
|---|---|---|---|
| C-WALK-1 | GEMBA-WALK admitted to the programme as a cross-cutting unit under tranche 0 | ADR 0021 accepted; the inception unit #792 | 2026-11-26 |
| C-WALK-2 | the five-issue build split approved as the written exception | ADR 0021 consequences; the plan §8 | 2026-11-26 |
| C-WALK-3 | the game host and its own public client replace the `/walk/` sub-site and the deferred sign-in | CR-WALK-001; ADR 0024 | 2026-11-27 |
| C-WALK-4 | the game layer (seats, committee, commissioning, map, moodlets) is built before the close | owner direction 2026-11-30; the U15 change request | 2026-11-30 |

A change after the approved baseline cites the baseline and is decided by a seat other than the
requester. A re-baseline is a signed commit stating what changed.
