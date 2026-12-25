# Design-pack adoption record — #1215 stage-2 kata

Adoption record for closed issue **#1215** ("kata: derived state belongs to the build — stage 2,
the design pack"), recorded by **#3368**. The pre-registered instrument and prediction are copied
verbatim from #1215's P1 baseline comment (2026-12-02T08:43:44Z) and are not edited here. The
window measurement is read-only from git/GitHub (measured 2026-12-22). The owner's adopt/stop
decision is **OPEN** — this record does not make or invent it.

## Instrument (pre-registered on #1215, unchanged)

Per open PR, at a fixed point (the commands as recorded in the P1 baseline comment):

```
git diff --name-only origin/main...origin/<pr-head> | grep -cE '^docs/design/(data|docs)/|^docs/evidence/'
git merge-tree --write-tree --name-only origin/main origin/<pr-head>
```

Baseline recorded at `origin/main@22004695b`, measured 2026-12-02T08:43:17Z: **17** open PRs;
**14** carry pack files (**483** files); **2** conflict (**6** conflicted pack paths: #1244 two,
#1237 four).

## Prediction (pre-registered, unchanged)

> After the change merges, over the next 5 pack-touching PRs: each PR head carries **0** pack files; `git merge-tree --write-tree --name-only origin/main <pr-head>` reports **0** conflicted pack paths; and `design-pack.sh` still fails on a seeded coverage/standards regression, naming it. The 17-PR figures above are the comparison baseline.

## Window

- Change under test: #1215 merged as PR #1273, merge commit
  `c7d5a2e42c16ebfbc9538921a6a87e17104e38fc` (2026-12-02T21:28:38Z).
- Window start commit: the evidence-ratchet fix #1320, merged as
  `e987bc9da22620401f4c52286fe4a18f4569f667` (2026-12-02T22:08:26Z). The #1215 closing comment
  held the window start until that fix landed.
- Selection rule (settled at delivery per #3368's open question default): the first five
  pack-touching PRs opened after `e987bc9da22620401f4c52286fe4a18f4569f667`, by open time. A PR is
  pack-touching when its diff touches a design-pack publish input path named in
  `.github/workflows/design-pack-publish.yml`: `docs/design/**`, `docs/decisions/**`,
  `docs/evidence/**`, `scripts/**`, `seed/**`.
- Fixed point: `origin/main@29229dce542629900cef1157804e28a4d2f29182` (the merge commit of #1346,
  the fifth qualifying PR, merged 2026-12-03T05:54:58Z), measured 2026-12-22.

## Measurement

Commands at the fixed point, with `BASE=29229dce542629900cef1157804e28a4d2f29182`:

```
git diff --name-only "$BASE...<pr-head>" | grep -cE '^docs/design/(data|docs)/|^docs/evidence/'
git merge-tree --write-tree --name-only "$BASE" "<pr-head>"
```

| PR | Head | Opened | Conflicted pack paths | Pack files | Note |
|---|---|---|---|---|---|
| #1323 | `539ced669eeda319afe8e4b363c0696a582eacbe` | 2026-12-03T03:39:41Z | 0 | 2 | `docs/evidence/walk-census.json`, `docs/evidence/walk-coverage.json` |
| #1325 | `4152ecec0f10e93d0034b40e0d192f681bc53371` | 2026-12-03T03:57:36Z | 0 | 249 | `docs/evidence/asset-authoring/p0/...` evidence logs |
| #1328 | `fc3232789919c94f3231259fb4ddf1a5170489a9` | 2026-12-03T04:43:55Z | 0 | 0 | `docs/design` source scripts only |
| #1330 | `4e4ad51da473b21853ba6784c4a40acd975ab6c5` | 2026-12-03T05:00:39Z | 0 | 2 | `docs/evidence/v2-gap-ledger.json`; `docs/evidence/walk-coverage.json` deleted |
| #1346 | `ca93ef6dd059ed785322283eeb80db4b801620a0` | 2026-12-03T05:09:57Z | 0 | 0 | `scripts/check-v2-gap-ledger.py`, `scripts/ci/design-pack.sh`, its test |

Totals across the five: **0** conflicted pack paths (every `merge-tree` exited 0 with a single
tree oid and no conflict), **3 of 5** PRs carry pack files, **253** pack files in total. No
`docs/design/{data,docs}` file is in any of the five diffs; all counted files are under
`docs/evidence/`.

### Against the baseline and the prediction

| Clause | Baseline | Window | Verdict |
|---|---|---|---|
| Conflicted pack paths | 6 total across 2 of 17 PRs (#1244 two, #1237 four) | 0 across 0 of 5 PRs | **passes** the prediction's **0 conflicted pack paths** |
| Pack files per PR | 483 files across 14 of 17 PRs | 253 files across 3 of 5 PRs | **fails** the prediction's "each PR head carries **0** pack files" |
| Seeded regression guard | #1215's P2.2 recorded `design_pack_ref.sh` PASS at `8f921d025` | `scripts/ci/tests/design_pack_ref.sh` exists; not re-run in this static-only record | recorded from #1215 DoD, not re-measured here |

Sensitivity and limits:

- #1330's head `4e4ad51da4` merged main after the fixed point (its ancestry includes #1358/#1359);
  the fixed-point diff against `29229dce5` counts 2 pack paths (an added `v2-gap-ledger.json`
  change plus the `walk-coverage.json` deletion from main). Its PR-scoped diff against its own
  base `11e62aed51` lists 12 files and 1 pack path (`docs/evidence/v2-gap-ledger.json`). Both
  readings are non-zero.
- #1325's 249 files are `docs/evidence/asset-authoring/p0/...` logs; #1323's 2 files are the
  `walk-census.json` / `walk-coverage.json` pair. Under the unchanged pre-registered regex all
  `docs/evidence/` paths count.
- The instrument and prediction are unchanged from the P1 comment; the baseline figures are the
  2026-12-02 comparator, not re-derived here.

## Decision

**OWNER DECISION: ADOPT — owner georgiedekker, 2026-12-24.**

| Field | Value |
|---|---|
| Owner | georgiedekker |
| Date | 2026-12-24 |
| Decision | **ADOPT** — the change stays |

The owner adopted the design-pack change on 2026-12-24: the conflict prediction passed
(**6** conflicted pack paths before → **0** across the five window PRs). The pack-file clause of
the pre-registered prediction (each PR head carries **0** pack files) did not hold — 253 pack
files across 3 of 5 PRs — and is recorded as a measured outcome, not claimed as met. The
instrument and prediction are unchanged.

## Status

`@verify=CF-1215.1` — **PASS**: the instrument and prediction are unchanged, the five window PRs
are measured with their heads, conflicted pack-path counts and pack-file counts, and the owner's
ADOPT decision with owner and date is recorded.
