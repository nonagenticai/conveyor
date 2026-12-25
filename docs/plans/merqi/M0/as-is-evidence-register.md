---
document: merqi/M0-as-is-evidence-register
version: 1
status: draft
project: M0
category: architecture-analysis
owner: business-analyst
reviewer: SRO
review_date: 2027-01-15
---

# As-is evidence register

Rule: a statement is **measured** only with a source (a repository path or symbol, a command
output, a log line, a row count). Anything else is **unverified** and must be re-measured by M1
before it is relied on. Code existence is not function.

## 1. Measured in conveyor (main@251640e2)

| Fact | Source |
|---|---|
| The programme has 53 projects and tranches 0–13 | `seed/programme.json`, `seed/programme-definition.json` |
| There is no merqi project, plan or label | `seed/programme.json`; `docs/plans/` tree; `gh label list` |
| The media executor group is absorbed (14 `media.*` actions) | `docs/design/data/actions.json`; #139 |
| `analyse.*` has 6 actions (app, brand, content, report, site, video) | `docs/design/data/actions.json` |
| `produce.script` and `produce.speech` are registered | `crates/actions/src/produce/mod.rs`, `crates/actions/src/integrations/audio.rs`; registry |
| The blueprint manifest type exists | `crates/produce/src/manifest.rs` |
| Sixteen blueprints exist as data | `crates/produce/blueprints/` (16 blueprint files plus `web_design_v2` and `unresolved`) |
| `decks.render` is registered | action registry; #161 |
| `youtube.*` (8) and `webscraper.*` (2) are registered | `docs/design/data/actions.json` |
| `produce.still`, `produce.render`, `produce.qc` are absent | `docs/design/data/actions.json`; `crates/actions/tests/registry.rs` |
| The w2v orchestrator, Studio SPA and six predecessor services are out per the absorption record | `docs/plans/05-W2V-ABSORPTION.md` §dispositions |
| The Gemba Walk names Marketing and Sales as fixed staff roles, but has no department room, route or destination | `docs/design/GEMBA-WALK-SPEC.md` §3, §4.1 |
| The walk's Go-To-Market room has no route yet (honest gate) | `docs/design/GEMBA-WALK-SPEC.md` §4.1 |
| The walk spec is Proposed, not built | `docs/design/GEMBA-WALK-SPEC.md` status line |

## 2. Unverified (session records; M1 re-measures)

These are recorded because they shaped the owner's distrust; none is a programme fact until M1
reproduces it.

| Claim | Why it matters | M1 evidence to produce |
|---|---|---|
| Cross-application payload keys disagree (one side sends `outcome`, the other reads `status`), so a successful link can parse as empty | silent failure classes | the call sites and the contract; a reproduction or a code citation |
| A growth service route returned 200 with 0 bytes for a large upstream response, rendering an empty queue | silent UI failure | the handler and the upstream size; a measured reproduction |
| One per-tenant licence token is presented across marketing, sales and control hops | a host→app_key binding cannot be right for all three | the client code and the authz config |
| Video requests resolve to automatic platform-wide; the brand render is a paid effect billed at submit, and a failed row can be stranded | paid, ungated work | the policy row and the worker's selection predicate |
| The w2v licensing gate missed a transcription service (a launchd unit, not a pod) | inventory by kubectl is incomplete | the service inventory and its gate code |
| The w2v orchestrator API accepts snake_case only; camelCase is silently dropped | silent configuration failure | the schema models and a reproduction |
| The CRM fork carries an SSO image overlay that must be rebuilt on every upgrade | fork maintenance cost | the overlay inventory and the upgrade procedure |
| The CRM provisioning must pre-create the workspace admin before first login | onboarding correctness | the provisioning path |

## 3. Distrust register

The owner's direction is recorded as a programme constraint: the old marketing and sales
applications are **not** trusted to define acceptance, and no session may treat their tests, docs
or feature lists as evidence of working behaviour. Every capability is classified by M1 as
**keep / refactor / drop / reuse / unknown** with a source; a drop is signed at the tranche-14
review. A capability is carried only if it serves the stated objective — the S00 precedent
("a zero-usage surface is dropped, not ported") applies.

## 4. Corrections to the absorption record

`05-W2V-ABSORPTION.md`'s "still missing" list (`:92–:97`) predates the produce crate. The manifest
type and the sixteen blueprints are **present** at `crates/produce/src/manifest.rs` and
`crates/produce/blueprints/`. The remaining production gap is `produce.still`, `produce.render`
and `produce.qc`. The pack records the measured state; it does not rewrite the absorption plan.
