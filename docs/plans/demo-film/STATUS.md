# Demo-film work package — slice ledger (#2711)

Update your slice's row when you start (`claimed`) and when you finish (`done`). Commit and push
the row change with your code. `head` is the commit SHA of the slice's last commit; `evidence`
names the tests that passed and the preflight run. Do not edit another slice's row except to note
a blocking need under `notes`.

Branch: `issue/2711-demo-film` · Worktree: `.worktrees/issue-2711` · Plan: [PLAN.md](PLAN.md)

| Slice | Wave | Deps | State | Owner | Head | Evidence |
|---|---|---|---|---|---|---|
| U1 recording steps/marks/#2438 | 1 | — | todo | — | — | — |
| U3 screenshot deck | 1 | — | todo | — | — | — |
| U4 language-aware speech | 1 | — | todo | — | — | — |
| U8 /version + operator docs | 1 | — | todo | — | — | — |
| U2 produce.demo_film | 2 | U1, U3, U4 | todo | — | — | — |
| U5 gherkin locators/session | 2 | U1 | todo | — | — | — |
| U6 TOTP login + trim | 3 | U1, U2 | todo | — | — | — |
| U7 poll_http + wait_until | 3 | U1, U5 | todo | — | — | — |
| INT mirrors/gate/PR | 4 | U1–U8 | todo | — | — | — |
| U9 Dutch TTS companion | — | U4 contract | todo (separate repo) | — | — | — |

## Notes / coordination

- (empty — add date-stamped notes for cross-slice needs, claim changes, or measured deviations
  from the report)
