//! #2738 F1 (P2) — `produce.film_timeline`: chapters resolve against slides, take marks and
//! stills, and an unresolvable reference is refused naming the chapter and key.
//!
//! Transport-free: the action above the pure module fetches the documents and stores the resolved
//! timeline; the refusals prove nothing is stored when a chapter cannot be compiled.

use conveyor_produce::film_timeline::{
    self, ChapterInput, ChapterKind, Mark, MarksDocument, Point, StillInput, TakeInput,
    TimelineError,
};

fn take(name: &str, marks: &[(&str, f64)], end_seconds: Option<f64>) -> TakeInput {
    TakeInput {
        name: name.to_owned(),
        marks: MarksDocument {
            marks: marks
                .iter()
                .map(|&(key, at_seconds)| Mark {
                    key: key.to_owned(),
                    at_seconds,
                })
                .collect(),
            end_seconds,
        },
        document: None,
    }
}

fn takes() -> Vec<TakeInput> {
    vec![
        take(
            "part-a",
            &[
                ("B1", 0.0),
                ("B2", 8.0),
                ("B3", 18.0),
                ("B4", 26.0),
                ("B5", 42.0),
                ("B6", 50.0),
                ("B7", 59.0),
                ("B8", 67.0),
            ],
            Some(75.0),
        ),
        take(
            "part-p",
            &[
                ("P0", 0.0),
                ("P0b", 0.5),
                ("P1", 1.0),
                ("P2", 2.0),
                ("P3", 3.0),
                ("P4", 4.0),
                ("P5", 5.0),
                ("P6", 6.0),
            ],
            Some(7.0),
        ),
    ]
}

fn slides() -> Vec<String> {
    vec!["S01".to_owned(), "S02".to_owned()]
}

fn stills() -> Vec<StillInput> {
    vec![StillInput {
        key: "B6".to_owned(),
        document: "doc-b6".to_owned(),
    }]
}

fn clip(key: &str, source: &str, start: Point, end: Point) -> ChapterInput {
    ChapterInput {
        key: key.to_owned(),
        kind: ChapterKind::Clip,
        slide: None,
        source: Some(source.to_owned()),
        start: Some(start),
        end: Some(end),
        image: None,
        narration_key: None,
        seconds: None,
        marks: Vec::new(),
        captions: None,
    }
}

// @verify=FST-2.2
#[test]
fn unknown_mark_and_empty_range_are_refused() {
    // An unknown mark key is refused naming the chapter key and the mark.
    let chapters = vec![clip(
        "B1",
        "part-a",
        Point::Text("mark:NOPE".to_owned()),
        Point::Text("mark:B2".to_owned()),
    )];
    let error = film_timeline::compile(&slides(), &takes(), &stills(), &chapters, None)
        .expect_err("mark:NOPE is not a mark of part-a");
    assert_eq!(error.code(), "unknown_mark");
    assert_eq!(error.field(), "chapters[0].start");
    match &error {
        TimelineError::UnknownMark {
            key, mark, take, ..
        } => {
            assert_eq!(key, "B1");
            assert_eq!(mark, "mark:NOPE");
            assert_eq!(take, "part-a");
        }
        other => panic!("expected an unknown-mark refusal, got {other:?}"),
    }
    let text = error.to_string();
    assert!(
        text.contains("B1") && text.contains("NOPE"),
        "the refusal names the chapter and mark: {text}"
    );

    // A reversed range (end mark precedes start mark) is refused naming the chapter and marks.
    let chapters = vec![clip(
        "B1",
        "part-a",
        Point::Text("mark:B2".to_owned()),
        Point::Text("mark:B1".to_owned()),
    )];
    let error = film_timeline::compile(&slides(), &takes(), &stills(), &chapters, None)
        .expect_err("mark:B1 (0s) precedes mark:B2 (8s)");
    assert_eq!(error.code(), "reversed_range");
    assert_eq!(error.field(), "chapters[0].end");
    match &error {
        TimelineError::ReversedRange {
            key,
            start_seconds,
            end_seconds,
            ..
        } => {
            assert_eq!(key, "B1");
            assert_eq!(*start_seconds, 8.0);
            assert_eq!(*end_seconds, 0.0);
        }
        other => panic!("expected a reversed-range refusal, got {other:?}"),
    }
    let text = error.to_string();
    assert!(
        text.contains("mark:B1") && text.contains("mark:B2"),
        "the refusal names both marks: {text}"
    );

    // An empty range (both ends resolve to the same mark) is refused too.
    let chapters = vec![clip(
        "B1",
        "part-a",
        Point::Text("mark:B1".to_owned()),
        Point::Text("mark:B1".to_owned()),
    )];
    let error = film_timeline::compile(&slides(), &takes(), &stills(), &chapters, None)
        .expect_err("start and end resolve to the same mark");
    assert_eq!(error.code(), "empty_range");
    assert_eq!(error.field(), "chapters[0].end");
    let text = error.to_string();
    assert!(
        text.contains("B1") && text.contains("mark:B1"),
        "the refusal names the chapter and mark: {text}"
    );
}

// @verify=FST-2.3
#[test]
fn duplicate_keys_and_unknown_slides_are_refused() {
    // A chapter list naming key B1 twice is refused on the second occurrence.
    let chapters = vec![
        clip(
            "B1",
            "part-a",
            Point::Text("mark:B1".to_owned()),
            Point::Text("mark:B2".to_owned()),
        ),
        clip(
            "B1",
            "part-a",
            Point::Text("mark:B2".to_owned()),
            Point::Text("mark:B3".to_owned()),
        ),
    ];
    let error = film_timeline::compile(&slides(), &takes(), &stills(), &chapters, None)
        .expect_err("B1 is repeated");
    assert_eq!(error.code(), "duplicate_key");
    assert_eq!(error.field(), "chapters[1].key");
    match &error {
        TimelineError::DuplicateKey { index, key } => {
            assert_eq!(*index, 1);
            assert_eq!(key, "B1");
        }
        other => panic!("expected a duplicate-key refusal, got {other:?}"),
    }
    assert!(error.to_string().contains("B1"), "{error}");

    // A slide chapter naming a slide outside the slide set is refused.
    let chapters = vec![ChapterInput {
        key: "S99".to_owned(),
        kind: ChapterKind::Slide,
        slide: Some("S99".to_owned()),
        source: None,
        start: None,
        end: None,
        image: None,
        narration_key: None,
        seconds: None,
        marks: Vec::new(),
        captions: None,
    }];
    let error = film_timeline::compile(&slides(), &takes(), &stills(), &chapters, None)
        .expect_err("S99 is not in the slide set");
    assert_eq!(error.code(), "unknown_slide");
    assert_eq!(error.field(), "chapters[0].slide");
    match &error {
        TimelineError::UnknownSlide { key, slide, .. } => {
            assert_eq!(key, "S99");
            assert_eq!(slide, "S99");
        }
        other => panic!("expected an unknown-slide refusal, got {other:?}"),
    }
    assert!(error.to_string().contains("S99"), "{error}");
}

/// Resolved chapters carry their duration (`seconds`) and a clip chapter carries its take's
/// `clip_document`: clip seconds are the resolved range length, slide/still seconds are the
/// caller's authored duration.
#[test]
fn resolved_chapters_carry_seconds_and_clip_document() {
    let clip_doc = "11111111-1111-7111-8111-111111111111";
    let takes = vec![TakeInput {
        name: "part-a".to_owned(),
        marks: MarksDocument {
            marks: vec![
                Mark {
                    key: "B1".to_owned(),
                    at_seconds: 0.0,
                },
                Mark {
                    key: "B2".to_owned(),
                    at_seconds: 8.0,
                },
            ],
            end_seconds: Some(10.0),
        },
        document: Some(clip_doc.to_owned()),
    }];
    let chapters = vec![
        ChapterInput {
            key: "S01".to_owned(),
            kind: ChapterKind::Slide,
            slide: Some("S01".to_owned()),
            source: None,
            start: None,
            end: None,
            image: None,
            narration_key: None,
            seconds: Some(4.0),
            marks: Vec::new(),
            captions: None,
        },
        ChapterInput {
            key: "B1".to_owned(),
            kind: ChapterKind::Clip,
            slide: None,
            source: Some("part-a".to_owned()),
            start: Some(Point::Text("mark:B1".to_owned())),
            end: Some(Point::Text("mark:B2".to_owned())),
            image: None,
            narration_key: None,
            seconds: None,
            marks: Vec::new(),
            captions: None,
        },
        ChapterInput {
            key: "B6".to_owned(),
            kind: ChapterKind::Still,
            slide: None,
            source: None,
            start: None,
            end: None,
            image: Some("B6".to_owned()),
            narration_key: None,
            seconds: Some(2.5),
            marks: Vec::new(),
            captions: None,
        },
    ];
    let resolved =
        film_timeline::compile(&slides(), &takes, &stills(), &chapters, None).expect("compiles");
    assert_eq!(resolved.len(), 3);
    assert_eq!(resolved[0].seconds, Some(4.0), "slide duration carried");
    assert_eq!(resolved[1].seconds, Some(8.0), "clip seconds = end - start");
    assert_eq!(
        resolved[1].clip_document.as_deref(),
        Some(clip_doc),
        "the take's document rides on the clip chapter"
    );
    assert!(resolved[0].clip_document.is_none());
    assert_eq!(resolved[2].seconds, Some(2.5), "still duration carried");
    assert!(resolved[2].clip_document.is_none());

    // A non-positive authored duration is refused by field.
    let mut invalid = chapters;
    invalid[0].seconds = Some(0.0);
    let error = film_timeline::compile(&slides(), &takes, &stills(), &invalid, None)
        .expect_err("zero seconds is refused");
    assert_eq!(error.code(), "invalid_seconds");
    assert_eq!(error.field(), "chapters[0].seconds");
}
