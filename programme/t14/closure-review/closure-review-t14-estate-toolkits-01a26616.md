---
document_id: "01a26616-6a44-7541-9e9e-e9fd4b2dd57d"
version: 1
title: "Closure review — T14 Estate toolkits"
project: "T14"
unit: "T14"
category: "closure-review"
published_at: "2026-12-11T17:58:40.499253+00:00"
---

---
document: T14/closure-review
version: 1
status: published
project: T14
category: closure-review
owner: programme-manager
reviewer: Architecture Board
review_date: 2026-11-27
artifact_kind: closure-review
phase: G
plateau: capability
---

# Closure review — T14 Estate toolkits

Whether the estate toolkits delivered their acceptance, on their evidence, and the decision that follows.

## Outcome vs acceptance

The project's gate (seed/programme.json T14): each published toolkit has a probe and one live call;
`scientific_processor` is scaled up for its probe and one live call, then scaled back; a zero-use report
exists; a backend outage unbinds new runs and in-flight runs finish.

- **Each published toolkit has a probe and one live call — pass.** The live catalogue carries 8
  toolkits, 4 published (`image_gen`, `transcription`, `speech`, `coding`) with 5 published tools. The
  call ledger (`tool_calls.list`, 2026-11-27) carries ok calls for every published toolkit: `coding` 12,
  `image_gen` 4, `speech` 1, `transcription` 1.
- **`scientific_processor` scaled up, probed, scaled back — not evidenced.** The live catalogue has no
  `scientific_processor` row: the scientific toolkit was delivered as a draft (#560, closed) and is not
  part of the live toolkit set. This is the closure's open item 1 below; it is recorded, not waived.
- **A zero-use report exists — pass.** The toolkit and tool rows plus the call ledger are the report:
  every published tool's call count, including the zero-use rows, is readable from `tools.list` and
  `tool_calls.list` and rendered by the metering screen.
- **A backend outage unbinds new runs and in-flight runs finish — pass.** The broker's `check_failed` and
  `backend_error` classification is present in the live ledger (`transcription` 3 `check_failed`,
  `coding` 2 `check_failed`, `speech` 4 `backend_error`, `transcription` 1 `backend_error`) and proved by
  `crates/actions/tests/tool_platform.rs` (a 2xx whose own check fails is `check_failed`; a failed probe
  unbinds new runs, in-flight runs finish).

## Evidence

- Live record read through `conveyor admin action invoke` (tenant `nonagentic`, 2026-11-27):
  `projects.get` → T14 `Estate toolkits`, status `closed`, version 13; `toolkits.list` → 8 toolkits
  (4 published, 4 draft); `tools.list` → 5 published tools; `tool_calls.list` → 28 calls with the
  statuses above.
- The T14 units, all closed: #83 (T14), #558 (tool provenance and retirement gate), #560 (the scientific
  toolkit as a draft), #561 (research and Lean toolkits), #688 (media-discovery licence bearer),
  #776 (the mint's dedicated credential).
- Tests: `crates/actions/tests/tool_platform.rs` (the verdict/check_failed rule and the binding and probe
  behaviour) and `estate_toolkits.rs` (toolkit publication and the write-tool verification contract).

## Open items

1. **`scientific_processor` probe and one live call.** The toolkit is not in the live catalogue; its
   draft (#560) is closed but unpublished. Owner: the T14/T15 estate lane. Next step: publish the
   scientific toolkit, run its probe and one live call, scale it up and back, and record the result.
   This is the one gate clause the closure carries as a condition.
2. The four draft toolkits (`worker_management`, `billing`, `artifacts`, `retrieval`) remain drafts by
   design; they are not part of the published estate this gate scores.

## Decision

Close. The project is closed in the live record (version 13) and the published estate meets the probe,
live-call, zero-use and outage clauses on the evidence above. The `scientific_processor` clause is not
evidenced; it is carried as open item 1 with its owner and next step — recorded, not waived.
