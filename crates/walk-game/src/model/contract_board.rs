//! The contract board's layout, in percent of the stage. Cards and cable
//! sockets share one table, so a moved card takes its cables with it.

/// A card on the stage: left, top, width and height in percent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Card {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

const fn card(x: f32, y: f32, w: f32, h: f32) -> Card {
    Card { x, y, w, h }
}

pub const STORY: Card = card(0.5, 1.5, 32., 32.);
pub const MISSION: Card = card(76., 0., 24., 31.);
/// The evidence photographs, one per scenario.
pub const PHOTOS: [Card; 4] = [
    card(38., 1.5, 13.5, 33.5),
    card(57., 1.5, 13.5, 33.5),
    card(3., 69.5, 13.5, 30.),
    card(20.5, 69.5, 13.5, 30.),
];
/// Given, When and Then.
pub const CLAUSES: [Card; 3] = [
    card(1., 43.5, 27., 19.),
    card(36.5, 43.5, 27., 19.),
    card(72., 43.5, 27., 19.),
];
pub const EVIDENCE: Card = card(38., 70.5, 34., 20.);
pub const RESULT: Card = card(38., 91.5, 34., 8.);
pub const STATUS: Card = card(75., 67., 24., 21.);
pub const ACTION: Card = card(75., 89., 24., 10.5);

/// The stage scrolls rather than shrinking below this height, in logical pixels.
pub const MIN_STAGE: f32 = 460.;

/// The end a cable leaves from. It colours the cable and decides when it lights.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Story,
    Clause(usize),
    Photo(usize),
}

/// A cable with one jog. It leaves and arrives along the same axis and crosses
/// over at `turn`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cable {
    pub source: Source,
    pub target: usize,
    pub from: [f32; 2],
    pub to: [f32; 2],
    pub turn: f32,
    pub upright: bool,
}

const fn fall(source: Source, target: usize, from: [f32; 2], to: [f32; 2], turn: f32) -> Cable {
    Cable {
        source,
        target,
        from,
        to,
        turn,
        upright: true,
    }
}

const fn link(clause: usize, from: f32, to: f32) -> Cable {
    let (a, b) = (CLAUSES[clause], CLAUSES[clause + 1]);
    Cable {
        source: Source::Clause(clause),
        target: clause + 1,
        from: [a.x + a.w, from],
        to: [b.x, to],
        turn: (a.x + a.w + b.x) / 2.,
        upright: false,
    }
}

pub const CABLES: [Cable; 10] = [
    fall(Source::Story, 0, [22., 33.5], [14.5, 43.5], 38.5),
    fall(Source::Photo(0), 1, [44.75, 35.], [47., 43.5], 39.5),
    fall(Source::Photo(1), 1, [63.75, 35.], [53., 43.5], 39.5),
    fall(Source::Photo(2), 1, [9.75, 69.5], [45., 62.5], 65.),
    fall(Source::Photo(3), 1, [27.25, 69.5], [50., 62.5], 67.3),
    link(0, 49., 47.5),
    link(0, 57., 58.5),
    link(1, 47., 49.),
    link(1, 53., 53.),
    link(1, 59., 57.),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn cards() -> Vec<Card> {
        let mut all = vec![STORY, MISSION, EVIDENCE, RESULT, STATUS, ACTION];
        all.extend(PHOTOS);
        all.extend(CLAUSES);
        all
    }

    fn on_edge(card: Card, [x, y]: [f32; 2], upright: bool) -> bool {
        let near = |a: f32, b: f32| (a - b).abs() < 0.01;
        if upright {
            (near(y, card.y) || near(y, card.y + card.h)) && x > card.x && x < card.x + card.w
        } else {
            (near(x, card.x) || near(x, card.x + card.w)) && y > card.y && y < card.y + card.h
        }
    }

    #[test]
    fn cards_stay_on_the_stage_and_apart() {
        let cards = cards();
        for (i, a) in cards.iter().enumerate() {
            assert!(a.x >= 0. && a.y >= 0. && a.x + a.w <= 100. && a.y + a.h <= 100.);
            for b in &cards[i + 1..] {
                let apart =
                    a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y;
                assert!(apart, "{a:?} overlaps {b:?}");
            }
        }
    }

    #[test]
    fn every_cable_joins_the_edges_of_its_cards() {
        for cable in CABLES {
            let source = match cable.source {
                Source::Story => STORY,
                Source::Clause(i) => CLAUSES[i],
                Source::Photo(i) => PHOTOS[i],
            };
            assert!(on_edge(source, cable.from, cable.upright), "{cable:?}");
            assert!(
                on_edge(CLAUSES[cable.target], cable.to, cable.upright),
                "{cable:?}"
            );
            let axis = usize::from(cable.upright);
            let (a, b) = (cable.from[axis], cable.to[axis]);
            assert!(cable.turn > a.min(b) && cable.turn < a.max(b), "{cable:?}");
        }
    }

    #[test]
    fn the_action_is_a_full_touch_target_on_the_shortest_stage() {
        const { assert!(ACTION.h * MIN_STAGE >= 4400.) }
    }
}
