//! Work: the job one holds (Amendment A-18), worth more the longer one has been without it
//! (Amendment A-58).

use crate::think::*;

impl Think {
    /// Offer what this need asks for.
    pub(crate) fn weigh_work(&self, w: &mut Weighing) {
        let mind = w.mind;
        let here = w.here;
        let tick = w.tick;
        let r = &self.rules;
        // Work (Amendment A-18): the job the mind holds, in its hours, while there is something
        // to do for it — at the worth the world gives work, less the way to where it happens.
        if let Some(job) = mind.own_entity(WORK_ROLE) {
            if let Some((next, place, _)) = self.work_next(mind, here, tick) {
                // The walk its work asks of one is part of the work, and no reason not to do it: one
                // weighed it when one took the post (Amendment A-70).
                if let Some((effort, _)) = mind.way_to(place) {
                    // Its worth grows with how restless one is for it (Amendment A-58), as
                    // hunger's does.
                    let restless = mind
                        .own_level(crate::schema::FELT_RESTLESSNESS, self.clock, tick)
                        .unwrap_or(0);
                    let want = urgency(restless, r.urgency_doubling, r.urgency_points);
                    // Standing by for what the work needs is worth half the doing of it, and does
                    // nothing for restlessness: one goes for a bite, or a word with someone, and
                    // comes back (Amendment A-68).
                    let worth = match next {
                        Work::Await(_) => r.work_value / 2,
                        _ => r.work_value + want,
                    };
                    let points = w.weights.weigh(REASON_WORK, worth);
                    let at = (place != mind.me).then_some(place);
                    w.options
                        .push(Choice::new(job, REASON_WORK, points, effort, at));
                }
            }
        }
    }

    /// What the mind's work asks of it next, and the place where that happens (Amendment A-18).
    ///
    /// The goods are what the job carries, or what its recipe makes. More are wanted in the job's
    /// hours while the store, as the mind believes it, holds fewer than the job keeps — each
    /// believed thing there counted by how far the mind trusts a memory that old, so a store not
    /// seen for a while is looked at again. What more is wanted is got from the job's source, or,
    /// for a recipe, what it needs and the mind does not carry, nearest first; with all of it in
    /// hand, the recipe is made at its workplace. What was made goes to the store at once;
    /// carried goods go once no more are wanted or can be got.
    pub(crate) fn work_next(
        &self,
        mind: &Mind,
        here: EntityId,
        tick: u64,
    ) -> Option<(Work, EntityId, i64)> {
        let store = mind.own_entity(WORK_TO)?;
        let keep = mind.own_int(WORK_KEEP).unwrap_or(0).max(0);
        let time = (self.clock.ms_at(tick) % self.day_ms / 1000) as i64;
        let on_duty = mind
            .own(WORK_HOURS)
            .and_then(|f| f.value.as_vec3())
            .is_some_and(|[from, to, _]| in_window(time, from, to));
        let recipe = mind.own_entity(WORK_MAKES);
        let goods = match (mind.own_entity(WORK_CARRIES), recipe) {
            (Some(material), _) => material,
            (None, Some(r)) => mind.belief_entity(BELIEF_RECIPE_MAKES, r)?,
            (None, None) => return None,
        };
        let held = mind.carried();
        let carrying: Vec<EntityId> = held
            .iter()
            .copied()
            .filter(|t| mind.made_of(*t, goods))
            .collect();
        // How stocked the store is believed to be, in hundredths of a percent of a thing: what it
        // is believed to hold, and things believed lying in it (Amendment A-50), each trusted as
        // far as a memory that old is.
        let lying: i64 = mind
            .view
            .read_about(mind.me, BELIEF_PLACE_OF)
            .into_iter()
            .filter(|(t, p)| p.value == Value::Entity(store) && mind.made_of(*t, goods))
            .map(|(_, p)| self.trust(tick, p.provenance.tick))
            .sum();
        let kept: i64 = mind
            .held(store)
            .into_iter()
            .filter(|(m, _, _)| *m == goods)
            .map(|(_, units, seen)| units * self.trust(tick, seen))
            .sum();
        let stocked = lying + kept;
        let wanted = on_duty && stocked + carrying.len() as i64 * 10_000 < keep * 10_000;
        // How many more the store wants, beyond what is carried (Amendment A-48).
        let short = ((keep * 10_000 - stocked) / 10_000 - carrying.len() as i64).max(1);
        let next = if !wanted {
            None
        } else {
            match recipe {
                None => {
                    let from = mind.own_entity(WORK_FROM);
                    self.source_of(mind, here, goods, from, Some(store))
                        .map(|(work, place)| (work, place, short))
                }
                Some(r) => self.for_recipe(mind, here, r, &held),
            }
        };
        // Refused for its own hands, they are full: take the load to the store (Amendment A-48).
        let full = mind.own_entity(REFUSED) == Some(mind.me);
        if let Some(&thing) = carrying.first() {
            if recipe.is_some() || next.is_none() || full {
                return Some((Work::Deliver(thing), mind.place_of(store)?, 1));
            }
        }
        next
    }

    /// What making `recipe` asks next: the nearest source of the first thing it needs that the
    /// mind does not carry, or, with everything in hand, the making itself, where its workplace
    /// is believed to be. With no source known of something it needs, it waits at the workplace,
    /// where what it needs is brought (Amendment A-52).
    pub(crate) fn for_recipe(
        &self,
        mind: &Mind,
        here: EntityId,
        recipe: EntityId,
        held: &[EntityId],
    ) -> Option<(Work, EntityId, i64)> {
        let workplace = mind.belief_entity(BELIEF_RECIPE_AT, recipe)?;
        let at = mind.belief_entity(BELIEF_PLACE_OF, workplace)?;
        let mut used: BTreeSet<EntityId> = BTreeSet::new();
        for need in mind
            .view
            .read_all(FactKey::pair(mind.me, BELIEF_RECIPE_NEEDS, recipe))
        {
            let Some([material, count, _]) = need.value.as_vec3() else {
                continue;
            };
            let material = EntityId::from_raw(material as u64);
            let count = count.max(0) as usize;
            let have: Vec<EntityId> = held
                .iter()
                .copied()
                .filter(|t| !used.contains(t) && mind.made_of(*t, material))
                .take(count)
                .collect();
            let short = count.saturating_sub(have.len()) as i64;
            used.extend(have);
            if short > 0 {
                return Some(
                    self.source_of(mind, here, material, None, None)
                        .map_or((Work::Await(material), at, 1), |(work, place)| {
                            (work, place, short)
                        }),
                );
            }
        }
        Some((Work::Make(recipe), at, 1))
    }

    /// Carry the mind's work one step further (Amendment A-18): get what it needs, take what it
    /// carries to the store and put it down there, one thing at a time, or make the recipe at its
    /// workplace. With nothing left to do, the goal is let go.
    pub(crate) fn work(&self, mind: &Mind, acts: &mut Acts, here: EntityId, tick: u64, speed: i64) {
        let Some((next, place, want)) = self.work_next(mind, here, tick) else {
            Self::settle(acts, "work_done");
            // Come to fetch, and nothing kept there at all: let it rest a while (Amendment A-68).
            if let Some(from) = mind.own_entity(WORK_FROM).filter(|f| mind.shelf(*f)) {
                if mind.place_of(from) == Some(here) && mind.held(from).is_empty() {
                    acts.give_up_on(from);
                }
            }
            return;
        };
        // What it waits for, it may ask whoever is by to bring (Amendment A-63).
        let lacks = match next {
            Work::Await(material) => Some(material),
            _ => None,
        };
        match (lacks, mind.own_entity(LACKS)) {
            (Some(now), was) if was != Some(now) => acts.set(LACKS, Value::Entity(now), "waiting"),
            (None, Some(_)) => acts.clear(LACKS, "waiting_no_more"),
            _ => {}
        }
        self.carry_out(mind, acts, here, next, place, tick, speed, want);
    }
}
