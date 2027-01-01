//! @verify=W8.1 — the execution and settings floors' ordered action surfaces parse from the
//! catalog in parity order.
//!
//! Wave 8 of the GEMBA-WALK rollout. `data/screens.json` is the only place a destination's
//! action surface is declared, so a wrong order, a lost label, a missing read index or a
//! precondition the server does not enforce is caught here, natively, before any browser runs.
//! Parity: `apps/walk/src/destinations/{execution,meetings,runs,approvals,settings}.js`.
//!
//! The contracts were measured at `origin/main`: `tenants.update_settings` and
//! `members.set_role` require `If-Match` (`ctx.version`), so only those two declare
//! `if_match_key: "version"`; every other wave-8 action is state-guarded and takes none
//! (`runs.cancel` in particular never reads `ctx.version`). `presence.list` is a read of
//! `/execution` (`{long_running_after_s, items}`), so it joins the reads, not the actions.
//!
//! No wave-8 action is destructive: every handler declares `effect = "write"` (or `read` for
//! the probes) with `confirm = "none"`, and the manifest's `effect` decides the confirmation
//! (GEMBA-WALK-ECS "the server's gate is the only gate"); the walk ORs a catalog `destructive`
//! with `effect == "destructive"`, so a `true` here would demand an approval id the server
//! ignores and the API parses as a uuid. Earlier waves' pre-existing `write` entries are not
//! this unit's.

use walk_game::destinations::screens;

/// The screen a catalog path names, or a panic naming the missing path.
fn screen<'a>(catalog: &'a [screens::ScreenSpec], path: &str) -> &'a screens::ScreenSpec {
    catalog
        .iter()
        .find(|screen| screen.path == path)
        .unwrap_or_else(|| panic!("the catalog has a {path} screen"))
}

/// The ordered action names a screen draws.
fn action_order(screen: &screens::ScreenSpec) -> Vec<&str> {
    screen
        .actions
        .iter()
        .map(|action| action.action.as_str())
        .collect()
}

/// The ordered action names a read's row action cell draws.
fn row_action_order(read: &screens::ReadSpec) -> Vec<&str> {
    read.row_actions
        .iter()
        .map(|action| action.action.as_str())
        .collect()
}

/// Every screen action opens with the expected input and label.
fn assert_screen_actions(
    screen: &screens::ScreenSpec,
    path: &str,
    expected: &[(&str, &str)],
    expected_input: &serde_json::Value,
) {
    let names: Vec<&str> = expected.iter().map(|(action, _)| *action).collect();
    let labels: Vec<&str> = expected.iter().map(|(_, label)| *label).collect();
    assert_eq!(
        action_order(screen),
        names,
        "{path}: the parity client's order"
    );
    let actual_labels: Vec<&str> = screen.actions.iter().map(|action| action.label()).collect();
    assert_eq!(actual_labels, labels, "{path}: the parity labels");
    for action in &screen.actions {
        assert_eq!(
            &action.input, expected_input,
            "{path}: {} carries the expected input",
            action.action
        );
    }
}

/// The wave's routes: the 13 destinations the inventory scoped.
const WAVE8_ROUTES: [&str; 13] = [
    "/execution",
    "/meetings",
    "/meetings/:id",
    "/runs",
    "/programme",
    "/validation",
    "/approvals",
    "/platform",
    "/search",
    "/settings/admin",
    "/settings/members",
    "/settings/roles",
    "/settings/services",
];

#[test]
fn the_wave8_execution_surface_parses_in_parity_order() {
    let catalog = screens::load();
    let execution = screen(&catalog, "/execution");

    assert_eq!(
        action_order(execution),
        ["runs.cancel", "runs.nudge"],
        "/execution: the parity order"
    );
    let labels: Vec<&str> = execution
        .actions
        .iter()
        .map(|action| action.label())
        .collect();
    assert_eq!(labels, ["Stop run", "Nudge run"]);
    assert_eq!(
        execution.actions[0].input,
        serde_json::json!({"id": "@0:/items/0/id"}),
        "runs.cancel takes the selected run's id"
    );
    assert_eq!(
        execution.actions[1].input,
        serde_json::json!({"run_id": "@0:/items/0/id"}),
        "runs.nudge takes the selected run's id"
    );
    assert!(
        !execution.actions[0].destructive,
        "runs.cancel is effect=write with confirm=none: the manifest effect decides the gate"
    );
    assert!(!execution.actions[1].destructive, "runs.nudge is not");
    assert!(
        execution
            .actions
            .iter()
            .all(|action| action.if_match_key.is_none()),
        "no execution action takes a precondition"
    );

    let reads = execution.read_specs();
    assert_eq!(reads.len(), 4, "/execution: four reads");
    assert_eq!(reads[0].action, "runs.list");
    assert_eq!(reads[1].action, "runs.get");
    assert_eq!(reads[2].action, "tool_calls.list");
    assert_eq!(
        reads[3].action, "presence.list",
        "/execution: presence.list is read index 3"
    );
    assert_eq!(reads[3].title, "Presence");
    assert!(
        reads[3]
            .input
            .as_object()
            .is_some_and(|object| object.is_empty())
    );
    let columns: Vec<(&str, &str)> = reads[3]
        .columns
        .iter()
        .map(|column| (column.label.as_str(), column.key.as_str()))
        .collect();
    assert_eq!(
        columns,
        [
            ("Agent", "agent"),
            ("Run", "run_id"),
            ("Card", "card_id"),
            ("Executor", "executor_kind"),
            ("Status", "status"),
            ("Working", "working"),
            ("Started", "started_at"),
            ("Lease until", "lease_until"),
        ]
    );
    assert!(
        reads.iter().all(|read| read.row_actions.is_empty()),
        "/execution: the controls are screen actions, not row actions"
    );
    assert!(execution.write.is_none(), "/execution: no write form");
}

#[test]
fn the_wave8_meeting_surfaces_parse_in_parity_order() {
    let catalog = screens::load();

    let list = screen(&catalog, "/meetings");
    assert!(list.actions.is_empty(), "/meetings: no actions");
    assert!(
        list.read_specs()
            .iter()
            .all(|read| read.row_actions.is_empty()),
        "/meetings: no row actions"
    );

    let detail = screen(&catalog, "/meetings/:id");
    assert_eq!(
        action_order(detail),
        ["meetings.open", "meetings.close", "meetings.position"],
        "/meetings/:id: the parity order"
    );
    let labels: Vec<&str> = detail.actions.iter().map(|action| action.label()).collect();
    assert_eq!(labels, ["Open meeting", "Close meeting", "Record position"]);
    for action in &detail.actions {
        assert_eq!(
            action.input,
            serde_json::json!({"meeting_id": "$id"}),
            "{}: the path parameter fills the meeting id",
            action.action
        );
    }
    assert!(
        detail.actions.iter().all(|action| !action.destructive),
        "meetings.open/close/position are effect=write: none is destructive"
    );
    assert!(
        detail
            .actions
            .iter()
            .all(|action| action.if_match_key.is_none()),
        "no meetings action takes a precondition"
    );
    assert_eq!(
        detail.write.as_ref().map(|write| write.action.as_str()),
        Some("meetings.open"),
        "/meetings/:id: the existing write stays"
    );
    let reads = detail.read_specs();
    assert_eq!(reads.len(), 1);
    assert_eq!(reads[0].action, "meetings.get");
    assert!(reads[0].row_actions.is_empty());
}

#[test]
fn the_wave8_run_surfaces_parse_in_parity_order() {
    let catalog = screens::load();

    let queue = screen(&catalog, "/runs");
    assert!(queue.actions.is_empty(), "/runs: no screen actions");
    let reads = queue.read_specs();
    assert_eq!(reads.len(), 1);
    assert_eq!(reads[0].action, "runs.list");
    assert_eq!(
        row_action_order(&reads[0]),
        ["runs.cancel"],
        "/runs: the queue row offers Cancel run"
    );
    let cancel = &reads[0].row_actions[0];
    assert_eq!(cancel.label, "Cancel run");
    assert_eq!(cancel.field, "id");
    assert_eq!(cancel.key, "id", "runs.cancel's input key is id");
    assert_eq!(cancel.if_match_key, None, "runs.cancel takes no If-Match");
    assert!(
        cancel
            .input
            .as_object()
            .is_some_and(|object| object.is_empty())
    );
    assert!(
        !cancel.destructive,
        "runs.cancel is effect=write with confirm=none: no approval gate"
    );
    assert_eq!(reads[0].row_route.as_deref(), Some("/runs/:run_id"));

    let detail = screen(&catalog, "/runs/:run_id");
    assert!(
        detail.actions.is_empty(),
        "/runs/:run_id: no screen actions"
    );
    assert_eq!(
        detail.write.as_ref().map(|write| write.action.as_str()),
        Some("runs.cancel"),
        "/runs/:run_id: the existing write stays"
    );
    let reads = detail.read_specs();
    assert_eq!(reads.len(), 1);
    assert_eq!(reads[0].action, "runs.get");
    assert!(reads[0].row_actions.is_empty());
}

#[test]
fn the_wave8_approval_surfaces_parse_in_parity_order() {
    let catalog = screens::load();
    let approvals = screen(&catalog, "/approvals");

    assert_screen_actions(
        approvals,
        "/approvals",
        &[("approvals.request", "Request an approval")],
        &serde_json::json!({}),
    );
    assert!(!approvals.actions[0].destructive);
    assert_eq!(approvals.actions[0].if_match_key, None);

    let reads = approvals.read_specs();
    assert_eq!(reads.len(), 2);
    assert_eq!(reads[0].action, "approvals.list");
    assert_eq!(reads[1].action, "approval_policies.list");

    // Anchor #4725: a person decides on the gate's own question, so the row shows it.
    let columns: Vec<(&str, &str)> = reads[0]
        .columns
        .iter()
        .map(|column| (column.label.as_str(), column.key.as_str()))
        .collect();
    assert!(
        columns.contains(&("Question", "description")),
        "/approvals: the approvals read shows the question"
    );

    // A change gate whose question did not arrive is not offered; every other row is.
    let gate = |gate: &str, question: serde_json::Value| serde_json::json!({"gate": gate, "description": question});
    let asked = serde_json::json!("Approve the scope move.");
    for (row, offered) in [
        (gate("change", asked), true),
        (gate("change", serde_json::json!(" ")), false),
        (gate("change", serde_json::Value::Null), false),
        (gate("charter", serde_json::Value::Null), true),
    ] {
        assert_eq!(
            screens::row_offers("approvals.decide", &row),
            offered,
            "{row}"
        );
    }
    assert!(screens::row_offers(
        "runs.start",
        &gate("change", serde_json::Value::Null)
    ));

    // The Question column of a gate that is not offered says why, in the words of every screen.
    let missing = "The question of this gate is missing, so it cannot be decided here.";
    let next = format!("{missing} Request a new gate for the same change with a description.");
    let row = |status: &str, run_id: serde_json::Value| serde_json::json!({"gate": "change", "description": " ", "status": status, "run_id": run_id});
    for (row, shown) in [
        (row("pending", serde_json::Value::Null), next.as_str()),
        // A new gate does not resume a waiting run, and a decided gate needs none.
        (row("pending", serde_json::json!("run-1")), missing),
        (row("approved", serde_json::Value::Null), missing),
        (gate("charter", serde_json::Value::Null), "—"),
    ] {
        assert_eq!(screens::cell(&row, "description"), shown, "{row}");
    }

    // Approve and Reject are the same action with a fixed decision, keyed by the row's id.
    assert_eq!(
        row_action_order(&reads[0]),
        ["approvals.decide", "approvals.decide"]
    );
    let labels: Vec<&str> = reads[0]
        .row_actions
        .iter()
        .map(|action| action.label.as_str())
        .collect();
    assert_eq!(labels, ["Approve", "Reject"]);
    for (action, decision) in reads[0].row_actions.iter().zip(["approve", "reject"]) {
        assert_eq!(action.field, "id");
        assert_eq!(action.key, "approval_id");
        assert_eq!(
            action.if_match_key, None,
            "approvals.decide takes no If-Match"
        );
        assert_eq!(
            action.input,
            serde_json::json!({"decision": decision}),
            "the row action fixes the decision"
        );
        assert!(
            !action.destructive,
            "approvals.decide is effect=write with confirm=none: no approval gate"
        );
    }

    // The sole-holder waiver is a row action on the policy rows.
    assert_eq!(row_action_order(&reads[1]), ["approval_policies.set"]);
    let waiver = &reads[1].row_actions[0];
    assert_eq!(waiver.label, "Record the sole-holder waiver");
    assert_eq!(waiver.field, "action");
    assert_eq!(waiver.key, "action");
    assert_eq!(waiver.if_match_key, None);
    assert_eq!(
        waiver.input,
        serde_json::json!({"approval": "required", "self_approval": "allowed"})
    );
    assert!(
        !waiver.destructive,
        "approval_policies.set declares effect=write; the handler gates only a waiver/auto input"
    );

    assert_eq!(
        approvals.write.as_ref().map(|write| write.action.as_str()),
        Some("approvals.decide"),
        "/approvals: the existing write stays"
    );
}

#[test]
fn the_wave8_settings_surfaces_parse_in_parity_order() {
    let catalog = screens::load();

    let admin = screen(&catalog, "/settings/admin");
    assert_eq!(
        action_order(admin),
        [
            "tenants.update_settings",
            "audit.list",
            "licences.get",
            "billing.summary",
            "billing.rollup",
        ],
        "/settings/admin: the parity order"
    );
    let labels: Vec<&str> = admin.actions.iter().map(|action| action.label()).collect();
    assert_eq!(
        labels,
        [
            "Update settings",
            "Audit log",
            "Licence",
            "Billing summary",
            "Billing rollup",
        ]
    );
    assert_eq!(
        admin.actions[0].input,
        serde_json::json!({"settings": "@0:/settings"}),
        "tenants.update_settings prefills the tenant's settings document"
    );
    for action in &admin.actions[1..] {
        assert!(
            action
                .input
                .as_object()
                .is_some_and(|object| object.is_empty()),
            "{} opens with no prefill",
            action.action
        );
    }
    assert_eq!(
        admin.actions[0].if_match_key.as_deref(),
        Some("version"),
        "tenants.update_settings compares If-Match to the tenant row's version"
    );
    assert!(
        !admin.actions[0].destructive,
        "tenants.update_settings declares effect=write: the manifest effect decides the gate"
    );
    for action in &admin.actions[1..] {
        assert!(!action.destructive, "{} is a read", action.action);
        assert_eq!(action.if_match_key, None);
    }
    assert!(
        admin
            .read_specs()
            .iter()
            .all(|read| read.row_actions.is_empty())
    );
    assert_eq!(
        admin.write.as_ref().map(|write| write.action.as_str()),
        Some("tenants.update_settings")
    );

    let members = screen(&catalog, "/settings/members");
    assert_screen_actions(
        members,
        "/settings/members",
        &[
            ("invites.create", "Invite a member"),
            ("invites.list", "Invitations"),
            ("invites.revoke", "Revoke an invitation"),
        ],
        &serde_json::json!({}),
    );
    assert!(!members.actions[0].destructive);
    assert!(!members.actions[1].destructive, "invites.list is a read");
    assert!(
        !members.actions[2].destructive,
        "invites.revoke declares effect=write, not destructive"
    );
    let reads = members.read_specs();
    assert_eq!(reads.len(), 1);
    assert_eq!(reads[0].action, "members.list");
    assert_eq!(
        row_action_order(&reads[0]),
        ["members.set_role", "members.remove"]
    );
    let set_role = &reads[0].row_actions[0];
    assert_eq!(set_role.label, "Change role");
    assert_eq!(set_role.field, "user_id");
    assert_eq!(set_role.key, "user_id");
    assert_eq!(
        set_role.if_match_key.as_deref(),
        Some("version"),
        "members.set_role compares If-Match to the membership version"
    );
    assert_eq!(
        set_role.prefill_from_row,
        vec![("role".to_string(), "role".to_string())]
    );
    assert!(
        set_role
            .input
            .as_object()
            .is_some_and(|object| object.is_empty())
    );
    assert!(
        !set_role.destructive,
        "members.set_role declares effect=write, not destructive"
    );
    let remove = &reads[0].row_actions[1];
    assert_eq!(remove.label, "Remove");
    assert_eq!(remove.field, "user_id");
    assert_eq!(remove.key, "user_id");
    assert_eq!(
        remove.if_match_key, None,
        "members.remove takes no If-Match"
    );
    assert!(
        remove
            .input
            .as_object()
            .is_some_and(|object| object.is_empty())
    );
    assert!(
        !remove.destructive,
        "members.remove declares effect=write, not destructive"
    );
    assert_eq!(
        members.write.as_ref().map(|write| write.action.as_str()),
        Some("members.set_role")
    );

    let roles = screen(&catalog, "/settings/roles");
    assert_screen_actions(
        roles,
        "/settings/roles",
        &[
            ("roles.policy_set", "Set the policy"),
            ("roles.policy_reset", "Reset the policy"),
        ],
        &serde_json::json!({}),
    );
    assert!(
        roles.actions.iter().all(|action| !action.destructive),
        "roles.policy_set/reset declare effect=write, not destructive"
    );
    assert!(
        roles
            .actions
            .iter()
            .all(|action| action.if_match_key.is_none())
    );
    assert!(
        roles
            .read_specs()
            .iter()
            .all(|read| read.row_actions.is_empty())
    );
    assert_eq!(
        roles.write.as_ref().map(|write| write.action.as_str()),
        Some("roles.policy_set")
    );

    let services = screen(&catalog, "/settings/services");
    assert_screen_actions(
        services,
        "/settings/services",
        &[
            ("service_endpoint.set", "Register an endpoint"),
            ("service_endpoint.delete", "Remove the endpoint"),
            ("service_endpoint.test", "Test"),
        ],
        &serde_json::json!({}),
    );
    assert!(
        services.actions.iter().all(|action| !action.destructive),
        "service_endpoint.set/delete/test are effect=write/read, not destructive"
    );
    assert!(
        services
            .actions
            .iter()
            .all(|action| action.if_match_key.is_none())
    );
    let reads = services.read_specs();
    assert_eq!(reads.len(), 1);
    assert_eq!(reads[0].action, "service_endpoint.list");
    assert!(
        reads[0].row_actions.is_empty(),
        "service_endpoint.list returns {{services: [...]}}; screens::rows does not unwrap it, \
         so a row action keyed off the wrapper row would be dead — the probe is the screen action"
    );
    assert_eq!(
        services.write.as_ref().map(|write| write.action.as_str()),
        Some("service_endpoint.set")
    );
}

#[test]
fn the_wave8_actionless_routes_declare_no_actions() {
    let catalog = screens::load();
    for path in [
        "/meetings",
        "/programme",
        "/validation",
        "/platform",
        "/search",
    ] {
        let screen = screen(&catalog, path);
        assert!(
            screen.actions.is_empty(),
            "{path}: no parity openAction control is expressed here"
        );
        assert!(
            screen
                .read_specs()
                .iter()
                .all(|read| read.row_actions.is_empty()),
            "{path}: no row actions"
        );
    }
}

#[test]
fn only_the_two_versioned_actions_declare_an_if_match_key() {
    let catalog = screens::load();
    let mut declared: Vec<(String, String)> = Vec::new();
    for path in WAVE8_ROUTES {
        let screen = screen(&catalog, path);
        for action in &screen.actions {
            if let Some(key) = &action.if_match_key {
                declared.push((format!("{path} {}", action.action), key.clone()));
            }
        }
        for read in screen.read_specs() {
            for action in &read.row_actions {
                if let Some(key) = &action.if_match_key {
                    declared.push((format!("{path} {}", action.action), key.clone()));
                }
            }
        }
    }
    assert_eq!(
        declared,
        vec![
            (
                "/settings/admin tenants.update_settings".to_string(),
                "version".to_string()
            ),
            (
                "/settings/members members.set_role".to_string(),
                "version".to_string()
            ),
        ],
        "only the handlers that compare If-Match to ctx.version declare the key"
    );
}

/// No wave-8 action is declared destructive: the manifest's effect is the only gate, and no
/// wave-8 handler declares `effect = "destructive"`.
#[test]
fn no_wave8_action_declares_destructive() {
    let catalog = screens::load();
    let mut flagged: Vec<String> = Vec::new();
    for path in WAVE8_ROUTES {
        let screen = screen(&catalog, path);
        for action in &screen.actions {
            if action.destructive {
                flagged.push(format!("{path} {}", action.action));
            }
        }
        for read in screen.read_specs() {
            for action in &read.row_actions {
                if action.destructive {
                    flagged.push(format!("{path} {}", action.action));
                }
            }
        }
    }
    assert!(
        flagged.is_empty(),
        "no wave-8 entry is destructive (the manifest effect decides the gate): {flagged:?}"
    );
}

/// W8.1's acceptance test: the wave's 13 routes parse their parity actions over the added
/// `presence.list` read. The focused scenarios above run here together so the scenario's
/// `Verify:` target is one node.
#[test]
fn the_execution_and_settings_surfaces_parse_in_parity_order() {
    the_wave8_execution_surface_parses_in_parity_order();
    the_wave8_meeting_surfaces_parse_in_parity_order();
    the_wave8_run_surfaces_parse_in_parity_order();
    the_wave8_approval_surfaces_parse_in_parity_order();
    the_wave8_settings_surfaces_parse_in_parity_order();
    the_wave8_actionless_routes_declare_no_actions();
    only_the_two_versioned_actions_declare_an_if_match_key();
    no_wave8_action_declares_destructive();
}
