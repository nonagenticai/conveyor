# V4 release receipt — the deployed revision `fa3f6da2fb`

Measured 2026-12-15T04:27Z at `CONVEYOR_GIT_SHA` `fa3f6da2fb350f00c7049eccaa9f2069f14ff692`
(image `ghcr.io/nonagenticai/conveyor:latest@sha256:26d09414cf78…7c80700c`, build time
`2026-12-15T03:40:55Z`; `conveyor` 2/2 ready, `conveyor-worker` 1/1 ready).

The machine receipt is [`v4-release-receipt.json`](v4-release-receipt.json); `scripts/release-receipt.py`
validates it and `python3 scripts/verify-claims.py --claim REL.1` is its gate. The narrative receipt
is [`RELEASE-fa3f6da2fb350f00c7049eccaa9f2069f14ff692.md`](RELEASE-fa3f6da2fb350f00c7049eccaa9f2069f14ff692.md)
and the rollback drill is [`S14-rollback-2026-11-27.md`](S14-rollback-2026-11-27.md) (165 s).

All eight probes PASS (api-health, ready, actions-list, web-root, worker, auth-realm,
registry-count 925 actions with `documents.ingest`, evidence-ratchet ci-public run 49454829404).
The earlier 2026-12-10 receipt at `a2c2b72` is superseded.
