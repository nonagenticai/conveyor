//! T0 — the organisation spine (SPEC_V2 §4, §10.3; issue #34).
//!
//! @verify=SAFE-P6.1 the nine SAFe roles are seeded as draft jobs (`definition: {}`), releases
//! stay nine and the organisation limits stay nine.
//!
//! `cargo test -p conveyor-store --test organisation -- --nocapture`.
//!
//! Proves, at the store boundary:
//! - P1.1/P6.1 every new table is FORCE RLS;
//! - P1.3 the ordered placement and its refusals;
//! - P2.1 the release hash is deterministic and publishing is idempotent by content;
//! - P2.2/P2.3 a run pins its binding and a retired or mismatched pin is refused with both hashes;
//! - P4.1/P4.2 the seed is idempotent and the seeded anatomy compiles;
//! - P6.2 a test-only third executor kind registers and resolves a run without touching the run
//!   path.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_domain::executor::{BindingConfig, BindingError, Executor, ExecutorKind, Registry};
use conveyor_domain::organisation::{BindingStatus, parse_release_anatomy, release_hash};
use conveyor_store::actions::{NewDepartment, department_create};
use conveyor_store::begin_scoped;
use conveyor_store::organisation::{
    NewBinding, NewIndustry, NewJob, OrganisationStoreError, PlacementIn, compile_release_tx,
    industry_create_tx, job_binding_create_tx, job_binding_retire_tx, job_create_tx,
    job_placements_tx, job_release_publish_tx,
};
use conveyor_store::run::{NewRun, RunStoreError, insert_run_tx};
use conveyor_store::seed_organisation::seed_organisation;
use serde_json::json;
use uuid::Uuid;

/// One organisation fixture: an industry, two departments, a described job and an agent.
struct Org {
    tenant: TenantId,
    industry: Uuid,
    delivery: Uuid,
    verification: Uuid,
    job: Uuid,
    agent: Uuid,
    project: Uuid,
}

async fn org_fixture(db: &support::TestDb, slug: &str) -> Org {
    let seeded = support::seed_tenant(&db.super_pool, slug).await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil tenant");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let industry = industry_create_tx(
        &mut tx,
        tenant,
        &NewIndustry {
            key: "software".to_owned(),
            name: "Software".to_owned(),
            meta: json!({}),
        },
    )
    .await
    .expect("industry");
    let delivery = department_create(
        &mut tx,
        tenant,
        &NewDepartment {
            name: "delivery",
            parent_id: None,
            industry_id: Some(industry.id),
            ordinal: Some(1),
            is_primary: true,
        },
    )
    .await
    .expect("delivery");
    let verification = department_create(
        &mut tx,
        tenant,
        &NewDepartment {
            name: "verification",
            parent_id: None,
            industry_id: Some(industry.id),
            ordinal: Some(2),
            is_primary: false,
        },
    )
    .await
    .expect("verification");
    let job = job_create_tx(
        &mut tx,
        tenant,
        &NewJob {
            job_key: "backend_engineer".to_owned(),
            industry_id: industry.id,
            family: "engineering".to_owned(),
            title: "Backend engineer".to_owned(),
            status: "active".to_owned(),
            definition: json!({
                "charter": "Implement bounded backend changes; prove them with tests.",
                "capability": "delivery",
                "limits": {"max_iterations": 12},
            }),
            meta: json!({}),
            departments: vec![
                PlacementIn {
                    department_id: delivery.id,
                    ordinal: 1,
                    is_primary: true,
                },
                PlacementIn {
                    department_id: verification.id,
                    ordinal: 2,
                    is_primary: false,
                },
            ],
        },
    )
    .await
    .expect("job");
    tx.commit().await.expect("commit fixture");

    // The capability + agent the internal_agent executor validates against. Raw SQL as the
    // superuser is the positive control (RI bypasses RLS); the behaviour under test then runs
    // as the runtime role.
    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status) VALUES ($1, 'delivery', 'Delivery', 'active')
         RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("capability");
    let agent: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_agent (tenant_id, capability_id, key, model_ref, role)
         VALUES ($1, $2, 'implementation', 'router/medium', 'tool_agent') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(capability)
    .fetch_one(&db.super_pool)
    .await
    .expect("agent");

    Org {
        tenant,
        industry: industry.id,
        delivery: delivery.id,
        verification: verification.id,
        job: job.id,
        agent,
        project: seeded.project,
    }
}

fn placement(department_id: Uuid, ordinal: i32, is_primary: bool) -> PlacementIn {
    PlacementIn {
        department_id,
        ordinal,
        is_primary,
    }
}

#[tokio::test]
async fn organisation_tables_are_forced_rls() {
    let db = support::TestDb::fresh().await;
    for table in [
        "industry",
        "job_catalogue",
        "job_department",
        "job_release",
        "job_binding",
        "decision",
        "decision_option",
        "decision_policy",
        "decision_policy_refinement",
        "laya_inference_config",
    ] {
        let (enabled, forced): (bool, bool) = sqlx::query_as(
            "SELECT relrowsecurity, relforcerowsecurity
               FROM pg_class
              WHERE relname = $1 AND relnamespace = 'public'::regnamespace",
        )
        .bind(table)
        .fetch_one(&db.super_pool)
        .await
        .unwrap_or_else(|error| panic!("{table}: {error}"));
        assert!(enabled, "{table} must enable RLS");
        assert!(forced, "{table} must FORCE RLS");
    }
}

#[tokio::test]
async fn job_departments_are_ordered_and_placement_is_validated() {
    let db = support::TestDb::fresh().await;
    let org = org_fixture(&db, "placement").await;
    let mut tx = begin_scoped(&db.runtime, org.tenant).await.expect("scope");

    let placements = job_placements_tx(&mut tx, org.tenant, org.job)
        .await
        .expect("placements");
    assert_eq!(placements.len(), 2);
    assert_eq!(placements[0].department_name, "delivery");
    assert_eq!(placements[0].ordinal, 1);
    assert!(placements[0].is_primary);
    assert_eq!(placements[1].ordinal, 2);
    assert!(!placements[1].is_primary);

    let base = |key: &str, departments: Vec<PlacementIn>| NewJob {
        job_key: key.to_owned(),
        industry_id: org.industry,
        family: "engineering".to_owned(),
        title: format!("Job {key}"),
        status: "active".to_owned(),
        definition: json!({"charter": "x"}),
        meta: json!({}),
        departments,
    };

    let gap = job_create_tx(
        &mut tx,
        org.tenant,
        &base(
            "gap",
            vec![
                placement(org.delivery, 1, true),
                placement(org.verification, 3, false),
            ],
        ),
    )
    .await;
    assert!(
        matches!(gap, Err(OrganisationStoreError::InvalidPlacement)),
        "a gap between ordinals is refused: {gap:?}"
    );

    let two_primaries = job_create_tx(
        &mut tx,
        org.tenant,
        &base(
            "two",
            vec![
                placement(org.delivery, 1, true),
                placement(org.verification, 2, true),
            ],
        ),
    )
    .await;
    assert!(
        matches!(two_primaries, Err(OrganisationStoreError::InvalidPlacement)),
        "exactly one primary is required: {two_primaries:?}"
    );

    // A department of another industry is refused even though the FK would accept it.
    let other = industry_create_tx(
        &mut tx,
        org.tenant,
        &NewIndustry {
            key: "media".to_owned(),
            name: "Media".to_owned(),
            meta: json!({}),
        },
    )
    .await
    .expect("second industry");
    let newsroom = department_create(
        &mut tx,
        org.tenant,
        &NewDepartment {
            name: "newsroom",
            parent_id: None,
            industry_id: Some(other.id),
            ordinal: Some(1),
            is_primary: true,
        },
    )
    .await
    .expect("newsroom");
    let wrong_industry = job_create_tx(
        &mut tx,
        org.tenant,
        &base("wrong", vec![placement(newsroom.id, 1, true)]),
    )
    .await;
    assert!(
        matches!(
            wrong_industry,
            Err(OrganisationStoreError::DepartmentNotInIndustry)
        ),
        "a cross-industry placement is refused: {wrong_industry:?}"
    );

    tx.commit().await.expect("commit");
}

/// @verify=T0MODEL.3 — publishing unchanged content again returns the one version, same code.
#[tokio::test]
async fn release_hash_is_deterministic_and_publish_is_idempotent() {
    let db = support::TestDb::fresh().await;
    let org = org_fixture(&db, "release").await;
    let mut tx = begin_scoped(&db.runtime, org.tenant).await.expect("scope");

    let first = compile_release_tx(&mut tx, org.tenant, org.job)
        .await
        .expect("compile once");
    let second = compile_release_tx(&mut tx, org.tenant, org.job)
        .await
        .expect("compile twice");
    assert_eq!(first, second, "the compiled snapshot is byte-identical");
    assert_eq!(release_hash(&first), release_hash(&second));
    assert_eq!(
        first
            .get("anatomy")
            .and_then(|anatomy| anatomy.get("charter"))
            .and_then(|charter| charter.as_str()),
        Some("Implement bounded backend changes; prove them with tests."),
        "the anatomy is compiled verbatim"
    );
    assert_eq!(
        first
            .get("departments")
            .and_then(|rows| rows.as_array())
            .map(Vec::len),
        Some(2),
        "the placement is part of the snapshot"
    );

    let published = job_release_publish_tx(&mut tx, org.tenant, org.job)
        .await
        .expect("publish");
    let again = job_release_publish_tx(&mut tx, org.tenant, org.job)
        .await
        .expect("publish again");
    assert_eq!(published.id, again.id, "unchanged content is one release");
    assert_eq!(published.release_hash, release_hash(&first));
    let releases: i64 =
        sqlx::query_scalar("SELECT count(*) FROM job_release WHERE tenant_id = $1 AND job_id = $2")
            .bind(org.tenant.as_uuid())
            .bind(org.job)
            .fetch_one(&mut *tx)
            .await
            .expect("count releases");
    assert_eq!(releases, 1);

    // Rotation is allowed and touches only the bookkeeping columns; the runtime role has no
    // UPDATE on `release_hash`/`release_snapshot` (scripts/grants-runtime.sql), so this also
    // proves the column grant the migration promises.
    let retired =
        conveyor_store::organisation::job_release_retire_tx(&mut tx, org.tenant, published.id)
            .await
            .expect("retire the release");
    assert_eq!(retired.status, "retired");
    assert_eq!(retired.release_hash, published.release_hash);
    assert_eq!(retired.release_snapshot, published.release_snapshot);

    tx.commit().await.expect("commit");
}

#[tokio::test]
async fn the_publish_refuses_an_untyped_or_unknown_grant() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "grants").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil tenant");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let industry = industry_create_tx(
        &mut tx,
        tenant,
        &NewIndustry {
            key: "software".to_owned(),
            name: "Software".to_owned(),
            meta: json!({}),
        },
    )
    .await
    .expect("industry");
    let delivery = department_create(
        &mut tx,
        tenant,
        &NewDepartment {
            name: "delivery",
            parent_id: None,
            industry_id: Some(industry.id),
            ordinal: Some(1),
            is_primary: true,
        },
    )
    .await
    .expect("delivery");
    let job = job_create_tx(
        &mut tx,
        tenant,
        &NewJob {
            job_key: "granted".to_owned(),
            industry_id: industry.id,
            family: "engineering".to_owned(),
            title: "Granted".to_owned(),
            status: "active".to_owned(),
            definition: json!({
                "charter": "Prove the grant is typed.",
                "grants": [
                    "coding.jobs.get",
                    {"op": "coding.jobs.get", "max_side_effect": "admin"}
                ],
            }),
            meta: json!({}),
            departments: vec![PlacementIn {
                department_id: delivery.id,
                ordinal: 1,
                is_primary: true,
            }],
        },
    )
    .await
    .expect("job");

    let error = job_release_publish_tx(&mut tx, tenant, job.id)
        .await
        .expect_err("a bare string and an unknown effect are refused");
    let OrganisationStoreError::ReleaseAnatomyInvalid(fields) = error else {
        panic!("expected ReleaseAnatomyInvalid, got {error:?}");
    };
    assert!(
        fields.iter().any(|field| field.field == "grants[0]"),
        "the bare string is named: {fields:?}"
    );
    assert!(
        fields
            .iter()
            .any(|field| field.field == "grants[1].max_side_effect"),
        "the unknown effect is named: {fields:?}"
    );
    let releases: i64 =
        sqlx::query_scalar("SELECT count(*) FROM job_release WHERE tenant_id = $1 AND job_id = $2")
            .bind(tenant.as_uuid())
            .bind(job.id)
            .fetch_one(&mut *tx)
            .await
            .expect("count releases");
    assert_eq!(releases, 0, "nothing was hashed or inserted");
    tx.commit().await.expect("commit");
}

#[tokio::test]
async fn a_binding_must_agree_with_the_release_executor() {
    let db = support::TestDb::fresh().await;
    let org = org_fixture(&db, "kind-agreement").await;
    let mut tx = begin_scoped(&db.runtime, org.tenant).await.expect("scope");
    let job = job_create_tx(
        &mut tx,
        org.tenant,
        &NewJob {
            job_key: "procedure_job".to_owned(),
            industry_id: org.industry,
            family: "engineering".to_owned(),
            title: "Procedure job".to_owned(),
            status: "active".to_owned(),
            definition: json!({"executor_kind": "procedure"}),
            meta: json!({}),
            departments: vec![PlacementIn {
                department_id: org.delivery,
                ordinal: 1,
                is_primary: true,
            }],
        },
    )
    .await
    .expect("job");
    let release = job_release_publish_tx(&mut tx, org.tenant, job.id)
        .await
        .expect("publish");
    let error = job_binding_create_tx(
        &mut tx,
        org.tenant,
        &NewBinding {
            job_id: job.id,
            release_id: release.id,
            executor_kind: ExecutorKind::internal_agent(),
            process_id: None,
            capability_agent_id: Some(org.agent),
            capability_id: None,
            meta: json!({}),
            status: BindingStatus::Active,
        },
        &Registry::builtin(),
    )
    .await
    .expect_err("the release declares a procedure executor");
    match error {
        OrganisationStoreError::BindingKindMismatch { binding, release } => {
            assert_eq!(binding, "internal_agent");
            assert_eq!(release, "procedure");
        }
        other => panic!("expected BindingKindMismatch, got {other:?}"),
    }
    tx.commit().await.expect("commit");
}

async fn active_binding(
    db: &support::TestDb,
    org: &Org,
    registry: &Registry,
) -> conveyor_store::organisation::BindingRow {
    let mut tx = begin_scoped(&db.runtime, org.tenant).await.expect("scope");
    let release = job_release_publish_tx(&mut tx, org.tenant, org.job)
        .await
        .expect("release");
    let binding = job_binding_create_tx(
        &mut tx,
        org.tenant,
        &NewBinding {
            job_id: org.job,
            release_id: release.id,
            executor_kind: ExecutorKind::internal_agent(),
            process_id: None,
            capability_agent_id: Some(org.agent),
            capability_id: None,
            meta: json!({"department_scope": ["delivery"]}),
            status: BindingStatus::Active,
        },
        registry,
    )
    .await
    .expect("binding");
    tx.commit().await.expect("commit");
    binding
}

#[tokio::test]
async fn a_run_pins_its_binding_and_a_retired_or_mismatched_pin_is_refused() {
    let db = support::TestDb::fresh().await;
    let org = org_fixture(&db, "binding").await;
    let registry = Registry::builtin();
    let binding = active_binding(&db, &org, &registry).await;

    // P2.3 — an active binding with its pin records both columns.
    let mut tx = begin_scoped(&db.runtime, org.tenant).await.expect("scope");
    let mut run_in = NewRun::new(org.project, None);
    run_in.job_binding_id = Some(binding.id);
    run_in.release_hash = Some(binding.release_hash.clone());
    let run = insert_run_tx(&mut tx, org.tenant, &run_in)
        .await
        .expect("run on the active binding");
    let (stored_binding, stored_hash): (Option<Uuid>, Option<String>) = sqlx::query_as(
        "SELECT job_binding_id, release_hash FROM run WHERE tenant_id = $1 AND id = $2",
    )
    .bind(org.tenant.as_uuid())
    .bind(run.id)
    .fetch_one(&mut *tx)
    .await
    .expect("read the run pin");
    assert_eq!(stored_binding, Some(binding.id));
    assert_eq!(stored_hash.as_deref(), Some(binding.release_hash.as_str()));

    // A requested release that is not the binding's pin names both hashes and writes no run.
    let mut wrong = NewRun::new(org.project, None);
    wrong.job_binding_id = Some(binding.id);
    wrong.release_hash = Some("0".repeat(64));
    let refused = insert_run_tx(&mut tx, org.tenant, &wrong).await;
    match refused {
        Err(RunStoreError::JobBindingStale {
            binding_hash,
            requested_hash,
        }) => {
            assert_eq!(binding_hash, binding.release_hash);
            assert_eq!(requested_hash, "0".repeat(64));
        }
        other => panic!("a mismatched pin must be refused, got {other:?}"),
    }
    let runs_on_binding: i64 =
        sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1 AND job_binding_id = $2")
            .bind(org.tenant.as_uuid())
            .bind(binding.id)
            .fetch_one(&mut *tx)
            .await
            .expect("count runs");
    assert_eq!(runs_on_binding, 1, "the refusal wrote no run");
    tx.commit().await.expect("commit");

    // P2.2 — retiring the binding refuses the next run, naming the pin and the request.
    let mut tx = begin_scoped(&db.runtime, org.tenant).await.expect("scope");
    job_binding_retire_tx(&mut tx, org.tenant, binding.id, binding.version)
        .await
        .expect("retire");
    let mut retired_run = NewRun::new(org.project, None);
    retired_run.job_binding_id = Some(binding.id);
    let refused = insert_run_tx(&mut tx, org.tenant, &retired_run).await;
    match refused {
        Err(RunStoreError::JobBindingStale {
            binding_hash,
            requested_hash,
        }) => {
            assert_eq!(binding_hash, binding.release_hash);
            assert_eq!(requested_hash, binding.release_hash);
        }
        other => panic!("a retired binding must be refused, got {other:?}"),
    }
    tx.commit().await.expect("commit");
}

struct ThirdExecutor;

impl Executor for ThirdExecutor {
    fn kind(&self) -> ExecutorKind {
        ExecutorKind::parse("third").expect("valid slug")
    }

    fn validate_binding(&self, _binding: &BindingConfig) -> Result<(), BindingError> {
        Ok(())
    }
}

/// @verify=T0MODEL.6 — a kind the product does not know runs once it is registered, and is refused
/// without the registration.
#[tokio::test]
async fn third_executor_kind_registers_without_editing_the_run_path() {
    let db = support::TestDb::fresh().await;
    let org = org_fixture(&db, "third-kind").await;
    let mut registry = Registry::builtin();
    registry
        .register(Box::new(ThirdExecutor))
        .expect("a new kind registers");

    let mut tx = begin_scoped(&db.runtime, org.tenant).await.expect("scope");
    let release = job_release_publish_tx(&mut tx, org.tenant, org.job)
        .await
        .expect("release");
    let binding = job_binding_create_tx(
        &mut tx,
        org.tenant,
        &NewBinding {
            job_id: org.job,
            release_id: release.id,
            executor_kind: ExecutorKind::parse("third").expect("valid"),
            process_id: None,
            capability_agent_id: Some(org.agent),
            capability_id: None,
            meta: json!({}),
            status: BindingStatus::Active,
        },
        &registry,
    )
    .await
    .expect("binding with the third kind");
    let mut run_in = NewRun::new(org.project, None);
    run_in.job_binding_id = Some(binding.id);
    let run = insert_run_tx(&mut tx, org.tenant, &run_in)
        .await
        .expect("a run resolves the third kind without a run-path edit");
    let stored: (Option<Uuid>, Option<String>) = sqlx::query_as(
        "SELECT job_binding_id, executor_kind FROM run WHERE tenant_id = $1 AND id = $2",
    )
    .bind(org.tenant.as_uuid())
    .bind(run.id)
    .fetch_one(&mut *tx)
    .await
    .expect("the run is stored");
    assert_eq!(stored, (Some(binding.id), Some("third".to_owned())));

    // The builtin registry refuses the same kind at binding creation: the registry, not the
    // run path, is the authority.
    let refused = job_binding_create_tx(
        &mut tx,
        org.tenant,
        &NewBinding {
            job_id: org.job,
            release_id: release.id,
            executor_kind: ExecutorKind::parse("third").expect("valid"),
            process_id: None,
            capability_agent_id: Some(org.agent),
            capability_id: None,
            meta: json!({}),
            status: BindingStatus::Active,
        },
        &Registry::builtin(),
    )
    .await;
    assert!(
        matches!(
            &refused,
            Err(OrganisationStoreError::Executor(BindingError::UnknownKind(kind)))
                if kind.as_str() == "third"
        ),
        "the builtin registry refuses the third kind: {refused:?}"
    );
    tx.commit().await.expect("commit");
}

#[tokio::test]
async fn seed_organisation_is_idempotent_and_the_seeded_anatomy_compiles() {
    let db = support::TestDb::fresh().await;
    let _ = support::seed_tenant(&db.super_pool, "nonagentic").await;

    let first = seed_organisation(&db.super_pool, Some("nonagentic"))
        .await
        .expect("first seed");
    let counts = first
        .first()
        .map(|(_, counts)| *counts)
        .expect("one tenant");
    assert_eq!(
        counts.created, 97,
        "1 industry + 9 departments + 57 jobs (42 base + 15 business research) + 15 business \
         research seats + 15 CS research seats"
    );
    assert_eq!(
        counts.releases_published, 36,
        "the twenty-one base described jobs, the fifteen business research jobs and the five \
         architecture jobs"
    );

    let second = seed_organisation(&db.super_pool, Some("nonagentic"))
        .await
        .expect("second seed");
    let counts = second
        .first()
        .map(|(_, counts)| *counts)
        .expect("one tenant");
    assert_eq!(counts.created, 0, "a second run creates nothing");
    assert_eq!(counts.skipped, 97);
    assert_eq!(counts.releases_published, 0);

    let anatomy: serde_json::Value = sqlx::query_scalar(
        "SELECT jr.release_snapshot -> 'anatomy'
           FROM job_release jr
           JOIN job_catalogue j ON j.id = jr.job_id AND j.tenant_id = jr.tenant_id
          WHERE j.tenant_id = $1 AND j.job_key = 'backend_engineer'",
    )
    .bind(
        sqlx::query_scalar::<_, Uuid>("SELECT id FROM tenant WHERE slug = 'nonagentic'")
            .fetch_one(&db.super_pool)
            .await
            .expect("tenant id"),
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("seeded release");
    assert!(
        anatomy
            .get("charter")
            .and_then(|charter| charter.as_str())
            .is_some_and(|charter| charter.contains("Implement bounded backend changes")),
        "the design's anatomy is in the release: {anatomy}"
    );
    assert_eq!(
        anatomy
            .get("capabilities")
            .and_then(|value| value.as_array())
            .and_then(|values| values.first())
            .and_then(|value| value.as_str()),
        Some("development")
    );
    let grants = anatomy
        .get("grants")
        .and_then(|value| value.as_array())
        .expect("the seeded job carries a typed grant list");
    assert!(!grants.is_empty(), "backend_engineer is a tool-backed job");
    for grant in grants {
        assert!(
            grant
                .get("op")
                .and_then(|op| op.as_str())
                .is_some_and(|op| op.contains('.')),
            "every seeded grant names <toolkit>.<operation>: {grant}"
        );
        assert!(
            grant.get("max_side_effect").is_some(),
            "every seeded grant names its ceiling: {grant}"
        );
    }
    assert_eq!(
        anatomy
            .get("prompt_recipe")
            .and_then(|value| value.as_str()),
        Some("agent@1"),
        "the seeded jobs pin a recipe every tenant has"
    );
    assert!(
        anatomy.get("limits").is_some_and(|value| value.is_object()),
        "the seeded limits are the typed object, not a display string"
    );

    let draft_releases: i64 = sqlx::query_scalar(
        "SELECT count(*)
           FROM job_release jr
           JOIN job_catalogue j ON j.id = jr.job_id AND j.tenant_id = jr.tenant_id
          WHERE j.tenant_id = $1 AND j.job_key = 'tech_lead'",
    )
    .bind(
        sqlx::query_scalar::<_, Uuid>("SELECT id FROM tenant WHERE slug = 'nonagentic'")
            .fetch_one(&db.super_pool)
            .await
            .expect("tenant id"),
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("count draft releases");
    assert_eq!(draft_releases, 0, "a draft row compiles no release");
}

/// The seeded delivery release (`backend_engineer`, software) compiles with the `delivery`
/// executor kind, so a binding created on it with `executor_kind = delivery` passes the
/// release/binding kind agreement (`job_binding_create_tx`; `run.execute` re-checks the same
/// agreement) and the C1 delivery executor can bind a run to the seed. A binding that names
/// another executor kind on the same release is refused `BindingKindMismatch`.
#[tokio::test]
async fn the_seeded_delivery_release_binds_as_the_delivery_executor() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "nonagentic").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil tenant");
    seed_organisation(&db.super_pool, Some("nonagentic"))
        .await
        .expect("seed nonagentic");

    let (job_id, release_id, snapshot): (Uuid, Uuid, serde_json::Value) = sqlx::query_as(
        "SELECT j.id, jr.id, jr.release_snapshot
           FROM job_catalogue j
           JOIN job_release jr ON jr.job_id = j.id AND jr.tenant_id = j.tenant_id
          WHERE j.tenant_id = $1 AND j.job_key = 'backend_engineer'
            AND jr.status = 'published'
          ORDER BY jr.created_at DESC, jr.id DESC
          LIMIT 1",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("the seeded backend_engineer release");

    let anatomy = parse_release_anatomy(&snapshot).expect("the seeded release anatomy parses");
    assert_eq!(
        anatomy.executor_kind.as_ref().map(|kind| kind.as_str()),
        Some("delivery"),
        "the seeded delivery release declares the delivery executor kind"
    );

    // The capability + agent a delivery binding validates against (raw SQL as the superuser,
    // as in `org_fixture`; the binding path below runs as the runtime role).
    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status) VALUES ($1, 'delivery', 'Delivery', 'active')
         RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("capability");
    let agent: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_agent (tenant_id, capability_id, key, model_ref, role)
         VALUES ($1, $2, 'delivery_engineer', 'router/medium', 'tool_agent') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(capability)
    .fetch_one(&db.super_pool)
    .await
    .expect("agent");

    let registry = Registry::builtin();
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");

    let refused = job_binding_create_tx(
        &mut tx,
        tenant,
        &NewBinding {
            job_id,
            release_id,
            executor_kind: ExecutorKind::internal_agent(),
            process_id: None,
            capability_agent_id: Some(agent),
            capability_id: Some(capability),
            meta: json!({}),
            status: BindingStatus::Active,
        },
        &registry,
    )
    .await
    .expect_err("the delivery release does not bind as an internal_agent");
    match refused {
        OrganisationStoreError::BindingKindMismatch { binding, release } => {
            assert_eq!(binding, "internal_agent");
            assert_eq!(release, "delivery");
        }
        other => panic!("expected BindingKindMismatch, got {other:?}"),
    }

    let binding = job_binding_create_tx(
        &mut tx,
        tenant,
        &NewBinding {
            job_id,
            release_id,
            executor_kind: ExecutorKind::delivery(),
            process_id: None,
            capability_agent_id: Some(agent),
            capability_id: Some(capability),
            meta: json!({}),
            status: BindingStatus::Active,
        },
        &registry,
    )
    .await
    .expect("the seeded delivery release binds as the delivery executor");
    assert_eq!(binding.executor_kind, "delivery");
    assert_eq!(binding.release_id, release_id);
    tx.commit().await.expect("commit");
}

/// P6.1 — the SAFe roles are seeded catalogue rows, not prose: the drafts resolve by key, stay a
/// draft (no procedure, limits or grants were invented for them), and compile no release.
/// `system_architect` was promoted to an active described architecture role, so it is excluded.
#[tokio::test]
async fn the_safe_roles_are_seeded_as_draft_jobs() {
    let db = support::TestDb::fresh().await;
    let _ = support::seed_tenant(&db.super_pool, "nonagentic").await;
    seed_organisation(&db.super_pool, Some("nonagentic"))
        .await
        .expect("seed nonagentic");
    let tenant: Uuid = sqlx::query_scalar("SELECT id FROM tenant WHERE slug = 'nonagentic'")
        .fetch_one(&db.super_pool)
        .await
        .expect("tenant id");
    let roles = [
        "rte",
        "product_management",
        "business_owner",
        "epic_owner",
        "lace",
        "scm_coach",
        "scrum_master",
        "team_coach",
    ];
    for key in roles {
        let status: Option<String> = sqlx::query_scalar(
            "SELECT status FROM job_catalogue WHERE tenant_id = $1 AND job_key = $2",
        )
        .bind(tenant)
        .bind(key)
        .fetch_optional(&db.super_pool)
        .await
        .expect("read the seeded job");
        assert_eq!(
            status.as_deref(),
            Some("draft"),
            "SAFe role {key} is seeded"
        );
        let releases: i64 = sqlx::query_scalar(
            "SELECT count(*)
               FROM job_release jr
               JOIN job_catalogue j ON j.id = jr.job_id AND j.tenant_id = jr.tenant_id
              WHERE j.tenant_id = $1 AND j.job_key = $2",
        )
        .bind(tenant)
        .bind(key)
        .fetch_one(&db.super_pool)
        .await
        .expect("count the role's releases");
        assert_eq!(releases, 0, "{key} compiles no release while draft");
    }
}

/// SPEC_V2 §4.6 / D60 — AHTAPol and w2v each receive their own departments and jobs as typed
/// catalogue rows on the same spine as `nonagentic`, the counts are measured per tenant, and a
/// second run creates nothing. AHTAPol's research jobs are described and active (the nine
/// drafts activated with anatomy plus the five added — R1 of the research capability,
/// conveyor#3423) and each compiles one release; the w2v jobs stay drafts with no anatomy,
/// grant, limit, release or binding invented for them.
///
/// @verify=ORG-P1.1 the AHTAPol departments resolve in its industry with their ordinals and one primary
/// @verify=ORG-P1.2 the AHTAPol jobs resolve as active described rows with one primary placement and one release each
/// @verify=ORG-P2.1 the w2v departments resolve in its industry with their ordinals and one primary
/// @verify=ORG-P2.2 the w2v jobs resolve as draft typed rows with one primary placement
/// @verify=ORG-P3.1 the measured counts hold per tenant and a second run creates nothing
/// @verify=ORG-P3.2 no tenant receives another tenant's departments, jobs or industry rows
#[tokio::test]
async fn ahtapol_and_w2v_seed_their_departments_and_jobs() {
    let db = support::TestDb::fresh().await;
    let ahtapol = support::seed_tenant(&db.super_pool, "AHTAPol").await;
    let w2v = support::seed_tenant(&db.super_pool, "w2v").await;

    let first = seed_organisation(&db.super_pool, Some("AHTAPol"))
        .await
        .expect("seed AHTAPol");
    assert_eq!(first.len(), 1, "one tenant targeted");
    assert_eq!(first[0].0, "AHTAPol");
    assert_eq!(
        first[0].1.created, 33,
        "1 industry + 4 departments + 14 jobs (nine activated, five added) + 14 research seats"
    );
    assert_eq!(
        first[0].1.releases_published, 14,
        "every AHTAPol research job is described and compiles one release"
    );

    let first = seed_organisation(&db.super_pool, Some("w2v"))
        .await
        .expect("seed w2v");
    assert_eq!(first.len(), 1, "one tenant targeted");
    assert_eq!(first[0].0, "w2v");
    assert_eq!(
        first[0].1.created, 16,
        "1 industry + 5 departments + 10 jobs"
    );
    assert_eq!(
        first[0].1.releases_published, 0,
        "the w2v jobs are drafts and compile no release"
    );

    // P1.1 / P2.1: each department resolves in its own industry, in order, one primary each.
    let industries = [
        (
            "AHTAPol",
            ahtapol.tenant,
            "health-technology-assessment",
            4,
            vec![
                ("evidence", 1, true),
                ("health economics", 2, false),
                ("assessment", 3, false),
                ("guidelines", 4, false),
            ],
        ),
        (
            "w2v",
            w2v.tenant,
            "media",
            5,
            vec![
                ("production", 1, true),
                ("editorial", 2, false),
                ("distribution", 3, false),
                ("verification", 4, false),
                ("operations", 5, false),
            ],
        ),
    ];
    for (slug, tenant, industry_key, department_count, departments) in industries {
        let industry: Uuid =
            sqlx::query_scalar("SELECT id FROM industry WHERE tenant_id = $1 AND key = $2")
                .bind(tenant)
                .bind(industry_key)
                .fetch_one(&db.super_pool)
                .await
                .unwrap_or_else(|error| panic!("{slug} industry: {error}"));
        for (name, ordinal, primary) in departments {
            let (industry_id, stored_ordinal, stored_primary): (Option<Uuid>, Option<i32>, bool) =
                sqlx::query_as(
                    "SELECT industry_id, ordinal, is_primary
                       FROM department WHERE tenant_id = $1 AND name = $2",
                )
                .bind(tenant)
                .bind(name)
                .fetch_one(&db.super_pool)
                .await
                .unwrap_or_else(|error| panic!("{slug} department {name}: {error}"));
            assert_eq!(
                industry_id,
                Some(industry),
                "{slug} department {name} sits in {industry_key}"
            );
            assert_eq!(stored_ordinal, Some(ordinal), "{slug} {name} ordinal");
            assert_eq!(stored_primary, primary, "{slug} {name} primary flag");
        }
        let departments_total: i64 =
            sqlx::query_scalar("SELECT count(*) FROM department WHERE tenant_id = $1")
                .bind(tenant)
                .fetch_one(&db.super_pool)
                .await
                .expect("count departments");
        assert_eq!(
            departments_total, department_count,
            "{slug} holds exactly its own departments"
        );
        let foreign_industry: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM department d
               JOIN industry i ON i.id = d.industry_id AND i.tenant_id = d.tenant_id
              WHERE d.tenant_id = $1 AND i.key <> $2",
        )
        .bind(tenant)
        .bind(industry_key)
        .fetch_one(&db.super_pool)
        .await
        .expect("count foreign industries");
        assert_eq!(
            foreign_industry, 0,
            "{slug} departments stay in its industry"
        );
    }

    // P1.2 / P2.2 / P3.2: every job is placed primary in its own department; the AHTAPol jobs
    // are described and active with one release each, the w2v jobs are drafts with none; the
    // tenant holds exactly its own jobs.
    let job_sets = [
        (
            "AHTAPol",
            ahtapol.tenant,
            "health-technology-assessment",
            "active",
            1_i64,
            vec![
                ("information_specialist", "evidence"),
                ("screening_reviewer", "evidence"),
                ("systematic_reviewer", "evidence"),
                ("health_economist", "health economics"),
                ("biostatistician", "health economics"),
                ("hta_analyst", "assessment"),
                ("report_author", "assessment"),
                ("guideline_methodologist", "guidelines"),
                ("terminology_curator", "guidelines"),
                ("research_lead", "assessment"),
                ("data_extractor", "evidence"),
                ("appraiser", "evidence"),
                ("legal_analyst", "assessment"),
                ("legal_governance_owner", "guidelines"),
            ],
        ),
        (
            "w2v",
            w2v.tenant,
            "media",
            "draft",
            0_i64,
            vec![
                ("media_producer", "production"),
                ("scriptwriter", "production"),
                ("narrator", "production"),
                ("video_editor", "production"),
                ("content_editor", "editorial"),
                ("transcript_editor", "editorial"),
                ("upload_manager", "distribution"),
                ("reviewer", "verification"),
                ("app_reviewer", "verification"),
                ("service_operator", "operations"),
            ],
        ),
    ];
    for (slug, tenant, industry_key, expected_status, expected_releases, jobs) in job_sets {
        let industry: Uuid =
            sqlx::query_scalar("SELECT id FROM industry WHERE tenant_id = $1 AND key = $2")
                .bind(tenant)
                .bind(industry_key)
                .fetch_one(&db.super_pool)
                .await
                .expect("job industry");
        for (key, department) in &jobs {
            let (status, job_industry): (String, Uuid) = sqlx::query_as(
                "SELECT status, industry_id FROM job_catalogue
                  WHERE tenant_id = $1 AND job_key = $2",
            )
            .bind(tenant)
            .bind(key)
            .fetch_one(&db.super_pool)
            .await
            .unwrap_or_else(|error| panic!("{slug} job {key}: {error}"));
            assert_eq!(
                status, expected_status,
                "{slug} job {key} has the seeded status"
            );
            assert_eq!(
                job_industry, industry,
                "{slug} job {key} sits in {industry_key}"
            );
            let job_id: Uuid = sqlx::query_scalar(
                "SELECT id FROM job_catalogue WHERE tenant_id = $1 AND job_key = $2",
            )
            .bind(tenant)
            .bind(key)
            .fetch_one(&db.super_pool)
            .await
            .expect("job id");
            let (placed_in, ordinal, primary): (String, i32, bool) = sqlx::query_as(
                "SELECT d.name, jd.ordinal, jd.is_primary
                   FROM job_department jd
                   JOIN department d ON d.id = jd.department_id AND d.tenant_id = jd.tenant_id
                  WHERE jd.tenant_id = $1 AND jd.job_id = $2",
            )
            .bind(tenant)
            .bind(job_id)
            .fetch_one(&db.super_pool)
            .await
            .unwrap_or_else(|error| panic!("{slug} job {key} placement: {error}"));
            assert_eq!(placed_in, *department, "{slug} job {key} placement");
            assert_eq!(ordinal, 1);
            assert!(primary, "{slug} job {key} has one primary placement");
            let releases: i64 = sqlx::query_scalar(
                "SELECT count(*) FROM job_release WHERE tenant_id = $1 AND job_id = $2",
            )
            .bind(tenant)
            .bind(job_id)
            .fetch_one(&db.super_pool)
            .await
            .expect("count job releases");
            assert_eq!(
                releases, expected_releases,
                "{slug} job {key} compiles the seeded release count"
            );
        }
        let jobs_total: i64 =
            sqlx::query_scalar("SELECT count(*) FROM job_catalogue WHERE tenant_id = $1")
                .bind(tenant)
                .fetch_one(&db.super_pool)
                .await
                .expect("count jobs");
        assert_eq!(
            jobs_total,
            jobs.len() as i64,
            "{slug} holds exactly its own jobs"
        );
    }

    // P3.1: a second run creates nothing and skips every row it already owns.
    let second = seed_organisation(&db.super_pool, Some("AHTAPol"))
        .await
        .expect("second AHTAPol seed");
    assert_eq!(second[0].1.created, 0, "a second run creates nothing");
    assert_eq!(second[0].1.skipped, 33);
    assert_eq!(second[0].1.updated, 0, "a second run upgrades nothing");
    assert_eq!(second[0].1.releases_published, 0);
    let second = seed_organisation(&db.super_pool, Some("w2v"))
        .await
        .expect("second w2v seed");
    assert_eq!(second[0].1.created, 0, "a second run creates nothing");
    assert_eq!(second[0].1.skipped, 16);
    assert_eq!(second[0].1.releases_published, 0);
}

// ── S21 step 11 (issue #697): the release compiles the knowledge layers (SPEC_V2 §4.1) ─────

#[allow(clippy::too_many_arguments)]
async fn set_layer(
    db: &support::TestDb,
    tenant: TenantId,
    level: &str,
    industry: Option<Uuid>,
    department: Option<Uuid>,
    job: Option<Uuid>,
    kind: &str,
    value: Option<serde_json::Value>,
    required: bool,
) {
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    conveyor_store::organisation::set_layer_tx(
        &mut tx,
        tenant,
        &conveyor_store::organisation::LayerSet {
            level: level.to_owned(),
            industry_id: industry,
            department_id: department,
            job_id: job,
            kind: kind.to_owned(),
            value,
            required,
        },
    )
    .await
    .expect("author the layer");
    tx.commit().await.expect("commit the layer");
}

async fn publish(
    db: &support::TestDb,
    tenant: TenantId,
    job: Uuid,
) -> Result<conveyor_store::organisation::ReleaseRow, OrganisationStoreError> {
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    match job_release_publish_tx(&mut tx, tenant, job).await {
        Ok(row) => {
            tx.commit().await.expect("commit the publish");
            Ok(row)
        }
        Err(error) => {
            tx.rollback().await.ok();
            Err(error)
        }
    }
}

/// A parented department pair: an archetype and one child the job is placed in.
async fn archetype_fixture(db: &support::TestDb, slug: &str) -> (TenantId, Uuid, Uuid, Uuid, Uuid) {
    let seeded = support::seed_tenant(&db.super_pool, slug).await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil tenant");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let industry = industry_create_tx(
        &mut tx,
        tenant,
        &NewIndustry {
            key: format!("ind-{slug}"),
            name: "Layer industry".to_owned(),
            meta: json!({}),
        },
    )
    .await
    .expect("industry");
    let archetype = department_create(
        &mut tx,
        tenant,
        &NewDepartment {
            name: "engineering-archetype",
            parent_id: None,
            industry_id: Some(industry.id),
            ordinal: Some(1),
            is_primary: false,
        },
    )
    .await
    .expect("archetype");
    let child = department_create(
        &mut tx,
        tenant,
        &NewDepartment {
            name: "delivery",
            parent_id: Some(archetype.id),
            industry_id: Some(industry.id),
            ordinal: Some(2),
            is_primary: true,
        },
    )
    .await
    .expect("child");
    let job = job_create_tx(
        &mut tx,
        tenant,
        &NewJob {
            job_key: format!("job_{}", slug.replace('-', "_")),
            industry_id: industry.id,
            family: "engineering".to_owned(),
            title: "Layer job".to_owned(),
            status: "active".to_owned(),
            definition: json!({"charter": "prove the layers"}),
            meta: json!({}),
            departments: vec![PlacementIn {
                department_id: child.id,
                ordinal: 1,
                is_primary: true,
            }],
        },
    )
    .await
    .expect("job");
    tx.commit().await.expect("commit fixture");
    (tenant, industry.id, archetype.id, child.id, job.id)
}

#[tokio::test]
async fn the_release_resolves_layers_in_declared_order() {
    let db = support::TestDb::fresh().await;
    let (tenant, industry, archetype, child, job) = archetype_fixture(&db, "layer-order").await;
    for (level, scope, value) in [
        ("base", None, "base-style"),
        ("industry", Some(industry), "industry-style"),
        ("department_archetype", Some(archetype), "archetype-style"),
        ("department", Some(child), "department-style"),
    ] {
        set_layer(
            &db,
            tenant,
            level,
            if level == "industry" { scope } else { None },
            if level.starts_with("department") {
                scope
            } else {
                None
            },
            None,
            "style",
            Some(json!(value)),
            false,
        )
        .await;
    }
    // A second kind set only at the industry layer keeps that layer's source.
    set_layer(
        &db,
        tenant,
        "industry",
        Some(industry),
        None,
        None,
        "tone",
        Some(json!("plain")),
        false,
    )
    .await;
    set_layer(
        &db,
        tenant,
        "job",
        None,
        None,
        Some(job),
        "style",
        Some(json!("job-style")),
        false,
    )
    .await;

    // A second write to the same (level, scope, kind) is the one row's version bump, not a
    // second row: the later value wins.
    set_layer(
        &db,
        tenant,
        "job",
        None,
        None,
        Some(job),
        "style",
        Some(json!("job-style-2")),
        false,
    )
    .await;

    let release = publish(&db, tenant, job).await.expect("publish");
    let layers = &release.release_snapshot["layers"];
    assert_eq!(layers["style"]["value"], json!("job-style-2"));
    assert_eq!(layers["style"]["level"], json!("job"));
    assert_eq!(layers["style"]["source"], json!("job_layer_order"));
    assert_eq!(
        layers["tone"]["level"],
        json!("industry"),
        "a kind the job does not set keeps its industry source: {layers}"
    );
    assert_eq!(layers["tone"]["source"], json!("ind-layer-order"));
}

#[tokio::test]
async fn required_only_tightens_downward() {
    let db = support::TestDb::fresh().await;
    let (tenant, industry, _archetype, child, job) = archetype_fixture(&db, "layer-required").await;
    set_layer(
        &db,
        tenant,
        "industry",
        Some(industry),
        None,
        None,
        "policy",
        Some(json!("industry-policy")),
        true,
    )
    .await;
    // A lower layer cannot loosen it: value overridden, required stays true.
    set_layer(
        &db,
        tenant,
        "department",
        None,
        Some(child),
        None,
        "policy",
        Some(json!("department-policy")),
        false,
    )
    .await;
    set_layer(
        &db,
        tenant,
        "job",
        None,
        None,
        Some(job),
        "extra",
        Some(json!("job-extra")),
        true,
    )
    .await;

    let release = publish(&db, tenant, job).await.expect("publish");
    let layers = &release.release_snapshot["layers"];
    assert_eq!(layers["policy"]["value"], json!("department-policy"));
    assert_eq!(
        layers["policy"]["required"],
        json!(true),
        "required is the OR over the path"
    );
    assert_eq!(layers["extra"]["required"], json!(true));
}

#[tokio::test]
async fn an_unresolved_required_kind_refuses_publish() {
    let db = support::TestDb::fresh().await;
    let (tenant, _industry, _archetype, child, job) =
        archetype_fixture(&db, "layer-not-ready").await;
    // A declaration with no value anywhere on the path.
    set_layer(
        &db,
        tenant,
        "department",
        None,
        Some(child),
        None,
        "compliance",
        None,
        true,
    )
    .await;
    match publish(&db, tenant, job).await {
        Err(OrganisationStoreError::LayerReleaseNotReady { kind, department }) => {
            assert_eq!(kind, "compliance");
            assert_eq!(department, "delivery");
        }
        other => panic!("expected LayerReleaseNotReady, got {other:?}"),
    }
    let releases: i64 =
        sqlx::query_scalar("SELECT count(*) FROM job_release WHERE tenant_id = $1 AND job_id = $2")
            .bind(tenant.as_uuid())
            .bind(job)
            .fetch_one(&db.super_pool)
            .await
            .expect("count releases");
    assert_eq!(releases, 0, "a refusal writes no release row");
}

#[tokio::test]
async fn sibling_departments_conflict_unless_the_job_resolves() {
    let db = support::TestDb::fresh().await;
    let org = org_fixture(&db, "layer-conflict").await;
    set_layer(
        &db,
        org.tenant,
        "department",
        None,
        Some(org.delivery),
        None,
        "region",
        Some(json!("eu")),
        false,
    )
    .await;
    set_layer(
        &db,
        org.tenant,
        "department",
        None,
        Some(org.verification),
        None,
        "region",
        Some(json!("us")),
        false,
    )
    .await;
    match publish(&db, org.tenant, org.job).await {
        Err(OrganisationStoreError::LayerDepartmentConflict { kind, departments }) => {
            assert_eq!(kind, "region");
            assert_eq!(
                departments,
                vec!["delivery".to_owned(), "verification".to_owned()]
            );
        }
        other => panic!("expected LayerDepartmentConflict, got {other:?}"),
    }

    // The job-layer row resolves it.
    set_layer(
        &db,
        org.tenant,
        "job",
        None,
        None,
        Some(org.job),
        "region",
        Some(json!("global")),
        false,
    )
    .await;
    let release = publish(&db, org.tenant, org.job).await.expect("publish");
    assert_eq!(
        release.release_snapshot["layers"]["region"]["value"],
        json!("global")
    );
    assert_eq!(
        release.release_snapshot["layers"]["region"]["level"],
        json!("job")
    );
}

#[tokio::test]
async fn two_identical_publishes_hash_identically() {
    let db = support::TestDb::fresh().await;
    let (tenant, industry, _archetype, child, job) = archetype_fixture(&db, "layer-hash").await;
    set_layer(
        &db,
        tenant,
        "industry",
        Some(industry),
        None,
        None,
        "style",
        Some(json!("industry-style")),
        true,
    )
    .await;
    set_layer(
        &db,
        tenant,
        "department",
        None,
        Some(child),
        None,
        "style",
        Some(json!("department-style")),
        false,
    )
    .await;
    let first = publish(&db, tenant, job).await.expect("first publish");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let second = compile_release_tx(&mut tx, tenant, job)
        .await
        .expect("compile");
    tx.commit().await.expect("commit");
    assert_eq!(first.release_hash, release_hash(&second));
    assert_eq!(
        first.release_snapshot["layers"], second["layers"],
        "the layer section is stable"
    );
}
