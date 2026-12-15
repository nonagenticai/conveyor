/-!
# Conveyor acceptance-contract kernel

Generic, pure-core Lean definitions for a compiled BDD acceptance contract (#2649).

A contract is data: the `@verify` id, the action the scenario invokes, and the clauses the
Given and Then steps compiled to. A domain theory (S1) gives those clauses their normative
semantics; this module only defines the shape and the structural well-formedness proposition
the generated `Scenarios.lean` states.

Layering: this module imports nothing. Domain modules may import this module; bridge modules
may import extracted code and domain modules; generated scenario modules import only this
module (and, in S1, a domain module). No domain module may import extracted code — a theory
that imported the implementation would prove code equals itself.
-/

namespace Conveyor.Contract

/-- One clause emitted from a binding for a Given or Then step. `kind` is the emission's
    `kind` (for example `precondition` or `clause`), `name` the clause name and `args` its
    sorted key/value pairs rendered as Lean strings. -/
structure Clause where
  kind : String
  name : String := ""
  args : List (String × String) := []
  deriving DecidableEq, Repr

/-- One compiled acceptance contract. `thenClauses` avoids the keyword `then`. -/
structure Scenario where
  verify : String
  action : String
  given : List Clause
  thenClauses : List Clause
  deriving DecidableEq, Repr

/-- A clause must carry a non-empty kind. -/
def Clause.WellFormed (c : Clause) : Prop := c.kind ≠ ""

/-- The structural proposition a generated contract states: it names a scenario, invokes an
    action, and has well-formed Given and Then clauses on both sides. Semantic obligations
    over a domain theory are added in S1, where the theory supplies `Spec.action`. -/
def Scenario.WellFormed (s : Scenario) : Prop :=
  s.verify ≠ "" ∧
  s.action ≠ "" ∧
  s.given ≠ [] ∧
  s.thenClauses ≠ [] ∧
  (∀ c ∈ s.given, Clause.WellFormed c) ∧
  (∀ c ∈ s.thenClauses, Clause.WellFormed c)

end Conveyor.Contract
