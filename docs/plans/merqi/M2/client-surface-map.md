---
document: merqi/M2-client-surface-map
version: 1
status: draft
project: M2
category: architecture-design
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M2 — the client-surface map

## 1. Authority and rule

Every content capability screen reuses an existing destination. The measured destinations are the
conveyor web app (`apps/web/src/screens/`) and the walk client (`apps/walk`, the Studio panes); no
new walk room, department or GEMBA spec amendment is proposed (D5). The studio e2e already sweeps
the families (`apps/web/e2e/studio.spec.ts::@verify=studio-families-1`, `::studio-families-2`) and
asserts every pane deep link is a form or a planned state naming its action (`::studio-shell-2`).

## 2. The map (capability → destination)

| Capability screen | Destination at `main@2d21f4d61a` | State | Owning unit |
|---|---|---|---|
| content project create and run | `/projects` (`boards.rs`/`plan.rs` project surfaces), `/runs/:id` (`run_detail.rs`) | live | — |
| run viewer, stage I/O, annotations | `/runs/:id` + the stage panels (`run_detail.rs`) | live | — |
| storyboard board and branches | `/storyboards`, `/storyboards/:id` (`storyboard_review.rs`); the branch screen is #2064 P7 | live (branch screen in #2064) | #2112 proves; #2064 P7 |
| review inbox and run review | the Studio Reviews pane (`studio/reviews.rs`) + `/runs/:id`; the run pane and inbox link are the measured gap | partial | #2112 |
| procedural definitions | `/procedures` (`procedures.rs`), `/processes` (`processes.rs`), `/project-types` (`project_types.rs`) | live | #2105 |
| knowledge (presets, templates) | `/knowledge` (`knowledge.rs`) | live | #2105 |
| BYO GPU connections | `/services` (`services.rs`) | live (six services; eight after #2106) | #2106 |
| content creation panes (voice, transcript, captions, record, gherkin, video, decks, design, music) | `/studio` panes (`apps/web/src/screens/studio/*`), plus the walk Studio panes (#2064 P3) | live; some panes are planned states naming their action | #2064, #2107–#2112, #2114, #2116 |
| video editing (timeline, preview, proposals) | the M5V studio editor `/studio/edit/:card_id` (`apps/web/src/screens/studio/editor/**`; design names `/studio/:card_id`) | on main (#1749 merged in #2155) | #1749 |
| artifacts and documents | `/documents` (`documents.rs`), the studio artifact pane (`studio/artifact.rs`) and the run output panel | live for reading; the cross-project review surface is the measured gap | #2122 (artifact-review unit) |
| deliverables and delivery manifest | `/documents` + `produce.deliver` output | live | #2114 (the produce unit) |

## 3. The two measured gaps

1. **The run-scoped review surface.** The Studio Reviews pane exists (#1821) and the
   `review.*` actions are registered, but `/runs/:id` has no review request/state/dismiss and an
   inbox row does not link to its run. **#2112** closes this with one run pane and one inbox link.
2. **The fabric-wide artifact review surface.** Reading a document is live (`/documents`, the
   artifact pane, the run output); a cross-project review surface that lists artefacts, their
   review state and their evidence does not exist as one screen. The artifact-review unit (**#2122**)
   measures the existing surfaces first and closes only the gap; the M2 client-surface map is the
   measurement of record.

## 4. What is deliberately not proposed

- No new walk room, department, job or position (D5).
- No new SPA; the w2v Studio SPA's screens are rebuilt in the conveyor web app (owner decision
  2026-12-10).
- No second document store or review queue: `/documents`, the review actions and the run output are
  reused.
- The video editing surface belongs to #1749's M5V studio, on main since #2155
  (`apps/web/src/screens/studio/editor/**`); this map names it, it does not design it.
