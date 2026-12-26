//! Hunger: food in hand, in reach, growing, or stored (Amendments A-16, A-50, A-52).

use crate::think::*;

/// What paying all one has weighs, in points.
const COIN_POINTS: i64 = 200;

impl Think {
    /// Offer what this need asks for.
    pub(crate) fn weigh_hunger(&self, w: &mut Weighing) {
        let mind = w.mind;
        let here = w.here;
        let tick = w.tick;
        let r = &self.rules;
        // Hunger (Amendment A-16): food believed in hand or somewhere a way is known to, and
        // trees believed to bear it. Felt from the hungry line; each is worth what eating it would
        // relieve — the urgency of the hunger now less that of the hunger left after, less a point
        // a percent of it that would go to waste (Amendment A-52).
        let hunger = mind.own_level(FELT_HUNGER, self.clock, tick).unwrap_or(0);
        if hunger <= r.hungry_above {
            return;
        }
        let feeds = |m: EntityId| mind.belief_int(BELIEF_NUTRITION, m).is_some_and(|n| n > 0);
        let fed_by = |target: EntityId| {
            let material = mind.belief_entity(BELIEF_YIELDS, target).or_else(|| {
                mind.view
                    .read_all(FactKey::pair(mind.me, BELIEF_MADE_OF, target))
                    .into_iter()
                    .find_map(|m| match m.value {
                        Value::Entity(m) if feeds(m) => Some(m),
                        _ => None,
                    })
            });
            material
                .and_then(|m| mind.belief_int(BELIEF_NUTRITION, m))
                .unwrap_or(0)
        };
        let mut food: Vec<EntityId> = mind
            .view
            .read_about(mind.me, BELIEF_MADE_OF)
            .into_iter()
            .filter(|(_, m)| matches!(m.value, Value::Entity(m) if feeds(m)))
            .map(|(t, _)| t)
            .collect();
        food.dedup();
        // Trees and patches: those believed to bear, and those last seen bare — they may have
        // grown again since, worth checking as far as that old sighting has faded.
        let trees = mind
            .view
            .read_about(mind.me, BELIEF_YIELDS)
            .into_iter()
            .filter(|(_, m)| matches!(m.value, Value::Entity(m) if feeds(m)))
            .map(|(d, _)| d);
        for target in food.into_iter().chain(trees) {
            let doubt =
                if mind.belief_entity(BELIEF_YIELDS, target).is_some() && !mind.bears(target) {
                    10_000 - self.trust(tick, mind.bears_seen(target))
                } else {
                    10_000
                };
            // What is someone else's costs a mind its scruples (Amendment A-62).
            let theirs = mind.others(target);
            let scruple = if theirs {
                self.theft(mind, target)
            } else {
                Some(0)
            };
            let (false, Some(scruple)) = (mind.gave_up_on(target), scruple) else {
                continue;
            };
            let Some(place) = mind.belief_entity(BELIEF_PLACE_OF, target) else {
                continue;
            };
            let Some(hops) = w.hops_to(place) else {
                continue;
            };
            // How many there are to eat: a thing is one; a tree or a patch, what it bears.
            let units = mind
                .loose(target)
                .max(mind.belief_int(BELIEF_STOCK, target))
                .unwrap_or(1);
            let worth = self.relief(hunger, fed_by(target), units) * doubt / 10_000;
            let points = w.weights.weigh(REASON_HUNGER, worth);
            let effort = r.hop_cost * hops + scruple;
            w.options.push(Choice::new(
                target,
                REASON_HUNGER,
                points,
                effort,
                Some(place),
            ));
        }
        // Stores believed to hold food, by the food in each that would do most good
        // (Amendments A-50, A-52).
        for (store, hops) in self.stores_with(mind, here, feeds) {
            let best = mind
                .held(store)
                .into_iter()
                .filter(|(_, n, _)| *n > 0)
                .filter_map(|(m, n, _)| Some((mind.belief_int(BELIEF_NUTRITION, m)?, n)))
                .map(|(fed, units)| self.relief(hunger, fed, units))
                .max()
                .unwrap_or(0);
            let points = w.weights.weigh(REASON_HUNGER, best);
            let place = mind.place_of(store);
            // What it costs weighs the more, the less one has (Amendment A-64).
            let price = mind
                .held(store)
                .into_iter()
                .filter_map(|(m, _, _)| mind.price(store, m).filter(|_| feeds(m)))
                .min()
                .unwrap_or(0);
            let dear = COIN_POINTS * price / (mind.coin() + 1);
            let effort = r.hop_cost * hops + dear;
            w.options
                .push(Choice::new(store, REASON_HUNGER, points, effort, place));
        }
        // Food in a store one cannot pay at, or that sells nothing, one can still take (Amendment
        // A-64): at the cost of one's scruples.
        if self.rules.regard.is_none() {
            return;
        }
        for (store, m, units) in mind.stores() {
            if units <= 0 || !feeds(m) || mind.open_to(store, m) || mind.gave_up_on(store) {
                continue;
            }
            let hops = mind.place_of(store).and_then(|p| w.hops_to(p));
            let (Some(hops), Some(scruple)) = (hops, self.theft(mind, store)) else {
                continue;
            };
            let fed = mind.belief_int(BELIEF_NUTRITION, m).unwrap_or(0);
            let points = w
                .weights
                .weigh(REASON_HUNGER, self.relief(hunger, fed, units));
            let effort = r.hop_cost * hops + scruple;
            let place = mind.place_of(store);
            w.options
                .push(Choice::new(store, REASON_HUNGER, points, effort, place));
        }
    }

    /// What a meal from a source of `units` things, each easing `fed` of hunger, is worth at
    /// `hunger` (Amendment A-52): as many as the hunger takes, one at least, as many as there are —
    /// the urgency they relieve, less what any part that would go to waste would relieve later:
    /// what the body cannot keep past being full is food not there when it is needed.
    pub(crate) fn relief(&self, hunger: i64, fed: i64, units: i64) -> i64 {
        let r = &self.rules;
        let eaten = fed * (hunger / fed.max(1)).clamp(1, units.max(1));
        let now = urgency(hunger, r.urgency_doubling, r.urgency_points);
        let after = urgency(hunger - eaten, r.urgency_doubling, r.urgency_points);
        let lost = eaten - hunger - r.satiety_reserve.max(0);
        let waste = urgency(lost, r.urgency_doubling, r.urgency_points);
        now - after - waste
    }
}
