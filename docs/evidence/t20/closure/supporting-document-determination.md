# T20 — supporting-document determination (issue #3142, T20P2.2)

- Project: T20, track `v2`, output-standard class `v2-built` (first-match-wins: `when` = `{"track": "v2"}`)
- Output standard: version 7 in the materialised snapshot `origin/design-pack-live@b0644595`
  (snapshot `git_sha` `e78c8420f0bb5b77ac24e4b775b0c00302233699`).
- Applicable class `now` set (17 categories): `project-brief`, `evidence`, `inception-analysis`, `architecture-analysis`, `architecture-design`, `architecture-artifact`, `statement-of-architecture-work`, `delivery-contract`, `compliance-review`, `project-wbs`, `project-baseline`, `project-registers`, `change-control`, `user-stories`, `acceptance-criteria`, `definition-of-ready`, `definition-of-done`
- Applicable class `closure` set: `closure-review`
- Project `meta.expected_outputs`: identical 17 categories (verified equal).

## Supporting documents

| Document | Standard category exists | In applicable class `now` or `closure` | Determination |
|---|---|---|---|
| `docs/plans/T20/msp-profile.md` | `benefit-profile` | no | supporting document only; no live `benefit-profile` output class is required or added |
| `docs/plans/T20/safe-epic.md` | `epic` | no | supporting document only; no live `epic` output class is required or added |

## Determination

`benefit-profile` and `epic` are valid standard categories, but the applicable output-standard
class for T20 (`v2-built`, track `v2`) requires neither: its `now` set is exactly the 17
`expected_outputs` the live project row declares, and its `closure` set is `closure-review`.
`msp-profile.md` and `safe-epic.md` therefore remain supporting pack documents outside the live
output set; no new live document is composed for them in this unit.
