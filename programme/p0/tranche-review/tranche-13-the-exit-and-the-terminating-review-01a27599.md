---
document_id: "01a27599-aab3-738c-9a52-0bc21cff9dad"
version: 1
title: "Tranche 13 — the exit and the terminating review"
project: "P0"
unit: "tranche-13"
category: "tranche-review"
published_at: "2026-12-14T17:44:09.792260+00:00"
---

# Tranche 13 — the exit and the terminating review

## Evidence

- **Baselines.** The three programme baselines the review judged: management `01a1fba9-308c-7cde-9d00-edb7f483f3af`, governance `01a1fba9-9afd-72e3-b41b-dc4287153c35` and boundary `01a1fba9-d095-757c-91ed-afd21ecfa960`. Each is approved by the designated approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545`.
- **Member exit.** Tranche 13's sole member, T12, is green at the factory's post-write snapshot `2540de504ae5d7ed729b22fb720cb0d6f105f5f7`: 16 checks, 0 failures (`docs/evidence/rework/T12.json`). The tranche-13 factory records `ready: true` with no blocking members (`docs/evidence/rework/tranche-13/tranche-exit.json`), and T12 carries zero open packages of any severity — the product, artefact-standard and rework checks all pass.
- **Register at the review.** `docs/evidence/rework-register.json` (generated 2026-12-01T06:56Z) carries 26 open packages (P1 1, P2 25; 25 record and 1 code), none with subject T12. The conformance scorecard is MSP 13/13, SAFe 8/8, TOGAF 9/9 and SPEC 7/8 rule families clean; the standards record is 1,755 artefacts — 1,425 evidenced, 182 partial, 148 absent.
- **Snapshot note.** The live head moved after the factory wrote its exit, and the retained `2540de5` snapshot is no longer on this box, so this review consumes the factory's own exit record rather than re-rendering it. The pin is the factory's post-write head, not today's head.

## Benefit status

| Ref | Benefit | Baseline | State | Post-transition measurement |
|---|---|---|---|---|
| B1 | Auditable decisions | 0.15861 | transitioned | none |
| B2 | Less bespoke tooling | 18.0 | transitioned | none |
| B3 | Self-development | 0.0 | baselined | none |
| B4 | Public collaboration | 0.0 | baselined | none |
| B5 | One model | 1.0 | transitioned | none |
| B6 | Predictable delivery | 28.0 | baselined | none |
| B7 | Deliberated cross-department decisions | 0.0 | transitioned | none |
| B8 | Gemba Walk — a UI-independent contract | 0.0 | baselined | none |

**0 of 8 benefits are realised.** Four are transitioned with no post-transition measurement (B1, B2, B5, B7); four are baselined and not transitioned (B3, B4, B6, B8). The baselines were measured 22–27 Nov. Realisation stays with the BCM and is tracked in #853.

## Risk and issue register

- 140 risk rows are registered in the programme's projects (127 open), beside 94 open issues. The 26 open rework packages sit on PLATFORM (8), GEMBA-WALK (5), T19F (3), S05 (2), S06 (2), S14 (2), S15 (2), S03 (1) and programme (1); the one P1 is PLATFORM's `benefit-transition`.
- The highest dated risks are: usage evidence incomplete (programme office, review 2026-12-31); four S14/absorption risks (programme architect, 2026-12-15); two Planka/census issues (programme office, 2026-12-08).
- None of the 26 open packages has subject T12.

## Decision

**Stop.** The sponsoring group recorded `stop` at `2026-12-02T05:17:23.283254Z` — review id `01a2352f-b32a-717a-994c-8778789ef5ca`, gate approval `01a2352e-fe05-7041-b0a4-ee747e8b9776` (requester ≠ approver, a `rule` under the standing delegation `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`). Tranche 13 (`01a1e9e1-4449-7360-b3fa-0a1345d1c6ae`) is stopped, and the tranche structure 0–13 is complete.

The programme's delivery obligations do not end with the tranche. The 13 active projects (GEMBA-WALK, PLATFORM, S05, S06, S14, S15, S17, S18, S19, S21, T17, T18, T19F) close through the #302 gate; the 26 rework packages and the 127 optional-due artefacts (#1173) remain owned and dated; benefits realisation and the realization plan naming post-closure measurement (SPEC_V2 D62) are the BCM's, so the programme closes on evidence only after they are recorded.
