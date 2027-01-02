Closes #<issue> <!-- unit work only; delete this line for a small fix -->

## What
<What changes, in one paragraph.>

## Why
<The problem or request this answers. Link the issue or report.>

## Track
- [ ] **Small fix** — docs, a typo, a link, a comment, or a test that asserts behaviour already
      present. No unit issue is required.
- [ ] **Unit work** — the `Closes` line above names the unit issue.

## Checks
- [ ] I ran the local gate for my change: `<command>` (docs-only: the design-pack checks).
- [ ] Every commit is signed off with `git commit -s`; the sign-off is mine.
- [ ] No credential, private hostname, private address or private infrastructure detail.
- [ ] **Ratchet delta** — a `docs/design/data/standards.js` change states its
      required due-absent count (before → after); no growth without a named re-baseline.
- [ ] **Architecture / data impact** — a change under `migrations/**` regenerates the data
      catalogue and the ERD (`python3 scripts/check-data-architecture.py --write`); an
      architecture change links the ADM artefact it updates. No row, no merge.

## Credit
Name and handle for `CONTRIBUTORS.md` (default: your GitHub handle). Write "no credit" to opt out.

<!-- Unit work: carry the issue's four artefacts below. The required `checks` context runs
scripts/ci/pr_contract.py over this body and the linked issue; a missing story, scenario, INVEST
row or unfilled DoD evidence cell fails the PR. Copy them from the issue verbatim. A small fix may
leave the artefacts empty. A PR that closes several issues repeats the four sections for each one, as
`###` headings under its own `## #<n>: <title>`; every closed issue is checked.
An urgent repair adds `Urgent-fix: <reason>` here and in the issue it closes, `Made-by: <agent role or name>,
session <id>`, `Urgent-review: <full head commit id> <link to the reviewer's comment>`, and a `## Undo`
section. The maker cannot be the reviewer (docs/plans/03-DELIVERY.md, Urgent repair). -->

## User story
<As a …, I want …, so that ….>

## Acceptance criteria
<!-- Copy the issue's Gherkin verbatim; every issue @verify id needs its own Scenario with
Given/When/Then. -->

```gherkin
@verify=<id>
Scenario: <name>
  Given <state>
  When <act>
  Then <outcome>
```

## Definition of ready
<!-- The six INVEST tests with this unit's own evidence at this PR head, never the template's
restatement. -->

- [ ] **Independent** — <no new blocked-by; the diff stays inside the unit's files>
- [ ] **Negotiable** — <the outcome is the issue's; the implementation was settled at delivery>
- [ ] **Valuable** — <the story's so that: the benefit or named gap this PR delivers>
- [ ] **Estimable** — <baseline main@sha and the files touched>
- [ ] **Small** — <the issue number, the files and the part count that keep this PR one unit>
- [ ] **Testable** — <the scenarios ran: command → result → sha>

## Acceptance evidence
Paste the exact gate at the PR head — command, result, SHA. No PR without a green local gate.

```
$ <command>
<result>
sha=<head>
```

## Definition of done
<!-- One row per BDD scenario in the linked issue. The command/test cell is the evidence cell; a
scenario with no row, or an empty evidence cell, is an open DoD item. The `Verify` cell carries
the issue's declared `Verify:` command verbatim — the checker compares it with the issue and
never reads the `Result` cell as a command (#3561). -->

| Scenario | Command / test | Result | SHA | Verify |
|---|---|---|---|---|
| `<@verify=id>` | `bash scripts/ci/tests/<harness>.sh` | `pass` | `<head sha>` | `bash scripts/ci/tests/<harness>.sh` |

- [ ] Every scenario in the issue has a row above, at this SHA
- [ ] The issue's acceptance gate is green at this SHA
- [ ] Tests named per part exist and ran; none skipped
- [ ] The issue's Definition-of-done checklist is satisfied
- [ ] No second PR exists for this issue

## Resume
- Branch: `<head branch>`
- HEAD: `<sha>`
- Next step: <exactly one, if this PR is not merged when the session ends>

## Risks / follow-ups
<Known risks, or "none".>
