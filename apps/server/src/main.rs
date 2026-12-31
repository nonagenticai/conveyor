#![forbid(unsafe_code)]
//! Binary entry point: `serve | migrate | worker | admin`, plus `--print-openapi`.
//!
//! `--print-openapi` writes the merged document and exits BEFORE reading configuration or
//! touching a database (CONTRACT §16), which is why the parity tooling can run it in a bare
//! workspace. `--write-lock` / `--check-lock` wrap it with the served-spec lock.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use conveyor_actions::registry::assert_registry_consistent;
use conveyor_api::config::DatabaseConnection;
use conveyor_api::{AppState, Config, ConfigError, app, openapi};
use conveyor_store as store;
use sqlx::PgPool;
use tokio::net::TcpListener;
use uuid::Uuid;

use conveyor_server::{
    admin, andon_refresh, bus_relay, export, programme_export, record_worker, seed, session,
    shutdown, slot_sync_relay, snapshot, telemetry, worker,
};

#[derive(Debug, Parser)]
#[command(
    name = "conveyor",
    version,
    about = "conveyor — tenant-isolated board, governance and processes service"
)]
struct Cli {
    /// Print the merged OpenAPI document as JSON to stdout and exit.
    #[arg(long, global = true)]
    print_openapi: bool,

    /// Regenerate served-spec.lock.json from the current document (with --print-openapi).
    #[arg(long, global = true)]
    write_lock: bool,

    /// Exit 1 when the served document drifts from served-spec.lock.json.
    #[arg(long, global = true)]
    check_lock: bool,

    /// The lock file to write or check.
    #[arg(long, global = true, default_value = "served-spec.lock.json")]
    lock_path: PathBuf,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Serve HTTP. Never migrates implicitly (CONTRACT §10).
    Serve,
    /// Apply migrations as the schema owner, then re-apply the runtime grants.
    Migrate {
        /// Insert the dev tenants `dev-a`/`dev-b` with one user each, and their active
        /// app_licence rows. Refused unless APP_ENV is an explicit development/test value
        /// (`development`, `dev`, `test`, `local`); anything else, including `Production`, is
        /// treated as production.
        #[arg(long)]
        dev_seed: bool,
        /// Import the checked-in catalogue export (`seed/catalogue.json`) and the embedded
        /// benchmark suite (`seed/benchmark/verified50-v1.json`) into the target tenants:
        /// card types first, then the entries, then the suite, one transaction per tenant.
        #[arg(long)]
        seed: bool,
        /// The tenant to seed. Without it `--seed` imports into every active tenant.
        /// `--process-catalogue` and `--reconcile-process-catalogue` require it explicitly:
        /// there is no universal default catalogue.
        #[arg(long)]
        tenant: Option<String>,
        /// Install the default process catalogue (`seed/processes/**`) into ONE tenant.
        ///
        /// The catalogue is read at runtime from the first existing directory of
        /// `CONVEYOR_CATALOGUE_DIR`, `CONVEYOR_RECORD_ROOT/seed/processes`, `./seed/processes`,
        /// `/srv/repo/seed/processes`, then the crate-relative development/test fallback.
        ///
        /// ⛔ There is NO universal default. A tenant may run accounting, marketing, software
        /// development or project management with human members, so the catalogue is content a
        /// tenant CHOOSES — never something a new tenant is born with. It therefore requires an
        /// explicit `--tenant` and never rides `--seed`. Already-published workflows and processes
        /// are skipped; use `--reconcile-process-catalogue` to publish changed seed definitions.
        #[arg(long, requires = "tenant", conflicts_with = "seed")]
        process_catalogue: bool,
        /// Reconcile ONE tenant's published seed workflows and processes with the runtime
        /// catalogue (`seed/processes/**`): install missing rows, and publish one new version
        /// (retiring the prior one) when a seed-owned definition differs from the published one.
        /// Unchanged keys are untouched and a second run is a no-op; an unpublished draft in the
        /// way is refused.
        ///
        /// ⚠️ Destructive seed-owned overwrite: a tenant edit to a seed key is indistinguishable
        /// from a stale seed, so it is replaced by the seed definition (prior version retired).
        /// Tenant customization of seed keys is not preserved.
        #[arg(long, requires = "tenant", conflicts_with_all = ["seed", "process_catalogue", "reconcile_agent_models"])]
        reconcile_process_catalogue: bool,
        /// Install the `research` industry template (departments, jobs and the vacant
        /// legal-governance seat) from `seed/organisation.json` into ONE tenant — the
        /// installable research organisation (R1, conveyor#3423). Requires an explicit
        /// `--tenant` and never rides `--seed` for a tenant that does not own the industry;
        /// idempotent.
        #[arg(long, requires = "tenant", conflicts_with_all = ["seed", "process_catalogue", "reconcile_process_catalogue", "reconcile_agent_models", "legal_research_profile"])]
        research_organisation: bool,
        /// Install the `legal-research` profile (identity, version 1, active) into ONE tenant —
        /// the gated legal research profile (R7, conveyor#3423). Requires an explicit
        /// `--tenant`; idempotent. The canonical regulatory model is not created: the
        /// regulatory ADR and a seated legal-governance owner gate it.
        #[arg(long, requires = "tenant", conflicts_with_all = ["seed", "process_catalogue", "reconcile_process_catalogue", "reconcile_agent_models", "research_organisation", "research_profiles"])]
        legal_research_profile: bool,
        /// Install the three field research profiles (`business-research`, `ahtapol-hta`,
        /// `cs-research`) — identity, version 1, active when the tenant has a member — into
        /// ONE tenant (R9-A, conveyor#3423). Requires an explicit `--tenant`; idempotent.
        #[arg(long, requires = "tenant", conflicts_with_all = ["seed", "process_catalogue", "reconcile_process_catalogue", "reconcile_agent_models", "research_organisation", "legal_research_profile", "research_activation"])]
        research_profiles: bool,
        /// Activate one research consumer in ONE tenant (R12, conveyor#3423): install the
        /// research organisation template and the consumer's profile, create the starter
        /// research project pinned to the profile, its anchored protocol version 1 and the
        /// project's RACI `A` (the department-scoped `research_lead` seat, vacant by
        /// construction). Requires an explicit `--tenant` and `--research-consumer <key>`;
        /// idempotent.
        #[arg(long, requires = "tenant", conflicts_with_all = ["seed", "process_catalogue", "reconcile_process_catalogue", "reconcile_agent_models", "research_organisation", "legal_research_profile", "research_profiles"])]
        research_activation: bool,
        /// The research consumer `--research-activation` installs: `business`, `ahtapol`, `cs`
        /// or `legal`.
        #[arg(long, value_name = "KEY", requires = "research_activation")]
        research_consumer: Option<String>,
        /// Register the DB-backed test tenant from a runtime fixture document (ordinary rows,
        /// full runtime catalogue import, no compiled-in seed). Refused unless APP_ENV is an
        /// explicit development/test value.
        #[arg(long, value_name = "PATH")]
        test_tenant: Option<PathBuf>,
        /// Explicitly rewrite capability_agent.model_ref rows that name an unserved alias to
        /// `local-llm` for ONE tenant. Never runs automatically.
        #[arg(long, requires = "tenant", conflicts_with_all = ["seed", "process_catalogue"])]
        reconcile_agent_models: bool,
        /// Backfill/reconcile the nine ADM phase nodes (Preliminary + A-H) for every
        /// architecture-governed project in ONE tenant (project_type_code = 'architecture' or a
        /// valid meta.adm_phase). Idempotent; writes only phase nodes, never a live state on
        /// its own (the operator runs it explicitly).
        #[arg(long, requires = "tenant", conflicts_with_all = ["seed", "process_catalogue"])]
        reconcile_adm_phases: bool,
    },
    /// Run the job poller: schedules, claims, fenced finishes (S02b).
    Worker,
    /// Run the record snapshot worker: refresh the served standards record from the store.
    ///
    /// Claims the durable `record_refresh` outbox that a record-changing mutation writes, runs
    /// the live pipeline (`conveyor snapshot` + `scripts/publish-record.py`) and writes
    /// `record_snapshot` at the claimed version (#1212). One long-running process, never a timer.
    RecordWorker {
        /// The repository root carrying `scripts/`, `seed/` and `docs/evidence/`.
        /// Defaults to `CONVEYOR_RECORD_ROOT`, then the current directory.
        #[arg(long)]
        root: Option<PathBuf>,
    },
    /// Write the public design-site snapshot for one tenant (read-only).
    ///
    /// Deterministic JSON + `snapshot.js` under `--out`; no secret value, email or key id is
    /// ever selected. `--generated-at` pins the timestamp so a re-run is byte-identical.
    Snapshot {
        /// The tenant slug to snapshot. Required unless `--manifest-only` rehashes an
        /// already-written pack.
        #[arg(long, required_unless_present = "manifest_only")]
        tenant: Option<String>,
        /// The output directory. Defaults to `docs/design/data`; `--manifest-only` requires it.
        #[arg(long)]
        out: Option<PathBuf>,
        /// Also render every published platform output into this directory
        /// (`docs/design/docs`). Absent means the data snapshot only.
        #[arg(long)]
        outputs_dir: Option<PathBuf>,
        /// A fixed RFC 3339 timestamp (byte-identical re-runs). Defaults to now.
        #[arg(long)]
        generated_at: Option<String>,
        /// Optional issue registry input; absent publishes an empty registry.
        #[arg(long)]
        issues: Option<PathBuf>,
        /// The committed rework register (`schema: "conveyor-rework/v1"`).
        ///
        /// When given, the pack carries a `rework` section and writes `rework.json`; without it
        /// the snapshot is byte-for-byte what it was before the section existed.
        #[arg(long)]
        conformance: Option<PathBuf>,
        /// The feedback surface linked from every studio page.
        #[arg(long, default_value = conveyor_server::snapshot::DEFAULT_FEEDBACK_URL)]
        feedback_url: String,
        /// The read-only database URL. Defaults to `DATABASE_URL`.
        #[arg(long)]
        database_url: Option<String>,
        /// The commit the published pack describes. Defaults to `git rev-parse HEAD` in the
        /// working directory; a pod has no checkout, so a publish passes it explicitly.
        #[arg(long)]
        git_sha: Option<String>,
        /// Rehash an already-written pack directory and rewrite its manifest; nothing else is
        /// regenerated. Requires `--out`.
        #[arg(long)]
        manifest_only: bool,
        /// When the producing image was built (RFC 3339). Defaults to `CONVEYOR_BUILD_TIME`;
        /// absent stamps the snapshot `unknown` and the page shows no staleness (#867).
        #[arg(long)]
        build_time: Option<String>,
    },
    /// Administrative operations (S14; S04 owns the action-registry commands).
    Admin {
        #[command(subcommand)]
        command: AdminCommand,
    },
    /// Export the published programme outputs as Markdown for the public repository.
    Programme {
        #[command(subcommand)]
        command: ProgrammeCommand,
    },
    /// Mint the session's machine-channel credential (an opaque licence bearer).
    Auth {
        #[command(subcommand)]
        command: AuthCommand,
    },
}

impl Command {
    /// The command's log destination kind (#3009).
    fn kind(&self) -> telemetry::CommandKind {
        match self {
            Command::Serve => telemetry::CommandKind::Serve,
            Command::Migrate { .. } => telemetry::CommandKind::Migrate,
            Command::Worker => telemetry::CommandKind::Worker,
            Command::RecordWorker { .. } => telemetry::CommandKind::RecordWorker,
            Command::Snapshot { .. } => telemetry::CommandKind::Snapshot,
            Command::Admin { .. } => telemetry::CommandKind::Admin,
            Command::Programme { .. } => telemetry::CommandKind::Programme,
            Command::Auth { .. } => telemetry::CommandKind::Auth,
        }
    }
}

/// `conveyor programme …` — the public programme tree.
#[derive(Debug, Subcommand)]
enum ProgrammeCommand {
    /// Render the published set to `programme/` (one-way; never merges).
    Export {
        /// The tenant slug whose published rows are exported.
        #[arg(long)]
        tenant: String,
        /// A directory to write, or `-`/`json` for one JSON document on stdout.
        #[arg(long)]
        out: Option<String>,
        /// Compare the tree under this root instead of writing.
        #[arg(long)]
        check: Option<PathBuf>,
        /// The read-only database URL. Defaults to `DATABASE_URL`.
        #[arg(long)]
        database_url: Option<String>,
    },
}

/// `conveyor auth …` — the session's machine channel (#760).
#[derive(Debug, Subcommand)]
enum AuthCommand {
    /// Mint (or reuse) an opaque licence bearer for a tenant and cache it owner-only.
    Token {
        /// The tenant slug.
        #[arg(long)]
        tenant: String,
        /// Days until the minted token expires.
        #[arg(long, default_value_t = session::DEFAULT_EXPIRES_DAYS)]
        expires_days: u32,
        /// Where to write the cache. Defaults to `~/.conveyor/<tenant>.token`.
        #[arg(long)]
        out: Option<PathBuf>,
        /// Mint even when the cached token is still fresh.
        #[arg(long)]
        force: bool,
    },
}

/// The operator's feedback commands (#842). The read walks tenants and scopes each one in turn;
/// the triage records the operator's `app_user` on the row.
#[derive(Debug, Subcommand)]
enum FeedbackCommand {
    /// List every tenant's feedback, newest first.
    List {
        /// Only this tenant slug.
        #[arg(long)]
        tenant: Option<String>,
        /// Only this status (`open | triaged | accepted | declined | duplicate`).
        #[arg(long)]
        status: Option<String>,
        /// The page size per tenant (default 50, capped at 200).
        #[arg(long, default_value_t = 50)]
        limit: i64,
        /// Print JSON instead of the table.
        #[arg(long)]
        json: bool,
    },
    /// Move one row's status and record the operator.
    Triage {
        /// The tenant slug the row belongs to.
        #[arg(long)]
        tenant: String,
        /// The row id.
        #[arg(long)]
        id: Uuid,
        /// `triaged | accepted | declined | duplicate`.
        #[arg(long)]
        status: String,
        /// The operator's note.
        #[arg(long)]
        note: Option<String>,
        /// The operator's email; the decision records that `app_user`.
        #[arg(long)]
        by: String,
    },
}

#[derive(Debug, Subcommand)]
enum AdminCommand {
    /// Action-registry operations.
    Actions {
        #[command(subcommand)]
        command: ActionsCommand,
    },
    /// The platform operator's cross-tenant feedback view and triage (#842).
    Feedback {
        #[command(subcommand)]
        command: FeedbackCommand,
    },
    /// Write a board-export/v1 fixture from a seed. Touches no database.
    Fixture {
        #[command(subcommand)]
        command: FixtureCommand,
    },
    /// Replay a board-export/v1 document through the real actions.
    Import {
        #[command(subcommand)]
        command: ImportCommand,
    },
    /// Re-read a board as board-export/v1.
    Export {
        #[command(subcommand)]
        command: ExportCommand,
    },
    /// Compare two board-export/v1 documents; non-zero exit on any content delta.
    Diff {
        #[command(subcommand)]
        command: DiffCommand,
    },
    /// Compare two JSONL traces: exit 0 identical, 1 delta, 2 unparseable. Touches no database.
    TraceDiff {
        /// The old (recorded) trace file. Required unless `--expect` is given.
        #[arg(long, required_unless_present = "expect", conflicts_with = "expect")]
        old: Option<PathBuf>,
        /// The new (exported) trace file.
        #[arg(long)]
        new: PathBuf,
        /// A reviewed expectation (`fixtures/<x>.expected.json`) — the ordered effect path a human
        /// read out of the recording. Replaces `--old`; shares the migration comparison.
        #[arg(long)]
        expect: Option<PathBuf>,
        /// The recorded flow snapshot (`workflow_entity` id/name/versionId/nodes).
        ///
        /// With this flag `--old` is a raw recorded flow execution (`execution_data.data`) and is
        /// projected into a trace first; without it `--old` is JSONL, like `--new`.
        #[arg(long, requires = "old")]
        old_workflow: Option<PathBuf>,
    },
    /// Export a PROCESS run's `run_step` trace, or diff it against a reviewed expectation.
    /// Exit 0 recorded/identical, 1 delta, 2 unreadable. S13's trace gate.
    ProcessTraceDiff {
        /// The process run id.
        #[arg(long)]
        run: Uuid,
        /// The tenant slug the run belongs to.
        #[arg(long)]
        tenant: String,
        /// The reviewed expectation file (`--write` records one).
        #[arg(long, conflicts_with = "write")]
        expect: Option<PathBuf>,
        /// Write the exported trace here (recording mode).
        #[arg(long, conflicts_with = "expect")]
        write: Option<PathBuf>,
    },
    /// Report, for every enabled tool binding of a tenant, the KIND of secret it names and whether
    /// a call would send it (read-only; calls nothing; never prints a secret).
    BindingCredentials {
        /// The tenant slug.
        #[arg(long)]
        tenant: String,
    },
    /// Seed the canonical `media_discovery` BYO row and `media_discovery.token` from each
    /// tenant's existing sealed `licence.token` (idempotent; never prints a token).
    MediaDiscoveryBackfill {
        /// Report what would change without writing any row, secret or audit event.
        #[arg(long)]
        dry_run: bool,
    },
    /// Seal a tenant's BYO token for an upstream service (`laya`, `inference`, `speech`, `strata`,
    /// `lean4`, `image_gen`, `tts`, `asr`, `vlm`, `ocr`). Never prints it.
    UpstreamToken {
        /// The tenant slug.
        #[arg(long)]
        tenant: String,
        /// The service whose bearer this token is (`laya`, `inference`, `speech`, `strata`,
        /// `lean4`, `image_gen`, `tts`, `asr`, `vlm`, `ocr`).
        #[arg(long, value_enum)]
        service: admin::upstream_tokens::UpstreamService,
        /// Mint the token through the licences API (the tenant's per-app licence).
        #[arg(
            long,
            conflicts_with = "token_stdin",
            required_unless_present = "token_stdin"
        )]
        mint: bool,
        /// Read the tenant's own token (BYO) from stdin.
        #[arg(long, conflicts_with = "mint", required_unless_present = "mint")]
        token_stdin: bool,
    },
    /// Invoke one action through the same engine as `POST /api/actions/<name>/invocations`.
    Action {
        #[command(subcommand)]
        command: ActionCommand,
    },
    /// Intake a GitHub issue as a card on a project's board.
    Intake {
        /// The tenant slug.
        #[arg(long)]
        tenant: String,
        /// The project key (`T0`, `S00`, …).
        #[arg(long)]
        project: String,
        /// The GitHub issue number.
        #[arg(long)]
        issue: i64,
        /// The card name (the issue title).
        #[arg(long)]
        title: String,
        /// The card type's stable code.
        #[arg(long = "card-type")]
        card_type: String,
        /// The process key recorded in the card meta.
        #[arg(long = "process-key")]
        process_key: Option<String>,
        /// The plan path recorded in the card meta.
        #[arg(long)]
        plan: Option<String>,
    },
    /// Archive the retired plan-seed cards. Idempotent and tenant-scoped.
    RetirePlanSeed {
        /// The tenant slug.
        #[arg(long)]
        tenant: String,
    },
    /// Create or converge a fresh tenant and install its content (S14 P5).
    ///
    /// Idempotent: the tenant is resolved by slug (or the given id), `platform::create`
    /// converges, the catalogue and process catalogue create nothing on a second run, and each
    /// schedule is upserted by `(kind, name)`. Content is installed through the real action
    /// engine.
    Install {
        /// The canonical tenant slug.
        #[arg(long)]
        tenant: String,
        /// The tenant's display name.
        #[arg(long)]
        name: String,
        /// The first admin's verified email (the identity they sign in with).
        #[arg(long = "admin-email")]
        admin_email: String,
        /// The first admin's display name.
        #[arg(long = "admin-name")]
        admin_name: String,
        /// Adopt this tenant id instead of resolving by slug / minting one.
        #[arg(long = "tenant-id")]
        tenant_id: Option<Uuid>,
        /// The install manifest (default `seed/tenant-install.json`).
        #[arg(long)]
        manifest: Option<PathBuf>,
    },
    /// Provision (or converge) one tenant: tenant row, default portfolio, nine capability
    /// domains, starter capability set, active licence, site slug and optional sealed licence
    /// bearer (#2377 U2). Idempotent; shared by tenants C, A and B.
    Provision {
        /// The canonical tenant slug (`commonpractice`, `merqi`, `raisemyticket`).
        #[arg(long)]
        tenant: String,
        /// The tenant's display name (defaults to the preset for a known slug).
        #[arg(long)]
        name: Option<String>,
        /// The website site slug (defaults to the preset for a known slug).
        #[arg(long = "site-slug")]
        site_slug: Option<String>,
        /// The first admin's verified email.
        #[arg(long = "admin-email")]
        admin_email: String,
        /// The first admin's display name.
        #[arg(long = "admin-name")]
        admin_name: String,
        /// Adopt this tenant id instead of resolving by slug / minting one.
        #[arg(long = "tenant-id")]
        tenant_id: Option<Uuid>,
        /// Read the licence bearer from stdin and seal it as `licence.token`.
        #[arg(long = "licence-token-stdin")]
        licence_token_stdin: bool,
    },
    /// Seal every pre-`0014` plaintext webhook signing secret under the tenant KEK. Idempotent.
    ResealWebhooks,
    /// Provision the machine principal a licence bearer resolves to (#760).
    MachinePrincipal {
        #[command(subcommand)]
        command: MachinePrincipalCommand,
    },
}

/// `conveyor admin machine-principal …` — the row a licence bearer resolves to (#760).
#[derive(Debug, Subcommand)]
enum MachinePrincipalCommand {
    /// Create or verify the `app_user` row and membership for a live token's subject.
    Ensure {
        /// The tenant slug.
        #[arg(long)]
        tenant: String,
        /// The token file: the `conveyor auth token` cache, or a bare token.
        #[arg(long)]
        token_file: PathBuf,
        /// The machine principal's kind: `service` (the default on creation) or `agent`.
        ///
        /// #1859: `agent` makes an agent-kind licence principal, whose gate decisions record
        /// `decided_by_kind = 'agent'`. On an existing machine row an explicit kind converges
        /// it; a person's row is refused either way.
        #[arg(
            long,
            value_parser = clap::builder::PossibleValuesParser::new(["service", "agent"])
        )]
        kind: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
enum ActionCommand {
    /// Invoke one internal action as the tenant's service actor, or as the member `--actor-id`
    /// names.
    Invoke {
        /// The tenant slug.
        #[arg(long)]
        tenant: String,
        /// The action name (`cards.create`, `process_runs.start`, …).
        #[arg(long)]
        name: String,
        /// A file holding `{"input": …}` or the bare input document.
        #[arg(long)]
        input: PathBuf,
        /// The approved approval a destructive action names (#282).
        ///
        /// The id is a property of the CALL, not of the payload: no action input carries one, so
        /// without this flag a destructive invoke from the CLI could never satisfy its gate.
        #[arg(long)]
        approval_id: Option<uuid::Uuid>,
        /// The caller's `Idempotency-Key` (CONTRACT §5). It is a property of the CALL: the
        /// engine claims it for the mutation and forwards it to a declared external destination
        /// that demands one (the coding service).
        #[arg(long = "idempotency-key")]
        idempotency_key: Option<String>,
        /// Act as this active member instead of the tenant's first active member.
        ///
        /// A governance act must be performed by a DISTINCT approver, and the tenant carries a
        /// `conveyor-approver` for exactly that (#511). The id is validated against the tenant's
        /// membership; a stranger is refused, never attributed.
        #[arg(long = "actor-id")]
        actor_id: Option<uuid::Uuid>,
        /// The row version the call is made against (`If-Match`), for the actions that require
        /// one. Without it those actions answer 412, which is exactly what the engine should do.
        #[arg(long = "if-match")]
        if_match: Option<i64>,
    },
}

#[derive(Debug, Subcommand)]
enum FixtureCommand {
    /// `conveyor admin fixture board --cards 20 --lists 5 --seed 7 --out …`
    Board {
        /// Live cards to emit.
        #[arg(long, default_value_t = 20)]
        cards: usize,
        /// Lanes to emit; at least the template's five.
        #[arg(long, default_value_t = 5)]
        lists: usize,
        /// Comments distributed over the cards.
        #[arg(long, default_value_t = 0)]
        comments: usize,
        /// Checklist items distributed over the cards.
        #[arg(long, default_value_t = 0)]
        tasks: usize,
        /// Board fields; every card gets a value for each.
        #[arg(long, default_value_t = 0)]
        fields: usize,
        /// The deterministic seed.
        #[arg(long, default_value_t = 0)]
        seed: u64,
        /// Also write the document here (the document is always printed to stdout).
        #[arg(long)]
        out: Option<PathBuf>,
    },
}

#[derive(Debug, Subcommand)]
enum ImportCommand {
    /// `conveyor admin import board --file F --tenant <tenant uuid>`
    Board {
        /// The board-export/v1 document.
        #[arg(long)]
        file: PathBuf,
        /// The tenant UUID (the tenant table has no RLS).
        #[arg(long)]
        tenant: uuid::Uuid,
    },
}

#[derive(Debug, Subcommand)]
enum ExportCommand {
    /// `conveyor admin export board --board <board uuid>`
    Board {
        /// The board id.
        #[arg(long)]
        board: uuid::Uuid,
    },
}

#[derive(Debug, Subcommand)]
enum DiffCommand {
    /// `conveyor admin diff board a.json b.json`
    Board {
        /// The left document (the fixture).
        left: PathBuf,
        /// The right document (the re-export).
        right: PathBuf,
    },
}

#[derive(Debug, Subcommand)]
enum ActionsCommand {
    /// Ingest a service's openapi.json. Exit 2 when a refresh is breaking.
    Ingest {
        /// The service document.
        #[arg(long)]
        file: PathBuf,
        /// The service key (`fixtures`).
        #[arg(long)]
        service: String,
        /// The tenant slug whose registry is written.
        #[arg(long)]
        tenant: String,
        /// Approve a breaking refresh instead of writing it unapproved.
        #[arg(long)]
        approve: bool,
    },
    /// Approve one ingested spec version.
    Approve {
        /// `<resource>.<verb>`.
        name: String,
        /// The spec version to enable.
        #[arg(long)]
        version: i32,
        /// The tenant slug.
        #[arg(long)]
        tenant: String,
    },
    /// Print the compiled action registry. No database, no configuration.
    ///
    /// This is the coverage gate's source of truth: `docs/design/data/actions.json` is this
    /// command's output, and `crates/actions/tests/registry.rs` fails when it drifts from the
    /// compiled registry. A source grep cannot see specs built by a helper (`chat_spec`), so
    /// the gate reads this dump, never the source.
    Dump {
        /// Emit one JSON document (`{"version":1,"actions":[…]}`) instead of one name per line.
        #[arg(long)]
        json: bool,
        /// Also write the document here.
        #[arg(long)]
        out: Option<PathBuf>,
    },
}

#[derive(Debug, thiserror::Error)]
enum RunError {
    #[error("config: {0}")]
    Config(#[from] ConfigError),
    #[error("database: {0}")]
    Database(#[from] sqlx::Error),
    #[error("migrate: {0}")]
    Migrate(#[from] store::StoreMigrateError),
    #[error("seed: {0}")]
    Seed(#[from] seed::SeedError),
    #[error("state: {0}")]
    State(#[from] conveyor_api::state::AppStateError),
    #[error("worker: {0}")]
    Worker(#[from] worker::WorkerError),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("registry: {0}")]
    Registry(#[from] conveyor_actions::RegistryError),
    #[error("ingest: {0}")]
    Ingest(#[from] conveyor_actions::ingest::IngestError),
    #[error("{0}")]
    Refused(String),
    #[error("export: {0}")]
    Export(#[from] export::ExportError),
    #[error("programme export: {0}")]
    ProgrammeExport(#[from] programme_export::ExportError),
    #[error("snapshot: {0}")]
    Snapshot(#[from] snapshot::SnapshotError),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    /// A documented non-zero exit that is not a failure of the process (ingest: 2).
    #[error("{1}")]
    Exit(u8, String),
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    if cli.print_openapi {
        return print_openapi_document(&cli);
    }
    // #3009: one-shot CLI commands log to stderr so stdout stays one JSON document; the
    // long-running server and workers keep their JSON logs on stdout.
    let command = cli.command.unwrap_or(Command::Serve);
    telemetry::init_tracing_for(telemetry::log_stream_for(command.kind()));
    // #2377: the worker's job dispatch future chains `process.step` -> `execute_step` -> `invoke`
    // -> `precheck` and the action handlers; in a debug build that chain's stack frames exceed
    // tokio's 2 MiB default worker stack (the `web` CI job's worker died with "has overflowed its
    // stack" on the first `cards.move` process step). The integration tests already run the
    // registry-wide future on an explicit 64 MiB thread for the same reason. Give every runtime
    // worker the headroom; the stack is virtual memory until a frame uses it.
    const WORKER_STACK_BYTES: usize = 16 * 1024 * 1024;
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_stack_size(WORKER_STACK_BYTES)
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("error: cannot start the async runtime: {error}");
            return ExitCode::FAILURE;
        }
    };
    match runtime.block_on(run(command)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(RunError::Exit(code, message)) => {
            eprintln!("error: {message}");
            ExitCode::from(code)
        }
        Err(error) => {
            // Also to stderr, not only tracing: a startup refusal must be visible even when
            // the log subscriber is not configured.
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn print_openapi_document(cli: &Cli) -> ExitCode {
    let value = openapi();
    if cli.write_lock {
        let lock = conveyor_actions::lock::build(&value);
        if let Err(error) = conveyor_actions::lock::write(&cli.lock_path, &lock) {
            eprintln!("error: cannot write {}: {error}", cli.lock_path.display());
            return ExitCode::FAILURE;
        }
        eprintln!(
            "wrote {} ({} operations)",
            cli.lock_path.display(),
            lock.operations.len()
        );
    }
    if cli.check_lock {
        match conveyor_actions::lock::check(&value, &cli.lock_path) {
            Ok(_) => eprintln!("lock OK: {}", cli.lock_path.display()),
            Err(error) => {
                eprintln!("error: {error}");
                return ExitCode::FAILURE;
            }
        }
    }
    match serde_json::to_string_pretty(&value) {
        Ok(json) => {
            println!("{json}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: cannot serialise OpenAPI: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn run(command: Command) -> Result<(), RunError> {
    match command {
        Command::Serve => serve().await,
        Command::Migrate {
            dev_seed,
            seed: seed_catalogue,
            tenant,
            process_catalogue,
            reconcile_process_catalogue,
            research_organisation,
            legal_research_profile,
            research_profiles,
            research_activation,
            research_consumer,
            test_tenant,
            reconcile_agent_models,
            reconcile_adm_phases,
        } => {
            migrate(
                dev_seed,
                seed_catalogue,
                tenant,
                process_catalogue,
                reconcile_process_catalogue,
                research_organisation,
                legal_research_profile,
                research_profiles,
                research_activation,
                research_consumer,
                test_tenant,
                reconcile_agent_models,
                reconcile_adm_phases,
            )
            .await
        }
        Command::Worker => worker().await,
        Command::RecordWorker { root } => record_worker(root).await,
        Command::Auth { command } => auth(command).await,
        Command::Snapshot {
            tenant,
            out,
            outputs_dir,
            generated_at,
            issues,
            conformance,
            feedback_url,
            database_url,
            git_sha,
            manifest_only,
            build_time,
        } => {
            if manifest_only && out.is_none() {
                return Err(RunError::Refused(
                    "--manifest-only requires --out".to_owned(),
                ));
            }
            let report = snapshot::run(snapshot::SnapshotArgs {
                tenant: tenant.unwrap_or_default(),
                out: out.unwrap_or_else(|| PathBuf::from("docs/design/data")),
                outputs_dir,
                generated_at,
                issues: issues.unwrap_or_default(),
                conformance,
                feedback_url,
                database_url,
                git_sha,
                manifest_only,
                build_time: build_time.or_else(|| std::env::var("CONVEYOR_BUILD_TIME").ok()),
            })
            .await?;
            tracing::info!(
                tenant = %report.tenant,
                out = %report.out.display(),
                files = report.files.len(),
                generated_at = %report.generated_at,
                manifest_sha256 = %report.manifest_sha256,
                "snapshot written"
            );
            Ok(())
        }
        Command::Admin { command } => admin(command).await,
        Command::Programme { command } => match command {
            ProgrammeCommand::Export {
                tenant,
                out,
                check,
                database_url,
            } => {
                let report = programme_export::run(programme_export::ExportArgs {
                    tenant,
                    out,
                    check,
                    database_url,
                })
                .await?;
                tracing::info!(
                    tenant = %report.tenant,
                    files = report.files.len(),
                    generated_at = %report.generated_at,
                    "programme exported"
                );
                Ok(())
            }
        },
    }
}

/// Serve. The registry is asserted BEFORE any connection is opened, so a duplicate, a
/// collision or a handler-less action exits 1 without a database and **before bind**.
async fn serve() -> Result<(), RunError> {
    assert_registry_consistent()?;
    let config = Config::from_env()?;
    // BEFORE opening a connection: a non-development APP_ENV with CONVEYOR_DEV_AUTH=1 must
    // exit non-zero without depending on a reachable database. `Config` normalises APP_ENV
    // (trim + ASCII lowercase) and `is_production` is a fail-closed allowlist.
    config.validate_auth()?;
    let bind_addr = config.bind_addr;
    let dev_auth = config.auth.dev_auth;

    let state = AppState::connect(config).await?;
    // A database that names an action this binary cannot execute is a boot failure, not a
    // runtime 500 on the first call. Still before bind.
    assert_db_registry(&state.pool).await?;
    // The outbox relay is SPAWNED, never awaited: a Redis that is down is logged and retried in
    // the background and must not delay the listener below. It shares the pool and the SSE
    // doorbell (`state.listen`), so there is one LISTEN connection and one set of cursors.
    bus_relay::spawn(state.pool.clone(), state.listen.subscribe());
    // The provider-slot sync drainer is also SPAWNED: endpoint saves/deletes enqueue the
    // `slot_sync_outbox` row in their own transaction, and this task pushes pending rows to
    // strata on a short cadence (DB row claims + owner advisory locks make it replica-safe).
    slot_sync_relay::spawn(state.pool.clone());
    // The per-tenant gauges are refreshed beside the listener, so a scrape never waits for them.
    andon_refresh::spawn(state.metrics.clone(), state.pool.clone());
    let listener = TcpListener::bind(bind_addr).await?;
    tracing::info!(addr = %listener.local_addr()?, dev_auth, "listening");
    axum::serve(listener, app(state))
        .with_graceful_shutdown(shutdown::signal())
        .await?;
    Ok(())
}

/// Every approved `action_registry` row is either a compiled action or a valid imported
/// contract (S04 P1.1). The rule lives in `conveyor_actions::resolve` so the same model that
/// invokes an imported action also describes what boot accepts.
async fn assert_db_registry(pool: &PgPool) -> Result<(), RunError> {
    conveyor_actions::resolve::assert_boot_registry(pool)
        .await
        .map_err(RunError::Refused)
}
async fn worker() -> Result<(), RunError> {
    assert_registry_consistent()?;
    let config = Config::from_env()?;
    // The worker authenticates nobody, so it does not apply the serving auth rules; it does
    // need the database and (for licence.sync) LICENCES_BASE_URL.
    let runtime = worker::Worker::connect(config).await?;
    // The bus consumer is the fast path for a `process.step`; the job arm inside `run` is the
    // fallback that a Redis loss cannot stop (CONTRACT §7: the bus is a nudge, never the record).
    // Both limbs call the same idempotent `execute_step`, and the consumer shares this pool.
    worker::spawn_bus_consumer(runtime.pool().clone(), runtime.app_key().to_owned());
    runtime.run().await?;
    Ok(())
}

/// The record worker (#1212): the durable outbox is the event, the loop is the process.
///
/// The root is validated before the first pass, so a Deployment that mounted nothing fails at
/// start with the missing file named rather than dead-lettering every tenant's refresh.
async fn record_worker(root: Option<PathBuf>) -> Result<(), RunError> {
    let config = Config::from_env()?;
    let pool =
        record_worker::connect_pool(config.database_url_for(DatabaseConnection::Runtime)?).await?;
    let root = root
        .or_else(|| std::env::var_os("CONVEYOR_RECORD_ROOT").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."));
    let root = root.canonicalize().map_err(|error| {
        RunError::Refused(format!(
            "the record worker root {} is not readable: {error}",
            root.display()
        ))
    })?;
    for required in [
        "scripts/publish-record.py",
        "scripts/generate-standards.py",
        "scripts/compose-artefact-bodies.py",
        "seed/output-standard.json",
        "seed/programme.json",
        "docs/evidence/conformance-gap-register.json",
    ] {
        if !root.join(required).is_file() {
            return Err(RunError::Refused(format!(
                "the record worker root {} has no {required}; it must be a checkout of this \
                 repository or a tree that carries the pipeline's inputs",
                root.display()
            )));
        }
    }
    let generate = record_worker::generator(root, Some(config.database_url.clone()));
    tracing::info!("record worker started; polling the refresh outbox");
    tokio::select! {
        () = store::record::run_forever(&pool, generate) => {},
        () = shutdown::signal() => {},
    }
    pool.close().await;
    tracing::info!("record worker stopped");
    Ok(())
}

// The CLI's migrate mode carries one flag per maintenance import; each is an independent
// command-line switch (the research imports plus the agent-model and ADM phase backfills).
#[allow(clippy::too_many_arguments)]
async fn migrate(
    dev_seed: bool,
    seed_catalogue: bool,
    tenant: Option<String>,
    process_catalogue: bool,
    reconcile_process_catalogue: bool,
    research_organisation: bool,
    legal_research_profile: bool,
    research_profiles: bool,
    research_activation: bool,
    research_consumer: Option<String>,
    test_tenant: Option<PathBuf>,
    reconcile_agent_models: bool,
    reconcile_adm_phases: bool,
) -> Result<(), RunError> {
    // A lone `--tenant` is a usage error: it names a target for one of the imports.
    if tenant.is_some()
        && !seed_catalogue
        && !process_catalogue
        && !reconcile_process_catalogue
        && !research_organisation
        && !legal_research_profile
        && !research_profiles
        && !research_activation
        && !reconcile_agent_models
        && !reconcile_adm_phases
    {
        return Err(RunError::Refused(
            "--tenant requires --seed, --process-catalogue, --reconcile-process-catalogue, \
             --research-organisation, --legal-research-profile, --research-profiles, \
             --research-activation, --reconcile-agent-models or --reconcile-adm-phases"
                .into(),
        ));
    }
    let config = Config::from_env()?;
    // Fail closed: only an explicit development/test APP_ENV may seed. The helper is the
    // same allowlist the serving auth check uses, applied to the already-normalised value.
    if (dev_seed || test_tenant.is_some()) && !conveyor_auth::is_development_env(&config.app_env) {
        return Err(RunError::Refused(
            "migrate --dev-seed/--test-tenant is refused unless APP_ENV is a development/test value \
             (development, dev, test, local)"
                .into(),
        ));
    }
    // The migrator takes a SESSION advisory lock: it must bypass pgbouncer.
    let pool = store::connect(config.database_url_for(DatabaseConnection::Migrate)?).await?;
    store::migrate(&pool).await?;
    tracing::info!(
        migrations = store::MIGRATOR.iter().count(),
        "migrations applied and runtime grants re-applied"
    );
    if dev_seed {
        seed::dev(&pool).await?;
        tracing::info!("dev tenants dev-a and dev-b seeded");
    }
    if let Some(path) = test_tenant.as_deref() {
        let counts = seed::register_test_tenant(&pool, path)
            .await
            .map_err(seed::SeedError::from)?;
        tracing::info!(
            tenant_id = %counts.tenant_id,
            created = counts.created,
            existing = counts.existing,
            updated = counts.updated,
            "DB-registered test tenant fixture applied"
        );
    }
    // Every active tenant gets its maintenance schedule rows (idempotent). This runs after
    // the dev seed so a freshly seeded tenant is covered in the same command.
    let schedules = store::seed_defaults(&pool).await?;
    tracing::info!(inserted = schedules, "maintenance schedules ensured");
    // The full catalogue import runs after every other seed, so a tenant created by
    // `--dev-seed` in this same command is a valid target. Unlike `--dev-seed` it is not
    // environment-gated: the export is the production vocabulary.
    if seed_catalogue {
        let counts = seed::seed_catalogue(&pool, tenant.as_deref()).await?;
        for (slug, counts) in counts {
            tracing::info!(
                tenant = %slug,
                created = counts.created,
                updated = counts.updated,
                skipped = counts.skipped,
                "catalogue seeded"
            );
        }
        // S17's benchmark suite is part of the production vocabulary too: the hashed artifact
        // is embedded, and the import is idempotent by `seed_sha256` (CONTRACT §19).
        let benchmark = seed::seed_benchmark(&pool, tenant.as_deref()).await?;
        for (slug, created) in benchmark {
            tracing::info!(
                tenant = %slug,
                suites_created = created,
                "benchmark suite seeded"
            );
        }
        // The buildout programme: one programme and one project per current plan, with the
        // GitHub issue numbers linked from `project.meta.issues` (SPEC_V2 §5.1).
        let programme = seed::seed_programme(&pool, tenant.as_deref()).await?;
        for (slug, counts) in programme {
            tracing::info!(
                tenant = %slug,
                created = counts.created,
                updated = counts.updated,
                skipped = counts.skipped,
                boards_created = counts.boards_created,
                "programme seeded"
            );
        }

        // T0: the organisation spine from the design fixtures — industries, the placed
        // departments, the sixteen described jobs, the §4.6 drafts and the nine SAFe roles,
        // with one compiled release per described job. Idempotent: a second run reports
        // every row as skipped.
        let organisation = seed::seed_organisation(&pool, tenant.as_deref()).await?;
        for (slug, counts) in organisation {
            tracing::info!(
                tenant = %slug,
                created = counts.created,
                skipped = counts.skipped,
                updated = counts.updated,
                releases_published = counts.releases_published,
                authority_created = counts.authority_created,
                "organisation seeded"
            );
        }
    }
    // ⛔ NEVER part of `--seed`: a tenant's processes are content it chooses (accounting,
    // marketing, software development, …), not a universal default. This installs the shipped
    // software-development catalogue into ONE named tenant that asked for it.
    if process_catalogue {
        let Some(slug) = tenant.as_deref() else {
            return Err(RunError::Refused(
                "--process-catalogue requires --tenant <slug>".into(),
            ));
        };
        let counts = seed::seed_process_catalogue(&pool, Some(slug)).await?;
        for (slug, counts) in counts {
            tracing::info!(
                tenant = %slug,
                agents = counts.agents,
                sops = counts.sops,
                processes = counts.processes,
                "process catalogue installed for this tenant"
            );
        }
    }
    if reconcile_process_catalogue {
        let Some(slug) = tenant.as_deref() else {
            return Err(RunError::Refused(
                "--reconcile-process-catalogue requires --tenant <slug>".into(),
            ));
        };
        let counts = seed::reconcile_process_catalogue(&pool, slug).await?;
        tracing::info!(
            tenant = %slug,
            card_types = counts.card_types,
            agents = counts.agents,
            sops = counts.sops,
            processes = counts.processes,
            maps = counts.maps,
            workflows = counts.workflows,
            "process catalogue reconciled for this tenant"
        );
    }
    if research_organisation {
        let Some(slug) = tenant.as_deref() else {
            return Err(RunError::Refused(
                "--research-organisation requires --tenant <slug>".into(),
            ));
        };
        let counts = seed::seed_research_organisation(&pool, slug).await?;
        tracing::info!(
            tenant = %slug,
            created = counts.created,
            skipped = counts.skipped,
            updated = counts.updated,
            releases_published = counts.releases_published,
            authority_created = counts.authority_created,
            "research organisation installed for this tenant"
        );
    }
    if legal_research_profile {
        let Some(slug) = tenant.as_deref() else {
            return Err(RunError::Refused(
                "--legal-research-profile requires --tenant <slug>".into(),
            ));
        };
        let counts = seed::seed_legal_research_profile(&pool, slug).await?;
        tracing::info!(
            tenant = %slug,
            profile_created = counts.profile_created,
            version_created = counts.version_created,
            skipped = counts.skipped,
            "legal research profile installed for this tenant"
        );
    }
    if research_profiles {
        let Some(slug) = tenant.as_deref() else {
            return Err(RunError::Refused(
                "--research-profiles requires --tenant <slug>".into(),
            ));
        };
        let installed = seed::seed_research_profiles(&pool, slug).await?;
        for (key, counts) in installed {
            tracing::info!(
                tenant = %slug,
                profile = %key,
                profile_created = counts.profile_created,
                version_created = counts.version_created,
                skipped = counts.skipped,
                "research profile installed for this tenant"
            );
        }
    }
    if research_activation {
        let Some(slug) = tenant.as_deref() else {
            return Err(RunError::Refused(
                "--research-activation requires --tenant <slug>".into(),
            ));
        };
        let Some(consumer) = research_consumer.as_deref() else {
            return Err(RunError::Refused(
                "--research-activation requires --research-consumer <business|ahtapol|cs|legal>"
                    .into(),
            ));
        };
        let counts = seed::seed_research_activation(&pool, slug, consumer).await?;
        tracing::info!(
            tenant = %slug,
            consumer = %consumer,
            organisation_created = counts.organisation_created,
            profile_created = counts.profile.profile_created,
            profile_version_created = counts.profile.version_created,
            project_created = counts.project_created,
            pin_created = counts.pin_created,
            protocol_created = counts.protocol_created,
            version_created = counts.version_created,
            accountable_created = counts.accountable_created,
            "research consumer activated for this tenant"
        );
    }
    if reconcile_agent_models {
        let Some(slug) = tenant.as_deref() else {
            return Err(RunError::Refused(
                "--reconcile-agent-models requires --tenant <slug>".into(),
            ));
        };
        let updated = seed::reconcile_agent_models(&pool, slug).await?;
        tracing::info!(tenant = %slug, updated, "stale agent model refs reconciled");
    }
    if reconcile_adm_phases {
        let Some(slug) = tenant.as_deref() else {
            return Err(RunError::Refused(
                "--reconcile-adm-phases requires --tenant <slug>".into(),
            ));
        };
        let tenant_id = store::tenants::id_by_slug(&pool, slug)
            .await?
            .ok_or_else(|| RunError::Refused(format!("no tenant {slug:?}")))?;
        let mut tx = store::begin_scoped(&pool, tenant_id).await?;
        let reconciled = store::architecture::reconcile_adm_phases_tx(&mut tx, tenant_id)
            .await
            .map_err(|error| RunError::Refused(error.to_string()))?;
        tx.commit().await?;
        let projects = reconciled.len();
        let nodes: usize = reconciled.iter().map(|(_, ids)| ids.len()).sum();
        tracing::info!(
            tenant = %slug,
            projects,
            nodes,
            "ADM phase nodes reconciled (existing declared projects backfilled)"
        );
    }
    pool.close().await;
    Ok(())
}

async fn auth(command: AuthCommand) -> Result<(), RunError> {
    let config = Config::from_env()?;
    let pool = store::connect(config.database_url_for(DatabaseConnection::Migrate)?).await?;
    match command {
        AuthCommand::Token {
            tenant,
            expires_days,
            out,
            force,
        } => {
            session::token_command(&config, &pool, &tenant, expires_days, out, force)
                .await
                .map_err(RunError::Refused)?;
        }
    }
    Ok(())
}

async fn admin(command: AdminCommand) -> Result<(), RunError> {
    // `fixture` and `diff` are pure file operations: they must run in a bare workspace with
    // no database, exactly like `--print-openapi` (CONTRACT §16).
    match command {
        AdminCommand::Fixture {
            command:
                FixtureCommand::Board {
                    cards,
                    lists,
                    comments,
                    tasks,
                    fields,
                    seed,
                    out,
                },
        } => {
            let document = export::fixture_document(&export::FixtureOptions {
                cards,
                lists,
                comments,
                tasks,
                fields,
                seed,
            })?;
            match out {
                Some(path) => {
                    if let Some(parent) = path.parent()
                        && !parent.as_os_str().is_empty()
                    {
                        std::fs::create_dir_all(parent)?;
                    }
                    std::fs::write(&path, serde_json::to_vec_pretty(&document)?)?;
                    let cards = document
                        .get("boards")
                        .and_then(serde_json::Value::as_array)
                        .and_then(|boards| boards.first())
                        .and_then(|board| board.get("cards"))
                        .and_then(serde_json::Value::as_array)
                        .map_or(0, Vec::len);
                    println!(
                        "{}",
                        serde_json::json!({ "path": path, "cards": cards, "format": export::FORMAT })
                    );
                }
                None => println!("{}", serde_json::to_string_pretty(&document)?),
            }
            return Ok(());
        }
        AdminCommand::Diff {
            command: DiffCommand::Board { left, right },
        } => {
            let left: serde_json::Value = serde_json::from_slice(&std::fs::read(&left)?)?;
            let right: serde_json::Value = serde_json::from_slice(&std::fs::read(&right)?)?;
            let (deltas, references) = export::diff_documents(&left, &right);
            for reference in &references {
                eprintln!("reference: {reference}");
            }
            for delta in &deltas {
                println!("delta: {delta}");
            }
            if !deltas.is_empty() {
                return Err(RunError::Exit(
                    1,
                    format!("{} board-export content delta(s)", deltas.len()),
                ));
            }
            println!("diff: zero deltas");
            return Ok(());
        }
        AdminCommand::TraceDiff {
            old,
            new,
            expect,
            old_workflow,
        } => {
            return match admin::trace_diff::trace_diff(
                old.as_deref(),
                &new,
                old_workflow.as_deref(),
                expect.as_deref(),
            ) {
                Ok(admin::trace_diff::TraceDiffOutcome::Identical) => {
                    println!("diff: zero deltas");
                    Ok(())
                }
                Ok(admin::trace_diff::TraceDiffOutcome::Delta(count)) => {
                    Err(RunError::Exit(1, format!("{count} trace delta(s)")))
                }
                Err(message) => Err(RunError::Exit(2, message)),
            };
        }
        // The dump is a pure registry read like `fixture` and `diff`: it must run in a bare
        // workspace with no database, because the coverage gate runs it before anything
        // connects.
        AdminCommand::Actions {
            command: ActionsCommand::Dump { json, out },
        } => {
            let mut names = conveyor_actions::registry::registry().names();
            names.sort_unstable();
            let text = if json {
                let mut text = serde_json::to_string_pretty(&serde_json::json!({
                    "version": 1,
                    "actions": names,
                }))?;
                text.push('\n');
                text
            } else {
                let mut text = names.join("\n");
                text.push('\n');
                text
            };
            match out {
                Some(path) => {
                    if let Some(parent) = path.parent()
                        && !parent.as_os_str().is_empty()
                    {
                        std::fs::create_dir_all(parent)?;
                    }
                    std::fs::write(&path, text)?;
                    println!(
                        "{}",
                        serde_json::json!({ "path": path, "actions": names.len() })
                    );
                }
                None => print!("{text}"),
            }
            return Ok(());
        }
        _ => {}
    }

    let config = Config::from_env()?;
    let pool = store::connect(config.database_url_for(DatabaseConnection::Migrate)?).await?;
    match command {
        AdminCommand::Actions { command } => match command {
            ActionsCommand::Ingest {
                file,
                service,
                tenant,
                approve,
            } => {
                let bytes = std::fs::read(&file)?;
                let tenant_id = store::tenants::id_by_slug(&pool, &tenant)
                    .await?
                    .ok_or_else(|| RunError::Refused(format!("no tenant {tenant:?}")))?;
                let outcome = conveyor_actions::ingest::ingest_production(
                    &pool, tenant_id, &service, &bytes, approve,
                )
                .await?;
                for (name, version) in &outcome.written {
                    println!("wrote {name} v{version}");
                }
                for (name, version) in &outcome.approved {
                    println!("approved {name} v{version}");
                }
                for (name, version, changes) in &outcome.breaking {
                    eprintln!(
                        "breaking refresh of {name} v{version} written UNAPPROVED: {}",
                        changes.join("; ")
                    );
                }
                if let Some(code) = outcome.exit_code() {
                    return Err(RunError::Exit(
                        code,
                        "a breaking refresh needs `conveyor admin actions approve`".into(),
                    ));
                }
            }
            ActionsCommand::Approve {
                name,
                version,
                tenant,
            } => {
                let tenant_id = store::tenants::id_by_slug(&pool, &tenant)
                    .await?
                    .ok_or_else(|| RunError::Refused(format!("no tenant {tenant:?}")))?;
                let mut tx = store::begin_scoped(&pool, tenant_id).await?;
                let row = store::actions::registry_approve(&mut tx, &name, version, None)
                    .await?
                    .ok_or_else(|| RunError::Refused(format!("no {name} v{version} to approve")))?;
                store::actions::registry_revoke_others(&mut tx, &name, version).await?;
                tx.commit().await?;
                println!("approved {} v{}", row.name, row.spec_version);
            }
            // The dump is handled before the database connection; this arm exists only to keep
            // the match exhaustive, and returning early is the correct behaviour if that ever
            // moves.
            ActionsCommand::Dump { .. } => {
                return Err(RunError::Refused(
                    "actions dump must run without a database; it is handled before the connect"
                        .into(),
                ));
            }
        },
        AdminCommand::Import {
            command: ImportCommand::Board { file, tenant },
        } => {
            let document: serde_json::Value = serde_json::from_slice(&std::fs::read(&file)?)?;
            let tenant = conveyor_domain::TenantId::from_uuid(tenant)
                .map_err(|error| RunError::Refused(format!("unusable tenant id: {error}")))?;
            let report = export::import_board(&pool, tenant, &document, &config.app_key).await?;
            println!("{}", serde_json::to_string(&report)?);
        }
        AdminCommand::Export {
            command: ExportCommand::Board { board },
        } => {
            let document = export::export_board(&pool, board).await?;
            println!("{}", serde_json::to_string_pretty(&document)?);
        }
        AdminCommand::ProcessTraceDiff {
            run,
            tenant,
            expect,
            write,
        } => {
            let tenant_id = store::tenants::id_by_slug(&pool, &tenant)
                .await?
                .ok_or_else(|| RunError::Refused(format!("no tenant {tenant:?}")))?;
            let mut tx = store::begin_scoped(&pool, tenant_id).await?;
            let outcome = admin::trace_diff::process_trace_diff(
                &mut tx,
                tenant_id,
                run,
                expect.as_deref(),
                write.as_deref(),
            )
            .await
            .map_err(|message| RunError::Exit(2, message))?;
            tx.commit().await?;
            match &outcome {
                admin::trace_diff::ProcessTraceOutcome::Recorded { path, records } => {
                    println!("recorded {records} record(s) to {}", path.display());
                }
                admin::trace_diff::ProcessTraceOutcome::Identical => {
                    println!("diff: zero deltas");
                }
                admin::trace_diff::ProcessTraceOutcome::Delta(count) => {
                    return Err(RunError::Exit(1, format!("{count} trace delta(s)")));
                }
            }
            return Ok(());
        }
        AdminCommand::BindingCredentials { tenant } => {
            let tenant_id = store::tenants::id_by_slug(&pool, &tenant)
                .await?
                .ok_or_else(|| RunError::Refused(format!("no tenant {tenant:?}")))?;
            let report = conveyor_actions::toolkits::credential_kinds::report(&pool, tenant_id)
                .await
                .map_err(RunError::Refused)?;
            println!("{}", serde_json::to_string_pretty(&report)?);
        }
        AdminCommand::MediaDiscoveryBackfill { dry_run } => {
            let report = admin::media_discovery_backfill::run(&pool, dry_run)
                .await
                .map_err(RunError::Refused)?;
            println!("{}", serde_json::to_string(&report)?);
        }
        AdminCommand::UpstreamToken {
            tenant,
            service,
            mint,
            token_stdin: _,
        } => {
            let source = if mint {
                admin::upstream_tokens::TokenSource::Mint
            } else {
                let mut line = String::new();
                std::io::stdin().read_line(&mut line).map_err(|error| {
                    RunError::Refused(format!("read the token from stdin: {error}"))
                })?;
                admin::upstream_tokens::TokenSource::Byo(line.trim().as_bytes().to_vec())
            };
            // Two licences clients: `conveyor-bundle-minter` for the bundle-held apps and
            // `conveyor-channel` (the session client) for the standalone `conveyor` app licence.
            // Neither falls back to the backend credential. A credential that is absent is
            // passed as None; `fill` refuses the service that needs it with the named setting.
            let mut bundle_error: Option<String> = None;
            let mut session_error: Option<String> = None;
            let (bundle_minter, session_client) = match &source {
                admin::upstream_tokens::TokenSource::Mint => {
                    let base = config.licences_base_url.as_deref().ok_or_else(|| {
                        RunError::Refused(
                            "LICENCES_BASE_URL is not set; the mint needs the licences API"
                                .to_owned(),
                        )
                    })?;
                    let client_for = |creds: Result<conveyor_auth::ClientCredentials, String>,
                                      error_slot: &mut Option<String>|
                     -> Result<
                        Option<conveyor_auth::LicenceSyncClient>,
                        RunError,
                    > {
                        match creds {
                            Ok(creds) => {
                                conveyor_auth::LicenceSyncClient::with_credentials(base, creds)
                                    .map(Some)
                                    .map_err(|error| {
                                        RunError::Refused(format!("licences client: {error}"))
                                    })
                            }
                            Err(error) => {
                                *error_slot = Some(error);
                                Ok(None)
                            }
                        }
                    };
                    (
                        client_for(config.bundle_minter_credentials(), &mut bundle_error)?,
                        client_for(config.session_client_credentials(), &mut session_error)?,
                    )
                }
                admin::upstream_tokens::TokenSource::Byo(_) => (None, None),
            };
            let clients = admin::upstream_tokens::MintClients {
                bundle_minter: bundle_minter.as_ref(),
                session_client: session_client.as_ref(),
                bundle_minter_error: bundle_error.as_deref(),
                session_client_error: session_error.as_deref(),
            };
            let filled = admin::upstream_tokens::fill(&pool, clients, &tenant, service, source)
                .await
                .map_err(RunError::Refused)?;
            println!(
                "{}",
                serde_json::json!({
                    "secret": filled.secret,
                    "secrets": filled.secrets,
                    "source": filled.source,
                    "expires_at": filled.expires_at,
                })
            );
        }
        AdminCommand::MachinePrincipal { command } => match command {
            MachinePrincipalCommand::Ensure {
                tenant,
                token_file,
                kind,
            } => {
                let kind = kind
                    .as_deref()
                    .map(admin::machine_principal::MachineKind::parse)
                    .transpose()
                    .map_err(RunError::Refused)?;
                let raw = std::fs::read_to_string(&token_file)?;
                let token = session::token_from_file(&raw);
                let ensured =
                    admin::machine_principal::ensure(&pool, &config, &tenant, &token, kind)
                        .await
                        .map_err(RunError::Refused)?;
                println!(
                    "{}",
                    serde_json::json!({
                        "subject": ensured.subject,
                        "user_id": ensured.user_id.to_string(),
                        "kind": ensured.kind,
                        "role": ensured.role,
                        "created": ensured.created,
                    })
                );
            }
        },
        AdminCommand::RetirePlanSeed { tenant } => {
            let tenant_id = store::tenants::id_by_slug(&pool, &tenant)
                .await?
                .ok_or_else(|| RunError::Refused(format!("no tenant {tenant:?}")))?;
            let report = admin::retire_plan_seed::run(&pool, tenant_id, &config.app_key)
                .await
                .map_err(|error| RunError::Refused(error.to_string()))?;
            println!("{}", report.json());
            if !report.ok() {
                return Err(RunError::Exit(
                    1,
                    format!(
                        "{} seeded card(s) could not be archived",
                        report.failed.len()
                    ),
                ));
            }
        }
        AdminCommand::Install {
            tenant,
            name,
            admin_email,
            admin_name,
            tenant_id,
            manifest,
        } => {
            let report = admin::install::run(
                &pool,
                &admin::install::InstallArgs {
                    slug: &tenant,
                    name: &name,
                    admin_email: &admin_email,
                    admin_name: &admin_name,
                    tenant_id,
                    manifest,
                },
                &config.app_key,
            )
            .await
            .map_err(|error| RunError::Refused(error.to_string()))?;
            println!("{}", serde_json::to_string_pretty(&report.json())?);
        }
        AdminCommand::Provision {
            tenant,
            name,
            site_slug,
            admin_email,
            admin_name,
            tenant_id,
            licence_token_stdin,
        } => {
            let licence_token = if licence_token_stdin {
                let mut line = String::new();
                std::io::stdin().read_line(&mut line).map_err(|error| {
                    RunError::Refused(format!("read the licence token from stdin: {error}"))
                })?;
                Some(line.trim().to_owned())
            } else {
                None
            };
            let report = admin::provision::run(
                &pool,
                &admin::provision::ProvisionArgs {
                    tenant: &tenant,
                    name: name.as_deref(),
                    site_slug: site_slug.as_deref(),
                    admin_email: &admin_email,
                    admin_name: &admin_name,
                    tenant_id,
                    licence_token: licence_token.as_deref(),
                },
                &config.app_key,
            )
            .await
            .map_err(RunError::Refused)?;
            println!("{}", serde_json::to_string_pretty(&report.json())?);
        }
        AdminCommand::Action {
            command:
                ActionCommand::Invoke {
                    tenant,
                    name,
                    input,
                    approval_id,
                    idempotency_key,
                    actor_id,
                    if_match,
                },
        } => {
            let tenant_id = store::tenants::id_by_slug(&pool, &tenant)
                .await?
                .ok_or_else(|| RunError::Refused(format!("no tenant {tenant:?}")))?;
            let document: serde_json::Value = serde_json::from_slice(&std::fs::read(&input)?)?;
            let input = document.get("input").cloned().unwrap_or(document);
            let caller =
                admin::action::ActionCaller::new_as(&pool, tenant_id, &config.app_key, actor_id)
                    .await
                    .map_err(|error| RunError::Refused(error.to_string()))?;
            let output = caller
                .call_gated(&name, input, if_match, approval_id, idempotency_key)
                .await
                .map_err(|error| RunError::Refused(error.to_string()))?;
            println!("{}", serde_json::to_string_pretty(&output)?);
        }
        AdminCommand::Intake {
            tenant,
            project,
            issue,
            title,
            card_type,
            process_key,
            plan,
        } => {
            let tenant_id = store::tenants::id_by_slug(&pool, &tenant)
                .await?
                .ok_or_else(|| RunError::Refused(format!("no tenant {tenant:?}")))?;
            let report = admin::intake::run(
                &pool,
                tenant_id,
                &project,
                issue,
                &title,
                &card_type,
                process_key.as_deref(),
                plan.as_deref(),
                &config.app_key,
            )
            .await
            .map_err(|error| RunError::Refused(error.to_string()))?;
            println!(
                "{}",
                serde_json::json!({
                    "card_id": report.card_id,
                    "board_id": report.board_id,
                    "list_id": report.list_id,
                })
            );
        }
        AdminCommand::Feedback { command } => match command {
            FeedbackCommand::List {
                tenant,
                status,
                limit,
                json,
            } => {
                let rows =
                    admin::feedback::list(&pool, tenant.as_deref(), status.as_deref(), limit)
                        .await
                        .map_err(RunError::Refused)?;
                if json {
                    let items: Vec<serde_json::Value> = rows
                        .iter()
                        .map(|listed| {
                            serde_json::json!({
                                "tenant": listed.slug,
                                "id": listed.row.id,
                                "author": listed.author_email,
                                "kind": listed.row.kind,
                                "title": listed.row.title,
                                "body": listed.row.body,
                                "route": listed.row.route,
                                "status": listed.row.status,
                                "created_at": listed.row.created_at,
                            })
                        })
                        .collect();
                    let mut text =
                        serde_json::to_string_pretty(&serde_json::json!({"feedback": items}))?;
                    text.push('\n');
                    println!("{text}");
                } else if rows.is_empty() {
                    println!("no feedback");
                } else {
                    for listed in &rows {
                        println!(
                            "{}\t{}\t{}\t{}\t{}\t{}",
                            listed.slug,
                            listed.row.status,
                            listed.row.kind,
                            listed.row.created_at.to_rfc3339(),
                            listed.author_email.as_deref().unwrap_or("—"),
                            listed.row.title
                        );
                    }
                }
            }
            FeedbackCommand::Triage {
                tenant,
                id,
                status,
                note,
                by,
            } => {
                let row =
                    admin::feedback::triage(&pool, &tenant, id, &status, note.as_deref(), &by)
                        .await
                        .map_err(RunError::Refused)?;
                println!("{tenant} {} → {} ({})", row.id, row.status, row.title);
            }
        },
        AdminCommand::Fixture { .. }
        | AdminCommand::Diff { .. }
        | AdminCommand::TraceDiff { .. } => unreachable!("handled above"),
        AdminCommand::ResealWebhooks => {
            let report = store::webhook::reseal_legacy(&pool)
                .await
                .map_err(|error| RunError::Refused(format!("reseal-webhooks: {error}")))?;
            println!(
                "resealed {} webhook secret(s) across {} tenant(s)",
                report.resealed, report.tenants
            );
        }
    }
    pool.close().await;
    Ok(())
}
