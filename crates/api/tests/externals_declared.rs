//! S09 §7 (d, f): every external call is a DECLARED action, and the worker surface is read-only.
//!
//! Two properties, both checked against the registry rather than against a service (which may be down, and whose
//! unavailability must never be the reason a rule is not tested):
//!
//! - **No ad-hoc HTTP inside the actions crate.** A handler that calls a service directly bypasses the
//!   timeout, the breaker, the idempotency claim and the audit row — so `crates/actions/src` is scanned
//!   for one, and the only permitted files are the declared transports below. This test is the
//!   actions-crate half of property f; the WORKSPACE-wide half (auth, api, server and every app) is
//!   `scripts/check-egress.py --check`, run by `scripts/ci/gate.sh`, because this file's scan scope
//!   never included those trees (v1-s09-1 measured exactly that gap).
//! - **A display never writes.** `workers.*`, `providers.*`, `artifacts.*`, `billing.*` and
//!   `retrieval.*` must all be `effect = read`. Absorption by accretion (S09 trap 4) starts with one
//!   write. Since #450 the first four are internal reads of conveyor state; the rule is unchanged.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Every `.rs` under `crates/actions/src`, recursively.
fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn no_handler_calls_a_service_directly() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .join("actions/src");
    let mut files = Vec::new();
    rust_files(&root, &mut files);
    assert!(
        !files.is_empty(),
        "the scan found no sources under {root:?}"
    );

    // The complete allowlist of files that may speak HTTP. Each is a TRANSPORT with its own delivery machinery,
    // not an external action call:
    //   * `invoke.rs`    — the engine's external executor (timeout + breaker + idempotency + audit).
    //   * `webhooks.rs`  — S05's outbound webhook delivery: the retry/backoff lives in `delivery`, not here.
    //   * `channels.rs`  — S06's Telegram Bot API send: the same delivery drainer owns its retries.
    //   * `ingest.rs`    — S09's `strata_ingest` handoff behind `documents.ingest`. It is a transport and not a
    //     `HandlerRef::External` action because the job id it returns becomes a `document` column, which no
    //     passthrough could write. Added 2026-11-08.
    //   * `strata.rs`    — S15's `strata_rag` retrieval transport behind `knowledge.query` (and the capability
    //     readiness probe). Same shape as `ingest.rs`: the handler resolves the tenant's sealed token and the
    //     transport owns its own timeout, error mapping and degradation (`knowledge_degraded`). It was missing
    //     from this exactly-compared list, which made the workspace suite red until 2026-11-09.
    //   * `webhook.rs`   — S06d's generic connector transport. The delivery worker owns its retries,
    //     backoff and terminal state; the same shape as `channels.rs`, and the adapter never runs as
    //     a `HandlerRef::External` action.
    //   * `github.rs`   — #70's publish transport behind the `publish.design` worker job. The job owns
    //     the attempt/dead-letter and records the PR result; no action handler calls it, and the token
    //     is opened only inside the job. Added 2026-11-13.
    //   * `youtube.rs`  — #182's Google OAuth token exchange behind `youtube.connect`. The actions
    //     depend on the `YouTubeProvider` trait; this file is the one transport, it owns its own
    //     timeout and it never reads an error body. Added 2026-11-16.
    //   * `compose.rs` — the production family's one model transport behind `produce.script`,
    //     `produce.brief` and `produce.storyboard` (#163, #1725 P7): each action's model call is one
    //     leg of a composition whose other legs (shot identity, the brief's floor, the storyboard's
    //     binding) are local, which no `HandlerRef::External` passthrough can express. Same shape as
    //     `ingest.rs`; the transport owns its timeout and error mapping. Renamed from `produce.rs`
    //     when the family became a module directory, 2026-12-07.
    //   * `convert.rs` — T16's prose-SOP converter behind `procedures.ingest_sop`: the model call
    //     is one leg of a composition whose other legs (the source asset, the draft SOP, the
    //     derived process and its PDDL validation) are local and transactional, which no
    //     `HandlerRef::External` passthrough can express. Same shape as `produce.rs`; the transport
    //     owns its own timeout and error mapping and reads no credential. Added 2026-11-19.
    //   * `toolkits/probe.rs` — T14's `tools.probe`: the destination's health path is DATA on the
    //     published toolkit version (`meta.health_path`), so no `HandlerRef::External` — whose path
    //     is a `&'static str` — can carry it, and a probe must not use a write action's route. The
    //     transport owns its own 2 s timeout, reads no body and never sends a credential; the base
    //     URL is the engine's own `service_url`. Added 2026-11-19.
    //   * `tool_authoring.rs` — T15's registered-destination dispatch (`HandlerRef::ToolDestination`).
    //     A BYO/OpenAPI destination's URL, method and path are DATA registered at publication, so no
    //     `HandlerRef::External` (a compiled `&'static str` route) can carry them; the dispatch is
    //     reachable only from the broker (`Authority::Internal`), re-checks the source's egress
    //     allowlist before the call, opens the binding's credential alias itself and caps the body.
    //     Added 2026-11-24.
    //   * `research_evidence.rs` — #1715's research family. The book query must set `X-Tenant-Id`
    //     from the caller's tenancy (an external handler would let a caller forge it), and the other
    //     reads must return a typed `unavailable`/`not_found` rather than the engine's failed call;
    //     the composite web capture also stores a content-addressed document. Same shape as
    //     `ingest.rs`/`produce.rs`; every call has a bounded deadline and a typed absence. Added
    //     2026-12-07.
    //   * `registry.rs` — #1764's closure-receipt live-check `GET` of the public digest route
    //     (#2310 Design A retired the registry manifest `HEAD`). The close handler owns the
    //     timeout and maps every failure; the probe sends no credential. Added 2026-12-07,
    //     narrowed 2026-12-15.
    //   * `verify.rs` — #1719's `blog.verify_retrieval`: a second run after the merge that reads
    //     the merged tree at the merge SHA through the GitHub transport, fires the knowledge
    //     resync, re-queries the run and asks the site chat the article's question. No
    //     `HandlerRef::External` passthrough can carry the sequenced fire-and-stop state machine
    //     or its typed `UNVERIFIED` outcomes; the transport opens the tenant's sealed bearer,
    //     never an input value, and bounds every site call at 20 s. Same shape as
    //     `research_evidence.rs`. Added 2026-12-08.
    //   * `captions.rs` — #1819 U1's `media.captions`: the transcription call is one leg of a
    //     composition whose other legs (the shot-window mapping, the blank-text refusal, the
    //     SRT/VTT serialisation and the stored export) are local and transactional, which no
    //     `HandlerRef::External` passthrough can express. Same shape as `produce.rs`; the
    //     transport opens the tenant's sealed `licence.token`, owns its own 600 s timeout and maps
    //     the host's licence refusal itself. Added 2026-12-07.
    //   * `stack.rs` — #1444's `ops.dependency_health`: the destination is DATA on the
    //     `dependency_registry` row (kind `http|tcp`, endpoint, health_path), so no
    //     `HandlerRef::External` (a compiled `&'static str` route) can carry it. Same shape as
    //     `toolkits/probe.rs`: the transport owns its own 2 s timeout, reads no body and sends no
    //     credential; the row is deployment data, never caller-supplied. Added 2026-12-07.
    //   * `video.rs` — #1725 S10's `media.generate_video`: the submit → poll → result legs are a
    //     composition whose local half (the bounded poll, the stored clip) no passthrough can
    //     express. Same shape as `captions.rs`; the transport opens the tenant's sealed
    //     `licence.token`, owns its own timeout and maps the host's refusal itself. Added 2026-12-07.
    //   * `providers.rs` — M5V W3's `studio.media_generate` and URL ingest (conveyor#1749). The
    //     studio selects one of three existing capabilities, then has to link the stored document
    //     into the project's media bin; a URL import is a bounded, address-checked GET. Both are
    //     compositions no `HandlerRef::External` passthrough can express. The image and narration
    //     legs own their timeouts and redact the credential from any logged body; the video leg is
    //     `integrations/video.rs` itself. Added 2026-12-10.
    //   * `run_gate.rs` — #2359 P4's per-step gate (`run.gate`). The tenant's gate destination is
    //     DATA in `tenant.settings -> "run_gate" -> "destination"`, so no `HandlerRef::External`
    //     (a compiled `&'static str` route) can carry it. The transport owns its own 2 s deadline,
    //     fails closed with a typed `503 gate_unavailable` on any non-verdict answer, reads no
    //     credential and is reachable only from the agent loop. Added 2026-12-12.
    //   * `usage.rs` — #2443 P1's usage-ledger drain: it POSTs un-drained `usage_event` rows to the
    //     billing shim (`/api/usage/rollup`, `CONVEYOR_EXTERNAL_BILLING_SHIM_URL`) and marks each
    //     drained in the same `FOR UPDATE SKIP LOCKED` transaction. The send and the mark are local
    //     ledger surgery no `HandlerRef::External` passthrough can express; a refused send rolls
    //     the transaction back, so a failed call is retried with the row still un-drained.
    //     Added 2026-12-13.
    //   * `email.rs` — #2377 U3's `email.send`: the governed Microsoft 365 Graph `sendMail`
    //     transport. One bounded POST with a timeout, a typed error mapping, the suppression
    //     check and its own `email_send` + `usage_event` ledger rows; the token is the tenant's
    //     sealed sender credential, never an input value. Added 2026-12-14.
    //   * `environment.rs` — #2747's `analyse.environment`: the target base URL, the identity
    //     realm/client/user paths, the Mailpit API and the private-network opt-in are all caller
    //     DATA, so no compiled `HandlerRef::External` path can carry them; the probe also composes
    //     the observed checks with pure window arithmetic, a secret/private scan and stored
    //     documents. The transport owns its 15 s timeout, sends sealed credentials only as a
    //     bearer header, never echoes a secret and performs GET only. Added 2026-12-15.
    //   * `page_spec.rs` — W1's governed publish seam into the shared website harness (`site.publish_page`,
    //     conveyor#2652): one bounded content-bundle POST from a reviewed, versioned page spec.
    //     The handler owns its timeout (`HARNESS_TIMEOUT`), maps every harness failure to a typed
    //     `harness_unavailable` refusal recorded against the bundle digest, and cannot be a
    //     `HandlerRef::External` passthrough because it writes the publish event in the same
    //     transaction. Same shape as `run_gate.rs`. Added 2026-12-15.
    //   * `artifact_store.rs` — #3061's `documents.store_artifact`: fetches the coding artifact
    //     bytes, verifies `sha256(bytes)` against the terminal result manifest before parsing or
    //     storing them, and writes the unchanged JSON through `create_from_bytes` — a composition
    //     no `HandlerRef::External` passthrough can express (re-serialising JSON changes the
    //     digest). Bounded 60 s timeout, opens the sealed `coding.token` bearer, caps at 10 MiB.
    //     Added 2026-12-18.
    //   * `github_app.rs` — #2971's GitHub App credential transport used by `github.rs` / `blog.publish`:
    //     the App JWT sign and installation-token mint (with its own bounded timeout, cache and
    //     fail-closed error mapping) cannot be an engine `HandlerRef::External` passthrough because
    //     the App key is a sealed repository credential and the token is minted per call. Same shape
    //     as `github.rs`. Added 2026-12-17.
    //   * `jobs.rs` — the async media-job transport (`POST/GET/DELETE {base}/v1/jobs`) shared by
    //     the engine's declared media externals and the studio/caption transports: submit, bounded
    //     poll, stored-answer decode, cancel on deadline, with the sync-route fallback when the
    //     destination has no job surface. The caller supplies the guarded client, the credential
    //     headers and the budget; this file owns the poll loop. Added 2026-12-24.
    //   * `attribution.rs` — #3769's model-attribution host gate and the operator-configured
    //     internal inference-router client (`CONVEYOR_INTERNAL_INFERENCE_ROUTER_URL`): operator
    //     config, not tenant input, so no destination policy applies; redirects are refused and
    //     ambient proxies ignored, and no credential is read or sent. Added 2026-12-27.
    // A new name here is a decision, not an accident: the list is compared exactly.
    const ALLOWED: [&str; 28] = [
        "invoke.rs",
        "jobs.rs",
        "webhooks.rs",
        "channels.rs",
        "ingest.rs",
        "strata.rs",
        "webhook.rs",
        "github.rs",
        "github_app.rs",
        "youtube.rs",
        "compose.rs",
        "probe.rs",
        "convert.rs",
        "tool_authoring.rs",
        "research_evidence.rs",
        "verify.rs",
        "stack.rs",
        "registry.rs",
        "captions.rs",
        "video.rs",
        "providers.rs",
        "run_gate.rs",
        "usage.rs",
        "email.rs",
        "environment.rs",
        "page_spec.rs",
        "artifact_store.rs",
        "attribution.rs",
    ];

    let mut offenders = Vec::new();
    for file in files {
        let name = file
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if ALLOWED.contains(&name) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        for (number, line) in text.lines().enumerate() {
            let code = line.trim_start();
            // Comments that MENTION `reqwest::` are documentation (this crate explains the rule in prose).
            if code.starts_with("//") {
                continue;
            }
            if code.contains("reqwest::") || code.contains("reqwest::Client") {
                offenders.push(format!("{}:{}: {}", file.display(), number + 1, code));
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "an external call outside the engine bypasses timeout, breaker, idempotency and audit:\n{}",
        offenders.join("\n")
    );
}

#[test]
fn the_displays_are_read_only_and_carry_a_timeout() {
    let registry = conveyor_actions::registry::registry();
    // #450: the V1 displays read conveyor state. They stay read-only displays with a bounded
    // timeout — the kind changed, the security property did not.
    let local = [
        "workers.list",
        "workers.leases",
        "providers.list",
        "artifacts.list",
        "billing.summary",
    ];
    for name in local {
        let spec = registry
            .get(name)
            .unwrap_or_else(|| panic!("{name} is not registered"));
        assert_eq!(
            spec.effect,
            conveyor_actions::Effect::Read,
            "{name} is a display and must not be able to write"
        );
        assert!(
            spec.timeout_ms > 0 && spec.timeout_ms <= 30_000,
            "{name} needs a bounded timeout, saw {}ms",
            spec.timeout_ms
        );
        assert_eq!(
            spec.kind,
            conveyor_actions::ActionKind::Internal,
            "{name} reads this tenant's own rows; it reaches no external service"
        );
    }
    // `graphs.list` described a service that no longer exists (§11.2); it must stay retired.
    assert!(
        registry.get("graphs.list").is_none(),
        "graphs.list was retired with worker-management"
    );
    // The displays that still reach a Rust service keep the external contract.
    for name in ["coding_jobs.get", "retrieval.query"] {
        let spec = registry
            .get(name)
            .unwrap_or_else(|| panic!("{name} is not registered"));
        assert_eq!(spec.effect, conveyor_actions::Effect::Read, "{name}");
        assert!(
            spec.timeout_ms > 0 && spec.timeout_ms <= 30_000,
            "{name} needs a bounded timeout, saw {}ms",
            spec.timeout_ms
        );
        assert_eq!(
            spec.kind,
            conveyor_actions::ActionKind::External,
            "{name} is an external service's data"
        );
    }

    // The one external write is the dispatch, and it is bounded at the write timeout.
    let dispatch = registry
        .get("coding_jobs.create")
        .expect("coding_jobs.create is registered");
    assert_eq!(dispatch.effect, conveyor_actions::Effect::Write);
    assert_eq!(dispatch.timeout_ms, 30_000, "a write gets 30 s, a read 5 s");
}

/// S09 §5.5: every external action declares the path its service actually serves.
///
/// The base URL is configuration and names the service **root** (`CONVEYOR_EXTERNAL_<SERVICE>_URL`), so
/// a declared path missing the service's mount prefix is a 404 the real service answers, not an
/// assertion here. This table is the measured ground truth, not an assumption — the prefix is
/// **per service**. The exact declared path is asserted against the stub's committed route table
/// by `crates/actions/tests/external_paths.rs` (#2594).
///
/// It would have caught `retrieval.query` declaring `/query` against a service that serves `/api/query`.
///
/// @verify=JEVT2I.P3.2 — the new `jeveration` service declares its measured `/v1` prefix.
#[test]
fn every_external_action_declares_its_services_path_prefix() {
    //   service              prefix   measured from
    //   strata_rag           /api     src/api/mod.rs:71 (`/api/query`)
    //   coding               /api     /api/jobs, /api/jobs/status
    //   inference            /api     /api/chat/completions
    //   laya                 /v1      the Jev System-1 bridge: /v1/systemone (care-bus' measured client)
    //   fixtures             ""       tests/fixtures/external/openapi.json: /echo, /fail, /slow, /timeout
    //   image_gen            ""       mlx_inference mounts its OpenAI-compatible routes bare:
    //                                 http/capabilities.rs:57-70 (`/v1/images/generations`)
    //   tts                  /api     the narration route `tts_compat.rs` mounts: /api/tts/synthesize
    //   asr                  /v1      the OpenAI-shaped transcription route: /v1/audio/transcriptions
    // #450 removed the `artifacts`, `billing_service` and `worker_management` rows: those actions
    // are internal reads now, so no external path reaches those services. SPEC §12 T11's
    // reconciliation re-adds billing as a **Rust shim** destination (`billing_shim`), never the
    // Python billing service directly (owner decision 2026-11-24).
    const PREFIXES: [(&str, &str); 18] = [
        ("fixtures", ""),
        ("image_gen", ""),
        // The Jeveration host's bridge mounts its text-to-image route bare under /v1:
        // POST /v1/text-to-image (crates/actions/src/integrations/jeveration.rs).
        ("jeveration", "/v1"),
        // #1746: the SVG host mounts its one route bare — POST /api/svg on the service root.
        ("unlimited_svg", ""),
        ("coding", "/api"),
        ("strata_rag", "/api"),
        ("inference", "/api"),
        ("laya", "/v1"),
        ("tts", "/api"),
        ("asr", "/v1"),
        // #560: the scientific router mounts /api/stats/* and /api/formal/*
        // (apps/scientific/src/router/mod.rs).
        ("scientific", "/api"),
        // SPEC §12 T11: the shim serves POST /api/usage/rollup (apps/billing-shim).
        ("billing_shim", "/api"), // #561: the scraper mounts /api/scrape/* (apps/research/src/router.rs) and the Lean
        // prover mounts /api/check|elaborate|prove (apps/lean4-prover/src/routes.rs).
        ("webscraper", "/api"),
        ("lean4", "/api"),
        // #1673: the media binary mounts /api/search, /api/collections, /api/score and
        // /api/search/sources (apps/research/src/media/mod.rs).
        ("media_discovery", "/api"),
        // #1743: the discovery binary mounts /api/discovery/sources, /search, /papers/* and
        // /snowball (apps/research/src/discovery/router.rs).
        ("discovery", "/api"),
        // #2484: the tenant-registered vision and OCR endpoints are OpenAI-shaped — the vision
        // action posts /v1/chat/completions and the OCR action posts /v1/ocr (crates/actions/src/
        // analysis/{vision,ocr}.rs); the tenant's row supplies the service root.
        ("vlm", "/v1"),
        ("ocr", "/v1"),
    ];

    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for spec in conveyor_actions::registry::registry().iter() {
        let conveyor_actions::spec::HandlerRef::External { service, path, .. } = &spec.handler
        else {
            continue;
        };
        let (_, prefix) = PREFIXES
            .iter()
            .find(|(key, _)| *key == service.as_ref())
            .unwrap_or_else(|| {
                panic!(
                    "{service} has no declared path prefix: read the service's own router, add a \
                     row to PREFIXES, then re-run — a guessed base URL is a 404 no test can see"
                )
            });
        let prefix = *prefix;
        seen.insert(service.as_ref());
        assert!(
            prefix.is_empty() || path.starts_with(&format!("{prefix}/")),
            "{} declares {path}, but {service} serves under {prefix:?}: the base URL names the \
             service root, so this path is a 404 in production",
            spec.name
        );
    }
    assert_eq!(
        seen.len(),
        PREFIXES.len(),
        "a PREFIXES row names a service no external action uses; the table has drifted: {seen:?}"
    );
}
