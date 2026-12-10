---
document: merqi/M2-design-validation
version: 1
status: draft
project: M2
category: architecture-design
owner: quality-manager
reviewer: SRO
review_date: 2027-01-15
---

# M2 — design validation

## 1. Rule

The builder never validates its own design. A fresh agent that did not write the pack runs the
checks below and records its verdict here; the owner's D6 implementation decision follows the
verdict, and no session writes that decision.

## 2. The validation matrix

| # | Claim to verify | Check | Result |
|---|---|---|---|
| V1 | every M1 row has exactly one family owner and one destination | `python3 -I scripts/ci/check-m2-coverage.py` (183 rows) | pending |
| V2 | the capability map's counts match the M1 source | the script's printed counts against `M1/procedure-inventory.md` §5 | pending |
| V3 | the architecture contract names the flows, aggregates, actions, modules, integrations, tools, licence gates and the budget | read `architecture-design.md` §2–§5 against `M0/briefs/M2-target-architecture.md` M2.1 | pending |
| V4 | the artefacts are typed and the model lifecycle is named | `python3 -I scripts/ci/check-modelling-skills.py --plan docs/plans/merqi/M2/architecture-design.md --require-model` | pending |
| V5 | every capability screen names an existing destination | read `client-surface-map.md` §2 against `apps/web/src/screens/`; no new walk room (D5) | pending |
| V6 | the input-only posture holds | read `dependency-decisions.md` against D4; no runtime dependency on sales/marketing/growth/Twenty | pending |
| V7 | orchestration maps onto existing primitives with no second scheduler | read `orchestration-design.md` §2; every w2v lifecycle operation is a primitive or a named gap unit | pending |
| V8 | the BYO model is the owner's decision | read `orchestration-design.md` §5 and `procedure-conversion-design.md`; every GPU service always registered, owner URLs, vlm/ocr, video dialect, live video NOT-RUN | pending |
| V9 | no private reference, credential or invented count enters the pack | `scripts/ci/no-private-refs.sh`-equivalent read of the pack; every count traced to a command | pending |
| V10 | the programme registration is correct | `cargo-guard.py nextest run -p conveyor-store --test seed_programme --test seed_runnability`; `node docs/design/scripts/check-coverage.cjs`; `build-docs.py --check` | pending |

## 3. The verdict

**pending** — no fresh verifier has run at this draft. The M2 unit's `@verify=M2.5` DoD row stays
empty until a `validator-deep` run (read-only, after the design pack is complete) records its
evidence here, and the owner records the implementation decision afterwards.
