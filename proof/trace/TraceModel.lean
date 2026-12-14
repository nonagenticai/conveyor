/-!
# conveyor trace model — language-neutral conformance of one observed run

Pure core Lean: no Mathlib import and no compiler-native reduction.
The model is small on purpose and is embedded verbatim into every `trace` certificate
rendered by `crates/actions/src/proof/render.rs`.

A trace is a list of sequenced events (`seq` 1..n, a `kind`, and string fields). A scenario
describes its requirements as a list of predicates; `conforms` says every predicate holds of
the observed events and the events are well sequenced. `by decide` closes the per-run theorem,
so the kernel — not the producer — judges the trace.

This proves that **the observed run conforms** to the stated requirements. It is not a proof
about the program: the event emitter's faithfulness is assumed, under the same honesty
boundary every certificate states (`docs/spec/lean/README.md`).
-/

structure Event where
  seq : Nat
  kind : String
  fields : List (String × String)
  deriving DecidableEq, BEq, Repr

inductive Requirement where
  /-- The event at `seq` is a refusal carrying `status` and `code`. -/
  | refusedWith (seq : Nat) (status : Nat) (code : String)
  /-- The event at `seq` observes `subject` unchanged at `state` (before = after = state). -/
  | stateUnchanged (seq : Nat) (subject : String) (state : String)
  /-- The event at `seq` has the given kind. -/
  | eventRecorded (seq : Nat) (kind : String)
  /-- Exactly one event of `kind` was recorded in the run. -/
  | oneEventRecorded (kind : String)
  /-- No event of `kind` was recorded in the run. -/
  | zeroEventsRecorded (kind : String)
  deriving DecidableEq, BEq, Repr

/-- Look up a field by name; the first match wins (fields are a name/value list). -/
def lookupField (name : String) : List (String × String) → Option String
  | [] => none
  | (key, value) :: rest => if key == name then some value else lookupField name rest

/-- The fields of one event as a name/value lookup. -/
def Event.field (event : Event) (name : String) : Option String :=
  lookupField name event.fields

/-- Find the event carrying sequence number `seq`. -/
def findEvent (seq : Nat) : List Event → Option Event
  | [] => none
  | event :: rest => if event.seq == seq then some event else findEvent seq rest

/-- How many events of `kind` were recorded. -/
def countKind (kind : String) : List Event → Nat
  | [] => 0
  | event :: rest => (if event.kind == kind then 1 else 0) + countKind kind rest

/-- True when the events are sequenced exactly 1..n in list order. -/
def wellSequenced (events : List Event) : Bool :=
  (events.map Event.seq) == ((List.range events.length).map (fun index => index + 1))

/-- Every string argument a requirement compares is non-empty: an empty code, subject, state
    or kind would make a predicate trivially true of every trace. -/
def wellFormed (requirement : Requirement) : Bool :=
  match requirement with
  | Requirement.refusedWith _ _ code => !code.isEmpty
  | Requirement.stateUnchanged _ subject state => !subject.isEmpty && !state.isEmpty
  | Requirement.eventRecorded _ kind => !kind.isEmpty
  | Requirement.oneEventRecorded kind => !kind.isEmpty
  | Requirement.zeroEventsRecorded kind => !kind.isEmpty

/-- One requirement holds of the observed events. -/
def holds (requirement : Requirement) (events : List Event) : Bool :=
  match requirement with
  | Requirement.refusedWith seq status code =>
      match findEvent seq events with
      | some event =>
          event.kind == "refusal" &&
            event.field "status" == some (toString status) &&
            event.field "code" == some code
      | none => false
  | Requirement.stateUnchanged seq subject state =>
      match findEvent seq events with
      | some event =>
          event.kind == "state" &&
            event.field "subject" == some subject &&
            event.field "before" == some state &&
            event.field "after" == some state
      | none => false
  | Requirement.eventRecorded seq kind =>
      match findEvent seq events with
      | some event => event.kind == kind
      | none => false
  | Requirement.oneEventRecorded kind => countKind kind events == 1
  | Requirement.zeroEventsRecorded kind => countKind kind events == 0

/-- Every requirement is well formed and holds, both lists are non-empty (so the predicate is
    never vacuous), and the events are sequenced 1..n in order. -/
def conforms (requirements : List Requirement) (events : List Event) : Bool :=
  wellSequenced events && events != [] && requirements != [] &&
    requirements.all (fun requirement => wellFormed requirement && holds requirement events)
