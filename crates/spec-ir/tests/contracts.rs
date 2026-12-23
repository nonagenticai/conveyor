//! The S0 acceptance-contract compiler: corpus accounting, binding semantics, determinism,
//! tamper-refusing `--check`, typed binding refusals and the Lean scenario emission.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use conveyor_spec_ir::{
    CONTRACTS_SCHEMA, Contracts, build_contracts, check_contracts_outputs, emit_scenarios_lean,
    render_contracts, write_contracts_outputs,
};
use serde_json::json;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .parent()
        .expect("the repository root")
        .to_path_buf()
}

fn fresh() -> Contracts {
    let root = repo_root();
    build_contracts(
        &root.join("docs/plans/architecture/services"),
        &root.join("proof/bindings"),
        &root,
    )
    .expect("build the contracts")
}

fn temp_root(tag: &str) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let unique = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "spec-ir-contracts-{}-{tag}-{unique}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create the temp root");
    dir
}

/// A minimal AS-99 fixture document with one `@verify=svc-99.1` scenario and one binding file.
fn write_fixture(root: &Path, gherkin: &str, bindings: &str) {
    let services = root.join("docs/plans/architecture/services");
    fs::create_dir_all(&services).expect("services dir");
    let document = format!(
        "---\ndocument: architecture/services/AS-99-test\n---\n\n# AS-99 — Test\n\n\
         ## Gherkin acceptance\n\n```gherkin\nFeature: Test service\n{gherkin}\n```\n\n\
         ## Verification\n\n| @verify | Verify |\n|---|---|\n| `svc-99.1` | `cargo test` |\n"
    );
    fs::write(services.join("AS-99-test.md"), document).expect("AS fixture");
    let bindings_dir = root.join("proof/bindings");
    fs::create_dir_all(&bindings_dir).expect("bindings dir");
    fs::write(bindings_dir.join("test.toml"), bindings).expect("bindings fixture");
}

fn build_fixture(root: &Path) -> Result<Contracts, String> {
    build_contracts(
        &root.join("docs/plans/architecture/services"),
        &root.join("proof/bindings"),
        root,
    )
    .map_err(|error| error.to_string())
}

fn contract<'a>(document: &'a Contracts, verify: &str) -> &'a conveyor_spec_ir::Contract {
    document
        .contracts
        .iter()
        .find(|contract| contract.verify == verify)
        .unwrap_or_else(|| panic!("{verify} must be a contract"))
}

/// @verify=BRIDGE-CONTRACT-1
#[test]
fn all_forty_four_documents_and_177_scenarios_are_accounted_for() {
    let document = fresh();
    assert_eq!(document.schema, CONTRACTS_SCHEMA);
    assert_eq!(document.sources.len(), 44, "44 AS documents");
    assert_eq!(
        document
            .sources
            .iter()
            .map(|source| source.scenarios)
            .sum::<usize>(),
        177,
        "177 scenarios across the sources"
    );
    for source in &document.sources {
        assert!(
            source
                .path
                .starts_with("docs/plans/architecture/services/AS-"),
            "source path is repo-relative: {}",
            source.path
        );
        assert_eq!(source.sha256.len(), 64);
        assert!(
            source
                .sha256
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
        );
    }
    let source_paths: Vec<&str> = document
        .sources
        .iter()
        .map(|source| source.path.as_str())
        .collect();
    let sorted = {
        let mut copy = source_paths.clone();
        copy.sort_unstable();
        copy
    };
    assert_eq!(source_paths, sorted, "sources sorted by path");

    assert_eq!(
        document.contracts.len(),
        176,
        "176 of 177 scenarios compile"
    );
    assert_eq!(
        document.gaps.len(),
        1,
        "exactly one scenario is a named binding gap: {:?}",
        document.gaps
    );
    assert_eq!(document.gaps[0].verify, "svc-12.4");
    assert!(
        document.gaps[0].reason.starts_with("no binding for "),
        "the gap reason is named: {}",
        document.gaps[0].reason
    );
    let contract_ids: Vec<&str> = document
        .contracts
        .iter()
        .map(|contract| contract.verify.as_str())
        .collect();
    let sorted_ids = {
        let mut copy = contract_ids.clone();
        copy.sort_unstable();
        copy
    };
    assert_eq!(contract_ids, sorted_ids, "contracts sorted by verify");
    for id in ["svc-10.1", "svc-10.2", "svc-10.3", "svc-10.4"] {
        assert!(contract_ids.contains(&id), "{id} is a contract");
    }
    for contract in &document.contracts {
        assert!(contract.service.starts_with("AS-"), "{}", contract.service);
        assert!(
            !contract.scenario.is_empty(),
            "{} has a scenario name",
            contract.verify
        );
        assert!(
            !contract.action.is_empty(),
            "{} has a primary action",
            contract.verify
        );
        assert_eq!(
            contract.actions.first().map(String::as_str),
            Some(contract.action.as_str()),
            "{}: action is the first of actions",
            contract.verify
        );
        assert!(
            !contract.given.is_empty(),
            "{} has a Given",
            contract.verify
        );
        assert!(!contract.then.is_empty(), "{} has a Then", contract.verify);
    }
    let unique: std::collections::BTreeSet<&str> = contract_ids.iter().copied().collect();
    assert_eq!(
        contract_ids.len(),
        176,
        "every compiled scenario appears once"
    );
    assert_eq!(unique.len(), 176, "no duplicate @verify ids");
}

#[test]
fn svc_10_2_contract_fields() {
    let document = fresh();
    let contract = contract(&document, "svc-10.2");
    assert_eq!(contract.service, "AS-10");
    assert_eq!(contract.feature, "Board and card");
    assert_eq!(contract.scenario, "an invalid transition is refused");
    assert_eq!(
        contract.source,
        "docs/plans/architecture/services/AS-10-board-and-card.md"
    );
    assert_eq!(
        contract.verification,
        "cargo test -p conveyor-actions --test integration board"
    );
    assert_eq!(contract.action, "cards.move");
    assert_eq!(contract.actions, ["cards.move"]);
    assert_eq!(contract.given.len(), 1);
    assert_eq!(contract.given[0].kind, "precondition");
    assert_eq!(contract.given[0].name, "card_unmovable");
    assert_eq!(
        contract.given[0].args.get("target"),
        Some(&json!("requested"))
    );
    assert_eq!(contract.then.len(), 2);
    assert_eq!(contract.then[0].kind, "clause");
    assert_eq!(contract.then[0].name, "refused");
    assert_eq!(contract.then[0].args.get("status"), Some(&json!("409")));
    assert_eq!(contract.then[1].kind, "clause");
    assert_eq!(contract.then[1].name, "row_unchanged");
    assert_eq!(contract.then[1].args.get("entity"), Some(&json!("card")));
}

#[test]
fn svc_08_2_contract_fields() {
    let document = fresh();
    let contract = contract(&document, "svc-08.2");
    assert_eq!(contract.service, "AS-08");
    assert_eq!(contract.feature, "Project lifecycle and PM");
    assert_eq!(
        contract.scenario,
        "the executor cannot approve its own gate"
    );
    assert_eq!(
        contract.source,
        "docs/plans/architecture/services/AS-08-project-lifecycle-and-pm.md"
    );
    assert_eq!(
        contract.verification,
        "cargo test -p conveyor-actions --test integration pm_gate_proof"
    );
    assert_eq!(contract.action, "approvals.decide");
    assert_eq!(contract.actions, ["approvals.decide"]);
    assert_eq!(contract.given.len(), 1);
    assert_eq!(contract.given[0].kind, "precondition");
    assert_eq!(contract.given[0].name, "gate_plan_by_job");
    assert!(contract.given[0].args.is_empty());
    assert_eq!(contract.then.len(), 2);
    assert_eq!(contract.then[0].kind, "clause");
    assert_eq!(contract.then[0].name, "refused");
    assert_eq!(contract.then[0].args.get("status"), Some(&json!("409")));
    assert_eq!(contract.then[0].args.get("code"), Some(&json!("conflict")));
    assert_eq!(contract.then[1].kind, "clause");
    assert_eq!(contract.then[1].name, "row_count");
    assert_eq!(contract.then[1].args.get("count"), Some(&json!(0)));
    assert_eq!(
        contract.then[1].args.get("entity"),
        Some(&json!("approval_decision"))
    );
}

#[test]
fn svc_10_4_contract_fields_and_and_inherits_then() {
    let document = fresh();
    let contract = contract(&document, "svc-10.4");
    assert_eq!(contract.service, "AS-10");
    assert_eq!(contract.feature, "Board and card");
    assert_eq!(contract.scenario, "completion without evidence is refused");
    assert_eq!(
        contract.source,
        "docs/plans/architecture/services/AS-10-board-and-card.md"
    );
    assert_eq!(
        contract.verification,
        "cargo test -p conveyor-actions --test integration card_done_gate"
    );
    assert_eq!(contract.action, "cards.move");
    assert_eq!(contract.actions, ["cards.move"]);
    assert_eq!(contract.given.len(), 1);
    assert_eq!(contract.given[0].kind, "precondition");
    assert_eq!(contract.given[0].name, "completion_requires_proof");
    assert_eq!(contract.given[0].args.get("entity"), Some(&json!("card")));
    assert_eq!(contract.then.len(), 2);
    assert_eq!(contract.then[0].name, "refused");
    assert_eq!(contract.then[0].args.get("status"), Some(&json!("409")));
    assert_eq!(
        contract.then[1].name, "not_marked_done",
        "the And clause inherits the preceding Then kind"
    );
    assert_eq!(contract.then[1].kind, "clause");
    assert_eq!(contract.then[1].args.get("entity"), Some(&json!("card")));
}

#[test]
fn a_when_followed_by_and_records_all_actions_in_order() {
    let document = fresh();

    let artifact = contract(&document, "svc-06.1");
    assert_eq!(artifact.action, "architecture.artifacts_create");
    assert_eq!(
        artifact.actions,
        [
            "architecture.artifacts_create",
            "architecture.artifacts_approve"
        ]
    );
    assert_eq!(artifact.then.len(), 2);
    assert_eq!(artifact.then[0].name, "row_count");
    assert_eq!(artifact.then[1].name, "field_equals");

    let merge = contract(&document, "svc-29.1");
    assert_eq!(merge.action, "dev.verify");
    assert_eq!(merge.actions, ["dev.verify", "dev.merge"]);
    assert_eq!(merge.then.len(), 2);
}

#[test]
fn two_builds_are_byte_identical() {
    let first = fresh();
    let second = fresh();
    assert_eq!(
        render_contracts(&first).expect("render"),
        render_contracts(&second).expect("render")
    );
    assert_eq!(
        emit_scenarios_lean(&first),
        emit_scenarios_lean(&second),
        "Lean emission is deterministic"
    );
    let json = String::from_utf8(render_contracts(&first).expect("render")).expect("UTF-8");
    assert!(json.ends_with('\n'), "trailing newline");
    assert!(json.starts_with("{\n  \"schema\""), "two-space pretty JSON");
    assert!(!json.contains(&repo_root().display().to_string()));
}

#[test]
fn check_refuses_absent_or_tampered_outputs() {
    let document = fresh();
    let root = temp_root("check");
    let json_out = root.join("proof/contracts/contracts.json");
    let lean_out = root.join("proof/lean/Conveyor/Scenarios.lean");

    assert!(
        check_contracts_outputs(&document, &json_out, &lean_out).is_err(),
        "absent outputs fail the check"
    );
    write_contracts_outputs(&document, &json_out, &lean_out).expect("write outputs");
    check_contracts_outputs(&document, &json_out, &lean_out).expect("fresh outputs pass");

    fs::write(&json_out, b"{\"tampered\":true}\n").expect("tamper json");
    assert!(
        check_contracts_outputs(&document, &json_out, &lean_out).is_err(),
        "a tampered contracts.json fails the check"
    );
    write_contracts_outputs(&document, &json_out, &lean_out).expect("restore outputs");

    fs::write(&lean_out, b"import Conveyor.Contract\n").expect("tamper lean");
    assert!(
        check_contracts_outputs(&document, &json_out, &lean_out).is_err(),
        "a tampered Scenarios.lean fails the check"
    );
}

#[test]
fn the_committed_contracts_and_lean_are_current() {
    let root = repo_root();
    let document = fresh();
    check_contracts_outputs(
        &document,
        &root.join("proof/contracts/contracts.json"),
        &root.join("proof/lean/Conveyor/Scenarios.lean"),
    )
    .expect("committed contracts outputs are current");
}

/// @verify=BRIDGE-CONTRACT-2
#[test]
fn an_unbound_step_is_a_gap_with_the_named_reason() {
    let root = temp_root("unbound");
    write_fixture(
        &root,
        "  @verify=svc-99.1\n  Scenario: an unbound step\n    Given a precondition\n    When an unbound action\n    Then a result\n",
        "[[step]]\nkind = \"given\"\npattern = \"a precondition\"\n[step.emit]\nkind = \"precondition\"\nname = \"p\"\n",
    );
    let document = build_fixture(&root).expect("build with gap");
    assert!(document.contracts.is_empty());
    assert_eq!(document.gaps.len(), 1);
    assert_eq!(
        document.gaps[0].reason,
        "no binding for when step \"an unbound action\""
    );
    assert_eq!(document.gaps[0].verify, "svc-99.1");
}

#[test]
fn two_equally_specific_bindings_are_an_ambiguous_error() {
    let root = temp_root("ambiguous");
    write_fixture(
        &root,
        "  @verify=svc-99.1\n  Scenario: ambiguous\n    Given a precondition\n    When orders.create is invoked\n    Then a result\n",
        concat!(
            "[[step]]\nkind = \"given\"\npattern = \"a precondition\"\n",
            "[step.emit]\nkind = \"precondition\"\nname = \"p\"\n\n",
            "[[step]]\nkind = \"when\"\npattern = \"{a} is invoked\"\n",
            "[step.params]\na = \"action\"\n",
            "[step.emit]\nkind = \"when\"\naction = \"{a}\"\n\n",
            "[[step]]\nkind = \"when\"\npattern = \"orders.{x} is invoked\"\n",
            "[step.params]\nx = \"string\"\n",
            "[step.emit]\nkind = \"when\"\naction = \"orders.create\"\n\n",
            "[[step]]\nkind = \"then\"\npattern = \"a result\"\n",
            "[step.emit]\nkind = \"clause\"\nname = \"r\"\n",
        ),
    );
    let rendered = build_fixture(&root).expect_err("must refuse ambiguity");
    assert!(rendered.contains("ambiguous binding"), "{rendered}");
    assert!(rendered.contains("orders.create is invoked"), "{rendered}");
}

#[test]
fn an_undeclared_placeholder_is_refused_with_the_toml_line() {
    let root = temp_root("undeclared");
    write_fixture(
        &root,
        "  @verify=svc-99.1\n  Scenario: undeclared\n    Given a precondition\n    When cards.move is invoked\n    Then a result\n",
        concat!(
            "[[step]]\nkind = \"given\"\npattern = \"{missing} precondition\"\n",
            "[step.emit]\nkind = \"precondition\"\nname = \"p\"\n\n",
            "[[step]]\nkind = \"when\"\npattern = \"{action} is invoked\"\n",
            "[step.params]\naction = \"action\"\n",
            "[step.emit]\nkind = \"when\"\naction = \"{action}\"\n\n",
            "[[step]]\nkind = \"then\"\npattern = \"a result\"\n",
            "[step.emit]\nkind = \"clause\"\nname = \"r\"\n",
        ),
    );
    let rendered = build_fixture(&root).expect_err("must refuse undeclared placeholder");
    assert!(
        rendered.contains("undeclared placeholder `{missing}`"),
        "{rendered}"
    );
    assert!(
        rendered.contains(":3:"),
        "names the pattern line: {rendered}"
    );
}

#[test]
fn an_int_parameter_out_of_u16_range_is_refused() {
    let root = temp_root("bad-int");
    write_fixture(
        &root,
        "  @verify=svc-99.1\n  Scenario: bad int\n    Given a precondition\n    When cards.move is invoked\n    Then the call is refused with a nope\n",
        concat!(
            "[[step]]\nkind = \"given\"\npattern = \"a precondition\"\n",
            "[step.emit]\nkind = \"precondition\"\nname = \"p\"\n\n",
            "[[step]]\nkind = \"when\"\npattern = \"{action} is invoked\"\n",
            "[step.params]\naction = \"action\"\n",
            "[step.emit]\nkind = \"when\"\naction = \"{action}\"\n\n",
            "[[step]]\nkind = \"then\"\npattern = \"the call is refused with a {status}\"\n",
            "[step.params]\nstatus = \"int\"\n",
            "[step.emit]\nkind = \"clause\"\nname = \"refused\"\n",
            "[step.emit.args]\nstatus = \"{status}\"\n",
        ),
    );
    let rendered = build_fixture(&root).expect_err("must refuse a non-int parameter");
    assert!(rendered.contains("not an int (u16)"), "{rendered}");
    assert!(rendered.contains("status"), "{rendered}");
}

#[test]
fn and_inherits_the_prior_kind_and_and_first_is_an_error() {
    let root = temp_root("and");
    write_fixture(
        &root,
        "  @verify=svc-99.1\n  Scenario: and inherits then\n    Given a precondition\n    When cards.move is invoked\n    Then the call is refused with a 409\n    And the card keeps its state\n",
        concat!(
            "[[step]]\nkind = \"given\"\npattern = \"a precondition\"\n",
            "[step.emit]\nkind = \"precondition\"\nname = \"p\"\n\n",
            "[[step]]\nkind = \"when\"\npattern = \"{action} is invoked\"\n",
            "[step.params]\naction = \"action\"\n",
            "[step.emit]\nkind = \"when\"\naction = \"{action}\"\n\n",
            "[[step]]\nkind = \"then\"\npattern = \"the call is refused with a {status}\"\n",
            "[step.params]\nstatus = \"int\"\n",
            "[step.emit]\nkind = \"clause\"\nname = \"refused\"\n",
            "[step.emit.args]\nstatus = \"{status}\"\n\n",
            "[[step]]\nkind = \"then\"\npattern = \"the card keeps its state\"\n",
            "[step.emit]\nkind = \"clause\"\nname = \"row_unchanged\"\n",
            "[step.emit.args]\nentity = \"card\"\n",
        ),
    );
    let document = build_fixture(&root).expect("build And scenario");
    assert_eq!(document.contracts.len(), 1);
    assert_eq!(document.contracts[0].then.len(), 2);
    assert_eq!(document.contracts[0].then[1].name, "row_unchanged");
    assert_eq!(document.contracts[0].then[1].kind, "clause");

    let leading = temp_root("and-first");
    write_fixture(
        &leading,
        "  @verify=svc-99.1\n  Scenario: and first\n    And a leading conjunction\n    Given a precondition\n    When cards.move is invoked\n    Then the call is refused with a 409\n",
        "[[step]]\nkind = \"given\"\npattern = \"a precondition\"\n[step.emit]\nkind = \"precondition\"\nname = \"p\"\n",
    );
    let rendered = build_fixture(&leading).expect_err("And first must be an error");
    assert!(
        rendered.contains("no preceding Given/When/Then"),
        "{rendered}"
    );
}

#[test]
fn lean_output_imports_only_the_contract_kernel_and_contains_the_definitions() {
    let document = fresh();
    let lean = String::from_utf8(emit_scenarios_lean(&document)).expect("UTF-8");
    let imports: Vec<&str> = lean
        .lines()
        .filter(|line| line.starts_with("import "))
        .collect();
    assert_eq!(
        imports,
        [
            "import Conveyor.Contract",
            "import Conveyor.Domain.Board",
            "import Conveyor.Domain.Approval"
        ]
    );
    assert!(lean.contains("namespace Conveyor.Scenarios"), "{lean}");
    assert!(lean.contains("open Conveyor.Contract"), "{lean}");
    assert_eq!(
        lean.matches(" : Scenario :=").count(),
        176,
        "one Scenario definition per compiled contract: {lean}"
    );
    assert!(
        lean.contains("def svc_10_2_boardAcceptance : Conveyor.Domain.Board.Acceptance :="),
        "{lean}"
    );
    assert!(
        lean.contains(
            "def svc_10_2_semantics (decide : Conveyor.Domain.Board.Facts → Conveyor.Domain.Board.Decision) : Prop :="
        ),
        "{lean}"
    );
    assert!(
        lean.contains("refusedStatus := 409"),
        "svc-10.2 lowers to its 409 acceptance: {lean}"
    );
    assert!(
        lean.contains("def svc_08_2_approvalAcceptance : Conveyor.Domain.Approval.Acceptance :="),
        "{lean}"
    );
    assert!(
        lean.contains(
            "def svc_08_2_semantics (decide : Conveyor.Domain.Approval.Facts → Conveyor.Domain.Approval.Decision) : Prop :="
        ),
        "{lean}"
    );
    assert!(
        lean.contains(
            "  Conveyor.Domain.Approval.Acceptance.HoldsWith decide svc_08_2_approvalAcceptance"
        ),
        "{lean}"
    );
    assert!(
        lean.contains("refusedStatus := 409"),
        "svc-08.2 lowers to its refused status: {lean}"
    );
    assert!(
        lean.contains("refusedCode := \"conflict\""),
        "svc-08.2 lowers to its refused code: {lean}"
    );
    assert!(
        lean.contains("rowCount := 0"),
        "svc-08.2 lowers to its row_count: {lean}"
    );
    assert!(
        lean.contains("entity := \"approval_decision\""),
        "svc-08.2 lowers to its entity: {lean}"
    );
    for identifier in [
        "svc_01_1", "svc_06_1", "svc_10_1", "svc_10_2", "svc_10_3", "svc_10_4", "svc_43_4",
    ] {
        assert!(
            lean.contains(&format!("def {identifier} : Scenario :=")),
            "must define {identifier}: {lean}"
        );
        assert!(
            lean.contains(&format!(
                "def {identifier}_wellFormed : Prop := Scenario.WellFormed {identifier}"
            )),
            "must state well-formedness for {identifier}: {lean}"
        );
    }
    assert!(lean.contains("verify := \"svc-10.2\""), "{lean}");
    assert!(lean.contains("action := \"cards.move\""), "{lean}");
    assert!(
        lean.contains(
            "given := [{ kind := \"precondition\", name := \"card_unmovable\", args := [(\"target\", \"requested\")] }]"
        ),
        "{lean}"
    );
    assert!(
        lean.contains(
            "thenClauses := [{ kind := \"clause\", name := \"refused\", args := [(\"status\", \"409\")] }, { kind := \"clause\", name := \"row_unchanged\", args := [(\"entity\", \"card\")] }]"
        ),
        "{lean}"
    );
    assert!(
        lean.trim_end().ends_with("end Conveyor.Scenarios"),
        "{lean}"
    );
    assert!(
        lean.contains("verify := \"svc-01.1\""),
        "every compiled contract is emitted, including svc-01.1: {lean}"
    );
    assert!(
        lean.contains("verify := \"svc-29.1\"\n    action := \"dev.verify\""),
        "the primary (first) When action is emitted: {lean}"
    );
}
