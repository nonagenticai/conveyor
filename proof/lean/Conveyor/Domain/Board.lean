import Conveyor.Contract

/-!
# Board domain theory (AS-10, `cards.move`)

The normative semantics of a card move, authored from AS-10 and SPEC (never from the handler
source). A card move is legal only when the card is not archived, the matrix rules belong to the
card's type, the lane being left has a matrix row, and that row lists the destination. Every
refusal is the one wire refusal `409 card-move-not-allowed`; a refusal leaves the card state
unchanged.

The runtime decision leaf extracted from `crates/proof-core/src/board.rs` is proved to refine
`Board.decide` in `proof/Proof.lean`; generated `svc-10.2` obligations import this module only.
-/

namespace Conveyor.Domain.Board

/-- The five card lanes (AS-10, CONTRACT §4). -/
inductive ListKind where
  | intake
  | active
  | waiting
  | done
  | archive
  deriving DecidableEq, Repr

/-- Why a move is refused. -/
inductive Refusal where
  | archived
  | unknownCardType
  | noEntry
  | notAllowed
  deriving DecidableEq, Repr

/-- A move decision: allowed, or refused for one reason. -/
inductive Decision where
  | allowed
  | refused (reason : Refusal)
  deriving DecidableEq, Repr

/-- The four facts the matrix resolution produces for one move request. -/
structure Facts where
  archived : Bool
  cardTypeMatches : Bool
  rowPresent : Bool
  destinationListed : Bool
  deriving DecidableEq, Repr

/-- The normative decision. Absent evidence denies; the first failing question is the reason. -/
def decide (f : Facts) : Decision :=
  if f.archived then
    Decision.refused Refusal.archived
  else if f.cardTypeMatches then
    if f.rowPresent then
      if f.destinationListed then Decision.allowed
      else Decision.refused Refusal.notAllowed
    else Decision.refused Refusal.noEntry
  else Decision.refused Refusal.unknownCardType

/-- Every refusal's HTTP status: one table, 409 for every refusal. -/
def refusalStatus : Refusal → Nat
  | Refusal.archived => 409
  | Refusal.unknownCardType => 409
  | Refusal.noEntry => 409
  | Refusal.notAllowed => 409

/-- Every refusal's wire code. -/
def refusalCode : Refusal → String
  | _ => "card-move-not-allowed"

/-- The card state a move reads and leaves. -/
structure Card where
  lane : ListKind
  version : Nat
  archived : Bool
  deriving DecidableEq, Repr

/-- Board state used by the scenario theory. -/
structure State where
  card : Card
  deriving DecidableEq, Repr

/-- The outcome of one move: the resulting state, HTTP status and wire code. -/
structure Outcome where
  state : State
  status : Nat
  code : String
  deriving DecidableEq, Repr

/-- Apply a decision function: a refusal leaves the state untouched; a legal move enters the
    target lane and bumps the version. -/
def moveWith (dec : Facts → Decision) (s : State) (target : ListKind) (f : Facts) : Outcome :=
  match dec f with
  | Decision.allowed =>
      { state := { card := { s.card with lane := target, version := s.card.version + 1 } },
        status := 200,
        code := "" }
  | Decision.refused reason =>
      { state := s, status := refusalStatus reason, code := refusalCode reason }

/-- The Board lowering of a compiled acceptance contract. -/
structure Acceptance where
  requiresUnmovable : Bool
  refusedStatus : Nat
  rowUnchanged : Bool
  deriving DecidableEq, Repr

/-- The semantic obligation of a compiled scenario: when the precondition holds (the decision
    refuses the move), the outcome is the contract's refusal status with the one refusal code and
    the card state is unchanged. -/
def Acceptance.HoldsWith (dec : Facts → Decision) (a : Acceptance) : Prop :=
  a.requiresUnmovable = true →
  ∀ (s : State) (target : ListKind) (f : Facts),
    dec f ≠ Decision.allowed →
    let out := moveWith dec s target f;
    out.status = a.refusedStatus ∧
    out.code = "card-move-not-allowed" ∧
    (a.rowUnchanged = true → out.state = s)

/-- The scenario obligation over the normative theory. -/
def Acceptance.Holds (a : Acceptance) : Prop := Acceptance.HoldsWith decide a

/-- The normative theory discharges the refusal obligation for any refusal decision. -/
theorem holdsWith_refuse (dec : Facts → Decision)
    (h : ∀ f, dec f ≠ Decision.allowed →
      ∃ reason, dec f = Decision.refused reason)
    (a : Acceptance) (_hreq : a.requiresUnmovable = true) (hstatus : a.refusedStatus = 409)
    (s : State) (target : ListKind) (f : Facts) (hnot : dec f ≠ Decision.allowed) :
    let out := moveWith dec s target f;
    out.status = a.refusedStatus ∧
    out.code = "card-move-not-allowed" ∧
    (a.rowUnchanged = true → out.state = s) := by
  rcases h f hnot with ⟨reason, hdec⟩
  cases reason <;> simp [moveWith, hdec, refusalStatus, refusalCode, hstatus]

end Conveyor.Domain.Board
