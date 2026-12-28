# T1 closure-review reconciliation — live act pack (issue #3723, executed 2026-12-25)

Superseding `closure-review` output for project T1 (`01a1d039-0d32-7c81-8365-371217d16ef7`),
"Closure review — T1 Plan spine (record reconciled, 2026-12-25)", composed, gated and published through `scripts/programme-record.py` with the georgiedekker actor
`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`. The `documents.publish` gate `01a2ae72-ec45-782e-ae6e-0507dc2a6b96` was approved by
`conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` under the published standing
delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` (`decided_by_kind: rule`), distinct from
the requester.

**Status: executed 2026-12-25.** Composed document `01a2ae72-ccfa-72aa-8633-388167925614`
(from the rewritten complete body), gate approval `01a2ae72-ec45-782e-ae6e-0507dc2a6b96`
approved (`rule` under delegation `01a2757d-…`, approver `conveyor-approver` distinct from
requester), and `documents.publish` recorded it `active`, `publishable: true`, published
`2026-12-25T18:25:06.822182Z`. `compose-input.json` omits `publishable` (sending
`publishable: true` is refused with 409 `publish_requires_gate`, so compose stores
`publishable: false`).

The T1 acceptance receipt `docs/evidence/rework/T1.json` is now green on the refreshed
2026-12-25 snapshot: 17 checks (16 gate checks plus the aggregate `gate` row), `failures: []`,
`T1-spine-gate` exit 0, generated 2026-12-25T18:33:47Z against snapshot `generated_at`
2026-12-25T18:25:06Z (`git_sha 3d38a377cf71c0afb8c06846e83e67f083e7143f`).
`T1-artefact-standard` passes after the accepted project-risk register row
`01a2ae6b-f22b-7e3e-8b49-98a7aa2ce70b` (risk "Project-level risks are tracked in the programme
risk register (T1)", status `accepted`) was created 2026-12-25T18:17:19Z.
`python3 -I scripts/check-t1-spine-gate.py --self-test` exits 0 (`6 clauses and 10 tests are
mapped and bound with 2 backing manifest checks`) and `--check` exits 0 (`the receipt records
T1-spine-gate passing over all 10 tests`). Both the body's manifest-result item and the
`## Open items` section reflect the green receipt (`None.`).

Supersedes the 2026-12-14 published review `01a2757e-0914-717b-8bab-1b988e862f6a`
("Closure review — T1 (retrospective, 2026-11-21)", page
`docs/design/docs/output-01a2757e-0914-717b-8bab-1b988e862f6a.html`) and discharges its five
open items (retrospective governance record, out-of-sequence closure `U3-EXC-T1`, rework scope
baseline, T10 deferrals and Portfolio fixtures, manifest result assertion) on the delivered
evidence in the tree. The historical T1 pack is `docs/evidence/rework/T1/` (the 2026-11-21
retrospective rework and the 2026-12-16 repair/epic acts: `review-repair.md`,
`2026-12-16-status-reopen.md`, `2026-12-16-epic-publication.md`, `reissue-*`,
`output-provenance.json`, `content.json`); the successor pointer naming both reviews is
`docs/evidence/rework/T1/README.md`.

## Evidence notes

- `docs/evidence/rework/T1.json` — green receipt: 17 checks, `failures: []`, generated
  2026-12-25T18:33:47Z; snapshot `generated_at` 2026-12-25T18:25:06Z, git_sha
  `3d38a377cf71c0afb8c06846e83e67f083e7143f`.
- `scripts/check-t1-spine-gate.py` — `--self-test` exits 0 ("6 clauses and 10 tests are mapped
  and bound with 2 backing manifest checks"); `--check` exits 0 ("the receipt records
  T1-spine-gate passing over all 10 tests").
- Accepted risk row `01a2ae6b-f22b-7e3e-8b49-98a7aa2ce70b` (T1 project risk, status `accepted`)
  in `docs/design/data/msp.json` `register_items`; `T1-artefact-standard` passes.
- T1 closure gate `01a20231-0d43-74ad-80ca-42088a1be984` is approved by
  `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` (distinct from requester
  `01a1e607-17d9-77d3-98d3-a43a87c4633d`); scope baseline
  `01a1ff8a-b4f0-7e6e-9cc7-4231076e1039` is approved and frozen; the live project row is
  `active` at version 21.
- T10 closure review `01a2acae-17ca-741d-b85c-4dfb44eeee5e` was published 2026-12-25 with its
  Open items section `None.` (act pack `docs/evidence/rework/T10/2026-12-25-closure-review/`).
- Portfolio WSJF-backlog, cadence and capacity tabs read live rows via #2095 UI.7–UI.9
  (`apps/web/e2e/portfolio.spec.ts`, `apps/web/src/screens/v2.rs`), with no `[data-fixture]`.

## Files

- `closure-review.md` — the body to publish (`## Open items` exactly `None.`);
  `compose-input.json` — compose payload (body byte-equal to `closure-review.md`; omits
  `publishable`).
- `request-publish-input.json`, `gate-request-input.json`, `gate-decide-input.json`,
  `publish-input.json` — executed inputs carrying the final document
  `01a2ae72-ccfa-72aa-8633-388167925614` and gate approval
  `01a2ae72-ec45-782e-ae6e-0507dc2a6b96`.
- `compose.out`, `request-publish.out`, `gate-request.out`, `gate-decide.out`,
  `gate-readback.json`, `publish.out`, `documents-get.json` — the live outputs and read-backs.
- `risk-create-input.json`, `risk-create-evidence.md`, `risk-create.out` — the accepted T1
  project risk register row `01a2ae6b-f22b-7e3e-8b49-98a7aa2ce70b` created before the receipt.
- An earlier aborted compose of the truncated body (document
  `01a2ae71-2638-7221-8164-30bdb523b726`, gate approval `01a2ae71-6051-7c58-91a4-3699385695ca`)
  was refused 409 `output_incomplete`; it was never published and is superseded by the
  executed document above.


## Publication-time notes

- The published T1 body records the receipt as generated `2026-12-25T18:21:32Z` against the
  intermediate snapshot generated `2026-12-25T18:17:38Z`, which was the state at publication
  (document `01a2ae72-ccfa-72aa-8633-388167925614`, published `2026-12-25T18:25:06Z`). The
  pack's `docs/evidence/rework/T1.json` was subsequently re-probed at the final pinned snapshot
  (`generated_at` `2026-12-25T18:25:06Z`, `git_sha` `3d38a377cf`, generated `18:33:47Z`); the
  published body is immutable and is not edited here.
- The live `documents.publish` decision note recorded at the gate carries the literal
  placeholder `<compose-id>` as sent in `gate-decide-input.json`; the gate target itself is the
  correct document `01a2ae72-ccfa-72aa-8633-388167925614` (`gate-request-input.json`,
  `publish.out`). The saved input is left as sent rather than rewritten.
- The T10 act pack cited in the published body,
  `docs/evidence/rework/T10/2026-12-25-closure-review/`, is carried by PR #3697 (open, awaiting
  code-owner review), which must merge before this PR.

## 2026-12-26 U3.1/U3.3 re-probe note

The receipt `docs/evidence/rework/T1.json` was re-probed at the same installed snapshot
(`git_sha 3d38a377cf71c0afb8c06846e83e67f083e7143f`) after `acceptance/programme/T1.toml`
gained the behavioural declared-rules harness checks, `[[scenario]]`/`[[scope]]` coverage and
fresh keyed `docs/evidence/rework/T1/scenario-runs.json` receipts. It is green with 24 checks
and 0 failures; the published closure-review body remains immutable.
