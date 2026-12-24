---
document_id: "01a27591-3d23-76ad-b8f6-3d051a47ae99"
version: 1
title: "Acceptance Criteria — S06d Interaction Connector Standard (retrospective, 2026-11-28)"
project: "S06d"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:38:15.629093+00:00"
---

# Acceptance Criteria — S06d Interaction Connector Standard

## Scenarios

- AC-1 Binding validation: a config missing a required field, or naming a secret the tenant does not hold, is refused by channels.bind and no binding row is written.
- AC-2 Inbound interaction: POST /api/channels/{binding_id}/inbound resolves the binding, the adapter authenticates and parses, and invoke runs with Authority::Channel; the adapter never authorizes.
- AC-3 Shared grammar: approve, reject, answer, run, rerun, start, finish, cancel, close, create, do and help are served by one implementation for every text connector.
- AC-4 Multicast: a pending approval is offered once to every eligible machine binding and human web inbox, and the dispatch primary key makes a repeat fan-out a no-op.
- AC-5 First response: the first terminal decision expires every live sibling delivery with last_error 'superseded: resolved via <channel>' and sends one closure notice per dispatch; a delivered sibling stays delivered.
- AC-6 Machine floor: channels.policy_set cannot grant, and invoke cannot run, an action in ActionSpec::machine_forbidden; an eval gate with eval_id IS NOT NULL refuses a non-human or non-evals:approve decision and is never offered to a machine channel.
- AC-7 Config as data: no per-connector environment variable exists, and channels.get reports secret presence only, never a value.

## Verify commands

The recorded gate is the plan's §5 sequence at `99ed39f` plus the five-failure fix, whose affected binaries were re-run individually through the then-current rbuild test gate: `rbuild -- test -p conveyor-api --test channel_inbound`, `rbuild -- test -p conveyor-api --test channel_policy`, `rbuild -- test -p conveyor-server --test interaction_dispatch`, `rbuild -- test -p conveyor-api --test kata_role`, `rbuild -- test -p conveyor-api --test externals_declared` and `rbuild -- test -p conveyor-server --test prune`. The compile and lint verdict now comes from the repository's GitHub-hosted preflight workflow (`gh workflow run preflight.yml --ref <branch>`), never from a local compiling command.

## Results

At the recorded gate clippy and fmt were clean, the served OpenAPI lock passed, and every affected binary was green after the five-failure fix. The first full workspace run had found exactly those five failures and the rest of the suite passed. The full suite was not repeated end-to-end after the fixes, so AC-1 to AC-7 are evidenced by their named binaries, and a whole-workspace verdict is not claimed.

## Status

AC-1 to AC-7 are met at the recorded gate and carried by the suites named above; the plan's §5 result is the acceptance evidence. The one open status is the un-repeated full workspace run, recorded as S06d-I3 and closed only by a clean whole-workspace run on the pull request that lands this pack. No criterion is waived.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - no unit is recorded for this project in the registry.
- This document's published page: `docs/design/docs/output-01a2292e-7b68-70c5-80f3-d88cddef9fcd.html`.
