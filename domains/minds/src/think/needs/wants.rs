//! Wants: keeping one's own things at home, and claiming what one likes (Amendment A-19).

use crate::think::*;

/// What being rid of something one has no use for is worth: little, so that anything else comes first.
const BURDEN: i64 = 10;

impl Think {
    /// Offer what this need asks for.
    pub(crate) fn weigh_wants(&self, w: &mut Weighing) {
        let mind = w.mind;
        let here = w.here;
        // Wants (Amendment A-19): what it owns, to keep at home; what no one owns, made of
        // something it likes, to claim.
        if let Some((thing, _, place, worth)) = self.want_next(mind, here) {
            if let Some(effort) = w.effort_to(place) {
                let points = w.weights.weigh(REASON_WANT, worth);
                let at = (place != mind.me).then_some(place);
                w.options
                    .push(Choice::new(thing, REASON_WANT, points, effort, at));
            }
        }
    }

    /// What the mind wants next (Amendment A-19): the thing it concerns, the step, where that
    /// happens, and what the thing is worth to it. In order: put down at home what it owns and
    /// carries; claim what it carries that no one owns and it likes; else the best thing to fetch
    /// — one it owns lying away from home, or one no one owns, made of something it likes — less
    /// the way there. Never what it believes someone else owns, nor an opening, a place, or what
    /// it gave up on.
    pub(crate) fn want_next(
        &self,
        mind: &Mind,
        here: EntityId,
    ) -> Option<(EntityId, Work, EntityId, i64)> {
        let home = mind.own_entity(HOME);
        let mine = |t: EntityId| mind.belief_entity(BELIEF_OWNER, t) == Some(mind.me);
        let unowned = |t: EntityId| mind.belief_entity(BELIEF_OWNER, t).is_none();
        for thing in mind.carried() {
            let worth = mind.worth(thing);
            if worth <= 0 {
                continue;
            }
            match home {
                Some(home) if mine(thing) => {
                    return Some((thing, Work::Deliver(thing), home, worth));
                }
                Some(home) if mind.others(thing) && self.scruple(mind).is_some() => {
                    return Some((thing, Work::Deliver(thing), home, worth));
                }
                _ if unowned(thing) => return Some((thing, Work::Claim(thing), here, worth)),
                _ => {}
            }
        }
        // What was got for work one no longer has is nobody's, and no use to one: one sets it down
        // (Amendment A-70), rather than carry it about for good.
        let burden = mind.carried().into_iter().find(|t| {
            unowned(*t)
                && mind.fed_by(*t) <= 0
                && mind.tool_quality(*t) <= 0
                && !mind.works_with(*t)
        });
        if let Some(thing) = burden {
            return Some((thing, Work::Deliver(thing), here, BURDEN));
        }
        let mut best: Option<(i64, EntityId, EntityId, i64)> = None;
        // Where the mind believes its openings lead, gathered once: a place it knows as one is
        // never a thing to fetch ([`Mind::knows_as_place`], without reading every opening anew
        // for every thing).
        let led_to: BTreeSet<EntityId> = mind
            .view
            .read_about(mind.me, BELIEF_LEADS_TO)
            .into_iter()
            .filter_map(|(_, f)| match f.value {
                Value::Entity(to) => Some(to),
                _ => None,
            })
            .collect();
        let knows_as_place = |t: EntityId| {
            mind.here() == Some(t)
                || led_to.contains(&t)
                || mind.belief_int(BELIEF_WARMTH_OF, t).is_some()
        };
        for (thing, place) in mind.view.read_about(mind.me, BELIEF_PLACE_OF) {
            let Value::Entity(place) = place.value else {
                continue;
            };
            let wanted = (mine(thing) && home.is_some_and(|h| h != place)) || unowned(thing);
            // What is someone else's, one with few enough scruples may want too (Amendment A-62).
            let theirs = !wanted && mind.others(thing) && home != Some(place);
            let scruple = if theirs {
                self.theft(mind, thing)
            } else {
                Some(0)
            };
            let (true, Some(scruple)) = (wanted || theirs, scruple) else {
                continue;
            };
            if thing == mind.me
                || place == mind.me
                || knows_as_place(thing)
                || mind.belief_entity(BELIEF_LEADS_TO, thing).is_some()
                || mind.gave_up_on(thing)
            {
                continue;
            }
            let worth = mind.worth(thing) - scruple;
            if worth <= 0 {
                continue;
            }
            let Some(effort) = mind.effort_to(place) else {
                continue;
            };
            let score = worth - effort;
            // Best first; among equals, the lower id.
            if best.map_or(true, |b| score > b.0 || (score == b.0 && thing < b.1)) {
                best = Some((score, thing, place, worth));
            }
        }
        best.map(|(_, thing, place, worth)| (thing, Work::Get(thing), place, worth))
    }

    /// Carry the mind's want one step further (Amendment A-19). The want is for one thing, the
    /// goal; once what it wants next concerns another thing, this one is done.
    pub(crate) fn want(
        &self,
        mind: &Mind,
        acts: &mut Acts,
        here: EntityId,
        goal: EntityId,
        tick: u64,
        speed: i64,
    ) {
        match self.want_next(mind, here) {
            Some((thing, next, place, _)) if thing == goal => {
                self.carry_out(mind, acts, here, next, place, tick, speed, 1);
            }
            _ => Self::settle(acts, "have_it"),
        }
    }
}
