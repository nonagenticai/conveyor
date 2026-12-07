# W2V-UI — the w2v content surfaces of the conveyor UIs

The typed design for making the w2v content capabilities operable from both conveyor clients:

- **#1823** — the Leptos web studio: the captions pane, the annotations panel on the video
  result, and the completeness sweep that assigns every remaining family to a named unit.
- **#1824** — the Bevy game client (`crates/walk-game`): a `studio` destination that runs the
  granted content actions through `invoke_action` and reads a job's artefacts.

## Draft, not published

`manifest.json` declares the model with `artefacts: []` and `processes: []`. The adopted artefact
standard has no component or sequence diagram type key at this phase, so no type is invented and
the model is not bound to an artefact row:

    python3 -I scripts/model-artefacts.py --check --project W2V-UI
    FAIL: w2v-ui-surfaces.uml.json: no artefact binds this model

That exit 1 is the recorded draft state. Binding the model to an approved type key is
programme-architect's live-record act; this unit prepares the evidence and does not sign it.

## What is modelled

`w2v-ui-surfaces.uml.json` (UML 2.5.1):

- `view-w2v-ui-components` — both UI clients, the action client and its `invoke` path, the
  job-artefact read routes, and the six w2v action families.
- `view-studio-pane-sequence` — a Leptos studio pane run: invoke, follow the job, read the
  artefact, render it (or the typed refusal).
- `view-walk-destination-sequence` — a Bevy destination run: open the destination, invoke, follow
  the job, read the artefact.

## Checks

    bash scripts/ci/tests/w2v_ui_artefacts.sh

runs the sources check, the manifest/model shape assertions, the recorded draft refusal, and the
two consuming-unit names.
