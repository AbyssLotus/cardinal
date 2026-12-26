//! Longing for a bonded one: being where they are (Amendment A-11).

use crate::think::*;

impl Think {
    /// Offer what this need asks for.
    pub(crate) fn weigh_longing(&self, w: &mut Weighing) {
        let mind = w.mind;
        let here = w.here;
        let r = &self.rules;
        // Needs that arose, met by presence: go where their object is believed to be
        // (Amendment A-11). Believed here already, staying meets them (Amendment A-51).
        for (object, felt) in mind.view.read_about(mind.me, FELT_NEED) {
            let urgency = felt.value.as_int().unwrap_or(0) - r.need_above;
            let met_by = mind.belief_int(FELT_NEED_MET_BY, object);
            if urgency <= 0 || met_by != Some(MET_BY_PRESENCE) {
                continue;
            }
            let Some(place) = mind.belief_entity(BELIEF_PLACE_OF, object) else {
                continue; // it does not know where they are
            };
            let points = w.weights.weigh(REASON_NEED, urgency * r.need_weight / 100);
            if place == here {
                w.stay += points;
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
}
