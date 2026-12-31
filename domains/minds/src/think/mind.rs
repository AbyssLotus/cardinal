//! One mind's view of itself and the world: its beliefs, and the ways it knows.

use super::*;

/// One mind's view of itself and the world: its beliefs and commitments, and nothing else.
pub(crate) struct Mind<'a> {
    pub(crate) view: &'a dyn CommittedView,
    pub(crate) me: EntityId,
    /// The openings that lately proved no way through (Amendment A-61): not counted on.
    pub(crate) shut: BTreeSet<EntityId>,
    /// The places it lately found no way to (Amendment A-74).
    pub(crate) no_way_to: BTreeSet<EntityId>,
    /// The tick up to which what it gave up on is old enough to try again (Amendment A-68).
    pub(crate) tries_again: u64,
    /// What each opening on a way costs, and each hour of walking (Amendment A-70).
    pub(crate) hop_cost: i64,
    pub(crate) walk_cost_per_hour: i64,
    /// Every place it knows a way to from where it stands, and what going there costs: for the
    /// openings on the way, and for the walk. Worked out once a thought, when first asked.
    pub(crate) reach: OnceCell<BTreeMap<EntityId, (i64, i64)>>,
}

impl Mind<'_> {
    pub(crate) fn own(&self, fact: FactType) -> Option<Fact> {
        self.view.read(FactKey::new(self.me, fact))
    }
    pub(crate) fn own_entity(&self, fact: FactType) -> Option<EntityId> {
        match self.own(fact)?.value {
            Value::Entity(e) => Some(e),
            _ => None,
        }
    }
    pub(crate) fn own_int(&self, fact: FactType) -> Option<i64> {
        self.own(fact)?.value.as_int()
    }
    /// One of the mind's dials — a motive or a style (Amendment A-51) — from 0 to 100; ordinary,
    /// if the mind has none set.
    pub(crate) fn dial(&self, fact: FactType, which: i64) -> i64 {
        self.view
            .read_all(FactKey::new(self.me, fact))
            .into_iter()
            .find_map(|f| match f.value.as_vec3() {
                Some([w, v, _]) if w == which => Some(v.clamp(0, 100)),
                _ => None,
            })
            .unwrap_or(ORDINARY)
    }
    /// One of the mind's own levels — felt hunger, felt fatigue — as it stands at `tick`
    /// (Amendment A-20).
    pub(crate) fn own_level(&self, fact: FactType, clock: SimClock, tick: u64) -> Option<i64> {
        let level = kernel::level::Level::from_value(self.own(fact)?.value)?;
        Some(level.at(clock, tick, 0, 10_000))
    }
    pub(crate) fn belief_entity(&self, fact: FactType, about: EntityId) -> Option<EntityId> {
        match self.view.read(FactKey::pair(self.me, fact, about))?.value {
            Value::Entity(e) => Some(e),
            _ => None,
        }
    }
    pub(crate) fn belief_int(&self, fact: FactType, about: EntityId) -> Option<i64> {
        self.view
            .read(FactKey::pair(self.me, fact, about))?
            .value
            .as_int()
    }

    /// Where the mind believes it stands.
    pub(crate) fn here(&self) -> Option<EntityId> {
        self.belief_entity(BELIEF_PLACE_OF, self.me)
    }

    /// What it holds of doing `deed` to `who`, where it believes them to be (Amendment A-134).
    pub(crate) fn holds(&self, deed: i64, who: EntityId) -> i64 {
        crate::customs::holds(self.view, self.me, deed, who, self.place_of(who))
    }

    /// The openings the mind believes in, by the place each is in: `place → [(opening, leads)]`.
    pub(crate) fn ways(&self) -> BTreeMap<EntityId, Vec<(EntityId, EntityId)>> {
        let mut ways: BTreeMap<EntityId, Vec<(EntityId, EntityId)>> = BTreeMap::new();
        for (opening, leads) in self.view.read_about(self.me, BELIEF_LEADS_TO) {
            if self.shut.contains(&opening) {
                continue;
            }
            let (Value::Entity(to), Some(from)) =
                (leads.value, self.belief_entity(BELIEF_PLACE_OF, opening))
            else {
                continue;
            };
            ways.entry(from).or_default().push((opening, to));
        }
        // Open ground (Amendments A-30, A-45): out of a place believed open into the place it is
        // believed to lie in, and into it from there, anywhere along its edge. The step is named
        // by the open place itself.
        for (place, walled) in self.view.read_about(self.me, BELIEF_WALLED) {
            if walled.value != Value::Bool(false) {
                continue;
            }
            if let Some(around) = self.belief_entity(BELIEF_PLACE_OF, place) {
                ways.entry(place).or_default().push((place, around));
                ways.entry(around).or_default().push((place, place));
            }
        }
        ways
    }

    /// How hard the mind believes a material is (Amendment A-45).
    pub(crate) fn hardness(&self, material: EntityId) -> Option<i64> {
        self.belief_int(BELIEF_HARDNESS, material)
    }

    /// How hard the mind believes `thing` is: as the softest of what it is believed made of.
    pub(crate) fn hardness_of(&self, thing: EntityId) -> Option<i64> {
        self.view
            .read_all(FactKey::pair(self.me, BELIEF_MADE_OF, thing))
            .into_iter()
            .filter_map(|m| match m.value {
                Value::Entity(m) => self.hardness(m),
                _ => None,
            })
            .min()
    }

    /// The material the mind believes `thing` would be mended with: the softest it is believed
    /// made of — what gave way (Amendment A-45).
    pub(crate) fn weakest_material(&self, thing: EntityId) -> Option<EntityId> {
        self.view
            .read_all(FactKey::pair(self.me, BELIEF_MADE_OF, thing))
            .into_iter()
            .filter_map(|m| match m.value {
                Value::Entity(m) => Some((self.hardness(m).unwrap_or(0), m)),
                _ => None,
            })
            .min()
            .map(|(_, m)| m)
    }

    /// Whether the mind believes `deposit` has something to give: stock in it, or, at a node,
    /// something worked loose (Amendment A-49).
    pub(crate) fn bears(&self, deposit: EntityId) -> bool {
        self.belief_int(BELIEF_STOCK, deposit)
            .is_some_and(|n| n > 0)
            || self.loose(deposit).is_some_and(|n| n > 0)
    }

    /// When the mind last learned what `deposit` bears (Amendment A-52).
    pub(crate) fn bears_seen(&self, deposit: EntityId) -> u64 {
        [BELIEF_STOCK, BELIEF_LOOSE]
            .into_iter()
            .filter_map(|f| self.view.read(FactKey::pair(self.me, f, deposit)))
            .map(|f| f.provenance.tick)
            .max()
            .unwrap_or(0)
    }

    /// How many units the mind believes lie loose at `deposit`, if it knows it for a node
    /// (Amendment A-49): worked before taken from.
    pub(crate) fn loose(&self, deposit: EntityId) -> Option<i64> {
        self.belief_int(BELIEF_LOOSE, deposit)
    }

    /// How good a tool the mind believes `thing` makes: as the poorest of what it is believed made
    /// of (Amendment A-49); none, if any of it is no tool.
    pub(crate) fn tool_quality(&self, thing: EntityId) -> i64 {
        self.view
            .read_all(FactKey::pair(self.me, BELIEF_MADE_OF, thing))
            .into_iter()
            .map(|m| match m.value {
                Value::Entity(m) => self.belief_int(BELIEF_TOOL_QUALITY, m).unwrap_or(0),
                _ => 0,
            })
            .min()
            .unwrap_or(0)
    }

    /// Whether the mind believes `thing` is a fixture: solid, not a piece to carry off and use
    /// (Amendment A-45).
    pub(crate) fn fixture(&self, thing: EntityId) -> bool {
        self.view
            .read(FactKey::pair(self.me, BELIEF_FIXTURE, thing))
            .is_some_and(|f| f.value == Value::Bool(true))
    }

    /// Whether the mind believes `thing` is made of `material` and nothing else.
    pub(crate) fn made_only_of(&self, thing: EntityId, material: EntityId) -> bool {
        let made = self
            .view
            .read_all(FactKey::pair(self.me, BELIEF_MADE_OF, thing));
        !made.is_empty() && made.iter().all(|m| m.value == Value::Entity(material))
    }

    /// What going from where it stands to `place` costs a choice (Amendment A-70): so much for each
    /// opening on the way, and so much for each hour of walking, as far as the mind can judge it by
    /// where it believes the openings and the places on the way to lie. Nothing where it is, or to its
    /// own hand; `None` if it knows no way.
    pub(crate) fn effort_to(&self, place: EntityId) -> Option<i64> {
        self.way_to(place).map(|(openings, walk)| openings + walk)
    }

    /// [`Self::effort_to`], for the openings on the way and for the walk apart.
    pub(crate) fn way_to(&self, place: EntityId) -> Option<(i64, i64)> {
        let here = self.here()?;
        if place == here || place == self.me {
            return Some((0, 0));
        }
        self.reach
            .get_or_init(|| self.efforts(here))
            .get(&place)
            .copied()
    }

    /// What going from `here` to each place the mind knows a way to costs, by the way of
    /// [`Self::route`].
    fn efforts(&self, here: EntityId) -> BTreeMap<EntityId, (i64, i64)> {
        let ways = self.ways();
        let lies = |thing| {
            self.view
                .read(FactKey::pair(self.me, BELIEF_LIES_AT, thing))
                .and_then(|f| f.value.as_vec3())
        };
        let far = |a: [i64; 3], b: [i64; 3]| {
            let sq: i128 = (0..2).map(|i| ((a[i] - b[i]) as i128).pow(2)).sum();
            kernel::fixed::isqrt(sq as u128) as i64
        };
        let speed = self.own_int(WALK_SPEED).unwrap_or(0);
        let cost = |hops: i64, cm: i64| {
            let walk = if speed > 0 {
                (cm as i128 * self.walk_cost_per_hour as i128 / (speed as i128 * 3_600)) as i64
            } else {
                0
            };
            (self.hop_cost * hops, walk)
        };
        let mut efforts = BTreeMap::new();
        let mut seen: BTreeSet<EntityId> = BTreeSet::from([here]);
        // How many openings, how far, and where in the place one comes to be, if one can tell.
        let mut queue: VecDeque<(EntityId, i64, i64, Option<[i64; 3]>)> =
            VecDeque::from([(here, 0, 0, None)]);
        while let Some((place, hops, cm, at)) = queue.pop_front() {
            for &(by, next) in ways.get(&place).into_iter().flatten() {
                if !seen.insert(next) {
                    continue;
                }
                let (walked, stands) = if by == place {
                    // Out over the edge of open ground: the same spot, in the frame around it.
                    let spot = lies(place).map(|o| {
                        let at = at.unwrap_or([0; 3]);
                        [o[0] + at[0], o[1] + at[1], o[2] + at[2]]
                    });
                    (0, spot)
                } else {
                    let to = lies(by);
                    let walked = at.zip(to).map_or(0, |(a, b)| far(a, b));
                    // In over the edge of open ground, to the middle of it; or through an opening,
                    // to the one that leads back.
                    let stands = if by == next {
                        Some([0; 3])
                    } else {
                        ways.get(&next)
                            .into_iter()
                            .flatten()
                            .find(|(back, to)| *to == place && *back != next)
                            .and_then(|(back, _)| lies(*back))
                    };
                    (walked, stands)
                };
                let (hops, cm) = (hops + 1, cm + walked);
                efforts.insert(next, cost(hops, cm));
                queue.push_back((next, hops, cm, stands));
            }
        }
        efforts
    }

    /// The openings on the shortest way the mind believes leads from `from` to `to` (empty when
    /// they are the same place), or `None` if it knows no way. Ties go to the lower ids.
    pub(crate) fn route(&self, from: EntityId, to: EntityId) -> Option<Vec<EntityId>> {
        self.route_avoiding(from, to, None)
    }

    /// [`Self::route`], by some way other than through `avoid` (Amendment A-61).
    pub(crate) fn route_avoiding(
        &self,
        from: EntityId,
        to: EntityId,
        avoid: Option<EntityId>,
    ) -> Option<Vec<EntityId>> {
        if from == to {
            return Some(Vec::new());
        }
        let ways = self.ways();
        let mut came: BTreeMap<EntityId, (EntityId, EntityId)> = BTreeMap::new();
        let mut seen: BTreeSet<EntityId> = BTreeSet::from([from]);
        let mut queue = VecDeque::from([from]);
        while let Some(place) = queue.pop_front() {
            for &(opening, next) in ways.get(&place).into_iter().flatten() {
                if avoid == Some(opening) || !seen.insert(next) {
                    continue;
                }
                came.insert(next, (place, opening));
                if next == to {
                    let mut path = Vec::new();
                    let mut at = to;
                    while let Some(&(prev, opening)) = came.get(&at) {
                        path.push(opening);
                        at = prev;
                    }
                    path.reverse();
                    return Some(path);
                }
                queue.push_back(next);
            }
        }
        None
    }

    /// The places the mind knows a way to from `here` within `hops` steps, and how many each takes,
    /// nearest first (Amendment A-57).
    pub(crate) fn near(&self, here: EntityId, hops: i64) -> Vec<(EntityId, i64)> {
        let ways = self.ways();
        let mut seen: BTreeSet<EntityId> = BTreeSet::from([here]);
        let mut found = Vec::new();
        let mut queue = VecDeque::from([(here, 0)]);
        while let Some((place, far)) = queue.pop_front() {
            if far == hops {
                continue;
            }
            for &(_, next) in ways.get(&place).into_iter().flatten() {
                if seen.insert(next) {
                    found.push((next, far + 1));
                    queue.push_back((next, far + 1));
                }
            }
        }
        found
    }

    /// Whether the mind knows `target` as a place one can be in: one it stands in, has felt the
    /// air of, or believes an opening leads to.
    pub(crate) fn knows_as_place(&self, target: EntityId) -> bool {
        self.here() == Some(target)
            || self.belief_int(BELIEF_WARMTH_OF, target).is_some()
            || self
                .view
                .read_about(self.me, BELIEF_LEADS_TO)
                .iter()
                .any(|(_, f)| f.value == Value::Entity(target))
    }

    /// The place the mind must reach to reach `target`: the target itself if it is a place,
    /// else where the mind believes the target is.
    pub(crate) fn place_of(&self, target: EntityId) -> Option<EntityId> {
        if self.knows_as_place(target) {
            Some(target)
        } else {
            self.belief_entity(BELIEF_PLACE_OF, target)
        }
    }

    /// Whether the mind is where `target` would take it: in it, or standing by it.
    pub(crate) fn at(&self, target: EntityId) -> bool {
        self.here() == Some(target) || self.own_entity(AT) == Some(target)
    }

    /// What the mind believes it carries, in ascending id.
    pub(crate) fn carried(&self) -> Vec<EntityId> {
        self.view
            .read_about(self.me, BELIEF_PLACE_OF)
            .into_iter()
            .filter(|(t, p)| *t != self.me && p.value == Value::Entity(self.me))
            .map(|(t, _)| t)
            .collect()
    }

    /// How much eating `thing` would ease, by what the mind believes it is made of.
    pub(crate) fn fed_by(&self, thing: EntityId) -> i64 {
        self.view
            .read_all(FactKey::pair(self.me, BELIEF_MADE_OF, thing))
            .into_iter()
            .filter_map(|m| match m.value {
                Value::Entity(m) => self.belief_int(BELIEF_NUTRITION, m),
                _ => None,
            })
            .max()
            .unwrap_or(0)
    }

    /// Something the mind believes it carries that would meet a need (Amendments A-13, A-16): made
    /// of `about`, or, with none given, of anything that feeds. The lowest id.
    pub(crate) fn to_eat_in_hand(&self, about: Option<EntityId>) -> Option<EntityId> {
        self.carried().into_iter().find(|thing| {
            self.view
                .read_all(FactKey::pair(self.me, BELIEF_MADE_OF, *thing))
                .into_iter()
                .any(|m| match (m.value, about) {
                    (Value::Entity(m), Some(substance)) => m == substance,
                    (Value::Entity(m), None) => {
                        self.belief_int(BELIEF_NUTRITION, m).is_some_and(|n| n > 0)
                    }
                    _ => false,
                })
        })
    }

    /// Whether the mind gave up trying to get `thing`, and has learned nothing newer of where it is
    /// since (Amendment A-18). Giving up fades as any memory does (Amendment A-68): once trusted no
    /// more than half, it is worth another try — else whoever found a field bare in a drought would
    /// never know that it had grown again.
    pub(crate) fn gave_up_on(&self, thing: EntityId) -> bool {
        let Some(gave_up) = self.belief_int(GAVE_UP_ON, thing) else {
            return false;
        };
        if gave_up <= self.tries_again as i64 {
            return false;
        }
        // Of a store, what it holds is news too (Amendment A-50); of a tree, what it bears
        // (Amendment A-52).
        let seen = |fact| {
            self.view
                .read(FactKey::pair(self.me, fact, thing))
                .map_or(0, |f| f.provenance.tick)
        };
        let learned = seen(BELIEF_PLACE_OF)
            .max(seen(BELIEF_STOCK))
            .max(seen(BELIEF_LOOSE))
            .max(self.held(thing).first().map_or(0, |(_, _, t)| *t));
        gave_up >= learned as i64
    }

    /// Whether the mind believes someone else owns `thing` (Amendment A-19): not the mind, and
    /// not its household — what is owned by its home is its own as much as anyone's there
    /// (Amendment A-26).
    pub(crate) fn others(&self, thing: EntityId) -> bool {
        self.belief_entity(BELIEF_OWNER, thing)
            .is_some_and(|owner| {
                owner != self.me
                    && Some(owner) != self.own_entity(HOME)
                    && Some(owner) != self.own_entity(FELT_HOUSEHOLD)
            })
    }

    /// What a unit of `material` costs the mind at `store`, by what it last saw there (Amendment
    /// A-64): nothing, if the store is its own or its household's; `None` if it is someone else's and
    /// nothing is sold there.
    pub(crate) fn price(&self, store: EntityId, material: EntityId) -> Option<i64> {
        if !self.others(store) {
            return Some(0);
        }
        self.view
            .read_all(FactKey::pair(self.me, BELIEF_HELD, store))
            .into_iter()
            .filter_map(|f| f.value.as_vec3())
            .find(|[m, _, _]| *m == material.raw() as i64)
            .map(|[_, _, price]| price)
            .filter(|price| *price > 0)
    }

    /// What the mind has to spend (Amendment A-64).
    pub(crate) fn coin(&self) -> i64 {
        self.own_int(FELT_COIN).unwrap_or(0)
    }

    /// Whether the mind may take `material` from `store`: it is its own, or it can pay; or, where
    /// nothing is sold, its own work names the store.
    pub(crate) fn open_to(&self, store: EntityId, material: EntityId) -> bool {
        match self.price(store, material) {
            Some(price) => price <= self.coin(),
            None => !self.others_store(store),
        }
    }

    /// What `thing` is worth to the mind: how much it likes the best of what it believes the thing
    /// is made of (Amendment A-19).
    pub(crate) fn worth(&self, thing: EntityId) -> i64 {
        self.view
            .read_all(FactKey::pair(self.me, BELIEF_MADE_OF, thing))
            .into_iter()
            .filter_map(|m| match m.value {
                Value::Entity(m) => self.belief_int(LIKES, m),
                _ => None,
            })
            .max()
            .unwrap_or(0)
    }

    /// Whether `thing` is what the mind's work carries, makes, or makes something of.
    pub(crate) fn works_with(&self, thing: EntityId) -> bool {
        let carries = self.own_entity(WORK_CARRIES);
        let recipe = self.own_entity(WORK_MAKES);
        let makes = recipe.and_then(|r| self.belief_entity(BELIEF_RECIPE_MAKES, r));
        let needs = recipe.is_some_and(|r| {
            self.view
                .read_all(FactKey::pair(self.me, BELIEF_RECIPE_NEEDS, r))
                .into_iter()
                .filter_map(|f| f.value.as_vec3())
                .any(|[m, _, _]| self.made_of(thing, EntityId::from_raw(m as u64)))
        });
        needs
            || [carries, makes]
                .into_iter()
                .flatten()
                .any(|m| self.made_of(thing, m))
    }

    /// Whether the mind believes `thing` is made of `material`.
    pub(crate) fn made_of(&self, thing: EntityId, material: EntityId) -> bool {
        self.view
            .read_all(FactKey::pair(self.me, BELIEF_MADE_OF, thing))
            .iter()
            .any(|m| m.value == Value::Entity(material))
    }

    /// What the mind believes `store` holds (Amendment A-50): each material, its whole units,
    /// and the tick it was seen so, the lowest material first.
    pub(crate) fn held(&self, store: EntityId) -> Vec<(EntityId, i64, u64)> {
        self.view
            .read_all(FactKey::pair(self.me, BELIEF_HELD, store))
            .into_iter()
            .filter_map(|f| {
                let [m, units, _] = f.value.as_vec3()?;
                Some((EntityId::from_raw(m as u64), units, f.provenance.tick))
            })
            .collect()
    }

    /// When the mind last learned what `store` holds; 0 if it knows of nothing there.
    pub(crate) fn held_seen(&self, store: EntityId) -> u64 {
        self.held(store)
            .iter()
            .map(|(_, _, seen)| *seen)
            .max()
            .unwrap_or(0)
    }

    /// Whether `place` is, to the mind, somewhere goods are kept: neither what bears them nor
    /// ground they are dug from.
    pub(crate) fn shelf(&self, place: EntityId) -> bool {
        [BELIEF_YIELDS, BELIEF_GROUND]
            .iter()
            .all(|fact| self.belief_entity(*fact, place).is_none())
    }

    /// Every store the mind believes holds anything, and what: `(store, material, units)`.
    pub(crate) fn stores(&self) -> Vec<(EntityId, EntityId, i64)> {
        self.view
            .read_about(self.me, BELIEF_HELD)
            .into_iter()
            .filter_map(|(store, f)| {
                let [m, units, _] = f.value.as_vec3()?;
                (units > 0).then_some((store, EntityId::from_raw(m as u64), units))
            })
            .collect()
    }

    /// Whether `store` is someone else's to the mind (Amendment A-50): as a thing is (A-19) — save
    /// a store its own job names, to take from or to keep.
    pub(crate) fn others_store(&self, store: EntityId) -> bool {
        self.others(store)
            && self.own_entity(WORK_FROM) != Some(store)
            && self.own_entity(WORK_TO) != Some(store)
    }

    /// The material the mind would take from `store` to meet a need (Amendment A-50): `about`, if
    /// it believes the store holds some; else the food it believes there that `worth` rates best
    /// (Amendment A-52: what eating it would relieve), the more filling among equals, then the
    /// lower id. `None` if `store` is no store the mind knows of food in.
    pub(crate) fn food_in(
        &self,
        store: EntityId,
        about: Option<EntityId>,
        worth: impl Fn(i64, i64) -> i64,
    ) -> Option<EntityId> {
        // Of what meets the need, what one can pay for, if there is any; else whatever there is
        // (Amendments A-64, A-76).
        let feeds = |m: EntityId| self.belief_int(BELIEF_NUTRITION, m).filter(|fed| *fed > 0);
        let mut held = self.held(store);
        held.retain(|(m, n, _)| *n > 0 && about.map_or(feeds(*m).is_some(), |a| a == *m));
        if held.iter().any(|(m, _, _)| self.open_to(store, *m)) {
            held.retain(|(m, _, _)| self.open_to(store, *m));
        }
        if about.is_some() {
            return held.first().map(|(m, _, _)| *m);
        }
        held.into_iter()
            .filter_map(|(m, n, _)| {
                let fed = feeds(m)?;
                Some((m, worth(fed, n), fed))
            })
            .min_by_key(|(m, w, fed)| (-w, -fed, *m))
            .map(|(m, _, _)| m)
    }
}
