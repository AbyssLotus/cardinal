//! Plans about someone: bringing them something, and striking them (Amendment A-62).

use super::*;

impl Think {
    /// Walk up to `who`, who is here: whether one is beside them now.
    fn beside(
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

    /// Bring `who` this `thing`: get it, if one does not have it; go to them; and put it into their
    /// hands.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn bring(
        &self,
        mind: &Mind,
        acts: &mut Acts,
        here: EntityId,
        who: EntityId,
        thing: EntityId,
        tick: u64,
        speed: i64,
    ) {
        let code = mind.own_int(STEP);
        let handing = code == Some(STEP_DROP) && mind.own_entity(OBJECT) == Some(who);
        if !mind.carried().contains(&thing) {
            if handing {
                Self::settle(acts, "given");
            } else {
                self.get(mind, acts, here, thing, tick, speed, FEEL_TICKS, 1, None);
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
        if self.beside(mind, acts, here, who, tick, speed) {
            acts.set(STEP, Value::Int(STEP_DROP), "giving");
            acts.set(OBJECT, Value::Entity(who), "giving");
            acts.add(ACT_DROP, Value::Entity(thing), "giving");
            acts.set(ACT_DROP_INTO, Value::Entity(who), "giving");
        }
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
            Self::settle(acts, "struck");
        } else if self.beside(mind, acts, here, who, tick, speed) {
            acts.set(STEP, Value::Int(STEP_STRIKE), "striking");
            acts.set(OBJECT, Value::Entity(who), "striking");
            acts.set(ACT_STRIKE, Value::Entity(who), "striking");
        }
    }
}
