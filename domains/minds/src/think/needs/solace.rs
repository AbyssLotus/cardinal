//! Solace: keeping the dead company (Amendment A-102), and going to a friend who is low (Amendment
//! A-103).

use crate::schema::{
    FELT_GRIEF, MOTIVE_COMPASSION, MOTIVE_KINDNESS, MOURNED, REASON_COMFORT, REASON_MOURN, SEEMS,
    TALE_COMFORTED,
};
use crate::think::*;

const FULL: i64 = 10_000;
const DAY_MS: u64 = 86_400_000;

impl Think {
    pub(crate) fn ms_since(&self, tick: u64, then: u64) -> u64 {
        let now = self.clock.ms_at(tick);
        now.saturating_sub(self.clock.ms_at(then))
    }

    /// To where someone one grieves for lies, once a day, and to stay with them a while.
    pub(crate) fn weigh_mourning(&self, w: &mut Weighing) {
        let Some(r) = self.rules.mourning else {
            return;
        };
        let mind = w.mind;
        for (dead, _) in mind.view.read_about(mind.me, FELT_GRIEF) {
            let grief = mind.feels(FELT_GRIEF, dead, self.clock);
            // One may grieve for someone who only left one (Amendment A-111).
            if grief < r.mourn_above || !mind.knows_dead(dead) {
                continue;
            }
            let points = r.mourn_points * grief / FULL;
            let last = mind.view.read(FactKey::pair(mind.me, MOURNED, dead));
            let last = last.map(|f| self.ms_since(w.tick, f.provenance.tick));
            let at = mind.belief_entity(BELIEF_PLACE_OF, dead);
            if last.is_some_and(|ms| ms < r.vigil_seconds.max(0) as u64 * 1000) {
                if at == Some(w.here) {
                    w.stay += points;
                }
                continue;
            }
            if last.is_some_and(|ms| ms < DAY_MS) || mind.gave_up_on(dead) {
                continue;
            }
            self.offer(w, dead, REASON_MOURN, points, None);
        }
    }

    /// One stands by the dead: one stays a while, and it is done for the day.
    pub(crate) fn keep_vigil(mind: &Mind, acts: &mut Acts, dead: EntityId) {
        let now = Value::Int(acts.ctx.tick() as i64);
        acts.from = [Some(FactKey::pair(mind.me, FELT_GRIEF, dead)), None];
        acts.set_about(MOURNED, dead, now, "keeps_vigil");
        Self::settle(acts, "arrived");
    }

    /// To a friend who seemed low when one last saw them, to say a kind word: whoever is kind, or
    /// feels for others, and has not done so today.
    pub(crate) fn weigh_comfort(&self, w: &mut Weighing) {
        let Some(r) = self.rules.comfort else {
            return;
        };
        let mind = w.mind;
        for (who, seems) in mind.view.read_about(mind.me, SEEMS) {
            let low = seems.value.as_int().unwrap_or(0) <= -r.low_below;
            let fond = mind.fondness(who);
            if !low
                || fond < r.fond_above
                || mind.feels(FELT_ANGER, who, self.clock) > 0
                || Self::with(mind, who)
                || mind.gave_up_on(who)
                || mind.shut.contains(&who)
                || mind.knows_dead(who)
                || self.comforted_today(mind, who, w.tick)
            {
                continue;
            }
            let kind = mind.dial(MOTIVE, MOTIVE_KINDNESS) + mind.dial(MOTIVE, MOTIVE_COMPASSION);
            let points = r.go_points * fond / FULL * kind / (2 * ORDINARY);
            self.offer(w, who, REASON_COMFORT, points, None);
        }
    }

    fn comforted_today(&self, mind: &Mind, who: EntityId, tick: u64) -> bool {
        let mut tales = mind.view.read_about(mind.me, TALE).into_iter();
        tales.any(|(t, f)| {
            let is = |fact, v| mind.view.read(FactKey::new(t, fact)).map(|f| f.value) == Some(v);
            is(TALE_KIND, Value::Int(TALE_COMFORTED))
                && is(TALE_BY, Value::Entity(mind.me))
                && is(TALE_TO, Value::Entity(who))
                && self.ms_since(tick, f.provenance.tick) < DAY_MS
        })
    }
}
