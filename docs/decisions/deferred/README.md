# Deferred ADRs

The ADRs in this directory are the accepted decision records of work packages A (#2113) and B
(#2124). They are **deferred**: landing a new ADR under `docs/decisions/` requires the design
pack's live register to carry its row, and that refresh is owner-gated and currently blocked
behind merqi (issue #2104, paused by owner direction 2026-12-10).

The decision text is preserved here unchanged. The deferred unit is #2139 (branch
`issue/2139-adrs-on-main`). Move a file up to `docs/decisions/` only together with the pack
refresh that registers its live row; until then `scripts/seed-adr-register.py` does not scan
this subdirectory, so the register and the design-pack gate stay consistent.
