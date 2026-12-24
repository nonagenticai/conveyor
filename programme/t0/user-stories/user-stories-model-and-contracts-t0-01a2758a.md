---
document_id: "01a2758a-1395-77cd-bc64-48ed6891bd65"
version: 1
title: "User stories — Model and contracts (T0)"
project: "T0"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:33:28.624434+00:00"
---

# User stories — Model and contracts (T0)

## Personas

- **The programme owner** — approves V2's organisational model and the tranche-0 T0 gate; the project re-closes on that approval.
- **The tenant admin** — creates industries and departments, curates the job catalogue, publishes and retires releases, and creates and retires bindings.
- **The job author** — writes the job anatomy (charter, capability, procedure reference, model reference, recipe, knowledge pins, memory, tool grants, limits, gates, authority) that a release freezes.
- **The run caller** — names a binding when creating a run; a retired or unpinned binding must be refused, not honoured.
- **The executor author** — adds an executor kind as an implementation plus an enum value, never as a branch in the run path (D61).
- **The T2 owner** — consumes the decision-ladder schema and contracts; evaluation behaviour is T2's, not T0's.
- **The delivery leads of T1, T2 and T3** — blocked by T0; the organisation spine is their prerequisite (SPEC §12).
- **The design-site reader** — reads the Organisation page with its live rows and LIVE ribbon.

## Stories

- As the programme owner, I want the organisational model approved and the spine shipped first, so that T1–T3 start on real rows and no concept has two stores (D40).
- As a tenant admin, I want `industries.create` and an ordered `department` tree, so that the organisation is tenant-scoped rows rather than fixtures.
- As a job author, I want a `job_catalogue` and an immutable `job_release` with a SHA-256 release hash, so that a published release cannot be rewritten by an application bug.
- As a tenant admin, I want a `job_binding` that pins exactly one release hash and one executor kind, so that a run executes a known, frozen job.
- As a run caller, I want a run on a retired or mismatched binding refused `409 job_binding_stale` before any model call, so that stale work neither executes nor spends.
- As an executor author, I want one internal `Executor` contract with an extensible `executor_kind`, so that a new kind is an implementation plus an enum value, not a branch through the run path.
- As the T2 owner, I want the decision-ladder types as schema and contracts only, so that T2 evaluates them without a second store.
- As a design-site reader, I want the Organisation page to render the live rows with a LIVE ribbon, so that the published surface is inspectable and unwired sections stay DESIGN.

## Scenarios

- Given a fresh database, when migrations run, then `industry`, `job_catalogue`, `job_department`, `job_release` and `job_binding` exist with FORCE RLS and tenant policies, `department` carries `industry_id`, `ordinal` and `is_primary`, and `run.job_binding_id` and `run.release_hash` are nullable.
- Given the embedded migration list, when it is read, then it carries `(40, "organisation")` — the next free number moved to 40 when `0039_document_outputs.sql` took 39.
- Given one job placed in two departments, when the join rows are read, then the ordinals are contiguous from 1 and exactly one placement is primary.
- Given the same job and pins compiled twice, when the release hash is computed, then the hashes are identical and the snapshots byte-identical — explicit recursive key sort, then SHA-256.
- Given a retired binding, when `runs.create` names it, then the response is `409 job_binding_stale`, it names the binding's release hash and the requested one, and no `run` or `job` row is written.
- Given an active binding, when a run names it with its pinned release, then the run records `job_binding_id` and `release_hash`; an internal-agent binding also records its pinned agent.
- Given a job with no capability, agent or procedure, when a binding is created, then it is refused `422`; given a viewer, when `job_releases.publish` is invoked, then it is `403` and no release row is written.
- Given a test-only third executor kind, when it registers, then a run resolves it without editing the run path.
- Given one tenant, when `migrate --seed` runs twice, then the three industries, the five ordered departments and the job rows exist once and the second run changes no row.
- Given a seeded tenant, when `conveyor snapshot` runs, then `organisation.json` carries the industries, departments, jobs, releases and bindings and no secret value or email.
- Given the live design site, when the Organisation page loads, then it renders the live rows and the ribbon shows LIVE, while unwired sections keep DESIGN.

## Verify

- `cargo test -p conveyor-store --test organisation` — schema and RLS, department ordering, release-hash determinism, binding/executor agreement, the retired-pin refusal, the third-kind registration and the seed.
- `cargo test -p conveyor-server --test organisation_gate` — the 409 before the insert, the pin recording, and the 422/403 refusals.
- `cargo test -p conveyor-actions --test registry --test parity_http_mcp` — every organisation action served over HTTP and MCP and matching `served-spec.lock.json`.
- `cargo test -p conveyor-server --test snapshot_deterministic organisation_is_populated_for_a_seeded_tenant` — `organisation.json` populated for a seeded tenant.
- `node docs/design/scripts/check-data.cjs` — the design data matches the snapshot.
- `python3 scripts/verify-project.py --project T0` — the acceptance manifest `acceptance/programme/T0.toml`.

## Links

- Issue: #34; PR #65 (merged `1f48e2685e333ef2f6704e677afaae9f80e664f1`, 2026-11-14).
- Spec: `docs/SPEC_V2.md` §4.1–§4.6, §10.3–§10.5, §12 T0; decisions D38, D40, D60, D61.
- Design source: `docs/design/v2.js` F.industries/departments/jobs/releases/bindings (#32, closed).
- Code: `migrations/0040_organisation.sql`, `crates/domain/src/executor.rs`, `crates/store/src/organisation.rs`, `crates/actions/src/organisation.rs`, `seed/organisation.json`.
- Record: `docs/evidence/rework/T0.json`; `acceptance/programme/T0.toml`.

## Notes

Reconstructed from the issue, the merged PR and the programme record on 2026-11-28 for standard v4. T0 closed on 2026-11-14 and the project re-closed green at snapshot `7f0df874e7c26681ee36923b5c17e76a99254b24` on 2026-11-26. This is the Delivery narrative the standard asks for, not a new claim.
