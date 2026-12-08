#![forbid(unsafe_code)]
//! The BPMN 2.0 reader behind T16's SOP ingestion (SPEC_V2 §5.6, decision D4).
//!
//! A BPMN diagram is untrusted input. It is read with `quick-xml`'s pull parser — no DOM, no
//! entity resolver — and only three things leave this module: the process container's name, the
//! activities (`kind = "computed"`) and the gateways (`kind = "gate"`). Element text is never
//! interpreted and nothing read here is executed; a broken document is an ordinary [`BpmnError`],
//! never a panic.
//!
//! Ordering is flow-first: `sequenceFlow` edges are walked breadth-first from a start event, and
//! each activity or gateway is appended once, as reached. When the graph cannot be walked in
//! full — no start event, or an element the walk never reaches — the document order of the same
//! elements is used instead. Either way the result is deterministic and each step appears once.
//!
//! What the reader cannot step it **records**: a non-gateway flow's name or condition, a
//! non-start, non-end event, and the document-order fallback each become a [`BpmnDraft::notes`]
//! entry naming the element. A **gateway's** outgoing flows are carried, not noted: each must
//! name an outcome (its flow name, else its condition) and a target (a step or an end event), and
//! the draft keeps the outcome→target map the run engine routes on (#1577). A gateway whose
//! outcomes the binary `bpmn_gateway` approval cannot resolve is refused with the fix named,
//! never converted into a linear step. The steps are never silently reordered or invented.
//!
//! Prefixes are ignored: `bpmn:task`, `bpmn2:task` and bare `task` all match, because only the
//! local name (after the last `:`) is compared.

use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt;

use quick_xml::Reader;
use quick_xml::XmlVersion;
use quick_xml::events::{BytesCData, BytesRef, BytesStart, BytesText, Event};

/// The largest document accepted, in bytes: an SOP diagram is tens of kilobytes, and a cap keeps
/// a hostile upload from making this reader the expensive part of an ingest.
const MAX_DOCUMENT_BYTES: usize = 4 * 1024 * 1024;

/// The `kind` of a step taken from an activity.
const ACTIVITY: &str = "computed";
/// The `kind` of a step taken from a gateway.
const GATEWAY: &str = "gate";

/// A BPMN diagram reduced to the draft a process version starts from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BpmnDraft {
    /// The first `<process>` element's `name` when it carries one, else its `id`.
    pub process_name: String,
    /// The activities and gateways, in flow order when the graph can be walked, else in document
    /// order — each exactly once.
    pub steps: Vec<BpmnStep>,
    /// The end events the model declares, in document order: a routed outcome may target one,
    /// and the run records which end it reached.
    pub ends: Vec<BpmnEnd>,
    /// What the conversion could not carry, each entry naming the element or flow: a non-gateway
    /// flow's name or condition, a non-start/non-end event, and a document-order fallback. Empty
    /// when the diagram is fully stepped in flow order and every gateway is routed.
    pub notes: Vec<String>,
}

/// One draft step taken from a BPMN flow element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BpmnStep {
    /// The element's `name` attribute, else its `id`.
    pub name: String,
    /// `"computed"` for an activity, `"gate"` for a gateway.
    pub kind: &'static str,
    /// The element's `id` — the PDDL action text placeholder.
    pub action_text: String,
    /// The outcomes a gateway declares (#1577); empty for an activity.
    pub routing: BpmnRouting,
    /// A human task (`userTask`/`manualTask`): a person's work, never a registered action.
    /// The ingest states the human-SOP record only for a diagram built of these (#1639).
    pub human: bool,
}

/// One outcome a gateway declares: the label the engine resolves and where it goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BpmnRoute {
    /// The flow's name, else its condition text, normalised to the engine's approve/reject
    /// vocabulary where it matches.
    pub outcome: String,
    /// The target the outcome takes.
    pub target: RouteTarget,
}

/// Where a routed outcome goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RouteTarget {
    /// A step's element id; the ingest resolves it to the frozen position.
    Step(String),
    /// An end event's id; the ingest resolves it to the end's readable name.
    End(String),
}

/// The routing a gateway declares; [`Default`] for an activity.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BpmnRouting {
    /// The declared outcomes, in document order.
    pub routes: Vec<BpmnRoute>,
    /// The outcome an undecided `bpmn_gateway` takes, when the model names a default flow.
    pub default_outcome: Option<String>,
    /// The traversal bound: the smallest `standardLoopCharacteristics/loopMaximum` the model
    /// declares, else [`DEFAULT_MAX_TRAVERSALS`].
    pub max_traversals: i32,
}

/// One end event the model declares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BpmnEnd {
    /// The element id.
    pub id: String,
    /// The readable name, `''` when the model gives none.
    pub name: String,
}

/// The traversal bound a converted gateway carries when the model declares none. It is a safety
/// cap, not a semantic limit: the semantic bound is the activity's
/// `standardLoopCharacteristics loopMaximum`, which the validator requires for a cycle.
pub const DEFAULT_MAX_TRAVERSALS: i32 = 20;

/// Why a document was not accepted as a BPMN process.
#[derive(Debug)]
pub struct BpmnError {
    /// The human-readable reason; the caller records it, so there is no error taxonomy here.
    pub detail: String,
}

impl fmt::Display for BpmnError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.detail)
    }
}

impl std::error::Error for BpmnError {}

/// Parse a BPMN 2.0 XML document into a draft process.
///
/// `kind` on each step is `"computed"` for an activity and `"gate"` for a gateway. Anything the
/// conversion cannot carry is recorded in [`BpmnDraft::notes`] rather than dropped. Refused with
/// [`BpmnError`]: input over [`MAX_DOCUMENT_BYTES`], input that is not well-formed XML, and XML
/// that carries no `<process>` element (a bare `<definitions/>` included).
pub fn parse(xml: &[u8]) -> Result<BpmnDraft, BpmnError> {
    if xml.len() > MAX_DOCUMENT_BYTES {
        return Err(BpmnError {
            detail: format!(
                "the BPMN document is {} bytes, over the {MAX_DOCUMENT_BYTES}-byte cap",
                xml.len()
            ),
        });
    }
    let mut reader = Reader::from_reader(xml);
    let mut state = State::default();
    loop {
        let event = reader.read_event().map_err(|error| BpmnError {
            detail: format!("not well-formed XML: {error}"),
        })?;
        match event {
            Event::Start(element) => state.visit(&element, true)?,
            Event::Empty(element) => state.visit(&element, false)?,
            Event::End(element) => state.close(element.name().as_ref()),
            // Only a flow condition's text and its entity references are read; every other text
            // node is ignored, and quick-xml never resolves an external entity on its own.
            Event::Text(text) => state.text(&text)?,
            Event::CData(text) => state.cdata(&text),
            Event::GeneralRef(reference) => state.reference(&reference)?,
            Event::Eof => break,
            _ => {}
        }
    }
    state.finish()
}

/// Everything the one pass over the document collects, in document order.
#[derive(Debug, Default)]
struct State {
    /// The first `<process>` element's name, once seen.
    process_name: Option<String>,
    /// Whether a `<definitions>` element was seen at all; only shapes the refusal detail.
    definitions_seen: bool,
    /// The activities and gateways, in document order.
    elements: Vec<Element>,
    /// Element id → index into `elements`; the first occurrence wins.
    index_by_id: HashMap<String, usize>,
    /// `sequenceFlow` edges: sourceRef → targetRefs, in document order.
    flows: HashMap<String, Vec<String>>,
    /// Every `sequenceFlow` as read: the routing needs its id, name and condition.
    flows_detail: Vec<FlowDetail>,
    /// Flow id → index into `flows_detail`.
    flow_index_by_id: HashMap<String, usize>,
    /// The flow whose children (`conditionExpression`) are being read.
    open_flow_index: Option<usize>,
    /// The step element whose children are being read, and its local tag.
    open_element: Option<(usize, String)>,
    /// The end events the model declares, in document order.
    end_events: Vec<BpmnEnd>,
    /// `startEvent` ids, in document order.
    start_events: Vec<String>,
    /// Whether any `<startEvent>` element was seen, even one with no id: only shapes the
    /// fallback note, so it never claims there is none when one is merely unusable.
    start_seen: bool,
    /// The `sequenceFlow` whose children are being read; a condition belongs to it.
    open_flow: Option<String>,
    /// The flow whose `<conditionExpression>` text is being collected, once seen.
    condition_flow: Option<String>,
    /// The condition text collected so far.
    condition_text: String,
    /// What the conversion could not carry, in document order; the fallback is appended last.
    notes: Vec<String>,
}

/// One collected activity or gateway.
#[derive(Debug)]
struct Element {
    /// The `id` attribute: the action text, and the key the flow walk reaches it by.
    id: Option<String>,
    /// The `name` attribute, preferred as the step name.
    name: Option<String>,
    /// [`ACTIVITY`] or [`GATEWAY`].
    kind: &'static str,
    /// A human task (`userTask`/`manualTask`): a person's work, which can never name a
    /// registered action. A diagram built only of these derives the SOP and no process (#1639).
    human: bool,
    /// A gateway's `default` flow id, when it names one.
    default: Option<String>,
    /// The activity's declared loop bound (`standardLoopCharacteristics loopMaximum`).
    loop_bound: Option<i32>,
}

/// One `sequenceFlow` as read; the routing turns it into an outcome.
#[derive(Debug, Clone, Default)]
struct FlowDetail {
    /// The flow's id, when it has one.
    id: Option<String>,
    /// `sourceRef`.
    source: Option<String>,
    /// `targetRef`.
    target: Option<String>,
    /// The flow's `name`, when it carries one.
    name: Option<String>,
    /// The flow's `conditionExpression` text, unescaped; `''` when none.
    condition: String,
}

impl State {
    /// Take whatever this element contributes; an unknown element contributes nothing.
    ///
    /// `is_start` tells a `<sequenceFlow>` with children (which may carry a condition) from an
    /// empty one; every other element contributes the same either way.
    fn visit(&mut self, element: &BytesStart<'_>, is_start: bool) -> Result<(), BpmnError> {
        let tag = element.name();
        let local = local_name(tag.as_ref());
        let attributes = attributes_of(element)?;
        match local {
            "definitions" => self.definitions_seen = true,
            "process" => {
                if self.process_name.is_none() {
                    self.process_name = Some(
                        pick(attribute(&attributes, "name"))
                            .or_else(|| pick(attribute(&attributes, "id")))
                            .unwrap_or_default()
                            .to_owned(),
                    );
                }
            }
            "startEvent" => {
                self.start_seen = true;
                match pick(attribute(&attributes, "id")) {
                    Some(id) => self.start_events.push(id.to_owned()),
                    None => {
                        // Without an id no sequenceFlow can name it, so it cannot anchor the
                        // walk; say that rather than pretending the document has no start.
                        let label = element_label(None, pick(attribute(&attributes, "name")));
                        self.notes.push(format!(
                            "the <startEvent> {label} carries no id; it cannot anchor the flow walk"
                        ));
                    }
                }
            }
            "sequenceFlow" => {
                let id = pick(attribute(&attributes, "id")).map(str::to_owned);
                let source = pick(attribute(&attributes, "sourceRef")).map(str::to_owned);
                let target = pick(attribute(&attributes, "targetRef")).map(str::to_owned);
                let name = pick(attribute(&attributes, "name")).map(str::to_owned);
                if is_start {
                    self.open_flow = id.clone();
                }
                let index = self.flows_detail.len();
                if let Some(flow_id) = &id {
                    self.flow_index_by_id.insert(flow_id.clone(), index);
                }
                self.flows_detail.push(FlowDetail {
                    id,
                    source: source.clone(),
                    target: target.clone(),
                    name,
                    condition: String::new(),
                });
                self.open_flow_index = Some(index);
                if let (Some(source), Some(target)) = (source, target) {
                    self.flows.entry(source).or_default().push(target);
                }
            }
            "conditionExpression" => {
                if is_start {
                    self.condition_flow = Some(self.open_flow.clone().unwrap_or_default());
                    self.condition_text.clear();
                } else if let Some(index) = self.open_flow_index
                    && let Some(flow) = self.flows_detail.get_mut(index)
                {
                    // An empty condition names no outcome, exactly like an absent one.
                    flow.condition.clear();
                }
            }
            "standardLoopCharacteristics" => {
                if let Some((index, _)) = self.open_element.as_ref()
                    && let Some(maximum) = pick(attribute(&attributes, "loopMaximum"))
                        .and_then(|value| value.trim().parse::<i32>().ok())
                    && maximum > 0
                {
                    self.elements[*index].loop_bound = Some(maximum);
                }
            }
            other => {
                if let Some(kind) = step_kind(other) {
                    let id = pick(attribute(&attributes, "id")).map(str::to_owned);
                    let name = pick(attribute(&attributes, "name")).map(str::to_owned);
                    let default = pick(attribute(&attributes, "default")).map(str::to_owned);
                    if let Some(id) = &id {
                        // BPMN ids are unique; should a document repeat one, the first step
                        // keeps it and the duplicate still appears in the fallback order.
                        self.index_by_id
                            .entry(id.clone())
                            .or_insert(self.elements.len());
                    }
                    let index = self.elements.len();
                    let tag = other.to_owned();
                    self.elements.push(Element {
                        id,
                        name,
                        kind,
                        human: matches!(other, "userTask" | "manualTask"),
                        default,
                        loop_bound: None,
                    });
                    if is_start {
                        self.open_element = Some((index, tag));
                    }
                } else if other == "endEvent" {
                    // An end event is a routed target now, not a dropped anchor: the run records
                    // which end it reached (#1577).
                    match pick(attribute(&attributes, "id")) {
                        Some(id) => self.end_events.push(BpmnEnd {
                            id: id.to_owned(),
                            name: pick(attribute(&attributes, "name"))
                                .unwrap_or("")
                                .to_owned(),
                        }),
                        None => {
                            let label = element_label(None, pick(attribute(&attributes, "name")));
                            self.notes.push(format!(
                                "the <endEvent> {label} carries no id; a routed outcome cannot target it"
                            ));
                        }
                    }
                } else if other.ends_with("Event") {
                    // Events other than a start or end event are not steps and are not modelled;
                    // the walk traverses them, so a silent drop would misrepresent the flow.
                    let label = element_label(
                        pick(attribute(&attributes, "id")),
                        pick(attribute(&attributes, "name")),
                    );
                    self.notes.push(format!(
                        "the <{other}> {label} is not modelled; it is a traversal anchor only"
                    ));
                }
            }
        }
        Ok(())
    }

    /// Close the element's state; a condition's collected text becomes its flow's outcome text.
    fn close(&mut self, name: &str) {
        let local = local_name(name);
        match local {
            "conditionExpression" => {
                if let Some(index) = self.open_flow_index {
                    let text = self.condition_text.trim().to_owned();
                    if let Some(flow) = self.flows_detail.get_mut(index) {
                        flow.condition = text;
                    }
                }
                self.condition_flow = None;
            }
            "sequenceFlow" => {
                self.open_flow = None;
                self.open_flow_index = None;
            }
            _ => {
                if self
                    .open_element
                    .as_ref()
                    .is_some_and(|(_, tag)| tag == local)
                {
                    self.open_element = None;
                }
            }
        }
    }

    /// Append a condition's text while its element is open.
    fn text(&mut self, text: &BytesText<'_>) -> Result<(), BpmnError> {
        if self.condition_flow.is_some() {
            let value = quick_xml::escape::unescape(text).map_err(|error| BpmnError {
                detail: format!("a sequence flow's condition is not valid: {error}"),
            })?;
            self.condition_text.push_str(&value);
        }
        Ok(())
    }

    /// Append a condition's CDATA content; CDATA is not entity-decoded, so it is taken as
    /// written.
    fn cdata(&mut self, text: &BytesCData<'_>) {
        if self.condition_flow.is_some() {
            self.condition_text.push_str(text.as_ref());
        }
    }

    /// Append a condition's entity reference: a character reference decodes to its character,
    /// a predefined entity to its text, and an unknown one is kept as written.
    fn reference(&mut self, reference: &BytesRef<'_>) -> Result<(), BpmnError> {
        if self.condition_flow.is_none() {
            return Ok(());
        }
        if let Some(character) = reference.resolve_char_ref().map_err(|error| BpmnError {
            detail: format!("a sequence flow's condition is not valid: {error}"),
        })? {
            self.condition_text.push(character);
            return Ok(());
        }
        let name: &str = reference;
        match quick_xml::escape::resolve_predefined_entity(name) {
            Some(value) => self.condition_text.push_str(value),
            None => {
                self.condition_text.push('&');
                self.condition_text.push_str(name);
                self.condition_text.push(';');
            }
        }
        Ok(())
    }

    /// The draft, or the refusal when the document never declared a process.
    fn finish(mut self) -> Result<BpmnDraft, BpmnError> {
        let Some(process_name) = self.process_name.clone() else {
            let detail = if self.definitions_seen {
                "the document is not a BPMN process: it declares no <process> element".to_owned()
            } else {
                "the document is not BPMN: it has neither a <definitions> nor a <process> element"
                    .to_owned()
            };
            return Err(BpmnError { detail });
        };
        let order = match self.flow_order() {
            Some(order) => order,
            None => {
                self.record_fallback();
                (0..self.elements.len()).collect()
            }
        };
        let positions: HashMap<String, i32> = order
            .iter()
            .enumerate()
            .filter_map(|(index, element_index)| {
                self.elements[*element_index]
                    .id
                    .clone()
                    .map(|id| (id, i32::try_from(index + 1).unwrap_or(i32::MAX)))
            })
            .collect();
        let ends: HashMap<String, BpmnEnd> = self
            .end_events
            .iter()
            .cloned()
            .map(|end| (end.id.clone(), end))
            .collect();
        let max_traversals = self
            .elements
            .iter()
            .filter_map(|element| element.loop_bound)
            .min()
            .unwrap_or(DEFAULT_MAX_TRAVERSALS);
        let mut routing: HashMap<usize, BpmnRouting> = HashMap::new();
        for (index, element) in self.elements.iter().enumerate() {
            if element.kind == GATEWAY {
                routing.insert(
                    index,
                    self.gateway_routing(element, &positions, &ends, max_traversals)?,
                );
            }
        }
        let mut notes = std::mem::take(&mut self.notes);
        for flow in &self.flows_detail {
            let leaves_a_gateway = flow
                .source
                .as_ref()
                .and_then(|source| self.index_by_id.get(source))
                .is_some_and(|index| self.elements[*index].kind == GATEWAY);
            if leaves_a_gateway {
                continue;
            }
            if let Some(name) = &flow.name {
                notes.push(format!(
                    "sequence flow {} carries the name `{name}`; only a gateway's outgoing flow \
                     names an outcome",
                    flow_label(flow)
                ));
            }
            if !flow.condition.is_empty() {
                notes.push(format!(
                    "sequence flow {} carries the condition `{}`; only a gateway's outgoing flow \
                     carries an outcome",
                    flow_label(flow),
                    flow.condition
                ));
            }
        }
        Ok(BpmnDraft {
            process_name,
            steps: order
                .into_iter()
                .map(|index| {
                    let mut step = self.elements[index].step();
                    step.routing = routing.remove(&index).unwrap_or_default();
                    step
                })
                .collect(),
            ends: self.end_events.clone(),
            notes,
        })
    }

    /// The routing a gateway declares, or the refusal naming what the model must improve.
    ///
    /// The `bpmn_gateway` approval produces exactly two decisions, `approved` and `rejected`, so
    /// every converted gateway must resolve both: a route labelled with the decision, or the
    /// model's default flow. An outcome the gate can never produce is refused rather than
    /// carried as a route the run cannot reach.
    fn gateway_routing(
        &self,
        gateway: &Element,
        positions: &HashMap<String, i32>,
        ends: &HashMap<String, BpmnEnd>,
        max_traversals: i32,
    ) -> Result<BpmnRouting, BpmnError> {
        let label = element_label(gateway.id.as_deref(), gateway.name.as_deref());
        let Some(gateway_id) = gateway.id.as_deref() else {
            return Err(BpmnError {
                detail: format!(
                    "the gateway {label} carries no id; give it one so its outcomes can be routed"
                ),
            });
        };
        let outgoing: Vec<&FlowDetail> = self
            .flows_detail
            .iter()
            .filter(|flow| flow.source.as_deref() == Some(gateway_id))
            .collect();
        if outgoing.is_empty() {
            return Err(BpmnError {
                detail: format!(
                    "the gateway {label} declares no outgoing sequenceFlow; add the flows its \
                     outcomes take"
                ),
            });
        }
        let mut routes: Vec<BpmnRoute> = Vec::with_capacity(outgoing.len());
        let mut default_outcome = None;
        if outgoing.len() == 1 {
            // One way forward: no outcome has to be named, and both decisions take it. The
            // run's gate is still the model's authorisation point, but the route is not a
            // choice the model fails to declare.
            let flow = outgoing[0];
            let outcome = outcome_text(flow)
                .map(normalize_outcome)
                .unwrap_or_else(|| "default".to_owned());
            routes.push(BpmnRoute {
                outcome: outcome.clone(),
                target: resolve_target(flow, positions, ends, &label)?,
            });
            default_outcome = Some(outcome);
        } else {
            let mut seen: HashSet<String> = HashSet::new();
            for flow in &outgoing {
                let Some(text) = outcome_text(flow) else {
                    return Err(BpmnError {
                        detail: format!(
                            "the gateway {label}'s flow {} has no name and no \
                             conditionExpression; name the flow with the outcome it carries \
                             (e.g. name=\"approved\") or add a conditionExpression",
                            flow_label(flow)
                        ),
                    });
                };
                let outcome = normalize_outcome(text);
                if !seen.insert(outcome.clone()) {
                    return Err(BpmnError {
                        detail: format!(
                            "the gateway {label} declares the outcome `{outcome}` twice; give \
                             each outgoing flow a distinct name or condition"
                        ),
                    });
                }
                routes.push(BpmnRoute {
                    outcome,
                    target: resolve_target(flow, positions, ends, &label)?,
                });
            }
            if let Some(default_flow_id) = gateway.default.as_deref() {
                let Some(default_flow) = outgoing
                    .iter()
                    .find(|flow| flow.id.as_deref() == Some(default_flow_id))
                else {
                    return Err(BpmnError {
                        detail: format!(
                            "the gateway {label} names the default flow `{default_flow_id}`, \
                             which is not one of its outgoing flows; name one of them"
                        ),
                    });
                };
                default_outcome = outcome_text(default_flow).map(normalize_outcome);
            }
            let resolves = |decision: &str| {
                routes.iter().any(|route| route.outcome == decision)
                    || default_outcome.as_deref() == Some(decision)
            };
            // A diagram of human tasks derives no process (#1639): its gateways have no
            // approval to route, so the approval vocabulary is not required of it. The model's
            // own outcomes stay recorded on the routing; nothing executes them.
            let human_only = self
                .elements
                .iter()
                .all(|element| element.kind != ACTIVITY || element.human);
            for decision in ["approved", "rejected"] {
                if human_only {
                    break;
                }
                if !resolves(decision) {
                    let declared: Vec<&str> =
                        routes.iter().map(|route| route.outcome.as_str()).collect();
                    return Err(BpmnError {
                        detail: format!(
                            "the gateway {label} declares the outcomes [{}]; the bpmn_gateway \
                             approval produces `approved` and `rejected`, so the `{decision}` \
                             decision has no route; name a flow with that decision's vocabulary \
                             (yes/approve or no/reject) or set a default flow",
                            declared.join(", ")
                        ),
                    });
                }
            }
        }
        Ok(BpmnRouting {
            routes,
            default_outcome,
            max_traversals,
        })
    }

    /// Record why the flow walk could not order every step.
    fn record_fallback(&mut self) {
        let total = self.elements.len();
        let Some(start) = self.start_events.first().cloned() else {
            let detail = if self.start_seen {
                "the document declares no <startEvent> with an id; the steps keep document order"
            } else {
                "the document declares no <startEvent>; the steps keep document order"
            };
            self.notes.push(detail.to_owned());
            return;
        };
        let reached = self.walk(&start);
        let unreached: Vec<String> = self
            .elements
            .iter()
            .enumerate()
            .filter(|(index, _)| !reached.contains(index))
            .map(|(_, element)| element.label())
            .collect();
        self.notes.push(format!(
            "the flow walk from start `{start}` reached {} of {total} flow elements; the steps keep \
             document order; unreached: {}",
            reached.len(),
            unreached.join(", "),
        ));
    }

    /// The flow order, when one start event reaches every activity and gateway; otherwise
    /// `None`, and the caller falls back to document order.
    fn flow_order(&self) -> Option<Vec<usize>> {
        if self.elements.is_empty() {
            return Some(Vec::new());
        }
        for start in &self.start_events {
            let reached = self.walk(start);
            if reached.len() == self.elements.len() {
                return Some(reached);
            }
        }
        None
    }

    /// A breadth-first walk over `sequenceFlow` edges from `start`. A step element is appended
    /// the first time it is reached; anchors and every other element are traversed but never
    /// appended, and a revisited id is never expanded twice, so a cycle terminates.
    fn walk(&self, start: &str) -> Vec<usize> {
        let mut order = Vec::new();
        let mut seen: HashSet<&str> = HashSet::new();
        let mut appended: HashSet<usize> = HashSet::new();
        let mut queue: VecDeque<&str> = VecDeque::new();
        queue.push_back(start);
        while let Some(id) = queue.pop_front() {
            if !seen.insert(id) {
                continue;
            }
            if let Some(index) = self.index_by_id.get(id)
                && appended.insert(*index)
            {
                order.push(*index);
            }
            if let Some(targets) = self.flows.get(id) {
                for target in targets {
                    queue.push_back(target.as_str());
                }
            }
        }
        order
    }
}

impl Element {
    /// The element as a note names it: its id, its readable name, or both.
    fn label(&self) -> String {
        element_label(self.id.as_deref(), self.name.as_deref())
    }

    /// The draft step this element becomes.
    fn step(&self) -> BpmnStep {
        BpmnStep {
            name: self
                .name
                .clone()
                .or_else(|| self.id.clone())
                .unwrap_or_default(),
            kind: self.kind,
            action_text: self.id.clone().unwrap_or_default(),
            routing: BpmnRouting::default(),
            human: self.human,
        }
    }
}

/// The element's attributes, keyed by local name. Values are normalised (the five predefined
/// entities and character references resolved) and never fetched from anywhere.
fn attributes_of(element: &BytesStart<'_>) -> Result<Vec<(String, String)>, BpmnError> {
    let mut attributes = Vec::new();
    for attribute in element.attributes() {
        let attribute = attribute.map_err(|error| BpmnError {
            detail: format!("an attribute is not valid: {error}"),
        })?;
        let key = attribute.key.as_ref();
        let value = attribute
            .normalized_value(XmlVersion::Implicit1_0)
            .map_err(|error| BpmnError {
                detail: format!("the `{key}` attribute is not valid: {error}"),
            })?;
        attributes.push((local_name(key).to_owned(), value.into_owned()));
    }
    Ok(attributes)
}

/// The value of the first attribute with this local name.
fn attribute<'a>(attributes: &'a [(String, String)], name: &str) -> Option<&'a str> {
    attributes
        .iter()
        .find(|(key, _)| key.as_str() == name)
        .map(|(_, value)| value.as_str())
}

/// A usable attribute value: present and not empty.
fn pick(value: Option<&str>) -> Option<&str> {
    value.filter(|value| !value.is_empty())
}

/// The element id and name as a note names them: `` `id` (Name) ``, whichever is present.
fn element_label(id: Option<&str>, name: Option<&str>) -> String {
    match (id, name) {
        (Some(id), Some(name)) => format!("`{id}` ({name})"),
        (Some(id), None) => format!("`{id}`"),
        (None, Some(name)) => format!("`{name}`"),
        (None, None) => "(unnamed)".to_owned(),
    }
}

/// A flow as a message names it: `` `id` ``, else `(unnamed)`.
fn flow_label(flow: &FlowDetail) -> String {
    match flow.id.as_deref() {
        Some(id) => format!("`{id}`"),
        None => "(unnamed)".to_owned(),
    }
}

/// The text that names a flow's outcome: its trimmed name, else its trimmed condition.
fn outcome_text(flow: &FlowDetail) -> Option<&str> {
    flow.name
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .or_else(|| {
            let condition = flow.condition.trim();
            (!condition.is_empty()).then_some(condition)
        })
}

/// Normalise an outcome label to the engine's `approved`/`rejected` decisions where it matches.
/// Anything else is kept as declared, so the refusal can quote it.
fn normalize_outcome(text: &str) -> String {
    match text.trim().to_ascii_lowercase().as_str() {
        "yes" | "y" | "approve" | "approved" | "accept" | "accepted" | "true" | "ok"
        | "continue" | "pass" | "passed" => "approved".to_owned(),
        "no" | "n" | "reject" | "rejected" | "rollback" | "roll back" | "false" | "refuse"
        | "refused" | "fail" | "failed" | "stop" | "terminate" => "rejected".to_owned(),
        other => other.to_owned(),
    }
}

/// The target a flow points at: a step position (as its element id) or an end event.
fn resolve_target(
    flow: &FlowDetail,
    positions: &HashMap<String, i32>,
    ends: &HashMap<String, BpmnEnd>,
    gateway: &str,
) -> Result<RouteTarget, BpmnError> {
    let Some(target) = flow.target.as_deref() else {
        return Err(BpmnError {
            detail: format!(
                "the gateway {gateway}'s flow {} carries no targetRef; point it at a step or an \
                 end event",
                flow_label(flow)
            ),
        });
    };
    if positions.contains_key(target) {
        return Ok(RouteTarget::Step(target.to_owned()));
    }
    if ends.contains_key(target) {
        return Ok(RouteTarget::End(target.to_owned()));
    }
    Err(BpmnError {
        detail: format!(
            "the gateway {gateway}'s flow {} points at `{target}`, which is neither a step nor \
             an end event; point it at an existing id",
            flow_label(flow)
        ),
    })
}

/// The step kind an element's local name maps to, if it is an activity or a gateway.
fn step_kind(local: &str) -> Option<&'static str> {
    match local {
        "task" | "userTask" | "serviceTask" | "scriptTask" | "manualTask" | "businessRuleTask"
        | "sendTask" | "receiveTask" | "callActivity" | "subProcess" => Some(ACTIVITY),
        "exclusiveGateway" | "parallelGateway" | "inclusiveGateway" | "eventBasedGateway"
        | "complexGateway" => Some(GATEWAY),
        _ => None,
    }
}

/// The local name of a tag or attribute: `bpmn:task` → `task`, `task` → `task`.
fn local_name(raw: &str) -> &str {
    match raw.rsplit_once(':') {
        Some((_, local)) => local,
        None => raw,
    }
}

#[cfg(test)]
mod tests {
    use super::{MAX_DOCUMENT_BYTES, RouteTarget, parse};

    /// start → task A → exclusiveGateway → task B → end.
    const LINEAR_FLOW: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<bpmn:definitions xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL">
  <bpmn:process id="Process_1" name="Order handling">
    <bpmn:startEvent id="start" name="Order received">
      <bpmn:outgoing>flow_1</bpmn:outgoing>
    </bpmn:startEvent>
    <bpmn:task id="task_a" name="Receive order"/>
    <bpmn:exclusiveGateway id="gate_1" name="Stock available?"/>
    <bpmn:userTask id="task_b" name="Back-order item"/>
    <bpmn:endEvent id="end" name="Done"/>
    <bpmn:sequenceFlow id="flow_1" sourceRef="start" targetRef="task_a"/>
    <bpmn:sequenceFlow id="flow_2" sourceRef="task_a" targetRef="gate_1"/>
    <bpmn:sequenceFlow id="flow_3" sourceRef="gate_1" targetRef="task_b"/>
    <bpmn:sequenceFlow id="flow_4" sourceRef="task_b" targetRef="end"/>
  </bpmn:process>
</bpmn:definitions>"#;

    #[test]
    fn the_linear_fixture_yields_activity_gateway_activity_in_flow_order() {
        let draft = parse(LINEAR_FLOW.as_bytes()).expect("the fixture is valid BPMN");
        assert_eq!(draft.process_name, "Order handling");
        let steps: Vec<(&str, &str, &str)> = draft
            .steps
            .iter()
            .map(|step| (step.name.as_str(), step.kind, step.action_text.as_str()))
            .collect();
        assert_eq!(
            steps,
            vec![
                ("Receive order", "computed", "task_a"),
                ("Stock available?", "gate", "gate_1"),
                ("Back-order item", "computed", "task_b"),
            ],
        );
    }

    /// No `startEvent` and no flows at all: the only order left is document order.
    const NO_START: &str = r#"<definitions>
  <process id="process_2">
    <task id="task_a" name="First"/>
    <exclusiveGateway id="gate_1" name="Then"/>
    <userTask id="task_b" name="Last"/>
    <sequenceFlow id="flow_1" sourceRef="task_a" targetRef="gate_1"/>
    <sequenceFlow id="flow_2" sourceRef="gate_1" targetRef="task_b"/>
  </process>
</definitions>"#;

    #[test]
    fn without_a_start_event_the_steps_keep_document_order() {
        let draft = parse(NO_START.as_bytes()).expect("the fixture is valid BPMN");
        assert_eq!(draft.process_name, "process_2");
        let names: Vec<&str> = draft.steps.iter().map(|step| step.name.as_str()).collect();
        assert_eq!(names, vec!["First", "Then", "Last"]);
        assert_eq!(draft.steps[1].kind, "gate");
        assert!(
            draft
                .notes
                .iter()
                .any(|note| note.contains("no <startEvent>") && note.contains("document order")),
            "the fallback is recorded: {:?}",
            draft.notes,
        );
    }

    #[test]
    fn an_unnamed_element_falls_back_to_its_id() {
        const UNNAMED: &str = r#"<definitions>
  <process id="process_3">
    <task id="task_a"/>
    <exclusiveGateway id="gate_1"/>
    <sequenceFlow id="flow_1" sourceRef="gate_1" targetRef="task_a"/>
  </process>
</definitions>"#;

        let draft = parse(UNNAMED.as_bytes()).expect("the fixture is valid BPMN");
        assert_eq!(draft.steps[0].name, "task_a");
        assert_eq!(draft.steps[0].action_text, "task_a");
        assert_eq!(draft.steps[1].name, "gate_1");
        assert_eq!(draft.steps[1].kind, "gate");
    }

    /// An activity the reader lists as accepted (the skill's subset) is a step, not a silent
    /// drop: a call activity is `computed` like any other activity.
    const CALL_ACTIVITY: &str = r#"<definitions>
  <process id="process_call">
    <task id="task_a" name="Prepare"/>
    <callActivity id="call_billing" name="Call billing"/>
  </process>
</definitions>"#;

    #[test]
    fn a_call_activity_is_a_step() {
        let draft = parse(CALL_ACTIVITY.as_bytes()).expect("the fixture is valid BPMN");
        let names: Vec<&str> = draft.steps.iter().map(|step| step.name.as_str()).collect();
        assert_eq!(names, vec!["Prepare", "Call billing"]);
        assert_eq!(draft.steps[1].kind, "computed");
        assert_eq!(draft.steps[1].action_text, "call_billing");
    }

    /// A gateway's flow name/condition names its outcome; a step's flow name is still recorded.
    const GATEWAY_AND_STEP_FLOWS: &str = r#"<definitions>
  <process id="process_cond">
    <startEvent id="start"/>
    <exclusiveGateway id="gate_1" name="Stock?"/>
    <task id="yes" name="Reserve"/>
    <task id="no" name="Back-order"/>
    <endEvent id="end" name="Done"/>
    <sequenceFlow id="flow_1" sourceRef="start" targetRef="gate_1"/>
    <sequenceFlow id="flow_2" name="yes" sourceRef="gate_1" targetRef="yes">
      <conditionExpression>stock &gt; 0</conditionExpression>
    </sequenceFlow>
    <sequenceFlow id="flow_3" name="no" sourceRef="gate_1" targetRef="no"/>
    <sequenceFlow id="flow_4" name="finish" sourceRef="yes" targetRef="end"/>
  </process>
</definitions>"#;

    #[test]
    fn a_gateway_flow_names_an_outcome_and_a_step_flow_is_recorded() {
        let draft =
            parse(GATEWAY_AND_STEP_FLOWS.as_bytes()).expect("the fixture is a routed gateway");
        let gate = draft
            .steps
            .iter()
            .find(|step| step.kind == "gate")
            .expect("the gateway is a step");
        assert_eq!(gate.routing.routes.len(), 2);
        assert_eq!(gate.routing.routes[0].outcome, "approved");
        assert_eq!(
            gate.routing.routes[0].target,
            RouteTarget::Step("yes".to_owned())
        );
        assert_eq!(gate.routing.routes[1].outcome, "rejected");
        assert_eq!(
            gate.routing.routes[1].target,
            RouteTarget::Step("no".to_owned())
        );
        assert_eq!(gate.routing.default_outcome, None);
        assert!(
            draft
                .ends
                .iter()
                .any(|end| end.id == "end" && end.name == "Done"),
            "the end event is carried: {:?}",
            draft.ends
        );
        // The gateway's flows are modelled, not losses; the step's named flow is recorded.
        assert!(
            !draft
                .notes
                .iter()
                .any(|note| note.contains("`flow_2`") || note.contains("`flow_3`")),
            "gateway flows are carried, not noted: {:?}",
            draft.notes
        );
        assert!(
            draft
                .notes
                .iter()
                .any(|note| note.contains("`flow_4`") && note.contains("`finish`")),
            "the step flow's name is recorded: {:?}",
            draft.notes
        );
        assert_eq!(draft.steps.len(), 3, "start and end are not steps");
    }

    /// A CDATA condition is text, not markup: its content becomes the outcome label exactly like
    /// an escaped one, so the expression is carried rather than merely noted.
    const CDATA_CONDITION: &str = r#"<definitions>
  <process id="process_cdata">
    <startEvent id="start"/>
    <exclusiveGateway id="gate_1" name="Stock?"/>
    <task id="yes" name="Reserve"/>
    <sequenceFlow id="flow_1" sourceRef="start" targetRef="gate_1"/>
    <sequenceFlow id="flow_2" sourceRef="gate_1" targetRef="yes">
      <conditionExpression><![CDATA[stock > 0 && priority < 3]]></conditionExpression>
    </sequenceFlow>
  </process>
</definitions>"#;

    #[test]
    fn a_cdata_condition_becomes_the_outcome_label() {
        let draft = parse(CDATA_CONDITION.as_bytes()).expect("the fixture is a routed gateway");
        let gate = draft
            .steps
            .iter()
            .find(|step| step.kind == "gate")
            .expect("the gateway is a step");
        assert_eq!(gate.routing.routes.len(), 1, "one way forward");
        assert!(
            gate.routing.routes[0]
                .outcome
                .contains("stock > 0 && priority < 3"),
            "the CDATA condition is the outcome label: {:?}",
            gate.routing.routes[0].outcome
        );
        assert_eq!(
            gate.routing.default_outcome.as_deref(),
            Some(gate.routing.routes[0].outcome.as_str()),
            "the single route is also the default"
        );
        assert!(
            !draft
                .notes
                .iter()
                .any(|note| note.contains("conditions are not modelled")),
            "the condition is modelled now: {:?}",
            draft.notes
        );
    }

    /// A start event with no id cannot be referenced by a flow, so it cannot anchor the walk.
    /// The fallback must say *that*, not claim the document declares no start event at all.
    const START_WITHOUT_ID: &str = r#"<definitions>
  <process id="process_no_start_id">
    <startEvent name="Go"/>
    <task id="task_a" name="First"/>
  </process>
</definitions>"#;

    #[test]
    fn a_start_event_without_an_id_is_named_as_unusable() {
        let draft = parse(START_WITHOUT_ID.as_bytes()).expect("the fixture is valid BPMN");
        assert_eq!(draft.steps.len(), 1);
        assert!(
            draft
                .notes
                .iter()
                .any(|note| note.contains("`Go`") && note.contains("carries no id")),
            "the unusable start event is named: {:?}",
            draft.notes,
        );
        assert!(
            draft
                .notes
                .iter()
                .any(|note| note.contains("no <startEvent> with an id")),
            "the fallback states the real reason: {:?}",
            draft.notes,
        );
        assert!(
            !draft
                .notes
                .iter()
                .any(|note| note.contains("declares no <startEvent>;")),
            "the fallback does not claim there is no start event: {:?}",
            draft.notes,
        );
    }

    #[test]
    fn malformed_xml_is_refused() {
        assert!(parse(b"<not-xml").is_err());
        assert!(parse(&[0xff, 0xfe, 0x00]).is_err());
    }

    #[test]
    fn definitions_without_a_process_is_refused() {
        let error = parse(b"<definitions/>").expect_err("a definitions-only document is not BPMN");
        assert!(
            error.detail.contains("BPMN"),
            "the detail names the refusal: {}",
            error.detail,
        );
    }

    /// Document order disagrees with flow order: the sequence-flow walk must win. The first
    /// task also has no `name`, so its step name falls back to its `id`.
    const FLOW_DISAGREES: &str = r#"<bpmn2:definitions xmlns:bpmn2="http://www.omg.org/spec/BPMN/20100524/MODEL">
  <bpmn2:process id="process_3">
    <bpmn2:startEvent id="start"/>
    <bpmn2:userTask id="second" name="Second"/>
    <bpmn2:task id="first"/>
    <bpmn2:sequenceFlow id="flow_1" sourceRef="start" targetRef="first"/>
    <bpmn2:sequenceFlow id="flow_2" sourceRef="first" targetRef="second"/>
  </bpmn2:process>
</bpmn2:definitions>"#;

    #[test]
    fn the_sequence_flow_walk_wins_over_document_order() {
        let draft = parse(FLOW_DISAGREES.as_bytes()).expect("the fixture is valid BPMN");
        assert_eq!(draft.process_name, "process_3");
        let steps: Vec<(&str, &str)> = draft
            .steps
            .iter()
            .map(|step| (step.name.as_str(), step.action_text.as_str()))
            .collect();
        assert_eq!(steps, vec![("first", "first"), ("Second", "second")]);
    }

    /// The walk reaches one task only, so the whole order falls back to document order — which
    /// puts the orphan first.
    const ORPHANED: &str = r#"<definitions>
  <process id="process_4">
    <startEvent id="start"/>
    <task id="orphan" name="Orphan"/>
    <task id="reachable" name="Reachable"/>
    <sequenceFlow id="flow_1" sourceRef="start" targetRef="reachable"/>
  </process>
</definitions>"#;

    #[test]
    fn an_unreachable_step_falls_back_to_document_order() {
        let draft = parse(ORPHANED.as_bytes()).expect("the fixture is valid BPMN");
        let names: Vec<&str> = draft.steps.iter().map(|step| step.name.as_str()).collect();
        assert_eq!(names, vec!["Orphan", "Reachable"]);
        assert!(
            draft
                .notes
                .iter()
                .any(|note| note.contains("`orphan` (Orphan)")
                    && note.contains("the steps keep document order")),
            "the unreached element is named: {:?}",
            draft.notes,
        );
    }

    /// start → intermediate catch event → service task → end. The anchor and the unknown
    /// element are not steps, but the walk traverses them; the text annotation is ignored.
    const THROUGH_AN_EVENT: &str = r#"<definitions>
  <process id="process_5">
    <startEvent id="start"/>
    <intermediateCatchEvent id="wait" name="Timer"/>
    <serviceTask id="call" name="Call billing"/>
    <endEvent id="end"/>
    <textAnnotation id="note" text="not a step"/>
    <sequenceFlow id="flow_1" sourceRef="start" targetRef="wait"/>
    <sequenceFlow id="flow_2" sourceRef="wait" targetRef="call"/>
    <sequenceFlow id="flow_3" sourceRef="call" targetRef="end"/>
  </process>
</definitions>"#;

    #[test]
    fn anchors_and_unknown_elements_are_not_steps_but_the_walk_traverses_them() {
        let draft = parse(THROUGH_AN_EVENT.as_bytes()).expect("the fixture is valid BPMN");
        assert_eq!(draft.steps.len(), 1);
        assert_eq!(draft.steps[0].name, "Call billing");
        assert_eq!(draft.steps[0].kind, "computed");
        assert_eq!(draft.steps[0].action_text, "call");
        // The named timer event is not a step, and it no longer vanishes silently.
        assert!(
            draft
                .notes
                .iter()
                .any(|note| note.contains("<intermediateCatchEvent>")
                    && note.contains("`wait` (Timer)")),
            "the dropped event is recorded: {:?}",
            draft.notes,
        );
    }

    #[test]
    fn a_document_over_the_cap_is_refused_before_it_is_parsed() {
        let oversized = vec![b' '; MAX_DOCUMENT_BYTES + 1];
        let error = parse(&oversized).expect_err("over the 4 MiB cap");
        assert!(
            error.detail.contains("cap"),
            "the detail names the cap: {}",
            error.detail,
        );
    }
}
