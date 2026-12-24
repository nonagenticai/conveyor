//! `seed-offerings`: declare the commercial offering rows a rebuilt licences database needs.
//!
//! Port of the archived `nonagenticai/licenses@ceee414` `scripts/seed_offerings.py`, run against
//! the post-0007 schema (migration `0007_byo_mode_contract_drop.sql` dropped `offering.byo_mode`,
//! so the archived Python ORM no longer selects against this database).
//!
//! The reference's `create_offering` upserts on `(app, code)`; this command calls the same Rust
//! write path the catalogue route takes ([`crate::db::catalogue_offerings::create_offering`]), so
//! the seed and the route cannot drift. The declared rows are:
//!
//! | app | code | markup_pct | note |
//! |---|---|---|---|
//! | `ingestion`, `karma`, `hirag`, `kag-graph` | `kag-pipeline` | 30 | one shared KAG-pipeline commercial bundle, pure usage, no access fee |
//! | `care-bus`, `agent` | `standard` | none | BYO-only strata apps, no platform-paid offering |
//!
//! `access_cadence` is `"monthly"` for every row: the reference passes `None`, which on an INSERT
//! leaves the ORM/schema default `'monthly'` and on an UPDATE leaves whatever is stored — and
//! every row this seed creates was born `'monthly'`.
//!
//! Contract: one JSON line on stdout, event `seed_offerings`; exit 0 when every declared offering
//! was upserted, 1 when any app is missing (the reference's `return 1 if missing else 0`), 2 when
//! `DATABASE_URL` is unset or the database fails.

use serde_json::json;
use sqlx::PgPool;

use super::RunOutcome;
use crate::db;
use crate::db::catalogue_offerings::{self, CreateOffering, NewOffering};

/// The event name in every payload (the same one-JSON-line contract as `seed-apps`).
const EVENT: &str = "seed_offerings";
const EXIT_OK: i32 = 0;
const EXIT_MISSING_APP: i32 = 1;
const EXIT_FAILURE: i32 = 2;
const DATABASE_URL_REQUIRED: &str =
    "DATABASE_URL is required (it lives in the licenses-env Secret)";
const SEED_FAILED: &str = "the seed could not complete; see the traceback on stderr";

/// One offering declaration, field for field the archived script's `OFFERINGS` table.
struct OfferingSpec {
    app_key: &'static str,
    code: &'static str,
    name: &'static str,
    /// `usage.markup_pct`: the only usage field the seed sets. `None` = no usage policy seeded.
    markup_pct: Option<f64>,
    notes: &'static str,
}

/// The markup layered on the four KAG stages: platform two-axis default → customer pays cost×1.30.
const KAG_PIPELINE_MARKUP_PCT: f64 = 30.0;

const OFFERINGS: [OfferingSpec; 6] = [
    OfferingSpec {
        app_key: "ingestion",
        code: "kag-pipeline",
        name: "KAG Pipeline — Ingestion / Webscraper",
        markup_pct: Some(KAG_PIPELINE_MARKUP_PCT),
        notes: "KAG pipeline bundle (pure usage, no access fee). Webscraper page ingest.",
    },
    OfferingSpec {
        app_key: "karma",
        code: "kag-pipeline",
        name: "KAG Pipeline — KARMA Enrichment",
        markup_pct: Some(KAG_PIPELINE_MARKUP_PCT),
        notes: "KAG pipeline bundle (pure usage, no access fee). Entity extraction / enrichment.",
    },
    OfferingSpec {
        app_key: "hirag",
        code: "kag-pipeline",
        name: "KAG Pipeline — HiRAG Decomposition",
        markup_pct: Some(KAG_PIPELINE_MARKUP_PCT),
        notes: "KAG pipeline bundle (pure usage, no access fee). Hierarchical decomposition.",
    },
    OfferingSpec {
        app_key: "kag-graph",
        code: "kag-pipeline",
        name: "KAG Pipeline — KAG Graph Build",
        markup_pct: Some(KAG_PIPELINE_MARKUP_PCT),
        notes: "KAG pipeline bundle (pure usage, no access fee). Graph/subgraph build.",
    },
    // The strata apps: BYO-only — the tenant brings its own model keys; there is NO
    // platform-paid offering (no access fee, no usage markup layered by this seed).
    OfferingSpec {
        app_key: "care-bus",
        code: "standard",
        name: "Care Bus — Standard (BYO)",
        markup_pct: None,
        notes: "BYO only; no platform-paid offering exists for this app.",
    },
    OfferingSpec {
        app_key: "agent",
        code: "standard",
        name: "Agent — Standard (BYO)",
        markup_pct: None,
        notes: "BYO only; no platform-paid offering exists for this app.",
    },
];

/// What one seed run did. Every field is also in the printed JSON line.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    /// Offerings declared by the seed.
    pub offerings: usize,
    /// Offerings this run upserted.
    pub upserted: usize,
    /// Offerings whose app row is missing (the reference's `missing`).
    pub missing: usize,
}

/// The command as an operator (or a Job) runs it: `DATABASE_URL` from the process environment.
pub async fn run(database_url: Option<String>) -> RunOutcome {
    let Some(url) = database_url
        .as_deref()
        .map(str::trim)
        .filter(|url| !url.is_empty())
        .map(str::to_owned)
    else {
        eprintln!("seed-offerings: refusing to run: {DATABASE_URL_REQUIRED}");
        return failure(DATABASE_URL_REQUIRED);
    };
    let pool = match db::connect(&url, 2).await {
        Ok(pool) => pool,
        Err(error) => {
            eprintln!("seed-offerings: cannot connect: {error}");
            return failure(SEED_FAILED);
        }
    };
    let outcome = match seed_pool(&pool).await {
        Ok(summary) => RunOutcome {
            code: if summary.missing == 0 {
                EXIT_OK
            } else {
                EXIT_MISSING_APP
            },
            payload: json!({
                "event": EVENT,
                "offerings": summary.offerings,
                "upserted": summary.upserted,
                "missing": summary.missing,
            }),
        },
        Err(error) => {
            eprintln!("seed-offerings: {SEED_FAILED}: {error}");
            failure(SEED_FAILED)
        }
    };
    pool.close().await;
    outcome
}

/// The testable core: upsert the declared offerings through an existing pool.
///
/// A missing app is skipped and counted (the reference logs and keeps going); a DB error or a
/// double-conflict upsert aborts the run.
pub async fn seed_pool(pool: &PgPool) -> Result<Summary, sqlx::Error> {
    let mut summary = Summary {
        offerings: OFFERINGS.len(),
        ..Summary::default()
    };
    for spec in &OFFERINGS {
        let offering = NewOffering {
            app_key: spec.app_key.to_owned(),
            code: spec.code.to_owned(),
            name: spec.name.to_owned(),
            markup_pct: spec.markup_pct,
            surcharge_input_per_1m_usd: None,
            surcharge_output_per_1m_usd: None,
            surcharge_cache_creation_per_1m_usd: None,
            surcharge_cache_read_per_1m_usd: None,
            surcharge_per_request_usd: None,
            access_price_usd: None,
            access_cadence: "monthly".to_owned(),
            included_allowance_usd: None,
            notes: Some(spec.notes.to_owned()),
        };
        match catalogue_offerings::create_offering(pool, &offering).await? {
            CreateOffering::Upserted(row) => {
                summary.upserted += 1;
                eprintln!(
                    "offering {}/{} upserted (markup_pct={:?} notes={:?})",
                    row.app_key, row.code, row.markup_pct, row.notes
                );
            }
            CreateOffering::AppNotFound => {
                summary.missing += 1;
                eprintln!(
                    "offering {}/{} SKIPPED — app {:?} not found (run seed-apps first)",
                    spec.app_key, spec.code, spec.app_key
                );
            }
            CreateOffering::InvalidAccessCadence(value) => {
                return Err(sqlx::Error::Protocol(format!(
                    "invalid access_cadence {value:?} (the seed only declares monthly)"
                )));
            }
            CreateOffering::Conflict => {
                return Err(sqlx::Error::Protocol(format!(
                    "offering {}/{} lost the upsert twice",
                    spec.app_key, spec.code
                )));
            }
        }
    }
    Ok(summary)
}

fn failure(error: &str) -> RunOutcome {
    RunOutcome {
        code: EXIT_FAILURE,
        payload: json!({ "event": EVENT, "error": error }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_six_declared_offerings_match_the_archived_script() {
        assert_eq!(OFFERINGS.len(), 6);
        let kag: Vec<&OfferingSpec> = OFFERINGS
            .iter()
            .filter(|spec| spec.code == "kag-pipeline")
            .collect();
        assert_eq!(kag.len(), 4);
        assert!(kag.iter().all(|spec| spec.markup_pct == Some(30.0)));
        let byo: Vec<&OfferingSpec> = OFFERINGS
            .iter()
            .filter(|spec| spec.code == "standard")
            .collect();
        assert_eq!(byo.len(), 2);
        assert!(byo.iter().all(|spec| spec.markup_pct.is_none()));
        for app in ["care-bus", "agent"] {
            assert!(byo.iter().any(|spec| spec.app_key == app));
        }
    }
}
