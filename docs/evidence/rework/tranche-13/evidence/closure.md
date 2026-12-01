# The closure and closure review — T12

- Pack keys: `closure` and `closure_review` (both authored; the checker's `--closes true` path)
- The closure review carries its four required sections: Outcome vs acceptance, Evidence, Open
  items, Decision.
- Open items carried, not resolved: P7's live half unexercised (owner ruling 2026-11-24); the
  rollback exercise not run; no conveyor-side budget refusal (the observed refusal is the inference
  router's `429 budget_exceeded`); no live benefit delta.
- The record: T12 `closed` v12 with `meta.measured_status: built` and `closure_outputs:
  [closure-review]` unpublished. The 17:03:33Z snapshot read `active` v12 (`updated_at`
  2026-11-26T10:40:28Z); the record was then replaced at 2026-11-28T17:04:57.486Z by a copy of the
  promoted production state, whose T12 row is `closed` v12 with `updated_at` 2026-11-27T03:02:59Z.
  The timestamp predates today, and the pre-reset copy's tranche states (0–6 closed, 7 authorised)
  differ from this copy's (0–3 closed, 4 authorised, 5–13 planned) in a way no forward-only action
  can produce — the close arrived with the record copy, and this copy's audit holds no
  `projects.close` for T12.

The verify command from the issue's DoD:

```
python3 -c 'import json; p=json.load(open("docs/evidence/rework/tranche-13/rework-content-T12.json"));
d=[x for x in p["documents"] if x["category"]=="closure-review"]'  # no document under --closes true
```

The closure-review category is carried by the `closure_review` key the checker validates; the
document is not duplicated in `documents`, matching the tr9 S20 closed-member shape.
