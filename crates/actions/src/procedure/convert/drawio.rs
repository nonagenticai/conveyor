#![forbid(unsafe_code)]
//! The draw.io (mxfile) reader behind T16's process-document ingestion (SPEC_V2 §5.6, D53).
//!
//! A draw.io export is untrusted input. It is read with `quick-xml`'s pull parser — no DOM, no
//! entity resolver — and a compressed `<diagram>` page is decoded (base64 → raw deflate → percent
//! decoding) under the same document cap before the inner `<mxGraphModel>` is read. Only the
//! process name, the activities (`kind = "computed"`), the gateways (`kind = "gate"`) and the
//! event anchors leave this module. Element text is never interpreted and nothing read here is
//! executed; a broken document is an ordinary [`ConvertError`], never a panic.
//!
//! An `mxCell` with `vertex="1"` is classified by its `style`:
//! - a rhombus / decision shape is a **gateway**;
//! - an ellipse / terminator shape is an **event anchor** (a routed target, not a step);
//! - a swimlane / container / group / text / note shape is not a step and is recorded in
//!   [`ProcessDraft::notes`];
//! - any other labelled vertex is an **activity**.
//!
//! `mxCell` elements with `edge="1"` carry `source`, `target` and the outcome `value`. A gateway's
//! outgoing edges must each name an outcome (its label) and resolve to a step or an event, and the
//! draft keeps the outcome→target map the run engine routes on. Anything the conversion cannot
//! carry — a container, a text annotation, an unlabelled vertex, an edge with a missing endpoint,
//! a label on a non-gateway edge, and a document-order fallback — becomes a note naming the cell.

use std::collections::{HashMap, HashSet};
use std::io::Read;

use base64::Engine as _;
use quick_xml::Reader;
use quick_xml::events::{BytesCData, BytesRef, BytesStart, BytesText, Event};

use super::{
    ConvertError, DEFAULT_MAX_TRAVERSALS, GatewayFlow, MAX_DOCUMENT_BYTES, ProcessDraft,
    ProcessEnd, ProcessRouting, ProcessStep, RouteTarget, attribute, attributes_of,
    gateway_routing, local_name, order_steps, pick, plain_text,
};

/// A draw.io cell as one pass over the document collected it.
#[derive(Debug, Clone, Default)]
struct Cell {
    id: String,
    value: String,
    style: String,
    vertex: bool,
    edge: bool,
    source: Option<String>,
    target: Option<String>,
}

/// One edge cell as both readers reduce it.
#[derive(Debug, Clone)]
struct Edge {
    id: String,
    source: Option<String>,
    target: Option<String>,
    label: String,
}

/// Where a vertex cell lives in the draft.
#[derive(Debug, Clone, Copy)]
enum NodeRole {
    Step(usize),
    End,
}

/// Parse a draw.io export into a draft process.
///
/// Accepts an `<mxfile>` carrying a `<diagram>` (an uncompressed `<mxGraphModel>` child or a
/// compressed base64/deflate page) and a bare `<mxGraphModel>`. Refused with [`ConvertError`]:
/// input over [`MAX_DOCUMENT_BYTES`], input that is not draw.io XML, a compressed page that does
/// not decode, and an export that carries no diagram cells.
pub fn parse(xml: &[u8]) -> Result<ProcessDraft, ConvertError> {
    if xml.len() > MAX_DOCUMENT_BYTES {
        return Err(ConvertError::new(format!(
            "the draw.io document is {} bytes, over the {MAX_DOCUMENT_BYTES}-byte cap",
            xml.len()
        )));
    }
    let collected = collect(xml, 0)?;
    build_draft(collected)
}

/// What one pass over the outer or inner XML collected.
struct Collected {
    cells: Vec<Cell>,
    notes: Vec<String>,
    process_name: Option<String>,
}

fn collect(xml: &[u8], depth: usize) -> Result<Collected, ConvertError> {
    let mut reader = Reader::from_reader(xml);
    let mut state = State::default();
    loop {
        let event = reader
            .read_event()
            .map_err(|error| ConvertError::new(format!("not well-formed draw.io XML: {error}")))?;
        match event {
            Event::Start(element) => state.visit(&element, true)?,
            Event::Empty(element) => state.visit(&element, false)?,
            Event::End(element) => {
                let tag = element.name();
                state.close(local_name(tag.as_ref()));
            }
            Event::Text(text) => state.text(&text)?,
            Event::CData(text) => state.cdata(&text),
            Event::GeneralRef(reference) => state.reference(&reference)?,
            Event::Eof => break,
            _ => {}
        }
    }
    if !state.saw_root {
        return Err(ConvertError::new(
            "the document is not a draw.io export: it carries no <mxfile> or <mxGraphModel> element",
        ));
    }
    let mut notes = std::mem::take(&mut state.notes);
    if state.diagram_count > 1 {
        notes.push(format!(
            "the draw.io export has {} pages; only the first page is converted",
            state.diagram_count
        ));
    }
    let (cells, process_name) = if !state.cells.is_empty()
        || state.graph_model_in_diagram
        || state.diagram_text.trim().is_empty()
    {
        (state.cells, state.first_diagram_name)
    } else {
        if depth >= 2 {
            return Err(ConvertError::new(
                "the draw.io diagram nests a compressed page more than once; export the XML \
                 uncompressed",
            ));
        }
        let inner = decode_compressed_diagram(&state.diagram_text)?;
        let inner = collect(inner.as_bytes(), depth + 1)?;
        notes.extend(inner.notes);
        (inner.cells, state.first_diagram_name.or(inner.process_name))
    };
    if cells.is_empty() {
        return Err(ConvertError::new(
            "the draw.io export carries no diagram cells",
        ));
    }
    Ok(Collected {
        cells,
        notes,
        process_name,
    })
}

/// Decode a `<diagram>`'s text: raw XML, or draw.io's base64 → raw deflate → URL-encoded XML.
fn decode_compressed_diagram(text: &str) -> Result<String, ConvertError> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(ConvertError::new("the draw.io diagram is empty"));
    }
    if trimmed.starts_with('<') {
        return Ok(trimmed.to_owned());
    }
    let compact: String = trimmed
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect();
    let compressed = base64::engine::general_purpose::STANDARD
        .decode(compact.as_str())
        .map_err(|error| {
            ConvertError::new(format!(
                "the draw.io diagram is neither XML nor valid base64: {error}"
            ))
        })?;
    if compressed.len() > MAX_DOCUMENT_BYTES {
        return Err(ConvertError::new(format!(
            "the compressed draw.io diagram is {} bytes, over the {MAX_DOCUMENT_BYTES}-byte cap",
            compressed.len()
        )));
    }
    let decoder = flate2::read::DeflateDecoder::new(compressed.as_slice());
    let mut inflated = Vec::new();
    decoder
        .take((MAX_DOCUMENT_BYTES as u64) + 1)
        .read_to_end(&mut inflated)
        .map_err(|error| {
            ConvertError::new(format!(
                "the compressed draw.io diagram could not be decompressed: {error}"
            ))
        })?;
    if inflated.len() > MAX_DOCUMENT_BYTES {
        return Err(ConvertError::new(format!(
            "the decompressed draw.io diagram is over the {MAX_DOCUMENT_BYTES}-byte cap"
        )));
    }
    percent_decode(&inflated)
}

fn percent_decode(bytes: &[u8]) -> Result<String, ConvertError> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            if index + 2 >= bytes.len() {
                return Err(ConvertError::new(
                    "the draw.io diagram carries a truncated percent escape",
                ));
            }
            let high = hex_value(bytes[index + 1]).ok_or_else(|| {
                ConvertError::new("the draw.io diagram carries a malformed percent escape")
            })?;
            let low = hex_value(bytes[index + 2]).ok_or_else(|| {
                ConvertError::new("the draw.io diagram carries a malformed percent escape")
            })?;
            out.push((high << 4) | low);
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(out).map_err(|error| {
        ConvertError::new(format!(
            "the decompressed draw.io diagram is not UTF-8: {error}"
        ))
    })
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Everything one pass over the XML collects.
#[derive(Debug, Default)]
struct State {
    saw_root: bool,
    diagram_count: usize,
    first_diagram_name: Option<String>,
    inside_diagram: bool,
    inside_graph_model: bool,
    graph_model_in_diagram: bool,
    diagram_text: String,
    cells: Vec<Cell>,
    notes: Vec<String>,
}

impl State {
    fn visit(&mut self, element: &BytesStart<'_>, is_start: bool) -> Result<(), ConvertError> {
        let tag = element.name();
        let local = local_name(tag.as_ref());
        let attributes = attributes_of(element)?;
        match local {
            "mxfile" => self.saw_root = true,
            "mxGraphModel" => {
                self.saw_root = true;
                if self.diagram_count <= 1 {
                    self.inside_graph_model = is_start;
                    if self.inside_diagram && is_start {
                        self.graph_model_in_diagram = true;
                    }
                }
            }
            "diagram" => {
                self.diagram_count += 1;
                if self.diagram_count == 1 {
                    self.inside_diagram = is_start;
                    self.first_diagram_name =
                        pick(attribute(&attributes, "name")).map(str::to_owned);
                }
            }
            "mxCell" if self.diagram_count <= 1 => {
                let cell = Cell {
                    id: pick(attribute(&attributes, "id")).unwrap_or("").to_owned(),
                    value: attribute(&attributes, "value").unwrap_or("").to_owned(),
                    style: attribute(&attributes, "style").unwrap_or("").to_owned(),
                    vertex: is_truthy(attribute(&attributes, "vertex")),
                    edge: is_truthy(attribute(&attributes, "edge")),
                    source: pick(attribute(&attributes, "source")).map(str::to_owned),
                    target: pick(attribute(&attributes, "target")).map(str::to_owned),
                };
                self.cells.push(cell);
            }
            _ => {}
        }
        Ok(())
    }

    fn close(&mut self, local: &str) {
        match local {
            "diagram" => {
                if self.diagram_count == 1 {
                    self.inside_diagram = false;
                }
            }
            "mxGraphModel" => {
                if self.diagram_count <= 1 {
                    self.inside_graph_model = false;
                }
            }
            _ => {}
        }
    }

    fn text(&mut self, text: &BytesText<'_>) -> Result<(), ConvertError> {
        if self.inside_diagram && !self.inside_graph_model {
            let value = quick_xml::escape::unescape(text).map_err(|error| {
                ConvertError::new(format!("the draw.io diagram text is not valid: {error}"))
            })?;
            self.diagram_text.push_str(&value);
        }
        Ok(())
    }

    fn cdata(&mut self, text: &BytesCData<'_>) {
        if self.inside_diagram && !self.inside_graph_model {
            self.diagram_text.push_str(text.as_ref());
        }
    }

    fn reference(&mut self, reference: &BytesRef<'_>) -> Result<(), ConvertError> {
        if !self.inside_diagram || self.inside_graph_model {
            return Ok(());
        }
        if let Some(character) = reference.resolve_char_ref().map_err(|error| {
            ConvertError::new(format!("the draw.io diagram text is not valid: {error}"))
        })? {
            self.diagram_text.push(character);
            return Ok(());
        }
        let name: &str = reference;
        match quick_xml::escape::resolve_predefined_entity(name) {
            Some(value) => self.diagram_text.push_str(value),
            None => {
                self.diagram_text.push('&');
                self.diagram_text.push_str(name);
                self.diagram_text.push(';');
            }
        }
        Ok(())
    }
}

fn is_truthy(value: Option<&str>) -> bool {
    matches!(value.map(str::trim), Some("1" | "true" | "TRUE" | "True"))
}

fn style_parts(style: &str) -> Vec<&str> {
    style
        .split(';')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect()
}

fn shape_is_gateway(style: &str) -> bool {
    style.contains("rhombus")
        || style.contains("shape=decision")
        || style.contains("shape=diamond")
        || style.contains("diamond")
}

fn shape_is_container(style: &str) -> bool {
    style.contains("swimlane")
        || style.contains("shape=pool")
        || style.contains("shape=table")
        || style.contains("container=1")
        || style.starts_with("group")
        || style_parts(style)
            .iter()
            .any(|part| matches!(*part, "group" | "swimlane" | "container"))
}

fn shape_is_text(style: &str) -> bool {
    style.contains("shape=text")
        || style.contains("shape=note")
        || style.contains("shape=callout")
        || style_parts(style).iter().any(|part| *part == "text")
}

fn shape_is_event(style: &str) -> bool {
    style.contains("ellipse")
        || style.contains("terminator")
        || style.contains("shape=start")
        || style.contains("shape=end")
}

fn label_suffix(label: &str) -> String {
    format!(" ({label})")
}

fn build_draft(collected: Collected) -> Result<ProcessDraft, ConvertError> {
    let Collected {
        cells,
        mut notes,
        process_name,
    } = collected;
    let mut steps: Vec<ProcessStep> = Vec::new();
    let mut ends: Vec<ProcessEnd> = Vec::new();
    let mut node_roles: HashMap<String, NodeRole> = HashMap::new();
    let mut nodes: Vec<String> = Vec::new();
    let mut gateways: Vec<(String, usize)> = Vec::new();
    let mut edges: Vec<Edge> = Vec::new();

    for cell in &cells {
        let style_lower = cell.style.to_ascii_lowercase();
        if style_lower.contains("edgelabel") {
            continue;
        }
        let id = cell.id.trim();
        if id.is_empty() {
            notes.push("a draw.io cell carries no id and is not a step".to_owned());
            continue;
        }
        if cell.edge {
            edges.push(Edge {
                id: id.to_owned(),
                source: cell.source.clone(),
                target: cell.target.clone(),
                label: plain_text(&cell.value),
            });
            continue;
        }
        if !cell.vertex {
            continue;
        }
        let value = plain_text(&cell.value);
        if shape_is_container(&style_lower) {
            notes.push(format!(
                "the draw.io cell `{id}`{} is a container shape, not a step",
                label_suffix(&value)
            ));
            continue;
        }
        if shape_is_text(&style_lower) {
            notes.push(format!(
                "the draw.io cell `{id}`{} is a text annotation, not a step",
                label_suffix(&value)
            ));
            continue;
        }
        if value.is_empty() {
            notes.push(format!(
                "the draw.io vertex `{id}` has no label and is not a step"
            ));
            continue;
        }
        if shape_is_event(&style_lower) {
            let end_index = ends.len();
            ends.push(ProcessEnd {
                id: id.to_owned(),
                name: value.clone(),
            });
            notes.push(format!(
                "the draw.io event `{id}` ({value}) is a traversal anchor, not a step"
            ));
            if !node_roles.contains_key(id) {
                node_roles.insert(id.to_owned(), NodeRole::End);
                nodes.push(id.to_owned());
            }
            continue;
        }
        let is_gate = shape_is_gateway(&style_lower);
        let step_index = steps.len();
        steps.push(ProcessStep {
            name: value.clone(),
            kind: if is_gate { "gate" } else { "computed" },
            action_text: id.to_owned(),
            routing: ProcessRouting::default(),
            human: false,
        });
        if is_gate {
            gateways.push((id.to_owned(), step_index));
        }
        if !node_roles.contains_key(id) {
            node_roles.insert(id.to_owned(), NodeRole::Step(step_index));
            nodes.push(id.to_owned());
        }
    }

    // Resolve every gateway's outgoing edges into its outcome → target map.
    let mut walk_edges: Vec<(String, String)> = Vec::new();
    for (gateway_id, step_index) in &gateways {
        let label = steps[*step_index].name.clone();
        let outgoing: Vec<&Edge> = edges
            .iter()
            .filter(|edge| edge.source.as_deref() == Some(gateway_id.as_str()))
            .collect();
        let mut flows: Vec<GatewayFlow> = Vec::with_capacity(outgoing.len());
        for edge in &outgoing {
            let Some(target) = edge.target.as_deref() else {
                return Err(ConvertError::new(format!(
                    "the gateway {label}'s edge `{}` carries no target; point it at a step or an \
                     end event",
                    edge.id
                )));
            };
            let route_target = match node_roles.get(target) {
                Some(NodeRole::Step(_)) => RouteTarget::Step(target.to_owned()),
                Some(NodeRole::End) => RouteTarget::End(target.to_owned()),
                None => {
                    return Err(ConvertError::new(format!(
                        "the gateway {label}'s edge `{}` points at `{target}`, which is neither a \
                         step nor an end event; point it at an existing id",
                        edge.id
                    )));
                }
            };
            flows.push(GatewayFlow {
                id: Some(edge.id.clone()),
                outcome_text: if edge.label.trim().is_empty() {
                    None
                } else {
                    Some(edge.label.clone())
                },
                target: route_target,
            });
            walk_edges.push((gateway_id.clone(), target.to_owned()));
        }
        let routing = gateway_routing(&label, &flows, false, DEFAULT_MAX_TRAVERSALS)?;
        steps[*step_index].routing = routing;
    }

    // Walk edges that leave a step: gateways already routed above; every other edge resolves and
    // may still carry a label that the draft records as a note.
    for edge in &edges {
        let Some(source) = edge.source.as_deref() else {
            notes.push(format!(
                "the draw.io edge `{}` has no source or target; it is not routed",
                edge.id
            ));
            continue;
        };
        let Some(target) = edge.target.as_deref() else {
            let source_is_gateway = node_roles.get(source).is_some_and(
                |role| matches!(role, NodeRole::Step(index) if steps[*index].kind == "gate"),
            );
            if !source_is_gateway {
                notes.push(format!(
                    "the draw.io edge `{}` has no source or target; it is not routed",
                    edge.id
                ));
            }
            continue;
        };
        if matches!(node_roles.get(source), Some(NodeRole::Step(index)) if steps[*index].kind == "gate")
        {
            continue;
        }
        if !node_roles.contains_key(source) || !node_roles.contains_key(target) {
            notes.push(format!(
                "the draw.io edge `{}` points at an element that is not a step or an event; it is \
                 not routed",
                edge.id
            ));
            continue;
        }
        if !edge.label.is_empty() {
            notes.push(format!(
                "the draw.io edge `{}` carries the label `{}`; only a gateway's outgoing edge \
                 names an outcome",
                edge.id, edge.label
            ));
        }
        walk_edges.push((source.to_owned(), target.to_owned()));
    }

    let step_ids: HashSet<String> = steps.iter().map(|step| step.action_text.clone()).collect();
    let (ordered_ids, fallback) = order_steps(&nodes, &step_ids, &walk_edges);
    if let Some(note) = fallback {
        notes.push(note);
    }
    let mut by_id: HashMap<String, ProcessStep> = steps
        .into_iter()
        .map(|step| (step.action_text.clone(), step))
        .collect();
    let ordered_steps: Vec<ProcessStep> = ordered_ids
        .into_iter()
        .filter_map(|id| by_id.remove(&id))
        .collect();
    Ok(ProcessDraft {
        process_name: process_name.unwrap_or_else(|| "draw.io diagram".to_owned()),
        steps: ordered_steps,
        ends,
        notes,
    })
}
