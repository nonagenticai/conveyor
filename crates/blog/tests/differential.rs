//! B09.1 differential — the Rust parser equals the pinned `scripts/blog_check.py:parse_manifest`
//! on the whole committed corpus, not just one fixture.
//!
//! B04.7 differential — the Rust dossier validator equals the pinned
//! `scripts/blog_check.py`/`research.py:check_dossier` verdict on the same fixtures, and export
//! round-trips through merge unchanged.
//!
//! The corpus is every `contract/*.html` and `corpus/*.html` fixture (B09), and every
//! `dossier/*.toml` fixture (B04). The oracles are the pinned Python functions (commit
//! `e181075b3bc3`), run with `python3 -I` so no directory can shadow their imports.

mod common;

use std::path::Path;
use std::process::Command;

use conveyor_blog::{
    Artefact, DossierArticleInput, ExportRows, Meta, OpenQuestion, SourceClaimRow, SourceRegistry,
    export, merge_toml, parse_manifest, validate,
};

#[test]
fn corpus_parse_matches_pinned_python() {
    let fixtures = common::all_articles();
    assert!(
        fixtures.len() >= 18,
        "the differential corpus is too small: {} articles",
        fixtures.len()
    );

    let mut compared = 0usize;
    for path in fixtures {
        let text = std::fs::read_to_string(&path).expect("read a fixture");
        let python = common::python_parse(&path);
        let python_fields = python.get("fields").and_then(|value| value.as_object());

        match parse_manifest(&text) {
            Some(rust) => {
                let fields = python_fields
                    .unwrap_or_else(|| panic!("{} has no fields from Python", path.display()));
                assert_eq!(
                    rust.fields.len(),
                    fields.len(),
                    "{} field count",
                    path.display()
                );
                for (key, value) in &rust.fields {
                    assert_eq!(
                        Some(value.as_str()),
                        fields.get(key).and_then(|value| value.as_str()),
                        "{} field {key}",
                        path.display()
                    );
                }
                assert_eq!(
                    Some(rust.body.as_str()),
                    python.get("body").and_then(|value| value.as_str()),
                    "{} body",
                    path.display()
                );
            }
            None => assert!(
                python_fields.is_none(),
                "{} parsed in Python but not in Rust",
                path.display()
            ),
        }
        compared += 1;
    }

    assert_eq!(compared, common::all_articles().len());
}

// ── B04.7: the dossier validator against the pinned checker ────────────────────────────────

/// The declared source ids beside a fixture, trimmed and comma-joined for the oracle.
fn declared(path: &Path) -> Vec<String> {
    let sidecar = path.with_extension("declared");
    if !sidecar.exists() {
        return Vec::new();
    }
    std::fs::read_to_string(&sidecar)
        .expect("read the declared sidecar")
        .split(',')
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Run the pinned dossier oracle on one fixture and return its JSON verdict.
fn python_dossier_verdict(path: &Path) -> serde_json::Value {
    let oracle = common::fixtures().join("differential/dossier_oracle.py");
    let sources = common::fixtures().join("homepage/sources.toml");
    let mut command = Command::new("python3");
    command
        .arg("-I")
        .arg(&oracle)
        .arg(path)
        .arg("--sources")
        .arg(&sources);
    let article = path.with_extension("html");
    if article.exists() {
        command.arg("--article").arg(&article);
        let declared = declared(path);
        if !declared.is_empty() {
            command.arg("--declared").arg(declared.join(","));
        }
    }
    let output = command.output().expect("run the pinned dossier oracle");
    assert!(
        output.status.success(),
        "the oracle failed on {}:\n{}",
        path.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("the oracle emits JSON")
}

#[test]
fn dossier_validation_matches_pinned_python() {
    let directory = common::fixtures().join("dossier");
    let mut fixtures: Vec<std::path::PathBuf> = std::fs::read_dir(&directory)
        .expect("read the dossier fixture directory")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("toml"))
        .collect();
    fixtures.sort();
    assert!(
        fixtures.len() >= 10,
        "the dossier corpus is too small: {} fixtures",
        fixtures.len()
    );

    let sources = common::fixtures().join("homepage/sources.toml");
    let registry = SourceRegistry::from_toml(
        &std::fs::read_to_string(&sources).expect("read the pinned sources.toml"),
    )
    .expect("the pinned sources.toml parses");

    let mut ok = 0usize;
    let mut failed = 0usize;
    let mut failing: Vec<String> = Vec::new();
    for path in fixtures {
        let text = std::fs::read_to_string(&path).expect("read a dossier fixture");
        let dossier = conveyor_blog::parse_dossier(&text)
            .unwrap_or_else(|error| panic!("{} does not parse: {error}", path.display()));

        let article_path = path.with_extension("html");
        let article = if article_path.exists() {
            Some(DossierArticleInput {
                citations: Vec::new(),
                declared_sources: declared(&path),
                source: Some(
                    std::fs::read_to_string(&article_path).expect("read the article fixture"),
                ),
            })
        } else {
            None
        };

        let report = validate(&dossier, Some(&registry), article.as_ref());
        let python = python_dossier_verdict(&path);
        let python_ok = python
            .get("ok")
            .and_then(serde_json::Value::as_bool)
            .expect("the oracle verdict");
        let python_errors = python
            .get("errors")
            .and_then(serde_json::Value::as_array)
            .expect("the oracle errors array");
        assert_eq!(
            report.ok,
            python_ok,
            "verdict disagreement on {}: rust={:?} python={}",
            path.display(),
            report.errors,
            python
        );
        // Stronger than the verdict: the rule counts agree, so no rule is silently missing.
        assert_eq!(
            report.errors.len(),
            python_errors.len(),
            "error-count disagreement on {}: rust={:?} python={}",
            path.display(),
            report.errors,
            python
        );
        if report.ok {
            ok += 1;
        } else {
            failed += 1;
            failing.push(
                path.file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or_default()
                    .to_owned(),
            );
        }
    }
    assert!(ok > 0, "the corpus has no passing dossier");
    assert!(failed > 0, "the corpus has no failing dossier");
    // The pinned citation rule must actually be exercised: a loose citation, an in-span
    // non-marker citation, and an unregistered source each fail on both sides.
    for name in [
        "cite-loose.toml",
        "cite-unmarked.toml",
        "cite-uncovered.toml",
    ] {
        assert!(
            failing.iter().any(|fixture| fixture == name),
            "the divergence fixture {name} is not failing: {failing:?}"
        );
    }
}

/// @verify=B04.7
#[test]
fn export_round_trips_through_merge() {
    let rows = ExportRows {
        meta: Some(Meta {
            slug: "b04-export".to_owned(),
            title: Some("A round-tripping dossier".to_owned()),
            series: Some("origins".to_owned()),
            rqs: vec!["RQ-1:supports".to_owned()],
        }),
        source_claims: vec![
            SourceClaimRow {
                source_id: "goldratt-goal".to_owned(),
                text: "Throughput is money generated through sales.".to_owned(),
                chapters: "ch. 8".to_owned(),
                pages: "pp. 66–67".to_owned(),
                quote: Some("Through sales—not production".to_owned()),
                page: Some(66),
            },
            SourceClaimRow {
                source_id: "goldratt-goal".to_owned(),
                text: "A local optimum harms the whole system.".to_owned(),
                chapters: "ch. 9".to_owned(),
                pages: "pp. 73–75".to_owned(),
                quote: None,
                page: None,
            },
        ],
        artefacts: vec![Artefact {
            claim: "Every conveyor metric figure is a read-time aggregate.".to_owned(),
            kind: Some("migration".to_owned()),
            ref_: "nonagenticai/conveyor crates/store/src/metrics.rs".to_owned(),
            date: "2026-12-06".to_owned(),
            note: None,
        }],
        open_questions: vec![OpenQuestion {
            text: "The edition of the 30th-anniversary printing is not yet confirmed.".to_owned(),
        }],
    };

    let exported = export(&rows);
    let merged = merge_toml(&[exported.toml.as_str()]).expect("the export re-imports");

    assert_eq!(
        exported.claims, merged.claims,
        "the stable ids are unchanged"
    );
    assert_eq!(exported.sha256, merged.sha256, "the sha256 is unchanged");
    assert_eq!(
        exported.toml, merged.toml,
        "export and merge agree byte-for-byte"
    );
}
