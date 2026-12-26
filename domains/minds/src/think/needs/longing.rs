//! Longing for a bonded one: being where they are (Amendment A-11).

use crate::think::*;

impl Think {
    /// Offer what this need asks for.
    pub(crate) fn weigh_longing(&self, w: &mut Weighing) {
        let mind = w.mind;
        let here = w.here;
        let r = &self.rules;
        // Needs that arose, met by presence: go where their object is believed to be
        // (Amendment A-11). Here already, staying meets them (Amendment A-51) — if they are here:
        // one does not wait about where one last saw them, nor go back there again and again
        // (Amendment A-68).
        for (object, felt) in mind.view.read_about(mind.me, FELT_NEED) {
            let urgency = felt.value.as_int().unwrap_or(0) - r.need_above;
            let met_by = mind.belief_int(FELT_NEED_MET_BY, object);
            let given_up = mind.gave_up_on(object);
            if urgency <= 0 || met_by != Some(MET_BY_PRESENCE) || given_up {
                continue;
            }
            let Some(place) = mind.belief_entity(BELIEF_PLACE_OF, object) else {
                continue; // it does not know where they are
            };
            let points = w.weights.weigh(REASON_NEED, urgency * r.need_weight / 100);
            if place == here {
                if Self::with(mind, object) {
                    w.stay += points;
                }
                continue;
            }
            let Some(route) = mind.route(here, place) else {
                continue;
            };
            w.presence
                .entry(place)
                .or_default()
                .push((REASON_NEED, points));
            let effort = r.hop_cost * route.len() as i64;
            w.options
                .push(Choice::new(place, REASON_NEED, points, effort, Some(place)));
        }
    }

    /// Whether the mind can see or hear `who`.
    fn with(mind: &Mind, who: EntityId) -> bool {
        [IN_SIGHT, IN_EARSHOT].iter().any(|sense| {
            let all = mind.view.read_all(FactKey::new(mind.me, *sense));
            all.iter().any(|f| f.value == Value::Entity(who))
        })
    }

    /// Come to `place` to be with someone who is not there after all: let it rest a while, unless
    /// one learns where they are.
    pub(crate) fn not_there(mind: &Mind, acts: &mut Acts, place: EntityId) {
        for (who, _) in mind.view.read_about(mind.me, FELT_NEED) {
            let thought = mind.belief_entity(BELIEF_PLACE_OF, who);
            if thought == Some(place) && !Self::with(mind, who) {
                acts.give_up_on(who);
            }
        }
    }
}
