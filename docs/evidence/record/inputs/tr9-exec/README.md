# tr9-exec — the canonical execution-time readiness inputs

The ten slots `scripts/rework-readiness.py` re-applies to the record execution actually reads. They
are the **final** layer of the historical inputs under `../tr9/`, which is left untouched as history.

| file | provenance |
|---|---|
| `cadence_tranche-9_{pi,refinement,demo,retro}.json` | `../tr9/cadence_tranche-9_<kind>.json`, verbatim |
| `document_pi-plan_tranche-9.json` | `../tr9/document_pi-plan_tranche-9.json` metadata + the `_v3_update.json` body |
| `document_pi-objectives_tranche-9.json` | `../tr9/document_pi-objectives_tranche-9.json` metadata + the `_v3_update.json` body |
| `cadence_tranche-9_pi_meta.json` | `../tr9/cadence_tranche-9_pi_meta_v2.json` |
| `cadence_tranche-9_refinement_meta.json` | `../tr9/cadence_tranche-9_refinement_meta_v3.json` — the 5-package S21 re-estimate; `_correction` carries the superseded 4-package prose |
| `pi-plan_tranche-9.json` | `../tr9/pi-plan_tranche-9_v2.json` |
| `lesson_tranche-9_k1.json` | `../tr9/lesson_tranche-9_k1_v2.json`, evidence replaced |

Why this directory exists: production carries **zero** `programme_cadence` rows at
`period='tranche-9'` and zero `document` rows at `unit='tranche-9'`. `rework-batch.py` refuses a
tranche with no demo cadence (`demo_cadence()`) and a member with no refinement WSJF
(`wsjf_for()`). The readiness rows reach the execution record through step 0, not through a
promotion unit — #852, the unit the old gate named, closed at 15:52Z on 2026-11-28, before the
19:20Z restage.

The lesson's two `rework_key` refs are resolved to live card ids from the fresh execution snapshot
by the driver. `lessons.propose` now requires `{kind: card|run, id}`; the historical `{kind: path}`
evidence is refused. If either card is absent at execution the driver fails loud — do not invent an
id.

The PI bodies' measured count is **4/5/5 = 14** (S18 4, S20 5, S21 5), re-measured from the derived
register on 2026-11-29. The "4/5/4 (13)" in an earlier handoff was a post-reopen count and is not the
readiness figure.

Rebuild: the merge above is deterministic — documents are the base metadata with the `_v3_update`
body swapped in; every other slot is a verbatim copy of its named layer.
