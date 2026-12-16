# Programme live read-back — T17 and T19F closure items

Unit: conveyor#2237 · measured 2026-12-15T04:27Z against the deployed revision
`fa3f6da2fb350f00c7049eccaa9f2069f14ff692` (pod `deploy/conveyor`, tenant `nonagentic`).

The read is through the deployed action engine (`conveyor admin action invoke`), the same surface
the programme record uses. Nothing was written by this read.

## Commands

```sh
# programme id: conveyor buildout
conveyor admin action invoke --tenant nonagentic --name tranches.list \
  --input <(printf '{"programme_id":"01a1d039-0d24-7d16-ae52-4841e96ccfac"}')
conveyor admin action invoke --tenant nonagentic --name tranches.review_list \
  --input <(printf '{"programme_id":"01a1d039-0d24-7d16-ae52-4841e96ccfac"}')
conveyor admin action invoke --tenant nonagentic --name projects.get \
  --input <(printf '{"id":"01a1d039-0d38-7db1-b685-d76bd4cebf47"}')   # T17
conveyor admin action invoke --tenant nonagentic --name projects.get \
  --input <(printf '{"id":"01a210ba-b6cb-76cc-82a3-a2b45cfb498f"}')   # T19F
conveyor admin action invoke --tenant nonagentic --name benefits.measurement_list \
  --input <(printf '{"benefit_id":"01a20c80-c0c3-7788-9cc2-bb18a102a2f7"}')
```

## T17 — the tranche-5 authorisation is recorded

The tranche-5 row carries `authorised_at` `2026-11-28T21:46:39.416824Z`, set by the tranche-4
`continue` review `01a2241f-e3dd-7079-b4c6-40cbed252f8b` (reviewed_at the same instant). The live
rows:

| Tranche | Row id | `authorised_at` | Authorising review |
|---|---|---|---|
| 5 | `01a1e9e0-fe45-77e0-993a-d571fecc5ec1` | `2026-11-28T21:46:39.416824Z` | `01a2241f-e3dd-7079-b4c6-40cbed252f8b` (tranche 4, `continue`) |
| 6 | `01a1e9e1-07d3-75d3-8c99-4002d5bfe8f7` | `2026-11-29T17:29:37.771008Z` | `01a2285b-00fa-78f9-890a-168e7d74ff24` (tranche 5, `continue`) |

T17 (`projects.get` `01a1d039-0d38-7db1-b685-d76bd4cebf47`) reads `status: closed`, tranche 5.

## T19F — programme closure, B7 realisation and the tranche 2→4 chain

- T19F (`projects.get` `01a210ba-b6cb-76cc-82a3-a2b45cfb498f`) reads `status: closed`,
  `meta.tranche: 6`, `meta.closure_deferred_to_tranche: 6`.
- B7 (`01a20c80-c0c3-7788-9cc2-bb18a102a2f7`) has the baseline `0.0` (id
  `01a22618-654f-7be4-a247-da5a9ddd3cb4`, `2026-11-24T23:59:59Z`) and the recorded post measurement
  `1.0` (id `01a2426b-4fcb-7bfc-ac2c-7378bf1e14c2`, `2026-12-04T18:57:30Z`, evidence: one closed
  meeting, one accepted seat, one recorded position, one decided agenda item) — the incremental
  realisation is recorded.
- The tranche 2→4 authorisation chain is recorded:

| Tranche | Row id | `authorised_at` | Authorising review |
|---|---|---|---|
| 2 | `01a1e9e0-e2ac-786b-ac48-3b8bcdf12188` | `2026-11-21T19:51:16.779077Z` | `01a1ffa9-c06f-7921-9d6b-611d871ce6cc` (tranche 1, `continue`) |
| 3 | `01a1e9e0-eb54-74d8-a2b5-44fb2b87eb52` | `2026-11-22T07:28:08.375579Z` | `01a20227-ca12-708d-b844-8ad4c08076bb` (tranche 2, `continue`) |
| 4 | `01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce` | `2026-11-28T12:46:24.430740Z` | `01a22231-474d-7ce9-bc57-8bb7c99c2dbb` (tranche 3, `continue`) |
