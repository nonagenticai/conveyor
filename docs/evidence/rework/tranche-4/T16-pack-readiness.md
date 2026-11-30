# T16 — the v4 pack, re-based on the live record (readiness, 2026-11-28)

The lane's T16 pack was authored against the 2026-11-24 replay snapshot. That snapshot's rows
(artefacts `01a216d1-…`, documents `01a216d0-…`, baseline `01a216d0-f529…`) do not exist on the
live record, and the live record contradicts three of the pack's statements. This slice re-bases
the pack and adds the nine documents the v4 standard requires.

## What the live record carries (measured, snapshot `/tmp/t16-live`)

- manifest sha256 `24a03325fd72a895846035a2342a0a9812879962f05990e84f30d9b5f2069c3c`,
  generated `2026-11-28T20:09:34Z`; project T16 `01a1d039-0d38-76fb-9394-b75934d16fcd`,
  `closed`, version 10, last updated `2026-11-21T01:08:31Z`.
- Approved gates: charter `01a22212-3b9c-75a6-900b-8abcac2d1b27`, scope baseline
  `01a22212-4c27-7b38-bb6b-b49f6312ad9d` (gate `01a22212-4c2d-7679-be39-79b23ce064f9`), change
  `01a22212-637b-7b83-9d1d-75a7157e1ade`. **No delivery contract, no Phase-G review, no closure
  approval.**
- Seven architecture-artefact rows `01a22212/13-…`; thirteen published documents `01a21a13/17/18/22213-…`;
  one register change row; six accepted WBS deliverables; PI cadence `01a202a1-…`, refinement
  `01a202a2-…`, lesson `01a22211-c87c-797e-868c-0830442f078b`.
- The 2026-11-23 closure review `01a21a17-6427-71c1-af30-f74e08021058` claimed "the delivery
  contract is live with its Board decision and the Phase-G review is compliant" and cited an
  acceptance evidence `01a20a8d-…` that is **absent** from the live record.

## What the pack now does

- Every cited id is a live row (the re-base map is in this slice's assembly; the content checker
  refuses any id absent from the snapshot).
- The nine documents are authored: the four delivery documents, the four TOGAF A–D documents and
  the architecture-artefact index; `closure_review` is rewritten to the live truth (the 2026-11-23
  claim is named as superseded; the contract is *requested* and the Phase-G review *recorded* by
  this retrospective under delegation `01a1ff1f-…`; the absent acceptance evidence is named, not
  cited).
- The statements the live record contradicts are corrected: the charter/brief/evidence say
  `closed` at version 10 (not `active` at 11), the SoAW no longer "leaves the project active",
  and the delivery contract's approval paragraph no longer claims a closure approval that does
  not exist.

## Proof at this head

```
rework-content-check.py --project T16 --content docs/evidence/rework/tranche-4/rework-content-T16.json \
  --snapshot /tmp/t16-live/data --wsjf 10,8,7,8 --closes true
rework-content-check: T16 content is consistent with the facts      exit=0

rework-project.py --project T16 --content … --tranche-label "tranche 4" --dry-run
125 DRY acts; "record fixes: none in the content"; "card discharge: dry run over 4 card(s)"   exit=0
```

The dry run exposed a real defect and it is fixed in this slice: `rework-project.py` crashed in
the artefact-repair branch (`dict("dry-run")`) for any project whose live rows lack an instance
document, so no such project could be preflighted. The guard is one line plus its comment.

## The live act (not performed here)

```
CONVEYOR_SSH_KEY=… CONVEYOR_HOST=… PROGRAMME_RECORD_BIN=<schema-110 binary> \
SNAPSHOT_DATABASE_URL=<read-only primary URL> TENANT=nonagentic \
python3 scripts/rework-project.py --project T16 \
  --content docs/evidence/rework/tranche-4/rework-content-T16.json --tranche-label "tranche 4"
```

then the publisher (`publish-artefact-bodies.py`) and a second factory pass, as T14's live run
did; the receipt is `verify-project.py --project T16 --snapshot <post>` and must be green 18/18
with the `contract`, `review` and `closure-gate` checks now passing.
