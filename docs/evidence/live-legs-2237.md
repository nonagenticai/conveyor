# Live legs — issue #2237 (NEEDS-LIVE)

**Status: NEEDS-LIVE — none of these legs is delivered.** This file is the register only: each
row names the exact command and the blocker that keeps it from running at this baseline. A leg is
delivered when its command has run and its receipt is committed; nothing here claims a run, an
exit 0, a live reading or an approval.

## The legs

| Leg | Exact command | Blocker |
|---|---|---|
| S18 seed publish reconciliation | `bash scripts/ci/tests/seed_status_drift.sh` (live pass) | blocked by deployment gate #18 |
| Duplicate assessment group retirement | `bash scripts/ops-live-proof.sh --claim duplicate-group` — group `01a1f2ca-fdf6-7698-b685-e1e94dd454be` | blocked by #18 and deployment; the `architecture.assessments_remove` code path is present (#3154) but the `--claim` mode is not supported offline and no live removal ran |
| S14 native / health / auth / andon / coexistence | (a) `python3 -I scripts/acceptance.py --sha a2c2b72af481a41b06967e6f69a7be176d568863 --branch main --skip-commands` — (b) `curl -s -o /dev/null -w '%{http_code}' https://conveyor.nonagentic.ai{/health,/health/ready,/mcp,/api/me,/api/issues,/design,/design/data/coverage.json}` — (c) `bash scripts/ops-live-proof.sh inject` then `open`, `triage`, `request`, `wait`, `mitigate`, `resolve`, `assert`, `cleanup`, around the human approval — (d) the coexistence run recorded in S14's plan under distinct tenant identities | blocked: the deployed image predates `ca155fada` |
| S21 licence legs | `P2-licence-gated.md` commands (the model leg and the router-plus-laya leg, each run with a sealed token in the environment) | blocked: sealed `inference.token` / `laya.token` absent |
| T12 P7 half / budget binding / benefit delta | the `P4-runtime-rollback.md` commands (T12 P7's recorded live invocation; the budget binding read-back; the benefit measurement against the live tenant) | blocked: live record + deployment; #2244 records the live readings |
| T7a cluster proof | operator CLI | blocked: the deployed image predates `ca155fada` |
| P0 acceptance record regeneration | `python3 scripts/verify-project.py --project P0 --snapshot docs/design/data` (with the live record reachable from the P0 checks) | blocked: the P0 acceptance checks read the live record (`programme-record.py --check`), so the record cannot be regenerated at this baseline; deployment gate #18 |
| S07 artefact-standard re-run | `bash scripts/ci/tests/s07_artefact_standard.sh` (to create) | follows the S07 pack publish |

## Reading

- **NEEDS-LIVE, not delivered.** Each blocker is a deployment gate (`#18`), a missing sealed
  licence token, or a live record/tenant this baseline does not carry.
- The S18 row's publish reconciliation and the duplicate-group claim both wait on deployment gate
  `#18`. The `--claim` mode for `ops-live-proof.sh` lands with the B lane (RESB), so the duplicate
  group `01a1f2ca-fdf6-7698-b685-e1e94dd454be` cannot be retired until then.
- `ca155fada` is not an ancestor of the deployed revision, so the S14 probes that read the running
  build and the T7a cluster proof are both blocked until a deploy carries it.
