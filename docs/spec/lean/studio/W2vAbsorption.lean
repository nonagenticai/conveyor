/-!
# W2V absorption — the disposition model

The measured state of the w2v content-tool estate after absorption into the
conveyor (the studio-tools unit; `docs/plans/05-W2V-ABSORPTION.md` §D2/D10 —
w2v itself is a read-only reference). Nine tool families are accounted for: each
maps to exactly one disposition — an absorbed conveyor action (one action or
several), an action family owned by another lane, or an explicit not-implemented
state.

This file proves the **disposition model**: the mapping is total over the nine
families, the three disposition classes are exclusive, and every action an
absorbed family names is in the declared action registry. It does *not* prove
that the Rust actions implement the w2v behaviour — the refinement from the
implementation to this model is assumed, not mechanised (`README.md` here and
`docs/spec/lean/README.md`) — and it makes no live or delivery claim. The model
records the disposition, not the current registration: `produce.redesign` is
declared by the conveyor action estate and lands with #1725, and it is absent
from `main@8dda4df7c4`.

Core Lean only: no Mathlib import and no `native_decide`. Every theorem is
closed by the kernel (`decide` / reduction).
-/

/-! ## The action registry -/

/-- The conveyor actions that own an absorbed w2v family. -/
inductive Action where
  | speech
  | transcribe
  | recordBrowser
  | runGherkin
  | redesign
  | deckRender
  | compileVideo
  | produceVideo
  | thumbnail
  | probeVideo
  | generateImage
  deriving DecidableEq, BEq, Repr

/-- The action's wire name. -/
def Action.name : Action → String
  | .speech => "produce.speech"
  | .transcribe => "media.transcribe"
  | .recordBrowser => "media.record_browser"
  | .runGherkin => "media.run_gherkin"
  | .redesign => "produce.redesign"
  | .deckRender => "decks.render"
  | .compileVideo => "media.compile_video"
  | .produceVideo => "media.produce_video"
  | .thumbnail => "media.thumbnail"
  | .probeVideo => "media.probe_video"
  | .generateImage => "media.generate_image"

/-- The declared registry: the conveyor actions the absorbed families name. -/
def registeredActionSet : List Action :=
  [ .speech, .transcribe, .recordBrowser, .runGherkin, .redesign, .deckRender,
    .compileVideo, .produceVideo, .thumbnail, .probeVideo, .generateImage ]

/-- The same registry as action-name strings. -/
def registeredActions : List String :=
  [ "produce.speech", "media.transcribe", "media.record_browser", "media.run_gherkin",
    "produce.redesign", "decks.render", "media.compile_video", "media.produce_video",
    "media.thumbnail", "media.probe_video", "media.generate_image" ]

/-- The string registry is exactly the registered actions' names. -/
theorem registered_actions_render :
    registeredActionSet.map Action.name = registeredActions := rfl

/-! ## Families, dispositions and classes -/

/-- The nine w2v tool families. -/
inductive Family where
  | tts
  | asr
  | playwright
  | webdesign
  | slide
  | videoRecording
  | videoEditing
  | imageGen
  | youtube
  deriving DecidableEq, BEq, Repr

/-- The disposition of a w2v tool family in the conveyor. `absorbed` names the
conveyor action(s) that own the family and, when the action has not landed yet,
the issue that lands it (`landedWith`). `ownedElsewhere` names the lane that
owns the family; `notImplemented` is the explicit absent state. -/
inductive Disposition where
  | absorbed (actions : List Action) (landedWith : Option String)
  | ownedElsewhere (issue : String)
  | notImplemented
  deriving Repr

/-- The three disposition classes. -/
inductive Class where
  | absorbed
  | ownedElsewhere
  | notImplemented
  deriving DecidableEq, BEq, Repr

/-- The disposition's class. -/
def classOf : Disposition → Class
  | .absorbed _ _ => .absorbed
  | .ownedElsewhere _ => .ownedElsewhere
  | .notImplemented => .notImplemented

/-- Does the disposition fall in class `c`? Match-based: the class carries no
payload, so a closed instance reduces in the kernel. -/
def inClass : Class → Disposition → Bool
  | c, d =>
    match classOf d, c with
    | .absorbed, .absorbed => true
    | .ownedElsewhere, .ownedElsewhere => true
    | .notImplemented, .notImplemented => true
    | _, _ => false

/-- The family list, in model order: exactly the nine w2v tool families. -/
def families : List Family :=
  [ .tts, .asr, .playwright, .webdesign, .slide, .videoRecording, .videoEditing,
    .imageGen, .youtube ]

/-- The measured disposition of every family. -/
def disposition : Family → Disposition
  | .tts => .absorbed [.speech] none
  | .asr => .absorbed [.transcribe] none
  | .playwright => .absorbed [.recordBrowser, .runGherkin] none
  | .webdesign => .absorbed [.redesign] (some "#1725")
  | .slide => .absorbed [.deckRender] none
  | .videoRecording => .absorbed [.compileVideo, .produceVideo, .thumbnail, .probeVideo] none
  | .videoEditing => .ownedElsewhere "#1749"
  | .imageGen => .absorbed [.generateImage] none
  | .youtube => .ownedElsewhere "#1802"

/-- The actions a disposition names; empty when the family is owned elsewhere or
not implemented. -/
def actionsOf : Disposition → List Action
  | .absorbed as _ => as
  | .ownedElsewhere _ => []
  | .notImplemented => []

/-- A disposition is substantive: it names at least one conveyor action, names
an owning lane, or is the explicit not-implemented state. -/
def namesActions : Disposition → Bool
  | .absorbed [] _ => false
  | .absorbed (_ :: _) _ => true
  | .ownedElsewhere _ => true
  | .notImplemented => true

def disposes (f : Family) : Bool := namesActions (disposition f)

/-! ## Totality: every family has a concrete disposition -/

/-- Every one of the nine families has a disposition, and it is substantive:
it names a conveyor action, names an owning lane, or is the explicit
not-implemented state. Totality is the closed case split over the `Family`
constructors. -/
theorem disposition_total (f : Family) :
    (∃ d : Disposition, disposition f = d) ∧ disposes f = true := by
  constructor
  · exact ⟨_, rfl⟩
  · cases f <;> rfl

/-! ## Exclusivity: exactly one class per family -/

/-- Exactly one of the three classes holds for a family's disposition. -/
def classHoldsOnce (f : Family) : Bool :=
  let d := disposition f
  (inClass .absorbed d && !inClass .ownedElsewhere d && !inClass .notImplemented d) ||
    (!inClass .absorbed d && inClass .ownedElsewhere d && !inClass .notImplemented d) ||
    (!inClass .absorbed d && !inClass .ownedElsewhere d && inClass .notImplemented d)

/-- A family's disposition falls in exactly one class — absorbed, owned
elsewhere or not implemented — never in none and never in two. -/
theorem disposition_exclusive (f : Family) : classHoldsOnce f = true := by
  cases f <;> rfl

/-- In the measured state no family is in the not-implemented class: every
family is absorbed or owned elsewhere. The class exists for completeness of the
vocabulary; if a family moves into it, this proof breaks and the model changes. -/
theorem no_family_unimplemented (f : Family) :
    inClass .notImplemented (disposition f) = false := by
  cases f <;> rfl

/-! ## Absorbed families name registered actions -/

/-- Does every action this family's disposition names lie in the registry? An
owned-elsewhere or not-implemented family names no action and passes vacuously. -/
def familyActionsRegistered (f : Family) : Bool :=
  (actionsOf (disposition f)).all (fun a => registeredActionSet.contains a)

/-- For every one of the nine families, every action its disposition names is in
the declared registry. The proof is a closed computation over the nine closed
lists: a disposition that named an unregistered action would make it fail. -/
theorem absorbed_names_a_registered_action :
    (families.all familyActionsRegistered) = true := by
  decide

/-! ## No family unaccounted: the closed nine-family enumeration -/

/-- The family list is exactly the nine w2v families: it has nine entries (so no
duplicates) and every `Family` constructor is in it. The `cases` proof is the
closed enumeration; adding a tenth constructor breaks the proof. -/
theorem no_family_unaccounted :
    families.length = 9 ∧ (∀ f : Family, f ∈ families) := by
  refine ⟨rfl, ?_⟩
  intro f
  cases f <;> simp [families]

/-! ## The disposition notes the measured state -/

/-- The web-design family is absorbed by `produce.redesign`, which the action
estate declares and which lands with #1725. The model records the disposition,
not a live registration. -/
theorem webdesign_arrives_with_1725 :
    disposition .webdesign = .absorbed [.redesign] (some "#1725") := rfl

/-- Recording is absorbed by the two unauthenticated actions; authenticated
recording, one-run composition and YouTube are #1802's — the `youtube` family is
`ownedElsewhere #1802`, and multi-track video editing is #1749's. -/
theorem playwright_names_the_public_actions :
    disposition .playwright = .absorbed [.recordBrowser, .runGherkin] none := rfl

theorem video_editing_is_owned_elsewhere :
    disposition .videoEditing = .ownedElsewhere "#1749" := rfl
