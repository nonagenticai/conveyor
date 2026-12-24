---
document_id: "01a2759d-875e-7508-b2a1-b8dd890ab2a4"
version: 1
title: "Project registers — BLOG-PROGRAMME the conveyor-native blog programme"
project: "BLOG-PROGRAMME"
unit: "BLOG-PROGRAMME"
category: "project-registers"
published_at: "2026-12-14T17:49:05.224462+00:00"
---

# Project registers — BLOG-PROGRAMME the conveyor-native blog programme

## Risks

The live `msp` register carries no risk item for this project. The plans' risk sections are the
current risk record: overloading the zero-phase `program` stub; the order-sensitive two-part
catalogue install; a hand-edited `manifest.yaml`; drift between homepage registers and conveyor
state; `media_transcript` blocked on #1674; private-shelf coverage and a 393-page PDF OOM; a
write-shaped GitHub transport; document ceilings (1 MiB output, no `text/html`); no token counting;
and an unverified dossier key spelling. The determination is that these are plan risks until a
`project_register_item(kind='risk')` row is written.

## Issues

No `project_register_item(kind='issue')` names the project: the `msp.register_items` collection has
710 rows and zero BLOG-bound rows. Known live issues are referenced by the plans — #1674 (media
transcript path templating / POST read), PR #1959 (phase-3 depends-on) — but they are not project
register rows. Register/project drift, when found, is recorded as an issue on this project and
reconciled by a person or B10, never by silently editing a register.

## Assumptions

- The homepage repository remains authoritative for BACKLOG, sources, taxonomy, role map, research
  questions and `BLOG-SPEC.md`.
- The schema has no parent-project link, and none will be added; ownership is edges.
- The pilot stores dossiers as documents; the five typed tables arrive at corpus mode.
- Documents stay within `application/json` / `text/plain` / `text/markdown` and the 1 MiB / 10 MiB
  ceilings.
- The GitHub transport needs one small read-only addition; the write path must not be reused to read.

## Dependencies

No `project_dependencies` row names the project (`msp.project_dependencies` is empty). The plan-level
edges are B01 → B02/B03/B04/B07/B10; B02 → B01/B04/B08; B03 ↔ B04; B04 → B08/B09; plus phase 3 on
PR #1959. The determination is that these edges exist in the plan documents but are not yet live
`project_dependency` rows.

## Benefits

No benefit profile, link or transition names the project (`msp.benefit_profiles` has 9 rows, none
BLOG-bound). The only recorded value statement is `meta.desired_outcome`: each article runs as a
governed conveyor project, researched, authored, reviewed, published as one PR and verified on the
merge SHA. The determination is that benefits are stated as an outcome, not measured in a benefit
profile.

## Changes

No change request or change-control row exists for the project in the snapshot. The project row is
version 1, created 2026-12-06 and unchanged. Spec change is governed by BLOG-SPEC §16 and B10; a
scope change would need a recorded change request, which has not been raised, and no decision has
been taken to defer or reject one.
