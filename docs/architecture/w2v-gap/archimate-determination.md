# ArchiMate determination — w2v gap units (U1–U6)

**Register:** `docs/architecture/w2v-gap/` (plan, measured 2026-12-07).
**Determination: not required.** No ArchiMate 3.2 model, view or artefact row is authored.

## Rule

- `archimate-modeller` Procedure 1: a model exists only where the tenant's adopted standard
  (`architecture.profile_get` / `adm_profile.artifact_requirements`) names a diagram key at the
  project's **phase and plateau**; a key absent from the standard is refused. This register is a
  gap plan, not an ADM delivery, and advances no phase or plateau.
- SPEC_V2 §8.1: a diagram names its building block/metamodel and viewpoint and is mandatory per the
  ADM phase/plateau table. The attached UML model is a design record of software structure and
  behaviour (components and six sequences), not an enterprise-context ADM deliverable.
- T9 plan §4.1: every diagram *artefact* carries `phase_code` and `plateau`. The UML draft carries
  `c`/`hld` as its design record; it is not a published artefact.
- The subject — six unowned software units reusing conveyor actions, the media executor, documents,
  store, ASR, the narrative model and object storage — is software structure and behaviour, which
  `uml-modeller` owns. Enterprise context is not in scope for this register.

## Consequence

The notation is UML only. The manifest's `notation.uml` records that the adopted standard has no
UML component or sequence type key at this phase/plateau; the type binding waits on
`programme-architect` and no type is invented here.
