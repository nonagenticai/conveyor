# P3 receipt — the programme acceptance runs (S07 and S09)

Unit: conveyor#2094 · recorded 2026-12-10. Each property is `MEASURED` (command and output) or
`GATED` (the missing prerequisite and the exact command). The acceptance runs need a clean
`conveyor-e2e` environment, which this docs lane does not provision.

## S07 — requirements and search

The run is the §9 acceptance at the S07 baseline plus the three `search_eval` invocations. The
recorded output is owed; the properties below are the run's contract.

<!-- s07-prop: a -->
### S07 (a) — three revisions

- Status: GATED
- Prerequisite: a clean conveyor-e2e environment at the S07 baseline.
- Command: the §9 acceptance run; re-read `count(*)=3, max(seq)=3` and `compare 1..3` shows the
  status change.

<!-- s07-prop: b -->
### S07 (b) — seed idempotent

- Status: GATED
- Prerequisite: the same environment, seeded twice.
- Command: the second seed run returns `{0,0,N}`.

<!-- s07-prop: c -->
### S07 (c) — indexes used

- Status: GATED
- Prerequisite: the same environment with a 50k-row load.
- Command: `EXPLAIN` under `enable_seqscan=off`; both GINs present; `idx_scan` rises.

<!-- s07-prop: d -->
### S07 (d) — relevance

- Status: GATED
- Prerequisite: the S07 corpus and, for baseline C, `RM_READONLY_URL`.
- Command: `BASELINE=ab cargo test -p conveyor-api --test search_eval -- --ignored --nocapture`;
  `BASELINE=c RM_READONLY_URL="$RM_READONLY_URL" cargo test -p conveyor-api --test search_eval --
  --ignored --nocapture`; `GRID=1 cargo test -p conveyor-api --test search_eval -- --ignored
  --nocapture`.

<!-- s07-prop: e -->
### S07 (e) — traceability

- Status: GATED
- Prerequisite: the same environment; a cross-tenant read.
- Command: the §9 traceability assertions; both directions, cross-tenant 0 rows.

<!-- s07-prop: f -->
### S07 (f) — quality read-only

- Status: GATED
- Prerequisite: the same environment; a quality score write.
- Command: the §9 assertion that `version`/`status` are untouched and no asset row is written.

<!-- s07-prop: g -->
### S07 (g) — no orphan

- Status: GATED
- Prerequisite: the same environment with the full flow list.
- Command: the §9 orphan list covers all 28.

**§5.6 decision**: arms A (ILIKE floor), B (FTS + trigram, shipped), C (live RM `/search`, the
baseline) and D (pgvector, contingency). Targets: B ≥ 0.75 recall@5, ≥ 0.60 MRR and B ≥ C on
both; a loss above 0.05 recall@5 ships D, ≤ 0.05 is recorded; if C is unreachable, B ≥ A + 0.20.
The decision is written from the recorded run; until then D stays the contingency, not adopted.

**§10.3 correction**: `outline`/`outline_node` **do not exist** — migration `0011` dropped them.
The S07 plan's open question is corrected in this unit; any S08 re-creation is a new decision.

Lesson: an acceptance is a recorded run, not a plan. A property is not proven because the
plan names it; it is proven when one run's output shows it.

## S09 — documents and integrations

The run is the recorded conveyor-e2e run against `acceptance/programme/S09.toml`, backed by the
deployed MinIO.

<!-- s09-prop: a -->
### S09 (a) — documents ingest

- Status: GATED
- Prerequisite: the deployed MinIO at `minio.example.com:8389` and a clean conveyor-e2e tenant.
- Command: the recorded conveyor-e2e run against `acceptance/programme/S09.toml`.

<!-- s09-prop: b -->
### S09 (b) — repositories

- Status: GATED
- Prerequisite: the same harness and tenant.
- Command: the S09.toml run.

<!-- s09-prop: c -->
### S09 (c) — secrets and reports

- Status: GATED
- Prerequisite: the same harness; the MinIO credential is read from SOPS (the
  `minio`/`conveyor-s09` secret), never printed here.
- Command: the S09.toml run.

<!-- s09-prop: d -->
### S09 (d) — generic external execution

- Status: GATED
- Prerequisite: the same harness.
- Command: the S09.toml run.

<!-- s09-prop: e -->
### S09 (e) — declared admin

- Status: GATED
- Prerequisite: the same harness with an admin identity.
- Command: the S09.toml run.

<!-- s09-prop: f -->
### S09 (f) — bucket policy

- Status: GATED
- Prerequisite: the deployed MinIO bucket `conveyor-s09`; the bucket policy is applied and read
  back at run time.
- Command: the S09.toml run plus the MinIO policy read-back; the endpoint is `minio.example.com:8389`
  and the credential source is SOPS — no credential value is recorded in this repository.

<!-- s09-prop: g -->
### S09 (g) — the nine linked issues re-verify

- Status: GATED
- Prerequisite: the recorded run and the nine links.
- Command: re-verify the nine linked closed issues against the run's output; the record is the
  run receipt.

The MinIO endpoint, the bucket policy and the credential source (SOPS, by reference) are recorded
above; the nine linked issues re-verify with the run.
