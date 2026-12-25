---
document: evidence/governance-baseline/soi-gate-live-proof-prepared
version: 1
status: pending
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_project: T9
rationale: prepared live-proof record for the Phase-G statement_of_intent gate and the contract-to-contract trace link (conveyor#3153 P2); status pending — no live invocation or receipt is claimed by this evidence.
---

# Statement-of-Intent Phase-G gate — prepared live evidence (pending)

**Status: pending — live-pending, no live receipt is claimed.** This file prepares the live
proof for the Phase-G Statement-of-Intent gate and the contract-chain trace edge added by
conveyor#3153 Part P2. It records the implemented rule, the route to exercise it and the
read-back; no live invocation ran and no live gate/link receipt exists.

| Field | Value |
|---|---|
| Gate | `assert_phase_g_tx` (`crates/store/src/architecture.rs`): live `delivery_contract`, its Phase-G compliance review (waiver when `non_conformant` or `irrelevant`), and a live `statement_of_intent` for the project |
| Refusal | `ArchitectureRule::StatementOfIntentMissing`, action error `409 architecture_soi_missing`, mapped in `architecture.phases_advance` and `pm.route_gate` (`gate = design`) |
| Contract chain link | `approve_contract_tx` writes a `trace_link` edge between `architecture_contract` ends: live predecessor → approved successor (`request_for_architecture` → `statement_of_architecture_work` → `delivery_contract` → `statement_of_intent`), kind `derives`, no duplicate on re-approval |
| Profile alignment | live profile `conveyor-software-delivery` v3 maps `contract_kinds.g = statement_of_intent` (`docs/evidence/t9-live/architecture-reads-20261210T194140Z.json`); T9 §4.3 and `docs/SPEC_V2.md` §8.1 align to Phase G |
| Local proof | `bash scripts/ci/tests/governance_followup.sh GOVP.2` (static: committed source, docs and tests only) |
| Source tests | `crates/actions/tests/architecture_contract_vocabulary.rs` (chain trace link read-back), `crates/actions/tests/togaf_phase_g.rs` (missing/unlive SoI refusal), `crates/store/tests/architecture_gates.rs` (store rule refusal) |
| Trigger | conveyor#3153 Part P2 (`docs/plans/architecture/preliminary/governance-baseline.md` §5, §7) |

## 1. Prepared live call (not executed)

1. **Read the project's contracts** — `architecture.contracts_get` / `architecture.contracts_list`
   for the delivery project; confirm the live `delivery_contract` and its Phase-G compliance
   review exist.
2. **Request the Statement of Intent** — `architecture.contracts_request` with
   `kind = "statement_of_intent"`, `phase_code = "g"` and the `enacting_actions` declaration.
3. **Approve it** — a distinct approver calls `architecture.contracts_approve`; approval is what
   writes the `delivery_contract` → `statement_of_intent` `trace_link` edge.
4. **Read the chain back** — `trace_links.list` filtered on
   `from_type = "architecture_contract"`, `from_id = <delivery-contract-id>`; expect one edge to
   the approved `statement_of_intent` with kind `derives`.
5. **Exercise the gate** — `architecture.phases_advance` for phase `g` (or `pm.route_gate` with
   `gate = "design"`) with the live SoI present succeeds; without a live SoI it answers
   `409 architecture_soi_missing` and writes no approval row.
6. **Record the receipt** — put the contract ids, trace-link id, gate response and timestamp in
   the completion row below.

## 2. Status and what is not claimed

- **Pending.** This evidence records no live `statement_of_intent` gate proof; no live
  `trace_link` receipt for the contract chain is included here; no live invocation ran for this
  file.
- **No invented live receipt.** The evidence is a prepared route and read-back template; it
  claims neither a live gate refusal nor a live approval or trace-link row from any tenant.
- **The live act is a governed act.** Running the gate/link proof in the tenant is an
  owner/Board-governed act through the served actions (`conveyor-gate-approval` /
  `architecture-board-operation`); a session prepares the evidence and records only measured
  read-backs.
- **Completion row (to fill on the live act).**

  | Step | Contract / link id | Read-back | Gate response | Status |
  |---|---|---|---|---|
  | Live Statement of Intent approved | — | — | — | pending |
  | delivery_contract → statement_of_intent trace link | — | — | — | pending |
  | Phase-G gate with live SoI | — | — | — | pending |
  | Phase-G gate without live SoI (`architecture_soi_missing`) | — | — | — | pending |
