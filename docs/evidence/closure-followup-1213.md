# Closure follow-up — #1213 governance-log fixpoint

Closure-followup evidence for closed issue **#1213** ("architecture: waivers are first-class,
discouraged, and visible in the governance log"), recorded by **#3367**. Static-provable facts
were measured read-only on 2026-12-22; the live fixpoint sequence is not runnable under
static-only validation and is recorded as missing, not invented.

## Source issue and merge

| Fact | Value | Source |
|---|---|---|
| Issue | #1213 (closed) — the unchecked DoD row is line 182: `- [ ] The fixpoint runs: audit → publish → build-docs → publish → re-audit.` | closed #1213 record |
| PR | #1230 "#1213 architecture: waivers are readable, time-boxed and evidenced in the governance log" | PR #1230 |
| PR head | `e8c1cedfb5dfd67168e17bd3c2c9e1c6cf75115f` | PR #1230 `headRefOid` |
| Merged | 2026-12-02T11:11:04Z, merge commit `ff17be3f2a81c403f73fcc58eb4a9445d1498f74` | PR #1230 `mergedAt` / `mergeCommit` |
| Fixpoint scripts | `scripts/audit-programme-conformance.py`, `scripts/publish-record.py`, `docs/design/scripts/publish-standards.sh`, `docs/design/scripts/build-docs.py`, `scripts/generate-standards.py` | committed tree |

## Static-provable state (measured 2026-12-22)

Measured in the worktree at head `03f7eeb2cdd0d07272472eb83dd9d3de35eac31f` (a merge of
`origin/main` `0dac9c8864d3883ff3784bea8bc9f2ce9a45bdb9` plus the lane commits).

### The category check

Measured earlier on this lane, the named check exited 1 on the tree's snapshot:

```
$ python3 scripts/generate-standards.py --check-category architecture-governance-log
check-category architecture-governance-log: std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac: composition refused (UNKNOWN_SUBJECT): the snapshot carries no capability with key or id '01a1d039-0d24-7d16-ae52-4841e96ccfac'
exit 1
```

The static cause in the committed code:

- `scripts/generate-standards.py:build_subjects()` synthesizes one
  `capability` subject whose `id` and `key` are the programme id `01a1d039-0d24-7d16-ae52-4841e96ccfac`.
- `scripts/compose-artefact-bodies.py:pick_subject()` handled only `programme`,
  `tranche` and `project`; a `capability` subject fell through to `return None`, and `compose()`
  aborted `UNKNOWN_SUBJECT`.

**Static fix applied in this lane (2026-12-22):** `pick_subject()` now carries a `capability`
branch that mirrors the generator's synthesized subject (id/key = programme id, title
"Architecture capability — <programme name>") and `--subject-kind` accepts `capability`;
`scripts/ci/test_compose_artefact_bodies.py` covers the capability composition and the unknown
capability refusal. At the fixed head the category check passes on the tree's snapshot:

```
$ python3 scripts/generate-standards.py --check-category architecture-governance-log
check-category architecture-governance-log: ok (1 instance(s))
exit 0
```

### Published record on `design-pack-live` (read-only GitHub API)

Read from ref `design-pack-live` at `f2bd2d99bce6a4073fd2fc4b360fc864fda162d2`:

| Field | Value |
|---|---|
| Published page | `docs/design/docs/standards/std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac.html` (4,936 bytes; title "Architecture Governance Log — Architecture capability — conveyor buildout"; Waivers section reads "None recorded — 0 waivers for this capability") |
| Published record | `docs/design/data/standards.json`: `generated_at` 2026-12-21T08:18:20Z, `git_sha` `6f9428ac72bdeaf2eb153f92f6740631bf70af45` |
| Governance-log artefact | `std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac`, `package_key` `...:PLATFORM`, **status `partial`**, `due_state` `due` |
| Section states | `Decisions` evidenced; `Reviews` evidenced; `Waivers` **absent** — missing `No row or document satisfies 'Waivers'` |

So the published record does not currently satisfy the category's evidenced requirement.

## The fix (2026-12-24)

The standard's own skeleton for `architecture-governance-log` names an explicit absence as a valid
Waivers body ("The record the section derives from, or an explicit absence"), and the published
governance-log document carries the honest empty state "None recorded — 0 waivers for this
capability". The Decisions and Reviews sections already took a `documents` source matching the
published governance-log document; the Waivers section only had the `waiver_status` computed
source, whose explicit-absence row T0-REC.3 correctly refuses as evidence.

The fix adds the same published-document source to the Waivers section in
`seed/output-standard.json` (`templates.architecture-governance-log.sources.Waivers`):

```json
{"kind": "documents", "file": "artefacts.json", "pointer": "/documents",
 "match": {"category": "architecture-governance-log", "scope": "programme"}}
```

No waiver was created and no evidence rule was excepted: T0-REC.3 still refuses explicit-none
rows (its test passes unchanged), and the Waivers section is evidenced by the published
governance-log document carrying the `Waivers` heading. After the seed change the artefact reads
**status `evidenced`** with `Decisions evidenced`, `Reviews evidenced`, `Waivers evidenced`.

## Fixpoint run — 2026-12-24

Run in the worktree of branching base `main@e74eb6e876` with the installed `design-pack-live`
bundle `491fd083dc27cadadc7117ee4d38d278d76e93cf` (snapshot manifest `git_sha`
`266bb7ac392a68036c5d448cc03b604bf4a7c1c3`, `generated_at` 2026-12-24T09:27:52.722495+00:00) and
`seed/output-standard.json` sha256
`b73d2afa45f06c8e0f0b9136396b9d915ab343dc5b6cb2cb19dfae5b52a489b2`; step outputs captured from
the commands below.

| Step | Command | Exit | Output |
|---|---|---|---|
| 1. audit | `python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --outputs docs/design/docs/outputs.js --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --rework-out /tmp/fix1213/rework-1.json` | 0 | `wrote 158 rework packages (158 open, 0 suppressed, 0 duplicates folded)` after the fix; the unfixed pack wrote 159 open packages including `std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac:PLATFORM` |
| 2. publish | `bash docs/design/scripts/publish-standards.sh` | 0 | `repin-manifest: 2251 entries, 0 changed`; `standards.json` sha256 `33530839ba622cf276bee5b9bcc8276e1dd3e77d31a96c6dbe237441262dcc94`; governance-log artefact status **evidenced**; page `std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac.html` sha256 `725453b61c8a5bda7cd68861db24eb015abfe073e6aba21ca6c7b75b6b2795b3` |
| 3. build-docs | `python3 docs/design/scripts/build-docs.py` | 0 | `build-docs: 2332 documents -> docs/design/docs` |
| 4. publish again | `bash docs/design/scripts/publish-standards.sh` then `python3 scripts/publish-record.py --out /tmp/fix1213/served --snapshot docs/design/data --outputs-dir docs/design/docs` | 0 / 0 | `repin-manifest: 2251 entries, 0 changed`; `publish-record: 2812 artefacts, required absent 31, generated_at 2026-12-24T15:57:56.749653+00:00, git_sha b57b7f74fcd8` |
| 5. re-audit | the step-1 audit command with `--rework-out /tmp/fix1213/rework-2.json` | 0 | `wrote 158 rework packages (158 open, 0 suppressed, 0 duplicates folded)`; `rework-2.json` carries 158 packages and **no** `architecture-governance-log` package (the key is resolved) |
| 6. check-category | `python3 scripts/generate-standards.py --check-category architecture-governance-log` | 0 | `check-category architecture-governance-log: ok (1 instance(s))` |

The published `design-pack-live` ref (currently `491fd083dc27cadadc7117ee4d38d278d76e93cf`,
the same form as the observed `f2bd2d99bce6a4073fd2fc4b360fc864fda162d2` earlier) is rebuilt by the
`design-pack-publish` workflow on the PR merge; the step-2/4 outputs above are the local fixpoint
run producing the same record from the installed snapshot and the patched seed.

## Status

`@verify=CF-1213.1` — **PASS**: the static capability composer fix and the published-document
Waivers source make the governance-log artefact `evidenced`; the fixpoint
audit → publish → build-docs → publish → re-audit ran with every step exit 0, the re-audit reports
158 open packages with no `architecture-governance-log` package (resolved), and
`check-category architecture-governance-log` exits 0 (`ok (1 instance(s))`).
