//! Acceptance tests for the QC evaluation (issue #1725, S9).

use conveyor_produce::qc::{
    Evidence, Report, Requirements, Severity, Verdict, evaluate, evidence_from_result,
};
use serde_json::json;

fn codes(report: &Report) -> Vec<&str> {
    report
        .findings
        .iter()
        .map(|finding| finding.code.as_str())
        .collect()
}

fn evidence(
    job_id: &str,
    duration_s: Option<f64>,
    width: Option<u32>,
    height: Option<u32>,
    has_audio: Option<bool>,
) -> Evidence {
    Evidence {
        job_id: job_id.to_owned(),
        kind: "render".to_owned(),
        duration_s,
        width,
        height,
        has_audio,
    }
}

#[test]
fn empty_evidence_fails_unavailable() {
    let report = evaluate(&[], &Requirements::default());
    assert_eq!(report.verdict, Verdict::Fail);
    assert_eq!(codes(&report), vec!["evidence_unavailable"]);
    assert_eq!(report.findings[0].severity, Severity::Error);
    assert!(report.findings[0].job_id.is_none());
    assert!(report.evidence.is_empty());
}

#[test]
fn complete_evidence_within_requirements_passes() {
    let requirements = Requirements {
        min_duration_s: Some(10.0),
        max_duration_s: Some(60.0),
        width: Some(1920),
        height: Some(1080),
        require_audio: Some(true),
    };
    let evidence = vec![evidence(
        "job-1",
        Some(30.0),
        Some(1920),
        Some(1080),
        Some(true),
    )];
    let report = evaluate(&evidence, &requirements);
    assert_eq!(report.verdict, Verdict::Pass);
    assert!(report.findings.is_empty());
    assert_eq!(report.evidence, evidence);
}

#[test]
fn every_absent_required_measure_is_not_measured() {
    let requirements = Requirements {
        min_duration_s: Some(10.0),
        max_duration_s: None,
        width: Some(1920),
        height: Some(1080),
        require_audio: Some(true),
    };
    let report = evaluate(&[evidence("job-1", None, None, None, None)], &requirements);
    assert_eq!(report.verdict, Verdict::Fail);
    assert_eq!(codes(&report), vec!["not_measured"; 4]);
    assert!(
        report
            .findings
            .iter()
            .all(|finding| finding.severity == Severity::Error)
    );
    assert!(
        report
            .findings
            .iter()
            .all(|finding| finding.job_id.as_deref() == Some("job-1"))
    );
}

/// @verify=P6.2.1 — a render job below the required minimum is a duration finding.
#[test]
fn duration_outside_bounds_is_reported() {
    let requirements = Requirements {
        min_duration_s: Some(10.0),
        max_duration_s: Some(60.0),
        ..Requirements::default()
    };
    let short = evaluate(
        &[evidence("job-short", Some(5.0), None, None, None)],
        &requirements,
    );
    assert_eq!(short.verdict, Verdict::Fail);
    assert_eq!(codes(&short), vec!["duration_below_min"]);

    let long = evaluate(
        &[evidence("job-long", Some(90.0), None, None, None)],
        &requirements,
    );
    assert_eq!(long.verdict, Verdict::Fail);
    assert_eq!(codes(&long), vec!["duration_above_max"]);
}

#[test]
fn resolution_mismatch_is_reported_per_axis() {
    let requirements = Requirements {
        width: Some(1920),
        height: Some(1080),
        ..Requirements::default()
    };
    let report = evaluate(
        &[evidence("job-1", None, Some(1280), Some(720), None)],
        &requirements,
    );
    assert_eq!(report.verdict, Verdict::Fail);
    assert_eq!(
        codes(&report),
        vec!["resolution_mismatch", "resolution_mismatch"]
    );
}

#[test]
fn absent_audio_fails_when_required() {
    let requirements = Requirements {
        require_audio: Some(true),
        ..Requirements::default()
    };
    let report = evaluate(
        &[evidence("job-1", None, None, None, Some(false))],
        &requirements,
    );
    assert_eq!(report.verdict, Verdict::Fail);
    assert_eq!(codes(&report), vec!["audio_missing"]);
}

#[test]
fn findings_follow_input_order_and_are_deterministic() {
    let requirements = Requirements {
        min_duration_s: Some(10.0),
        ..Requirements::default()
    };
    let evidence = vec![
        evidence("job-a", None, None, None, None),
        evidence("job-b", Some(30.0), None, None, None),
        evidence("job-c", None, None, None, None),
    ];
    let first = evaluate(&evidence, &requirements);
    let second = evaluate(&evidence, &requirements);
    assert_eq!(first, second);
    assert_eq!(codes(&first), vec!["not_measured", "not_measured"]);
    let jobs: Vec<Option<&str>> = first
        .findings
        .iter()
        .map(|finding| finding.job_id.as_deref())
        .collect();
    assert_eq!(jobs, vec![Some("job-a"), Some("job-c")]);
}

#[test]
fn evidence_from_result_reads_top_level_measures() {
    let result = json!({
        "duration_seconds": 12.5,
        "width": 1920,
        "height": 1080,
        "has_audio": true
    });
    let evidence = evidence_from_result("job-7", "render", &result);
    assert_eq!(evidence.job_id, "job-7");
    assert_eq!(evidence.kind, "render");
    assert_eq!(evidence.duration_s, Some(12.5));
    assert_eq!(evidence.width, Some(1920));
    assert_eq!(evidence.height, Some(1080));
    assert_eq!(evidence.has_audio, Some(true));
}

#[test]
fn evidence_from_result_falls_back_to_streams() {
    let result = json!({
        "duration_s": 8.0,
        "streams": [
            { "codec_type": "audio", "codec_name": "aac" },
            { "codec_type": "video", "codec_name": "h264", "width": 640, "height": 360 },
            { "codec_type": "video", "width": 320, "height": 180 }
        ]
    });
    let evidence = evidence_from_result("job-8", "render", &result);
    assert_eq!(evidence.duration_s, Some(8.0));
    assert_eq!(evidence.width, Some(640));
    assert_eq!(evidence.height, Some(360));
    assert_eq!(evidence.has_audio, Some(true));
}

#[test]
fn evidence_from_result_prefers_top_level_measures() {
    let result = json!({
        "width": 1920,
        "height": 1080,
        "streams": [{ "codec_type": "video", "width": 640, "height": 360 }]
    });
    let evidence = evidence_from_result("job-9", "render", &result);
    assert_eq!(evidence.width, Some(1920));
    assert_eq!(evidence.height, Some(1080));
}

#[test]
fn evidence_from_result_honours_explicit_has_audio() {
    let muted = json!({ "has_audio": false, "streams": [{ "codec_type": "audio" }] });
    assert_eq!(
        evidence_from_result("job-1", "render", &muted).has_audio,
        Some(false)
    );
    let voiced = json!({ "has_audio": true, "streams": [] });
    assert_eq!(
        evidence_from_result("job-1", "render", &voiced).has_audio,
        Some(true)
    );
}

#[test]
fn evidence_from_result_leaves_unlisted_measures_unknown() {
    let empty = json!({});
    let evidence = evidence_from_result("job-1", "render", &empty);
    assert_eq!(evidence.duration_s, None);
    assert_eq!(evidence.width, None);
    assert_eq!(evidence.height, None);
    assert_eq!(evidence.has_audio, None);

    // A stream listing that contains no audio stream is evidence of absence, not absence of
    // evidence.
    let video_only = json!({ "streams": [{ "codec_type": "video", "width": 640 }] });
    assert_eq!(
        evidence_from_result("job-1", "render", &video_only).has_audio,
        Some(false)
    );
}

#[test]
fn requirements_deserialise_from_an_empty_object() {
    let requirements: Requirements = serde_json::from_str("{}").unwrap();
    assert_eq!(requirements, Requirements::default());
}

#[test]
fn verdict_and_severity_serialise_lowercase() {
    assert_eq!(serde_json::to_string(&Verdict::Pass).unwrap(), "\"pass\"");
    assert_eq!(serde_json::to_string(&Verdict::Fail).unwrap(), "\"fail\"");
    assert_eq!(
        serde_json::to_string(&Severity::Error).unwrap(),
        "\"error\""
    );
    assert_eq!(
        serde_json::to_string(&Severity::Warning).unwrap(),
        "\"warning\""
    );
}
