//! Traits (Vol. V Ch. 9 §9.3; Amendment A-122): what people call each other. A trait is a name for a
//! way one's dials lie — hot-tempered, forgiving, a stickler — and nothing besides: the dials are
//! what one is like, and what every decision is made from. A world names its own.
//!
//! So nobody *has* a trait that could come to disagree with what they do. Someone is called
//! hot-tempered for as long as their temper is hot, and when what they live through cools it
//! (Amendment A-112), they are not.

use crate::schema::{MOTIVE, MOTIVES, ORDINARY, STYLE, STYLES};
use kernel::fact::FactKey;
use kernel::identity::EntityId;
use kernel::system::CommittedView;

/// From here on a dial is one of style, and below it one of the motives: one number for either.
pub const OF_STYLE: i64 = 100;

/// A trait, as a world declares it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Trait {
    /// What it is called.
    pub name: String,
    /// The dials it moves, and by how many points; what it is chiefly about first.
    pub moves: Vec<(i64, i64)>,
}

/// The dial of this name, whether a motive or a matter of style.
pub fn dial_named(name: &str) -> Option<i64> {
    let of = |names: &[(&str, i64)]| names.iter().find(|(n, _)| *n == name).map(|(_, c)| *c);
    of(MOTIVES).or_else(|| of(STYLES).map(|code| OF_STYLE + code))
}

/// How much of a trait one has, in percent, from the word put before it.
pub fn how_much(word: &str) -> Option<i64> {
    match word {
        "mildly" => Some(50),
        "very" => Some(150),
        _ => None,
    }
}

impl Trait {
    /// Whether nobody could be both: they are chiefly about the same thing, and at odds over it; or
    /// one pulls against what the other is chiefly about.
    pub fn clashes(&self, other: &Trait) -> bool {
        let against = |a: &Trait, b: &Trait| {
            let Some((chief, by)) = a.moves.first() else {
                return false;
            };
            b.moves
                .iter()
                .any(|(dial, to)| dial == chief && by * to < 0)
        };
        against(self, other) || against(other, self)
    }

    /// How far someone whose dials lie as `dial` says is what this names, in percent: 100, as much so
    /// as the world means by it; nothing, if what it is chiefly about is ordinary in them, or the
    /// other way.
    pub fn shows(&self, dial: impl Fn(i64) -> i64) -> i64 {
        let far = |(which, by): &(i64, i64)| (dial(*which) - ORDINARY) * by.signum();
        let chief = self.moves.first().map_or(0, far);
        if chief <= 0 {
            return 0;
        }
        let whole: i64 = self.moves.iter().map(|(_, by)| by.abs()).sum();
        let most = |m: &(i64, i64)| far(m).min(3 * m.1.abs() / 2);
        self.moves.iter().map(most).sum::<i64>().max(0) * 100 / whole.max(1)
    }
}

/// So much of a trait, in percent, and people begin to call one by it.
pub const CALLED: i64 = 60;

/// How `who`'s dial `which` stands.
pub fn dial_of(view: &dyn CommittedView, who: EntityId, which: i64) -> i64 {
    let (fact, code) = match which >= OF_STYLE {
        true => (STYLE, which - OF_STYLE),
        false => (MOTIVE, which),
    };
    let dials = view.read_all(FactKey::new(who, fact)).into_iter();
    let mut dials = dials.filter_map(|f| f.value.as_vec3());
    dials
        .find(|[w, _, _]| *w == code)
        .map_or(ORDINARY, |[_, dial, _]| dial)
}

/// Which of `traits` people would call someone whose dials lie as `dial` says, and how far they are
/// that: the most marked first.
pub fn called(traits: &[Trait], dial: impl Fn(i64) -> i64) -> Vec<(&Trait, i64)> {
    let mut found: Vec<(&Trait, i64)> = traits
        .iter()
        .map(|t| (t, t.shows(&dial)))
        .filter(|(_, much)| *much >= CALLED)
        .collect();
    found.sort_by_key(|(_, much)| std::cmp::Reverse(*much));
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::{MOTIVE_HONOR, STYLE_FIRMNESS, STYLE_LAWFULNESS};

    fn one(name: &str, moves: &[(i64, i64)]) -> Trait {
        Trait {
            name: name.into(),
            moves: moves.to_vec(),
        }
    }

    #[test]
    fn a_trait_is_what_ones_dials_say_and_nothing_else() {
        let stickler = one(
            "stickler",
            &[(OF_STYLE + STYLE_LAWFULNESS, 30), (MOTIVE_HONOR, 10)],
        );
        let of = |lawful, honor| {
            stickler.shows(|d| match d {
                MOTIVE_HONOR => honor,
                _ => lawful,
            })
        };
        assert_eq!(of(50, 50), 0);
        assert_eq!(of(80, 60), 100);
        assert_eq!(of(50, 100), 0, "honour alone does not make a stickler");
        assert!(of(20, 90) == 0 && of(100, 100) > 100);
    }

    #[test]
    fn nobody_is_both_a_pushover_and_stubborn() {
        let firm = OF_STYLE + STYLE_FIRMNESS;
        let pushover = one("pushover", &[(firm, -30)]);
        let stubborn = one("stubborn", &[(firm, 30)]);
        let upright = one("upright", &[(MOTIVE_HONOR, 25), (firm, 5)]);
        assert!(pushover.clashes(&stubborn) && stubborn.clashes(&pushover));
        assert!(pushover.clashes(&upright) && !stubborn.clashes(&upright));
    }
}
