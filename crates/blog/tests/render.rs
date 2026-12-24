//! Unit tests for the pure `blog.render` core (R01). The action-level acceptance tests carrying
//! the `@verify=R01.x` tags arrive in the next slice.

use crate::common;

use conveyor_blog::render::{SplicedFigure, render_with_figures};
use conveyor_blog::{
    BLOG_KEYS, Beat, Draft, Question, RenderContract, SITE_KEYS, heading_label_problems,
    manifest_parse, parse_manifest, render, sha256_hex,
};

const CLAIM: &str = "The site consumes one deterministic article shape.";

fn contract() -> RenderContract {
    RenderContract {
        title: "Rendering prose into one article".to_string(),
        description: "Deterministic rendering turns authored prose into the article shape the site consumes, with registered citations, the seven beats in order, and typed refusals.".to_string(),
        claim: CLAIM.to_string(),
        series: "lineage".to_string(),
        audience: "architects".to_string(),
        roles: "architect:primary".to_string(),
        topics: "rendering,contract".to_string(),
        rqs: "rq-1:supports".to_string(),
        evidence: "demonstrated".to_string(),
        sources: "msp-5".to_string(),
        research: "research/rendering-prose.toml".to_string(),
        published: "2026-12-01".to_string(),
        updated: "2026-12-09".to_string(),
        og_slug: "blog-rendering-prose".to_string(),
        share_text: "A deterministic renderer turns prose into the article shape.".to_string(),
        ..RenderContract::default()
    }
}

fn beat(id: &str, prose: &str) -> Beat {
    Beat {
        id: id.to_string(),
        prose: prose.to_string(),
    }
}

fn draft() -> Draft {
    Draft {
        beats: vec![
            beat(
                "claim",
                &format!("{CLAIM} It then explains why that matters."),
            ),
            beat(
                "classical",
                "The classical view treats rendering as a template problem.",
            ),
            beat(
                "transfer",
                "The same shape transfers to every article in the programme.",
            ),
            beat(
                "mechanism",
                "A fixed emitter turns prose into the shape from code.",
            ),
            beat(
                "evidence",
                "The tests show the same input yields the same bytes.",
            ),
            beat(
                "frontier",
                "The frontier is a renderer that refuses rather than guesses.",
            ),
            beat(
                "action",
                "The team adopts one deterministic renderer for every article.",
            ),
        ],
        questions: vec![
            Question {
                question: "What does it emit?".to_string(),
                answer: "The fixed article shape.".to_string(),
            },
            Question {
                question: "Is it deterministic?".to_string(),
                answer: "Yes, byte for byte.".to_string(),
            },
            Question {
                question: "What does it refuse?".to_string(),
                answer: "Malformed drafts, with stable codes.".to_string(),
            },
        ],
    }
}

fn code(error: conveyor_blog::RenderError) -> &'static str {
    error.code()
}

// ── the shape ─────────────────────────────────────────────────────────────────────────

#[test]
fn valid_draft_renders_the_full_shape() {
    let html = render(&contract(), &draft()).expect("a valid render");

    assert!(html.starts_with("<!--build\n"), "manifest block leads");
    assert!(html.contains("<main id=\"main\">"));
    assert!(html.contains("class=\"hero\""));
    assert!(html.contains("class=\"eyebrow\""));
    assert!(html.contains("<p class=\"lede measure\">"));

    for id in [
        "claim",
        "classical",
        "transfer",
        "mechanism",
        "evidence",
        "frontier",
        "action",
    ] {
        assert!(
            html.contains(&format!("<section class=\"block\" id=\"{id}\">")),
            "missing block for {id}"
        );
    }
    assert!(html.contains("<section class=\"block tight\" id=\"questions\">"));

    // The manifest keys appear in the manifest key order (title, desc, then the blog keys).
    let title = html.find("title: ").expect("title key");
    let claim = html.find("claim: ").expect("claim key");
    let og = html.find("og-slug: ").expect("og-slug key");
    assert!(
        title < claim && claim < og,
        "manifest keys keep their order"
    );
}

/// BLOG-SPEC §8.1 / homepage `blog_check.py:heading_label_problems`: every rendered `<h2>` is
/// phrased as the reader's question, none is a bare beat label, and the ported rule agrees.
#[test]
fn rendered_headings_are_reader_questions() {
    let vocabulary = common::vocabulary();
    let html = render(&contract(), &draft()).expect("a valid render");
    let parsed = parse_manifest(&html).expect("the rendered article carries a manifest block");

    let problems = heading_label_problems(&parsed.body, &vocabulary.taxonomy.beat_labels);
    assert!(
        problems.is_empty(),
        "every rendered h2 satisfies the homepage heading rule: {problems:?}"
    );

    let h2s: Vec<&str> = parsed
        .body
        .split("<h2>")
        .skip(1)
        .filter_map(|rest| rest.split("</h2>").next())
        .collect();
    assert_eq!(
        h2s.len(),
        8,
        "seven beats plus the closing questions section"
    );
    for heading in &h2s {
        assert!(
            heading.trim_end().ends_with('?'),
            "the rendered heading is a reader question: {heading:?}"
        );
    }

    // The ported rule catches the template label the old renderer emitted, and accepts a
    // heading that uses label text as a question.
    let label = parsed
        .body
        .replace("<h2>What is the evidence?</h2>", "<h2>The evidence</h2>");
    let found = heading_label_problems(&label, &vocabulary.taxonomy.beat_labels);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("'The evidence'"), "{found:?}");
    let question_label = parsed.body.replace(
        "<h2>What is the evidence?</h2>",
        "<h2>What is still unproven?</h2>",
    );
    assert!(heading_label_problems(&question_label, &vocabulary.taxonomy.beat_labels).is_empty());
}

#[test]
fn citation_marker_becomes_an_exact_span() {
    let mut draft = draft();
    draft.beats[4].prose =
        "The page cites {{cite:msp-5, ch. 4, pp. 61-74}} and the marker is gone.".to_string();

    let html = render(&contract(), &draft).expect("a valid render");

    assert!(html.contains("<span class=\"cite\">(msp-5, ch. 4, pp. 61-74)</span>"));
    assert!(!html.contains("{{cite:"), "the marker must not survive");
}

#[test]
fn blank_lines_split_into_paragraphs() {
    let mut draft = draft();
    draft.beats[1].prose = "First paragraph.\n\nSecond paragraph.".to_string();

    let html = render(&contract(), &draft).expect("a valid render");

    assert!(html.contains("<p>First paragraph.</p>"));
    assert!(html.contains("<p>Second paragraph.</p>"));
}

#[test]
fn ampersands_are_escaped_once() {
    let mut draft = draft();
    draft.beats[1].prose = "Research and development at AT&T.".to_string();

    let html = render(&contract(), &draft).expect("a valid render");

    assert!(html.contains("AT&amp;T"));
    assert!(!html.contains("AT&T"));
}

// ── refusals ──────────────────────────────────────────────────────────────────────────

#[test]
fn missing_beat_is_refused() {
    let mut draft = draft();
    draft.beats.pop();
    assert_eq!(
        code(render(&contract(), &draft).unwrap_err()),
        "beats_missing"
    );
}

#[test]
fn out_of_order_beats_are_refused() {
    let mut draft = draft();
    draft.beats.swap(0, 1);
    assert_eq!(
        code(render(&contract(), &draft).unwrap_err()),
        "beats_out_of_order"
    );
}

#[test]
fn unregistered_citation_is_refused() {
    let mut draft = draft();
    draft.beats[1].prose = "It cites {{cite:missing, ch. 1, pp. 1-2}} here.".to_string();
    assert_eq!(
        code(render(&contract(), &draft).unwrap_err()),
        "citation_unregistered"
    );
}

/// `@verify=BR.5`
#[test]
fn render_strips_claim_markers() {
    let mut draft = draft();
    draft.beats[3].prose =
        "A fixed emitter turns prose into the shape from code. {{claim:c111111111111}}".to_string();
    let html = render(&contract(), &draft).expect("a valid render");
    assert!(
        html.contains("A fixed emitter turns prose into the shape from code."),
        "the visible sentence survives"
    );
    assert!(
        !html.contains("{{claim:"),
        "the claim marker does not survive"
    );
    assert!(
        !html.contains("c111111111111"),
        "the claim id is not published"
    );
}

/// `@verify=B023INT.6` — stripping a claim marker never leaves a stray space before punctuation
/// or a doubled space between words.
#[test]
fn claim_marker_stripping_leaves_no_stray_spaces_before_punctuation() {
    let mut draft = draft();
    draft.beats[2].prose =
        "It eliminates stale state in favour of real-time projection {{claim:cbecad1fb5089}}, and that choice is sound."
            .to_string();
    draft.beats[3].prose =
        "It keeps a single source of truth for presence {{claim:c60140be27d0c}} and still finds that operators do not act faster."
            .to_string();
    draft.beats[4].prose = "A crashed writer leaves a ghost {{claim:ca8a90d863c4b}}.".to_string();
    draft.beats[5].prose =
        "The stream publishes in the same transaction that appends the run's own event {{claim:c60140be27d0c}}."
            .to_string();
    let html = render(&contract(), &draft).expect("a valid render");
    assert!(html.contains("real-time projection, and"), "{html}");
    assert!(html.contains("presence and still"), "{html}");
    assert!(html.contains("leaves a ghost."), "{html}");
    assert!(html.contains("own event."), "{html}");
    for broken in [
        "projection ,",
        "presence  and",
        "ghost .",
        "own event .",
        "{{claim:",
    ] {
        assert!(
            !html.contains(broken),
            "the rendered html carries {broken:?}"
        );
    }
}

#[test]
fn unclosed_claim_marker_is_refused() {
    let mut draft = draft();
    draft.beats[1].prose = "It carries {{claim:c111111111111 and never closes.".to_string();
    assert_eq!(
        code(render(&contract(), &draft).unwrap_err()),
        "claim_marker_unclosed"
    );
}

#[test]
fn unclosed_claim_marker_before_another_marker_is_refused() {
    let mut draft = draft();
    draft.beats[1].prose =
        "It carries {{claim:c111111111111 and then {{cite:msp-5, ch. 4}}.".to_string();
    assert_eq!(
        code(render(&contract(), &draft).unwrap_err()),
        "claim_marker_unclosed"
    );
}

#[test]
fn invalid_claim_marker_placeholder_is_refused() {
    let mut draft = draft();
    draft.beats[1].prose = "It carries {{claim:<stable-id>}} here.".to_string();
    assert_eq!(
        code(render(&contract(), &draft).unwrap_err()),
        "claim_marker_invalid"
    );
}

#[test]
fn unclosed_citation_is_refused() {
    let mut draft = draft();
    draft.beats[1].prose = "It cites {{cite:msp-5, ch. 4 and never closes the marker.".to_string();
    assert_eq!(
        code(render(&contract(), &draft).unwrap_err()),
        "citation_unclosed"
    );
}

#[test]
fn overlong_quotation_is_refused() {
    let mut draft = draft();
    draft.beats[1].prose = "He said \"one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen\" and stopped.".to_string();
    assert_eq!(
        code(render(&contract(), &draft).unwrap_err()),
        "quotation_too_long"
    );
}

#[test]
fn overlong_title_is_refused() {
    let mut contract = contract();
    contract.title = "x".repeat(61);
    assert_eq!(
        code(render(&contract, &draft()).unwrap_err()),
        "title_too_long"
    );
}

#[test]
fn title_with_a_colon_suffix_is_refused() {
    let mut contract = contract();
    contract.title = "Bounded queues: the whole line".to_string();
    assert_eq!(
        code(render(&contract, &draft()).unwrap_err()),
        "title.colon_suffix"
    );
}

#[test]
fn description_out_of_range_is_refused() {
    let mut contract = contract();
    contract.description = "too short".to_string();
    assert_eq!(
        code(render(&contract, &draft()).unwrap_err()),
        "description_out_of_range"
    );
}

#[test]
fn raw_html_in_prose_is_refused() {
    let mut draft = draft();
    draft.beats[1].prose = "This carries <b>bold</b> markup.".to_string();
    assert_eq!(
        code(render(&contract(), &draft).unwrap_err()),
        "raw_html_in_prose"
    );
}

/// @verify=BRH.1
#[test]
fn plain_angle_bracket_prose_is_escaped_not_refused() {
    let mut draft = draft();
    draft.beats[3].prose = "The stream publishes one tenant-wide topic presence:<tenant> on \
        every run transition. A threshold is 60s < 90s and 90s > 60s; a<b needs no spaces; \
        an expression a <b and c> d is prose; see <https://example.com/guide> or \
        <ops@example.com>."
        .to_string();
    draft.questions[0].answer = "The question topic is presence:<tenant>.".to_string();

    let html = render(&contract(), &draft).expect("plain angle-bracket prose renders");

    assert!(
        html.contains("presence:&lt;tenant&gt;"),
        "the topic identifier is escaped, not refused: {html}"
    );
    assert!(
        html.contains("The question topic is presence:&lt;tenant&gt;"),
        "the answer's topic identifier is escaped: {html}"
    );
    assert!(
        html.contains("60s &lt; 90s"),
        "the less-than comparison is escaped"
    );
    assert!(
        html.contains("90s &gt; 60s"),
        "the greater-than comparison is escaped"
    );
    assert!(
        html.contains("a&lt;b needs no spaces"),
        "an unspaced comparison is escaped"
    );
    assert!(
        html.contains("a &lt;b and c&gt; d is prose"),
        "a spaced comparison naming a tag-like word is escaped"
    );
    assert!(
        html.contains("&lt;https://example.com/guide&gt;"),
        "the angle-bracket URL is escaped"
    );
    assert!(
        html.contains("&lt;ops@example.com&gt;"),
        "the angle-bracket email is escaped"
    );
    assert!(
        !html.contains("presence:<tenant>"),
        "no unescaped angle-bracket prose reaches the article body"
    );
}

/// @verify=BRH.3
#[test]
fn genuine_raw_html_markup_is_still_refused() {
    let samples = [
        "This carries <b>bold</b> markup.",
        "This carries <B>bold</B> markup.",
        "This carries <em>italic</em> markup.",
        "A <a href=\"https://example.com\">link</a>.",
        "A <table><tr><td>cell</td></tr></table>.",
        "A <div hidden>hidden</div> attribute.",
        "A <input disabled class=\"field\"> element.",
        "A line break <br> here.",
        "A self-closing break <br/> here.",
        "A <script>alert(1)</script> payload.",
        "An <img src=\"x.png\" alt=\"x\"> image.",
        "A closing </div> tag.",
        "An HTML comment <!-- hidden --> here.",
        "A declaration <!DOCTYPE html> here.",
        "A <span class=\"cite\">(msp-5)</span> span.",
    ];
    for sample in samples {
        let mut with_markup = draft();
        with_markup.beats[1].prose = sample.to_string();
        let error = render(&contract(), &with_markup).expect_err(sample);
        assert_eq!(code(error), "raw_html_in_prose", "{sample}");
    }

    let mut in_answer = draft();
    in_answer.questions[0].answer = "An answer carrying <em>markup</em>.".to_string();
    assert_eq!(
        code(render(&contract(), &in_answer).unwrap_err()),
        "raw_html_in_prose"
    );

    let mut in_claim = contract();
    in_claim.claim = "A claim carrying <b>markup</b>.".to_string();
    let mut lede = draft();
    lede.beats[0].prose = format!("{} It then explains why that matters.", in_claim.claim);
    assert_eq!(
        code(render(&in_claim, &lede).unwrap_err()),
        "raw_html_in_prose"
    );
}

#[test]
fn claim_absent_from_the_lede_is_refused() {
    let mut contract = contract();
    contract.claim = "A claim that the prose never repeats.".to_string();
    assert_eq!(
        code(render(&contract, &draft()).unwrap_err()),
        "claim_absent_from_lede"
    );
}

#[test]
fn too_few_questions_is_refused() {
    let mut draft = draft();
    draft.questions.truncate(2);
    assert_eq!(
        code(render(&contract(), &draft).unwrap_err()),
        "questions_out_of_range"
    );
}

#[test]
fn too_many_questions_is_refused() {
    let mut draft = draft();
    while draft.questions.len() < 6 {
        draft.questions.push(Question {
            question: "Another question?".to_string(),
            answer: "Another answer.".to_string(),
        });
    }
    assert_eq!(
        code(render(&contract(), &draft).unwrap_err()),
        "questions_out_of_range"
    );
}

#[test]
fn empty_prose_is_refused() {
    let mut draft = draft();
    draft.beats[1].prose = "   \n\n  ".to_string();
    assert_eq!(
        code(render(&contract(), &draft).unwrap_err()),
        "empty_prose"
    );
}

// ── the manifest contract (`scripts/blog_check.py`) ───────────────────────────────────

#[test]
fn rendered_manifest_carries_every_required_key_in_checker_form() {
    let contract = contract();
    let html = render(&contract, &draft()).expect("a valid render");
    let parsed = parse_manifest(&html).expect("the rendered article carries a manifest block");

    // `research-exempt` is a known but conditional key: the renderer emits `research:` and must
    // never emit an exemption (the exemption list is a reviewed constant, not an author field).
    for key in SITE_KEYS
        .iter()
        .chain(BLOG_KEYS.iter().filter(|key| **key != "research-exempt"))
    {
        assert!(
            parsed.fields.contains_key(*key),
            "the rendered manifest misses the known key {key:?}"
        );
    }
    assert!(
        !parsed.fields.contains_key("research-exempt"),
        "the renderer must not emit research-exempt"
    );
    assert_eq!(
        parsed.fields["desc"],
        format!(
            r#"<meta name="description" content="{}">"#,
            contract.description
        ),
        "desc is emitted as the full meta tag the checker requires"
    );
    assert_eq!(
        parsed.fields["research"], "research/rendering-prose.toml",
        "research names the article's dossier path"
    );
    assert_eq!(parsed.fields["og-slug"], "blog-rendering-prose");
    assert_eq!(
        parsed.fields["robots"],
        conveyor_blog::render::DEFAULT_ROBOTS
    );
    assert_eq!(parsed.fields["mode"], "standard");

    let report = manifest_parse("rendering-prose", &html);
    assert!(
        report.findings.is_empty(),
        "the rendered manifest has no unknown or missing key: {:?}",
        report.findings
    );
}

#[test]
fn missing_research_is_refused() {
    let mut contract = contract();
    contract.research = String::new();
    assert_eq!(
        code(render(&contract, &draft()).unwrap_err()),
        "research_invalid"
    );

    let mut outside = contract;
    outside.research = "docs/blog/research/rendering-prose.toml".to_string();
    assert_eq!(
        code(render(&outside, &draft()).unwrap_err()),
        "research_invalid"
    );
}

#[test]
fn short_title_is_refused() {
    let mut contract = contract();
    contract.title = "Too".to_string();
    assert_eq!(
        code(render(&contract, &draft()).unwrap_err()),
        "title_too_short"
    );
}

#[test]
fn description_with_a_quote_or_newline_is_refused() {
    let mut quoted = contract();
    quoted.description = format!("{} \"q\" {}", "x".repeat(55), "y".repeat(55));
    assert_eq!(
        code(render(&quoted, &draft()).unwrap_err()),
        "description_invalid"
    );

    let mut newline = contract();
    newline.description = format!("{}\n{}", "x".repeat(60), "y".repeat(60));
    assert_eq!(
        code(render(&newline, &draft()).unwrap_err()),
        "description_invalid"
    );
}

#[test]
fn invalid_share_text_is_refused() {
    let mut long = contract();
    long.share_text = "x".repeat(201);
    assert_eq!(
        code(render(&long, &draft()).unwrap_err()),
        "share_text_too_long"
    );

    let mut tags = contract();
    tags.share_text = "One #two #three #four".to_string();
    assert_eq!(
        code(render(&tags, &draft()).unwrap_err()),
        "share_text_hashtags"
    );

    let mut selfref = contract();
    selfref.share_text = "This article explains the renderer.".to_string();
    assert_eq!(
        code(render(&selfref, &draft()).unwrap_err()),
        "share_text_self_reference"
    );
}

/// `@verify=PUBLISHMETA.3` — a paraphrased share text is replaced by a verbatim sentence from
/// the article (the contract claim repeated in the lede), keeping up to two hashtags within cap.
#[test]
fn share_text_paraphrase_is_replaced_by_verbatim_article_sentence() {
    let mut paraphrase = contract();
    paraphrase.share_text =
        "A renderer turns authored prose into one fixed shape. #rendering #contract".to_string();
    let draft = draft();
    assert!(
        !draft
            .beats
            .iter()
            .any(|beat| beat.prose.contains(paraphrase.share_text.as_str())),
        "the fixture share text is a paraphrase, not an article sentence"
    );

    let html = render(&paraphrase, &draft).expect("a valid render");
    let parsed = parse_manifest(&html).expect("the rendered article carries a manifest");
    let share = &parsed.fields["share-text"];
    assert_eq!(
        share,
        &format!("{} #rendering #contract", CLAIM),
        "share-text carries the verbatim claim sentence plus its hashtags"
    );
    assert!(share.chars().count() <= 200);
    assert!(
        share.contains(CLAIM),
        "the claim is verbatim in the article"
    );
    let report = manifest_parse("rendering-prose", &html);
    assert!(
        !report
            .findings
            .iter()
            .any(|finding| finding.rule.starts_with("share")),
        "the normalised share text satisfies the manifest contract: {:?}",
        report.findings
    );
}

/// `@verify=PUBLISHMETA.4` — a share text that already quotes an article sentence is preserved,
/// while invalid share text is still refused.
#[test]
fn verbatim_share_text_is_preserved() {
    let mut verbatim = contract();
    verbatim.share_text =
        "The classical view treats rendering as a template problem. #rendering".to_string();
    let html = render(&verbatim, &draft()).expect("a valid render");
    let parsed = parse_manifest(&html).expect("the rendered article carries a manifest");
    assert_eq!(
        parsed.fields["share-text"], verbatim.share_text,
        "a share text that is already an article sentence is preserved"
    );

    let mut long = contract();
    long.share_text = "x".repeat(201);
    assert_eq!(
        code(render(&long, &draft()).unwrap_err()),
        "share_text_too_long"
    );

    let mut tags = contract();
    tags.share_text = "One #two #three #four".to_string();
    assert_eq!(
        code(render(&tags, &draft()).unwrap_err()),
        "share_text_hashtags"
    );

    let mut selfref = contract();
    selfref.share_text = "This article explains the renderer.".to_string();
    assert_eq!(
        code(render(&selfref, &draft()).unwrap_err()),
        "share_text_self_reference"
    );
}

#[test]
fn invalid_claim_shape_is_refused() {
    let mut long = contract();
    long.claim = format!("{} end.", "word ".repeat(40));
    let mut long_draft = draft();
    long_draft.beats[0].prose = format!("{} Extra.", long.claim);
    assert_eq!(
        code(render(&long, &long_draft).unwrap_err()),
        "claim_too_long"
    );

    let mut two = contract();
    two.claim = "The first sentence. The second sentence.".to_string();
    let mut two_draft = draft();
    two_draft.beats[0].prose = two.claim.clone();
    assert_eq!(
        code(render(&two, &two_draft).unwrap_err()),
        "claim_sentences"
    );
}

#[test]
fn invalid_script_basename_is_refused() {
    let mut contract = contract();
    contract.scripts = "/assets/js/blog-filter.js".to_string();
    assert_eq!(
        code(render(&contract, &draft()).unwrap_err()),
        "scripts_invalid"
    );
}

// ── determinism ──────────────────────────────────────────────────────────────────────

#[test]
fn render_is_byte_identical_across_runs() {
    let contract = contract();
    let draft = draft();

    let first = render(&contract, &draft).expect("first render");
    let second = render(&contract, &draft).expect("second render");

    assert_eq!(first, second);
    assert_eq!(sha256_hex(first.as_bytes()), sha256_hex(second.as_bytes()));
}

// ── figures ──────────────────────────────────────────────────────────────────────────

const FIGURE_MARKUP: &str = "<svg viewBox=\"0 0 10 10\"></svg>";

fn figure(id: &str, beat: &str, alt: &str) -> SplicedFigure {
    SplicedFigure {
        id: id.to_string(),
        beat: beat.to_string(),
        alt: alt.to_string(),
        markup: FIGURE_MARKUP.to_string(),
    }
}

fn mechanism_with(marker: &str) -> Draft {
    let mut d = draft();
    d.beats[3].prose = format!("A fixed emitter turns prose into the shape from code. {marker}");
    d
}

#[test]
fn figure_splices_into_its_beat() {
    let draft = mechanism_with("{{figure:fig-mechanism}}");
    let figures = vec![figure(
        "fig-mechanism",
        "mechanism",
        "A diagram of the emitter.",
    )];

    let html = render_with_figures(&contract(), &draft, &figures).expect("a valid render");

    let element = format!(
        "<figure class=\"figure\" id=\"fig-mechanism\"><figcaption><span class=\"figure-kind\">Figure</span> <span class=\"figure-alt\">A diagram of the emitter.</span></figcaption>{FIGURE_MARKUP}</figure>"
    );
    assert!(
        html.contains(&element),
        "the exact figure element is emitted with the markup verbatim and the alt escaped"
    );
    assert!(!html.contains("{{figure:"), "the marker must not survive");

    let mechanism = html
        .find("<section class=\"block\" id=\"mechanism\">")
        .expect("mechanism section");
    let element_at = html.find(element.as_str()).expect("the figure element");
    let evidence = html
        .find("<section class=\"block\" id=\"evidence\">")
        .expect("evidence section");
    assert!(
        mechanism < element_at && element_at < evidence,
        "the splice sits in the mechanism beat"
    );
}

#[test]
fn figure_marker_in_the_wrong_beat_is_refused() {
    let draft = mechanism_with("{{figure:fig-mechanism}}");
    let figures = vec![figure("fig-mechanism", "evidence", "A diagram.")];

    assert_eq!(
        code(render_with_figures(&contract(), &draft, &figures).unwrap_err()),
        "figure_unassigned"
    );
}

#[test]
fn unknown_figure_id_is_refused() {
    let draft = mechanism_with("{{figure:missing}}");
    let figures = vec![figure("fig-mechanism", "mechanism", "A diagram.")];

    assert_eq!(
        code(render_with_figures(&contract(), &draft, &figures).unwrap_err()),
        "figure_unknown"
    );
}

#[test]
fn unreferenced_figure_is_refused() {
    let draft = mechanism_with("No marker in this prose.");
    let figures = vec![figure("fig-mechanism", "mechanism", "A diagram.")];

    assert_eq!(
        code(render_with_figures(&contract(), &draft, &figures).unwrap_err()),
        "figure_unreferenced"
    );
}

#[test]
fn unclosed_figure_marker_is_refused() {
    let draft = mechanism_with("{{figure:fig-mechanism");
    let figures = vec![figure("fig-mechanism", "mechanism", "A diagram.")];

    assert_eq!(
        code(render_with_figures(&contract(), &draft, &figures).unwrap_err()),
        "figure_marker_survives"
    );
}

#[test]
fn figures_are_emitted_in_marker_order_deterministically() {
    let draft = mechanism_with("The mechanism carries {{figure:fig-b}} and then {{figure:fig-a}}.");
    let figures = vec![
        figure("fig-a", "mechanism", "The first diagram."),
        figure("fig-b", "mechanism", "The second diagram."),
    ];

    let first = render_with_figures(&contract(), &draft, &figures).expect("first render");
    let second = render_with_figures(&contract(), &draft, &figures).expect("second render");

    assert_eq!(first, second);
    assert_eq!(sha256_hex(first.as_bytes()), sha256_hex(second.as_bytes()));

    let b = first.find("id=\"fig-b\"").expect("fig-b");
    let a = first.find("id=\"fig-a\"").expect("fig-a");
    assert!(
        b < a,
        "marker order decides emission order, not the order of the figures slice"
    );
}
