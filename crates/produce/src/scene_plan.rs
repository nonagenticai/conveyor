//! `produce.scene_plan` — the pure half (#2746): validation, feature rendering, readiness
//! derivation and deterministic document bytes.
//!
//! One scene list is the source for every technical artifact of a demo package: a scenes
//! document, one action manifest per persona, runnable or specification-only Gherkin features,
//! and a scene x capability x gap readiness matrix with derived status counts. Nothing here
//! touches the store, the clock or a random source: the same input always produces byte-identical
//! documents, and the action in `conveyor-actions` only writes what this module built.
//!
//! ## The runner's closed grammar
//!
//! The rendered runnable `Feature` must be accepted by `media.run_gherkin`. Its executor
//! (`apps/media/src/browser/gherkin.rs`) accepts a closed step vocabulary and one selector form
//! only, so every action line and every corpus selector is validated here before any document is
//! written. A step outside the vocabulary is refused with `step_not_supported`, a compound
//! selector with `selector_not_supported`, and an unquoted accessible locator with
//! `selector_ambiguous` — the executor's own stable codes.
//!
//! ## Status derivation
//!
//! Scenes carry one of the five package statuses: `gherkin_ready`, `gherkin_ready_dynamic`,
//! `system`, `manual_only` and `blocked_today`. `gherkin_ready` scenes need every referenced
//! selector `proven` in the corpus (a pending selector on one is a validation refusal), while a
//! `gherkin_ready_dynamic` scene is derived back to `blocked_today` when a referenced selector is
//! pending, with a derived blocking gap naming the selector. Counts are always derived from the
//! scenes and the corpus, never taken from the caller; a supplied summary that disagrees is
//! refused by film and status.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

/// The closed scene status vocabulary, in count order.
pub const STATUS_VOCABULARY: [&str; 5] = [
    "gherkin_ready",
    "gherkin_ready_dynamic",
    "system",
    "manual_only",
    "blocked_today",
];

/// The closed selector corpus status vocabulary.
pub const SELECTOR_STATUS_VOCABULARY: [&str; 2] = ["proven", "pending"];

/// Stable refusal codes. The step and selector codes are the same ones the Gherkin executor
/// emits for the same grammar.
pub mod code {
    pub const STEP_NOT_SUPPORTED: &str = "step_not_supported";
    pub const SELECTOR_NOT_SUPPORTED: &str = "selector_not_supported";
    pub const SELECTOR_AMBIGUOUS: &str = "selector_ambiguous";
    pub const DUPLICATE_SCENE_ID: &str = "duplicate_scene_id";
    pub const DURATION_MISMATCH: &str = "duration_mismatch";
    pub const UNKNOWN_SELECTOR: &str = "unknown_selector";
    pub const PENDING_SELECTOR_ON_READY: &str = "pending_selector_on_ready_scene";
    pub const UNDECLARED_GAP: &str = "undeclared_gap";
    pub const MISSING_BLOCKING_GAP: &str = "missing_blocking_gap";
    pub const UNKNOWN_STATUS: &str = "unknown_status";
    pub const UNKNOWN_SELECTOR_STATUS: &str = "unknown_selector_status";
    pub const DUPLICATE_SELECTOR_ID: &str = "duplicate_selector_id";
    pub const DUPLICATE_GAP_ID: &str = "duplicate_gap_id";
    pub const DUPLICATE_PERSONA: &str = "duplicate_persona";
    pub const UNKNOWN_DEPENDENCY: &str = "unknown_dependency";
    pub const DEPENDENCY_ORDER: &str = "dependency_order";
    pub const DEPENDENCY_SESSION: &str = "dependency_session";
    pub const MISSING_VARIABLE: &str = "missing_variable";
    pub const SUMMARY_MISMATCH: &str = "summary_mismatch";
    pub const UNKNOWN_SUMMARY_FILM: &str = "unknown_summary_film";
    pub const DUPLICATE_SUMMARY_FILM: &str = "duplicate_summary_film";
    pub const EMPTY_FILMS: &str = "empty_films";
    pub const EMPTY_SCENES: &str = "empty_scenes";
    pub const EMPTY_ID: &str = "empty_id";
    pub const ZERO_DURATION: &str = "zero_duration";
    pub const INVALID_URL: &str = "invalid_url";
    pub const EMPTY_ACTIONS: &str = "empty_actions";
    pub const INVALID_EXPECTED_STATE: &str = "invalid_expected_state";
    pub const INVALID_PERSONA: &str = "invalid_persona";
    pub const INVALID_SCENE_ID: &str = "invalid_scene_id";
    pub const INVALID_TITLE: &str = "invalid_title";
    pub const EMPTY_FIELD: &str = "empty_field";
}

/// One scene's declared status.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneStatus {
    GherkinReady,
    GherkinReadyDynamic,
    System,
    ManualOnly,
    BlockedToday,
}

impl SceneStatus {
    pub const ALL: [SceneStatus; 5] = [
        SceneStatus::GherkinReady,
        SceneStatus::GherkinReadyDynamic,
        SceneStatus::System,
        SceneStatus::ManualOnly,
        SceneStatus::BlockedToday,
    ];

    /// Parse the wire spelling; `None` for anything outside the closed vocabulary.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim() {
            "gherkin_ready" => Some(Self::GherkinReady),
            "gherkin_ready_dynamic" => Some(Self::GherkinReadyDynamic),
            "system" => Some(Self::System),
            "manual_only" => Some(Self::ManualOnly),
            "blocked_today" => Some(Self::BlockedToday),
            _ => None,
        }
    }

    /// The wire spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::GherkinReady => "gherkin_ready",
            Self::GherkinReadyDynamic => "gherkin_ready_dynamic",
            Self::System => "system",
            Self::ManualOnly => "manual_only",
            Self::BlockedToday => "blocked_today",
        }
    }

    /// A declared ready status: the scene asks to run in the browser.
    fn is_ready_declared(self) -> bool {
        matches!(self, Self::GherkinReady | Self::GherkinReadyDynamic)
    }

    /// An effective status the runnable feature carries.
    pub fn is_runnable(self) -> bool {
        matches!(self, Self::GherkinReady | Self::GherkinReadyDynamic)
    }
}

/// A selector corpus entry's status.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectorStatus {
    Proven,
    Pending,
}

impl SelectorStatus {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim() {
            "proven" => Some(Self::Proven),
            "pending" => Some(Self::Pending),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Proven => "proven",
            Self::Pending => "pending",
        }
    }
}

/// The pure scene plan input.
#[derive(Clone, Debug)]
pub struct Plan {
    pub films: Vec<Film>,
    pub selectors: Vec<SelectorDef>,
    pub gaps: Vec<Gap>,
    pub variables: BTreeMap<String, String>,
    pub summary: Option<Vec<FilmSummary>>,
}

#[derive(Clone, Debug)]
pub struct Film {
    pub persona: String,
    pub role: String,
    pub title: String,
    pub target_seconds: u32,
    pub scenes: Vec<Scene>,
}

#[derive(Clone, Debug)]
pub struct Scene {
    pub id: String,
    pub target_seconds: u32,
    pub url: String,
    pub capability: String,
    pub actions: Vec<String>,
    pub selectors: Vec<String>,
    pub expected_state: String,
    pub status: String,
    pub session: Option<String>,
    pub depends_on: Option<String>,
    pub blocking_gap: Option<String>,
}

#[derive(Clone, Debug)]
pub struct SelectorDef {
    pub id: String,
    pub selector: String,
    pub status: String,
    pub capability: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Gap {
    pub id: String,
    pub description: String,
}

#[derive(Clone, Debug)]
pub struct FilmSummary {
    pub persona: String,
    pub counts: Counts,
}

/// Per-status scene counts; the field names are the status vocabulary.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Counts {
    pub gherkin_ready: u32,
    pub gherkin_ready_dynamic: u32,
    pub system: u32,
    pub manual_only: u32,
    pub blocked_today: u32,
}

impl Counts {
    pub fn get(&self, status: SceneStatus) -> u32 {
        match status {
            SceneStatus::GherkinReady => self.gherkin_ready,
            SceneStatus::GherkinReadyDynamic => self.gherkin_ready_dynamic,
            SceneStatus::System => self.system,
            SceneStatus::ManualOnly => self.manual_only,
            SceneStatus::BlockedToday => self.blocked_today,
        }
    }

    fn increment(&mut self, status: SceneStatus) {
        match status {
            SceneStatus::GherkinReady => self.gherkin_ready += 1,
            SceneStatus::GherkinReadyDynamic => self.gherkin_ready_dynamic += 1,
            SceneStatus::System => self.system += 1,
            SceneStatus::ManualOnly => self.manual_only += 1,
            SceneStatus::BlockedToday => self.blocked_today += 1,
        }
    }

    fn add(&mut self, other: Counts) {
        self.gherkin_ready += other.gherkin_ready;
        self.gherkin_ready_dynamic += other.gherkin_ready_dynamic;
        self.system += other.system;
        self.manual_only += other.manual_only;
        self.blocked_today += other.blocked_today;
    }
}

/// One field-scoped validation refusal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidationError {
    pub field: String,
    pub code: &'static str,
    pub detail: String,
}

fn refusal(
    field: impl Into<String>,
    code: &'static str,
    detail: impl Into<String>,
) -> ValidationError {
    ValidationError {
        field: field.into(),
        code,
        detail: detail.into(),
    }
}

/// One deterministic document the action stores.
#[derive(Clone, Debug)]
pub struct GeneratedDocument {
    pub role: &'static str,
    pub persona: Option<String>,
    pub format: &'static str,
    pub title: String,
    pub content_type: &'static str,
    pub bytes: Vec<u8>,
}

/// The per-film timing check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimingEntry {
    pub persona: String,
    pub target_seconds: u32,
    pub scenes_seconds: u64,
    pub matches: bool,
}

/// The per-film derived status and selector counts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilmCounts {
    pub persona: String,
    pub counts: Counts,
    pub proven_selectors: u32,
    pub pending_selectors: u32,
}

/// Everything one plan invocation emits.
#[derive(Clone, Debug)]
pub struct Generated {
    pub documents: Vec<GeneratedDocument>,
    pub timing: Vec<TimingEntry>,
    pub counts: Vec<FilmCounts>,
}

/// Validate and render one scene plan. The error list is empty exactly when the documents were
/// produced; no document is built from an invalid plan.
pub fn generate(plan: &Plan) -> Result<Generated, Vec<ValidationError>> {
    let mut missing = BTreeSet::new();
    let substituted = substitute_plan(plan, &mut missing);
    let mut errors: Vec<ValidationError> = missing
        .iter()
        .map(|name| {
            refusal(
                format!("variables.{name}"),
                code::MISSING_VARIABLE,
                format!(
                    "no value supplied for placeholder {}",
                    placeholder_token(name)
                ),
            )
        })
        .collect();
    let prepared = validate(&substituted, &mut errors);
    if !errors.is_empty() {
        return Err(errors);
    }
    let prepared = prepared.expect("validation produced a plan when it reported no errors");
    Ok(render(&prepared))
}

// ── placeholders ────────────────────────────────────────────────────────────────────────────

fn placeholder_token(name: &str) -> String {
    format!("{}{}{}", "{{", name, "}}")
}

fn substitute(
    input: &str,
    variables: &BTreeMap<String, String>,
    missing: &mut BTreeSet<String>,
) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        if let Some(end) = after.find("}}") {
            let name = after[..end].trim();
            if name.is_empty() {
                out.push_str("{{}}");
            } else if let Some(value) = variables.get(name) {
                out.push_str(value);
            } else {
                missing.insert(name.to_owned());
                out.push_str(&placeholder_token(name));
            }
            rest = &after[end + 2..];
        } else {
            out.push_str(&rest[start..]);
            rest = "";
        }
    }
    out.push_str(rest);
    out
}

fn substitute_plan(plan: &Plan, missing: &mut BTreeSet<String>) -> Plan {
    let variables = &plan.variables;
    Plan {
        films: plan
            .films
            .iter()
            .map(|film| Film {
                persona: film.persona.clone(),
                role: substitute(&film.role, variables, missing),
                title: substitute(&film.title, variables, missing),
                target_seconds: film.target_seconds,
                scenes: film
                    .scenes
                    .iter()
                    .map(|scene| Scene {
                        id: scene.id.clone(),
                        target_seconds: scene.target_seconds,
                        url: substitute(&scene.url, variables, missing),
                        capability: substitute(&scene.capability, variables, missing),
                        actions: scene
                            .actions
                            .iter()
                            .map(|action| substitute(action, variables, missing))
                            .collect(),
                        selectors: scene.selectors.clone(),
                        expected_state: substitute(&scene.expected_state, variables, missing),
                        status: scene.status.clone(),
                        session: scene.session.clone(),
                        depends_on: scene.depends_on.clone(),
                        blocking_gap: scene.blocking_gap.clone(),
                    })
                    .collect(),
            })
            .collect(),
        selectors: plan
            .selectors
            .iter()
            .map(|selector| SelectorDef {
                id: selector.id.clone(),
                selector: substitute(&selector.selector, variables, missing),
                status: selector.status.clone(),
                capability: selector
                    .capability
                    .as_deref()
                    .map(|capability| substitute(capability, variables, missing)),
            })
            .collect(),
        gaps: plan
            .gaps
            .iter()
            .map(|gap| Gap {
                id: gap.id.clone(),
                description: substitute(&gap.description, variables, missing),
            })
            .collect(),
        variables: plan.variables.clone(),
        summary: plan.summary.clone(),
    }
}

// ── validation and preparation ──────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
struct PreparedSelector {
    id: String,
    selector: String,
    status: SelectorStatus,
    capability: Option<String>,
}

#[derive(Clone, Debug)]
struct ResolvedSelector {
    id: String,
    selector: String,
    status: SelectorStatus,
}

#[derive(Clone, Debug)]
struct PreparedScene {
    id: String,
    target_seconds: u32,
    url: String,
    capability: String,
    actions: Vec<String>,
    selector_refs: Vec<String>,
    resolved_selectors: Vec<ResolvedSelector>,
    expected_state: String,
    declared: SceneStatus,
    effective: SceneStatus,
    blocking_gap: Option<String>,
    blocking_gap_description: Option<String>,
    effective_blocking_gap: Option<String>,
    effective_blocking_gap_description: Option<String>,
    derived_gaps: Vec<String>,
    session: Option<String>,
    depends_on: Option<String>,
}

impl PreparedScene {
    fn runs(&self) -> bool {
        self.effective.is_runnable()
    }
}

#[derive(Clone, Debug)]
struct PreparedFilm {
    persona: String,
    role: String,
    title: String,
    target_seconds: u32,
    scenes_seconds: u64,
    scenes: Vec<PreparedScene>,
    counts: Counts,
    proven_selectors: u32,
    pending_selectors: u32,
}

#[derive(Clone, Debug)]
struct Prepared {
    films: Vec<PreparedFilm>,
    selectors: BTreeMap<String, PreparedSelector>,
    gaps: BTreeMap<String, String>,
}

fn validate(plan: &Plan, errors: &mut Vec<ValidationError>) -> Option<Prepared> {
    if plan.films.is_empty() {
        errors.push(refusal(
            "films",
            code::EMPTY_FILMS,
            "a scene plan needs at least one film",
        ));
    }

    let mut selectors: BTreeMap<String, PreparedSelector> = BTreeMap::new();
    let mut seen_selector_ids: BTreeSet<String> = BTreeSet::new();
    for (index, selector) in plan.selectors.iter().enumerate() {
        let id = selector.id.trim();
        let label = if id.is_empty() {
            format!("selectors[{index}]")
        } else {
            format!("selectors.{id}")
        };
        if id.is_empty() {
            errors.push(refusal(
                format!("{label}.id"),
                code::EMPTY_ID,
                format!("selector {index} has an empty id"),
            ));
        } else if !seen_selector_ids.insert(id.to_owned()) {
            errors.push(refusal(
                format!("{label}.id"),
                code::DUPLICATE_SELECTOR_ID,
                format!("selector id {id:?} is declared twice"),
            ));
        }
        let status = match SelectorStatus::parse(&selector.status) {
            Some(status) => Some(status),
            None => {
                errors.push(refusal(
                    format!("{label}.status"),
                    code::UNKNOWN_SELECTOR_STATUS,
                    format!(
                        "selector {id:?} status {:?} is not one of {}",
                        selector.status,
                        SELECTOR_STATUS_VOCABULARY.join(", ")
                    ),
                ));
                None
            }
        };
        if let Err(issue) = validate_selector(&selector.selector) {
            errors.push(refusal(
                format!("{label}.selector"),
                issue.code,
                format!("selector {id:?} {}: {}", selector.selector, issue.detail),
            ));
        }
        if let Some(status) = status
            && !id.is_empty()
            && !selectors.contains_key(id)
        {
            selectors.insert(
                id.to_owned(),
                PreparedSelector {
                    id: id.to_owned(),
                    selector: selector.selector.clone(),
                    status,
                    capability: selector.capability.clone(),
                },
            );
        }
    }

    let mut gaps: BTreeMap<String, String> = BTreeMap::new();
    let mut seen_gap_ids: BTreeSet<String> = BTreeSet::new();
    for (index, gap) in plan.gaps.iter().enumerate() {
        let id = gap.id.trim();
        let label = if id.is_empty() {
            format!("gaps[{index}]")
        } else {
            format!("gaps.{id}")
        };
        if id.is_empty() {
            errors.push(refusal(
                format!("{label}.id"),
                code::EMPTY_ID,
                format!("gap {index} has an empty id"),
            ));
        } else if !seen_gap_ids.insert(id.to_owned()) {
            errors.push(refusal(
                format!("{label}.id"),
                code::DUPLICATE_GAP_ID,
                format!("gap id {id:?} is declared twice"),
            ));
        }
        if gap.description.trim().is_empty() {
            errors.push(refusal(
                format!("{label}.description"),
                code::EMPTY_FIELD,
                format!("gap {id:?} needs a description"),
            ));
        }
        if !id.is_empty() && !gaps.contains_key(id) {
            gaps.insert(id.to_owned(), gap.description.trim().to_owned());
        }
    }

    let mut personas: BTreeSet<String> = BTreeSet::new();
    let mut films: Vec<PreparedFilm> = Vec::with_capacity(plan.films.len());
    for (film_index, film) in plan.films.iter().enumerate() {
        let persona = film.persona.trim();
        let film_label = if persona.is_empty() {
            format!("films[{film_index}]")
        } else {
            format!("films.{persona}")
        };
        if persona.is_empty() {
            errors.push(refusal(
                format!("films[{film_index}].persona"),
                code::EMPTY_FIELD,
                format!("film {film_index} has an empty persona"),
            ));
        } else if !valid_persona(persona) {
            errors.push(refusal(
                format!("{film_label}.persona"),
                code::INVALID_PERSONA,
                format!("film persona {persona:?} must be alphanumeric with '-' or '_'"),
            ));
        } else if !personas.insert(persona.to_owned()) {
            errors.push(refusal(
                format!("{film_label}.persona"),
                code::DUPLICATE_PERSONA,
                format!("film persona {persona:?} is declared twice"),
            ));
        }
        if film.role.trim().is_empty() {
            errors.push(refusal(
                format!("{film_label}.role"),
                code::EMPTY_FIELD,
                format!("film {persona:?} needs a role"),
            ));
        }
        let title = film.title.trim();
        if title.is_empty() || title.contains('\n') || title.contains('\r') {
            errors.push(refusal(
                format!("{film_label}.title"),
                code::INVALID_TITLE,
                format!("film {persona:?} needs a one-line title"),
            ));
        }
        if film.target_seconds == 0 {
            errors.push(refusal(
                format!("{film_label}.target_seconds"),
                code::ZERO_DURATION,
                format!("film {persona:?} needs a positive target_seconds"),
            ));
        }
        if film.scenes.is_empty() {
            errors.push(refusal(
                format!("{film_label}.scenes"),
                code::EMPTY_SCENES,
                format!("film {persona:?} needs at least one scene"),
            ));
        }

        // First pass over the scenes: ids and the earlier-scene index for dependency checks.
        let mut index_by_id: BTreeMap<String, usize> = BTreeMap::new();
        let mut seen_scene_ids: BTreeSet<String> = BTreeSet::new();
        for (scene_index, scene) in film.scenes.iter().enumerate() {
            let id = scene.id.trim();
            let label = if id.is_empty() {
                format!("{film_label}.scenes[{scene_index}]")
            } else {
                format!("{film_label}.scenes.{id}")
            };
            if id.is_empty() {
                errors.push(refusal(
                    format!("{label}.id"),
                    code::EMPTY_ID,
                    format!("film {persona:?} scene {scene_index} has an empty id"),
                ));
                continue;
            }
            if !valid_scene_id(id) {
                errors.push(refusal(
                    format!("{label}.id"),
                    code::INVALID_SCENE_ID,
                    format!(
                        "film {persona:?} scene id {id:?} must be alphanumeric with '-', '_' or '.'"
                    ),
                ));
            }
            if !seen_scene_ids.insert(id.to_owned()) {
                errors.push(refusal(
                    format!("{label}.id"),
                    code::DUPLICATE_SCENE_ID,
                    format!("film {persona:?} repeats scene id {id:?}"),
                ));
            } else {
                index_by_id.insert(id.to_owned(), scene_index);
            }
        }

        let mut scenes: Vec<PreparedScene> = Vec::with_capacity(film.scenes.len());
        for (scene_index, scene) in film.scenes.iter().enumerate() {
            let id = scene.id.trim();
            let label = if id.is_empty() {
                format!("{film_label}.scenes[{scene_index}]")
            } else {
                format!("{film_label}.scenes.{id}")
            };
            if scene.target_seconds == 0 {
                errors.push(refusal(
                    format!("{label}.target_seconds"),
                    code::ZERO_DURATION,
                    format!("film {persona:?} scene {id:?} needs a positive target_seconds"),
                ));
            }
            let url = scene.url.trim();
            if !valid_url(url) {
                errors.push(refusal(
                    format!("{label}.url"),
                    code::INVALID_URL,
                    format!(
                        "film {persona:?} scene {id:?} url {url:?} must start with http://, https:// or file://"
                    ),
                ));
            }
            if scene.capability.trim().is_empty() {
                errors.push(refusal(
                    format!("{label}.capability"),
                    code::EMPTY_FIELD,
                    format!("film {persona:?} scene {id:?} needs a capability"),
                ));
            }
            let status = match SceneStatus::parse(&scene.status) {
                Some(status) => Some(status),
                None => {
                    errors.push(refusal(
                        format!("{label}.status"),
                        code::UNKNOWN_STATUS,
                        format!(
                            "film {persona:?} scene {id:?} status {:?} is not one of {}",
                            scene.status,
                            STATUS_VOCABULARY.join(", ")
                        ),
                    ));
                    None
                }
            };
            if scene.actions.is_empty() && status.is_some_and(SceneStatus::is_ready_declared) {
                errors.push(refusal(
                    format!("{label}.actions"),
                    code::EMPTY_ACTIONS,
                    format!("film {persona:?} scene {id:?} is runnable and needs at least one action line"),
                ));
            }
            for (action_index, action) in scene.actions.iter().enumerate() {
                if let Err(issue) = validate_step(action) {
                    errors.push(refusal(
                        format!("{label}.actions"),
                        issue.code,
                        format!(
                            "film {persona:?} scene {id:?} action {} {:?}: {}",
                            action_index + 1,
                            action,
                            issue.detail
                        ),
                    ));
                }
            }
            let expected_state = scene.expected_state.trim();
            if expected_state.contains('"')
                || expected_state.contains('\n')
                || expected_state.contains('\r')
            {
                errors.push(refusal(
                    format!("{label}.expected_state"),
                    code::INVALID_EXPECTED_STATE,
                    format!(
                        "film {persona:?} scene {id:?} expected_state must be one line without double quotes"
                    ),
                ));
            }

            let mut resolved_selectors: Vec<ResolvedSelector> = Vec::new();
            for selector_ref in &scene.selectors {
                match selectors.get(selector_ref) {
                    None => errors.push(refusal(
                        format!("{label}.selectors"),
                        code::UNKNOWN_SELECTOR,
                        format!(
                            "film {persona:?} scene {id:?} references unknown selector {selector_ref:?}"
                        ),
                    )),
                    Some(definition) => {
                        if definition.status == SelectorStatus::Pending
                            && status == Some(SceneStatus::GherkinReady)
                        {
                            errors.push(refusal(
                                format!("{label}.selectors"),
                                code::PENDING_SELECTOR_ON_READY,
                                format!(
                                    "film {persona:?} scene {id:?} is gherkin_ready but selector {selector_ref:?} is pending in the corpus"
                                ),
                            ));
                        }
                        resolved_selectors.push(ResolvedSelector {
                            id: definition.id.clone(),
                            selector: definition.selector.clone(),
                            status: definition.status,
                        });
                    }
                }
            }

            let mut blocking_gap: Option<String> = None;
            let mut blocking_gap_description: Option<String> = None;
            match &scene.blocking_gap {
                Some(gap_id) => {
                    let gap_id = gap_id.trim();
                    match gaps.get(gap_id) {
                        Some(description) if !gap_id.is_empty() => {
                            blocking_gap = Some(gap_id.to_owned());
                            blocking_gap_description = Some(description.to_string());
                        }
                        _ => errors.push(refusal(
                            format!("{label}.blocking_gap"),
                            code::UNDECLARED_GAP,
                            format!(
                                "film {persona:?} scene {id:?} names undeclared blocking gap {gap_id:?}"
                            ),
                        )),
                    }
                }
                None => {
                    if let Some(status) = status
                        && !status.is_ready_declared()
                    {
                        errors.push(refusal(
                            format!("{label}.blocking_gap"),
                            code::MISSING_BLOCKING_GAP,
                            format!(
                                "film {persona:?} scene {id:?} status {} needs a declared blocking_gap",
                                status.as_str()
                            ),
                        ));
                    }
                }
            }

            if let Some(session) = &scene.session
                && session.trim().is_empty()
            {
                errors.push(refusal(
                    format!("{label}.session"),
                    code::EMPTY_FIELD,
                    format!("film {persona:?} scene {id:?} session must not be empty"),
                ));
            }

            if let Some(dep) = &scene.depends_on {
                let dep = dep.trim();
                match index_by_id.get(dep) {
                    None => errors.push(refusal(
                        format!("{label}.depends_on"),
                        code::UNKNOWN_DEPENDENCY,
                        format!("film {persona:?} scene {id:?} depends_on unknown scene {dep:?}"),
                    )),
                    Some(&dep_index) => {
                        if dep_index >= scene_index {
                            errors.push(refusal(
                                format!("{label}.depends_on"),
                                code::DEPENDENCY_ORDER,
                                format!(
                                    "film {persona:?} scene {id:?} depends_on {dep:?}, which must be an earlier scene in the same film"
                                ),
                            ));
                        } else {
                            let dep_session = film.scenes[dep_index].session.as_deref();
                            let shared = scene
                                .session
                                .as_deref()
                                .is_some_and(|session| !session.trim().is_empty())
                                && scene.session.as_deref() == dep_session;
                            if !shared {
                                errors.push(refusal(
                                    format!("{label}.session"),
                                    code::DEPENDENCY_SESSION,
                                    format!(
                                        "film {persona:?} scene {id:?} continues {dep:?} but they do not share one session key"
                                    ),
                                ));
                            }
                        }
                    }
                }
            }

            let declared = status.unwrap_or(SceneStatus::BlockedToday);
            let mut derived_gaps: Vec<String> = Vec::new();
            let effective = match declared {
                SceneStatus::GherkinReady => SceneStatus::GherkinReady,
                SceneStatus::GherkinReadyDynamic => {
                    if resolved_selectors
                        .iter()
                        .any(|selector| selector.status == SelectorStatus::Pending)
                    {
                        let mut seen: BTreeSet<&str> = BTreeSet::new();
                        for selector in &resolved_selectors {
                            if selector.status == SelectorStatus::Pending
                                && seen.insert(selector.id.as_str())
                            {
                                derived_gaps.push(format!("selector {} is pending", selector.id));
                            }
                        }
                        SceneStatus::BlockedToday
                    } else {
                        SceneStatus::GherkinReadyDynamic
                    }
                }
                other => other,
            };
            let effective_blocking_gap = blocking_gap
                .clone()
                .or_else(|| derived_gaps.first().cloned());
            let effective_blocking_gap_description = blocking_gap_description
                .clone()
                .or_else(|| derived_gaps.first().cloned());

            scenes.push(PreparedScene {
                id: id.to_owned(),
                target_seconds: scene.target_seconds,
                url: url.to_owned(),
                capability: scene.capability.trim().to_owned(),
                actions: scene.actions.clone(),
                selector_refs: scene.selectors.clone(),
                resolved_selectors,
                expected_state: expected_state.to_owned(),
                declared,
                effective,
                blocking_gap,
                blocking_gap_description,
                effective_blocking_gap,
                effective_blocking_gap_description,
                derived_gaps,
                session: scene.session.clone(),
                depends_on: scene.depends_on.clone(),
            });
        }

        let scenes_seconds: u64 = film
            .scenes
            .iter()
            .map(|scene| u64::from(scene.target_seconds))
            .sum();
        if scenes_seconds != u64::from(film.target_seconds) {
            errors.push(refusal(
                format!("{film_label}.target_seconds"),
                code::DURATION_MISMATCH,
                format!(
                    "film {persona:?}: scenes total {scenes_seconds}s, target_seconds is {}s",
                    film.target_seconds
                ),
            ));
        }

        let mut counts = Counts::default();
        for scene in &scenes {
            counts.increment(scene.effective);
        }
        let mut referenced: BTreeSet<&str> = BTreeSet::new();
        for scene in &scenes {
            for selector in &scene.resolved_selectors {
                referenced.insert(selector.id.as_str());
            }
        }
        let mut proven_selectors = 0u32;
        let mut pending_selectors = 0u32;
        for id in referenced {
            if let Some(definition) = selectors.get(id) {
                match definition.status {
                    SelectorStatus::Proven => proven_selectors += 1,
                    SelectorStatus::Pending => pending_selectors += 1,
                }
            }
        }

        films.push(PreparedFilm {
            persona: persona.to_owned(),
            role: film.role.trim().to_owned(),
            title: title.to_owned(),
            target_seconds: film.target_seconds,
            scenes_seconds,
            scenes,
            counts,
            proven_selectors,
            pending_selectors,
        });
    }

    // A supplied summary is checked against the derived per-film counts; it can never replace
    // them. An unknown or repeated film entry is its own refusal.
    if let Some(summary) = &plan.summary {
        let mut seen_summary: BTreeSet<String> = BTreeSet::new();
        for row in summary {
            let persona = row.persona.trim();
            if !seen_summary.insert(persona.to_owned()) {
                errors.push(refusal(
                    format!("summary.{persona}.persona"),
                    code::DUPLICATE_SUMMARY_FILM,
                    format!("summary names film {persona:?} twice"),
                ));
                continue;
            }
            let Some(film) = films.iter().find(|film| film.persona == persona) else {
                errors.push(refusal(
                    format!("summary.{persona}.persona"),
                    code::UNKNOWN_SUMMARY_FILM,
                    format!("summary names film {persona:?} which is not in films"),
                ));
                continue;
            };
            for status in SceneStatus::ALL {
                let derived = film.counts.get(status);
                let supplied = row.counts.get(status);
                if derived != supplied {
                    errors.push(refusal(
                        format!("summary.{persona}.counts.{}", status.as_str()),
                        code::SUMMARY_MISMATCH,
                        format!(
                            "film {persona:?} derived {} = {derived}, supplied {supplied}",
                            status.as_str()
                        ),
                    ));
                }
            }
        }
    }

    if errors.is_empty() {
        Some(Prepared {
            films,
            selectors,
            gaps,
        })
    } else {
        None
    }
}

fn valid_persona(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
}

fn valid_scene_id(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.'))
}

fn valid_url(text: &str) -> bool {
    text.starts_with("http://") || text.starts_with("https://") || text.starts_with("file://")
}

// ── rendering ───────────────────────────────────────────────────────────────────────────────

#[derive(Serialize)]
struct ScenesDocument {
    version: u32,
    films: Vec<FilmScenesDocument>,
    selectors: Vec<SelectorDocument>,
    gaps: Vec<GapDocument>,
    timing: Vec<TimingDocument>,
}

#[derive(Serialize)]
struct FilmScenesDocument {
    persona: String,
    role: String,
    title: String,
    target_seconds: u32,
    scenes_seconds: u64,
    scenes: Vec<SceneDocument>,
}

#[derive(Serialize)]
struct SceneDocument {
    id: String,
    target_seconds: u32,
    url: String,
    capability: String,
    actions: Vec<String>,
    selectors: Vec<String>,
    selector_details: Vec<SelectorRefDocument>,
    expected_state: String,
    status: String,
    session: Option<String>,
    depends_on: Option<String>,
    blocking_gap: Option<String>,
    blocking_gap_description: Option<String>,
}

#[derive(Serialize)]
struct SelectorDocument {
    id: String,
    selector: String,
    status: String,
    capability: Option<String>,
}

#[derive(Serialize)]
struct GapDocument {
    id: String,
    description: String,
}

#[derive(Serialize)]
struct SelectorRefDocument {
    id: String,
    selector: String,
    status: String,
}

#[derive(Serialize)]
struct TimingDocument {
    persona: String,
    target_seconds: u32,
    scenes_seconds: u64,
    matches: bool,
}

#[derive(Serialize)]
struct ActionManifestDocument {
    version: u32,
    persona: String,
    role: String,
    title: String,
    request_options: RequestOptionsDocument,
    scenarios: Vec<ScenarioDocument>,
    scenes: Vec<ActionSceneDocument>,
}

#[derive(Serialize)]
struct RequestOptionsDocument {
    target_url: String,
    viewport: ViewportDocument,
    timeout_per_test_ms: u64,
    retries: u32,
    allow_network: bool,
}

#[derive(Serialize)]
struct ViewportDocument {
    width: u32,
    height: u32,
}

#[derive(Serialize)]
struct ScenarioDocument {
    name: String,
    session: Option<String>,
    scenes: Vec<String>,
}

#[derive(Serialize)]
struct ActionSceneDocument {
    id: String,
    capability: String,
    declared_status: String,
    effective_status: String,
    url: String,
    session: Option<String>,
    depends_on: Option<String>,
    continuation_note: Option<String>,
    blocking_gap: Option<String>,
    blocking_gap_description: Option<String>,
    selector_refs: Vec<String>,
    expected_state: String,
    steps: Vec<StepDocument>,
}

#[derive(Serialize)]
struct StepDocument {
    keyword: String,
    text: String,
}

#[derive(Serialize)]
struct ReadinessDocument {
    version: u32,
    matrix: Vec<ReadinessRowDocument>,
    films: Vec<FilmReadinessDocument>,
    totals: TotalsDocument,
}

#[derive(Serialize)]
struct ReadinessRowDocument {
    film: String,
    scene: String,
    capability: String,
    declared_status: String,
    status: String,
    blocking_gap: Option<String>,
    blocking_gap_description: Option<String>,
    gaps: Vec<String>,
    selectors: Vec<SelectorRefDocument>,
}

#[derive(Serialize)]
struct FilmReadinessDocument {
    persona: String,
    counts: Counts,
    selectors: SelectorCountsDocument,
    total_scenes: u32,
    target_seconds: u32,
    scenes_seconds: u64,
}

#[derive(Serialize)]
struct SelectorCountsDocument {
    proven: u32,
    pending: u32,
}

#[derive(Serialize)]
struct TotalsDocument {
    counts: Counts,
    selectors: SelectorCountsDocument,
    films: u32,
    scenes: u32,
}

struct ScenarioGroup {
    name: String,
    session: Option<String>,
    scene_indices: Vec<usize>,
}

fn scenario_groups(film: &PreparedFilm) -> Vec<ScenarioGroup> {
    let mut groups: Vec<ScenarioGroup> = Vec::new();
    let mut by_session: BTreeMap<String, usize> = BTreeMap::new();
    for (index, scene) in film.scenes.iter().enumerate() {
        if !scene.runs() {
            continue;
        }
        if let Some(session) = scene.session.as_deref() {
            if let Some(&group_index) = by_session.get(session) {
                groups[group_index].scene_indices.push(index);
            } else {
                let group_index = groups.len();
                by_session.insert(session.to_owned(), group_index);
                groups.push(ScenarioGroup {
                    name: format!("{} session {session}", film.persona),
                    session: Some(session.to_owned()),
                    scene_indices: vec![index],
                });
            }
        } else {
            groups.push(ScenarioGroup {
                name: format!("{} scene {}", film.persona, scene.id),
                session: None,
                scene_indices: vec![index],
            });
        }
    }
    groups
}

fn is_assertion(action: &str) -> bool {
    let lower = action.trim().to_ascii_lowercase();
    [
        "i expect to see ",
        "the page contains ",
        "i expect not to see ",
        "i expect the title to be ",
        "the title is ",
        "i expect the page to have a ",
        "i expect no ",
    ]
    .iter()
    .any(|prefix| lower.starts_with(prefix))
}

fn scene_steps(scene: &PreparedScene) -> Vec<(String, String)> {
    let mut steps: Vec<(String, String)> = Vec::new();
    let count = scene.actions.len();
    for (index, action) in scene.actions.iter().enumerate() {
        let keyword = if index == 0 {
            "Given"
        } else if index + 1 == count {
            if is_assertion(action) { "Then" } else { "When" }
        } else {
            "And"
        };
        steps.push((keyword.to_owned(), action.to_string()));
    }
    let expected = scene.expected_state.trim();
    if !expected.is_empty() {
        let assertion = format!("I expect to see \"{expected}\"");
        if !steps.last().is_some_and(|(_, text)| text == &assertion) {
            let keyword = if steps.last().is_some_and(|(keyword, _)| keyword == "Then") {
                "And"
            } else {
                "Then"
            };
            steps.push((keyword.to_owned(), assertion));
        }
    }
    steps
}

fn continuation_note(film: &PreparedFilm, scene: &PreparedScene) -> Option<String> {
    let dependency = scene.depends_on.as_deref()?;
    let scenario = match scene.session.as_deref() {
        Some(session) => format!("{} session {session}", film.persona),
        None => format!("{} scene {}", film.persona, scene.id),
    };
    let session = scene.session.as_deref().unwrap_or("");
    Some(format!(
        "continues {dependency} in the same single scenario {scenario:?} on shared browser session {session:?}; the runner starts a fresh browser per scenario, so both scenes run in one Scenario"
    ))
}

fn render_runnable_feature(film: &PreparedFilm) -> Option<String> {
    let groups = scenario_groups(film);
    if groups.is_empty() {
        return None;
    }
    let mut out = String::new();
    out.push_str(&format!("Feature: {}\n", film.title));
    for group in &groups {
        out.push('\n');
        out.push_str(&format!("  Scenario: {}\n", group.name));
        for &index in &group.scene_indices {
            let scene = &film.scenes[index];
            out.push_str(&format!("    # scene {}\n", scene.id));
            for (keyword, text) in scene_steps(scene) {
                out.push_str(&format!("    {keyword} {text}\n"));
            }
        }
    }
    Some(out)
}

fn render_pending_specification(film: &PreparedFilm) -> Option<String> {
    let pending: Vec<&PreparedScene> = film.scenes.iter().filter(|scene| !scene.runs()).collect();
    if pending.is_empty() {
        return None;
    }
    let mut lines: Vec<String> = Vec::new();
    lines.push(format!("# Pending specification: {}", film.title));
    lines.push(format!("# persona: {}", film.persona));
    lines.push(
        "# This document is a specification only and is not a runnable Gherkin Feature.".to_owned(),
    );
    for scene in pending {
        lines.push("#".to_owned());
        lines.push(format!("# scene: {}", scene.id));
        lines.push(format!("# capability: {}", scene.capability));
        lines.push(format!("# status: {}", scene.effective.as_str()));
        lines.push(format!(
            "# blocking_gap: {}",
            scene.effective_blocking_gap.as_deref().unwrap_or("none")
        ));
        lines.push(format!(
            "# blocking_gap_description: {}",
            scene
                .effective_blocking_gap_description
                .as_deref()
                .unwrap_or("none")
        ));
        lines.push(format!("# url: {}", scene.url));
        lines.push("# intended steps:".to_owned());
        for (keyword, text) in scene_steps(scene) {
            lines.push(format!("#   {keyword} {text}"));
        }
    }
    let mut out = lines.join("\n");
    out.push('\n');
    Some(out)
}

fn selector_refs(scene: &PreparedScene) -> Vec<SelectorRefDocument> {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut rows = Vec::new();
    for selector in &scene.resolved_selectors {
        if seen.insert(selector.id.as_str()) {
            rows.push(SelectorRefDocument {
                id: selector.id.clone(),
                selector: selector.selector.clone(),
                status: selector.status.as_str().to_owned(),
            });
        }
    }
    rows
}

fn film_request_options(film: &PreparedFilm) -> RequestOptionsDocument {
    let target_url = film
        .scenes
        .iter()
        .find(|scene| scene.runs())
        .or_else(|| film.scenes.first())
        .map(|scene| scene.url.clone())
        .unwrap_or_default();
    let allow_network = film
        .scenes
        .iter()
        .any(|scene| scene.url.starts_with("http://") || scene.url.starts_with("https://"));
    RequestOptionsDocument {
        target_url,
        viewport: ViewportDocument {
            width: 1280,
            height: 720,
        },
        timeout_per_test_ms: 30_000,
        retries: 0,
        allow_network,
    }
}

fn action_manifest_document(film: &PreparedFilm) -> ActionManifestDocument {
    let scenarios = scenario_groups(film)
        .into_iter()
        .map(|group| ScenarioDocument {
            name: group.name,
            session: group.session,
            scenes: group
                .scene_indices
                .iter()
                .map(|&index| film.scenes[index].id.clone())
                .collect(),
        })
        .collect();
    let scenes = film
        .scenes
        .iter()
        .map(|scene| ActionSceneDocument {
            id: scene.id.clone(),
            capability: scene.capability.clone(),
            declared_status: scene.declared.as_str().to_owned(),
            effective_status: scene.effective.as_str().to_owned(),
            url: scene.url.clone(),
            session: scene.session.clone(),
            depends_on: scene.depends_on.clone(),
            continuation_note: continuation_note(film, scene),
            blocking_gap: scene.effective_blocking_gap.clone(),
            blocking_gap_description: scene.effective_blocking_gap_description.clone(),
            selector_refs: scene.selector_refs.clone(),
            expected_state: scene.expected_state.clone(),
            steps: scene_steps(scene)
                .into_iter()
                .map(|(keyword, text)| StepDocument { keyword, text })
                .collect(),
        })
        .collect();
    ActionManifestDocument {
        version: 1,
        persona: film.persona.clone(),
        role: film.role.clone(),
        title: film.title.clone(),
        request_options: film_request_options(film),
        scenarios,
        scenes,
    }
}

fn readiness_document(prepared: &Prepared) -> ReadinessDocument {
    let mut matrix = Vec::new();
    let mut films = Vec::new();
    let mut totals = TotalsDocument {
        counts: Counts::default(),
        selectors: SelectorCountsDocument {
            proven: 0,
            pending: 0,
        },
        films: prepared.films.len() as u32,
        scenes: 0,
    };
    for film in &prepared.films {
        films.push(FilmReadinessDocument {
            persona: film.persona.clone(),
            counts: film.counts,
            selectors: SelectorCountsDocument {
                proven: film.proven_selectors,
                pending: film.pending_selectors,
            },
            total_scenes: film.scenes.len() as u32,
            target_seconds: film.target_seconds,
            scenes_seconds: film.scenes_seconds,
        });
        totals.counts.add(film.counts);
        totals.selectors.proven += film.proven_selectors;
        totals.selectors.pending += film.pending_selectors;
        totals.scenes += film.scenes.len() as u32;
        for scene in &film.scenes {
            let mut gaps: Vec<String> = Vec::new();
            if let Some(description) = &scene.blocking_gap_description {
                gaps.push(description.to_string());
            }
            for derived in &scene.derived_gaps {
                if !gaps.contains(derived) {
                    gaps.push(derived.to_string());
                }
            }
            matrix.push(ReadinessRowDocument {
                film: film.persona.clone(),
                scene: scene.id.clone(),
                capability: scene.capability.clone(),
                declared_status: scene.declared.as_str().to_owned(),
                status: scene.effective.as_str().to_owned(),
                blocking_gap: scene.effective_blocking_gap.clone(),
                blocking_gap_description: scene.effective_blocking_gap_description.clone(),
                gaps,
                selectors: selector_refs(scene),
            });
        }
    }
    ReadinessDocument {
        version: 1,
        matrix,
        films,
        totals,
    }
}

fn json_bytes<T: Serialize>(value: &T) -> Vec<u8> {
    serde_json::to_vec_pretty(value).expect("scene plan documents are serialisable")
}

fn render(prepared: &Prepared) -> Generated {
    let timing: Vec<TimingEntry> = prepared
        .films
        .iter()
        .map(|film| TimingEntry {
            persona: film.persona.clone(),
            target_seconds: film.target_seconds,
            scenes_seconds: film.scenes_seconds,
            matches: film.scenes_seconds == u64::from(film.target_seconds),
        })
        .collect();
    let counts: Vec<FilmCounts> = prepared
        .films
        .iter()
        .map(|film| FilmCounts {
            persona: film.persona.clone(),
            counts: film.counts,
            proven_selectors: film.proven_selectors,
            pending_selectors: film.pending_selectors,
        })
        .collect();

    let mut documents: Vec<GeneratedDocument> = Vec::new();

    let scenes_document = ScenesDocument {
        version: 1,
        films: prepared
            .films
            .iter()
            .map(|film| FilmScenesDocument {
                persona: film.persona.clone(),
                role: film.role.clone(),
                title: film.title.clone(),
                target_seconds: film.target_seconds,
                scenes_seconds: film.scenes_seconds,
                scenes: film
                    .scenes
                    .iter()
                    .map(|scene| SceneDocument {
                        id: scene.id.clone(),
                        target_seconds: scene.target_seconds,
                        url: scene.url.clone(),
                        capability: scene.capability.clone(),
                        actions: scene.actions.clone(),
                        selectors: scene.selector_refs.clone(),
                        selector_details: selector_refs(scene),
                        expected_state: scene.expected_state.clone(),
                        status: scene.declared.as_str().to_owned(),
                        session: scene.session.clone(),
                        depends_on: scene.depends_on.clone(),
                        blocking_gap: scene.blocking_gap.clone(),
                        blocking_gap_description: scene.blocking_gap_description.clone(),
                    })
                    .collect(),
            })
            .collect(),
        selectors: prepared
            .selectors
            .values()
            .map(|selector| SelectorDocument {
                id: selector.id.clone(),
                selector: selector.selector.clone(),
                status: selector.status.as_str().to_owned(),
                capability: selector.capability.clone(),
            })
            .collect(),
        gaps: prepared
            .gaps
            .iter()
            .map(|(id, description)| GapDocument {
                id: id.to_string(),
                description: description.to_string(),
            })
            .collect(),
        timing: timing
            .iter()
            .map(|entry| TimingDocument {
                persona: entry.persona.clone(),
                target_seconds: entry.target_seconds,
                scenes_seconds: entry.scenes_seconds,
                matches: entry.matches,
            })
            .collect(),
    };
    documents.push(GeneratedDocument {
        role: "scenes",
        persona: None,
        format: "scenes_json",
        title: "scenes.json".to_owned(),
        content_type: "application/json",
        bytes: json_bytes(&scenes_document),
    });

    for film in &prepared.films {
        let manifest = action_manifest_document(film);
        documents.push(GeneratedDocument {
            role: "action",
            persona: Some(film.persona.clone()),
            format: "action_manifest",
            title: format!("actions/{}.actions.json", film.persona),
            content_type: "application/json",
            bytes: json_bytes(&manifest),
        });
        if let Some(feature) = render_runnable_feature(film) {
            documents.push(GeneratedDocument {
                role: "feature",
                persona: Some(film.persona.clone()),
                format: "runnable_feature",
                title: format!("features/{}.feature", film.persona),
                content_type: "text/plain",
                bytes: feature.into_bytes(),
            });
        }
        if let Some(pending) = render_pending_specification(film) {
            documents.push(GeneratedDocument {
                role: "feature",
                persona: Some(film.persona.clone()),
                format: "pending_specification",
                title: format!("features/{}.pending.feature", film.persona),
                content_type: "text/plain",
                bytes: pending.into_bytes(),
            });
        }
    }

    let readiness = readiness_document(prepared);
    documents.push(GeneratedDocument {
        role: "readiness",
        persona: None,
        format: "readiness_json",
        title: "readiness.json".to_owned(),
        content_type: "application/json",
        bytes: json_bytes(&readiness),
    });

    Generated {
        documents,
        timing,
        counts,
    }
}

// ── the runner's closed step and selector grammar ───────────────────────────────────────────

struct StepIssue {
    code: &'static str,
    detail: String,
}

fn step_issue(code: &'static str, detail: impl Into<String>) -> StepIssue {
    StepIssue {
        code,
        detail: detail.into(),
    }
}

#[derive(Clone, Copy)]
enum SelectorIssue {
    Unsupported,
    Ambiguous,
}

impl SelectorIssue {
    fn code(self) -> &'static str {
        match self {
            Self::Unsupported => code::SELECTOR_NOT_SUPPORTED,
            Self::Ambiguous => code::SELECTOR_AMBIGUOUS,
        }
    }
}

fn validate_selector(selector: &str) -> Result<(), StepIssue> {
    match classify_selector(selector) {
        Ok(()) => Ok(()),
        Err(issue) => {
            let detail = match issue {
                SelectorIssue::Ambiguous => format!(
                    "selector {selector:?} is ambiguous; use one selector form with quoted accessible values (role=<role>[name=\"<text>\"], text=\"<text>\", label=\"<text>\", testid=<id>)"
                ),
                SelectorIssue::Unsupported => format!(
                    "selector {selector:?} is outside the supported subset (#id, .class, tag, [attr=value], role=<role>[name=\"<text>\"], text=\"<text>\", label=\"<text>\", testid=<id>); every step uses one selector form, so a compound selector is refused rather than resolved by the browser"
                ),
            };
            Err(step_issue(issue.code(), detail))
        }
    }
}

fn validate_selector_argument(label: &str, argument: &str) -> Result<(), StepIssue> {
    if argument.is_empty() {
        return Err(step_issue(
            code::STEP_NOT_SUPPORTED,
            format!("the {label} step needs a selector"),
        ));
    }
    validate_selector(argument)
}

fn classify_selector(text: &str) -> Result<(), SelectorIssue> {
    if text.is_empty() || has_unquoted_whitespace(text) {
        return Err(SelectorIssue::Unsupported);
    }
    if let Some(rest) = text.strip_prefix("role=") {
        return classify_role_selector(rest);
    }
    if let Some(rest) = text.strip_prefix("text=") {
        return parse_quoted_selector_value(rest);
    }
    if let Some(rest) = text.strip_prefix("label=") {
        return parse_quoted_selector_value(rest);
    }
    if let Some(rest) = text.strip_prefix("testid=") {
        let value = if rest.starts_with('"') || rest.starts_with('\'') {
            let (value, tail) = parse_quoted_prefix(rest).ok_or(SelectorIssue::Unsupported)?;
            if !tail.trim().is_empty() {
                return Err(SelectorIssue::Unsupported);
            }
            value
        } else {
            rest.to_owned()
        };
        if value.is_empty() {
            return Err(SelectorIssue::Unsupported);
        }
        if value
            .chars()
            .any(|ch| ch.is_whitespace() || matches!(ch, '=' | '[' | ']' | '"' | '\''))
        {
            return Err(SelectorIssue::Unsupported);
        }
        return Ok(());
    }
    if let Some(id) = text.strip_prefix('#') {
        return if simple_name(id) {
            Ok(())
        } else {
            Err(SelectorIssue::Unsupported)
        };
    }
    if let Some(class) = text.strip_prefix('.') {
        return if simple_name(class) {
            Ok(())
        } else {
            Err(SelectorIssue::Unsupported)
        };
    }
    if let Some(inner) = text
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
    {
        let (name, value) = inner.split_once('=').ok_or(SelectorIssue::Unsupported)?;
        let name = name.trim();
        let value = value.trim();
        if !attribute_name(name) {
            return Err(SelectorIssue::Unsupported);
        }
        if attribute_value(value).is_none() {
            return Err(SelectorIssue::Unsupported);
        }
        return Ok(());
    }
    if tag_name(text) {
        Ok(())
    } else {
        Err(SelectorIssue::Unsupported)
    }
}

fn parse_quoted_selector_value(rest: &str) -> Result<(), SelectorIssue> {
    if rest.is_empty() {
        return Err(SelectorIssue::Unsupported);
    }
    if !rest.starts_with('"') && !rest.starts_with('\'') {
        return Err(SelectorIssue::Ambiguous);
    }
    let (value, tail) = parse_quoted_prefix(rest).ok_or(SelectorIssue::Unsupported)?;
    if !tail.trim().is_empty() || value.is_empty() {
        return Err(SelectorIssue::Unsupported);
    }
    Ok(())
}

fn classify_role_selector(rest: &str) -> Result<(), SelectorIssue> {
    if rest.is_empty() {
        return Err(SelectorIssue::Unsupported);
    }
    let (role_part, bracket) = match rest.find('[') {
        Some(open) => (&rest[..open], Some(&rest[open..])),
        None => (rest, None),
    };
    let role_part = role_part.trim();
    if role_part.is_empty()
        || !role_part
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
    {
        return Err(SelectorIssue::Unsupported);
    }
    if let Some(bracket) = bracket {
        let inner = bracket
            .strip_prefix('[')
            .and_then(|inner| inner.strip_suffix(']'))
            .ok_or(SelectorIssue::Unsupported)?;
        let encoded = inner
            .strip_prefix("name=")
            .ok_or(SelectorIssue::Unsupported)?
            .trim_start();
        if encoded.is_empty() {
            return Err(SelectorIssue::Unsupported);
        }
        if !encoded.starts_with('"') && !encoded.starts_with('\'') {
            return Err(SelectorIssue::Ambiguous);
        }
        let (value, tail) = parse_quoted_prefix(encoded).ok_or(SelectorIssue::Unsupported)?;
        if !tail.trim().is_empty() || value.is_empty() {
            return Err(SelectorIssue::Unsupported);
        }
    }
    Ok(())
}

fn parse_quoted_prefix(input: &str) -> Option<(String, &str)> {
    let quote = input.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let body = &input[quote.len_utf8()..];
    let mut value = String::new();
    let mut escaped = false;
    for (index, ch) in body.char_indices() {
        if escaped {
            value.push(ch);
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            continue;
        }
        if ch == quote {
            return Some((value, &body[index + ch.len_utf8()..]));
        }
        value.push(ch);
    }
    None
}

fn has_unquoted_whitespace(text: &str) -> bool {
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for ch in text.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' && quote.is_some() {
            escaped = true;
            continue;
        }
        match quote {
            Some(open) => {
                if ch == open {
                    quote = None;
                }
            }
            None => {
                if ch == '"' || ch == '\'' {
                    quote = Some(ch);
                } else if ch.is_whitespace() {
                    return true;
                }
            }
        }
    }
    false
}

fn simple_name(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
}

fn tag_name(text: &str) -> bool {
    let mut characters = text.chars();
    characters
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic())
        && characters.all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
}

fn attribute_name(text: &str) -> bool {
    let mut characters = text.chars();
    characters
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_' || first == ':')
        && characters.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | ':' | '.'))
}

fn attribute_value(text: &str) -> Option<&str> {
    for quote in ['"', '\''] {
        if let Some(inner) = text
            .strip_prefix(quote)
            .and_then(|rest| rest.strip_suffix(quote))
        {
            return (!inner.is_empty()).then_some(inner);
        }
    }
    if text.is_empty()
        || text
            .chars()
            .any(|ch| ch.is_whitespace() || matches!(ch, '"' | '\'' | ']' | '='))
    {
        return None;
    }
    Some(text)
}

fn quoted_argument<'a>(text: &'a str, lower: &str, prefix: &str, after: &str) -> Option<&'a str> {
    let rest = lower.strip_prefix(prefix)?;
    let rest = rest.strip_prefix('"')?;
    let rest = rest.strip_suffix(after)?;
    rest.strip_suffix('"')?;
    let start = prefix.len() + 1;
    let end = text.len() - after.len() - 1;
    Some(&text[start..end])
}

fn quoted_pair<'a>(
    text: &'a str,
    lower: &str,
    prefix: &str,
    separator: &str,
) -> Option<(&'a str, &'a str)> {
    let rest = lower.strip_prefix(prefix)?;
    rest.strip_prefix('"')?;
    let body = text[prefix.len()..].strip_prefix('"')?;
    let mut search = 0;
    while let Some(found) = body[search..].find('"') {
        let close = search + found;
        let after = &body[close + 1..];
        if after.len() >= separator.len()
            && after.as_bytes()[..separator.len()].eq_ignore_ascii_case(separator.as_bytes())
        {
            let tail = &after[separator.len()..];
            if let Some(tail) = tail
                .strip_prefix('"')
                .and_then(|tail| tail.strip_suffix('"'))
                && !tail.is_empty()
            {
                return Some((&body[..close], tail));
            }
        }
        search = close + 1;
    }
    None
}

fn raw_quoted_argument<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let rest = text[prefix.len()..].trim();
    rest.strip_prefix('"')
        .and_then(|inner| inner.strip_suffix('"'))
}

fn unquote(value: &str) -> &str {
    for quote in ['"', '\''] {
        if let Some(inner) = value
            .strip_prefix(quote)
            .and_then(|rest| rest.strip_suffix(quote))
        {
            return inner;
        }
    }
    value
}

fn scroll_amount(lower: &str) -> Option<i64> {
    let (sign, rest) = if let Some(rest) = lower.strip_prefix("i scroll down ") {
        (1i64, rest)
    } else {
        (-1i64, lower.strip_prefix("i scroll up ")?)
    };
    let rest = rest.trim();
    let rest = rest
        .strip_suffix(" pixels")
        .or_else(|| rest.strip_suffix(" px"))
        .unwrap_or(rest);
    let amount: i64 = rest.trim().parse().ok()?;
    (amount > 0).then_some(sign * amount)
}

fn viewport_size(lower: &str) -> Option<(u32, u32)> {
    let rest = lower
        .strip_prefix("i set the viewport to ")
        .or_else(|| lower.strip_prefix("i set viewport to "))?
        .trim()
        .replace('\u{00d7}', "x");
    let (width, height) = if let Some((width, height)) = rest.split_once('x') {
        (width.trim(), height.trim())
    } else {
        let mut parts = rest.split_whitespace();
        let width = parts.next()?;
        let height = parts.next()?;
        if parts.next().is_some() {
            return None;
        }
        (width, height)
    };
    let width: u32 = width.parse().ok()?;
    let height: u32 = height.parse().ok()?;
    (width >= 2
        && height >= 2
        && width.is_multiple_of(2)
        && height.is_multiple_of(2)
        && width <= 7680
        && height <= 4320)
        .then_some((width, height))
}

fn valid_variable_name(text: &str) -> bool {
    let mut characters = text.chars();
    characters
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && characters.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}

fn validate_wait_for(text: &str, lower: &str) -> Result<(), StepIssue> {
    let (main_lower, _timeout) = match lower.rfind(" within ") {
        Some(index) if lower.ends_with(" ms") => {
            let raw = lower[index + " within ".len()..lower.len() - 3].trim();
            let ms: u64 = raw.parse().map_err(|_| {
                step_issue(
                    code::STEP_NOT_SUPPORTED,
                    "the wait step timeout is 'within <milliseconds> ms' (1-600000)",
                )
            })?;
            if !(1..=600_000).contains(&ms) {
                return Err(step_issue(
                    code::STEP_NOT_SUPPORTED,
                    "the wait step timeout must be an integer in [1, 600000] ms",
                ));
            }
            (&lower[..index], Some(ms))
        }
        _ => (lower, None),
    };
    let main_text = &text[..main_lower.len()];
    if main_lower.strip_prefix("i wait for text ").is_some() {
        let argument = raw_quoted_argument(main_text, "i wait for text ").ok_or_else(|| {
            step_issue(
                code::STEP_NOT_SUPPORTED,
                "the wait step is 'I wait for text \"<text>\"'",
            )
        })?;
        if argument.is_empty() {
            return Err(step_issue(
                code::STEP_NOT_SUPPORTED,
                "the wait step's text is empty",
            ));
        }
        return Ok(());
    }
    let argument = raw_quoted_argument(main_text, "i wait for ").ok_or_else(|| {
        step_issue(
            code::STEP_NOT_SUPPORTED,
            "the wait step is 'I wait for \"<selector>\"' or 'I wait for text \"<text>\"'",
        )
    })?;
    if argument.is_empty() {
        return Err(step_issue(
            code::STEP_NOT_SUPPORTED,
            "the element step needs a selector",
        ));
    }
    validate_selector(argument)
}

fn validate_poll_http(text: &str, lower: &str) -> Result<(), StepIssue> {
    let prefix = "i poll http ";
    if !lower.starts_with(prefix) {
        return Err(step_issue(
            code::STEP_NOT_SUPPORTED,
            "the poll step is 'I poll http \"<url>\" until text \"<text>\"'",
        ));
    }
    let rest = text[prefix.len()..].trim_start();
    let (url, after) = parse_quoted_prefix(rest).ok_or_else(|| {
        step_issue(
            code::STEP_NOT_SUPPORTED,
            "the poll step is 'I poll http \"<url>\" until text \"<text>\"'",
        )
    })?;
    if url.trim().is_empty() {
        return Err(step_issue(
            code::STEP_NOT_SUPPORTED,
            "the poll step needs a URL",
        ));
    }
    let after = after.trim_start();
    let after_lower = after.to_ascii_lowercase();
    let condition_input = if after_lower.starts_with("until text ") {
        &after["until text ".len()..]
    } else if after_lower.starts_with("until jsonpath ") {
        &after["until jsonpath ".len()..]
    } else {
        return Err(step_issue(
            code::STEP_NOT_SUPPORTED,
            "the poll step needs 'until text \"<text>\"' or 'until jsonpath \"<path>\"'",
        ));
    };
    let (condition, tail) = parse_quoted_prefix(condition_input.trim_start()).ok_or_else(|| {
        step_issue(
            code::STEP_NOT_SUPPORTED,
            "the poll step's until condition is a quoted string",
        )
    })?;
    if condition.is_empty() {
        return Err(step_issue(
            code::STEP_NOT_SUPPORTED,
            "the poll step's until condition is empty",
        ));
    }
    let tokens: Vec<&str> = tail.split_whitespace().collect();
    let mut index = 0;
    while index < tokens.len() {
        let word = tokens[index].to_ascii_lowercase();
        if word != "every" && word != "within" {
            return Err(step_issue(
                code::STEP_NOT_SUPPORTED,
                "the poll clauses are 'every <ms> ms' and 'within <ms> ms'",
            ));
        }
        let number = tokens.get(index + 1).copied().ok_or_else(|| {
            step_issue(
                code::STEP_NOT_SUPPORTED,
                "the poll clause needs '<ms> ms' after it",
            )
        })?;
        let unit = tokens
            .get(index + 2)
            .map(|unit| unit.to_ascii_lowercase())
            .unwrap_or_default();
        if unit != "ms" {
            return Err(step_issue(
                code::STEP_NOT_SUPPORTED,
                "the poll clause duration is '<ms> ms'",
            ));
        }
        let value: u64 = number.parse().map_err(|_| {
            step_issue(
                code::STEP_NOT_SUPPORTED,
                "the poll clause duration must be an integer",
            )
        })?;
        if !(1..=600_000).contains(&value) {
            return Err(step_issue(
                code::STEP_NOT_SUPPORTED,
                "the poll clause duration must be an integer in [1, 600000] ms",
            ));
        }
        index += 3;
    }
    Ok(())
}

fn validate_assertion(text: &str, lower: &str) -> Option<Result<(), StepIssue>> {
    for prefix in [
        "i expect to see ",
        "the page contains ",
        "i expect not to see ",
        "i expect the title to be ",
        "the title is ",
    ] {
        if let Some(argument) = quoted_argument(text, lower, prefix, "") {
            return Some(if argument.is_empty() {
                Err(step_issue(
                    code::STEP_NOT_SUPPORTED,
                    "the step's quoted argument is empty",
                ))
            } else {
                Ok(())
            });
        }
    }
    for prefix in ["i expect the page to have a ", "i expect no "] {
        if let Some(argument) = quoted_argument(text, lower, prefix, " element") {
            return Some(if argument.is_empty() {
                Err(step_issue(
                    code::STEP_NOT_SUPPORTED,
                    "the element step needs a selector",
                ))
            } else {
                validate_selector(argument)
            });
        }
    }
    None
}

fn validate_step(text: &str) -> Result<(), StepIssue> {
    let text = text.trim();
    if text.is_empty() {
        return Err(step_issue(
            code::STEP_NOT_SUPPORTED,
            "the action line is empty",
        ));
    }
    let lower = text.to_ascii_lowercase();

    for prefix in ["i open ", "i visit "] {
        if lower.starts_with(prefix) {
            let url = unquote(text[prefix.len()..].trim());
            if url.is_empty() {
                return Err(step_issue(
                    code::STEP_NOT_SUPPORTED,
                    "the navigation step needs a URL",
                ));
            }
            return Ok(());
        }
    }
    if let Some(argument) = quoted_argument(text, &lower, "i click ", "") {
        return validate_selector_argument("click", argument);
    }
    if let Some(argument) = quoted_argument(text, &lower, "i hover ", "") {
        return validate_selector_argument("hover", argument);
    }
    if let Some((typed, selector)) = quoted_pair(text, &lower, "i type ", " into ") {
        if typed.is_empty() {
            return Err(step_issue(
                code::STEP_NOT_SUPPORTED,
                "the type step needs text",
            ));
        }
        return validate_selector(selector);
    }
    if lower.starts_with("i type ") {
        return Err(step_issue(
            code::STEP_NOT_SUPPORTED,
            "the type step is 'I type \"<text>\" into \"<selector>\"'",
        ));
    }
    if lower.starts_with("i scroll ") {
        return if scroll_amount(&lower).is_some() {
            Ok(())
        } else {
            Err(step_issue(
                code::STEP_NOT_SUPPORTED,
                "the scroll step is 'I scroll down <pixels>' or 'I scroll up <pixels>'",
            ))
        };
    }
    if let Some((path, selector)) = quoted_pair(text, &lower, "i upload ", " into ") {
        if path.trim().is_empty() {
            return Err(step_issue(
                code::STEP_NOT_SUPPORTED,
                "the upload step needs a file path",
            ));
        }
        return validate_selector(selector);
    }
    if lower.starts_with("i upload ") {
        return Err(step_issue(
            code::STEP_NOT_SUPPORTED,
            "the upload step is 'I upload \"<path>\" into \"<selector>\"'",
        ));
    }
    if let Some((value, selector)) = quoted_pair(text, &lower, "i select ", " from ")
        .or_else(|| quoted_pair(text, &lower, "i select ", " in "))
    {
        if value.is_empty() {
            return Err(step_issue(
                code::STEP_NOT_SUPPORTED,
                "the select step needs an option value",
            ));
        }
        return validate_selector(selector);
    }
    if lower.starts_with("i select ") {
        return Err(step_issue(
            code::STEP_NOT_SUPPORTED,
            "the select step is 'I select \"<value>\" from \"<selector>\"'",
        ));
    }
    if lower.starts_with("i set the viewport ") || lower.starts_with("i set viewport ") {
        return if viewport_size(&lower).is_some() {
            Ok(())
        } else {
            Err(step_issue(
                code::STEP_NOT_SUPPORTED,
                "the viewport step is 'I set the viewport to <width> x <height>' with even pixels in [2, 7680] x [2, 4320]",
            ))
        };
    }
    if lower.starts_with("i wait for ") {
        return validate_wait_for(text, &lower);
    }
    if lower.starts_with("i poll http ") {
        return validate_poll_http(text, &lower);
    }
    if let Some((pattern, variable)) = quoted_pair(text, &lower, "i extract regex ", " into ") {
        if pattern.is_empty() {
            return Err(step_issue(
                code::STEP_NOT_SUPPORTED,
                "the extract regex step needs a pattern",
            ));
        }
        if !valid_variable_name(variable) {
            return Err(step_issue(
                code::STEP_NOT_SUPPORTED,
                "the extract regex variable must match ^[A-Za-z_][A-Za-z0-9_]*$",
            ));
        }
        return Ok(());
    }
    if lower.starts_with("i extract regex ") {
        return Err(step_issue(
            code::STEP_NOT_SUPPORTED,
            "the extract step is 'I extract regex \"<pattern>\" into \"<variable>\"'",
        ));
    }
    if let Some(argument) = quoted_argument(text, &lower, "i capture document ", "") {
        if argument.is_empty() {
            return Err(step_issue(
                code::STEP_NOT_SUPPORTED,
                "the capture document step needs a name",
            ));
        }
        return Ok(());
    }
    if lower.starts_with("i capture document ") {
        return Err(step_issue(
            code::STEP_NOT_SUPPORTED,
            "the capture step is 'I capture document \"<name>\"'",
        ));
    }
    if let Some(argument) = quoted_argument(text, &lower, "i mark ", "") {
        if argument.is_empty() {
            return Err(step_issue(
                code::STEP_NOT_SUPPORTED,
                "the mark step needs a key",
            ));
        }
        return Ok(());
    }
    if lower.starts_with("i mark ") {
        return Err(step_issue(
            code::STEP_NOT_SUPPORTED,
            "the mark step is 'I mark \"<key>\"'",
        ));
    }
    if let Some(result) = validate_assertion(text, &lower) {
        return result;
    }
    Err(step_issue(
        code::STEP_NOT_SUPPORTED,
        format!(
            "the step '{text}' is not supported; the vocabulary is navigation, click, type, scroll, hover, upload, select, set viewport, wait for, poll http, extract regex, capture document, mark and the documented assertions"
        ),
    ))
}
