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
