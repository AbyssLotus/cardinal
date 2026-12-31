//! Bearing: how one's mood and one's pride come out in what one says (Amendments A-101, A-104), and a
//! kind word for a friend who is low (Amendment A-103).

use super::*;

impl Speaker<'_> {
    fn mood(&self) -> i64 {
        let mood = self.own(FELT_MOOD).and_then(|f| f.value.as_int());
        mood.unwrap_or(0).clamp(-FULL, FULL)
    }
    fn shame(&self) -> i64 {
        self.level(self.own(FELT_SHAME))
    }
    /// What it makes of the kind of person `of` is.
    pub(super) fn respect(&self, of: EntityId) -> i64 {
        let held = self.about(RESPECT, of).and_then(|f| f.value.as_int());
        held.unwrap_or(0)
    }
    /// Where it thinks `of`'s dial `which` stands (Amendment A-125): as anyone's, if it has no idea.
    pub(super) fn thinks(&self, of: EntityId, which: i64) -> i64 {
        let held = self.view.read_all(FactKey::pair(self.me, IMPRESSION, of));
        let mut held = held.into_iter().filter_map(|f| f.value.as_vec3());
        held.find(|[w, _, _]| *w == which)
            .map_or(ORDINARY, |[_, dial, _]| dial)
    }
    /// How far it can be relied on not to lie: its honour, and how plain-spoken it is (Amendment A-123).
    pub(super) fn honesty(&self) -> i64 {
        let both = self.dial(MOTIVE, MOTIVE_HONOR) + self.dial(STYLE, STYLE_CANDOUR);
        (both - ORDINARY).clamp(0, 2 * ORDINARY)
    }
    /// Whether it tells people that it was cast out of a town (Amendment A-138).
    pub(super) fn owns_up(&self) -> bool {
        let taken = self.own(EXILED).and_then(|f| f.value.as_vec3());
        let humbled = matches!(taken, Some([crate::road::HUMBLED, _, _]));
        humbled || self.honesty() >= ORDINARY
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

    /// How much readier `s` is than most to do as anyone would have it, for not being able to say no;
    /// below nothing, for being stubborn (Amendment A-123).
    pub(super) fn soft(&self, s: &Speaker) -> i64 {
        let r = self.bearing.nature.map_or(0, |r| r.yielding);
        r * (ORDINARY - s.dial(STYLE, STYLE_FIRMNESS)) / ORDINARY
    }

    /// Whether `s` would sooner say it will than own that it does not know how.
    pub(super) fn says_yes_to_anything(&self, s: &Speaker) -> bool {
        let soft = ORDINARY - s.dial(STYLE, STYLE_FIRMNESS);
        self.bearing
            .nature
            .is_some_and(|r| r.cannot_say_no > 0 && soft >= r.cannot_say_no)
    }

    /// How readily `s` tells what others did, in percent (Amendment A-123).
    pub(super) fn chatter(&self, s: &Speaker) -> i64 {
        (2 * ORDINARY - s.dial(STYLE, STYLE_DISCRETION)) * 100 / ORDINARY
    }

    /// And to how many.
    pub(super) fn tells(&self, s: &Speaker) -> i64 {
        let loose = 3 * ORDINARY - s.dial(STYLE, STYLE_DISCRETION);
        self.rules.tell_times * loose / (2 * ORDINARY)
    }

    /// How much more, or less, `s` would do for anyone, for the mood it is in.
    pub(super) fn willing(&self, s: &Speaker) -> i64 {
        let r = self.bearing.spirits.map_or(0, |r| r.willing);
        r * s.mood() / FULL
    }

    /// What `s`'s opinion of `of` adds to what it would do for them.
    pub(super) fn looks_up_to(&self, s: &Speaker, of: EntityId) -> i64 {
        let r = self.bearing.esteem.map_or(0, |r| r.willing_percent);
        s.respect(of) * r / 100
    }

    /// How much `s`'s shame leaves it at ease with people, in percent.
    pub(super) fn at_ease(&self, s: &Speaker) -> i64 {
        let r = self.bearing.disgrace.map_or(0, |r| r.shy_percent);
        (100 - r * s.shame() / FULL).max(0)
    }

    /// How many more points of honour it takes, for its shame, to keep `s` from laying what it did on
    /// someone else.
    pub(super) fn cornered(&self, s: &Speaker) -> i64 {
        self.bearing.disgrace.map_or(0, |r| r.cornered) * s.shame() / FULL
    }

    /// How much readier `s` is for whatever brings it nearer to what it wants of its life, that being
    /// `kind` (Amendment A-113).
    pub(super) fn eager(&self, s: &Speaker, kind: i64) -> i64 {
        let wants = s.own(AMBITION).and_then(|f| f.value.as_vec3());
        let much = self.bearing.ambitions.map_or(0, |r| r.eager);
        match wants {
            Some([want, _, _]) if want == kind => much * s.level(s.own(YEARNING)) / FULL,
            _ => 0,
        }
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
