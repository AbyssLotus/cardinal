//! Craving: a dose of what one depends on (Amendment A-13).

use crate::think::*;

impl Think {
    /// Offer what this need asks for.
    pub(crate) fn weigh_craving(&self, w: &mut Weighing) {
        let mind = w.mind;
        let here = w.here;
        let r = &self.rules;
        // Needs that arose, met by a dose: things believed made of the substance, wherever they
        // are believed to be — in hand, or in a place a way is known to (Amendment A-13).
        for (substance, felt) in mind.view.read_about(mind.me, FELT_NEED) {
            let urgency = felt.value.as_int().unwrap_or(0) - r.need_above;
            if urgency <= 0 || mind.belief_int(FELT_NEED_MET_BY, substance) != Some(MET_BY_DOSE) {
                continue;
            }
            let points = w.weights.weigh(REASON_DOSE, urgency * r.need_weight / 100);
            let mut things: Vec<EntityId> = mind
                .view
                .read_about(mind.me, BELIEF_MADE_OF)
                .into_iter()
                .filter(|(_, m)| m.value == Value::Entity(substance))
                .map(|(t, _)| t)
                .collect();
            things.dedup();
            for thing in things {
                if mind.gave_up_on(thing) || mind.others(thing) {
                    continue;
                }
                let Some(place) = mind.belief_entity(BELIEF_PLACE_OF, thing) else {
                    continue;
                };
                let Some(hops) = w.hops_to(place) else {
                    continue;
                };
                let choice =
                    Choice::new(thing, REASON_DOSE, points, r.hop_cost * hops, Some(place));
                w.options.push(choice.about(substance));
            }
            // And stores believed to hold it (Amendment A-50).
            for (store, hops) in self.stores_with(mind, here, |m| m == substance) {
                let place = mind.place_of(store);
                let choice = Choice::new(store, REASON_DOSE, points, r.hop_cost * hops, place);
                w.options.push(choice.about(substance));
            }
        }
    }
}
