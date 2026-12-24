# T6 — production deploy, live-verify and rollback receipt

Issue #3136 P2 (`OPSP2.1`, `OPSP2.2`). The production path is two registered actions in
`crates/actions/src/development.rs` plus the exercised rollback:

| action | what it does |
|---|---|
| `development_projects.deploy` | requires the approved deploy gate and the tested rollback plan; patches the Deployment container image to the requested digest/image through the cluster API, reads the image back, and records the `deploy` step with `digest`, `migration_generation`, `namespace`, `deployment`, `container`, `image`, `previous_image` and `read_back` |
| `development_projects.live_verify` | probes the recorded `/health` URL itself; refuses anything but HTTP 200 serving the deployed digest; records the `live_verify` step (`health_status`, `serving_digest`, `check_url`, `acceptance_command`, `acceptance_exit`, `observed_at`) |
| `development_projects.rollback` | drives `ops.k8s_rollback` to restore the previous ReplicaSet template, then probes the recorded `check_url` for HTTP 200 serving the restored digest and records `deployed_digest`, `restored_digest`, `migration_generation`, `health_status`, `serving_digest`, `health_observed` and `ops_rollback` checks on the `rollback_exercise` step |

The acceptance tests are
`crates/actions/tests/development_project.rs::a_production_deploy_and_live_verify_record_the_digest_and_migration_generation`
(`OPSP2.1`) and `::a_production_rollback_restores_the_prior_digest_and_observes_200` (`OPSP2.2`);
they use a protocol-level Kubernetes API fixture and a real HTTP `/health` probe, and call
neither `GitHubStub` nor `ops_rollback_stub`.

`development_projects.rollback` waits (bounded, polling `/health`) for the restored ReplicaSet to
serve the prior digest: the cluster patch is asynchronous, so an immediate single probe observes
the rolled-back pod or a dropped tunnel rather than the restored release. OPSP2.2 may be
exercised on its own disposable workload, so the receipt's `rollback.deployed_digest` is required
to be a real digest distinct from `rollback.restored_digest` and not necessarily equal to the
OPSP2.1 `deploy.digest`.

## Committed receipt — `docs/evidence/t6/production-deploy-rollback.json`

`scripts/check-t6-dev-gate.py` content-verifies this receipt and
`scripts/ci/tests/t6_t7_t14_live_proofs.sh OPSP2.1|OPSP2.2` asserts it. Schema
(`conveyor-t6-production-receipt/v1`):

```json
{
  "schema": "conveyor-t6-production-receipt/v1",
  "executed_at": "2026-12-21T00:00:00Z",
  "deploy": {
    "digest": "sha256:<deployed digest>",
    "migration_generation": 122,
    "namespace": "<namespace>",
    "deployment": "<deployment>",
    "image": "ghcr.io/...@sha256:<digest>",
    "read_back": {"image": "ghcr.io/...@sha256:<digest>", "checked_at": "..."}
  },
  "live_verify": {
    "health_status": 200,
    "serving_digest": "sha256:<deployed digest>",
    "check_url": "https://<service>/health",
    "observed_at": "..."
  },
  "rollback": {
    "deployed_digest": "sha256:<deployed digest>",
    "restored_digest": "sha256:<prior digest>",
    "migration_generation": 122,
    "health_status": 200,
    "serving_digest": "sha256:<prior digest>",
    "read_back": {"step": "rollback_exercise", "ops_rollback": {"target": "...", "checks": [{"name": "pod_template_restored", "ok": true}]}}
  }
}
```

## Live drill commands (serialised live window — safe disposable workload only)

Target: a disposable Deployment `t6-drill` in namespace `nonagentic-ops` (never a production
service), with two revisions: the current revision at digest `D` and a prior ReplicaSet at digest
`P`. Its `/health` returns `{"status":"ok","digest":"<CONVEYOR_DEPLOYED_DIGEST>"}`. The actions run
through the operator path on the **worker** pod (`deploy/conveyor-worker`, which carries the
cluster service-account token; the serve container does not).

1. Create/charter the drill development project through the operator path:
   ```bash
   printf '%s' '{"input":{"title":"T6 production drill #3136","repo":"nonagenticai/conveyor",
     "lane":"issue/3136-t6-production-drill","issue_ref":"nonagenticai/conveyor#3136",
     "implementer_id":"<implementer user uuid>","acceptance_command":"bash scripts/ci/tests/t6_t7_t14_live_proofs.sh OPSP2.1"}}' \
     | ssh -i "$CONVEYOR_SSH_KEY" -o ConnectTimeout=10 "$CONVEYOR_HOST" \
       'sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n conveyor exec -i deploy/conveyor-worker -c conveyor -- \
        conveyor admin action invoke --tenant nonagentic --name development_projects.charter --input /dev/stdin'
   ```
   Record `branch`, `pull_request`, `ci`, `merge` and the tested `rollback_plan`
   (`prior_digest: P`, `tested: true`, `backward_compatible: true`, evidence) with
   `development_projects.record_step`.
2. Open the deploy gate (and the review/merge gates by a distinct principal):
   ```bash
   # implementer opens:
   ... --name development_projects.deploy_gate --input '{"development_project_id":"<id>"}'
   # conveyor-approver decides over HTTP with a minted user token (conveyor-gate-approval skill):
   curl -sS -X POST https://conveyor.nonagentic.ai/api/actions/approvals.decide/invocations \
     -H "Authorization: Bearer $APPROVER_TOKEN" -H 'content-type: application/json' \
     -d '{"input":{"approval_id":"<approval_id>","decision":"approve","note":"T6 production drill approval"}}'
   ```
3. Roll out and verify live (the `/health` URL is the disposable workload's):
   ```bash
   ... --name development_projects.deploy --input \
     '{"development_project_id":"<id>","namespace":"nonagentic-ops","deployment":"t6-drill",
       "digest":"sha256:<D>","image":"ghcr.io/...@sha256:<D>","container":"serve","migration_generation":122}'
   ... --name development_projects.live_verify --input \
     '{"development_project_id":"<id>","check_url":"http://<t6-drill-service>/health"}'
   ```
4. Rollback exercise (`OPSP2.2`): deploy a disposable revision whose `/health` answers 503 (or
   record the observed failed `live_verify` with `development_projects.record_step`,
   `health_status: 503`, `acceptance_exit: 1`), then:
   ```bash
   ... --name development_projects.rollback --input \
     '{"development_project_id":"<id>","deployed_digest":"sha256:<D>","restored_digest":"sha256:<P>",
       "migration_generation":122,"health_status":200,"evidence":["T6 production rollback drill"]}'
   ... --name development_projects.get --input '{"development_project_id":"<id>"}'
   ```
5. Write the read-back into `docs/evidence/t6/production-deploy-rollback.json` with the deploy,
   live-verify and rollback evidence from `development_projects.get`, then run:
   ```bash
   python3 -I scripts/check-t6-dev-gate.py --self-test
   bash scripts/ci/tests/t6_t7_t14_live_proofs.sh OPSP2.1
   bash scripts/ci/tests/t6_t7_t14_live_proofs.sh OPSP2.2
   ```

## Reconciliation — 2026-12-23 (issue #3479)

The published 2026-12-14 closure review `01a27598-ca20-7331-a9f5-4a1695756b7d` is reconciled
against the executed receipt above in
`docs/evidence/rework/T6/2026-12-23-reconcile/evidence.md`:

- the applier gap (live rollback only through the deployment repository and GitOps) is
  **DISCHARGED** — the receipt executed on 2026-12-21 drives `development_projects.deploy`,
  `.live_verify` and `.rollback` (`deploy_project_id` `01a29775-d004-7f44-8a34-453cb6ffa2e9`,
  `rollback_project_id` `01a29778-10ab-7098-8241-dc05a31188f2`, `migration_generation` 233,
  deploy `sha256:c86e7e5d…`, rollback `sha256:1feb2679…` → `sha256:f63574ef…` with health 200
  and `pod_template_restored` ok);
- the destructive/non-additive migration rollback boundary is **RESIDUAL** — the refusal test
  exists (`an_application_rollback_across_a_non_additive_migration_is_refused`) but no live
  exercise is recorded; the receipt covers one migration boundary;
- the tranche-11 authorisation is **DISCHARGED** — authorised 2026-11-30 and recorded in the
  published tranche review `01a27599-10a0-76c0-8ad3-d3420e38ab0e`.

The 2026-12-21 receipt's `failed_live_verify` records `acceptance_exit` 1 truthfully (the `bad`
image variant answered HTTP 200 and its `/bad` trigger file was absent; no 503 is invented).
`scripts/check-t6-dev-gate.py` now also requires the rollback read-back to name the
`rollback_exercise` step and an `ops_rollback` target with a passing check.
