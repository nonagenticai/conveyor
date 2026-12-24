---
document_id: "01a27589-7ebb-76b0-8d1c-4ad2defcec93"
version: 1
title: "User stories — Usage inventory → parity/parity.yaml (S00)"
project: "S00"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:32:53.509349+00:00"
---

# User stories — Usage inventory → parity/parity.yaml (S00)

## Personas

- **The programme owner** — signs `parity/parity.yaml`; the signature is the gate that every `used` id will be built and every `dropped` id will not.
- **Every delivery slice** — consumes `parity_ids` from the one inventory instead of deciding its own scope.
- **S14 acceptance** — gates on 100 % of `used` ids.
- **S13 flow re-authoring** — consumes the n8n tuples and the named flows.
- **The inventory session (S0)** — measures the four systems read-only and writes the contract artifact.
- **The platform office** — keeps the schema, the signed SUMMARY and the project record.

## Stories

- As the programme owner, I want one signed inventory of the fr, RM, Planka and n8n surface, so that zero-usage surface is dropped rather than ported (SPEC §8 S0; D2/R5).
- As a slice lead, I want stable `parity_ids`, so that my slice builds only what is used and cites the id it satisfies.
- As S14, I want every `used` row to carry an acceptance string, so that 100 % of used surface is tested.
- As S13, I want the distinct `(package, resource, operation)` tuples and the named flows, so that the flow re-authoring covers exactly the live n8n surface.
- As the inventory session, I want five evidence classes with a fixed precedence A > B > C > D > E, so that `used` is defensible where logs are thin.
- As the platform office, I want a closed schema and an executable gate, so that the inventory is checked, not trusted.

## Scenarios

- Given the four sources (fr 785 served operations, RM 314 decorators, Planka 67 openapi paths, n8n 348 workflows / 332 active), when steps 1–6 run, then every surface is normalised to `METHOD /path`, `<package>.<resource>.<operation>` or a flow name and given one `P-NNNN` id.
- Given an active caller (class A), when a row is classified, then it is `used` and a Loki zero never downgrades it.
- Given a B-only row, when it has fewer than 5 hits in either 24 h sample, then it is not `used`.
- Given a decision-dropped surface, when an active caller hits it, then the run stops as a contradiction instead of choosing silently.
- Given a `dropped` row, when the gate reads it, then its `evidence` starts with `decision:` or `replacement:`.
- Given the signed inventory, when the drop list was executed, then migration 0011 removed the 7 already-built zero-usage tables and their 24 actions (registry 177 → 153).

## Verify

- Slice §7, G1–G7: ids unique, id shape exact, `used` acceptance valid, every surface exactly once, dimensions equal, two samples, dropped reason present.
- `check-jsonschema --schemafile parity/schema.json parity/parity.yaml` — the closed 9-key schema validates.
- `yq 'length' parity/parity.yaml` — 1300.
- `python3 scripts/check-parity.py` — the public file matches the signed sha256.
- `parity/SUMMARY.md` — `signed_off`, the hash, counts per area × status and the gate output.
- `docs/evidence/rework/S00.json` — verdict green at snapshot 7f0df874.

## Links

- Plan: `docs/plans/slices/S00-usage-inventory.md` §1–§11.
- Artifact: `parity/parity.yaml`, `parity/schema.json`, `parity/SUMMARY.md`.
- Record: seed project S00; `docs/evidence/rework/S00.json`; `acceptance/programme/S00.toml`.

## Notes

Reconstructed from the plan and the signed SUMMARY on 2026-11-28 for standard v4; the inventory was signed 2026-11-08 and the project re-closed green on 2026-11-26. This is the Delivery narrative the standard asks for, not a new claim.
