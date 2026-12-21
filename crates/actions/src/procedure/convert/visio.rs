#![forbid(unsafe_code)]
//! The Visio (.vsdx) reader behind T16's process-document ingestion (SPEC_V2 §5.6, D53).
//!
//! A `.vsdx` file is a ZIP package of untrusted XML parts. This module reads the ZIP central
//! directory itself (stored and raw-deflated entries, each bounded by the document cap — no
//! external ZIP crate, no filesystem), then parses `visio/pages/page1.xml` (or the first page
//! part), `visio/pages/pages.xml` for the page name and `visio/masters/masters.xml` for the
//! masters that name decisions, connectors, events and annotations.
//!
//! Shapes become the same draft shape the BPMN and draw.io readers produce: a process/activity
//! shape with text is a `computed` step, a decision shape is a `gate` whose outgoing glued
//! connectors become outcome→target routes, an event/terminator shape is a routed target rather
//! than a step, and containers, annotations, foreign objects, unlabelled shapes and incomplete
//! connectors are recorded in [`ProcessDraft::notes`]. Element text is never interpreted and
//! nothing read here is executed; a corrupt or non-Visio package is an ordinary [`ConvertError`].

use std::collections::{HashMap, HashSet};
use std::io::Read;

use quick_xml::Reader;
use quick_xml::events::{BytesCData, BytesRef, BytesStart, BytesText, Event};

use super::{
    ConvertError, DEFAULT_MAX_TRAVERSALS, GatewayFlow, MAX_DOCUMENT_BYTES, ProcessDraft,
    ProcessEnd, ProcessRouting, ProcessStep, RouteTarget, attribute, attributes_of,
    gateway_routing, local_name, order_steps, pick, plain_text,
};

/// Parse a Visio `.vsdx` package into a draft process.
pub fn parse(package: &[u8]) -> Result<ProcessDraft, ConvertError> {
    if package.len() > MAX_DOCUMENT_BYTES {
        return Err(ConvertError::new(format!(
            "the Visio package is {} bytes, over the {MAX_DOCUMENT_BYTES}-byte cap",
            package.len()
        )));
    }
    let archive = Archive::parse(package)?;
    let page_names: Vec<&str> = archive
        .entries
        .iter()
        .map(|entry| entry.name.as_str())
        .filter(|name| {
            name.starts_with("visio/pages/page")
                && name.ends_with(".xml")
                && !name.ends_with("/pages.xml")
        })
        .collect();
    let page_part = if page_names.contains(&"visio/pages/page1.xml") {
        "visio/pages/page1.xml".to_owned()
    } else {
        page_names
            .iter()
            .min()
            .map(|name| (*name).to_owned())
            .ok_or_else(|| {
                ConvertError::new(
                    "not a Visio drawing: the package carries no visio/pages/page*.xml part",
                )
            })?
    };
    let page_xml = archive.read(&page_part)?.ok_or_else(|| {
        ConvertError::new(format!("the Visio package part {page_part} is missing"))
    })?;

    let masters = match archive.read("visio/masters/masters.xml")? {
        Some(bytes) => parse_masters(&bytes)?,
        None => HashMap::new(),
    };
    let (page_name, page_count) = match archive.read("visio/pages/pages.xml")? {
        Some(bytes) => parse_pages(&bytes)?,
        None => (None, 0),
    };
    let page = parse_page(&page_xml)?;
    build_draft(page, &masters, page_name, page_count)
}

// ── the ZIP package ──────────────────────────────────────────────────────────────────────

const LOCAL_HEADER_SIGNATURE: &[u8; 4] = b"PK\x03\x04";
const CENTRAL_SIGNATURE: &[u8; 4] = b"PK\x01\x02";
const EOCD_SIGNATURE: &[u8; 4] = b"PK\x05\x06";

struct ZipEntry {
    name: String,
    flags: u16,
    method: u16,
    compressed_size: u32,
    uncompressed_size: u32,
    local_offset: u32,
}

struct Archive<'a> {
    bytes: &'a [u8],
    entries: Vec<ZipEntry>,
}

fn le_u16(bytes: &[u8], offset: usize) -> Option<u16> {
    let slice = bytes.get(offset..offset + 2)?;
    Some(u16::from_le_bytes([slice[0], slice[1]]))
}

fn le_u32(bytes: &[u8], offset: usize) -> Option<u32> {
    let slice = bytes.get(offset..offset + 4)?;
    Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

impl<'a> Archive<'a> {
    fn parse(bytes: &'a [u8]) -> Result<Self, ConvertError> {
        if bytes.len() < 22 || !bytes.starts_with(LOCAL_HEADER_SIGNATURE) {
            return Err(ConvertError::new(
                "not a Visio .vsdx package: the input is not a ZIP archive",
            ));
        }
        let search_start = bytes.len().saturating_sub(65_557);
        let mut eocd = None;
        for position in (search_start..=bytes.len() - 22).rev() {
            if bytes.get(position..position + 4) == Some(&EOCD_SIGNATURE[..]) {
                eocd = Some(position);
                break;
            }
        }
        let eocd = eocd.ok_or_else(|| {
            ConvertError::new("not a Visio .vsdx package: no ZIP end-of-central-directory record")
        })?;
        let total = usize::from(le_u16(bytes, eocd + 10).unwrap_or(0));
        let directory_offset = le_u32(bytes, eocd + 16).unwrap_or(0) as usize;
        if total == 0 || directory_offset >= bytes.len() {
            return Err(ConvertError::new(
                "not a Visio .vsdx package: the ZIP central directory is empty",
            ));
        }
        let mut cursor = directory_offset;
        let mut entries = Vec::with_capacity(total);
        for _ in 0..total {
            if cursor + 46 > bytes.len()
                || bytes.get(cursor..cursor + 4) != Some(&CENTRAL_SIGNATURE[..])
            {
                return Err(ConvertError::new(
                    "not a Visio .vsdx package: malformed ZIP central directory",
                ));
            }
            let flags = le_u16(bytes, cursor + 8).unwrap_or(0);
            let method = le_u16(bytes, cursor + 10).unwrap_or(0);
            let compressed_size = le_u32(bytes, cursor + 20).unwrap_or(0);
            let uncompressed_size = le_u32(bytes, cursor + 24).unwrap_or(0);
            let name_len = usize::from(le_u16(bytes, cursor + 28).unwrap_or(0));
            let extra_len = usize::from(le_u16(bytes, cursor + 30).unwrap_or(0));
            let comment_len = usize::from(le_u16(bytes, cursor + 32).unwrap_or(0));
            let local_offset = le_u32(bytes, cursor + 42).unwrap_or(0);
            let name_start = cursor + 46;
            let name_end = name_start
                .checked_add(name_len)
                .filter(|end| *end <= bytes.len())
                .ok_or_else(|| {
                    ConvertError::new(
                        "not a Visio .vsdx package: a central-directory name is truncated",
                    )
                })?;
            let name = String::from_utf8_lossy(&bytes[name_start..name_end]).replace('\\', "/");
            entries.push(ZipEntry {
                name,
                flags,
                method,
                compressed_size,
                uncompressed_size,
                local_offset,
            });
            cursor = name_end
                .checked_add(extra_len)
                .and_then(|value| value.checked_add(comment_len))
                .filter(|end| *end <= bytes.len())
                .ok_or_else(|| {
                    ConvertError::new(
                        "not a Visio .vsdx package: the central directory is truncated",
                    )
                })?;
        }
        Ok(Self { bytes, entries })
    }

    fn read(&self, name: &str) -> Result<Option<Vec<u8>>, ConvertError> {
        let Some(entry) = self.entries.iter().find(|entry| entry.name == name) else {
            return Ok(None);
        };
        if entry.flags & 1 != 0 {
            return Err(ConvertError::new(format!(
                "the Visio package part {name} is encrypted"
            )));
        }
        if entry.compressed_size == u32::MAX
            || entry.uncompressed_size == u32::MAX
            || entry.local_offset == u32::MAX
        {
            return Err(ConvertError::new(format!(
                "the Visio package part {name} uses ZIP64, which is not supported"
            )));
        }
        let offset = entry.local_offset as usize;
        if offset + 30 > self.bytes.len()
            || self.bytes.get(offset..offset + 4) != Some(&LOCAL_HEADER_SIGNATURE[..])
        {
            return Err(ConvertError::new(format!(
                "the Visio package part {name} has a malformed local header"
            )));
        }
        let name_len = usize::from(le_u16(self.bytes, offset + 26).unwrap_or(0));
        let extra_len = usize::from(le_u16(self.bytes, offset + 28).unwrap_or(0));
        let data_start = offset
            .checked_add(30)
            .and_then(|value| value.checked_add(name_len))
            .and_then(|value| value.checked_add(extra_len))
            .ok_or_else(|| {
                ConvertError::new(format!(
                    "the Visio package part {name} has a malformed header"
                ))
            })?;
        let data_end = data_start
            .checked_add(entry.compressed_size as usize)
            .filter(|end| *end <= self.bytes.len())
            .ok_or_else(|| {
                ConvertError::new(format!("the Visio package part {name} is truncated"))
            })?;
        let data = &self.bytes[data_start..data_end];
        let output = match entry.method {
            0 => {
                if data.len() > MAX_DOCUMENT_BYTES {
                    return Err(ConvertError::new(format!(
                        "the Visio package part {name} is over the {MAX_DOCUMENT_BYTES}-byte cap"
                    )));
                }
                data.to_vec()
            }
            8 => {
                let decoder = flate2::read::DeflateDecoder::new(data);
                let mut inflated = Vec::new();
                decoder
                    .take((MAX_DOCUMENT_BYTES as u64) + 1)
                    .read_to_end(&mut inflated)
                    .map_err(|error| {
                        ConvertError::new(format!(
                            "the Visio package part {name} could not be decompressed: {error}"
                        ))
                    })?;
                if inflated.len() > MAX_DOCUMENT_BYTES {
                    return Err(ConvertError::new(format!(
                        "the Visio package part {name} is over the {MAX_DOCUMENT_BYTES}-byte cap"
                    )));
                }
                inflated
            }
            other => {
                return Err(ConvertError::new(format!(
                    "the Visio package part {name} uses unsupported ZIP compression method {other}"
                )));
            }
        };
        Ok(Some(output))
    }
}

// ── package XML parts ────────────────────────────────────────────────────────────────────

fn parse_pages(xml: &[u8]) -> Result<(Option<String>, usize), ConvertError> {
    let mut reader = Reader::from_reader(xml);
    let mut count = 0usize;
    let mut first_name: Option<String> = None;
    loop {
        let event = reader.read_event().map_err(|error| {
            ConvertError::new(format!(
                "visio/pages/pages.xml is not well-formed XML: {error}"
            ))
        })?;
        match event {
            Event::Start(element) | Event::Empty(element) => {
                if local_name(element.name().as_ref()) == "Page" {
                    count += 1;
                    if first_name.is_none() {
                        let attributes = attributes_of(&element)?;
                        first_name = pick(attribute(&attributes, "NameU"))
                            .or_else(|| pick(attribute(&attributes, "Name")))
                            .map(str::to_owned);
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok((first_name, count))
}

fn parse_masters(xml: &[u8]) -> Result<HashMap<String, String>, ConvertError> {
    let mut reader = Reader::from_reader(xml);
    let mut masters = HashMap::new();
    loop {
        let event = reader.read_event().map_err(|error| {
            ConvertError::new(format!(
                "visio/masters/masters.xml is not well-formed XML: {error}"
            ))
        })?;
        match event {
            Event::Start(element) | Event::Empty(element) => {
                if local_name(element.name().as_ref()) == "Master" {
                    let attributes = attributes_of(&element)?;
                    if let Some(id) = pick(attribute(&attributes, "ID")) {
                        let name = pick(attribute(&attributes, "NameU"))
                            .or_else(|| pick(attribute(&attributes, "Name")))
                            .unwrap_or(id);
                        masters.insert(id.to_owned(), name.to_owned());
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(masters)
}

/// One Visio shape as the page pass collected it.
#[derive(Debug, Clone, Default)]
struct Shape {
    id: String,
    name: String,
    shape_type: String,
    master: Option<String>,
    cells: Vec<(String, String)>,
    text: String,
}

/// One `<Connect>` glue entry.
#[derive(Debug, Clone)]
struct Connect {
    from_sheet: String,
    from_cell: String,
    from_part: String,
    to_sheet: String,
}

/// What one page XML carries.
#[derive(Debug, Default)]
struct Page {
    saw_page_contents: bool,
    shapes: Vec<Shape>,
    connects: Vec<Connect>,
    notes: Vec<String>,
}

#[derive(Debug, Default)]
struct PageState {
    page: Page,
    shape_depth: usize,
    current: Option<Shape>,
    in_text: bool,
    text: String,
}

fn parse_page(xml: &[u8]) -> Result<Page, ConvertError> {
    let mut reader = Reader::from_reader(xml);
    let mut state = PageState::default();
    loop {
        let event = reader.read_event().map_err(|error| {
            ConvertError::new(format!("the Visio page is not well-formed XML: {error}"))
        })?;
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
    if !state.page.saw_page_contents {
        return Err(ConvertError::new(
            "the document is not a Visio page: it carries no <PageContents> element",
        ));
    }
    Ok(state.page)
}

impl PageState {
    fn visit(&mut self, element: &BytesStart<'_>, is_start: bool) -> Result<(), ConvertError> {
        let tag = element.name();
        let local = local_name(tag.as_ref());
        if local == "PageContents" {
            self.page.saw_page_contents = true;
        }
        match local {
            "Shape" => {
                let attributes = attributes_of(element)?;
                if is_start {
                    self.shape_depth += 1;
                    if self.shape_depth == 1 {
                        self.current = shape_from_attributes(&attributes);
                        if self.current.is_none() {
                            self.page.notes.push(
                                "the Visio page carries a <Shape> without an ID; it is not a step"
                                    .to_owned(),
                            );
                        }
                        self.text.clear();
                        self.in_text = false;
                    }
                } else if self.shape_depth == 0 {
                    // A self-closing `<Shape .../>`.
                    match shape_from_attributes(&attributes) {
                        Some(shape) => self.page.shapes.push(shape),
                        None => self.page.notes.push(
                            "the Visio page carries a <Shape> without an ID; it is not a step"
                                .to_owned(),
                        ),
                    }
                }
            }
            "Cell" => {
                if self.shape_depth == 1
                    && let Some(shape) = self.current.as_mut()
                {
                    let attributes = attributes_of(element)?;
                    if let (Some(name), Some(value)) = (
                        pick(attribute(&attributes, "N")),
                        pick(attribute(&attributes, "V")),
                    ) {
                        shape.cells.push((name.to_owned(), value.to_owned()));
                    }
                }
            }
            "Text" => {
                if self.shape_depth == 1 && is_start {
                    self.in_text = true;
                    self.text.clear();
                } else if self.shape_depth == 1 && !is_start {
                    self.in_text = false;
                }
            }
            "Connect" => {
                let attributes = attributes_of(element)?;
                if let (Some(from_sheet), Some(to_sheet)) = (
                    pick(attribute(&attributes, "FromSheet")),
                    pick(attribute(&attributes, "ToSheet")),
                ) {
                    self.page.connects.push(Connect {
                        from_sheet: from_sheet.to_owned(),
                        from_cell: attribute(&attributes, "FromCell").unwrap_or("").to_owned(),
                        from_part: attribute(&attributes, "FromPart").unwrap_or("").to_owned(),
                        to_sheet: to_sheet.to_owned(),
                    });
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn close(&mut self, local: &str) {
        match local {
            "Shape" => {
                if self.shape_depth > 0 {
                    self.shape_depth -= 1;
                    if self.shape_depth == 0 {
                        if let Some(mut shape) = self.current.take() {
                            shape.text = plain_text(&self.text);
                            self.page.shapes.push(shape);
                        }
                        self.text.clear();
                        self.in_text = false;
                    }
                }
            }
            "Text" if self.shape_depth == 1 => self.in_text = false,
            _ => {}
        }
    }

    fn text(&mut self, text: &BytesText<'_>) -> Result<(), ConvertError> {
        if self.in_text {
            let value = quick_xml::escape::unescape(text).map_err(|error| {
                ConvertError::new(format!("the Visio shape text is not valid: {error}"))
            })?;
            self.text.push_str(&value);
        }
        Ok(())
    }

    fn cdata(&mut self, text: &BytesCData<'_>) {
        if self.in_text {
            self.text.push_str(text.as_ref());
        }
    }

    fn reference(&mut self, reference: &BytesRef<'_>) -> Result<(), ConvertError> {
        if !self.in_text {
            return Ok(());
        }
        if let Some(character) = reference.resolve_char_ref().map_err(|error| {
            ConvertError::new(format!("the Visio shape text is not valid: {error}"))
        })? {
            self.text.push(character);
            return Ok(());
        }
        let name: &str = reference;
        match quick_xml::escape::resolve_predefined_entity(name) {
            Some(value) => self.text.push_str(value),
            None => {
                self.text.push('&');
                self.text.push_str(name);
                self.text.push(';');
            }
        }
        Ok(())
    }
}

fn shape_from_attributes(attributes: &[(String, String)]) -> Option<Shape> {
    let id = pick(attribute(attributes, "ID"))?.to_owned();
    let name = pick(attribute(attributes, "NameU"))
        .or_else(|| pick(attribute(attributes, "Name")))
        .unwrap_or(id.as_str())
        .to_owned();
    let shape_type = attribute(attributes, "Type").unwrap_or("").to_owned();
    let master = pick(attribute(attributes, "Master")).map(str::to_owned);
    Some(Shape {
        id,
        name,
        shape_type,
        master,
        cells: Vec::new(),
        text: String::new(),
    })
}

// ── shapes to draft ──────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    Connector,
    Gateway,
    Event,
    Note,
    Container,
    Foreign,
    Activity,
}

#[derive(Debug, Clone)]
struct Edge {
    id: String,
    source: Option<String>,
    target: Option<String>,
    label: String,
}

#[derive(Debug, Clone, Copy)]
enum NodeRole {
    Step(usize),
    End,
}

fn classify(shape: &Shape, masters: &HashMap<String, String>) -> Role {
    let master = shape
        .master
        .as_deref()
        .and_then(|id| masters.get(id))
        .map(String::as_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    if shape.shape_type.eq_ignore_ascii_case("Foreign") {
        return Role::Foreign;
    }
    let has_connector_cells = shape.cells.iter().any(|(name, _)| {
        let lowered = name.to_ascii_lowercase();
        lowered == "beginx" || lowered == "endx"
    });
    let name_lower = shape.name.to_ascii_lowercase();
    let tokens: Vec<&str> = master
        .split(|character: char| !character.is_ascii_alphanumeric())
        .chain(name_lower.split(|character: char| !character.is_ascii_alphanumeric()))
        .filter(|token| !token.is_empty())
        .collect();
    let has_word = |word: &str| tokens.contains(&word);
    if master.contains("connector")
        || master == "line"
        || has_connector_cells
        || name_lower.contains("connector")
    {
        return Role::Connector;
    }
    if shape.shape_type.eq_ignore_ascii_case("Group")
        || master.contains("container")
        || master.contains("group")
        || name_lower.contains("container")
        || name_lower.contains("swimlane")
    {
        return Role::Container;
    }
    if master.contains("decision")
        || master.contains("diamond")
        || master.contains("gateway")
        || name_lower.contains("decision")
        || name_lower.contains("diamond")
        || name_lower.contains("gateway")
    {
        return Role::Gateway;
    }
    if master.contains("terminator")
        || master.contains("start/end")
        || master.contains("ellipse")
        || name_lower.contains("terminator")
        || name_lower.contains("start/end")
        || name_lower.contains("ellipse")
        || has_word("start")
        || has_word("end")
        || has_word("event")
    {
        return Role::Event;
    }
    if master.contains("note")
        || master.contains("annotation")
        || master.contains("callout")
        || master.contains("legend")
        || name_lower.contains("note")
        || name_lower.contains("annotation")
        || name_lower.contains("callout")
        || name_lower.contains("legend")
    {
        return Role::Note;
    }
    Role::Activity
}

fn connector_endpoints(shape_id: &str, connects: &[Connect]) -> (Option<String>, Option<String>) {
    let mut source = None;
    let mut target = None;
    let mut other = Vec::new();
    for connect in connects.iter().filter(|c| c.from_sheet == shape_id) {
        let cell = connect.from_cell.to_ascii_lowercase();
        let part = connect.from_part.trim();
        if cell.contains("begin") || cell.contains("start") || part == "9" {
            source = Some(connect.to_sheet.clone());
        } else if cell.contains("end") || part == "12" {
            target = Some(connect.to_sheet.clone());
        } else {
            other.push(connect.to_sheet.clone());
        }
    }
    if source.is_none() && target.is_none() && other.len() >= 2 {
        source = Some(other[0].clone());
        target = Some(other[1].clone());
    }
    (source, target)
}

fn label_suffix(label: &str) -> String {
    format!(" ({label})")
}

fn build_draft(
    page: Page,
    masters: &HashMap<String, String>,
    page_name: Option<String>,
    page_count: usize,
) -> Result<ProcessDraft, ConvertError> {
    let Page {
        shapes,
        connects,
        mut notes,
        ..
    } = page;
    if page_count > 1 {
        notes.push(format!(
            "the Visio drawing has {page_count} pages; only the first page is converted"
        ));
    }
    let mut steps: Vec<ProcessStep> = Vec::new();
    let mut ends: Vec<ProcessEnd> = Vec::new();
    let mut node_roles: HashMap<String, NodeRole> = HashMap::new();
    let mut nodes: Vec<String> = Vec::new();
    let mut gateways: Vec<(String, usize)> = Vec::new();
    let mut edges: Vec<Edge> = Vec::new();

    for shape in &shapes {
        let id = shape.id.trim();
        let label = if shape.text.is_empty() {
            shape.name.clone()
        } else {
            shape.text.clone()
        };
        let role = classify(shape, masters);
        match role {
            Role::Connector => {
                let (source, target) = connector_endpoints(id, &connects);
                edges.push(Edge {
                    id: id.to_owned(),
                    source,
                    target,
                    label: shape.text.clone(),
                });
            }
            Role::Foreign => {
                notes.push(format!(
                    "the Visio shape `{id}`{} is a foreign object, not a step",
                    label_suffix(&label)
                ));
            }
            Role::Container => {
                notes.push(format!(
                    "the Visio shape `{id}`{} is a container shape, not a step",
                    label_suffix(&label)
                ));
            }
            Role::Note => {
                notes.push(format!(
                    "the Visio shape `{id}`{} is an annotation, not a step",
                    label_suffix(&label)
                ));
            }
            Role::Event => {
                ends.push(ProcessEnd {
                    id: id.to_owned(),
                    name: if shape.text.is_empty() {
                        id.to_owned()
                    } else {
                        shape.text.clone()
                    },
                });
                notes.push(format!(
                    "the Visio shape `{id}`{} is a start/end event, not a step",
                    label_suffix(&label)
                ));
                if !node_roles.contains_key(id) {
                    node_roles.insert(id.to_owned(), NodeRole::End);
                    nodes.push(id.to_owned());
                }
            }
            Role::Gateway => {
                if label.trim().is_empty() {
                    notes.push(format!(
                        "the Visio shape `{id}` has no label and is not a step"
                    ));
                    continue;
                }
                let step_index = steps.len();
                steps.push(ProcessStep {
                    name: label.clone(),
                    kind: "gate",
                    action_text: id.to_owned(),
                    routing: ProcessRouting::default(),
                    human: false,
                });
                gateways.push((id.to_owned(), step_index));
                if !node_roles.contains_key(id) {
                    node_roles.insert(id.to_owned(), NodeRole::Step(step_index));
                    nodes.push(id.to_owned());
                }
            }
            Role::Activity => {
                if shape.text.trim().is_empty() {
                    notes.push(format!(
                        "the Visio shape `{id}` has no label and is not a step"
                    ));
                    continue;
                }
                let step_index = steps.len();
                steps.push(ProcessStep {
                    name: shape.text.clone(),
                    kind: "computed",
                    action_text: id.to_owned(),
                    routing: ProcessRouting::default(),
                    human: false,
                });
                if !node_roles.contains_key(id) {
                    node_roles.insert(id.to_owned(), NodeRole::Step(step_index));
                    nodes.push(id.to_owned());
                }
            }
        }
    }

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
                continue;
            };
            let route_target = match node_roles.get(target) {
                Some(NodeRole::Step(_)) => RouteTarget::Step(target.to_owned()),
                Some(NodeRole::End) => RouteTarget::End(target.to_owned()),
                None => {
                    return Err(ConvertError::new(format!(
                        "the gateway {label}'s connector `{}` points at `{target}`, which is \
                         neither a step nor an end event; glue it to an existing shape",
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
        if outgoing.iter().any(|edge| edge.target.is_none()) {
            let incomplete = outgoing
                .iter()
                .find(|edge| edge.target.is_none())
                .map(|edge| edge.id.as_str())
                .unwrap_or("");
            return Err(ConvertError::new(format!(
                "the gateway {label}'s connector `{incomplete}` has no end glue; glue it to a step \
                 or an end event"
            )));
        }
        let routing = gateway_routing(&label, &flows, false, DEFAULT_MAX_TRAVERSALS)?;
        steps[*step_index].routing = routing;
    }

    for edge in &edges {
        let Some(source) = edge.source.as_deref() else {
            notes.push(format!(
                "the Visio connector `{}`{} has no begin/end glue; it is not routed",
                edge.id,
                label_suffix(&edge.label)
            ));
            continue;
        };
        let Some(target) = edge.target.as_deref() else {
            let source_is_gateway = node_roles.get(source).is_some_and(
                |role| matches!(role, NodeRole::Step(index) if steps[*index].kind == "gate"),
            );
            if !source_is_gateway {
                notes.push(format!(
                    "the Visio connector `{}`{} has no begin/end glue; it is not routed",
                    edge.id,
                    label_suffix(&edge.label)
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
                "the Visio connector `{}` points at a shape that is not a step or an end event; \
                 it is not routed",
                edge.id
            ));
            continue;
        }
        if !edge.label.trim().is_empty() {
            notes.push(format!(
                "the Visio connector `{}` carries the label `{}`; only a gateway's outgoing \
                 connector names an outcome",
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
        process_name: page_name.unwrap_or_else(|| "Visio drawing".to_owned()),
        steps: ordered_steps,
        ends,
        notes,
    })
}
