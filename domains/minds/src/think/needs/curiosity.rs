//! Curiosity: places one knows a way to and has never stood in (Amendment A-19).

use crate::think::*;

impl Think {
    /// Offer what this need asks for.
    pub(crate) fn weigh_curiosity(&self, w: &mut Weighing) {
        let mind = w.mind;
        let here = w.here;
        let r = &self.rules;
        // Curiosity (Amendment A-19): places it knows a way to and has never stood in — it has no
        // feel of their air.
        let curiosity = mind.own_int(CURIOSITY).unwrap_or(0);
        if curiosity > 0 {
            let mut unseen: Vec<EntityId> = mind
                .view
                .read_about(mind.me, BELIEF_LEADS_TO)
                .into_iter()
                .filter_map(|(_, f)| match f.value {
                    Value::Entity(place) => Some(place),
                    _ => None,
                })
                .filter(|p| *p != here && mind.belief_int(BELIEF_WARMTH_OF, *p).is_none())
                .collect();
            unseen.sort_unstable();
            unseen.dedup();
            let points = w.weights.weigh(REASON_CURIOSITY, curiosity);
            for place in unseen {
                if let Some(route) = mind.route(here, place) {
                    let effort = r.hop_cost * route.len() as i64;
                    w.options.push(Choice::new(
                        place,
                        REASON_CURIOSITY,
                        points,
                        effort,
                        Some(place),
                    ));
                }
            }
        }
    }
}
