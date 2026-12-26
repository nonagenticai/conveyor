//! R20-N of the research capability (`docs/plans/research-capability/PLAN.md` § R20-N;
//! tracking issue #3423): bitemporal assertion intervals shared by claims, observations and
//! ordinary guidelines.
//!
//! Each assertion carries two half-open intervals beside its frozen settlement stamps:
//!
//! * valid time — `[valid_from, valid_to)`: the period the assertion is about;
//! * knowledge time — `[known_from, known_to)`: the period the record is the current knowledge
//!   (a retroactive correction is a superseding row whose `valid_from` lies in the past).
//!
//! An open end is `None`; a closed interval must end strictly after it starts.

use chrono::{DateTime, Utc};

/// The bitemporal interval supplied with one assertion.
#[derive(Clone, Debug, Default)]
pub struct BitemporalInterval {
    /// Start of the valid-time interval (default: now).
    pub valid_from: Option<DateTime<Utc>>,
    /// End of the valid-time interval (open-ended when `None`).
    pub valid_to: Option<DateTime<Utc>>,
    /// Start of the knowledge-time interval (default: now).
    pub known_from: Option<DateTime<Utc>>,
    /// End of the knowledge-time interval (open-ended when `None`).
    pub known_to: Option<DateTime<Utc>>,
}

/// The validated, resolved interval written on the row.
#[derive(Clone, Copy, Debug)]
pub struct ResolvedBitemporal {
    /// Start of the valid-time interval.
    pub valid_from: DateTime<Utc>,
    /// End of the valid-time interval, when closed.
    pub valid_to: Option<DateTime<Utc>>,
    /// Start of the knowledge-time interval.
    pub known_from: DateTime<Utc>,
    /// End of the knowledge-time interval, when closed.
    pub known_to: Option<DateTime<Utc>>,
}

impl BitemporalInterval {
    /// Resolve the interval against `now` and validate both half-open windows: `valid_to`
    /// must end after `valid_from` and `known_to` must end after `known_from`.
    pub fn resolve(&self, now: DateTime<Utc>) -> Result<ResolvedBitemporal, &'static str> {
        let valid_from = self.valid_from.unwrap_or(now);
        let known_from = self.known_from.unwrap_or(now);
        if let Some(valid_to) = self.valid_to
            && valid_to <= valid_from
        {
            return Err("valid_to must be after valid_from (half-open valid interval)");
        }
        if let Some(known_to) = self.known_to
            && known_to <= known_from
        {
            return Err("known_to must be after known_from (half-open knowledge interval)");
        }
        Ok(ResolvedBitemporal {
            valid_from,
            valid_to: self.valid_to,
            known_from,
            known_to: self.known_to,
        })
    }
}

/// Whether a row's half-open `[known_from, known_to)` window contains `as_of`.
pub fn contains_instant(
    from: DateTime<Utc>,
    to: Option<DateTime<Utc>>,
    instant: DateTime<Utc>,
) -> bool {
    from <= instant && to.is_none_or(|to| instant < to)
}

/// Parse an optional RFC3339 timestamp (trimmed; empty is `None`) into UTC.
pub fn parse_optional_instant(
    raw: Option<&str>,
    field: &'static str,
) -> Result<Option<DateTime<Utc>>, (&'static str, &'static str)> {
    let Some(raw) = raw.map(str::trim).filter(|raw| !raw.is_empty()) else {
        return Ok(None);
    };
    DateTime::parse_from_rfc3339(raw)
        .map(|parsed| Some(parsed.with_timezone(&Utc)))
        .map_err(|_| (field, "must be an RFC3339 timestamp"))
}
