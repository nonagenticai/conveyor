# GEMBA-WALK — retrospective rework acts (2026-11-30)

Delegation: `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. Tranche 0.

## Documents

The fourteen published documents are recorded in `transcript.jsonl` (28 acts: fourteen
`documents.compose` and fourteen `documents.publish`). The ids and the body hashes are in the
issue's evidence table.

## Artefacts

The ten `std-togaf-architecture-artifact-instance-*` rows were approved and immutable, and each was
partial on Links, Entries or Document. The fix is the by-the-book one: supersede the approved row,
update the new draft with its document and entries, approve it, then create the cross-artefact
links on the new row. The old row stays readable as `superseded`.

### The final rows

All ten are `approved`; each carries `document_id` = the published architecture design v2
(`01a21af5-652e-7739-b294-7bb662e13d36`).

| Row | Final id | Entries |
|---|---|---:|
| Business Capability Map | `01a22b56-4f1b-79e0-8f97-988584cc8019` | 8 |
| Principles Catalog | `01a22b56-82b9-7308-b65d-551a81b87b8c` | 10 |
| Principle Derivation Diagram | `01a22b56-b5e7-77e5-8bab-e521dcc97e8f` | 10 |
| Principle Realization Diagram | `01a22b56-ea07-7ce2-93e8-24d195fb54df` | 10 |
| Stakeholder Map | `01a22b57-1f4c-7cdd-9161-dfc6092dfed0` | 9 |
| Driver/Goal/Objective Catalog | `01a22b57-5623-7e06-80c6-abc13a5ef2cd` | 7 |
| Data Entity/Data Component Catalog | `01a22b57-8b08-7923-867a-6dc08e621808` | 8 |
| Requirements Catalog | `01a22b57-c300-745f-9759-be9185d2c755` | 5 |
| Solution Concept Diagram | `01a22b57-f659-7a3c-90d9-e2e536b611a1` | 4 |
| Technology Standards Catalog | `01a22b58-2c10-7b48-95f1-2c115f13c4f6` | 4 |

The three catalogs the inception set carried as document prose only — Requirements, Solution
Concept and Technology Standards — received authored entries from `02-architecture-design.md`
(A2 R1/R3/R4/R17/R19, A5, D1) rather than an empty copy.

### The links

Seven edges, created with `architecture.artifacts_link` on the final rows:

| From | Kind | To | Link id |
|---|---|---|---|
| Principles Catalog | derivation | Principle Derivation Diagram | `01a22b58-5a6d-7f42-94ae-a9e4d2182316` |
| Principles Catalog | derivation | Principle Realization Diagram | `01a22b58-68be-71e5-b3ce-3b25b010cced` |
| Stakeholder Map | dependency | Business Capability Map | `01a22b58-7775-78bf-b0e0-2882aa61f6bd` |
| Driver/Goal/Objective Catalog | derivation | Requirements Catalog | `01a22b58-8621-79fc-8449-6344f8b1fee6` |
| Requirements Catalog | realization | Solution Concept Diagram | `01a22b58-95d5-7ecc-8084-a092d98bbad0` |
| Business Capability Map | realization | Data Entity/Data Component Catalog | `01a22b58-a417-743c-be91-1e537803b78a` |
| Data Entity/Data Component Catalog | realization | Technology Standards Catalog | `01a22b58-b309-704e-99d0-9da05098fb3d` |

### The measurement

The snapshot was built from the live primary after the final approvals (`generated_at`
2026-11-30T07:25:43Z, manifest `40e68784…`). The standard generator ran over it:

```bash
python3 scripts/generate-standards.py --snapshot <snapshot>/data \
  --outputs-dir <snapshot>/docs --findings-out /tmp/gemba-findings-2.json
```

Result: `1672 artefacts, 989 evidenced, 474 partial, 209 absent, 320 findings`. No finding names
any of the ten final ids above — each row resolves its Document, Entries and Links.

The live read-backs used the deployed transport:

```bash
conveyor admin action invoke --name architecture.artifacts_entries --input '{"id":"<row>"}'
conveyor admin action invoke --name architecture.artifacts_links  --input '{"id":"<row>"}'
```

The Principles Catalog returned 10 entries and its two derivation edges; every final row returned
its entries above and the edge(s) in the table.

### What this does not change

The committed `docs/evidence/rework-register.json` and `docs/evidence/standards-findings.json` are
derived snapshots taken before the supersession; they still name the old row ids, and the register
rebuild is U11's truth pass. The standard generator — the finding's own acceptance command — is
clear on the current rows. No action, schema or registry changed.
