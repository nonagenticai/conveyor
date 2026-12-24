---
document_id: "01a27599-a2a4-7222-afa8-45ce0c5a66a2"
version: 1
title: "Definition of done — T12 One organisation loop (retrospective, 2026-11-28)"
project: "T12"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:44:06.743948+00:00"
---

# Definition of done — T12 One organisation loop (retrospective, 2026-11-28)

## Acceptance criteria

One row per scenario, keyed by its `@verify` id: v1-tr13-readiness-rows (the four cadences at `tranche-13`, the WSJF 9,5,8,8, both PI outputs at unit `tranche-13` and the retro lesson), v1-tr13-gate (the dry run's exact planned-tranche refusal), v1-tr13-pack (the checker green with `--closes true`), v1-tr13-manifest (pin closed and no 'NOT built'), v1-tr13-closure (the four closure-review headings with the open items), v1-tr13-receipt (green after #755) and v1-tr13-exit (exit 0 after #755).

## Evidence at completion

Each row names the command's result and the head sha at which it ran. The readiness gate records the snapshot path, its `git_sha`, its `generated_at` and the exact commands with their exits. The receipt and exit rows are execution-phase and are not claimed before #755.

## Repo gate

The repository's local gates: `promote-record.py --check`, `build-docs.py --check`, `check-docs.cjs`, `check-data.cjs`, `check-standards.cjs` and `git diff --check`. The compile verdict, where a Rust change were made, is the GitHub-hosted preflight; this unit makes no Rust change.

## Merge and closure

No PR is opened in this preparation: the unit's acceptance is execution-blocked by #755. The PR, its merge, the factory run, the receipt and the tranche-13 exit are the post-authorisation act on the same branch and issue.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #88 — T12 — One organisation loop (the acceptance of V2)
  - #968 — programme: tranche 13 — T12 pack, readiness and its closure record
- This document's published page: `docs/design/docs/output-01a22d29-a37c-7513-8244-498badcbf1b8.html`.
