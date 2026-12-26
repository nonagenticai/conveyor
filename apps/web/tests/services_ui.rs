//! The tenant services screen's pure model (conveyor#3209 P3), exercised host-side without a
//! browser or an API: catalogue grouping, the flat `service_endpoint.set`/`test` action bodies,
//! token preservation/clearing and the probe summary.

use conveyor_web::services_model::{
    Catalogue, PROBE_STATES, ProbeResult, ServiceDraft, ServiceView, can_clear_token, can_save,
    initial_draft, settings_summary, test_input, ui_groups, write_body, write_input,
};
use serde_json::{Value, json};

fn view(service: &str) -> ServiceView {
    ServiceView {
        service: service.to_owned(),
        ..ServiceView::default()
    }
}

/// @verify=TSVC.UI.P3.1 — the screen groups all 18 catalogue services into the four contract groups,
/// in catalogue order, with the data plane last.
#[test]
fn catalogue_groups_are_the_four_contract_groups_in_order() {
    let catalogue = Catalogue::load();
    assert_eq!(catalogue.services.len(), 18);
    assert_eq!(
        catalogue
            .services
            .iter()
            .map(|spec| spec.key.as_str())
            .collect::<Vec<_>>(),
        [
            "llm_small",
            "llm_medium",
            "llm_large",
            "decision_model",
            "embedding",
            "reranker",
            "vlm",
            "ocr",
            "asr",
            "tts",
            "image_gen",
            "video_gen",
            "unlimited_svg",
            "jeveration",
            "docling",
            "media_discovery",
            "strata_rag",
            "strata_ingest",
        ]
    );
    let groups = ui_groups(&catalogue);
    assert_eq!(
        groups.iter().map(|group| group.title).collect::<Vec<_>>(),
        ["LLM tiers", "Decision model", "Models", "Data plane"]
    );
    assert_eq!(
        groups[0]
            .services
            .iter()
            .map(|spec| spec.key.as_str())
            .collect::<Vec<_>>(),
        ["llm_small", "llm_medium", "llm_large"]
    );
    assert_eq!(
        groups[1]
            .services
            .iter()
            .map(|spec| spec.key.as_str())
            .collect::<Vec<_>>(),
        ["decision_model"]
    );
    assert_eq!(
        groups[2]
            .services
            .iter()
            .map(|spec| spec.key.as_str())
            .collect::<Vec<_>>(),
        [
            "embedding",
            "reranker",
            "vlm",
            "ocr",
            "asr",
            "tts",
            "image_gen",
            "video_gen",
            "unlimited_svg",
            "jeveration",
            "docling",
            "media_discovery",
        ]
    );
    assert_eq!(
        groups[3]
            .services
            .iter()
            .map(|spec| spec.key.as_str())
            .collect::<Vec<_>>(),
        ["strata_rag", "strata_ingest"]
    );
    assert_eq!(catalogue.probe_state_definitions.len(), 6);
    for state in PROBE_STATES {
        assert!(
            catalogue.probe_definition(state).is_some(),
            "{state} has a contract definition"
        );
    }
}

/// @verify=TSVC.UI.P3.1 — the decision model defaults to the systemone_jev format and jev-latest model;
/// other services take their first catalogue format and keep stored closed settings.
#[test]
fn initial_draft_applies_contract_defaults_and_stored_values() {
    let catalogue = Catalogue::load();
    let decision = catalogue.spec("decision_model").expect("decision_model");
    let draft = initial_draft(decision, &view("decision_model"));
    assert_eq!(draft.api_format, "systemone_jev");
    assert_eq!(draft.model, "jev-latest");
    assert!(draft.token.is_empty(), "a stored token is never loaded");

    let llm = catalogue.spec("llm_small").expect("llm_small");
    let draft = initial_draft(llm, &view("llm_small"));
    assert_eq!(draft.api_format, "openai_chat");

    let embedding = catalogue.spec("embedding").expect("embedding");
    let stored = ServiceView {
        service: "embedding".to_owned(),
        source: "tenant".to_owned(),
        destination_url: Some("https://embed.example/v1".to_owned()),
        model: Some("embed-1".to_owned()),
        token_present: true,
        settings: Some(json!({ "dimensions": 1024 })),
        ..ServiceView::default()
    };
    let draft = initial_draft(embedding, &stored);
    assert_eq!(draft.destination_url, "https://embed.example/v1");
    assert_eq!(draft.model, "embed-1");
    assert_eq!(
        draft.settings.get("dimensions").map(String::as_str),
        Some("1024")
    );
    assert!(draft.token.is_empty());
    assert_eq!(
        settings_summary(stored.settings.as_ref()),
        "dimensions=1024"
    );
}

/// @verify=TSVC.UI.P3.1 — saving a model service sends the contract write body; a blank token is
/// omitted so the stored token is preserved, and a typed token travels only in the request.
#[test]
fn write_input_uses_contract_body_and_preserves_blank_token() {
    let catalogue = Catalogue::load();
    let llm = catalogue.spec("llm_small").expect("llm_small");
    let draft = ServiceDraft {
        destination_url: " https://provider.example/v1 ".to_owned(),
        provider: "acme".to_owned(),
        api_format: "openai_chat".to_owned(),
        model: "model-name".to_owned(),
        token: "write-only-secret".to_owned(),
        settings: Default::default(),
    };
    assert_eq!(
        write_input(llm, &draft, false),
        json!({
            "service": "llm_small",
            "destination_url": "https://provider.example/v1",
            "provider": "acme",
            "api_format": "openai_chat",
            "model": "model-name",
            "token": "write-only-secret",
        })
    );
    // A blank token is omitted: the stored token is preserved.
    let blank = ServiceDraft {
        token: "   ".to_owned(),
        ..draft.clone()
    };
    let body = write_input(llm, &blank, false);
    assert_eq!(body.get("token"), None);
    assert!(!body.to_string().contains("write-only-secret"));
    // clear_token deletes the stored token and never combines with a token value.
    let cleared = write_input(llm, &draft, true);
    assert_eq!(cleared.get("clear_token"), Some(&Value::Bool(true)));
    assert_eq!(cleared.get("token"), None);
    assert!(!cleared.to_string().contains("write-only-secret"));
}

/// @verify=TSVC.UI.P3.1 — a video provider comes from the closed catalogue values and closed settings
/// are typed (embedding dimensions is an integer); services without a field never receive it.
#[test]
fn write_body_respects_closed_provider_and_settings() {
    let catalogue = Catalogue::load();
    let video = catalogue.spec("video_gen").expect("video_gen");
    assert!(video.provider_is_closed());
    assert_eq!(
        video
            .provider_choices()
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["kling", "runway", "veo", "sora", "seedance"]
    );
    let draft = ServiceDraft {
        destination_url: "https://video.example/v1".to_owned(),
        provider: "runway".to_owned(),
        api_format: "/v1/videos".to_owned(),
        model: "gen-3".to_owned(),
        token: "tok".to_owned(),
        settings: Default::default(),
    };
    let body = write_body(video, &draft, false);
    assert_eq!(body.get("provider"), Some(&json!("runway")));
    assert_eq!(body.get("model"), Some(&json!("gen-3")));
    assert_eq!(body.get("api_format"), Some(&json!("/v1/videos")));

    let embedding = catalogue.spec("embedding").expect("embedding");
    let draft = ServiceDraft {
        destination_url: "https://embed.example/v1".to_owned(),
        provider: "ignored".to_owned(),
        api_format: "openai_embeddings".to_owned(),
        model: "embed-1".to_owned(),
        token: "tok".to_owned(),
        settings: [("dimensions".to_owned(), "1024".to_owned())]
            .into_iter()
            .collect(),
    };
    let input = write_input(embedding, &draft, false);
    assert_eq!(input.get("provider"), None);
    assert_eq!(input.get("settings"), Some(&json!({ "dimensions": 1024 })));
}

/// @verify=TSVC.UI.P3.1 — a strata override requires at least one of destination_url or token; a blank
/// save is refused client-side and the two halves are optional.
#[test]
fn strata_put_requires_an_override_half() {
    let catalogue = Catalogue::load();
    let strata = catalogue.spec("strata_rag").expect("strata_rag");
    assert!(strata.is_strata());
    assert_eq!(
        strata
            .required_any_of
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["destination_url", "token"]
    );
    assert!(!can_save(strata, &ServiceDraft::default()));
    assert!(can_save(
        strata,
        &ServiceDraft {
            destination_url: "https://strata.example/v1".to_owned(),
            ..ServiceDraft::default()
        }
    ));
    assert!(can_save(
        strata,
        &ServiceDraft {
            token: "tok".to_owned(),
            ..ServiceDraft::default()
        }
    ));
    let draft = ServiceDraft {
        destination_url: "https://strata.example/v1".to_owned(),
        api_format: "native".to_owned(),
        ..ServiceDraft::default()
    };
    assert_eq!(
        write_input(strata, &draft, false),
        json!({
            "service": "strata_rag",
            "destination_url": "https://strata.example/v1",
            "api_format": "native",
        })
    );
    // A stored token cannot be cleared from a token-only override with no destination.
    let stored = ServiceView {
        service: "strata_rag".to_owned(),
        source: "tenant".to_owned(),
        token_present: true,
        ..ServiceView::default()
    };
    assert!(!can_clear_token(strata, &stored, &ServiceDraft::default()));
    let with_destination = ServiceDraft {
        destination_url: "https://strata.example/v1".to_owned(),
        ..ServiceDraft::default()
    };
    assert!(can_clear_token(strata, &stored, &with_destination));
    // A model service is unconfigured when absent and needs a destination.
    let embedding = catalogue.spec("embedding").expect("embedding");
    assert_eq!(
        ServiceView::default_for(embedding).source_value(embedding),
        "unconfigured"
    );
    assert!(!can_save(embedding, &ServiceDraft::default()));
}

/// @verify=TSVC.UI.P3.1 — Test sends only draft overrides, omits a blank stored token, and never echoes
/// the draft token in its typed probe result.
#[test]
fn test_input_carries_draft_overrides_without_stored_token() {
    let catalogue = Catalogue::load();
    let tts = catalogue.spec("tts").expect("tts");
    let stored = ServiceView {
        service: "tts".to_owned(),
        source: "tenant".to_owned(),
        destination_url: Some("https://tts.example/v1".to_owned()),
        model: Some("tts-1".to_owned()),
        token_present: true,
        settings: Some(json!({ "voice": "alloy", "language": "en" })),
        ..ServiceView::default()
    };
    let mut draft = initial_draft(tts, &stored);
    assert!(draft.token.is_empty());
    let input = test_input(tts, &draft);
    assert_eq!(input.get("service"), Some(&json!("tts")));
    assert_eq!(input.get("token"), None);
    assert_eq!(input.get("model"), Some(&json!("tts-1")));
    assert_eq!(
        input.get("settings"),
        Some(&json!({ "language": "en", "voice": "alloy" }))
    );

    draft.token = "draft-secret".to_owned();
    draft.destination_url = "https://draft.example/v1".to_owned();
    let input = test_input(tts, &draft);
    assert_eq!(input.get("token"), Some(&json!("draft-secret")));
    assert_eq!(
        input.get("destination_url"),
        Some(&json!("https://draft.example/v1"))
    );

    let probe = ProbeResult::parse(&json!({
        "service": "tts",
        "source": "draft",
        "destination_url": "https://draft.example/v1",
        "state": "reachable",
        "http_status": 200,
        "status_class": "2xx",
        "latency_ms": 42,
        "detail": null,
    }));
    assert_eq!(probe.state, "reachable");
    assert_eq!(probe.source, "draft");
    assert_eq!(probe.http_status, Some(200));
    assert_eq!(probe.latency_ms, Some(42));
    let summary = probe.summary();
    assert!(summary.contains("reachable"), "{summary}");
    assert!(summary.contains("source draft"), "{summary}");
    assert!(summary.contains("HTTP 200"), "{summary}");
    assert!(summary.contains("42 ms"), "{summary}");
    assert!(!summary.contains("draft-secret"));

    let failed = ProbeResult::error("not permitted: tenants:write".to_owned());
    assert_eq!(failed.state, "error");
    assert!(failed.summary().contains("tenants:write"));
}
