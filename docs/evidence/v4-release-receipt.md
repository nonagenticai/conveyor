# V4 release receipt — the deployed revision `a2c2b72`

Unit: conveyor#2094 (package C P2) · measured 2026-12-10T22:0xZ. The machine receipt is
[`v4-release-receipt.json`](v4-release-receipt.json); `scripts/release-receipt.py` is its
validator, and `python3 scripts/verify-claims.py --claim REL.1` is its gate.

## Deployed identity

| Field | Value |
|---|---|
| `CONVEYOR_GIT_SHA` (`conveyor`, `conveyor-worker`) | `a2c2b72af481a41b06967e6f69a7be176d568863` |
| Image | `ghcr.io/nonagenticai/conveyor:latest@sha256:e08ffda7124921e65fec6f8a9695c9424fad944cde21dff4a16d1d996087d2c2` |
| Build time | `2026-12-10T16:54:17Z` (pod env `CONVEYOR_BUILD_TIME`) |
| Pods | `conveyor` two pods running (read 1/2 ready at measure), `conveyor-worker` 1/1 ready |
| Public base | `https://conveyor.nonagentic.ai` |

## Probes (8) — six measured live, two owed

| Probe | Status | Observed |
|---|---|---|
| api-health | PASS | `GET /health` → 200 |
| ready | PASS | `GET /health/ready` → 200 |
| actions-list | PASS | `GET /api/actions` → 401 unauthenticated (route served) |
| web-root | PASS | `GET /` → 200 |
| worker | PASS | `deploy conveyor-worker` ready 1/1 |
| auth-realm | PASS | `GET https://auth.nonagentic.ai/realms/portal` → 200 |
| registry-count | **NEEDS-LIVE** | 27 in tree + served `actions.json`; deployed listing needs the bearer |
| evidence-ratchet | **NEEDS-LIVE** | read from this revision's own CI run, not the tree |

The two NEEDS-LIVE probes are the only gap between this receipt and a green `--claim REL.1`; the
validator refuses a receipt whose probe set is short or not all-PASS (REL.2), so this receipt stays
refused until the operator records them with the exact commands in the JSON's `source` fields.

## Rollback

Measured **2m45s (165s ≤ 15 min)** — the window from image-automation suspend to restored-and-ready,
`docs/evidence/2026-11-27-rollback-migration-boundary.md`. The REL.8 drill
(`scripts/ci/tests/rollback_drill.sh`) re-exercises it through conveyor's applier at a disposable
tenant and is NEEDS-LIVE.

## How to finish REL.1

```sh
# the deployed listing (27 registered, 0 unregistered):
curl -fsS https://conveyor.nonagentic.ai/api/actions -H "Authorization: Bearer $CONVEYOR_TOKEN" | grep -c '"documents.ingest"'
# the revision's own evidence-ratchet run:
gh run list -R nonagenticai/conveyor --commit a2c2b72af4 --workflow ci-public.yml
# then, with both recorded PASS, re-run the gate:
CONVEYOR_DEPLOYED_SHA=a2c2b72af481a41b06967e6f69a7be176d568863 python3 scripts/verify-claims.py --claim REL.1
```
