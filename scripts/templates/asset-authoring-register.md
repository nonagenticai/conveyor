# Asset authoring — the lane register and the unit template

**The lane.** Every live project that carries an approved diagram row gets one unit that turns
its diagrams from prose rows with empty metadata into model-backed artefacts: a profile-legal
model, a published revision, a deterministic render attached to the row, typed entries, links and
a distinct approver's signature. UML is used where the subject is software structure or behaviour;
BPMN where it is a real business process. The source of record is
`docs/architecture/<project-key>/`; the live rows are the record; a re-run is a no-op.

**One unit per project.** The register below is generated from the record pack by
`python3 scripts/model-artefacts.py --inventory` (re-run it after a publish; the table follows the
live rows). Order: the pilot T19F first (all three notations on an active project), then the game
project GEMBA-WALK, then the active projects, then the closed ones in programme order. A unit
files its GitHub issue when it starts (the queue already carries other work); the register is the
split, not a claim.

**Per unit, the acceptance is the same.**

- The canonical source passes `python3 scripts/model-artefacts.py --check --project <KEY>` offline
  (profile kinds, endpoint rules, a viewpoint or a legal UML family, unique authoring keys).
- Each artefact's row carries `document_id`, `meta.viewpoint`, `meta.building_block`,
  `meta.model_id`, `meta.view_id`, `meta.graph_hash`, `meta.render_sha256`, non-empty entries and
  its links. The validation hash, the publish `content_hash` and the render `graph_hash` are the
  same value; `render.content_sha256` is `meta.render_sha256`.
- A render is byte-backed and published: `documents.create` stores the bytes, then
  `documents.request_publish` → `documents.publish` makes the render a public output. The design
  pack lists it and serves its bytes at `attachment-<id>` (PNG/JPEG embedded, SVG/PDF downloads);
  the artefact's metadata and entries remain the public record alongside the image.
- An approved row is never edited: `architecture.artifacts_supersede` writes the next draft, which
  is updated, re-rendered, re-linked and approved by the tenant's `conveyor-approver` seat under
  its published standing delegation — never the author.
- A BPMN unit additionally ingests the process, validates it, reviews the source, publishes the
  procedure behind the human `procedures.publish` gate, and bridges to `process_flow` with a
  step table and `meta.renderer = "none"` (no BPMN-to-image renderer exists).
- The transport is the operator path in `scripts/programme-record.py` (the pod's
  `conveyor admin action invoke`); the machine channel does not grant the model or procedure
  family, and `documents.create` needs the pod's object storage. The render's
  `documents.request_publish`/`documents.publish` travel on the same operator path.

**The unit template.** One user story — *As a conveyor delivery architect, I want <project>'s
diagram rows recorded as validated, rendered, model-backed artefacts, so that the architecture
record is a real model-and-render instead of prose with empty metadata* — with a part per
notation and a scenario per piece of evidence: the offline check, the idempotent second apply
(`writes: 0`), the hash chain (`models.validate` → `models.publish` → `models.render`), the
entries/links, the supersede of the prior prose row, and — where a process exists — the reviewed
procedure and its step table. The DoD is one row per scenario, each naming the live read-back and
the command that re-runs it.

**The lifecycle a unit drives** (`architecture.profile_get` first, never a hardcoded type id):
`models.create` (or reuse), `model_elements.create`, `model_relationships.create`,
`model_views.create`, `view_objects.create`, `view_connections.create`, `models.validate`,
`models.publish`, `models.render`, `documents.create`, `architecture.artifacts_create` (or
`architecture.artifacts_supersede` then `architecture.artifacts_update`),
`architecture.artifacts_link`, `architecture.artifacts_approve`.


## The register

<!-- register:generated -->
