# Package A — design review (2026-12-10)

Work package A (#2113) absorbs four closure-rework units: #2088 (closure carriers), #2096 (record
freshness), #2099 (SPEC-V2 decisions) and #2100 (standards artefacts and claim text). This P0 review
compares each unit's recorded design with the live tree at the claim commit `3ac99e69f2` on
`issue/2113-package-a-truths` (design baseline `main@f823ff9baa`), and dispositions every gap as
`refined` (the design changes, recorded in ADR 0029) or `accepted` (the live state stands, with a
reason).

Method: for each unit the **Design** subsections restate the deliverables the issue body names; the
**Live state** subsections record the exact command run and its observed result; the **Gaps**
subsections give one `- Gap:` line each, ending in a `Disposition:`. Every command below was run in
the worktree on 2026-12-10.

## #2088 — closure: every closure-review open item is carried

### Design

#2088 adds `scripts/closure-open-items.py` (a checker), `docs/evidence/closure-open-items.json` (a
seed ledger over the 66 published reviews that carry open items), and tightens
`bash scripts/ci/tests/closure_reviews.sh` so a review whose carrier map is empty fails. A carrier
is `issue #N`, `decision <id>` or `historical <reason>`.

### Live state

- `test -e scripts/closure-open-items.py` → absent; `test -e docs/evidence/closure-open-items.json`
  → absent.
- `bash scripts/ci/tests/closure_reviews.sh` → exits 0. It asserts the authored reviews are
  present, open with `# Closure Review` and carry a `## Open items` section; it checks no carrier.
- `git ls-files docs/evidence/standards-authoring/closure-review | wc -l` → `11` authored reviews on
  disk, against the 66 published reviews the design's ledger covers.

### Gaps

- Gap: the carrier checker and its seed ledger are absent, so P1–P2 are unbuilt. Disposition: accepted — the absence is the P0 baseline this review records; the build is the unit's own scope under #2088 and needs no design change.
- Gap: the design reads `docs/design/docs/output-*.html` for the published reviews, but that tree is generated build output (gitignored; 4 HTML files tracked) and cannot be read from a clean checkout. Disposition: refined — ADR 0029 (the carrier checker reads the 11 authored Markdown reviews plus the live `docs.js` index, never generated HTML).
- Gap: the design treats the authored and published reviews as one set; they are 11 and 66. Disposition: refined — ADR 0029 (the ledger keys on the authored review id and records the live document id only when a review is published).

## #2096 — record: the stale plans, snapshots and published outputs tell the truth

### Design

#2096 adds `scripts/ci/record-freshness.py` with the subcommands `--check-plans`,
`--reconcile-outputs`, `--require-output`, `--check-generated`, `--check-seeds`,
`--check-references` and `--check-hygiene`, plus `scripts/ci/tests/record_freshness.sh`. It sweeps
six plans named in the baseline and reconciles 102 live outputs against 165 committed pages.

### Live state

- `test -e scripts/ci/record-freshness.py` → absent; `test -e scripts/ci/tests/record_freshness.sh`
  → absent.
- `grep -rl '^status: planned' docs/plans/slices/*.md | wc -l` → `14` slice plans read
  `status: planned`, not the six the design names.
- `git check-ignore -v docs/design/docs/decisions/0029-package-a-truth-surfaces.html` →
  `docs/design/docs/` is gitignored; `git ls-files 'docs/design/docs/*.html' | wc -l` → `4` tracked
  pages. The 165-page figure is generated pack size, not tracked files.
- `grep -n 'rbuild' docs/plans/slices/S19-eval-builder.md` → lines 195 and 198 still carry
  `rbuild --` commands; line 70 marks only part of the block historical.

### Gaps

- Gap: the freshness checker and its test suite are absent, so FRESH.1–FRESH.7 are unbuilt. Disposition: accepted — baseline; the build is #2096's own scope.
- Gap: the design pins "six plans" and "102 outputs against 165 pages", but the live tree has 14 `planned` plans and the generated pack is gitignored build output. Disposition: refined — ADR 0029 (the sweep scope is the whole tracked plan set and the reconciler compares committed Markdown sources with the live `docs.js` index at run time, pinning no count).
- Gap: S19 still embeds `rbuild --` command lines at 195 and 198 beside the historical marker. Disposition: refined — ADR 0029 (the plan sweep repoints executable gate lines to the preflight workflow and leaves `rbuild` only inside the marked historical block).

## #2099 — spec: §15.2 open questions and D61–D63 are decided

### Design

#2099 adds `scripts/ci/tests/spec_v2_open_questions.py` and `docs/evidence/spec-v2-decisions.json`,
and amends `docs/SPEC_V2.md` so every §15.2 question carries a decision and D61–D63 are no longer
"proposed" only.

### Live state

- `test -e scripts/ci/tests/spec_v2_open_questions.py` → absent; `test -e
  docs/evidence/spec-v2-decisions.json` → absent.
- `grep -nE '\*\*D6[123]\*\*' docs/SPEC_V2.md` → D61 reads "proposed 2026-11-11"; D62 and D63 read
  "proposed 2026-11-16".
- §15.2 #6, #14, #15, #16, #18, #20 and #21 read *Open* (lines 2240–2283).

### Gaps

- Gap: the decision ledger and checker are absent and SPEC-V2 still reads open/proposed. Disposition: accepted — baseline; the amendment is #2099's build, and the decision set below is its recorded authority.
- Gap: the design pairs #21 with D61 as a joint decision (P3.1), but #21's own text resolves when D61 is accepted. Disposition: refined — ADR 0029 (#21 is recorded as resolved-by-D61, not an independent ledger row, so the checker's question set still equals the document's set).

## #2100 — standards: the Archi round-trip, publish-time dependency and claim text

### Design

#2100 records an Archi 5.10 XMI import under `docs/evidence/standards-authoring/archimate/`, carries
S08-R2 as a register row with its extract command, refuses a published asset whose `depends_on` is
unpublished, and adds `scripts/check-claims.py` with `scripts/ci/tests/standards_artefact_claims.sh`
over the S04, S03, S10-I3, S16 and S11-I2 claims.

### Live state

- `ls docs/evidence/standards-authoring/archimate/` → absent.
- `test -e scripts/check-claims.py` → absent; `test -e
  scripts/ci/tests/standards_artefact_claims.sh` → absent.
- `python3 scripts/model-artefacts.py --verify --help` → the CLI requires `--verify --project KEY`
  (arg parser at lines 3900–3909); a bare `--verify` is not a mode.
- `grep -rln 'parity_ids: PENDING-S0' docs/plans | wc -l` → `26` plans (every slice plus
  `01-CONTRACT.md`), and `python3 scripts/check-parity.py` → exits 0 with the native map present.
  `PENDING-S0` is not S04-only.
- S08-R2 exists at `docs/evidence/register-1483-apply.jsonl:28` with `review_at: 2026-12-15`, status
  open, and a response naming the trigger, but no extract command string.
- `grep -n 'depends_on\|publish' scripts/ci/tests/asset_authoring_register.sh` → only
  `@verify=AUTHORING-P1.1` and `AUTHORING-P1.2`; there is no publish-time dependency refusal.

### Gaps

- Gap: the Archi 5.10 import evidence directory is absent. Disposition: accepted — a third-party tool run is the unit's P1.1 scope and cannot be synthesised from the tree.
- Gap: the design's STD.1 command `python3 scripts/model-artefacts.py --verify` is not a tool mode. Disposition: refined — ADR 0029 (the import is verified with `--verify --project S08`, and the acceptance command is corrected).
- Gap: S08-R2 names its trigger and review date but no extract command. Disposition: refined — ADR 0029 (the row must carry the three-consumer extract command verbatim).
- Gap: the design attributes `PENDING-S0` to S04 alone, but 26 plans carry it and `check-parity.py` passes. Disposition: refined — ADR 0029 (the pending-parity check spans every slice plan and resolves at S00, which publishes `parity/parity.yaml`).
- Gap: the publish-time `depends_on` refusal is unbuilt; the asset test carries only AUTHORING-P1.1 and AUTHORING-P1.2. Disposition: accepted — baseline; T17's publish check is #2100's P2 scope.
- Gap: `scripts/check-claims.py` and its test are absent, so P3's five claim checks are unbuilt. Disposition: accepted — baseline; P3 is #2100's own scope.

## SPEC-V2 decision set — accepted (2026-12-10)

The review accepts the SPEC-V2 decision set that #2099 will apply. This section is the decision of
record for the P0 slice; the amendment to `docs/SPEC_V2.md` is #2099's build.

Accepted: D61 (executor seam; external runtime deferred), D62 (MSP programme definition and benefits
realization), D63 (TOGAF ADM as an artefact-typed architecture capability), and §15.2 #6 (first job
set — IT development and operations, D48).

Deferred, each with its trigger:

| Question | Disposition | Trigger |
|---|---|---|
| #14 tenant asset authoring — first wave | deferred | T17 decides the first asset types, review depth and setup-project type |
| #15 w2v migration order | deferred | `docs/SPEC_LEGACY_KAG.md` decides the first stage and live-rewrite coexistence |
| #16 programme shared-config keys | deferred | T1 authors the first key set |
| #18 `mlx-api` consolidation | deferred | the w2v migration (`docs/SPEC_LEGACY_KAG.md`) decides the owning repo and rewrite order |
| #20 `discovery` :8807 build slice | deferred | the discovery slice decides which slice builds the service and the first job bound to it |

#21 (runtime split with the agent platform) is resolved by D61's acceptance; it is not an
independent decision.
