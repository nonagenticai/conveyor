# Data-management units filed from the data maturity roadmap — 2026-12-15

- Baseline: `main@cb09be41de`
- Plan of record: `docs/plans/architecture/data-maturity-roadmap.md` (unit #2778)
- Rollup parent: #2415 (T15 — tranche rollup; linked with the typed `sub_issue_id`)
- Labels: `unit`, `T9`, the state label per issue (`status:ready`; U2 `status:blocked` on #2781), and the `C2` project label added 2026-12-15 with the C2 registration (#2787)

| Pillar | Issue | (DoR) check | (DoR) result |
|---|---|---|---|
| U1 metadata management | #2781 | `python3 -I scripts/ci/board.py --repo nonagenticai/conveyor --dor 2781` | exit 0 — ready |
| U2 data governance | #2782 | `python3 -I scripts/ci/board.py --repo nonagenticai/conveyor --dor 2782` | exit 0 — ready (status:blocked, blocker #2781 open) |
| U3 data lineage | #2783 | `python3 -I scripts/ci/board.py --repo nonagenticai/conveyor --dor 2783` | exit 0 — ready |
| U4 master data management | #2784 | `python3 -I scripts/ci/board.py --repo nonagenticai/conveyor --dor 2784` | exit 0 — ready |
| U5 application surface | #2796 | `python3 -I scripts/ci/board.py --repo nonagenticai/conveyor --dor 2796` | exit 0 — ready (acceptance-blocked by #2781–#2784) |

Notes: the T15 milestone does not exist in the repository's milestone list (milestones run T0–T14), so
no milestone was set and none was created; the T15 rollup #2415 carries no `T15` label (its title is
the tranche rollup and M5A–M5C units are parented there), so the units are linked to #2415 by title
and precedent. No T15-label rollup query matched, which is reported rather than guessed at.
