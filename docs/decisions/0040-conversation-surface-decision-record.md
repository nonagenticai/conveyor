# 0040 — CONVERSATION-SURFACE: the conversation surface, canvas and seat-bound agents decision record

**Status:** Accepted · Date: 2026-12-18
- **Scope:** the conversation surface, A2UI canvas, seat-bound conversations, project-request intake,
  the definition meeting and the conversation stream scopes (SPEC_V2 §6.9, §10.5, §15.1 D88, D89, D90,
  D91, D92, D93, D94)
- **Owner decision:** 2026-12-18 — the owner's product ask: a large canvas in the middle, a chat rail on
  the right, asking any agent, intake as a conversation and a definition meeting of expert agents

## Context

The conveyor has a kanban board, programme/project managers, a kanban coach, a kata agent and other agent
roles; a user requests programmes and projects, makes decisions, gives approvals, answers questions and
asks any agent directly. Meetings admit the user, and agent-to-agent communication stays minimal —
meetings and asynchronous work via the kanban board. The initial request is a **conversation** that
establishes the objective, estimated size and complexity, autonomy level and intermediate outputs; the
manager then convenes a meeting of expert agents whose contributions define the programme or project,
presents the definition to the user and collects feedback. The Leptos UI becomes a **large canvas in the
middle** and a **chat sidebar on the right**, so the agent talking to the user can show any data from the
created work.

Measured against the tree, the conversation carried only a user and an optional project, with no subject
or seat anchor; there was no surface language and the copilot's action chips stood in for one; the
`project_request` carried no objective, size, complexity, autonomy, outputs or scope; meetings had no
agent-contribution mechanism (no trigger, no contribution model); and the SSE topic scopes lacked
`conversation` and `meeting` arms, with an unmapped topic admitted to any authenticated caller. The
autonomy ceiling was a per-capability row whose level gated nothing in the prompt, runner or executor.

## Decision

1. **D88 — A2UI Basic Catalog is the canvas language.** The canvas is an implementation of the A2UI 1.0
   surface language with the Basic Catalog
   (`https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json`): the four envelopes, the 18 Basic
   components, `{"@path": "/json/pointer"}` bindings, `Button` `action.event` `{name, context}`, and the
   canonical `{locale, direction}` metadata. The conveyor owns the emitter, validator and renderer and
   holds no runtime dependency on another implementation.

2. **D89 — Seat-bound conversations compile from the seat's release.** A conversation names a subject and
   an optional position seat. A seat turn compiles from that seat's binding release (recipe, model,
   knowledge pins) over the conversation subject's rows with no run row, records `prompt_ref`, `version`
   and `sha256` in `inference_call`, and runs tools as the seat's agent principal over the intersected
   surface (`agent_surface` ∩ release grants ∩ `job_authority` ∩ `position_authority`). An unauthenticated
   or unauthorised caller and an unbound, ambiguous or non-conversational seat are refused with their
   distinct refusals and never answered by the generic copilot.

3. **D90 — The surface is a descriptor hydrated from live rows.** The turn meta carries only a
   `SurfaceRef {surface_id, kind, subject_kind, subject_id}` pointer; the A2UI document is never stored on
   the turn. The server re-emits the surface from live rows at request time, subject events make the
   canvas re-fetch, and a surface action is validated against the event declared on the named component
   of the current surface (`422 unknown_surface_action`) and dispatched through a static `(kind, event)`
   map. The surface can never widen authority, a ceiling or an approval.

4. **D91 — Intake on `project_request` with one narrowing autonomy ceiling.** The intake conversation
   carries objective, `size_estimate` (`xs|s|m|l|xl`), `complexity` (`low|moderate|high|unknown`),
   `autonomy` (`off|assist|approval|automatic`), outputs, stage and `scope_kind` (`programme|project`) on
   `project_request`; clarification is an approval of kind `project_request.clarify`; approve requires
   objective, outputs, size, complexity and autonomy at stage `proposed`, and promote creates the
   programme or project, writes the `autonomy_ceiling` and turns a project's outputs into deliverables.
   The effective autonomy is the strictest of the `capability_autonomy` ceiling (when set), the programme
   ceiling and the project ceiling — narrow only — and is enforced at the invocation/agent-run gate:
   `off` leaves proposals only, `assist` turns writes into proposals, `approval` requires an approval and
   `automatic` proceeds within grants; an unset scope ceiling leaves existing behaviour unchanged.

5. **D92 — The definition meeting is board-async contribution over approval rows.** The manager selects
   the expert panel from the request's size, complexity and outputs, schedules a `programme_definition` or
   `project_definition` meeting (convener = the manager's job binding; attendees = the expert role bindings
   and the requesting user; the meeting is a card), and assigns each expert a contribution card through
   `cards.create` + `cards.assign` (board async — the bound run starts and the result lands as an
   artefact on the card). The manager drafts the definition as governed assets, a WBS draft and the output
   list, raises approval `kind='project_request.definition'` and opens the meeting with an agenda item
   resolving that approval; the user's feedback and position are recorded, the manager revises,
   `close_item` writes the decision arithmetic (`via='meeting'`) and approve + promote closes the intake.
   There is no second decision store and no in-meeting agent runtime.

6. **D93 — Agent-to-agent communication stays on the board.** Expert-to-manager contribution travels as a
   card handoff and its result artefact; meeting positions are the deliberation; an asynchronous question
   from the chat surface creates a card assigned to the addressed agent's binding (or an approval when a
   decision is needed) and the answer returns to the conversation. No new cross-seat message path is
   added; a test asserts the intake and definition flow creates zero `message` or `message_thread` rows
   between positions.

7. **D94 — Conversation and meeting stream scopes, with a closed unmapped-topic fallback.** A new
   `conversations:read` scope is added. SSE topic scopes map `conversation` → `conversations:read`,
   `meeting` → `projects:read`, `project_request` → `requests:read` and `project` → `projects:read`; a
   topic with no mapping requires `events:read` instead of being admitted to every authenticated caller.
   The chat rail subscribes to `conversation:{id}` and the subject topic, the meeting room to
   `meeting:{id}`, and a `403` stops the client retry and is shown as a refusal.

The shell holds the left nav, the destination canvas in the middle and the persistent right chat rail:
the rail is persistent at desktop width, a drawer at ≤1100px, the single-column rules hold at ≤900px,
and the 390px and 200% zoom rules and the skip link are preserved (SPEC_V2 §10.5.1, §10.5.6).

## Alternatives considered

1. **Store the A2UI document on the turn.** Rejected: a stored snapshot drifts from the live rows the
   canvas is meant to show, so the turn meta carries a pointer and the server hydrates from live rows at
   request time.
2. **Conversation left and canvas right (the preliminary layout).** Rejected: the owner's layout keeps
   the chat rail on the right and the canvas in the middle, with the left nav unchanged.
3. **Add a cross-seat message channel for expert contributions.** Rejected: §6.6 makes the card the
   handoff and §6.8 makes the meeting the decision forum over approval rows; no new message path is added.
4. **Run agents inside the meeting.** Rejected: contributions are assigned and completed asynchronously on
   the board; the meeting records positions and decisions over the linked approval.
5. **A second autonomy model for intake.** Rejected: intake sets one ceiling that narrows from the
   existing `capability_autonomy` ceiling and is enforced at the existing invocation/agent-run gate; an
   unset ceiling changes no existing behaviour.
6. **Leave unmapped SSE topics open to any authenticated caller.** Rejected: an unmapped topic requires
   `events:read`, and the new `conversations:read` scope owns the conversation stream.

## Evidence

- `docs/SPEC_V2.md` §6.9 (the conversation surface and the canvas), §10.5 (destination table and the shell
  canvas and chat rail), §10.5.6 (responsive rules) and §15.1 D88, D89, D90, D91, D92, D93, D94.
- Owner product ask and direction, 2026-12-18: canvas in the middle, chat rail on the right, ask any
  agent, intake as a conversation, definition meeting with expert agents.

## Consequences

- The conversation store gains a subject and a seat; the intake columns live on `project_request`; the
  autonomy ceiling lives on `programme` and `project`.
- The surface stack (catalog, validator, eight emitters), the seat compile and action surface, the A2UI
  renderer, the shell canvas and chat rail, intake, the definition meeting and the stream scopes are
  delivered as separate units of the same lane; this record fixes the contract they implement.
- The chat surface stays a request-and-proposal surface: a conversation never grants a tool, widens a
  ceiling or approves its own artefact.
