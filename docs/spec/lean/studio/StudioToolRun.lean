/-!
# Content studio tool run — model properties

The operator's run in the Content studio (`/studio/:tool`), modelled from
`docs/architecture/studio/studio-tool-run.bpmn` and the six sequence views in
`docs/architecture/studio/studio-content-tools.uml.json`.

This file proves **properties of the model**, for every state. It does *not*
prove that the Rust implementation (`apps/web/src/screens/studio/*.rs`,
`crates/api/src/jobs_artefacts.rs`) refines the model — that refinement is
assumed, not proven (see `README.md` here and `docs/spec/lean/README.md`).

Core Lean only: no Mathlib import and no `native_decide`. Every theorem is
closed by the kernel (`decide` / `simp` / reduction).

- A pane's action is either granted (form shown) or planned (absent shown) —
  never both (`gate_exclusive`) — and an ungranted pane cannot invoke it
  (`invoke_only_when_granted`).
- An invocation result is exactly one of document / job / refusal
  (`result_deterministic`).
- A refusal carries no artefact (`refusal_carries_no_artefact`).
- The job-follow loop performs at most the 30-poll bound (`poll_terminates`).
- An artefact is readable only for a succeeded job of the caller's tenant
  (`artefact_requires_succeeded_and_same_tenant`).
- An inline artefact over the 262144-byte cap is refused, never truncated
  (`over_cap_refused`).
-/

/-! ## Gating: granted or planned, never both -/

inductive Gate where
  | granted
  | planned
  deriving DecidableEq, BEq, Repr

def showsForm (g : Gate) : Bool := g == .granted

def showsPlanned (g : Gate) : Bool := !showsForm g

/-- A pane shows its working form or its planned state — never both, and never
neither. `Gate` has exactly two constructors, so this follows from the model. -/
theorem gate_exclusive (g : Gate) :
    (showsForm g && showsPlanned g) = false ∧
      (showsForm g || showsPlanned g) = true := by
  cases g <;> decide

inductive Result where
  | document (n : Nat)
  | job (jobId : Nat)
  | refused (reason : String)
  deriving DecidableEq, BEq, Repr

/-- The pane's action is invoked only when granted; a `planned` pane has no
result at all. -/
def invoke : Gate → Result → Option Result
  | .granted, r => some r
  | .planned, _ => none

theorem invoke_only_when_granted (g : Gate) (r out : Result)
    (h : invoke g r = some out) : showsForm g = true := by
  cases g
  · decide
  · have h' : (none : Option Result) = some out := by simpa [invoke] using h
    cases h' 

/-! ## Result exclusivity: document, job or refusal — exactly one -/

inductive Kind where
  | document
  | job
  | refusal
  deriving DecidableEq, BEq, Repr

def kind : Result → Kind
  | .document _ => .document
  | .job _ => .job
  | .refused _ => .refusal

/-- Match-based predicates: a derived `==` would have to decide the payload,
which leaves the kernel a free variable to reduce. -/
def isDocument : Result → Bool
  | .document _ => true
  | _ => false

def isJob : Result → Bool
  | .job _ => true
  | _ => false

def isRefusal : Result → Bool
  | .refused _ => true
  | _ => false

/-- Exactly one of the three result kinds holds. -/
def classifiedOnce (r : Result) : Bool :=
  (isDocument r && !isJob r && !isRefusal r) ||
    (!isDocument r && isJob r && !isRefusal r) ||
    (!isDocument r && !isJob r && isRefusal r)

theorem result_deterministic (r : Result) : classifiedOnce r = true := by
  cases r <;> rfl

/-! ## No fake success: a refusal carries no artefact -/

def artefactName : Result → Option String
  | .document _ => some "document"
  | .job _ => some "job"
  | .refused _ => none

def artefactBytes : Result → Nat
  | .document n => n
  | .job n => n
  | .refused _ => 0

theorem refusal_carries_no_artefact (reason : String) :
    artefactName (.refused reason) = none ∧ artefactBytes (.refused reason) = 0 :=
  ⟨rfl, rfl⟩

/-! ## Bounded polling: the follow loop stops within 30 polls -/

inductive JobStatus where
  | running
  | succeeded
  | failed
  | dead
  deriving DecidableEq, BEq, Repr

def terminal : JobStatus → Bool
  | .running => false
  | _ => true

/-- Polls taken before the loop stops: zero once the status is terminal,
otherwise one per remaining poll up to the bound. -/
def pollsUsed : Nat → JobStatus → Nat
  | 0, _ => 0
  | n + 1, s => if terminal s = true then 0 else 1 + pollsUsed n s

/-- From any status the follow loop performs at most `30` polls: a terminal job
stops immediately, a job that never terminates exhausts the bound exactly. -/
theorem poll_terminates (s : JobStatus) : pollsUsed 30 s ≤ 30 := by
  cases s <;> decide

/-! ## Artefact access: succeeded and same tenant -/

structure Access where
  jobStatus : JobStatus
  jobTenant : Nat
  callerTenant : Nat
  deriving DecidableEq, BEq, Repr

/-- The artefact route answers bytes only for a succeeded job in the caller's
tenant; a running, failed, dead or foreign-tenant job is not readable. -/
def readable (a : Access) : Bool :=
  decide (a.jobStatus = .succeeded ∧ a.jobTenant = a.callerTenant)

theorem artefact_requires_succeeded_and_same_tenant (a : Access)
    (h : readable a = true) :
    a.jobStatus = .succeeded ∧ a.jobTenant = a.callerTenant := by
  unfold readable at h
  exact of_decide_eq_true h

/-! ## Deck size cap: over 262144 bytes is refused, never truncated -/

def inlineCap : Nat := 262144

inductive Inline where
  | rendered (bytes : Nat)
  | refusedTooLarge
  deriving DecidableEq, BEq, Repr

/-- Render an artefact inline only when it fits the cap; over the cap the
result is a refusal carrying no bytes, never a truncated body. -/
def inlineRender (bytes : Nat) : Inline :=
  if bytes ≤ inlineCap then .rendered bytes else .refusedTooLarge

def inlineBytes : Inline → Option Nat
  | .rendered b => some b
  | .refusedTooLarge => none

theorem over_cap_refused (bytes : Nat) (h : inlineCap < bytes) :
    inlineRender bytes = .refusedTooLarge := by
  have hle : ¬ bytes ≤ inlineCap := Nat.not_le.mpr h
  simp [inlineRender, hle]

theorem over_cap_emits_no_bytes (bytes : Nat) (h : inlineCap < bytes) :
    inlineBytes (inlineRender bytes) = none := by
  simp [inlineBytes, over_cap_refused bytes h]
