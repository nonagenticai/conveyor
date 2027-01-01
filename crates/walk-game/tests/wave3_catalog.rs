//! @verify=W3.1 — the organisation screen's ordered action surface and the RACI read's revoke
//! row action parse from the catalog in parity order.
//! @verify=W3.2 — the tools screen's twelve-action surface, its destructive retire, and the
//! tool_bindings read's two versioned row actions (prefill and If-Match) parse from the catalog.
//!
//! Wave 3 of the GEMBA-WALK rollout. `data/screens.json` is the only place a destination's
//! action surface is declared, so a wrong order, a lost if-match key or an invented prefill is
//! caught here, natively, before any browser runs. The sibling cards declare the catalog
//! actions for `/organisation`, `/organisation/raci` and `/tools`; these tests pin exactly what
//! they declare.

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

/// The ordered names of a screen's reads: the action, or the path of a literal GET.
fn read_order(screen: &screens::ScreenSpec) -> Vec<String> {
    screen
        .read_specs()
        .into_iter()
        .map(|read| read.get.unwrap_or(read.action))
        .collect()
}

#[test]
fn the_wave3_organisation_action_surface_and_raci_revoke_parse_in_order() {
    let catalog = screens::load();

    // /organisation: the ordered create/set surface, exactly as the catalog names it.
    let organisation = screen(&catalog, "/organisation");
    assert_eq!(
        action_order(organisation),
        [
            "departments.create",
            "job_catalogue.create",
            "approval_policies.set",
        ],
        "/organisation: the parity client's order"
    );
    assert_eq!(
        read_order(organisation),
        ["industries.list", "departments.list", "job_catalogue.list"],
        "/organisation: the reads in order"
    );

    // /organisation/raci: one action, and its raci.list read revokes the row by its own id at
    // the held version.
    let raci = screen(&catalog, "/organisation/raci");
    assert_eq!(
        action_order(raci),
        ["raci.assign"],
        "/organisation/raci: the parity client's order"
    );

    let listed = raci
        .read_specs()
        .into_iter()
        .find(|read| read.action == "raci.list")
        .expect("the raci.list read");
    assert_eq!(listed.row_actions.len(), 1, "raci.list: one row action");
    let revoke = &listed.row_actions[0];
    assert_eq!(revoke.action, "raci.revoke");
    assert_eq!(
        revoke.field, "id",
        "raci.revoke: fills the key from the row id"
    );
    assert_eq!(revoke.key, "id", "raci.revoke: the input key is id");
    assert_eq!(
        revoke.if_match_key.as_deref(),
        Some("version"),
        "raci.revoke: sends If-Match from the row's version"
    );
}

#[test]
fn the_wave3_tools_actions_and_bindings_row_actions_parse_in_order() {
    let catalog = screens::load();
    let tools = screen(&catalog, "/tools");

    // Twelve actions, in the catalog's own order.
    assert_eq!(
        action_order(tools),
        [
            "toolkits.publish",
            "toolkits.register_mcp",
            "toolkits.import_openapi",
            "tools.probe",
            "tools.call",
            "tools.retire",
            "tool_authoring.draft",
            "tool_authoring.review",
            "tools.publish",
            "tool_authoring.test",
            "tool_authoring.validate",
            "tool_authoring.promote",
        ],
        "/tools: the parity client's order"
    );
    assert_eq!(
        read_order(tools),
        ["tools.list", "tool_bindings.list", "toolkits.list"],
        "/tools: the reads in order"
    );
    let retire = tools
        .actions
        .iter()
        .find(|action| action.action == "tools.retire")
        .expect("the tools.retire action");
    assert!(retire.destructive, "tools.retire is destructive");

    // The tool_bindings table offers two versioned row actions, in the catalog's order.
    let bindings = tools
        .read_specs()
        .into_iter()
        .find(|read| read.action == "tool_bindings.list")
        .expect("the tool_bindings.list read");
    assert_eq!(
        bindings.row_actions.len(),
        2,
        "tool_bindings.list: two row actions"
    );

    let update = &bindings.row_actions[0];
    assert_eq!(update.action, "tool_bindings.update");
    assert_eq!(
        update.prefill_from_row,
        vec![
            ("effect_ceiling".to_string(), "effect_ceiling".to_string()),
            (
                "credential_alias".to_string(),
                "credential_alias".to_string()
            ),
        ],
        "tool_bindings.update: prefills the ceiling and the credential alias from the row"
    );
    assert_eq!(
        update.if_match_key.as_deref(),
        Some("version"),
        "tool_bindings.update: sends If-Match from the row's version"
    );

    let retire_binding = &bindings.row_actions[1];
    assert_eq!(retire_binding.action, "tool_bindings.retire");
    assert_eq!(
        retire_binding.if_match_key.as_deref(),
        Some("version"),
        "tool_bindings.retire: sends If-Match from the row's version"
    );
    assert!(
        retire_binding.destructive,
        "tool_bindings.retire is destructive"
    );
}
