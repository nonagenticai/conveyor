//! Music — the Studio pane over the tenant's rights-attested audio library: `music.register`
//! (a stored audio document plus the tenant's recorded claim), `music.list` (the library) and
//! `music.attach` (one bed on a run).
//!
//! There is no in-app uploader anywhere in this app: a document is stored first through
//! `documents.create` or a media action, and this pane picks the audio ones. A blank attestation
//! is refused before the wire, in the server's own words, and a server refusal is still rendered
//! verbatim. The attach's returned record is read back with the run id, the track title and the
//! attestation, so the run's bed is shown as attached, never assumed.

use leptos::prelude::*;
use serde::Deserialize;
use serde_json::json;

use crate::api::{ApiError, InvokeOptions, Page};
use crate::components::{Empty, ErrorPanel, Planned};
use crate::state::AppCtx;

/// The pane runs all three library actions; a missing one is a planned pane that names it.
const MUSIC_ACTIONS: [&str; 3] = ["music.register", "music.list", "music.attach"];

/// A blank attestation's refusal, worded exactly as the server's 422 field error.
const BLANK_ATTESTATION: &str =
    "a music track needs the tenant's recorded rights attestation; the attestation is empty";

/// One document as `documents.list` returns it.
#[derive(Clone, Debug, Default, Deserialize)]
struct DocumentRow {
    #[serde(default)]
    id: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    content_type: Option<String>,
}

impl DocumentRow {
    fn is_audio(&self) -> bool {
        self.content_type
            .as_deref()
            .map(|content_type| content_type.starts_with("audio/"))
            .unwrap_or(false)
    }
}

/// One run as `runs.list` returns it (the queue projection).
#[derive(Clone, Debug, Default, Deserialize)]
struct RunRow {
    #[serde(default)]
    id: String,
    #[serde(default)]
    status: String,
}

/// One registered track as `music.list` returns it.
#[derive(Clone, Debug, Default, Deserialize)]
struct TrackRow {
    #[serde(default)]
    id: String,
    #[serde(default)]
    document: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    attestation: String,
}

/// `music.list`'s answer: the tenant's whole library, newest first.
#[derive(Clone, Debug, Default, Deserialize)]
struct LibraryOut {
    #[serde(default)]
    tracks: Vec<TrackRow>,
}

/// `music.attach`'s answer: the run's attached bed, read back.
#[derive(Clone, Debug, Default, Deserialize)]
struct AttachedOut {
    #[serde(default)]
    run_id: String,
    #[serde(default)]
    track: TrackRow,
    #[serde(default)]
    attestation: String,
    #[serde(default)]
    attached_by: String,
    #[serde(default)]
    attached_at: String,
}

/// A refusal's text; a 422's field errors are carried verbatim, not flattened to one line.
fn error_text(error: &ApiError) -> String {
    match error {
        ApiError::Invalid { detail, errors } if !errors.is_empty() => {
            let fields: Vec<String> = errors
                .iter()
                .map(|e| format!("{}: {} [{}]", e.field, e.detail, e.code))
                .collect();
            format!("{detail} · {}", fields.join(" · "))
        }
        other => other.to_string(),
    }
}

fn short_id(id: &str) -> String {
    id.chars().take(8).collect()
}

#[component]
pub fn MusicPane() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let selected_document = RwSignal::new(String::new());
    let title = RwSignal::new(String::new());
    let attestation = RwSignal::new(String::new());
    let selected_run = RwSignal::new(String::new());
    let selected_track = RwSignal::new(String::new());
    let registering = RwSignal::new(false);
    let attaching = RwSignal::new(false);
    let notice = RwSignal::new(Option::<String>::None);
    let attached = RwSignal::new(Option::<AttachedOut>::None);

    let library = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            if !ctx.has_action("music.list") {
                return Ok(Vec::<TrackRow>::new());
            }
            let invocation = client
                .invoke("music.list", json!({}), InvokeOptions::default())
                .await?;
            let library: LibraryOut = serde_json::from_value(invocation.output)
                .map_err(|error| ApiError::Network(format!("music: {error}")))?;
            Ok(library.tracks)
        }
    });
    let retry_library = Callback::new(move |_| library.refetch());

    let documents = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            if !ctx.has_action("documents.list") {
                return Ok(Vec::<DocumentRow>::new());
            }
            let invocation = client
                .invoke(
                    "documents.list",
                    json!({ "page": { "limit": 100 } }),
                    InvokeOptions::default(),
                )
                .await?;
            let page: Page<DocumentRow> = serde_json::from_value(invocation.output)
                .map_err(|error| ApiError::Network(format!("documents: {error}")))?;
            Ok(page.items)
        }
    });
    let retry_documents = Callback::new(move |_| documents.refetch());

    let runs = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            if !ctx.has_action("runs.list") {
                return Ok(Vec::<RunRow>::new());
            }
            let invocation = client
                .invoke(
                    "runs.list",
                    json!({ "limit": 50 }),
                    InvokeOptions::default(),
                )
                .await?;
            let page: Page<RunRow> = serde_json::from_value(invocation.output)
                .map_err(|error| ApiError::Network(format!("runs: {error}")))?;
            Ok(page.items)
        }
    });
    let retry_runs = Callback::new(move |_| runs.refetch());

    let register = Callback::new(move |_: ()| {
        let document = selected_document.get_untracked();
        if document.is_empty() {
            notice.set(Some(
                "Choose a stored audio document to register.".to_owned(),
            ));
            return;
        }
        let title_value = title.get_untracked();
        if title_value.trim().is_empty() {
            notice.set(Some(
                "a music track needs a title; the title is empty".to_owned(),
            ));
            return;
        }
        let attestation_value = attestation.get_untracked();
        if attestation_value.trim().is_empty() {
            notice.set(Some(BLANK_ATTESTATION.to_owned()));
            return;
        }
        let ctx = ctx;
        registering.set(true);
        notice.set(None);
        leptos::task::spawn_local(async move {
            let answered = ctx
                .invoke(
                    "music.register",
                    json!({
                        "document": document,
                        "title": title_value,
                        "attestation": attestation_value,
                    }),
                    InvokeOptions::default(),
                )
                .await;
            registering.set(false);
            match answered {
                Ok(invocation) => match serde_json::from_value::<TrackRow>(invocation.output) {
                    Ok(track) => {
                        notice.set(Some(format!("Registered {:?}.", track.title)));
                        title.set(String::new());
                        attestation.set(String::new());
                        selected_document.set(String::new());
                        refresh.update(|count| *count += 1);
                    }
                    Err(error) => notice.set(Some(format!("music.register: {error}"))),
                },
                Err(error) => notice.set(Some(error_text(&error))),
            }
        });
    });

    let attach = Callback::new(move |_: ()| {
        let run_id = selected_run.get_untracked();
        if run_id.is_empty() {
            notice.set(Some("Choose a run to attach the bed to.".to_owned()));
            return;
        }
        let track_id = selected_track.get_untracked();
        if track_id.is_empty() {
            notice.set(Some("Choose a library track to attach.".to_owned()));
            return;
        }
        let ctx = ctx;
        attaching.set(true);
        notice.set(None);
        attached.set(None);
        leptos::task::spawn_local(async move {
            let answered = ctx
                .invoke(
                    "music.attach",
                    json!({ "run_id": run_id, "track_id": track_id }),
                    InvokeOptions::default(),
                )
                .await;
            attaching.set(false);
            match answered {
                Ok(invocation) => match serde_json::from_value::<AttachedOut>(invocation.output) {
                    Ok(record) => {
                        notice.set(Some(format!(
                            "Attached {:?} to run {}.",
                            record.track.title,
                            short_id(&record.run_id)
                        )));
                        attached.set(Some(record));
                    }
                    Err(error) => notice.set(Some(format!("music.attach: {error}"))),
                },
                Err(error) => notice.set(Some(error_text(&error))),
            }
        });
    });

    view! {
        <section class="panel" data-testid="studio-music" aria-labelledby="studio-music-title">
            <div class="panel-head">
                <div>
                    <h2 id="studio-music-title">"Music"</h2>
                    <p class="muted">
                        "The tenant's rights-attested audio library: register a stored audio document with its attestation, then attach one bed to a run."
                    </p>
                </div>
                <button
                    class="btn small"
                    data-testid="studio-music-refresh"
                    on:click=move |_| refresh.update(|count| *count += 1)
                >
                    "Refresh"
                </button>
            </div>
            {move || notice.get().map(|message| view! {
                <p class="notice" role="alert" data-testid="studio-music-notice">{message}</p>
            })}
            {move || {
                let missing: Vec<&str> = MUSIC_ACTIONS
                    .iter()
                    .copied()
                    .filter(|action| !ctx.has_action(action))
                    .collect();
                if !missing.is_empty() {
                    return view! {
                        <div data-testid="studio-music-planned">
                            <Planned
                                title="Music is planned".to_owned()
                                detail=format!(
                                    "{} is not in this role's manifest. The music pane needs music.register, music.list and music.attach; it appears when they are granted, not before.",
                                    missing.join(", "),
                                )
                            />
                        </div>
                    }.into_any();
                }
                view! {
                    {move || match library.get() {
                        None => view! { <p class="muted">"Reading the library…"</p> }.into_any(),
                        Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry_library/> }.into_any(),
                        Some(Ok(tracks)) => {
                            let attachable = tracks.clone();
                            view! {
                                <section class="panel" data-testid="studio-music-library">
                                    <h3>"The tenant's library"</h3>
                                    {if tracks.is_empty() {
                                        view! {
                                            <div data-testid="studio-music-empty">
                                                <Empty message="No music track yet. Upload audio with documents.create (audio/mpeg or audio/wav), then register it here.".to_owned()/>
                                            </div>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <table class="table" data-testid="studio-music-tracks">
                                                <thead>
                                                    <tr><th>"Title"</th><th>"Attestation"</th><th>"Track id"</th><th>"Audio document"</th></tr>
                                                </thead>
                                                <tbody>
                                                    {tracks.into_iter().map(|track| view! {
                                                        <tr>
                                                            <td>{track.title.clone()}</td>
                                                            <td>{track.attestation.clone()}</td>
                                                            <td class="mono">{track.id.clone()}</td>
                                                            <td class="mono">{track.document.clone()}</td>
                                                        </tr>
                                                    }).collect_view()}
                                                </tbody>
                                            </table>
                                        }.into_any()
                                    }}
                                </section>

                                <section class="panel" aria-labelledby="studio-music-register-title">
                                    <h3 id="studio-music-register-title">"Register a track"</h3>
                                    <p class="muted">
                                        "A track is a stored audio document plus the tenant's recorded rights claim; the claim is stored and attributed, never judged."
                                    </p>
                                    {if !ctx.has_action("documents.list") {
                                        view! {
                                            <p class="muted" role="note" data-testid="studio-music-no-documents">
                                                "documents.list is not in this role's manifest, so there is no stored audio document to choose."
                                            </p>
                                        }.into_any()
                                    } else {
                                        match documents.get() {
                                            None => view! { <p class="muted">"Reading the documents…"</p> }.into_any(),
                                            Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry_documents/> }.into_any(),
                                            Some(Ok(rows)) => {
                                                let audio: Vec<DocumentRow> = rows.into_iter().filter(DocumentRow::is_audio).collect();
                                                view! {
                                                    <label class="field">
                                                        <span>"Audio document"</span>
                                                        <select
                                                            data-testid="studio-music-document"
                                                            disabled=move || registering.get()
                                                            prop:value=move || selected_document.get()
                                                            on:change=move |event| selected_document.set(event_target_value(&event))
                                                        >
                                                            <option value="">"Choose a stored audio document…"</option>
                                                            {audio.into_iter().map(|row| {
                                                                let label = match row.content_type.as_deref() {
                                                                    Some(content_type) if !content_type.is_empty() => {
                                                                        format!("{} ({content_type})", row.title)
                                                                    }
                                                                    _ => row.title.clone(),
                                                                };
                                                                view! { <option value=row.id.clone()>{label}</option> }
                                                            }).collect_view()}
                                                        </select>
                                                    </label>
                                                }.into_any()
                                            }
                                        }
                                    }}
                                    <label class="field">
                                        <span>"Title"</span>
                                        <input
                                            class="inp"
                                            data-testid="studio-music-title"
                                            prop:value=move || title.get()
                                            on:input=move |event| title.set(event_target_value(&event))
                                        />
                                    </label>
                                    <label class="field">
                                        <span>"Rights attestation"</span>
                                        <textarea
                                            class="inp"
                                            rows="3"
                                            data-testid="studio-music-attestation"
                                            prop:value=move || attestation.get()
                                            on:input=move |event| attestation.set(event_target_value(&event))
                                        ></textarea>
                                    </label>
                                    <button
                                        class="btn"
                                        data-testid="studio-music-register"
                                        disabled=move || registering.get()
                                        on:click=move |_| register.run(())
                                    >
                                        {move || if registering.get() { "Registering…" } else { "Register the track" }}
                                    </button>
                                    {move || registering.get().then(|| view! {
                                        <p class="muted" data-testid="studio-music-registering">
                                            "Registering… the library is unchanged until the action answers."
                                        </p>
                                    })}
                                </section>

                                <section class="panel" aria-labelledby="studio-music-attach-title">
                                    <h3 id="studio-music-attach-title">"Attach a bed to a run"</h3>
                                    <p class="muted">
                                        "One bed per run: attaching again replaces it, and the attestation is snapshotted onto the attachment."
                                    </p>
                                    {if !ctx.has_action("runs.list") {
                                        view! {
                                            <p class="muted" role="note" data-testid="studio-music-no-runs">
                                                "runs.list is not in this role's manifest, so there is no run to attach a bed to."
                                            </p>
                                        }.into_any()
                                    } else {
                                        match runs.get() {
                                            None => view! { <p class="muted">"Reading the runs…"</p> }.into_any(),
                                            Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry_runs/> }.into_any(),
                                            Some(Ok(rows)) => view! {
                                                <label class="field">
                                                    <span>"Run"</span>
                                                    <select
                                                        data-testid="studio-music-run"
                                                        disabled=move || attaching.get()
                                                        prop:value=move || selected_run.get()
                                                        on:change=move |event| selected_run.set(event_target_value(&event))
                                                    >
                                                        <option value="">"Choose a run…"</option>
                                                        {rows.into_iter().map(|run| view! {
                                                            <option value=run.id.clone()>
                                                                {format!("{} · {}", short_id(&run.id), run.status)}
                                                            </option>
                                                        }).collect_view()}
                                                    </select>
                                                </label>
                                            }.into_any(),
                                        }
                                    }}
                                    <label class="field">
                                        <span>"Track"</span>
                                        <select
                                            data-testid="studio-music-track"
                                            disabled=move || attaching.get()
                                            prop:value=move || selected_track.get()
                                            on:change=move |event| selected_track.set(event_target_value(&event))
                                        >
                                            <option value="">"Choose a library track…"</option>
                                            {attachable.into_iter().map(|track| view! {
                                                <option value=track.id.clone()>{track.title.clone()}</option>
                                            }).collect_view()}
                                        </select>
                                    </label>
                                    <button
                                        class="btn"
                                        data-testid="studio-music-attach"
                                        disabled=move || attaching.get()
                                        on:click=move |_| attach.run(())
                                    >
                                        {move || if attaching.get() { "Attaching…" } else { "Attach the bed" }}
                                    </button>
                                    {move || attaching.get().then(|| view! {
                                        <p class="muted" data-testid="studio-music-attaching">
                                            "Attaching… the run's bed is unchanged until the action answers."
                                        </p>
                                    })}
                                </section>

                                {move || attached.get().map(|record| {
                                    let run_short = short_id(&record.run_id);
                                    let track_title = record.track.title.clone();
                                    view! {
                                        <section class="panel" data-testid="studio-music-attached">
                                            <h3>"The run's attached bed"</h3>
                                            <dl class="kv">
                                                <dt>"Run"</dt>
                                                <dd class="mono" data-testid="studio-music-attached-run">{record.run_id.clone()}</dd>
                                                <dt>"Track"</dt>
                                                <dd data-testid="studio-music-attached-track">{track_title.clone()}</dd>
                                                <dt>"Attestation"</dt>
                                                <dd data-testid="studio-music-attached-attestation">{record.attestation.clone()}</dd>
                                                <dt>"Attached by"</dt>
                                                <dd class="mono">{record.attached_by.clone()}</dd>
                                                <dt>"Attached at"</dt>
                                                <dd>{record.attached_at.clone()}</dd>
                                            </dl>
                                            <p class="muted" data-testid="studio-music-attached-summary">
                                                "The run reports the attached bed: " {track_title} " on run " {run_short} " — the attestation above was snapshotted at attach time."
                                            </p>
                                        </section>
                                    }
                                })}
                            }.into_any()
                        }
                    }}
                }.into_any()
            }}
        </section>
    }
}
