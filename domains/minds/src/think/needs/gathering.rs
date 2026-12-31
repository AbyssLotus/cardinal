//! Gatherings (Amendment A-133): whether to go, when one's town comes together.

use crate::customs::{tempered, FEASTED};
use crate::schema::{FELT_GRIEF, FELT_SHAME, REASON_GATHER, TOWN_GATHERING, TOWN_GATHERS_AT};
use crate::think::*;

const FULL: i64 = 10_000;
/// [`TOWN_GATHERING`]: one of them has died — Society's.
const WAKE: i64 = 3;

impl Think {
    /// To where the town is gathered: the sociable for the company, others for whom it is about. Whoever
    /// is ashamed would sooner not be seen, and nobody goes to see someone they are angry with made much
    /// of.
    pub(crate) fn weigh_gathering(&self, w: &mut Weighing) {
        let Some(r) = self.rules.guests else {
            return;
        };
        let mind = w.mind;
        let on = mind.own(TOWN_GATHERING).and_then(|f| f.value.as_vec3());
        let (Some([kind, about, other]), Some(spot)) = (on, mind.own_entity(TOWN_GATHERS_AT))
        else {
            return;
        };
        let whom = [about, other]
            .into_iter()
            .filter(|who| *who > 0)
            .map(|who| EntityId::from_raw(who as u64));
        let whom: BTreeSet<EntityId> = whom.collect();
        let most = |of: &dyn Fn(EntityId) -> i64| whom.iter().map(|who| of(*who)).max();
        let near = match kind {
            WAKE => most(&|who| mind.feels(FELT_GRIEF, who, self.clock)),
            _ => most(&|who| mind.fondness(who)),
        };
        // One's own is not to be missed.
        let near = match whom.contains(&mind.me) {
            true => FULL,
            false => near.unwrap_or(0),
        };
        let cross = most(&|who| mind.feels(FELT_ANGER, who, self.clock)).unwrap_or(0);
        let shame = mind.own_level(FELT_SHAME, self.clock, w.tick).unwrap_or(0);
        let shy = self.rules.disgrace.map_or(0, |d| d.shy_percent);
        let company = w.weights.weigh(REASON_GATHER, r.go_points);
        let points = (company + r.near_points * near / FULL) * (FULL - cross) / FULL
            * (100 - shy * shame / FULL).max(0)
            / 100;
        // Nobody who holds to its mourning makes merry in it (Amendment A-134).
        let points = match kind {
            WAKE => points,
            _ => tempered(points, mind.holds(FEASTED, mind.me)),
        };
        if points < r.care_above {
            return;
        }
        if mind.at(spot) {
            w.stay += points;
            w.had_here += points;
            return;
        }
        let Some(place) = mind.place_of(spot) else {
            return;
        };
        if let Some(effort) = w.effort_to(place) {
            let go = Choice::new(spot, REASON_GATHER, points, effort, Some(place));
            w.options.push(go);
        }
    }
}
