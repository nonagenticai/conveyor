//! The shared artefact reader for the Studio panes.
//!
//! A media action returns only `{ job_id }`; the produced bytes are run artefacts behind the
//! job's executed attempt. The list is a JSON read ([`run_artifacts`]); the bytes are served by
//! the same-origin route the shell already authenticates with its credential cookie, so a
//! `<video src>` needs no second fetch path. A document action (`produce.speech`,
//! `media.transcribe`) stores its bytes as a document instead, and [`download_document`] reads it
//! through `documents.download`.

use leptos::prelude::*;
use serde::Deserialize;
use serde_json::json;

use crate::api::{ApiError, InvokeOptions};
use crate::state::AppCtx;

/// The largest document this build inlines as a `data:` URI; a bigger one is linked instead.
pub const MAX_INLINE_BYTES: usize = 32 * 1024 * 1024;

/// One document's bytes, as `documents.download` returns them.
#[derive(Clone, Debug, Default)]
pub struct Downloaded {
    pub content_type: String,
    pub base64: String,
    pub byte_len: usize,
}

impl Downloaded {
    pub fn data_uri(&self) -> String {
        format!("data:{};base64,{}", self.content_type, self.base64)
    }

    pub fn is_audio(&self) -> bool {
        self.content_type.starts_with("audio/")
    }

    pub fn is_video(&self) -> bool {
        self.content_type.starts_with("video/")
    }

    pub fn is_image(&self) -> bool {
        self.content_type.starts_with("image/")
    }

    pub fn is_inlinable(&self) -> bool {
        self.byte_len <= MAX_INLINE_BYTES
    }
}

/// Read one document's bytes through `documents.download`.
pub async fn download_document(ctx: &AppCtx, id: &str) -> Result<Downloaded, ApiError> {
    let output = ctx
        .invoke(
            "documents.download",
            json!({ "id": id }),
            InvokeOptions::default(),
        )
        .await?
        .output;
    let content_type = output
        .get("content_type")
        .and_then(|value| value.as_str())
        .unwrap_or("application/octet-stream")
        .to_owned();
    let base64 = output
        .get("content_base64")
        .and_then(|value| value.as_str())
        .unwrap_or_default()
        .to_owned();
    let byte_len = output
        .get("byte_len")
        .and_then(|value| value.as_i64())
        .map(|value| value as usize)
        .unwrap_or_else(|| base64.len() * 3 / 4);
    Ok(Downloaded {
        content_type,
        base64,
        byte_len,
    })
}

/// One run artefact, as `GET /api/jobs/{id}/artefacts` returns it.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct RunArtifact {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub content_type: String,
    #[serde(default)]
    pub bytes: i64,
    #[serde(default)]
    pub sha256: String,
}

impl RunArtifact {
    /// The same-origin bytes URL; the credential cookie is the shell's own. The artefact name is
    /// a path segment, so it is percent-encoded rather than trusted as URL text.
    pub fn url(&self, job_id: &str) -> String {
        let name = js_sys::encode_uri_component(&self.name).to_string();
        format!("/api/jobs/{job_id}/artefacts/{name}")
    }

    pub fn is_audio(&self) -> bool {
        self.content_type.starts_with("audio/")
    }

    pub fn is_video(&self) -> bool {
        self.content_type.starts_with("video/")
    }

    pub fn is_image(&self) -> bool {
        self.content_type.starts_with("image/")
    }
}

/// List the artefacts a media job's executed attempt produced.
pub async fn run_artifacts(ctx: &AppCtx, job_id: &str) -> Result<Vec<RunArtifact>, ApiError> {
    let path = format!("/api/jobs/{job_id}/artefacts");
    let value = ctx.client().get(&path).await?;
    serde_json::from_value(value)
        .map_err(|error| ApiError::Network(format!("run artefacts: {error}")))
}

/// One job, as `jobs.list` projects it (`JobView`), plus the `result` the worker recorded.
#[derive(Clone, Debug, Default)]
pub struct JobStatus {
    pub id: String,
    pub status: String,
    pub last_error: Option<String>,
    pub result: Option<serde_json::Value>,
}

impl JobStatus {
    pub fn succeeded(&self) -> bool {
        self.status == "succeeded"
    }

    pub fn finished(&self) -> bool {
        matches!(self.status.as_str(), "succeeded" | "failed" | "dead")
    }
}

/// Read one job's status from the durable queue. There is no `jobs.get`; the queue's own list is
/// the read, and a just-enqueued job is on its newest page.
pub async fn job_status(ctx: &AppCtx, job_id: &str) -> Result<Option<JobStatus>, ApiError> {
    let output = ctx
        .invoke(
            "jobs.list",
            json!({ "page": { "limit": 50 } }),
            InvokeOptions::default(),
        )
        .await?
        .output;
    let items = output
        .get("items")
        .and_then(|value| value.as_array())
        .cloned()
        .unwrap_or_default();
    Ok(items
        .iter()
        .find(|row| row.get("id").and_then(|value| value.as_str()) == Some(job_id))
        .map(|row| JobStatus {
            id: job_id.to_owned(),
            status: row
                .get("status")
                .and_then(|value| value.as_str())
                .unwrap_or("unknown")
                .to_owned(),
            last_error: row
                .get("last_error")
                .and_then(|value| value.as_str())
                .map(str::to_owned),
            result: row
                .get("payload")
                .and_then(|payload| payload.get("result"))
                .cloned(),
        }))
}

/// A browser timer sleep, shared by the panes that follow a job.
pub async fn sleep_ms(milliseconds: i32) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let promise = js_sys::Promise::new(&mut |resolve, _reject| {
        let _ =
            window.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, milliseconds);
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
}

/// One artefact rendered at its own URL: audio, video and images play in place; anything else is
/// a download link, because a data channel for arbitrary bytes is not a viewer.
#[component]
pub fn Artifact(job_id: String, artifact: RunArtifact) -> impl IntoView {
    let url = artifact.url(&job_id);
    let label = format!("{} ({})", artifact.name, artifact.content_type);
    if artifact.is_video() {
        view! {
            <figure class="artifact" data-testid="artifact-video">
                <video controls preload="metadata" src=url.clone() style="max-width:100%"></video>
                <figcaption class="muted">{label}</figcaption>
            </figure>
        }
        .into_any()
    } else if artifact.is_audio() {
        view! {
            <figure class="artifact" data-testid="artifact-audio">
                <audio controls preload="metadata" src=url.clone()></audio>
                <figcaption class="muted">{label}</figcaption>
            </figure>
        }
        .into_any()
    } else if artifact.is_image() {
        view! {
            <figure class="artifact" data-testid="artifact-image">
                <img src=url.clone() alt=artifact.name.clone() style="max-width:100%"/>
                <figcaption class="muted">{label}</figcaption>
            </figure>
        }
        .into_any()
    } else {
        view! {
            <p class="artifact" data-testid="artifact-link">
                <a class="link" href=url download=artifact.name.clone()>{label}</a>
            </p>
        }
        .into_any()
    }
}

/// A stored document rendered in place: audio, video and images inline when small enough; a save
/// link otherwise. The fetch is explicit (a document has no URL of its own).
#[component]
pub fn DocumentArtifact(id: RwSignal<Option<String>>) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let data = RwSignal::new(Option::<Downloaded>::None);
    let notice = RwSignal::new(Option::<String>::None);
    Effect::new(move |_| {
        let Some(document) = id.get() else {
            data.set(None);
            return;
        };
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            match download_document(&ctx, &document).await {
                Ok(downloaded) => {
                    notice.set(None);
                    data.set(Some(downloaded));
                }
                Err(error) => notice.set(Some(error.to_string())),
            }
        });
    });
    view! {
        {move || notice.get().map(|message| view! {
            <p class="notice" role="alert">{message}</p>
        })}
        {move || data.get().map(|downloaded| {
            let label = downloaded.content_type.clone();
            if downloaded.is_inlinable() && downloaded.is_video() {
                view! {
                    <figure class="artifact" data-testid="document-video">
                        <video controls preload="metadata" src=downloaded.data_uri() style="max-width:100%"></video>
                        <figcaption class="muted">{label}</figcaption>
                    </figure>
                }.into_any()
            } else if downloaded.is_inlinable() && downloaded.is_audio() {
                view! {
                    <figure class="artifact" data-testid="document-audio">
                        <audio controls preload="metadata" src=downloaded.data_uri()></audio>
                        <figcaption class="muted">{label}</figcaption>
                    </figure>
                }.into_any()
            } else if downloaded.is_inlinable() && downloaded.is_image() {
                view! {
                    <figure class="artifact" data-testid="document-image">
                        <img src=downloaded.data_uri() alt=label.clone() style="max-width:100%"/>
                        <figcaption class="muted">{label}</figcaption>
                    </figure>
                }.into_any()
            } else {
                view! {
                    <p class="artifact" data-testid="document-download">
                        <a class="link" href=downloaded.data_uri() download="document">
                            {format!("Save the {} bytes", label)}
                        </a>
                        {(!downloaded.is_inlinable()).then(|| view! {
                            <span class="muted">" (too large to preview)"</span>
                        })}
                    </p>
                }.into_any()
            }
        })}
    }
}
