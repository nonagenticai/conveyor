---
document_id: "01a275aa-ecc2-73d5-a9ec-9bda813bfe38"
version: 1
title: "T7 — Closure review (record completed, 2026-11-24)"
project: "T7"
unit: "T7"
category: "closure-review"
published_at: "2026-12-14T17:51:22.192219+00:00"
---

# T7 — Closure review (record completed, 2026-11-24)

Project: T7 — Operations · Tranche 5 · Plan: SPEC_V2 §12 · Issues #78, #8

## Outcome vs acceptance

SPEC_V2 §12 T7's gate is met by executed tests at lane head `a9ffecb8`, not by prose: an incident
is triaged with no write (`an_incident_is_triaged_with_no_write`); an approved mitigation sets
`mitigated_at` with a read-back (`an_approved_mitigation_sets_mitigated_at_with_a_read_back`); an
incident resolves with a linked postmortem (`an_incident_resolves_with_a_linked_postmortem`); a
destructive call without the tenant's approvals is refused (`a_destructive_call_without_approval_is_refused`),
and an approval for another target is refused; restart, scale, rollback and flag-flip are callable
and read back (`the_four_write_verbs_are_callable_and_read_back`). 31 tests, 31 passed, 1 skipped.

## Evidence

The published acceptance evidence `01a20ae2-55d5-75f3-b7ed-49e043ac52b8` carries the command and the clause-to-test map
(`/tmp/u5a-r9/evidence/T7-acceptance.md`); the delivery contract `01a20ae2-30eb-7f69-812e-e98009182041` is live with its Board decision; the Phase-G
review `01a20ae2-325e-7e6d-a8fb-e8664452bc5e` is compliant and cites the published standing delegation `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; the
closure asset is `the approved closure asset`. The manifest `acceptance/programme/T7.toml` is the gate.

## Open items

The cluster live proof is deploy-bound: `scripts/ops-live-proof.sh` needs the operator CLI
(`$HOME/.claude/skills/conveyor-api/scripts/conveyor-ctl`), which is absent on this box, and the
deployed conveyor is digest `sha256:60898434…` (rollout 2026-11-21T04:38Z). `the_live_read_returns_the_pod_list`
is skipped by its own harness env gate. Neither is claimed as executed.

## Decision

Close.

The T7 gate is met by the 31 passing tests at lane head `a9ffecb8`, with the published acceptance evidence `01a20ae2-55d5-75f3-b7ed-49e043ac52b8`, the live delivery contract `01a20ae2-30eb-7f69-812e-e98009182041`, the compliant Phase-G review and the manifest `acceptance/programme/T7.toml`; the deploy-bound live proof remains an open item, not a waiver.
