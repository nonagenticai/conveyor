#![forbid(unsafe_code)]
//! CONTENT WP4 (conveyor#2944) — the `content.video_input_pack/1` manifest document and the M5V
//! hand-off.
//!
//! The pack references the video brief, script, storyboard, narration/VO, captions, music and
//! audio inputs, an asset manifest with source and render sha256, and the `studio.timeline_*`
//! hand-off. It renders nothing: no video-rendering action is exposed and no render output is
//! created; M5V owns rendering/editing under merqi D11. Open units #2433, #2738, #2746, #2711 and
//! #2935 are adopted and referenced, not duplicated.

use conveyor_store as store;
use conveyor_store::document::NewDocument;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};

use super::common;

/// The document metadata key carrying a video-input pack.
pub const VIDEO_INPUT_PACK_KEY: &str = "video_input_pack";
/// The video-input pack schema marker.
pub const VIDEO_INPUT_PACK_SCHEMA: &str = "content.video_input_pack/1";
/// The open units the video-input channel adopts and references (never duplicates).
pub const ADOPTED_VIDEO_ISSUES: [u64; 5] = [2433, 2738, 2746, 2711, 2935];
/// The M5V timeline actions the pack hands off to.
pub const TIMELINE_HANDOFF_ACTIONS: [&str; 6] = [
    "studio.timeline_create",
    "studio.timeline_apply",
    "studio.timeline_get",
    "studio.timeline_revisions",
    "studio.timeline_revert",
    "studio.timeline_restore",
];

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    common::invalid(field, code, detail)
}

fn missing_reference(field: &str, detail: impl Into<String>) -> ActionError {
    common::unprocessable(field, "missing_reference", detail)
}

/// One asset manifest entry with its source and render sha256.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VideoAssetManifestIn {
    /// The asset identifier.
    pub asset_id: String,
    /// The active asset document, when stored in conveyor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
    /// The sha256 of the source bytes.
    pub source_sha256: String,
    /// The sha256 of the render bytes.
    pub render_sha256: String,
    /// The asset role (still, panel, audio, …).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
}

/// `content.video_input_pack` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VideoInputPackIn {
    /// The active video brief document.
    pub brief_document_id: Uuid,
    /// The active script document (`produce.script` output).
    pub script_document_id: Uuid,
    /// The active storyboard document (`storyboards.*` / `produce.storyboard`).
    pub storyboard_document_id: Uuid,
    /// Narration / voice-over documents (`produce.speech`, `narration.*`).
    #[serde(default, alias = "narration_ids")]
    pub narration_document_ids: Vec<Uuid>,
    /// Caption documents (`media.captions`, `media.export_captions`).
    #[serde(default, alias = "caption_ids")]
    pub caption_document_ids: Vec<Uuid>,
    /// Music documents (`music.*`).
    #[serde(default, alias = "music_ids")]
    pub music_document_ids: Vec<Uuid>,
    /// Audio documents (`media.*`).
    #[serde(default, alias = "audio_ids")]
    pub audio_document_ids: Vec<Uuid>,
    /// The asset manifest (source and render sha256).
    #[serde(default)]
    pub asset_manifest: Vec<VideoAssetManifestIn>,
    /// The M5V revisioned timeline document hand-off, when one exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeline_document_id: Option<Uuid>,
    /// Optional pack title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// One asset manifest entry in the stored pack.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct VideoAssetManifestOut {
    /// The asset identifier.
    pub asset_id: String,
    /// The asset document, when stored in conveyor.
    pub document_id: Option<String>,
    /// The sha256 of the source bytes.
    pub source_sha256: String,
    /// The sha256 of the render bytes.
    pub render_sha256: String,
    /// The asset role.
    pub role: Option<String>,
}

/// The stored `content.video_input_pack/1` pack.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct VideoInputPack {
    /// The schema marker.
    pub schema: String,
    /// The owning tenant slug.
    pub tenant: String,
    /// The brief reference.
    pub brief: Value,
    /// The script reference.
    pub script: Value,
    /// The storyboard reference.
    pub storyboard: Value,
    /// The narration/VO references.
    pub narration: Value,
    /// The caption references.
    pub captions: Value,
    /// The music references.
    pub music: Value,
    /// The audio references.
    pub audio: Value,
    /// The asset manifest.
    pub asset_manifest: Vec<VideoAssetManifestOut>,
    /// The M5V `studio.timeline_*` hand-off.
    pub timeline_handoff: Value,
    /// The open units adopted and referenced, not duplicated.
    pub adopted_issues: Vec<u64>,
    /// Whether the pack renders anything (always `false`).
    pub renders: bool,
}

/// `content.video_input_pack` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct VideoInputPackOut {
    /// The stored pack document id.
    pub document_id: String,
    /// The pack document version.
    pub version: i64,
    /// The pack schema marker.
    pub schema: String,
    /// The brief document id.
    pub brief_document_id: String,
    /// The script document id.
    pub script_document_id: String,
    /// The storyboard document id.
    pub storyboard_document_id: String,
    /// The narration/VO document ids.
    pub narration_document_ids: Vec<String>,
    /// The caption document ids.
    pub caption_document_ids: Vec<String>,
    /// The music document ids.
    pub music_document_ids: Vec<String>,
    /// The audio document ids.
    pub audio_document_ids: Vec<String>,
    /// The asset manifest.
    pub asset_manifest: Vec<VideoAssetManifestOut>,
    /// The M5V `studio.timeline_*` hand-off.
    pub timeline_handoff: Value,
    /// The adopted open units.
    pub adopted_issues: Vec<u64>,
    /// Always `null`: the channel exposes no video-rendering action.
    pub render_action: Option<String>,
    /// Always `[]`: the channel creates no render output.
    pub render_outputs: Vec<String>,
    /// Always `false`.
    pub renders: bool,
    /// Whether this call created the pack document (`false` on a deterministic repeat).
    pub created: bool,
}

async fn require_one_tx(
    conn: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    field: &str,
    id: Uuid,
    label: &str,
    action: &str,
) -> Result<String, ActionError> {
    match common::load_active_document_tx(&mut *conn, tenant, id, field, action).await {
        Ok(document) => Ok(document.id.to_string()),
        Err(_) => Err(missing_reference(
            field,
            format!("{label} reference {id} is missing or inactive"),
        )),
    }
}

async fn require_many_tx(
    conn: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    field: &str,
    ids: &[Uuid],
    label: &str,
    action: &str,
) -> Result<Vec<String>, ActionError> {
    if ids.is_empty() {
        return Err(missing_reference(
            field,
            format!("the pack is missing its {label} reference"),
        ));
    }
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        match common::load_active_document_tx(&mut *conn, tenant, *id, field, action).await {
            Ok(document) => out.push(document.id.to_string()),
            Err(_) => {
                return Err(missing_reference(
                    field,
                    format!("{label} reference {id} is missing or inactive"),
                ));
            }
        }
    }
    Ok(out)
}

/// Build the `content.video_input_pack/1` document and hand it off to the M5V timeline.
#[crate::action(
    name = "content.video_input_pack",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn content_video_input_pack(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: VideoInputPackIn,
) -> Result<VideoInputPackOut, ActionError> {
    let action = "content.video_input_pack";
    let tenant_slug = common::tenant_slug_tx(&mut *tx, ctx.tenant).await?;
    let brief_id = require_one_tx(
        &mut *tx,
        ctx.tenant,
        "brief_document_id",
        input.brief_document_id,
        "brief",
        action,
    )
    .await?;
    let script_id = require_one_tx(
        &mut *tx,
        ctx.tenant,
        "script_document_id",
        input.script_document_id,
        "script",
        action,
    )
    .await?;
    let storyboard_id = require_one_tx(
        &mut *tx,
        ctx.tenant,
        "storyboard_document_id",
        input.storyboard_document_id,
        "storyboard",
        action,
    )
    .await?;
    let narration_ids = require_many_tx(
        &mut *tx,
        ctx.tenant,
        "narration_document_ids",
        &input.narration_document_ids,
        "narration/VO",
        action,
    )
    .await?;
    let caption_ids = require_many_tx(
        &mut *tx,
        ctx.tenant,
        "caption_document_ids",
        &input.caption_document_ids,
        "captions",
        action,
    )
    .await?;
    let music_ids = require_many_tx(
        &mut *tx,
        ctx.tenant,
        "music_document_ids",
        &input.music_document_ids,
        "music",
        action,
    )
    .await?;
    let audio_ids = require_many_tx(
        &mut *tx,
        ctx.tenant,
        "audio_document_ids",
        &input.audio_document_ids,
        "audio",
        action,
    )
    .await?;
    let timeline_id = match input.timeline_document_id {
        Some(id) => Some(
            require_one_tx(
                &mut *tx,
                ctx.tenant,
                "timeline_document_id",
                id,
                "timeline",
                action,
            )
            .await?,
        ),
        None => None,
    };

    if input.asset_manifest.is_empty() {
        return Err(missing_reference(
            "asset_manifest",
            "the pack is missing its asset manifest (source and render sha256)",
        ));
    }
    let mut asset_manifest: Vec<VideoAssetManifestOut> = Vec::new();
    for (index, asset) in input.asset_manifest.iter().enumerate() {
        let asset_id = asset.asset_id.trim().to_owned();
        if asset_id.is_empty() {
            return Err(invalid(
                &format!("asset_manifest[{index}].asset_id"),
                "required",
                "an asset manifest entry needs an asset_id",
            ));
        }
        let source = asset.source_sha256.trim().to_ascii_lowercase();
        if !common::is_sha256(&source) {
            return Err(invalid(
                &format!("asset_manifest[{index}].source_sha256"),
                "missing_hash",
                format!("asset {asset_id:?} needs a 64-hex source sha256"),
            ));
        }
        let render = asset.render_sha256.trim().to_ascii_lowercase();
        if !common::is_sha256(&render) {
            return Err(invalid(
                &format!("asset_manifest[{index}].render_sha256"),
                "missing_hash",
                format!("asset {asset_id:?} needs a 64-hex render sha256"),
            ));
        }
        let document_id = match asset.document_id {
            Some(id) => Some(
                require_one_tx(
                    &mut *tx,
                    ctx.tenant,
                    &format!("asset_manifest[{index}].document_id"),
                    id,
                    "asset",
                    action,
                )
                .await?,
            ),
            None => None,
        };
        asset_manifest.push(VideoAssetManifestOut {
            asset_id,
            document_id,
            source_sha256: source,
            render_sha256: render,
            role: asset
                .role
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_owned),
        });
    }

    let adopted: Vec<u64> = ADOPTED_VIDEO_ISSUES.to_vec();
    let timeline_handoff = json!({
        "owner": "M5V",
        "action_prefix": "studio.timeline_*",
        "actions": TIMELINE_HANDOFF_ACTIONS,
        "document_id": timeline_id,
        "renders": false,
    });
    let pack = VideoInputPack {
        schema: VIDEO_INPUT_PACK_SCHEMA.to_owned(),
        tenant: tenant_slug.clone(),
        brief: json!({"document_id": brief_id, "actions": ["produce.brief"]}),
        script: json!({"document_id": script_id, "actions": ["produce.script"]}),
        storyboard: json!({
            "document_id": storyboard_id,
            "actions": ["storyboards.create", "storyboards.draft", "produce.storyboard", "produce.film_storyboard"],
            "adopted_issues": [2433, 2738],
        }),
        narration: json!({
            "document_ids": narration_ids,
            "actions": ["produce.speech", "narration.phrases_create", "narration.pronunciation_propose"],
        }),
        captions: json!({
            "document_ids": caption_ids,
            "actions": ["media.captions", "media.export_captions"],
        }),
        music: json!({
            "document_ids": music_ids,
            "actions": ["music.register", "music.attach", "music.list"],
        }),
        audio: json!({
            "document_ids": audio_ids,
            "actions": ["media.transcribe", "media.captions"],
        }),
        asset_manifest: asset_manifest.clone(),
        timeline_handoff: timeline_handoff.clone(),
        adopted_issues: adopted.clone(),
        renders: false,
    };
    let canonical = serde_json::to_value(&pack).map_err(|_| ActionError::internal())?;
    let pack_sha = common::content_hash(&canonical);
    let pack_id = Uuid::new_v5(
        &Uuid::NAMESPACE_URL,
        format!(
            "conveyor:content.video_input_pack:{}:{pack_sha}",
            ctx.tenant
        )
        .as_bytes(),
    );
    if let Some(existing) = store::document::get_document_tx(&mut *tx, ctx.tenant, pack_id)
        .await
        .map_err(|error| crate::documents::document_error(error, action))?
        && existing.status == "active"
    {
        return Ok(VideoInputPackOut {
            document_id: existing.id.to_string(),
            version: common::version_i64(existing.version),
            schema: VIDEO_INPUT_PACK_SCHEMA.to_owned(),
            brief_document_id: brief_id,
            script_document_id: script_id,
            storyboard_document_id: storyboard_id,
            narration_document_ids: narration_ids,
            caption_document_ids: caption_ids,
            music_document_ids: music_ids,
            audio_document_ids: audio_ids,
            asset_manifest,
            timeline_handoff,
            adopted_issues: adopted,
            render_action: None,
            render_outputs: Vec::new(),
            renders: false,
            created: false,
        });
    }
    let title = input
        .title
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| "Video input pack".to_owned());
    let body = format!(
        "# Video input pack\n\nSchema: {VIDEO_INPUT_PACK_SCHEMA}\nMix SHA: `{pack_sha}`\nAdopted issues: {}\nRendering: M5V only (no render output)\n",
        adopted
            .iter()
            .map(|issue| format!("#{issue}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let body_sha = crate::spec::sha256_hex(body.as_bytes());
    let actor = common::recorded_actor(ctx.actor_id);
    let mut meta_map = serde_json::Map::new();
    meta_map.insert("content_type".to_owned(), json!("text/markdown"));
    meta_map.insert("size_bytes".to_owned(), json!(body.len() as i64));
    meta_map.insert("sha256".to_owned(), json!(body_sha));
    meta_map.insert("schema".to_owned(), json!(VIDEO_INPUT_PACK_SCHEMA));
    meta_map.insert(VIDEO_INPUT_PACK_KEY.to_owned(), canonical);
    let new_document = NewDocument {
        id: pack_id,
        project_id: None,
        card_id: None,
        parent_document_id: None,
        kind: "document".to_owned(),
        title,
        status: "active".to_owned(),
        object_key: None,
        content_hash: Some(body_sha),
        body: Some(body),
        external_ref: None,
        meta: Value::Object(meta_map),
        publishable: false,
        category: Some("content_video_input_pack".to_owned()),
        unit: None,
        created_by: actor,
        updated_by: actor,
    };
    let created = store::document::create_document_tx(&mut *tx, ctx.tenant, &new_document)
        .await
        .map_err(|error| crate::documents::document_error(error, action))?;
    common::write_revision_tx(&mut *tx, ctx.tenant, &created, "created", actor).await?;
    common::emit_created_tx(&mut *tx, &ctx, &created, VIDEO_INPUT_PACK_SCHEMA).await?;
    common::append_event_tx(
        &mut *tx,
        ctx.tenant,
        "video_pack.built",
        "video_pack",
        created.id,
        json!({
            "document_id": created.id,
            "schema": VIDEO_INPUT_PACK_SCHEMA,
            "adopted_issues": adopted,
            "renders": false,
        }),
    )
    .await?;
    Ok(VideoInputPackOut {
        document_id: created.id.to_string(),
        version: common::version_i64(created.version),
        schema: VIDEO_INPUT_PACK_SCHEMA.to_owned(),
        brief_document_id: brief_id,
        script_document_id: script_id,
        storyboard_document_id: storyboard_id,
        narration_document_ids: narration_ids,
        caption_document_ids: caption_ids,
        music_document_ids: music_ids,
        audio_document_ids: audio_ids,
        asset_manifest,
        timeline_handoff,
        adopted_issues: adopted,
        render_action: None,
        render_outputs: Vec::new(),
        renders: false,
        created: true,
    })
}
