---
document_id: "01a27589-471d-70e6-9058-488739dbc552"
version: 1
title: "Definition of ready — Publish the SPEC_V2 studio design pack, live"
project: "DESIGN-PUBLISH"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:32:37.200577+00:00"
---

# Definition of ready — Publish the SPEC_V2 studio design pack, live

## Independent

DESIGN-PUBLISH carries `depends_on: []` in `seed/programme.json` — it has no incoming dependency. The eight units were delivered in sequence over one shared pack rather than file-disjoint: #32 lands the pack and serves it, #33 makes the conveyor's rows the source, #36 and #37 publish the build surface and flip the repository public, #89 keeps the V2 registration true, #97 proves the engine live, #103 derives the tranches, and #149 adds expected outputs and the checklist. Each later unit rebased on the earlier ones, so the independence is at the dependency level, not at the file level.

## Negotiable

The outcome is fixed: the SPEC_V2 studio design pack served live from the conveyor app image, the site rendering the conveyor's own rows, and feedback through GitHub. The order and shape of the units, and the way the SPA, the sub-site and the console share one origin, were settled at delivery against the plan.

## Valuable

The named gap: the SPEC_V2 model existed only as untracked pack files and the site's SPA swallowed `/design`, so the public could neither read nor challenge the design. The project maps to B4, public collaboration — at least one outside contribution changes a published output and every output is reachable — through O6, the public can see and challenge the design, to the strategic objective of a public repository and published outputs. The DESIGN-PUBLISH public site is the capability reference in that benefit link.

## Estimable

The plan, `docs/design/STUDIO-SPEC.md`, names every file and every check, and each unit named its files and its verify command. The baseline was measured 2026-11-12: the live root was byte-identical to the committed `index.html`, `/design` returned the SPA index, and `.dockerignore` excluded `docs/`.

## Small

One issue per unit, eight units in all (#32, #33, #36, #37, #89, #97, #103, #149), each with one branch and one PR. This is a programme-track project rather than one slice, and each unit's scope is one surface: the pack and its route, the snapshot and feedback, the public build surface, the registration, the live proof, the tranche derivation, the expected outputs.

## Testable

Every part of every unit carries a Given/When/Then scenario with a `Verify:` command. The six headless-Chrome passes, the console gate and the data gate are the project-level tests, and the live routes are checkable with a request for `/design` and `/design/`.

## Dependencies

- blocked-by: none — `depends_on: []`.
- blocks: the tranche-0 exit, which also requires P0, PLATFORM, S00, S01, SPEC-V2 and T0 to meet their acceptance with published evidence.
- related: P0 publishes the programme definition set on the same site; SPEC_V2 is the specification the pack draws.

## Notes

Reconstructed for standard v4 on 2026-11-28 from the project row, the plan and the closed units.
