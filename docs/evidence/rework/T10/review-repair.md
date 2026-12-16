# T10 Phase-G compliance review — delegation re-authoring repair (2026-12-16)

Unit #2890 (audit acceptance, batch D). The declared gate of T10 includes `T10-review`;
it failed on the 2026-12-16 snapshot because the live delivery contract's Phase-G compliance
review cited an unpublished delegation.

## Measured gap

Live reads (`reissue-live-project.json`, `reissue-live-contracts-before.json`,
`reissue-live-contract-before.json`, `reissue-live-review-before.json`):

- project `01a1d039-0d36-70c1-a5e8-f50956c5e3f9` is `active` at version
  19; `meta.reopen_decision_ref` is `01a2757d-d272-74c5-ba5e-0c063c799f5b`.
- live delivery contract `01a23ac9-731b-775b-932a-5722af121630` (version 2, requester
  `01a1cf1e-09dd-7580-99cc-de395f3e86cc`, title "Delivery contract — T10 SAFe cadence and MSP tranches (retrospective, U5a)") carried Phase-G
  review `01a23ac9-842c-7d91-8a16-cea18920d865` (level `consistent`), whose `evidence.delegation_ref` is `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.
- `documents.get` (`reissue-delegation-superseded.json`) shows `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` is `status: active`,
  `publishable: false`, `published_at: null` — superseded and unpublished in the 2026-12
  re-authoring.
- The published re-authored replacement is decision `01a2757d-d272-74c5-ba5e-0c063c799f5b`
  ("Standing delegation extension — the U5 programme rework (2026-11-21)", `category: decision`, `status: active`,
  `publishable: true`, published `2026-12-14T17:04:11.630730Z`), whose
  `meta.reauthor_of.document_id` is `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` (`reissue-delegation.json`).
  The project's live `meta.reopen_decision_ref` is `01a2757d-d272-74c5-ba5e-0c063c799f5b`, the same published decision the review now cites.
- The contract body carried no `delegation_ref` field (it carried the prose key `delegation` naming the old standing delegation); the body was preserved and `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b` was added.

`python3 scripts/verify-project.py --project T10` failed `T10-review`: "the live contract's
review's delegation_ref is missing or unpublished, or its level is non-conformant/irrelevant
without an active waiver".

## Attempted in-place repair — refused by the store's one-review rule

`architecture.reviews_record` on the same live contract is refused **409** ("the compliance
review: this delivery contract already records its one level"; one review per
`(tenant, project, contract)`, `record_review_tx` uses `ON CONFLICT DO NOTHING`, and the registry
exposes no review-update action), as measured on the sibling repairs. It was not re-attempted
here; the review cannot be rewritten in place.

## Governed repair — delivery contract re-issued under the published delegation

Following S00/S02/S06c, the T10 delivery contract was re-issued under the published delegation
and the unchanged Phase-G verdict (`consistent`) recorded on the new live contract. Every write used
`scripts/programme-record.py` with `review-repair.md` as its existing `--evidence` and a
read-back. All four steps exited 0; no refusal occurred.

| Act | Action | Actor | Input / output | Result / read-back |
|---|---|---|---|---|
| Re-issue contract | `architecture.contracts_request` (supersedes `01a23ac9-731b-775b-932a-5722af121630`, body preserved + `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b` + `revision_note` + `enacting_actions: [architecture.reviews_record]`, title reissued) | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | `reissue-contract-request-input.json` / `reissue-contract-request.json` (exit 0) | contract `01a28012-e26f-7e32-a2f9-c41bf4fa2df1` created draft v1; read back |
| Board decision | `architecture.board_decide` (`approved`, subject contract `01a28012-e26f-7e32-a2f9-c41bf4fa2df1`, board `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b`) | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | `reissue-board-decide-input.json` / `reissue-board-decide.json` (exit 0) | approval `01a28012-f2de-7fcb-922a-b55be7e2e31a`, status approved; board read back with `{"key":"conveyor-architecture-board"}` |
| Approve contract | `architecture.contracts_approve` (`If-Match 1`, approval `01a28012-f2de-7fcb-922a-b55be7e2e31a`, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`) | `conveyor-approver` (distinct from requester) | `reissue-contract-approve-input.json` / `reissue-contract-approve.json` (exit 0) | contract `01a28012-e26f-7e32-a2f9-c41bf4fa2df1` live v2; read back |
| Phase-G review | `architecture.reviews_record` on live contract `01a28012-e26f-7e32-a2f9-c41bf4fa2df1`, level `consistent`, findings/evidence preserved + `repoint`, `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b` | `conveyor-approver` | `reissue-review-record-input.json` / `reissue-review-record.json` (exit 0) | review `01a28013-1360-7410-8210-ad3ce8517c2b`; read back by `architecture.reviews_get` |

The superseded contract `01a23ac9-731b-775b-932a-5722af121630` reads `superseded` with `superseded_by_id = 01a28012-e26f-7e32-a2f9-c41bf4fa2df1`
(`reissue-verify-superseded.json`); its historical review `01a23ac9-842c-7d91-8a16-cea18920d865` remains on the superseded
row. The new live contract `01a28012-e26f-7e32-a2f9-c41bf4fa2df1` reads `live` v2 approved by
`01a1e8a7-8b23-76a9-9114-aafb95f7a545` under approval `01a28012-f2de-7fcb-922a-b55be7e2e31a` and its review `01a28013-1360-7410-8210-ad3ce8517c2b` reads
level `consistent` citing the published delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`; the list findings were preserved verbatim (only `evidence.repoint` records the re-issue)
(`reissue-verify-contract.json`, `reissue-verify-review.json`).

## Verification

A fresh read-only live snapshot was taken after the writes through the deployed
`conveyor-worker` pod binary (`conveyor snapshot --tenant nonagentic`, image digest
`sha256:548e51f5fa8e4137b3515e8980d9cd7f8aaf2239c9f58cf4f305cb8002f7d382`), manifest sha256
`ba7f04c53f57061287bce18c6af7eb28b7ee30a2f653654cac99d24a567aec81`, `git_sha` `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at`
`2026-12-16T18:02:57.221761+00:00`; its manifest is `reissue-snapshot-manifest.json`. It contains the
new contract and review above. Because this repair published no documents, the outputs index
beside the fresh data is the installed pack's `docs/design/docs/outputs.js`.

`CONVEYOR_SSH_KEY=$HOME/.ssh/strato-vps CONVEYOR_HOST=admin@100.81.177.99 python3
scripts/verify-project.py --project T10 --snapshot /tmp/batchd-snap/data --evidence-dir
docs/evidence/rework` wrote `docs/evidence/rework/T10.json`:
`T10: red — 19 checks, 4 failures, 0 warnings`
(output `reissue-verify-fresh-snapshot.txt`). `T10-contract` and `T10-review` both pass:

- PASS  T10-contract  contract 01a28012-e26f-7e32-a2f9-c41bf4fa2df1 approved by board decision 01a28012-f2de-7fcb-922a-b55be7e2e31a about this contract; approver 01a1e8a7-8b23-76a9-9114-aafb95f7a545 distinct from requester 01a1cf1e-09dd-7580-99cc-de395f3e86cc
- PASS  T10-review  review 01a28013-1360-7410-8210-ad3ce8517c2b (consistent) of the live contract cites the published delegation 01a2757d-d272-74c5-ba5e-0c063c799f5b

Remaining failures on the fresh snapshot (4, outside this repair):

- FAIL  T10-product  1 open P0 package(s): pi_plan_missing:tranche-15
- FAIL  T10-artefact-standard  4 mandatory artefact package(s) open: std-safe-epic-t10:T10, std-pmp-closure-review-t10:T10, std-pmp-project-brief-t10:T10, std-togaf-architecture-artifact-t10:T10
- FAIL  T10-rework  2 unresolved P0/P1 package(s): std-safe-epic-t10:T10 (P1), seed_live_drift:T10 (P1)
- FAIL  gate  the gate check 'T10-product' did not pass; the gate check 'T10-artefact-standard' did not pass; the gate check 'T10-rework' did not pass

These are shared open standards packages (`std-*`, `seed_live_drift`) and/or the existing held-open product/status checks present on the live record; no register, claim, shared script or other project's file was touched.

The installed snapshot at `docs/design/data` (manifest sha256
`4f03ce5aed258868d6ccd34385daada77308081e77884ad6ad45d0d5ef5fe34b`, `generated_at` `2026-12-16T14:38:59.448137+00:00`) predates
these live writes and still carries the predecessor contract and review; it lags the live record.
Verification therefore used the fresh read-only snapshot above. The published design pack will
carry the repaired rows at its next publish.
