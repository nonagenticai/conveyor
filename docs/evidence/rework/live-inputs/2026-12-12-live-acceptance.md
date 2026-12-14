# The live half's two false reds — measured and closed 2026-12-12

Unit #2411. Both halves were measured from a fresh snapshot of the live primary, taken through the
deployed pod binary on the control-plane host (`manifest` `c458f57e…`, `generated_at`
2026-12-12T06:48:40Z, `git_sha` `90532f9dfc`). No value below is inferred.

## P1 — the live register could not evidence the blueprint's registry section

`seed/output-standard.json` declares the MSP blueprint's `Action registry and data model` section's
source as `computed: action_registry`; `generate-standards.py` reads it from the snapshot's
`actions.json`. `fetch-design-pack.sh` records `actions.json` and `issues.json` as the branch's
**tracked** inputs, so the pack-derived register carries them — but a live projection carries
neither, and `rework_register.build` passed the snapshot directory straight to the audit and the
generator.

Measured on the same snapshot:

| Register input | Packages | `std-msp-blueprint-…:PLATFORM` |
|---|---|---|
| the live snapshot alone (no `actions.json`) | 40 | open |
| the same snapshot through `tracked_input_view` | 39 | absent |

The fix builds the register from a view that supplies the tracked inputs the snapshot lacks, and
never overrides a file the snapshot already carries. A complete snapshot (the pack path) is
returned unchanged.

Proof: `verify-project.py --project PLATFORM --kind all` on the live snapshot **without**
`actions.json`:

```
PASS  PLATFORM-artefact-standard  no open standard artefact package for this project
```

## P2 — the demo-credit check demanded a credit no action could write

`check_demo_credits` counted every accepted WBS node. `cadences.credit_demo` →
`credit_demo_tx` selects `kind = 'deliverable'` only, and the conformance audit's own demo rule
(`audit-programme-conformance.py:demo_credits`) skips any other kind. PLATFORM's four accepted
`work_package` rows were therefore uncreditable, and the check was permanently red:

```
error: cadences.credit_demo refused (404): no deliverable in this tenant
```

The fix filters the check to `kind = 'deliverable'`, matching the action and the audit; an accepted
deliverable without a credit still fails.

Proof: after the fix, on the same live snapshot:

```
PASS  PLATFORM-demo-credits  1 accepted deliverable(s), each with a demo credit
PLATFORM: green — 10 checks, 0 failures, 0 warnings
```

## What is not closed here

- S04 and T3 report `status is 'active', expected 'closed'` and owe `std-safe-epic-*` packages — an
  owner decision (close the project or correct the manifest) plus an authorship unit.
- T20's two `script-*` command checks read `docs/design/data` from the checkout; the checkout did
  not carry the pack, so they are measurement setup, not a record red.
