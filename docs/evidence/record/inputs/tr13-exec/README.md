# tr13-exec — the canonical execution-time readiness inputs

The ten slots `scripts/rework-readiness.py` re-applies to the record execution actually reads. They
are the **final** layer of the historical inputs under `../tr13/`, which is left untouched as
history. No correction layer exists for tranche 13, so every slot is a verbatim copy except the
lesson, whose evidence is rebuilt for the live engine.

| file | provenance |
|---|---|
| `cadence_tranche-13_{pi,refinement,demo,retro}.json` | `../tr13/cadence_tranche-13_<kind>.json`, verbatim |
| `cadence_tranche-13_pi_meta.json` | `../tr13/cadence_tranche-13_pi_meta.json`, verbatim |
| `cadence_tranche-13_refinement_meta.json` | `../tr13/cadence_tranche-13_refinement_meta.json`, verbatim |
| `pi-plan_tranche-13.json` | `../tr13/pi-plan_tranche-13.json`, verbatim |
| `document_pi-plan_tranche-13.json` | `../tr13/document_pi-plan_tranche-13.json`, verbatim (category `pi-plan`, `unit: tranche-13`, P0-scoped) |
| `document_pi-objectives_tranche-13.json` | `../tr13/document_pi-objectives_tranche-13.json`, verbatim (category `pi-objectives`, `unit: tranche-13`, P0-scoped) |
| `lesson_tranche-13_k1.json` | `../tr13/lesson_tranche-13_k1.json`, **evidence replaced** |

Why this directory exists: production carries **zero** `programme_cadence` rows at
`period='tranche-13'`, zero `document` rows at `unit='tranche-13'` and no tranche-13 lesson
(measured 2026-11-29 against the primary). The ten acts were written on the replay copy, which is
destroyed/replaced whenever production is re-dumped; #852, the promotion unit the old gate named,
closed before the 2026-11-28T19:20Z restage. The readiness rows reach the execution record through
**step 0**, not through a promotion unit.

The lesson's two `rework_key` refs are `mandatory_artefacts:tranche-13` and
`contract_missing:tranche-13` — the tranche-13 member's artefact debts that the pack and readiness
answer, and both present as cards on the live record. The driver resolves them to live card ids
from the fresh execution snapshot. `lessons.propose` now requires `{kind: card|run, id}`; the
historical `{kind: path}` evidence is refused. The readiness register's own keys
(`pi_cadence_missing:tranche-13`, `backlog_refinement_missing:tranche-13`) have **no cards**, so
they cannot be cited. If either card is absent at execution the driver fails loud — do not invent
an id.

The refinement's WSJF inputs are **9,5,8,8** for T12 (business value 9, time criticality 5, risk
reduction 8, job size 8), and the PI cadence's `meta.documents` names both PI documents.
