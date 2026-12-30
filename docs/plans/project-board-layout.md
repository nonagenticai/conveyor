# Project board layout — GitHub Projects v2 projection of the work-package lineage

**Status:** implemented projection and sync path (issue #3830) supporting ADR
[`0043-work-package-pr-lineage.md`](../decisions/0043-work-package-pr-lineage.md) Decision 2 and
open owner decisions 1 and 4 · Date: 2026-12-26.

This document describes what a conveyor project board shows, where every field value comes from,
how the idempotent sync works, and the exact token/permission the owner must grant before the
scheduled sync can create or update a board. The board is an **observable derived view** — it is
never closure authority and a field edit on the board never writes programme state.

## 1. Board topology

| Mode | Boards | Name | When |
|---|---|---|---|
| `projects` (**default**, ADR 0043-1 owner decision) | one Projects v2 board per conveyor `project` | `<project key> — <project name>` | `project_board.py --mode projects` (the CLI and workflow default) |
| `programme` (alternative, explicit dispatch choice) | one board for the whole programme, grouped by project | `conveyor programme` | `project_board.py --mode programme` |

The **workflow** defaults to `projects`: its daily `schedule` and the `workflow_dispatch`
`mode` input default both run `--mode projects`, per the recorded owner answer ADR-0043-1
(2026-12-27: "One Projects v2 board per project"). `mode: programme` stays an explicit dispatch
choice that maintains the single `conveyor programme` board (org project #2, 294 work
packages); the CLI default (`--mode projects`) matches.

A board is named `<project key> — <project name>`; when the project name already starts with the
key (for example `ARCH-BIZ — Phase B …`), the key appears once: `ARCH-BIZ — Phase B …`.

Every board is **private**. The sync refuses to write to an existing board whose Projects v2
`public` flag is true (`PUBLIC_BOARD_REFUSAL`); `createProjectV2` creates a private board, and
the workflow never calls anything that would publish one.

The items of a project board are that project's WBS `work_package` nodes only; another project's
work packages, issues and PRs are excluded. On the programme board every item is the same
work-package row with the `Project` field set, and `groups` carries the per-project counts.

## 2. What a board shows

```
project (key, tranche, state from the record)
  └── work package (WBS `work_package` node: id, title, state)
        ├── delivery PR (number, link, merged, merge SHA, author)  ── the work package is one PR
        ├── anchor issue (label `work-package` + `wp:<uuid>`)
        └── task issues (label `task` + `wp:<uuid>`, nested under the anchor)
```

- One board **row** is one work package. Its GitHub object is the anchor issue when one exists,
  else the delivery PR, else — for a planned work package with no GitHub object yet — a **draft
  issue** item titled `<project> · <wp8> · <work package title>` and keyed by its WBS id. The
  work package is never dropped from the board because its GitHub object does not exist yet.
- Task issues attach to the anchor issue as native GitHub sub-issues; the projection reports
  their count and numbers on the item (`Tasks`, `tasks[].parent`), not as extra rows.
- `State` is exactly the `scripts/ci/work_package_lineage.py:project_board` derivation — the
  single status rule of ADR 0043 — so the board cannot disagree with the lineage contract.
- `Status` is the native Projects v2 single-select lane (`Todo`, `Ready`, `In Progress`, `QA`,
  `Done`), derived from the same `State` and merged fact by
  `work_package_lineage._board_status` — one derivation, no second source.

## 3. Fields

`project_board.py` extends the lineage projection's fields with `PR link`, `Owner` and
`Acceptance`. Every value is derived from the programme record (`docs/design/data/msp.json` +
`programme.json`), the A3 re-derived plan (`docs/plans/architecture/a3-remediation-plan.json`) and
GitHub issue/PR facts; when no source exists the field is **null**, never invented.

| Field | Projects v2 type | Source |
|---|---|---|
| `Project` | text | project `key` (the record) |
| `Tranche` | number | project tranche (`meta.tranche`, `tranche`, or `tranche_id` → `programme_tranche.number`) |
| `Work package` | text | WBS `work_package` node UUID |
| `Delivery PR` | number | the work package's delivery PR number (lineage `delivery.pr_number`) |
| `PR link` | text | the delivery PR URL (`html_url`, else `https://github.com/<repo>/pull/<n>` when `--repo` is given); null when there is no PR |
| `State` | single select | lineage `project_board`: `Ready`, `In delivery`, `Blocked`, `Accepted`, `Cancelled` — see §4 |
| `Status` | single select | native Projects v2 lane derived from `State` and the merged fact by `work_package_lineage._board_status`: `Todo` (GREEN, "This item hasn't been started"), `Ready` (GRAY, "These items have fully met their DoR"), `In Progress` (YELLOW, "This is actively being worked on"), `QA` (GRAY, "These items are ready for QA"), `Done` (PURPLE, "This has been completed") — see §4; the sync ensures every board carries exactly these five options |
| `Owner` | text | first non-empty of: WBS node `owner`/`owner_login`/`owner_handle`, node `meta.owner`, project `owner`/`owner_login`/`owner_handle`, project `meta.owner`, delivery PR author (`user.login`); null otherwise. `owner_source` records which source produced it |
| `Acceptance` | text | WBS node `acceptance` statement (joined) and/or `<evidenced>/<total> scenarios` from the WBS `scenarios` list (A3 plan) and the PR Definition-of-done evidence, followed by the scenario ids when there is no statement; null when neither source exists. Detail in the item's `acceptance` object |
| `Merge SHA` | text | `merge_commit_sha` of the merged delivery PR; null otherwise |
| `Scenarios` | text | `<evidenced>/<total>` from the PR Gherkin scenarios and filled DoD evidence rows (lineage `scenarios`) |
| `Tasks` | number | count of task issues (`label: task` + `wp:<uuid>`) for the work package |

## 4. State derivation (never invented)

`State` is `work_package_lineage.project_board`'s `_board_state`, in this order:

| WBS node / prerequisite / PR | `State` |
|---|---|
| node `status = accepted` | `Accepted` |
| node `status = cancelled` | `Cancelled` |
| any `needs` prerequisite work package is not `accepted` (or absent) | `Blocked` |
| no delivery PR | `Ready` |
| delivery PR merged, node not yet `accepted` (merge receipt outstanding) | `Blocked` |
| delivery PR open | `In delivery` |

Over the committed A3 plan with no PRs, each work package is `Accepted` when its plan node is
accepted, `Blocked` while a `needs` prerequisite is not, and `Ready` otherwise (PB.8 derives the
same states from the plan). The board shows no `In delivery` or `Cancelled` state until
GitHub/record facts say so.

`Status` is a pure function of `State` and whether the delivery PR is merged — the `State`
vocabulary is unchanged, so existing consumers do not change:

| `State` / PR fact | `Status` |
|---|---|
| `Ready` (no delivery PR, no unaccepted `needs` prerequisite) | `Ready` |
| `In delivery` (an open, unmerged delivery PR linked to the work package) | `In Progress` |
| `Blocked` with a merged delivery PR (WBS node not yet `accepted`) | `QA` |
| `Accepted` | `Done` |
| `Blocked` by an unaccepted `needs` prerequisite (no merged PR), or `Cancelled` | `Todo` |

A delivery PR links to its work package by a `wp:<uuid>` label, the Programme `Work package`
row, a `wp/<project-key>-<wp8>-<slug>` branch prefix (matched on `wp8` against the project's
work-package ids), or a closing anchor issue (`Closes #<n>`) carrying `wp:<uuid>`. The lineage
contract's own identity rule (a work-package PR carries its `wp:` label or Programme row) is
unchanged; the board never invents a label on GitHub.

## 5. Idempotent sync

`python3 scripts/ci/project_board.py --sync --repo nonagenticai/conveyor [--mode projects|
programme] [--project KEY] [--dry-run]`:

1. reads issues and PRs from GitHub (`gh api --paginate --slurp`, issues and PRs normalised to the
   lineage shapes), or from `--issues`/`--prs` files when supplied;
2. projects the record + A3 plan (`--record`, `--plan`) through `work_package_lineage.project_board`;
3. for each board, queries the owner's existing Projects v2 boards by title, reads the existing
   project's fields and items (`projectsV2` / `projectV2` GraphQL), and builds the plan with
   `build_sync_plan`;
4. applies only the difference, in this order, through GraphQL:
   - `createProjectV2` (owner scope) when the titled board does not exist;
   - `createProjectV2Field` for each missing field (`State` with its five lineage options and
     `Status` with `Todo`/`Ready`/`In Progress`/`QA`/`Done`);
   - `updateProjectV2Field` when an existing `Status` single-select is missing an option or
     carries a different option name/colour/description: the mutation writes the complete five
     options (this applies to both `--mode projects` and `--mode programme` boards, including a
     board whose default Status is only Todo/In Progress/Done). Updating a single-select's
     options wipes that field's existing item values on GitHub (measured 2026-12-27 on board
     #82), so the plan records the intended Status per item first and re-applies every desired
     item's `Status` (and restores an extra item's existing `Status`) with
     `updateProjectV2ItemFieldValue` after the option update;
   - `addProjectV2ItemById` for a work package with an anchor issue (`contentId` from REST
     `repos/<repo>/issues/<n>`) or delivery PR (`repos/<repo>/pulls/<n>`);
   - `addProjectV2DraftIssue` for a work package with no GitHub object;
   - `updateProjectV2ItemFieldValue` for each changed value (`text`, `number`, or
     `singleSelectOptionId`), including `Status` beside `State` and every Status value re-applied
     after an option update;
   - `clearProjectV2ItemFieldValue` when a value became null.

Idempotency: a second run over the state the first run produced returns `changed: false` and an
empty mutation list. Stale extra items on a board are listed under `changes.extras` and **never
deleted**. A field with the wrong data type or a non-Status single-select field missing a required option
(for example `State` without `Cancelled`) is an unresolved error: the plan reports `errors` and
exit code 1 and the sync applies nothing for that board. An incomplete `Status` single-select is
reconciled with `updateProjectV2Field` instead, and its item values are re-applied afterwards. `--dry-run` prints the same plan without writing (the human-maintained-board fallback
of ADR 0043 open decision 4).

Offline plan helper: `project_board.py --sync-plan --board-file board.json [--existing state.json]
[--project-id PVT_…]` prints `build_sync_plan`'s JSON without network access.

## 6. Workflow and token permissions

`.github/workflows/project-board.yml` runs the sync on a daily `schedule` and on
`workflow_dispatch` (inputs: `mode` = `projects`|`programme` — default `projects`, `project` =
optional key or empty for all, `dry_run` = boolean). It checks out the default branch,
materialises the design-pack snapshot (`scripts/ci/install-design-pack-data.sh
refs/heads/design-pack-data`) for the record half, and runs the sync as `GH_TOKEN`.

**Token route.** The sync job prefers a short-lived token minted from the ci-bot GitHub App
through `actions/create-github-app-token` (`secrets.CI_BOT_APP_ID` /
`secrets.CI_BOT_APP_PRIVATE_KEY`), scoped to `permission-organization-projects: write` (the
action's name for the organisation Projects permission; a bare `permission-projects` input is
not a valid action input and GitHub's token endpoint rejects it) plus the repository
permissions `scripts/ci/project_board.py` calls: `permission-contents: read`,
`permission-issues: read`, `permission-pull-requests: read`. When the App secrets are absent or
the mint fails it falls back to the repository secret `PROJECT_BOARD_TOKEN`; when neither is
available **the workflow fails closed** and prints exactly what to grant, and it creates and
mutates no board. The Actions `GITHUB_TOKEN` **cannot** manage organisation Projects v2 boards
— do not substitute it.

**Mode default.** The workflow's `schedule` and the `workflow_dispatch` `mode` input default to
`projects` (ADR-0043-1: one Projects v2 board per conveyor project), so the daily sync maintains
one private board per project. `mode: programme` stays an explicit dispatch choice that
maintains the single `conveyor programme` board (org project #2, 294 items); the CLI default
(`--mode projects`) matches.

The owner must grant a token or App installation carrying **organisation Projects read/write**:

| Route | Required permission / scope |
|---|---|
| GitHub App (preferred) | the ci-bot App installed on `nonagenticai` with Organization permission **Projects: Read and write**; repository permissions **Issues: Read**, **Pull requests: Read**, **Contents: Read**; repository secrets `CI_BOT_APP_ID` and `CI_BOT_APP_PRIVATE_KEY` |
| Classic PAT | scopes `project` and `read:org` (plus `repo` for a private repository's issues/PRs). The account also needs organisation permission to create projects (`viewerCanCreateProjects: true`) |
| Fine-grained PAT | Organization permission **Projects: Read and write**; repository permissions **Issues: Read**, **Pull requests: Read**, **Contents: Read**; organisation approval for the token |

If a board must be created and the token reports `organization(login).viewerCanCreateProjects`
false, the sync exits 2 with the owner-permission refusal naming the required grant and creates
nothing. A GitHub App installation token reports `viewerCanCreateProjects: false` even with the
organisation Projects permission (it is not an organisation member), so the check applies only
to the `createProjectV2` path; an existing board is updated with the Projects write permission
alone.

**Live state, 2026-12-27:** the 80 per-project boards (one per A3 project, `<project key> —
<project name>`, all private, 11 custom fields each) were created by the operator-token sync run
(`python3 scripts/ci/project_board.py --sync --mode projects --token-env GH_TOKEN`): 80 boards,
3,312 mutations (80 `createProjectV2`, 880 `createProjectV2Field`, 289 `addProjectV2ItemById`,
5 `addProjectV2DraftIssue`, 2,058 `updateProjectV2ItemFieldValue`), 0 errors. A second
`--mode projects --dry-run` after creation reports every board `reuse` with 0 mutations. The
`conveyor programme` board (org project #2, 297 items) and `conveyor system roadmap` (#1, 271
items) are unchanged. The owner added Projects permissions to all GitHub Apps installed on
conveyor on 2026-12-27, so the ci-bot App token can hold `projects: write` and sync the existing
boards (an App installation token reports `viewerCanCreateProjects: false`, so creating a missing
board stays an operator-token step). A `workflow_dispatch` with `dry_run=true` is the read-only
check of the App token path.

**Read-only capability check, 2026-12-26:** `gh api graphql` (operator token scopes `admin:org`,
`project`, `repo`, `workflow`) showed organisation `nonagenticai` has 1 private Projects v2 board
(`conveyor system roadmap`, #1, 271 items), repository `nonagenticai/conveyor` has 0 repository
Projects v2, and the operator account reports `viewerCanCreateProjects: true`. No board was
created or modified by the unit that added this document.

**Fallback (ADR 0043 open decision 4):** without a token, produce the projection offline and
maintain the board by hand from it; no scheduled write happens. `docs/design/data` is a
gitignored build output (`.gitignore`: `/docs/design/data/*` — only `actions.json` and
`issues.json` are tracked), so on a fresh checkout either materialise the snapshot first:

```bash
bash scripts/ci/install-design-pack-data.sh refs/heads/design-pack-data
python3 scripts/ci/project_board.py --record docs/design/data \
  --plan docs/plans/architecture/a3-remediation-plan.json --json > board.json
```

or project the committed A3 plan alone (`docs/plans/architecture/a3-remediation-plan.json`
carries the 80-project / 14-tranche / 294-work-package skeleton; the record-only `acceptance`
statement and explicit owner fields are then absent):

```bash
python3 scripts/ci/project_board.py --plan docs/plans/architecture/a3-remediation-plan.json --json > board.json
```

`--record docs/design/data` without `msp.json` fails closed with exit 2 naming the
`install-design-pack-data.sh` prerequisite and the `--plan` alternative.

## 7. Commands and harness

```bash
# one project, offline fixtures
python3 scripts/ci/project_board.py --record scripts/ci/tests/fixtures/project_board/record.json \
  --plan scripts/ci/tests/fixtures/project_board/plan.json \
  --issues scripts/ci/tests/fixtures/project_board/issues.json \
  --prs scripts/ci/tests/fixtures/project_board/prs.json \
  --repo nonagenticai/conveyor --project T1 --json

# the committed A3 plan (80 projects, 14 tranches, 294 work packages)
python3 scripts/ci/project_board.py --plan docs/plans/architecture/a3-remediation-plan.json --json

# programme board alternative
python3 scripts/ci/project_board.py --plan docs/plans/architecture/a3-remediation-plan.json --mode programme --json

# sync plan only (no network); live sync requires PROJECT_BOARD_TOKEN
python3 scripts/ci/project_board.py --sync --repo nonagenticai/conveyor --dry-run

# read-only check of the App token path (projects is the workflow default)
gh workflow run project-board.yml --ref main -f dry_run=true

# the explicit programme-board alternative (the single conveyor programme board)
gh workflow run project-board.yml --ref main -f mode=programme -f dry_run=true

# the offline harness (PB.1–PB.14)
bash scripts/ci/tests/project_board.sh
```

The harness is `scripts/ci/tests/project_board.sh` (fixtures under
`scripts/ci/tests/fixtures/project_board/`). It is pure and offline: it does not create or touch a
live GitHub Project. **CI wiring:** `.github/workflows/project-board.yml` runs the harness in its
`fixtures` job on `pull_request` (path-filtered to the files the harness guards), on schedule and
on dispatch; the local `early-gate.sh` fixture-registry entry lands with the gate-wiring lane.
`docs/design/data` is not in git (build output, `install-design-pack-data.sh` materialises it);
the harness needs only the committed fixtures and the committed A3 plan, and the workflow
materialises the snapshot before its sync step.
