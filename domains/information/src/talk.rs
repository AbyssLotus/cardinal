//! Talk (Vol. II Ch. 4; Amendment A-61): how what one mind believes comes to be believed by another.
//!
//! Whoever is awake and near enough hears. What they make of it is their own affair: they believe a
//! tale by how sure the teller was and how far they trust them, and now and then they hear not what
//! was said but what they were ready to. So news travels at the speed of people, from mouth to mouth,
//! and does not always arrive as it set out.

use crate::schema::*;
use crate::tales::{
    facts_of, known, remember, Account, Accounts, APOLOGISED, BETRAYED, BROKE, BURNED, CLEARED,
    COMFORTED, COURTED, EXTORTED, INSULTED, KILLED, LEFT, LIED, MARRIED, PLEADED, PLOTTED, REFUSED,
    REPROACHED, SPURNED, STRUCK, SURE, THANKED, THREATENED, TOOK,
};
use kernel::fact::{Cause, Fact, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::level::Level;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::{SimClock, Step};
use kernel::value::Value;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

kernel::world_rules! {
    /// How talk carries, and how far it is believed (Amendment A-61). Without these, no one hears.
    pub struct TalkRules in "rules.talk" {
        /// How near one must stand to hear what is said, in centimetres.
        earshot_cm,
        /// How far one trusts someone who is nothing to one, in percent. One trusts those one is
        /// fond of more, and those one is angry with less.
        trust_percent,
        /// How often, in percent, one with a grievance hears it confirmed in a tale of someone else.
        garble_percent,
        /// How much less, in percent, one believes whoever one has caught in a lie (Amendment A-92).
        liar_percent,
    }
}

/// [`ACT_SAY`]: passes the time.
pub const GREET: i64 = 1;
/// [`ACT_SAY`]: tells a tale, [`ACT_SAY_OF`]; laying it on [`ACT_SAY_AS`], if that names anyone.
pub const TELL: i64 = 2;
/// [`ACT_SAY`]: says what one knows of a thing, [`ACT_SAY_OF`], and the way there.
pub const WHERE: i64 = 3;
/// [`ACT_SAY`]: says one is hungry, and asks where there is food.
pub const HUNGRY: i64 = 4;
/// [`ACT_SAY`]: reproaches whom it is said to with a tale of what they did (Amendment A-62).
pub const REPROACH: i64 = 5;
/// [`ACT_SAY`]: is sorry for what a tale says one did to them.
pub const SORRY: i64 = 6;
/// [`ACT_SAY`]: thanks them for what a tale says they did.
pub const THANKS: i64 = 7;
/// [`ACT_SAY`]: asks them to bring one something, a thing or some of a material (Amendment A-63).
pub const BRING: i64 = 8;
/// [`ACT_SAY`]: asks them to come along.
pub const FOLLOW: i64 = 9;
/// [`ACT_SAY`]: asks them to strike someone.
pub const STRIKE: i64 = 10;
/// [`ACT_SAY`]: asks nothing more of them.
pub const STOP: i64 = 11;
/// [`ACT_SAY`]: will not do what they asked.
pub const REFUSE: i64 = 12;
/// [`ACT_SAY`]: will do what they asked.
pub const AGREE: i64 = 13;
/// [`ACT_SAY`]: insults them (Amendment A-82).
pub const INSULT: i64 = 14;
/// [`ACT_SAY`]: speaks up to them for someone, [`ACT_SAY_OF`], they are angry with (Amendment A-83).
pub const PLEAD: i64 = 15;
/// [`ACT_SAY`]: would do what they asked, but does not know how (Amendment A-81).
pub const CANNOT: i64 = 16;
/// [`ACT_SAY`]: threatens them (Amendment A-91).
pub const THREATEN: i64 = 17;

/// [`ACT_SAY`]: demands money of them, with threats (Amendment A-96).
pub const DEMAND: i64 = 18;
/// [`ACT_SAY`]: says that [`ACT_SAY_AS`] struck [`ACT_SAY_OF`], who did not (Amendment A-97).
pub const SLANDER: i64 = 19;
/// [`ACT_SAY`]: asks them to help be rid of the head of their town, [`ACT_SAY_OF`] (Amendment A-98).
pub const PLOT: i64 = 20;
/// [`ACT_SAY`]: comforts them (Amendment A-103).
pub const COMFORT: i64 = 21;
/// [`ACT_SAY`]: tells them in confidence of what one did, a tale, [`ACT_SAY_OF`] (Amendment A-108).
pub const CONFIDE: i64 = 22;
/// [`ACT_SAY`]: tells them one loves them (Amendment A-109).
pub const CONFESS: i64 = 23;
/// [`ACT_SAY`]: asks them to marry one (Amendment A-110).
pub const PROPOSE: i64 = 24;
/// [`ACT_SAY`]: is sweet to them (Amendment A-109).
pub const ENDEAR: i64 = 25;
/// [`ACT_SAY`]: tells them it is over (Amendment A-111).
pub const PART: i64 = 26;

/// [`ACT_SAY`]: makes them a present of some coin, to be thought well of (Amendment A-131).
pub const FAVOUR: i64 = 27;
/// [`ACT_SAY`]: hears them out, who have something against one (Amendment A-131).
pub const HEAR_OUT: i64 = 28;
/// [`ACT_SAY`]: says that what they have against one was the doing of [`ACT_SAY_OF`] (Amendment A-131).
pub const BLAME: i64 = 29;

/// The bond that saying something of `kind` offers: Society's kinds of bond.
const fn offers(kind: i64) -> Option<i64> {
    match kind {
        CONFESS => Some(1),
        PROPOSE => Some(3),
        _ => None,
    }
}

/// The deed that saying something of `kind` to someone is, if it is one (Amendment A-62).
const fn deed_of(kind: i64) -> Option<i64> {
    match kind {
        REPROACH => Some(REPROACHED),
        SORRY => Some(APOLOGISED),
        THANKS => Some(THANKED),
        REFUSE => Some(REFUSED),
        INSULT => Some(INSULTED),
        PLEAD => Some(PLEADED),
        THREATEN => Some(THREATENED),
        DEMAND => Some(EXTORTED),
        PLOT => Some(PLOTTED),
        COMFORT => Some(COMFORTED),
        CONFIDE => Some(crate::tales::CONFIDED),
        CONFESS | ENDEAR => Some(COURTED),
        PART => Some(LEFT),
        FAVOUR => Some(crate::tales::GAVE),
        HEAR_OUT => Some(crate::tales::HEARD_OUT),
        BLAME => Some(crate::tales::BLAMED),
        _ => None,
    }
}

const FULL: i64 = 10_000;
/// Less sure of a tale than this, one does not believe it at all.
const HEARSAY: i64 = 1_000;

fn entity(view: &dyn CommittedView, key: FactKey) -> Option<EntityId> {
    match view.read(key)?.value {
        Value::Entity(e) => Some(e),
        _ => None,
    }
}

fn int(view: &dyn CommittedView, key: FactKey) -> Option<i64> {
    view.read(key).and_then(|f| f.value.as_int())
}

fn entities(view: &dyn CommittedView, key: FactKey) -> BTreeSet<EntityId> {
    view.read_all(key)
        .into_iter()
        .filter_map(|f| match f.value {
            Value::Entity(e) => Some(e),
            _ => None,
        })
        .collect()
}

const EARSHOT_READS: &[FactType] = &[
    MIND_TEMPERAMENT,
    LIVING_HEALTH,
    LIVING_REST,
    PHYS_CONTAINED_IN,
    PHYS_POSITION,
    IN_EARSHOT,
];
const EARSHOT_WRITES: &[FactType] = &[IN_EARSHOT];

/// Who could hear one, were one to speak: everyone awake, in the same place, near enough.
pub struct Earshot {
    step: Step,
    rules: TalkRules,
}

impl Earshot {
    /// By `rules`, looking as often as `step` says.
    pub const fn new(step: Step, rules: TalkRules) -> Self {
        Self { step, rules }
    }
}

impl System for Earshot {
    fn id(&self) -> SystemId {
        SystemId::new("information.earshot")
    }
    fn reads(&self) -> &'static [FactType] {
        EARSHOT_READS
    }
    fn writes(&self) -> &'static [FactType] {
        EARSHOT_WRITES
    }
    fn cadence(&self) -> Cadence {
        self.step.cadence()
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let mut together: BTreeMap<EntityId, Vec<(EntityId, [i64; 3])>> = BTreeMap::new();
        for who in view.entities_with(MIND_TEMPERAMENT) {
            let awake = int(view, FactKey::new(who, LIVING_HEALTH)).unwrap_or(0) > 0
                && view.read(FactKey::new(who, LIVING_REST)).map(|f| f.value)
                    != Some(Value::Bool(true));
            if let (true, Some(place)) = (awake, entity(view, FactKey::new(who, PHYS_CONTAINED_IN)))
            {
                let at = view
                    .read(FactKey::new(who, PHYS_POSITION))
                    .and_then(|f| f.value.as_vec3())
                    .unwrap_or([0, 0, 0]);
                together.entry(place).or_default().push((who, at));
            }
        }
        let far = self.rules.earshot_cm.max(0) as i128;
        let mut now: BTreeMap<EntityId, BTreeSet<EntityId>> = BTreeMap::new();
        for company in together.values() {
            for (a, at) in company {
                for (b, to) in company {
                    let apart: i128 = (0..3).map(|i| ((at[i] - to[i]) as i128).pow(2)).sum();
                    if a != b && apart <= far * far {
                        now.entry(*a).or_default().insert(*b);
                    }
                }
            }
        }
        let mut minds: BTreeSet<EntityId> = now.keys().copied().collect();
        minds.extend(view.entities_with(IN_EARSHOT));
        let mut out = Vec::new();
        for mind in minds {
            let key = FactKey::new(mind, IN_EARSHOT);
            let before = entities(view, key);
            let near = now.remove(&mind).unwrap_or_default();
            let came = near.difference(&before).map(|e| (true, *e));
            let went = before.difference(&near).map(|e| (false, *e));
            for (came, other) in came.chain(went) {
                let (change, why) = if came {
                    (Change::Add(Value::Entity(other)), "within_earshot")
                } else {
                    (Change::Remove(Value::Entity(other)), "out_of_earshot")
                };
                out.push(Proposal::new(
                    self.id(),
                    key,
                    ctx.basis_tick(),
                    change,
                    Cause::new(why),
                ));
            }
        }
        out
    }
}

const HEARING_READS: &[FactType] = &[
    crate::schema::SOC_BOND,
    crate::schema::SOC_GATHERING,
    crate::schema::SOC_GATHERS_AT,
    crate::schema::SOC_HEAD,
    crate::schema::SOC_MEMBER,
    crate::schema::SOC_MOURNS,
    crate::schema::PHYS_CONTAINED_IN,
    IMPRESSION,
    MIND_STYLE,
    crate::schema::LIVING_YOUTH,
    HEARD,
    PROMISED,
    PLEDGED,
    TRUST,
    crate::schema::NAME,
    CONFIDED,
    CONFIDED_TO,
    ACT_SAY,
    ACT_SAY_TO,
    ACT_SAY_OF,
    ACT_SAY_AS,
    IN_EARSHOT,
    IN_SIGHT,
    PHYS_IN_VIEW,
    AFFECTION,
    FELT_ANGER,
    TALE,
    TALE_FROM,
    TALE_MADE_UP,
    TALE_KIND,
    TALE_BY,
    TALE_TO,
    TALE_OF,
    TALE_AMID,
    TALE_WHEN,
    PLACE_OF,
    MADE_OF,
    OWNER,
    YIELDS,
    STOCK,
    LOOSE,
    HELD,
    FIXTURE,
    WALLED,
    OPEN,
    LEADS_TO,
    LIES_AT,
    NUTRITION,
    HARDNESS,
    TOOL_QUALITY,
];
const HEARING_WRITES: &[FactType] = &[
    ACT_SAY,
    ACT_SAY_TO,
    ACT_SAY_OF,
    ACT_SAY_AS,
    HEARD,
    PROMISED,
    PLEDGED,
    CONFIDED,
    CONFIDED_TO,
    TALKED,
    TALE,
    TALE_KIND,
    TALE_BY,
    TALE_TO,
    TALE_OF,
    TALE_AMID,
    TALE_WHEN,
    TALE_FROM,
    TALE_MADE_UP,
    PLACE_OF,
    MADE_OF,
    OWNER,
    YIELDS,
    STOCK,
    LOOSE,
    HELD,
    FIXTURE,
    WALLED,
    OPEN,
    LEADS_TO,
    LIES_AT,
    NUTRITION,
    HARDNESS,
    TOOL_QUALITY,
];

/// Whether a belief is one that is passed on by telling, and so may be told of and seen at once.
pub fn told_of(fact: FactType) -> bool {
    HEARING_WRITES[HEARING_WRITES.len() - 13..].contains(&fact)
}

/// What is said is heard (Amendment A-61).
pub struct Hearing {
    clock: SimClock,
    rules: TalkRules,
    name_percent: i64,
}

/// What one hears told: by what, how sure one now is of it, how sure one was, and from whom.
struct Told {
    why: FactKey,
    sure: i64,
    was: i64,
    from: EntityId,
}

impl Hearing {
    /// By `rules`; where someone's name counts for `name_percent` in how far they are believed.
    pub const fn new(clock: SimClock, rules: TalkRules, name_percent: i64) -> Self {
        Self {
            clock,
            rules,
            name_percent,
        }
    }

    /// How far `listener` trusts what `speaker` says, in hundredths of a percent.
    fn trust(&self, view: &dyn CommittedView, listener: EntityId, speaker: EntityId) -> i64 {
        // Some believe anyone, and some nobody (Amendment A-123).
        let ready = dial(view, listener, MIND_STYLE, TRUSTFULNESS);
        let base = self.rules.trust_percent.clamp(0, 100) * 100 * ready / ORDINARY;
        let base = base.min(FULL);
        let fond = int(view, FactKey::pair(listener, AFFECTION, speaker)).unwrap_or(0);
        let angry = view
            .read(FactKey::pair(listener, FELT_ANGER, speaker))
            .and_then(|f| Level::from_value(f.value))
            .map_or(0, |l| l.at(self.clock, view.tick(), 0, FULL));
        // And how far their word has been good (Amendment A-106).
        let record = int(view, FactKey::pair(listener, TRUST, speaker)).unwrap_or(0) / 2;
        // And what they are known for (Amendment A-136).
        let name = int(view, FactKey::pair(listener, crate::schema::NAME, speaker)).unwrap_or(0);
        let record = record + name * self.name_percent / 100;
        let trusted = (base + (FULL - base) * fond / FULL - angry + record).clamp(0, FULL);
        // Whoever one takes for a liar one believes the less, and the plain-spoken the more (Amendment
        // A-125).
        let plain =
            crate::impressions::thinks(view, listener, speaker, crate::impressions::CANDOUR);
        let trusted = (trusted * (ORDINARY + plain) / (2 * ORDINARY)).min(FULL);
        // Once caught in a lie, one is not believed as one was, for as long as it is remembered
        // (Amendment A-92).
        let lied = view
            .read_about(listener, TALE)
            .into_iter()
            .any(|(tale, _)| {
                view.read(FactKey::new(tale, TALE_KIND)).map(|f| f.value) == Some(Value::Int(LIED))
                    && entity(view, FactKey::new(tale, TALE_BY)) == Some(speaker)
            });
        match lied {
            true => trusted * (100 - self.rules.liar_percent.clamp(0, 100)) / 100,
            false => trusted,
        }
    }

    /// Whom `listener` is angriest with, if anyone.
    fn grievance(&self, view: &dyn CommittedView, listener: EntityId) -> Option<EntityId> {
        view.read_about(listener, FELT_ANGER)
            .into_iter()
            .filter_map(|(who, f)| {
                let angry = Level::from_value(f.value)?.at(self.clock, view.tick(), 0, FULL);
                Some((angry, std::cmp::Reverse(who)))
            })
            .max()
            .filter(|(angry, _)| *angry > 0)
            .map(|(_, who)| who.0)
    }

    /// The openings, and the open places, on the way from `from` to `to` as `mind` believes it.
    pub(crate) fn way(
        view: &dyn CommittedView,
        mind: EntityId,
        from: EntityId,
        to: EntityId,
    ) -> Vec<EntityId> {
        Self::way_by(&[mind], view, from, to)
    }

    /// The same, as `minds` believe it between them: of what several know, the first's word is taken.
    pub(crate) fn way_by(
        minds: &[EntityId],
        view: &dyn CommittedView,
        from: EntityId,
        to: EntityId,
    ) -> Vec<EntityId> {
        let mut ways: BTreeMap<EntityId, Vec<(EntityId, EntityId)>> = BTreeMap::new();
        let place_of = |thing| {
            let mut said = minds.iter();
            said.find_map(|m| entity(view, FactKey::pair(*m, PLACE_OF, thing)))
        };
        let known = |fact| {
            let mut all = BTreeMap::new();
            for (thing, f) in minds.iter().flat_map(|m| view.read_about(*m, fact)) {
                all.entry(thing).or_insert(f.value);
            }
            all
        };
        for (opening, leads) in known(LEADS_TO) {
            if let (Value::Entity(next), Some(at)) = (leads, place_of(opening)) {
                ways.entry(at).or_default().push((opening, next));
            }
        }
        for (place, walled) in known(WALLED) {
            if walled == Value::Bool(false) {
                if let Some(around) = place_of(place) {
                    ways.entry(place).or_default().push((place, around));
                    ways.entry(around).or_default().push((place, place));
                }
            }
        }
        let mut came: BTreeMap<EntityId, (EntityId, EntityId)> = BTreeMap::new();
        let mut queue = VecDeque::from([from]);
        while let Some(at) = queue.pop_front() {
            if at == to {
                break;
            }
            for &(by, next) in ways.get(&at).into_iter().flatten() {
                if next != from && !came.contains_key(&next) {
                    came.insert(next, (at, by));
                    queue.push_back(next);
                }
            }
        }
        let mut path = Vec::new();
        let mut at = to;
        while let Some(&(prev, by)) = came.get(&at) {
            path.push(by);
            at = prev;
        }
        path
    }

    /// `listener` hears `tale` from `speaker`, to be believed `as_told`: heard from more than one, one
    /// is surer.
    fn take_up(
        view: &dyn CommittedView,
        told: &mut BTreeMap<(EntityId, EntityId), Told>,
        listener: EntityId,
        tale: EntityId,
        as_told: i64,
        speaker: EntityId,
        why: FactKey,
    ) {
        let was = view
            .read(FactKey::pair(listener, TALE, tale))
            .and_then(|f| f.value.as_vec3())
            .map_or(0, |[sure, _, _]| sure);
        let slot = told.entry((listener, tale)).or_insert(Told {
            why,
            sure: was,
            was,
            from: speaker,
        });
        if slot.sure < SURE {
            let more = (FULL - slot.sure) * as_told / FULL;
            slot.sure += if slot.sure == 0 { as_told } else { more / 2 };
            slot.from = speaker;
        }
    }

    /// What `speaker` tells of `thing`: everything they believe of it, of what it is made of or
    /// gives, and of the way there. Hearsay of how much there is of something is not passed on.
    fn tells_of(
        view: &dyn CommittedView,
        speaker: EntityId,
        thing: EntityId,
    ) -> Vec<(FactType, EntityId, Fact)> {
        let mut said = Vec::new();
        let mut say = |about: EntityId, facts: &[FactType]| {
            for fact in facts {
                for f in view.read_all(FactKey::pair(speaker, *fact, about)) {
                    let count = [STOCK, LOOSE, HELD].contains(fact);
                    if !(count && f.provenance.cause.event() == "told") {
                        said.push((*fact, about, f));
                    }
                }
            }
        };
        say(
            thing,
            &[
                PLACE_OF, MADE_OF, OWNER, YIELDS, STOCK, LOOSE, HELD, FIXTURE, WALLED, LIES_AT,
            ],
        );
        let here = entity(view, FactKey::pair(speaker, PLACE_OF, speaker));
        let place = entity(view, FactKey::pair(speaker, PLACE_OF, thing));
        for (from, to) in [(here, Some(thing)), (here, place)] {
            if let (Some(from), Some(to)) = (from, to) {
                for by in Self::way(view, speaker, from, to) {
                    say(by, &[PLACE_OF, LEADS_TO, LIES_AT, OPEN, WALLED]);
                }
            }
        }
        let mut stuff: BTreeSet<EntityId> = entities(view, FactKey::pair(speaker, MADE_OF, thing));
        stuff.extend(entity(view, FactKey::pair(speaker, YIELDS, thing)));
        for f in view.read_all(FactKey::pair(speaker, HELD, thing)) {
            stuff.extend(
                f.value
                    .as_vec3()
                    .map(|[m, _, _]| EntityId::from_raw(m as u64)),
            );
        }
        for m in stuff {
            say(m, &[NUTRITION, HARDNESS, TOOL_QUALITY]);
        }
        said
    }
}

impl System for Hearing {
    fn id(&self) -> SystemId {
        // Before perception, so that where the two would say different things in one tick, what is
        // seen stands (see the domain's `compose`).
        SystemId::new("information.hearing")
    }
    fn reads(&self) -> &'static [FactType] {
        HEARING_READS
    }
    fn writes(&self) -> &'static [FactType] {
        HEARING_WRITES
    }
    fn cadence(&self) -> Cadence {
        Cadence::EveryTick
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let basis = ctx.basis_tick();
        let mut out = Vec::new();
        let mut push = |key: FactKey, change: Change, why: &'static str, from: Option<FactKey>| {
            out.push(
                Proposal::new(self.id(), key, basis, change, Cause::new(why)).because_of(from),
            );
        };
        // What each comes to believe this tick, whoever they hear it from: one belief of a thing.
        let mut told: BTreeMap<(EntityId, EntityId), Told> = BTreeMap::new();
        let mut variants: BTreeMap<Account, EntityId> = BTreeMap::new();
        let mut learned: BTreeSet<(EntityId, FactType, EntityId)> = BTreeSet::new();
        let mut heard: BTreeSet<EntityId> = BTreeSet::new();
        // What each comes to doubt: how sure they still are of it, from whom they had it, and why.
        let mut doubted: BTreeMap<(EntityId, EntityId), (i64, i64, FactKey)> = BTreeMap::new();
        // And what they learn by it: who did nothing after all, and who lied.
        let mut learnt = Accounts::new();
        for speaker in view.entities_with(ACT_SAY) {
            let act = FactKey::new(speaker, ACT_SAY);
            let kind = int(view, act).unwrap_or(0);
            let of = entity(view, FactKey::new(speaker, ACT_SAY_OF));
            let to = entity(view, FactKey::new(speaker, ACT_SAY_TO));
            let laid_on = entity(view, FactKey::new(speaker, ACT_SAY_AS));
            for fact in [ACT_SAY, ACT_SAY_TO, ACT_SAY_OF, ACT_SAY_AS] {
                if view.read(FactKey::new(speaker, fact)).is_some() {
                    push(FactKey::new(speaker, fact), Change::Tombstone, "said", None);
                }
            }
            let near = entities(view, FactKey::new(speaker, IN_EARSHOT));
            if to.is_some_and(|t| !near.contains(&t)) {
                continue; // no one there to hear it
            }
            // Words of love are for the grown, whoever says them, and to whom (Amendment A-117).
            let young = |who| {
                view.read(FactKey::new(who, crate::schema::LIVING_YOUTH))
                    .is_some()
            };
            if matches!(kind, CONFESS | PROPOSE | ENDEAR)
                && (young(speaker) || to.is_some_and(young))
            {
                continue;
            }
            for &listener in &near {
                let mine = to.is_none() || to == Some(listener);
                if mine {
                    let what = Value::Vec3([kind, of.map_or(0, |o| o.raw() as i64), 0]);
                    let key = FactKey::pair(listener, HEARD, speaker);
                    push(key, Change::Set(what), "heard", Some(act));
                }
                if to == Some(listener) {
                    for (a, b) in [(speaker, listener), (listener, speaker)] {
                        if heard.insert(a) {
                            let with = Change::Set(Value::Entity(b));
                            push(FactKey::new(a, TALKED), with, "talked", Some(act));
                        }
                    }
                }
            }
            // Whoever is told that one will do as they asked has one's word for it, until they ask
            // nothing more (Amendment A-77).
            if let Some(whom) = to {
                let asked = view.read(FactKey::pair(speaker, HEARD, whom));
                let asked = asked.and_then(|f| f.value.as_vec3());
                let word = FactKey::pair(whom, PROMISED, speaker);
                let had = FactKey::pair(speaker, PROMISED, whom);
                match (kind, asked) {
                    (AGREE, Some([BRING | STRIKE, _, _])) => {
                        let what = asked.unwrap_or_default();
                        push(
                            word,
                            Change::Set(Value::Vec3(what)),
                            "gave_their_word",
                            Some(act),
                        );
                    }
                    // A bond is offered, and taken, or not (Amendment A-109).
                    (CONFESS | PROPOSE | PART, _) => {
                        let bond = [offers(kind).unwrap_or(0), view.tick() as i64, 0];
                        let mine = FactKey::pair(speaker, PLEDGED, whom);
                        push(mine, Change::Set(Value::Vec3(bond)), "said", Some(act));
                        let theirs = FactKey::pair(whom, PLEDGED, speaker);
                        if kind == PART && view.read(theirs).is_some() {
                            push(theirs, Change::Tombstone, "over", Some(act));
                        }
                    }
                    (AGREE, Some([asked @ (CONFESS | PROPOSE), _, _])) => {
                        let bond = [offers(asked).unwrap_or(0), view.tick() as i64, 0];
                        let mine = FactKey::pair(speaker, PLEDGED, whom);
                        push(mine, Change::Set(Value::Vec3(bond)), "said", Some(act));
                    }
                    (REFUSE, Some([CONFESS | PROPOSE, _, _])) => {
                        let theirs = FactKey::pair(whom, PLEDGED, speaker);
                        if view.read(theirs).is_some() {
                            push(theirs, Change::Tombstone, "turned_down", Some(act));
                        }
                    }
                    (STOP, _) if view.read(had).is_some() => {
                        push(had, Change::Tombstone, "let_off", Some(act));
                    }
                    _ => {}
                }
            }
            // Some words are deeds, and everyone who hears them has a tale of it.
            // A plot is against whoever it is about, not whom it is confided to (Amendment A-98).
            let whom = if kind == PLOT { of } else { to };
            // What an answer is goes by what was asked (Amendments A-109, A-110).
            let asked = to.and_then(|t| view.read(FactKey::pair(speaker, HEARD, t)));
            let asked = asked.and_then(|f| f.value.as_vec3());
            let done = match (kind, asked) {
                (REFUSE, Some([CONFESS | PROPOSE, _, _])) => Some(SPURNED),
                (AGREE, Some([CONFESS, _, _])) => Some(COURTED),
                (AGREE, Some([PROPOSE, _, _])) => Some(MARRIED),
                _ => deed_of(kind),
            };
            if let (Some(done), Some(whom)) = (done, whom) {
                let account = Account {
                    kind: done,
                    by: Some(speaker),
                    to: whom,
                    of: of.filter(|_| [PLEAD, BLAME].contains(&kind)),
                };
                // A plot is one deed, whoever else is asked into it that month (Amendment A-98).
                let hours = match kind {
                    PLOT => 30 * 24,
                    ENDEAR => 24,
                    _ => 12,
                };
                let amid = crate::amid::amid(view, &account);
                let old = known(view, self.clock, &account, amid, hours * 3_600_000);
                let tale = old.unwrap_or_else(|| {
                    let new = ctx.new_entity();
                    for (fact, value) in facts_of(&account, amid, self.clock.ms_at(view.tick())) {
                        push(
                            FactKey::new(new, fact),
                            Change::Set(value),
                            "said",
                            Some(act),
                        );
                    }
                    new
                });
                for &mind in near.iter().chain([&speaker]) {
                    if view.read(FactKey::pair(mind, TALE, tale)).is_none() {
                        let sure = Value::Vec3([SURE, mind.raw() as i64, 0]);
                        push(
                            FactKey::pair(mind, TALE, tale),
                            Change::Set(sure),
                            "heard_it",
                            Some(act),
                        );
                    }
                }
            }
            // A blow that nobody struck (Amendment A-97): told as if it had been. Whoever is said to have
            // struck it, or to have been struck, knows better.
            if let (SLANDER, Some(whom), Some(by)) = (kind, of, laid_on) {
                let account = Account {
                    kind: STRUCK,
                    by: Some(by),
                    to: whom,
                    of: None,
                };
                let amid = crate::amid::amid(view, &account);
                let old = known(view, self.clock, &account, amid, 24 * 3_600_000);
                let tale = old.unwrap_or_else(|| {
                    let new = ctx.new_entity();
                    let mut facts = facts_of(&account, amid, self.clock.ms_at(view.tick()));
                    facts.push((TALE_MADE_UP, Value::Entity(speaker)));
                    for (fact, value) in facts {
                        push(
                            FactKey::new(new, fact),
                            Change::Set(value),
                            "made_up",
                            Some(act),
                        );
                    }
                    new
                });
                for &listener in &near {
                    if listener == by || listener == whom {
                        let lie = Account {
                            kind: LIED,
                            by: Some(speaker),
                            to: by,
                            of: None,
                        };
                        let entry = learnt.entry(lie);
                        let new = || (vec![speaker], act, 12 * 3_600_000);
                        entry.or_insert_with(new).0.push(listener);
                        continue;
                    }
                    let as_told = SURE * self.trust(view, listener, speaker) / FULL;
                    if as_told >= HEARSAY {
                        Self::take_up(view, &mut told, listener, tale, as_told, speaker, act);
                    }
                }
            }
            if let (TELL | REPROACH | SORRY | CONFIDE, Some(tale)) = (kind, of) {
                let from = FactKey::pair(speaker, TALE, tale);
                let Some([sure, _, _]) = view.read(from).and_then(|f| f.value.as_vec3()) else {
                    continue; // one can only tell what one has
                };
                // Told in confidence, one knows it was; and whoever told it knows whom they told
                // (Amendment A-108).
                if let (CONFIDE, Some(whom)) = (kind, to) {
                    for (one, fact, other) in
                        [(whom, CONFIDED, speaker), (speaker, CONFIDED_TO, whom)]
                    {
                        let key = FactKey::pair(one, fact, tale);
                        push(
                            key,
                            Change::Set(Value::Entity(other)),
                            "in_confidence",
                            Some(act),
                        );
                    }
                }
                // Hearing it from anyone who did not see it, they know who told.
                let saw_it = sure == SURE
                    && view
                        .read(from)
                        .and_then(|f| f.value.as_vec3())
                        .is_some_and(|[_, whence, _]| whence == speaker.raw() as i64);
                if kind != CONFIDE && !saw_it {
                    for &listener in &near {
                        let told = FactKey::pair(listener, CONFIDED_TO, tale);
                        if let Some(friend) = entity(view, told).filter(|f| *f != listener) {
                            let account = Account {
                                kind: BETRAYED,
                                by: Some(friend),
                                to: listener,
                                of: Some(tale),
                            };
                            let new = || (Vec::new(), act, 30 * 24 * 3_600_000);
                            let entry = learnt.entry(account).or_insert_with(new);
                            entry.0.push(listener);
                            if near.contains(&friend) || friend == speaker {
                                entry.0.push(friend);
                            }
                        }
                    }
                }
                let read = |fact| entity(view, FactKey::new(tale, fact));
                let (Some(done), Some(whom)) =
                    (int(view, FactKey::new(tale, TALE_KIND)), read(TALE_TO))
                else {
                    continue;
                };
                let as_is = Account {
                    kind: done,
                    by: read(TALE_BY),
                    to: whom,
                    of: read(TALE_OF),
                };
                let when = int(view, FactKey::new(tale, TALE_WHEN)).unwrap_or(0).max(0) as u64;
                // Whoever it is laid on, and whoever saw who did it, knows it for a lie
                // (Amendment A-92). Whoever did it says nothing.
                if let Some(blamed) = laid_on.filter(|b| as_is.by != Some(*b)) {
                    let caught: Vec<EntityId> = near
                        .iter()
                        .copied()
                        .filter(|l| as_is.by != Some(*l))
                        .filter(|l| {
                            let held = view.read(FactKey::pair(*l, TALE, tale));
                            let held = held.and_then(|f| f.value.as_vec3());
                            *l == blamed || held.is_some_and(|[_, from, _]| from == l.raw() as i64)
                        })
                        .collect();
                    if !caught.is_empty() {
                        let account = Account {
                            kind: LIED,
                            by: Some(speaker),
                            to: blamed,
                            of: None,
                        };
                        let amid = crate::amid::amid(view, &account);
                        let old = known(view, self.clock, &account, amid, 12 * 3_600_000);
                        let lie = old.unwrap_or_else(|| {
                            let new = ctx.new_entity();
                            let now = self.clock.ms_at(view.tick());
                            for (fact, value) in facts_of(&account, amid, now) {
                                let key = FactKey::new(new, fact);
                                push(key, Change::Set(value), "lied", Some(act));
                            }
                            new
                        });
                        for mind in caught.into_iter().chain([speaker]) {
                            let key = FactKey::pair(mind, TALE, lie);
                            if view.read(key).is_none() {
                                let sure = Value::Vec3([SURE, mind.raw() as i64, 0]);
                                push(key, Change::Set(sure), "knew_better", Some(act));
                            }
                        }
                    }
                }
                // Whoever is blamed in it for what they did not do says so; and so does whoever it was
                // never done to (Amendment A-97). Everyone there who believed it is the less sure, by
                // how far they trust whoever says so.
                let maker = read(TALE_MADE_UP);
                let wrong = maker.is_some() || read(TALE_FROM).is_some();
                let denies = |l: EntityId| {
                    laid_on.is_none()
                        && ((wrong && as_is.by == Some(l)) || (maker.is_some() && whom == l))
                };
                let deniers: Vec<EntityId> = near.iter().copied().filter(|l| denies(*l)).collect();
                for &mind in near.iter().chain([&speaker]).filter(|m| !denies(**m)) {
                    let held = view.read(FactKey::pair(mind, TALE, tale));
                    let Some([sure, from, _]) = held.and_then(|f| f.value.as_vec3()) else {
                        continue;
                    };
                    let trusted = deniers.iter().map(|d| self.trust(view, mind, *d)).max();
                    if let Some(trusted) = trusted.filter(|_| from != mind.raw() as i64) {
                        let left = sure - sure * trusted / FULL;
                        doubted.insert((mind, tale), (left, from, act));
                    }
                }
                let heard_wrong = read(TALE_FROM).is_some();
                for &listener in &near {
                    if as_is.by == Some(listener) || laid_on == Some(listener) {
                        continue; // one knows what one did, and did not
                    }
                    if !deniers.is_empty() {
                        continue; // nobody takes up what is denied to their face
                    }
                    let saw = view.read(FactKey::pair(listener, TALE, tale));
                    let saw = saw.and_then(|f| f.value.as_vec3());
                    if laid_on.is_some() && saw.is_some_and(|[_, f, _]| f == listener.raw() as i64)
                    {
                        continue; // and what one saw
                    }
                    let mut by = laid_on.or(as_is.by);
                    // Now and then one hears what one was ready to: that a wrong was done by whoever
                    // one already has a grievance against.
                    let mut rng = ctx.rng(listener.raw() ^ tale.raw().rotate_left(17));
                    let wrong = [TOOK, STRUCK, BURNED, BROKE, KILLED].contains(&done);
                    // The worse one's memory, the likelier.
                    let muddles = 2 * ORDINARY - dial(view, listener, MIND_STYLE, MEMORY);
                    let garbles = self.rules.garble_percent.max(0) * muddles / ORDINARY;
                    // But one mishears only what is news, and what has been got wrong once is passed on as
                    // it is: or every tale would breed others without end (Amendment A-127).
                    let news = saw.is_none() && !heard_wrong;
                    if wrong && news && rng.below(100) < garbles as u64 {
                        by = self
                            .grievance(view, listener)
                            .filter(|g| *g != whom && *g != speaker)
                            .or(by);
                    }
                    let heard_as = if by == as_is.by || by == Some(listener) {
                        tale
                    } else {
                        let other = Account { by, ..as_is };
                        let now = self.clock.ms_at(view.tick());
                        let since = now.saturating_sub(when).saturating_add(86_400_000);
                        // What it was done amid is as it was, whoever is said to have done it.
                        let amid = int(view, FactKey::new(tale, TALE_AMID)).unwrap_or(0);
                        *variants.entry(other).or_insert_with(|| {
                            known(view, self.clock, &other, amid, since).unwrap_or_else(|| {
                                let new = ctx.new_entity();
                                let mut facts = facts_of(&other, amid, when);
                                facts.push((TALE_FROM, Value::Entity(tale)));
                                for (fact, value) in facts {
                                    let key = FactKey::new(new, fact);
                                    push(key, Change::Set(value), "misheard", Some(from));
                                }
                                new
                            })
                        })
                    };
                    let trusted = self.trust(view, listener, speaker);
                    let as_told = sure * trusted / FULL;
                    if as_told < HEARSAY {
                        continue;
                    }
                    Self::take_up(view, &mut told, listener, heard_as, as_told, speaker, from);
                }
            }
            // Asked to fetch a thing, one is told where it is.
            if let (WHERE | BRING, Some(thing)) = (kind, of) {
                for (fact, about, said) in Self::tells_of(view, speaker, thing) {
                    for &listener in &near {
                        let key = FactKey::pair(listener, fact, about);
                        let known = view.read_all(key);
                        // What one sees, or learned since, one knows better.
                        let in_sight = [IN_SIGHT, PHYS_IN_VIEW]
                            .iter()
                            .any(|s| entities(view, FactKey::new(listener, *s)).contains(&about));
                        let newer = known
                            .iter()
                            .any(|f| f.provenance.tick >= said.provenance.tick);
                        if in_sight || about == listener || newer {
                            continue;
                        }
                        let from = Some(FactKey::pair(speaker, fact, about));
                        if [MADE_OF, HELD].contains(&fact) {
                            if learned.insert((listener, fact, about)) {
                                for old in &known {
                                    push(key, Change::Remove(old.value), "told", from);
                                }
                            }
                            if !known.iter().any(|f| f.value == said.value) {
                                push(key, Change::Add(said.value), "told", from);
                            }
                        } else if learned.insert((listener, fact, about))
                            && !known.iter().any(|f| f.value == said.value)
                        {
                            push(key, Change::Set(said.value), "told", from);
                        }
                    }
                }
            }
        }
        for ((listener, tale), t) in told {
            if t.sure > t.was && !doubted.contains_key(&(listener, tale)) {
                // Surer now of this than of another account of the same deed, one lets go of that
                // one; and whoever was blamed in it is cleared (Amendment A-93).
                for (other, f) in view.read_about(listener, TALE) {
                    let from = |a, b| entity(view, FactKey::new(a, TALE_FROM)) == Some(b);
                    let sure = f.value.as_vec3().map_or(SURE, |[sure, _, _]| sure);
                    if !(from(other, tale) || from(tale, other)) || sure >= t.sure {
                        continue;
                    }
                    let gone = FactKey::pair(listener, TALE, other);
                    let learned = Some(t.why);
                    push(gone, Change::Tombstone, "knows_better", learned);
                    let blamed = entity(view, FactKey::new(other, TALE_BY));
                    let whom = entity(view, FactKey::new(other, TALE_TO));
                    if let (Some(blamed), Some(whom)) = (blamed, whom) {
                        let account = Account {
                            kind: CLEARED,
                            by: Some(blamed),
                            to: whom,
                            of: None,
                        };
                        let day = 24 * 3_600_000;
                        let entry = learnt.entry(account);
                        entry.or_insert((Vec::new(), gone, day)).0.push(listener);
                    }
                }
                let believed = Value::Vec3([t.sure, t.from.raw() as i64, t.was]);
                push(
                    FactKey::pair(listener, TALE, tale),
                    Change::Set(believed),
                    if t.was == 0 { "told" } else { "told_again" },
                    Some(t.why),
                );
            }
        }
        for ((mind, tale), (left, from, act)) in doubted {
            let key = FactKey::pair(mind, TALE, tale);
            if left >= HEARSAY {
                let less = Change::Set(Value::Vec3([left, from, left]));
                push(key, less, "doubted", Some(act));
                continue;
            }
            push(key, Change::Tombstone, "knows_better", Some(act));
            let read = |fact| entity(view, FactKey::new(tale, fact));
            let (Some(blamed), Some(whom)) = (read(TALE_BY), read(TALE_TO)) else {
                continue;
            };
            let mut learns = |kind, by, to, ms| {
                let account = Account {
                    kind,
                    by: Some(by),
                    to,
                    of: None,
                };
                let new = || (Vec::new(), act, ms);
                learnt.entry(account).or_insert_with(new).0.push(mind);
            };
            learns(CLEARED, blamed, whom, 24 * 3_600_000);
            // Whoever had it from the one who made it up knows them for a liar.
            if let Some(maker) = read(TALE_MADE_UP).filter(|m| m.raw() as i64 == from) {
                learns(LIED, maker, blamed, 12 * 3_600_000);
            }
        }
        out.extend(remember(self.id(), self.clock, view, ctx, learnt));
        out
    }
}
