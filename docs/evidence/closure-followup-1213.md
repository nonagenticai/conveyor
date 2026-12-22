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

## Missing live evidence — CF-1213.1 is blocked

The required fixpoint sequence **audit → publish → build-docs → publish → re-audit** against a
live published record was not run and cannot be run in static-only validation (the publish path
needs the live database snapshot/`conveyor` binary and the leased `design-pack-live` ref update;
the fix also needs the capability composer/publisher extension above). Missing:

1. Every step's output and sha for the fixpoint: audit (`scripts/audit-programme-conformance.py`)
   exit 0, publish (`scripts/publish-record.py` / `docs/design/scripts/publish-standards.sh`)
   exit 0, build-docs (`docs/design/scripts/build-docs.py`) exit 0, second publish exit 0, and
   re-audit exit 0 reporting the `architecture-governance-log` package resolved.
2. A published governance-log document on `design-pack-live` at a head carrying the capability
   publisher fix (the `pick_subject()` capability branch committed on this lane, which makes
   `python3 scripts/generate-standards.py --check-category architecture-governance-log` exit 0
   on the static snapshot), with the step outputs/shas recorded here.
3. The live deployed revision/digest and snapshot the fixpoint ran against.

## Status

`@verify=CF-1213.1` — **BLOCKED**: the earlier static check-category refusal, the published
record's partial state and the static capability fix in `pick_subject()` are recorded; the live
audit → publish → build-docs → publish → re-audit fixpoint outputs and shas are missing and
cannot be produced statically.
