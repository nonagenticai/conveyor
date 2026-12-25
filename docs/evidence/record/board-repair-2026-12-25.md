# Board contract repair — 2026-12-25 (#3377)

Live GitHub metadata repair of the board contract gaps reported by
`python3 scripts/ci/board.py --repo nonagenticai/conveyor --dry-run` at main `e1da7b1dc8`.
No repo behaviour changed; this note records the measured before/after.

## Before the repair

The dry-run reported 24 items:

- 3 `[P]` Programme-field gaps: `#3565` (no `## Programme` section), `#3181`
  (`Programme` Tranche 20 missing from the tranche table, ADM `—` placeholder), `#3045`
  (`Programme` Tranche 18 missing from the tranche table).
- 21 `[C]` stale `status:claimed` labels with no branch, no open PR and no update in 61–191 h:
  `#3327`, `#3326`, `#3068`, `#3066`, `#3065`, `#3064`, `#2987`, `#2983`, `#2958`, `#2944`,
  `#2943`, `#2796`, `#2715`, `#2679`, `#2497`, `#2484`, `#2417`, `#2069`, `#1923`, `#656`, `#3045`.

## Applied

- For each of the 21 stale claims, verified no `issue/<n>-*` branch on origin, no open PR and
  no worktree, then `status:claimed` -> `status:ready` with a dated release comment naming the
  verification. If a session held local unpushed work it can re-claim with a pushed branch.
  20 issues stayed `status:ready`; `#2944` was moved `status:ready` -> `status:blocked` at
  2026-12-25T11:26:47Z by the board contract check (`Board contract check: status:ready ->
  status:blocked`), so it is currently `unit,status:blocked,T15,programme`.
- `#3565`: added `## Programme` (Tranche 0; Package none), `## Claim`, `## References`,
  `## Baseline`, and a per-scenario `Verify:` line for CIP.1.1–CIP.1.4; removed `status:not-ready`.
- `#3181`: Programme Tranche `20` -> `10` (T20 is registered in tranche 10) and ADM
  `— (no architecture change; live tenant configuration)` -> `none (no architecture change; live tenant configuration)`.
- `#3045`: Programme Tranche `18` -> `4` (T18 is registered in tranche 4).

## After the repair (measured 2026-12-25)

- `python3 scripts/ci/board.py --repo nonagenticai/conveyor --dry-run` prints
  `## Reported, not changed — nothing to report`; the only idle lane listed is `#1163`
  (19 h; active lane `issue/1163-acceptance-reaudit`, dated handoff 2026-12-24T16:09:55Z).
- `board.py --repo nonagenticai/conveyor --contract {3565,3181,3045}` each report the contract
  is complete; `board.py --contract 3352` exits 0 (#3352 closed, PR #3358 MERGED 2026-12-22).
- `bash scripts/ci/tests/board.sh`, `board_repair.sh` and `lane_truth.sh` exit 0.
