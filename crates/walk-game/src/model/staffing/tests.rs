use super::*;
use serde_json::json;

#[test]
fn exact_scope_is_not_inferred_from_title_parent_or_matching_identifier() {
    let reads = Reads {
        positions: Some(json!([
            {"id":"p","title":"Manager","scope_kind":"programme","scope_id":"one","chain":"change","status":"open"},
            {"id":"a","title":"Manager","scope_kind":"project","scope_id":"one","chain":"change","status":"active","holder_user_id":"u","parent_position_id":"p"},
            {"id":"z","title":"Manager","scope_kind":"project","scope_id":"two","status":"closed"},
            {"id":"b","title":"Manager","scope_kind":"project","scope_id":"two","status":"active"},
            {"id":"c","title":"Manager","scope_kind":"project","scope_id":"one","status":"open"}
        ])),
        members: vec![json!({"user_id":"u","display_name":"Harper","email":"hidden@example.net"})],
        ..Default::default()
    };
    let mut staff = Staffing::from_reads(&reads);
    let tree = PortfolioTree::from_reads(
        None,
        Some(&json!([{"id":"one","name":"Red"}])),
        Some(&json!([{"id":"one","name":"Blue"}])),
    );
    staff.resolve_scopes(&tree);
    assert!(staff.positions_available);
    let scoped = staff.for_scope("project", "one");
    assert_eq!(scoped.len(), 2);
    assert_eq!(scoped[0].occupant, "Harper");
    assert!(!scoped[0].vacant);
    assert_eq!(scoped[0].station, "position:a");
    assert_eq!(scoped[0].parent_position_id, "p");
    assert_eq!(scoped[0].scope_name, "Blue");
    assert_eq!(staff.manager(&scoped[0]).unwrap().scope_name, "Red");
    assert!(scoped[1].vacant);
    assert_eq!(staff.for_scope("project", "two").len(), 1);
    assert_eq!(staff.for_scope("programme", "one")[0].occupant, "Vacant");
    assert!(staff.for_scope("programme", "one")[0].station.is_empty());
    assert_eq!(staff.member("u"), Some("Harper"));
    assert!(!format!("{staff:?}").contains("hidden@example.net"));
    assert!(staff.for_scope("portfolio", "one").is_empty());
}

#[test]
fn joint_occupancy_and_capability_counts_keep_the_binding_status() {
    let reads = Reads {
        positions: Some(json!({"items":[
            {"id":"seat","title":"Coach","scope_kind":"capability","scope_id":"c","status":"active",
                "holder_user_id":"u","binding_id":"b","meta":{"station":"op1"}},
            {"id":"s2","title":"Coach","scope_kind":"project","scope_id":"x","status":"active","binding_id":"b"}
        ]})),
        capabilities: vec![
            json!({"id":"c","label":"Delivery","code":"delivery","status":"active","portfolio_id":"pf"}),
            json!({"id":"d","label":"Strategy","status":"draft"}),
        ],
        members: vec![json!({"user_id":"u","display_name":"Alex"})],
        jobs: vec![json!({"id":"j","title":"Design review","key":"reviewer","status":"active"})],
        bindings: vec![
            json!({"id":"b","job_id":"j","capability_agent_id":"a","executor_kind":"internal_agent","status":"draft","capability_id":"c"}),
        ],
        agents: vec![json!({"id":"a","key":"review","status":"active","capability_id":"c"})],
        ..Default::default()
    };
    assert_eq!(reads.binding_ids().len(), 1);
    let staff = Staffing::from_reads(&reads);
    let position = &staff.for_scope("capability", "c")[0];
    assert_eq!(position.occupant, "Alex + AI agent review (draft binding)");
    assert_eq!(position.station, "op1");
    assert_eq!(position.role, "Design review");
    assert_eq!(position.scope_name, "Delivery");
    assert_eq!(staff.jobs[0].positions, 2);
    assert_eq!(staff.capabilities[0].positions, 2);
    assert_eq!(staff.capabilities[0].portfolio_id, "pf");
    assert_eq!(staff.capabilities[1].positions, 0);
}

#[test]
fn future_operations_and_line_positions_preserve_distinct_reporting_information() {
    let reads = Reads {
        positions: Some(json!([
            {"id":"a","title":"Lead","scope_kind":"department","scope_id":"d","chain":"line","status":"active"},
            {"id":"b","title":"Inspector","scope_kind":"operations","scope_id":"shift","chain":"line","status":"active","parent_position_id":"a","binding_id":"b"},
            {"id":"c","title":"Dispatcher","scope_kind":"operations","scope_id":"shift","chain":"line","status":"open","binding_id":"unknown"}
        ])),
        departments: vec![json!({"id":"d","name":"Operations"})],
        bindings: vec![json!({"id":"b","executor_kind":"procedure","status":"active"})],
        ..Default::default()
    };
    let staff = Staffing::from_reads(&reads);
    assert_eq!(
        staff.for_scope("department", "d")[0].scope_name,
        "Operations"
    );
    assert_eq!(staff.departments[0].positions, 1);
    let seats = staff.for_scope("operations", "shift");
    assert_eq!(seats.len(), 2);
    assert_eq!(seats[0].occupant, "Binding unknown");
    assert!(!seats[0].vacant);
    assert_eq!(seats[1].occupant, "Procedure");
    assert_eq!(seats[1].chain, "line");
    assert_eq!(seats[1].parent_position_id, "a");
}

#[test]
fn missing_grants_and_malformed_rows_do_not_invent_vacancies_or_desks() {
    assert!(!Staffing::from_reads(&Reads::default()).positions_available);
    let mut reads = Reads {
        positions: Some(json!([])),
        ..Default::default()
    };
    assert!(Staffing::from_reads(&reads).positions_available);
    reads.positions = Some(json!([
        {"id":"../x","title":"Bad","status":"active"},
        {"id":"a","title":"Analyst","status":"active","holder_user_id":3,"meta":{"station":"../redirect"}},
        {"id":"a","title":"Duplicate","status":"active"},
        {"id":"b","title":"Unknown","status":"active","scope_kind":"project","scope_id":"../bad"}
    ]));
    let staff = Staffing::from_reads(&reads);
    assert_eq!(staff.positions.len(), 2);
    assert!(!staff.status.is_empty());
    assert_eq!(staff.positions[0].station, "position:a");
    assert!(!staff.positions[0].vacant);
    assert!(staff.for_scope("project", "").is_empty());
}

#[test]
fn a_position_has_one_desk_the_authored_room_only_it_names_or_its_own() {
    let seat = |id: &str, station: &str| json!({"id":id,"title":id,"status":"active","meta":{"station":station}});
    let positions = json!([
        seat("alone", "op9"),
        seat("twin-a", "op1"),
        seat("twin-b", "op1"),
        seat("lost", "no-such-room"),
        {"id":"plain","title":"plain","status":"active"},
        {"id":"open","title":"open","status":"open"},
        seat("shared", "op2"),
        {"id":"rival","title":"rival","status":"open","meta":{"station":"op2"}},
    ]);
    let mut staff = Staffing::from_reads(&Reads {
        positions: Some(positions.clone()),
        ..Default::default()
    });
    let building = crate::model::building::Building::load();
    assert!(building.rooms.iter().any(|room| room.id == "op2"));
    for unread in [None, Some(&json!("unreadable"))] {
        let mut staff = staff.clone();
        staff.settle_desks(unread, &building);
        for position in staff.positions.iter().filter(|p| p.status == "active") {
            assert_eq!(position.station, format!("position:{}", position.id));
        }
    }
    staff.settle_desks(Some(&positions), &building);
    let desk = |id: &str| staff.position(id).unwrap().station.as_str();
    assert_eq!(desk("alone"), "op9");
    for id in ["twin-a", "twin-b", "lost", "plain", "shared"] {
        assert_eq!(desk(id), format!("position:{id}"));
    }
    assert_eq!(desk("open"), "");
    assert_eq!(desk("rival"), "");
    let seats = crate::model::inbox::station_map(&positions).unwrap();
    for position in staff.positions.iter().filter(|p| p.status == "active") {
        assert_eq!(seats[&position.station].id, position.id);
    }
    for room in &building.rooms {
        if let Some(seat) = seats.get(&room.id).filter(|seat| seat.status == "active") {
            assert_eq!(desk(&seat.id), room.id);
        }
    }
    let reads = crate::model::population::RecordReads {
        positions: Some(positions),
        ..Default::default()
    };
    let rooms = crate::model::tenant_floor::rooms(
        crate::model::population::reconcile(&reads),
        &Default::default(),
        &staff,
    );
    let mut ids: Vec<_> = rooms.iter().map(|room| room.id.as_str()).collect();
    ids.sort_unstable();
    assert_eq!(
        ids,
        [
            "position:lost",
            "position:plain",
            "position:shared",
            "position:twin-a",
            "position:twin-b"
        ]
    );
}

#[test]
fn dense_roster_is_complete_beyond_the_first_page() {
    let rows: Vec<_> = (0..1000)
        .rev()
        .map(|n| {
            json!({
                "id":format!("s{n}"),"title":"Engineer","scope_kind":"project",
                "scope_id":format!("p{}",n%5),"status":"active"
            })
        })
        .collect();
    let reads = Reads {
        positions: Some(Value::Array(rows)),
        ..Default::default()
    };
    let roster = Staffing::from_reads(&reads);
    assert_eq!(roster.positions.len(), 1000);
    for n in 0..5 {
        let seats = roster.for_scope("project", &format!("p{n}"));
        assert_eq!(seats.len(), 200);
        assert!(seats.windows(2).all(|pair| pair[0].id < pair[1].id));
    }
}
