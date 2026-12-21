//! `@verify=B023SRC.6` — a conveyor repository-path section claim under a source id does not
//! satisfy an external `§ <heading>` citation for that source; a claim from the captured
//! secondary source does.

use std::collections::BTreeSet;

use conveyor_blog::ledger::{LedgerInput, check_dossier};
use conveyor_blog::{Vocabulary, VocabularyInput, load_vocabulary};

const TAXONOMY: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/blog/fixtures/homepage/taxonomy-pinned.json"
));
const ROLE_MAP: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/blog/fixtures/homepage/role-map.md"
));
const RESEARCH_QUESTIONS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/blog/fixtures/homepage/research-questions.md"
));
const SOURCES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/blog/fixtures/homepage/sources.toml"
));
const BUILD_PY: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/blog/fixtures/homepage/build.py"
));

fn vocabulary() -> Vocabulary {
    load_vocabulary(&VocabularyInput {
        content_ref: "fixture".to_owned(),
        taxonomy_json: TAXONOMY.to_owned(),
        role_map_md: ROLE_MAP.to_owned(),
        research_questions_md: RESEARCH_QUESTIONS.to_owned(),
        sources_toml: SOURCES.to_owned(),
        build_py: BUILD_PY.to_owned(),
    })
    .expect("the pinned vocabulary loads")
}

fn article(citation: &str) -> String {
    format!(
        r#"<main>
<section id="classical"><p>The lexicon defines visual management <span class="cite">({citation})</span>.</p></section>
</main>"#
    )
}

fn dossier(claim_sections: &str, url: &str) -> String {
    format!(
        r#"[meta]
slug = "source-attribution"
title = "Visual management makes work visible without asking"

[[source]]
id = "imai-gemba-kaizen"

[[source.claim]]
text = "Visual management is the placement in plain view of tools, parts and production indicators so status is understood at a glance."
kind = "secondary"
url = "{url}"
sections = "{claim_sections}"
"#
    )
}

fn findings(citation: &str, claim_sections: &str, url: &str) -> Vec<String> {
    let vocab = vocabulary();
    let source = article(citation);
    let dossier_toml = dossier(claim_sections, url);
    let declared: BTreeSet<String> = ["imai-gemba-kaizen".to_owned()].into_iter().collect();
    check_dossier(&LedgerInput {
        slug: "source-attribution",
        research_path: "research/source-attribution.toml",
        article_source: &source,
        dossier_toml: &dossier_toml,
        declared_sources: &declared,
        sources_toml: None,
        vocabulary_sources: &vocab.sources,
        vocabulary_metadata: &vocab.sources_metadata,
    })
    .into_iter()
    .map(|finding| format!("{}: {}", finding.rule, finding.message))
    .collect()
}

#[test]
fn repo_path_section_does_not_cover_source_citation() {
    let blob_url =
        "https://github.com/nonagenticai/conveyor/blob/main/docs/design/GEMBA-WALK-PRESENCE.md";
    let repo_findings = findings(
        "imai-gemba-kaizen, §1 Presence",
        "docs/design/GEMBA-WALK-PRESENCE.md §1 Presence",
        blob_url,
    );
    assert!(
        repo_findings.iter().any(|finding| {
            finding.contains("sources.cited_not_declared")
                && finding.contains("not covered by a dossier section")
        }),
        "a repository-path section claim cannot back an external citation: {repo_findings:?}"
    );

    let lean_url = "https://www.lean.org/lexicon-terms/visual-management/";
    let captured_findings = findings(
        "imai-gemba-kaizen, § Visual Management definition",
        "Visual Management definition",
        lean_url,
    );
    assert!(
        captured_findings.is_empty(),
        "a captured section claim covers the external citation: {captured_findings:?}"
    );
}
