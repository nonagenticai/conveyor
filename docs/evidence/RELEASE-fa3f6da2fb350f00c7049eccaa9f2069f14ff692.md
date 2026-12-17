# V4 release receipt — deployed revision `fa3f6da2fb`

Measured 2026-12-15T04:27Z. Machine receipt: `docs/evidence/v4-release-receipt.json`
(validated by `python3 scripts/release-receipt.py check --receipt docs/evidence/v4-release-receipt.json --deployed fa3f6da2fb350f00c7049eccaa9f2069f14ff692`).

## Deployed identity

| Field | Value |
|---|---|
| `CONVEYOR_GIT_SHA` | `fa3f6da2fb350f00c7049eccaa9f2069f14ff692` |
| Image | `ghcr.io/nonagenticai/conveyor:latest@sha256:26d09414cf78…7c80700c` |
| Build time | `2026-12-15T03:40:55Z` |
| Pods | conveyor 2/2 ready, conveyor-worker 1/1 ready, conveyor-record-worker 1/1 ready |

## Probes (8/8 PASS)

| Probe | Status | Observed |
|---|---|---|
| api-health | PASS | `/health` 200 |
| ready | PASS | `/health/ready` 200 |
| actions-list | PASS | `/api/actions` 200 with the machine bearer (925 actions); 401 unauthenticated |
| web-root | PASS | `/` 200 |
| worker | PASS | `deploy conveyor-worker` 1/1 ready |
| auth-realm | PASS | `auth.nonagentic.ai/realms/portal` 200 |
| registry-count | PASS | 925 actions, `documents.ingest` present |
| evidence-ratchet | PASS | ci-public run 49454829404, policy job/step success at `fa3f6da2fb35` |

## Native acceptance

`python3 -I scripts/acceptance.py --sha fa3f6da2fb350f00c7049eccaa9f2069f14ff692 --base-url https://conveyor.nonagentic.ai --skip-commands` →
`PASS — contexts, probes all proved` (9/9 required contexts, 7/7 probes). The manifest was corrected
for the live branch protection (`checks-fast` added; retired `lint`/`dco` dropped).

## Rollback

Measured 165 s (2 m 45 s) from image-automation suspend to restored-and-ready in the
2026-11-27 live drill (`docs/evidence/S14-rollback-2026-11-27.md`), inside the 15-minute ceiling.
