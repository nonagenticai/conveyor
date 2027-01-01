//! The studio pass acceptance scenarios (walk-game): the signed-out Meridian exercise, its
//! pilot board, the mission and contract exercise, the shared seat queue and writes, the
//! session-scoped preferences and selection, and the portfolio tree.
//!
//! These run natively against the public library surface the wasm client also uses; each test
//! carries the `@verify` id its scenario in the unit issue names.

/// @verify=STUDIO.1 — the signed-out demo answers every catalogue read from its bundled sample
/// records and invents no record for a read it does not model.
#[test]
fn guest_demo_serves_a_bundled_record_for_every_catalog_read() {
    use std::collections::BTreeMap;
    use walk_game::destinations::demo::{
        known, read_for_route, read_get, read_output, sample_path,
    };
    use walk_game::destinations::screens::{load, match_path, resolve_path, row_value};

    let catalog = load();
    assert!(!catalog.is_empty());
    for screen in &catalog {
        let path = sample_path(&screen.path);
        assert!(!path.contains(':'), "{} -> {path}", screen.path);
        let (found, params) = match_path(&catalog, &path).expect("a sample path");
        assert_eq!(found.path, screen.path);
        assert!(known(&screen.path, &params), "{path}");
        for read in screen.read_specs() {
            let data = if read.is_action() {
                read_for_route(&read.action, &params).map(|value| value["output"].clone())
            } else {
                read.get
                    .as_deref()
                    .and_then(|get| resolve_path(get, &params))
                    .and_then(|path| read_get(&path))
            }
            .unwrap_or_else(|| panic!("no bundled record for {} in {}", read.action, screen.path));
            let rows = read.table_rows(&data);
            assert!(!rows.is_empty(), "{} {}", screen.path, read.action);
            for column in &read.columns {
                assert!(
                    rows.iter().any(|row| row_value(row, &column.key).is_some()),
                    "{} {} is missing {}",
                    screen.path,
                    read.action,
                    column.key
                );
            }
        }
    }
    // Unknown reads never borrow a tenant or invent a record.
    assert!(read_output("unknown.read").is_none());
    assert!(read_get("/api/me").is_none());
    let empty = BTreeMap::new();
    assert!(read_for_route("unknown.read", &empty).is_none());
}

/// @verify=STUDIO.2 — the Meridian pilot stages every Gherkin case to a released quality gate,
/// and the launch delay moves the schedule while a quality reset keeps the delay.
#[test]
fn pilot_lands_the_full_suite_and_keeps_the_schedule_change() {
    use walk_game::model::pilot::{CASES, Pilot, Stamp, TASKS};

    let mut pilot = Pilot::default();
    pilot.run(false);
    for step in 0..3 {
        assert_eq!(pilot.reading(), Some(step));
        assert_eq!(pilot.passed(), 0);
        pilot.advance();
    }
    for case in 0..CASES.len() {
        assert_eq!(pilot.landing(), Some(case));
        assert_eq!(pilot.passed(), case + 1);
        assert_eq!(pilot.stamp(case), Stamp::Verified);
        pilot.advance();
    }
    assert!(pilot.simulated() && !pilot.running() && pilot.verified());
    assert_eq!(pilot.gate(), "QUALITY GATE   RELEASED   /   4 OF 4 PASSED");

    let before = walk_game::model::pilot::schedule(false);
    let after = walk_game::model::pilot::schedule(true);
    assert_eq!(before[TASKS.len() - 1].end, 10);
    assert_eq!(after[TASKS.len() - 1].end, 12);
    for (i, task) in TASKS.iter().enumerate() {
        for &j in task.after {
            assert!(after[j].end <= after[i].start);
        }
    }

    pilot.delay = true;
    pilot.reset();
    assert!(!pilot.verified());
    assert!(pilot.status().contains("PILOT W11"));
    assert!(pilot.gate().contains("HELD"));
}

/// @verify=STUDIO.3 — the mission chain plays its objectives in order to the completion banner,
/// pauses on dismiss and resumes at the same objective, and replays from the start.
#[test]
fn mission_chain_plays_in_order_pauses_and_replays() {
    use bevy_math::Vec2;
    use walk_game::model::mission::{Card, Facts, HOME, Mission, STREET, board_stand};

    let spawn = Vec2::new(100., 100.);
    let desk = Vec2::new(20., 20.);
    let facts = |floor: u32, position: Vec2| Facts {
        floor,
        position,
        ..Default::default()
    };

    let mut mission = Mission::default();
    mission.observe(&facts(HOME, spawn), 0.1);
    assert_eq!(mission.card().code(), "reach");
    mission.observe(&facts(HOME, board_stand()), 0.1);
    assert_eq!(mission.card().code(), "open");

    let mut open = facts(HOME, board_stand());
    open.contract_open = true;
    mission.observe(&open, 0.1);
    assert_eq!(mission.card().code(), "clear");
    open.cleared = true;
    mission.observe(&open, 0.1);
    assert_eq!(mission.card().code(), "visit");

    let mut visit = facts(HOME, desk);
    visit.desk = Some(desk);
    mission.observe(&visit, 0.1);
    assert_eq!(mission.card().code(), "street");
    mission.observe(&facts(STREET, Vec2::ZERO), 0.1);
    assert_eq!(mission.card(), Card::Banner);
    mission.observe(&facts(STREET, Vec2::ZERO), 10.0);
    assert_eq!(mission.card(), Card::Replay);
    mission.resume();
    assert_eq!(mission.card().code(), "reach");

    // Dismissing pauses progress; resuming keeps the objective that was reached.
    let mut paused = Mission::default();
    paused.observe(&facts(HOME, spawn), 0.1);
    paused.observe(&facts(HOME, board_stand()), 0.1);
    assert_eq!(paused.card().code(), "open");
    paused.dismiss();
    let mut cleared = facts(HOME, board_stand());
    cleared.contract_open = true;
    cleared.cleared = true;
    paused.observe(&cleared, 0.1);
    assert_eq!(paused.card(), Card::Resume);
    paused.resume();
    assert_eq!(paused.card().code(), "open");
}

/// @verify=STUDIO.4 — the work queue separates a position assignment from the running job and
/// refuses a nudge whose receipt does not match the run, the message and its length.
#[test]
fn work_queue_separates_assignment_from_the_running_job() {
    use serde_json::{Value, json};
    use walk_game::model::seat_queue::{Filter, instruction, read, receipt};
    const POSITION: &str = "10000000-0000-4000-8000-000000000001";
    const RUN: &str = "20000000-0000-4000-8000-000000000002";
    const USER: &str = "30000000-0000-4000-8000-000000000003";
    fn row() -> Value {
        json!({"root_position_id":POSITION,"position_id":POSITION,"depth":0,
            "card_id":"30000000-0000-4000-8000-000000000004","card_name":"Delivery brief",
            "board_id":POSITION,"list_kind":"waiting","assignee_id":USER,"leased":false,
            "run_id":RUN,"run_status":"running"})
    }

    let card = read(POSITION, json!([row()])).unwrap().pop().unwrap();
    assert_eq!(card.steerable(), Some(RUN));
    assert!(Filter::Running.matches(&card, USER));
    assert!(Filter::Waiting.matches(&card, USER));
    assert!(Filter::AssignedToMe.matches(&card, USER));
    assert!(!Filter::AssignedToMe.matches(&card, POSITION));

    for (field, value) in [
        ("root_position_id", json!(RUN)),
        ("position_id", json!(RUN)),
        ("run_id", json!("../../")),
        ("board_id", json!("not a board")),
        ("depth", json!(1)),
    ] {
        let mut other = row();
        other[field] = value;
        assert!(read(POSITION, json!([row(), other])).is_err(), "{field}");
    }

    assert_eq!(instruction("  Please review.  ").unwrap(), "Please review.");
    assert!(instruction("   ").is_err());
    assert!(instruction(&"é".repeat(2000)).is_ok());
    assert!(instruction(&"é".repeat(2001)).is_err());
    let reply = json!({"id":USER,"message":"Review","run_id":RUN,"status":"pending"});
    assert!(receipt(&reply, RUN, "Review").unwrap().contains("pending"));
    assert!(receipt(&reply, POSITION, "Review").is_err());
    assert!(receipt(&reply, RUN, "Retry").is_err());
}

/// @verify=STUDIO.5 — an identical write repeated while still in flight is sent once and both
/// callers see its answer; a different or a later write is sent on its own.
#[test]
fn an_identical_write_in_flight_is_sent_once() {
    use futures_util::future::FutureExt;
    use std::cell::Cell;
    use std::future::poll_fn;
    use std::rc::Rc;
    use std::task::Poll;
    use walk_game::model::single_flight::{LatestWrite, Run};

    #[derive(Clone, Default)]
    struct Server {
        received: Rc<Cell<u32>>,
        answer: Rc<Cell<Option<u32>>>,
    }

    impl Server {
        fn write(&self) -> impl std::future::Future<Output = u32> + 'static + use<> {
            let server = self.clone();
            let mut sent = false;
            poll_fn(move |_| {
                if !sent {
                    sent = true;
                    server.received.set(server.received.get() + 1);
                }
                server.answer.get().map_or(Poll::Pending, Poll::Ready)
            })
        }
    }

    fn poll(run: &mut Run<u32>) -> Option<u32> {
        run.now_or_never()
    }

    let (server, mut writes) = (Server::default(), LatestWrite::default());
    let mut first = writes.join("post", server.write());
    assert_eq!(poll(&mut first), None);
    let mut second = writes.join("post", server.write());
    assert_eq!(poll(&mut second), None);
    assert_eq!(
        server.received.get(),
        1,
        "the repeated write was sent twice"
    );

    server.answer.set(Some(7));
    assert_eq!(poll(&mut first), Some(7));
    assert!(writes.running(&"post").is_none());
    assert_eq!(poll(&mut second), Some(7));
    assert_eq!(server.received.get(), 1);

    // Once answered, an identical later request is a new write.
    server.answer.set(None);
    let mut later = writes.join("post", server.write());
    assert_eq!(poll(&mut later), None);
    assert_eq!(server.received.get(), 2);

    // In on, off, on, the last request must reach the server.
    let (server, mut writes) = (Server::default(), LatestWrite::default());
    let mut on = writes.join("on", server.write());
    let mut off = writes.join("off", server.write());
    let mut on_again = writes.join("on", server.write());
    for run in [&mut on, &mut off, &mut on_again] {
        assert_eq!(poll(run), None);
    }
    assert_eq!(server.received.get(), 3);
}

/// @verify=STUDIO.6 — the saved role and room return only to the session that saved them, the
/// floor and camera mode survive, and a deep link wins over the saved place.
#[test]
fn saved_prefs_return_only_to_their_owner() {
    use walk_game::model::prefs::{Handover, Prefs, handover};

    let saved = Prefs {
        owner: "t1/alice".into(),
        role: Some("Analyst".into()),
        floor: Some(3),
        room: Some("T1-R02".into()),
        first_person: true,
    };
    assert_eq!(saved.clone().for_owner(Some("t1/alice")), saved);
    // An unsettled session (None) decides nothing, exactly as handover() does.
    assert_eq!(saved.clone().for_owner(None), saved);
    for now in [Some("t2/alice"), Some("t1/bob"), Some("")] {
        let kept = saved.clone().for_owner(now);
        assert_eq!((kept.role, kept.room), (None, None));
        assert_eq!((kept.floor, kept.first_person), (Some(3), true));
    }
    assert_eq!(handover("t1/alice", None), Handover::Keep);
    assert_eq!(handover("t1/alice", Some("t1/alice")), Handover::Keep);
    assert_eq!(handover("t1/alice", Some("t2/alice")), Handover::Clear);
    assert_eq!(saved.restore_target(true), None);
    assert_eq!(
        saved.restore_target(false),
        Some((3, Some("T1-R02".into())))
    );
}

/// @verify=STUDIO.7 — a deep-linked tenant station survives only until its population settles
/// or its session ends; it never carries over into the next session.
#[test]
fn a_selected_station_never_outlives_its_session() {
    use walk_game::model::population::{dynamic_kind, keep_selection};

    assert!(dynamic_kind("project:p-1").is_some());
    assert!(keep_selection(&[], "project:p-1", false, false));
    assert!(!keep_selection(&[], "project:p-1", true, false));
    assert!(!keep_selection(&[], "not-a-room", false, false));
    assert!(!keep_selection(&[], "project:p-1", false, true));
    assert!(!keep_selection(&[], "position:u-1", true, true));
}

/// @verify=STUDIO.8 — the portfolio tree keeps explicit-null standalone membership, repeated
/// names, overlapping pages and a single encoded cursor per query.
#[test]
fn portfolio_tree_keeps_membership_standalone_and_paging() {
    use serde_json::json;
    use walk_game::model::portfolio_tree::{Membership, Pages, PortfolioTree, projects_path};

    let tree = PortfolioTree::from_reads(
        None,
        None,
        Some(&json!({"items":[
            {"id":"a","key":"A","programme_id":"hidden","owner_user_id":"owner"},
            {"id":"b","key":"B","programme_id":null,"parent_project_id":"a"},
            {"id":"c","key":"C"},
            {"id":"d","key":"D","programme_id":"../unsafe"},
            {"id":"e","key":"E","programme_id":false}
        ]})),
    );
    let a = tree.project("a").unwrap();
    assert_eq!(a.owner_user_id.as_deref(), Some("owner"));
    assert_eq!(a.programme, Membership::Programme("hidden".into()));
    assert!(tree.membership(a).contains("details unavailable"));
    let b = tree.project("b").unwrap();
    assert_eq!(b.parent_project_id.as_deref(), Some("a"));
    assert_eq!(tree.membership(b), "Standalone");
    for id in ["c", "d", "e"] {
        assert_eq!(tree.project(id).unwrap().programme, Membership::Unknown);
    }

    let tree = PortfolioTree::from_reads(
        Some(&json!([{"id":"f2","name":"Beta"},{"id":"f1","name":"Alpha"}])),
        Some(&json!([
            {"id":"g1","name":"Launch","portfolio_id":"f1"},
            {"id":"g2","name":"Launch","portfolio_id":"f2"},
            {"id":"g3","name":"Growth","portfolio_id":"f1"}
        ])),
        Some(&json!([
            {"id":"p2","key":"A","name":"Release","portfolio_id":"f2","programme_id":"g2"},
            {"id":"p3","key":"B","name":"Release","portfolio_id":"f1","programme_id":null},
            {"id":"p1","key":"C","name":"Release","portfolio_id":"f1","programme_id":"g1"},
            {"id":"missing"}
        ])),
    );
    assert_eq!(tree.programmes[0].name, "Growth");
    assert_eq!(
        tree.projects
            .iter()
            .map(|p| p.id.as_str())
            .collect::<Vec<_>>(),
        ["p1", "p3", "p2"]
    );
    assert_eq!(tree.portfolio_name(tree.programme("g2").unwrap()), "Beta");
    assert_eq!(
        tree.membership(tree.project("p1").unwrap()),
        "Programme · Launch"
    );

    let mut pages = Pages::default();
    for page in 0..3 {
        let items: Vec<_> = (0..200)
            .map(|row| json!({"id":format!("p{}", page*199+row),"name":format!("Page {page}")}))
            .collect();
        let next = (page < 2).then(|| format!("cursor{page}"));
        assert_eq!(
            pages
                .append(json!({"items":items, "next_cursor":next}))
                .unwrap(),
            next
        );
    }
    let data = pages.finish();
    let tree = PortfolioTree::from_reads(None, None, Some(&data));
    assert_eq!(tree.projects.len(), 598);
    assert_eq!(tree.project("p199").unwrap().name, "Page 1");
    assert_eq!(tree.project("p597").unwrap().name, "Page 2");

    assert_eq!(
        projects_path(Some("a+b/=&limit=9#")),
        "/api/projects?limit=200&cursor=a%2Bb%2F%3D%26limit%3D9%23"
    );
    let mut pages = Pages::default();
    assert!(
        pages
            .append(json!({"items":[{"id":"p"}],"next_cursor":"x"}))
            .is_ok()
    );
    assert!(
        pages
            .append(json!({"items":[{"id":"q"}],"next_cursor":"x"}))
            .is_err()
    );
    assert!(pages.append(json!({"items":[],"next_cursor":"y"})).is_err());
    for malformed in [
        json!(false),
        json!("oops"),
        json!({}),
        json!({"items":[],"next_cursor":42}),
    ] {
        assert!(Pages::default().append(malformed).is_err());
    }
}

/// @verify=STUDIO.9 — rain and night dim the sun and cool the glazing, the wet street lifts the
/// night fill, and reversing a light fade retraces the same exposure.
#[test]
fn weather_and_night_change_the_light_reversibly() {
    use walk_game::model::sky::SkyFade;
    use walk_game::model::sky::weather::{daylight, inscatter};

    let clear = daylight(0., 0.);
    let rain = daylight(0., 1.);
    assert_eq!(clear.sun_lux, 32_000.);
    assert_eq!(clear.reflections, 1.);
    assert!(clear.window[0] > clear.window[2]);
    assert!(rain.window[0] < rain.window[2]);
    assert!(rain.sun_lux < clear.sun_lux / 5.);
    assert!(rain.reflections < clear.reflections);

    let dry = daylight(1., 0.);
    let wet = daylight(1., 1.);
    assert_eq!(dry.sun_lux, wet.sun_lux);
    assert!(wet.window[2] > dry.window[2]);
    assert!(wet.reflections < dry.reflections);

    for lux in [1_500., 5_770., 32_000.] {
        let color = inscatter([0.5, 0.25, 0.1], lux);
        let seen = color[0] * lux / (1.2 * 9.7_f32.exp2());
        assert!((seen - 0.5).abs() < 0.0001);
    }

    let mut sky = SkyFade::default();
    sky.toggle();
    sky.advance(0.6);
    let before = daylight(sky.blend(), sky.blend());
    sky.advance(0.6);
    sky.toggle();
    sky.advance(0.6);
    assert_eq!(daylight(sky.blend(), sky.blend()), before);
    sky.advance(1.);
    assert_eq!(daylight(sky.blend(), sky.blend()), daylight(0., 0.));
}
