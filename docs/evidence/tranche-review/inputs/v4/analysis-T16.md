# Architecture Analysis — T16 SOP, RDF/OWL and process-document ingestion (retrospective, 2026-11-28)

## Current state

The slice's capability map is the state of record; the live row is `closed` at version 10. The data the design owns is catalogued in the Data Entity/Data Component Catalog: the pack's data catalogue.

## Options considered

The Driver/Goal/Objective Catalog records the options the slice settled: D1 Ingested, typed procedure drafts; D2 Human publication gate; D3 Versioned re-ingest; D4 Reviewed sources only. The rejected alternative is consistently a second implementation — a second store, registry or write path — because the gate is read from the single record this slice already owns.

## Risks

- T16-R1: The live T16 gate is not re-executed, so acceptance rests on the built flag and the approved artefacts rather than a fresh run — The 2026-11-24 snapshot records meta.measured_status: built, but the pack's verification section states that a new SOP, OWL file or BPMN diagram was not ingested end to end, the human publication gate was not exercised on a new draft, and PDDL execution by a bound job was not re-run. The Phase-G review therefore levels the project consistent rather than compliant, and the live gate remains acceptance/programme/T16.toml. If the built capability cannot actually pass that gate, this record would overstate delivery.
- T16-R2: The earlier close predates the tranche-4 authorisation, so the tranche-4 review may not accept the reconstructed record — The project closed at 2026-11-24T16:58:23Z, before tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb, and the reopen decision document/01a1fb9f-f19e-749b-9218-a4428b2e3dac reverted it for record completion. The review also records that no contemporaneous Phase-G review, contract or in-sequence acceptance exists. If the tranche-4 review does not accept a retrospective record authored after an out-of-sequence close, T16 has no authorised delivery position and stays active.

## Dependency map

T2, T13, P0 → T16. T16 supplies: Architecture Board; Delivery teams; Operations / procedure owners; Procedure publishers; Programme owner. The typed dependency table is in the definition-of-ready document; the live `meta.depends_on` carries ['T2', 'T13', 'P0'].
