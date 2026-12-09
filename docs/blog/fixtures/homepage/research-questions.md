# Research questions

The spine of the blog. Conveyor rests on one hypothesis — that the frameworks humans use to
coordinate each other can be made executable and will then coordinate AI work at a scale no human
org chart could — and that hypothesis is not proven. This register says what would prove it, what
would break it, and which articles bear on it.

Rules:

- **A status changes only with an article or a measurement**, never silently. `scripts/blog_check.py`
  reads the register and refuses a `research`-series article that cites an RQ the register does not
  know, and refuses a non-`open` status that no article supports.
- **Statuses**: `open` (untested), `partial` (some evidence, not decisive), `supported` (evidence
  favours it, falsifier not observed), `contradicted` (evidence against; published, never shelved).
- **RQs are never deleted.** Retire one with `retired` and the date; the articles that cited it stay.
- Every article declares `rqs:` as `RQ-n:stance`, where stance is `supports`, `complicates`,
  `refutes` or `context` (see `taxonomy.json`).

---

RQ-1 — Determinism pays

status: open
hypothesis: A deterministic workflow around narrow model judgments produces less rework per completed
unit than a free-running agent at the same token spend.
falsifier: Equal or lower rework rate under free-running agents, measured on the same population of
units and the same model.
measurement: Rework = units returned from a gate for the same defect class, per 100 completed units,
from the inference ledger and the gate history.
articles: —

RQ-2 — The frameworks transfer

status: open
hypothesis: The coordination frameworks that run human organisations (constraint management, tranche
governance, standard work, cadence, RACI) can be expressed as executable rules for AI work without
losing the property that made them work.
falsifier: A framework that is load-bearing for human coordination has no executable equivalent and
no compensating control — i.e. it works only because humans interpret it.
measurement: One worked transfer per framework, each naming the property that does not survive, and
whether a compensating mechanism exists in the code.
articles: —

RQ-3 — Throughput rises with WIP limits and gates

status: open
hypothesis: A WIP-limited, gate-controlled flow completes more units per week at scale than an
unlimited queue, even though it starts less work.
falsifier: Higher completed-unit throughput from an unlimited queue at equal capacity and equal
quality bar.
measurement: Completed units per week against WIP cap, from programme snapshots over at least eight
weeks.
articles: —

RQ-4 — Gates catch defects earlier than review after the fact

status: open
hypothesis: A defect caught at the gate that should have caught it costs materially less than the same
defect caught downstream or in production.
falsifier: No measurable difference in cost-to-correct by detection point, or gates that catch nothing
their downstream review would not have caught.
measurement: Cost-to-correct by detection point (gate, merge, post-merge, incident), with the defect
class recorded.
articles: —

RQ-5 — Authority stays human where it must, and shrinks where it need not

status: open
hypothesis: A small, explicitly enumerated set of decisions must remain human indefinitely; outside it,
autonomy can be earned by demonstrated record without loss of control.
falsifier: A decision granted to `auto` that later required human reversal at a rate the record did
not predict.
measurement: Reversal rate per approver kind, over time, against the autonomy grant that allowed it.
articles: —

RQ-6 — The model holds at 10¹³–10¹⁴ tokens

status: open
hypothesis: The organisational model remains coherent — auditable, correctable, budgeted — at a scale
of 10¹³ to 10¹⁴ tokens of AI work with minimal human handholding. This is a **target**, not a
measurement: nothing in the corpus may present it as observed.
falsifier: A failure mode that appears only at scale and cannot be caught by the existing gates —
for example, drift that is individually plausible at every step and wrong in aggregate.
measurement: Token volume per programme period against defect escapes, gate load per human decision,
and cost per completed unit, all from the ledger.
articles: —

RQ-7 — Throughput accounting predicts better than effort estimation

status: open
hypothesis: Deciding what to fund from throughput, inventory and operating expense predicts a unit's
real cost better than effort estimates do.
falsifier: Effort estimates track realised cost at least as well, on the same units.
measurement: Predicted vs realised cost per unit, both methods, on a shared population.
articles: —

RQ-8 — Knowledge accumulates in the process, not the model

status: open
hypothesis: When organisational knowledge lives in the process (SOPs, gates, ledgers, checklists), it
survives model replacement and staff turnover; when it lives in prompts or weights, it does not.
falsifier: A model swap that loses no organisational capability, or a process change that loses more
than a prompt change would have.
measurement: Capability retained across a model change, per process, judged by the same acceptance
criteria before and after.
articles: —
