//! Favours: what others ask of one, and food for whoever is hungry (Amendment A-63).

use crate::customs::tempered;
use crate::schema::*;
use crate::think::*;
use crate::BiddingRules;

impl Think {
    /// Offer what this need asks for.
    pub(crate) fn weigh_favours(&self, w: &mut Weighing) {
        let Some(r) = self.rules.bidding else {
            return;
        };
        self.weigh_kindness(w, r);
        let mind = w.mind;
        // One's word weighs with one as honour does.
        let word = mind.dial(MOTIVE, MOTIVE_HONOR);
        for (asker, duty) in mind.view.read_about(mind.me, DUTY) {
            let Some([kind, of, agreed]) = duty.value.as_vec3() else {
                continue;
            };
            let age = self.clock.ms_at(w.tick) - self.clock.ms_at(duty.provenance.tick.min(w.tick));
            let lapsed = age > r.lasts_seconds.max(0) as u64 * 1000;
            // And some things go out of one's head, once one has been about something else for a while
            // (Amendment A-123).
            let soon = r.lasts_seconds.max(0) as u64 * 1000 / 4;
            if age >= soon && self.forgets(mind, asker, duty.provenance.tick) {
                continue;
            }
            if agreed <= 0 || lapsed || mind.shut.contains(&asker) || mind.knows_dead(asker) {
                continue;
            }
            // One's word is one's word, whoever has it; for one thought the world of, one does twice as
            // much as for one thought nothing of (Amendment A-81).
            let points = r.duty_points * (10_000 + agreed) / 20_000 * word / ORDINARY;
            let of = (of > 0).then(|| EntityId::from_raw(of as u64));
            match (kind, of) {
                (SAY_BRING, Some(what)) if !mind.gave_up_on(what) => {
                    self.offer(w, asker, REASON_ERRAND, points, Some(what));
                }
                (SAY_STRIKE, Some(whom))
                    if !mind.knows_dead(whom) && !mind.shut.contains(&whom) =>
                {
                    let points = tempered(points, mind.holds(TALE_STRUCK, whom));
                    self.offer(w, whom, REASON_BIDDING, points, Some(asker));
                }
                (SAY_FOLLOW, _) if mind.belief_entity(BELIEF_PLACE_OF, asker) == Some(w.here) => {
                    w.stay += points;
                    w.had_here += points;
                }
                (SAY_FOLLOW, _) => self.offer(w, asker, REASON_FOLLOW, points, None),
                _ => {}
            }
        }
    }

    /// Whether `mind` forgets what it said it would do for `asker` at `tick`: the worse its memory, the
    /// likelier; and nobody of ordinary memory does.
    fn forgets(&self, mind: &Mind, asker: EntityId, tick: u64) -> bool {
        let short = ORDINARY - mind.dial(STYLE, crate::schema::STYLE_MEMORY);
        let r = self.rules.nature.map_or(0, |r| r.forget_percent);
        // The same for the same promise, however often it is looked at.
        let this = mind.me.raw() ^ asker.raw().rotate_left(20) ^ tick.rotate_left(40);
        EntityId::from_raw(this).jitter(50) + 50 < r * short.max(0) / ORDINARY
    }

    /// To whoever said they were hungry, something to eat, if one has it or knows where it is and is
    /// not hungry oneself.
    fn weigh_kindness(&self, w: &mut Weighing, r: BiddingRules) {
        let mind = w.mind;
        let hunger = mind.own_level(FELT_HUNGER, self.clock, w.tick).unwrap_or(0);
        if hunger > self.rules.hungry_above {
            return;
        }
        let hungry: Vec<EntityId> = mind
            .view
            .read_about(mind.me, HEARD)
            .into_iter()
            .filter(|(_, f)| f.value.as_vec3().is_some_and(|[k, _, _]| k == SAY_HUNGRY))
            .filter(|(_, f)| {
                let then = self.clock.ms_at(f.provenance.tick.min(w.tick));
                self.clock.ms_at(w.tick) - then < self.rules.retry_seconds * 1000
            })
            .map(|(who, _)| who)
            .filter(|who| !mind.shut.contains(who) && !mind.gave_up_on(*who))
            .collect();
        if hungry.is_empty() {
            return;
        }
        let carried = mind.carried();
        let food = mind
            .view
            .read_about(mind.me, BELIEF_NUTRITION)
            .into_iter()
            .filter(|(_, f)| f.value.as_int().is_some_and(|n| n > 0))
            .filter_map(|(m, _)| {
                if carried.iter().any(|t| mind.made_only_of(*t, m)) {
                    return Some((0, m));
                }
                let (_, place) = self.source_of(mind, w.here, m, None, None)?;
                Some((w.effort_to(place)?, m))
            })
            .min();
        let Some((effort, food)) = food else {
            return;
        };
        let kind = mind.dial(MOTIVE, MOTIVE_KINDNESS) + mind.dial(MOTIVE, MOTIVE_COMPASSION);
        for who in hungry {
            let near = 5_000 + mind.fondness(who) - 2 * mind.feels(FELT_ANGER, who, self.clock);
            let points = r.kind_points * kind / (2 * ORDINARY) * near / 10_000;
            // Whom it is a credit to feed, one goes further to feed (Amendment A-134).
            let points = points * (10_000 + mind.holds(TALE_GAVE, who)) / 10_000 - effort;
            self.offer(w, who, REASON_KINDNESS, points, Some(food));
        }
    }
}
