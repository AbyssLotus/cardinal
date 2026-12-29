//! Plans about someone: bringing them something, and striking them (Amendment A-62).

use super::*;

/// How many of something one brings to someone at once, as the hands have room.
const HANDFUL: i64 = 3;

impl Think {
    /// Whether `who`, whom one believes to be here, is not to be seen or heard: then one lets it rest
    /// for a while (Amendment A-100). Come in just now, one looks round first.
    pub(crate) fn not_here(
        mind: &Mind,
        acts: &mut Acts,
        here: EntityId,
        who: EntityId,
        tick: u64,
    ) -> bool {
        if mind.belief_entity(BELIEF_PLACE_OF, who) != Some(here) || Self::with(mind, who) {
            return false;
        }
        let came = mind
            .view
            .read(FactKey::pair(mind.me, BELIEF_PLACE_OF, mind.me));
        if came.is_some_and(|f| tick < f.provenance.tick + SETTLE_TICKS) {
            return true;
        }
        acts.give_up_on(who);
        if mind.own_entity(GOING_TO).is_some() {
            acts.clear(TRAVEL_TO, "not_there");
        }
        Self::settle(acts, "not_there");
        true
    }

    /// Walk up to `who`, who is here: whether one is beside them now.
    pub(crate) fn beside(
        &self,
        mind: &Mind,
        acts: &mut Acts,
        here: EntityId,
        who: EntityId,
        tick: u64,
        speed: i64,
    ) -> bool {
        let Some(place) = mind.belief_entity(BELIEF_PLACE_OF, who) else {
            Self::settle(acts, "lost_them");
            return false;
        };
        if place != here {
            self.travel_toward(mind, acts, here, place, tick, speed);
            return false;
        }
        let step = mind.own(STEP);
        let code = step.as_ref().and_then(|s| s.value.as_int());
        let settled = step
            .as_ref()
            .map_or(true, |s| tick >= s.provenance.tick + SETTLE_TICKS);
        let same = mind.own_entity(OBJECT) == Some(who);
        let blocked = mind.own(BLOCKED).map(|f| f.value) == Some(Value::Bool(true));
        if code == Some(STEP_FETCH) && same {
            if settled && blocked {
                acts.give_up_on(who);
                Self::settle(acts, "could_not_reach_them");
            }
            return settled && !blocked && mind.own_entity(GOING_TO).is_none();
        }
        if matches!(code, Some(STEP_DROP | STEP_STRIKE)) && same {
            return true;
        }
        acts.set(STEP, Value::Int(STEP_FETCH), "going_up_to_them");
        acts.set(OBJECT, Value::Entity(who), "going_up_to_them");
        acts.clear(VIA, "going_up_to_them");
        acts.set(TRAVEL_TO, Value::Entity(who), "going_up_to_them");
        acts.set(TRAVEL_SPEED, Value::Int(speed), "going_up_to_them");
        false
    }

    /// Bring `who` `what`: a thing, or something made of a material (Amendment A-63). Get it, if one
    /// does not have it; go to them; and put it into their hands.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn bring(
        &self,
        mind: &Mind,
        acts: &mut Acts,
        here: EntityId,
        who: EntityId,
        what: EntityId,
        tick: u64,
        speed: i64,
    ) {
        let handing = mind.own_int(STEP) == Some(STEP_DROP) && mind.own_entity(OBJECT) == Some(who);
        let has: Vec<EntityId> = mind
            .carried()
            .into_iter()
            .filter(|t| *t == what || mind.made_only_of(*t, what))
            .collect();
        if has.is_empty() && handing {
            self.done_for(mind, acts, who, "given");
            return;
        }
        if has.is_empty() {
            if mind.belief_entity(BELIEF_PLACE_OF, what).is_some() {
                self.get(mind, acts, here, what, tick, speed, FEEL_TICKS, 1, None);
            } else if let Some((work, place)) = self.source_of(mind, here, what, None, None) {
                self.carry_out(mind, acts, here, work, place, tick, speed, HANDFUL);
            } else {
                Self::settle(acts, "knows_of_none");
                acts.give_up_on(what);
            }
            return;
        }
        if handing {
            let since = mind.own(STEP).map_or(0, |s| s.provenance.tick);
            if tick >= since + FEEL_TICKS {
                // They would not, or could not, take it.
                acts.give_up_on(who);
                Self::settle(acts, "not_taken");
            }
            return;
        }
        if Self::not_here(mind, acts, here, who, tick) {
            return;
        }
        if self.beside(mind, acts, here, who, tick, speed) {
            acts.set(STEP, Value::Int(STEP_DROP), "giving");
            acts.set(OBJECT, Value::Entity(who), "giving");
            for thing in has {
                acts.add(ACT_DROP, Value::Entity(thing), "giving");
            }
            acts.set(ACT_DROP_INTO, Value::Entity(who), "giving");
        }
    }

    /// What one meant to do for or to `who` is done: so is the duty, if it was one, and a kindness is
    /// not done again at once.
    fn done_for(&self, mind: &Mind, acts: &mut Acts, who: EntityId, why: &'static str) {
        match mind.own_int(REASON) {
            Some(REASON_ERRAND) => acts.clear_about(DUTY, who, "done"),
            Some(REASON_BIDDING) => {
                if let Some(asker) = mind.own_entity(ABOUT) {
                    acts.clear_about(DUTY, asker, "done");
                }
            }
            Some(REASON_KINDNESS) => acts.give_up_on(who),
            // One has made oneself plain, and leaves it at that for a while (Amendment A-84).
            Some(REASON_REVENGE | REASON_MENACE) => acts.give_up_on(who),
            _ => {}
        }
        Self::settle(acts, why);
    }

    /// Strike `who`, once.
    pub(crate) fn strike(
        &self,
        mind: &Mind,
        acts: &mut Acts,
        here: EntityId,
        who: EntityId,
        tick: u64,
        speed: i64,
    ) {
        if mind.own_int(STEP) == Some(STEP_STRIKE) {
            self.done_for(mind, acts, who, "struck");
        } else if Self::not_here(mind, acts, here, who, tick) {
            // Then not now.
        } else if self.beside(mind, acts, here, who, tick, speed) {
            acts.set(STEP, Value::Int(STEP_STRIKE), "striking");
            acts.set(OBJECT, Value::Entity(who), "striking");
            acts.set(ACT_STRIKE, Value::Entity(who), "striking");
        }
    }
}
