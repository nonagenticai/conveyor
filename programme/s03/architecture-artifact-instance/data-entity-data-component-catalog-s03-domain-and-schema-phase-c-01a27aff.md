---
document_id: "01a27aff-b157-7666-84dd-a6438a2afdfd"
version: 1
title: "Data Entity/Data Component Catalog — S03 Domain and schema (Phase C) - artifact document (2026-11-22)"
project: "S03"
unit: "S03"
category: "architecture-artifact-instance"
published_at: "2026-12-15T18:42:11.968226+00:00"
---

## Metadata

- Artefact: Data Entity/Data Component Catalog — S03 Domain and schema (Phase C)
- Phase: c
- Kind: catalog
- Purpose: The entities S03 adds, each with its owner and its one invariant.
- Scope: the fourteen tables of migrations/0002_domain.sql, the claim primitive and the tenant policy.

## Entries

- **programme / the programme row** - {"note": "tenant-scoped with FORCE RLS; the name is the programme identity", "owner": "domain", "table": "programme"}
- **project / the project row** - {"note": "belongs to a programme; carries project_type_code and status; FORCE RLS", "owner": "domain", "table": "project"}
- **board / the board** - {"note": "belongs to a project; position per project; FORCE RLS", "owner": "domain", "table": "board"}
- **list / the list lane** - {"note": "kind is text CHECK intake|active|waiting|done|archive; wip_limit is the instance, the catalogue row is the template; position per board", "owner": "domain", "table": "list"}
- **card_type / the card type and its rules** - {"note": "carries the rules/meta that may_move reads through project_type.meta.matrix; is_active index", "owner": "domain", "table": "card_type"}
- **card / the card** - {"note": "no state/status column; claim columns and paired-null CHECK; prev_list_id and list_changed_at; generated tsv; version; three partial indexes plus gin(tsv)", "owner": "domain", "table": "card"}
- **run / the run** - {"note": "status CHECK queued|running|waiting_approval|succeeded|failed|cancelled; 0002's uq_run_live is the card-wide form; the tree lands in 0037", "owner": "domain", "table": "run"}
- **approval / the approval** - {"note": "status pending|approved|rejected|expired|voided; uq_appr_pending partial unique; pending-expiry index", "owner": "domain", "table": "approval"}
- **approval_decision / the decision fact** - {"note": "decided_by_kind and via; no version; immutable after insert; approver index", "owner": "domain", "table": "approval_decision"}
- **governed_asset / the governed asset** - {"note": "kind is a column, not a fork; status Draft|InReview|Approved|Superseded|Archived; superseded implies superseded_by_id as an immediate CHECK", "owner": "domain", "table": "governed_asset"}
- **trace_link / the trace edge** - {"note": "typed from/to edges with indexes in both directions", "owner": "domain", "table": "trace_link"}
- **catalogue_entry / the catalogue row** - {"note": "kind has no CHECK by design; S03 fixes the eleven labels; the delivery matrix is a project_type row with meta.matrix", "owner": "domain", "table": "catalogue_entry"}
- **revision / the revision** - {"note": "seq = governed_asset.version, both from 1 (S3-D4); pruning is a job-applied policy on entity_type, never a trigger", "owner": "domain", "table": "revision"}
- **andon_state / the andon row** - {"note": "one lazily created row per tenant; pk tenant_id; engaged partial index", "owner": "domain", "table": "andon_state"}
- **claim_card_tx / the claim primitive** - {"component": "crates/store/src/card.rs", "note": "one UPDATE with the version precondition and the lease arm; returns Option<ClaimGranted{claim_fence, version}>; the same assignee may renew", "owner": "store"}
- **tenant_isolation / the tenancy policy** - {"component": "migrations/0002_domain.sql and migrations/0001_platform.sql::app_current_tenant()", "note": "FOR ALL USING and WITH CHECK on all fourteen tables; ENABLE and FORCE; the runtime role is scoped, the owner sees 0 and a superuser both", "owner": "domain"}

## Links

The Data Entity/Data Component Catalog names the fourteen domain entities and the two store components S03 adds. It derives from the binding data architecture `docs/plans/02-DATA-ARCHITECTURE.md` §2.3–§2.4 and from `migrations/0002_domain.sql`, and it realises the Requirements Catalog `01a20210-cab7-71e6-b75b-552aa081715f` on the data side. It sits in the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95`, traces to contracts `01a20061-bd73-7a89-b08c-bd8b867eb061` and `01a20063-3a7d-7e67-a437-2e0884f6c46a`, and is depended on by the Technology Standards Catalog `01a20247-2027-71af-a747-b86ecca63e79`; the Solution Concept Diagram `01a23aa4-b608-7628-b864-29898587924a` is its component view.

## Document

This document is the artefact document of the approved Data Entity/Data Component Catalog row `01a20243-4b8e-743d-bd3a-9e62015f32fe` (artifact_kind catalog, version 3, phase c, plateau hld, project S03, project id `01a1d039-0d28-743b-86c7-0d0698ed69c1`), whose live `document_id` is this output `01a20243-56a8-7605-ba48-01048b685c61`. Each table entry names the table's one invariant and its owner, each component entry names the file that carries the primitive, and the counts match `migrations/0002_domain.sql` (14 CREATE TABLE, 14 FORCE ROW LEVEL SECURITY); the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95` lists this phase C catalogue.
