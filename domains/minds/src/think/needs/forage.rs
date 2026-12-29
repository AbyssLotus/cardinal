//! Foraging: hungry, and knowing of nothing to eat, one goes to look, or to ask (Amendment A-61).

use crate::think::*;

/// How many steps away one goes looking.
const AFIELD: i64 = 12;

impl Think {
    /// Offer what this need asks for, once hunger has offered what it knows of.
    pub(crate) fn weigh_forage(&self, w: &mut Weighing) {
        let mind = w.mind;
        let r = &self.rules;
        let hunger = mind.own_level(FELT_HUNGER, self.clock, w.tick).unwrap_or(0);
        let points = w.weights.weigh(
            REASON_HUNGER,
            urgency(hunger, r.urgency_doubling, r.urgency_points),
        );
        // A bush that may have grown again since, or a crumb, is not food one knows of.
        let known = w
            .options
            .iter()
            .any(|o| o.reason == REASON_HUNGER && 4 * o.score > points);
        if hunger <= r.hungry_above || known {
            return;
        }
        // In company, one asks first, and waits a little for an answer.
        if let Some(gap) = r.speech.map(|s| s.gap_seconds.max(0) as u64) {
            let since = mind.own(ASKED).map(|f| {
                self.clock.ms_at(w.tick) - self.clock.ms_at(f.provenance.tick.min(w.tick))
            });
            let company = !mind
                .view
                .read_all(FactKey::new(mind.me, IN_EARSHOT))
                .is_empty();
            if company && since.map_or(true, |s| s < 2_000 * gap || s > 1_000 * r.retry_seconds) {
                w.stay += points;
                return;
            }
        }
        // Whoever one knows might know, wherever one last knew them to be.
        let mut ask: BTreeMap<EntityId, i64> = BTreeMap::new();
        for (who, _) in mind.view.read_about(mind.me, AFFECTION) {
            let at = mind.view.read(FactKey::pair(mind.me, BELIEF_PLACE_OF, who));
            if let Some((Value::Entity(place), seen)) = at.map(|f| (f.value, f.provenance.tick)) {
                let there = ask.entry(place).or_default();
                *there = (*there).max(self.trust(w.tick, seen));
            }
        }
        // A place is worth a look the longer ago one last looked: things grow, and are brought.
        for (place, _) in mind.near(w.here, AFIELD) {
            let last = [BELIEF_WARMTH_OF, GAVE_UP_ON]
                .into_iter()
                .filter_map(|fact| mind.view.read(FactKey::pair(mind.me, fact, place)))
                .map(|f| f.provenance.tick)
                .max();
            let changed = last.map_or(10_000, |t| 10_000 - self.trust(w.tick, t));
            let hope = changed.max(ask.get(&place).copied().unwrap_or(0));
            let points = points * hope / 10_000;
            if points > 0 {
                let effort = mind.effort_to(place).unwrap_or(0);
                w.options.push(Choice::new(
                    place,
                    REASON_FORAGE,
                    points,
                    effort,
                    Some(place),
                ));
            }
        }
    }
}
