//! #2119 — the report artefacts the audit family produces: the marketing scorecard's PDF,
//! the growth bundle's typed traceable snippets, and the audit video's frames/OCR/vision report.
//!
//! The actions are invoked through the real server; the media executors do not run here, so the
//! enqueued jobs are completed through the store's own record path with a stub result — the same
//! completion `analysis_scan_run.rs` and `jobs_get.rs` perform. The PDF is stored through the
//! public `documents.create` path and downloaded back.

#[path = "support/mod.rs"]
mod support;

use std::collections::BTreeSet;

use base64::Engine as _;
use conveyor_store::runner::{self, ArtefactRow, Inserted, NewRun};
use conveyor_store::{jobs, seed};
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

/// A minimal PDF with the `%PDF-` header the documents allowlist checks.
const PDF: &[u8] = b"%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n2 0 obj<</Type/Pages/Count 0/Kids []>>endobj\ntrailer<</Root 1 0 R>>\n%%EOF\n";

/// A minimal ISO-BMFF-shaped mp4 the documents allowlist accepts (`ftyp` at bytes 4..8).
fn mp4_bytes() -> Vec<u8> {
    let mut bytes = vec![0u8; 32];
    bytes[4..8].copy_from_slice(b"ftyp");
    bytes[8..12].copy_from_slice(b"isom");
    bytes
}

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    running: support::Running,
}

impl Fixture {
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        seed::catalogue(&pg.owner)
            .await
            .expect("the catalogue seed");
        let running = support::Running::start(&pg).await;
        Fixture {
            pg,
            seeded,
            running,
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, TOKEN, input, None, None, None)
            .await
    }

    async fn create_document(&self, title: &str, content_type: &str, bytes: &[u8]) -> String {
        let (status, body) = self
            .invoke(
                "documents.create",
                json!({
                    "title": title,
                    "content_type": content_type,
                    "content_base64": base64::engine::general_purpose::STANDARD.encode(bytes),
                }),
            )
            .await;
        assert_eq!(status, 201, "documents.create {title}: {body}");
        body["output"]["id"]
            .as_str()
            .expect("the created document id")
            .to_owned()
    }

    /// Record a payload result on a job and mark it succeeded — the store's own result path,
    /// as the harness completes an in-process media job.
    async fn complete_payload_job(&self, job_id: Uuid, result: Value) {
        jobs::record_result(&self.pg.runtime, self.seeded.tenant, job_id, result)
            .await
            .expect("the result is recorded on the job");
        sqlx::query("UPDATE job SET status = 'succeeded', updated_at = now() WHERE id = $1")
            .bind(job_id)
            .execute(&self.pg.super_pool)
            .await
            .expect("the job is finished");
    }

    async fn job_payload(&self, job_id: Uuid) -> Value {
        sqlx::query_scalar("SELECT payload FROM job WHERE id = $1")
            .bind(job_id)
            .fetch_one(&self.pg.super_pool)
            .await
            .expect("the job payload")
    }
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn job_id_of(body: &Value) -> Uuid {
    output(body)["job_id"]
        .as_str()
        .unwrap_or_else(|| panic!("no job_id in {body}"))
        .parse::<Uuid>()
        .expect("the job id is a uuid")
}

fn categories_of(report: &Value) -> BTreeSet<String> {
    report["findings"]
        .as_array()
        .unwrap_or_else(|| panic!("findings are an array in {report}"))
        .iter()
        .map(|finding| {
            finding["category"]
                .as_str()
                .expect("a finding category")
                .to_owned()
        })
        .collect()
}

// ── AUD.P3.1 — the marketing scorecard holds one bucket per present category and renders as PDF

/// @verify=AUD.P3.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn marketing_scorecard_buckets_render_as_pdf() {
    let fixture = Fixture::new().await;
    let html = "<html><body>\
        <p style=\"color:#ff0000;font-family:Arial\">In today's fast-paced world, click here.</p>\
        </body></html>";
    let page = fixture
        .create_document("Marketing scorecard page", "text/html", html.as_bytes())
        .await;

    // gather: the brand report
    let (status, brand) = fixture
        .invoke(
            "analyse.brand",
            json!({
                "document_id": page,
                "brand": {"palette": ["#0b5fff"], "typography": ["Inter"]}
            }),
        )
        .await;
    assert_eq!(status, 200, "analyse.brand: {brand}");
    let brand_report = output(&brand).clone();
    assert!(
        !brand_report["findings"]
            .as_array()
            .expect("brand findings")
            .is_empty(),
        "the fixture page misses the declared brand facts: {brand_report}"
    );

    // score: the content report(s), an array
    let (status, content) = fixture
        .invoke("analyse.content", json!({"document_ids": [page]}))
        .await;
    assert_eq!(status, 200, "analyse.content: {content}");
    let content_reports = output(&content).clone();
    assert_eq!(
        content_reports.as_array().map(Vec::len),
        Some(1),
        "one report per page: {content_reports}"
    );
    assert!(
        !content_reports[0]["findings"]
            .as_array()
            .expect("content findings")
            .is_empty(),
        "the fixture page has content findings: {content_reports}"
    );

    // report: merge gather + score reports and render HTML
    let (status, report) = fixture
        .invoke(
            "analyse.report",
            json!({
                "document_id": page,
                "claims": [],
                "reports": [brand_report.clone(), content_reports.clone()],
                "html": true,
            }),
        )
        .await;
    assert_eq!(status, 200, "analyse.report: {report}");
    let report = output(&report).clone();

    // every finding from both supplied reports joined the merged report
    let expected_findings = brand_report["findings"]
        .as_array()
        .expect("brand findings")
        .len()
        + content_reports
            .as_array()
            .expect("content reports")
            .iter()
            .map(|row| row["findings"].as_array().expect("findings").len())
            .sum::<usize>();
    assert_eq!(
        report["findings"]
            .as_array()
            .expect("merged findings")
            .len(),
        expected_findings,
        "the merged report carries every finding: {report}"
    );

    // one bucket per present category
    let mut present = categories_of(&brand_report);
    present.extend(categories_of(&content_reports[0]));
    let buckets = report["scorecard"]["buckets"]
        .as_object()
        .expect("scorecard buckets");
    let bucket_keys: BTreeSet<String> = buckets.keys().cloned().collect();
    assert_eq!(
        bucket_keys, present,
        "one bucket per present category: {report}"
    );
    assert!(
        bucket_keys.contains("brand"),
        "the brand category is present: {bucket_keys:?}"
    );
    assert!(
        buckets.values().all(|value| value.is_number()),
        "every bucket has a numeric score: {buckets:?}"
    );

    // the HTML names the scorecard and findings
    let rendered_html = report["html"]
        .as_str()
        .expect("the report renders HTML when html is requested")
        .to_owned();
    assert!(
        rendered_html.starts_with("<!DOCTYPE html>"),
        "{rendered_html}"
    );
    assert!(rendered_html.contains("Category Scores"), "{rendered_html}");
    assert!(rendered_html.contains("Overall Score"), "{rendered_html}");
    assert!(rendered_html.contains("Brand"), "{rendered_html}");
    assert!(rendered_html.contains("Findings"), "{rendered_html}");

    // pdf: media.render_html enqueues one PDF render for the report HTML
    let (status, rendered) = fixture
        .invoke(
            "media.render_html",
            json!({
                "html": rendered_html.clone(),
                "format": "pdf",
                "name": "marketing-scorecard",
            }),
        )
        .await;
    assert_eq!(status, 200, "media.render_html: {rendered}");
    assert_eq!(output(&rendered)["kind"], "media.render_html", "{rendered}");
    let job_id = job_id_of(&rendered);

    let payload = fixture.job_payload(job_id).await;
    assert_eq!(payload["params"]["format"], "pdf", "{payload}");
    assert_eq!(
        payload["params"]["html"], rendered_html,
        "the job carries the report HTML: {payload}"
    );
    let outputs = payload["outputs"].as_array().expect("declared outputs");
    assert_eq!(outputs.len(), 1, "{payload}");
    assert_eq!(outputs[0]["name"], "marketing-scorecard.pdf", "{payload}");
    assert_eq!(outputs[0]["content_type"], "application/pdf", "{payload}");

    // complete the job with a stub PDF artefact, the way the media harness does
    let claimed = jobs::claim_with(
        &fixture.pg.runtime,
        fixture.seeded.tenant,
        60,
        Some(&["media.render_html"]),
    )
    .await
    .expect("claim the render job")
    .expect("a render_html job is due");
    assert_eq!(claimed.id, job_id);
    let run = runner::begin(
        &fixture.pg.runtime,
        fixture.seeded.tenant,
        &NewRun {
            job_id,
            attempt: 1,
            image: "registry.invalid/conveyor-media-browser:test",
            namespace: "conveyor-runners",
            job_name: "audit-report-render",
            instruction: json!({"schema": "runner/v1", "job_id": job_id, "attempt": 1}),
        },
    )
    .await
    .expect("begin the render attempt")
    .expect("a fresh attempt inserts");
    let result = json!({
        "status": "succeeded",
        "artefacts": [{
            "name": "marketing-scorecard.pdf",
            "sha256": "a".repeat(64),
            "bytes": PDF.len(),
            "content_type": "application/pdf",
        }],
        "outputs": [{"name": "marketing-scorecard.pdf"}]
    });
    assert!(
        runner::record_result(
            &fixture.pg.runtime,
            fixture.seeded.tenant,
            job_id,
            1,
            &result
        )
        .await
        .expect("record the render result")
    );
    assert_eq!(
        runner::insert_artefact(
            &fixture.pg.runtime,
            fixture.seeded.tenant,
            run.id,
            &ArtefactRow {
                name: "marketing-scorecard.pdf".to_owned(),
                sha256: "a".repeat(64),
                bytes: PDF.len() as i64,
                content_type: "application/pdf".to_owned(),
                object_key: format!("{}/jobs/marketing-scorecard.pdf", fixture.seeded.tenant_id),
            },
        )
        .await
        .expect("insert the PDF artefact"),
        Inserted::New
    );
    sqlx::query("UPDATE job SET status = 'succeeded', updated_at = now() WHERE id = $1")
        .bind(job_id)
        .execute(&fixture.pg.super_pool)
        .await
        .expect("finish the render job");

    let (status, job_view) = fixture.invoke("jobs.get", json!({"id": job_id})).await;
    assert_eq!(status, 200, "jobs.get: {job_view}");
    assert_eq!(job_view["output"]["status"], "succeeded", "{job_view}");
    assert_eq!(job_view["output"]["outputs"], result, "{job_view}");
    assert!(
        job_view["output"]["artefacts"]
            .as_array()
            .expect("artefacts")
            .iter()
            .any(|row| {
                row["name"] == "marketing-scorecard.pdf" && row["content_type"] == "application/pdf"
            }),
        "the render job records the PDF artefact: {job_view}"
    );

    // the rendered PDF is stored as a document with content_type application/pdf
    let (status, stored) = fixture
        .invoke(
            "documents.create",
            json!({
                "title": "Marketing scorecard PDF",
                "content_type": "application/pdf",
                "content_base64": base64::engine::general_purpose::STANDARD.encode(PDF),
                "meta": {
                    "job_id": job_id,
                    "action": "media.render_html",
                    "scorecard": report["scorecard"].clone(),
                },
            }),
        )
        .await;
    assert_eq!(status, 201, "documents.create PDF: {stored}");
    assert_eq!(
        output(&stored)["content_type"],
        "application/pdf",
        "{stored}"
    );
    let pdf_id = output(&stored)["id"]
        .as_str()
        .expect("the PDF document id")
        .to_owned();
    let meta: Value =
        sqlx::query_scalar("SELECT meta FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(fixture.seeded.tenant_id)
            .bind(Uuid::parse_str(&pdf_id).expect("pdf uuid"))
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("the stored PDF metadata");
    assert_eq!(meta["content_type"], "application/pdf", "{meta}");
    assert_eq!(meta["job_id"], json!(job_id), "{meta}");
    assert!(
        meta["scorecard"]["buckets"].is_object(),
        "the stored PDF cites the scorecard buckets: {meta}"
    );

    let (status, downloaded) = fixture
        .invoke("documents.download", json!({"id": pdf_id}))
        .await;
    assert_eq!(status, 200, "documents.download: {downloaded}");
    assert_eq!(
        downloaded["output"]["content_type"], "application/pdf",
        "{downloaded}"
    );
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(
            downloaded["output"]["content_base64"]
                .as_str()
                .expect("the base64 bytes"),
        )
        .expect("the PDF bytes decode");
    assert!(
        bytes.starts_with(b"%PDF-"),
        "the stored document is the PDF artefact"
    );

    // no narrated video is produced: no video or recording job was enqueued
    let video_jobs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job
          WHERE tenant_id = $1
            AND kind IN ('media.compile_video', 'media.produce_video', 'media.record_browser',
                         'media.render_timeline', 'media.render_segment', 'media.mux_video',
                         'media.generate_video')",
    )
    .bind(fixture.seeded.tenant_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("count the video jobs");
    assert_eq!(video_jobs, 0, "the marketing scorecard narrates no video");
}

// ── AUD.P4.1 — the growth bundle's snippets are typed and cite the assessment row ─────────

/// @verify=AUD.P4.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn growth_bundle_typed_snippets_cite_assessment_rows() {
    let fixture = Fixture::new().await;
    let html = "<html><body>\
        <p>In today's fast-paced world, click here.</p>\
        </body></html>";
    let page = fixture
        .create_document("Growth bundle page", "text/html", html.as_bytes())
        .await;

    // the completed assessment rows: a site rubric report and a content report
    let (status, assessed) = fixture
        .invoke(
            "analyse.assess",
            json!({
                "document_id": page,
                "url": "https://example.test/",
                "rubric": "site",
            }),
        )
        .await;
    assert_eq!(status, 200, "analyse.assess: {assessed}");
    let assessed = output(&assessed).clone();
    let (status, content) = fixture
        .invoke("analyse.content", json!({"document_ids": [page]}))
        .await;
    assert_eq!(status, 200, "analyse.content: {content}");
    let content = output(&content).clone();

    let (status, report) = fixture
        .invoke(
            "analyse.report",
            json!({
                "document_id": page,
                "claims": [],
                "reports": [assessed, content],
                "snippets": true,
            }),
        )
        .await;
    assert_eq!(status, 200, "analyse.report snippets: {report}");
    let report = output(&report).clone();

    let snippets = report["snippets"]
        .as_array()
        .unwrap_or_else(|| panic!("snippets is an array: {report}"));
    assert!(!snippets.is_empty(), "the bundle has typed snippets");

    let expected_rows: BTreeSet<String> = report["findings"]
        .as_array()
        .expect("merged findings")
        .iter()
        .enumerate()
        .map(|(index, finding)| match finding["check_id"].as_str() {
            Some(check_id) if !check_id.is_empty() => check_id.to_owned(),
            _ => format!(
                "{}#{index}",
                finding["category"].as_str().expect("a finding category")
            ),
        })
        .collect();
    let bucket_keys: BTreeSet<String> = report["scorecard"]["buckets"]
        .as_object()
        .expect("scorecard buckets")
        .keys()
        .cloned()
        .collect();

    let mut kinds = BTreeSet::new();
    let mut cited_rows = BTreeSet::new();
    let mut cited_buckets = BTreeSet::new();
    for snippet in snippets {
        let kind = snippet["kind"]
            .as_str()
            .unwrap_or_else(|| panic!("every snippet is typed: {snippet}"));
        assert!(
            matches!(kind, "finding" | "recommendation" | "scorecard_bucket"),
            "a known snippet kind: {snippet}"
        );
        kinds.insert(kind.to_owned());
        assert!(
            snippet["text"]
                .as_str()
                .is_some_and(|text| !text.trim().is_empty()),
            "every snippet has text: {snippet}"
        );
        let source_row = snippet["source_row"]
            .as_str()
            .unwrap_or_else(|| panic!("every snippet cites its source row: {snippet}"));
        assert!(
            !source_row.is_empty(),
            "the source row citation is not empty: {snippet}"
        );
        assert!(
            snippet["category"]
                .as_str()
                .is_some_and(|category| !category.is_empty()),
            "every snippet carries its category: {snippet}"
        );
        match kind {
            "finding" | "recommendation" => {
                assert!(
                    expected_rows.contains(source_row),
                    "the snippet cites an assessment finding row: {snippet}"
                );
                assert!(
                    snippet["severity"].is_string(),
                    "a finding snippet names its severity: {snippet}"
                );
                cited_rows.insert(source_row.to_owned());
            }
            "scorecard_bucket" => {
                let bucket = source_row
                    .strip_prefix("scorecard.")
                    .unwrap_or_else(|| panic!("a bucket row is scorecard.<bucket>: {snippet}"));
                assert!(
                    bucket_keys.contains(bucket),
                    "the snippet cites a scorecard bucket row: {snippet}"
                );
                assert!(
                    snippet["score"].is_number(),
                    "a bucket snippet carries its score: {snippet}"
                );
                cited_buckets.insert(bucket.to_owned());
            }
            _ => unreachable!(),
        }
    }
    assert_eq!(
        cited_rows, expected_rows,
        "every assessment finding row is cited by at least one snippet"
    );
    assert_eq!(
        cited_buckets, bucket_keys,
        "every scorecard bucket is cited by its typed snippet"
    );
    assert!(
        kinds.contains("finding") && kinds.contains("recommendation"),
        "the pack types findings and recommendations: {kinds:?}"
    );
    assert!(
        kinds.contains("scorecard_bucket"),
        "the pack types the scorecard rows: {kinds:?}"
    );

    // the bundle is stored as a document whose meta carries the typed snippets
    let (status, stored) = fixture
        .invoke(
            "documents.compose",
            json!({
                "title": "Growth bundle snippets",
                "body": "# Growth bundle\n\nTyped snippets with their assessment rows.",
                "meta": report.clone(),
            }),
        )
        .await;
    assert_eq!(status, 201, "documents.compose: {stored}");
    let document_id = output(&stored)["id"]
        .as_str()
        .expect("the bundle document id")
        .to_owned();
    let (body, meta): (Option<String>, Value) =
        sqlx::query_as("SELECT body, meta FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(fixture.seeded.tenant_id)
            .bind(Uuid::parse_str(&document_id).expect("bundle uuid"))
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("the stored bundle document");
    assert!(
        body.is_some_and(|text| !text.is_empty()),
        "the bundle has a body"
    );
    assert_eq!(
        meta["snippets"], report["snippets"],
        "the stored bundle carries the typed snippets: {meta}"
    );

    // without the options the report output is the old `{url, findings, scorecard}` shape
    let (status, plain) = fixture
        .invoke("analyse.report", json!({"document_id": page, "claims": []}))
        .await;
    assert_eq!(status, 200, "plain analyse.report: {plain}");
    let keys: BTreeSet<String> = output(&plain)
        .as_object()
        .expect("the plain report is an object")
        .keys()
        .cloned()
        .collect();
    assert_eq!(
        keys,
        ["url", "findings", "scorecard"]
            .into_iter()
            .map(str::to_owned)
            .collect::<BTreeSet<_>>(),
        "the plain report output is unchanged: {plain}"
    );
}

// ── AUD.P6.1 — frames, OCR text and vision findings become one stored report ─────────────

/// @verify=AUD.P6.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn audit_video_report_names_frames_ocr_and_vision_findings() {
    let fixture = Fixture::new().await;
    let video = fixture
        .create_document("Audit source clip", "video/mp4", &mp4_bytes())
        .await;

    // extract_frames: enqueue the thumbnail executor and complete it with the frame names
    let (status, extracted) = fixture
        .invoke(
            "analyse.extract_frames",
            json!({"video_document": video, "count": 3}),
        )
        .await;
    assert_eq!(status, 200, "analyse.extract_frames: {extracted}");
    let extract_job = job_id_of(&extracted);
    fixture
        .complete_payload_job(
            extract_job,
            json!({
                "input": "clip.mp4",
                "frames": [
                    {"name": "frame-1.png", "offset_s": 0.0},
                    {"name": "frame-2.png", "offset_s": 1.5},
                    {"name": "frame-3.png", "offset_s": 3.0}
                ]
            }),
        )
        .await;
    let (status, extract_view) = fixture.invoke("jobs.get", json!({"id": extract_job})).await;
    assert_eq!(status, 200, "jobs.get extract: {extract_view}");
    let frames = extract_view["output"]["outputs"]["frames"]
        .as_array()
        .expect("the completed extract job carries the frames")
        .clone();

    // media.ocr: enqueue the OCR executor for two frames and complete both results
    let mut ocr_entries = Vec::new();
    for (frame, text) in [
        ("frame-1.png", "Emergency plumber in Leeds"),
        ("frame-2.png", "Burst pipes fixed day and night"),
    ] {
        let (status, ocr) = fixture
            .invoke(
                "media.ocr",
                json!({
                    "documents": {(frame): video},
                    "input": frame,
                }),
            )
            .await;
        assert_eq!(status, 200, "media.ocr {frame}: {ocr}");
        let ocr_job = job_id_of(&ocr);
        fixture
            .complete_payload_job(ocr_job, json!({"input": frame, "text": text}))
            .await;
        let (status, ocr_view) = fixture.invoke("jobs.get", json!({"id": ocr_job})).await;
        assert_eq!(status, 200, "jobs.get ocr: {ocr_view}");
        let recorded = &ocr_view["output"]["outputs"];
        assert_eq!(recorded["text"], text, "{ocr_view}");
        ocr_entries.push(recorded.clone());
    }

    // analyse.video: the measured evidence scores to a vision report
    let (status, vision) = fixture
        .invoke(
            "analyse.video",
            json!({
                "url": "https://example.test/audit.mp4",
                "container": {
                    "duration_s": 4.0,
                    "width": 640,
                    "height": 360,
                    "fps": 20.0,
                    "video_bitrate_kbps": 300.0
                },
                "scenes": [{"start_s": 0.0, "end_s": 4.0, "mean_motion": 0.2}],
                "ocr": [{"at_s": 0.0, "text": "Emergency plumber in Leeds"}],
                "audio": {"loudness_lufs": -30.0, "beat_count": 8},
                "verification": {
                    "passed": false,
                    "criteria": [{"name": "product_visible", "passed": false}]
                }
            }),
        )
        .await;
    assert_eq!(status, 200, "analyse.video: {vision}");
    let vision_report = output(&vision).clone();
    assert!(
        vision_report["findings"]
            .as_array()
            .expect("vision findings")
            .iter()
            .any(|finding| finding["check_id"] == "vid-verification-failed"),
        "the vision report carries the failed verification: {vision_report}"
    );

    // analyse.report: merge the vision report and name the frames and OCR text
    let (status, report) = fixture
        .invoke(
            "analyse.report",
            json!({
                "document_id": video,
                "claims": [],
                "reports": [vision_report.clone()],
                "frames": frames,
                "ocr": ocr_entries,
                "html": true,
            }),
        )
        .await;
    assert_eq!(status, 200, "analyse.report audit video: {report}");
    let report = output(&report).clone();

    let reported_frames = report["frames"]
        .as_array()
        .expect("the report carries the frames")
        .iter()
        .map(|frame| frame["name"].as_str().expect("a frame name"))
        .collect::<Vec<_>>();
    assert_eq!(
        reported_frames.join(","),
        "frame-1.png,frame-2.png,frame-3.png",
        "{report}"
    );
    let reported_ocr = report["ocr"]
        .as_array()
        .expect("the report carries the OCR entries");
    assert_eq!(reported_ocr.len(), 2, "{report}");
    assert_eq!(
        reported_ocr[0]["text"], "Emergency plumber in Leeds",
        "{report}"
    );
    assert_eq!(reported_ocr[0]["frame"], "frame-1.png", "{report}");

    // the vision findings joined the report's findings
    let reported_ids: BTreeSet<String> = report["findings"]
        .as_array()
        .expect("merged findings")
        .iter()
        .filter_map(|finding| finding["check_id"].as_str().map(str::to_owned))
        .collect();
    let vision_ids: BTreeSet<String> = vision_report["findings"]
        .as_array()
        .expect("vision findings")
        .iter()
        .filter_map(|finding| finding["check_id"].as_str().map(str::to_owned))
        .collect();
    assert!(
        vision_ids.is_subset(&reported_ids),
        "every vision finding is named in the report: {vision_ids:?} vs {reported_ids:?}"
    );

    // the report body names the frames, the OCR text and the vision findings
    let markdown = report["markdown"]
        .as_str()
        .expect("the report renders a Markdown body")
        .to_owned();
    for frame in ["frame-1.png", "frame-2.png", "frame-3.png"] {
        assert!(
            markdown.contains(frame),
            "the body names {frame}: {markdown}"
        );
    }
    for text in [
        "Emergency plumber in Leeds",
        "Burst pipes fixed day and night",
    ] {
        assert!(
            markdown.contains(text),
            "the body names the OCR text {text}: {markdown}"
        );
    }
    for finding in vision_report["findings"].as_array().expect("findings") {
        let title = finding["title"].as_str().expect("a finding title");
        assert!(
            markdown.contains(title),
            "the body names the vision finding {title:?}: {markdown}"
        );
    }
    assert!(markdown.contains("product_visible"), "{markdown}");
    assert!(markdown.contains("## Extracted frames"), "{markdown}");
    assert!(markdown.contains("## OCR text"), "{markdown}");

    let html = report["html"]
        .as_str()
        .expect("the report renders HTML")
        .to_owned();
    assert!(html.contains("frame-1.png"), "{html}");
    assert!(html.contains("Emergency plumber in Leeds"), "{html}");
    assert!(html.contains("product_visible"), "{html}");

    // the report is stored as a document, its body and meta naming all three
    let (status, stored) = fixture
        .invoke(
            "documents.compose",
            json!({
                "title": "Video quality audit findings",
                "body": markdown.clone(),
                "meta": report.clone(),
            }),
        )
        .await;
    assert_eq!(status, 201, "documents.compose: {stored}");
    let document_id = output(&stored)["id"]
        .as_str()
        .expect("the audit report document id")
        .to_owned();
    let (body, meta): (Option<String>, Value) =
        sqlx::query_as("SELECT body, meta FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(fixture.seeded.tenant_id)
            .bind(Uuid::parse_str(&document_id).expect("report uuid"))
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("the stored audit report");
    let body = body.expect("the stored report has a body");
    assert!(body.contains("frame-1.png"), "{body}");
    assert!(body.contains("Emergency plumber in Leeds"), "{body}");
    assert!(body.contains("product_visible"), "{body}");
    assert_eq!(
        meta["frames"], report["frames"],
        "the stored report names the frames: {meta}"
    );
    assert_eq!(
        meta["ocr"], report["ocr"],
        "the stored report names the OCR text: {meta}"
    );
    assert!(
        meta["findings"].as_array().is_some_and(|rows| rows
            .iter()
            .any(|row| row["check_id"] == "vid-verification-failed")),
        "the stored report names the vision findings: {meta}"
    );
}
