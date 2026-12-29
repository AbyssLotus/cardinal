//! Carrying a choice out: getting things, working, and finding the way (Amendments A-13 to A-50).

use super::*;

/// Half of full trust in a memory, in hundredths of a percent.
const HALF_TRUSTED: i64 = 5_000;

/// How many ticks longer than what one took, one's lighter purse takes to be felt (Amendment A-68).
const PAID_TICKS: u64 = 2;

impl Think {
    /// The stores the mind believes hold something `wanted`, that are not someone else's and not
    /// given up on, with the openings on the way to each (Amendment A-50); each once, ascending.
    pub(crate) fn stores_with(
        &self,
        mind: &Mind,
        here: EntityId,
        wanted: impl Fn(EntityId) -> bool,
    ) -> Vec<(EntityId, i64)> {
        let mut stores: Vec<EntityId> = mind
            .stores()
            .into_iter()
            .filter(|(store, m, _)| wanted(*m) && mind.open_to(*store, *m))
            .map(|(store, _, _)| store)
            .collect();
        stores.dedup();
        stores
            .into_iter()
            .filter(|s| !mind.gave_up_on(*s))
            .filter_map(|store| {
                let place = mind.place_of(store)?;
                let hops = if place == here {
                    0
                } else {
                    mind.route(here, place)?.len() as i64
                };
                Some((store, hops))
            })
            .collect()
    }

    /// Fetch something and consume it (Amendments A-13, A-16): whatever is in hand that meets the
    /// need is consumed first; otherwise go to where the target is believed to be — a thing to
    /// walk up to and take, or a tree to walk up to and pick — and once something that meets the
    /// need is felt in hand, consume it. What cannot be taken or picked is given up on; what has
    /// been eaten is gone from the hand, and the next thought finds the goal met or renewed.
    pub(crate) fn fetch(
        &self,
        mind: &Mind,
        acts: &mut Acts,
        here: EntityId,
        target: EntityId,
        tick: u64,
        speed: i64,
    ) {
        let step = mind.own(STEP);
        let code = step.as_ref().and_then(|s| s.value.as_int());
        let felt = step
            .as_ref()
            .map_or(true, |s| tick >= s.provenance.tick + FEEL_TICKS);
        // What meets the need: the craved substance, or anything that feeds.
        let about = mind.own_entity(ABOUT);
        // 1. In hand already: consume it.
        let in_hand = mind.to_eat_in_hand(about);
        if let Some(thing) = in_hand {
            if code != Some(STEP_CONSUME) || felt {
                acts.set(STEP, Value::Int(STEP_CONSUME), "eating");
                acts.set(ACT_CONSUME, Value::Entity(thing), "eating");
            }
            return;
        }
        // 2. Go and get it — one, so wait to feel it before reaching for another. From a store,
        // the craved substance, or the most filling food in it (Amendment A-50).
        let hunger = mind.own_level(FELT_HUNGER, self.clock, tick).unwrap_or(0);
        let of = mind.food_in(target, about, |fed, units| self.relief(hunger, fed, units));
        self.get(mind, acts, here, target, tick, speed, FEEL_TICKS, 1, of);
    }

    /// Get `thing` (Amendments A-13, A-16, A-18): go to where it is believed to be, walk up to it,
    /// and take it — or pick from it, if it bears, `want` units at most, a tick's work a go
    /// (Amendment A-48). A step about something else starts over. What cannot be taken or picked
    /// is given up on; taken or picked, and still wanted, try again `patience` ticks on, once the
    /// last go's yield has been seen.
    ///
    /// From a store, `of` names the material (Amendment A-50): a store room is picked from by one
    /// standing in it, a store thing by one who has walked up to it.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn get(
        &self,
        mind: &Mind,
        acts: &mut Acts,
        here: EntityId,
        thing: EntityId,
        tick: u64,
        speed: i64,
        patience: u64,
        want: i64,
        of: Option<EntityId>,
    ) {
        // No more than one can pay for (Amendment A-64).
        let price = of.and_then(|m| mind.price(thing, m)).filter(|p| *p > 0);
        let want = price.map_or(want, |p| want.min(mind.coin() / p).max(1));
        // And, having paid, one looks what is left before reaching for more (Amendment A-68).
        let patience = price.map_or(patience, |_| patience + PAID_TICKS);
        let step = mind.own(STEP);
        let code = step.as_ref().and_then(|s| s.value.as_int());
        let settled = step
            .as_ref()
            .map_or(true, |s| tick >= s.provenance.tick + SETTLE_TICKS);
        let again = step
            .as_ref()
            .map_or(true, |s| tick >= s.provenance.tick + patience);
        let place = match of {
            Some(_) => mind.place_of(thing),
            None => mind.belief_entity(BELIEF_PLACE_OF, thing),
        };
        let Some(place) = place else {
            Self::settle(acts, "lost_it");
            return;
        };
        if place != here && place != mind.me {
            self.travel_toward(mind, acts, here, place, tick, speed);
            return;
        }
        // There: walk up to it, then take it — or pick from it, if it bears.
        let going = mind.own_entity(GOING_TO);
        let blocked = mind.own(BLOCKED).map(|f| f.value) == Some(Value::Bool(true));
        let refused = mind.own_entity(REFUSED) == Some(thing);
        let bears = of.is_some() || mind.belief_entity(BELIEF_YIELDS, thing).is_some();
        let same = mind.own_entity(OBJECT) == Some(thing);
        // In the store room: nothing to walk up to (Amendment A-50).
        let in_it = of.is_some() && here == thing;
        // A node with too little loose to take, and more in it: work it first (Amendment A-49).
        let work_first = bears
            && of.is_none()
            && mind.loose(thing).is_some_and(|loose| {
                loose < want.max(1)
                    && (loose == 0 || mind.belief_int(BELIEF_STOCK, thing).is_some_and(|s| s > 0))
            });
        let (get_step, get_act, why) = if bears {
            (STEP_PICK, ACT_PICK, "picking")
        } else {
            (STEP_TAKE, ACT_TAKE, "taking")
        };
        // Take it, or pick from it: so many, and, at a store, of what (Amendments A-48, A-50).
        let reach = |acts: &mut Acts| {
            acts.set(STEP, Value::Int(get_step), why);
            acts.set(get_act, Value::Entity(thing), why);
            if bears {
                acts.set(ACT_PICK_UP_TO, Value::Int(want.max(1)), why);
            }
            if let Some(m) = of {
                acts.set(ACT_PICK_OF, Value::Entity(m), why);
                // At someone else's store, one pays, if one can (Amendment A-64).
                if mind
                    .price(thing, m)
                    .is_some_and(|p| p > 0 && p <= mind.coin())
                {
                    acts.set(ACT_PAY, Value::Entity(thing), why);
                }
            }
        };
        match code {
            Some(STEP_FETCH) if same && settled && blocked => {
                Self::settle(acts, "could_not_reach_it");
                acts.give_up_on(thing);
                if going.is_some() {
                    acts.clear(TRAVEL_TO, "could_not_reach_it");
                }
            }
            Some(STEP_FETCH) if same && settled && going.is_none() && work_first => {
                acts.set(STEP, Value::Int(STEP_WORK), "working");
                acts.set(ACT_WORK, Value::Entity(thing), "working");
            }
            Some(STEP_FETCH) if same && settled && going.is_none() => reach(acts),
            // Working: refused — no tool fit, or out of reach — give it up; with enough loose,
            // stop and take it (Amendment A-49).
            Some(STEP_WORK) if same && settled && refused => {
                Self::settle(acts, "could_not_work_it");
                acts.give_up_on(thing);
            }
            Some(STEP_WORK) if same && !work_first => {
                acts.clear(ACT_WORK, "enough_loose");
                reach(acts);
            }
            Some(STEP_WORK) if same => {}
            // Its own hands refuse: they are full. It puts down what it can best spare — not what it
            // came for, and what is its own only if there is nothing else (Amendment A-62).
            Some(STEP_TAKE | STEP_PICK)
                if same && settled && mind.own_entity(REFUSED) == Some(mind.me) =>
            {
                let wanted = of.or_else(|| mind.belief_entity(BELIEF_YIELDS, thing));
                let mut spare: Vec<EntityId> = mind
                    .carried()
                    .into_iter()
                    .filter(|t| wanted.map_or(true, |m| !mind.made_only_of(*t, m)))
                    .collect();
                let mine = |t: &EntityId| mind.belief_entity(BELIEF_OWNER, *t) == Some(mind.me);
                if spare.iter().any(|t| !mine(t)) {
                    spare.retain(|t| !mine(t));
                }
                if spare.is_empty() {
                    Self::settle(acts, "hands_full");
                    acts.give_up_on(thing);
                } else {
                    for t in spare {
                        acts.add(ACT_DROP, Value::Entity(t), "to_make_room");
                    }
                    reach(acts);
                }
            }
            Some(STEP_TAKE | STEP_PICK) if same && settled && refused => {
                Self::settle(acts, "could_not_reach_it");
                acts.give_up_on(thing);
            }
            // Bare, now one stands by it: what is not there is not waited for (Amendment A-62).
            Some(STEP_TAKE | STEP_PICK)
                if same && again && bears && of.is_none() && !mind.bears(thing) =>
            {
                Self::settle(acts, "bare");
                acts.give_up_on(thing);
            }
            // Nothing loose, and more on it: work it, rather than pick at nothing (Amendment A-64).
            Some(STEP_PICK) if same && again && work_first => {
                acts.set(STEP, Value::Int(STEP_WORK), "working");
                acts.set(ACT_WORK, Value::Entity(thing), "working");
            }
            // Nothing came to hand yet, or more is wanted: again, once patient enough — once the
            // last go's yield has been seen, so no more is fetched than wanted (Amendment A-48).
            Some(STEP_TAKE | STEP_PICK) if same && again => reach(acts),
            Some(STEP_FETCH | STEP_TAKE | STEP_PICK) if same => {}
            // Standing in the store room, take from it at once (Amendment A-50).
            _ if in_it && (settled || code.is_none() || !same) => {
                acts.set(OBJECT, Value::Entity(thing), why);
                reach(acts);
            }
            _ if settled || code.is_none() || !same => {
                acts.set(STEP, Value::Int(STEP_FETCH), "fetching");
                acts.set(OBJECT, Value::Entity(thing), "fetching");
                acts.clear(VIA, "fetching");
                acts.set(TRAVEL_TO, Value::Entity(thing), "fetching");
                acts.set(TRAVEL_SPEED, Value::Int(speed), "fetching");
            }
            _ => {}
        }
    }

    /// The nearest source of `material` the mind believes in: a deposit believed to bear it and
    /// not bare, a store believed to hold it (Amendment A-50), or a thing believed made of it and
    /// nothing else — a piece, not a fixture, an opening or a place (Amendment A-45) — lying in a
    /// place a way is known to; only at `within` if given, never in `not_in`, and never what the
    /// mind is working on. Ties go to the lower id.
    pub(crate) fn source_of(
        &self,
        mind: &Mind,
        here: EntityId,
        material: EntityId,
        within: Option<EntityId>,
        not_in: Option<EntityId>,
    ) -> Option<(Work, EntityId)> {
        let mut best: Option<(usize, EntityId, EntityId, bool)> = None;
        let mut consider = |thing: EntityId, place: EntityId, store: bool| {
            let theirs = if store {
                !mind.open_to(thing, material)
            } else {
                mind.others(thing)
            };
            if place == mind.me
                || Some(place) == not_in
                || Some(thing) == not_in
                || mind.gave_up_on(thing)
                || theirs
                || mind.own_entity(GOAL) == Some(thing)
            {
                return;
            }
            if within.is_some_and(|w| thing != w && place != w) {
                return;
            }
            let Some(route) = mind.route(here, place) else {
                return; // in someone's hand, or nowhere a way is known to
            };
            let key = (route.len(), thing, place, store);
            if best.map_or(true, |b| (key.0, key.1) < (b.0, b.1)) {
                best = Some(key);
            }
        };
        // One last seen bare may bear again since: once that memory is trusted less than half, it is
        // worth another look (Amendment A-68), as hunger has it of a tree.
        let bears = |deposit: EntityId| {
            mind.bears(deposit)
                || self.trust(mind.view.tick(), mind.bears_seen(deposit)) < HALF_TRUSTED
        };
        for (deposit, yields) in mind.view.read_about(mind.me, BELIEF_YIELDS) {
            let bears = yields.value == Value::Entity(material) && bears(deposit);
            if let (true, Some(place)) = (bears, mind.belief_entity(BELIEF_PLACE_OF, deposit)) {
                consider(deposit, place, false);
            }
        }
        for (store, m, _) in mind.stores() {
            if let (true, Some(place)) = (m == material, mind.place_of(store)) {
                consider(store, place, true);
            }
        }
        // So is the shelf one's work takes from, last seen without any (Amendment A-68): but not
        // while one stands by it and can see.
        if let Some(store) = within.filter(|w| mind.shelf(*w)) {
            let old = self.trust(mind.view.tick(), mind.held_seen(store)) < HALF_TRUSTED;
            let none = !mind.held(store).iter().any(|(m, _, _)| *m == material);
            match mind.place_of(store) {
                Some(place) if none && old && place != here => consider(store, place, true),
                _ => {}
            }
        }
        for (thing, place) in mind.view.read_about(mind.me, BELIEF_PLACE_OF) {
            if let Value::Entity(place) = place.value {
                let piece = thing != mind.me
                    && mind.made_only_of(thing, material)
                    && !mind.fixture(thing)
                    && !mind.knows_as_place(thing)
                    && mind.belief_entity(BELIEF_LEADS_TO, thing).is_none();
                if piece {
                    consider(thing, place, false);
                }
            }
        }
        if let Some((_, thing, place, store)) = best {
            let work = if store {
                Work::Take(thing, material)
            } else {
                Work::Get(thing)
            };
            return Some((work, place));
        }
        // Nothing of it known to take or pick: dig it, where the ground is made of it (Amendment
        // A-45) — the nearest such place a way is known to, the lowest id among equals.
        let mut ground: Option<(usize, EntityId)> = None;
        for (place, made) in mind.view.read_about(mind.me, BELIEF_GROUND) {
            if made.value != Value::Entity(material)
                || Some(place) == not_in
                || within.is_some_and(|w| w != place)
                || mind.gave_up_on(place)
            {
                continue;
            }
            let hops = if place == here {
                Some(0)
            } else {
                mind.route(here, place).map(|r| r.len())
            };
            if let Some(hops) = hops {
                if ground.map_or(true, |g| (hops, place) < g) {
                    ground = Some((hops, place));
                }
            }
        }
        ground.map(|(_, place)| (Work::Dig(place), place))
    }

    /// What the mind has to work something `need` hard with (Amendment A-45): a bare hand if it is
    /// soft enough; else a tool it carries, believed no softer; else the nearest it knows of that
    /// is not someone else's, to fetch first — lying somewhere, or held in a store (Amendment
    /// A-50).
    pub(crate) fn tool_for(&self, mind: &Mind, here: EntityId, need: i64) -> Hand {
        if need <= self.rules.bare_hand_hardness {
            return Hand::Ready;
        }
        let fits = |t: EntityId| {
            mind.hardness_of(t).is_some_and(|h| h >= need) && mind.tool_quality(t) > 0
        };
        if mind.carried().into_iter().any(fits) {
            return Hand::Ready;
        }
        let mut best: Option<(usize, EntityId, Option<EntityId>)> = None;
        for (store, m, _) in mind.stores() {
            let fit = mind.hardness(m).is_some_and(|h| h >= need)
                && mind
                    .belief_int(BELIEF_TOOL_QUALITY, m)
                    .is_some_and(|q| q > 0);
            if !fit || !mind.open_to(store, m) || mind.gave_up_on(store) {
                continue;
            }
            let Some(place) = mind.place_of(store) else {
                continue;
            };
            let hops = if place == here {
                Some(0)
            } else {
                mind.route(here, place).map(|r| r.len())
            };
            if let Some(hops) = hops {
                if best.map_or(true, |b| (hops, store) < (b.0, b.1)) {
                    best = Some((hops, store, Some(m)));
                }
            }
        }
        for (tool, place) in mind.view.read_about(mind.me, BELIEF_PLACE_OF) {
            let Value::Entity(place) = place.value else {
                continue;
            };
            if tool == mind.me
                || place == mind.me
                || !fits(tool)
                || mind.fixture(tool)
                || mind.others(tool)
                || mind.gave_up_on(tool)
                || mind.knows_as_place(tool)
                || mind.belief_entity(BELIEF_LEADS_TO, tool).is_some()
                || mind.belief_entity(BELIEF_YIELDS, tool).is_some()
            {
                continue;
            }
            let hops = if place == here {
                Some(0)
            } else {
                mind.route(here, place).map(|r| r.len())
            };
            if let Some(hops) = hops {
                if best.map_or(true, |b| (hops, tool) < (b.0, b.1)) {
                    best = Some((hops, tool, None));
                }
            }
        }
        match best {
            Some((_, store, Some(m))) => Hand::Take(store, m),
            Some((_, tool, None)) => Hand::Fetch(tool),
            None => Hand::Lacking,
        }
    }

    /// Carry out one step of work or want (Amendments A-18, A-19): get a thing; carry one to where
    /// it goes and put it down there, one at a time; make a recipe at its workplace; or claim what
    /// is carried.
    #[allow(clippy::too_many_arguments)]
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn carry_out(
        &self,
        mind: &Mind,
        acts: &mut Acts,
        here: EntityId,
        next: Work,
        place: EntityId,
        tick: u64,
        speed: i64,
        want: i64,
    ) {
        let step = mind.own(STEP);
        let code = step.as_ref().and_then(|s| s.value.as_int());
        let settled = step
            .as_ref()
            .map_or(true, |s| tick >= s.provenance.tick + SETTLE_TICKS);
        let felt = step
            .as_ref()
            .map_or(true, |s| tick >= s.provenance.tick + FEEL_TICKS);
        let same = |thing: EntityId| mind.own_entity(OBJECT) == Some(thing);
        match next {
            // Gathering, an extra one does no harm: reach again once the last reach has told. What
            // is too hard for a hand is worked only with a tool, fetched first (Amendment A-45).
            Work::Get(thing) => {
                // A tool for working a node; none for taking from a store (Amendment A-49).
                let need = mind
                    .loose(thing)
                    .and(mind.belief_entity(BELIEF_YIELDS, thing))
                    .and_then(|m| mind.hardness(m))
                    .unwrap_or(0);
                match self.tool_for(mind, here, need) {
                    Hand::Ready => self.get(
                        mind,
                        acts,
                        here,
                        thing,
                        tick,
                        speed,
                        SETTLE_TICKS,
                        want,
                        None,
                    ),
                    Hand::Fetch(tool) => {
                        self.get(mind, acts, here, tool, tick, speed, FEEL_TICKS, 1, None)
                    }
                    Hand::Take(store, m) => {
                        self.get(mind, acts, here, store, tick, speed, FEEL_TICKS, 1, Some(m))
                    }
                    Hand::Lacking => {
                        Self::settle(acts, "no_tool");
                        acts.give_up_on(thing);
                    }
                }
            }
            // From a store, by hand, no tool needed (Amendment A-50).
            Work::Take(store, material) => {
                let of = Some(material);
                self.get(mind, acts, here, store, tick, speed, SETTLE_TICKS, want, of);
            }
            // Digging (Amendment A-45): there, with a hand or a tool fit for the ground, again and
            // again until what is dug comes to hand.
            Work::Dig(ground) if ground != here => {
                self.travel_toward(mind, acts, here, ground, tick, speed);
            }
            // Refused: this ground cannot be dug. Look elsewhere (Amendment A-55).
            Work::Dig(ground)
                if code == Some(STEP_DIG)
                    && settled
                    && mind.own_entity(REFUSED) == Some(ground) =>
            {
                Self::settle(acts, "could_not_dig_it");
                acts.give_up_on(ground);
            }
            Work::Dig(ground) => {
                let need = mind
                    .belief_entity(BELIEF_GROUND, ground)
                    .and_then(|m| mind.hardness(m))
                    .unwrap_or(0);
                match self.tool_for(mind, here, need) {
                    // A tick's digging at a time, once the last has told (Amendment A-48).
                    Hand::Ready => {
                        if code != Some(STEP_DIG) || settled {
                            acts.set(STEP, Value::Int(STEP_DIG), "digging");
                            acts.set(OBJECT, Value::Entity(ground), "digging");
                            acts.set(ACT_DIG, Value::Bool(true), "digging");
                            acts.set(ACT_PICK_UP_TO, Value::Int(want.max(1)), "digging");
                        }
                    }
                    Hand::Fetch(tool) => {
                        self.get(mind, acts, here, tool, tick, speed, FEEL_TICKS, 1, None)
                    }
                    Hand::Take(store, m) => {
                        self.get(mind, acts, here, store, tick, speed, FEEL_TICKS, 1, Some(m))
                    }
                    Hand::Lacking => {
                        Self::settle(acts, "no_tool");
                        acts.give_up_on(ground);
                    }
                }
            }
            Work::Deliver(_) | Work::Make(_) | Work::Await(_) if place != here => {
                self.travel_toward(mind, acts, here, place, tick, speed);
            }
            // At the workplace, with nothing yet to make it with: wait, and watch the store.
            Work::Await(_) => {}
            // The whole load at once (Amendment A-48): everything carried made of what this is
            // made of, and held on the same terms.
            Work::Deliver(thing) => {
                // Into a barrel or a bin, once one stands by it (Amendment A-64).
                let work = mind.own_int(REASON) == Some(REASON_WORK);
                let into = mind.own_entity(WORK_TO).filter(|s| work && *s != here);
                if into.is_some_and(|s| !self.beside(mind, acts, here, s, tick, speed)) {
                    return;
                }
                let at = into.unwrap_or(thing);
                if code != Some(STEP_DROP) || !same(at) || settled {
                    acts.set(STEP, Value::Int(STEP_DROP), "putting_down");
                    acts.set(OBJECT, Value::Entity(at), "putting_down");
                    if let Some(s) = into {
                        acts.set(ACT_DROP_INTO, Value::Entity(s), "putting_down");
                    }
                    let owner = mind.belief_entity(BELIEF_OWNER, thing);
                    let stuff = mind.weakest_material(thing);
                    for t in mind.carried() {
                        let alike = t == thing
                            || (stuff.is_some_and(|m| mind.made_only_of(t, m))
                                && mind.belief_entity(BELIEF_OWNER, t) == owner);
                        if alike {
                            acts.add(ACT_DROP, Value::Entity(t), "putting_down");
                        }
                    }
                }
            }
            Work::Make(recipe) => {
                if code != Some(STEP_MAKE) || felt {
                    acts.set(STEP, Value::Int(STEP_MAKE), "making");
                    acts.set(OBJECT, Value::Entity(recipe), "making");
                    acts.set(ACT_MAKE, Value::Entity(recipe), "making");
                }
            }
            Work::Claim(thing) => {
                if code != Some(STEP_CLAIM) || !same(thing) || felt {
                    acts.set(STEP, Value::Int(STEP_CLAIM), "claiming");
                    acts.set(OBJECT, Value::Entity(thing), "claiming");
                    acts.set(ACT_CLAIM, Value::Entity(thing), "claiming");
                }
            }
        }
    }

    /// Carry the plan to reach `goal` — a place, or a thing in a place — one step further, once
    /// the last step has had time to tell.
    pub(crate) fn travel_toward(
        &self,
        mind: &Mind,
        acts: &mut Acts,
        here: EntityId,
        goal: EntityId,
        tick: u64,
        speed: i64,
    ) {
        let Some(step) = mind.own(STEP) else {
            Self::go(acts, goal, speed, "resume");
            return;
        };
        if tick < step.provenance.tick + SETTLE_TICKS {
            return;
        }
        let blocked = mind.own(BLOCKED).map(|f| f.value) == Some(Value::Bool(true));
        let going = mind.own_entity(GOING_TO);
        let via = mind.own_entity(VIA);
        match step.value.as_int() {
            Some(STEP_GO) if blocked => {
                // The way is shut somewhere. Go to the first opening believed to be on it — or, if
                // that one is opened already, the one after (Amendment A-61). Steps across open
                // ground need no opening.
                let place = mind.place_of(goal);
                let mut openings = place.and_then(|p| mind.route(here, p)).unwrap_or_default();
                openings.retain(|h| mind.belief_entity(BELIEF_LEADS_TO, *h).is_some());
                let tried = openings.iter().position(|o| Some(*o) == via);
                match openings.get(tried.map_or(0, |i| i + 1)) {
                    Some(&opening) => {
                        acts.set(STEP, Value::Int(STEP_APPROACH), "way_shut");
                        acts.set(VIA, Value::Entity(opening), "way_shut");
                        acts.set(TRAVEL_TO, Value::Entity(opening), "way_shut");
                        acts.set(TRAVEL_SPEED, Value::Int(speed), "way_shut");
                    }
                    // Every opening on it is open, and still there is no way: by another way, if
                    // the mind knows one.
                    None => {
                        let around = openings.iter().rev().find(|o| {
                            place.is_some_and(|p| mind.route_avoiding(here, p, Some(**o)).is_some())
                        });
                        match around {
                            Some(&opening) => {
                                acts.give_up_on(opening);
                                Self::go(acts, goal, speed, "another_way");
                            }
                            None => Self::no_way(acts, goal),
                        }
                    }
                }
            }
            Some(STEP_GO) if going.is_none() => {
                // The walk ended short of the goal — or, for a thing in this place, beside it.
                if mind.place_of(goal) == Some(here) && !mind.knows_as_place(goal) {
                    acts.set(AT, Value::Entity(goal), "arrived");
                    Self::unheard(mind, acts, goal);
                    Self::settle(acts, "arrived");
                } else {
                    Self::go(acts, goal, speed, "resume");
                }
            }
            Some(STEP_APPROACH) if blocked => Self::no_way(acts, goal),
            Some(STEP_APPROACH) if going.is_none() => {
                if let Some(opening) = via {
                    acts.set(STEP, Value::Int(STEP_OPEN), "opening_the_way");
                    acts.set(ACT_OPEN, Value::Entity(opening), "opening_the_way");
                }
            }
            Some(
                STEP_FETCH | STEP_TAKE | STEP_CONSUME | STEP_PICK | STEP_DROP | STEP_MAKE
                | STEP_CLAIM | STEP_DIG | STEP_MEND | STEP_WORK,
            ) => Self::go(acts, goal, speed, "resume"),
            Some(STEP_OPEN) => {
                if via.is_some() && mind.own_entity(REFUSED) == via {
                    Self::settle(acts, "could_not_open");
                } else {
                    // Which it has opened, it keeps in mind.
                    acts.set(STEP, Value::Int(STEP_GO), "the_way_is_open");
                    acts.set(TRAVEL_TO, Value::Entity(goal), "the_way_is_open");
                    acts.set(TRAVEL_SPEED, Value::Int(speed), "the_way_is_open");
                }
            }
            _ => {}
        }
    }
}
