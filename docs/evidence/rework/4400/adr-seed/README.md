# ADR register live seed — conveyor#4400 (2026-12-29)

Before the refresh bundle was built, the live ADR register was brought in line with the ADR
sources on main (`docs/decisions/0043-work-package-pr-lineage.md` became **Accepted** in #4338;
`docs/decisions/0044-hierarchical-branch-merge-ci.md` was added in #4338):

```
python3 -I scripts/seed-adr-register.py --apply --local-bin <pod-cli-adapter> --tenant nonagentic
apply: created=1 updated=2 unchanged=110 transitions=2
```

Read-back through the deployed pod's `conveyor admin action invoke --tenant nonagentic --name
decisions.list`: 123 rows; `adr-0043` approved v4 (`01a2b2ca-ebff-7bdb-81e4-2fca2a2ba82c`,
content `b5d47e5dc5…`), `adr-0044` draft v1 (`01a2c090-c5d7-79b5-8645-1796a19a1c15`, content
`ca4884286f…`), `spec-d79` draft v3 (`6ff60c3209…`). The idempotent re-run returned `created=0
updated=0 unchanged=113 transitions=0`. No owner or approval row is written: `decisions.*` has no
approval gate and ADR 0043 is the owner's own accepted decision record; ADR 0044 is draft.

Why: without the seed the live served record (`/design/data/snapshot.js`, built from Postgres)
carried 323 governed assets while the installed pack's ADR carry (publish-standards.sh) carried
324 (adr-0043 approved, adr-0044 draft), so `check-study-freshness.py --live` could not reach
parity. After the seed the rebuilt bundle carries the two rows itself and the pack carry adds
none; the live record and the installed pack agree at 324 governed assets.

Evidence: [`live-seed-executed.json`](live-seed-executed.json).
