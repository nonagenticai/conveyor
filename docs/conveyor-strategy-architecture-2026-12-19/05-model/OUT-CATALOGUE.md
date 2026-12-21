# DRAFT — OUT catalogue authored from the package sources (#3119)

**Status:** DRAFT machine-readable-input companion to `conveyor-target.archimate.json` (input to
C-U9). It is **not** a published artefact and creates no `content_hash`, `model_id`, `view_id`,
`graph_hash` or database row.

**Owner decision (2026-12-19; `../DECISION-REGISTER.md` §2b, GAP-06):** author the full OUT
catalogue from the package sources now before C-U9 publishes; the four documented labels are
confirmed; undefined ids stay explicit GAP.

## Rule

The catalogue is authored only from the package sources:

- `01-prior/02-strategy-motivation-analysis.md` §4 chains 1–4 (the four chain diagrams and their text);
- `00-decisions/02-capability-catalogue-decision.md` §3b (the capability trace table's `Motivation (GO / OUT)` column);
- `00-decisions/03-data-architecture-evolution.md` §3.1 (the target graph's `outcome -[realization]-> goal` pin);
- `01-prior/01-strategy-motivation-report-plan.md` §4 inventory and key chains (the only place the wider `OUT-xx` range is named);
- `seed/programme-definition.json` `links` (the 15 benefit links that carry operational-outcome labels `O1…O12`);
- `../BUSINESS-ARCHITECTURE.md` §5 (the value-stream outcome column).

No label, element or edge is invented. An id with no label or definition in a source is recorded
below as an explicit **GAP**, not modelled, and gets no `out_*` element.

## Confirmed OUT catalogue (four documented labels)

| OUT id | Confirmed label | Operational outcome label (`seed/programme-definition.json`) | Goal edge(s) in the model | Source |
|---|---|---|---|---|
| `OUT-04` | Every decision auditable | `O3 Every decision is auditable` | `out-04 -[realization]-> go-01` (chain 1) and `out-04 -[realization]-> go-04` (chain 3) — both kept per `DECISION-REGISTER.md` §2b GAP-08 | `01-prior/02` §4 chain 1 and chain 3; `00-decisions/02` §3b (C-01, C-02, C-03, C-18, C-19, C-21 `OUT-04 → GO-01`, C-21 conflict); `../BUSINESS-ARCHITECTURE.md` §5 |
| `OUT-05` | Conveyor runs itself | `O5 The conveyor develops and operates itself` | `out-05 -[realization]-> go-05` (chain 2); no value stream realizes `OUT-05` (GAP-07) | `01-prior/02` §4 chain 2; `00-decisions/02` §3b (C-09 `OUT-05 → GO-05`) |
| `OUT-07` | Marketing and sales run on governed runs | `O8 Marketing and sales run on governed runs` | `out-07 -[realization]-> go-08` (chain 4) | `01-prior/02` §4 chain 4; `00-decisions/02` §3b (C-10, C-11, C-12 `OUT-07 → GO-08`); `../BUSINESS-ARCHITECTURE.md` §5 |
| `OUT-10` | Configuration changes measured | `O11 Configuration changes are measured and adopted on evidence` | `out-10 -[realization]-> go-06` (chain 2) | `01-prior/02` §4 chain 2; `00-decisions/02` §3b (C-07 `OUT-10 → GO-06`); `../BUSINESS-ARCHITECTURE.md` §5 |

Each confirmed element in `conveyor-target.archimate.json` carries
`meta.catalogue_status` starting `CONFIRMED`, `meta.operational_outcome` with the exact
`seed/programme-definition.json` label above, and `meta.source` citing the label source.

## Explicit GAP — OUT ids with no definition in any source

`01-prior/01-strategy-motivation-report-plan.md` §4 lists `OUT-xx (in chains: OUT-02…05, 07…10)`
and its key-chain sentence (same section) says `VS-03` "realizes `OUT-07…09` → `GO-08`". Those
are range/narrative mentions only: no label, definition, value stream or goal binding is stated
for the ids below anywhere in the package or in `seed/programme-definition.json`.

| OUT id | Why it stays GAP | No element? |
|---|---|---|
| `OUT-02` | Named only in the `OUT-02…05` inventory range (`01-prior/01` §4); no label or definition in any source | yes — not modelled |
| `OUT-03` | Named only in the `OUT-02…05` inventory range (`01-prior/01` §4); no label or definition in any source | yes — not modelled |
| `OUT-08` | Named only in the `OUT-07…09` narrative line (`01-prior/01` §4) "`OUT-07…09` → `GO-08`"; no label or definition in any source | yes — not modelled |
| `OUT-09` | Named only in the `OUT-07…09` narrative line (`01-prior/01` §4) "`OUT-07…09` → `GO-08`"; no label or definition in any source | yes — not modelled |

`OUT-01`, `OUT-06`, `OUT-11` and higher are not named by any package source; they are undefined
and excluded (also explicit GAP, with no element). `check_model.py` rejects any `out-*` element
outside the four confirmed keys so an undefined id can never be added by guesswork.

## Operational outcomes in `seed/programme-definition.json` (no invented OUT mapping)

The 15 `links` rows carry 12 distinct operational-outcome labels `O1…O12`. Only four have a
documented `OUT-xx` id in the package sources (the confirmed table above). The other eight have
no `OUT-xx` id assigned by any source; they are **not** mapped by guesswork:

| Operational outcome label (source) | Documented OUT id |
|---|---|
| `O1 One model, one store` | none in any source — GAP |
| `O2 Jobs, not code paths` | none in any source — GAP |
| `O3 Every decision is auditable` | `OUT-04` (`01-prior/02` §4 chains 1 and 3) |
| `O4 Every tool is governed` | none in any source — GAP |
| `O5 The conveyor develops and operates itself` | `OUT-05` (`01-prior/02` §4 chain 2) |
| `O6 The public can see and challenge the design` | none in any source — GAP |
| `O7 Meetings decide with the affected departments` | none in any source — GAP |
| `O8 Marketing and sales run on governed runs` | `OUT-07` (`01-prior/02` §4 chain 4) |
| `O9 Website content is authored, reviewed and published through one governed path` | none in any source — GAP |
| `O10 Content production is registered, metered and budgeted` | none in any source — GAP |
| `O11 Configuration changes are measured and adopted on evidence` | `OUT-10` (`01-prior/02` §4 chain 2) |
| `O12 The agent platform integrates through one governed boundary` | none in any source — GAP |

`seed/programme-definition.json` stays frozen (`00-decisions/03-data-architecture-evolution.md`
§3.3); `benefits.trace` resolves `operational_outcome` text to model element `meta.key`/`name`
at read time and returns `unlinked[]` for an unresolved reference, never guessing (C-U5).
