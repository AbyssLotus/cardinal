//! A post: something to do that nobody is doing (Amendment A-65). Wanted by whoever has none, the
//! more the less they have to live on; and by whoever's own leaves them idle.

use crate::think::*;

impl Think {
    /// Offer what this need asks for.
    pub(crate) fn weigh_post(&self, w: &mut Weighing) {
        let Some(r) = self.rules.posts else {
            return;
        };
        let mind = w.mind;
        let open = mind.view.read_about(mind.me, OPEN_POST);
        // Nor is a post for a child (Amendment A-117).
        if open.is_empty() || mind.own(crate::schema::FELT_YOUTH).is_some() {
            return;
        }
        let restless = mind
            .own_level(crate::schema::FELT_RESTLESSNESS, self.clock, w.tick)
            .unwrap_or(0);
        // Who belongs somewhere has a post there; and a person who belongs nowhere may come to, by
        // taking one (Amendment A-68).
        let person = mind.own(crate::schema::TEMPERAMENT).is_some();
        if !person && mind.own_entity(crate::schema::FELT_TOWN).is_none() {
            return;
        }
        let mine = mind.own_entity(WORK_ROLE);
        if mine.is_some() {
            let since = mind.own(WORK_ROLE).map_or(0, |f| f.provenance.tick);
            let held = self.clock.ms_at(w.tick) - self.clock.ms_at(since.min(w.tick));
            // One held from the start has been held long enough.
            let new = since > 0 && held < r.settle_days.max(0) as u64 * 86_400_000;
            if restless < r.restless_above || new {
                return;
            }
        }
        let poor = mind.coin() < r.poor_below;
        let worth = r.post_points * if poor { 2 } else { 1 };
        for (job, store) in open {
            let Value::Entity(store) = store.value else {
                continue;
            };
            if Some(job) == mine || mind.gave_up_on(job) {
                continue;
            }
            let Some(place) = mind.place_of(store) else {
                continue;
            };
            let Some(effort) = w.effort_to(place) else {
                continue;
            };
            let points = w.weights.weigh(REASON_POST, worth);
            w.options
                .push(Choice::new(job, REASON_POST, points, effort, Some(place)));
        }
    }

    /// Go to where the post `job` is worked for, and take it up.
    pub(crate) fn take_post(
        &self,
        mind: &Mind,
        acts: &mut Acts,
        here: EntityId,
        job: EntityId,
        tick: u64,
        speed: i64,
    ) {
        let store = mind.belief_entity(OPEN_POST, job);
        let Some(place) = store.and_then(|s| mind.place_of(s)) else {
            Self::settle(acts, "no_longer_open");
            return;
        };
        if place != here {
            self.travel_toward(mind, acts, here, place, tick, speed);
            return;
        }
        acts.set(ACT_TAKE_POST, Value::Entity(job), "taking_up_a_post");
        // If someone was quicker, there will be others.
        acts.give_up_on(job);
        Self::settle(acts, "asked_for_it");
    }
}
