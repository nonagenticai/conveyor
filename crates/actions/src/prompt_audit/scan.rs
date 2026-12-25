#![forbid(unsafe_code)]
//! The deterministic half of the prompt audit: the inventory and the signal scan (S16).
//!
//! `prompt_audits.check` runs this synchronously over ONE draft and persists nothing; its
//! `high`-confidence findings can refuse a publish. The model-backed `prompt_audit.run` uses the
//! same inventory as its input, so the two paths audit the same text.
//!
//! **The action-description surface is absent by construction** (S16 CCR-7): `ActionSpec` carries
//! no authored description — the OpenAPI text is generated boilerplate (`crates/actions/src/
//! openapi.rs`). The `actions` surface therefore yields no items until specs carry descriptions.
//! Process templates, the copilot system prompt and every catalogue recipe section (literal
//! `System` text plus a JSON descriptor for each rendered section kind) are the real surfaces.

use conveyor_domain::prompt::{PreparePolicy, PromptSource};
use conveyor_domain::prompt_audit::{Confidence, FindingAction, FindingDraft, Pattern};
use conveyor_store::process::{ProcessRecord, ProcessStepRecord};
use conveyor_store::prompt::PromptRecord;
use serde_json::{Value, json};

/// One piece of prompt text the audit can inspect.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SurfaceItem {
    /// `process:<id>` | `process_step:<id>` | `copilot:SYSTEM_PROMPT`.
    pub location: String,
    /// The text itself.
    pub text: String,
    /// The resolved recipe identity (`key@version sha256:<compiled sha>`) when the item came
    /// from a catalogue recipe. The audit's report and the model's inventory both carry it, so
    /// a finding names the text that was actually compiled, not a surface label alone.
    pub identity: Option<String>,
    /// True when `text` is the stable JSON descriptor of a non-`System` recipe section, not
    /// literal prompt text. Signals use this provenance flag, never a guess from the text, so a
    /// `System` template that happens to look like a descriptor is still scanned as text.
    pub descriptor: bool,
}

/// The inventory of one process version: its title, description and every string leaf of every
/// step's `input_template`.
pub fn process_items(process: &ProcessRecord, steps: &[ProcessStepRecord]) -> Vec<SurfaceItem> {
    let mut items = Vec::new();
    let mut push = |part: &str, text: &str| {
        if !text.trim().is_empty() {
            items.push(SurfaceItem {
                location: format!("process:{}", process.id),
                text: format!("{part}: {text}"),
                identity: None,
                descriptor: false,
            });
        }
    };
    push("title", &process.title);
    push("description", &process.description);
    for step in steps {
        let mut leaves = Vec::new();
        collect_strings(&step.input_template, &mut leaves);
        for leaf in leaves {
            if !leaf.trim().is_empty() {
                items.push(SurfaceItem {
                    location: format!("process_step:{}", step.id),
                    text: leaf,
                    identity: None,
                    descriptor: false,
                });
            }
        }
    }
    items
}

/// The copilot system prompt as one surface item, carrying the resolved recipe identity.
pub fn copilot_items(system_prompt: &str, identity: &str) -> Vec<SurfaceItem> {
    if system_prompt.trim().is_empty() {
        return Vec::new();
    }
    vec![SurfaceItem {
        location: "copilot:SYSTEM_PROMPT".to_owned(),
        text: system_prompt.to_owned(),
        identity: Some(identity.to_owned()),
        descriptor: false,
    }]
}

/// Every section of one catalogue recipe version.
///
/// One item per scanable section, located `recipe:<key>@<version>#<position>` with identity
/// `<key>@<version> sha256:<section sha>`:
///
/// * a non-empty `System` section keeps its literal template as the item text (empty `System`
///   sections are skipped, exactly as before);
/// * every non-`System` section (knowledge, memory, process, capability, role, project_card) is
///   inventoried as a stable compact JSON descriptor
///   `{"source_kind": ..., "required": ..., "selector": <selector JSON>, "budget_chars": ...}`,
///   so the whole recipe — not only its instruction text — is visible to the audit.
///
/// The section sha is SHA-256 of the same item text the scanner sees: the template for a
/// `System` section, the JSON descriptor otherwise.
pub fn recipe_items(prompt: &PromptRecord) -> Vec<SurfaceItem> {
    let key = &prompt.definition.key;
    let version = prompt.definition.version;
    let mut items = Vec::new();
    for section in &prompt.definition.sections {
        let text = if section.source == PromptSource::System {
            if section.template.trim().is_empty() {
                continue;
            }
            section.template.clone()
        } else {
            let descriptor = json!({
                "source_kind": section.source.as_str(),
                "required": section.required,
                "selector": section.selector,
                "budget_chars": section.budget_chars,
            });
            serde_json::to_string(&descriptor).unwrap_or_default()
        };
        let section_sha = crate::spec::sha256_hex(text.as_bytes());
        items.push(SurfaceItem {
            location: format!("recipe:{key}@{version}#{}", section.position),
            descriptor: section.source != PromptSource::System,
            text,
            identity: Some(format!("{key}@{version} sha256:{section_sha}")),
        });
    }
    items
}

/// Every string leaf of a JSON value, in document order.
pub fn collect_strings(value: &serde_json::Value, out: &mut Vec<String>) {
    match value {
        serde_json::Value::String(text) => out.push(text.clone()),
        serde_json::Value::Array(items) => {
            for item in items {
                collect_strings(item, out);
            }
        }
        serde_json::Value::Object(map) => {
            for (_, item) in map {
                collect_strings(item, out);
            }
        }
        _ => {}
    }
}

/// The deterministic scan over a set of items.
///
/// The result is ordered by `(location, pattern, evidence)` and contains no duplicates, so two runs
/// over the same input are byte-identical — the reproducibility the publish gate relies on.
pub fn scan(items: &[SurfaceItem]) -> Vec<FindingDraft> {
    query_items(items)
}

/// The shared deterministic verdict input: the scan over a set of items, ordered and deduplicated.
pub fn query_items(items: &[SurfaceItem]) -> Vec<FindingDraft> {
    let findings: Vec<FindingDraft> = items.iter().flat_map(signals_for).collect();
    normalize_findings(findings)
}

/// The complete deterministic recipe verdict: the item scan plus the recipe-level preparation
/// signals, in the same stable order.
pub fn recipe_findings(prompt: &PromptRecord) -> Vec<FindingDraft> {
    let items = recipe_items(prompt);
    let mut findings = query_items(&items);
    findings.extend(recipe_signals(prompt));
    normalize_findings(findings)
}

/// Sort and deduplicate findings by `(location, pattern, evidence)`: two runs over the same input
/// are byte-identical.
fn normalize_findings(mut findings: Vec<FindingDraft>) -> Vec<FindingDraft> {
    findings.sort_by(|left, right| {
        (&left.location, left.pattern.as_str(), &left.evidence).cmp(&(
            &right.location,
            right.pattern.as_str(),
            &right.evidence,
        ))
    });
    findings.dedup_by(|left, right| {
        left.location == right.location
            && left.pattern == right.pattern
            && left.evidence == right.evidence
    });
    findings
}

/// Recipe-level preparation signals: a knowledge or memory selection section with no whole-prompt
/// budget ceiling, or a recipe still on the default preparation policy with no tightening.
///
/// Both are `low` confidence and never block an activation; they report that preparation has no
/// authored ceiling to enforce over per-run selection content. The location anchors on the first
/// knowledge/memory section by position so it is deterministic and validates against the
/// inventory.
pub fn recipe_signals(prompt: &PromptRecord) -> Vec<FindingDraft> {
    let Some(anchor) = prompt
        .definition
        .sections
        .iter()
        .filter(|section| {
            matches!(
                section.source,
                PromptSource::Knowledge | PromptSource::Memory
            )
        })
        .min_by_key(|section| section.position)
    else {
        return Vec::new();
    };
    let key = &prompt.definition.key;
    let version = prompt.definition.version;
    let location = format!("recipe:{key}@{version}#{}", anchor.position);
    let mut out = Vec::new();
    if prompt.definition.budget_chars.is_none() {
        out.push(FindingDraft {
            location: location.clone(),
            evidence: "knowledge/memory sections present with no whole-prompt budget_chars"
                .to_owned(),
            pattern: Pattern::MissingStructure,
            why_obsolete:
                "per-run knowledge and memory content is unbounded without a whole-prompt \
                            ceiling; set budget_chars so preparation has a ceiling to enforce"
                    .to_owned(),
            confidence: Confidence::Low,
            action: FindingAction::Flag,
            replacement: None,
        });
    }
    if prompt.prepare == PreparePolicy::default() {
        out.push(FindingDraft {
            location,
            evidence: "knowledge/memory sections present with the default prepare policy and no \
                       explicit part budget"
                .to_owned(),
            pattern: Pattern::MissingStructure,
            why_obsolete: "set a prepare policy with an explicit part character budget so \
                            preparation has an authored tightening over the default selection"
                .to_owned(),
            confidence: Confidence::Low,
            action: FindingAction::Flag,
            replacement: None,
        });
    }
    out
}

/// True when at least one finding is `high` and therefore blocks activation/publish until
/// acknowledged.
pub fn blocking_high(findings: &[FindingDraft]) -> bool {
    findings
        .iter()
        .any(|finding| finding.confidence == Confidence::High)
}

/// The findings a single item produces.
pub fn signals_for(item: &SurfaceItem) -> Vec<FindingDraft> {
    if item.descriptor
        && let Some(descriptor) = recipe_descriptor(item)
    {
        return recipe_descriptor_signals(item, &descriptor);
    }
    let text = &item.text;
    let lower = text.to_ascii_lowercase();
    let mut out = Vec::new();
    let mut add = |pattern: Pattern,
                   confidence: Confidence,
                   action: FindingAction,
                   evidence: String,
                   why: &str| {
        out.push(FindingDraft {
            location: item.location.clone(),
            evidence,
            pattern,
            why_obsolete: why.to_owned(),
            confidence,
            action,
            replacement: None,
        });
    };

    // Group 1b — scaffolds the current API replaced, and thinking incantations.
    for needle in [
        "think step by step",
        "take a deep breath",
        "<scratchpad>",
        "<thinking>",
        "think harder",
        "don't overthink",
        "do not think",
    ] {
        if lower.contains(needle) {
            add(
                Pattern::ObsoleteApiFeature,
                Confidence::High,
                FindingAction::Remove,
                around(text, needle),
                "adaptive thinking supersedes the incantation; depth is controlled by effort, not prose",
            );
        }
    }
    // Group 1d — retired model names and request-config fossils in prompt text.
    for needle in [
        "claude-2",
        "claude-3",
        "claude-instant",
        "claude-opus-4",
        "claude-sonnet-4",
        "gpt-4",
        "budget_tokens",
    ] {
        if lower.contains(needle) {
            add(
                Pattern::StaleModelName,
                Confidence::High,
                FindingAction::Flag,
                around(text, needle),
                "the prompt names a retired model or a request parameter current models reject",
            );
        }
    }
    // Group 1c — step-by-step choreography for judgment work.
    if lower.contains("step 1") && (lower.contains("step 2") || lower.contains("step 3")) {
        add(
            Pattern::WrongAltitude,
            Confidence::Medium,
            FindingAction::Flag,
            first_line(text),
            "current models plan without a handwritten script; state the outcome, not the steps",
        );
    }
    // Group 1a — pressure density. A single emphasis is a scoped fix; a run of them is a register.
    let pressure = ["must", "never", "always", "critical", "important"]
        .iter()
        .map(|word| lower.matches(word).count())
        .sum::<usize>();
    if pressure >= 3 {
        add(
            Pattern::RedundantConstraint,
            Confidence::Medium,
            FindingAction::Flag,
            first_line(text),
            "several absolute markers at once stop carrying information and over-apply on instruction-following models",
        );
    }
    // Group 1e — a run of unconditional prohibitions.
    let prohibitions = text
        .lines()
        .filter(|line| {
            let line = line.trim_start().to_ascii_lowercase();
            line.starts_with("do not") || line.starts_with("never") || line.starts_with("avoid")
        })
        .count();
    if prohibitions >= 3 {
        add(
            Pattern::ContradictoryRule,
            Confidence::Medium,
            FindingAction::Flag,
            first_line(text),
            "describe the desired behavior positively; a prohibition list anchors the failure it enumerates",
        );
    }
    // Group 1f — numeric output ceilings and update choreography.
    for needle in ["under ", "at most ", "every "] {
        if lower.contains(needle)
            && (lower.contains(" word")
                || lower.contains(" sentence")
                || lower.contains(" bullet")
                || lower.contains("tool call"))
        {
            add(
                Pattern::OverSpecifiedFormat,
                Confidence::Medium,
                FindingAction::Flag,
                around(text, needle),
                "numeric output caps and fixed update cadences were tuned against an older model's verbosity",
            );
        }
    }
    // Group 1a — leftover hedges on actual requirements.
    for needle in ["try to ", "if possible"] {
        if lower.contains(needle) {
            add(
                Pattern::DatedInstruction,
                Confidence::Low,
                FindingAction::Flag,
                around(text, needle),
                "a hedge is read literally as permission to under-deliver; state the requirement",
            );
        }
    }
    // Group 4 — a per-call prefix interpolated ahead of the stable instruction text.
    if cache_hostile_order(text) {
        add(
            Pattern::CacheHostileOrder,
            Confidence::Medium,
            FindingAction::Flag,
            first_line(text),
            "a per-run prefix before the stable text defeats prompt caching; put stable content first",
        );
    }

    out
}

/// The parsed JSON descriptor of a non-`System` recipe section item, when the item is one.
fn recipe_descriptor(item: &SurfaceItem) -> Option<Value> {
    if !item.location.starts_with("recipe:") {
        return None;
    }
    let value: Value = serde_json::from_str(&item.text).ok()?;
    let object = value.as_object()?;
    (object.contains_key("source_kind") && object.contains_key("selector")).then_some(value)
}

/// The largest selector count before it is flagged as likely to exceed the prompt budget.
const MAX_SELECTION_CAP: u64 = 16;

/// Signals for an inventoried recipe section descriptor: selector counts above
/// [`MAX_SELECTION_CAP`] are flagged medium ("large selection may exceed prompt budget"). The
/// descriptor text is structured metadata, not prompt instructions, so the free-text pattern
/// groups do not run over it — high-confidence blocking behaviour stays exactly as it was.
fn recipe_descriptor_signals(item: &SurfaceItem, descriptor: &Value) -> Vec<FindingDraft> {
    let source_kind = descriptor
        .get("source_kind")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let fields: &[&str] = match source_kind {
        "memory" => &["limit", "step_limit"],
        "knowledge" => &["top_k"],
        _ => &[],
    };
    let Some(selector) = descriptor.get("selector") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for field in fields {
        let Some(count) = selector.get(*field).and_then(Value::as_u64) else {
            continue;
        };
        if count > MAX_SELECTION_CAP {
            out.push(FindingDraft {
                location: item.location.clone(),
                evidence: format!(
                    "{source_kind} selector {field}={count} exceeds {MAX_SELECTION_CAP}: large selection may exceed prompt budget"
                ),
                pattern: Pattern::OverSpecifiedFormat,
                why_obsolete: "a large selection inflates the prompt part and makes a budget refusal \
                                likely; select fewer items"
                    .to_owned(),
                confidence: Confidence::Medium,
                action: FindingAction::Flag,
                replacement: None,
            });
        }
    }
    out
}

/// True when a template opens with a `{{…}}` interpolation and then carries substantial static text.
fn cache_hostile_order(text: &str) -> bool {
    let trimmed = text.trim_start();
    if !trimmed.starts_with("{{") {
        return false;
    }
    let Some(close) = trimmed.find("}}") else {
        return false;
    };
    let rest = trimmed[close + 2..].trim();
    rest.len() >= 40 && !rest.starts_with("{{")
}

fn first_line(text: &str) -> String {
    let line = text.lines().next().unwrap_or(text).trim();
    line.chars().take(200).collect()
}

fn around(text: &str, needle: &str) -> String {
    let lower = text.to_ascii_lowercase();
    let Some(at) = lower.find(needle) else {
        return first_line(text);
    };
    let start = text[..at]
        .char_indices()
        .rev()
        .nth(40)
        .map_or(0, |(index, _)| index);
    text[start..]
        .chars()
        .take(200)
        .collect::<String>()
        .trim()
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(text: &str) -> SurfaceItem {
        SurfaceItem {
            location: "process_step:abc".to_owned(),
            text: text.to_owned(),
            identity: None,
            descriptor: false,
        }
    }

    #[test]
    fn a_thinking_incantation_is_a_high_confidence_finding() {
        let findings = signals_for(&item("Think step by step and answer."));
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].pattern, Pattern::ObsoleteApiFeature);
        assert_eq!(findings[0].confidence, Confidence::High);
    }

    #[test]
    fn a_retired_model_name_is_high_confidence() {
        let findings = signals_for(&item("Use claude-3-sonnet for this step."));
        assert!(
            findings
                .iter()
                .any(|finding| finding.pattern == Pattern::StaleModelName
                    && finding.confidence == Confidence::High)
        );
    }

    #[test]
    fn pressure_density_is_medium_and_a_single_marker_is_not_a_finding() {
        assert!(signals_for(&item("You MUST return JSON.")).is_empty());
        let findings = signals_for(&item(
            "You MUST return JSON. NEVER add prose. ALWAYS include the id. CRITICAL: be exact.",
        ));
        assert!(
            findings
                .iter()
                .any(|finding| finding.pattern == Pattern::RedundantConstraint
                    && finding.confidence == Confidence::Medium)
        );
    }

    #[test]
    fn clean_text_produces_nothing_and_two_scans_agree() {
        let items = vec![
            item("Summarise the ticket in one paragraph for the on-call engineer."),
            SurfaceItem {
                location: "process:xyz".to_owned(),
                text: "title: Triage".to_owned(),
                identity: None,
                descriptor: false,
            },
        ];
        let first = scan(&items);
        let second = scan(&items);
        assert!(
            first.is_empty(),
            "a clean surface changes nothing: {first:?}"
        );
        assert_eq!(first, second);
    }

    #[test]
    fn a_volatile_prefix_before_stable_text_is_cache_hostile() {
        let findings = signals_for(&item(
            "{{card.id}} Read the following policy carefully and answer with the exact clause.",
        ));
        assert!(
            findings
                .iter()
                .any(|finding| finding.pattern == Pattern::CacheHostileOrder)
        );
        // Stable text first is not a finding.
        assert!(signals_for(&item(
            "Read the following policy carefully and answer with the exact clause for {{card.id}}."
        ))
        .is_empty());
    }

    #[test]
    fn findings_are_deterministic_and_deduplicated() {
        let items = vec![item("Think step by step. Think step by step.")];
        let findings = scan(&items);
        assert_eq!(
            findings.len(),
            1,
            "one finding per location and pattern: {findings:?}"
        );
    }

    #[test]
    fn recipe_items_inventory_every_section_with_system_text_and_non_system_descriptor() {
        let definition = conveyor_domain::prompt::PromptDefinition {
            key: "agent_custom".to_owned(),
            version: 2,
            title: "Custom".to_owned(),
            sections: vec![
                conveyor_domain::prompt::PromptSection {
                    position: 1,
                    source: PromptSource::System,
                    required: true,
                    template: "Think step by step and answer.".to_owned(),
                    selector: serde_json::json!({}),
                    budget_chars: None,
                },
                conveyor_domain::prompt::PromptSection {
                    position: 2,
                    source: PromptSource::Memory,
                    required: false,
                    template: String::new(),
                    selector: serde_json::json!({"limit": 4}),
                    budget_chars: Some(500),
                },
                conveyor_domain::prompt::PromptSection {
                    position: 3,
                    source: PromptSource::System,
                    required: false,
                    template: "   ".to_owned(),
                    selector: serde_json::json!({}),
                    budget_chars: None,
                },
                conveyor_domain::prompt::PromptSection {
                    position: 4,
                    source: PromptSource::System,
                    required: false,
                    template: "Answer briefly.".to_owned(),
                    selector: serde_json::json!({}),
                    budget_chars: None,
                },
            ],
            budget_chars: None,
        };
        let record = PromptRecord {
            id: uuid::Uuid::nil(),
            definition,
            status: "draft".to_owned(),
            superseded_by: None,
            deprecation_note: None,
            prepare: conveyor_domain::prompt::PreparePolicy::default(),
        };
        let items = recipe_items(&record);
        assert_eq!(
            items.len(),
            3,
            "the non-empty system sections and the non-system descriptor: {items:?}"
        );
        // System behaviour is unchanged: raw template, same location and identity.
        assert_eq!(items[0].location, "recipe:agent_custom@2#1");
        assert_eq!(items[0].text, "Think step by step and answer.");
        let sha = crate::spec::sha256_hex(items[0].text.as_bytes());
        assert_eq!(
            items[0].identity.as_deref(),
            Some(format!("agent_custom@2 sha256:{sha}").as_str())
        );
        // Non-system section: stable compact JSON descriptor with its own text hash as identity.
        assert_eq!(items[1].location, "recipe:agent_custom@2#2");
        let expected_descriptor = serde_json::to_string(&serde_json::json!({
            "source_kind": "memory",
            "required": false,
            "selector": {"limit": 4},
            "budget_chars": 500,
        }))
        .expect("descriptor serializes");
        assert_eq!(items[1].text, expected_descriptor);
        let descriptor: serde_json::Value =
            serde_json::from_str(&items[1].text).expect("descriptor is JSON");
        assert_eq!(descriptor["source_kind"], "memory");
        assert_eq!(descriptor["required"], false);
        assert_eq!(descriptor["selector"], serde_json::json!({"limit": 4}));
        assert_eq!(descriptor["budget_chars"], 500);
        let descriptor_sha = crate::spec::sha256_hex(items[1].text.as_bytes());
        assert_eq!(
            items[1].identity.as_deref(),
            Some(format!("agent_custom@2 sha256:{descriptor_sha}").as_str())
        );
        assert_eq!(items[2].location, "recipe:agent_custom@2#4");
        assert_eq!(items[2].text, "Answer briefly.");
        assert!(
            items.iter().all(|item| !item.location.contains("#3")),
            "an empty system section is still skipped"
        );
        let findings = query_items(&items);
        assert!(blocking_high(&findings), "1d is high confidence");
    }

    #[test]
    fn a_large_selection_selector_is_a_medium_non_blocking_signal() {
        let definition = conveyor_domain::prompt::PromptDefinition {
            key: "selection_caps".to_owned(),
            version: 1,
            title: "Selection caps".to_owned(),
            sections: vec![
                conveyor_domain::prompt::PromptSection {
                    position: 1,
                    source: PromptSource::System,
                    required: true,
                    template: "Answer from the selected knowledge.".to_owned(),
                    selector: serde_json::json!({}),
                    budget_chars: None,
                },
                conveyor_domain::prompt::PromptSection {
                    position: 2,
                    source: PromptSource::Knowledge,
                    required: false,
                    template: String::new(),
                    selector: serde_json::json!({"top_k": 32}),
                    budget_chars: None,
                },
                conveyor_domain::prompt::PromptSection {
                    position: 3,
                    source: PromptSource::Memory,
                    required: false,
                    template: String::new(),
                    selector: serde_json::json!({"limit": 20, "step_limit": 4}),
                    budget_chars: None,
                },
            ],
            budget_chars: None,
        };
        let record = PromptRecord {
            id: uuid::Uuid::nil(),
            definition,
            status: "draft".to_owned(),
            superseded_by: None,
            deprecation_note: None,
            prepare: conveyor_domain::prompt::PreparePolicy::default(),
        };
        let items = recipe_items(&record);
        let findings = query_items(&items);
        assert!(
            !blocking_high(&findings),
            "preparation signals never block: {findings:?}"
        );
        let large: Vec<_> = findings
            .iter()
            .filter(|finding| {
                finding
                    .evidence
                    .contains("large selection may exceed prompt budget")
            })
            .collect();
        assert_eq!(
            large.len(),
            2,
            "knowledge top_k and memory limit: {findings:?}"
        );
        assert!(large.iter().all(|finding| {
            finding.pattern == Pattern::OverSpecifiedFormat
                && finding.confidence == Confidence::Medium
        }));
        assert!(
            large
                .iter()
                .any(|finding| finding.location == "recipe:selection_caps@1#2")
        );
        assert!(
            large
                .iter()
                .any(|finding| finding.location == "recipe:selection_caps@1#3")
        );
        // A selection at or below the cap is clean.
        let mut small = record.clone();
        small.definition.sections[1].selector = serde_json::json!({"top_k": 16});
        small.definition.sections[2].selector = serde_json::json!({"limit": 8, "step_limit": 8});
        assert!(
            query_items(&recipe_items(&small)).is_empty(),
            "small selections produce no preparation finding"
        );
    }

    #[test]
    fn missing_budget_and_default_prepare_are_low_recipe_signals() {
        let mut record = PromptRecord {
            id: uuid::Uuid::nil(),
            definition: conveyor_domain::prompt::PromptDefinition {
                key: "unbounded_selection".to_owned(),
                version: 1,
                title: "Unbounded selection".to_owned(),
                sections: vec![
                    conveyor_domain::prompt::PromptSection {
                        position: 1,
                        source: PromptSource::System,
                        required: true,
                        template: "Answer from the supplied context.".to_owned(),
                        selector: serde_json::json!({}),
                        budget_chars: None,
                    },
                    conveyor_domain::prompt::PromptSection {
                        position: 2,
                        source: PromptSource::Knowledge,
                        required: false,
                        template: String::new(),
                        selector: serde_json::json!({"top_k": 4}),
                        budget_chars: None,
                    },
                ],
                budget_chars: None,
            },
            status: "draft".to_owned(),
            superseded_by: None,
            deprecation_note: None,
            prepare: PreparePolicy::default(),
        };
        let findings = recipe_findings(&record);
        assert!(!blocking_high(&findings), "{findings:?}");
        let low: Vec<_> = findings
            .iter()
            .filter(|finding| finding.confidence == Confidence::Low)
            .collect();
        assert_eq!(
            low.len(),
            2,
            "missing budget and default prepare: {findings:?}"
        );
        assert!(
            low.iter()
                .all(|finding| finding.pattern == Pattern::MissingStructure)
        );
        assert!(
            low.iter()
                .any(|finding| finding.evidence.contains("no whole-prompt budget_chars"))
        );
        assert!(
            low.iter()
                .any(|finding| finding.evidence.contains("default prepare policy"))
        );
        assert!(
            low.iter()
                .all(|finding| finding.location == "recipe:unbounded_selection@1#2")
        );

        // Authored budget + non-default prepare policy tighten the recipe: no low signal remains.
        record.definition.budget_chars = Some(10_000);
        record.prepare = PreparePolicy {
            knowledge_budget_chars: Some(4_000),
            ..PreparePolicy::default()
        };
        let tightened = recipe_findings(&record);
        assert!(
            tightened
                .iter()
                .all(|finding| finding.confidence != Confidence::Low),
            "a budgeted, tightened recipe has no preparation warning: {tightened:?}"
        );
    }
}
