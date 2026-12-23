# W2V-UI — the w2v content surfaces of the conveyor UIs

The typed design for making the w2v content capabilities operable from both conveyor clients:

- **#1823** — the Leptos web studio: the captions pane, the annotations panel on the video
  result, and the completeness sweep that assigns every remaining family to a named unit.
- **#1824** — the Bevy game client (`crates/walk-game`): a `studio` destination that runs the
  granted content actions through `invoke_action` and reads a job's artefacts.

## Bound, not published

`manifest.json` declares the model and binds its five views to the seeded standard rows:
`component_diagram` for `view-w2v-ui-components` and `sequence_diagram` for the four sequence
views (migration 0275; `seed_standard_tx` carries both at C/HLD, non-mandatory). The bindings are
offline source-of-record drafts — live apply and approval remain programme-architect's act:

    python3 -I scripts/model-artefacts.py --check --project W2V-UI
    check W2V-UI: ok

## What is modelled

`w2v-ui-surfaces.uml.json` (UML 2.5.1):

- `view-w2v-ui-components` — both UI clients, the action client and its `invoke` path, the
  job-artefact read routes, and the six w2v action families.
- `view-studio-pane-sequence` — a Leptos studio pane run: invoke, follow the job, read the
  artefact, render it (or the typed refusal).
- `view-walk-destination-sequence` — a Bevy destination run: open the destination, invoke, follow
  the job, read the artefact.
- `view-captions-job-sequence` — the Leptos captions pane run (`media.captions`).
- `view-annotations-sequence` — the Leptos annotations panel run (create, list on a video result).

## Checks

    python3 -I scripts/model-artefacts.py --check --project W2V-UI
    bash scripts/ci/tests/arch_standard_diagram_types.sh STDTPL.2

runs the offline binding check for the three bound UML projects (STUDIO, W2V-GAP and W2V-UI)
and the tampered-fixture refusal.
