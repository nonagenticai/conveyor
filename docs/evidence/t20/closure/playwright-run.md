# T20 U5 web proof — executed Playwright run receipt (issue #3142, T20P1.1)

- Run id: `t20-web-3142-20261221T055359Z`
- Delivery head: `2aaaf2dd37a1053a04ed87af047cb2b6f2887920` (slice `slice/spec-v2-wave2/3142-t20`, base lane head `214200a300`; the
  Rust/web sources are identical to the lane head — the slice commits are docs/evidence/harness only)
- Command (from `apps/web`, under the machine-wide browser lease):
  `PLAYWRIGHT_CHANNEL=chromium BASE_URL=http://127.0.0.1:8938 DEV_AUTH_TOKEN=dev:alice E2E_PRESENCE_CLAIM=1 PLAYWRIGHT_JUNIT_OUTPUT_NAME=... npx playwright test e2e/org-chart.spec.ts e2e/organisation.spec.ts e2e/positions.spec.ts e2e/raci.spec.ts --reporter=list,junit`
- Browser lease: `browser-lease.py run --owner t20-t20-web-3142-20261221T055359Z` (acquired and released)
- App under test: the binary built at this head (`cargo-guard.py build --locked -p conveyor-server`,
  Leptos bundle `cargo-guard.py leptos build --release --frontend-only --cargo-locked`) against a
  fresh Postgres 19 database (`127.0.0.1:55482/conveyor_e2e`, `migrate --dev-seed`, test tenant,
  `--process-catalogue --tenant dev-a`, `--seed --tenant kata`) and Redis (`127.0.0.1:56402`),
  `serve` on `127.0.0.1:8938`.
- Result: exit `0`; **22 of 22 passed**, 0 failed, 0 skipped. Raw log: `playwright-run.log`;
  JUnit: `playwright-junit.xml`; structured receipt: `playwright-run.json`.

## Per-test results

| # | Test | Title | Result | Duration |
|---|---|---|---|---|
| 1 | `e2e/org-chart.spec.ts:21` | the chart renders the graph and a node is a URL | passed | 2.8s |
| 2 | `e2e/org-chart.spec.ts:57` | a scope with no seat says what would create one | passed | 1.1s |
| 3 | `e2e/org-chart.spec.ts:63` | a malformed scope is the server's 422 naming scope_id | passed | 1.1s |
| 4 | `e2e/org-chart.spec.ts:69` | a failed chart read is the problem panel with the server's text | passed | 1.1s |
| 5 | `e2e/org-chart.spec.ts:87` | a principal without positions.chart is the gate, not an empty chart | passed | 986ms |
| 6 | `e2e/organisation.spec.ts:87` | [four-state][empty] an empty tenant says so, never a fixture | passed | 985ms |
| 7 | `e2e/organisation.spec.ts:95` | [four-state][error] a failed organisation read is the error panel, with a retry | passed | 1.1s |
| 8 | `e2e/organisation.spec.ts:106` | @verify=UI.1 [four-state][happy] the organisation renders the tenant's positions | passed | 2.0s |
| 9 | `e2e/organisation.spec.ts:123` | @verify=D1.department.1 the organisation writes through its actions | passed | 2.2s |
| 10 | `e2e/organisation.spec.ts:155` | the organisation group's other destinations render | passed | 2.3s |
| 11 | `e2e/organisation.spec.ts:169` | [four-state][refusal] a self-approval is refused | passed | 2.9s |
| 12 | `e2e/organisation.spec.ts:216` | @verify=D4.2 a structured request renders and its answer is recorded | passed | 1.7s |
| 13 | `e2e/organisation.spec.ts:284` | the request list follows next_cursor | passed | 1.9s |
| 14 | `e2e/organisation.spec.ts:337` | @verify=ORG1.1 the authority matrix renders from tenant rows and an absent read names its gate | passed | 2.5s |
| 15 | `e2e/positions.spec.ts:27` | a seat shows its chain, its delegations and the resolution per class | passed | 1.3s |
| 16 | `e2e/positions.spec.ts:76` | a vacant seat says vacant | passed | 1.1s |
| 17 | `e2e/positions.spec.ts:89` | an unknown seat id is a not-found state | passed | 1.7s |
| 18 | `e2e/positions.spec.ts:95` | @verify=D4.3 a seat's queue and working set render its live card | passed | 1.7s |
| 19 | `e2e/raci.spec.ts:30` | the matrix renders assignments and a second A is the server's refusal | passed | 733ms |
| 20 | `e2e/raci.spec.ts:69` | a revoke clears the row after the refetch | passed | 1.2s |
| 21 | `e2e/raci.spec.ts:97` | an empty tenant says so, never a fixture | passed | 941ms |
| 22 | `e2e/raci.spec.ts:104` | a failed matrix read is the error panel, with a retry | passed | 1.3s |

## Scope note

The four `apps/web` U5 specs are the P1.1 web proof and all 22 tests passed. The `apps/walk`
Organisation routes (`/organisation/chart`, `/organisation/raci`, `/organisation/positions/:id`)
and the view-preset assertion are not in these four specs; they are the separate open follow-up
#3191 and are recorded as an exact NOT-RUN with that reason in `docs/plans/T20/closure-review.md`
and `docs/plans/T20/evidence.md`.
