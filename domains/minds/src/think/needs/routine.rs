//! Habit: where the hour says this mind belongs.

use crate::think::*;

impl Think {
    /// Offer what this need asks for.
    pub(crate) fn weigh_routine(&self, w: &mut Weighing) {
        let mind = w.mind;
        let here = w.here;
        let tick = w.tick;
        let r = &self.rules;
        // Routines: where the world says this mind belongs at this hour.
        let time_of_day = (self.clock.ms_at(tick) % self.day_ms / 1000) as i64;
        for (target, routine) in mind.view.read_about(mind.me, ROUTINE) {
            let Some([from, to, _]) = routine.value.as_vec3() else {
                continue;
            };
            if !in_window(time_of_day, from, to) {
                continue;
            }
            let points = w.weights.weigh(REASON_ROUTINE, r.routine_value);
            if mind.at(target) {
                w.stay = w.stay.max(points);
                continue;
            }
            let Some(place) = mind.place_of(target) else {
                continue;
            };
            let Some(route) = mind.route(here, place) else {
                continue;
            };
            if place == target {
                w.presence
                    .entry(place)
                    .or_default()
                    .push((REASON_ROUTINE, points));
            }
            let effort = r.hop_cost * route.len() as i64;
            w.options.push(Choice::new(
                target,
                REASON_ROUTINE,
                points,
                effort,
                Some(place),
            ));
        }
    }
}
