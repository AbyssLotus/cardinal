//! Rule (Vol. III Ch. 9 *Institutions*, *Succession*; Amendments A-128 to A-132): who heads a town, by
//! what right, for how long, and how they come to lose it.
//!
//! How a town is governed is a world's to say: whom it has at its head, for how long, and how many sit
//! with them. Here that takes effect. Nobody falls because people are angry with them. They fall when
//! their time is up, when a council will have them no longer, when they give way, or when enough
//! people stand up against them, and too few with them. Each of those is somebody's doing, by an intent
//! that a player could use as well.

use crate::posts::{lives, young};
use crate::schema::{
    ACT_GOVERN, ACT_RISE, ACT_SIDE, ACT_VOTE, ACT_YIELD, AFFECTION, ANGER, BOND, BORN, COIN, FEAR,
    GOVERNMENT, HEAD, HEALTH, HOUSEHOLD, IMPRESSION, KIN, MEMBER, MOTIVE, PARENT, PEOPLE, RESPECT,
    RISING, SEAT, SIDES, SPOUSES, TEMPERAMENT, TERM, YOUTH,
};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::level::Level;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::{SimClock, Step};
use kernel::value::Value;
use std::cmp::Reverse;
use std::collections::BTreeMap;

kernel::world_rules! {
    /// How a town comes by a head, and is rid of one (Amendments A-85, A-130). Without these, one is head
    /// for life.
    pub struct HeadRules in "rules.heads" {
        /// How much each point counts for, by which someone takes another to be honest, kind, firm or a
        /// keeper of the rules more than most, when a town chooses its head (Amendment A-125); in
        /// hundredths of a percent of one person's fondness.
        fit_points,
        /// How many hours a rising lasts before it is seen who has the more people with them.
        rising_hours,
        /// How many of a town must stand up against its head to be rid of them, in percent, however few
        /// stand with them.
        win_percent,
    }
}

/// [`GOVERNMENT`]: whoever the town thinks best of.
pub const ACCLAIM: i64 = 1;
/// [`GOVERNMENT`]: whoever has the most votes.
pub const VOTE: i64 = 2;
/// [`GOVERNMENT`]: the last one's heir.
pub const BLOOD: i64 = 3;
/// [`GOVERNMENT`]: whoever people are most afraid of.
pub const FORCE: i64 = 4;
/// [`GOVERNMENT`]: whoever has the most coin.
pub const WEALTH: i64 = 5;
/// [`GOVERNMENT`]: the eldest.
pub const AGE: i64 = 6;
/// [`GOVERNMENT`]: each in turn.
pub const TURNS: i64 = 7;

/// By what name a world's file calls each way of coming to head a town.
pub const WAYS: &[(&str, i64)] = &[
    ("acclaim", ACCLAIM),
    ("vote", VOTE),
    ("blood", BLOOD),
    ("force", FORCE),
    ("wealth", WEALTH),
    ("age", AGE),
    ("turns", TURNS),
];

/// [`TERM`]: they came to it by the custom of the town.
pub const BY_CUSTOM: i64 = 1;
/// [`TERM`]: they took it, or kept it against the custom of the town.
pub const BY_FORCE: i64 = 2;

/// The dials that make a person want to lead (**Minds'**, Amendment A-51), and a dial's middle.
const STATUS: i64 = 10;
const POWER: i64 = 11;
const ORDINARY: i64 = 50;
/// How much a point of ambition counts for in a choice of head, in hundredths of a percent of
/// one person's fondness.
const AMBITION: i64 = 40;
/// The dials that make people think someone fit to lead them: honour, kindness, firmness, and minding
/// the rules — Minds'.
const FIT_TO_LEAD: [i64; 4] = [12, 14, 108, 109];
const HOUR_MS: u64 = 3_600_000;

const READS: &[FactType] = &[
    ACT_GOVERN,
    ACT_RISE,
    ACT_SIDE,
    ACT_VOTE,
    ACT_YIELD,
    AFFECTION,
    ANGER,
    BOND,
    BORN,
    COIN,
    FEAR,
    GOVERNMENT,
    HEAD,
    HEALTH,
    HOUSEHOLD,
    IMPRESSION,
    MEMBER,
    MOTIVE,
    PARENT,
    PEOPLE,
    RESPECT,
    RISING,
    SEAT,
    SIDES,
    TEMPERAMENT,
    TERM,
    YOUTH,
];
const WRITES: &[FactType] = &[
    ACT_GOVERN, ACT_RISE, ACT_SIDE, ACT_VOTE, ACT_YIELD, GOVERNMENT, HEAD, PEOPLE, RISING, SEAT,
    SIDES, TERM,
];

/// Who heads each town, and how they come to and lose it.
pub struct Rule {
    clock: SimClock,
    step: Step,
    rules: Option<HeadRules>,
}

/// A town, as it stands: who is of it and grown, who heads it, and how it is governed.
struct Town<'a> {
    view: &'a dyn CommittedView,
    clock: SimClock,
    rules: Option<HeadRules>,
    town: EntityId,
    people: Vec<EntityId>,
    head: Option<EntityId>,
    /// By which way it comes by its head, for how many days (nought for life), and how many sit with
    /// them.
    by: i64,
    term_days: i64,
    seats: i64,
}

fn entity(view: &dyn CommittedView, key: FactKey) -> Option<EntityId> {
    match view.read(key)?.value {
        Value::Entity(e) => Some(e),
        _ => None,
    }
}

impl<'a> Town<'a> {
    fn of(
        view: &'a dyn CommittedView,
        clock: SimClock,
        rules: Option<HeadRules>,
        town: EntityId,
    ) -> Self {
        let governed = view.read(FactKey::new(town, GOVERNMENT));
        let governed = governed.and_then(|f| f.value.as_vec3());
        let [by, term_days, seats] = governed.unwrap_or([ACCLAIM, 0, 0]);
        let mut people = view.holding(MEMBER, Value::Entity(town));
        // A person, and not a household; alive, and grown.
        people.retain(|p| {
            view.read(FactKey::new(*p, TEMPERAMENT)).is_some()
                && lives(view, *p)
                && !young(view, *p)
        });
        people.sort_unstable();
        Self {
            view,
            clock,
            rules,
            town,
            people,
            head: entity(view, FactKey::new(town, HEAD)),
            by,
            term_days,
            seats,
        }
    }

    fn level(&self, who: EntityId, fact: FactType, about: EntityId) -> i64 {
        let held = self.view.read(FactKey::pair(who, fact, about));
        held.and_then(|f| Level::from_value(f.value))
            .map_or(0, |l| l.at(self.clock, self.view.tick(), 0, 10_000))
    }

    fn int(&self, key: FactKey) -> Option<i64> {
        self.view.read(key).and_then(|f| f.value.as_int())
    }

    /// Who sits on its council, and is still one of its people.
    fn council(&self) -> Vec<EntityId> {
        let mut seated = self.view.holding(SEAT, Value::Entity(self.town));
        seated.retain(|s| self.people.contains(s));
        seated.sort_unstable();
        seated
    }

    /// How much ambition there is in `who`, for a choice of head.
    fn ambition(&self, who: EntityId) -> i64 {
        let dials = self.view.read_all(FactKey::new(who, MOTIVE)).into_iter();
        let dials = dials.filter_map(|f| f.value.as_vec3());
        dials
            .filter(|[which, _, _]| [STATUS, POWER].contains(which))
            .map(|[_, dial, _]| dial - ORDINARY)
            .sum::<i64>()
            * AMBITION
    }

    /// What the people of the town make of `who` between them: how fond of them they are, and how much
    /// they think of them (Amendment A-105); less how angry they are with them (Amendment A-120); and
    /// what they take them to be like: a town wants someone honest, kind and firm, who keeps to the rules
    /// (Amendment A-125).
    fn thought_of(&self, who: EntityId) -> i64 {
        let others = || self.people.iter().filter(|p| **p != who);
        let angry: i64 = others().map(|p| self.level(*p, ANGER, who)).sum();
        let fond: i64 = others()
            .flat_map(|p| [AFFECTION, RESPECT].map(|fact| FactKey::pair(*p, fact, who)))
            .filter_map(|key| self.int(key))
            .sum();
        let fit: i64 = others()
            .flat_map(|p| self.view.read_all(FactKey::pair(*p, IMPRESSION, who)))
            .filter_map(|f| f.value.as_vec3())
            .filter(|[which, _, _]| FIT_TO_LEAD.contains(which))
            .map(|[_, dial, _]| dial - ORDINARY)
            .sum();
        fond - angry + self.ambition(who) + fit * self.rules.map_or(0, |r| r.fit_points)
    }

    /// How strong a claim `who` has, by the way the town comes by its head.
    fn claim(&self, who: EntityId) -> i64 {
        match self.by {
            FORCE => {
                let afraid = self.people.iter().map(|p| self.level(*p, FEAR, who));
                afraid.sum::<i64>() + self.ambition(who)
            }
            WEALTH => {
                let house = entity(self.view, FactKey::new(who, HOUSEHOLD));
                let coin = |e| self.int(FactKey::new(e, COIN)).unwrap_or(0);
                coin(who) + house.map_or(0, coin)
            }
            AGE => -self.int(FactKey::new(who, BORN)).unwrap_or(0),
            _ => self.thought_of(who),
        }
    }

    /// Whoever of `among` has the best claim; the lowest id among equals.
    fn best(&self, among: &[EntityId], but: Option<EntityId>) -> Option<EntityId> {
        let could = among.iter().copied().filter(|p| Some(*p) != but);
        could.max_by_key(|p| (self.claim(*p), Reverse(*p)))
    }

    /// Whom `voters` would have: for whom there are how many votes, of those there could be; and among
    /// equals whoever heads the town, then the lowest id.
    fn votes(&self, voters: &[EntityId]) -> Option<(usize, EntityId)> {
        let mut count: BTreeMap<EntityId, usize> = BTreeMap::new();
        for voter in voters {
            let vote = entity(self.view, FactKey::new(*voter, ACT_VOTE));
            if let Some(whom) = vote.filter(|w| self.people.contains(w)) {
                *count.entry(whom).or_default() += 1;
            }
        }
        let most = |(who, n): (EntityId, usize)| (n, Some(who) == self.head, Reverse(who));
        count
            .into_iter()
            .map(most)
            .max()
            .map(|(n, _, who)| (n, who.0))
    }

    /// The heir of `last`: the eldest of their children, else whom they were married to, else the eldest
    /// of their kin; of those who are grown, and of the town.
    fn heir(&self, last: EntityId) -> Option<EntityId> {
        let eldest = |of: Vec<EntityId>| {
            let born = |p: &EntityId| self.int(FactKey::new(*p, BORN)).unwrap_or(0);
            of.into_iter().min_by_key(|p| (born(p), *p))
        };
        let is = |who: EntityId, fact, value| {
            self.view
                .read(FactKey::pair(who, fact, last))
                .map(|f| f.value)
                == Some(value)
        };
        let of = |test: &dyn Fn(EntityId) -> bool| {
            let others = self.people.iter().copied().filter(|p| *p != last);
            others.filter(|p| test(*p)).collect::<Vec<_>>()
        };
        let children = of(&|p| self.view.read(FactKey::pair(p, PARENT, last)).is_some());
        eldest(children)
            .or_else(|| eldest(of(&|p| is(p, BOND, Value::Int(SPOUSES)))))
            .or_else(|| eldest(of(&|p| is(p, BOND, Value::Int(KIN)))))
    }

    /// Who comes after `last` by the custom of the town, and what that is called; never `but`.
    fn next(
        &self,
        last: Option<EntityId>,
        but: Option<EntityId>,
    ) -> Option<(EntityId, &'static str)> {
        let council = self.council();
        let from = match self.seats > 0 && !council.iter().all(|c| Some(*c) == but) {
            true => &council,
            false => &self.people,
        };
        let voted = || {
            self.votes(from)
                .map(|(_, who)| who)
                .filter(|w| Some(*w) != but)
        };
        let found = match self.by {
            BLOOD => last.and_then(|l| self.heir(l)).map(|h| (h, "inherited")),
            // Nobody having voted, whoever it is goes on.
            VOTE => {
                let on = self
                    .head
                    .filter(|h| Some(*h) != but && self.people.contains(h));
                voted().or(on).map(|w| (w, "elected"))
            }
            TURNS => {
                let after = |p: &&EntityId| last.map_or(true, |l| **p > l);
                let next = self.people.iter().find(after).or(self.people.first());
                next.filter(|n| Some(**n) != but)
                    .map(|n| (*n, "took_their_turn"))
            }
            _ if self.seats > 0 => voted().map(|w| (w, "elected")),
            _ => None,
        };
        let why = match self.by {
            FORCE => "feared_most",
            WEALTH => "richest",
            AGE => "eldest",
            _ => "chosen",
        };
        found.or_else(|| self.best(from, but).map(|b| (b, why)))
    }
}

impl Rule {
    /// Look at each town as often as `step` says; risings by `rules`, if there are any.
    pub const fn new(clock: SimClock, step: Step, rules: Option<HeadRules>) -> Self {
        Self { clock, step, rules }
    }
}

impl System for Rule {
    fn id(&self) -> SystemId {
        SystemId::new("society.rule")
    }
    fn reads(&self) -> &'static [FactType] {
        READS
    }
    fn writes(&self) -> &'static [FactType] {
        WRITES
    }
    fn cadence(&self) -> Cadence {
        Cadence::EveryTick
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let look = ctx.tick() % self.step.period_ticks.max(1) == 0;
        let asked = [ACT_RISE, ACT_YIELD, ACT_GOVERN].map(|act| view.entities_with(act));
        if !look && asked.iter().all(Vec::is_empty) {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut push = |key: FactKey, change: Change, why: &'static str, from: Option<FactKey>| {
            let cause = Cause::new(why);
            out.push(
                Proposal::new(self.id(), key, ctx.basis_tick(), change, cause).because_of(from),
            );
        };
        let [risers, yielding, governing] = asked;
        for (act, who) in [
            (ACT_RISE, &risers),
            (ACT_YIELD, &yielding),
            (ACT_GOVERN, &governing),
        ] {
            for one in who {
                push(
                    FactKey::new(*one, act),
                    Change::Tombstone,
                    "considered",
                    None,
                );
            }
        }
        let now = self.clock.ms_at(view.tick());
        for id in view.entities_with(HEAD) {
            let town = Town::of(view, self.clock, self.rules, id);
            let key = |fact| FactKey::new(id, fact);
            let head = town.head.filter(|h| lives(view, *h));
            let rising = view.read(key(RISING)).and_then(|f| f.value.as_vec3());
            // Whoever sides with nobody in particular, when nobody has risen, sides with nobody.
            let clear = |act: FactType, push: &mut dyn FnMut(FactKey, Change, &'static str, Option<FactKey>)| {
                for who in &town.people {
                    if view.read(FactKey::new(*who, act)).is_some() {
                        push(FactKey::new(*who, act), Change::Tombstone, "over", None);
                    }
                }
            };
            // Someone new, or the same again: from now, by that right.
            let mut seated: Option<(EntityId, &'static str, i64, Option<FactKey>)> = None;
            let mut over: Option<&'static str> = None;
            let mut changed = false;

            // The head gives way: to whoever has risen against them, or to whoever would come after them.
            if let Some(h) = head.filter(|h| yielding.contains(h)) {
                let from = Some(FactKey::new(h, ACT_YIELD));
                match rising {
                    Some([leader, _, _]) => {
                        let leader = EntityId::from_raw(leader as u64);
                        seated = Some((leader, "gave_way", BY_CUSTOM, from));
                        over = Some("gave_way");
                    }
                    None => {
                        let next = town.next(Some(h), Some(h));
                        seated = next.map(|(n, _)| (n, "stepped_down", BY_CUSTOM, from));
                    }
                }
            }
            // Or has the town governed some other way: to be left in peace by those who have risen, if it
            // gives others a say; or to be rid of them, if not (Amendment A-132).
            let asks = head.filter(|h| governing.contains(h) && seated.is_none());
            let wants = asks.and_then(|h| view.read(FactKey::new(h, ACT_GOVERN)));
            if let (Some(h), Some([by, days, seats])) =
                (asks, wants.and_then(|f| f.value.as_vec3()))
            {
                let known = WAYS.iter().any(|(_, w)| *w == by) && days >= 0 && seats >= 0;
                let shares = seats > 0 || by == VOTE;
                if known && [by, days, seats] != [town.by, town.term_days, town.seats] {
                    let from = Some(FactKey::new(h, ACT_GOVERN));
                    let set = Change::Set(Value::Vec3([by, days, seats]));
                    let why = match (rising.is_some() && shares, by) {
                        (true, _) => "granted",
                        (_, FORCE) => "seized",
                        _ => "ordained",
                    };
                    push(key(GOVERNMENT), set, why, from);
                    let right = if by == FORCE { BY_FORCE } else { BY_CUSTOM };
                    push(key(TERM), Change::Set(Value::Int(right)), why, from);
                    clear(ACT_VOTE, &mut push);
                    changed = true;
                    if why == "granted" {
                        over = Some(why);
                    }
                }
            }
            // Someone calls on the town to be rid of its head.
            let calls = risers.iter().copied().find(|r| {
                let against = entity(view, FactKey::new(*r, ACT_RISE));
                against.is_some() && against == head && Some(*r) != head && town.people.contains(r)
            });
            if let (Some(leader), None, None, Some(_)) = (calls, rising, seated, self.rules) {
                let from = Some(FactKey::new(leader, ACT_RISE));
                let began = Value::Vec3([leader.raw() as i64, view.tick() as i64, 0]);
                push(key(RISING), Change::Set(began), "rose", from);
                // Whoever calls on the rest has said whose side they are on.
                let side = FactKey::new(leader, ACT_SIDE);
                let mine = Value::Entity(leader);
                if view.read(side).map(|f| f.value) != Some(mine) {
                    push(side, Change::Set(mine), "rose", from);
                }
                push(
                    key(SIDES),
                    Change::Set(Value::Vec3([1, 1, 0])),
                    "rose",
                    from,
                );
            }
            if look {
                // How many they are, for whoever has to reckon with it.
                let many = Value::Int(town.people.len() as i64);
                if view.read(key(PEOPLE)).map(|f| f.value) != Some(many) {
                    push(key(PEOPLE), Change::Set(many), "counted", None);
                }
                if let (Some([leader, began, _]), Some(r), None, None) =
                    (rising, self.rules, seated, over)
                {
                    let leader = EntityId::from_raw(leader as u64);
                    let stands_with = |whom: EntityId| {
                        let sides = town.people.iter().filter(|p| {
                            **p == whom || {
                                let side = entity(view, FactKey::new(**p, ACT_SIDE));
                                side == Some(whom) && **p != leader && Some(**p) != head
                            }
                        });
                        sides.count() as i64
                    };
                    let (for_, against) = (stands_with(leader), head.map_or(0, stands_with));
                    let lasted = now - self.clock.ms_at(began.max(0) as u64);
                    let enough = for_ * 100 >= town.people.len() as i64 * r.win_percent;
                    if for_ == 0 || head.is_none() {
                        over = Some("came_to_nothing");
                    } else if lasted >= r.rising_hours.max(1) as u64 * HOUR_MS {
                        // Whoever has as many with them as against them stays.
                        if for_ > against && enough {
                            seated = Some((leader, "overthrown", BY_FORCE, Some(key(SIDES))));
                            over = Some("won");
                        } else {
                            over = Some("put_down");
                        }
                    }
                    let sides = Value::Vec3([for_, against, 0]);
                    if over.is_none() && view.read(key(SIDES)).map(|f| f.value) != Some(sides) {
                        push(key(SIDES), Change::Set(sides), "took_sides", None);
                    }
                }
                if rising.is_none() {
                    clear(ACT_SIDE, &mut push);
                }
            }
            if let Some(why) = over {
                push(key(RISING), Change::Tombstone, why, None);
                push(key(SIDES), Change::Tombstone, why, None);
                clear(ACT_SIDE, &mut push);
            }
            let council = town.council();
            if look && seated.is_none() && !changed {
                let term = view.read(key(TERM)).map_or(0, |f| f.provenance.tick);
                let served = now.saturating_sub(self.clock.ms_at(term));
                let out_of_time =
                    town.term_days > 0 && served >= town.term_days as u64 * 24 * HOUR_MS;
                if head.is_none() {
                    let died = town.head.map(|h| FactKey::new(h, HEALTH));
                    let next = town.next(town.head, town.head);
                    if next.is_none() {
                        push(key(HEAD), Change::Tombstone, "gone", died);
                        continue;
                    }
                    seated = next.map(|(n, why)| (n, why, BY_CUSTOM, died));
                } else if out_of_time && rising.is_none() {
                    let from = Some(key(TERM));
                    // Whoever it is goes on, if nobody else comes forward.
                    let next = town.next(head, None).or(head.map(|h| (h, "chosen")));
                    seated = next.map(|(n, why)| (n, why, BY_CUSTOM, from));
                } else if town.seats > 0 && rising.is_none() {
                    // A council may be rid of a head at any time, if most of it would have someone else.
                    let votes = council.iter().filter_map(|c| {
                        entity(view, FactKey::new(*c, ACT_VOTE)).filter(|v| Some(*v) != head)
                    });
                    if votes.count() * 2 > council.len() {
                        let next = town.votes(&council).filter(|(_, w)| Some(*w) != head);
                        let next = next.map(|(_, w)| w).or_else(|| town.best(&council, head));
                        seated = next.map(|n| (n, "dismissed", BY_CUSTOM, None));
                    }
                }
            }
            if let Some((who, why, right, from)) = seated {
                if Some(who) != town.head {
                    push(key(HEAD), Change::Set(Value::Entity(who)), why, from);
                }
                push(key(TERM), Change::Set(Value::Int(right)), why, from);
                clear(ACT_VOTE, &mut push);
            }
            // Who sits with the head: as many as there are seats, whoever has the best claim to one.
            if look {
                let heads = seated.map(|(who, _, _, _)| who).or(town.head);
                let term_over = seated.is_some_and(|(_, why, _, _)| why != "dismissed");
                let mut sit: Vec<EntityId> = match term_over {
                    true => Vec::new(),
                    false => council
                        .iter()
                        .copied()
                        .filter(|c| Some(*c) != heads)
                        .collect(),
                };
                sit.truncate(town.seats.max(0) as usize);
                let mut could: Vec<EntityId> = town.people.clone();
                could.retain(|p| Some(*p) != heads && !sit.contains(p));
                could.sort_by_key(|p| (Reverse(town.claim(*p)), *p));
                let room = town.seats.max(0) as usize - sit.len();
                sit.extend(could.into_iter().take(room));
                for one in view.holding(SEAT, Value::Entity(id)) {
                    if !sit.contains(&one) {
                        push(
                            FactKey::new(one, SEAT),
                            Change::Tombstone,
                            "left_the_council",
                            None,
                        );
                    }
                }
                for one in sit {
                    if !council.contains(&one) {
                        let seat = Change::Set(Value::Entity(id));
                        push(FactKey::new(one, SEAT), seat, "joined_the_council", None);
                    }
                }
            }
        }
        out
    }
}
