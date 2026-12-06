# Scientific cutover — 2026-11-16, completed 2026-11-18

Part of #212. `apps/scientific` — absorbed in #105, merged and never deployed — is now the live
`scientific-processor` service. The publish row landed in #217; this document records the
deployment half, the tenant gate the service needed before it could serve, and the live checks.

## Digests deployed

| Binary | Image | Digest | Source |
|---|---|---|---|
| `conveyor-scientific` | `ghcr.io/nonagenticai/conveyor-scientific` | `sha256:d6d58c20c9aa947edbec40fa2b51eb90e3d03257597d8d3aee93d59f1bc9e6b3` | the merge-queue commit `cb0ca62` of conveyor PR #318 |

An earlier image (`sha256:7c541031…`, from `94edb9b`) existed only as the swap's first pin; it
predates the gate and is superseded. The package is public on ghcr (anonymous pull).

## Sequence

| Step | Change | Evidence |
|---|---|---|
| P1.1–P1.2 | Publish row `package: conveyor-scientific` / `bin: conveyor-scientific` / `image: conveyor-scientific`, never the legacy `scientific-processor` package that Flux tracks | conveyor PR #217 |
| P2 (swap) | Python image and the `alembic` init container removed; the Rust image digest-pinned; still 0 replicas because the port trusted a bare `X-Tenant-Id` and the namespace admits the whole pod CIDR to 8808 | deployment repo #5320 |
| P2 (gate) | The reference's tenant gate ported at its **enforce** semantics and shipped in the image | conveyor PR #318; #299 |
| P2 (activation) | Image `d6d58c20…` pinned; replicas 0 → 1 | deployment repo #5326 (`dfa4d6db`) |
| P2 (port) | `BIND_ADDR: 0.0.0.0:8808` pinned: the service image's generic ENV default is 8080 while every probe targets 8808 | deployment repo #5327 (`43770cd2`) |
| P2 (backend) | The retired embedding backend (modality-gateway, 0/0; folded into mlx-api by D57) removed from the env; the verification routes answer the reference's degraded 200 | deployment repo #5328 (`6ede450d`) |

Final: `scientific-processor` 1/1 Ready, 0 restarts; `/health` 200 and `/health/ready`
`{"ready":true,"reason":null}`.

## The tenant gate (conveyor#299)

The reference resolved the caller through licence introspection, the `Authorization` licence
carrier (enforce mode) with an on-behalf allowlist, and refused a plain header in enforce. The
reference shipped in **observe**; this port starts at the closure target, which its zero-caller
measurement allowed (a cluster-wide sweep for the service's name, its URL variable and its port
matched only its own Deployment). The port also carries no introspection cache. Both deviations
are recorded in `apps/scientific/src/auth.rs`.

Live probes (one-shot client pod in the namespace; the licence is the Deployment's own, read from
its Secret and never printed):

| Probe | Answer |
|---|---|
| no credential | `401 AUTHENTICATION_REQUIRED` — "Missing tenant context: name a tenant in X-Tenant-Id or present a license token" |
| plain `X-Tenant-Id` | `401 AUTHENTICATION_REQUIRED` — the enforce message naming `AUTH_TOKENLESS_IDENTITY_MODE=enforce` |
| `X-Tenant-Id: Bearer <licence>` | **200** — the licence's tenant, served |
| `Authorization: Bearer <licence>` | **200** — the second carrier, served |
| a foreign tenant with an unvouched licence | `403 TENANT_ASSERTION_NOT_PERMITTED` |
| credential-less introspection outage on the Authorization carrier | `503 LICENSE_INTROSPECTION_UNAVAILABLE` + `Retry-After` (pinned by the suite, not forced live) |

## P2.3 — one stats call, recorded

Request (the capture's own fixture):

```json
{"values":[1.0,2.0,3.0,4.0,5.0],"confidence_level":0.95,"method":"normal"}
```

Response, live (`POST /api/stats/confidence-interval`, licensed):

```json
{"mean":3.0,"ci_lower":1.036757,"ci_upper":4.963243,"confidence_level":0.95,"method":"normal","computation_time_ms":0.0}
```

The interval is the captured golden's (`ci_lower` `1.036757`, `ci_upper` `4.963243`); only
`computation_time_ms` differs, which the capture's tolerances already declare volatile.

## P3 — retired and archived

- **P3.1** No Deployment in the namespace runs the Python image: the container image is
  `ghcr.io/nonagenticai/conveyor-scientific@sha256:d6d58c20…` and `initContainers` is empty (the
  `alembic upgrade head` container went with the Python image). The deployment later advanced to
  `sha256:54f33fad…` at the evidence-review cutover (2026-11-18); the re-probe below asserts the
  pin contract — an index digest of `conveyor-scientific` — rather than the 11-16 literal.
- **P3.2** `nonagenticai/scientific-processor` is **archived** (`isArchived: true`, 2026-11-17).
  The alert gate is recorded as **unmeasurable rather than zero**: Advanced Security (code
  scanning) is not enabled on that repository (`403`) and Dependabot is disabled — the same
  vacuity the research retirement documented, so "no High alerts" means "not scanned". On
  2026-11-18 the owner's rename-transfer-republish procedure superseded that in-place archive:
  the reference history moved to the private `nonagenticai-archive/scientific-processor-archive`
  (untouched since 2026-11-04) and a clean public tree was republished under the original name,
  so `isArchived` on that name now reads `false` by design — recorded in the re-probe below.

## P1–P4 Verify record — re-probed 2026-12-06

Re-delivered by #1656 P3; every HTTP probe ran through
`kubectl port-forward deploy/scientific-processor 18908:8808` on the operator's kubectl host, and the licence
is the Deployment's own (read from its Secret, never printed). Read-only: no cutover repeated.

| Verify | Command | Output |
|---|---|---|
| `P1.1` | `python3 -I scripts/ci/service-images-affected.py --describe conveyor-scientific` | `{"bin": "conveyor-scientific", "image": "conveyor-scientific", "package": "conveyor-scientific", "smoke": "--check-lock"}` — the single declaration; the legacy Flux-tracked `scientific-processor` package is never named |
| `P1.2` | `bash scripts/ci/tests/scientific_cutover.sh` (declaration + workflow wiring) | `ok scientific-row`, `ok scientific-smoke`: the publish job runs `docker run --rm "$IMG" "$SMOKE"` with the declared `--check-lock` smoke; publication is the post-merge main push of #217, not re-triggered |
| `P2.1` | `kubectl -n scientific-processor get deploy scientific-processor -o jsonpath='{.spec.template.spec.containers[0].image}'` and the env/secret refs | `ghcr.io/nonagenticai/conveyor-scientific@sha256:54f33fad7fd4ad40b744224a5e28b3a5679e71b33fcd1765bde97cd2fa640483`; `envFrom.secretRef.name: scientific-processor-secrets`; `SCIENTIFIC_PROCESSOR_DOWNSTREAM_LICENSE_TOKEN` from `scientific-processor-secrets/DOWNSTREAM_LICENSE_TOKEN` |
| `P2.2` | `kubectl -n scientific-processor get pods` and `GET /health` | `scientific-processor-bf79668f9-zncfl` ready `true`, restartCount `0`; `/health` → `200 {"status":"healthy","timestamp":"2026-12-06T06:10:38.887031925+00:00","services":{"inference_router":{"code":200,"status":"healthy"},"lean4_prover":{"code":200,"status":"healthy"}}}` |
| `P2.3` | `POST /api/stats/confidence-interval` with `{"values":[1.0,2.0,3.0,4.0,5.0],"confidence_level":0.95,"method":"normal"}` (licensed) | `200 {"mean":3.0,"ci_lower":1.036757,"ci_upper":4.963243,"confidence_level":0.95,"method":"normal","computation_time_ms":0.01}` — the captured golden; only the volatile `computation_time_ms` differs |
| `P3.1` | `kubectl -n scientific-processor get deploy -o jsonpath='{range .items[*]}{.metadata.name}{" "}{.spec.template.spec.containers[0].image}{"\n"}{end}'` | `scientific-processor ghcr.io/nonagenticai/conveyor-scientific@sha256:54f33fad…640483` — one Deployment, no Python image |
| `P3.2` | `gh api repos/nonagenticai-archive/scientific-processor-archive` and `gh repo view nonagenticai/scientific-processor --json isArchived` | reference history: `private: true`, `archived: false`, `pushed_at: 2026-11-04T06:00:52Z` (untouched since before the transfer); original name: clean public republish created `2026-11-18T09:15:54Z`, `isArchived: false` — the rename-transfer-republish procedure; alert gate still **unmeasurable** (`security_and_analysis: null`, Advanced Security absent) |
| `P4.1` | `bash scripts/ci/no-private-refs.sh` and `bash scripts/ci/design-pack.sh --list --data \| grep scientific` | `OK: no private infrastructure references in 16302 tracked files (45 allowlisted)`; `bash scripts/ci/tests/scientific_cutover.sh` (wired as `# #1656 P3 (#212)`) |

## Unchanged by this cutover

The surviving 18 operations and their captured contract; the drops asserted by name (`topology`,
sandbox, `explain`) in `apps/scientific/src/contract.rs`; the existing ConfigMap/Secret names
(`SCIENTIFIC_PROCESSOR_*`, so the configuration is reused); the namespace, Service, RBAC and
NetworkPolicy; and the rule that the service has no database — nothing surviving writes a row.
