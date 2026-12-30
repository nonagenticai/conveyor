# T7 — injected pod-failure live-proof receipt

Issue #3136 P3 (`OPSP3.1`, `OPSP3.2`). `scripts/ops-live-proof.sh` runs the drill in the tenant
ops namespace (`nonagentic-ops`, disposable Deployment `ops-proof`): inject a crash-looping
Deployment, open an incident, triage it with a published runbook, request human approval for the
restart, mitigate under the approved gate, postmortem, resolve, read back and clean up the fixture.

`scripts/check-t7-ops-gate.py` content-verifies the committed receipt at
`docs/evidence/t7/live-proof.json` and refuses a missing, empty, unparseable or step-label-only
receipt. `scripts/ci/tests/t6_t7_t14_live_proofs.sh OPSP3.1` asserts the receipt's content.

## Receipt schema (`conveyor-t7-live-proof/v1`)

```json
{
  "schema": "conveyor-t7-live-proof/v1",
  "executed_at": "2026-12-21T00:00:00Z",
  "tenant": "nonagentic",
  "incident": {
    "card_id": "<incident card uuid>",
    "service": "ops-proof",
    "states": ["open", "triaged", "mitigated", "resolved"],
    "detected_at": "...",
    "triaged_at": "...",
    "mitigated_at": "...",
    "resolved_at": "...",
    "postmortem_asset_id": "<governed asset uuid>"
  },
  "triage": {"runbook_procedure_id": "<published procedure uuid>", "narrative": "..."},
  "approval": {
    "id": "<approval uuid>",
    "gate": "ops.mitigate",
    "requester": "<requesting actor id/name>",
    "decided_by": "<deciding approver id/name — distinct from requester>",
    "decided_by_kind": "human"
  },
  "mitigation": {
    "action": "ops.k8s_restart",
    "target": "incident/<card_id>/<namespace>/deployment/<deployment>/restart",
    "read_back": {"checks": [{"name": "restarted_at_annotation", "ok": true, "detail": "..."}]}
  },
  "postmortem": {"asset_id": "<governed asset uuid>", "linked": true},
  "cleanup": {
    "namespace": "nonagentic-ops",
    "deployment": "ops-proof",
    "deleted": true,
    "read_back": "deployment not found"
  }
}
```

## Live drill commands (serialised live window)

Prerequisites: operator transport (`CONVEYOR_SSH_KEY=<operator key>`,
`CONVEYOR_HOST=<user>@<operator-host>`), a board/list (`BOARD_ID`, `LIST_ID`) and a published
crash-loop runbook (`RUNBOOK_ID`, a PUBLISHED procedure id; publish one with
`procedures.create` + `procedures.publish` if none exists), state file under a unique temp path.

```bash
export TENANT=nonagentic NAMESPACE=nonagentic-ops DEPLOYMENT=ops-proof \
       STATE=/tmp/ops-live-proof-3136.state \
       CONVEYOR_SSH_KEY="<operator key>" CONVEYOR_HOST="<user>@<operator-host>" \
       BOARD_ID=<board> LIST_ID=<list> RUNBOOK_ID=<published runbook>
scripts/ops-live-proof.sh inject
scripts/ops-live-proof.sh open
scripts/ops-live-proof.sh triage
scripts/ops-live-proof.sh request        # prints DRY_RUN_APPROVAL_ID and APPROVAL_ID (service actor)
```

`request` poses two gates: the §6.5 dry-run gate for `ops.k8s_restart` on the fixture, and the
`ops.mitigate` gate for the incident. Decide both as the designated human approver
(`conveyor-gate-approval` skill): mint the `conveyor-approver` token from SOPS
`conveyor-secrets` keys `CONVEYOR_APPROVER_PASSWORD` and
`CONVEYOR_AGENT_APPROVER_CLIENT_SECRET` in a 0700 temp dir, never printing it. Omit
`delegation_ref` so `decided_by_kind` is `human`:

```bash
TOKEN=$(curl -sS -X POST https://auth.nonagentic.ai/realms/conveyor/protocol/openid-connect/token \
  -d grant_type=password -d client_id=conveyor-agent-approver -d username=conveyor-approver \
  --data-urlencode client_secret@/dev/shm/client.secret --data-urlencode password@/dev/shm/approver.pw \
  | python3 -c 'import json,sys; print(json.load(sys.stdin)["access_token"])')
for ID in <DRY_RUN_APPROVAL_ID> <APPROVAL_ID>; do
  curl -sS -X POST https://conveyor.nonagentic.ai/api/actions/approvals.decide/invocations \
    -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' \
    -d "{\"input\":{\"approval_id\":\"$ID\",\"decision\":\"approve\",\"note\":\"T7 injected pod-failure drill approval\"}}"
done
```

Then finish the lifecycle and read back (`mitigate` records the approved `ops.k8s_restart` dry run
before invoking `ops.mitigate` under its approval):

```bash
scripts/ops-live-proof.sh wait
scripts/ops-live-proof.sh mitigate
scripts/ops-live-proof.sh resolve
scripts/ops-live-proof.sh assert            # /tmp/ops-live-card.json carries the card meta
scripts/ops-live-proof.sh cleanup
```

Capture the incident card (`cards.get`), the triage runbook id, the approval (`approvals.get`: id,
requester, decisions — approver distinct from requester), the mitigation `read_back`, the linked
postmortem asset id and the cleanup read-back as `docs/evidence/t7/live-proof.json`, then run:

```bash
python3 -I scripts/check-t7-ops-gate.py --self-test
bash scripts/ci/tests/t6_t7_t14_live_proofs.sh OPSP3.1
```

## `ops.metrics` and the §10.4 operations names (`OPSP3.2`)

`ops.metrics` (`crates/actions/src/ops/metrics.rs`) is a registered internal read on `ops:read`
returning concrete counts from the tenant's incident card rows and `ops.*` approval rows. The
operations family is cut over to SPEC_V2 §10.4 names:

| old | new |
|---|---|
| `ops.pods`, `ops.deployments`, `ops.events`, `ops.logs`, `ops.flux_status` | `ops.k8s_pods`, `ops.k8s_deployments`, `ops.k8s_events`, `ops.k8s_logs`, `ops.k8s_flux_status` |
| `ops.restart`, `ops.scale`, `ops.rollback`, `ops.flag_flip` | `ops.k8s_restart`, `ops.k8s_scale`, `ops.k8s_rollback`, `ops.k8s_flag_flip` |
| `ops.ci_status` | `ops.git_ci_status` |

Generator commands for the lead at integration (the tracked `docs/design/data/actions.json`,
`crates/actions/tests/registry.rs`, `crates/actions/tests/parity_http_mcp.rs` and
`crates/api/src/lib.rs` were regenerated statically by
`python3 -I scripts/check-registry-invariants.py --root . --write`):

```bash
cargo run --locked -q -p conveyor-server --bin conveyor -- --print-openapi --write-lock
# or: bash scripts/ci/served-spec-lock.sh --binary <built-conveyor> --write
bash scripts/ci/served-spec-lock.sh --binary <built-conveyor> --check
```

The design-pack data and index regenerate through the publish path
(`docs/design/scripts/publish-data.sh --data-only` then the design-pack publisher dispatch,
`scripts/ci/install-design-pack-data.sh <bundle-ref>`).

## Reconciliation — 2026-12-23 (issue #3479)

The published 2026-12-14 closure review `01a275aa-ecc2-73d5-a9ec-9bda813bfe38` is reconciled
against the executed receipt above in
`docs/evidence/rework/T7/2026-12-23-reconcile/evidence.md`:

- the deploy-bound cluster live proof is **DISCHARGED** — `docs/evidence/t7/live-proof.json`
  (`executed_at` 2026-12-21T07:31:16.290027Z) records the incident lifecycle on card
  `01a2977e-6125-79c9-b37e-da7666832af2`, the human approval
  `01a2977e-95fa-7f6f-813d-4954a25aa967` (requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` ≠
  approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545`), the approved `ops.k8s_restart` read-back,
  the linked postmortem `01a29782-7f84-7e67-a3e5-5ad4c99139c0` and the cleaned-up fixture;
- the live pod-list read `the_live_read_returns_the_pod_list` (`crates/actions/tests/ops_read.rs:204`)
  is **RESIDUAL** — still `#[ignore]` behind its live-cluster env gate and no live
  `ops.k8s_pods` receipt is recorded; not claimed as executed.

### Pod-list read — 2026-12-30 (conveyor#4127)

The residual above is discharged on the deployed action: `docs/evidence/t7/pod-list-read.json`
records `ops.k8s_pods` returning the `conveyor` namespace's 4 pods through the operator CLI in
`deploy/conveyor-worker`. The same call in `deploy/conveyor` is refused with 503, because only the
worker pod mounts a service-account token. The Rust test itself stays `#[ignore]` and has not run.

`scripts/check-t7-ops-gate.py` now also requires `approval.decided_by_kind` to be `human` or
`rule` (rejecting a service/agent self-approval), the mitigation action to be one of the four
destructive write verbs, and the incident's `postmortem_asset_id` to match the linked postmortem.
