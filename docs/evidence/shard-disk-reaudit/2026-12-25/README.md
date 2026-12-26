# Shard-disk re-audit — 2026-12-25 (conveyor#1907)

#1907 was reopened 2026-12-22 by the #3410 verify-key disposition: key `shard-disk.1` had no
literal `@verify` test carrying the tag. On current main the disk account is implemented and the
key is bound and executed.

## Measured at main b9b96f9849 (2026-12-25)

- `.github/workflows/ci-public.yml` `checks-shard` declares `DISK_ACCOUNT:` with `df -h / /tmp`,
  `docker system df`, `ci-pg` PGDATA and `pg_wal` sizes, database count/total size, the ten
  largest workspace directories, the best-effort `exit 0`, and the `::warning title=Low runner
  disk` under 8 GB; the job runs `disk account (before the suite)` after Postgres/Redis and
  `disk account (on failure)` with `if: failure()` after the suite.
- `crates/actions/tests/keybind_gap_ci.rs` carries the literal `/// @verify=shard-disk.1` tag on
  `shard_disk_account_probes_before_suite_and_again_on_failure`; `scripts/ci/tests/keybind_gap_ci.sh`
  binds `KBR.CI.1907`.
- Executed receipt: merge_group run 51706624323 at merge head b9b96f9849 concluded success;
  checks-shard job 159845304671 (shard 5) printed at 2026-12-25T02:22:11Z:

```
PASS [   0.099s] ( 268/1172) conveyor-actions::integration keybind_gap_ci::shard_disk_account_probes_before_suite_and_again_on_failure
```

## Local harness run at the PR head

```
$ bash scripts/ci/tests/shard_disk_reaudit_1907.sh
ok: R1907.P1 the checks-shard job carries the disk account probes, the pre-suite step and the failure-time step
ok: R1907.P2 shard-disk.1 is a literal @verify tag bound to the executed keybind_gap_ci test and its recorded CI receipt
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. The disk account and the bound,
executed test satisfy `shard-disk.1`; the unit closes through this PR (`Closes #1907`).
