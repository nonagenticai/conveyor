# P0 output re-authoring and provenance re-measure — 2026-12-25 (#3330)

## Problem

`docs/evidence/rework/P0/2026-12-16-outputs-provenance.json` (measured 2026-12-22 against bundle
`4d317d19c9`) failed `test_audit_p0.py` P0.2: P0's published pack carried outputs owned by the test
identity `FR Test`, and one tranche-1 review page was thin (116 words). The fresh live read
(2026-12-25) found four `FR Test` outputs: `01a27955-12d1-739e-a0cb-12ec4b80819b` (tranche 14
review), `01a29783-8ccc-722c-acdf-0780c3a02efe` (tranche 10 addendum), `01a29792-4362-726f-bdb3-8c7a9d1eb9dc`
(tranche 1 review, thin) and `01a29a56-7c1e-765f-a5d1-26d1741f3d59` (tranche 16 review).

## Live record changes (governed path)

- `01a27955`: an owner (`georgiedekker`) re-authored successor `01a27af6-cab5-745c-bb7d-a94bac975291`
  was already published (2026-12-15 batch); the superseded source was unpublished with
  `documents.update {"publishable": false, "_version": 1}` (version 2, read back publishable false).
- `01a29783` -> `01a2ace0-f552-7749-9939-282e4ed355b7` (approval `01a2ace1-1c9c-7cea-8bfa-347d7f506567`)
- `01a29792` -> `01a2ace1-3562-7486-a694-a13760f0a4b7` (approval `01a2ace1-56e9-7677-ae15-bddb8961cb72`);
  authored body `body-01a29792-4362-726f-bdb3-8c7a9d1eb9dc.md` (308 words) recovered from the live
  tranche-1 row and the current measured coverage, validated with `--validate-recover`.
- `01a29a56` -> `01a2ace1-6cb4-749c-b896-cc6487aebc65` (approval `01a2ace1-8bff-729d-9bec-30855610e32b`)
- Commands: `scripts/reauthor-outputs.py --only-file ... --recover recover.json --receipt ...`;
  `scripts/decide-gates.py --receipt ... --out ...` (designated approver `conveyor-approver`);
  `scripts/publish-reauth.py --receipt ... --out ... --actor-id 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`.
  `publish-reauth.py` unpublished each superseded source after publishing its successor.
  Receipts: `reauth.json`, `decisions.json`, `publish.json`, `reauth.json.evidence.md` (this dir).

## Bundle rebuild (local only — NOT pushed)

`docs/design/scripts/publish-data.sh --data-only` against a read-only tunnel to the live primary,
with the origin/main-equivalent binary: bundle commit
`691b57a1cfee4ee1a1e35945c4c59365fa56dda9` (2,225 outputs, migration 289, git_sha `e1da7b1dc8`,
generated_at 2026-12-25T11:08:50Z). The push to `refs/heads/design-pack-data` and the
`design-pack-publish` dispatch are deferred to the next session.

## Re-measure

`docs/evidence/rework/P0/2026-12-16-outputs-provenance.json` re-measured from the rebuilt pack:
211 P0 outputs, with_gate 211, with_commit 211, placeholders 0, test_identity_owners 0, thin 0,
retrospective 90. `docs/evidence/claims.json` intake added 9 derived UNPROVEN rows for outputs
published since the committed ledger (3 re-authored successors here, 6 from the #3654 lane's live
SAFe outputs).
