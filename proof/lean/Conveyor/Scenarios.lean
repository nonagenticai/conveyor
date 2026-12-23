import Conveyor.Contract
import Conveyor.Domain.Board
import Conveyor.Domain.Approval

namespace Conveyor.Scenarios
open Conveyor.Contract

def svc_01_1 : Scenario :=
  { verify := "svc-01.1"
    action := "portfolios.create"
    given := [{ kind := "precondition", name := "authorised_seat", args := [("role", "admin"), ("scope", "portfolio:write"), ("tenancy", "tenant")] }]
    thenClauses := [{ kind := "clause", name := "row_count", args := [("count", "1"), ("entity", "portfolio")] }, { kind := "clause", name := "event_count", args := [("count", "1"), ("event", "creation")] }] }

def svc_01_1_wellFormed : Prop := Scenario.WellFormed svc_01_1

def svc_01_2 : Scenario :=
  { verify := "svc-01.2"
    action := "portfolios.create"
    given := [{ kind := "precondition", name := "portfolio_exists", args := [("tenancy", "tenant")] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "409")] }, { kind := "clause", name := "row_count", args := [("count", "1"), ("entity", "portfolio")] }] }

def svc_01_2_wellFormed : Prop := Scenario.WellFormed svc_01_2

def svc_01_3 : Scenario :=
  { verify := "svc-01.3"
    action := "portfolios.update"
    given := [{ kind := "precondition", name := "portfolio_version", args := [("version", "3")] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "409")] }, { kind := "clause", name := "field_equals", args := [("entity", "portfolio"), ("field", "version"), ("value", "3")] }] }

def svc_01_3_wellFormed : Prop := Scenario.WellFormed svc_01_3

def svc_01_4 : Scenario :=
  { verify := "svc-01.4"
    action := "portfolio.in_flight"
    given := [{ kind := "precondition", name := "inflight_fixture", args := [("programmes", "2"), ("solo_projects", "1")] }]
    thenClauses := [{ kind := "clause", name := "response_contains", args := [("items", "[\"programmes\",\"items\"]")] }, { kind := "clause", name := "identity_carried", args := [("entity", "project"), ("field", "id")] }] }

def svc_01_4_wellFormed : Prop := Scenario.WellFormed svc_01_4

def svc_01_5 : Scenario :=
  { verify := "svc-01.5"
    action := "portfolios.get"
    given := [{ kind := "precondition", name := "caller_tenant", args := [("target", "A"), ("tenant", "B")] }]
    thenClauses := [{ kind := "clause", name := "refused_no_row", args := [] }] }

def svc_01_5_wellFormed : Prop := Scenario.WellFormed svc_01_5

def svc_04_1 : Scenario :=
  { verify := "svc-04.1"
    action := "benefits.create"
    given := [{ kind := "precondition", name := "authorised_seat", args := [("role", "admin"), ("scope", "portfolio:write"), ("tenancy", "tenant")] }]
    thenClauses := [{ kind := "clause", name := "row_count", args := [("count", "1"), ("entity", "benefit_profile")] }, { kind := "clause", name := "not_realized", args := [("entity", "benefit_profile")] }] }

def svc_04_1_wellFormed : Prop := Scenario.WellFormed svc_04_1

def svc_04_2 : Scenario :=
  { verify := "svc-04.2"
    action := "benefits.update"
    given := [{ kind := "precondition", name := "benefit_with_baseline_transition", args := [] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "422")] }, { kind := "clause", name := "row_unchanged", args := [("entity", "profile")] }] }

def svc_04_2_wellFormed : Prop := Scenario.WellFormed svc_04_2

def svc_04_3 : Scenario :=
  { verify := "svc-04.3"
    action := "benefits.trace"
    given := [{ kind := "precondition", name := "benefit_unlinked_outcome", args := [] }]
    thenClauses := [{ kind := "clause", name := "field_equals", args := [("entity", "benefit_trace"), ("field", "status"), ("paths", "empty"), ("value", "unlinked")] }, { kind := "clause", name := "row_count", args := [("count", "0"), ("entity", "benefit_trace_path")] }] }

def svc_04_3_wellFormed : Prop := Scenario.WellFormed svc_04_3

def svc_04_4 : Scenario :=
  { verify := "svc-04.4"
    action := "benefits.dependency_add"
    given := [{ kind := "precondition", name := "benefit_dependency_pair", args := [] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "422")] }, { kind := "clause", name := "row_count", args := [("count", "0"), ("entity", "benefit_dependency")] }] }

def svc_04_4_wellFormed : Prop := Scenario.WellFormed svc_04_4

def svc_05_1 : Scenario :=
  { verify := "svc-05.1"
    action := "capabilities.create"
    given := [{ kind := "precondition", name := "authorised_seat", args := [("role", "admin"), ("scope", "capabilities:write"), ("tenancy", "tenant")] }]
    thenClauses := [{ kind := "clause", name := "row_count", args := [("count", "1"), ("entity", "capability")] }, { kind := "clause", name := "field_equals", args := [("entity", "capability"), ("field", "meta.catalogue_id"), ("value", "business")] }] }

def svc_05_1_wellFormed : Prop := Scenario.WellFormed svc_05_1

def svc_05_2 : Scenario :=
  { verify := "svc-05.2"
    action := "capabilities.update"
    given := [{ kind := "precondition", name := "capability_published", args := [] }]
    thenClauses := [{ kind := "clause", name := "field_equals", args := [("edit", "preserved"), ("entity", "capability")] }, { kind := "clause", name := "no_seed_overwrite", args := [("entity", "capability")] }] }

def svc_05_2_wellFormed : Prop := Scenario.WellFormed svc_05_2

def svc_05_3 : Scenario :=
  { verify := "svc-05.3"
    action := "capability_domains.list"
    given := [{ kind := "precondition", name := "tenant_no_domains", args := [] }]
    thenClauses := [{ kind := "clause", name := "response_contains", args := [("action", "capability_domains.list"), ("item", "seven_default_domains")] }, { kind := "clause", name := "unchanged_count", args := [("entity", "capability")] }] }

def svc_05_3_wellFormed : Prop := Scenario.WellFormed svc_05_3

def svc_05_4 : Scenario :=
  { verify := "svc-05.4"
    action := "capabilities.portfolio"
    given := [{ kind := "precondition", name := "capability_delivery_rows", args := [] }]
    thenClauses := [{ kind := "clause", name := "response_contains", args := [("action", "capabilities.portfolio"), ("group_by", "C-ID")] }, { kind := "clause", name := "outcome", args := [("field", "unlinked"), ("name", "unlinked_reported")] }] }

def svc_05_4_wellFormed : Prop := Scenario.WellFormed svc_05_4

def svc_06_1 : Scenario :=
  { verify := "svc-06.1"
    action := "architecture.artifacts_create"
    given := [{ kind := "precondition", name := "authorised_seat", args := [("role", "admin"), ("scope", "projects:write"), ("tenancy", "tenant")] }]
    thenClauses := [{ kind := "clause", name := "row_count", args := [("count", "1"), ("entity", "artefact")] }, { kind := "clause", name := "field_equals", args := [("entity", "artifact"), ("field", "status"), ("value", "approved")] }] }

def svc_06_1_wellFormed : Prop := Scenario.WellFormed svc_06_1

def svc_06_2 : Scenario :=
  { verify := "svc-06.2"
    action := "architecture.phases_advance"
    given := [{ kind := "precondition", name := "mandatory_artifact_required", args := [] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "409")] }, { kind := "clause", name := "row_unchanged", args := [("entity", "phase")] }] }

def svc_06_2_wellFormed : Prop := Scenario.WellFormed svc_06_2

def svc_06_3 : Scenario :=
  { verify := "svc-06.3"
    action := "architecture.contracts_request"
    given := [{ kind := "precondition", name := "contract_metadata_missing", args := [("fields", "[\"purpose\",\"scope\",\"review_date\"]")] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "422")] }, { kind := "clause", name := "row_count", args := [("count", "0"), ("entity", "contract")] }] }

def svc_06_3_wellFormed : Prop := Scenario.WellFormed svc_06_3

def svc_06_4 : Scenario :=
  { verify := "svc-06.4"
    action := "architecture.artifacts_supersede"
    given := [{ kind := "precondition", name := "artifact_approved", args := [("version", "1")] }]
    thenClauses := [{ kind := "clause", name := "linked_by_pinned_id", args := [("entity", "artefact"), ("target", "predecessor")] }, { kind := "clause", name := "row_unchanged", args := [("entity", "artefact_predecessor")] }] }

def svc_06_4_wellFormed : Prop := Scenario.WellFormed svc_06_4

def svc_07_1 : Scenario :=
  { verify := "svc-07.1"
    action := "models.create"
    given := [{ kind := "precondition", name := "authorised_seat", args := [("role", "admin"), ("scope", "model:write"), ("tenancy", "tenant")] }]
    thenClauses := [{ kind := "clause", name := "row_count", args := [("count", "1"), ("entity", "model")] }, { kind := "clause", name := "refused", args := [("code", "unknown_modelling_language"), ("status", "422")] }] }

def svc_07_1_wellFormed : Prop := Scenario.WellFormed svc_07_1

def svc_07_2 : Scenario :=
  { verify := "svc-07.2"
    action := "models.traceability"
    given := [{ kind := "precondition", name := "programme_model_published", args := [] }]
    thenClauses := [{ kind := "clause", name := "computed_equals", args := [("subject", "element_counts")] }, { kind := "clause", name := "outcome", args := [("kind", "model_element.meta.key"), ("name", "duplicate_named")] }] }

def svc_07_2_wellFormed : Prop := Scenario.WellFormed svc_07_2

def svc_07_3 : Scenario :=
  { verify := "svc-07.3"
    action := "models.traceability"
    given := [{ kind := "precondition", name := "capability_traces_missing", args := [] }]
    thenClauses := [{ kind := "clause", name := "response_contains", args := [("action", "models.traceability"), ("item", "unbound")] }, { kind := "clause", name := "row_count", args := [("count", "0"), ("entity", "trace_link")] }] }

def svc_07_3_wellFormed : Prop := Scenario.WellFormed svc_07_3

def svc_07_4 : Scenario :=
  { verify := "svc-07.4"
    action := "models.traceability"
    given := [{ kind := "precondition", name := "capability_traces_present", args := [] }]
    thenClauses := [{ kind := "clause", name := "outcome", args := [("kind", "trace_link.traces"), ("name", "duplicate_named")] }, { kind := "clause", name := "field_equals", args := [("entity", "binding_report"), ("field", "complete"), ("value", "false")] }] }

def svc_07_4_wellFormed : Prop := Scenario.WellFormed svc_07_4

def svc_08_1 : Scenario :=
  { verify := "svc-08.1"
    action := "pm.charter"
    given := [{ kind := "precondition", name := "authorised_seat", args := [("job_binding", "required"), ("role", "admin"), ("scope", "projects:write"), ("tenancy", "tenant")] }]
    thenClauses := [{ kind := "clause", name := "row_count", args := [("count", "1"), ("entity", "project")] }, { kind := "clause", name := "linked_by_pinned_id", args := [("entity", "project"), ("field", "charter_asset_id")] }] }

def svc_08_1_wellFormed : Prop := Scenario.WellFormed svc_08_1

def svc_08_2 : Scenario :=
  { verify := "svc-08.2"
    action := "approvals.decide"
    given := [{ kind := "precondition", name := "gate_plan_by_job", args := [] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("code", "conflict"), ("status", "409")] }, { kind := "clause", name := "row_count", args := [("count", "0"), ("entity", "approval_decision")] }] }

def svc_08_2_wellFormed : Prop := Scenario.WellFormed svc_08_2

def svc_08_2_approvalAcceptance : Conveyor.Domain.Approval.Acceptance :=
  { requiresGatePlan := true
    refusedStatus := 409
    refusedCode := "conflict"
    rowCount := 0
    entity := "approval_decision" }

def svc_08_2_semantics (decide : Conveyor.Domain.Approval.Facts → Conveyor.Domain.Approval.Decision) : Prop :=
  Conveyor.Domain.Approval.Acceptance.HoldsWith decide svc_08_2_approvalAcceptance

def svc_08_3 : Scenario :=
  { verify := "svc-08.3"
    action := "projects.baseline"
    given := [{ kind := "precondition", name := "baseline_approved", args := [] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "409")] }, { kind := "clause", name := "row_unchanged", args := [("entity", "baseline")] }] }

def svc_08_3_wellFormed : Prop := Scenario.WellFormed svc_08_3

def svc_08_4 : Scenario :=
  { verify := "svc-08.4"
    action := "projects.close"
    given := [{ kind := "precondition", name := "closure_open_item", args := [] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("code", "closure_open_items_present"), ("status", "409")] }, { kind := "clause", name := "row_unchanged", args := [("entity", "project")] }] }

def svc_08_4_wellFormed : Prop := Scenario.WellFormed svc_08_4

def svc_10_1 : Scenario :=
  { verify := "svc-10.1"
    action := "cards.create"
    given := [{ kind := "precondition", name := "authorised_seat", args := [("role", "admin"), ("scope", "cards:write"), ("tenancy", "tenant")] }]
    thenClauses := [{ kind := "clause", name := "row_count", args := [("count", "1"), ("entity", "card")] }, { kind := "clause", name := "event_count", args := [("count", "1"), ("event", "creation")] }] }

def svc_10_1_wellFormed : Prop := Scenario.WellFormed svc_10_1

def svc_10_2 : Scenario :=
  { verify := "svc-10.2"
    action := "cards.move"
    given := [{ kind := "precondition", name := "card_unmovable", args := [("target", "requested")] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "409")] }, { kind := "clause", name := "row_unchanged", args := [("entity", "card")] }] }

def svc_10_2_wellFormed : Prop := Scenario.WellFormed svc_10_2

def svc_10_2_boardAcceptance : Conveyor.Domain.Board.Acceptance :=
  { requiresUnmovable := true
    refusedStatus := 409
    rowUnchanged := true }

def svc_10_2_semantics (decide : Conveyor.Domain.Board.Facts → Conveyor.Domain.Board.Decision) : Prop :=
  Conveyor.Domain.Board.Acceptance.HoldsWith decide svc_10_2_boardAcceptance

def svc_10_3 : Scenario :=
  { verify := "svc-10.3"
    action := "cards.spec_put"
    given := [{ kind := "precondition", name := "spec_missing_shape", args := [] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "422")] }, { kind := "clause", name := "row_unchanged", args := [("entity", "spec")] }] }

def svc_10_3_wellFormed : Prop := Scenario.WellFormed svc_10_3

def svc_10_4 : Scenario :=
  { verify := "svc-10.4"
    action := "cards.move"
    given := [{ kind := "precondition", name := "completion_requires_proof", args := [("entity", "card")] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "409")] }, { kind := "clause", name := "not_marked_done", args := [("entity", "card")] }] }

def svc_10_4_wellFormed : Prop := Scenario.WellFormed svc_10_4

def svc_14_1 : Scenario :=
  { verify := "svc-14.1"
    action := "meetings.close_item"
    given := [{ kind := "precondition", name := "meeting_open_quorum_rule", args := [] }, { kind := "precondition", name := "qualifying_seats_responded", args := [] }]
    thenClauses := [{ kind := "clause", name := "row_count", args := [("entity", "decision"), ("per", "qualifying_seat")] }, { kind := "clause", name := "outcome", args := [("by", "type_rule")] }] }

def svc_14_1_wellFormed : Prop := Scenario.WellFormed svc_14_1

def svc_14_2 : Scenario :=
  { verify := "svc-14.2"
    action := "meetings.close_item"
    given := [{ kind := "precondition", name := "meeting_type_missing_department", args := [] }]
    thenClauses := [{ kind := "clause", name := "deferred", args := [("reason", "inquorate")] }, { kind := "clause", name := "row_count", args := [("count", "0"), ("entity", "decision")] }] }

def svc_14_2_wellFormed : Prop := Scenario.WellFormed svc_14_2

def svc_14_3 : Scenario :=
  { verify := "svc-14.3"
    action := "meetings.close_item"
    given := [{ kind := "precondition", name := "agenda_item_linked_approval", args := [("dual_control", "true"), ("evidence", "true")] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "any")] }, { kind := "clause", name := "row_unchanged", args := [("entity", "approval_policy")] }] }

def svc_14_3_wellFormed : Prop := Scenario.WellFormed svc_14_3

def svc_14_4 : Scenario :=
  { verify := "svc-14.4"
    action := "meetings.close_item"
    given := [{ kind := "precondition", name := "invited_seat_mcp", args := [] }]
    thenClauses := [{ kind := "clause", name := "decision_via", args := [("via", "meeting")] }, { kind := "clause", name := "recomputed", args := [("subject", "item_arithmetic")] }] }

def svc_14_4_wellFormed : Prop := Scenario.WellFormed svc_14_4

def svc_15_1 : Scenario :=
  { verify := "svc-15.1"
    action := "architecture.board_decide"
    given := [{ kind := "precondition", name := "board_draft_with_charter", args := [] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "409")] }, { kind := "clause", name := "row_count", args := [("count", "0"), ("entity", "approval_decision")] }] }

def svc_15_1_wellFormed : Prop := Scenario.WellFormed svc_15_1

def svc_15_2 : Scenario :=
  { verify := "svc-15.2"
    action := "architecture.board_sit_open"
    given := [{ kind := "precondition", name := "board_convened_pending_approval", args := [] }]
    thenClauses := [{ kind := "clause", name := "row_count", args := [("entity", "decision"), ("per", "qualifying_seat")] }, { kind := "clause", name := "outcome", args := [("by", "type_rule"), ("name", "approval_decided_by_sitting")] }] }

def svc_15_2_wellFormed : Prop := Scenario.WellFormed svc_15_2

def svc_15_3 : Scenario :=
  { verify := "svc-15.3"
    action := "architecture.board_decide"
    given := [{ kind := "precondition", name := "published_and_draft_model", args := [] }]
    thenClauses := [{ kind := "clause", name := "response_contains", args := [("action", "architecture.board_decide"), ("item", "content_hash")] }, { kind := "clause", name := "refused", args := [("status", "409")] }] }

def svc_15_3_wellFormed : Prop := Scenario.WellFormed svc_15_3

def svc_15_4 : Scenario :=
  { verify := "svc-15.4"
    action := "architecture.board_decide"
    given := [{ kind := "precondition", name := "standing_delegation", args := [] }]
    thenClauses := [{ kind := "clause", name := "approval_decision_names_delegation", args := [("delegation_ref", "delegation"), ("entity", "approval_decision")] }, { kind := "clause", name := "refused", args := [("code", "delegation_ref_not_input"), ("status", "409")] }] }

def svc_15_4_wellFormed : Prop := Scenario.WellFormed svc_15_4

def svc_16_1 : Scenario :=
  { verify := "svc-16.1"
    action := "positions.create"
    given := [{ kind := "precondition", name := "authorised_seat", args := [("role", "admin"), ("scope", "organisation:write"), ("tenancy", "tenant")] }]
    thenClauses := [{ kind := "clause", name := "row_count", args := [("count", "1"), ("entity", "position")] }, { kind := "clause", name := "response_contains", args := [("action", "positions.chart"), ("item", "position")] }] }

def svc_16_1_wellFormed : Prop := Scenario.WellFormed svc_16_1

def svc_16_2 : Scenario :=
  { verify := "svc-16.2"
    action := "positions.escalate_for"
    given := [{ kind := "precondition", name := "decision_class_unheld", args := [] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("code", "no_authority_in_chain"), ("status", "409")] }, { kind := "clause", name := "row_count", args := [("count", "0"), ("entity", "delegation_or_approval")] }] }

def svc_16_2_wellFormed : Prop := Scenario.WellFormed svc_16_2

def svc_16_3 : Scenario :=
  { verify := "svc-16.3"
    action := "authority.resolve"
    given := [{ kind := "precondition", name := "delegation_expires", args := [("today", "true")] }]
    thenClauses := [{ kind := "clause", name := "outcome", args := [("name", "unresolved")] }, { kind := "clause", name := "row_unchanged", args := [("entity", "delegation")] }] }

def svc_16_3_wellFormed : Prop := Scenario.WellFormed svc_16_3

def svc_16_4 : Scenario :=
  { verify := "svc-16.4"
    action := "positions.escalate_for"
    given := [{ kind := "precondition", name := "two_ancestors_hold_class", args := [] }]
    thenClauses := [{ kind := "clause", name := "outcome", args := [("name", "lowest_holder")] }, { kind := "clause", name := "row_count", args := [("count", "0"), ("entity", "authority")] }] }

def svc_16_4_wellFormed : Prop := Scenario.WellFormed svc_16_4

def svc_20_1 : Scenario :=
  { verify := "svc-20.1"
    action := "metrics.flow"
    given := [{ kind := "precondition", name := "metering_fixture", args := [("entities", "[\"cards\",\"runs\",\"approvals\"]")] }]
    thenClauses := [{ kind := "clause", name := "computed_equals", args := [("over", "rows"), ("subject", "flow")] }, { kind := "clause", name := "row_count", args := [("count", "0"), ("entity", "aggregate")] }] }

def svc_20_1_wellFormed : Prop := Scenario.WellFormed svc_20_1

def svc_20_2 : Scenario :=
  { verify := "svc-20.2"
    action := "metrics.threshold_update"
    given := [{ kind := "precondition", name := "threshold_no_measurement", args := [("scale", "C0-C5")] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "any")] }, { kind := "clause", name := "row_unchanged", args := [("entity", "threshold")] }] }

def svc_20_2_wellFormed : Prop := Scenario.WellFormed svc_20_2

def svc_20_3 : Scenario :=
  { verify := "svc-20.3"
    action := "metrics.reconcile"
    given := [{ kind := "precondition", name := "billing_mismatch", args := [] }]
    thenClauses := [{ kind := "clause", name := "outcome", args := [("name", "non_exact")] }, { kind := "clause", name := "incident_opened", args := [] }] }

def svc_20_3_wellFormed : Prop := Scenario.WellFormed svc_20_3

def svc_20_4 : Scenario :=
  { verify := "svc-20.4"
    action := "metrics.usage"
    given := [{ kind := "precondition", name := "metering_two_tenants", args := [] }]
    thenClauses := [{ kind := "clause", name := "computed_equals", args := [("scope", "tenant"), ("subject", "usage")] }] }

def svc_20_4_wellFormed : Prop := Scenario.WellFormed svc_20_4

def svc_25_1 : Scenario :=
  { verify := "svc-25.1"
    action := "tools.call"
    given := [{ kind := "precondition", name := "toolkit_published", args := [("pinned", "true"), ("schema", "closed")] }]
    thenClauses := [{ kind := "clause", name := "effect_count", args := [("count", "1"), ("effect", "backend")] }, { kind := "clause", name := "row_and_event", args := [("count", "1"), ("entity", "tool_call")] }] }

def svc_25_1_wellFormed : Prop := Scenario.WellFormed svc_25_1

def svc_25_2 : Scenario :=
  { verify := "svc-25.2"
    action := "tools.call"
    given := [{ kind := "precondition", name := "schema_invalid", args := [] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "422")] }, { kind := "clause", name := "no_effect", args := [("effects", "[\"backend_call\",\"tool_call_row\"]")] }] }

def svc_25_2_wellFormed : Prop := Scenario.WellFormed svc_25_2

def svc_25_3 : Scenario :=
  { verify := "svc-25.3"
    action := "tools.call"
    given := [{ kind := "precondition", name := "destructive_tool", args := [] }, { kind := "precondition", name := "no_matching_approval", args := [] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "any")] }, { kind := "clause", name := "effect_count", args := [("count", "0"), ("effect", "backend")] }] }

def svc_25_3_wellFormed : Prop := Scenario.WellFormed svc_25_3

def svc_25_4 : Scenario :=
  { verify := "svc-25.4"
    action := "tools.call"
    given := [{ kind := "precondition", name := "credential_alias_missing", args := [] }]
    thenClauses := [{ kind := "clause", name := "failed_closed", args := [("before", "backend")] }, { kind := "clause", name := "error_names", args := [("subject", "credential_alias")] }] }

def svc_25_4_wellFormed : Prop := Scenario.WellFormed svc_25_4

def svc_29_1 : Scenario :=
  { verify := "svc-29.1"
    action := "dev.verify"
    given := [{ kind := "precondition", name := "claimed_unit_pushed_lane", args := [] }]
    thenClauses := [{ kind := "clause", name := "field_equals", args := [("entity", "merge"), ("field", "head"), ("value", "exact")] }, { kind := "clause", name := "evidence_names", args := [("subject", "verdict")] }] }

def svc_29_1_wellFormed : Prop := Scenario.WellFormed svc_29_1

def svc_29_2 : Scenario :=
  { verify := "svc-29.2"
    action := "dev.merge"
    given := [{ kind := "precondition", name := "lane_no_passing_verdict", args := [] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "409")] }, { kind := "clause", name := "row_count", args := [("count", "0"), ("entity", "merge")] }] }

def svc_29_2_wellFormed : Prop := Scenario.WellFormed svc_29_2

def svc_29_3 : Scenario :=
  { verify := "svc-29.3"
    action := "dev.rollback"
    given := [{ kind := "precondition", name := "release_fails_probe", args := [] }]
    thenClauses := [{ kind := "clause", name := "restored_revision", args := [] }, { kind := "clause", name := "recorded_not_erased", args := [("entity", "revision")] }] }

def svc_29_3_wellFormed : Prop := Scenario.WellFormed svc_29_3

def svc_29_4 : Scenario :=
  { verify := "svc-29.4"
    action := "dev.open"
    given := [{ kind := "precondition", name := "no_claim_no_lane", args := [] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "any")] }, { kind := "clause", name := "row_count", args := [("count", "0"), ("entity", "lane_or_claim")] }] }

def svc_29_4_wellFormed : Prop := Scenario.WellFormed svc_29_4

def svc_31_1 : Scenario :=
  { verify := "svc-31.1"
    action := "campaign.create"
    given := [{ kind := "precondition", name := "authorised_seat", args := [("brief", "reviewed"), ("role", "admin"), ("tenancy", "tenant")] }]
    thenClauses := [{ kind := "clause", name := "row_count", args := [("count", "1"), ("entity", "campaign")] }, { kind := "clause", name := "row_count", args := [("count", "1"), ("entity", "lead_card"), ("fields", "custom"), ("shape", "typed")] }] }

def svc_31_1_wellFormed : Prop := Scenario.WellFormed svc_31_1

def svc_31_2 : Scenario :=
  { verify := "svc-31.2"
    action := "lead.intake"
    given := [{ kind := "precondition", name := "lead_missing_consent_or_owner", args := [] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "422")] }, { kind := "clause", name := "row_count", args := [("count", "0"), ("entity", "campaign_or_lead")] }] }

def svc_31_2_wellFormed : Prop := Scenario.WellFormed svc_31_2

def svc_31_3 : Scenario :=
  { verify := "svc-31.3"
    action := "campaign.create"
    given := [{ kind := "precondition", name := "no_campaign_contract", args := [] }]
    thenClauses := [{ kind := "clause", name := "failed_closed", args := [("before", "model")] }, { kind := "clause", name := "error_names", args := [("subject", "campaign_contract")] }] }

def svc_31_3_wellFormed : Prop := Scenario.WellFormed svc_31_3

def svc_31_4 : Scenario :=
  { verify := "svc-31.4"
    action := "messages.send"
    given := [{ kind := "precondition", name := "lead_unconsented_contact", args := [] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "any")] }, { kind := "clause", name := "effect_count", args := [("count", "0"), ("effect", "message")] }] }

def svc_31_4_wellFormed : Prop := Scenario.WellFormed svc_31_4

def svc_33_1 : Scenario :=
  { verify := "svc-33.1"
    action := "sales.advance"
    given := [{ kind := "precondition", name := "qualified_lead_card", args := [] }, { kind := "precondition", name := "published_sales_procedure", args := [] }]
    thenClauses := [{ kind := "clause", name := "field_equals", args := [("entity", "lead_card"), ("field", "state"), ("value", "procedure_step_state")] }, { kind := "clause", name := "transition_recorded", args := [("evidence", "present"), ("step", "procedure_step")] }] }

def svc_33_1_wellFormed : Prop := Scenario.WellFormed svc_33_1

def svc_33_2 : Scenario :=
  { verify := "svc-33.2"
    action := "sales.advance"
    given := [{ kind := "precondition", name := "lead_fails_qualification", args := [] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "any")] }, { kind := "clause", name := "row_unchanged", args := [("entity", "lead card")] }] }

def svc_33_2_wellFormed : Prop := Scenario.WellFormed svc_33_2

def svc_33_3 : Scenario :=
  { verify := "svc-33.3"
    action := "sales.approve"
    given := [{ kind := "precondition", name := "sales_card_bound_job", args := [] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "any")] }, { kind := "clause", name := "row_count", args := [("count", "0"), ("entity", "approval_decision")] }] }

def svc_33_3_wellFormed : Prop := Scenario.WellFormed svc_33_3

def svc_33_4 : Scenario :=
  { verify := "svc-33.4"
    action := "sales.advance"
    given := [{ kind := "precondition", name := "no_sales_procedure", args := [] }]
    thenClauses := [{ kind := "clause", name := "failed_closed", args := [("before", "transition")] }, { kind := "clause", name := "error_names", args := [("subject", "sales_procedure")] }] }

def svc_33_4_wellFormed : Prop := Scenario.WellFormed svc_33_4

def svc_40_1 : Scenario :=
  { verify := "svc-40.1"
    action := "site.publish_page"
    given := [{ kind := "precondition", name := "page_spec_reviewed", args := [] }]
    thenClauses := [{ kind := "clause", name := "published", args := [("version", "own")] }, { kind := "clause", name := "served_revision", args := [("via", "site.publish_page")] }] }

def svc_40_1_wellFormed : Prop := Scenario.WellFormed svc_40_1

def svc_40_2 : Scenario :=
  { verify := "svc-40.2"
    action := "site.publish_page"
    given := [{ kind := "precondition", name := "page_spec_unreviewed", args := [] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "409")] }, { kind := "clause", name := "row_count", args := [("count", "0"), ("entity", "publish")] }] }

def svc_40_2_wellFormed : Prop := Scenario.WellFormed svc_40_2

def svc_40_3 : Scenario :=
  { verify := "svc-40.3"
    action := "site.publish_page"
    given := [{ kind := "precondition", name := "harness_unreachable", args := [] }]
    thenClauses := [{ kind := "clause", name := "outcome", args := [("name", "failed"), ("via", "site.publish_page")] }, { kind := "clause", name := "served_revision", args := [("partial", "false")] }] }

def svc_40_3_wellFormed : Prop := Scenario.WellFormed svc_40_3

def svc_40_4 : Scenario :=
  { verify := "svc-40.4"
    action := "site.publish_page"
    given := [{ kind := "precondition", name := "page_served", args := [("version", "true")] }]
    thenClauses := [{ kind := "clause", name := "published", args := [("version", "new")] }, { kind := "clause", name := "prior_retrievable", args := [] }] }

def svc_40_4_wellFormed : Prop := Scenario.WellFormed svc_40_4

def svc_41_1 : Scenario :=
  { verify := "svc-41.1"
    action := "knowledge.query"
    given := [{ kind := "precondition", name := "capability_bound_pack", args := [] }]
    thenClauses := [{ kind := "clause", name := "response_contains", args := [("items", "[\"pack\",\"layer\"]")] }, { kind := "clause", name := "computed_equals", args := [("over", "upstream"), ("subject", "hit")] }] }

def svc_41_1_wellFormed : Prop := Scenario.WellFormed svc_41_1

def svc_41_2 : Scenario :=
  { verify := "svc-41.2"
    action := "knowledge.query"
    given := [{ kind := "precondition", name := "capability_unbound", args := [] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "any")] }, { kind := "clause", name := "effect_count", args := [("count", "0"), ("effect", "knowledge_query")] }] }

def svc_41_2_wellFormed : Prop := Scenario.WellFormed svc_41_2

def svc_41_3 : Scenario :=
  { verify := "svc-41.3"
    action := "knowledge.query"
    given := [{ kind := "precondition", name := "strata_unavailable", args := [] }]
    thenClauses := [{ kind := "clause", name := "failed_closed", args := [("before", "hit")] }, { kind := "clause", name := "error_names", args := [("subject", "endpoint_or_credential")] }] }

def svc_41_3_wellFormed : Prop := Scenario.WellFormed svc_41_3

def svc_41_4 : Scenario :=
  { verify := "svc-41.4"
    action := "knowledge.query"
    given := [{ kind := "precondition", name := "pack_other_tenant", args := [] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "any")] }, { kind := "clause", name := "no_bytes", args := [("source", "pack")] }] }

def svc_41_4_wellFormed : Prop := Scenario.WellFormed svc_41_4

def svc_43_1 : Scenario :=
  { verify := "svc-43.1"
    action := "projects.execute"
    given := [{ kind := "precondition", name := "authorised_seat", args := [("role", "admin"), ("scope", "projects:write"), ("tenancy", "tenant")] }]
    thenClauses := [{ kind := "clause", name := "task_created", args := [("path", "card_run")] }, { kind := "clause", name := "task_updates", args := [] }] }

def svc_43_1_wellFormed : Prop := Scenario.WellFormed svc_43_1

def svc_43_2 : Scenario :=
  { verify := "svc-43.2"
    action := "approvals.decide"
    given := [{ kind := "precondition", name := "task_next_needs_approval", args := [] }]
    thenClauses := [{ kind := "clause", name := "gate_input_request", args := [("surface", "mcp.tasks")] }, { kind := "clause", name := "approval_recorded", args := [("count", "1"), ("entity", "approval_decision")] }] }

def svc_43_2_wellFormed : Prop := Scenario.WellFormed svc_43_2

def svc_43_3 : Scenario :=
  { verify := "svc-43.3"
    action := "projects.execute"
    given := [{ kind := "precondition", name := "mcp_caller_no_scope", args := [] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "any")] }, { kind := "clause", name := "row_count", args := [("count", "0"), ("entity", "run")] }] }

def svc_43_3_wellFormed : Prop := Scenario.WellFormed svc_43_3

def svc_43_4 : Scenario :=
  { verify := "svc-43.4"
    action := "projects.execute"
    given := [{ kind := "precondition", name := "no_valid_session", args := [] }]
    thenClauses := [{ kind := "clause", name := "failed_closed", args := [("before", "task")] }, { kind := "clause", name := "error_names", args := [("subject", "identity")] }] }

def svc_43_4_wellFormed : Prop := Scenario.WellFormed svc_43_4
end Conveyor.Scenarios
