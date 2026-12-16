---
document: merqi/M0-decisions/D12-merqi-v2-posture
version: 1
status: draft
project: M0
category: decision
owner: pmo-lead
reviewer: SRO
review_date: 2027-01-15
---

# D12 — merqi v2: the console first, one capability definition, conveyor + agent

## Context

merqi was parked 2026-10-20 and half-archived. Its surviving pieces are scattered — `merqi-site`
serves live, `merqi-edge` and `chat-bridge-merqi` are archived, and the marketing/sales Python is
reference material — while the book funnel lives on another brand as `book-fulfillment` and
`commonpractice-coaching`. D6 required an M1 as-is audit of the old applications before any design;
D7 and D9 excluded external publishing from v1.

On 2026-12-12 the owner reviewed three competing re-architecture plans and ruled twice. The first
round settled the runtime, the website toolchain and the book funnel's status. The second round
settled the stage order, the book tenant, the section set, locale coverage, the outbound transport,
the Common Practice site, the repository name and its CI, and the coaching LLM. This record is the
posture those rulings authorise; the delivery stages live in the owner plan and are cited, not
restated.

## Decision

### Six rulings, 2026-12-12 (first round)

1. **The autonomy console is the first shipped product**, not a campaign console.
2. **One capability definition** covers business meaning, action coverage, executor binding and
   autonomy; `run.capability_id` names that capability.
3. **The autonomy dial is per capability, overridable per programme.**
4. **Python is deleted reference material**, never ported. This retires D6's M1-audit gate (its
   subject was those repositories) and D7's and D9's no-external-publishing clauses.
5. **Websites are authored by conveyor and rendered by the `websites` repo**; there is no fourth
   toolchain.
6. **The book funnel is not special** — it is one tenant's instance of product fulfilment, marketing
   and engagement, and it is the reference campaign that proves the generic primitives.

### Ten rulings, 2026-12-12 (second round)

7. **Stage order is unchanged.** The book campaign stays stage 8, after the console and outbound;
   **full endpoint parity** is required before `book-fulfillment` and `commonpractice-coaching` are
   deleted.
8. **The book funnel is tenant C = `commonpractice`**, its own tenant beside A (merqi) and B (RMT).
   It is provisioned in stage 3 and dormant until stage 8.
9. **Websites v1 sections are commerce-first**: hero, prose, pricing/plans, FAQ, form/CTA. Blog
   post, demo/canvas and the chat-driven estimator come later. D8's "pricing last" now applies only
   to the estimator surface.
10. **English-first cutover on the new stack.** Localized pages stay on the old hosts until conveyor
    re-authors them per locale; the Wave 0 inventory records a per-host, per-locale disposition. No
    locale is deleted, only re-homed.
11. **v1 outbound keeps the Microsoft 365 sender** (OAuth client credentials, From the
    owner's nonagentic.ai sender address) behind the governed `email.send` action; maddy is deferred to bulk. One
    usage row per send either way.
12. **One `commonpractice` site**: books and coaching are sections/routes of one site and one
    channel; `coaching.nonagentic.ai` 301s to it.
13. **The repository is named `websites`** (private, conveyor-maintained). It does not exist yet;
    stage 7's first unit creates it.
14. **`websites` CI runs on in-cluster ARC runners.** The runner groups report org-wide visibility
    today, so a private repository can use them; the first private-repo workflow run is the proof.
15. **Coaching uses the in-cluster inference-router**; router policy decides the model, and
    reader-transcript egress per the router chain is accepted. The earlier "fix `tier-flash` before
    folding" line is withdrawn.
16. **The `operations` domain is shown to tenant A.** An action that is dialled must be visible; its
    label is tenant-editable like the other nine.

## Consequences

- The console (stage 3) provisions three real tenants, not two; tenant C stays dormant until stage 8.
- The book campaign is a consumer of the generic primitives, and its acceptance is the route-by-route
  parity checklist, not a demonstration that the flow works.
- The website model is one app with three site slugs (`merqi`, `raisemytickets`, `commonpractice`),
  a commerce-first section set, and an English-first route set at cutover.
- D6 is superseded in part: no M1 audit of the deleted Python repositories gates the design. D7 and
  D9 are amended in part: external publishing is in v1, through conveyor's `site.publish` and the
  `websites` renderer.
- `book-fulfillment` and `commonpractice-coaching` are not deleted until their endpoints have a new
  home with a passing test.

## Evidence

- Owner answers, 2026-12-12 first round (the three reviewed plans and the seven rulings).
- Owner answers, 2026-12-12 second round (rulings 7–16, recorded in this session).
- Measured 2026-12-13: `nonagenticai/websites` does not exist; runner groups `Default`,
  `amd64runners` and `arc-trusted` report `visibility: all`; `chat-bridge-merqi` and `merqi-edge`
  are archived; `merqi-site` carries 8 locales; `book-fulfillment` exposes 7 route families and 10
  migrations; `commonpractice-coaching` carries 10 prompt files and an inference-router client.
- `docs/plans/merqi/M0/decisions/DECISION-REGISTER.md` (this row).
- `~/.claude/plans/i-m-about-to-start-encapsulated-glade.md` (the delivery stages).

## Alternatives

- **Keep the console and the book funnel as separate first products** — rejected: the console has
  nothing to govern until the capability definition and the dial exist, and the funnel would be a
  second copy of the primitives.
- **One `nonagentic` tenant for merqi and the book** — rejected: the book is the Common Practice
  brand and its data boundary is cleaner as tenant C.
- **Build the full authored section set before commerce** — rejected: pricing, plans and forms are
  what the first two sites actually sell with.
- **Full locale parity at cutover** — rejected as the first cutover: it multiplies the content unit
  before the route set is proven.
- **Move v1 mail to maddy** — rejected: DMARC `p=reject` on `nonagentic.ai` makes the existing
  aligned M365 sender the lower-risk transport; maddy returns for bulk.

## Links

- `D6-design-first-delivery.md` (superseded in part: the M1-audit gate)
- `D7-content-capability-scope.md` (amended in part: external publishing)
- `D9-autonomous-content-and-budget.md` (amended in part: external publishing)
- `D10-m5t-content-tool-estate.md`
- `D11-video-editing-studio.md`
- `../autonomy-governance-coverage.md`
- `~/.claude/plans/composed-locket.md` (the conversation-plane plan this posture amends)
