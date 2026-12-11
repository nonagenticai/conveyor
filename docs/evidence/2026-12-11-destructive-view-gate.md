# conveyor#2011 — the destructive view gate, live refusal receipt

Measured 2026-12-11 (UTC) against the live `nonagentic` record through the sanctioned recorder
transport (`scripts/programme-record.py` → pod `conveyor admin action invoke`). Code under test:
`scripts/model-artefacts.py` at branch `issue/2011-destructive-view-gate`, at the head that carries
this receipt; the refusal message and the journal seam are asserted by
`python3 -I scripts/model-artefacts.py --self-test` in the same commit.

## Why the refusal, not the approved rebuild, is the live half

`python3 -I scripts/model-artefacts.py --plan --project BLOG-PROGRAMME` (live record
`01a24d28-ff17-713e-9270-5e00b83ee86a`) measured **29 artefact rows, every model `current`** — the
apply skips each model, so a plain `--apply` today performs no view sync and no destructive
rebuild is required. The approved rebuild path is proven by the self-test fixture (VIEWGATE.2);
forcing it against the live record would delete and recreate a live view the record does not need
rebuilt, which is the act the gate exists to require a decision for, so it was not performed.

To exercise the gate on the live record without mutating it, the **local** source
`docs/architecture/blog-programme/models/c_hld.archimate.json` had the first two objects of
`view-app-communication` swapped (file sha `622b9f42…` → `dc55606d…`). That makes the model
non-current and the journal's recorded placement differ from the source, so `--apply` reaches
`sync_views`. The perturbation was reverted with `git checkout --` immediately after the run; it is
not part of the branch.

## The run

```
CONVEYOR_SSH_KEY=~/.ssh/strato-vps CONVEYOR_HOST=admin@100.81.177.99 TENANT=nonagentic \
  python3 -I scripts/model-artefacts.py --apply --project BLOG-PROGRAMME
```

Exit `1`. Output (abridged to the refusal; the three earlier models reported `SKIP ... current`):

```
FAIL: c_hld.archimate.json: view 'view-app-communication' exists with a different placement;
rebuilding a placed view is destructive. Open `approvals.request` for gate model_views.delete with
action "model_views.delete" and input {"id": "01a26142-f392-76b9-b230-2f7423016ea2"}, have the
designated approver decide it (the `conveyor-gate-approval` skill), then re-run --apply
--approval-id <id>. The placed view was not changed.
```

## The live record was not changed

- Live view `view-app-communication` id `01a26142-f392-76b9-b230-2f7423016ea2`, version `1` before
  and after; the other two `c_hld` views also unchanged (ids and versions identical).
- `docs/evidence/asset-authoring/blog-programme/journal.jsonl` last row is
  `2026-12-10T18:49:17.692603+00:00` (a prior run); the run directory for this attempt is empty —
  no write, no evidence file, no journal row.
- The apply's output carries no write line; the refusal is raised before `model_views.delete`.

## The live approval policy the gate will read

`conveyor admin action invoke --tenant nonagentic --name approval_policies.get` with
`{"input":{"action":"model_views.delete"}}` answered:

```
{"action":"model_views.delete","approval":"required","approver_kind":"human",
 "conditions":{},"expires_at":null,"required_decisions":1,"self_approval":"forbidden"}
```

So an approved rebuild would need one decision by a human actor other than the requester — the
`conveyor-approver` path the refusal names.
