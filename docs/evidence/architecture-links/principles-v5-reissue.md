# conveyor#3146 — the principles catalogue re-issued as PF-1 v5 (AP-01…AP-33)

Owner decisions R-01 and R-02 (decision date and adoption date **2026-12-19**) and the owner direction
of 2026-12-20: the principles catalogue is re-authored as **one** catalogue of 33 entries in a fresh
`AP-01…AP-33` sequence — 20 core principles (`AP-01…AP-10` system invariants, `AP-11…AP-20` architecture
principles) and 13 data principles (`AP-21…AP-33`) — superseding v4 `01a26a20-e88e-71d6-87b4-8aaacace8015` without editing v4 in place.
The live governance acts were executed and read back on the deployed conveyor pod, tenant
`nonagentic`, actor conveyor-approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545`; this receipt records them and their measurements.
Machine-readable half: `principles-v5-reissue.measure.json`.

## The defect

Two principle series coexisted and diverged: `SPEC_V2 §3` carried `P1–P11` while PF-1 v4 carried
`P1–P10` with different meanings, and the data architecture carried a separate `P1–P6` / `P7–P13`
series. A `P4` citation meant either dual control or publication, and the data principles were not in
the governed catalogue at all.

## The live acts

| Step | Action | Input | Result (live read-back) |
|---|---|---|---|
| 1 | `architecture.artifacts_create` | PF-1 v5 `principles_catalog`, project PLATFORM `01a1d039-0d39-79ce-84b6-1173b94bc67f`, phase `preliminary`, plateau `psa`, title "Conveyor architecture principles — PF-1", document `01a2757c-9199-7578-9358-31365340f499`, author `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, 33 entries `AP-01…AP-33` (statement, rationale, implications, enforcement, category, origin) | v5 `01a29265-dc42-7a32-9421-fda93f18518e`, status `draft` (row version 1), artifact_version 1, 33 entries |
| 2 | `architecture.artifacts_approve` | `{"id": "01a29265-dc42-7a32-9421-fda93f18518e"}` by the distinct approver conveyor-approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | `status: approved`, row version 2, artifact_version 1, reviewer `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, `reviewed_at` `2026-12-20T07:41:24.885794Z` (2026-12-20) |
| 3 | `architecture.artifacts_retire` (supersede) | `{"id": "01a26a20-e88e-71d6-87b4-8aaacace8015", "replaced_by_id": "01a29265-dc42-7a32-9421-fda93f18518e"}` | v4 `01a26a20-e88e-71d6-87b4-8aaacace8015` `status: superseded`, row version 4, `superseded_by_id: 01a29265-dc42-7a32-9421-fda93f18518e` (2026-12-20); v4 stays immutable |
| 4 | `architecture.artifacts_link` | `{"from_artifact_id": "01a29265-dc42-7a32-9421-fda93f18518e", "to_artifact_id": "01a227ab-d5d0-7615-8aa4-7cd30e0a57f6", "kind": "derivation"}` | link `01a29266-239f-7392-a020-3f4e66ee4d76`, kind `derivation`, version 1, from v5 to the Architecture Requirement Catalog `01a227ab-d5d0-7615-8aa4-7cd30e0a57f6` |
| 5 | committed mirror | `docs/architecture/principles/catalogue.v5.json` | snapshot sha256 `fa01db2eb8efc0519da27ffe33fe43989f9bb67c1b88aadeaf1b202885bde238`; `docs/SPEC_V2.md` §3 is its checked projection |

The live row carries `artifact_version: 1` (the live column) and row version 2 after approval; the
catalogue is **v5** by its title and id, superseding v4 `01a26a20-e88e-71d6-87b4-8aaacace8015`. The creation/approval date is 2026-12-20;
the owner decision and adoption date remain 2026-12-19. The governing artefact is approved and
project-scoped; no v4 field was edited.

## Crosswalk

Old ids are retired and resolve through the crosswalk in the snapshot (`crosswalk`) and in
`docs/SPEC_V2.md` §15.1 (D100): `SPEC P1→AP-11, P2→AP-01, P3→AP-02, P4→AP-03, P5→AP-04, P6→AP-05,
P7→AP-06, P8→AP-07, P9→AP-08, P10→AP-09, P11→AP-10`; `PF-1 v4 P1→AP-11, P2→AP-12, P3→AP-13,
P4→AP-14, P5→AP-15, P6→AP-16, P7→AP-17, P8→AP-18, P9→AP-19, P10→AP-20`; `DP-1→AP-21 … DP-13→AP-33`;
the proposed v5 `AP-01…AP-20` map to `AP-01…AP-20` in the fresh 33-entry sequence; the design fixture
`P-01→AP-11, P-02→AP-17, P-03→AP-10, P-04→AP-20, P-05→AP-03, P-06→AP-04`.

## Measurements

| Half | Source | Result |
|---|---|---|
| Entry completeness | `docs/architecture/principles/catalogue.v5.json` | 33 entries `AP-01…AP-33`, every entry with non-empty statement, rationale, implications, category, origin, enforcement, derivation to benefits `B1–B6`, and realization evidence paths existing at HEAD |
| Snapshot | `docs/architecture/principles/catalogue.v5.json` | sha256 `fa01db2eb8efc0519da27ffe33fe43989f9bb67c1b88aadeaf1b202885bde238`; artifact `01a29265-dc42-7a32-9421-fda93f18518e`, artifact_version 1, row version 2, document `01a2757c-9199-7578-9358-31365340f499`, project PLATFORM `01a1d039-0d39-79ce-84b6-1173b94bc67f` |
| Projection | `docs/SPEC_V2.md` §3 | 33 rows matching the snapshot on id, short name, statement and enforcement |
| Supersession | v4 `01a26a20-e88e-71d6-87b4-8aaacace8015` | superseded by v5 `01a29265-dc42-7a32-9421-fda93f18518e` with `superseded_by_id: 01a29265-dc42-7a32-9421-fda93f18518e`; v4 receipt and its test remain as history |
| Derivation link | `01a29266-239f-7392-a020-3f4e66ee4d76` | kind `derivation`, version 1, from `01a29265-dc42-7a32-9421-fda93f18518e` to `01a227ab-d5d0-7615-8aa4-7cd30e0a57f6` |
| Verifier | fresh check | **TRUE** — the re-issued catalogue is approved and project-scoped; every entry is derived and realized at HEAD |

Note (2026-12-29): the snapshot hash recorded here is that of the date of this record. #4533 changed `docs/architecture/principles/catalogue.v5.json` on 2026-12-29 (two evidence paths of archived scripts); its `snapshot_sha256` is now `5485c819885e409d3d5117451fd40bcd5a875b9794d7bb33d114752df98651a0`.
