# Studio tool run — Lean model

`StudioToolRun.lean` models the operator's run in the Content studio (`/studio/:tool`): gating,
the five result shapes, the bounded poll, the tenant-scoped artefact read and the inline cap.
Behaviour source: `docs/architecture/studio/studio-tool-run.bpmn` and its six sequence views.

## Proven (model properties, for every state)

- `gate_exclusive` — granted or planned, never both, never neither.
- `invoke_only_when_granted` — an ungranted pane never reaches an invocation.
- `result_deterministic` — exactly one of document / job / refusal.
- `refusal_carries_no_artefact` — a refusal carries no artefact, zero bytes.
- `poll_terminates` — at most 30 polls, from any status.
- `artefact_requires_succeeded_and_same_tenant` — readable only for a succeeded job in the caller's tenant.
- `over_cap_refused` / `over_cap_emits_no_bytes` — over 262144 bytes is refused, not truncated.
- `outcome_partition` — exactly one of the five outcome shapes (document / job / bytes / typed / refusal).
- `refusal_carries_no_payload` — a refusal carries no document id, job id, bytes or typed output.
- `invalid_input_never_invokes` — invalid client-side input never reaches the action; the pane shows a notice.
- `missing_pointer_is_not_a_player` — an `Ok` answer without its artefact pointer yields a notice, never the player.
- `empty_bytes_is_not_a_preview` — an `Ok` answer with an empty base64 payload yields a notice, never a preview.

## Assumed, not proven

Refinement: that the Rust implementation (`apps/web/src/screens/studio/*.rs`,
`crates/api/src/jobs_artefacts.rs`) behaves as this model — a Verus/Kani job, not claimed here
(`docs/spec/lean/README.md`). The theorems cover the model only; this does **not** establish that
the w2v functionality is correctly implemented, nor any runtime/delivery fact. Instance and
delivery certificates are a **separate grade**.
Check: `POST /api/check {"source": "<contents of StudioToolRun.lean>"}` on the lean4 prover
(pure core Lean, no Mathlib, no `native_decide`); a `valid` answer means the kernel accepted it.

## W2V absorption disposition — `W2vAbsorption.lean`

`W2vAbsorption.lean` models the absorption of the nine w2v content-tool families into the
conveyor (studio-tools unit; `docs/plans/05-W2V-ABSORPTION.md` §D2/D10). Each family has
exactly one disposition: an absorbed conveyor action (one or several), an action family owned
by another lane, or an explicit not-implemented state.

### Proven (model properties, for every family)

- `disposition_total` — every one of the nine families has a substantive disposition.
- `disposition_exclusive` — a family is in exactly one disposition class (absorbed / owned elsewhere / not implemented).
- `no_family_unimplemented` — in the measured state no family is in the not-implemented class.
- `absorbed_names_a_registered_action` — every action an absorbed family names is in the declared registry.
- `no_family_unaccounted` — the family list is exactly the nine w2v families (closed enumeration).
- `registered_actions_render`, `webdesign_arrives_with_1725`, `playwright_names_the_public_actions`, `video_editing_is_owned_elsewhere` — the registry spelling and the measured state notes.

### Assumed, not proven

Refinement: that the Rust actions implement the w2v behaviour. This proves the **disposition
model** — coverage and exclusivity of the mapping — not that the implementation refines it, and
no live or delivery fact. The model records the disposition, not the current registration:
`produce.redesign` is declared by the action estate and lands with #1725 (absent from
`main@8dda4df7c4`). Check like the file above with `POST /api/check` (pure core Lean, no
Mathlib, no `native_decide`).
