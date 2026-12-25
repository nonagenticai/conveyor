# `seed/processes/` — the software-development process catalogue (tenant content)

The process model (SPEC D6/D20/D22/D28/D29/D30) makes a **process** the executor: an ordered list
of steps, each judged against its **SOP** (the `procedure` table). This directory is ONE catalogue:
the 296 per-type processes (74 card types × four list stages) and the 55 named processes (`cap.*`,
`ask_fr`, `kata.open`, `swebench-fix`) that describe a software-development lifecycle.

⛔ **There is NO universal tenant seed.** A tenant may run accounting, marketing, software
development, or project management with human members; installing this catalogue into a new
tenant would presuppose its business. It is installed **only** by an explicit, per-tenant request:

```bash
conveyor migrate --process-catalogue --tenant <slug>
```

It never rides `migrate --seed`, and `projects.create` never requires it: with no published start
process the project, board and start card are still created, and no run is started.

The install runs `seed_catalogue` for the tenant first, and that also installs the **built-in
prompt catalogue** (`agent@1`, `copilot_system@1`, `prompt_audit@1`, D27). That is not a
convenience: every agent above pins `prompt: agent`, and `process_runs.start` refuses a capability
whose prompt pin is not an active prompt (`409 capability_not_ready`), so a catalogue installed
without it has zero runnable processes. Measured on the live tenant 2026-11-15 — 123 agents, 333
published processes, 0 prompt rows, every start refused.

The files are *content*: the loader imports them into `process`, `process_step`, `procedure` (SOP)
and `capability_agent`; nothing here is compiled into behaviour, and the database is the only
runtime source of truth. A tenant's later edits through `processes.*` are never overwritten by the
install path (the loader skips any published key).

### Reconciling changed seed definitions (`--reconcile-process-catalogue`)

Because the install path skips published keys, a seed update (a new step input, a changed workflow
definition) never reaches a tenant that already installed the catalogue. The explicit, per-tenant
reconcile command publishes new versions of the seed-owned workflows and processes that differ:

```bash
conveyor migrate --reconcile-process-catalogue --tenant <slug>
```

It also installs missing rows, then for each published workflow or process compares the seed-owned
definition with the published version using canonical JSON (object-key order and workflow edge
order are ignored, and process steps are position-ordered). An unchanged key is untouched; a changed
key gets one new published version and the prior version is retired; a second run creates nothing.
A key with an unpublished draft is refused rather than overwritten, and the reconcile is
tenant-scoped and never runs automatically. Like `--process-catalogue`, the flag requires an
explicit `--tenant`.

> ⚠️ **Intentional destructive seed-owned overwrite.** Reconcile compares the runtime seed
> definition with the published version and has no way to distinguish a tenant edit to a seed key
> from a stale seed. Any tenant customization of a seed key (a changed title, description, step
> or input template, workflow definition, outputs, capability or list binding) makes the published
> version differ from the seed and is therefore replaced by the seed definition in a new published
> version, retiring the tenant-edited version. Tenant customization of seed keys is **not
> preserved** — customize under a non-seed key, or do not run reconcile for that tenant. Only
> unpublished drafts are protected (the run refuses them); published edits are not.

## Files

| path | what |
|---|---|
| `types/<card_type>.yaml` | one card type: its SOPs, four list processes, and its process agent |
| `named.yaml` | the 51 `cap.<family>.<fn>` + `ask_fr` + `kata.open` processes |
| `manifest.yaml` | the generated index: 296 entries, `key → {type file, list}` |
| `maps.yaml` | the three `process_map` phase DAGs (`it`, `kata`, `py2rust`); applied by `apply_all` after `named.yaml` |
| `workflows/<name>.yaml` | The reusable tool sequences, published as `workflow` rows a process `call` step resolves (process-first, workflow-second). `catalogue.yaml` ships four: `flow.card-brief`, `flow.card-note`, `flow.document-revise` and `content.publication` (CONTENT WP5, 2026-12-25) — the first three are two-node `{schema: 1, nodes, edges}` documents whose templates address `run.inputs.*`. **Scope:** the 348 old n8n flows are not being ported (owner audit 2026-11-10); a sequence earns a row here only when more than one process needs it as one step. The loader skips a key already published, so a tenant's later `workflows.*` edit survives a re-install (`v1-s13-1`); `--reconcile-process-catalogue` publishes a new version when a workflow's seed definition differs. |


## Coverage: which catalogue types have processes, and which do not

The 296 type processes are the **n8n matrix** — 74 card types × four list stages. `seed/catalogue.json`
declares 88 card-type codes; the five `wf_*` codes (`wf_andon_scope`, `wf_change`, `wf_observe`,
`wf_probe`, `wf_root_cause`, all placed in the `kata` project type) and the other card types outside
the matrix are **not in that matrix** and therefore have no type file. That is a boundary, not a
missing import: a card of such a type has no published process, and `process_runs.start` by key is
the only way one runs. `phase_coverage_check` is the inverse — a type file authored for the flows
the ledger targets, with no `catalogue.json` entry — and `the_manifest_matches_the_type_files_exactly`
asserts exactly the 74 × 4 = 296 the matrix defines.

## `maps.yaml`

The three project maps shipped today:

| key | project type | phases, in order |
|---|---|---|
| `it` | `it` | setup → preliminary → analysis → design → execution → test |
| `kata` | `kata` | setup → preliminary → execution |
| `py2rust` | `py2rust` | setup → plan → port → parity → cutover |

Each entry is a `process_map` document (`schema`, `nodes`, `edges`). Its phase nodes repeat the
project type's `meta.phases` from `seed/catalogue.json` exactly — the loader fails closed if a
node does not resolve. At apply time the loader resolves the project type
(`catalogue_entry(kind='project_type')`), builds `MapFacts` from the published process keys, the
tenant's capability codes, that project type's `meta.phases` and the `milestone_kind` codes, runs
`conveyor_domain::process_map::validate`, then creates and publishes version 1. A map already
published for its `(key, project_type)` is skipped, so a second apply inserts nothing.

`kaizen`, `meta_procedure`, `meta_prompt` and `program` declare **zero phases and zero card
types** in `seed/catalogue.json`, so no map is derived for them. Giving one of them a phase means
adding its map here too.

## A type file

```yaml
card_type: development_bug_fix          # catalogue card_type code (seed/catalogue.json)
capability: development                 # capability code the type's agents hang off
outputs: [draft_artifact_id, reviewed_artifact_id, published_artifact_id]

agent:                                  # ONE capability_agent for the type
  key: development_bug_fix              # tenant-unique; equals process_key by convention
  role: process_agent
  prompt: agent                         # the compiled prompt recipe (0030's `agent`)
  model: local-llm              # model registry ref
  max_iterations: 12
  timeout_secs: 300                    # the agent loop's bound (the DB allows 1..=300); the
                                       # inference.chat action bound must not be shorter
  allowed_actions: [documents.compose, documents.get, documents.list, cards.get, cards.comment]
                                       # the tool surface the model may call; empty = text only

sops:
  - key: development_bug_fix.ready      # SOP key; every step of the process references one
    title: Bug fix — ready
    definition_of_ready: {checks: [finding_is_confirmed, workspace_imports]}
    definition_of_done:  {checks: [draft_artifact_id]}
    acceptance_criteria:
      - {name: change_is_minimal, text: "The diff changes only what the finding's root cause needs."}
    inspection: {kind: laya, threshold: 0.7, max_rejects: 2}
    outputs: [draft_artifact_id]

processes:
  - key: development_bug_fix.READY
    list: ready                         # ready | doing | qa | done
    title: Bug fix — ready
    steps:
      - position: 1
        kind: agent                     # agent | computed | gate | call | wait
        actor: process_agent            # process_agent | tool_agent | system | human
        action: agent.run
        process_agent: development_bug_fix
        sop: development_bug_fix.ready
        on_result: fail                 # fail | continue | retry
        max_attempts: 1
        input_template: {phase: readying}
      - position: 2
        kind: computed
        actor: system
        action: cards.move
        sop: development_bug_fix.ready
        input_template:
          id: "{{card.id}}"
          list_id: "{{board.lists.active}}"
```

### Rules the loader enforces

1. **Every step names an SOP** (`sop:`), and the SOP must be defined in the same file (or
   `named.yaml`). The publish validator refuses a step without one.
2. **References are symbolic.** `capability:` names a capability code; `process_agent:` names the
   agent **key**; `sop:` names an SOP key; `card_type:` names a catalogue code. The loader resolves
   each to a uuid and fails closed, naming the missing key.
3. **`list` is a catalogue stage**, not a board lane. Board lanes are `intake | active | waiting |
   done | archive`; a computed move addresses one as `{{board.lists.<kind>}}` (the step template
   context exposes them, D21).
4. **A move to the next stage is a computed `cards.move` step**, never a lane-kind shortcut.
5. **Prompts are not stored here.** An agent step names the `agent` prompt recipe; the compiler
   builds the text from the process/SOP/card at run time (0030).
6. **Each type file supplies exactly four processes** — `READY`, `DOING`, `QA`, `DONE`.
   `manifest.yaml` is generated from the files and the loader asserts both directions.

## The four-stage ladder (measured from the v4 design)

| stage | shape |
|---|---|
| READY | one agent (readying) + the computed move |
| DOING | four agents (readying → doing → inspecting → releasing) + the computed move |
| QA | four agents + the computed move |
| DONE | four agents + the computed move |

Per-type content (criteria, outputs, prompts' source material) comes from
`seed/catalogue.json` (`card_types[].definition`) and the v4 capability files under
`~/Movies/n8n-designs/design/choices/v4/capabilities/` (each type's `text`, `phase`, `proof` and
`inspect.criteria`). The per-type criteria ARE the SOP's `acceptance_criteria`.

## `named.yaml`

The 52 `cap.<family>.<fn>` processes (five functions — `consult`, `create`, `inspect`, `plan`,
`unblock` — for nine families, plus the five `project_management.*` and
`kanban_coach.handle_error` and `.v2`), `ask_fr`, `kata.open`, and the S18 process arm's
`swebench-fix`. Same schema as a type process, with `card_type: null` and `list: null`.

## `manifest.yaml` (generated)

```yaml
version: 1
processes:
  - {key: development_bug_fix.READY, file: types/development_bug_fix.yaml, list: ready}
  # … 296 entries
```
A test in `crates/store/tests/process_seed.rs` asserts the manifest matches the type files
exactly (296 entries, four per file) and that every `process:` target in
`parity/n8n-dispositions.tsv` resolves to a seeded key (the ledger test in
`crates/actions/tests/n8n_migration.rs`).

## Runtime catalogue directory and the DB-registered test tenant (#2970, #3459)

The `seed/processes/**` catalogue is runtime content, not embedded at compile time. The loader
(`crates/store/src/process_seed.rs`) resolves the directory in this order:

1. `CONVEYOR_CATALOGUE_DIR` (explicit override),
2. `CONVEYOR_RECORD_ROOT/seed/processes`,
3. `./seed/processes`,
4. `/srv/repo/seed/processes` (the image copies `seed/` to `/srv/repo/seed` in `Dockerfile`),
5. `CARGO_MANIFEST_DIR/../../seed/processes` as the development/test fallback.

`catalogue_dir()` resolves the directory and `catalogue_from(root)` reads sorted `types/*.yaml`,
optional `named.yaml` and `maps.yaml`, and sorted `workflows/*.yaml`; a missing directory or an
unreadable file is a typed `ProcessSeedError` (`CatalogueDirMissing` / `Read`). The production
install command `conveyor migrate --process-catalogue --tenant <slug>` reads the same runtime
catalogue.

Tests and CI do not depend on embedded install counts. They assert invariants over database rows:
every published process has steps, every agent step resolves an active agent, a published SOP and
a capability, every agent names a served model alias, and reported counts match database rows.
The manifest structure tests still assert the generated index shape (296 type entries, four per
type file) and compare it against the registered test tenant's rows.

The test tenant is **DB-registered**: `fixtures/conveyor-test.json` is a runtime fixture document
(read from disk, not `include_dir!` or `include_str!`) loaded by
`conveyor migrate --test-tenant fixtures/conveyor-test.json` (development/test `APP_ENV` only) and
by `conveyor_store::test_tenant::register_test_tenant`. It inserts ordinary rows for the tenant,
membership, active licence, provider service endpoints with model refs, catalogue vocabulary,
capability, agent, SOP, published process and step, then installs the full runtime catalogue
(catalogue vocabulary, built-in prompts, decision policies and the `seed/processes` catalogue) as
ordinary rows for the same tenant. The registration is idempotent. The fixture keys the tenant by
the deterministic test-only id declared as `tenant.id` in the fixture: a slug already owned by a
tenant with a different id is refused with a typed `TestTenantError::SlugCollision` before any row
is written, never silently reused. The served model aliases come from `seed/model-aliases.json`.

### Reconciling old tenants' stale agent model refs

Agents installed before #1704 may still name a retired model alias no longer listed in
`seed/model-aliases.json`, because the process-catalogue loader never revises an existing agent.
This is never rewritten automatically.
An operator reconciles one named tenant explicitly:

```bash
conveyor migrate --reconcile-agent-models --tenant <slug>
```

That command reads `seed/model-aliases.json` and rewrites only that tenant's `capability_agent`
rows whose `model_ref` is not a served alias to `local-llm`; it is idempotent and touches no
other tenant.
