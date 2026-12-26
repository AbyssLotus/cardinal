//! Upkeep: mending what is one's own (Amendment A-45).

use crate::think::*;

impl Think {
    /// Offer what this need asks for.
    pub(crate) fn weigh_upkeep(&self, w: &mut Weighing) {
        let mind = w.mind;
        let here = w.here;
        let r = &self.rules;
        // Repair (Amendment A-45): what is the mind's own, or its household's — or its home itself
        // — that it believes worn or damaged enough to be worth mending (Amendment A-46), or is
        // mending already and not yet whole, and can reach. Worth half the world's value at the
        // least damage worth mending, rising to all of it at twice that (Amendment A-51).
        let home = mind.own_entity(HOME);
        let mending = (mind.own_int(REASON) == Some(REASON_REPAIR))
            .then(|| mind.own_entity(GOAL))
            .flatten();
        let threshold = (10_000 - r.repair_below).max(1);
        for (thing, whole) in mind.view.read_about(mind.me, BELIEF_INTEGRITY) {
            let below = if mending == Some(thing) {
                10_000
            } else {
                r.repair_below
            };
            let Some(whole) = whole.value.as_int() else {
                continue;
            };
            let owner = mind.belief_entity(BELIEF_OWNER, thing);
            let ours =
                Some(thing) == home || owner == Some(mind.me) || (owner.is_some() && owner == home);
            // Given up for want of a tool or the stuff, it is taken up again once both are to be
            // had (Amendment A-47): a woodpile stacked since, a tool found.
            if whole >= below
                || !ours
                || (mind.gave_up_on(thing) && !self.could_mend(mind, here, thing))
            {
                continue;
            }
            let Some(place) = mind.place_of(thing) else {
                continue;
            };
            let Some(hops) = w.hops_to(place) else {
                continue;
            };
            let damage = 10_000 - whole;
            let share = (damage * 10_000 / (2 * threshold)).clamp(5_000, 10_000);
            let points = w
                .weights
                .weigh(REASON_REPAIR, r.repair_value * share / 10_000);
            let effort = r.hop_cost * hops;
            w.options.push(Choice::new(
                thing,
                REASON_REPAIR,
                points,
                effort,
                Some(place),
            ));
        }
    }

    /// Whether the mind believes it could mend `thing` now (Amendment A-47): it knows what the
    /// thing is made of, has or knows of a tool fit for it, and carries a piece of its stuff or
    /// knows where to get some.
    pub(crate) fn could_mend(&self, mind: &Mind, here: EntityId, thing: EntityId) -> bool {
        let Some(stuff) = mind.weakest_material(thing) else {
            return false;
        };
        let need = mind.hardness(stuff).unwrap_or(0);
        if matches!(self.tool_for(mind, here, need), Hand::Lacking) {
            return false;
        }
        mind.carried()
            .into_iter()
            .any(|t| t != thing && mind.made_only_of(t, stuff))
            || self.source_of(mind, here, stuff, None, None).is_some()
    }

    /// Mend `goal` (Amendment A-45): with a tool fit for its weakest material, fetched first; with
    /// a piece of that material in hand, fetched from a store or a source if none is carried; then
    /// standing in it, or walking up to it, and mending, go after go, each go using up what it
    /// takes. Done once the mind believes it whole; given up if there is no tool or no material
    /// to be had.
    pub(crate) fn repair(
        &self,
        mind: &Mind,
        acts: &mut Acts,
        here: EntityId,
        goal: EntityId,
        tick: u64,
        speed: i64,
    ) {
        let whole = mind
            .belief_int(BELIEF_INTEGRITY, goal)
            .map_or(true, |w| w >= 10_000);
        let Some(stuff) = mind.weakest_material(goal) else {
            Self::settle(acts, "cannot_tell_its_make");
            acts.give_up_on(goal);
            return;
        };
        if whole {
            Self::settle(acts, "mended");
            return;
        }
        let need = mind.hardness(stuff).unwrap_or(0);
        match self.tool_for(mind, here, need) {
            Hand::Ready => {}
            Hand::Fetch(tool) => {
                self.get(mind, acts, here, tool, tick, speed, FEEL_TICKS, 1, None);
                return;
            }
            Hand::Take(store, m) => {
                self.get(mind, acts, here, store, tick, speed, FEEL_TICKS, 1, Some(m));
                return;
            }
            Hand::Lacking => {
                Self::settle(acts, "no_tool");
                acts.give_up_on(goal);
                return;
            }
        }
        let carrying = mind
            .carried()
            .into_iter()
            .any(|t| t != goal && mind.made_only_of(t, stuff));
        if !carrying {
            // As much as the damage calls for, a piece for every hundredth part it lacks, and as the
            // hands have room (Amendments A-48, A-55): not a journey for every lump.
            let lacking = mind
                .belief_int(BELIEF_INTEGRITY, goal)
                .map_or(0, |w| 10_000 - w);
            let want = (lacking / 100).max(1);
            match self.source_of(mind, here, stuff, None, None) {
                Some((Work::Get(piece), place)) => {
                    self.carry_out(mind, acts, here, Work::Get(piece), place, tick, speed, want);
                }
                Some((Work::Dig(ground), place)) => {
                    self.carry_out(
                        mind,
                        acts,
                        here,
                        Work::Dig(ground),
                        place,
                        tick,
                        speed,
                        want,
                    );
                }
                Some((take @ Work::Take(..), place)) => {
                    self.carry_out(mind, acts, here, take, place, tick, speed, want);
                }
                _ => {
                    Self::settle(acts, "nothing_to_mend_it_with");
                    acts.give_up_on(goal);
                }
            }
            return;
        }
        // To it: in it, if it is a place; else beside it, in the place it stands in.
        let Some(place) = mind.place_of(goal) else {
            Self::settle(acts, "lost_it");
            return;
        };
        let in_hand = place == mind.me;
        if place != here && !in_hand {
            self.travel_toward(mind, acts, here, place, tick, speed);
            return;
        }
        let step = mind.own(STEP);
        let code = step.as_ref().and_then(|s| s.value.as_int());
        let settled = step
            .as_ref()
            .map_or(true, |s| tick >= s.provenance.tick + SETTLE_TICKS);
        let same = mind.own_entity(OBJECT) == Some(goal);
        let going = mind.own_entity(GOING_TO);
        let beside =
            in_hand || place == goal || (code == Some(STEP_FETCH) && same && going.is_none());
        let refused = mind.own_entity(REFUSED) == Some(goal);
        if code == Some(STEP_MEND) && same && settled && refused && in_hand {
            Self::settle(acts, "will_not_be_mended");
            acts.give_up_on(goal);
        } else if code == Some(STEP_MEND) && same && settled && refused && place != goal {
            // Out of reach, it seems: walk up to it again.
            acts.set(STEP, Value::Int(STEP_FETCH), "to_mend");
            acts.set(OBJECT, Value::Entity(goal), "to_mend");
            acts.set(TRAVEL_TO, Value::Entity(goal), "to_mend");
            acts.set(TRAVEL_SPEED, Value::Int(speed), "to_mend");
        } else if beside || (code == Some(STEP_MEND) && same) {
            // A tick's mending at a time, once the last has told (Amendment A-48).
            if code != Some(STEP_MEND) || !same || settled {
                acts.set(STEP, Value::Int(STEP_MEND), "mending");
                acts.set(OBJECT, Value::Entity(goal), "mending");
                acts.set(ACT_MEND, Value::Entity(goal), "mending");
            }
        } else if code != Some(STEP_FETCH) || !same || settled {
            acts.set(STEP, Value::Int(STEP_FETCH), "to_mend");
            acts.set(OBJECT, Value::Entity(goal), "to_mend");
            acts.set(TRAVEL_TO, Value::Entity(goal), "to_mend");
            acts.set(TRAVEL_SPEED, Value::Int(speed), "to_mend");
        }
    }
}
