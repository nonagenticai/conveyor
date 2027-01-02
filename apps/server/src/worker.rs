//! The `worker` subcommand: schedule materialisation, claim, dispatch, fenced finish.
//!
//! One poll loop, no timers (CONTRACT §7). Each tick:
//! 1. materialises due `schedule` rows into jobs (under the advisory lock, so two replicas
//!    create one job — see `conveyor_store::schedule`);
//! 2. iterates `active` tenants (the `tenant` table is the only unscoped one) and claims up
//!    to [`BATCH_PER_TENANT`] jobs per tenant in one claim inside that tenant's scope;
//! 3. runs the handler and finishes with the lease token it claimed.
//!
//! A handler failure never kills the loop: a retryable failure goes back to `pending` with
//! a delay, a permanent one is dead-lettered, and a lost lease (the row was reclaimed by
//! another worker) is logged and discarded — the database already decided.
//!
//! **Andon pause (S06 §5.5).** Before claiming, the tick reads the tenant's `andon_state`.
//! While the cord is pulled the worker claims only [`ANDON_ALLOWED_KINDS`] — delivery and
//! the approval-closed emitter, which must keep running so the cord can be reported and
//! released — and every kind that starts work stays `pending` until it is released. The
//! state is a row read on every tick, never a process-local flag: the process that pulled
//! the cord is not the process that must honour it (S06 §8 trap 3).
//!
//! Kinds this build knows: `event.prune`, `job.prune`, `model.prune`, `validation.prune`,
//! `idempotency.sweep`, `licence.sync`, `upstream_token.refresh` (#1768 re-mints the sealed
//! upstream tokens the licences route caps at 60 minutes), `webhook.deliver`, the S06-1
//! run/claim/gate kinds
//! `run.execute`, S21 step 5's `run.resume` (apply an approved `executor` gate's draft), `run.reap`,
//! `card.lease_sweep`, `card.claim` and `approval.expire`, the
//! S06-2 comms kinds `delivery.send` and `approval.closed.emit`, S07's `quality.score`,
//! S11's `process.step`, and S10's copilot kinds `copilot.turn.reap`,
//! `copilot.proposal.sweep` and `copilot.proposal.execute`, S16's `prompt_audit.run` and its two
//! prunes, S17's `benchmark.run.poll` (the per-tick driver) and `benchmark.reap`, S15's
//! `memory.consolidate` (one digest per card, on run completion and on memory-record lifecycle
//! changes — exclude, supersede, expire), S13 §5.8's `err.card` (a
//! failed run's move → comment → coach), and S19/S20's eval kinds `eval.case.run`,
//! `eval.regrade`, `eval.grade` (the one-shot per-output grade), `eval.run.tick`,
//! `eval.reap`, and T16's `procedure.ingest` (one recorded SOP source converted into its
//! unpublished draft set). #182 slice B adds `youtube.upload`, the one arm that needs the claimed row's id:
//! it records the provider's video id there so a retry of the SAME job cannot upload twice.
//!
//! The bus consumer executes one notification: a `card.moved` into the ACTIVE lane runs
//! `wip.pull` for that board (§5.8). Everything else on the stream is either a `process.step`
//! request or acked.
//! An unknown kind is a permanent failure: a job of a kind no build handles would otherwise
//! retry forever.
//!
//! **Stopping.** SIGTERM is heard at any moment ([`Stop`]). From then on nothing new is claimed.
//! Running handlers get [`DRAIN_LIMIT`]; one that is still busy then is dropped and its job goes
//! back to the queue on the same attempt, in that order and in the job's own task, so a job is
//! either finished or handed back, never both. Everything together is bounded below the usual 30 s
//! grace period, whether the database answers or not. What this does not promise: an outside call
//! that was under way when its handler was dropped may be made again by the next worker.
//!
//! **`delivery.send` sends outside its transaction** (§5.6): it locks the row, stamps the
//! attempt and commits, then speaks to the channel, then re-locks to write the outcome. The
//! retry path re-uses the SAME job row — `fail` puts it back to `pending` with the delivery's
//! own backoff — because the dedupe key `delivery:<id>` would refuse a second live job while
//! this one is still running.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use conveyor_api::Config;
use conveyor_auth::licence::LicenceSyncClient;
use conveyor_auth::{ChannelAuthority, Role};
use conveyor_bus::{
    Batch, Bus, Envelope, GROUP_PROCESS, MAX_DELIVERIES, Poison, TOPIC_WORK_REQUESTED, stream_for,
};
use conveyor_domain::quality::{self, QualityScore, RubricInput};
use conveyor_domain::{Delivery, RunStatus, TenantId};
use conveyor_store as store;
use conveyor_store::Job;
use conveyor_store::governance::GovernanceStoreError;
use conveyor_store::quality::{Decimal, NewQualityEvaluation, QualityStoreError};
use conveyor_store::revision::RevisionStoreError;
use serde_json::Value;
use sqlx::PgPool;
use std::collections::BTreeMap;
use uuid::Uuid;

use crate::shutdown::Stop;

/// How often the worker polls.
pub const TICK: Duration = Duration::from_secs(1);

/// The most jobs one tenant contributes per tick, so a backlog cannot starve other tenants.
pub const BATCH_PER_TENANT: usize = 10;

/// The retry delay after a retryable handler failure.
pub const RETRY_AFTER: Duration = Duration::from_secs(30);

/// The only kinds a worker may claim while the tenant's andon cord is pulled (S06 §5.5,
/// open question 1). Everything that *starts* work stays pending; delivery and the interaction
/// sweeps keep running so a pulled cord can still be reported and released.
///
/// Runner-backed kinds (#144) are deliberately absent: they start Kubernetes Jobs and spend
/// compute, which is exactly what pulling the cord is meant to stop. `runner.reap` is absent too —
/// it deletes objects rather than starting work, but it is not a delivery path.
///
/// `licence.sync` is here for the reporting reason and one more: it starts nothing either, and it
/// is the ONLY writer of the entitlement snapshot (`app_licence.checked_at`) that the action API's
/// licence gate reads. Withholding it makes the cord its own lock — the snapshot ages past
/// `STALE_AFTER`, `RequireLicence` refuses every action route including `andon.release`, and only a
/// database edit can release the cord. Measured 2026-11-16: pulled 00:11:43, stale by 03:46,
/// released by hand at 03:58:47.
pub const ANDON_ALLOWED_KINDS: [&str; 5] = [
    "delivery.send",
    "approval.closed.emit",
    "interaction.dispatch",
    "interaction.close",
    "licence.sync",
];

/// One `card.lease_sweep` pass clears at most this many expired leases.
pub const LEASE_SWEEP_LIMIT: i64 = 100;

/// The lease length a `card.claim` waiter grants when its payload carries no `ttl_s`.
pub const DEFAULT_CLAIM_TTL_SECS: i64 = 300;

/// How many claimed jobs one worker runs at once (#421).
///
/// The tick used to await each handler inline (one poll loop, no timers), so a handler that
/// never returned stopped every other job. Each claimed job now runs in its own task, bounded
/// here, so a hung handler costs one permit rather than the queue.
pub const MAX_IN_FLIGHT_JOBS: usize = 8;

/// How long a handler may keep renewing its lease (#421).
///
/// Renewal exists so a legitimately long step is not reclaimed mid-flight and run twice (audit
/// V1). A handler that never returns used to renew forever — hiding its own expiry from every
/// other worker. Past this bound the renewal stops: the lease expires, the queue reclaims the row
/// on a later attempt, and the attempts cap dead-letters it. A blocked poll cannot be preempted,
/// so this bounds the damage, not the task.
pub const MAX_JOB_RUNTIME: Duration = Duration::from_secs(1800);

/// How long running handlers may still work after the stop signal.
///
/// This limit, [`HAND_BACK_LIMIT`], [`POOL_CLOSE_LIMIT`] and [`RUNTIME_STOP_LIMIT`] follow each
/// other and add up to 26 s: below the 30 s Kubernetes gives a pod by default, after which it is
/// killed. A deployment with a shorter grace period needs a shorter limit here.
pub const DRAIN_LIMIT: Duration = Duration::from_secs(20);

/// How long the last database writes may take after [`DRAIN_LIMIT`]: the finish of a handler that
/// was just in time, and the hand-back of one that was not.
pub const HAND_BACK_LIMIT: Duration = Duration::from_secs(4);

/// How long a hand-back waits for the idempotency claims of the dropped handler to be released.
const CLAIMS_RELEASED_LIMIT: Duration = Duration::from_secs(2);

/// How long the pool may take to close its connections.
pub const POOL_CLOSE_LIMIT: Duration = Duration::from_secs(1);

/// How long the runtime may wait for blocking calls when the process ends.
pub const RUNTIME_STOP_LIMIT: Duration = Duration::from_secs(1);

/// The `message.kind` one closed approval's hand-off message carries.
///
/// It is also the idempotency witness: `approval.closed.emit` refuses to send a second time
/// for an approval that already has a message of this kind whose `correlation_id` is the
/// approval's id.
pub const APPROVAL_CLOSED_KIND: &str = "approval-closed";

/// The most closed gates one `approval.closed.emit` tick announces.
pub const APPROVAL_CLOSED_BATCH: i64 = 100;

/// The `message.kind` one multicast interaction offer carries (S06d).
pub const INTERACTION_REQUESTED_KIND: &str = "interaction-requested";
/// The `message.kind` the losing channels receive once an interaction resolves.
pub const INTERACTION_CLOSED_KIND: &str = "interaction-closed";
/// The most interactions or dispatches one sweep tick handles.
pub const INTERACTION_BATCH: i64 = 100;

/// The longest backoff a failed delivery send may schedule (`min(2^attempts · 5 s, 900 s)`).
pub const DELIVERY_BACKOFF_CAP_SECS: u64 = 900;

/// Why the worker could not start.
#[derive(Debug, thiserror::Error)]
pub enum WorkerError {
    #[error("config: {0}")]
    Config(#[from] conveyor_api::ConfigError),
    #[error("database: {0}")]
    Database(#[from] sqlx::Error),
    #[error("licence client: {0}")]
    Licence(#[from] conveyor_auth::licence::SyncError),
}

/// A handler failure: retry with a delay, or dead-letter now.
#[derive(Clone, Debug)]
pub struct JobFailure {
    /// The message recorded in `job.last_error` (truncated by the store).
    pub message: String,
    /// True when retrying cannot help (a bug, an unknown kind, an unconfigured client).
    pub permanent: bool,
    /// True when the handler has more to do on the SAME attempt and the row should come back
    /// without spending a retry (`store::jobs::defer`). A runner dispatch that created a
    /// Kubernetes Job and must return to poll it is the case this exists for: the pod's
    /// idempotency key is `(job_id, attempt)`, so the attempt number must not move (#144).
    pub deferred: bool,
    /// The delay before the retry, when not permanent.
    pub retry_after: Duration,
}

impl JobFailure {
    /// Retry after [`RETRY_AFTER`].
    pub fn retryable(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            permanent: false,
            deferred: false,
            retry_after: RETRY_AFTER,
        }
    }

    /// Dead-letter immediately.
    pub fn permanent(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            permanent: true,
            deferred: false,
            retry_after: RETRY_AFTER,
        }
    }

    /// Come back after `delay` on the SAME attempt — a continuation, not a retry.
    pub fn deferred(message: impl Into<String>, delay: Duration) -> Self {
        Self {
            message: message.into(),
            permanent: false,
            deferred: true,
            retry_after: delay,
        }
    }
}

impl std::fmt::Display for JobFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

/// Everything a handler needs. The pool is the runtime role; every query is scoped.
pub struct Worker {
    pool: PgPool,
    config: Config,
    licence: Option<LicenceSyncClient>,
    /// How many claimed handlers may run at once, and therefore how many one tick may claim.
    ///
    /// The tick used to await every handler inline: one handler that never returned stopped the
    /// poll loop, so a failed run's coach run held the only worker for as long as its model call
    /// blocked and every queued step starved (#421). Each claimed job now runs in its own task,
    /// bounded here, so a hung job costs one permit rather than the queue.
    in_flight: Arc<tokio::sync::Semaphore>,
    /// The stop request [`Worker::run`] was given. A worker that is driven tick by tick has none.
    stop: Stop,
}

impl Worker {
    /// Connect. `licence.sync` is unavailable (and its jobs dead-letter) without
    /// `LICENCES_BASE_URL`; every other kind runs unaffected.
    pub async fn connect(config: Config) -> Result<Self, WorkerError> {
        let pool = store::connect(&config.database_url).await?;
        // `/licenses/active` is protected: without the secure-apps bearer the sync 401s. The
        // credential is optional here only because a local licences instance may have auth
        // off — in the cluster it is always configured.
        let licence = match config.licences_base_url.as_deref() {
            Some(base) => Some(match config.service_credentials() {
                Ok(creds) => LicenceSyncClient::with_credentials(base, creds)?,
                Err(error) => {
                    tracing::warn!(%error, "licence.sync has no S2S credential; /licenses/active will 401");
                    LicenceSyncClient::new(base)?
                }
            }),
            None => {
                tracing::warn!(
                    "LICENCES_BASE_URL is not set: licence.sync jobs will be dead-lettered"
                );
                None
            }
        };
        Ok(Self {
            pool,
            config,
            licence,
            in_flight: Arc::new(tokio::sync::Semaphore::new(MAX_IN_FLIGHT_JOBS)),
            stop: Stop::never(),
        })
    }

    /// Poll until `stop`, then let the running work finish within the limits and return.
    ///
    /// The bus consumer runs beside the poll loop. It is the fast path for a `process.step`; the
    /// job arm is the fallback that a Redis loss cannot stop (CONTRACT §7: the bus is a nudge,
    /// never the record). Both limbs call the same idempotent `execute_step` on the same pool.
    pub async fn run(mut self, stop: Stop) -> Result<(), WorkerError> {
        self.stop = stop.clone();
        tracing::info!(
            lease_secs = self.config.job_lease_secs,
            concurrency = MAX_IN_FLIGHT_JOBS,
            "worker polling (kinds: event.prune, job.prune, model.prune, validation.prune, \
             idempotency.sweep, licence.sync, webhook.deliver, run.execute, run.reap, \
             process.step, card.lease_sweep, card.claim, approval.expire, delivery.send, \
             approval.closed.emit, quality.score, model.validate, copilot.turn.reap, \
             copilot.turn.drain, copilot.proposal.sweep, copilot.proposal.execute, \
             benchmark.run.poll, benchmark.reap)"
        );
        let this = Arc::new(self);
        let consumer =
            spawn_bus_consumer(this.pool.clone(), this.config.app_key.clone(), stop.clone());
        let work = async {
            let mut ticker = tokio::time::interval(TICK);
            ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            loop {
                tokio::select! {
                    biased;
                    () = stop.wait() => break,
                    _ = ticker.tick() => {},
                }
                // Not raced against the stop: a claim that is dropped after its commit would leave
                // jobs leased that nobody runs. The tick looks at the stop itself between its steps.
                if let Err(error) = this.tick().await {
                    tracing::warn!(%error, "worker tick failed; retrying next tick");
                }
            }
            // Every running job holds one permit until it is finished or handed back.
            let _idle = this.in_flight.acquire_many(MAX_IN_FLIGHT_JOBS as u32).await;
            if let Some(consumer) = consumer {
                let _ = consumer.await;
            }
        };
        tokio::select! {
            biased;
            () = work => {},
            () = stop.past(DRAIN_LIMIT + HAND_BACK_LIMIT) => tracing::warn!(
                running = MAX_IN_FLIGHT_JOBS - this.in_flight.available_permits(),
                "not everything ended in time; a job that is still leased waits for its lease"
            ),
        }
        if tokio::time::timeout(POOL_CLOSE_LIMIT, this.pool.close())
            .await
            .is_err()
        {
            tracing::warn!("the database pool did not close in time");
        }
        tracing::info!("worker stopped");
        Ok(())
    }

    /// Run one poll tick and report the outcome.
    ///
    /// Production drives this from [`run`] once per [`TICK`]; tests drive one tick directly
    /// without waiting for the process shutdown signal.
    pub async fn poll_once(self: &Arc<Self>) -> Result<(), sqlx::Error> {
        self.tick().await
    }

    /// One tick: materialise schedules, then drain a bounded batch per tenant.
    ///
    /// A claimed job is spawned, not awaited: the loop must keep polling so one handler that
    /// never returns cannot stop the queue (#421). The semaphore is acquired BEFORE the claim,
    /// so the worker never claims a job it has no permit to run.
    ///
    /// After a stop request the tick ends at its next step and claims nothing more.
    async fn tick(self: &Arc<Self>) -> Result<(), sqlx::Error> {
        // The liveness heartbeat (#2607): written every tick, before any work, so readiness sees
        // a live worker even while the queue is empty or a handler is busy.
        store::worker_heartbeat::record(&self.pool).await?;
        match store::schedule::materialise_all(&self.pool, Utc::now()).await {
            Ok(created) if !created.is_empty() => {
                tracing::info!(jobs = created.len(), "materialised scheduled jobs");
            }
            Ok(_) => {}
            Err(error) => {
                // Do not skip claiming because the scheduler hiccuped.
                tracing::warn!(%error, "schedule materialisation failed");
            }
        }

        let tenants = store::tenants::active_ids(&self.pool).await?;
        let lease_secs = self.config.job_lease_secs as i64;
        for tenant in tenants {
            if self.stop.requested() {
                return Ok(());
            }
            // The cadence tick (T10): a planned PI cadence drafts its backlog inside the active
            // lane's WIP slots. It writes rows, never runs a job, so it is safe while the cord
            // is engaged — and it must run every pass, or a cadence created after startup would
            // wait for a restart.
            if let Err(error) = crate::cadence::tick(&self.pool, &self.config.app_key, tenant).await
            {
                tracing::warn!(%error, %tenant, "cadence tick failed");
            }
            // Orphaned audit rows: a `running` eval or prompt audit whose owning job died is
            // failed after the stale window so it cannot stay running forever.
            if let Err(error) = crate::audit_reconciler::reconcile(&self.pool, tenant).await {
                tracing::warn!(%error, %tenant, "audit reconciler failed");
            }
            // Read the cord before claiming, every tick: the state is a row, so a release
            // takes effect on the next pass without restarting any process.
            let engaged = andon_engaged(&self.pool, tenant).await;
            // Again right before the claim: the steps above can take long on a slow database.
            if self.stop.requested() {
                return Ok(());
            }
            // One claim per tenant-tick: the transaction, the tenant GUC and the expired-lease
            // reap are paid once per batch instead of once per job. The batch is still capped by
            // the free in-flight slots, and no permit means no claim.
            let permits = take_claim_budget(&self.in_flight, BATCH_PER_TENANT);
            if !permits.is_empty() {
                let max = permits.len();
                // The cord, when pulled, narrows the claim to the kinds that must keep running;
                // the filter is part of the same statement, never a post-claim check.
                let kinds = engaged.then_some(ANDON_ALLOWED_KINDS.as_slice());
                match store::claim_batch(&self.pool, tenant, lease_secs, kinds, max).await {
                    Ok(jobs) => {
                        // A claim may return fewer jobs than the budget; `zip` releases the
                        // permits the queue did not need.
                        for (job, permit) in jobs.into_iter().zip(permits) {
                            let this = Arc::clone(self);
                            tokio::spawn(async move {
                                this.run_job(&job).await;
                                drop(permit);
                            });
                        }
                    }
                    Err(error) => {
                        // Dropping the permits returns the whole budget to the semaphore.
                        tracing::warn!(%error, tenant = %tenant, "claim failed");
                    }
                }
            }
        }
        Ok(())
    }

    /// Renew a claimed job's lease until the returned handle is aborted.
    ///
    /// The claim sets a `JOB_LEASE_SECS` lease; a handler that outlives it would be reclaimed by
    /// another worker and run twice. Renewal is fenced by the same token the claim returned, so a
    /// worker that has genuinely lost the job cannot extend it — and because the finish is fenced
    /// too, the loser writes nothing.
    fn spawn_renewal(
        &self,
        tenant: TenantId,
        job_id: Uuid,
        token: Uuid,
    ) -> tokio::task::JoinHandle<()> {
        let pool = self.pool.clone();
        let lease_secs = self.config.job_lease_secs.max(2);
        // Renew at a third of the lease: two consecutive failures still leave time to recover
        // before the lease actually expires.
        let every = Duration::from_secs((lease_secs / 3).max(1));
        let deadline = tokio::time::Instant::now() + MAX_JOB_RUNTIME;
        tokio::spawn(async move {
            let mut ticker = tokio::time::interval(every);
            ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            // The first tick is immediate; the claim has just set the lease, so skip it.
            ticker.tick().await;
            loop {
                ticker.tick().await;
                // A handler that never returns must not renew forever: past the bound the lease
                // expires and the queue reclaims the row (#421). The task itself cannot be
                // preempted, but the job no longer hides its own expiry from every other worker.
                if tokio::time::Instant::now() >= deadline {
                    tracing::warn!(
                        job = %job_id,
                        max_runtime_secs = MAX_JOB_RUNTIME.as_secs(),
                        "handler outlived MAX_JOB_RUNTIME; renewal stops and the lease will expire"
                    );
                    return;
                }
                match store::jobs::renew(&pool, tenant, job_id, token, lease_secs as i64).await {
                    Ok(true) => {}
                    Ok(false) => {
                        tracing::warn!(
                            job = %job_id,
                            "the lease was lost while the handler ran; its finish will be fenced"
                        );
                        return;
                    }
                    Err(error) => tracing::warn!(%error, job = %job_id, "lease renewal failed"),
                }
            }
        })
    }

    async fn run_job(&self, job: &Job) {
        let tenant = match job.tenant() {
            Ok(tenant) => tenant,
            Err(error) => {
                tracing::error!(job = %job.id, %error, "claimed a job with an unusable tenant id");
                return;
            }
        };
        let Some(token) = job.lease_token() else {
            tracing::error!(job = %job.id, "claimed a job without a lease token");
            return;
        };
        if self.stop.requested() {
            // The stop came while the claim was under way: do not start the handler any more.
            self.hand_back(tenant, job, token).await;
            return;
        }

        tracing::info!(
            job = %job.id,
            kind = job.kind,
            tenant = %tenant,
            attempt = job.attempts,
            "running job"
        );

        // Keep the lease alive while the handler runs. A long step (`agent.run` can hold a model
        // call for minutes) used to outlive `JOB_LEASE_SECS`, at which point another worker
        // reclaimed the job and ran the same step — a duplicate paid call (audit V1). Renewal is
        // fenced by the same `lease_token`, so a worker that genuinely lost the job cannot extend
        // it, and its eventual finish writes nothing.
        let renewal = self.spawn_renewal(tenant, job.id, token);

        // A runner-backed kind takes the pod path: dispatch once, then poll the attempt it created.
        // A configured image decides it; a known runner kind with no image is routed here too, so
        // the dispatcher's permanent "no image is configured" refusal fires by name instead of the
        // job falling through to the ordinary handler (conveyor#1693).
        let handler = boxed_handler(self, tenant, job);
        // Finishing and handing back cannot race: this one task does either the one or the other.
        // A handler that has returned always wins, and a handler that blocks its thread keeps the
        // lease, because this `select!` cannot run then.
        let outcome = tokio::select! {
            biased;
            outcome = handler => Some(outcome),
            () = self.stop.past(DRAIN_LIMIT) => None,
        };
        renewal.abort();
        // `None`: the drain limit has passed, and `select!` has dropped the handler.
        let Some(outcome) = outcome else {
            self.hand_back(tenant, job, token).await;
            return;
        };

        match outcome {
            Ok(()) => {
                finish_succeeded_with_follow_up(
                    &self.pool,
                    &self.config.app_key,
                    tenant,
                    job,
                    token,
                )
                .await;
            }
            Err(failure) => {
                tracing::warn!(
                    job = %job.id,
                    kind = job.kind,
                    permanent = failure.permanent,
                    %failure,
                    "job failed"
                );
                let outcome = if failure.deferred {
                    store::jobs::defer(&self.pool, tenant, job.id, token, failure.retry_after)
                        .await
                        .map(|changed| changed.then_some("pending".to_owned()))
                } else if failure.permanent {
                    store::finish_dead(&self.pool, tenant, job.id, token, &failure.message)
                        .await
                        .map(|changed| changed.then_some("dead".to_owned()))
                } else {
                    store::fail(
                        &self.pool,
                        tenant,
                        job.id,
                        token,
                        &failure.message,
                        failure.retry_after,
                    )
                    .await
                    .map(|finish| finish.status)
                };
                match outcome {
                    Ok(Some(status)) => tracing::info!(
                        job = %job.id,
                        kind = job.kind,
                        status,
                        "job finished"
                    ),
                    Ok(None) => tracing::warn!(
                        job = %job.id,
                        kind = job.kind,
                        "the lease was lost before the finish; nothing written"
                    ),
                    Err(error) => tracing::warn!(%error, job = %job.id, "finish failed"),
                }
            }
        }
    }

    /// Give a job this worker will not finish back to the queue, on the attempt it is on.
    ///
    /// Called only when the job's handler never started or has been dropped, so no handler of this
    /// process works on it any more. The write is fenced like every finish: when the lease was lost
    /// in the meantime it changes nothing. When it cannot be done, the lease simply runs out.
    async fn hand_back(&self, tenant: TenantId, job: &Job, token: Uuid) {
        if tokio::time::timeout(
            CLAIMS_RELEASED_LIMIT,
            conveyor_actions::invoke::abandoned_claims_released(),
        )
        .await
        .is_err()
        {
            tracing::warn!(
                job = %job.id,
                kind = job.kind,
                "an idempotency claim is still held; the job waits for its lease instead"
            );
            return;
        }
        match store::jobs::defer(&self.pool, tenant, job.id, token, Duration::ZERO).await {
            Ok(true) => tracing::info!(
                job = %job.id,
                kind = job.kind,
                "the worker stops; the job is handed back on the same attempt"
            ),
            Ok(false) => tracing::warn!(
                job = %job.id,
                kind = job.kind,
                "the lease was lost before the hand-back; nothing written"
            ),
            Err(error) => tracing::warn!(%error, job = %job.id, "hand-back failed"),
        }
    }
}

/// The handler of one claimed job, boxed in a stack frame of its own.
///
/// `run_job` holds it in a `select!`, which moves its operands; a debug build would copy the whole
/// dispatch future through the poll frame (see [`boxed_memory_consolidate`]).
#[inline(never)]
fn boxed_handler<'a>(
    worker: &'a Worker,
    tenant: TenantId,
    job: &'a Job,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), JobFailure>> + Send + 'a>> {
    Box::pin(async move {
        if crate::runner_dispatch::routes_to_runner(&worker.config, &job.kind) {
            crate::runner_dispatch::step(&worker.pool, &worker.config, tenant, job).await
        } else {
            run_job(
                &worker.pool,
                &worker.config,
                worker.licence.as_ref(),
                tenant,
                job,
            )
            .await
        }
    })
}

/// The worker's success arm: finish the claimed row under its lease token, then run the runner
/// result path's follow-up (§5.2 action 15, §6.6 step 5) — a successful `media.render_timeline`
/// job is finalized into its render documents.
///
/// The follow-up runs only when THIS worker's fenced finish wrote the success: a worker that lost
/// the lease writes nothing and finalizes nothing, so the winner is the one caller. It is
/// **best effort, by contract**: `studio.render_finalize` is idempotent, so a refusal or failure
/// there is logged and never reopens the job — an explicit re-invocation (the editor's panel, or
/// a tenant admin's recovery call) finalizes it later.
///
/// Public because the integration test drives this exact sequence, fenced finish included.
pub async fn finish_succeeded_with_follow_up(
    pool: &PgPool,
    app_key: &str,
    tenant: TenantId,
    job: &Job,
    token: Uuid,
) {
    match store::finish_succeeded(pool, tenant, job.id, token).await {
        Ok(true) => {
            tracing::info!(job = %job.id, kind = job.kind, "job succeeded");
            finalize_succeeded_render(pool, app_key, tenant, job).await;
        }
        Ok(false) => tracing::warn!(
            job = %job.id,
            kind = job.kind,
            "the lease was lost before the finish; nothing written"
        ),
        Err(error) => tracing::warn!(%error, job = %job.id, "finish failed"),
    }
}

/// The runner result path's follow-up after a job succeeds (§5.2 action 15, §6.6 step 5): a
/// successful `media.render_timeline` job is finalized into its render documents.
///
/// The kind check is the whole hook: no other kind is touched.
///
/// The call runs on the engine's in-process lane, [`conveyor_actions::invoke::Authority::Internal`],
/// which is constructed only inside this process — no HTTP, MCP or channel transport can reach it.
/// `studio:write` is deliberately held by the two human roles (§9.1) and excluded from
/// `kata_executor` so a machine credential can never finalize a person's edit; the runner result
/// path instead acts as the tenant's default active member (admin first) with the editor's role
/// token, because it is the success half of the render the person started with
/// `studio.render_start`. That identity is the operator CLI's own rule
/// (`admin::action::ActionCaller`, `store::identity::tenant_actor`) and it is required, not
/// cosmetic: the documents finalize writes carry a `created_by` FK, so a nil actor could not
/// write them. The audit row records `actor_kind = "service"` — the engine made the call.
///
/// Public so the integration test drives the exact function the worker calls.
pub async fn finalize_succeeded_render(pool: &PgPool, app_key: &str, tenant: TenantId, job: &Job) {
    if job.kind != conveyor_actions::media::RENDER_TIMELINE {
        return;
    }
    // The operator CLI's actor rule: the tenant's first active admin/member, never trusted from
    // a request. A tenant with no active member can finalize nothing; the job stays succeeded.
    let actor = match store::identity::tenant_actor(pool, tenant).await {
        Ok(Some(actor)) => actor,
        Ok(None) => {
            tracing::warn!(
                job = %job.id,
                tenant = %tenant,
                "studio.render_finalize skipped: the tenant has no active member to act as"
            );
            return;
        }
        Err(error) => {
            tracing::warn!(
                %error,
                job = %job.id,
                "studio.render_finalize skipped: read the tenant's actor"
            );
            return;
        }
    };
    let request = conveyor_actions::invoke::InvokeRequest {
        credential_alias: None,
        action: "studio.render_finalize".to_owned(),
        input: serde_json::json!({ "job_id": job.id }),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "service".to_owned(),
        role: Role::Member,
        policy: Default::default(),
        authority: conveyor_actions::invoke::Authority::Internal,
        request_id: Some(format!("studio.render_finalize:{}", job.id)),
        trace_id: Some(job.id.to_string()),
        depth: 1,
        app_key: app_key.to_owned(),
        usage: None,
    };
    match conveyor_actions::invoke::invoke(pool, conveyor_actions::registry(), tenant, request)
        .await
    {
        Ok(outcome) if (200..300).contains(&outcome.status) => {
            tracing::info!(job = %job.id, "the timeline render was finalized");
        }
        Ok(outcome) => tracing::warn!(
            job = %job.id,
            status = outcome.status,
            "studio.render_finalize refused; the job stays succeeded and an explicit retry can \
             still finalize"
        ),
        Err(error) => tracing::warn!(
            job = %job.id,
            %error,
            "studio.render_finalize failed; the job stays succeeded and an explicit retry can \
             still finalize"
        ),
    }
}

/// Invoke one scheduled internal action as the tenant's own service actor (the same identity
/// rule as `finalize_succeeded_render`): the actor comes from the store, never from a request.
async fn invoke_scheduled_action(
    pool: &PgPool,
    app_key: &str,
    tenant: TenantId,
    action: &str,
    input: serde_json::Value,
) -> Result<(), JobFailure> {
    let actor = match store::identity::tenant_actor(pool, tenant).await {
        Ok(Some(actor)) => actor,
        Ok(None) => {
            tracing::warn!(action, tenant = %tenant, "scheduled action skipped: no active tenant member");
            return Ok(());
        }
        Err(error) => {
            return Err(JobFailure::retryable(format!(
                "{action}: read the tenant actor: {error}"
            )));
        }
    };
    let request = conveyor_actions::invoke::InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "service".to_owned(),
        // The scheduled book actions carry `cards:write` / `messages:write`, which are
        // admin-granted scopes; the tenant's service actor is the admin role for these ticks.
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::invoke::Authority::Internal,
        request_id: Some(format!("{action}:{}", Uuid::now_v7())),
        trace_id: None,
        depth: 1,
        app_key: app_key.to_owned(),
        usage: None,
    };
    match conveyor_actions::invoke::invoke(pool, conveyor_actions::registry(), tenant, request)
        .await
    {
        Ok(outcome) if (200..300).contains(&outcome.status) => Ok(()),
        Ok(outcome) if (400..500).contains(&outcome.status) => Err(JobFailure::permanent(format!(
            "{action} refused with status {}",
            outcome.status
        ))),
        Ok(outcome) => Err(JobFailure::retryable(format!(
            "{action} refused with status {}",
            outcome.status
        ))),
        Err(error) => Err(JobFailure::retryable(format!("{action} failed: {error}"))),
    }
}

/// One uuid out of a job payload, or a permanent failure naming what is missing.
fn payload_uuid(payload: &serde_json::Value, key: &str) -> Result<Uuid, JobFailure> {
    payload
        .get(key)
        .and_then(serde_json::Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .ok_or_else(|| JobFailure::permanent(format!("the job payload has no usable `{key}`")))
}

/// Run one claimed job, its row id included.
///
/// The id is what an arm needs to record a result on the row it is running
/// (`store::jobs::record_result`). `run_kind` deliberately cannot supply one, so a kind that
/// requires it refuses there instead of writing to no row — which is why the tests below that
/// exercise the whole dispatch use this entry point.
pub async fn run_job(
    pool: &PgPool,
    config: &Config,
    licence: Option<&LicenceSyncClient>,
    tenant: TenantId,
    job: &Job,
) -> Result<(), JobFailure> {
    dispatch(
        pool,
        config,
        licence,
        tenant,
        Some(job.id),
        &job.kind,
        &job.payload,
    )
    .await
}

/// Run one job kind **without** a row. Public so tests exercise the exact dispatch the worker
/// uses; a kind that records a result on its own row needs [`run_job`] and refuses here.
pub async fn run_kind(
    pool: &PgPool,
    config: &Config,
    licence: Option<&LicenceSyncClient>,
    tenant: TenantId,
    kind: &str,
    payload: &serde_json::Value,
) -> Result<(), JobFailure> {
    dispatch(pool, config, licence, tenant, None, kind, payload).await
}

/// Box `memory.consolidate`'s future in a separate stack frame.
///
/// `memory_consolidate::run` grew into the largest arm of `dispatch`'s future. In a debug build
/// the inline `Box::pin(run(..))` temporary stayed in `dispatch`'s poll frame and overflowed the
/// 2 MiB test thread stack in `conveyor-server::process_step`; `#[inline(never)]` keeps the
/// future's construction in this helper's frame and only the boxed pointer in `dispatch`.
#[inline(never)]
fn boxed_memory_consolidate<'a>(
    pool: &'a PgPool,
    tenant: TenantId,
    payload: &'a serde_json::Value,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), JobFailure>> + Send + 'a>> {
    Box::pin(crate::memory_consolidate::run(pool, tenant, payload))
}

async fn dispatch(
    pool: &PgPool,
    config: &Config,
    licence: Option<&LicenceSyncClient>,
    tenant: TenantId,
    job_id: Option<Uuid>,
    kind: &str,
    payload: &serde_json::Value,
) -> Result<(), JobFailure> {
    match kind {
        "event.prune" | "run.prune" | "run.resume" | "prompt_audit.run" | "eval.audit.run"
        | "delivery.send" | "copilot.turn.reap" | "book.followup.run" => {
            dispatch_group_1(pool, config, tenant, kind, payload).await?
        }
        "job.prune"
        | "delivery.prune"
        | "run.reap"
        | "memory.consolidate"
        | "eval.prune"
        | "approval.closed.emit"
        | "copilot.turn.drain"
        | "book.downloads.expire" => dispatch_group_2(pool, config, tenant, kind, payload).await?,
        "model.prune"
        | "idempotency.sweep"
        | "process.step"
        | "eval.case.run"
        | "inference_call.prune"
        | "project_request.timeout"
        | "copilot.proposal.sweep"
        | "book.coaching.reap" => dispatch_group_3(pool, config, tenant, kind, payload).await?,
        "validation.prune"
        | "licence.sync"
        | "workflow.node"
        | "eval.regrade"
        | "prompt_audit.prune"
        | "interaction.dispatch"
        | "copilot.proposal.execute"
        | "benchmark.case.produce" => {
            dispatch_group_4(pool, config, licence, tenant, kind, payload).await?
        }
        "document.purge"
        | "upstream_token.refresh"
        | "workflow.start"
        | "eval.grade"
        | "card.lease_sweep"
        | "interaction.close"
        | "benchmark.run.poll"
        | "benchmark.improvement.run" => {
            dispatch_group_5(pool, config, tenant, kind, payload).await?
        }
        "publish.design" | "webhook.deliver" | "wip.pull" | "eval.run.tick" | "card.claim"
        | "quality.score" | "benchmark.reap" | "youtube.upload" | "tranche.advance" => {
            dispatch_group_6(pool, config, tenant, job_id, kind, payload).await?
        }
        "action_invocation.prune"
        | "run.execute"
        | store::run::ERR_CARD_KIND
        | "eval.reap"
        | "approval.expire"
        | "model.validate"
        | "runner.reap" => dispatch_group_7(pool, config, tenant, kind, payload).await?,
        other => {
            return Err(JobFailure::permanent(format!(
                "unknown job kind {other:?}: this build registers event.prune, job.prune, \
                 model.prune, validation.prune, idempotency.sweep, licence.sync, \
                 webhook.deliver, run.execute, run.resume, run.reap, process.step, workflow.node, card.lease_sweep, \
                 card.claim, approval.expire, delivery.send, approval.closed.emit, \
                 quality.score, model.validate, copilot.turn.reap, copilot.proposal.sweep, \
                 copilot.proposal.execute, benchmark.run.poll, benchmark.reap, \
                 eval.case.run, eval.regrade, eval.grade, eval.run.tick, eval.reap, \
                 document.purge, publish.design, procedure.ingest, youtube.upload, \
                 tranche.advance and memory.consolidate"
            )));
        }
    }
    Ok(())
}

async fn dispatch_group_1(
    pool: &PgPool,
    config: &Config,
    tenant: TenantId,
    kind: &str,
    payload: &serde_json::Value,
) -> Result<(), JobFailure> {
    let db = |error: sqlx::Error| JobFailure::retryable(format!("database: {error}"));
    match kind {
        "event.prune" => {
            let deleted = store::prune::event_prune(
                pool,
                tenant,
                store::prune::EVENT_RETENTION_DAYS,
                store::prune::PRUNE_BATCH,
            )
            .await
            .map_err(db)?;
            tracing::info!(tenant = %tenant, deleted, "event.prune");
        }
        "run.prune" => {
            let deleted = store::prune::run_prune(
                pool,
                tenant,
                store::prune::RUN_RETENTION_DAYS,
                store::prune::PRUNE_BATCH,
            )
            .await
            .map_err(db)?;
            tracing::info!(tenant = %tenant, deleted, "run.prune");
        }
        "run.resume" => run_resume(pool, tenant, &config.app_key, payload).await?,
        // S16: one bounded model call over the deterministic inventory.
        "prompt_audit.run" => {
            crate::prompt_audit_run::run(pool, tenant, &config.app_key, payload).await?
        }
        // S19 Part C: one health audit; `eval_audits.start` enqueues it.
        "eval.audit.run" => crate::eval_audit::run(pool, tenant, &config.app_key, payload).await?,
        "delivery.send" => delivery_send(pool, tenant, payload).await?,
        // S10 — the copilot. The reap and the sweep are schedule rows; the execute kind is one job
        // per approved proposal, queued by the sweep with `dedupe_key = proposal:<id>`.
        "copilot.turn.reap" => copilot_turn_reap(pool, tenant).await?,
        // #2377 U2: the book campaign's schedule ticks. The due card is chosen by `card.start_at`
        // inside the action, never by the cron; each tick is bounded and idempotent.
        "book.followup.run" => {
            invoke_scheduled_action(
                pool,
                &config.app_key,
                tenant,
                "book.followup_run",
                serde_json::json!({ "limit": 100 }),
            )
            .await?
        }
        _ => {
            return Err(JobFailure::permanent(format!(
                "unknown job kind {kind:?}: not routed to this dispatch group"
            )));
        }
    }
    Ok(())
}
async fn dispatch_group_2(
    pool: &PgPool,
    config: &Config,
    tenant: TenantId,
    kind: &str,
    payload: &serde_json::Value,
) -> Result<(), JobFailure> {
    let db = |error: sqlx::Error| JobFailure::retryable(format!("database: {error}"));
    match kind {
        "job.prune" => {
            let deleted = store::prune::job_prune(
                pool,
                tenant,
                store::prune::JOB_RETENTION_DAYS,
                store::prune::PRUNE_BATCH,
            )
            .await
            .map_err(db)?;
            tracing::info!(tenant = %tenant, deleted, "job.prune");
        }
        "delivery.prune" => {
            let deleted = store::prune::delivery_prune(
                pool,
                tenant,
                store::prune::DELIVERY_RETENTION_DAYS,
                store::prune::PRUNE_BATCH,
            )
            .await
            .map_err(db)?;
            tracing::info!(tenant = %tenant, deleted, "delivery.prune");
        }
        "run.reap" => run_reap(pool, tenant).await?,
        // S15: one digest per card, enqueued by the terminal run transition (no sweep).
        "memory.consolidate" => boxed_memory_consolidate(pool, tenant, payload).await?,
        // The eval transcript is the bulk of a run; 90 days (data-architecture §6).
        "eval.prune" => {
            let deleted = store::prune::eval_trace_prune(
                pool,
                tenant,
                store::prune::EVAL_TRACE_RETENTION_DAYS,
                store::prune::PRUNE_BATCH,
            )
            .await
            .map_err(db)?;
            tracing::info!(tenant = %tenant, deleted, "eval.prune");
        }
        "approval.closed.emit" => approval_closed_emit(pool, tenant).await?,
        // S10 — a turn accepted with `?mode=async`: run it once, here, and publish its terminal
        // state. A second delivery of a finished turn is a no-op (the terminal write is guarded).
        "copilot.turn.drain" => {
            conveyor_api::copilot::turns::drain(pool, &config.app_key, tenant, payload)
                .await
                .map_err(JobFailure::retryable)?
        }
        "book.downloads.expire" => {
            invoke_scheduled_action(
                pool,
                &config.app_key,
                tenant,
                "book.downloads_expire",
                serde_json::json!({}),
            )
            .await?
        }
        _ => {
            return Err(JobFailure::permanent(format!(
                "unknown job kind {kind:?}: not routed to this dispatch group"
            )));
        }
    }
    Ok(())
}
async fn dispatch_group_3(
    pool: &PgPool,
    config: &Config,
    tenant: TenantId,
    kind: &str,
    payload: &serde_json::Value,
) -> Result<(), JobFailure> {
    let db = |error: sqlx::Error| JobFailure::retryable(format!("database: {error}"));
    match kind {
        "model.prune" => {
            let deleted = store::prune::model_revision_prune(
                pool,
                tenant,
                store::prune::MODEL_REVISION_KEEP,
                store::prune::PRUNE_BATCH,
            )
            .await
            .map_err(db)?;
            let documents = store::prune::document_revision_prune(
                pool,
                tenant,
                store::prune::DOCUMENT_REVISION_KEEP,
                store::prune::PRUNE_BATCH,
            )
            .await
            .map_err(db)?;
            tracing::info!(tenant = %tenant, deleted, documents, "model.prune");
        }
        "idempotency.sweep" => {
            let deleted = store::prune::idempotency_sweep(pool, tenant, store::prune::PRUNE_BATCH)
                .await
                .map_err(db)?;
            tracing::info!(tenant = %tenant, deleted, "idempotency.sweep");
        }
        "process.step" => process_step(pool, tenant, &config.app_key, payload).await?,
        // S19 Part B: one `(case, rep)` of one eval run, and the two supervisors that finalise
        // and abandon it. The driver writes the slot or an `eval_attempt_error`, never both.
        "eval.case.run" => {
            let run_id = payload_uuid(payload, "run_id")?;
            let case_id = payload_uuid(payload, "case_id")?;
            let rep = payload
                .get("rep")
                .and_then(serde_json::Value::as_i64)
                .and_then(|rep| i32::try_from(rep).ok())
                .unwrap_or(0);
            crate::eval_runner::run_case(pool, &config.app_key, tenant, run_id, case_id, rep)
                .await?
        }
        "inference_call.prune" => {
            let deleted = store::prune::inference_call_prune(
                pool,
                tenant,
                store::prune::INFERENCE_CALL_RETENTION_DAYS,
                store::prune::PRUNE_BATCH,
            )
            .await
            .map_err(db)?;
            tracing::info!(tenant = %tenant, deleted, "inference_call.prune");
        }
        // S07 §5.4: a `draft` intake still unresolved after the 24 h window is expired in
        // place and announced on its own topic (S06 §5.3's `project_request.timeout`).
        "project_request.timeout" => project_request_timeout(pool, tenant).await?,
        "copilot.proposal.sweep" => copilot_proposal_sweep(pool, tenant).await?,
        "book.coaching.reap" => {
            invoke_scheduled_action(
                pool,
                &config.app_key,
                tenant,
                "book.coaching_reap",
                serde_json::json!({ "idle_minutes": 15, "batch": 200 }),
            )
            .await?
        }
        _ => {
            return Err(JobFailure::permanent(format!(
                "unknown job kind {kind:?}: not routed to this dispatch group"
            )));
        }
    }
    Ok(())
}
async fn dispatch_group_4(
    pool: &PgPool,
    config: &Config,
    licence: Option<&LicenceSyncClient>,
    tenant: TenantId,
    kind: &str,
    payload: &serde_json::Value,
) -> Result<(), JobFailure> {
    let db = |error: sqlx::Error| JobFailure::retryable(format!("database: {error}"));
    match kind {
        "validation.prune" => {
            let deleted = store::prune::validation_run_prune(
                pool,
                tenant,
                store::prune::VALIDATION_RUN_RETENTION_DAYS,
                store::prune::PRUNE_BATCH,
            )
            .await
            .map_err(db)?;
            tracing::info!(tenant = %tenant, deleted, "validation.prune");
        }
        "licence.sync" => {
            let Some(client) = licence else {
                return Err(JobFailure::permanent(
                    "LICENCES_BASE_URL is not set; licence.sync cannot run",
                ));
            };
            let outcome = client
                .fetch(tenant, &config.app_key)
                .await
                .map_err(|error| JobFailure::retryable(format!("licence sync: {error}")))?;
            store::licence::upsert(
                pool,
                tenant,
                &config.app_key,
                &store::LicenceUpsert {
                    status: outcome.status.clone(),
                    expires_at: outcome.expires_at,
                    raw: outcome.raw,
                },
            )
            .await
            .map_err(db)?;
            tracing::info!(
                tenant = %tenant,
                status = outcome.status,
                expires_at = ?outcome.expires_at,
                "licence.sync"
            );
        }
        // S13: one node attempt of a workflow run (the run's single driving tick).
        "workflow.node" => workflow_node(pool, tenant, &config.app_key, payload).await?,
        // S20: re-grade one STORED slot under the run's (new) version. No pipeline call — the
        // output comes from the source transcript, so no subject tokens are billed.
        "eval.regrade" => {
            let run_id = payload_uuid(payload, "run_id")?;
            let case_id = payload_uuid(payload, "case_id")?;
            let source_run_id = payload_uuid(payload, "source_run_id")?;
            let source_case_id = payload_uuid(payload, "source_case_id")?;
            let rep = payload
                .get("rep")
                .and_then(serde_json::Value::as_i64)
                .and_then(|rep| i32::try_from(rep).ok())
                .unwrap_or(0);
            crate::eval_runner::regrade_case(
                pool,
                &config.app_key,
                tenant,
                run_id,
                case_id,
                rep,
                source_run_id,
                source_case_id,
            )
            .await?
        }
        "prompt_audit.prune" => {
            let deleted = store::prune::prompt_audit_prune(
                pool,
                tenant,
                store::prune::PROMPT_AUDIT_RETENTION_DAYS,
                store::prune::PRUNE_BATCH,
            )
            .await
            .map_err(db)?;
            tracing::info!(tenant = %tenant, deleted, "prompt_audit.prune");
        }
        "interaction.dispatch" => interaction_dispatch(pool, tenant).await?,
        "copilot.proposal.execute" => {
            copilot_proposal_execute(pool, config, tenant, payload).await?
        }
        // S18 — the conveyor arm's producer (one case per job) and the improvement loop's verdict.
        "benchmark.case.produce" => {
            crate::benchmark_producer::produce(pool, tenant, &config.app_key, payload).await?
        }
        _ => {
            return Err(JobFailure::permanent(format!(
                "unknown job kind {kind:?}: not routed to this dispatch group"
            )));
        }
    }
    Ok(())
}
async fn dispatch_group_5(
    pool: &PgPool,
    config: &Config,
    tenant: TenantId,
    kind: &str,
    payload: &serde_json::Value,
) -> Result<(), JobFailure> {
    let db = |error: sqlx::Error| JobFailure::retryable(format!("database: {error}"));
    match kind {
        // The purge half of `documents.delete`: the action writes the tombstone and enqueues this; the job
        // removes the object and clears the pointer. Split this way, a bucket outage cannot make a delete
        // fail — it makes the purge retry.
        "document.purge" => {
            let document_id = payload
                .get("document_id")
                .and_then(Value::as_str)
                .and_then(|raw| uuid::Uuid::parse_str(raw).ok())
                .ok_or_else(|| JobFailure::permanent("document.purge needs a document_id"))?;
            let mut tx = store::begin_scoped(pool, tenant).await.map_err(db)?;
            let record = store::document::get_document_tx(&mut tx, tenant, document_id)
                .await
                .map_err(|error| match error {
                    store::document::DocumentStoreError::Database(error) => db(error),
                    other => JobFailure::permanent(format!("document.purge: {other}")),
                })?;
            // A row that is gone (tenant deleted, database restored) is not a failure: there are no bytes to
            // remove that anything still names.
            //
            // ⚠️ The `status == "deleted"` guard is load-bearing and was added after the test caught its
            // absence: a job payload naming a LIVE document must not remove its bytes. Without the guard the
            // object is deleted first and only then does `clear_object_tx` refuse the row, leaving an active
            // document pointing at nothing.
            if let Some(record) = record
                && record.status == "deleted"
            {
                let had_object = record.object_key.is_some();
                let had_body = record.body.is_some();
                if had_object || had_body {
                    // A text output has no object; only an object-backed document needs the store.
                    if let Some(key) = record.object_key.clone() {
                        let objects = conveyor_actions::integrations::objects::Objects::from_env()
                            .ok_or_else(|| {
                                JobFailure::permanent("object storage is not configured")
                            })?;
                        objects.delete(&key).await.map_err(|error| {
                            JobFailure::retryable(format!("object storage: {error}"))
                        })?;
                    }
                    store::document::clear_object_tx(&mut tx, tenant, document_id)
                        .await
                        .map_err(|error| {
                            JobFailure::retryable(format!("clear the document content: {error}"))
                        })?;
                    // The revisions hold the same content; a purge removes them with the body.
                    let revisions =
                        store::document::delete_revisions_tx(&mut tx, tenant, document_id)
                            .await
                            .map_err(|error| {
                                JobFailure::retryable(format!(
                                    "remove the document history: {error}"
                                ))
                            })?;
                    let mut changed = Vec::new();
                    if had_object {
                        changed.push("object_key");
                    }
                    if had_body {
                        changed.push("body");
                    }
                    if revisions > 0 {
                        changed.push("revisions");
                    }
                    let event = store::NewEvent {
                        topic: format!("document:{document_id}"),
                        event_type: "document.updated".to_owned(),
                        aggregate_type: "document".to_owned(),
                        aggregate_id: document_id,
                        payload: serde_json::json!({"id": document_id, "changed": changed}),
                        correlation_id: None,
                        causation_id: None,
                    };
                    store::outbox::append(&mut tx, tenant, &event)
                        .await
                        .map_err(|error| {
                            JobFailure::retryable(format!("append the purge event: {error}"))
                        })?;
                    tracing::info!(tenant = %tenant, document = %document_id, "document.purge");
                }
            }
            tx.commit().await.map_err(db)?;
        }
        "upstream_token.refresh" => {
            // #1768: the licences mint caps a token at 60 minutes, so this job re-mints the
            // tenant's existing minted rows every 15 minutes. A missing minter is a deployment
            // fault (permanent); a refused or failed row is logged and the next tick retries.
            let Some(base) = config.licences_base_url.as_deref() else {
                return Err(JobFailure::permanent(
                    "LICENCES_BASE_URL is not set; upstream_token.refresh cannot run",
                ));
            };
            let creds = config
                .bundle_minter_credentials()
                .map_err(JobFailure::permanent)?;
            let minter = LicenceSyncClient::with_credentials(base, creds)
                .map_err(|error| JobFailure::permanent(format!("bundle minter client: {error}")))?;
            // The standalone `conveyor` licence token mints as the session client. An absent
            // credential is not fatal to the whole tick: the other rows still refresh and the
            // `image_gen.token` row reports the named refusal.
            let mut session_error: Option<String> = None;
            let session_client =
                match config.session_client_credentials() {
                    Ok(creds) => Some(LicenceSyncClient::with_credentials(base, creds).map_err(
                        |error| JobFailure::permanent(format!("session client: {error}")),
                    )?),
                    Err(error) => {
                        session_error = Some(error);
                        None
                    }
                };
            let clients = crate::admin::upstream_tokens::MintClients {
                bundle_minter: Some(&minter),
                session_client: session_client.as_ref(),
                bundle_minter_error: None,
                session_client_error: session_error.as_deref(),
            };
            let report =
                crate::admin::upstream_tokens::refresh_minted_tokens(pool, clients, tenant).await;
            for filled in &report.refreshed {
                tracing::info!(
                    tenant = %tenant,
                    secret = filled.secret,
                    expires_at = ?filled.expires_at,
                    "upstream_token.refresh"
                );
            }
            for secret in &report.skipped {
                tracing::debug!(
                    tenant = %tenant,
                    secret = *secret,
                    "upstream_token.refresh skipped a BYO/raw row"
                );
            }
            for secret in &report.kept {
                tracing::debug!(
                    tenant = %tenant,
                    secret = *secret,
                    "upstream_token.refresh kept a fresh licence token"
                );
            }
            for (secret, error) in &report.failed {
                tracing::warn!(
                    tenant = %tenant,
                    secret = *secret,
                    %error,
                    "upstream_token.refresh failed"
                );
            }
        }
        // S13 named flows: a schedule starts a published workflow by key. This is the one
        // non-action start path, and it shares `start_published_tx`. (`run.failed` no longer
        // comes through here: S13 §5.8 enqueues `err.card` instead.)
        "workflow.start" => workflow_start(pool, config, tenant, payload).await?,
        // S19's per-output path (migration 0034): one stored output graded once against the
        // eval's current instrument. `eval_grades.create` writes the pending row and queues it.
        "eval.grade" => {
            crate::eval_worker::grade_output(pool, &config.app_key, tenant, payload).await?
        }
        "card.lease_sweep" => card_lease_sweep(pool, tenant, &config.app_key).await?,
        "interaction.close" => interaction_close(pool, tenant).await?,
        // S17 — one bounded benchmark driver tick, and the reaper that fails a stalled one.
        "benchmark.run.poll" => crate::benchmark_worker::poll(pool, tenant, payload).await?,
        "benchmark.improvement.run" => {
            crate::benchmark_improvement::run(pool, tenant, &config.app_key, payload).await?
        }
        _ => {
            return Err(JobFailure::permanent(format!(
                "unknown job kind {kind:?}: not routed to this dispatch group"
            )));
        }
    }
    Ok(())
}
async fn dispatch_group_6(
    pool: &PgPool,
    config: &Config,
    tenant: TenantId,
    job_id: Option<Uuid>,
    kind: &str,
    payload: &serde_json::Value,
) -> Result<(), JobFailure> {
    let db = |error: sqlx::Error| JobFailure::retryable(format!("database: {error}"));
    match kind {
        // C7 — the tranche/programme driver: start ready projects in the unique active tranche
        // and request (never approve) its end-of-tranche review.
        "tranche.advance" => {
            crate::tranche_driver::run(pool, &config.app_key, tenant, payload).await?;
        }
        // The console's Publish button: build the public pack and open the pack PR. The job
        // has one attempt (the action enqueues `max_attempts = 1`), so a failure after the PR is
        // opened is dead with the URL in `last_error`, never a second PR.
        "publish.design" => {
            crate::publish::run(pool, tenant, payload).await?;
        }
        "webhook.deliver" => {
            // The job carries `{subscription_id, body}`; URL and secret are read again at
            // send time, so an update or a deletion takes effect for queued jobs.
            let subscription_id = payload
                .get("subscription_id")
                .and_then(serde_json::Value::as_str)
                .and_then(|raw| uuid::Uuid::parse_str(raw).ok())
                .ok_or_else(|| {
                    JobFailure::permanent("webhook.deliver payload has no usable subscription_id")
                })?;
            let body = payload
                .get("body")
                .cloned()
                .ok_or_else(|| JobFailure::permanent("webhook.deliver payload has no body"))?;
            let Some(target) = store::webhook::delivery_target(pool, tenant, subscription_id)
                .await
                .map_err(|error| match error {
                    store::webhook::WebhookStoreError::Database(error) => db(error),
                    // A missing KEK is configuration: fixable, so the delivery is worth retrying.
                    store::webhook::WebhookStoreError::Secret(
                        store::secret::SecretError::KeyUnavailable,
                    ) => JobFailure::retryable(
                        "webhook secret: the secret key is not configured".to_owned(),
                    ),
                    // An unopenable secret never opens on a retry.
                    other => JobFailure::permanent(format!("webhook secret: {other}")),
                })?
            else {
                return Err(JobFailure::permanent(
                    "the webhook subscription no longer exists in this tenant",
                ));
            };
            if !target.active {
                tracing::info!(
                    webhook = %target.id,
                    "the subscription is inactive; the queued delivery is dropped"
                );
                return Ok(());
            }
            let secret = target
                .secret
                .as_deref()
                .map(|bytes| String::from_utf8_lossy(bytes).into_owned());
            let outcome = conveyor_actions::board::webhooks::deliver_once(
                target.id,
                &target.url,
                secret.as_deref(),
                &body,
            )
            .await;
            if !outcome.ok {
                return Err(JobFailure::retryable(format!(
                    "webhook {} answered {:?}: {}",
                    target.id,
                    outcome.status_code,
                    outcome.error.unwrap_or_default()
                )));
            }
            tracing::info!(
                webhook = %target.id,
                status = ?outcome.status_code,
                duration_ms = outcome.duration_ms,
                "webhook delivered"
            );
        }
        // S13 named flows: the old `wip.pull` platform job (a schedule carries the board).
        "wip.pull" => wip_pull(pool, config, tenant, payload).await?,
        "eval.run.tick" => crate::eval_worker::tick(pool, tenant).await?,
        "card.claim" => card_claim(pool, tenant, payload).await?,
        "quality.score" => quality_score(pool, tenant, payload).await?,
        "benchmark.reap" => crate::benchmark_worker::reap(pool, tenant).await?,
        // #182 slice B: upload one document to the tenant's own YouTube channel. The row id is
        // required, not optional: the recorded `video_id` lives on this job's own payload and is
        // the retry's evidence that the upload already happened.
        "youtube.upload" => {
            let job_id = job_id.ok_or_else(|| {
                JobFailure::permanent(
                    "youtube.upload records its video id on the job row; it cannot run without one",
                )
            })?;
            crate::youtube_upload::run(pool, tenant, job_id, payload).await?
        }
        _ => {
            return Err(JobFailure::permanent(format!(
                "unknown job kind {kind:?}: not routed to this dispatch group"
            )));
        }
    }
    Ok(())
}
async fn dispatch_group_7(
    pool: &PgPool,
    config: &Config,
    tenant: TenantId,
    kind: &str,
    payload: &serde_json::Value,
) -> Result<(), JobFailure> {
    let db = |error: sqlx::Error| JobFailure::retryable(format!("database: {error}"));
    match kind {
        // T16/v1-p57-1: the SOP conversion is no longer a bespoke job arm. It runs as the
        // `procedure.author` process's computed step (`process.step`), so every intake is a run
        // row on the published process; there is deliberately no `procedure.ingest` handler.
        "action_invocation.prune" => {
            let deleted = store::prune::action_invocation_prune(
                pool,
                tenant,
                store::prune::ACTION_INVOCATION_RETENTION_DAYS,
                store::prune::PRUNE_BATCH,
            )
            .await
            .map_err(db)?;
            tracing::info!(tenant = %tenant, deleted, "action_invocation.prune");
        }
        "run.execute" => run_execute(pool, tenant, &config.app_key, payload).await?,
        // S13 §5.8: a failed run's handler — move the card to waiting, comment, start the coach.
        store::run::ERR_CARD_KIND => err_card(pool, config, tenant, payload).await?,
        "eval.reap" => crate::eval_worker::reap(pool, tenant).await?,
        "approval.expire" => approval_expire(pool, tenant, &config.app_key).await?,
        "model.validate" => model_validate(pool, tenant, payload).await?,
        // #144 — the runner's housekeeping. Dispatching and polling are not string kinds: a job
        // whose kind has an image in `CONVEYOR_RUNNER_IMAGES` is handled by `runner_dispatch`
        // BEFORE this match (see `tick`), because the step needs the job row and its lease.
        "runner.reap" => crate::runner_dispatch::reap(pool, config, tenant).await?,
        _ => {
            return Err(JobFailure::permanent(format!(
                "unknown job kind {kind:?}: not routed to this dispatch group"
            )));
        }
    }
    Ok(())
}

// ── S06-1: runs, claims and gates ────────────────────────────────────────────────────────
//
// Each handler writes its state change and its outbox row in ONE tenant-scoped transaction
// (CONTRACT §7), and each is idempotent on `(kind, dedupe_key)` through the job queue: a
// reclaimed job repeats the handler, so a handler that finds the work already done must
// finish quietly rather than emit a second event.

/// Fill one tenant-tick's claim budget from the in-flight semaphore.
///
/// The budget is `min(free permits, cap)`, where `cap` is the per-tenant batch. Every permit is
/// held until its own spawned task drops it, so a claimed job can never wait for a slot; a
/// claim error releases the whole budget by dropping the vector. Zero free permits yields an
/// empty budget and therefore no claim.
fn take_claim_budget(
    semaphore: &Arc<tokio::sync::Semaphore>,
    cap: usize,
) -> Vec<tokio::sync::OwnedSemaphorePermit> {
    let budget = semaphore.available_permits().min(cap);
    let mut permits = Vec::with_capacity(budget);
    for _ in 0..budget {
        match Arc::clone(semaphore).try_acquire_owned() {
            Ok(permit) => permits.push(permit),
            Err(_) => break,
        }
    }
    permits
}

/// True when the tenant's andon cord is pulled.
///
/// A tenant with no row has never pulled the cord (the row is created on first engage), so
/// absence is `false`. A failed read is treated as PULLED: the cord is a safety stop, and the
/// allowed kinds (`delivery.send`, `approval.closed.emit`) still drain, so a database blip
/// pauses ordinary work instead of resuming it behind a cord nobody can read. `runs.create`
/// fails closed on the same state, so the two paths agree.
async fn andon_engaged(pool: &PgPool, tenant: TenantId) -> bool {
    let mut tx = match store::begin_scoped(pool, tenant).await {
        Ok(tx) => tx,
        Err(error) => {
            tracing::warn!(%error, tenant = %tenant, "andon: begin failed; pausing the tenant");
            return true;
        }
    };
    let state = store::andon::get_tx(&mut tx, tenant).await;
    let _ = tx.commit().await;
    match state {
        Ok(state) => state.is_some_and(|state| state.engaged),
        Err(error) => {
            tracing::warn!(%error, tenant = %tenant, "andon: read failed; pausing the tenant");
            true
        }
    }
}

/// `run.execute` — start, and for a bound run execute, one queued run.
///
/// The dispatch itself lives in `conveyor_actions::executor` (S21 step 4, ADR 0010): an unbound
/// run keeps the T0 `queued → running` hook, a bound run is re-checked against its pinned release
/// and handed to the executor its `executor_kind` names. A typed refusal there finishes the run
/// `failed` and returns success; only a database or transport failure is retried.
async fn run_execute(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    payload: &Value,
) -> Result<(), JobFailure> {
    let run_id = want_uuid(payload, "run_id", "run.execute")?;
    conveyor_actions::executor::execute_run(pool, tenant, app_key, run_id)
        .await
        .map_err(|failure| {
            if failure.deferred {
                // A still-moving poll (a coding job, GitHub checks, a pull request or merge not
                // listed yet): come back on the SAME attempt, spending none of the job's retries.
                JobFailure::deferred(failure.detail, RETRY_AFTER)
            } else if failure.retryable {
                JobFailure::retryable(failure.detail)
            } else {
                JobFailure::permanent(failure.detail)
            }
        })
}

/// `run.resume` — apply the draft an approved `executor` gate decided (S21 step 5, ADR 0011).
///
/// The approval action already recorded the L3 decision and settled the run `running`; this
/// handler only applies the draft and finishes the run. It never calls the model. A typed
/// inconsistency finishes the run `failed`; only a database failure is retried.
async fn run_resume(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    payload: &Value,
) -> Result<(), JobFailure> {
    let run_id = want_uuid(payload, "run_id", "run.resume")?;
    let approval_id = want_uuid(payload, "approval_id", "run.resume")?;
    let decision_id = want_uuid(payload, "decision_id", "run.resume")?;
    conveyor_actions::executor::resume_run(pool, tenant, app_key, run_id, approval_id, decision_id)
        .await
        .map_err(|failure| {
            if failure.retryable {
                JobFailure::retryable(failure.detail)
            } else {
                JobFailure::permanent(failure.detail)
            }
        })
}

/// `run.reap` — fail every run whose driving `run.execute`, `workflow.node` or `run.resume` job
/// died, and every card-scoped `running` run whose agent loop stopped beating (conveyor#2359 P6).
///
/// The store closes the runs in the caller's transaction (naming the dead job kind on the run's
/// `error_message`); this handler announces `run.failed` with `error_class='crashed'` for a dead
/// job (S06 §7 property c) and `error_class='overdue'` for a stalled loop, then enqueues `err.card`
/// for each. A crashed run is only here because no live job remains, so its announcement cannot
/// race a retry that would start it again; an overdue run's write is guarded on the same progress
/// predicate, so a beat between the read and the write leaves it running.
async fn run_reap(pool: &PgPool, tenant: TenantId) -> Result<(), JobFailure> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(retryable)?;
    let reaped = store::run::reap_dead_runs_tx(&mut tx, tenant)
        .await
        .map_err(run_failure)?;
    for (run_id, dead_job_id) in reaped {
        let Some(run) = store::run::get_run_tx(&mut tx, tenant, run_id)
            .await
            .map_err(run_failure)?
        else {
            continue;
        };
        let attempt = run.attempt;
        emit_event(
            &mut tx,
            tenant,
            &run_topic(run_id),
            "run",
            run_id,
            "run.failed",
            serde_json::json!({
                "run_id": run_id,
                "error_class": "crashed",
                "attempt": attempt,
            }),
        )
        .await?;
        // The estate's old `err.card` error trigger, now a run.failed consumer: the enqueue is
        // idempotent per run, so the several paths that can fail one run start one err.card.
        store::run::enqueue_run_failed_trigger_tx(&mut tx, tenant, run_id)
            .await
            .map_err(retryable)?;
        // S7.2 (CD-5.3): an ask-bound run whose driving job died gets its terminal failure
        // answer in the same reap transaction, so the question is never left hanging.
        let detail = run
            .error_message
            .clone()
            .unwrap_or_else(|| format!("the job {dead_job_id} died"));
        conveyor_actions::executor::write_back_ask_failure_tx(
            &mut tx,
            tenant,
            run_id,
            "run.crashed",
            &detail,
        )
        .await
        .map_err(|failure| {
            tracing::error!(
                run = %run_id,
                error = %failure.detail,
                retryable = failure.retryable,
                "run.reap: write back the crashed-run failure answer"
            );
            ask_write_back_failure(failure)
        })?;
    }

    // conveyor#2359 P6: a run-level sweep, distinct from the dead-job reap above. A `running`
    // run whose agent loop stopped beating (progress older than 2× its agent cap) fails
    // `error_class='overdue'`, and its message names the node, pending tool calls, resume tokens
    // and approvals. The store never deletes those rows; the announcement and the err.card
    // enqueue are the same pair the crashed path uses.
    let overdue = store::run::reap_overdue_runs_tx(&mut tx, tenant)
        .await
        .map_err(run_failure)?;
    for run in overdue {
        let Some(run_row) = store::run::get_run_tx(&mut tx, tenant, run.run_id)
            .await
            .map_err(run_failure)?
        else {
            continue;
        };
        let attempt = run_row.attempt;
        let detail = run.error_message;
        emit_event(
            &mut tx,
            tenant,
            &run_topic(run.run_id),
            "run",
            run.run_id,
            "run.failed",
            serde_json::json!({
                "run_id": run.run_id,
                "error_class": "overdue",
                "error_message": detail.as_str(),
                "attempt": attempt,
            }),
        )
        .await?;
        store::run::enqueue_run_failed_trigger_tx(&mut tx, tenant, run.run_id)
            .await
            .map_err(retryable)?;
        // S7.2 (CD-5.3): an ask-bound overdue run gets its terminal failure answer too.
        conveyor_actions::executor::write_back_ask_failure_tx(
            &mut tx,
            tenant,
            run.run_id,
            "run.overdue",
            &detail,
        )
        .await
        .map_err(|failure| {
            tracing::error!(
                run = %run.run_id,
                error = %failure.detail,
                retryable = failure.retryable,
                "run.reap: write back the overdue-run failure answer"
            );
            ask_write_back_failure(failure)
        })?;
    }

    // S11 step 8: a process run is driven by `process.step` jobs, never by `run.execute`, so
    // the sweep above cannot see one. Without this half a dead step job would leave the run
    // `running` forever and hold `uq_run_live` on its card.
    let reaped = store::process::reap_dead_process_runs_tx(&mut tx, tenant)
        .await
        .map_err(run_failure)?;
    for reaped in reaped {
        tracing::warn!(
            run = %reaped.run_id,
            job = %reaped.dead_job_id,
            "run.reap: the process.step job died; the run is failed"
        );
        for step in &reaped.steps {
            emit_event(
                &mut tx,
                tenant,
                &run_topic(reaped.run_id),
                "run",
                reaped.run_id,
                "run_step.changed",
                serde_json::json!({
                    "run_id": reaped.run_id,
                    "position": step.position,
                    "attempt": step.attempt,
                    "status": step.status,
                }),
            )
            .await?;
        }
        emit_event(
            &mut tx,
            tenant,
            &run_topic(reaped.run_id),
            "run",
            reaped.run_id,
            "run.failed",
            serde_json::json!({
                "run_id": reaped.run_id,
                "error_class": "crashed",
                "attempt": reaped.run_attempt,
            }),
        )
        .await?;
        store::run::enqueue_run_failed_trigger_tx(&mut tx, tenant, reaped.run_id)
            .await
            .map_err(retryable)?;
        // S7.2 (CD-5.3): an ask-bound process run reaped as failed still answers its question.
        let run_row = store::run::get_run_tx(&mut tx, tenant, reaped.run_id)
            .await
            .map_err(run_failure)?;
        let (error_class, detail) = match run_row {
            Some(row) => {
                let class = if row.error_class.as_deref() == Some("timeout") {
                    "run.timeout"
                } else {
                    "run.crashed"
                };
                (
                    class,
                    row.error_message
                        .unwrap_or_else(|| "the process.step job died".to_owned()),
                )
            }
            None => ("run.crashed", "the process.step job died".to_owned()),
        };
        conveyor_actions::executor::write_back_ask_failure_tx(
            &mut tx,
            tenant,
            reaped.run_id,
            error_class,
            &detail,
        )
        .await
        .map_err(|failure| {
            tracing::error!(
                run = %reaped.run_id,
                error = %failure.detail,
                retryable = failure.retryable,
                "run.reap: write back the failed-process-run failure answer"
            );
            ask_write_back_failure(failure)
        })?;
    }
    tx.commit().await.map_err(retryable)?;
    Ok(())
}

/// `process.step` — advance one step of a process run (S11 §6 step 8).
///
/// The executor owns everything except dispatch: it claims, resolves, invokes and records. This
/// arm only parses the job payload and maps the executor's failure to the job's retry policy.
async fn process_step(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    payload: &Value,
) -> Result<(), JobFailure> {
    let run_id = want_uuid(payload, "run_id", "process.step")?;
    let position = want_i32(payload, "position", "process.step")?;
    let attempt = want_i32(payload, "attempt", "process.step")?;
    conveyor_actions::process::step::execute_step(pool, tenant, app_key, run_id, position, attempt)
        .await
        .map_err(|failure| {
            if failure.retryable {
                JobFailure::retryable(failure.message)
            } else {
                JobFailure::permanent(failure.message)
            }
        })
}

/// `workflow.start` — start a published workflow by key (the schedule seam).
///
/// The seam exists because a schedule row needs to name a workflow without going through the
/// action transport. The job carries the same fields the action does, and the start itself is
/// [`conveyor_actions::workflow::runs::start_by_key_tx`] — never a second run machine.
async fn workflow_start(
    pool: &PgPool,
    config: &Config,
    tenant: TenantId,
    payload: &Value,
) -> Result<(), JobFailure> {
    const KIND: &str = "workflow.start";
    let workflow_key = payload
        .get("workflow_key")
        .and_then(Value::as_str)
        .ok_or_else(|| JobFailure::permanent(format!("{KIND} payload has no workflow_key")))?;
    let project_id = want_uuid(payload, "project_id", KIND)?;
    let card_id = match payload.get("card_id") {
        None | Some(Value::Null) => None,
        Some(Value::String(raw)) => Some(Uuid::parse_str(raw).map_err(|_| {
            JobFailure::permanent(format!("{KIND} payload has an unusable card_id"))
        })?),
        Some(_) => {
            return Err(JobFailure::permanent(format!(
                "{KIND} payload has an unusable card_id"
            )));
        }
    };
    let inputs = payload.get("inputs").cloned().unwrap_or(Value::Null);
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
    let ctx = conveyor_actions::workflow::runs::service_ctx(tenant, &config.app_key);
    conveyor_actions::workflow::runs::start_by_key_tx(
        &mut tx,
        &ctx,
        workflow_key,
        project_id,
        card_id,
        inputs,
        None,
    )
    .await
    .map_err(|error| {
        if error.status >= 500 {
            JobFailure::retryable(error.to_string())
        } else if error.code == "live_run_exists" {
            // A scheduled occurrence whose project/card already holds its one live run is
            // waiting for the slot, not failing permanently: defer it on the same attempt so
            // catch-up keeps the job pending instead of consuming the occurrence with no run.
            JobFailure::deferred(error.to_string(), RETRY_AFTER)
        } else {
            JobFailure::permanent(error.to_string())
        }
    })?;
    tx.commit()
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
    Ok(())
}

/// `wip.pull` — the old R346 WIP pull, as a platform job.
///
/// The payload names the board, and one card when only that card may be pulled; the selection and
/// every move live in [`conveyor_actions::board::pull`], because a move must go through the action (the
/// matrix, the position and the event), not through a second writer.
async fn wip_pull(
    pool: &PgPool,
    config: &Config,
    tenant: TenantId,
    payload: &Value,
) -> Result<(), JobFailure> {
    use conveyor_actions::board::pull;

    let board_id = want_uuid(payload, "board_id", "wip.pull")?;
    let app_key = &config.app_key;
    // A yes to the coach's question names its one card (#4593).
    let pulled = if payload.get("card_id").is_some() {
        let card_id = want_uuid(payload, "card_id", "wip.pull")?;
        pull::wip_pull_card(pool, app_key, tenant, board_id, card_id).await
    } else {
        pull::wip_pull(pool, app_key, tenant, board_id).await
    };
    let outcome = pulled.map_err(|error| {
        if error.status >= 500 {
            JobFailure::retryable(error.to_string())
        } else {
            JobFailure::permanent(error.to_string())
        }
    })?;
    tracing::info!(
        %board_id,
        busy = outcome.busy,
        limit = ?outcome.limit,
        moved = outcome.moved,
        skipped = outcome.skipped,
        "wip.pull"
    );
    Ok(())
}

/// `err.card` — the `run.failed` computed handler (S13 §5.8).
///
/// The payload names the failed run; the card, the lane and the coach all resolve from it. The
/// sequence (move → comment → coach) lives in [`conveyor_actions::board::pull::err_card`] so it
/// runs through the real action layer and is idempotent on its own per-run keys. This arm only
/// parses the payload and maps a refusal to the job's retry policy.
async fn err_card(
    pool: &PgPool,
    config: &Config,
    tenant: TenantId,
    payload: &Value,
) -> Result<(), JobFailure> {
    let run_id = want_uuid(payload, "run_id", store::run::ERR_CARD_KIND)?;
    let outcome = conveyor_actions::board::pull::err_card(pool, &config.app_key, tenant, run_id)
        .await
        .map_err(|error| {
            if error.status >= 500 {
                JobFailure::retryable(error.to_string())
            } else {
                JobFailure::permanent(error.to_string())
            }
        })?;
    tracing::info!(
        %run_id,
        card = ?outcome.card_id,
        moved = outcome.moved,
        commented = outcome.commented,
        coach = ?outcome.coach_run_id,
        coach_skipped = outcome.coach_skipped,
        "err.card"
    );
    Ok(())
}

/// `workflow.node` — advance one attempt of a workflow run (S13 steps 6–7).
///
/// Like `process.step`, the executor owns everything except dispatch: this arm parses the run
/// id and maps the executor's failure to the job's retry policy.
async fn workflow_node(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    payload: &Value,
) -> Result<(), JobFailure> {
    let run_id = want_uuid(payload, "run_id", "workflow.node")?;
    conveyor_actions::workflow::node::execute_node(pool, tenant, app_key, run_id)
        .await
        .map_err(|failure| {
            if failure.retryable {
                JobFailure::retryable(failure.message)
            } else {
                JobFailure::permanent(failure.message)
            }
        })
}

/// `card.lease_sweep` — clear expired claims and announce each one.
///
/// The store returns `(card_id, claim_fence)`; the board id that the topic needs is read per
/// row, so the event lands on the board's stream (`board:<id>`) and a `card` subscriber sees
/// the lease expire like any other card fact. The row count is bounded by
/// [`LEASE_SWEEP_LIMIT`], so the extra read is bounded too.
async fn card_lease_sweep(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
) -> Result<(), JobFailure> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(retryable)?;
    let cleared = store::card::sweep_expired_leases_tx(&mut tx, tenant, LEASE_SWEEP_LIMIT)
        .await
        .map_err(retryable)?;
    let mut expired: Vec<Uuid> = Vec::new();
    for (card_id, claim_fence) in cleared {
        let Some(card) = store::card::get_card_tx(&mut tx, tenant, card_id)
            .await
            .map_err(retryable)?
        else {
            continue;
        };
        emit_event(
            &mut tx,
            tenant,
            &format!("board:{}", card.board_id),
            "card",
            card_id,
            "card.lease_expired",
            serde_json::json!({ "card_id": card_id, "claim_fence": claim_fence }),
        )
        .await?;
        expired.push(card_id);
    }
    tx.commit().await.map_err(retryable)?;
    // §6.2 stale lease: this sweep is the only place that sees a claim expire unanswered, and
    // it runs after the commit so the interruption never shares this transaction.
    for card_id in expired {
        if let Err(error) = conveyor_actions::coach::open_flow_interruption(
            pool,
            app_key,
            tenant,
            card_id,
            "stale_lease",
            &format!("stale_lease|card:{card_id}"),
        )
        .await
        {
            tracing::warn!(
                %error,
                %card_id,
                "card.lease_sweep: the coach could not be interrupted"
            );
        }
    }
    Ok(())
}

/// `card.claim` — the waiter a blocked claimant enqueued.
///
/// The payload is the claim attempt (`{card_id, assignee_id, expected_version, ttl_s}`). The
/// waiter expresses interest in the CARD, not in the state its caller saw: the caller's
/// `expected_version` is already stale (the lease grant that blocked it bumped the row), so
/// this handler re-reads the current version inside the claim transaction and claims against
/// that. A card still under a live lease is retried with backoff — the job was scheduled for
/// the recorded deadline, and a renewal can move it. Any other refusal is a business outcome:
/// the job completes, because someone else won the card.
async fn card_claim(pool: &PgPool, tenant: TenantId, payload: &Value) -> Result<(), JobFailure> {
    let card_id = want_uuid(payload, "card_id", "card.claim")?;
    let assignee_id = want_uuid(payload, "assignee_id", "card.claim")?;
    let ttl_s = payload
        .get("ttl_s")
        .and_then(Value::as_i64)
        .unwrap_or(DEFAULT_CLAIM_TTL_SECS);

    let mut tx = store::begin_scoped(pool, tenant).await.map_err(retryable)?;
    let Some(card) = store::card::get_card_tx(&mut tx, tenant, card_id)
        .await
        .map_err(retryable)?
    else {
        tx.commit().await.map_err(retryable)?;
        return Ok(());
    };
    let live = card.lease_token.is_some()
        && card
            .lease_expires_at
            .is_some_and(|expires| expires > Utc::now());
    if live {
        return Err(JobFailure::retryable(
            "the card is still under a live lease",
        ));
    }
    let current_version = card.version;
    match store::card::claim_card_tx(
        &mut tx,
        tenant,
        card_id,
        assignee_id,
        ttl_s,
        current_version,
    )
    .await
    {
        Ok(Some(granted)) => {
            let Some(card) = store::card::get_card_tx(&mut tx, tenant, card_id)
                .await
                .map_err(retryable)?
            else {
                tx.commit().await.map_err(retryable)?;
                return Ok(());
            };
            emit_event(
                &mut tx,
                tenant,
                &format!("board:{}", card.board_id),
                "card",
                card_id,
                "card.claimed",
                serde_json::json!({ "card_id": card_id, "claim_fence": granted.claim_fence }),
            )
            .await?;
        }
        Ok(None) => {
            tracing::info!(card = %card_id, "card.claim: refused; the waiter completes");
        }
        Err(store::card::CardStoreError::Database(error)) => {
            return Err(JobFailure::retryable(format!("database: {error}")));
        }
        Err(error) => return Err(JobFailure::permanent(error.to_string())),
    }
    tx.commit().await.map_err(retryable)?;
    Ok(())
}

/// `approval.expire` — resolve due gates, then close the runs they leave waiting.
///
/// A `waiting_approval` run whose last gate expired can never move: the domain has no
/// `waiting_approval → failed` edge, and leaving it live would hold `uq_run_live` forever,
/// so it is cancelled with `error_class='approval_expired'` (S06 §5.4). Both announcements
/// are written in the same transaction as the writes.
async fn approval_expire(pool: &PgPool, tenant: TenantId, app_key: &str) -> Result<(), JobFailure> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(retryable)?;
    store::coach::lock_cards_of_due_asks_tx(&mut tx, tenant)
        .await
        .map_err(retryable)?;
    let expired = store::approval::expire_due_ids_tx(&mut tx, tenant)
        .await
        .map_err(retryable)?;
    // §6.2 gate timeout: gathered here and opened after the commit, so the interruption never
    // shares this transaction. A project-scoped gate carries no card to coach.
    let mut timed_out: Vec<(Uuid, Uuid)> = Vec::new();
    for (approval_id, run_id, card_id) in expired {
        // #4593: an unanswered coach ask goes to the owner instead of raising a new interruption
        // about the coach's own question.
        let handed_over =
            conveyor_actions::coach::hand_expired_ask_to_owner_tx(&mut tx, tenant, approval_id)
                .await
                .map_err(|error| {
                    JobFailure::retryable(format!("{}: {}", error.code, error.detail))
                })?;
        if let Some(card_id) = card_id
            && !handed_over
        {
            timed_out.push((approval_id, card_id));
        }
        emit_event(
            &mut tx,
            tenant,
            &format!("approval:{approval_id}"),
            "approval",
            approval_id,
            "approval.expired",
            serde_json::json!({ "approval_id": approval_id, "run_id": run_id }),
        )
        .await?;

        let Some(run_id) = run_id else {
            continue;
        };
        // S11: a process gate's expiry applies the gated step's `on_result` (which may continue
        // the run). Only a generic gate falls through to the cancel below.
        if store::approval::process_gate_tx(&mut tx, tenant, approval_id)
            .await
            .map_err(retryable)?
            .is_some()
        {
            conveyor_actions::process::step::resolve_gate(&mut tx, tenant, approval_id)
                .await
                .map_err(process_gate_failure)?;
            continue;
        }
        // S13: a workflow gate's expiry is terminal. Record the gate's row before the generic
        // still-waiting branch cancels the run, so the trace ends with the gate that failed it.
        if let Some(gate) = store::approval::workflow_gate_tx(&mut tx, tenant, approval_id)
            .await
            .map_err(retryable)?
            && let (Some(node_id), Some(attempt)) = (gate.node_id, gate.attempt)
        {
            conveyor_actions::workflow::node::record_gate_row(
                &mut tx, tenant, run_id, &node_id, attempt, false,
            )
            .await
            .map_err(|failure| {
                if failure.retryable {
                    JobFailure::retryable(failure.message)
                } else {
                    JobFailure::permanent(failure.message)
                }
            })?;
        }
        let still_waiting = store::run::get_run_tx(&mut tx, tenant, run_id)
            .await
            .map_err(run_failure)?
            .is_some_and(|run| run.status == RunStatus::WaitingApproval);
        if !still_waiting {
            continue;
        }
        match store::run::cancel_run_tx(&mut tx, tenant, run_id, "approval_expired").await {
            Ok(Some(_)) => {
                emit_event(
                    &mut tx,
                    tenant,
                    &run_topic(run_id),
                    "run",
                    run_id,
                    "run.cancelled",
                    serde_json::json!({ "run_id": run_id, "reason": "approval_expired" }),
                )
                .await?;
                // S7.2: an ask-bound run cancelled by its gate's expiry gets its terminal failure
                // answer in the same transaction, so the asking conversation is not left with a
                // notice and no answer.
                conveyor_actions::executor::write_back_ask_failure_tx(
                    &mut tx,
                    tenant,
                    run_id,
                    "approval.expired",
                    &format!("approval {approval_id} expired"),
                )
                .await
                .map_err(|failure| {
                    tracing::error!(
                        run = %run_id,
                        %approval_id,
                        error = %failure.detail,
                        retryable = failure.retryable,
                        "approval.expire: write back the failure answer"
                    );
                    if failure.retryable {
                        JobFailure::retryable(failure.detail)
                    } else {
                        JobFailure::permanent(failure.detail)
                    }
                })?;
            }
            Ok(None) => {}
            Err(error) => return Err(run_failure(error)),
        }
    }
    tx.commit().await.map_err(retryable)?;
    // §6.2 gate timeout: a gate that expired unanswered is a flow interruption.
    for (approval_id, card_id) in timed_out {
        if let Err(error) = conveyor_actions::coach::open_flow_interruption(
            pool,
            app_key,
            tenant,
            card_id,
            "gate_timeout",
            &format!("gate_timeout|approval:{approval_id}"),
        )
        .await
        {
            tracing::warn!(
                %error,
                %approval_id,
                %card_id,
                "approval.expire: the coach could not be interrupted"
            );
        }
    }
    Ok(())
}

// ── S07: the CP intake ──────────────────────────────────────────────────────────────────

/// `project_request.timeout` — a `draft` intake still unresolved after
/// `store::project_request::TIMEOUT_HOURS` expires in place (S06 §5.3, S07 §5.4).
///
/// The sweep only matches `draft`, so a second run expires nothing and writes no second
/// event: the row's status is the idempotency witness, not a separate marker. Each expired
/// row is announced once on `project_request:<id>` in the same transaction as the update.
async fn project_request_timeout(pool: &PgPool, tenant: TenantId) -> Result<(), JobFailure> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(retryable)?;
    let cutoff = Utc::now() - chrono::Duration::hours(store::project_request::TIMEOUT_HOURS);
    let expired = store::project_request::expire_stale_project_requests_tx(&mut tx, tenant, cutoff)
        .await
        .map_err(retryable)?;
    for record in &expired {
        emit_event(
            &mut tx,
            tenant,
            &format!("project_request:{}", record.id),
            "project_request",
            record.id,
            "project_request.expired",
            serde_json::json!({
                "id": record.id,
                "external_ref": record.external_ref,
                "status": record.status,
            }),
        )
        .await?;
    }
    tx.commit().await.map_err(retryable)?;
    Ok(())
}

// ── S06-2: comms and notifications ──────────────────────────────────────────────────────
//
// `delivery.send` is the one handler that deliberately splits its work across transactions:
// the attempt is stamped and committed, the channel is spoken to OUTSIDE any transaction,
// and the outcome is written afterwards (§5.6). Holding the row lock across the send would
// make one slow channel an estate-wide stall, and the dedupe key already makes a replay safe.

/// `delivery.send` — one attempt at one delivery.
///
/// The state machine is §3.6's: `pending → sent → delivered | failed | expired`, with retries
/// as re-attempts of a `sent` row. A terminal row is finished quietly (at-least-once). An
/// expired row is closed as `expired` before any transport is tried. `web` is `delivered` at
/// the SSE acknowledgement this handler stands in for; `mcp` stays `sent` because S06a's
/// signed channel owns the wire; `telegram` is posted to the Bot API and lands `delivered` on
/// a 2xx. Every other kind has no transport in this build, so each attempt fails and the
/// budget turns the row `failed` (§7 property e).
async fn delivery_send(pool: &PgPool, tenant: TenantId, payload: &Value) -> Result<(), JobFailure> {
    let delivery_id = want_uuid(payload, "delivery_id", "delivery.send")?;

    let mut tx = store::begin_scoped(pool, tenant).await.map_err(retryable)?;
    let Some(delivery) = store::delivery::lock_delivery_tx(&mut tx, tenant, delivery_id)
        .await
        .map_err(delivery_failure)?
    else {
        tx.commit().await.map_err(retryable)?;
        tracing::warn!(delivery = %delivery_id, "delivery.send: the delivery no longer exists");
        return Ok(());
    };
    if delivery.state.is_terminal() {
        tx.commit().await.map_err(retryable)?;
        tracing::info!(
            delivery = %delivery_id,
            state = delivery.state.as_str(),
            "delivery.send: the delivery is terminal; nothing to do"
        );
        return Ok(());
    }
    if delivery
        .expires_at
        .is_some_and(|expires_at| expires_at <= Utc::now())
    {
        let expired = store::delivery::mark_expired_tx(&mut tx, tenant, delivery_id)
            .await
            .map_err(delivery_failure)?
            .ok_or_else(|| JobFailure::permanent("delivery.send: the locked delivery vanished"))?;
        emit_delivery_changed(&mut tx, tenant, &expired).await?;
        tx.commit().await.map_err(retryable)?;
        return Ok(());
    }
    let Some(sent) = store::delivery::record_send_attempt_tx(&mut tx, tenant, delivery_id)
        .await
        .map_err(delivery_failure)?
    else {
        // The lock was held, so this is a concurrent finisher that closed the row between the
        // read and the write; the job's work is done either way.
        tx.commit().await.map_err(retryable)?;
        return Ok(());
    };
    tx.commit().await.map_err(retryable)?;

    match sent.channel_kind.as_str() {
        // The web channel is confirmed at the SSE acknowledgement (S06 §5.6); the drainer's
        // hand-off is the delivery.
        "web" => {
            let mut tx = store::begin_scoped(pool, tenant).await.map_err(retryable)?;
            let Some(delivered) = store::delivery::mark_delivered_tx(&mut tx, tenant, delivery_id)
                .await
                .map_err(delivery_failure)?
            else {
                tx.commit().await.map_err(retryable)?;
                return Ok(());
            };
            emit_delivery_changed(&mut tx, tenant, &delivered).await?;
            tx.commit().await.map_err(retryable)?;
            Ok(())
        }
        // MCP has no push transport: its pending interactions are read through `tasks/get`.
        // The row stays `sent`, which is exactly "handed to the channel" in §3.6.
        "mcp" => {
            let mut tx = store::begin_scoped(pool, tenant).await.map_err(retryable)?;
            emit_delivery_changed(&mut tx, tenant, &sent).await?;
            tx.commit().await.map_err(retryable)?;
            Ok(())
        }
        // Every other kind is served by a connector adapter (S06d).
        _ => connector_send(pool, tenant, &sent).await,
    }
}

/// `delivery.send` for a transport-backed connector (S06d).
///
/// The binding is named by `recipient_ref = binding:<id>`. A legacy delivery with a person
/// reference falls back to the first active binding of its kind (the shape `messages.send`
/// wrote before this slice). One scoped read resolves the binding, the message and every
/// named secret; the HTTP call runs outside that transaction, so no row lock is held across
/// the network.
async fn connector_send(
    pool: &PgPool,
    tenant: TenantId,
    delivery: &Delivery,
) -> Result<(), JobFailure> {
    // The kind's transport is a build fact, not tenant configuration: refuse it before any row
    // is read, so an unregistered kind fails with the honest reason.
    let Some(spec) = conveyor_actions::channel::connectors::find(&delivery.channel_kind) else {
        return fail_delivery_terminal(
            pool,
            tenant,
            delivery.id,
            format!(
                "no transport is registered for channel kind {:?}; the delivery cannot be sent \
                 by this build",
                delivery.channel_kind
            ),
        )
        .await;
    };
    if !spec.capabilities.can_send {
        return fail_delivery_terminal(
            pool,
            tenant,
            delivery.id,
            format!(
                "connector kind {:?} does not send; its interactions are read through the app",
                spec.kind
            ),
        )
        .await;
    }

    let mut tx = store::begin_scoped(pool, tenant).await.map_err(retryable)?;
    let binding = match delivery.recipient_ref.strip_prefix("binding:") {
        Some(raw) => match Uuid::parse_str(raw) {
            Ok(id) => store::channel::get_binding_tx(&mut tx, tenant, id)
                .await
                .map_err(retryable)?,
            Err(_) => None,
        },
        None => {
            let bindings = store::channel::list_bindings_tx(&mut tx, tenant)
                .await
                .map_err(retryable)?;
            bindings
                .into_iter()
                .find(|b| b.active && b.channel_kind == delivery.channel_kind)
        }
    };
    let Some(binding) = binding.filter(|binding| binding.active) else {
        tx.commit().await.map_err(retryable)?;
        return fail_delivery_terminal(
            pool,
            tenant,
            delivery.id,
            format!(
                "the tenant has no active binding for channel {:?}; the delivery cannot be addressed",
                delivery.channel_kind
            ),
        )
        .await;
    };
    if spec.kind != binding.channel_kind {
        tx.commit().await.map_err(retryable)?;
        return fail_delivery_terminal(
            pool,
            tenant,
            delivery.id,
            format!(
                "the delivery's channel {:?} does not match its binding's kind {:?}",
                delivery.channel_kind, binding.channel_kind
            ),
        )
        .await;
    }
    let Some(text) = store::channel::message_body_tx(&mut tx, tenant, delivery.message_id)
        .await
        .map_err(retryable)?
    else {
        tx.commit().await.map_err(retryable)?;
        return fail_delivery_terminal(
            pool,
            tenant,
            delivery.id,
            "the delivery's message no longer exists; there is nothing to send".to_owned(),
        )
        .await;
    };
    let secrets = match conveyor_actions::channel::connectors::resolve_secrets_tx(
        &mut tx,
        tenant,
        spec,
        &binding.config,
    )
    .await
    {
        Ok(secrets) => secrets,
        Err(error) => {
            tx.commit().await.map_err(retryable)?;
            return fail_delivery_terminal(
                pool,
                tenant,
                delivery.id,
                format!("the binding's connector secrets are unavailable: {error}"),
            )
            .await;
        }
    };
    tx.commit().await.map_err(retryable)?;

    let outcome = (spec.send)(conveyor_actions::channel::connectors::SendRequest {
        config: binding.config.clone(),
        secrets,
        text,
    })
    .await;
    if !outcome.ok {
        let error = outcome
            .error
            .unwrap_or_else(|| "the connector send failed".to_owned());
        return fail_delivery_send(pool, tenant, delivery.id, error).await;
    }

    let mut tx = store::begin_scoped(pool, tenant).await.map_err(retryable)?;
    let Some(delivered) = store::delivery::mark_delivered_tx(&mut tx, tenant, delivery.id)
        .await
        .map_err(delivery_failure)?
    else {
        tx.commit().await.map_err(retryable)?;
        return Ok(());
    };
    emit_delivery_changed(&mut tx, tenant, &delivered).await?;
    tx.commit().await.map_err(retryable)?;
    tracing::info!(
        delivery = %delivery.id,
        kind = %spec.kind,
        status = ?outcome.status_code,
        "connector delivery delivered"
    );
    Ok(())
}

/// Terminalise a delivery whose failure retrying cannot fix.
///
/// An unknown channel kind, a missing bot token, an unaddressable binding: no later attempt
/// can succeed, so the row must be closed here. Leaving it `sent` would strand it forever —
/// `sent` is not terminal, the retention sweep never prunes it, and no job remains to close
/// it — while the job itself dead-letters. One attempt against a budget of one forces the
/// terminal `failed`, and the state change is announced like any other.
async fn fail_delivery_terminal(
    pool: &PgPool,
    tenant: TenantId,
    delivery_id: Uuid,
    error: String,
) -> Result<(), JobFailure> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(retryable)?;
    let Some(row) =
        store::delivery::record_failed_attempt_tx(&mut tx, tenant, delivery_id, &error, 1)
            .await
            .map_err(delivery_failure)?
    else {
        tx.commit().await.map_err(retryable)?;
        return Ok(());
    };
    emit_delivery_changed(&mut tx, tenant, &row).await?;
    tx.commit().await.map_err(retryable)?;
    tracing::warn!(delivery = %delivery_id, %error, "delivery.send: permanent failure");
    Err(JobFailure::permanent(error))
}

/// Record one failed attempt and schedule the retry on this same job row.
///
/// The attempt counter was stamped before the transport ran; this only writes
/// `last_error` (and the terminal `failed` once the budget is spent). Below the budget it
/// returns the retry as a [`JobFailure`] — `fail` puts the SAME job back to `pending` with
/// `run_after = now + backoff`, because the dedupe key is still held by the row that is
/// running and a second job would be refused.
async fn fail_delivery_send(
    pool: &PgPool,
    tenant: TenantId,
    delivery_id: Uuid,
    error: String,
) -> Result<(), JobFailure> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(retryable)?;
    let Some(row) = store::delivery::record_failed_attempt_tx(
        &mut tx,
        tenant,
        delivery_id,
        &error,
        store::delivery::DELIVERY_MAX_ATTEMPTS,
    )
    .await
    .map_err(delivery_failure)?
    else {
        tx.commit().await.map_err(retryable)?;
        return Ok(());
    };
    if row.state.is_terminal() {
        emit_delivery_changed(&mut tx, tenant, &row).await?;
        tx.commit().await.map_err(retryable)?;
        tracing::warn!(
            delivery = %delivery_id,
            attempts = row.attempts,
            "delivery.send: the attempt budget is spent; the delivery is failed"
        );
        return Ok(());
    }
    let retry_after = delivery_backoff(row.attempts);
    tx.commit().await.map_err(retryable)?;
    Err(JobFailure {
        message: error,
        permanent: false,
        deferred: false,
        retry_after,
    })
}

/// `approval.closed.emit` — hand every newly closed gate to the tenant's mcp channel.
///
/// One message and one delivery per closed approval, deduped by the `NOT EXISTS` on a
/// `message(kind='approval-closed', correlation_id=approval.id)` — the message IS the record
/// that the close was announced. The advisory lock makes two replicas run the sweep one at a
/// time; the `NOT EXISTS` makes the second one a no-op even if they overlap.
async fn approval_closed_emit(pool: &PgPool, tenant: TenantId) -> Result<(), JobFailure> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(retryable)?;
    let lock_key = format!("conveyor:approval.closed:{}", tenant.as_uuid());
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(&lock_key)
        .execute(&mut *tx)
        .await
        .map_err(retryable)?;

    let bindings = store::channel::list_bindings_tx(&mut tx, tenant)
        .await
        .map_err(retryable)?;
    let Some(binding) = bindings
        .into_iter()
        .find(|binding| binding.active && binding.channel_kind == "mcp")
    else {
        // No mcp route: nothing can be handed off, and writing a message anyway would leave
        // a row the tenant can never receive. The next tick re-checks the bindings.
        tx.commit().await.map_err(retryable)?;
        return Ok(());
    };

    let candidates =
        store::delivery::approval_closed_candidates_tx(&mut tx, tenant, APPROVAL_CLOSED_BATCH)
            .await
            .map_err(retryable)?;
    for (approval_id, status) in candidates {
        let message = store::delivery::insert_message_tx(
            &mut tx,
            tenant,
            &store::delivery::NewMessage {
                channel_kind: "mcp".to_owned(),
                // No person sent this; the system did.
                sender_id: None,
                kind: APPROVAL_CLOSED_KIND.to_owned(),
                body: format!("approval {approval_id} closed: {status}"),
                meta: serde_json::json!({ "approval_id": approval_id, "status": status }),
                correlation_id: Some(approval_id),
            },
        )
        .await
        .map_err(delivery_failure)?;
        let inserted = store::delivery::insert_delivery_tx(
            &mut tx,
            tenant,
            &store::delivery::NewDelivery::new(message.id, "mcp", &binding.route_key),
        )
        .await
        .map_err(delivery_failure)?;
        store::delivery::enqueue_delivery_send_tx(&mut tx, tenant, inserted.delivery.id, None)
            .await
            .map_err(retryable)?;
        tracing::info!(
            approval = %approval_id,
            status,
            message = %message.id,
            "approval.closed.emit: the closed gate is queued to the mcp channel"
        );
    }
    tx.commit().await.map_err(retryable)?;
    Ok(())
}

/// `interaction.dispatch` — multicast one pending approval to every eligible channel (S06d).
///
/// An interaction is an approval. One tick fans it out to (a) active machine bindings whose
/// connector can send and whose tenant grant still allows `approvals.decide`, and (b) human
/// members whose role/policy holds the response scope (`approvals:write`, or `evals:approve`
/// for a sign-off). The `interaction_dispatch` primary key is the fan-out idempotency, and the
/// advisory lock serialises the sweep so two replicas cannot both decide a recipient is new.
async fn interaction_dispatch(pool: &PgPool, tenant: TenantId) -> Result<(), JobFailure> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(retryable)?;
    let lock_key = format!("conveyor:interaction.dispatch:{}", tenant.as_uuid());
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(&lock_key)
        .execute(&mut *tx)
        .await
        .map_err(retryable)?;

    let approvals = store::interaction::pending_approvals_tx(&mut tx, tenant, INTERACTION_BATCH)
        .await
        .map_err(retryable)?;
    if approvals.is_empty() {
        tx.commit().await.map_err(retryable)?;
        return Ok(());
    }
    let bindings = store::channel::list_bindings_tx(&mut tx, tenant)
        .await
        .map_err(retryable)?;
    let web = store::interaction::web_recipients_tx(&mut tx, tenant)
        .await
        .map_err(retryable)?;
    let policy_rows = store::interaction::role_policy_tx(&mut tx, tenant)
        .await
        .map_err(retryable)?;
    let policy: BTreeMap<(String, String), bool> = policy_rows
        .into_iter()
        .map(|(role, scope, allowed)| ((role, scope), allowed))
        .collect();

    // One authority per machine kind, loaded once for this tick.
    let mut machine: Vec<(
        &'static conveyor_actions::channel::connectors::ConnectorSpec,
        ChannelAuthority,
    )> = Vec::new();
    for spec in conveyor_actions::channel::connectors::machine_kinds() {
        if !spec.capabilities.can_send {
            continue;
        }
        let overrides = store::rbac::channel_policy_tx(&mut tx, tenant, spec.kind)
            .await
            .map_err(retryable)?;
        machine.push((spec, ChannelAuthority::new(spec.kind, None, overrides)));
    }

    for approval in &approvals {
        let already: HashSet<(String, String)> =
            store::interaction::dispatched_recipients_tx(&mut tx, tenant, approval.id)
                .await
                .map_err(retryable)?
                .into_iter()
                .collect();

        // Machine connectors: a sign-off is human-only and is never offered to them.
        if approval.eval_id.is_none() {
            for (spec, authority) in &machine {
                let Some(decide) = conveyor_actions::registry().get("approvals.decide") else {
                    continue;
                };
                if !decide.permits_channel(authority) {
                    continue;
                }
                for binding in bindings
                    .iter()
                    .filter(|binding| binding.active && binding.channel_kind == spec.kind)
                {
                    let recipient = format!("binding:{}", binding.id);
                    if already.contains(&(spec.kind.to_owned(), recipient.clone())) {
                        continue;
                    }
                    offer_interaction(
                        &mut tx,
                        tenant,
                        approval,
                        spec.kind,
                        &recipient,
                        Some(binding.id),
                    )
                    .await?;
                }
            }
        }

        // Human web inboxes. A sign-off needs `evals:approve`; an ordinary gate
        // `approvals:write`. The tenant policy is applied, not just the compiled default.
        let scope = if approval.eval_id.is_some() {
            conveyor_actions::Scope::EvalsApprove
        } else {
            conveyor_actions::Scope::ApprovalsWrite
        };
        for user in &web {
            let Some(role) = Role::parse(&user.role) else {
                continue;
            };
            let allowed = policy
                .get(&(role.as_str().to_owned(), scope.as_str().to_owned()))
                .copied()
                .unwrap_or_else(|| scope.granted_to(role));
            if !allowed {
                continue;
            }
            // A `card_done` gate is only offered to humans eligible to decide it: never its
            // requester, the card's builder (assignee/creator), or an excluded-role holder.
            if approval.gate == store::approval::CARD_DONE_GATE {
                let Some(card_id) = approval.card_id else {
                    continue;
                };
                if !store::approval::card_done_human_eligible_tx(
                    &mut tx,
                    tenant,
                    card_id,
                    user.user_id,
                    approval.requested_by,
                )
                .await
                .map_err(retryable)?
                {
                    continue;
                }
            }
            // The web inbox's key is the bare `app_user.id` (`notifications.list` compares
            // `recipient_ref` to the caller id); a `user:` prefix would never match it.
            let recipient = user.user_id.to_string();
            if already.contains(&("web".to_owned(), recipient.clone())) {
                continue;
            }
            offer_interaction(&mut tx, tenant, approval, "web", &recipient, None).await?;
        }
    }
    tx.commit().await.map_err(retryable)?;
    Ok(())
}

/// Insert one offer's message, delivery and dispatch row in the caller's transaction.
async fn offer_interaction(
    conn: &mut sqlx::PgConnection,
    tenant: TenantId,
    approval: &store::interaction::PendingApproval,
    channel_kind: &str,
    recipient_ref: &str,
    binding_id: Option<Uuid>,
) -> Result<(), JobFailure> {
    let message = store::delivery::insert_message_tx(
        conn,
        tenant,
        &store::delivery::NewMessage {
            channel_kind: channel_kind.to_owned(),
            sender_id: None,
            kind: INTERACTION_REQUESTED_KIND.to_owned(),
            body: store::interaction::interaction_text(approval),
            meta: serde_json::json!({
                "approval_id": approval.id,
                "gate": approval.gate,
                "kind": approval.kind,
                "binding_id": binding_id,
            }),
            correlation_id: Some(approval.id),
        },
    )
    .await
    .map_err(delivery_failure)?;
    let inserted = store::delivery::insert_delivery_tx(
        conn,
        tenant,
        &store::delivery::NewDelivery::new(message.id, channel_kind, recipient_ref),
    )
    .await
    .map_err(delivery_failure)?;
    store::delivery::enqueue_delivery_send_tx(conn, tenant, inserted.delivery.id, None)
        .await
        .map_err(retryable)?;
    store::interaction::insert_dispatch_tx(
        conn,
        tenant,
        approval.id,
        channel_kind,
        recipient_ref,
        binding_id,
        message.id,
    )
    .await
    .map_err(retryable)?;
    Ok(())
}

/// `interaction.close` — expire the losing recipients and tell them it was answered elsewhere.
///
/// The decision itself already happened (the approval's status guard is the first-response
/// arbiter). This sweep only closes the remaining offers: every live delivery of the offer's
/// message becomes `expired` with the resolving channel in `last_error`, and the recipient
/// gets one closure notice. `closed_notified_at` is the per-dispatch idempotency.
async fn interaction_close(pool: &PgPool, tenant: TenantId) -> Result<(), JobFailure> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(retryable)?;
    let lock_key = format!("conveyor:interaction.close:{}", tenant.as_uuid());
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(&lock_key)
        .execute(&mut *tx)
        .await
        .map_err(retryable)?;

    let dispatches = store::interaction::open_dispatches_tx(&mut tx, tenant, INTERACTION_BATCH)
        .await
        .map_err(retryable)?;
    for dispatch in dispatches {
        let status: Option<String> =
            sqlx::query_scalar("SELECT status FROM approval WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(dispatch.approval_id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(retryable)?;
        let Some(status) = status else {
            // The approval was pruned; the dispatch cascades with it on a real delete, so this
            // is only a read race. Leave the row for the next tick.
            continue;
        };
        let resolver = store::interaction::resolved_via_tx(&mut tx, tenant, dispatch.approval_id)
            .await
            .map_err(retryable)?;
        let reason = format!(
            "superseded: resolved via {}",
            resolver.as_deref().unwrap_or("another channel")
        );
        let expired = store::delivery::expire_live_for_message_tx(
            &mut tx,
            tenant,
            dispatch.message_id,
            &reason,
        )
        .await
        .map_err(delivery_failure)?;
        for delivery in &expired {
            emit_delivery_changed(&mut tx, tenant, delivery).await?;
        }
        if let Some(spec) = conveyor_actions::channel::connectors::find(&dispatch.channel_kind)
            && spec.capabilities.can_send
        {
            let message = store::delivery::insert_message_tx(
                &mut tx,
                tenant,
                &store::delivery::NewMessage {
                    channel_kind: dispatch.channel_kind.clone(),
                    sender_id: None,
                    kind: INTERACTION_CLOSED_KIND.to_owned(),
                    body: store::interaction::close_text(
                        dispatch.approval_id,
                        &status,
                        resolver.as_deref(),
                        true,
                    ),
                    meta: serde_json::json!({
                        "approval_id": dispatch.approval_id,
                        "status": status,
                        "binding_id": dispatch.binding_id,
                    }),
                    correlation_id: Some(dispatch.approval_id),
                },
            )
            .await
            .map_err(delivery_failure)?;
            let inserted = store::delivery::insert_delivery_tx(
                &mut tx,
                tenant,
                &store::delivery::NewDelivery::new(
                    message.id,
                    &dispatch.channel_kind,
                    &dispatch.recipient_ref,
                ),
            )
            .await
            .map_err(delivery_failure)?;
            store::delivery::enqueue_delivery_send_tx(&mut tx, tenant, inserted.delivery.id, None)
                .await
                .map_err(retryable)?;
        }
        store::interaction::mark_dispatch_notified_tx(
            &mut tx,
            tenant,
            dispatch.approval_id,
            &dispatch.channel_kind,
            &dispatch.recipient_ref,
        )
        .await
        .map_err(retryable)?;
    }
    tx.commit().await.map_err(retryable)?;
    Ok(())
}

/// The backoff after a failed attempt: `min(2^attempts · 5 s, 900 s)` (S06 §5.6).
fn delivery_backoff(attempts: i32) -> Duration {
    let exponent = u32::try_from(attempts.max(0)).unwrap_or(0).min(16);
    let secs = (1u64 << exponent)
        .saturating_mul(5)
        .min(DELIVERY_BACKOFF_CAP_SECS);
    Duration::from_secs(secs)
}

/// `delivery.changed` on the tenant-wide topic — the inbox subscription (§5.6).
async fn emit_delivery_changed(
    conn: &mut sqlx::PgConnection,
    tenant: TenantId,
    delivery: &Delivery,
) -> Result<(), JobFailure> {
    emit_event(
        conn,
        tenant,
        "tenant",
        "delivery",
        delivery.id,
        "delivery.changed",
        serde_json::json!({
            "delivery_id": delivery.id,
            "message_id": delivery.message_id,
            "state": delivery.state.as_str(),
        }),
    )
    .await
}

/// A delivery-store failure: a database error is retryable, a refused transition is not.
fn delivery_failure(error: store::DeliveryStoreError) -> JobFailure {
    match error {
        store::DeliveryStoreError::Database(error) => {
            JobFailure::retryable(format!("database: {error}"))
        }
        other => JobFailure::permanent(other.to_string()),
    }
}

// ── S07: quality scoring ────────────────────────────────────────────────────────────────
//
// The rubric is advisory: this handler reads an immutable revision and its asset, appends
// one `quality_evaluation`, and announces it. It never writes `governed_asset` — not its
// status, not its version, not its `updated_at` — so a score can never block a transition
// (S07 §5.5). Re-scoring appends a second row; the history is the point.

/// `quality.score` — rubric v1 over one revision, written only to `quality_evaluation`.
///
/// One scoped transaction: load the revision (a missing one cannot come back, so it is
/// permanent), refuse anything that is not a governed-asset revision, load the asset for the
/// similarity read, count the asset's trace links, run the pure rubric, append the
/// evaluation and its `quality.evaluated` event. The score binds as a [`Decimal`] because
/// the column is `numeric`.
async fn quality_score(pool: &PgPool, tenant: TenantId, payload: &Value) -> Result<(), JobFailure> {
    let revision_id = want_uuid(payload, "revision_id", "quality.score")?;
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(retryable)?;
    let Some(revision) = store::revision::get_revision_tx(&mut tx, tenant, revision_id)
        .await
        .map_err(revision_failure)?
    else {
        tx.rollback().await.map_err(retryable)?;
        return Err(JobFailure::permanent(format!(
            "quality.score: revision {revision_id} does not exist in this tenant"
        )));
    };
    if revision.entity_type != store::governance::GOVERNED_ASSET_ENTITY_TYPE {
        tx.rollback().await.map_err(retryable)?;
        return Err(JobFailure::permanent(format!(
            "quality.score: revision {revision_id} has entity type {:?}; S07 scores governed \
             assets only",
            revision.entity_type
        )));
    }
    let Some(asset) = store::governance::get_asset_tx(&mut tx, tenant, revision.entity_id)
        .await
        .map_err(governance_failure)?
    else {
        // A revision is immutable and an asset is never deleted, so this is a corrupt pair,
        // not a race: replaying cannot conjure the asset.
        tx.rollback().await.map_err(retryable)?;
        return Err(JobFailure::permanent(format!(
            "quality.score: the asset {} behind revision {revision_id} does not exist",
            revision.entity_id
        )));
    };

    let (trace_links, trace_links_to_card) =
        store::quality::count_for_asset_tx(&mut tx, tenant, asset.id)
            .await
            .map_err(quality_failure)?;
    let max_similarity = store::quality::max_similarity_tx(
        &mut tx,
        tenant,
        asset.kind.as_str(),
        &asset.title,
        asset.id,
    )
    .await
    .map_err(quality_failure)?;

    let input = RubricInput {
        title: snapshot_text(&revision.content, "title"),
        body: snapshot_text(&revision.content, "body"),
        acceptance: acceptance_entries(revision.content.get("acceptance")),
        trace_links,
        trace_links_to_card,
        max_similarity,
    };
    let QualityScore {
        score: value,
        criteria,
    } = quality::rubric(&input);

    let mut evaluation = NewQualityEvaluation::new("revision", revision.id);
    evaluation.score = Decimal::from_f64_retain(value);
    evaluation.criteria = criteria;
    evaluation.evaluator_kind = "heuristic".to_owned();
    let row = store::quality::insert_evaluation_tx(&mut tx, tenant, &evaluation)
        .await
        .map_err(quality_failure)?;

    emit_event(
        &mut tx,
        tenant,
        &format!("revision:{revision_id}"),
        "quality_evaluation",
        row.id,
        "quality.evaluated",
        serde_json::json!({
            "revision_id": revision_id,
            "score": value,
            "rubric": quality::RUBRIC_VERSION,
        }),
    )
    .await?;
    tx.commit().await.map_err(retryable)?;
    tracing::info!(
        revision = %revision_id,
        score = value,
        evaluation = %row.id,
        "quality.score"
    );
    Ok(())
}

/// `model.validate` — run the model's profile checks over its graph and record the run.
///
/// Post-commit by construction: `models.validate` enqueued this job in the same transaction as
/// the graph read that produced its dedupe key, and the whole graph walk happens here so it
/// never holds the model's row lock (slice trap 6). One run row, one `model.validated` event,
/// one transaction: a failed check still commits an `ok`/`findings` run, because the run IS
/// the result — only a database error leaves nothing behind.
async fn model_validate(
    pool: &PgPool,
    tenant: TenantId,
    payload: &Value,
) -> Result<(), JobFailure> {
    let model_id = want_uuid(payload, "model_id", "model.validate")?;
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(retryable)?;

    let Some(model) = store::model::get_model_tx(&mut tx, tenant, model_id)
        .await
        .map_err(model_failure)?
    else {
        tx.rollback().await.map_err(retryable)?;
        return Err(JobFailure::permanent(format!(
            "model.validate: model {model_id} does not exist in this tenant"
        )));
    };
    let profile = conveyor_domain::profile::for_language(&model.language, &model.language_version)
        .map_err(|error| JobFailure::permanent(format!("model.validate: {error}")))?;
    let snapshot = store::model::load_snapshot_tx(&mut tx, tenant, model_id)
        .await
        .map_err(model_failure)?;
    let content_hash = snapshot.content_hash();

    // Every governed asset the elements claim, resolved in one in-tenant query: the validator
    // is pure, so the worker hands it the tenant's truth rather than letting it ask.
    let mut asset_ids: Vec<Uuid> = snapshot
        .elements
        .iter()
        .filter_map(|element| element.meta.get("governed_asset_id"))
        .filter_map(Value::as_str)
        .filter_map(|raw| Uuid::parse_str(raw).ok())
        .collect();
    asset_ids.sort_unstable();
    asset_ids.dedup();
    let mut assets = std::collections::HashMap::new();
    if !asset_ids.is_empty() {
        let rows: Vec<(Uuid, String, String)> = sqlx::query_as(
            "SELECT id, kind, title FROM governed_asset WHERE tenant_id = $1 AND id = ANY($2)",
        )
        .bind(tenant.as_uuid())
        .bind(&asset_ids)
        .fetch_all(&mut *tx)
        .await
        .map_err(retryable)?;
        for (id, kind, title) in rows {
            assets.insert(
                id,
                conveyor_domain::validate::GovernedAssetRef { kind, title },
            );
        }
    }

    let findings = conveyor_domain::validate::check(&snapshot, profile, &assets);
    let status = if findings
        .iter()
        .any(|finding| finding.severity == conveyor_domain::validate::Severity::Error)
    {
        "findings"
    } else {
        "ok"
    };
    let run = store::validation::insert_run_tx(
        &mut tx,
        tenant,
        &store::validation::NewValidationRun {
            model_id,
            revision_id: model.published_revision_id,
            ruleset: profile.ruleset.to_owned(),
            ruleset_version: profile.ruleset_version.to_owned(),
            status: status.to_owned(),
            findings: serde_json::to_value(&findings).unwrap_or(Value::Array(Vec::new())),
            content_hash: content_hash.clone(),
        },
    )
    .await
    .map_err(model_failure)?;

    emit_event(
        &mut tx,
        tenant,
        &format!("model:{model_id}"),
        "model",
        model_id,
        "model.validated",
        serde_json::json!({
            "model_id": model_id,
            "run_id": run.id,
            "status": status,
        }),
    )
    .await?;
    tx.commit().await.map_err(retryable)?;
    tracing::info!(
        model = %model_id,
        run = %run.id,
        status,
        findings = findings.len(),
        "model.validate"
    );
    Ok(())
}

/// A model-store failure: a database error is retryable, anything else is not.
fn model_failure(error: conveyor_store::model::ModelStoreError) -> JobFailure {
    match error {
        conveyor_store::model::ModelStoreError::Database(error) => {
            JobFailure::retryable(format!("database: {error}"))
        }
        other => JobFailure::permanent(other.to_string()),
    }
}

/// A string member of the revision snapshot; an absent or non-string one contributes
/// nothing rather than failing the job (the rubric treats an empty value as deficient).
fn snapshot_text(content: &Value, field: &str) -> String {
    content
        .get(field)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

/// The rubric's `acceptance` entries from the revision snapshot.
///
/// `revision.content` is `jsonb` with no shape constraint; the documented shape is an array
/// of entry objects, and a lone object is one entry. A scalar or `null` contributes nothing,
/// which the rubric scores as "no testable criterion" rather than inventing one.
fn acceptance_entries(value: Option<&Value>) -> Vec<Value> {
    match value {
        Some(Value::Array(items)) => items.clone(),
        Some(other) if !other.is_null() => vec![other.clone()],
        _ => Vec::new(),
    }
}

/// A revision-store failure: a database error is retryable, an unparsable stored status is not.
fn revision_failure(error: RevisionStoreError) -> JobFailure {
    match error {
        RevisionStoreError::Database(error) => JobFailure::retryable(format!("database: {error}")),
        other => JobFailure::permanent(other.to_string()),
    }
}

/// A governance-store failure: a database error is retryable, everything else is not.
fn governance_failure(error: GovernanceStoreError) -> JobFailure {
    match error {
        GovernanceStoreError::Database(error) => {
            JobFailure::retryable(format!("database: {error}"))
        }
        other => JobFailure::permanent(other.to_string()),
    }
}

/// A quality-store failure: a database error is retryable, everything else is not.
fn quality_failure(error: QualityStoreError) -> JobFailure {
    match error {
        QualityStoreError::Database(error) => JobFailure::retryable(format!("database: {error}")),
        other => JobFailure::permanent(other.to_string()),
    }
}

/// The `run:<id>` aggregate topic (CONTRACT §7).
fn run_topic(run_id: Uuid) -> String {
    format!("run:{run_id}")
}

/// Read a uuid member from a job payload; a missing or malformed one is a permanent failure
/// (retrying cannot repair the stored JSON).
fn want_uuid(payload: &Value, field: &str, kind: &str) -> Result<Uuid, JobFailure> {
    payload
        .get(field)
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .ok_or_else(|| JobFailure::permanent(format!("{kind} payload has no usable {field}")))
}

/// A positive integer payload field (`process.step`'s `position`/`attempt`).
fn want_i32(payload: &Value, field: &str, kind: &str) -> Result<i32, JobFailure> {
    payload
        .get(field)
        .and_then(Value::as_i64)
        .and_then(|raw| i32::try_from(raw).ok())
        .filter(|raw| *raw >= 1)
        .ok_or_else(|| JobFailure::permanent(format!("{kind} payload has no usable {field}")))
}

/// A database failure is retryable; every other store refusal is not.
fn retryable(error: sqlx::Error) -> JobFailure {
    JobFailure::retryable(format!("database: {error}"))
}

/// A gate-resume failure: the executor's own retryable/permanent split, preserved.
fn process_gate_failure(failure: conveyor_actions::process::step::StepFailure) -> JobFailure {
    if failure.retryable {
        JobFailure::retryable(failure.message)
    } else {
        JobFailure::permanent(failure.message)
    }
}

/// An ask write-back failure: preserve the executor's retryable/permanent split so a transient
/// database fault retries the whole sweep and a permanent one dead-letters it.
fn ask_write_back_failure(failure: conveyor_actions::executor::ExecutorFailure) -> JobFailure {
    if failure.retryable {
        JobFailure::retryable(failure.detail)
    } else {
        JobFailure::permanent(failure.detail)
    }
}

/// A run-store failure: a database error is retryable, a refused state transition is not.
fn run_failure(error: store::run::RunStoreError) -> JobFailure {
    match error {
        store::run::RunStoreError::Database(error) => {
            JobFailure::retryable(format!("database: {error}"))
        }
        // The terminal memory insert commits in the same transaction as the terminal status.
        // A transient database refusal there must retry the whole sweep, not permanently fail
        // it and strand the run live (holding `uq_run_live`) with no row.
        store::run::RunStoreError::Memory(store::memory::MemoryStoreError::Database(error)) => {
            JobFailure::retryable(format!("database: {error}"))
        }
        other => JobFailure::permanent(other.to_string()),
    }
}

/// Append one event (and its `pg_notify` doorbell) on the caller's transaction.
async fn emit_event(
    conn: &mut sqlx::PgConnection,
    tenant: TenantId,
    topic: &str,
    aggregate_type: &str,
    aggregate_id: Uuid,
    event_type: &str,
    payload: Value,
) -> Result<(), JobFailure> {
    store::outbox::append(
        conn,
        tenant,
        &store::outbox::NewEvent {
            topic: topic.to_owned(),
            event_type: event_type.to_owned(),
            aggregate_type: aggregate_type.to_owned(),
            aggregate_id,
            payload,
            correlation_id: None,
            causation_id: None,
        },
    )
    .await
    .map(|_| ())
    .map_err(|error| match error {
        store::outbox::OutboxError::Database(error) => {
            JobFailure::retryable(format!("database: {error}"))
        }
        other => JobFailure::permanent(format!("event: {other}")),
    })
}

// ── S10: the copilot ───────────────────────────────────────────────────────────────────────

/// `copilot.turn.reap` — a `streaming` turn older than 300 s becomes `interrupted`, and its
/// `conversation_turn.created` event is written with it (S10 §5.4). Nothing to reap is the normal
/// case: this runs every minute.
async fn copilot_turn_reap(pool: &PgPool, tenant: TenantId) -> Result<(), JobFailure> {
    let reaped =
        conveyor_api::copilot::turns::reap(pool, tenant, conveyor_domain::copilot::REAP_AFTER_SECS)
            .await
            .map_err(JobFailure::retryable)?;
    if reaped > 0 {
        tracing::info!(reaped, "copilot: streaming turns marked interrupted");
    }
    Ok(())
}

/// `copilot.proposal.sweep` — queue one `copilot.proposal.execute` per approved, unexecuted
/// proposal. The job's dedupe key is `proposal:<id>`, so two sweeps in one tick queue one job.
async fn copilot_proposal_sweep(pool: &PgPool, tenant: TenantId) -> Result<(), JobFailure> {
    let queued = conveyor_api::copilot::proposal::sweep(pool, tenant, 100)
        .await
        .map_err(|error| match error {
            conveyor_api::copilot::proposal::ExecutionError::Database(error) => {
                JobFailure::retryable(format!("database: {error}"))
            }
            conveyor_api::copilot::proposal::ExecutionError::Store(error) => {
                JobFailure::retryable(format!("store: {error}"))
            }
            conveyor_api::copilot::proposal::ExecutionError::Action(error) => {
                JobFailure::permanent(format!("action: {error}"))
            }
            // A seal that does not open is a configuration/data fault, not a transient one:
            // retrying reproduces it, and a person must act.
            conveyor_api::copilot::proposal::ExecutionError::Secret(error) => {
                JobFailure::permanent(format!("proposal seal: {error}"))
            }
            conveyor_api::copilot::proposal::ExecutionError::Unreadable(detail) => {
                JobFailure::permanent(format!("proposal seal: {detail}"))
            }
        })?;
    if queued > 0 {
        tracing::info!(queued, "copilot: approved proposals queued for execution");
    }
    Ok(())
}

/// `copilot.proposal.execute` — run one approved proposal with the proposer's scopes and
/// `Idempotency-Key: proposal:<id>` (S10-D3). A 4xx from the action is permanent: retrying it
/// would reproduce the same refusal.
async fn copilot_proposal_execute(
    pool: &PgPool,
    config: &Config,
    tenant: TenantId,
    payload: &serde_json::Value,
) -> Result<(), JobFailure> {
    let Some(approval_id) = payload
        .get("approval_id")
        .and_then(serde_json::Value::as_str)
        .and_then(|raw| raw.parse().ok())
    else {
        return Err(JobFailure::permanent(
            "copilot.proposal.execute: payload needs approval_id",
        ));
    };
    match conveyor_api::copilot::proposal::execute(pool, &config.app_key, tenant, approval_id).await
    {
        Ok(_) => Ok(()),
        Err(error) if error.retryable() => Err(JobFailure::retryable(error.to_string())),
        Err(error) => Err(JobFailure::permanent(error.to_string())),
    }
}

// ── the bus consumer (CONTRACT §7) ───────────────────────────────────────────────────────────
//
// The second limb of the engine. The `process.step` job arm above is the fallback that survives
// a Redis loss; this task is the nudge that follows `run_step.requested` from the outbox to the
// executor. Both call the SAME `execute_step`, and it is idempotent on
// `(run_id, position, attempt)`, so a step delivered by both limbs runs its effect once: the
// claim lets exactly one caller own the `run_step` row and the loser is a replay of the stored
// input. Delivery is at-least-once and an unacked entry is re-delivered by `XAUTOCLAIM`, so the
// only durable outcome either limb may rely on is the one Postgres recorded.

/// How long the consumer sleeps between passes over the active tenants.
pub const BUS_TICK: Duration = Duration::from_secs(1);

/// The most entries one `XREADGROUP` or one `XAUTOCLAIM` takes.
pub const BUS_BATCH: usize = 10;

/// How often the consumer reclaims the entries a dead consumer left pending.
pub const BUS_AUTOCLAIM: Duration = Duration::from_secs(30);

/// The idle time after which a pending entry is reclaimable.
///
/// A step that legitimately runs longer than this can be claimed from a live consumer; that is
/// safe because the executor's claim makes the second delivery a replay, and it is preferable
/// to an entry that a crashed consumer left pending forever.
pub const BUS_MIN_IDLE_MS: u64 = 60_000;

/// `<hostname>-<pid>` — the id a consumer group records an unacked entry against.
///
/// A restart gets a new pid, so the entries the old process left pending become claimable by
/// `XAUTOCLAIM` instead of waiting behind one immortal consumer name.
pub fn bus_consumer_name() -> String {
    let host = std::env::var("HOSTNAME")
        .ok()
        .map(|host| host.trim().to_owned())
        .filter(|host| !host.is_empty())
        .unwrap_or_else(|| "conveyor".to_owned());
    format!("{host}-{}", std::process::id())
}

/// Start the bus consumer in the background — a no-op when `REDIS_URL` is unset.
///
/// Unset is the Postgres-only deployment: no task starts, and the `process.step` job arm in
/// [`Worker::run`] is the only driver. Set, both limbs run and the job remains the fallback.
///
/// After a stop request the consumer takes no new entry and finishes the one it is on, for at most
/// [`DRAIN_LIMIT`]. The entries it leaves stay pending for the next consumer. The handle resolves
/// when it has ended.
fn spawn_bus_consumer(
    pool: PgPool,
    app_key: String,
    stop: Stop,
) -> Option<tokio::task::JoinHandle<()>> {
    let Some(url) = crate::bus_relay::redis_url() else {
        tracing::info!(
            kind = store::process::PROCESS_STEP_KIND,
            "REDIS_URL is not set: the bus consumer does not start; the job arm is the only driver"
        );
        return None;
    };
    let consumer = bus_consumer_name();
    Some(tokio::spawn(async move {
        tokio::select! {
            biased;
            () = consume_until_stopped(pool, app_key, url, consumer, &stop) => {
                tracing::info!("bus consumer stopped");
            }
            () = stop.past(DRAIN_LIMIT) => tracing::warn!(
                "the bus consumer was cut off; its entry stays pending for the next consumer"
            ),
        }
    }))
}

/// Why one consumer pass stopped.
#[derive(Debug, thiserror::Error)]
enum BusConsumerError {
    /// The tenant enumeration or the executor failed; the next pass retries.
    #[error("database: {0}")]
    Database(#[from] sqlx::Error),
    /// Redis is unreachable; the task reconnects and the group's cursor is unchanged.
    #[error("bus: {0}")]
    Bus(#[from] conveyor_bus::BusError),
}

/// Connect, consume, reconnect — until `stop`.
async fn consume_until_stopped(
    pool: PgPool,
    app_key: String,
    url: String,
    consumer: String,
    stop: &Stop,
) {
    // Groups are ensured once per tenant per process; a tenant created later is picked up by the
    // next `active_ids` read and its group created then.
    let mut grouped: HashSet<Uuid> = HashSet::new();
    let mut last_claim = std::time::Instant::now();
    loop {
        let connected = tokio::select! {
            biased;
            () = stop.wait() => return,
            connected = Bus::connect(&url) => connected,
        };
        let bus = match connected {
            Ok(bus) => bus,
            Err(error) => {
                tracing::warn!(%error, "the bus consumer cannot reach Redis; retrying");
                if stop.within(crate::bus_relay::RELAY_RECONNECT).await {
                    return;
                }
                continue;
            }
        };
        tracing::info!(consumer = %consumer, "bus consumer connected");
        loop {
            let pass = consume_once(
                &pool,
                &app_key,
                &bus,
                &consumer,
                &mut grouped,
                &mut last_claim,
                stop,
            )
            .await;
            match pass {
                Ok(()) => {}
                Err(BusConsumerError::Database(error)) => {
                    tracing::warn!(%error, "the bus consumer could not read; retrying");
                }
                Err(BusConsumerError::Bus(error)) => {
                    tracing::warn!(%error, "the bus consumer lost Redis; reconnecting");
                    break;
                }
            }
            if stop.within(BUS_TICK).await {
                return;
            }
        }
    }
}

/// One pass over every active tenant: new entries, then (every [`BUS_AUTOCLAIM`]) the entries a
/// dead consumer left pending.
async fn consume_once(
    pool: &PgPool,
    app_key: &str,
    bus: &Bus,
    consumer: &str,
    grouped: &mut HashSet<Uuid>,
    last_claim: &mut std::time::Instant,
    stop: &Stop,
) -> Result<(), BusConsumerError> {
    let tenants = store::tenants::active_ids(pool).await?;
    let claim = last_claim.elapsed() >= BUS_AUTOCLAIM;
    for tenant in tenants {
        if stop.requested() {
            return Ok(());
        }
        let stream = stream_for(tenant.as_uuid(), GROUP_PROCESS);
        // Marked known only AFTER the group exists: an ensure that failed must be retried on the
        // next pass, or every later read answers NOGROUP and the consumer can never recover.
        if !grouped.contains(&tenant.as_uuid()) {
            bus.ensure_group(&stream, GROUP_PROCESS).await?;
            grouped.insert(tenant.as_uuid());
        }
        let batch = read_group(bus, &stream, consumer).await?;
        handle_batch(pool, app_key, bus, &stream, batch, tenant, stop).await?;
        if claim && !stop.requested() {
            let batch = autoclaim(bus, &stream, consumer).await?;
            handle_batch(pool, app_key, bus, &stream, batch, tenant, stop).await?;
        }
    }
    if claim {
        *last_claim = std::time::Instant::now();
    }
    Ok(())
}

/// One `XREADGROUP` of new entries.
async fn read_group(bus: &Bus, stream: &str, consumer: &str) -> Result<Batch, BusConsumerError> {
    Ok(bus
        .read_group(stream, GROUP_PROCESS, consumer, BUS_BATCH, None)
        .await?)
}

/// One `XAUTOCLAIM` of idle pending entries.
async fn autoclaim(bus: &Bus, stream: &str, consumer: &str) -> Result<Batch, BusConsumerError> {
    Ok(bus
        .autoclaim(stream, GROUP_PROCESS, consumer, BUS_MIN_IDLE_MS, BUS_BATCH)
        .await?)
}

/// What the consumer must do with one delivered entry once its handler has run.
///
/// The disposition is the whole retry contract in one value: the caller collects `Ack`s into the
/// batch's single `XACK`, leaves `Pending` in the PEL for the autoclaim path, and writes a `Dead`
/// entry's evidence before acking it. The delivery ceiling is decided **before** execution, so a
/// `Dead` entry has never run.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Disposition {
    /// Handled (or a notification): remove it from the PEL with the batch's `XACK`.
    Ack,
    /// A retryable failure: leave it pending so `XAUTOCLAIM` re-delivers it.
    Pending,
    /// Refuse to execute; dead-letter the envelope with `reason`, then ack the source entry.
    Dead { reason: String },
}

/// Execute one batch: dead-letter the undecodable entries, read every delivery count in one
/// `XPENDING`, execute the decodable ones, then write the dead letters and ack the handled entries
/// together in one variadic `XACK`.
///
/// The order is the contract. The counts are read once, before anything executes, so the ceiling
/// cannot depend on how many entries this batch happened to run first. The dead letters are
/// written before the single ack, and a failed write aborts before it: evidence is never traded
/// for a clean PEL. A retryable entry is simply left out of the ack.
async fn handle_batch(
    pool: &PgPool,
    app_key: &str,
    bus: &Bus,
    stream: &str,
    batch: Batch,
    tenant: TenantId,
    stop: &Stop,
) -> Result<(), BusConsumerError> {
    discard_undecodable(bus, stream, &batch.poison).await?;
    if batch.entries.is_empty() {
        return Ok(());
    }
    let ids: Vec<String> = batch
        .entries
        .iter()
        .map(|(entry, _)| entry.clone())
        .collect();
    let deliveries = bus.deliveries_for(stream, GROUP_PROCESS, &ids).await?;
    let mut ack: Vec<String> = Vec::with_capacity(batch.entries.len());
    let mut dead: Vec<(String, Envelope, String)> = Vec::new();
    for (entry, envelope) in batch.entries {
        // An entry that is not started stays out of the ack, so it is delivered again.
        if stop.requested() {
            break;
        }
        let counted = deliveries.get(&entry).copied().unwrap_or(0);
        match deliver(pool, app_key, stream, &entry, &envelope, tenant, counted).await? {
            Disposition::Ack => ack.push(entry),
            Disposition::Pending => {}
            Disposition::Dead { reason } => dead.push((entry, envelope, reason)),
        }
    }
    // Evidence first, the batch's one XACK second. The write is idempotent on
    // `(stream, entry)`: if a later write fails and the batch is redelivered, the dead letters
    // already written are skipped instead of duplicated.
    for (entry, envelope, reason) in &dead {
        bus.dead_letter_once(stream, entry, envelope, reason)
            .await?;
        ack.push(entry.clone());
    }
    bus.ack_many(stream, GROUP_PROCESS, &ack).await?;
    Ok(())
}

/// Dead-letter every entry the bus could not decode, **then** ack it.
///
/// With no decoded envelope there is nothing to replay, so the evidence is the raw field as it
/// arrived. The order is the whole guarantee: the dead letter is written first, and a failed write
/// returns early with the source entry still pending — a batch is unblocked by keeping evidence,
/// never by destroying it. The decodable entries beside the poison are delivered by the caller.
async fn discard_undecodable(
    bus: &Bus,
    stream: &str,
    poison: &[Poison],
) -> Result<(), BusConsumerError> {
    for entry in poison {
        tracing::error!(
            stream,
            entry = %entry.entry_id,
            reason = %entry.reason,
            "an undecodable bus entry is dead-lettered with its raw payload"
        );
        bus.dead_letter_raw_once(
            stream,
            &entry.entry_id,
            entry.raw.as_deref().unwrap_or_default(),
            &entry.reason,
        )
        .await?;
        bus.ack(stream, GROUP_PROCESS, &entry.entry_id).await?;
    }
    Ok(())
}

/// Handle one delivered entry: execute the step it names and report what the batch must do with
/// it — never acking, and never dead-lettering, on its own.
///
/// The dispositions, in the order they matter:
/// - a retryable executor failure is [`Disposition::Pending`], so `XAUTOCLAIM` re-delivers it and
///   the delivery ceiling eventually dead-letters a poison entry;
/// - a permanent (handled) failure and a success are both [`Disposition::Ack`]: the executor is
///   idempotent on `(run_id, position, attempt)` and the record is Postgres;
/// - an entry already at the ceiling is [`Disposition::Dead`] **before** it executes;
/// - `card.moved` is followed by [`follow_card_move`], which answers for the pull it triggers;
/// - any other topic is a notification this group does not execute, and is acked so the PEL stays
///   the retry queue rather than an ever-growing read log.
async fn deliver(
    pool: &PgPool,
    app_key: &str,
    stream: &str,
    entry: &str,
    envelope: &Envelope,
    tenant: TenantId,
    deliveries: u64,
) -> Result<Disposition, BusConsumerError> {
    if envelope.tenant_id != tenant.as_uuid() {
        tracing::error!(
            stream,
            entry,
            envelope_tenant = %envelope.tenant_id,
            tenant = %tenant,
            "an envelope names another tenant: dead-lettered, never executed"
        );
        return Ok(Disposition::Dead {
            reason: "the envelope tenant_id disagrees with its stream".to_owned(),
        });
    }

    // S13 §5.8: a card entering the ACTIVE lane is the old `wip.pull` trigger. This is the one
    // notification the consumer acts on; every other topic below is acked.
    if envelope.topic == crate::bus_relay::TOPIC_CARD_MOVED {
        return follow_card_move(pool, app_key, stream, entry, envelope, tenant, deliveries).await;
    }

    let Some((run_id, position, attempt)) = step_target(envelope) else {
        // A notification for this group (or a `work.requested` this build cannot dispatch).
        if envelope.topic == TOPIC_WORK_REQUESTED {
            tracing::error!(stream, entry, topic = %envelope.topic, "work.requested names no runnable process.step");
            return Ok(Disposition::Dead {
                reason: "work.requested names no runnable process.step".to_owned(),
            });
        }
        return Ok(Disposition::Ack);
    };

    // The ceiling is decided before execution: the count was read once for the whole batch, so no
    // entry in it can change another's verdict.
    if deliveries >= MAX_DELIVERIES {
        tracing::error!(
            stream,
            entry,
            deliveries,
            "a bus entry hit the delivery ceiling"
        );
        return Ok(Disposition::Dead {
            reason: format!("delivered {deliveries} times without an acknowledgement"),
        });
    }

    let outcome = conveyor_actions::process::step::execute_step(
        pool, tenant, app_key, run_id, position, attempt,
    )
    .await;
    match outcome {
        Ok(()) => Ok(Disposition::Ack),
        Err(failure) if failure.retryable => {
            tracing::warn!(
                run = %run_id,
                position,
                attempt,
                error = %failure.message,
                "a bus step failed retryably; the entry stays pending for the autoclaim path"
            );
            Ok(Disposition::Pending)
        }
        Err(failure) => {
            tracing::warn!(
                run = %run_id,
                position,
                attempt,
                error = %failure.message,
                "a bus step failed permanently"
            );
            Ok(Disposition::Ack)
        }
    }
}

/// `card.moved` → `wip.pull` (S13 §5.8): a card entering the ACTIVE lane is the old trigger.
///
/// The event names the lane it landed in, so the lane row supplies both the kind and the board
/// — nothing is guessed from the payload. Only an entry into `active` pulls: a move out, into
/// another kind, or a reorder inside one lane is a notification and is acked untouched. The pull
/// itself is the same [`conveyor_actions::board::pull::wip_pull`] the job arm runs, and it is
/// idempotent by construction (it moves at most `wip_limit − active_count` cards, so a replay
/// finds no slot).
async fn follow_card_move(
    pool: &PgPool,
    app_key: &str,
    stream: &str,
    entry: &str,
    envelope: &Envelope,
    tenant: TenantId,
    deliveries: u64,
) -> Result<Disposition, BusConsumerError> {
    let Some(to_list_id) = envelope
        .payload
        .get("to_list_id")
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
    else {
        tracing::error!(
            stream,
            entry,
            "card.moved names no usable to_list_id; discarded"
        );
        return Ok(Disposition::Ack);
    };
    // A reorder inside one lane is not an entry: the move names the same lane twice.
    if envelope.payload.get("from_list_id") == envelope.payload.get("to_list_id") {
        return Ok(Disposition::Ack);
    }

    let mut tx = store::begin_scoped(pool, tenant).await?;
    let lane = store::list::get_list_record_tx(&mut tx, tenant, to_list_id)
        .await
        .map_err(|error| match error {
            store::list::ListStoreError::Database(error) => error,
            other => sqlx::Error::Protocol(other.to_string()),
        })?;
    tx.commit().await?;
    let Some(lane) = lane else {
        tracing::error!(
            stream,
            entry,
            %to_list_id,
            "card.moved names a lane that does not exist; discarded"
        );
        return Ok(Disposition::Ack);
    };
    if !conveyor_actions::board::pull::lane_entry_pulls(lane.list.kind) {
        return Ok(Disposition::Ack);
    }

    match conveyor_actions::board::pull::wip_pull(pool, app_key, tenant, lane.list.board_id).await {
        Ok(outcome) => {
            tracing::info!(
                board = %lane.list.board_id,
                busy = outcome.busy,
                limit = ?outcome.limit,
                moved = outcome.moved,
                skipped = outcome.skipped,
                "card.moved: wip.pull"
            );
            Ok(Disposition::Ack)
        }
        // A transient failure is retried by the autoclaim path, bounded by the same ceiling a
        // step request has: a poison entry is dead-lettered instead of reclaimed forever.
        Err(error) if error.status >= 500 => {
            if deliveries >= MAX_DELIVERIES {
                tracing::error!(
                    stream,
                    entry,
                    deliveries,
                    "a card.moved entry hit the delivery ceiling"
                );
                Ok(Disposition::Dead {
                    reason: format!("delivered {deliveries} times without an acknowledgement"),
                })
            } else {
                tracing::warn!(
                    %error,
                    board = %lane.list.board_id,
                    "wip.pull failed; the move stays pending for the autoclaim path"
                );
                Ok(Disposition::Pending)
            }
        }
        // A refusal is a real answer (no intake lane, the andon cord): ack it.
        Err(error) => {
            tracing::warn!(
                %error,
                board = %lane.list.board_id,
                "wip.pull was refused"
            );
            Ok(Disposition::Ack)
        }
    }
}

/// `(run_id, position, attempt)` when the envelope is the `process.step` job this build runs.
///
/// The job document is the dispatch key (`{"kind":"process.step"}`) and the payload carries the
/// step's identity — never its resolved input, which the executor claims and records itself.
fn step_target(envelope: &Envelope) -> Option<(Uuid, i32, i32)> {
    let kind = envelope.job.as_ref()?.get("kind")?.as_str()?;
    if kind != store::process::PROCESS_STEP_KIND {
        return None;
    }
    let run_id = envelope
        .payload
        .get("run_id")?
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())?;
    let position = i32::try_from(envelope.payload.get("position")?.as_i64()?).ok()?;
    let attempt = i32::try_from(envelope.payload.get("attempt")?.as_i64()?).ok()?;
    Some((run_id, position, attempt))
}

// The tick-level proof for #536. The unit tests above prove the budget arithmetic; only a real
// tick proves the store call, the permit hand-off and the spawned task are wired together. The
// module borrows the integration harness by `#[path]` — the same harness, from the same file,
// that `crates/store/tests/jobs.rs` includes — so there is still one copy of it.
#[cfg(test)]
#[path = "../tests/common/mod.rs"]
pub(crate) mod tick_test_db;

// S7.2 / CD-5.3: the reap sweeps and the approval-expiry worker are terminal failure paths too;
// an ask-bound run closed by either must answer the asking conversation in the same transaction.

#[cfg(test)]
mod bus_consumer_tests {
    use super::*;
    use serde_json::json;

    /// A `work.requested` envelope as the relay builds it from `run_step.requested`.
    fn step_envelope(payload: serde_json::Value, job: serde_json::Value) -> Envelope {
        Envelope {
            id: Uuid::now_v7(),
            topic: TOPIC_WORK_REQUESTED.to_owned(),
            from: "run".to_owned(),
            correlation_id: None,
            procedure: None,
            tenant_id: Uuid::now_v7(),
            job: Some(job),
            payload,
        }
    }

    #[test]
    fn a_process_step_job_yields_the_executor_triple() {
        let run_id = Uuid::now_v7();
        let envelope = step_envelope(
            json!({"run_id": run_id, "position": 2, "attempt": 1}),
            json!({"kind": "process.step"}),
        );
        assert_eq!(step_target(&envelope), Some((run_id, 2, 1)));
    }

    /// A job kind this build does not execute is not a step, even on `work.requested`.
    #[test]
    fn another_job_kind_is_not_a_step() {
        let envelope = step_envelope(
            json!({"run_id": Uuid::now_v7(), "position": 1, "attempt": 1}),
            json!({"kind": "tool.call"}),
        );
        assert_eq!(step_target(&envelope), None);
    }

    /// A notification carries no job document and must never be executed.
    #[test]
    fn an_envelope_without_a_job_is_not_a_step() {
        let mut envelope = step_envelope(
            json!({"run_id": Uuid::now_v7(), "position": 1, "attempt": 1}),
            json!({"kind": "process.step"}),
        );
        envelope.job = None;
        assert_eq!(step_target(&envelope), None);
    }

    /// A malformed step payload is not a step: the caller dead-letters it rather than
    /// executing a guessed position.
    #[test]
    fn an_incomplete_payload_is_not_a_step() {
        let envelope = step_envelope(
            json!({"run_id": Uuid::now_v7()}),
            json!({"kind": "process.step"}),
        );
        assert_eq!(step_target(&envelope), None);

        let bad_id = step_envelope(
            json!({"run_id": "not-a-uuid", "position": 1, "attempt": 1}),
            json!({"kind": "process.step"}),
        );
        assert_eq!(step_target(&bad_id), None);
    }

    /// The name is a host plus this process's pid, so a restart's leftovers are claimable.
    #[test]
    fn the_consumer_name_carries_the_pid() {
        let name = bus_consumer_name();
        assert!(
            name.ends_with(&format!("-{}", std::process::id())),
            "{name}"
        );
        assert!(!name.starts_with('-'), "{name}");
    }
}
#[cfg(test)]
mod claim_batch_tests {
    use super::*;

    /// The budget is both caps at once: the free in-flight slots and the tenant batch.
    #[test]
    fn the_budget_is_capped_by_permits_and_the_tenant_batch() {
        let semaphore = Arc::new(tokio::sync::Semaphore::new(MAX_IN_FLIGHT_JOBS));
        assert_eq!(
            take_claim_budget(&semaphore, BATCH_PER_TENANT).len(),
            MAX_IN_FLIGHT_JOBS.min(BATCH_PER_TENANT),
        );

        let tight = Arc::new(tokio::sync::Semaphore::new(3));
        assert_eq!(take_claim_budget(&tight, BATCH_PER_TENANT).len(), 3);

        let batch = Arc::new(tokio::sync::Semaphore::new(MAX_IN_FLIGHT_JOBS));
        assert_eq!(take_claim_budget(&batch, 5).len(), 5);
    }

    /// Zero free permits is an empty budget, which the tick treats as "no claim".
    #[test]
    fn no_free_permit_means_no_budget() {
        let semaphore = Arc::new(tokio::sync::Semaphore::new(0));
        assert!(take_claim_budget(&semaphore, BATCH_PER_TENANT).is_empty());
    }

    /// Dropping the budget — including on the claim-error arm — returns every permit.
    #[test]
    fn dropping_the_budget_returns_the_permits() {
        let semaphore = Arc::new(tokio::sync::Semaphore::new(MAX_IN_FLIGHT_JOBS));
        let permits = take_claim_budget(&semaphore, BATCH_PER_TENANT);
        assert_eq!(
            permits.len() + semaphore.available_permits(),
            MAX_IN_FLIGHT_JOBS,
        );
        drop(permits);
        assert_eq!(semaphore.available_permits(), MAX_IN_FLIGHT_JOBS);
    }
}
#[cfg(test)]
mod tick_claim_tests {
    use super::tick_test_db as common;
    use super::*;

    /// A tenant `active_ids` will hand to the tick (`status` defaults to `active`).
    async fn a_tenant(db: &common::TestDb) -> TenantId {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO tenant (slug, name) VALUES ('tick-claims', 'Tick claims') RETURNING id",
        )
        .fetch_one(&db.super_pool)
        .await
        .expect("seed a tenant");
        TenantId::from_uuid(id).expect("non-nil")
    }

    async fn enqueue(db: &common::TestDb, tenant: TenantId, key: &str) {
        store::jobs::enqueue(
            &db.runtime,
            tenant,
            "event.prune",
            key,
            serde_json::json!({}),
            None,
            5,
        )
        .await
        .expect("enqueue")
        .expect("a first enqueue creates the row");
    }

    /// A real worker on the test database. `connect` opens the runtime pool from the config,
    /// exactly as production does; no licence client is configured, and no `licence.sync` job
    /// is enqueued here.
    async fn worker_for(db: &common::TestDb) -> Arc<Worker> {
        let config = Config::from_lookup(|key| match key {
            "APP_ENV" => Some("test".to_owned()),
            "DATABASE_URL" | "DATABASE_LISTEN_URL" | "DATABASE_MIGRATE_URL" => {
                Some(db.runtime_url.clone())
            }
            "JOB_LEASE_SECS" => Some("2".to_owned()),
            _ => None,
        })
        .expect("a test configuration");
        Arc::new(Worker::connect(config).await.expect("connect the worker"))
    }

    async fn statuses(db: &common::TestDb, tenant: TenantId) -> Vec<String> {
        sqlx::query_scalar("SELECT status FROM job WHERE tenant_id = $1 ORDER BY dedupe_key")
            .bind(tenant.as_uuid())
            .fetch_all(&db.super_pool)
            .await
            .expect("read the job statuses")
    }

    async fn status_count(db: &common::TestDb, tenant: TenantId, status: &str) -> usize {
        statuses(db, tenant)
            .await
            .iter()
            .filter(|row| *row == status)
            .count()
    }

    /// P2.1: one tick claims exactly the free permits — five, never the tenant batch beyond
    /// them — and runs each claimed job in its own task.
    #[tokio::test(flavor = "multi_thread")]
    async fn one_tick_claims_exactly_the_free_permit_budget() {
        let db = common::TestDb::fresh().await;
        let tenant = a_tenant(&db).await;
        for key in [
            "tick-1", "tick-2", "tick-3", "tick-4", "tick-5", "tick-6", "tick-7", "tick-8",
        ] {
            enqueue(&db, tenant, key).await;
        }
        let worker = worker_for(&db).await;

        // Leave exactly five slots free: the claim must be sized five, not BATCH_PER_TENANT.
        let mut held = Vec::new();
        for _ in 0..(MAX_IN_FLIGHT_JOBS - 5) {
            held.push(
                Arc::clone(&worker.in_flight)
                    .acquire_owned()
                    .await
                    .expect("hold a permit"),
            );
        }

        worker.tick().await.expect("the tick");
        assert_eq!(
            status_count(&db, tenant, "pending").await,
            3,
            "the tick fills exactly the free permits; got {:?}",
            statuses(&db, tenant).await,
        );

        // One task per claimed job: the five reach `succeeded` in this process.
        for _ in 0..400 {
            if status_count(&db, tenant, "succeeded").await == 5 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        assert_eq!(
            status_count(&db, tenant, "succeeded").await,
            5,
            "each claimed job ran in its own task and finished; got {:?}",
            statuses(&db, tenant).await,
        );

        // And every permit — the three the tasks held and the five held here — comes back.
        drop(held);
        for _ in 0..400 {
            if worker.in_flight.available_permits() == MAX_IN_FLIGHT_JOBS {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert_eq!(
            worker.in_flight.available_permits(),
            MAX_IN_FLIGHT_JOBS,
            "the budget returns to the semaphore"
        );
    }

    /// P2.2: with no free permit the tick issues no claim at all.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_tick_with_no_free_permit_claims_nothing() {
        let db = common::TestDb::fresh().await;
        let tenant = a_tenant(&db).await;
        enqueue(&db, tenant, "no-budget-1").await;
        enqueue(&db, tenant, "no-budget-2").await;
        let worker = worker_for(&db).await;

        let mut held = Vec::new();
        for _ in 0..MAX_IN_FLIGHT_JOBS {
            held.push(
                Arc::clone(&worker.in_flight)
                    .acquire_owned()
                    .await
                    .expect("hold a permit"),
            );
        }

        worker.tick().await.expect("the tick");
        assert_eq!(
            status_count(&db, tenant, "pending").await,
            2,
            "no permit, no claim; got {:?}",
            statuses(&db, tenant).await,
        );
        assert_eq!(
            worker.in_flight.available_permits(),
            0,
            "the tick took nothing"
        );
        drop(held);
        assert_eq!(worker.in_flight.available_permits(), MAX_IN_FLIGHT_JOBS);
    }

    /// P2.3: a claim error releases the whole budget and the tick carries on to the next tenant.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_claim_error_releases_the_budget_and_the_tick_survives() {
        let db = common::TestDb::fresh().await;
        let tenant = a_tenant(&db).await;
        enqueue(&db, tenant, "claim-error").await;
        let worker = worker_for(&db).await;

        // Break the claim in the database: the reap and the claim statement now fail. The
        // tick logs the error and must still return Ok with its budget released.
        sqlx::query("DROP TABLE job CASCADE")
            .execute(&db.super_pool)
            .await
            .expect("drop the job table");

        worker
            .tick()
            .await
            .expect("a claim error is logged, not propagated");
        assert_eq!(
            worker.in_flight.available_permits(),
            MAX_IN_FLIGHT_JOBS,
            "the whole budget came back"
        );
    }
}
#[cfg(test)]
mod ask_terminal_tests {
    use super::tick_test_db as common;
    use super::*;
    use serde_json::{Value, json};

    struct AskFixture {
        db: common::TestDb,
        tenant: TenantId,
        card: Uuid,
        conversation: Uuid,
        run: Uuid,
    }

    /// A minimal card-scoped run with an asking conversation and its `meta.asks` link.
    async fn ask_fixture() -> AskFixture {
        let db = common::TestDb::fresh().await;
        let suffix = Uuid::now_v7().simple().to_string();
        let tenant_id: Uuid = sqlx::query_scalar(
            "INSERT INTO tenant (slug, name) VALUES ($1, 'Ask terminal') RETURNING id",
        )
        .bind(format!("ask-{}", &suffix[..8]))
        .fetch_one(&db.super_pool)
        .await
        .expect("seed the tenant");
        let tenant = TenantId::from_uuid(tenant_id).expect("a non-nil tenant");
        let project: Uuid = sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name)
             VALUES ($1, $2, 'Ask terminal') RETURNING id",
        )
        .bind(tenant_id)
        .bind(format!("ask-{}", &suffix[..8]))
        .fetch_one(&db.super_pool)
        .await
        .expect("seed the project");
        let board: Uuid = sqlx::query_scalar(
            "INSERT INTO board (tenant_id, project_id, name) VALUES ($1, $2, 'Board') RETURNING id",
        )
        .bind(tenant_id)
        .bind(project)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed the board");
        let lane: Uuid = sqlx::query_scalar(
            "INSERT INTO list (tenant_id, board_id, name, position, kind)
             VALUES ($1, $2, 'Active', 0, 'active') RETURNING id",
        )
        .bind(tenant_id)
        .bind(board)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed the lane");
        let card_type: Uuid = sqlx::query_scalar(
            "INSERT INTO card_type (tenant_id, code, label)
             VALUES ($1, 'feature', 'Feature') RETURNING id",
        )
        .bind(tenant_id)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed the card type");
        let card: Uuid = sqlx::query_scalar(
            "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position)
             VALUES ($1, $2, $3, $4, 'Ask work', 0) RETURNING id",
        )
        .bind(tenant_id)
        .bind(board)
        .bind(lane)
        .bind(card_type)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed the card");

        let mut tx = store::begin_scoped(&db.runtime, tenant)
            .await
            .expect("scope the fixture");
        let run = store::run::insert_run_tx(
            &mut tx,
            tenant,
            &store::run::NewRun::new(project, Some(card)),
        )
        .await
        .expect("insert the run")
        .id;
        let conversation = store::copilot::insert_conversation_tx(
            &mut tx,
            tenant,
            &store::copilot::NewConversation {
                user_id: None,
                project_id: Some(project),
                subject_kind: None,
                subject_id: None,
                position_id: None,
                title: "Ask terminal".to_owned(),
            },
        )
        .await
        .expect("insert the conversation")
        .id;
        store::copilot::record_ask_link_tx(
            &mut tx,
            tenant,
            conversation,
            card,
            run,
            Uuid::now_v7(),
        )
        .await
        .expect("record the ask link");
        tx.commit().await.expect("commit the fixture");

        AskFixture {
            db,
            tenant,
            card,
            conversation,
            run,
        }
    }

    async fn turns(fx: &AskFixture) -> Vec<(String, String, Value)> {
        sqlx::query_as(
            "SELECT role, body, meta FROM conversation_turn
              WHERE tenant_id = $1 AND conversation_id = $2 ORDER BY seq",
        )
        .bind(fx.tenant.as_uuid())
        .bind(fx.conversation)
        .fetch_all(&fx.db.super_pool)
        .await
        .expect("read the conversation turns")
    }

    async fn conversation_events(fx: &AskFixture) -> Vec<(String, Value)> {
        sqlx::query_as(
            "SELECT type, payload FROM event
              WHERE tenant_id = $1 AND topic = $2 ORDER BY seq",
        )
        .bind(fx.tenant.as_uuid())
        .bind(format!("conversation:{}", fx.conversation))
        .fetch_all(&fx.db.super_pool)
        .await
        .expect("read the conversation events")
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_reaped_dead_ask_run_writes_its_failure_answer_once() {
        let fx = ask_fixture().await;
        sqlx::query(
            "INSERT INTO job (tenant_id, kind, dedupe_key, status, payload)
             VALUES ($1, 'run.execute', $2, 'dead', $3)",
        )
        .bind(fx.tenant.as_uuid())
        .bind(format!("run:{}", fx.run))
        .bind(json!({"run_id": fx.run}))
        .execute(&fx.db.super_pool)
        .await
        .expect("insert the dead driving job");

        run_reap(&fx.db.runtime, fx.tenant)
            .await
            .expect("the reap sweep runs");

        let (status, error_class, error_message): (String, Option<String>, Option<String>) =
            sqlx::query_as(
                "SELECT status, error_class, error_message FROM run
                  WHERE tenant_id = $1 AND id = $2",
            )
            .bind(fx.tenant.as_uuid())
            .bind(fx.run)
            .fetch_one(&fx.db.super_pool)
            .await
            .expect("read the reaped run");
        assert_eq!(status, "failed");
        assert_eq!(error_class.as_deref(), Some("crashed"));
        let detail = error_message.expect("the run records its crash detail");
        assert_eq!(detail, "the run.execute job died");

        let recorded = turns(&fx).await;
        assert_eq!(recorded.len(), 1, "one failure answer: {recorded:?}");
        assert_eq!(recorded[0].0, "assistant");
        assert_eq!(
            recorded[0].1,
            format!("The agent could not answer: run.crashed: {detail}")
        );
        assert_eq!(
            recorded[0].2,
            json!({"card_id": fx.card.to_string(), "run_id": fx.run.to_string()}),
            "the failure answer names its card and run"
        );
        let events = conversation_events(&fx).await;
        assert_eq!(events.len(), 1, "{events:?}");
        assert_eq!(events[0].0, "conversation_turn.created");
        assert_eq!(events[0].1["card_id"], json!(fx.card));
        assert_eq!(events[0].1["run_id"], json!(fx.run));

        // A second sweep finds nothing and writes no duplicate answer or event.
        run_reap(&fx.db.runtime, fx.tenant)
            .await
            .expect("the second reap sweep runs");
        assert_eq!(turns(&fx).await.len(), 1);
        assert_eq!(conversation_events(&fx).await.len(), 1);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_reaped_overdue_ask_run_writes_its_failure_answer_once() {
        let fx = ask_fixture().await;
        sqlx::query(
            "UPDATE run SET status = 'running', progress_at = now() - interval '1 hour'
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(fx.tenant.as_uuid())
        .bind(fx.run)
        .execute(&fx.db.super_pool)
        .await
        .expect("make the run live and stale");

        run_reap(&fx.db.runtime, fx.tenant)
            .await
            .expect("the reap sweep runs");

        let (status, error_class, error_message): (String, Option<String>, Option<String>) =
            sqlx::query_as(
                "SELECT status, error_class, error_message FROM run
                  WHERE tenant_id = $1 AND id = $2",
            )
            .bind(fx.tenant.as_uuid())
            .bind(fx.run)
            .fetch_one(&fx.db.super_pool)
            .await
            .expect("read the overdue run");
        assert_eq!(status, "failed");
        assert_eq!(error_class.as_deref(), Some("overdue"));
        let detail = error_message.expect("the run records its overdue detail");
        assert!(
            detail.starts_with("overdue: no agent-loop progress since "),
            "{detail}"
        );
        assert!(detail.contains("cap 300s"), "{detail}");

        let recorded = turns(&fx).await;
        assert_eq!(recorded.len(), 1, "one failure answer: {recorded:?}");
        assert_eq!(recorded[0].0, "assistant");
        assert_eq!(
            recorded[0].1,
            format!("The agent could not answer: run.overdue: {detail}")
        );
        assert_eq!(
            recorded[0].2,
            json!({"card_id": fx.card.to_string(), "run_id": fx.run.to_string()}),
            "the failure answer names its card and run"
        );
        let events = conversation_events(&fx).await;
        assert_eq!(events.len(), 1, "{events:?}");
        assert_eq!(events[0].0, "conversation_turn.created");

        run_reap(&fx.db.runtime, fx.tenant)
            .await
            .expect("the second reap sweep runs");
        assert_eq!(turns(&fx).await.len(), 1);
        assert_eq!(conversation_events(&fx).await.len(), 1);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn an_expired_gate_on_an_ask_run_writes_its_failure_answer_once() {
        let fx = ask_fixture().await;
        let approval_id = {
            let mut tx = store::begin_scoped(&fx.db.runtime, fx.tenant)
                .await
                .expect("scope the gate seed");
            store::run::transition_run_tx(&mut tx, fx.tenant, fx.run, RunStatus::Running)
                .await
                .expect("start the run");
            let approval = store::approval::open_gate_tx(
                &mut tx,
                fx.tenant,
                fx.run,
                "review",
                "gate",
                1,
                Some(chrono::Utc::now() - chrono::Duration::minutes(5)),
                None,
            )
            .await
            .expect("open the due gate");
            // The escalation notice written when the run parked (CD-5.4) keeps its approval id;
            // the terminal failure answer must still land after it.
            store::copilot::append_turn_tx(
                &mut tx,
                fx.tenant,
                &store::copilot::NewTurn {
                    conversation_id: fx.conversation,
                    role: "assistant".to_owned(),
                    body: format!(
                        "The agent needs a decision before it can answer: approval {} is waiting for review.",
                        approval.id
                    ),
                    meta: json!({
                        "card_id": fx.card.to_string(),
                        "run_id": fx.run.to_string(),
                        "approval_id": approval.id.to_string(),
                    }),
                    trace_id: None,
                },
            )
            .await
            .expect("append the parked notice turn");
            tx.commit().await.expect("commit the gate seed");
            approval.id
        };

        approval_expire(&fx.db.runtime, fx.tenant, "conveyor")
            .await
            .expect("approval.expire runs");

        let (status, error_class): (String, Option<String>) =
            sqlx::query_as("SELECT status, error_class FROM run WHERE tenant_id = $1 AND id = $2")
                .bind(fx.tenant.as_uuid())
                .bind(fx.run)
                .fetch_one(&fx.db.super_pool)
                .await
                .expect("read the expired run");
        assert_eq!(status, "cancelled");
        assert_eq!(error_class.as_deref(), Some("approval_expired"));

        let recorded = turns(&fx).await;
        assert_eq!(recorded.len(), 2, "notice + failure answer: {recorded:?}");
        assert_eq!(recorded[1].0, "assistant");
        assert_eq!(
            recorded[1].1,
            format!("The agent could not answer: approval.expired: approval {approval_id} expired")
        );
        assert_eq!(
            recorded[1].2,
            json!({"card_id": fx.card.to_string(), "run_id": fx.run.to_string()}),
            "the failure answer names its card and run (not the approval)"
        );
        let events = conversation_events(&fx).await;
        assert_eq!(events.len(), 1, "{events:?}");
        assert_eq!(events[0].0, "conversation_turn.created");
        assert_eq!(events[0].1["card_id"], json!(fx.card));
        assert_eq!(events[0].1["run_id"], json!(fx.run));

        approval_expire(&fx.db.runtime, fx.tenant, "conveyor")
            .await
            .expect("a second approval.expire is a no-op");
        assert_eq!(turns(&fx).await.len(), 2);
        assert_eq!(conversation_events(&fx).await.len(), 1);
    }
}
