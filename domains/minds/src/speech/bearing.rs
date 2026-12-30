//! Bearing: how one's mood and one's pride come out in what one says (Amendments A-101, A-104), and a
//! kind word for a friend who is low (Amendment A-103).

use super::*;

impl Speaker<'_> {
    fn mood(&self) -> i64 {
        let mood = self.own(FELT_MOOD).and_then(|f| f.value.as_int());
        mood.unwrap_or(0).clamp(-FULL, FULL)
    }
    fn pride(&self) -> i64 {
        self.level(self.own(FELT_PRIDE))
    }
}

impl Speech {
    /// How much `s`'s mood does to its temper, in percent: the lower, the shorter.
    pub(super) fn temper(&self, s: &Speaker) -> i64 {
        let r = self.bearing.spirits.map_or(0, |r| r.temper_percent);
        (100 - r * s.mood() / FULL).max(0)
    }

    /// How much more, or less, `s` would do for anyone, for the mood it is in.
    pub(super) fn willing(&self, s: &Speaker) -> i64 {
        let r = self.bearing.spirits.map_or(0, |r| r.willing);
        r * s.mood() / FULL
    }

    /// How ready its pride leaves `s` to say it is sorry, in percent.
    pub(super) fn contrite(&self, s: &Speaker) -> i64 {
        let r = self.bearing.pride.map_or(0, |r| r.stubborn_percent);
        (100 - r * s.pride() / FULL).max(0)
    }

    /// How glad its pride makes `s` to tell of the good it did, in percent.
    pub(super) fn boast(&self, s: &Speaker) -> i64 {
        100 + self.bearing.pride.map_or(0, |r| r.boast_percent) * s.pride() / FULL
    }

    /// How hungry `s` must be to ask anyone for food.
    pub(super) fn asks_above(&self, s: &Speaker) -> i64 {
        let r = self.bearing.pride.map_or(0, |r| r.ask_percent);
        self.hungry_above + (FULL - self.hungry_above) * r * s.pride() / FULL / 100
    }

    /// A kind word to `to`, if they seem low, and `s` is fond of them, has nothing against them, and
    /// has not lately had one for them.
    pub(super) fn comfort(&self, s: &Speaker, to: EntityId) -> Option<Saying> {
        let r = self.bearing.comfort?;
        let seems = s.about(SEEMS, to)?.value.as_int()?;
        let fond = s.fond(to);
        if seems > -r.low_below
            || fond < r.fond_above
            || s.feels(FELT_ANGER, to) > 0
            || Self::lately(s, TALE_COMFORTED, to)
        {
            return None;
        }
        let kind = s.dial(MOTIVE, MOTIVE_KINDNESS) + s.dial(MOTIVE, MOTIVE_COMPASSION);
        Some(Saying {
            worth: r.say_points * fond / FULL * kind / (2 * ORDINARY),
            to,
            kind: SAY_COMFORT,
            of: None,
            laid_on: None,
        })
    }
}
