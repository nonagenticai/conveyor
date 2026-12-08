# Content studio tool run — procedure draft

> **NOT PUBLISHED.** This is a local draft only. The source has not been ingested
> (`procedures.ingest_process`), the human review gate (`procedures.review_source`) has not been
> passed, no approver has signed, and the tenant's live `architecture.profile_get` has not been
> consulted. The owner has not approved it. It is a draft artefact in the lane worktree.

| | |
|---|---|
| Process key | `studio-tool-run` |
| Logical process id | `studio-tool-run` |
| Source | `docs/architecture/studio/studio-tool-run.bpmn` (draft, un-ingested) |
| Subject | The operator's run in the Content studio (`/studio/:tool`) |
| Behaviour source | `apps/web/src/screens/studio/{shell,voice,transcribe,record,design,decks,video,artifact}.rs` |
| Renderer | none (no BPMN-to-image renderer exists; the XML and this table are the record) |
| Status | draft — not reviewed, not published, not approved |

## Step table (flow-first, deterministic)

Derived by walking the sequence flows breadth-first from `start`, appending each activity or
gateway once as reached. The live `procedures.ingest_process` returns the authoritative steps;
this table is the local draft copy of what it would return.

| # | kind | action_text |
|---|---|---|
| 1 | computed | Choose a studio pane |
| 2 | gate | Is the pane's action in the role manifest? |
| 3 | computed | Show the pane as unavailable and name the absent action |
| 4 | computed | Enter the pane's input and submit it |
| 5 | gate | Is the pane's client-side input valid? (numeric speed, chosen document, brief of 8+ characters, http(s) URL, non-empty Gherkin, parsed deck or media JSON) |
| 6 | computed | Show the client-side validation notice and do not invoke the action |
| 7 | computed | Invoke the pane's registered action |
| 8 | gate | Action refused or service unconfigured? |
| 9 | computed | Show the server's refusal or unconfigured service verbatim |
| 10 | gate | Which result did the action return? (document, typed output, direct bytes, job id, unexpected output) |
| 11 | gate | Did the output carry document.id? |
| 12 | computed | Render the typed redesign: title, summary and ordered changes (an empty change list is stated) |
| 13 | computed | Preview the deck PDF or offer each rendered format for download, with its hash |
| 14 | computed | Execute the queued media job and record its run artefacts |
| 15 | computed | Show that the action returned no job id or an unexpected output; nothing was queued |
| 16 | computed | Show that the action returned no stored document |
| 17 | computed | Read the document through documents.get or documents.download |
| 18 | computed | Follow jobs.list for the job (bounded: 30 polls, 2 s apart) |
| 19 | computed | Render the inline body, playable audio, or a save link for the document |
| 20 | gate | Is the job in a terminal state? |
| 21 | gate | Did the job succeed? |
| 22 | computed | Show the failed or dead status and its last_error |
| 23 | computed | List GET /api/jobs/{job_id}/artefacts |
| 24 | gate | Does the list carry a run artefact? |
| 25 | computed | Show that the job succeeded with no run artefact (a probe answers in its result) |
| 26 | computed | Play or link each artefact at its same-origin URL |

End states, all honest: manifest-absent; client-side input invalid; refusal or unconfigured
service; no document id; stored document shown, played or linked; typed redesign shown; direct
bytes previewed or downloaded; no job id or unexpected output; failed or dead job; success with no
run artefact; artefact played or linked.

## Gates still to pass

1. `architecture.profile_get` — confirm the tenant's live profile names `process_flow`
   (seeded at phase B / HLD, non-mandatory; `crates/store/src/architecture.rs:866-884`). Not run:
   it is a live action and this session is read-only.
2. `procedures.ingest_process` — the ingest that makes the XML the source of record.
3. `procedures.validate` — green before any review.
4. `procedures.review_source` — the human gate, by a person other than the author.
5. `approvals.request` / `approvals.decide` (gate `procedures.publish`) — a designated approver.
6. `procedures.publish` — only after 1–5.
7. Typed artefact bridge (`documents.compose` → `architecture.artifacts_create` → a distinct
   approver) — only if gate 1 confirms the row at the project's phase/plateau; never invent an
   `artifact_type_id`.
