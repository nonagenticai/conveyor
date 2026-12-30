//! Generated output has no type-level path to a card transition (SPEC_V2 §7.4).
//!
//! The `compile_fail` doctest on `GeneratedDraft` states the same rule, but a doctest reports no
//! JUnit result and passes on any compile error. This test asks the compiler whether the
//! conversion exists: the inherent method below applies only when `T: TryInto<Move>`, which every
//! `From`, `Into`, `TryFrom` and `TryInto` route satisfies, and method lookup falls back to the
//! trait method when it does not. It asks for the owned draft, and for `&`, `&mut` and `Box` of it.
//!
//! Not covered, because the compiler cannot be asked without naming the item: an inherent method
//! or a function that takes a draft and returns a `Move`, a conversion from a tuple or another
//! wrapper that holds a draft, and a conversion from a draft to a `ListKind`, from which a `Move`
//! can be built field by field.

use std::marker::PhantomData;

use conveyor_domain::Move;
use conveyor_domain::ladder::GeneratedDraft;

struct Probe<T>(PhantomData<T>);

/// The probe for the type of `_example`; the lookup needs that type to be concrete here.
fn probe<T>(_example: &T) -> Probe<T> {
    Probe(PhantomData)
}

impl<T: TryInto<Move>> Probe<T> {
    fn converts_to_a_move(&self) -> bool {
        true
    }
}

trait NoConversion {
    fn converts_to_a_move(&self) -> bool {
        false
    }
}

impl<T> NoConversion for Probe<T> {}

/// The positive control: a type with the weakest conversion the probe must see.
struct PlantedDraft;

impl TryFrom<PlantedDraft> for Move {
    type Error = &'static str;

    fn try_from(_draft: PlantedDraft) -> Result<Self, Self::Error> {
        Err("planted")
    }
}

// @verify=DL-2
#[test]
fn a_generated_draft_has_no_conversion_to_a_card_move() {
    assert!(
        probe(&PlantedDraft).converts_to_a_move(),
        "the probe does not see a conversion that exists, so its answer proves nothing"
    );
    assert!(Move::try_from(PlantedDraft).is_err());

    let draft = GeneratedDraft::new("generated text");
    let borrowed = &draft;
    let mut changed = draft.clone();
    let exclusive = &mut changed;
    let boxed = Box::new(draft.clone());
    assert!(
        !probe(&draft).converts_to_a_move(),
        "GeneratedDraft converts to a card Move: generation would decide a transition"
    );
    assert!(
        !probe(&borrowed).converts_to_a_move(),
        "&GeneratedDraft converts to a card Move: generation would decide a transition"
    );
    assert!(
        !probe(&exclusive).converts_to_a_move(),
        "&mut GeneratedDraft converts to a card Move: generation would decide a transition"
    );
    assert!(
        !probe(&boxed).converts_to_a_move(),
        "Box<GeneratedDraft> converts to a card Move: generation would decide a transition"
    );
}
