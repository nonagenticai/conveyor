#![forbid(unsafe_code)]
//! The kanban coach's records (SPEC_V2 §6.2; T4, issue #75).
//!
//! One [`CoachInterruption`] per admitted interruption, and at most one [`CoachRemedy`] per
//! interruption. The coach CARD is an ordinary `card` row of the catalogue type `coach`; this
//! module never creates it (the action layer does, through `cards.create`, so the board's own
//! rules apply) — it records what the interruption is and what came of it.
//!
//! # The one-open-per-signature rule
//!
//! [`uq_coach_interruption_open`] is a partial unique index on `(tenant, card, signature)`
//! over rows with `closed_at IS NULL`. [`close_expired_tx`] is what makes a post-window repeat
//! legitimate: the action closes windows that have passed **before** it looks for an open row,
//! so the index's predicate stays immutable (no `now()` in an index expression).
//!
//! # Append-only
//!
//! `coach_remedy` is written once and never edited; the runtime role holds no UPDATE/DELETE on
//! it (`scripts/grants-runtime.sql`). `coach_interruption` is mutable by design: the triage, the
//! escalation and the kata candidate arrive after the row exists.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::PgConnection;
use uuid::Uuid;

/// The catalogue card type a coach card carries (decision Q1, issue #75).
pub const COACH_CARD_TYPE: &str = "coach";

/// The closed triage set (§6.2). The migration's CHECK is the backstop; this is the vocabulary
/// the actions validate against so a caller gets a `422`, not a database error.
pub const TRIAGE_CLASSES: [&str; 5] = [
    "transient",
    "conveyor_defect",
    "job_defect",
    "project_decision",
    "external",
];

/// The closed remedy set (§6.2). `retry` is the SPEC_V2 spelling of the SOP's "rerun".
pub const REMEDY_CLASSES: [&str; 6] = ["retry", "move", "repull", "block", "ask", "note"];

/// The interruption states a queue filter may name (the migration's CHECK, verbatim).
pub const INTERRUPTION_STATES: [&str; 4] = ["open", "remedied", "escalated", "closed"];

/// One cell of the coach's class→remedy matrix (T4-AM-01; SPEC_V2 §6.2).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RemedyCell {
    /// The class's derived remedy: what the coach does when the caller names none.
    Default,
    /// A lawful bounded remedy the caller may name for this class.
    Allowed,
    /// A remedy that contradicts the class; the action refuses it, naming the cell.
    Refused,
}

/// T4-AM-01's 5×6 class→remedy matrix, cell by cell.
///
/// Rows follow [`TRIAGE_CLASSES`]; columns follow [`REMEDY_CLASSES`]. Every cell is classified
/// — none is left unclassified — and the matrix is the single source of the class-derived
/// default the action uses. The reading recorded here follows SPEC_V2 §6.2:
///
/// * the class-specific instrument (`retry` for a transient fault, `repull` for a job defect,
///   `block` for a conveyor defect) is that class's `Default` and is `Refused` for every other
///   class — the coach never applies one fault's instrument to a different class;
/// * `move` is a bounded card placement, not an action on the fault, so it is `Allowed` for
///   every class;
/// * `ask` (a human decides) and `note` (record only) never act, so they are `Allowed` for
///   every class, and `ask`/`note` are the `Default` of `project_decision`/`external`.
pub const REMEDY_MATRIX: [[RemedyCell; 6]; 5] = [
    // transient:          retry,          move,           repull,           block,          ask,           note
    [
        RemedyCell::Default,
        RemedyCell::Allowed,
        RemedyCell::Refused,
        RemedyCell::Refused,
        RemedyCell::Allowed,
        RemedyCell::Allowed,
    ],
    // conveyor_defect:
    [
        RemedyCell::Refused,
        RemedyCell::Allowed,
        RemedyCell::Refused,
        RemedyCell::Default,
        RemedyCell::Allowed,
        RemedyCell::Allowed,
    ],
    // job_defect:
    [
        RemedyCell::Refused,
        RemedyCell::Allowed,
        RemedyCell::Default,
        RemedyCell::Refused,
        RemedyCell::Allowed,
        RemedyCell::Allowed,
    ],
    // project_decision:
    [
        RemedyCell::Refused,
        RemedyCell::Allowed,
        RemedyCell::Refused,
        RemedyCell::Refused,
        RemedyCell::Default,
        RemedyCell::Allowed,
    ],
    // external:
    [
        RemedyCell::Refused,
        RemedyCell::Allowed,
        RemedyCell::Refused,
        RemedyCell::Refused,
        RemedyCell::Allowed,
        RemedyCell::Default,
    ],
];

/// The matrix cell for one (triage class, remedy) pair, or `None` for a foreign term.
pub fn remedy_matrix_cell(triage_class: &str, remedy_class: &str) -> Option<RemedyCell> {
    let row = TRIAGE_CLASSES
        .iter()
        .position(|class| *class == triage_class)?;
    let column = REMEDY_CLASSES
        .iter()
        .position(|remedy| *remedy == remedy_class)?;
    Some(REMEDY_MATRIX[row][column])
}

/// The class-derived default: the one `Default` cell in the class's matrix row.
pub fn matrix_default(triage_class: &str) -> Option<&'static str> {
    let row = TRIAGE_CLASSES
        .iter()
        .position(|class| *class == triage_class)?;
    REMEDY_CLASSES
        .iter()
        .enumerate()
        .find(|(column, _)| REMEDY_MATRIX[row][*column] == RemedyCell::Default)
        .map(|(_, remedy)| *remedy)
}

/// Why a remedy request did not resolve to a lawful remedy (T4-AM-01; SPEC_V2 §6.2).
#[derive(Clone, Debug, PartialEq)]
pub enum RemedyResolution {
    /// The named remedy is a refused cell of the matrix; the action refuses it, naming the cell.
    Refused {
        /// The triage class whose row refuses the remedy.
        triage_class: String,
        /// The remedy the caller named.
        remedy_class: String,
    },
    /// The triage is below the confidence floor and the named remedy is not the human ask.
    BelowFloor {
        /// The configured floor, so the refusal can name it.
        floor: f64,
    },
}

/// Resolve the one remedy a triage carries, applying the matrix and the confidence floor —
/// the only two gates after the closed-set validation (T4-AM-01; SPEC_V2 §6.2).
///
/// `Ok(remedy)` is the remedy class to apply: the matrix default when the caller names none,
/// the named `Default` or `Allowed` cell when it names one, or the human `ask` below the floor.
pub fn resolve_remedy(
    triage_class: &str,
    named: Option<&str>,
    confidence: f64,
    floor: f64,
) -> Result<&'static str, RemedyResolution> {
    // Below the floor the coach asks a human, never acts; a named action is refused with the
    // floor named (the T4 gate: confidence is a gate, not a hint).
    if confidence < floor {
        return match named {
            None | Some("ask") => Ok("ask"),
            Some(_) => Err(RemedyResolution::BelowFloor { floor }),
        };
    }
    let refused = |remedy: &str| RemedyResolution::Refused {
        triage_class: triage_class.to_owned(),
        remedy_class: remedy.to_owned(),
    };
    match named {
        None => matrix_default(triage_class).ok_or_else(|| refused("")),
        Some(remedy) => match remedy_matrix_cell(triage_class, remedy) {
            Some(RemedyCell::Refused) | None => Err(refused(remedy)),
            Some(RemedyCell::Default | RemedyCell::Allowed) => REMEDY_CLASSES
                .iter()
                .copied()
                .find(|known| *known == remedy)
                .ok_or_else(|| refused(remedy)),
        },
    }
}

/// One interruption, as stored.
#[derive(Clone, Debug, Serialize)]
pub struct CoachInterruption {
    /// The row id.
    pub id: Uuid,
    /// The coach card carrying this interruption.
    pub coach_card_id: Uuid,
    /// The card the interruption is about.
    pub interrupted_card_id: Uuid,
    /// The failed run, present exactly when `trigger_kind` is `failed_run`.
    pub failed_run_id: Option<Uuid>,
    /// Which §6.2 input opened it: `failed_run`, `wip_breach`, `stale_lease`, `gate_timeout`
    /// or `board_event`.
    pub trigger_kind: String,
    /// The repeat key: `card|error class|process|step`.
    pub signature: String,
    /// The rendered parts of the signature.
    pub signature_parts: serde_json::Value,
    /// The closed-set triage, once the coach has triaged.
    pub triage_class: Option<String>,
    /// The triage's confidence, 0..=1.
    pub confidence: Option<Decimal>,
    /// The model's diagnosis narrative (never the remedy).
    pub narrative: Option<String>,
    /// `open`, `remedied`, `escalated` or `closed`.
    pub state: String,
    /// When this interruption stops deduping a repeat.
    pub window_ends_at: DateTime<Utc>,
    /// When a repeat signature escalated it.
    pub escalated_at: Option<DateTime<Utc>>,
    /// The escalation or `ask` approval opened for it.
    pub approval_id: Option<Uuid>,
    /// The kata run a systemic class opened.
    pub kata_candidate_id: Option<Uuid>,
    /// When it left the open index.
    pub closed_at: Option<DateTime<Utc>>,
    /// Insert time.
    pub created_at: DateTime<Utc>,
}

impl CoachInterruption {
    /// Who recorded the triage, when a person or an agent did (#4593).
    pub fn triaged_by(&self) -> Option<Uuid> {
        self.signature_parts
            .get("triaged_by")
            .and_then(serde_json::Value::as_str)
            .and_then(|raw| Uuid::parse_str(raw).ok())
    }
}

/// One remedy, as stored.
#[derive(Clone, Debug, Serialize)]
pub struct CoachRemedy {
    /// The row id.
    pub id: Uuid,
    /// The interruption it belongs to.
    pub interruption_id: Uuid,
    /// The closed-set remedy.
    pub remedy_class: String,
    /// The remedy's own detail document.
    pub detail: serde_json::Value,
    /// Insert time.
    pub created_at: DateTime<Utc>,
}

/// What a new interruption needs.
#[derive(Clone, Debug)]
pub struct NewInterruption {
    /// The coach card carrying it.
    pub coach_card_id: Uuid,
    /// The card whose run failed, or the card a flow input is about.
    pub interrupted_card_id: Uuid,
    /// The failed run, when the input is a failed run (§6.2).
    pub failed_run_id: Option<Uuid>,
    /// Which §6.2 input opened the interruption.
    pub trigger_kind: String,
    /// The rendered signature.
    pub signature: String,
    /// The signature's parts.
    pub signature_parts: serde_json::Value,
    /// When a repeat stops deduping.
    pub window_ends_at: DateTime<Utc>,
}

/// Why a coach read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum CoachStoreError {
    /// A stored value is outside the vocabulary the CHECK constraints allow.
    #[error("{what} is {value:?}, which is not a {what} this build knows")]
    Vocabulary {
        /// The column's meaning.
        what: &'static str,
        /// The stored value.
        value: String,
    },
    /// The row the caller named does not exist in this tenant.
    #[error("no coach_interruption {0} in this tenant")]
    NotFound(Uuid),
    /// The interruption already carries the field the caller is setting.
    #[error("the interruption already carries a {what}")]
    AlreadySet {
        /// Which field.
        what: &'static str,
    },
    /// A concurrent writer already holds the one open interruption for this signature.
    /// `uq_coach_interruption_open` is the enforcement; this is its typed outcome.
    #[error("the open interruption for signature {signature:?} already exists")]
    Duplicate {
        /// The repeat key both writers raced on.
        signature: String,
    },
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// A remedy the consumer cannot apply (a `move` with no lane on the card's board).
    #[error("the remedy cannot be applied: {0}")]
    RemedyInvalid(String),
}

const COLUMNS: &str = "id, coach_card_id, interrupted_card_id, failed_run_id, trigger_kind, \
                       signature, signature_parts, triage_class, confidence, narrative, state, \
                       window_ends_at, escalated_at, approval_id, kata_candidate_id, closed_at, \
                       created_at";

#[derive(Debug, sqlx::FromRow)]
struct InterruptionRow {
    id: Uuid,
    coach_card_id: Uuid,
    interrupted_card_id: Uuid,
    failed_run_id: Option<Uuid>,
    trigger_kind: String,
    signature: String,
    signature_parts: serde_json::Value,
    triage_class: Option<String>,
    confidence: Option<Decimal>,
    narrative: Option<String>,
    state: String,
    window_ends_at: DateTime<Utc>,
    escalated_at: Option<DateTime<Utc>>,
    approval_id: Option<Uuid>,
    kata_candidate_id: Option<Uuid>,
    closed_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
}

impl TryFrom<InterruptionRow> for CoachInterruption {
    type Error = CoachStoreError;
    fn try_from(row: InterruptionRow) -> Result<Self, Self::Error> {
        // The CHECK constraints make an unknown state unreachable; the conversion keeps a
        // corrupted row a typed error rather than a silently accepted one.
        if !matches!(
            row.state.as_str(),
            "open" | "remedied" | "escalated" | "closed"
        ) {
            return Err(CoachStoreError::Vocabulary {
                what: "coach_interruption.state",
                value: row.state,
            });
        }
        Ok(Self {
            id: row.id,
            coach_card_id: row.coach_card_id,
            interrupted_card_id: row.interrupted_card_id,
            failed_run_id: row.failed_run_id,
            trigger_kind: row.trigger_kind,
            signature: row.signature,
            signature_parts: row.signature_parts,
            triage_class: row.triage_class,
            confidence: row.confidence,
            narrative: row.narrative,
            state: row.state,
            window_ends_at: row.window_ends_at,
            escalated_at: row.escalated_at,
            approval_id: row.approval_id,
            kata_candidate_id: row.kata_candidate_id,
            closed_at: row.closed_at,
            created_at: row.created_at,
        })
    }
}

/// Insert one interruption.
pub async fn insert_interruption_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewInterruption,
) -> Result<CoachInterruption, CoachStoreError> {
    let sql = format!(
        "INSERT INTO coach_interruption
             (tenant_id, coach_card_id, interrupted_card_id, failed_run_id, trigger_kind,
              signature, signature_parts, window_ends_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING {COLUMNS}"
    );
    let row: InterruptionRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.coach_card_id)
        .bind(new.interrupted_card_id)
        .bind(new.failed_run_id)
        .bind(&new.trigger_kind)
        .bind(&new.signature)
        .bind(&new.signature_parts)
        .bind(new.window_ends_at)
        .fetch_one(&mut *conn)
        .await
        .map_err(|error| match error {
            // `uq_coach_interruption_open`: a concurrent writer already holds the one open
            // interruption for this signature. The race's loser gets the typed duplicate, not
            // a database error (T4 P1.3, #2091).
            sqlx::Error::Database(database)
                if database.code().as_deref() == Some("23505")
                    && database.constraint() == Some("uq_coach_interruption_open") =>
            {
                CoachStoreError::Duplicate {
                    signature: new.signature.clone(),
                }
            }
            error => CoachStoreError::Database(error),
        })?;
    CoachInterruption::try_from(row)
}

/// The one OPEN interruption for a card and signature, if any.
pub async fn open_interruption_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    signature: &str,
) -> Result<Option<CoachInterruption>, CoachStoreError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM coach_interruption
          WHERE tenant_id = $1 AND interrupted_card_id = $2 AND signature = $3
            AND closed_at IS NULL"
    );
    let row: Option<InterruptionRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(card_id)
        .bind(signature)
        .fetch_optional(&mut *conn)
        .await?;
    row.map(CoachInterruption::try_from).transpose()
}

/// Close every open interruption for a card and signature whose window has passed.
///
/// Returns how many rows closed. The action calls this before it looks for an open row, so a
/// repeat after the window is a new interruption instead of a second card.
pub async fn close_expired_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    signature: &str,
    now: DateTime<Utc>,
) -> Result<u64, CoachStoreError> {
    let closed = sqlx::query(
        "UPDATE coach_interruption
            SET state = 'closed', closed_at = now(), updated_at = now()
          WHERE tenant_id = $1 AND interrupted_card_id = $2 AND signature = $3
            AND closed_at IS NULL AND window_ends_at <= $4",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .bind(signature)
    .bind(now)
    .execute(&mut *conn)
    .await?
    .rows_affected();
    Ok(closed)
}

/// Read one interruption.
pub async fn get_interruption_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<CoachInterruption>, CoachStoreError> {
    let sql = format!("SELECT {COLUMNS} FROM coach_interruption WHERE tenant_id = $1 AND id = $2");
    let row: Option<InterruptionRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    row.map(CoachInterruption::try_from).transpose()
}

/// One page of the coach queue, newest first, optionally filtered by state.
pub async fn queue_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    state: Option<&str>,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<CoachInterruption>, CoachStoreError> {
    let sql = format!(
        "SELECT {COLUMNS}
           FROM coach_interruption
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR state = $2)
            AND ($3::timestamptz IS NULL OR (created_at, id) < ($3, $4))
          ORDER BY created_at DESC, id DESC
          LIMIT $5"
    );
    let rows: Vec<InterruptionRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(state)
        .bind(cursor.map(|c| c.0))
        .bind(cursor.map(|c| c.1))
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?;
    rows.into_iter().map(CoachInterruption::try_from).collect()
}

/// Record the triage. Refuses a second triage on the same interruption.
pub async fn record_triage_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    triage_class: &str,
    confidence: Decimal,
    narrative: &str,
) -> Result<CoachInterruption, CoachStoreError> {
    let sql = format!(
        "UPDATE coach_interruption
            SET triage_class = $3, confidence = $4, narrative = $5, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND triage_class IS NULL
          RETURNING {COLUMNS}"
    );
    let row: Option<InterruptionRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(triage_class)
        .bind(confidence)
        .bind(narrative)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => CoachInterruption::try_from(row),
        None => {
            // Either the row is absent or it is already triaged; the caller's `get` tells
            // them which, and the message must not guess.
            if get_interruption_tx(&mut *conn, tenant, id).await?.is_some() {
                Err(CoachStoreError::AlreadySet { what: "triage" })
            } else {
                Err(CoachStoreError::NotFound(id))
            }
        }
    }
}

/// The interruption's one remedy, if it has one.
pub async fn get_remedy_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    interruption_id: Uuid,
) -> Result<Option<CoachRemedy>, CoachStoreError> {
    let row: Option<(Uuid, Uuid, String, serde_json::Value, DateTime<Utc>)> = sqlx::query_as(
        "SELECT id, interruption_id, remedy_class, detail, created_at
           FROM coach_remedy WHERE tenant_id = $1 AND interruption_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(interruption_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(
        |(id, interruption_id, remedy_class, detail, created_at)| CoachRemedy {
            id,
            interruption_id,
            remedy_class,
            detail,
            created_at,
        },
    ))
}

/// The remedies for one page of interruptions, keyed by the interruption they belong to.
pub async fn list_remedies_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    interruption_ids: &[Uuid],
) -> Result<Vec<CoachRemedy>, CoachStoreError> {
    let rows: Vec<(Uuid, Uuid, String, serde_json::Value, DateTime<Utc>)> = sqlx::query_as(
        "SELECT id, interruption_id, remedy_class, detail, created_at
           FROM coach_remedy
          WHERE tenant_id = $1 AND interruption_id = ANY($2)
          ORDER BY created_at",
    )
    .bind(tenant.as_uuid())
    .bind(interruption_ids)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(
            |(id, interruption_id, remedy_class, detail, created_at)| CoachRemedy {
                id,
                interruption_id,
                remedy_class,
                detail,
                created_at,
            },
        )
        .collect())
}

/// Insert the one remedy. `None` means one already exists (`uq_coach_remedy_one_per`).
pub async fn insert_remedy_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    interruption_id: Uuid,
    remedy_class: &str,
    detail: &serde_json::Value,
) -> Result<Option<CoachRemedy>, CoachStoreError> {
    let row: Option<(Uuid, Uuid, String, serde_json::Value, DateTime<Utc>)> = sqlx::query_as(
        "INSERT INTO coach_remedy (tenant_id, interruption_id, remedy_class, detail)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (tenant_id, interruption_id) DO NOTHING
         RETURNING id, interruption_id, remedy_class, detail, created_at",
    )
    .bind(tenant.as_uuid())
    .bind(interruption_id)
    .bind(remedy_class)
    .bind(detail)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(
        |(id, interruption_id, remedy_class, detail, created_at)| CoachRemedy {
            id,
            interruption_id,
            remedy_class,
            detail,
            created_at,
        },
    ))
}

/// Mark the interruption remedied (the remedy row already exists).
pub async fn mark_remedied_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<(), CoachStoreError> {
    sqlx::query(
        "UPDATE coach_interruption
            SET state = 'remedied', updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND state = 'open'",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// What applying a recorded remedy did to the interrupted card.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RemedyEffect {
    /// The card is blocked; the next dispatch must refuse it.
    Blocked,
    /// The card was moved to the named lane.
    Moved {
        /// The lane the remedy named.
        list_id: Uuid,
    },
    /// The card may run again.
    Retry,
    /// The card is re-pullable; its inputs resolve fresh on the next dispatch.
    Repulled,
    /// The remedy is `ask` and its human gate is still pending.
    AskPending,
    /// A person answered an ask with no, and nothing has lifted that since.
    AskRefused,
    /// The remedy is `note`; it carries information, not an action.
    Noted,
}

impl RemedyEffect {
    /// The stored/wire spelling.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Blocked => "blocked",
            Self::Moved { .. } => "moved",
            Self::Retry => "retry",
            Self::Repulled => "repulled",
            Self::AskPending => "ask_pending",
            Self::AskRefused => "ask_refused",
            Self::Noted => "noted",
        }
    }
}

/// A remedy the consumer applied, with the effect it had.
#[derive(Clone, Debug)]
pub struct AppliedRemedy {
    /// The interruption the remedy belongs to.
    pub interruption_id: Uuid,
    /// The remedy row.
    pub remedy_id: Uuid,
    /// The closed-set class.
    pub remedy_class: String,
    /// What it did.
    pub effect: RemedyEffect,
}

/// Apply one recorded remedy's bounded effect to the interrupted card (v1-p6-1).
///
/// `coach.remedy` calls this in the same transaction that records the remedy, so the effect
/// commits with the remedy and a later dispatch refusal cannot roll it back. Exactly one
/// remedy per interruption is written, and the card records the applied remedy id, so a replay
/// applies nothing twice. The bounded effects are the SPEC's: `block` sets
/// `meta.coach_blocked`, `move` places the card in the named lane on its own board,
/// `retry`/`repull` clear a block, and `note` records itself without changing the card. `ask`
/// is the human gate; the dispatch enforces it (`dispatch_refusal_tx`).
pub async fn apply_remedy_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    remedy_id: Uuid,
) -> Result<Option<AppliedRemedy>, CoachStoreError> {
    let row: Option<(Uuid, Uuid, Uuid, String, serde_json::Value)> = sqlx::query_as(
        "SELECT i.id, i.interrupted_card_id, r.id, r.remedy_class, r.detail
           FROM coach_remedy r
           JOIN coach_interruption i
             ON i.tenant_id = r.tenant_id AND i.id = r.interruption_id
          WHERE r.tenant_id = $1 AND r.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(remedy_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((interruption_id, card_id, remedy_id, remedy_class, detail)) = row else {
        return Ok(None);
    };
    // `ask` is a human gate, not a card effect; the dispatch enforces the pending gate.
    if remedy_class == "ask" {
        return Ok(None);
    }
    let applied: Option<String> = sqlx::query_scalar(
        "SELECT meta->>'coach_remedy_applied_id' FROM card
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .fetch_optional(&mut *conn)
    .await?
    .flatten();
    if applied.as_deref() == Some(remedy_id.to_string().as_str()) {
        return Ok(None);
    }

    let record = |effect: &str| {
        serde_json::json!({
            "coach_remedy_applied_id": remedy_id.to_string(),
            "coach_remedy_effect": effect,
        })
    };
    let effect = match remedy_class.as_str() {
        "block" => {
            sqlx::query(
                "UPDATE card
                    SET meta = meta || $3::jsonb || jsonb_build_object('coach_blocked', true),
                        version = version + 1, updated_at = now()
                  WHERE tenant_id = $1 AND id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(card_id)
            .bind(record("blocked"))
            .execute(&mut *conn)
            .await?;
            RemedyEffect::Blocked
        }
        "move" => {
            let list_id = detail
                .get("list_id")
                .and_then(serde_json::Value::as_str)
                .and_then(|value| Uuid::parse_str(value).ok())
                .ok_or_else(|| {
                    CoachStoreError::RemedyInvalid(
                        "a move remedy must name the destination lane in detail.list_id".to_owned(),
                    )
                })?;
            // The lane must be on the card's own board, and it must be a lane a move may
            // enter: `done` and `archive` are gate outcomes, not remedy destinations. A card
            // reaches `done` only through its `card_done` gate, so placing it there with a raw
            // UPDATE would bypass the gate the coach exists to protect.
            let lane_kind: Option<String> = sqlx::query_scalar(
                "SELECT l.kind FROM list l
                   JOIN card c ON c.tenant_id = l.tenant_id AND c.board_id = l.board_id
                  WHERE l.tenant_id = $1 AND l.id = $2 AND c.id = $3",
            )
            .bind(tenant.as_uuid())
            .bind(list_id)
            .bind(card_id)
            .fetch_optional(&mut *conn)
            .await?;
            let Some(lane_kind) = lane_kind else {
                return Err(CoachStoreError::RemedyInvalid(
                    "a move remedy must name a lane on the card's own board".to_owned(),
                ));
            };
            if lane_kind == "done" || lane_kind == "archive" {
                return Err(CoachStoreError::RemedyInvalid(
                    "a move remedy cannot target a done or archive lane; use the card_done gate"
                        .to_owned(),
                ));
            }
            sqlx::query(
                "UPDATE card
                    SET list_id = $3, meta = meta || $4::jsonb,
                        version = version + 1, updated_at = now()
                  WHERE tenant_id = $1 AND id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(card_id)
            .bind(list_id)
            .bind(record("moved"))
            .execute(&mut *conn)
            .await?;
            RemedyEffect::Moved { list_id }
        }
        "retry" | "repull" => {
            sqlx::query(
                "UPDATE card
                    SET meta = (meta - 'coach_blocked') || $3::jsonb,
                        version = version + 1, updated_at = now()
                  WHERE tenant_id = $1 AND id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(card_id)
            .bind(record(if remedy_class == "retry" {
                "retry"
            } else {
                "repulled"
            }))
            .execute(&mut *conn)
            .await?;
            if remedy_class == "retry" {
                RemedyEffect::Retry
            } else {
                RemedyEffect::Repulled
            }
        }
        _ => {
            sqlx::query(
                "UPDATE card
                    SET meta = meta || $3::jsonb, version = version + 1, updated_at = now()
                  WHERE tenant_id = $1 AND id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(card_id)
            .bind(record("noted"))
            .execute(&mut *conn)
            .await?;
            RemedyEffect::Noted
        }
    };
    Ok(Some(AppliedRemedy {
        interruption_id,
        remedy_id,
        remedy_class,
        effect,
    }))
}

/// What the next dispatch must refuse for this card (v1-p6-1).
///
/// The effect itself was applied when the remedy was recorded (`apply_remedy_tx`); this read
/// enforces it. An `ask` that is still pending refuses, also when a repeated signature has since
/// pointed the interruption at its escalation (#4593); a blocked card refuses until a person lifts
/// it ([`lift_block_tx`]) and a no until [`release_refused_asks_tx`] does; everything else
/// dispatches. The open question comes first, because its answer decides about the others. No write here, so a
/// refusal never rolls a remedy back.
pub async fn dispatch_refusal_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<Option<RemedyEffect>, CoachStoreError> {
    let pending_ask: bool = sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM coach_interruption i
              JOIN coach_remedy r
                ON r.tenant_id = i.tenant_id AND r.interruption_id = i.id
              JOIN approval a
                ON a.tenant_id = i.tenant_id AND a.id = i.approval_id
             WHERE i.tenant_id = $1 AND i.interrupted_card_id = $2
               AND r.remedy_class = 'ask' AND a.status = 'pending'
        ) OR EXISTS (
            SELECT 1 FROM approval
             WHERE tenant_id = $1 AND card_id = $2 AND status = 'pending' AND gate IN ($3, $4)
        )",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .bind(ASK_GATE)
    .bind(ASK_OWNER_GATE)
    .fetch_one(&mut *conn)
    .await?;
    if pending_ask {
        return Ok(Some(RemedyEffect::AskPending));
    }
    if is_blocked_tx(&mut *conn, tenant, card_id).await? {
        return Ok(Some(RemedyEffect::Blocked));
    }
    let refused = standing_no_tx(conn, tenant, card_id).await?;
    Ok(refused.then_some(RemedyEffect::AskRefused))
}

/// Whether this card carries the coach's block mark (`meta.coach_blocked`).
///
/// The `block` remedy of today moves the card to the waiting lane and sets no mark; cards of an
/// earlier version carry it.
pub async fn is_blocked_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<bool, CoachStoreError> {
    let blocked: Option<bool> = sqlx::query_scalar(
        "SELECT coalesce(meta->>'coach_blocked' = 'true', false) FROM card
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(blocked.unwrap_or(false))
}

/// Lift the coach's block mark from a card, and record on the card what lifted it.
///
/// The card's version stays: the caller may be in the middle of a write that already answered with
/// it, and the mark is the coach's own note, not the card's content.
pub async fn lift_block_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    by: &serde_json::Value,
) -> Result<(), CoachStoreError> {
    sqlx::query(
        "UPDATE card
            SET meta = (meta - 'coach_blocked') || jsonb_build_object(
                    'coach_unblocked', $3::jsonb || jsonb_build_object('at', now())),
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND meta->>'coach_blocked' = 'true'",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .bind(by)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Whether an ask about this card was answered no and nothing has lifted that since.
pub async fn standing_no_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<bool, CoachStoreError> {
    let refused = sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM approval
             WHERE tenant_id = $1 AND card_id = $2 AND status = 'rejected'
               AND gate IN ($3, $4) AND NOT (meta ? 'released'))",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .bind(ASK_GATE)
    .bind(ASK_OWNER_GATE)
    .fetch_one(&mut *conn)
    .await?;
    Ok(refused)
}

/// Lift every no on a card, or only those asked before `before`, and record what lifted them.
pub async fn release_refused_asks_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    before: Option<DateTime<Utc>>,
    by: &serde_json::Value,
) -> Result<(), CoachStoreError> {
    sqlx::query(
        "UPDATE approval
            SET meta = meta || jsonb_build_object(
                    'released', $5::jsonb || jsonb_build_object('at', now())),
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND card_id = $2 AND status = 'rejected'
            AND gate IN ($3, $4) AND NOT (meta ? 'released')
            AND ($6::timestamptz IS NULL OR created_at < $6)",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .bind(ASK_GATE)
    .bind(ASK_OWNER_GATE)
    .bind(by)
    .bind(before)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// The question open on a card, the owner's first: its approval and what it asks.
pub async fn open_question_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<Option<(Uuid, String)>, CoachStoreError> {
    let question = sqlx::query_as(
        "SELECT id, coalesce(meta->>'description', '') FROM approval
          WHERE tenant_id = $1 AND card_id = $2 AND status = 'pending' AND gate IN ($3, $4)
          ORDER BY (gate = $4) DESC, created_at, id
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .bind(ASK_GATE)
    .bind(ASK_OWNER_GATE)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(question)
}

/// The answered ask whose pull has not taken the card out of intake yet.
pub async fn queued_ask_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<Option<Uuid>, CoachStoreError> {
    let queued = sqlx::query_scalar(
        "SELECT id FROM approval
          WHERE tenant_id = $1 AND card_id = $2 AND status = 'approved'
            AND gate IN ($3, $4) AND meta->'outcome'->>'state' = 'queued'
          ORDER BY created_at DESC, id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .bind(ASK_GATE)
    .bind(ASK_OWNER_GATE)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(queued)
}

/// Record on every queued ask of a card what its pull came to.
pub async fn settle_queued_asks_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    outcome: &serde_json::Value,
) -> Result<(), CoachStoreError> {
    sqlx::query(
        "UPDATE approval
            SET meta = meta || jsonb_build_object('outcome', $5::jsonb),
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND card_id = $2 AND status = 'approved'
            AND gate IN ($3, $4) AND meta->'outcome'->>'state' = 'queued'",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .bind(ASK_GATE)
    .bind(ASK_OWNER_GATE)
    .bind(outcome)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Lock the cards whose ask is due to expire, before the sweep locks the asks themselves.
///
/// Whoever opens, joins or answers an ask locks the card first and the approval second; the sweep
/// follows the same order.
pub async fn lock_cards_of_due_asks_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "SELECT 1 FROM card
          WHERE tenant_id = $1 AND id IN (
                SELECT card_id FROM approval
                 WHERE tenant_id = $1 AND status = 'pending' AND gate = $2
                   AND expires_at <= now())
          ORDER BY id
            FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(ASK_GATE)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Record on an answered ask what its answer did.
pub async fn record_answer_outcome_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
    outcome: &serde_json::Value,
) -> Result<(), CoachStoreError> {
    sqlx::query(
        "UPDATE approval
            SET meta = meta || jsonb_build_object('outcome', $3::jsonb),
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .bind(outcome)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// The card's newest root run and its state: a run that has succeeded since is a change too.
pub async fn latest_root_run_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<Option<(Uuid, String)>, CoachStoreError> {
    let run = sqlx::query_as(
        "SELECT id, status FROM run
          WHERE tenant_id = $1 AND card_id = $2 AND parent_run_id IS NULL
          ORDER BY created_at DESC, id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(run)
}

/// Whether a run is a card's own delivery: a root run that neither a process nor a workflow
/// drives.
pub async fn is_delivery_run_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<bool, CoachStoreError> {
    let delivery = sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM run
             WHERE tenant_id = $1 AND id = $2 AND card_id IS NOT NULL
               AND parent_run_id IS NULL AND process_id IS NULL AND workflow_id IS NULL)",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_one(&mut *conn)
    .await?;
    Ok(delivery)
}

/// Mark the interruption escalated, naming the approval that carries the decision.
pub async fn mark_escalated_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    approval_id: Option<Uuid>,
) -> Result<CoachInterruption, CoachStoreError> {
    let sql = format!(
        "UPDATE coach_interruption
            SET state = 'escalated', escalated_at = now(), approval_id = $3, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {COLUMNS}"
    );
    let row: Option<InterruptionRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(approval_id)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => CoachInterruption::try_from(row),
        None => Err(CoachStoreError::NotFound(id)),
    }
}

/// Record the measured kata a systemic class opened.
pub async fn set_kata_candidate_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    kata_id: Uuid,
) -> Result<(), CoachStoreError> {
    sqlx::query(
        "UPDATE coach_interruption
            SET kata_candidate_id = $3, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND kata_candidate_id IS NULL",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .bind(kata_id)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Record the approval that a low-confidence `ask` opened.
pub async fn set_approval_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    approval_id: Uuid,
) -> Result<(), CoachStoreError> {
    sqlx::query(
        "UPDATE coach_interruption
            SET approval_id = $3, updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .bind(approval_id)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Record who triaged, beside the parts the interruption already keeps.
///
/// The repeat key is the rendered `signature`, never this document, so nothing dedupes on it.
pub async fn set_triaged_by_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    actor: Uuid,
) -> Result<(), CoachStoreError> {
    sqlx::query(
        "UPDATE coach_interruption
            SET signature_parts = signature_parts || jsonb_build_object('triaged_by', $3::text)
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .bind(actor.to_string())
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// The coach's question an agent may decide when the tenant's policy names one (#4593).
pub const ASK_GATE: &str = "coach.ask";

/// The coach's question that only a person may decide (#4593).
pub const ASK_OWNER_GATE: &str = "coach.ask_owner";

/// Both of the coach's questions. Who may answer one depends on what the card's next run may do
/// and on who asked, so `approvals.decide` is their only route (#4593).
pub const ASK_GATES: [&str; 2] = [ASK_GATE, ASK_OWNER_GATE];

/// Whether `gate` carries a question of the coach.
pub fn is_ask_gate(gate: &str) -> bool {
    ASK_GATES.contains(&gate)
}

/// Every interruption one ask carries: the one that opened it and each that joined, also through
/// an ask that expired into it.
pub async fn asked_interruptions_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<Vec<CoachInterruption>, CoachStoreError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM coach_interruption
          WHERE tenant_id = $1 AND id::text IN (
                SELECT jsonb_path_query(a.meta, '$.**.interruption_id') #>> '{{}}'
                  FROM approval a WHERE a.tenant_id = $1 AND a.id = $2)"
    );
    let rows: Vec<InterruptionRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(approval_id)
        .fetch_all(&mut *conn)
        .await?;
    rows.into_iter().map(CoachInterruption::try_from).collect()
}

/// Whether `who` asked one of the questions an ask carries.
pub async fn asked_by_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
    who: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM approval
             WHERE tenant_id = $1 AND id = $2 AND gate IN ($4, $5)
               AND jsonb_path_exists(meta, '$.**.asked_by[*] ? (@ == $who)',
                                     jsonb_build_object('who', $3::text)))",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .bind(who.to_string())
    .bind(ASK_GATE)
    .bind(ASK_OWNER_GATE)
    .fetch_one(&mut *conn)
    .await
}

/// The ask still open on a card, locked for the caller, the owner's first.
///
/// The card row is locked before the read: two interruptions of one card then see each other's
/// ask instead of each opening one.
pub async fn pending_ask_for_update_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<Option<(Uuid, String)>, CoachStoreError> {
    sqlx::query("SELECT 1 FROM card WHERE tenant_id = $1 AND id = $2 FOR UPDATE")
        .bind(tenant.as_uuid())
        .bind(card_id)
        .execute(&mut *conn)
        .await?;
    let row: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT id, gate FROM approval
          WHERE tenant_id = $1 AND card_id = $2 AND status = 'pending'
            AND gate IN ('coach.ask', $3)
          ORDER BY (gate = $3) DESC, created_at, id
          LIMIT 1
            FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .bind(ASK_OWNER_GATE)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row)
}

/// Append one entry to a list in an ask's `meta`.
pub async fn append_ask_meta_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
    list: &str,
    entry: &serde_json::Value,
) -> Result<(), CoachStoreError> {
    sqlx::query(
        "UPDATE approval
            SET meta = meta || jsonb_build_object(
                    $3::text, COALESCE(meta->$3::text, '[]'::jsonb) || jsonb_build_array($4::jsonb)),
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .bind(list)
    .bind(entry)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Point every interruption that waits on one ask at another.
pub async fn move_ask_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    from: Uuid,
    to: Uuid,
) -> Result<(), CoachStoreError> {
    sqlx::query(
        "UPDATE coach_interruption SET approval_id = $3, updated_at = now()
          WHERE tenant_id = $1 AND approval_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(from)
    .bind(to)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// The position of the failed step of a process run, when one exists.
///
/// The signature's third part (decision Q2): two failures of the same card, class and process
/// but at different steps are different faults and must not dedupe into each other.
pub async fn failing_step_position_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Option<i32>, CoachStoreError> {
    let position: Option<i32> = sqlx::query_scalar(
        "SELECT position FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND status = 'failed'
          ORDER BY position DESC LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(position)
}

/// Is this card a coach card?
///
/// The enqueue-time recursion guard (`store::run::enqueue_run_failed_trigger_tx`) and `err.card`
/// both ask this: a failure raised on a coach card is terminal for the interruption path.
pub async fn is_coach_card_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<bool, CoachStoreError> {
    let code: Option<String> = sqlx::query_scalar(
        "SELECT ct.code
           FROM card c
           JOIN card_type ct ON ct.tenant_id = c.tenant_id AND ct.id = c.card_type_id
          WHERE c.tenant_id = $1 AND c.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(code.as_deref() == Some(COACH_CARD_TYPE))
}
