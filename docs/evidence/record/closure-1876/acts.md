# #1876 closure campaign — S18 closes after #12

S18 was closed through the live record chain. Each act is one `scripts/programme-record.py` call
with its read-back (or one HTTP `approvals.decide` for a human decision); the input JSON is under
`inputs/S18/`; `transcript.jsonl` carries each act, its input path and its verified output.

## Result

| Key | Live after | Version | Closure asset | Closure gate | Destructive gate |
|---|---|---|---|---|---|
| S18 | closed | 14 | `01a2572c-5df2-7b8b-8bd0-56b701ba221a` | `01a2572c-5f02-7445-8bdc-9613dea57b78` (human) | `01a2572d-22eb-70dc-bb9c-7b636e5cb135` (human) |

Both gates were approved by the designated human approver `conveyor-approver`
(`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), distinct from the requester (`fr-test`,
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`), through the HTTP route with `X-Active-Tenant:
nonagentic`, so each decision records `decided_by_kind = human`. The admin CLI's own decide of the
destructive gate is refused with 409 `the requester cannot decide their own gate`; the refusal is
recorded in `inputs/S18/20261208T194153-approvals_decide_close.json`.

The closure review was authored to the output standard's template and published as
`documents.compose` `01a2572b-f8fe-7633-af2b-4472b72f8033` (category `closure-review`, published
2026-12-08T19:40:29Z); its body is committed at
`docs/evidence/standards-authoring/closure-review/S18.md`.

## Preconditions measured before the close

| Fact | S18 |
|---|---|
| status / version | active, v13, `viability = rework` |
| baselines | scope `01a22b25-9deb…`, schedule `01a22b25-ae78…`, cost `01a22b25-d1d1…` — approved |
| registers | risk, issue, assumption and dependency (project-registers published) |
| WBS | accepted deliverable `01a22b25-9cdd-76c8-897b-4c7ea4bb209e` |
| charter gate | approved `01a22b20-3348-7d70-bbb3-0ea73c27ff95` |
| Phase-G | `consistent` review `01a2420e-4ca8-7a90-be7e-9334dc2096ab` on live contract `01a23d03-271b-7424-9b7e-27c87ae9e65b` |
| closure review | published `01a2572b-f8fe-7633-af2b-4472b72f8033` |
| tranche | 9, closed |
| P0 | none (the ledger's `v1-s18-1` is resolved by `fa0ba44ac`) |
| rework | 0 open packages |

## Live verification

- In-pod served route at 2026-12-08T19:43Z: `.projects[]|select(.key=="S18")` → `closed`, v14.
- Public route at 2026-12-08T19:44Z: `GET /design/data/programme.json` → 200 in 44.7 s, the same
  row `closed` v14. The read is slow because of the live readiness defect (#1918/PR #1919 owns the
  fix); the public /health answered 200 earlier in the same window.

## Recorded facts, not repaired

- The programme seed (`seed/programme.json`) still reads `active` for S18. Flipping it before a
  live pack publish raises a P1 `seed_live_drift`; the reconciliation is a live snapshot publish
  (`docs/design/scripts/publish-data.sh`), then the seed row. Recorded as the follow-up, not
  claimed here (the #1875 precedent).
- The plan frontmatter still reads `status: planned`; the measured record and the live row are
  authoritative (the S18 plan's own open item).
- The closure review records the verdict's 34 `no_attempt` withheld cases and the earlier
  Phase-G review's four answered packages as open items; nothing is waived.
