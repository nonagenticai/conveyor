import Conveyor.Contract

/-!
# Approval domain theory (AS-08, `approvals.decide`)

The normative semantics of one approval decision, authored from AS-08 and SPEC (never from the
handler source). A development project's implementing principal cannot decide the gate that
judges its own work, and the requester cannot decide the gate that judges their own work. The
implementer refusal is checked first; either refusal is waived only when a human decides and
the decider is the tenant's sole holder for this gate (D77). A refused decision writes no
approval row: the implementer refusal is `403 implementer_cannot_decide`, the requester refusal
is `409 conflict`.

The runtime decision leaf extracted from `crates/proof-core/src/approval.rs` is proved to
refine `Approval.decide` in `proof/Proof.lean`; generated `svc-08.2` obligations import this
module only.
-/

namespace Conveyor.Domain.Approval

/-- The four facts the store resolves for one approval decision. -/
structure Facts where
  implementerIsApprover : Bool
  requesterIsApprover : Bool
  humanDecision : Bool
  soleHolderIsApprover : Bool
  deriving DecidableEq, Repr

/-- Why a decision is refused. -/
inductive Refusal where
  | implementerCannotDecide
  | requesterCannotDecide
  deriving DecidableEq, Repr

/-- A decision: allowed, or refused for one reason. -/
inductive Decision where
  | allowed
  | refused (reason : Refusal)
  deriving DecidableEq, Repr

/-- The D77 sole-holder waiver: a human decision by the tenant's sole holder for this gate. -/
def waiver (f : Facts) : Bool :=
  f.humanDecision && f.soleHolderIsApprover

/-- The normative decision. Absent the waiver, the implementer check precedes the requester
    check, and an allowed decision is the only case with no refusal reason. -/
def decide (f : Facts) : Decision :=
  if f.implementerIsApprover && Bool.not (waiver f) then
    Decision.refused Refusal.implementerCannotDecide
  else if f.requesterIsApprover && Bool.not (waiver f) then
    Decision.refused Refusal.requesterCannotDecide
  else Decision.allowed

/-- Every refusal's HTTP status: 403 for the implementer, 409 for the requester. -/
def refusalStatus : Refusal → Nat
  | Refusal.implementerCannotDecide => 403
  | Refusal.requesterCannotDecide => 409

/-- Every refusal's wire code. -/
def refusalCode : Refusal → String
  | Refusal.implementerCannotDecide => "implementer_cannot_decide"
  | Refusal.requesterCannotDecide => "conflict"

/-- The approval state a decision reads and leaves on refusal. -/
structure State where
  approvalRows : Nat
  deriving DecidableEq, Repr

/-- The outcome of one decision: the resulting state, the number of approval rows the decision
    wrote, HTTP status and wire code. -/
structure Outcome where
  state : State
  rowsWritten : Nat
  status : Nat
  code : String
  deriving DecidableEq, Repr

/-- Apply a decision function: a refusal leaves the state untouched and writes no row; an
    allowed decision records one row and bumps the count. -/
def decideWith (dec : Facts → Decision) (s : State) (f : Facts) : Outcome :=
  match dec f with
  | Decision.allowed =>
      { state := { approvalRows := s.approvalRows + 1 },
        rowsWritten := 1,
        status := 200,
        code := "" }
  | Decision.refused reason =>
      { state := s, rowsWritten := 0, status := refusalStatus reason, code := refusalCode reason }

/-- The Approval lowering of a compiled acceptance contract: the `gate_plan_by_job`
    precondition, the `refused` clause (status and wire code) and the `row_count` clause's
    count/entity (`approval_decision`). -/
structure Acceptance where
  requiresGatePlan : Bool
  refusedStatus : Nat
  refusedCode : String
  rowCount : Nat
  entity : String
  deriving DecidableEq, Repr

/-- The semantic obligation of a compiled scenario: under the gate-plan precondition, when the
    decision refuses a requester deciding their own gate, the outcome is the contract's refused
    status and wire code, no approval-decision row is written, and the state is unchanged. -/
def Acceptance.HoldsWith (dec : Facts → Decision) (a : Acceptance) : Prop :=
  a.requiresGatePlan = true →
  ∀ (s : State) (f : Facts),
    dec f = Decision.refused Refusal.requesterCannotDecide →
    let out := decideWith dec s f;
    out.status = a.refusedStatus ∧
    out.code = a.refusedCode ∧
    out.rowsWritten = a.rowCount ∧
    out.state = s ∧
    a.entity = "approval_decision"

/-- The scenario obligation over the normative theory. -/
def Acceptance.Holds (a : Acceptance) : Prop := Acceptance.HoldsWith decide a

/-- The normative theory discharges the requester-refusal obligation for any decision function
    that refuses the requester path with `Refusal.requesterCannotDecide`. -/
theorem holdsWith_requester_refuse (dec : Facts → Decision)
    (a : Acceptance) (_hreq : a.requiresGatePlan = true)
    (hstatus : a.refusedStatus = 409) (hcode : a.refusedCode = "conflict")
    (hrow : a.rowCount = 0) (hentity : a.entity = "approval_decision")
    (s : State) (f : Facts)
    (hdec : dec f = Decision.refused Refusal.requesterCannotDecide) :
    let out := decideWith dec s f;
    out.status = a.refusedStatus ∧
    out.code = a.refusedCode ∧
    out.rowsWritten = a.rowCount ∧
    out.state = s ∧
    a.entity = "approval_decision" := by
  simp [decideWith, hdec, refusalStatus, refusalCode, hstatus, hcode, hrow, hentity]

end Conveyor.Domain.Approval
