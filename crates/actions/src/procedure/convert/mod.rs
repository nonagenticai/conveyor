#![forbid(unsafe_code)]
//! Deterministic converters for structural process documents (T16, SPEC_V2 §5.6, decision D4).
//!
//! An RDF/OWL/Turtle document is NOT converted here: the owner decision of 2026-11-19 sends it to
//! `strata_ingest` as a knowledge pack (#413), and conveyor runs no parser, store or reasoner.
//! What remains are the three process-diagram readers — BPMN 2.0 XML, draw.io (mxfile) and Visio
//! (.vsdx) — each a pull parser over untrusted input, producing draft steps only; nothing it reads
//! is executed.
//!
//! All three readers produce the same [`ProcessDraft`] shape: activities become `computed` steps,
//! gateways become `gate` steps with outcome→target routes, and anything the converter cannot
//! carry is recorded in the draft's `notes`.

use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt;

use quick_xml::XmlVersion;
use quick_xml::events::BytesStart;

pub mod bpmn;
pub mod drawio;
pub mod visio;

pub use bpmn::{
    BpmnDraft as ProcessDraft, BpmnEnd as ProcessEnd, BpmnRoute as ProcessRoute,
    BpmnRouting as ProcessRouting, BpmnStep as ProcessStep, DEFAULT_MAX_TRAVERSALS, RouteTarget,
};

/// The largest document accepted by the diagram readers, in bytes: an SOP diagram is tens of
/// kilobytes, and a cap keeps a hostile upload from making a reader the expensive part of an
/// ingest. The same cap bounds each decompressed draw.io page and each Visio package part.
pub(crate) const MAX_DOCUMENT_BYTES: usize = 4 * 1024 * 1024;

/// Why a diagram document was not accepted as a process draft.
#[derive(Debug)]
pub struct ConvertError {
    /// The human-readable reason; the caller maps it to `422 converter.invalid`.
    pub detail: String,
}

impl ConvertError {
    pub(crate) fn new(detail: impl Into<String>) -> Self {
        Self {
            detail: detail.into(),
        }
    }
}

impl fmt::Display for ConvertError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.detail)
    }
}

impl std::error::Error for ConvertError {}

/// One outgoing connection of a gateway, as a draw.io or Visio reader reduced it.
pub(crate) struct GatewayFlow {
    /// The connection's id, for the refusal detail.
    pub id: Option<String>,
    /// The outcome label the connection declares.
    pub outcome_text: Option<String>,
    /// Where the outcome goes.
    pub target: RouteTarget,
}

/// The routing a gateway declares, or the refusal naming what the diagram must fix.
///
/// The shape matches the BPMN gateway's (`approved`/`rejected` normalised, a single outgoing
/// connection becoming the default). `require_decisions` additionally demands that both
/// `bpmn_gateway` decisions resolve — true for executable BPMN processes, false for draw.io and
/// Visio drafts, which carry the diagram's own outcome vocabulary.
pub(crate) fn gateway_routing(
    label: &str,
    flows: &[GatewayFlow],
    require_decisions: bool,
    max_traversals: i32,
) -> Result<ProcessRouting, ConvertError> {
    if flows.is_empty() {
        return Err(ConvertError::new(format!(
            "the gateway {label} declares no outgoing connection; add the outcomes it takes"
        )));
    }
    let mut routes: Vec<ProcessRoute> = Vec::with_capacity(flows.len());
    let mut default_outcome = None;
    if flows.len() == 1 {
        let flow = &flows[0];
        let outcome = flow
            .outcome_text
            .as_deref()
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(normalize_outcome)
            .unwrap_or_else(|| "default".to_owned());
        routes.push(ProcessRoute {
            outcome: outcome.clone(),
            target: flow.target.clone(),
        });
        default_outcome = Some(outcome);
    } else {
        let mut seen: HashSet<String> = HashSet::new();
        for flow in flows {
            let Some(text) = flow
                .outcome_text
                .as_deref()
                .map(str::trim)
                .filter(|text| !text.is_empty())
            else {
                let which = flow
                    .id
                    .as_deref()
                    .map(|id| format!(" `{id}`"))
                    .unwrap_or_default();
                return Err(ConvertError::new(format!(
                    "the gateway {label}'s connection{which} has no label; label it with the outcome \
                     it carries (e.g. \"yes\" or \"no\")"
                )));
            };
            let outcome = normalize_outcome(text);
            if !seen.insert(outcome.clone()) {
                return Err(ConvertError::new(format!(
                    "the gateway {label} declares the outcome `{outcome}` twice; give each outgoing \
                     connection a distinct label"
                )));
            }
            routes.push(ProcessRoute {
                outcome,
                target: flow.target.clone(),
            });
        }
        if require_decisions {
            for decision in ["approved", "rejected"] {
                if !routes.iter().any(|route| route.outcome == decision) {
                    let declared: Vec<&str> =
                        routes.iter().map(|route| route.outcome.as_str()).collect();
                    return Err(ConvertError::new(format!(
                        "the gateway {label} declares the outcomes [{}]; the bpmn_gateway approval \
                         produces `approved` and `rejected`, so the `{decision}` decision has no \
                         route; label a connection with that decision's vocabulary (yes/approve or \
                         no/reject)",
                        declared.join(", ")
                    )));
                }
            }
        }
    }
    Ok(ProcessRouting {
        routes,
        default_outcome,
        max_traversals,
    })
}

/// Order the step ids by a breadth-first flow walk when a start node reaches every step, else
/// keep document order and return the note that records the fallback.
pub(crate) fn order_steps(
    nodes: &[String],
    step_ids: &HashSet<String>,
    edges: &[(String, String)],
) -> (Vec<String>, Option<String>) {
    let document_order: Vec<String> = nodes
        .iter()
        .filter(|id| step_ids.contains(*id))
        .cloned()
        .collect();
    if document_order.is_empty() {
        return (document_order, None);
    }
    let mut adjacency: HashMap<&str, Vec<&str>> = HashMap::new();
    let mut incoming: HashSet<&str> = HashSet::new();
    for (source, target) in edges {
        adjacency
            .entry(source.as_str())
            .or_default()
            .push(target.as_str());
        incoming.insert(target.as_str());
    }
    let starts: Vec<&str> = nodes
        .iter()
        .filter(|id| !incoming.contains(id.as_str()))
        .map(String::as_str)
        .collect();
    if starts.is_empty() {
        return (
            document_order,
            Some("the diagram has no start element; the steps keep document order".to_owned()),
        );
    }
    let walk = |start: &str| -> (Vec<String>, HashSet<String>) {
        let mut reached_steps: Vec<String> = Vec::new();
        let mut appended: HashSet<String> = HashSet::new();
        let mut seen: HashSet<String> = HashSet::new();
        let mut queue: VecDeque<String> = VecDeque::new();
        queue.push_back(start.to_owned());
        while let Some(id) = queue.pop_front() {
            if !seen.insert(id.clone()) {
                continue;
            }
            if step_ids.contains(&id) && appended.insert(id.clone()) {
                reached_steps.push(id.clone());
            }
            if let Some(targets) = adjacency.get(id.as_str()) {
                for target in targets {
                    queue.push_back((*target).to_owned());
                }
            }
        }
        (reached_steps, appended)
    };
    let mut first_failure: Option<(String, Vec<String>, HashSet<String>)> = None;
    for start in &starts {
        let start: &str = *start;
        let (reached, appended) = walk(start);
        if reached.len() == document_order.len() {
            return (reached, None);
        }
        if first_failure.is_none() {
            first_failure = Some((start.to_owned(), reached, appended));
        }
    }
    let (start, reached_steps, appended) =
        first_failure.expect("starts is non-empty when a start element exists");
    let unreached: Vec<String> = document_order
        .iter()
        .filter(|id| !appended.contains(id.as_str()))
        .map(|id| format!("`{id}`"))
        .collect();
    let note = format!(
        "the flow walk from start `{start}` reached {} of {} steps; the steps keep document order; \
         unreached: {}",
        reached_steps.len(),
        document_order.len(),
        unreached.join(", "),
    );
    (document_order, Some(note))
}

/// The local name of a tag or attribute: `bpmn:task` → `task`, `task` → `task`.
pub(crate) fn local_name(raw: &str) -> &str {
    match raw.rsplit_once(':') {
        Some((_, local)) => local,
        None => raw,
    }
}

/// The element's attributes, keyed by local name. Values are normalised (the five predefined
/// entities and character references resolved) and never fetched from anywhere.
pub(crate) fn attributes_of(
    element: &BytesStart<'_>,
) -> Result<Vec<(String, String)>, ConvertError> {
    let mut attributes = Vec::new();
    for attribute in element.attributes() {
        let attribute = attribute
            .map_err(|error| ConvertError::new(format!("an attribute is not valid: {error}")))?;
        let key = attribute.key.as_ref();
        let value = attribute
            .normalized_value(XmlVersion::Implicit1_0)
            .map_err(|error| {
                ConvertError::new(format!("the `{key}` attribute is not valid: {error}"))
            })?;
        attributes.push((local_name(key).to_owned(), value.into_owned()));
    }
    Ok(attributes)
}

/// The value of the first attribute with this local name.
pub(crate) fn attribute<'a>(attributes: &'a [(String, String)], name: &str) -> Option<&'a str> {
    attributes
        .iter()
        .find(|(key, _)| key.as_str() == name)
        .map(|(_, value)| value.as_str())
}

/// A usable attribute value: present and not empty.
pub(crate) fn pick(value: Option<&str>) -> Option<&str> {
    value.filter(|value| !value.is_empty())
}

/// Render a diagram label for a note: strip HTML tags, decode common entities and collapse
/// whitespace. Text is never interpreted — only the reviewer reads it.
pub(crate) fn plain_text(raw: &str) -> String {
    let mut stripped = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '<' {
            let mut closed = false;
            let mut collected = String::new();
            for next in chars.by_ref() {
                if next == '>' {
                    closed = true;
                    break;
                }
                collected.push(next);
            }
            if !closed {
                stripped.push('<');
                stripped.push_str(&collected);
            }
        } else {
            stripped.push(ch);
        }
    }
    let decoded = decode_entities(&stripped);
    decoded.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Decode the small entity set labels carry (`&amp;`, `&nbsp;`, numeric references).
fn decode_entities(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '&' {
            out.push(ch);
            continue;
        }
        let mut entity = String::new();
        let mut closed = false;
        while let Some(&next) = chars.peek() {
            if next == ';' {
                chars.next();
                closed = true;
                break;
            }
            if next == '&' || entity.len() > 12 {
                break;
            }
            entity.push(next);
            chars.next();
        }
        if !closed {
            out.push('&');
            out.push_str(&entity);
            continue;
        }
        match entity.as_str() {
            "amp" => out.push('&'),
            "lt" => out.push('<'),
            "gt" => out.push('>'),
            "quot" => out.push('"'),
            "apos" => out.push('\''),
            "nbsp" => out.push(' '),
            other if other.starts_with("#x") || other.starts_with("#X") => {
                match u32::from_str_radix(&other[2..], 16)
                    .ok()
                    .and_then(char::from_u32)
                {
                    Some(character) => out.push(character),
                    None => {
                        out.push('&');
                        out.push_str(other);
                        out.push(';');
                    }
                }
            }
            other if other.starts_with('#') => {
                match other[1..].parse::<u32>().ok().and_then(char::from_u32) {
                    Some(character) => out.push(character),
                    None => {
                        out.push('&');
                        out.push_str(other);
                        out.push(';');
                    }
                }
            }
            other => {
                out.push('&');
                out.push_str(other);
                out.push(';');
            }
        }
    }
    out
}

/// Normalise an outcome label to the engine's `approved`/`rejected` decisions where it matches.
/// Anything else is kept as declared, so a refusal can quote it.
pub(crate) fn normalize_outcome(text: &str) -> String {
    match text.trim().to_ascii_lowercase().as_str() {
        "yes" | "y" | "approve" | "approved" | "accept" | "accepted" | "true" | "ok"
        | "continue" | "pass" | "passed" => "approved".to_owned(),
        "no" | "n" | "reject" | "rejected" | "rollback" | "roll back" | "false" | "refuse"
        | "refused" | "fail" | "failed" | "stop" | "terminate" => "rejected".to_owned(),
        other => other.to_owned(),
    }
}
