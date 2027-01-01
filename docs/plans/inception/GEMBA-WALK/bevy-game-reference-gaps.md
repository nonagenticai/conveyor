# Bevy gaps against the Gemba Walk design reference

Reviewed 2026-12-15 against Bevy baseline `1d88d3bcc4` and the cinematic UI changes in this branch. The review follows the controls in [game.html](../../../design/game.html), their behavior in [game.js](../../../design/game.js), and the [Gemba Walk specification](../../../design/GEMBA-WALK-SPEC.md). The mock's IndexedDB records and local mutations illustrate workflows. A production equivalent needs an authenticated tenant and the relevant action grants.

## Meridian guest workstations · 2026-12-31

[Continue from the Studio handoff](bevy-studio-handoff.md). Choose **Demo** beside Activity and Walls. The [exercise](../../../../crates/walk-game/src/shell/showcase.rs) opens Contract #813. Inspect a Given, When or Then clause, simulate four local cases, explore three architecture views, test a two-week delay in the Gantt chart and compare the strategy canvas, operating handoffs and market funnel. The Library links all 96 catalog screens to local examples. The earlier strategy gate still applies to authenticated operations.

**Coverage and limits.** The catalog has a sample for every configured read. Eight destinations without reads show example briefs and Search matches local data. The demo supports a limited set of simulated actions. Detail routes resolve the requested ID and label a missing record. The simulated sign-in outcome carries through the BPMN, UML and ArchiMate views. The diagrams themselves are fixed illustrations. Keep sample and authenticated state separate when extending these paths.

**Checks.** 589 native tests passed (516 library, 73 integration), with formatting, native lint and Wasm lint clean. The final optimized Wasm is 9,863,636 bytes with gzip. The full local Chrome suite on the first final build ran 389 tests: 387 passed. Of the two failures, one came from a guard on Create decision that has been reverted; the other was a race in a spec helper that now waits for the write form too. On the rebuilt Wasm the 42 tests in the five affected files passed, and the created-record, phone account and expiry specs are among them. A guest capture held 60 frames per second on Operations 1 and B3 with no browser errors and no `/api/` requests, desktop and phone.

## Film controls, window lighting and guided walks · 2026-12-31

**Framing.** In Film orbit or Hide controls, spread two fingers to zoom in, pinch to zoom out or use the mouse wheel. The [lens](../../../../crates/walk-game/src/model/camera.rs) holds the chosen magnification up to 2.4× without moving the camera through furniture. Hold Z for a closer look. Releasing Z restores the chosen zoom. Restoring the HUD clears it.

**Directions.** On a guided walk, the [route sign](../../../../crates/walk-game/src/world/trail.rs) shows the next bend, lift transfer or destination within ten metres. Walls occlude signs and looking back suppresses misleading turn arrows. The arrival ring contracts over the final 2.5 metres. The browser's reduced motion preference stops the pulse. Clean view hides the trail.

**Appearance.** The player and some colleagues wear padded headphones that move with the head joint. The wardrobe adds claret and deep teal jackets. On the active floor, five broad, shadow-free lights along the windows shift from warm dusk to cooler rain and night. Cloud cover softens sky reflections and haze.

**Remaining gaps.** The cast still shares two base rigs. Distinct faces, movement between floors for ambient pedestrians, synchronized occupancy, physical phone testing and live tenant verification remain open. This pass adds no tenant reads or writes.

## Workstation controls and street lighting · 2026-12-31

**Verification.** 477 native tests and 13 full-quality Chrome scenarios passed. The Platform scenario checks the two-column layout, switches to a 390 × 844 viewport, then returns to 1505 × 745. The project table and record search share the same scoped record. Unavailable project lists no longer produce zero-count summaries. Browser checks used tenant fixtures and viewport emulation. The local gallery contains 24 captures.

**Workspace layout.** The workstation fills the screen and keeps the title and controls together above the data. Platform and Operations put the four system panels ahead of the write form. The panels pair up on desktop and stack in compact mode. While the primary read is pending, each panel shows a labelled placeholder.

**Shared controls.** Open [Sections → Records](../../../../crates/walk-game/src/destinations/screen/navigator.rs) to search the displayed columns across loaded catalog tables. Each match names its source and uses the existing record route where available. The list excludes raw dashboard payloads and unloaded pages. The section index also links to action forms, work-package evidence, improvement cases and meeting sections. Source colours are paired with text counts.

**Delivery.** Portfolio & staffing adds owner search and a vacancy filter. Delivery dashboards distinguish unknown project membership, show linked child projects and offer a blocked-package view. The work-package gallery separates the six readiness criteria from scenario verification. Improve groups each case or Kata with its open control.

**Flow and review.** Kanban reports checklist completion on loaded cards and filters cards with open tasks. Operations displays available dependency readings and host load per core. Architecture links to the first unavailable read. Architecture and Council page through loaded records. Meetings groups records by status and links to the first open agenda item when present.

**World.** Local desk lights fade with proximity, weather and active floor. Two lanes of ambient traffic pass the B3 windows. Vehicle light pools are drawn on the road and do not illuminate interior surfaces. Cars follow fixed loops and cannot be driven. Individual character rigs, travel between floors for pedestrians, synchronized occupancy, physical phones and live tenant verification remain open.

## Workstation navigation and dashboards · 2026-12-30

**Across workstations.** The pinned [Sections menu](../../../../crates/walk-game/src/destinations/screen/navigator.rs) jumps to a source or dashboard. Search rows looks through the catalog's displayed columns, including loaded records past the 60-row preview. It does not search unloaded pages. Closing the directory on a station keeps keyboard focus on its primary action.

**Portfolio, programmes and projects.** [Delivery dashboards](../../../../crates/walk-game/src/destinations/programme/delivery.rs) link programme and standalone project lists with direct staffing, vacancies and work packages where available. A project with an unknown relationship stays out of the standalone list. Use F3 → Portfolio & staffing to inspect departments and reporting lines across delivery scopes.

**Kanban, architecture and operations.** The board marks work in progress against lane limits, supports card inspection and filters blocked, assigned and overloaded work. The [phase explorer](../../../../crates/walk-game/src/destinations/architecture/explorer.rs) groups requirements, contracts, reviews and waivers. Operations views separate run, queue, dependency and host details. The platform skips the decisions read when the manifest omits its grant.

**Local verification.** 474 native tests and 11 targeted Chrome scenarios passed across the workstation changes. The 42-position department scenario checks a narrow viewport, selects a desk beyond the first 28 positions, walks to the chair and opens its handover. The model search scenario finds row 68 without matching an undisplayed field. The Chrome scenarios use local tenant fixtures. Live identity, role changes, concurrent seat occupancy and physical phones still need verification.

## Tenant portfolio and staffing · 2026-12-30

**F3 → Portfolio & staffing** combines the [portfolio hierarchy](../../../../crates/walk-game/src/model/portfolio_tree.rs) and [staffing](../../../../crates/walk-game/src/model/staffing.rs) in a [searchable directory](../../../../crates/walk-game/src/shell/portfolio.rs). Programme links come from project records. Explicit null means standalone. A hidden programme retains its link and an omitted field remains unknown. Counts reflect open and active positions directly scoped to that record. Owners, reporting lines, human holders and executor bindings are distinct. Job, department and capability views include visible definitions without seats.

**World population.** The [floor projection](../../../../crates/walk-game/src/model/tenant_floor.rs) groups positions with their scopes. Programmes and portfolios use T2, projects and teams O2, work packages O1, and line departments, capability seats and unfamiliar scopes T1. The 28 physical slots per floor remain bounded. Selecting a desk can page other records out of view. Generated position desks address the actual position ID even without an authored room alias. Seat claims are local. Only active positions get desks, and vacant generated positions have no simulated occupant.

**Refresh.** Sign-in, changed read grants, stream activity and manual refresh reconcile the tenant snapshot. Catalogue and project pages follow server cursors. Optional executor reads run six at a time, with an early roster for more than 24 bindings. The existing background WBS pass still samples the first 50 projects. A future operations scope can display its positions now. Dedicated operational records, actions and real-time presence still require their own contracts.

## Shared seats and workstation controls · 2026-12-30

**Chairs.** The [numbered floor plan](../../../../crates/walk-game/src/shell/directory/people/seat_map.rs) offers 38 authored desk chairs and three choices at each of nine council tables. The [route](../../../../crates/walk-game/src/world/seat_route.rs) checks the active floor, station and chair before seating. Local guests can inspect the monitor and station. Shared records require the signed-in tenant and the relevant grants. Dynamic desks can disappear during travel and stay out of the chair picker.

**Collaboration.** The [position queue](../../../../crates/walk-game/src/world/seat_queue.rs) uses `queues.position`. It distinguishes a card assignment, a job binding and a live run. A position’s [shared inbox](../../../../crates/walk-game/src/world/seat_collab.rs) uses `messages.list` and `messages.post`, with sender identity supplied by the server. Discuss opens card threads, with explicit creation through `messages.open_thread`. The [request panel](../../../../crates/walk-game/src/world/handoff.rs) uses `collaboration.list`, `collaboration.request` and `collaboration.answer`. The game checks the holder before sending or answering. Request previews use the returned card, checklist and comments. Visiting the counterpart follows a mapped desk without tracking the principal. Inbox filters apply to the latest 20 loaded notes. Drafts remain in memory until the panel closes. The [run guidance dialog](../../../../crates/walk-game/src/world/seat_queue/steer.rs) refreshes the queue before invoking `runs.nudge` for the reviewed run. A note, request or pending nudge alone proves no agent action.

**Displays.** Desks, boards, council tables and racks have distinct displays. The workstation sheet highlights the selected station on its floor plan. The tool ledger shows call durations, outcome filters, evidence and run steps where granted. Run comparison scopes both sides to one job and limits each optional tool sample to 20 calls. Destination summaries and filters describe loaded rows only. Board filters retain the complete move targets. Meeting and council panels summarize the returned agenda, participation and stance records.

**World.** The film camera frames profiles and portraits differently. Visitors follow a colleague’s glance toward a nearby device. Moving colleagues can yield in free space and return to their route. L changes the lighting and Y adds rain at the glass. The wind moves the palm crowns and an aircraft crosses the skyline.

**Verification.** 459 native tests and 20 targeted Chrome scenarios passed. The two-account scenario uses separate browser sessions and a shared local action fixture. It covers the visitor’s message, holder-only handoff, review before sending guidance and a pending receipt. A guest travels by lift to a rear council chair and sees the sign-in gate. Narrow-screen tests exercise simultaneous walk and look, cancellation, tap interaction and a return to mouse and keyboard. These checks do not exercise a live tenant or prove delivery to an executor.

**Remaining gaps.** Separate players share tenant records, not synchronized physical occupancy. No chair lock, remote body, location feed or implied role transfer. The two principal-presence decisions in the design record are still open. Physical phones, a live multi-user tenant, real executor delivery, individual character rigs and floor-to-floor pedestrian travel remain to verify or implement.

## Film orbit and running camera · 2026-12-29

- Press **B** or choose **Controls → Film orbit** to circle the player in third person with the walking HUD hidden. **B** pauses or resumes the orbit. Hold **Z** to tighten the shot and slow the pan. Dragging, steering with WASD, turning with the arrows, resetting the view or changing perspective takes over from the orbit. **C** or a tap restores the HUD.
- The [shoulder camera](../../../../crates/walk-game/src/world/camera.rs) widens from 55° to 60° at full jog and shifts toward the direction of sideways movement. It uses actual ground speed after collisions, with less sideways travel in portrait. The same collision checks protect the camera. The effect fades during inspection, conversations and tight passages.
- [Navigation scenarios](../../../../crates/walk-game/e2e/navigation.world.spec.ts) cover desktop and narrow touch handoff, restoring the HUD without picking, and recovery after canceling a jog.

**Still open** Physical phone testing, individual character rigs and cross-floor pedestrian journeys remain open. The orbit follows live play and does not pause the simulation or record video in game. This pass adds no tenant reads or actions.

## Architecture wall · 2026-12-25

The Architecture Board (`/design/adm`) and EA desk (`/architecture`) screens now show one grouped
Architecture wall: phase overview, artefact repository and search, contracts and waivers,
reviews, organisation context and related board records.

- [The wall model](../../../../crates/walk-game/src/model/architecture_wall.rs) parses the
  settled `architecture.profile_get`, `artifacts_list`, `repository_search`, `contracts_list`,
  `waivers_list`, `reviews_list`, `board_list`, `positions.chart` and `departments.list` outputs
  into labelled rows and never invents a missing record.
- [The wall panel](../../../../crates/walk-game/src/destinations/architecture.rs) groups them
  into the sections and draws loading, denied, empty and the server's refusal verbatim;
  [the screen catalogue](../../../../crates/walk-game/data/screens.json) adds the reads to both
  screens and [the station sheet](../../../../crates/walk-game/src/world/sheet.rs) names the wall
  at the EA desk and Architecture Board stations.
- The fixture checks in
  [architecture.world.spec.ts](../../../../crates/walk-game/e2e/architecture.world.spec.ts)
  drive the grouped wall, a verbatim refused read, both stations and the denied-read state.

**Still open** Live tenant architecture registers and physical devices remain unverified while
the local API returns 502.

## Council view · 2026-12-25

The Executive council (`ceo`) and Architecture Board (`board`) stations now open a scoped Council
view. The station sheet carries an **Open Council** control that opens the Meetings destination,
whose Council panel shows the current council (the first live meeting, else the first on the
page) and the tenant's governance decision records, ladder decisions and published minutes. The
meeting room (`/meetings/:id`) adds the scoped Council panel for that meeting: the meeting line
and decision rule, the signed-in player's attendance seat read from the server's `attendance`
row, the agenda, the attendance seats, the recorded positions, the governance decision records
(`decisions.list`), the ladder decisions scoped to the meeting's card (`ladder.list`) and the
minutes scoped to the meeting id (`governed_assets.list` with `kind = minutes`), with links to the
meeting's card (`/card/:card_id`) and the decision records screen. Chair-only controls
(`meetings.minutes_publish` and `meetings.close`) are drawn only when the recorded seat is `chair`
and the manifest grants the action; a participant sees the seat rule named, an ungranted role sees
the denied state, and a server refusal is shown verbatim. The meeting room's existing minutes and
close driving controls and the screen's generic `meetings.close` action follow the same recorded
chair rule, so a seated participant never sees a chair-only control even with the grants. The
decision, ladder and minutes reads the Council adds to `/meetings` are recorded as exemptions
with reasons in the walk-read parity harness (the console MeetingsScreen reads only its own
meetings and messages actions).

- [The council model](../../../../crates/walk-game/src/model/council.rs) parses the meeting
  detail, decision, ladder and minutes outputs into labelled rows, reads the principal's seat from
  the server's attendance row, and derives the chair controls from the seat, the meeting state and
  the manifest grant; malformed output yields no rows.
- [The council panel](../../../../crates/walk-game/src/destinations/council.rs) draws the Council
  overview on `/meetings` and the scoped panel on `/meetings/:id`, fetches the granted decision,
  ladder and minutes reads for the meeting room, consumes the minutes publication form and shows
  the loading, denied, empty and verbatim refusal states for every section.
- [The station sheet](../../../../crates/walk-game/src/world/sheet.rs) adds the `world.council`
  control to the `ceo` and `board` stations; the [screen catalog](../../../../crates/walk-game/data/screens.json)
  adds the decision, ladder and minutes reads to `/meetings`.
- The fixture check in
  [council.world.spec.ts](../../../../crates/walk-game/e2e/council.world.spec.ts) drives the
  chair scenario (agenda, seats, positions, decisions, scoped ladder decisions and minutes,
  refusal, record link, minutes publication), the station flow from `ceo` and `board`, the
  participant (non-chair) seat and the ungranted-denied state; the offline harness is
  [bevy_game_council_gaps.sh](../../../../scripts/ci/tests/bevy_game_council_gaps.sh).

**Still open** The local API returns 502, so live tenant seats, chair grants and published minutes
remain unverified; the "Decision records" button on the Council panel opens `/decisions`' ladder
list (the governance ADR list lives on the council panel itself).

## Cross-wall navigation with scope · 2026-12-25

The game now has one **Walls** switcher (HUD, destination header and palette) that carries a
project, programme, meeting or work-package scope across the ten operating walls.

- [The wall model](../../../../crates/walk-game/src/model/walls.rs) names the ten walls and their
  census home destinations, encodes and decodes the four scope kinds, resolves a wall with a
  scope to its canonical scoped route (`/portfolio/:programme_id`, `/projects/:project_id`,
  `/projects/:project_id/wp/:card_id`, `/meetings/:id`) or its home carrying the scope, and
  parses the granted scope reads (`GET /api/projects`, `programmes.list`, `meetings.list`,
  `runs.list`).
- [The route grammar](../../../../crates/walk-game/src/platform/route.rs) carries the scope as a
  `scope/<kind>:<id>` fragment segment, so a reload or a shared link restores the same scoped
  screen; [the switcher](../../../../crates/walk-game/src/shell/walls.rs) opens from
  [the HUD](../../../../crates/walk-game/src/shell/hud.rs),
  [the palette](../../../../crates/walk-game/src/shell/mod.rs) and
  [the destination header](../../../../crates/walk-game/src/destinations/screen.rs), shows only
  the granted scope groups, and discards late replies on a session or tenant change.
- The fixture check in [walls.world.spec.ts](../../../../crates/walk-game/e2e/walls.world.spec.ts)
  drives Architecture → Project → Portfolio with a project scope, asserts the carried fragment,
  reloads the scoped screen, and checks an ungranted group is hidden and a malformed id dropped.

**Still open** The wall views themselves (Architecture registers, Portfolio/programme dashboard,
Kanban flow, Project timeline, Council, Runtime racks, Strategy gate) remain their own gap rows;
live tenant scopes and physical devices remain unverified while the local API returns 502.

## Kanban board flow · 2026-12-25

The Board screen at `/board/:board_id` now carries a **Board flow** panel beside its lanes and
cards, reading `boards.get`, `metrics.flow`, `coach.list` and `messages.list` beside the board and
cards GETs:

- [The board flow model](../../../../crates/walk-game/src/model/board_flow.rs) parses each lane's
  server `wip_limit` against its `card_count` (a lane without a limit says `no WIP limit`), the
  flow summary from `metrics.flow` (WIP, throughput, blocked and lead times, flow efficiency,
  rework and every figure the server reports unavailable with its reason; a null figure is
  `not computed`, never zero), the blocked cards on the board (a card carrying a checklist task
  whose server `status` is `blocked`, with its blocker), the board's coach queue items (the
  `coach.list` rows whose interrupted or coach card is on the board, with state, triage class and
  remedy class), and the board's collaboration threads (`messages.list` threads whose subject is a
  board card).
- [The board flow panel](../../../../crates/walk-game/src/destinations/board_flow.rs) draws each
  section loading, denied, empty or the server's refusal verbatim; a denied or failed read never
  hides the granted sections and the board's lanes and cards stay usable. Each coach item carries
  an **Open in Improve** button that opens `/improve`.
- The fixture check in
  [board_flow.world.spec.ts](../../../../crates/walk-game/e2e/board_flow.world.spec.ts) drives
  the WIP policy rows, flow and blocked summaries, the coach queue with its Improve link, the
  collaboration threads, a refused coach read shown verbatim and an ungranted read shown denied.

**Still open** The local API returns 502, so live tenant boards, flow metrics and coach queues
remain unverified. `coach.list` carries no board or project filter, so the panel scopes items to
the board by the cards page's own ids; there is no tenant-wide board collaboration read, so the
panel reads the `messages.list` threads whose subject is a board card.

**Contract notes** Lane `wip_limit` and `card_count` are read from `boards.get`; changing a limit
stays on the existing lane `lists.update` action (out of scope for this read-only panel).
`metrics.predictability` and `metrics.threshold_get` exist but the acceptance scenario asks for
the throughput and blocked summaries from `metrics.flow`, so they are not read here.

## Portfolio and programme dashboard · 2026-12-25

The Portfolio (`/portfolio`) and Programme (`/portfolio/:programme_id`) screens now carry one
dashboard each: the portfolio dashboard combines the investment queue, budget and capacity,
stakeholders and scoped organisation/RACI, and the programme dashboard combines the delivery
timeline, benefits, programme metrics and streams, stakeholders and scoped RACI.

- [The dashboard model](../../../../crates/walk-game/src/model/programme_dashboard.rs) parses the
  settled `portfolio.in_flight`, `value_stream_budgets.list`, `stakeholders.list`,
  `metrics.flow`, `positions.chart`, `raci.matrix`, `benefits.list`, `tranches.list`,
  `metrics.programme` and `programmes.stream_list` outputs into labelled rows and never invents
  a missing record or figure.
- [The dashboard panels](../../../../crates/walk-game/src/destinations/programme.rs) group them
  into the sections and draw loading, denied, empty and the server's refusal verbatim;
  [the screen catalogue](../../../../crates/walk-game/data/screens.json) adds the reads to both
  screens and [the screen dispatch](../../../../crates/walk-game/src/destinations/screen.rs)
  draws the dashboards beside the existing catalogue tables and actions.
- The fixture checks in
  [programme.world.spec.ts](../../../../crates/walk-game/e2e/programme.world.spec.ts) drive both
  dashboards, a verbatim refused read, a refused tranche read on reopen and the denied-read
  state without fabricated rows.
- **Read-scope limits**: the portfolio dashboard's `portfolio.in_flight` read names no portfolio
  (`{"limit": 50}`), so it reads the tenant's default portfolio and offers no portfolio
  selector. The programme dashboard's `stakeholders.list` read is tenant-wide (`{"limit": 50}`):
  the action accepts only `limit`, `cursor` and `project_id`, so the Stakeholders section lists
  the tenant's stakeholders and does not claim they belong to the programme. The other
  programme reads (`benefits.list`, `tranches.list`, `metrics.programme`,
  `programmes.stream_list`, the scoped `positions.chart` and the scoped `raci.matrix`) carry the
  programme id. The console `PortfolioScreen` has no budget, flow, streams or stakeholder panel,
  so those five reads are recorded exempt with reasons in `scripts/ci/tests/walk_read_parity.sh`
  and `scripts/build-ui-parity.py`.

**Still open** Live tenant portfolio and programme data and physical devices remain unverified
while the local API returns 502.

## Principal presence contract · 2026-12-25

The proposed design record
[GEMBA-WALK-PRINCIPAL-PRESENCE.md](../../../design/GEMBA-WALK-PRINCIPAL-PRESENCE.md) fixes the
contract the shared player view needs without changing run presence: the authenticated principal
and tenant identity, a floor and coarse room or bounded-coordinate position payload with no free
text, a dedicated tenant-scoped action path that refuses a fabricated client heartbeat, explicit
leave plus a bounded TTL that cannot leave a ghost entry, RLS tenant isolation where another
tenant sees none of the events, a distinct `people:<tenant>` topic with
`people.entered`/`people.moved`/`people.left` on the existing SSE surface, and the game client
contract for remote avatars and the per-floor roster. The owner decisions on the update path and
the stream topic stay pending, so no server table, action, scope, topic, remote avatar or roster
is built yet; the offline harness is
[bevy_game_presence_contract.sh](../../../../scripts/ci/tests/bevy_game_presence_contract.sh).

**Still open** Run presence (`presence.list`, [GEMBA-WALK-PRESENCE.md](../../../design/GEMBA-WALK-PRESENCE.md))
is unchanged; implementing the principal-presence server and game units waits on the owner
adopting the record. Live tenant data and physical devices remain unverified while the local API
returns 502.

## Review handoff and seat delegation · 2026-12-25

The work-package gallery now carries the whole review handoff: the package's approval gates with
every recorded decision and rationale, the project-scoped seats, and each seat's delegations with
holder-only create and revoke controls.

- [The handoff model](../../../../crates/walk-game/src/model/handoff.rs) parses `approvals.list`
  gates and decisions, `positions.list` seats and `positions.get` delegations, labels them,
  validates a delegation window before any request and builds the `positions.delegate` and
  `positions.revoke_delegation` inputs.
- [The handoff section](../../../../crates/walk-game/src/destinations/handoff.rs) is drawn under
  the work-package gallery by [the destination screen](../../../../crates/walk-game/src/destinations/screen.rs);
  [the screen catalog](../../../../crates/walk-game/data/screens.json) adds the `approvals.list`
  and project `positions.list` reads. Approving stays on the Approvals screen and the inbox; a
  non-holder sees no delegation write controls and every refusal shows verbatim.
- The fixture check in
  [handoff.world.spec.ts](../../../../crates/walk-game/e2e/handoff.world.spec.ts) drives the
  approval decisions with rationale, the project seats, a holder's delegation create and revoke,
  the non-holder read-only view and the empty-input refusal.

**Still open** Live tenant approval and delegation writes remain unverified while the local API
returns 502; physical devices remain open.

## Staffing contract · 2026-12-25

The `HR staffing` row now has a decision record:
[Gemba Walk — the staffing contract decision record](../../../design/GEMBA-WALK-STAFFING-CONTRACT.md).
It records the measured partial state over the existing `positions.*`, `job_catalogue.*`,
`job_releases.*`, `job_bindings.*`, `jobs.*`, `members.*`, `invites.*` and `research.*` actions
and the absence of any staffing-case or candidate family, lays out three options (a new
staffing-case/candidate lifecycle contract; a thin case over the existing position, job-release
and invite actions; no new contract with the HR desk as an honest gate) each with its reads and
writes, restates the authority boundary — a player who assumes a role or views an HR desk never
gains hiring authority by assuming it — and marks the owner decision **pending** with the
honest-gate default. No code, action, schema or migration changed.

**Still open** The owner decides between the three options; until then the HR desk stays an
honest gate naming the record.

## Strategy contract · 2026-12-25

The Strategy decision record
[GEMBA-WALK-STRATEGY-CONTRACT.md](../../../design/GEMBA-WALK-STRATEGY-CONTRACT.md) fixes the
options and the pending owner decision for the Business Model Canvas, Operating Model and
Go-to-market rooms.

- The measured state at the baseline is recorded there: the server already carries
  `strategy.artefact_set/get/list` over the seven strategic output-standard categories seeded
  2026-12-22 (including `business-model-canvas`, `target-operating-model`, `go-to-market`),
  `strategy.set_list/get`, the ICP, claim and brand-identity actions and 18 `gtm.*` actions; the
  game's `/strategy/*` screens read only `models.list` (plus `campaign.list` on go-to-market) and
  the `bmc`/`om`/`gtm` stations map to `/design/models`, `/build/process-map` and `/plan`.
- The record lays out three options with their reads and writes (documents with a new output
  category, architecture artefacts under a new kind, tenant templates) and records the owner
  decision as pending with the honest-gate default: no canvas cell, operating-model element or
  GTM metric is fabricated until the owner decides.
- The offline harness
  [bevy_game_strategy_contract.sh](../../../../scripts/ci/tests/bevy_game_strategy_contract.sh)
  checks the record and this row (`@verify=BGG.30`).

**Still open** The owner decision on the Strategy contract is pending; the game strategy rooms
stay honest gates and the local API returns 502 for live tenant data.

## Project wall · 2026-12-25

The project screen `/projects/:project_id` now carries one project wall: the delivery timeline
from the WBS, deliverables and baselines, the scenario and evidence rollup, the
done-without-proof state, the closure state and the project-scoped organisation and RACI.

- [The project-wall model](../../../../crates/walk-game/src/model/project_wall.rs) parses the
  settled project view (`GET /api/projects/$project_id`), the WBS tree, baselines, registers and
  the project-scoped organisation chart and RACI matrix; proof exists only when a DoD row is
  verified with recorded evidence, and a malformed output yields no row.
- [The project-wall panel](../../../../crates/walk-game/src/destinations/project_wall.rs) reads
  the project heading and closure state, the timeline, registers, the evidence rollup with one
  `cards.spec_get` per WBS row carrying a card, the done-without-proof state and the
  project-scoped seats and RACI; every read renders loading, denied, empty or the server's
  refusal verbatim without hiding the granted sections.
- `crates/walk-game/data/screens.json` adds `baselines.list`, `registers.list`,
  `positions.chart` and `raci.matrix` scoped to `$project_id` beside the project, programme and
  WBS reads; `crates/walk-game/src/destinations/screen.rs` keeps the generic tables for the
  three pre-existing reads only and the panel draws the appended reads, each once. The per-card
  spec cache resets with the screen's read request (open, Refresh, manifest change).
- The fixture check in
  [project_wall.world.spec.ts](../../../../crates/walk-game/e2e/project_wall.world.spec.ts)
  drives the closed-project fixture, a refused per-card spec read and a restricted manifest.

**Still open** The local API returns 502, so a live project wall and a real server refusal
remain unverified. Each WBS card takes one `cards.spec_get`; the live tenant's per-card read
count is unmeasured.

## Runtime rack chain · 2026-12-25

The Operations (`/operations`) and Platform (`/platform`) screens now show one read-only runtime
rack chain from the selected run through the service queue, the app and dependency health, the
pod section state and the named host reads, and the B1–B3 runtime stations name and open it.

- [The chain model](../../../../crates/walk-game/src/model/rack_chain.rs) parses the settled
  `runs.list`, `runs.get`, `jobs.list`, `workers.list`, `ops.stack`, `ops.dependency_health`,
  `ops.host_status`, `ops.host_logs` and `ops.host_metrics` outputs into labelled rows, renders
  the pod section state (`ok`, `withheld`, `unavailable`) verbatim with namespace and items only
  when `ok`, validates the host and unit name against the server's own rule before any request,
  and never invents a record.
- [The chain panel](../../../../crates/walk-game/src/destinations/rack_chain.rs) draws the
  sections with loading, denied, empty and the server's refusal verbatim and requests the three
  host reads itself after the host and unit from `workers.list` pass `valid_name` (the server's
  own `name_of` rule), so a hostile or missing host or unit is refused before any `ops.host_*`
  request is sent and no `ops.host_*` call is made in that case;
  [the screen catalogue](../../../../crates/walk-game/data/screens.json) replaces the
  cluster-only `ops.k8s_*` reads on both screens with the directly callable chain reads
  (`runs.list`, `runs.get`, `jobs.list`, `workers.list`, `ops.stack`, `ops.dependency_health`)
  and [the station sheet](../../../../crates/walk-game/src/world/sheet.rs) names the chain at the
  `run`, `svc`, `queue`, `ns`, `pod`, `node`, `host` and `os` stations, with an
  `Open runtime rack chain` button at the `run` and `queue` stations.
- The fixture checks in
  [rack_chain.world.spec.ts](../../../../crates/walk-game/e2e/rack_chain.world.spec.ts) drive
  the withheld and ok pod states, the refused and denied reads, the host reads, the hostile
  host and unit refusals before any request and the stations.

**Still open** The cluster-only `ops.k8s_pods`, `ops.k8s_events`, `ops.k8s_flux_status` and
`ops.k8s_deployments` reads are refused `403 internal_action` to a direct caller, so the pod
section comes from `ops.stack`'s own `withheld`/`unavailable`/`ok` state and the node and OS
stations state that gap honestly; live tenant host agents and physical devices remain
unverified while the local API returns 502.
## Tenant-driven floor population · 2026-12-25

The building reconciles the tenant's supported records — projects, programmes, portfolios,
active staffed positions and work packages — into additional stations with stable ids and
canonical deep links, while the 72 authored rooms stay fixed.

- [The population model](../../../../crates/walk-game/src/model/population.rs) reconciles the
  settled `GET /api/projects`, `programmes.list`, `portfolios.list`, `positions.list` (active)
  and `wbs.list` outputs into stations keyed `<kind>:<record_id>` (`project`, `programme`,
  `portfolio`, `position`, `work-package`): a repeat reconcile is identical, a refresh updates a
  station in place, a vanished record removes only its own station, and a malformed record id or
  missing label is refused before any station is drawn.
- [The layout](../../../../crates/walk-game/src/model/layout.rs) keeps every authored room point
  where it was and places the reconciled stations in a verified free-slot table on the open
  aisle (`dynamic_slot`, 28 slots per floor; `dynamic_footprint` covers the desk, chair and
  standing figure plus a margin). The native test proves every slot (and its margin) clear of
  the west, north and east walls, the glass rail, the four structural columns, the andon cord,
  the main and Kata lift shafts and both lift lobbies (`near_lift`), the stairwell, the four
  planters, the player's spawn/unsafe-landing point, and the authored zone band, and proves
  the slots pairwise disjoint; the stations stand on O2 (projects), T2 (programmes,
  portfolios), T1 (staffed positions) and O1 (work packages). Dynamic stations beyond the slot
  capacity are reported in the layout's and inventory's `overflow`/`unplaced` lists, never
  silently dropped.
- [The population sync](../../../../crates/walk-game/src/destinations/population.rs) fetches the
  granted reads once per session/tenant (again when the manifest or a stream frame moves),
  discards a late reply whose session or generation no longer matches, clears the previous
  tenant's stations on a session change and applies the reconciled stations to the loaded
  building; [the scene](../../../../crates/walk-game/src/world/scene.rs) rebuilds the active
  floor in place only when that floor's own station set moved, and dynamic desks draw without
  an authored notebook or board print (no art-library index panic). The dynamic station id
  round-trips in the fragment's room segment: [the route](../../../../crates/walk-game/src/platform/route.rs)
  accepts the `<kind>:<record_id>` alphabet up to 80 bytes.
- [The work sheet](../../../../crates/walk-game/src/world/sheet.rs) offers the record's canonical
  deep link (`/projects/:project_id`, `/portfolio/:programme_id`, `/portfolio`,
  `/organisation/positions/:id`, `/projects/:project_id/wp/:card_id`) for a reconciled station.
- The fixture check in
  [population.world.spec.ts](../../../../crates/walk-game/e2e/population.world.spec.ts) drives a
  project station appear once on O2, open `/projects/<id>` from its sheet, and disappear with
  the authored ten rooms intact when the record is removed and the reads refresh.

**Still open** Live authenticated tenant records remain unverified (local API 502). The
population refreshes on sign-in, when the manifest or a stream frame moves and on reload; no
real-time push is wired.

## Shared player conversation · 2026-12-24

The HUD now offers a **Messages** button when the tenant grants `messages.list`. It opens a
modal over the existing `messages.*` collaboration contract: the tenant's threads, the selected
thread's note log, posting a note with an intent, opening a card thread and resolving a thread.

- [The conversation helpers](../../../../crates/walk-game/src/model/messages.rs) parse the
  `messages.list` thread list and note log, label threads, notes and subjects, validate bodies
  and UUIDs before any request, and build the `messages.post`, `messages.open_thread` and
  `messages.resolve` inputs.
- [The conversation modal](../../../../crates/walk-game/src/shell/messages.rs) is opened from
  [the HUD](../../../../crates/walk-game/src/shell/hud.rs) only when `messages.list` is granted;
  it reads and writes only granted actions, discards late replies on a session or tenant change,
  and shows server refusals verbatim. The colleague inbox and approval requests stay independent.
- The fixture check in
  [messages.world.spec.ts](../../../../crates/walk-game/e2e/messages.world.spec.ts) drives the
  thread list, note log, access gating, an empty-body refusal, a server refusal, a posted note
  with its intent, an opened card thread and a resolved thread.

**Still open** The local API returns 502, so live tenant conversations and a real server
refusal remain unverified. Messages refresh on open and on the Refresh button; no real-time
message push is wired.
## Work-package gallery · 2026-12-24

The seeded O1 work-package stations (WP-101, WP-102, WP-103) now open their package's gallery,
and the work-package screen shows the story, acceptance scenarios, INVEST readiness, per-scenario
evidence and live record links.

- [The work-package model](../../../../crates/walk-game/src/model/work_package.rs) maps a station
  room to its package, resolves the project from one `runs.list` row, and degrades to the project
  catalogue when the package or read cannot be resolved; it builds the INVEST rows, the story
  sentence, the scenario rows joined to their Definition-of-Done evidence and the record links.
- [The work-package panel](../../../../crates/walk-game/src/destinations/work_package.rs) draws
  the gallery from the screen's settled reads; [the station sheet](../../../../crates/walk-game/src/world/sheet.rs)
  calls [the package entry](../../../../crates/walk-game/src/destinations/plugin.rs).
- The fixture check in [ui.spec.ts](../../../../crates/walk-game/e2e/ui.spec.ts) opens the
  gallery from the station, asserts the story, INVEST rows, scenario evidence and the run link,
  and checks a station without a package still opens its catalogue destination.

**Still open** The live tenant's stored work-package specs and live record links remain
unverified while the local API returns 502. Physical phones remain open.

## Andon, coach and Kata case chain · 2026-12-24

One Andon case is followed from the cord's transitions through the coach inspection and remedy
to the linked Kata's Gets, held-out measurement, adoption and release, and the Kata ledger is
browsable instead of ID-only.

- [The chain model](../../../../crates/walk-game/src/model/chain.rs) parses the cord history,
  coach queue and Kata ledger, joins the case to its linked Kata, and stops with the reason at a
  missing ledger row or a foreign record.
- [The Improve panel](../../../../crates/walk-game/src/destinations/improve.rs) lists the cases
  and the Kata ledger, loads the selected Kata through `kata.get`, and draws the inspection,
  remedy, Gets, measurement, adoption, release and cord transitions; the
  [Andon modal](../../../../crates/walk-game/src/shell/andon.rs) reads the queue and ledger summary
  and links to the Improve screen.
- The fixture check in [ui.spec.ts](../../../../crates/walk-game/e2e/ui.spec.ts) opens a case,
  asserts the chain stages against fixtures, and opens the ledger's Kata detail.

**Still open** Live tenant coach, Kata and cord histories remain unverified while the local API
returns 502. Physical devices remain open.

## Dedicated Kata lift · 2026-12-24

The Kata tower has its own lift car on the west side of the lobby, serving only T2, T1 and the
three basements, while the main lift keeps all nine floors.

- [The shaft geometry](../../../../crates/walk-game/src/model/traversal.rs) defines the Kata
  shaft, its doors, occupancy and supported stops; [the lift model](../../../../crates/walk-game/src/model/lift.rs)
  carries one car per shaft with independent phase, doors, target and arrival state, and the
  fixed-step native tests cover both cars, the door rule, the press resolver and a guided
  Kata-car trip.
- [The building scene](../../../../crates/walk-game/src/building/scene.rs) spawns, signs,
  animates and lights both shafts; [the lift panel](../../../../crates/walk-game/src/shell/lift_panel.rs)
  lists only the open car's stops, [the map](../../../../crates/walk-game/src/shell/map.rs) offers
  the Kata lift landmark only on its stops, and the prompt reads "Call Kata lift".
- The fixture check in [ui.spec.ts](../../../../crates/walk-game/e2e/ui.spec.ts) checks the
  landmark is absent on O1, present on T2, and opens the Kata car while the main car stays closed.

**Still open** The 3D look of the second shaft and physical-device touch checks await owner
validation; the local API returns 502.

## Flow, connection, activity and queues · 2026-12-24

The HUD's location plate now shows who is signed in, the active tenant and whether the stream is
Live, Idle or in error, and an **Activity** button opens the tenant journal and its queue shortcuts.

- [The HUD connection line](../../../../crates/walk-game/src/shell/hud.rs) follows
  [the runtime's presence](../../../../crates/walk-game/src/platform/runtime.rs) as the stream
  opens, fails or reconnects.
- [The activity journal](../../../../crates/walk-game/src/shell/journal.rs) reads `events.list`,
  `approvals.list` and `meetings.list` only when the manifest grants them, maps events to their
  [governed routes](../../../../crates/walk-game/src/model/journal.rs) (`/runs/…`, `/card/…`,
  `/meetings/…`, `/projects/…`, `/approvals`), discards late replies on a session or tenant
  change, and offers one control to the pending approval and meeting queues.
- The fixture check in [ui.spec.ts](../../../../crates/walk-game/e2e/ui.spec.ts) drives the HUD
  connection line, the journal rows, the queue counts and a record link.

**Still open** The local API returns 502, so authenticated live tenant workflows and the real
stream reconnect path remain unverified. Physical phones remain open.

## Tenant search on the Search screen · 2026-12-24

The `/search` screen now takes a query, sends one `search.query` read and groups the hits by arm.

- [The search contract](../../../../crates/walk-game/src/model/search.rs) trims and bounds the
  query (at most 200 characters), builds the optional arm/kind/status filters, groups hits in the
  fixed arm order without client re-ranking, and gives only a requirement and a card a record
  route.
- [The search panel](../../../../crates/walk-game/src/destinations/search.rs) is wired into
  [the destination screen](../../../../crates/walk-game/src/destinations/screen.rs) and
  [its catalog row](../../../../crates/walk-game/data/screens.json); an empty query is a local
  notice and sends nothing, and a refusal shows the server's words verbatim.
- The fixture check in [ui.spec.ts](../../../../crates/walk-game/e2e/ui.spec.ts) asserts the
  single request body, the group headings and the record links.

**Still open** The owner decision keeps the static operator-surface catalogue in the design pack
and action discovery in the action console. The local API returned 502, so live tenant search
results remain unverified.

## Role selection and saved viewpoint · 2026-12-24

A player with the roster reads granted can assume a configured role from the HUD and return to
the saved floor, room and camera mode after a reload.

- [The role roster](../../../../crates/walk-game/src/model/role.rs) merges `departments.list` and
  `positions.list` without duplicates and maps a role name to its authored default floor;
  [the role panel](../../../../crates/walk-game/src/shell/role.rs) assumes or releases it without
  touching any permission.
- [The preferences](../../../../crates/walk-game/src/model/prefs.rs) serialise the assumed role,
  last floor and room and camera mode under `conveyor.walk.prefs.v1` in localStorage; a deep link
  wins over the saved place and absent or throwing storage renders the defaults.
- [The shell](../../../../crates/walk-game/src/shell/mod.rs) restores the viewpoint after boot and
  saves later changes; the player's nameplate carries the assumed role through
  [the world labels](../../../../crates/walk-game/src/world/labels.rs). The fixture check in
  [ui.spec.ts](../../../../crates/walk-game/e2e/ui.spec.ts) assumes Finance, observes the manifest
  unchanged, reloads at the bare address and finds the role and floor restored.

**Still open** The server's action manifest and authorization are unchanged by assumption by
design; a live tenant role roster and physical phones remain unverified (local API 502).

## Clickable notices modal · 2026-12-23

Open **Controls** and activate **Notices**. A nested modal lists the look asset manifest, the
character and demo model licences and the OFL font files, each with a button to open its served
path in the tab; closing returns to Controls.

- The [Controls modal](../../../../crates/walk-game/src/shell/settings.rs) opens a nested
  `notices` layer on the [modal stack](../../../../crates/walk-game/src/ui/render/widgets/modal.rs),
  and the [platform runtime](../../../../crates/walk-game/src/platform/runtime.rs) opens only
  served `assets/` notice paths — no mock archive is imported.
- The compact checks in [ui.spec.ts](../../../../crates/walk-game/e2e/ui.spec.ts) assert the
  notices button, the five entries, the closing focus return to Controls and the nested close.

**Still open** Physical phone readability and the 390 CSS pixel read-through remain open. The
local API returned 502, so authenticated tenant workflows remain unverified.

## Authored hair silhouettes and tied-hair motion depth · 2026-12-23

Each character model now carries six authored hair cuts alongside the original, and the tied
ponytail adds a lateral counter-sway and a walk-locked tip harmonic.

- The [hair cuts](../../../../crates/walk-game/src/world/character/hair.rs) reshape the existing
  textured hair cards in bind space for two more silhouettes per model (a swept undercut and a
  centre-parted wave for Sam; a mid-length sweep and a low full tail for Maya), without new
  models or rigs.
- The [tied-hair motion](../../../../crates/walk-game/src/model/character_motion/hair.rs) keeps
  the two damped bends, adds a lateral counter-sway while walking and turning, and feeds a bounded
  tip harmonic; the native tests keep the seam, hitch, clamp and settle guarantees.

**Still open** Hair motion still uses two weighted bends with no strand collision, cloth
simulation, voice synchronisation or cross-floor pedestrian travel. The cast still shares two
base rigs. The local API returned 502. Authenticated tenant workflows and physical phones
remain unverified.

## Notebook editing, follow-up threads and round summaries · 2026-12-23

Open a station notebook and use **Edit** to change a saved observation, read a follow-up chain
three generations deep, or **Round summary** to draft a summary naming the stops the round
visited.

- The [observation model](../../../../crates/walk-game/src/model/observations.rs) adds the
  station-owned edit payload (`documents.update` with the loaded version), a
  multi-generation [follow-up thread](../../../../crates/walk-game/src/model/observations.rs)
  that stops at a missing, foreign or cyclic link, and a round-summary draft helper; its
  native tests cover all three.
- The [notebook](../../../../crates/walk-game/src/world/notebook.rs) renders the full validated
  chain, edits the loaded draft through the granted `documents.update` action, and seeds the
  form from the visited stops the [round](../../../../crates/walk-game/src/model/round.rs)
  recorded.

**Still open** Direct evidence attachments, publishing or revision history in the notebook and
live tenant persistence remain open. The local API returned 502, so authenticated tenant
workflows remain unverified.

## Narrow screens, 200 percent zoom and focus return · 2026-12-23

Measure the game at 390 CSS pixels and raise the game zoom to 200 percent. Dialogs scroll
instead of clipping, the map stacks its floor list above the plan, the lift selector uses two
columns, and closing a dialog returns focus to the control that opened it.

- The [UI zoom clamp](../../../../crates/walk-game/src/ui/render/mod.rs) now tops out at 200
  percent in the keyboard shortcuts, the [Controls buttons](../../../../crates/walk-game/src/shell/settings.rs)
  and the palette.
- [Modal dialogs](../../../../crates/walk-game/src/ui/render/widgets/modal.rs) scroll, the
  [map](../../../../crates/walk-game/src/shell/map.rs) stacks in its compact layout, the
  [lift selector](../../../../crates/walk-game/src/shell/lift_panel.rs) uses two columns and the
  [inbox](../../../../crates/walk-game/src/shell/inbox.rs) tabs wrap.
- [Focus return](../../../../crates/walk-game/src/ui/render/focus.rs) restores the opening
  control when a dialog closes. The compact checks in
  [ui.spec.ts](../../../../crates/walk-game/e2e/ui.spec.ts) cover 390 × 844 at 200 percent zoom.

**Still open** Physical iOS and Android devices, browser zoom, orientation changes and switching
apps mid-gesture remain open. The local API returned 502, so authenticated tenant workflows
remain unverified.

## Ranked targeting for colleagues and stations · 2026-12-23

Walk up to a colleague or a desk on any floor and press **E**, or click the same subject with the
pointer. The prompt and the pointer pick now resolve through one ranker, so an occluded or
out-of-range subject is targetable from neither path.

- The [targeting ranker](../../../../crates/walk-game/src/model/targeting.rs) scores each
  candidate by range, facing and static visibility with a stable key tie-break, and its native
  tests cover nearer-wins, first-person facing, occlusion and tie order.
- The [keyboard prompt](../../../../crates/walk-game/src/world/input.rs) and the
  [pointer picks](../../../../crates/walk-game/src/building/scene.rs) both call it; the
  [sightline rule](../../../../crates/walk-game/src/world/mod.rs) is the same `clear_reach`
  check the nameplates use.

**Still open** Physical-device checks for partial obstructions and live tenant labels remain
open. The local API returned 502, so authenticated tenant workflows remain unverified.

## Map landmark actions · 2026-12-23

On Operations 1, press **M** and choose **Lift** or **Andon** on the floor plan. The map closes
and the walker heads to the lift lobby or the cord approach on the current floor. Viewing another
floor keeps the landmarks as labels, like the stairs.

- [Map landmarks](../../../../crates/walk-game/src/shell/map.rs) make Lift and Andon buttons on the
  viewed current floor. Lift targets the lobby in front of the doors that the
  [journey](../../../../crates/walk-game/src/model/journey.rs) uses; Andon targets a point inside the
  cord's 1.65 m inspection range. A legend line under the room list names the landmarks and the
  stairs buttons.
- The [navigation checks](../../../../crates/walk-game/e2e/navigation.world.spec.ts) click both
  landmarks on the start floor and wait for the `Call lift` and `Inspect the andon cord` prompts.

**Still open** The new landmark checks await the owner validation phase (compile and Chrome run).
Physical phones, the 390 CSS pixel and 200 percent zoom reachability pass and further map legend
details remain open. The local API returned 502, so authenticated tenant workflows remain
unverified.

## Campus guide in Controls · 2026-12-23

Open **Controls** (`F4` contrast, `[` / `]` zoom or the HUD settings button) and read the Campus
guide section under the control table.

- [Controls](../../../../crates/walk-game/src/shell/settings.rs) gains a Campus guide: routes (lift,
  stairs, map, command search), workstations (sit with E and read the sheet), roles (Directory >
  People, seated roles) and notices. The notices name the served paths
  `assets/look/manifest.json` and `assets/models/cesium_man.LICENSE.md`, the repository NOTICE and
  the SIL OFL fonts, without importing the mock's embedded engine archive.
- The compact HUD checks in [ui.spec.ts](../../../../crates/walk-game/e2e/ui.spec.ts) assert the
  guide heading renders in the Controls modal.

**Still open** The clickable notices modal landed in the 2026-12-23 notice slice; physical phone
readability remains open. The local API returned 502, so authenticated tenant workflows remain
unverified.

## Clean camera view, hair motion and colleague exchanges · 2026-12-21

On Operations 1, start a walk to **Pia Field** and press **C**. Watch her turn, then hold **Z** during the conversation. On a phone choose **Controls → Hide controls**. Drag to look and tap once to restore the HUD.

- [Clean view](../../../../crates/walk-game/src/world/clean_view.rs) hides the walking interface, labels, reticle and route markers. It leaves the player and camera live. A transparent layer catches the restoring tap before a desk or the floor can receive it. Opening a map or dialog restores the interface.
- [Tied hair](../../../../crates/walk-game/src/model/character_motion/hair.rs) follows the head and upper spine on two new joints in Maya. The ends lag during turns, sway with the stride and settle at rest. The crown and compact knot stay fixed to the head. Asset tests check the packed weights and control parents.
- [Garments](../../../../crates/walk-game/src/world/character/wardrobe.rs) use three shared normal maps across nine colour variants. Directional twill, double stitching, pockets and folds pick up light around the cuffs, elbows and waist. This adds surface detail without simulating cloth.
- [Colleague exchanges](../../../../crates/walk-game/src/model/character_motion.rs) coordinate gaze, nods, facial movement and gestures across a short opening and response. Visits and movement interrupt the exchange. These silent animations neither read nor write tenant messages.

The production build served 9,071,113 gzip-compressed Wasm bytes. All 318 native tests, 21 full-quality Chrome scenarios and four additional gameplay captures passed. Checks included restoring the HUD by touch, dragging across hidden controls, map access, animation loading, visits and seating. Formatting, native and Wasm Clippy, targeted TypeScript and diff checks passed.

**Still open** Hair motion uses two weighted bends (extended with lateral counter-sway and a tip harmonic in the 2026-12-23 slice). There is no strand collision, cloth simulation, voice synchronization or cross-floor pedestrian travel. The cast still shares two base rigs. The local API returned 502. Authenticated tenant workflows and physical phones remain unverified.

## Conversation portraits and two-stop walks · 2026-12-21

On Operations 1, watch the aisle, then use **Search → Lily Banks → Walk over**. Let the camera settle and hold **Z** or **Lens** for a close-up. Release to return to the two-person view. Compare the same shot with Zara Lane.

- [Facial geometry](../../../../crates/walk-game/src/world/character/features.rs) varies the cheeks, nose, jawline and chin. Four profiles per rig share the original skinning, eye pivots and clothing. Each profile is cached. The [expression track](../../../../crates/walk-game/src/model/character_motion/face.rs) varies articulation and response timing. Listeners glance at a hand, raise their brows and smile with their lower lids as well as their cheeks.
- The [portrait camera](../../../../crates/walk-game/src/world/camera.rs) adjusts aim and field of view while keeping the camera on its collision-tested shoulder. The conversation card stays usable. On phones the frame leaves room for the card below the speaker.
- [Room lighting](../../../../crates/walk-game/src/model/sky.rs) adds warm light from stone and cooler light from plaster to both diffuse environment maps at upload. Window bays cast soft bands across the ceiling and columns. These are authored reflections. The game does not compute global illumination every frame.
- [Two-stop walks](../../../../crates/walk-game/src/model/routine.rs) can cover up to 6.88 m each way. A colleague may turn at the first stop or continue straight before returning. Both legs stay reserved during visits. The walker accelerates from rest when the conversation ends. Animation is independent of tenant messages, permissions and job state.

The production build served 9,057,389 gzip-compressed Wasm bytes. All 313 native tests and 19 full-quality Chrome scenarios passed. Four additional Chrome checks captured three portraits and measured a 13.73 m return walk on Operations 1. The walker reached 4.88 m from the start before returning within 15 cm. Native and Wasm Clippy, formatting, targeted TypeScript and diff checks passed.

**Still open** The eight profiles share two underlying models. Individually authored faces, hair and cloth simulation, voice synchronization and pedestrian trips between floors remain open. The local API returned 502. Live tenant workflows and physical phones remain unverified.

## Inspection lens and shoulder swap · 2026-12-21

On Operations 1, press **X** to look past the other shoulder, then hold **Z** and drag toward a desk. Release to return to the walking view. **V** switches to first person, where the lens also works. **R** restores the right shoulder and resets the camera. On a narrow screen, hold **Lens** above the thumbstick and drag that finger to aim.

- The [lens](../../../../crates/walk-game/src/model/camera.rs) magnifies the normal view 2.4× and reduces turn sensitivity in proportion. A closer conversation shot keeps its existing field of view.
- The [camera](../../../../crates/walk-game/src/world/camera.rs) moves sideways within the existing collision limits and uses the portrait light to pick out the near shoulder. The player label and peripheral names disappear while magnified. Focused interactions and job alerts keep their existing label rules.
- The [touch control](../../../../crates/walk-game/src/world/touch.rs) owns its drag until release, cancellation or interruption. Looking closer leaves the player in place and grants no remote interaction or access to tenant data.

The release build served 9,054,369 gzip-compressed Wasm bytes. All 308 native tests and 11 full-quality Chrome scenarios passed, including camera collision and a guided workstation visit. The [browser checks](../../../../crates/walk-game/e2e/navigation.world.spec.ts) cover both camera modes, mouse sensitivity, shoulder reset, touch release, cancellation and blur on a 390 × 844 viewport.

**Still open** Shoulder switching requires a keyboard. Test reach and readability on physical phones. The local API returned 502, so authenticated job labels and live workflows remain unverified. Distinct character models, longer pedestrian trips and dynamic indirect lighting remain open.

## Character silhouettes, clothing, lighting and pedestrian routines · 2026-12-21

Watch the main aisle on Operations 1, then choose **Search → Lily Banks → Walk over**. The player wears a petrol jacket with striped cuffs and a chevron across the back. Lily has a raised forelock, bronze frames and a blue checked shirt. Other characters keep walking during the visit.

- [Hairstyles](../../../../crates/walk-game/src/world/character/hair.rs) reshape the original hair geometry, with four new silhouettes per model plus each original. The short styles vary the crown, part and sweep. The long styles include a knot, side sweeps and a fuller tail. Meshes are shared by cut.
- [Clothing](../../../../crates/walk-game/src/world/character/wardrobe.rs) uses separate front and back texture panels for sports jackets, utility overshirts and checked shirts. Nine colour and pattern combinations include woven stripes, pockets, seams, buttons and zips. These details are textured on the existing garments.
- [Desk lighting](../../../../crates/walk-game/src/building/scene/bounce.rs) adds lamp and screen colour to nearby surfaces and contact shading beneath props and columns. [Architectural lighting](../../../../crates/walk-game/src/world/environment.rs) adds warm cove light and reflections along the glazing. These are authored light effects with no extra shadow maps.
- [Pedestrians](../../../../crates/walk-game/src/model/routine.rs) take staggered walks of up to 3.67 m each way. They accelerate, slow down, look back and return. Each walk checks furniture, vertical routes, the visitor and reserved paths to other chairs and stations. A guided visit or conversation pauses the selected colleague. This animation has no connection to job status.

The production build served 9,052,477 gzip-compressed Wasm bytes. All 306 native tests and 15 full-quality Chrome scenarios passed. The new browser check followed the same colleague more than 2.1 m from the start and back within 25 cm. The suite also checked animation loading, lighting, mobile touch cancellation and focus loss, mouse and keyboard play, visits and seating. Formatting, Clippy, targeted TypeScript and diff checks passed.

**Still open** The cast uses two underlying bodies. Fully distinct face models, cloth and hair physics, dynamic indirect light, longer multi-stop pedestrian routes and voice synchronization remain open. The local API returned 502. Chrome emulated a narrow phone. Live tenant workflows and physical phones remain unverified.

## Eye contact and character detail · 2026-12-21

On Operations 1, use **Search → Lily Banks → Walk over**. Watch the colleague turn as you arrive. The [gaze controller](../../../../crates/walk-game/src/model/character_motion.rs) moves the eyes ahead of the neck and shoulders, then reduces their rotation as the head catches up. Each eye turns slightly inward at close range. Short glances are smaller during conversation. The target comes from the existing greeting and visit logic. Eye motion never changes who is selected or who can access a workspace.

The [rigging script](../../../../scripts/walk-game/face-rig.py) now creates ten controls on each of the two models. Each eye rotates around its own centre. Separate mouth corners lift and spread during smiles, with cheek movement and subtle differences in facial fullness. [Eyewear](../../../../crates/walk-game/src/world/character.rs) uses two reusable frame meshes with open lenses. Each pair takes one child entity instead of eleven.

The release build passed 304 native tests and eight full-quality Chrome scenarios. The checks covered a guided visit, a touch directory visit, keyboard movement, mouse look, workstation access, touch cancellation, focus loss and recentering. The asset test checks both skins for the resting eye pivots and vertex assignments. The compressed Wasm response was 9,051,085 bytes. The local API returned 502. Live tenant workflows and physical phones remain unverified.

The character pass above adds hair and clothing variants. The gaze uses estimated eye heights and timed glances. It does not track the other character’s animated pupils.

## Facial animation and conversation camera · 2026-12-21

Choose **Search → Lily Banks → Walk over** on Operations 1. In third person, the camera turns toward the colleague before narrowing its field of view. A short-range light brings out the face against bright signs and windows. Portrait screens leave extra space for the conversation card. Drag to resume manual control or press **V** for first person.

The [asset build step](../../../../scripts/walk-game/face-rig.py) adds upper and lower lid, brow, smile and jaw controls to both existing CC0 skins. It preserves the neck blend and reuses the head bind matrix. The two files grew by 8,328 bytes combined. [Facial timing](../../../../crates/walk-game/src/model/character_motion/face.rs) varies blinks by character, raises brows at greetings and alternates mouth movement with the existing hand gestures. These are silent local animations. They do not read messages, indicate a real reply or change tenant access.

The later eye contact pass above extends this rig with eye aim and cheek movement. The jaw follows a gesture rhythm. Voice playback and phoneme synchronization remain open.

The release build passed 302 native tests and 13 full-quality Chrome scenarios across both camera modes, guided visits, manual orbit, seating, animation loading, keyboard and mouse controls and emulated touch cancellation and focus loss. The Wasm response was 9,051,155 bytes with gzip. A separate recording showed the eyelids closing and reopening during an Operations 1 conversation. The local configuration endpoint returned HTTP 502. Cross-floor job data used a fixture. Physical phones and live tenant access remain unverified.

## Following up during a visit · 2026-12-21

Press **O** or tap **Notes** during a conversation. Closing the notebook returns to the colleague. **Follow up** saves a separate workspace draft with a parent document ID. On subsequent visits, the notebook retrieves one preceding entry and checks the station, ID and document status before rendering it. **Remove link** keeps the typed text. Retrying an unchanged save in the open form reuses the same idempotency key. Closing the form discards that key.

**Job activity → Record observation** links a draft to the selected ledger row. The [reference](../../../../crates/walk-game/src/model/observations.rs) carries only validated run and call UUIDs, tool name and toolkit version. Inputs, results and evidence stay in the ledger. **Open run** requires run access. Document metadata can be edited elsewhere and serves only as a reference. The later notebook edit, follow-up thread and round-summary slice adds editing through `documents.update`, a validated multi-generation thread and a round summary draft; direct evidence attachments remain open.

[Colleague behavior](../../../../crates/walk-game/src/model/character_motion/attention.rs) waits for a stable approach before greeting. One nearby colleague turns, pauses work, nods and looks away. Standing colleagues can wave. Conversation gestures alternate hands with coordinated head, neck and shoulder movement. Idle pairs vary the pause before replying. Facial animation is covered in the later conversation pass above.

Walking directions count down the remaining path on the current floor. An amber marker identifies the next bend. The lift light widens as the doors open. A passing train, planted terrace and shaded seating are visible through the glazing. The exterior is scenery and cannot be visited.

Verification on the final production build covered 299 native tests and 17 full-quality Chrome scenarios. The visit test saw a greeting before conversation and other colleagues moving during it. A 390 × 844 phone fixture verified the complete note text, a lost response and retry with the same key, linking and unlinking, a read-only reload and navigation from a saved call reference to the run. The local configuration endpoint returned HTTP 502. Live persistence and physical phones remain unverified. Compressed Wasm was 9,049,590 bytes.

## Station observations and office detail · 2026-12-21

**Station sheet → Field notebook** opens [observations](../../../../crates/walk-game/src/world/notebook.rs) for the current workspace and station. **Save observation** calls `documents.compose` with the typed text, station metadata and a station-specific unit. Each observation is an unpublished workspace document, visible to authorized readers. **Latest** and **Older** use `documents.list` and `documents.get`. The client checks the returned ID, unit, station and active status. A change of signed-in identity, tenant or notebook permissions closes the active notebook. No tenant notes are written to browser storage. Attaching evidence, linking a specific round, and managing revisions in the notebook remain open.

The two character rigs have knit shirts with contrasting shoulder panels and ribbing. Nearby idle colleagues turn toward each other across clear aisles, pause for a response and break off when approached. This animation signals no tenant activity. A single mesh per floor adds reflected color near the neon rails and ceiling fixtures. Cool fill light and less edge distortion improve visibility. Facial animation, more varied silhouettes and dynamic lighting remain open.

The combined production build passed 287 native tests and 11 full-quality Chrome scenarios. The local API returned 502 for configuration, so the notebook test used a controlled tenant fixture. It verified the complete submitted text, paging, reload and read-only access at 390 × 844. Live persistence still needs verification against a running tenant. The production preview served 9,024,596 gzip-compressed Wasm bytes.

## Analog touch movement · 2026-12-21

On the compact HUD, slide the thumbstick to change direction without lifting. The [movement controller](../../../../crates/walk-game/src/model/locomotion.rs) ignores small movements near the center, holds walking speed across the middle band and accelerates to a jog at the rim. The rim brightens in the jogging range. Dragging beyond the pad keeps steering until release. Stairs still limit speed. The other finger can look around independently.

A short sign-in failure now fits beside the floor title at 390 × 844. Detailed problems retain the scrolling panel. Verification covered 283 native tests and six full-quality Chrome scenarios, including diagonal steering, jogging past the rim, recentering, cancellation, focus loss, simultaneous look, Andon interaction, desktop jogging and map navigation. The production preview served 9,007,719 gzip-compressed Wasm bytes. The local API returned 502 for configuration, so this pass covered signed-out play. Physical device testing, left-handed layout and wide tablet support remain open.

## Second opinions and desk animation · 2026-12-21

From **Job activity**, choose **Ask a colleague** on a tool call. The [recipient list](../../../../crates/walk-game/src/world/activity/ledger.rs) pairs the building’s authored names and floors with seat titles from the active tenant. It skips the source desk, closed positions and rooms without a position. Selecting a seat opens its message history and an editable question with the tool, version, run ID and call ID. **Send question** posts to that position. **Back to calls** reloads the same ledger page. This shares a reference only. The recipient gets no additional access to evidence. Attaching evidence, tracking linked replies, delegating approvals and attaching files remain open.

[Seated colleagues](../../../../crates/walk-game/src/model/character_motion.rs) alternate typing, scanning the screen, reaching for a mouse and looking down at the keyboard. These gestures fade during conversations and convey no job status. Framed planting now surrounds the lobby wordmark and marks both ends of the window promenade.

Verification covered 282 native tests and seven full-quality Chrome scenarios. The 390 × 844 phone checks covered cancellation, focus loss, desktop input, recipient filtering, explicit submission and returning to the same failed call. The local API was offline, so message and permission checks used controlled tenant fixtures. The production preview served 9,005,637 gzip-compressed Wasm bytes.

## Discussing a tool call at the desk · 2026-12-20

During any conversation, **T** or **Tools** opens the colleague’s existing toolbox. Back returns to that person. **Job activity → Ask about call** opens an editable [seat question](../../../../crates/walk-game/src/world/input.rs) for a call on the current ledger page. The [draft](../../../../crates/walk-game/src/model/activity.rs) names the tool, version, run and call. It asks about the outcome without including inputs, evidence or credentials. Only **Send question** posts to the selected position. A user with permission to post can ask about a failure without permission to run the tool. A shared job does not identify which person made the call.

The [interior](../../../../crates/walk-game/src/building/scene.rs) has zone signs inset into the lobby approaches, personalized field notebooks, handled mugs and variations of planters, reference books and trays. These use authored station data. The notebooks are props. Round-specific observations, linked replies, approval handoffs and carrying evidence to a different desk remain open.

Verification covered 280 native tests and 10 distinct Chrome scenarios, nine at full quality. The reduced-quality permission test missed Open run once. It passed twice after the test waited for a stable button position. Chrome emulated a 390 × 844 phone. The tool and message checks used controlled tenant fixtures because the local API was offline. The production preview served 9,003,627 bytes of compressed Wasm.

## Walking and browser startup · 2026-12-20

Two keyboard routes reproduced the reported blockers on the previous build. The S2 guard stopped a descending player near S1, and the O1 customer desk stopped the walker in empty space beside the chair. [Flight movement](../../../../crates/walk-game/src/model/locomotion.rs) now uses the rails until landing. End guards close the unused openings on S2 and B3. The native regression traverses all eight links both ways at the centre and each rail. [Furniture](../../../../crates/walk-game/src/building/mod.rs) uses separate desk, table and chair footprints. Shallow overlap permits retreat and sliding. Guided walks detect sideways drift that makes no progress toward a waypoint.

**M → Down / Up** routes to the landing for the named floor. Walk between the rails to take the stairs. The map only offers connected flights, and the in-flight hint identifies both ends.

The shoulder camera stays close while clearing the bottom tread. Taking a seat plans an approach around the desk and leaves space for the returning colleague. If there is no short clear route, the player remains standing. Other moving pedestrians can still cross a seat transition. A blocked seat needs clearer feedback.

Verification covered 279 native game tests and 11 distinct full-quality Chrome movement scenarios across the fixes, including keyboard stair and lift travel, a desk approach and dismount, wall sliding, touch cancellation and the map. One old rectangular overlap check reported a contact 32 cm from a chair corner as penetration. Both collision checks passed using closest-point distance to the circular player with 1 mm tolerance. The final compressed Wasm was 8,994,507 bytes.

The [browser loader](../../../../web/boot.js) overlaps module and Wasm loading, resolves assets from nested routes, reports slow model loading and offers recovery after startup or graphics failure. The [Conveyor web host](../../../../crates/api/src/web.rs) and preview support compressed assets with raw fallback. The local service check passed 13 Chrome scenarios including sign-in, a decision write, stream updates and portfolio reads against isolated seeded tenants. Signed-out Today displayed only the bundled demo with no API traffic.

Before the movement changes, one cold Chrome run on the local Conveyor host reached the first interactive frame in 0.76 s and full character readiness in 1.80 s. Simulated slow 4G with CPU throttling took 48.62 s and 74.84 s respectively. Both completed 20 floor changes without reported errors. These are individual samples. Slow connections, physical phones and the deployed container still need verification.

## Finding workspaces and reviewing evidence · 2026-12-20

**Directory → People → Workspaces** indexes 38 [workspace destinations](../../../../crates/walk-game/src/building/workstations.rs) across all 72 authored stations. The list identifies each primary destination and related Tools entry. Visiting, adding stops and changing floors reuse the existing round and lift controls. The guide shows the building layout even when signed out. Tenant screens still require their own grants.

The minimap counts affected desks on the current floor. Amber rings show jobs awaiting approval, coral squares show failures. Counts can exceed the number of jobs when several positions share a binding. The conversation card groups the job outcome and round progress above the actions. The Controls menu shows display settings first and includes touch and job shortcuts. The account panel only offers decision actions granted by the manifest, with Edit restricted to a selected record.

The [tool history](../../../../crates/walk-game/src/world/activity/ledger.rs) follows server cursors within a run. It shows latency, status and available error class. Evidence opens in the existing result browser. The player can return to the same page or refresh runs while retaining the selected run if still available. Evidence stays separate from the input for a new call. A linked work-package evidence room, exact approval handoff, live multiplayer and physical phone testing remain open.

## Job review rounds and world detail · 2026-12-18

**Jobs → Add to round** appends one desk per job whose latest visible run needs approval or failed. The [planner](../../../../crates/walk-game/src/model/round.rs) preserves the existing queue, skips jobs already represented there and orders new approvals before failures. The count covers all pages. The Jobs tab still lists each desk individually. The active tab is highlighted and the underlying directory hides until Back or Escape.

**My round** shows current status for each bound desk. During a conversation, **J** or **Job activity** opens the same [run and tool history](../../../../crates/walk-game/src/world/activity.rs) as the desk, with the same permission checks. Returning keeps the conversation and next stop. The itinerary stores station IDs, so a newer attempt may appear by arrival. A resolved job stays on the walk until visited or removed. Linking an exact approval or failure to its evidence and carrying that record across desks remain open.

The [building](../../../../crates/walk-game/src/building/scene.rs) now shares nine exterior towers between floors. The skyline rises above the horizon, with lit suites, roof caps and depth changes as the walker moves. Floor-coloured sconces and inset threshold bands mark interior transitions. These surfaces leave collision and navigation unchanged.

## Camera and interior verification

The first camera pass on 2026-12-18 passed 262 native tests and 17 full-quality Chrome scenarios. The checks include physical stair and lift travel, camera bounds, manual orbit during conversation, seated reset, touch cancellation, and keeping a colleague on screen while opening a workstation after a lift ride. The Chrome run used desktop and emulated touch input. The job and tool scenarios used controlled fixtures because the local tenant API was unavailable.

The follow-up passed 266 native tests and 16 full-quality Chrome scenarios. The zoom scenario passed on rerun after waiting for the first zoom step before sending the second keypress. New checks cover bystanders crossing the camera ray, short gaps between people, stair tread heights, toe clearance, label overlap and reticle alignment. The production Wasm build passed at 8.96 MB gzipped. Remaining checks include dense crowds, landscape phones and physical touch devices. After adjusting the distance at which the player model hides, the stair and lift, conversation and zoom checks passed again on the rebuilt preview. The avatar briefly disappears at the landing pillar to keep the view clear.

## Visiting agents and using their workstations

Updated 2026-12-17 on top of `de77ad33ce`. Search matches the authored names and roles of all 72 colleagues. Selecting a search result uses the existing floor shortcut. **Walk over** then follows a collision-aware route on that floor, turns the camera toward the colleague and opens their conversation within reach. Manual movement and Escape cancel the route. During a conversation or workstation inspection, only the selected colleague keeps a nameplate and the seat offer is restricted to that station.

Every [station sheet](../../../../crates/walk-game/src/world/sheet.rs) offers **Ask**, **Tools** and the existing primary destination. The [toolbox](../../../../crates/walk-game/src/world/toolbox.rs) separates suggested workspaces from the tenant's job grants. It matches `positions.list` by `meta.station`, skips closed seats and requests enabled `tool_bindings.list` entries for the returned job binding. It shows up to four distinct toolkit versions and permission ceilings. The Tools catalogue opens on the same floor. The conversation card and sheet both open the existing seat thread. Reading and posting depend on separate grants.

The native route check covers every authored station from the lobby coordinates with station solids and standing or seated colleagues. It excludes other furnishings and moving bodies. The [browser checks](../../../../crates/walk-game/e2e/workstation.world.spec.ts) exercise signed-out visits to Lily Banks on O1 and Sofia Moss on T2, cancellation and restart, a related destination and compact tenant fixtures with and without permission to invoke tools. The fixture checks the tenant header, job and seat IDs, excludes an unrelated grant and verifies that tapping Tools does not move the avatar.

### Seat messages

An open [seat history](../../../../crates/walk-game/src/world/input.rs) now checks for addressed messages every ten seconds with the tenant's read grant. The panel follows server cursors, filters each page by the selected position and shows up to six messages in reverse posting order. It polls the last page while open. A post requests a fresh read and a second submission is ignored until the first finishes. Closing and reopening creates a separate visit so old responses cannot update the new conversation. These are messages addressed to the seat. A direct reply addressed elsewhere belongs in the relevant inbox.

### Visiting another floor

**Directory → People** previews all nine floors without moving the player. The [roster](../../../../crates/walk-game/src/shell/directory/people.rs) groups colleagues by floor with their roles, station labels and available job status. **Visit** starts a [guided trip](../../../../crates/walk-game/src/model/journey.rs). From another floor the walker follows the aisle, calls the passenger lift, walks through the open doors, rides to the requested stop, steps out and approaches the colleague. Cancelling during a ride leaves the physical lift to finish the trip. The regular directory floor list retains its shortcut. Lift codes, stair destinations, zone signs and illuminated department panels help orient the walker.

The fixed-step test drives the controller from O1 to all 72 stations using the actual lift state machine, station solids and standing colleagues. It excludes decorative furnishings. The [browser checks](../../../../crates/walk-game/e2e/directory.world.spec.ts) cover O1 to T2 via the lift and a narrow touch visit within O1.

### Following a route

The [floor guides](../../../../crates/walk-game/src/world/trail.rs) and minimap sample the same route as the controller. Outlined chevrons pulse toward an arrival ring while the walker advances. The shoulder camera looks into bends until the player takes over with a drag, arrow key or reset. First person retains manual steering of the view during the walk. The prompt offers **Cancel** alongside the keyboard shortcut. During a visit, only the destination nameplate shows and nearby chairs stop offering seats until the walk ends. After 0.55 seconds at a standstill the controller replans from the current position using the latest character footprints. It retries twice, preserving the original pin or colleague. Persistent obstructions can still stop the walk. Multi-floor guidance uses the lift. Stair routing and prediction of crossing traffic remain open.

### Planning a round

**Directory → People → My round** offers Incident response, From strategy to delivery and Trace a run. **Add** puts any of the 72 colleagues on a [local itinerary](../../../../crates/walk-game/src/model/round.rs) in selection order. The numbered button removes that person. The planner pages through three stops at a time. Start walk uses the same lift and aisle controller as Visit. A stop counts when the named conversation opens. The walker pauses there until the player chooses **Next stop** in the conversation or workstation, presses **N** in conversation, or resumes from My round. Stand before continuing from a seat.

**First** moves a stop to the front of the queue. Cancelling travel preserves the itinerary. The tab stores unfinished rounds in session storage with authored station IDs and a visit count. Reload restores the plan paused. Completion and Clear remove the stored plan. Storage may be unavailable in private browsing. A route records visits only. It never posts a question, calls a tool or marks a tenant task complete. The three routes connect authored stations and do not follow a specific incident, project or run across screens. Cross-device rounds, arbitrary ordering, round summaries and scoped record handoffs remain open.

### Finding work across floors

**Directory → People → Jobs** groups the existing status feed by desk. The game lists desks with jobs awaiting approval first, followed by failures and running jobs. Choose **Visit** to travel or **Add** to build a round. Only the authenticated session’s bound positions with a matching run in the current window appear. A shared job can appear at multiple desks. This view cannot identify who executed a run or represent the full approval queue.

**Tools → Meet related colleagues** suggests up to three other authored stations by shared workspaces, breaking ties by floor distance and name. The game uses the same walking and lift controls as the directory. These links provide directions only. They do not assign work or transfer record context.

The [Chrome scenarios](../../../../crates/walk-game/e2e/directory.world.spec.ts) cover an authenticated fixture with a T2 approval, an unrelated run and two O1 jobs. They also cover restoring a paused round, moving a stop to the front, walking from Solution design to Domain modelling and opening the WP-101 station. The live tenant check still needs a working API.

### Job history and tool calls

**Tools → Runs and tool history** opens a [job activity panel](../../../../crates/walk-game/src/world/activity.rs) for a bound seat with permission to read runs. Multiple positions can share a job, so the snapshot cannot establish which colleague performed the work. The [history model](../../../../crates/walk-game/src/model/activity.rs) filters the newest 200 tenant runs by the position's job binding. Older and Newer switch between matches. Open run links to the selected record on the current floor when the manifest grants `runs.get`. The detail screen reads status, attempt, version, date and card from the nested run record. Each ledger request asks for five calls and checks their run IDs again before display.

A successful operation on a running job offers **Prepare** when the manifest grants `tools.call`. The user must enter fresh JSON and explicitly send the call. The game sends the run ID, canonical operation name and new input. The broker resolves the current tool and enforces the binding, schema and effect ceiling. The previous call's arguments and credential alias never populate the form. A response shows status and the returned data. Large values are split into pages of 240 characters. **Refresh** keeps the selected run when it is still visible and otherwise opens the newest match. Closing the panel discards pending UI replies. It cannot revoke a submitted call.

The 390 × 844 Chrome fixtures cover unrelated jobs and calls, a completed run, a denied call grant, a fresh JSON submission and the run link. No deployed tenant was used. The signed-in fixtures also exercise browsing without call permission, preparing a first call with an empty ledger and a job status change.

### Desk displays and job updates

Press **V** while seated to face the desk screen. The [monitor insert](../../../../crates/walk-game/src/world/monitor.rs) shows the authored colleague and station, leaves picking to the physical monitor and updates the job line when state changes. The station sheet includes the attempt number. Running jobs and approval waits appear above colleagues outside the focused conversation.

The [shared status read](../../../../crates/walk-game/src/world/pulse.rs) requests the newest 200 runs every 15 seconds after the previous response, only for a session with positions, job bindings and read grants. The first matching run per job supplies the status. Read errors clear old results, and a session change discards pending responses. Missing matches do not establish inactivity. The position map is still a session snapshot. This is polling, and history remains a separate snapshot opened on demand.

### Discovering a first operation

On a running job, **Explore job tools** in the history panel opens [operation discovery](../../../../crates/walk-game/src/world/activity/discovery.rs). It refreshes up to 200 enabled job bindings and requests published catalogue pages via `tools.list`. Suggestions match the toolkit key, version and effect ceiling. **Next** moves through three suggestions at a time. **Load more** advances the server cursor. With call permission, **Prepare** uses the versioned `tools.get` contract when granted, checks the returned identity and displays top-level field hints. Compact object schemas with up to eight properties use the existing Bevy form controls, with required fields marked and numeric bounds checked locally. Nested values and optional booleans use JSON fields so omission stays distinct from false. Complex root schemas, unverified suggestions and past calls keep the whole-input JSON editor. The broker still validates the complete input.

The broker resolves the effective binding when a call is sent. Run overrides, agent grants and operation allowlists can change the outcome. A listed suggestion does not guarantee access. Remaining work includes event-driven updates, older run pages, recursive schema controls, effective grant explanations and cross-workspace record scope.

### Inspecting tool responses

The [result inspector](../../../../crates/walk-game/src/world/activity/result.rs) opens nested records and arrays three entries at a time. Tables preview two fields per row. Open a row to reach its other fields. **Back** restores the parent page. **JSON** shows the selected value in 240-character pages. **Browse** returns to the index. The viewer includes returned checks, error details and messages, and excludes broker resume tokens from the envelope. Navigation checks the session and grants. Closing or refreshing removes the inspector. Large response streaming and following record links into related workspaces remain open.

### Interiors and conversation

The building now uses suspended wood panels, inset light strips, illuminated columns and shared furniture meshes for desk accessories and upholstered chairs. The 17 board stations display authored assignments. Live status remains on permission-scoped surfaces. Three skyline murals flank the lobby sign in rotating pairs. The lift carries a lit nine-floor directory and rails. Corner brackets mark the selected workstation without covering its carpet.

The [camera](../../../../crates/walk-game/src/world/camera.rs) compares shoulder clearance at conversation entry and holds its choice through the visit. It orbits toward the subject before moving closer. Drag, arrow keys, zoom or reset release automatic framing. The [camera arm](../../../../crates/walk-game/src/model/camera.rs) checks wall clearance, furniture heights, lift door leaves and jambs, with a delay before extending after obstructions. Furniture heights are inferred from station footprints. The arm shortens as bystanders cross the view. It holds the shorter distance for 160 ms through brief gaps, then eases back out. Shoulder selection also accounts for the view from each shoulder to the speaker. Only the conversation partner is excluded from the crowd check. The body model approximates each figure with four overlapping spheres.

Opening a workstation from a conversation keeps the colleague in frame. When furniture pushes the camera too close, the player model hides to keep the view clear. Both rigs alternate speaking and listening gestures, including a shoulder lead, palm movement, gaze changes and listening leans. These are local animations. Desk seats and backrests swivel with seated speakers while the casters stay planted. Chairs return to face the desk as occupants leave. Facial performance and additional rigs remain open.

### Character movement and seats

The [character system](../../../../crates/walk-game/src/world/character.rs) varies garment colours and idle tempo, turns towards a chair during approach and layers turn lean, conversation nods and a seated pose onto the two shipped rigs. [Seat occupancy](../../../../crates/walk-game/src/model/seating.rs) uses the same standing point as the rendered colleague. Desk and council seats target the chair and preserve the floor height. Occupants yield to a player claiming their desk. **E** or **Use** opens the claimed workstation. Stand returns the walker to the aisle. Moving to a different floor releases the seat. The role line changes no grants.

The [motion model](../../../../crates/walk-game/src/model/character_motion.rs) aligns gait phases, adds acceleration and braking lean, and alternates support during pivots. A greeting starts a timed sequence of nods and hand gestures. The player and colleagues glance toward conversation partners. Colleagues swing their arms opposite their steps, gesture while talking and move their hands during local desk work. The two rigs use different knee corrections and garment, hair and brow variants. Selected figures wear glasses or a watch attached to the animated joints. Desk lamps, personal items, perimeter lighting, textured carpets and framed landscapes furnish the office. Seated legs use procedural offsets. Hand placement, close contact with furniture, collision-aware chair approaches and more varied faces, rigs and gestures remain open. The revised rigs ease shoulder rotation and pull the waistband inside the shirt. Acoustic panels, warm vertical lighting, plants and furniture shadows break up the repeating bays. Local work cycles are animation cues. They do not establish that a tenant job is running.

### Office routines and locomotion

The [floor routine](../../../../crates/walk-game/src/model/routine.rs) replaces the two-minute opening standstill. Desk staff take staggered trips to their chairs, work, rise and return. Colleagues at boards, racks and council tables take short steps alongside the workstation, limited by floor solids. The nearest visible colleague turns to acknowledge a visitor, with a wave when standing. Moving away resets the greeting. A guided visit holds its target in place while other colleagues continue their routines. The player retains priority when claiming a chair. These local movements carry no information about tenant activity or availability.

The [two-bone solver](../../../../crates/walk-game/src/model/locomotion/feet.rs) derives knee bends and detached shoe transforms from the same ankle targets for both rigs. Flat-ground support anchors each foot in world space. The swing phase lifts the heel, extends the knee and rolls into contact. Walking and jogging use separate stride lengths. Arm swing, elbow recovery, torso counter-rotation and head stabilization follow the same beat. The walker brakes before reversing a jog. Shadows follow the posed ankles. The shoulder camera opens up during movement and samples a continuous point ahead on the guided route.

Both rigs use the rendered tread heights when climbing or descending stairs. The leading foot lifts before a rise and delays lowering on descent. Chest lean and head counterbalance change on stairs. The stairwell has lit risers, metal nosings and walnut handrails, with five shared meshes per flight. Floor-specific lift surrounds use side signs, skyline panels and recessed lights.

Both rigs retain planted shoe headings through gentle turns and release the offset through toe-off. A pivot shifts weight toward the supporting leg. Upper-body proportions vary by character and breathing eases back to rest after exertion.

The [office regression](../../../../crates/walk-game/e2e/workstation.world.spec.ts) measures other staff moving during a stationary conversation. Sharp turns, braking and stair transitions can still show foot sliding. Further work includes accurate hand contact, occupied-chair handoffs without clipping, facial animation, additional authored rigs and longer collision-aware errands between rooms.

## Compact touch play

Guest sign-in sits beside the floor title at 390 CSS pixels. Compact navigation buttons have a 44 px minimum height. The dialogue panel reserves space above the chair controls.

The [Bevy touch system](../../../../crates/walk-game/src/world/touch.rs) feeds thumbstick movement into the same collision and stair simulation as WASD. A drag beyond eight logical pixels turns the existing camera. Use queues the same interaction as E. Other taps use Bevy picking, including short taps that begin and end in one frame.

The [Chrome scenarios](../../../../crates/walk-game/e2e/navigation.world.spec.ts) passed at 390 × 844 with full rendering. They cover both finger release orders, touch cancellation, simulated blur and page restoration, drag versus tap on the map, keyboard walking, mouse orbit and walking up to the Andon cord. A cancelled Use leaves the panel closed. A tap opens it. The recorded session was signed out, so the panel asked for a tenant. No tenant action was submitted.

## Walking and the game shell

| Gap | Current Bevy behavior | Acceptance for a later implementation |
| --- | --- | --- |
| Touch walking and camera | Implemented on the compact Bevy HUD in this worktree. Steer continuously with the thumbstick and drag with another finger to turn. Tap Use for the nearby E action, or tap a target through Bevy picking. A drag cancels the click. Cancellation, focus loss and hiding the page release held input. | Check physical iOS and Android devices, landscape and larger touch screens. Test changes in orientation, browser zoom and switching apps mid-gesture. The pad follows the compact layout, so a wide tablet has no pad. |
| Narrow screens and accessibility | The mock reflows sidebars into touch controls and manages modal focus in the DOM. Bevy has keyboard focus, contrast and compact layouts, and the explicit game zoom control reaches 200 percent. Dialogs scroll, the compact map stacks its floor list above the plan, the lift selector uses two columns, inbox tabs wrap, and closing a dialog returns focus to the opening control. The canvas is distinct from the accessible Leptos UI. | Check physical touch devices, browser zoom, orientation changes and HUD overlap at other zoom levels; the 390 CSS pixel and 200 percent game-zoom checks sit in `ui.spec.ts`. |
| First-person reticle and camera reset | Bevy has first and third person, camera orbit, wheel zoom and obstruction avoidance. The mock puts a crosshair in first person and provides a recenter/reset in its overview. Reset view in Controls or R restores default yaw, pitch and distance while retaining the current camera mode and player position. The first-person reticle follows the E target on colleagues and devices, returning to a centre dot when no target projects. Entering first person while seated faces the monitor. | Check targeting near overlapping desks and lift doors. Verify the reset on touch devices and at different zoom levels. |
| Visible colleague cues and targeting | The mock highlights one visible colleague and shows their name and role. Bevy scores nearby colleagues and stations through one shared [targeting ranker](../../../../crates/walk-game/src/model/targeting.rs) by range, facing and static visibility (`clear_reach`) with a stable key tie-break; the keyboard prompt and pointer pick call the same resolver. First person excludes colleagues behind the walker and hides the player label. The nearby conversation target gets a name and role. Inspection isolates a station. Outside interaction range overlapping plates give priority to nearer colleagues. A closer shoulder camera frames the pair during conversation. Nameplates check static clearance to the camera, including lift door positions. Colleague labels hide on stairs and while riding. The active speaker has priority over the player marker. Nameplates and the reticle compensate for interface zoom. | Check partial obstructions on physical devices and keep the prompt and pointer action consistent; the shared resolver and its native tests cover the static sightline. |
| Transit wayfinding | Bevy has physical stairs, a working passenger lift and an in-car stop selector. Its HUD can call the lift and open the selector. Physical signs identify the stair destinations and the lift floor. Guided visits show the destination during the ride. The mock also names both stair landings and shows the destination during a ride and on arrival. Its minimap depicts stairs, cabin footprints and Andon. Bevy's minimap shows stairs and lift symbols, with a live heading, route pin, colleague markers and an Andon marker where available. The north-up map names both stair endpoints and the lift target, shows camera direction and estimates remaining distance for the active leg. On the current floor the floor plan's Lift and Andon markers are buttons that walk there, and a legend line names the landmarks. | Verify the landmark actions on physical touch devices and at 200 percent zoom. |
| Dedicated Kata lift | The Kata tower has its own lift car serving T2, T1 and B1–B3 with its own shaft, doors, occupancy, collision and arrival state; the main lift keeps all nine floors, the map offers the Kata landmark only at its stops, and guided trips between Kata stops use the Kata car. | Verify the live look and physical-device touch ride; the local API returns 502. |
| Flow and activity at a glance | Bevy has the physical Andon, its state/history panel and an inbox. The HUD now shows the principal, active tenant and stream state, and an Activity button opens a permission-scoped tenant journal with links to governed record routes and one-control shortcuts to the pending approval and meeting queues. | Verify the journal and queues on a live tenant and physical devices; the local API returns 502. |
| Company finder and operator index | Bevy's palette finds authored colleagues, rooms, floors and commands. The `/search` screen now submits one ranked `search.query` read, groups results by arm and links requirements and cards to their record routes; catalogue entries and other governed-asset kinds stay plain. The static operator-surface catalogue stays in the design pack and action discovery stays in the action console. | Verify live tenant search results and ranking presentation with the API reachable; check physical devices at narrow widths. |
| Campus guide and credits | The Controls menu covers movement, camera, inputs, zoom and contrast, and a Campus guide section now outlines routes, workstations, roles and the distribution notices (look manifest, character model licence, repository NOTICE, fonts). The mock additionally describes campus navigation and links to source and notices; Bevy has no clickable notices modal and no mock archive. | Verify the guide text at 390 CSS pixels and link an in-game notices modal if the owner wants a clickable surface. |

Implementation anchors include [world input and seating](../../../../crates/walk-game/src/world/input.rs), [nameplates](../../../../crates/walk-game/src/world/labels.rs), [travel state](../../../../crates/walk-game/src/world/travel.rs), [floor map](../../../../crates/walk-game/src/shell/map.rs), [minimap](../../../../crates/walk-game/src/shell/radar.rs), and [platform session and stream](../../../../crates/walk-game/src/platform/runtime.rs).

## People and the shared world

| Gap | Current Bevy behavior | Acceptance for a later implementation |
| --- | --- | --- |
| Player presence and shared view | The mock shows other players, their locations and a player roster by sharing positions across tabs or devices. Bevy renders the local avatar and local colleague figures and receives server events for records. It has no player presence feed, player list or remote avatars; the production contract is proposed in [GEMBA-WALK-PRINCIPAL-PRESENCE.md](../../../design/GEMBA-WALK-PRINCIPAL-PRESENCE.md) with the owner decisions pending, so no presence table, action, topic, remote avatar or roster is built yet. | Two principals in one tenant see each other enter, walk, move floors and leave. A different tenant sees none of those events. Implement the server and game units from the adopted principal-presence record. |
| Role selection and saved viewpoint | Bevy supports taking and releasing a nearby workstation seat and shows its role while seated. A player with the roster reads can now assume a configured department or position role as a view preset: the HUD and the player's nameplate show it, the walker moves to the role's authored floor, and the role, floor, room and camera mode are restored from `conveyor.walk.prefs.v1` on reload. The action manifest and authorization are untouched. | Verify the live tenant roster and physical-device reload behaviour; the local API returns 502. |
| Player messages | The mock has a shared player-message list on its Kanban collaboration tab. Bevy implements colleague questions, run-backed responses and an inbox for notifications and requests. The seated inbox also shows messages to the current position. The HUD opens a Messages modal over the existing tenant-scoped `messages.list`, `messages.post`, `messages.open_thread` and `messages.resolve` contract: it lists threads, shows a note log, posts with an intent, opens a card thread and resolves a thread while the colleague inbox and approval requests stay independent. | Verify live tenant conversations against the API (local API returns 502); real-time push is not wired. |
| Tenant-driven floor population | The mock adds a desk when a work package, portfolio, programme, project or staffed position is created. Bevy now reconciles those records from the existing reads into dynamic stations (`<kind>:<record_id>`) in free floor slots with canonical deep links; a repeat refresh adds no duplicate, a vanished record removes only its station, and the 72 authored rooms stay fixed. | Verify live tenant records against the API (local API returns 502); real-time push is not wired. |

## Operating walls and workstation workflows

The mock's wall selector has ten entries with tabs and scope selection. Bevy has action-backed destinations, including a real board and meeting room. The gaps below are in how work is presented at a physical station and in specific missing steps. Check the [station bindings](../../../../crates/walk-game/src/building/workstations.rs) and [screen catalog](../../../../crates/walk-game/data/screens.json) before adding a new action.

| Surface | Gap or partial coverage |
| --- | --- |
| Cross-wall navigation | Bevy's Walls switcher (HUD, destination header and palette) lists the ten operating walls with a scope picker built from granted reads (projects, programmes, meetings and work-package runs); a wall with a scoped destination opens its canonical route and every other wall carries the scope in the fragment, so a reload restores the same scoped screen. |
| Architecture | Bevy's Architecture wall at `/design/adm` (Architecture Board station) and `/architecture` (EA desk station) groups the adopted profile's phase overview, the artefact repository and search, contracts and waivers, reviews, organisation context and related board records from the existing `architecture.*`, `positions.chart` and `departments.list` reads; denied or refused reads are shown honestly and the station sheets name the wall. |
| Portfolio and programme | The Portfolio (`/portfolio`) and Programme (`/portfolio/:programme_id`) screens now carry one dashboard each: the investment queue from `portfolio.in_flight`, budget and capacity from `value_stream_budgets.list` and `metrics.flow`, delivery timeline from `tranches.list`, benefits from `benefits.list`, programme metrics from `metrics.programme`, streams from `programmes.stream_list`, stakeholders from `stakeholders.list` and scoped organisation/RACI from `positions.chart` and `raci.matrix`, with denied or refused reads shown honestly. | Verify live tenant portfolio and programme data; the local API returns 502. |
| Kanban and coaching | The Board screen at `/board/:board_id` carries a Board flow panel beside its lanes and cards: each lane's server `wip_limit` against its `card_count` (a lane without a limit says so), the flow summary from `metrics.flow` and the blocked cards (blocked checklist tasks), the board's coach queue items with an **Open in Improve** button, and the board's collaboration threads; a denied or refused read stays honest and the board stays usable. Changing a lane limit remains on `lists.update`; live tenant boards, metrics and coach queues are unverified (local API 502). |
| Project workspace | Implemented 2026-12-25: `/projects/:project_id` adds the baseline, register, project-seat and project-RACI reads beside the project and WBS reads, and a project-wall panel groups the delivery timeline (WBS rows, deliverables and baselines), the scenario and evidence rollup from one `cards.spec_get` per WBS card, the done-without-proof state, the closure state and the project-scoped organisation; the local API's 502 leaves the live tenant unverified. |
| Work-package room and intake | The seeded O1 work-package stations open their package's gallery: the screen shows the user story, acceptance scenarios, INVEST readiness, per-scenario evidence and live record links from the existing reads, and a station without a resolvable package degrades to the projects catalogue. Intake-to-review writes (artifacts, delegation and closure) remain with the card and board screens. | Verify live tenant work-package specs and record links; the local API returns 502. |
| HR staffing | The mock walks an HR request through research, candidate review and acquisition, then adds a staffed position in the building. Bevy has organisation, role, position, job and agent screens; no staffing-case lifecycle is linked to a new in-world desk. [The staffing contract decision record](../../../design/GEMBA-WALK-STAFFING-CONTRACT.md) states the measured partial state over the existing position, job, binding, member, invite and research actions, the three options with their reads and writes, and the authority boundary (role assumption never grants hiring authority); the owner decision is pending with the honest-gate default — the HR desk stays an honest gate until the owner decides. | Verify the owner decision; the local API returns 502. |
| Coach, Kata and Andon | The Improve screen follows one Andon case from the cord history through the coach inspection and remedy to the linked Kata's Gets, measurement, adoption and release, stops at a missing or foreign link, and browses the Kata ledger by title and status. | Verify live tenant coach, Kata and cord histories; the local API returns 502. |
| Council | The Executive council and Architecture Board stations open the Council view: the Meetings screen shows the current council and the decision records, ladder decisions and minutes reads, and the meeting room adds the scoped Council panel (agenda, seats, positions, decisions, minutes, card and decision links, chair controls only for the recorded chair seat and a granted action) with loading, denied, empty and verbatim refusal states. | Verify live tenant seats, chair grants and published minutes; the local API returns 502. |
| Runtime floors | Bevy's runtime rack chain on `/operations` and `/platform` shows the selected run (`runs.list`, `runs.get`), the service queue (`jobs.list`, `workers.list`), the app and dependency health (`ops.stack`, `ops.dependency_health`), the pod section state verbatim (`ok`, `withheld`, `unavailable`) and the named host reads (`ops.host_status`, `ops.host_logs`, `ops.host_metrics`); the `run` and `queue` station sheets open it and no cluster-only `ops.k8s_*` read is offered. | Verify live tenant host agents, pod sections and physical devices; the local API returns 502. |
| Strategy | The mock has separate Business Model Canvas, Operating Model and Go-to-market tabs. Its strategy sheets also show planning placeholders. The server already serves the strategic artefact contract (`strategy.artefact_*` over the seven categories seeded 2026-12-22, `strategy.set_list/get`, 18 `gtm.*` actions); Bevy's `/strategy/*` screens read only `models.list` and `campaign.list` and the S2 stations link to generic models, process maps and plans. The [Strategy contract record](../../../design/GEMBA-WALK-STRATEGY-CONTRACT.md) lays out the options and holds the owner decision pending; until it is recorded the rooms stay honest gates with no fabricated cells. |
| Approvals and delegation | Bevy has real approval and inbox surfaces, and the work-package gallery now carries the review handoff: its approval gates with every recorded decision and rationale note, the project-scoped seats, and each seat's delegations with holder-only create and revoke controls through `positions.delegate` and `positions.revoke_delegation`; a non-holder sees no write controls and refusals show verbatim. | Verify live tenant approvals and delegation writes and physical devices; the local API returns 502. |

Reference behavior is implemented in [the mock's wall definitions and dispatcher](../../../design/game.js), and its dedicated room markup is in [game.html](../../../design/game.html#workPackages). The owning backend status is described in the [capability inventory](11-backend-feature-inventory.md). That inventory predates later action waves, so verify current grants and screens before concluding that a server action is absent.

## Deliberate differences

- The specification keeps first- and third-person as the camera modes. The mock's separate floor-plan and building-section camera modes, their pan/zoom controls and persistent inspector need no camera port. The Bevy floor map and directory provide the navigation equivalent.
- The mock pairs devices by manually exchanging WebRTC codes and mirrors local state between tabs. The production equivalent is authenticated tenant presence and collaboration.
- The mock generates local work, advances it on a timer, synthesizes colleague replies, simulates probe results and can act as a chosen demo identity. Preserve the instructional demo where useful. Map any live capability to real tenant data, execution and decisions.
- The mock's static route census, source archive and repository assessment are design and distribution material. Link relevant records or notices from the game where appropriate. Preserve the separate accessible Leptos path described in the specification.
