# T9 live receipts (issue #2089)

One canonical receipt per live claim. Earlier attempts are kept as an audit trail; this index
says which file proves what.

| Claim | Canonical receipt | State |
|---|---|---|
| ART.13 — one live ADM phase advance | `phase-advance-20261211T114712Z.json` | **PASS.** Live re-read 2026-12-11: proof project `01a261bc-c5c6-7f96-a596-26dae0a56d1c` is `archived` v3; the recorded trace carries three Preliminary artefacts approved, advanced `preliminary → a`, closed under approved gate `01a261c1-3615-…`. |
| ART.14 — PF-1 onto the published principles page | `pf1-20261211T114712Z.json` | **PASS.** Live re-read 2026-12-11: PF-1 `01a2024a-b65e-…` superseded by `01a2618d-3b2b-…` (approved); `document_id` = the active, publishable principles page `01a1e9cf-f6c3-…`; the board approval recorded under gate `01a26183-157d-…`. |
| ART.16 — the duplicate maturity group removed | `duplicate-group-20261210T194219Z.json` (measured state) | **Deployment-gated.** The group `01a1f2ca-fdf6-7698-b685-e1e94dd454be` has an identical twin `01a1f2c2-3e8c-730f-906d-cd2baf65722a` (measured). `architecture.assessments_remove` ships in PR #2187; after the image deploys run `bash scripts/ops-live-proof.sh --claim duplicate-group` (request the gate, decide as `conveyor-approver`, rerun with the id). Carried by #2094. |
| ART.17 — the architecture reads and the snapshot section | `architecture-reads-20261210T194140Z.json` | **PASS.** `profile_get`, `skills_list`, `maturity_list` answered; 13 architecture sections present in the live snapshot. |

## Superseded attempts (audit trail, not proofs)

- `phase-advance-20261210T200301Z.json`, `phase-advance-20261210T200907Z.json` — the first
  selection path found no live project with `kind=phase` nodes and recorded the engine's refusal;
  superseded by the create-and-prove chain above. The command now reproduces that chain
  (`OPS_CLAIM_CREATE_PROJECT=1`).
- `pf1-20261210T195138Z.json` … `pf1-20261210T200240Z.json` — intermediate runs refused at
  `approvals.get`/`gate_state` (the deployed CLI has no `approvals.get`, and the input pipe was
  missing); the fixes are in `scripts/ops-live-proof.sh`.
