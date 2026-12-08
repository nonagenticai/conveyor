//! Voice — the `/studio` pane for `produce.speech`: text in, a stored WAV document out, played in
//! place.
//!
//! The action stores the synthesised bytes as a document and adds `document` to the output, so the
//! pane follows `output["document"]["id"]` into the shared [`DocumentArtifact`]. An absent id is a
//! notice, never a player; the server's refusal is shown verbatim, never replaced by a guess.

use leptos::prelude::*;
use serde_json::json;

use crate::api::InvokeOptions;
use crate::components::Planned;
use crate::state::AppCtx;

use super::artifact::DocumentArtifact;

#[component]
pub fn VoicePane() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let text = RwSignal::new(String::new());
    let voice = RwSignal::new(String::new());
    let speed = RwSignal::new(String::new());
    let notice = RwSignal::new(Option::<String>::None);
    let busy = RwSignal::new(false);
    let document = RwSignal::new(Option::<String>::None);

    let submit = Callback::new(move |_: web_sys::MouseEvent| {
        let mut input = json!({ "text": text.get_untracked() });
        let voice_value = voice.get_untracked();
        let voice_value = voice_value.trim();
        if !voice_value.is_empty() {
            input["voice"] = json!(voice_value);
        }
        let speed_value = speed.get_untracked();
        let speed_value = speed_value.trim();
        if !speed_value.is_empty() {
            match speed_value.parse::<f64>() {
                Ok(parsed) => input["speed"] = json!(parsed),
                Err(_) => {
                    notice.set(Some("speed must be a number".to_owned()));
                    return;
                }
            }
        }
        notice.set(None);
        document.set(None);
        busy.set(true);
        leptos::task::spawn_local(async move {
            let result = ctx
                .invoke("produce.speech", input, InvokeOptions::default())
                .await;
            busy.set(false);
            match result {
                Ok(invocation) => {
                    let id = invocation
                        .output
                        .get("document")
                        .and_then(|document| document.get("id"))
                        .and_then(|id| id.as_str());
                    match id {
                        Some(id) => document.set(Some(id.to_owned())),
                        None => {
                            notice.set(Some("produce.speech returned no document.id".to_owned()))
                        }
                    }
                }
                Err(error) => notice.set(Some(error.to_string())),
            }
        });
    });

    view! {
        {move || {
            if !ctx.has_action("produce.speech") {
                view! {
                    <Planned
                        title="Voice is not in this role's manifest".to_owned()
                        detail="produce.speech is not in this role's manifest, so this pane cannot synthesise speech for your role.".to_owned()
                    />
                }
                .into_any()
            } else {
                view! {
                    <section class="panel" data-testid="studio-voice">
                        <h2>"Voice"</h2>
                        <p class="muted">
                            "Narrate text. The engine stores the audio as a document and the player reads it back."
                        </p>
                        <label class="field">
                            <span>"Text (up to 10,000 characters)"</span>
                            <textarea
                                class="mono"
                                rows="6"
                                maxlength="10000"
                                aria-label="Narration text"
                                data-testid="studio-voice-text"
                                prop:value=move || text.get()
                                on:input=move |event| text.set(event_target_value(&event))
                            ></textarea>
                        </label>
                        <div class="grid-2">
                            <label class="field">
                                <span>"Voice (optional)"</span>
                                <input
                                    type="text"
                                    placeholder="the service's default voice"
                                    aria-label="Voice pack"
                                    data-testid="studio-voice-name"
                                    prop:value=move || voice.get()
                                    on:input=move |event| voice.set(event_target_value(&event))
                                />
                            </label>
                            <label class="field">
                                <span>"Speed (optional, 0.5–2.0)"</span>
                                <input
                                    type="number"
                                    step="0.1"
                                    placeholder="1.0"
                                    aria-label="Speaking rate"
                                    data-testid="studio-voice-speed"
                                    prop:value=move || speed.get()
                                    on:input=move |event| speed.set(event_target_value(&event))
                                />
                            </label>
                        </div>
                        <button
                            class="btn primary"
                            data-testid="studio-voice-submit"
                            disabled=move || busy.get()
                            on:click=move |event| submit.run(event)
                        >
                            "Synthesise speech"
                        </button>
                        {move || busy.get().then(|| view! {
                            <p class="muted" role="status" data-testid="studio-voice-busy">
                                "Synthesising…"
                            </p>
                        })}
                        {move || notice.get().map(|message| view! {
                            <p class="notice" role="alert" data-testid="studio-voice-notice">{message}</p>
                        })}
                        // The container exists only when a document was returned: an always-present
                        // wrapper would make "is there a player?" true on every response.
                        {move || document.get().map(|_| view! {
                            <div data-testid="studio-voice-document">
                                <DocumentArtifact id=document/>
                            </div>
                        })}
                    </section>
                }
                .into_any()
            }
        }}
    }
}
