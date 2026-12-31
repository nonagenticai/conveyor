//! Who someone looks like, derived from their actor id alone. The same person
//! keeps the same body, face and hair on every visit and on every floor. Only
//! clothes give way, when somebody close by already wears the same thing.

use bevy_ecs::component::Component;
use bevy_math::Vec2;

use crate::model::seating::SEATED_DROP;

pub const SKINS: usize = 7;
pub const FACES: usize = 6;
pub const BROWS: usize = 4;
pub const CUTS: usize = 7;
pub const HAIRS: usize = 7;
/// Tops people wear. Zero is the player's own jacket and is never cast.
pub const OUTFITS: usize = 13;
pub const TROUSERS: usize = 6;
pub const SHOES: usize = 3;

/// Prefix of the ids given to people who belong to no floor.
pub const PASSING: &str = "commuter:";

/// Two people further apart than this are not compared at a glance.
const NEIGHBOUR: f32 = 6.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Eyewear {
    None,
    Horn,
    Wire,
}

#[derive(Component, Clone, Debug, PartialEq)]
pub struct Identity {
    /// Phase source for every idle rhythm. Zero is the player.
    pub seed: usize,
    /// Uniform stature, applied at the actor's root so the soles stay put.
    pub height: f32,
    /// Waist width relative to the rig, undone again above it at the ribs.
    pub girth: f32,
    pub skin: usize,
    pub face: usize,
    pub brows: usize,
    pub cut: usize,
    pub hair: usize,
    pub outfit: usize,
    pub trousers: usize,
    pub shoes: usize,
    pub eyewear: Eyewear,
    pub headphones: bool,
    pub watch: bool,
    pub lanyard: bool,
    pub bag: bool,
    /// Passing through rather than posted at a station.
    pub passing: bool,
}

/// The rolling hash the idle rhythms have always been seeded with.
pub fn seed(id: &str) -> usize {
    id.bytes().fold(0_u32, |hash, byte| {
        hash.wrapping_mul(31).wrapping_add(u32::from(byte))
    }) as usize
}

/// An independent draw per trait. Sequential names differ only in the low
/// bits of the rolling hash, so finish each stream with a full avalanche.
fn draw(seed: usize, stream: u32) -> u32 {
    let mut x = (seed as u32) ^ stream.wrapping_mul(0x9e37_79b9);
    x = (x ^ (x >> 16)).wrapping_mul(0x85eb_ca6b);
    x = (x ^ (x >> 13)).wrapping_mul(0xc2b2_ae35);
    x ^ (x >> 16)
}

fn unit(seed: usize, stream: u32) -> f32 {
    draw(seed, stream) as f32 / u32::MAX as f32
}

impl Identity {
    /// The walker keeps the authored body, face, jacket and headphones.
    pub fn player() -> Self {
        Self {
            seed: 0,
            height: 1.,
            girth: 1.,
            skin: 0,
            face: 0,
            brows: 0,
            cut: 0,
            hair: 0,
            outfit: 0,
            trousers: 0,
            shoes: 0,
            eyewear: Eyewear::None,
            headphones: true,
            watch: true,
            lanyard: false,
            bag: false,
            passing: false,
        }
    }

    pub fn of(id: &str) -> Self {
        // Zero is reserved for the player's authored look.
        let seed = seed(id).max(1);
        let pick = |stream, n: usize| draw(seed, stream) as usize % n;
        let skin = pick(1, SKINS);
        // Lifted copper and blond read as a render fault over a deep skin.
        let hair = match pick(2, HAIRS) {
            4 | 5 if matches!(skin, 2 | 4) => 0,
            hair => hair,
        };
        // Average two draws: most people sit near the middle of the range.
        let bell = |a, b| unit(seed, a) + unit(seed, b) - 1.;
        let headphones = pick(12, 6) == 0;
        Self {
            seed,
            height: 1. + 0.055 * bell(3, 4),
            girth: 1.02 + 0.10 * bell(5, 6),
            skin,
            face: pick(7, FACES),
            brows: pick(8, BROWS),
            cut: pick(9, CUTS),
            hair,
            outfit: 1 + pick(10, OUTFITS - 1),
            trousers: pick(11, TROUSERS),
            shoes: pick(13, SHOES),
            eyewear: match pick(14, 6) {
                _ if headphones => Eyewear::None,
                0 => Eyewear::Horn,
                1 => Eyewear::Wire,
                _ => Eyewear::None,
            },
            headphones,
            // The wrist check in the idle loop belongs to even seeds.
            watch: seed.is_multiple_of(2),
            lanyard: pick(15, 5) < 2,
            bag: pick(16, 5) < 2,
            passing: id.starts_with(PASSING),
        }
    }

    pub fn carries_umbrella(&self) -> bool {
        draw(self.seed, 17) % 3 != 0
    }

    /// Traits that read across a room, for comparing two people.
    pub fn differences(&self, other: &Self) -> usize {
        [
            self.skin != other.skin,
            self.cut != other.cut,
            self.hair != other.hair,
            self.outfit != other.outfit,
            self.trousers != other.trousers,
            self.eyewear != other.eyewear,
            self.headphones != other.headphones,
            self.lanyard != other.lanyard,
            (self.height - other.height).abs() > 0.02,
        ]
        .into_iter()
        .filter(|differs| *differs)
        .count()
    }
}

/// How far to lower a scaled body, in its own units, so its hips meet a chair
/// of one fixed height. At average height this is the plain seated drop.
pub fn settle(maya: bool, height: f32) -> f32 {
    let hips = if maya { 0.874 } else { 0.940 };
    hips - (hips - SEATED_DROP) / height
}

/// Dress a whole floor in its layout order. Nobody within a few metres of
/// someone else gets the same top, and trousers move on too when free.
pub fn cast<'a>(people: impl IntoIterator<Item = (&'a str, Vec2)>) -> Vec<Identity> {
    let mut placed: Vec<(Vec2, Identity)> = Vec::new();
    for (id, at) in people {
        let mut person = Identity::of(id);
        let near: Vec<_> = placed
            .iter()
            .filter(|(other, _)| other.distance_squared(at) < NEIGHBOUR * NEIGHBOUR)
            .map(|(_, worn)| (worn.outfit, worn.trousers))
            .collect();
        let first = person.outfit - 1;
        // With more neighbours than tops, the original choice stands.
        if let Some(free) = (0..OUTFITS - 1)
            .map(|step| 1 + (first + step * 5) % (OUTFITS - 1))
            .find(|top| near.iter().all(|(worn, _)| worn != top))
        {
            person.outfit = free;
        }
        if let Some(free) = (0..TROUSERS)
            .map(|step| (person.trousers + step) % TROUSERS)
            .find(|cloth| near.iter().rev().take(3).all(|(_, worn)| worn != cloth))
        {
            person.trousers = free;
        }
        placed.push((at, person));
    }
    placed.into_iter().map(|(_, person)| person).collect()
}

/// A walker on the street, known only by where they are in their stride.
pub fn street(phase: f32) -> Identity {
    // Deal tops from the brighter end: they pass at a distance, in low light.
    const TOPS: [usize; 8] = [12, 3, 8, 7, 2, 6, 5, 1];
    let card = (phase.rem_euclid(1.) * 100.).round() as usize;
    let mut person = Identity::of(&format!("street:{card}"));
    // One band per walker on the two footpaths, so no top is dealt twice.
    let band = [10, 28, 45, 57, 60, 80, 95].partition_point(|edge| *edge <= card);
    person.outfit = TOPS[band];
    person
}

/// Records without a holder's name share one label such as "Project record",
/// so their room keeps them apart. A named person is the same everywhere.
pub fn actor_id(room: &str, name: &str) -> String {
    if room.contains(':') {
        format!("{room}/{name}")
    } else {
        name.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::building::{colleague_body, plan_floor};
    use crate::model::building::{Building, LEVELS};

    fn floors() -> Vec<Vec<(String, Vec2)>> {
        let building = Building::load();
        (0..LEVELS)
            .map(|level| {
                let plan = plan_floor(&building, level).unwrap();
                plan.stations
                    .iter()
                    .map(|s| {
                        let body = colleague_body(s);
                        (actor_id(&s.room, &s.agent), Vec2::new(body.x, body.z))
                    })
                    .collect()
            })
            .collect()
    }

    fn cast_floor(people: &[(String, Vec2)]) -> Vec<Identity> {
        cast(people.iter().map(|(id, at)| (id.as_str(), *at)))
    }

    #[test]
    fn the_same_person_is_the_same_everywhere_and_never_the_player() {
        for people in floors() {
            let first = cast_floor(&people);
            assert_eq!(first, cast_floor(&people));
            for ((id, _), cast) in people.iter().zip(&first) {
                let alone = Identity::of(id);
                assert_eq!(
                    (alone.seed, alone.skin, alone.face, alone.cut, alone.hair),
                    (cast.seed, cast.skin, cast.face, cast.cut, cast.hair)
                );
                assert_eq!(alone.height, cast.height);
                assert_ne!((cast.seed, cast.outfit), (0, 0));
                assert!(cast.outfit > 0);
            }
        }
    }

    #[test]
    fn no_two_neighbours_in_the_building_look_alike() {
        for (level, people) in floors().into_iter().enumerate() {
            let looks = cast_floor(&people);
            for i in 0..people.len() {
                for j in i + 1..people.len() {
                    if people[i].1.distance(people[j].1) >= NEIGHBOUR {
                        continue;
                    }
                    let (a, b) = (&looks[i], &looks[j]);
                    assert_ne!(a.outfit, b.outfit, "{level}: {people:?}");
                    assert!(
                        a.differences(b) >= 3,
                        "{level}: {} and {}",
                        people[i].0,
                        people[j].0
                    );
                }
            }
        }
    }

    #[test]
    fn the_cast_covers_the_range_without_one_look_dominating() {
        let all: Vec<_> = floors().iter().flat_map(|f| cast_floor(f)).collect();
        let share = |trait_of: fn(&Identity) -> usize, n: usize| {
            let mut counts = vec![0; n];
            all.iter().for_each(|p| counts[trait_of(p)] += 1);
            counts
        };
        for (name, counts) in [
            ("skin", share(|p| p.skin, SKINS)),
            ("face", share(|p| p.face, FACES)),
            ("cut", share(|p| p.cut, CUTS)),
            ("trousers", share(|p| p.trousers, TROUSERS)),
            ("shoes", share(|p| p.shoes, SHOES)),
        ] {
            assert!(counts.iter().all(|n| *n > 0), "{name} {counts:?}");
            let most = *counts.iter().max().unwrap();
            assert!(
                most * counts.len() < all.len() * 5 / 2,
                "{name} {counts:?} of {}",
                all.len()
            );
        }
        let tops = share(|p| p.outfit, OUTFITS);
        assert_eq!(tops[0], 0);
        assert!(
            tops[1..].iter().filter(|n| **n > 0).count() >= 10,
            "{tops:?}"
        );
        for (name, wearing) in [
            (
                "glasses",
                all.iter().filter(|p| p.eyewear != Eyewear::None).count(),
            ),
            ("lanyard", all.iter().filter(|p| p.lanyard).count()),
            ("watch", all.iter().filter(|p| p.watch).count()),
        ] {
            assert!(
                (all.len() / 8..all.len() * 7 / 10).contains(&wearing),
                "{name} {wearing} of {}",
                all.len()
            );
        }
        assert!(
            all.iter()
                .all(|p| p.eyewear == Eyewear::None || !p.headphones)
        );
    }

    #[test]
    fn proportions_stay_within_what_the_furniture_and_doors_allow() {
        let mut heights = Vec::new();
        for i in 0..2000 {
            let p = Identity::of(&format!("Person {i}"));
            assert!((0.944..=1.056).contains(&p.height));
            assert!((0.91..=1.13).contains(&p.girth));
            heights.push(p.height);
        }
        heights.sort_by(f32::total_cmp);
        assert!(heights[1900] - heights[100] > 0.05);
        assert!((heights[1000] - 1.).abs() < 0.004);
    }

    #[test]
    fn tall_and_short_people_share_one_chair_height() {
        for maya in [false, true] {
            assert!((settle(maya, 1.) - SEATED_DROP).abs() < 1e-6);
            let hips = if maya { 0.874 } else { 0.940 };
            for height in [0.945, 0.98, 1.055] {
                let seat = height * (hips - settle(maya, height));
                assert!((seat - (hips - SEATED_DROP)).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn street_walkers_are_a_mixed_crowd() {
        let crowd: Vec<_> = (0..8)
            .map(|i| street(((i % 4) as f32 * 0.33 + (i / 4) as f32 * 0.57).fract()))
            .collect();
        let tops: std::collections::HashSet<_> = crowd.iter().map(|p| p.outfit).collect();
        assert!(tops.len() == 8, "{tops:?}");
        for (i, a) in crowd.iter().enumerate() {
            assert!(crowd[i + 1..].iter().all(|b| a.differences(b) >= 3));
        }
        let covered = crowd.iter().filter(|p| p.carries_umbrella()).count();
        assert!((3..8).contains(&covered), "{covered}");
    }

    #[test]
    fn unnamed_records_are_told_apart_by_their_room() {
        let (a, b) = (
            actor_id("project:1", "Project record"),
            actor_id("project:2", "Project record"),
        );
        assert_ne!(Identity::of(&a).seed, Identity::of(&b).seed);
        assert_eq!(actor_id("customer", "Mira Shah 1"), "Mira Shah 1");
    }
}
