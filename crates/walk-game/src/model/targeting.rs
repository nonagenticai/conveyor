//! Ranked eligible targets (#3527 BGG.1): one pure resolver for the keyboard prompt and the
//! pointer pick, so range, facing and visibility choose the same colleague or station.
//!
//! The render side computes each candidate's visibility (a `clear_reach` sightline) and passes
//! it in; these decisions stay plain data so the native tests drive them without a renderer.

/// One candidate on the active floor, as the ranker sees it.
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    /// Stable identity (a colleague's or station's room): the final tie-break.
    pub key: String,
    /// World x and z of the candidate's body or station.
    pub x: f32,
    pub z: f32,
    /// Whether the sightline from the walker's eye to the candidate is clear.
    pub visible: bool,
}

/// Where the walker stands and looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Observer {
    pub x: f32,
    pub z: f32,
    pub forward_x: f32,
    pub forward_z: f32,
    pub first_person: bool,
}

/// The range and facing rules for one kind of target.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reach {
    /// Furthest eligible distance in metres.
    pub range: f32,
    /// Minimum facing in first person; the shoulder view can see behind the walker.
    pub min_facing_first_person: f32,
    /// How much facing improves the score in first person.
    pub weight_first_person: f32,
    /// How much facing improves the score in the shoulder view.
    pub weight_third_person: f32,
}

impl Reach {
    /// Conversation range and facing for a colleague.
    pub const COLLEAGUE: Reach = Reach {
        range: 1.45,
        min_facing_first_person: 0.55,
        weight_first_person: 0.65,
        weight_third_person: 0.65,
    };
    /// Inspection range and first-person facing for a station.
    pub const STATION: Reach = Reach {
        range: 3.5,
        min_facing_first_person: 0.70,
        weight_first_person: 4.0,
        weight_third_person: 0.0,
    };
}

/// A candidate's score: lower is better. `None` when it is invisible, out of range, or behind
/// the walker in first person. Range, facing and visibility all enter here so the keyboard and
/// the pointer ask the same question.
pub fn score(observer: &Observer, candidate: &Candidate, reach: &Reach) -> Option<f32> {
    if !candidate.visible {
        return None;
    }
    let dx = candidate.x - observer.x;
    let dz = candidate.z - observer.z;
    let distance = (dx * dx + dz * dz).sqrt();
    if distance > reach.range {
        return None;
    }
    let facing = if distance > 1e-4 {
        (dx * observer.forward_x + dz * observer.forward_z) / distance
    } else {
        1.0
    };
    if observer.first_person && facing < reach.min_facing_first_person {
        return None;
    }
    let weight = if observer.first_person {
        reach.weight_first_person
    } else {
        reach.weight_third_person
    };
    Some(distance - weight * facing)
}

/// The best eligible candidate: lowest score, then nearest, then stable key order, then slice
/// order. Order-independent for distinct keys.
pub fn best(observer: &Observer, candidates: &[Candidate], reach: &Reach) -> Option<usize> {
    candidates
        .iter()
        .enumerate()
        .filter_map(|(index, candidate)| {
            let score = score(observer, candidate, reach)?;
            let dx = candidate.x - observer.x;
            let dz = candidate.z - observer.z;
            let distance = (dx * dx + dz * dz).sqrt();
            Some((index, score, distance, candidate.key.as_str()))
        })
        .min_by(|a, b| {
            a.1.total_cmp(&b.1)
                .then_with(|| a.2.total_cmp(&b.2))
                .then_with(|| a.3.cmp(b.3))
                .then_with(|| a.0.cmp(&b.0))
        })
        .map(|(index, _, _, _)| index)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn observer(x: f32, z: f32, first_person: bool) -> Observer {
        Observer {
            x,
            z,
            forward_x: 0.0,
            forward_z: -1.0,
            first_person,
        }
    }

    fn candidate(key: &str, x: f32, z: f32, visible: bool) -> Candidate {
        Candidate {
            key: key.to_owned(),
            x,
            z,
            visible,
        }
    }

    #[test]
    fn nearer_subject_wins_over_farther() {
        let view = observer(0.0, 0.0, false);
        let candidates = [
            candidate("far", 0.0, -1.3, true),
            candidate("near", 0.0, -0.7, true),
        ];
        assert_eq!(best(&view, &candidates, &Reach::COLLEAGUE), Some(1));
    }

    #[test]
    fn facing_subject_wins_over_one_behind_in_first_person() {
        let view = observer(0.0, 0.0, true);
        let ahead = candidate("ahead", 0.0, -1.0, true);
        let behind = candidate("behind", 0.0, 0.5, true);
        assert_eq!(score(&view, &behind, &Reach::COLLEAGUE), None);
        assert!(score(&view, &ahead, &Reach::COLLEAGUE).is_some());
        let both = [behind, ahead];
        assert_eq!(best(&view, &both, &Reach::COLLEAGUE), Some(1));
    }

    #[test]
    fn occluded_subject_loses_to_a_visible_one() {
        let view = observer(0.0, 0.0, false);
        let near_hidden = candidate("hidden", 0.0, -0.5, false);
        let far_visible = candidate("visible", 0.0, -1.0, true);
        let candidates = [near_hidden, far_visible];
        assert_eq!(best(&view, &candidates, &Reach::COLLEAGUE), Some(1));
        assert_eq!(
            best(
                &view,
                &[candidate("hidden", 0.0, -0.5, false)],
                &Reach::COLLEAGUE
            ),
            None
        );
    }

    #[test]
    fn tie_break_is_stable_across_candidate_order() {
        let view = observer(0.0, 0.0, false);
        let one = candidate("op1", 0.0, -1.0, true);
        let two = candidate("op2", 0.0, -1.0, true);
        assert_eq!(
            best(&view, &[one.clone(), two.clone()], &Reach::COLLEAGUE),
            Some(0)
        );
        assert_eq!(best(&view, &[two, one], &Reach::COLLEAGUE), Some(1));
    }

    #[test]
    fn station_reach_and_first_person_facing_match_the_shell() {
        let third = observer(0.0, 0.0, false);
        assert!(score(&third, &candidate("desk", 0.0, -3.4, true), &Reach::STATION).is_some());
        assert_eq!(
            score(&third, &candidate("desk", 0.0, -3.6, true), &Reach::STATION),
            None
        );
        let first = observer(0.0, 0.0, true);
        // A station beside and behind the walker is not inspectable in first person.
        assert_eq!(
            score(&first, &candidate("side", 1.2, 0.6, true), &Reach::STATION),
            None
        );
    }
}
