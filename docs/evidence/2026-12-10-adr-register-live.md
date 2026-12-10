# ADR register — adr-0032 and adr-0033 registered live (2026-12-10)

The design pack's `governed_asset(kind='adr')` rows are the live record, not a repository file.
This lane added `docs/decisions/0032-budget-binding.md` and
`docs/decisions/0033-seed-catalogue-decisions.md`; both rows were registered in the live record
through the documented operator path, and read back.

## The write

- Command: `python3.14 -I scripts/seed-adr-register.py --apply --local-bin /tmp/conv2115-bin/conveyor --tenant nonagentic --actor-id 01a21820-3510-7004-8233-05c71b3279e9`
- Transport: an `ssh` + `kubectl -n conveyor exec -i deploy/conveyor` wrapper around the deployed
  binary's `admin action invoke` (the transport the seeder documents for a branch-only row).
- The run created and approved both ADR rows, then stopped on an unrelated live/tree conflict:
  `spec-d62: desired draft but the row is approved; demotion is not automatic`. D62 belongs to
  package B's ADR 0030; this lane does not touch it.

## The read-back

`decisions.list` (limit 500) at the same transport returned:

| Key | Status | Version |
|---|---|---|
| `adr-0032` | approved | 3 |
| `adr-0033` | approved | 3 |

## What remains outside this lane

The published `design-pack-live` ref still carries the previous database-derived half (93 ADR
rows, none of adr-0030–adr-0033). `scripts/ci/tests/register_review.sh` reads that ref, so it
reports the three packages' new ADRs as `adr_missing_row` until the owner refreshes the pack from
the live record (`docs/design/scripts/publish-data.sh`, published from main). The tree's register
check is clean:

```
$ python3.14 -I scripts/seed-adr-register.py --check
ADR sources: 30 (0001, 0002, 0003, 0004, 0005, 0006, 0007, 0008, 0009, 0010, 0011, 0012, 0013,
0014, 0015, 0016, 0017, 0018, 0019, 0020, 0021, 0022, 0023, 0024, 0025, 0026, 0027, 0028,
0032, 0033)
rows: 87 (30 adr + 57 spec)
check: OK
```
