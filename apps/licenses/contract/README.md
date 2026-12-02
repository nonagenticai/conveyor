# licenses — contract artefacts

## The OpenAPI parity lock was RETIRED (owner decision 2026-12-01, conveyor#1209)

`openapi.lock.json` was the absorbed Python service's document, captured on 2026-11-14
(`sha256:13093d39…`), and `--check-lock` compared the Rust service's served document to it. Parity
was achieved; the lock then froze a service that must keep growing, so it was removed and the Rust
service's own `--print-openapi` document is the contract. `--check-lock` no longer exists.

The remaining files in this directory (`capture*.sh`, `manifest.json`, `normalize.sh`, `golden/`,
`parity/`, `shadow.*`, `stubs/`, `tolerances.json`, `verify.sh`, the compare reports) are the
absorption's historical record; nothing in CI reads them any more. They are kept so the port's
evidence stays auditable, not because a gate depends on them.

## The schema — `schema.lock.sql`, `schema-diff.sh`

`schema.lock.sql` is `pg_dump --schema-only --no-owner --no-privileges --no-tablespaces` of the
live `licenses` database (22 tables; 24 relations including the two `pg_stat_statements` views).
It is the live database's truth, not `models.py`'s: the Python service builds a fresh database from
SQLAlchemy's `create_all` and its migration runner stamps pending files without replaying them, so
a fresh Python database and production genuinely diverge.

`schema-diff.sh` starts a throwaway `postgres:18.6`, applies `../migrations/*.sql` in order, dumps
it with the same options and diffs the two. `CHECK` expressions are compared as token streams: the
same `IN (...)` predicate deparses with different, semantically irrelevant parenthesisation and
redundant casts depending on how it was parsed. Every other line is compared verbatim.

Production can be re-dumped with:

```sh
sudo -u postgres pg_dump --schema-only --no-owner --no-privileges --no-tablespaces -d licenses
```

## The parity harness — `normalize.sh`, `verify.sh`, `shadow.sh`, `tolerances.json`

`normalize.sh` is the one normaliser: it masks only values that cannot be stable across runs — a
minted token, any RFC3339 timestamp or bare date. It never rewrites a value into the one the
candidate happens to produce; that is what `tolerances.json` is for, and every tolerance carries
a reason (a row without one fails the run).

`verify.sh --candidate URL` replays a `golden/` directory (one `.request` / `.status` /
`.content-type` / `.body` group per case) and counts unexplained differences. `shadow.sh
--corpus FILE --candidate URL` does the same for a recorded JSONL corpus and writes
`shadow-report.json` with hashed case ids only — no bodies, tokens or tenant ids.

⛔ `shadow.sh --live` exits 3 by design. The Python service captures no request bodies — its
`licenses.access` line logs method, path, status, duration and caller and nothing else — so an
organic window cannot be recorded. The probe window belongs to the deployment (#95).

`record-corpus.sh --base URL --out FILE` supplies that window's missing input: it replays the
`golden/` request set against a live service — the **pinned old** one, per the manifest — and
writes the JSONL corpus `shadow.sh --corpus` consumes. The corpus is a live capture, so it is
never committed; only `shadow-report.json` is.

Neither runner treats an empty corpus as a pass: `cases=0` is exit 3.

`shadow.sh --self-test --corpus …` proves the comparator can fail: identical bodies compare
equal and a one-field mutation is unexplained. `stubs/synthetic-corpus.jsonl` is the fixture it
uses.

## The golden corpus — `capture-golden.sh`, `golden/`

`capture-golden.sh --live URL --out DIR` captures the 6-case read-only corpus in `golden/`: the
three health probes, the unknown-token `POST /license/introspect`, and the two unauthenticated
401s. Its case table is a hard allowlist — GET on those paths plus the one side-effect-free POST —
and it asserts each expected status and a JSON body, so a wrong oracle fails the capture instead
of becoming a "golden" nobody can explain.

Point it at the service process through a loopback port-forward, not at the public ingress host:
that host's istio ext-authz filter answers its own plain-text 401 before the application sees the
request (measured 2026-11-14), and capturing through it would record the mesh's literal as the
service contract. The application's own 401 is the JSON middleware envelope.

The corpus carries no production tenant, app key or token. Authenticated success cases need a
synthetic seed (a pinned old image with fixtures) and remain integration-test and #95 coverage.
The historical harness in this directory is kept as the absorption's evidence; it is not a gate.
