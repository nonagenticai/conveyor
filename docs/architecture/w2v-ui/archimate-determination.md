# ArchiMate determination — w2v content capabilities in the conveyor UIs (§10.5)

**Unit:** the w2v content-capabilities UI unit (the `apps/web` `/studio` panes and the
`crates/walk-game` destinations over the six existing w2v action families). UI only: no new action,
no server change.
**ADM field in the unit:** `—` (UI addition, §10.5).
**Determination: not required.** No ArchiMate 3.2 model, view or artefact row is authored for this
unit.

## Rule

- `archimate-modeller` Procedure 1: a model exists only where the tenant's adopted standard
  (`architecture.profile_get` / `adm_profile.artifact_requirements`) names a diagram key at the
  project's **phase and plateau**; a key absent from the standard is refused. This unit advances no
  ADM phase and publishes no artefact.
- SPEC_V2 §8.1: a diagram names its building block/metamodel and viewpoint and is mandatory per the
  ADM phase/plateau table. The attached UML draft is a **design record** of software structure and
  behaviour (a component surface and two sequences), not an ADM deliverable; it is authored as a
  draft register unit and is not a published artefact.
- SPEC_V2 §10.5.2: a destination is a contract, not a page — it names its reads, its write path,
  its states and its spec. The action families are §10.4's; the UI adds none.
- SPEC_V2 §10.5.10: the app adds no table and no action of its own. The two job-artefact reads
  (`GET /api/jobs/{job_id}/artefacts[/{name}]`) are literal `GET`s, not actions and not
  architectural elements; they are to create by #1814.
- SPEC_V2 §10.5.11: the Walk client adds no table, action, event or port; it renders the same
  honest states and the same **not yet live** gate.

## What already covers the estate

The M5T lane (`origin/issue/1725-m5t-definition`, not this tree) carries
`docs/architecture/m5t/models/m5t-component-estate.uml.json` — a UML 2.5.1 component view of the
conveyor estate: the web app, the API, the action engine, the content actions, `apps/media` and the
model hosts. The six action families this unit exposes are already registered handlers in
`crates/actions` (`media.rs`, `deck.rs`, `integrations/audio.rs`).

This unit is a **UI realisation of existing components**: both clients invoke an existing action
through `POST /api/actions/{name}/invocations` and read an existing job's artefacts. It introduces
no new application component, service, interface or data object, so no element, relationship, view
or artefact entry would change. No model is invented here; the M5T lane owns the estate's model.
