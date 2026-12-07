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
- A result has exactly one of five outcome shapes — document, job, bytes,
  typed output or refusal — and a refusal carries no payload
  (`outcome_partition`, `refusal_carries_no_payload`).
- Invalid client-side input never invokes the action and the pane shows a
  notice (`invalid_input_never_invokes`).
- An `Ok` answer without its artefact pointer, or with empty bytes, is a
  notice, never a player (`missing_pointer_is_not_a_player`,
  `empty_bytes_is_not_a_preview`).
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

/-! ## Five outcome shapes: document, job, bytes, typed output or refusal -/

/-- The five ways a pane's action can end: speech/transcribe store a document,
record/video return a job id, decks return base64 bytes, design returns a typed
output, and any pane may refuse. -/
inductive Outcome where
  | stored (documentId : Nat)
  | job (jobId : Nat)
  | bytes (base64 : String)
  | typed (title summary changes : String)
  | refused (reason : String)
  deriving DecidableEq, BEq, Repr

/-- Match-based predicates: a derived `==` would have to decide the payload,
which leaves the kernel a free variable to reduce. -/
def isStored : Outcome → Bool
  | .stored _ => true
  | _ => false

def isJobOutcome : Outcome → Bool
  | .job _ => true
  | _ => false

def isBytes : Outcome → Bool
  | .bytes _ => true
  | _ => false

def isTyped : Outcome → Bool
  | .typed _ _ _ => true
  | _ => false

def isRefusedOutcome : Outcome → Bool
  | .refused _ => true
  | _ => false

/-- Exactly one of the five outcome shapes holds. -/
def outcomeClassifiedOnce (o : Outcome) : Bool :=
  (isStored o && !isJobOutcome o && !isBytes o && !isTyped o && !isRefusedOutcome o) ||
    (!isStored o && isJobOutcome o && !isBytes o && !isTyped o && !isRefusedOutcome o) ||
    (!isStored o && !isJobOutcome o && isBytes o && !isTyped o && !isRefusedOutcome o) ||
    (!isStored o && !isJobOutcome o && !isBytes o && isTyped o && !isRefusedOutcome o) ||
    (!isStored o && !isJobOutcome o && !isBytes o && !isTyped o && isRefusedOutcome o)

theorem outcome_partition (o : Outcome) : outcomeClassifiedOnce o = true := by
  cases o <;> rfl

def outcomeDocumentId : Outcome → Option Nat
  | .stored d => some d
  | _ => none

def outcomeJobId : Outcome → Option Nat
  | .job j => some j
  | _ => none

def outcomeBase64 : Outcome → Option String
  | .bytes b => some b
  | _ => none

def outcomeBytesLen : Outcome → Nat
  | .bytes b => b.length
  | _ => 0

/-- A refusal carries no document id, no job id, no bytes and no typed output. -/
theorem refusal_carries_no_payload (reason : String) :
    outcomeDocumentId (.refused reason) = none ∧
      outcomeJobId (.refused reason) = none ∧
      outcomeBase64 (.refused reason) = none ∧
      outcomeBytesLen (.refused reason) = 0 :=
  ⟨rfl, rfl, rfl, rfl⟩

/-! ## Client-side validation: an invalid input never invokes -/

/-- What a pane displays: its working form, its planned state, the player for a
carried artefact, or a notice. -/
inductive View where
  | form
  | planned
  | player
  | notice (message : String)
  deriving DecidableEq, BEq, Repr

/-- The three client-side checks: a public URL, parseable JSON and a brief of at
least eight characters. -/
structure Input where
  publicUrl : Bool
  jsonParses : Bool
  briefLength : Nat
  deriving DecidableEq, BEq, Repr

def validate (i : Input) : Bool :=
  i.publicUrl && i.jsonParses && decide (8 ≤ i.briefLength)

/-- The initial pane view: a notice on invalid input; otherwise the form when
the pane is granted, the planned state when it is not. -/
def paneAfterValidate (g : Gate) (i : Input) : View :=
  if validate i = true then
    if showsForm g = true then .form else .planned
  else .notice "invalid input"

/-- An action is invoked only when both gates pass: the pane is granted and the
input validates. -/
def invokeValidated (g : Gate) (i : Input) (r : Result) : Option Result :=
  if validate i = true then invoke g r else none

/-- An invalid input never reaches the action, and the pane shows a notice. -/
theorem invalid_input_never_invokes (g : Gate) (i : Input) (r : Result)
    (h : validate i = false) :
    invokeValidated g i r = none ∧ paneAfterValidate g i = .notice "invalid input" := by
  constructor
  · unfold invokeValidated
    rw [h]
    rfl
  · unfold paneAfterValidate
    rw [h]
    rfl

/-! ## No fabricated success: an Ok answer without its artefact pointer is a notice -/

/-- The result shape a pane's action declares: a document id, a job id, base64
bytes or a typed output. -/
inductive Shape where
  | documentShape
  | jobShape
  | bytesShape
  | typedShape
  deriving DecidableEq, BEq, Repr

/-- The action's answer as the client sees it: its status plus whatever artefact
pointer the pane's shape requires. -/
structure Response where
  ok : Bool
  documentId : Option Nat
  jobId : Option Nat
  base64 : String
  title : String
  summary : String
  changes : String
  deriving DecidableEq, BEq, Repr

/-- Does the answer carry the pointer its pane's shape requires? -/
def hasPointer : Shape → Response → Bool
  | .documentShape, resp => resp.documentId.isSome
  | .jobShape, resp => resp.jobId.isSome
  | .bytesShape, resp => !(resp.base64.isEmpty)
  | .typedShape, resp => !(resp.title.isEmpty)

/-- The pane reaches the player only for an `Ok` answer that carries the
required pointer; every other answer is a notice. -/
def viewFor (s : Shape) (resp : Response) : View :=
  if resp.ok = true then
    if hasPointer s resp = true then .player else .notice "answer carried no artefact"
  else .notice "refused"

/-- An `Ok` answer without its artefact pointer is a notice, never the player. -/
theorem missing_pointer_is_not_a_player (s : Shape) (resp : Response)
    (hok : resp.ok = true) (h : hasPointer s resp = false) :
    viewFor s resp = .notice "answer carried no artefact" := by
  unfold viewFor
  rw [hok, h]
  rfl

/-- An `Ok` answer whose base64 payload is empty is a notice, never a preview. -/
theorem empty_bytes_is_not_a_preview (resp : Response)
    (hok : resp.ok = true) (hempty : resp.base64.isEmpty = true) :
    viewFor .bytesShape resp = .notice "answer carried no artefact" := by
  unfold viewFor
  rw [hok]
  simp [hasPointer, hempty]
