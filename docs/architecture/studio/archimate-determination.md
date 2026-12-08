# ArchiMate determination — Content studio (§10.5)

**Unit:** `studio: the content tools are operable from the conveyor app` (T15).
**ADM field in the unit:** `—` (plan, 2026-12-07: "ADM — none (web-only, §10.5 UI addition)").
**Determination: not required.** No ArchiMate 3.2 model, view or artefact row is authored for this unit.

## Rule

- `archimate-modeller` Procedure 1: a model exists only where the tenant's adopted standard
  (`architecture.profile_get` / `adm_profile.artifact_requirements`) names a diagram key at the
  project's **phase and plateau**; a key absent from the standard is refused.
- SPEC_V2 §8.1: a diagram names its building block/metamodel and viewpoint and is mandatory per the
  ADM phase/plateau table. This unit advances no ADM phase and publishes no artefact.
- T9 plan §4.1: every diagram *artefact* carries `phase_code` and `plateau`. The attached UML draft
  does carry `c`/`hld` — it is a design record of the surface at the C/HLD view, not an ADM
  deliverable and not a published artefact; the two statements are about different things.
- SPEC_V2 §10.5.2/§10.5.10: a §10.5 destination is a UI contract; the app adds no table and no
  action. The two tenant-scoped reads (`GET /api/jobs/{job_id}/artefacts[/{name}]`) are literal
  GETs, not actions and not architectural elements.

## What already covers the estate

`M5T` on `origin/issue/1725-m5t-definition`: `docs/architecture/m5t/models/m5t-component-estate.uml.json`
(UML 2.5.1 component view) with bindings `artefacts/application_communication.json` and
`artefacts/process_application_realization.json`. Its components — Web settings, conveyor API, action
engine, content actions, `apps/media` executor, tts/asr/image_gen/video_gen/inference — are the
estate the Studio drives.

The Studio is a **UI realisation of the existing "Web settings" component**: `/studio` and
`/studio/:tool` render existing actions and their job artefacts. It introduces no new application
component, service, interface or data object, so no element, relationship, view or artefact entry
would change. No model is invented here; the M5T lane owns the estate's model.
