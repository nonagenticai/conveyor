# The closure and closure review — T12

- Pack keys: `closure` and `closure_review` (both authored; the checker's `--closes true` path)
- The closure review carries its four required sections: Outcome vs acceptance, Evidence, Open
  items, Decision.
- Open items carried, not resolved: P7's live half unexercised (owner ruling 2026-11-24); the
  rollback exercise not run; no conveyor-side budget refusal (the observed refusal is the inference
  router's `429 budget_exceeded`); no live benefit delta.
- The record: T12 `closed` v12 with `meta.measured_status: built` and `closure_outputs:
  [closure-review]` unpublished. The first readiness snapshot read it `active`; the row then read `closed`
  with `updated_at` 2026-11-27T03:02:59Z; no action audit row binds the change to an act or actor
  (the only **refused** `projects.close` on 2026-11-28 carries no resource id; the 17:12:09Z success belongs to T14). The
  act is undetermined.

The verify command from the issue's DoD:

```
python3 -c 'import json; p=json.load(open("docs/evidence/rework/tranche-13/rework-content-T12.json"));
d=[x for x in p["documents"] if x["category"]=="closure-review"]'  # no document under --closes true
```

The closure-review category is carried by the `closure_review` key the checker validates; the
document is not duplicated in `documents`, matching the tr9 S20 closed-member shape.
