//! Warmth: a place remembered warmer than here. Met by being somewhere, it counts for whatever else
//! takes the mind there too.

use crate::think::*;

impl Think {
    /// Offer what this need asks for.
    pub(crate) fn weigh_warmth(&self, w: &mut Weighing) {
        let mind = w.mind;
        let here = w.here;
        let tick = w.tick;
        let r = &self.rules;
        // Warmth: the colder it feels, the more a place remembered warmer than here is worth — a
        // little cold borne, much not: its urgency doubles every so far below the line (Amendment
        // A-52).
        if w.cold > 0 {
            for (place, felt) in mind.view.read_about(mind.me, BELIEF_WARMTH_OF) {
                let (Some(warm), true) = (felt.value.as_int(), place != here) else {
                    continue;
                };
                let gain = warm - w.air_here.unwrap_or(warm);
                let Some(route) = mind.route(here, place) else {
                    continue;
                };
                if gain <= 0 {
                    continue;
                }
                let worth = w.chill as i128 * gain as i128 / 100
                    * self.trust(tick, felt.provenance.tick) as i128
                    / 10_000;
                let points = w.weights.weigh(REASON_WARMTH, worth as i64);
                w.presence
                    .entry(place)
                    .or_default()
                    .push((REASON_WARMTH, points));
                let effort = r.hop_cost * route.len() as i64;
                if points > effort {
                    w.options.push(Choice::new(
                        place,
                        REASON_WARMTH,
                        points,
                        effort,
                        Some(place),
                    ));
                }
            }
        }
    }
}
