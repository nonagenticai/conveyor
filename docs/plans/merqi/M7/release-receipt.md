---
document: merqi/M7/release-receipt
version: 1
status: draft
project: M7
category: acceptance
owner: release-manager
reviewer: SRO
review_date: 2027-01-15
---

# M7 acceptance — a retired service has a release receipt and a live probe (M7.3)

Status: **draft — prepared receipt template and probe plan.** This document is the local verify
target for M7.3 (`acceptance/programme/M7.toml`). Its presence satisfies the M7.3 presence check
only. **No service has been retired by M7, no receipt is filled, and no live probe is claimed**;
every live clause is live-pending. The release receipt proves the deployed state; it does not
sign go-live — the owner/SRO accepts (separation of duties; no owner or approval row is written
here).

## Scenario (M7.3)

From `docs/plans/merqi/M0/briefs/M7-cutover-decommission.md`:

> **M7.3 — a retired service has a release receipt and a live probe.** Given a service approved
> for retirement, when it is stopped, then the live probe exercises the conveyor replacement, and
> the release receipt names the deployed revision.

## Rule grounded in the repository

- **A merge or green CI is not a deployment.** `.claude/skills/release-manager/SKILL.md` sets
  the procedure: identify the merged PR and merge commit; record the release SHA, toolchain
  revision, image digest and the GitOps/Flux pin; resolve the deployed identity (running image
  id and `CONVEYOR_GIT_SHA`/`/health`); run the V4 checks at that revision; probe `/health` and
  `/health/ready` plus the declared acceptance flow; test rollback; write one receipt; state
  "shipped" only when the deployed identity matches and the checks, probe and rollback pass.
- **Receipt fields and evidence convention.** `docs/evidence/2026-11-10-plan-audit.md` §V4
  defines the one-revision receipt; the field convention is repo, PR, commit, image digest,
  deployed revision, environment, executed test counts, probe transcripts, rollback result,
  actor and date. Existing worked receipts are `docs/evidence/v4-release-receipt.md`,
  `docs/evidence/RELEASE-fa3f6da2fb350f00c7049eccaa9f2069f14ff692.md` and
  `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md`; `scripts/ops-live-proof.sh` is the
  live-proof helper. The receipt path convention is a file under `docs/evidence/` named
  RELEASE-<sha>.md (uppercase per release-manager).
- **M7-specific addition.** After a service proposed for retirement is stopped, the live probe
  must exercise the **conveyor replacement** (the action/procedure mapped in
  `docs/plans/merqi/M7/retirement-parity.md`), and the receipt must name the **deployed
  revision** of conveyor. The historical `docs/evidence/2026-11-16-w2v-retirement.md` records
  dead-deployment removal and host status codes; it is not a replacement live probe.
- **The retirement is blocked until parity and owner go.** `docs/plans/merqi/M1/drop-register.md`
  is unsigned (every signature `pending`), M7 is draft and depends on M3/M4/M5A–M5C; video/render
  waits on M5V parity (D10, CR-M5T-004). No receipt can be filled until the owner approves the
  retirement.

## Prepared receipt template (unfilled)

| Field | Value |
|---|---|
| Repository / PR / merge commit SHA | pending — fill at retirement |
| Image digest and release identity | pending — fill from CI-built image and GitOps pin |
| Deployed revision (`CONVEYOR_GIT_SHA`, pod imageID) | pending — resolve from the deployed pod |
| Environment | pending — name the deployed environment |
| Retired service and parity record | pending — link the M7.1 parity evidence |
| Conveyor replacement live probe (command, output, timestamp) | pending — exercise the replacement action/procedure |
| Retired-service stopped check | pending — confirm the service is stopped |
| V4 checks executed test counts at that revision | pending — record from the run at the deployed revision |
| Rollback result | pending — record the exercised rollback |
| Actor and date | pending — release-manager actor, timestamp |
| Verdict | pending — shipped only on matching identity, passing checks, probe and rollback |

## Sources

- `docs/plans/merqi/M0/briefs/M7-cutover-decommission.md`
- `docs/plans/merqi/M7/retirement-parity.md`
- `docs/plans/merqi/M1/drop-register.md`
- `docs/plans/merqi/M0/decisions/D10-m5t-content-tool-estate.md`
- `.claude/skills/release-manager/SKILL.md`
- `docs/evidence/2026-11-10-plan-audit.md`
- `docs/evidence/v4-release-receipt.md`
- `docs/evidence/RELEASE-fa3f6da2fb350f00c7049eccaa9f2069f14ff692.md`
- `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md`
- `docs/evidence/2026-11-16-w2v-retirement.md`
- `scripts/ops-live-proof.sh`

## Evidence status

The release-manager procedure, V4 receipt definition, worked receipts, live-proof helper and
the retirement-parity plan exist in the repository at this revision. No receipt was written for
a retired service, no deployed revision was resolved for M7, no live probe was run and no
rollback was exercised.

## Live clauses

| Clause | State |
|---|---|
| A service approved for retirement is stopped and its conveyor replacement is exercised by a live probe | live-pending |
| A release receipt names the deployed revision, image digest, probe transcript and rollback result for the retirement | live-pending |
| The receipt's verdict is issued only after the deployed identity matches and the probe and rollback pass | live-pending |
| The owner signs the retirement go and the receipt is read back in the live record | live-pending |
