//! The spec IR's contracts: a committed golden document, byte determinism, a tamper-refusing
//! `--check`, the vocabulary's exact match and its line-named refusals.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use conveyor_domain::work_package_spec::parse_feature;
use conveyor_spec_ir::{build, check_committed, emit_lean, emit_manifest, load_vocabulary, render};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .parent()
        .expect("the repository root")
        .to_path_buf()
}

fn fresh() -> Vec<u8> {
    let root = repo_root();
    let ir = build(
        &root.join("proof/features"),
        &root,
        &root.join("proof/vocabulary.toml"),
    )
    .expect("build the IR");
    render(&ir).expect("render the IR")
}

/// A fresh, unique directory under the system temp dir.
fn temp_root(tag: &str) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let unique = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("spec-ir-{}-{tag}-{unique}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create the temp root");
    dir
}

#[test]
fn the_committed_ir_equals_a_fresh_build() {
    let committed = fs::read(repo_root().join("proof/generated/spec.ir.json"))
        .expect("the committed IR must exist");
    assert_eq!(
        fresh(),
        committed,
        "proof/generated/spec.ir.json is stale; run `spec-ir build`"
    );
}

#[test]
fn building_twice_is_byte_identical() {
    assert_eq!(fresh(), fresh());
}

#[test]
fn check_refuses_a_tampered_output() {
    let root = repo_root();
    let ir = build(
        &root.join("proof/features"),
        &root,
        &root.join("proof/vocabulary.toml"),
    )
    .expect("build the IR");
    assert!(check_committed(&ir, b"{\"tampered\":true}\n").is_err());
    assert!(check_committed(&ir, &render(&ir).expect("render the IR")).is_ok());
}

#[test]
fn parse_feature_rejects_a_feature_with_no_verify_tag() {
    let feature =
        "Feature: unverified\n\n  Scenario: no tag\n    Given a\n    When b\n    Then c\n";
    assert!(parse_feature(feature).is_err());
}

#[test]
fn every_committed_formal_scenario_has_an_obligation_and_its_link() {
    let root = repo_root();
    let ir = build(
        &root.join("proof/features"),
        &root,
        &root.join("proof/vocabulary.toml"),
    )
    .expect("build the IR");
    // The committed formal set: the #2335 spine scenario plus the three wave-1 decisions
    // (#2422), the three wave-2 decisions (#2579) and the coding surface (#2780/#2826). A
    // scenario moves into this list only with an obligation and an extracted link.
    let mut formal: Vec<&str> = ir
        .scenarios
        .iter()
        .filter(|scenario| scenario.formal)
        .map(|scenario| scenario.verify.as_str())
        .collect();
    formal.sort_unstable();
    assert_eq!(
        formal,
        [
            "CODING-SURFACE",
            "PROOF-ORDER",
            "WAVE1-APPROVAL",
            "WAVE1-RUN-STATUS",
            "WAVE1-VERSION",
            "WAVE2-EFFECT",
            "WAVE2-SCOPE",
            "WAVE2-WIP"
        ],
        "the formal set is exactly the committed obligations"
    );
    let order = ir
        .scenarios
        .iter()
        .find(|scenario| scenario.verify == "PROOF-ORDER")
        .expect("PROOF-ORDER is committed");
    assert_eq!(
        order.obligation.as_ref().expect("obligation").link.name,
        "Step.requires"
    );
    for scenario in ir.scenarios.iter().filter(|scenario| scenario.formal) {
        let obligation = scenario
            .obligation
            .as_ref()
            .expect("formal needs an obligation");
        assert!(
            !obligation.link.name.is_empty(),
            "{} is formal but links no symbol",
            scenario.verify
        );
        assert_eq!(
            obligation.link.backend, "extracted",
            "{} must link the extracted code",
            scenario.verify
        );
    }
}

fn read_committed(relative: &str) -> String {
    let path = repo_root().join(relative);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()))
}

/// Assert the committed vocabulary, generated Lean/manifest, hand theorem and extracted
/// definitions for one wave-2 scenario.
fn assert_wave2_obligation(
    verify: &str,
    theorem: &str,
    lean_def: &str,
    link_symbol: &str,
    extracted_declarations: &[&str],
) {
    let root = repo_root();

    let known: BTreeSet<String> = fresh_ir()
        .scenarios
        .into_iter()
        .map(|scenario| scenario.verify)
        .collect();
    let vocabulary = load_vocabulary(&root.join("proof/vocabulary.toml"), &known)
        .expect("load the committed vocabulary");
    let obligation = vocabulary
        .obligation_for(verify)
        .unwrap_or_else(|| panic!("{verify} must have a vocabulary obligation"));
    assert_eq!(
        obligation.theorem.as_deref(),
        Some(theorem),
        "{verify} names its hand theorem"
    );
    assert_eq!(
        obligation.link.backend, "extracted",
        "{verify} links extracted code"
    );
    assert_eq!(
        obligation.link.name, link_symbol,
        "{verify} links its symbol"
    );

    let spec = read_committed("proof/generated/Spec.lean");
    assert!(
        spec.contains(&format!("def {lean_def} : Prop")),
        "Spec.lean must define {lean_def}"
    );
    assert!(
        spec.contains(&format!("#check ({link_symbol} :")),
        "Spec.lean must pin #check for {link_symbol}"
    );

    let manifest: serde_json::Value =
        serde_json::from_str(&read_committed("proof/generated/manifest.json"))
            .expect("manifest is JSON");
    let entry = manifest["scenarios"]
        .as_array()
        .expect("manifest scenarios")
        .iter()
        .find(|entry| entry["verify"] == verify)
        .unwrap_or_else(|| panic!("{verify} must appear in the manifest"));
    assert_eq!(entry["grade"], "extracted", "{verify} is extracted grade");
    assert_eq!(entry["theorem"], theorem, "{verify} manifest theorem");

    let proof = read_committed("proof/Proof.lean");
    assert!(
        proof.contains(&format!("theorem {theorem} : {lean_def}")),
        "Proof.lean must declare theorem {theorem} : {lean_def}"
    );

    let extracted = read_committed("proof/extracted/ProofCore.lean");
    for declaration in extracted_declarations {
        assert!(
            extracted.contains(declaration),
            "ProofCore.lean must contain {declaration}"
        );
    }
    for banned in ["axiom", "opaque", "sorry"] {
        assert!(
            !extracted.contains(banned),
            "ProofCore.lean must not contain {banned}"
        );
    }
}

#[test]
fn wave2_effect_obligation_is_pinned_and_extracted() {
    assert_wave2_obligation(
        "WAVE2-EFFECT",
        "wave2_effect",
        "Wave2Effect",
        "conveyor_proof_core.ceiling_permits",
        &["inductive Effect", "def Effect.rank", "def ceiling_permits"],
    );
}

#[test]
fn wave2_scope_obligation_is_pinned_and_extracted() {
    assert_wave2_obligation(
        "WAVE2-SCOPE",
        "wave2_scope",
        "Wave2Scope",
        "Scope.granted_to",
        &["inductive Role", "inductive Scope", "def Scope.granted_to"],
    );
}

#[test]
fn wave2_wip_obligation_is_pinned_and_extracted() {
    assert_wave2_obligation(
        "WAVE2-WIP",
        "wave2_wip",
        "Wave2Wip",
        "conveyor_proof_core.wip_slots",
        &["inductive WipLimit", "inductive WipSlots", "def wip_slots"],
    );
}

#[test]
fn an_unmatched_step_makes_the_scenario_informal_with_a_reason() {
    let root = temp_root("unmatched");
    let features = root.join("proof/features");
    fs::create_dir_all(&features).expect("features dir");
    fs::write(
        features.join("case.feature"),
        "Feature: t\n\n  @verify=T-1\n  Scenario: s\n    Given a known step\n    When an unknown step\n    Then an unknown final step\n",
    )
    .expect("feature");
    let vocabulary = root.join("proof/vocabulary.toml");
    fs::write(
        &vocabulary,
        "[[step]]\nid = \"t.known\"\ntext = \"a known step\"\n",
    )
    .expect("vocabulary");

    let ir = build(&features, &root, &vocabulary).expect("build the IR");
    let scenario = &ir.scenarios[0];
    assert!(
        !scenario.formal,
        "an unmatched step makes the scenario informal"
    );
    assert!(scenario.obligation.is_none());
    assert_eq!(scenario.steps[0].action.as_deref(), Some("t.known"));
    assert!(scenario.steps[0].formal);
    assert_eq!(scenario.steps[1].action, None);
    assert!(!scenario.steps[1].formal);
    let reason = scenario.steps[1]
        .reason
        .as_deref()
        .expect("the unmatched step carries a reason");
    assert!(reason.contains("no [[step]]"), "{reason}");
}

#[test]
fn a_duplicate_step_text_names_its_line() {
    let root = temp_root("duplicate");
    let vocabulary = root.join("vocabulary.toml");
    let source = concat!(
        "# header\n",
        "\n",
        "[[step]]\n",
        "id = \"a.one\"\n",
        "text = \"same text\"\n",
        "\n",
        "[[step]]\n",
        "id = \"a.two\"\n",
        "text = \"same text\"\n",
    );
    fs::write(&vocabulary, source).expect("vocabulary");

    let error = load_vocabulary(&vocabulary, &BTreeSet::new()).expect_err("must refuse");
    let rendered = error.to_string();
    assert!(rendered.contains("duplicate step text"), "{rendered}");
    assert!(
        rendered.contains(":9:"),
        "must name the duplicate line: {rendered}"
    );
}

#[test]
fn an_obligation_with_an_empty_statement_is_refused() {
    let root = temp_root("empty-statement");
    let vocabulary = root.join("vocabulary.toml");
    let source = concat!(
        "[[obligation]]\n",
        "verify = \"T-1\"\n",
        "statement = \"\"\n",
        "\n",
        "[obligation.link]\n",
        "backend = \"extracted\"\n",
        "name = \"Step.requires\"\n",
        "type = \"Step → Result (Slice Step)\"\n",
    );
    fs::write(&vocabulary, source).expect("vocabulary");
    let known = BTreeSet::from(["T-1".to_string()]);

    let error = load_vocabulary(&vocabulary, &known).expect_err("must refuse");
    let rendered = error.to_string();
    assert!(rendered.contains("empty `statement`"), "{rendered}");
    assert!(
        rendered.contains(":2:"),
        "must name the obligation line: {rendered}"
    );
}

fn fresh_ir() -> conveyor_spec_ir::Ir {
    let root = repo_root();
    build(
        &root.join("proof/features"),
        &root,
        &root.join("proof/vocabulary.toml"),
    )
    .expect("build the IR")
}

#[test]
fn emit_lean_is_byte_identical_across_runs() {
    let ir = fresh_ir();
    assert_eq!(
        emit_lean(&ir).expect("emit the Lean file"),
        emit_lean(&ir).expect("emit the Lean file")
    );
}

#[test]
fn the_generated_lean_pins_the_formal_scenario_and_its_link() {
    let ir = fresh_ir();
    let lean = String::from_utf8(emit_lean(&ir).expect("emit the Lean file")).expect("UTF-8");
    assert!(
        lean.starts_with(
            "/- generated by `cargo run -p conveyor-spec-ir -- emit-lean`; do not edit -/\n"
        ),
        "the header must name the generator: {lean}"
    );
    assert!(lean.contains("namespace Spec"), "{lean}");
    assert!(lean.contains("def ProofOrder : Prop"), "{lean}");
    assert!(
        lean.contains("#check (Step.requires : Step → Result (Slice Step))"),
        "{lean}"
    );
    assert!(lean.trim_end().ends_with("end Spec"), "{lean}");
    assert_eq!(lean.matches("#check (Step.requires").count(), 1);
}

#[test]
fn an_informal_scenario_is_only_a_gap_comment_and_a_manifest_gap() {
    let ir = fresh_ir();
    let lean = String::from_utf8(emit_lean(&ir).expect("emit the Lean file")).expect("UTF-8");
    let manifest = emit_manifest(
        &ir,
        lean.as_bytes(),
        &repo_root().join("proof/extracted/ProofCore.lean"),
    )
    .expect("emit the manifest");
    let manifest: serde_json::Value = serde_json::from_slice(&manifest).expect("manifest is JSON");

    assert!(
        lean.contains("-- GAP PROOF-LINK: no [[step]] in the vocabulary matches"),
        "{lean}"
    );
    assert!(
        !lean.contains("def ProofLink"),
        "a gap must never look like evidence: {lean}"
    );
    assert!(
        !lean.contains("def ProofMutation"),
        "a gap must never look like evidence: {lean}"
    );

    let gaps = manifest["gaps"].as_array().expect("a gaps array");
    let gap = gaps
        .iter()
        .find(|gap| gap["verify"] == "PROOF-LINK")
        .expect("PROOF-LINK is a gap");
    assert!(
        gap["reason"]
            .as_str()
            .expect("a reason")
            .contains("no [[step]]"),
        "{gap}"
    );
    assert_eq!(manifest["version"], 1);
    let entries = manifest["scenarios"].as_array().expect("entries");
    assert_eq!(
        entries.len(),
        8,
        "the wave-1, wave-2 and coding-surface decisions join the #2335 spine as formal entries"
    );
    let order = entries
        .iter()
        .find(|entry| entry["verify"] == "PROOF-ORDER")
        .expect("PROOF-ORDER is a formal entry");
    assert_eq!(
        order["theorem"], "proof_order",
        "the manifest names the hand theorem, not the generated Prop"
    );
}

#[test]
fn a_scenario_without_a_hand_theorem_has_a_null_manifest_theorem() {
    let root = temp_root("null-theorem");
    let features = root.join("proof/features");
    fs::create_dir_all(&features).expect("features dir");
    fs::write(
        features.join("null.feature"),
        "Feature: null theorem\n\n  @verify=T-NULL\n  Scenario: a statement with no hand theorem\n    Given a known step\n    When a known step\n    Then a known step\n",
    )
    .expect("feature");

    let vocabulary = root.join("proof/vocabulary.toml");
    let source = concat!(
        "[[step]]\n",
        "id = \"t.null\"\n",
        "text = \"a known step\"\n",
        "\n",
        "[[obligation]]\n",
        "verify = \"T-NULL\"\n",
        "statement = \"True\"\n",
        "\n",
        "[obligation.link]\n",
        "backend = \"model\"\n",
        "name = \"True\"\n",
        "type = \"Prop\"\n",
    );
    fs::write(&vocabulary, source).expect("vocabulary");

    let ir = build(&features, &root, &vocabulary).expect("build the IR");
    let lean = emit_lean(&ir).expect("emit the Lean file");
    let lean_text = String::from_utf8(lean.clone()).expect("UTF-8");
    assert!(lean_text.contains("def TNull : Prop"), "{lean_text}");

    let extracted = root.join("proof/extracted/ProofCore.lean");
    fs::create_dir_all(extracted.parent().expect("parent")).expect("extracted dir");
    fs::write(&extracted, "-- stub\n").expect("extracted");
    let manifest = emit_manifest(&ir, &lean, &extracted).expect("emit the manifest");
    let manifest: serde_json::Value = serde_json::from_slice(&manifest).expect("manifest is JSON");

    let entries = manifest["scenarios"].as_array().expect("entries");
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["verify"], "T-NULL");
    assert!(
        entries[0]["theorem"].is_null(),
        "no hand theorem means null, never the generated Prop: {}",
        entries[0]["theorem"]
    );
    assert_eq!(entries[0]["grade"], "assumed");
}

#[test]
fn an_invalid_lean_identifier_is_refused_with_the_vocabulary_line() {
    let root = temp_root("bad-identifier");
    let features = root.join("proof/features");
    fs::create_dir_all(&features).expect("features dir");
    for entry in fs::read_dir(repo_root().join("proof/features")).expect("committed features") {
        let entry = entry.expect("feature entry");
        fs::copy(entry.path(), features.join(entry.file_name())).expect("copy a feature");
    }
    fs::write(
        features.join("bad.feature"),
        "Feature: bad\n\n  @verify=T-BAD!\n  Scenario: a bad identifier\n    Given a known step\n    When a known step\n    Then a known step\n",
    )
    .expect("feature");

    let vocabulary = root.join("proof/vocabulary.toml");
    let source = concat!(
        "[[step]]\n",
        "id = \"t.known\"\n",
        "text = \"a known step\"\n",
        "\n",
        "[[obligation]]\n",
        "verify = \"T-BAD!\"\n",
        "statement = \"True\"\n",
        "\n",
        "[obligation.link]\n",
        "backend = \"extracted\"\n",
        "name = \"Step.requires\"\n",
        "type = \"Step → Result (Slice Step)\"\n",
    );
    fs::write(&vocabulary, source).expect("vocabulary");

    let ir = build(&features, &root, &vocabulary).expect("build the IR");
    assert!(
        ir.scenarios.iter().any(|scenario| scenario.formal),
        "the bad scenario must be formal for emit-lean to reach it"
    );
    let error = emit_lean(&ir).expect_err("must refuse the identifier");
    let rendered = error.to_string();
    assert!(rendered.contains("valid Lean identifier"), "{rendered}");
    assert!(
        rendered.contains(&vocabulary.display().to_string()),
        "must name the vocabulary: {rendered}"
    );
    assert!(
        rendered.contains(":6:"),
        "must name the verify line: {rendered}"
    );
}
