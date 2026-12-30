//! Nursing (Amendment A-115): to go to someone who seemed ill, and look after them.

use crate::schema::{
    ACT_TEND, MOTIVE_COMPASSION, MOTIVE_KINDNESS, NURSED, REASON_NURSE, SEEMS_ILL,
};
use crate::think::*;

const FULL: i64 = 10_000;

impl Think {
    /// To someone one is fond of who seemed ill when one last saw them, every few hours.
    pub(crate) fn weigh_nursing(&self, w: &mut Weighing) {
        let Some(r) = self.rules.nursing else {
            return;
        };
        let mind = w.mind;
        for (who, seems) in mind.view.read_about(mind.me, SEEMS_ILL) {
            let ill = seems.value.as_int().unwrap_or(0);
            let fond = mind.fondness(who);
            let last = mind.view.read(FactKey::pair(mind.me, NURSED, who));
            let lately = last.is_some_and(|f| {
                self.ms_since(w.tick, f.provenance.tick) < r.again_hours.max(0) as u64 * 3_600_000
            });
            if lately
                || ill < r.ill_above
                || fond < r.fond_above
                || mind.feels(FELT_ANGER, who, self.clock) > fond
                || mind.gave_up_on(who)
                || mind.shut.contains(&who)
                || mind.knows_dead(who)
            {
                continue;
            }
            let kind = mind.dial(MOTIVE, MOTIVE_KINDNESS) + mind.dial(MOTIVE, MOTIVE_COMPASSION);
            let cares = (fond + ill) / 2;
            let points = r.go_points * cares / FULL * kind / (2 * ORDINARY);
            self.offer(w, who, REASON_NURSE, points, None);
        }
    }

    /// One is by whoever is ill, or too little to do for themself, and does what one can, `because` of what
    /// one believes of them.
    pub(crate) fn nurse(mind: &Mind, acts: &mut Acts, who: EntityId, because: FactType) {
        let now = Value::Int(acts.ctx.tick() as i64);
        acts.from = [Some(FactKey::pair(mind.me, because, who)), None];
        acts.set_about(ACT_TEND, who, now, "nursing");
        acts.set_about(NURSED, who, now, "nursing");
        Self::settle(acts, "arrived");
    }
}
