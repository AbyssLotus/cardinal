//! Safety (Amendment A-57): getting away from what hurts, and keeping away from where it did.
//!
//! A mind feels heat on its body, and knows how dangerous it found each place. Heat from one fire is
//! backed away from, in the place one is; a place full of smoke, or on fire, is left for one that is
//! not. What a mind bears before it minds grows with its boldness, and how much it minds with its
//! caution.

use crate::schema::FELT_FEAR;
use crate::think::*;

impl Think {
    /// How alarmed the mind is by `how` much heat or danger, in points: nothing for what it bears,
    /// doubling every so far past that.
    fn alarm(&self, w: &Weighing, r: &crate::SafetyRules, how: i64) -> i64 {
        let bears = r.bear * w.mind.dial(STYLE, STYLE_BOLDNESS) / ORDINARY;
        w.weights.weigh(
            REASON_SAFETY,
            urgency(how - bears, r.alarm_doubling, r.alarm_points),
        )
    }

    /// How dangerous the mind believes `place` is now, for what it is like there or for who it believes
    /// is there (Amendment A-87): less sure of it the longer ago it saw.
    fn peril(&self, w: &Weighing, place: EntityId) -> i64 {
        let mind = w.mind;
        let feared = mind.view.read_about(mind.me, FELT_FEAR).into_iter();
        let feared = feared.filter_map(|(who, _)| {
            let at = mind
                .view
                .read(FactKey::pair(mind.me, BELIEF_PLACE_OF, who))?;
            // The angry stand their ground: only what fear is left past it counts.
            let anger = mind.feels(FELT_ANGER, who, self.clock);
            let anger = anger * mind.dial(MOTIVE, MOTIVE_VENGEANCE) / ORDINARY;
            let fear = (mind.feels(FELT_FEAR, who, self.clock) - anger).max(0);
            (at.value == Value::Entity(place) && !mind.knows_dead(who))
                .then(|| fear * self.trust(w.tick, at.provenance.tick) / 10_000)
        });
        let of_whom = feared.max().unwrap_or(0);
        let of_what = w
            .mind
            .view
            .read(FactKey::pair(w.mind.me, BELIEF_PERIL_OF, place))
            .and_then(|f| Some(f.value.as_int()? * self.trust(w.tick, f.provenance.tick) / 10_000))
            .unwrap_or(0);
        of_what.max(of_whom)
    }

    /// Offer what this need asks for.
    pub(crate) fn weigh_safety(&self, w: &mut Weighing) {
        let Some(r) = self.rules.safety else {
            return;
        };
        let mind = w.mind;
        let here = w.here;
        let heat = self.alarm(w, &r, mind.own_int(FELT_HEAT).unwrap_or(0));
        let fire = mind.own_entity(FELT_HEAT_FROM);
        // Back away from the fire that burns one, unless that has been tried and does not do.
        let backing = fire.filter(|f| heat > 0 && *f != here && !mind.gave_up_on(*f));
        if let Some(fire) = backing {
            w.options
                .push(Choice::new(fire, REASON_SAFETY, heat, 0, None).about(fire));
        }
        // Leave: for the nearest place believed less dangerous.
        let mut alarm = self.alarm(w, &r, self.peril(w, here));
        if backing.is_none() {
            alarm = alarm.max(heat);
        }
        if alarm > 0 {
            for (place, _) in mind.near(here, r.flee_hops) {
                let gain = alarm - self.alarm(w, &r, self.peril(w, place));
                let effort = mind.effort_to(place).unwrap_or(0);
                if gain > effort {
                    w.options
                        .push(Choice::new(place, REASON_SAFETY, gain, effort, Some(place)));
                }
            }
        }
    }

    /// Count the danger of where each choice happens against it.
    pub(crate) fn weigh_danger(&self, w: &mut Weighing) {
        let Some(r) = self.rules.safety else {
            return;
        };
        let mut options = std::mem::take(&mut w.options);
        for o in &mut options {
            if o.reason == REASON_SAFETY {
                continue;
            }
            let Some(place) = o.place.or_else(|| w.mind.place_of(o.target)) else {
                continue;
            };
            let danger = self.alarm(w, &r, self.peril(w, place));
            if danger > 0 {
                o.parts.push((REASON_SAFETY, -danger));
                o.rescore();
            }
        }
        w.options = options;
    }

    /// Back away from `fire`: far enough, or as far as one can (Amendment A-57).
    pub(crate) fn back_off(&self, acts: &mut Acts, fire: EntityId, speed: i64) {
        let Some(r) = self.rules.safety else {
            return;
        };
        acts.set(STEP, Value::Int(STEP_BACK_OFF), "backing_off");
        acts.set(TRAVEL_TO, Value::Entity(fire), "backing_off");
        acts.push(
            TRAVEL_CLEAR,
            Change::Set(Value::Int(r.clear_cm)),
            "backing_off",
        );
        acts.set(TRAVEL_SPEED, Value::Int(speed), "backing_off");
    }

    /// Carry on getting away.
    pub(crate) fn keep_safe(
        &self,
        mind: &Mind,
        acts: &mut Acts,
        here: EntityId,
        goal: EntityId,
        tick: u64,
        speed: i64,
    ) {
        if mind.own_int(STEP) != Some(STEP_BACK_OFF) {
            self.travel_toward(mind, acts, here, goal, tick, speed);
            return;
        }
        let since = mind.own(STEP).map_or(0, |f| f.provenance.tick);
        if tick >= since + SETTLE_TICKS && mind.own_entity(GOING_TO).is_none() {
            // As far from it as one can be here, and it burns one still.
            acts.give_up_on(goal);
            Self::settle(acts, "no_farther");
        }
    }
}
