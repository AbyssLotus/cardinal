//! Politics (Vol. III Ch. 9; Vol. V Ch. 9 §9.3; Amendments A-128 to A-132): how people stand to whoever
//! heads their town, what they do about it, and what a head does to stay.
//!
//! To be angry with a head is not to be rid of them. Between the two lie fondness, respect, habit, and
//! fear; and the look of everyone else, who are doing nothing either. What one swallows does not go
//! away, though: it is remembered as a grudge, long after the anger is over, and comes out when the head
//! looks weak.
//!
//! A head wants to stay, as far as they care for power or for their name, and goes about it as someone
//! like them would: by fear, by favours, by doing right by people, or by putting everything off.

use crate::schema::*;
use crate::traits::{dial_of, OF_STYLE};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::level::Level;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::SimClock;
use kernel::value::Value;
use std::cmp::Reverse;
use std::collections::BTreeSet;

kernel::world_rules! {
    /// How people stand to whoever heads their town, and what they do about it (Amendments A-128 to
    /// A-132). Without these, nobody rises, votes, or minds.
    pub struct PowerRules in "rules.power" {
        /// How much of what one thinks of a head counts for them, in percent (Amendment A-105).
        respect_percent,
        /// What a head gains by habit with each day they have been one, to one who minds the rules as most
        /// do.
        custom_per_day,
        /// The most they gain by it.
        custom_most,
        /// How much it counts against them to have taken it by force.
        usurped,
        /// How much of one's anger with a head becomes a grudge in a day, in percent.
        grudge_percent,
        /// How much of a grudge goes in a day, in hundredths of a percent of it; nothing, of one who is
        /// afraid of them.
        ease_per_myriad,
        /// How far one of ordinary boldness must be against a head to stand up against them, once someone
        /// has.
        rise_above,
        /// How far for them, to stand by them.
        stand_above,
        /// What it is worth to either side that everyone else is on it.
        crowd,
        /// What it is worth to have given one's word to whoever has risen.
        sworn,
        /// How much of a town one of ordinary boldness must have in a plot before they call on it to rise, in
        /// percent.
        call_percent,
        /// How far against a head one must be to call on the town with nobody sworn to one.
        call_above,
        /// How much nearer it brings one, being against them, to know of each other whom they have wronged,
        /// or who has stood up to them.
        shared,
        /// How many days before one who has risen once does so again.
        again_days,
        /// How much nerve it takes to face a rising that has the most people, of three hundred: how much
        /// one cares for power, and how firm and how bold one is, a hundred each.
        nerve,
        /// And how much, not to grant them a say in how the town is governed, where that would end it.
        proud,
        /// How little one must care for power and name to be ready to give it up, of a hundred.
        weary_below,
        /// for so many days;
        weary_days,
        /// How far one must care for them, and how little for honour, to keep it against the custom of the
        /// town: the one less the other.
        grasping,
        /// How much more like them another way of staying head must be before they take to it, of a hundred.
        set_in_ways,
        /// How many days between one threat to someone who is against one, and the next.
        cow_days,
        /// How many between one present to the same person, and the next.
        favour_days,
        /// How much coin a present is.
        favour,
        /// How many days between hearing the same person out, or laying it on someone else to them, and
        /// again.
        hear_days,
        /// How much it is worth to a head to say any of these.
        hold_points,
    }
}

/// How many kinds of government a world may name.
pub const GOVERNMENTS: usize = 16;

/// `society.government`'s ways of coming by a head that a mind has to know of — Society's.
pub const BY_VOTE: i64 = 2;
/// Whoever people fear most.
pub const BY_FEAR: i64 = 4;
/// `society.term`: taken, or kept, by force — Society's.
const TAKEN: i64 = 2;

/// [`MEANS`]: a head stays by being feared.
pub const FEAR: i64 = 1;
/// [`MEANS`]: by favours.
pub const FAVOUR: i64 = 2;
/// [`MEANS`]: by doing right by people.
pub const JUSTICE: i64 = 3;
/// [`MEANS`]: by putting off whatever anyone might mind.
pub const DRIFT: i64 = 4;

const FULL: i64 = 10_000;
const HOUR_MS: u64 = 3_600_000;
const DAY_MS: u64 = 24 * HOUR_MS;

const READS: &[FactType] = &[
    AFFECTION,
    DIRECTED,
    FELT_ANGER,
    FELT_FEAR,
    FELT_GRATITUDE,
    FELT_HEADS,
    FELT_HEALTH,
    FELT_MOOD,
    FELT_SEAT,
    FELT_YOUTH,
    IMPRESSION,
    MEANS,
    MOTIVE,
    RESPECT,
    SEEMS_YOUNG,
    SIDED,
    SOUNDED_OUT,
    STANDING,
    STYLE,
    SWORN,
    TALE,
    TALE_BY,
    TALE_KIND,
    TALE_TO,
    TALE_WHEN,
    TEMPERAMENT,
    TOWN_GOVERNMENT,
    TOWN_HEAD,
    TOWN_PEOPLE,
    TOWN_RISING,
    TOWN_TERM,
    WALK_SPEED,
];
const WRITES: &[FactType] = &[
    ACT_GOVERN, ACT_RISE, ACT_SIDE, ACT_VOTE, ACT_YIELD, MEANS, SIDED, STANDING,
];

/// What everyone makes of whoever heads their town, and does about it.
pub struct Politics {
    clock: SimClock,
    rules: PowerRules,
    governments: [[i64; 3]; GOVERNMENTS],
}

/// One person, by what they know.
struct One<'a> {
    view: &'a dyn CommittedView,
    clock: SimClock,
    rules: PowerRules,
    me: EntityId,
}

/// How someone stands to whoever heads their town (Amendment A-128).
#[derive(Clone, Copy, Debug)]
struct Stand {
    /// How far they are for them, or below nought against, if nobody were looking.
    heart: i64,
    /// What grudge they bear them, from before.
    grudge: i64,
    /// What it is worth to the head that they are used to them.
    custom: i64,
    /// How afraid of them they are.
    fear: i64,
}

impl One<'_> {
    fn own(&self, fact: FactType) -> Option<Value> {
        self.view.read(FactKey::new(self.me, fact)).map(|f| f.value)
    }
    fn vec(&self, fact: FactType) -> Option<[i64; 3]> {
        self.own(fact)?.as_vec3()
    }
    fn whom(&self, fact: FactType) -> Option<EntityId> {
        match self.own(fact)? {
            Value::Entity(e) => Some(e),
            _ => None,
        }
    }
    fn dial(&self, which: i64) -> i64 {
        dial_of(self.view, self.me, which)
    }
    fn style(&self, which: i64) -> i64 {
        self.dial(OF_STYLE + which)
    }
    fn feels(&self, fact: FactType, about: EntityId) -> i64 {
        let held = self.view.read(FactKey::pair(self.me, fact, about));
        held.and_then(|f| Level::from_value(f.value))
            .map_or(0, |l| l.at(self.clock, self.view.tick(), 0, FULL))
    }
    fn int(&self, fact: FactType, about: EntityId) -> i64 {
        let held = self.view.read(FactKey::pair(self.me, fact, about));
        held.and_then(|f| f.value.as_int()).unwrap_or(0)
    }
    /// How much one likes and thinks of `who`.
    fn likes(&self, who: EntityId) -> i64 {
        self.int(AFFECTION, who) + self.int(RESPECT, who) * self.rules.respect_percent / 100
    }
    /// How many milliseconds ago `tick` was.
    fn ago(&self, tick: i64) -> u64 {
        let now = self.clock.ms_at(self.view.tick());
        now.saturating_sub(self.clock.ms_at(tick.max(0) as u64))
    }
    /// How much one wants to be, or stay, somebody, of a hundred.
    fn drive(&self) -> i64 {
        (self.dial(MOTIVE_POWER) + self.dial(MOTIVE_STATUS)) / 2
    }
    /// The bold need less to act on, and the timid more, in percent.
    fn needs(&self) -> i64 {
        150 - self.style(STYLE_BOLDNESS)
    }

    /// How it stands to `head`.
    fn stands(&self, head: EntityId) -> Stand {
        let r = &self.rules;
        let held = self.view.read(FactKey::pair(self.me, STANDING, head));
        let grudge = held
            .and_then(|f| f.value.as_vec3())
            .map_or(0, |[_, g, _]| g);
        let custom = match self.vec(TOWN_TERM) {
            None => 0,
            Some([how, _, since]) => {
                // Whoever has headed it since the world began always has, for all anyone remembers.
                let days = self.ago(since) / DAY_MS;
                let used = match since {
                    0 => r.custom_most,
                    _ => (days as i64 * r.custom_per_day).min(r.custom_most),
                };
                let taken = if how == TAKEN { r.usurped } else { 0 };
                // It is the custom, to those who mind such things.
                (used - taken) * self.style(STYLE_LAWFULNESS) / ORDINARY
            }
        };
        let heart = self.likes(head) + self.feels(FELT_GRATITUDE, head) + custom
            - self.feels(FELT_ANGER, head)
            - grudge;
        Stand {
            heart,
            grudge,
            custom,
            fear: self.feels(FELT_FEAR, head),
        }
    }

    /// How many are sworn to it against `head`, itself among them. Those one has asked have told one.
    fn sworn_to(&self, head: EntityId) -> i64 {
        let mine = |who| {
            let with = self.view.read(FactKey::pair(who, SWORN, head));
            with.map(|f| f.value) == Some(Value::Entity(self.me))
        };
        if !mine(self.me) {
            return 0;
        }
        let asked = self.view.read_about(self.me, SOUNDED_OUT).into_iter();
        1 + asked.filter(|(who, _)| mine(*who)).count() as i64
    }

    /// Whether it rose against someone in the last so many days, by its own tales.
    fn rose_lately(&self) -> bool {
        self.view
            .read_about(self.me, TALE)
            .into_iter()
            .any(|(t, _)| {
                let read = |fact| self.view.read(FactKey::new(t, fact)).map(|f| f.value);
                let when = read(TALE_WHEN).and_then(|v| v.as_int()).unwrap_or(0);
                let now = self.clock.ms_at(self.view.tick()) as i64;
                read(TALE_KIND) == Some(Value::Int(TALE_ROSE))
                    && read(TALE_BY) == Some(Value::Entity(self.me))
                    && now - when < self.rules.again_days * DAY_MS as i64
            })
    }

    /// How many others it knows of who have something against `head`: whom they struck or threatened, and
    /// who has insulted, reproached, plotted against or risen against them.
    fn aggrieved(&self, head: EntityId) -> i64 {
        let mut who = BTreeSet::new();
        for (tale, _) in self.view.read_about(self.me, TALE) {
            let read = |fact| self.view.read(FactKey::new(tale, fact)).map(|f| f.value);
            let (Some(Value::Int(kind)), Some(Value::Entity(by)), Some(Value::Entity(to))) =
                (read(TALE_KIND), read(TALE_BY), read(TALE_TO))
            else {
                continue;
            };
            let against = [TALE_REPROACHED, TALE_INSULTED, TALE_PLOTTED, TALE_ROSE];
            if by == head && [TALE_STRUCK, TALE_THREATENED].contains(&kind) {
                who.insert(to);
            } else if to == head && against.contains(&kind) {
                who.insert(by);
            }
        }
        who.remove(&self.me);
        who.remove(&head);
        who.len() as i64
    }

    /// With whom it stands, `leader` having risen against `head` with so many `for_` them, and so many
    /// `against`: with either, or with nobody, and stays at home.
    fn sides_with(&self, head: EntityId, [leader, for_, against]: [i64; 3]) -> Option<EntityId> {
        let r = &self.rules;
        let leader = EntityId::from_raw(leader.max(0) as u64);
        let stand = self.stands(head);
        let all = (for_ + against).max(1);
        // Everyone who is on it makes it easier to be on it (Amendment A-130); while hardly anyone is on
        // either, nobody can tell. The more there are up against the head, the less there is to fear.
        let known = all.min(6);
        let crowd = r.crowd * (for_ - against) / all * known / 6;
        let fear = stand.fear - stand.fear * for_ / all * known / 6;
        let word = self.view.read(FactKey::pair(self.me, SWORN, head));
        let word = match word.map(|f| f.value) == Some(Value::Entity(leader)) {
            true => r.sworn,
            false => 0,
        };
        let them = (self.likes(leader) - self.feels(FELT_ANGER, leader)) / 2;
        let up = them + word + crowd - stand.heart - fear;
        let by = stand.heart + fear / 2 - them - crowd - word;
        if up * 100 >= r.rise_above * self.needs() {
            Some(leader)
        } else if by * 100 >= r.stand_above * self.needs() {
            Some(head)
        } else {
            None
        }
    }

    /// Whom it would have at the head of its town (Amendment A-129): whoever it likes and thinks most of,
    /// and takes to be fit for it, itself among them if it wants it; and as for whoever heads it now, it
    /// counts what it owes them, and how afraid it is.
    fn would_have(&self, head: Option<EntityId>) -> Option<EntityId> {
        let fit = |who| {
            let held = self.view.read_all(FactKey::pair(self.me, IMPRESSION, who));
            let held = held.into_iter().filter_map(|f| f.value.as_vec3());
            let dials = [
                MOTIVE_HONOR,
                MOTIVE_KINDNESS,
                OF_STYLE + STYLE_FIRMNESS,
                OF_STYLE + STYLE_LAWFULNESS,
            ];
            held.filter(|[which, _, _]| dials.contains(which))
                .map(|[_, dial, _]| (dial - ORDINARY) * 20)
                .sum::<i64>()
        };
        let known = self.view.read_about(self.me, AFFECTION).into_iter();
        let grown = |who: &EntityId| self.int(SEEMS_YOUNG, *who) == 0;
        let others = known.map(|(who, _)| who).filter(grown);
        let others = others.filter(|w| *w != self.me).map(|who| {
            let much = match Some(who) == head {
                true => {
                    let stand = self.stands(who);
                    stand.heart + stand.fear
                }
                false => self.likes(who) - self.feels(FELT_ANGER, who),
            };
            (much + fit(who), Reverse(who))
        });
        // One votes for oneself if one wants it more than most.
        let me = (self.drive() - 65) * 400;
        let me = (me > 0).then_some((me, Reverse(self.me)));
        others.chain(me).max().map(|(_, who)| who.0)
    }

    /// How a head like it goes about staying one (Amendment A-131).
    fn means(&self, now: Option<Value>) -> i64 {
        let (kind, feeling) = (self.dial(MOTIVE_KINDNESS), self.dial(MOTIVE_COMPASSION));
        let honour = self.dial(MOTIVE_HONOR);
        let firm = self.style(STYLE_FIRMNESS);
        let hard = 2 * ORDINARY - (kind + feeling) / 2;
        [
            (JUSTICE, (honour + kind + feeling) / 3),
            (
                FEAR,
                (self.dial(MOTIVE_POWER) + hard + self.style(STYLE_BOLDNESS)) / 3,
            ),
            (
                FAVOUR,
                (2 * ORDINARY - honour + self.dial(MOTIVE_STATUS) + ORDINARY) / 3,
            ),
            (
                DRIFT,
                (2 * ORDINARY - firm + 2 * ORDINARY - self.dial(MOTIVE_INDUSTRY)) / 2,
            ),
        ]
        .into_iter()
        // As most people are, one lets things be; and one goes on as one has begun.
        .map(|(means, much)| {
            let begun = now == Some(Value::Int(means));
            let more = if begun { self.rules.set_in_ways } else { 0 };
            (much + more + i64::from(means == DRIFT), means)
        })
        .max()
        .map_or(DRIFT, |(_, means)| means)
    }
}

impl Politics {
    /// By `rules`, on `clock`; and the kinds of `governments` people know of, each as
    /// `society.government` is, and nought where there are no more.
    pub const fn new(
        clock: SimClock,
        rules: PowerRules,
        governments: [[i64; 3]; GOVERNMENTS],
    ) -> Self {
        Self {
            clock,
            rules,
            governments,
        }
    }

    /// The first government the world names that is as `test` says.
    fn known(&self, test: impl Fn([i64; 3]) -> bool) -> Option<[i64; 3]> {
        let named = self.governments.iter().copied();
        named.filter(|[by, _, _]| *by != 0).find(|g| test(*g))
    }

    /// What `one`, who heads a town, would have it governed as, if some other way (Amendment A-132).
    fn ordains(&self, one: &One, now: [i64; 3], rising: Option<[i64; 3]>) -> Option<[i64; 3]> {
        let shares = |[by, _, seats]: [i64; 3]| by == BY_VOTE || seats > 0;
        if rising.is_some() {
            // To be left where they are, by giving the rest a say, if they have none.
            return self.known(shares).filter(|_| !shares(now));
        }
        let [how, since, _] = one.vec(TOWN_TERM)?;
        let days = (one.ago(since) / DAY_MS) as i64;
        let grasps = one.drive() - one.dial(MOTIVE_HONOR) >= self.rules.grasping;
        let alone = |[by, days, seats]: [i64; 3]| by == BY_FEAR && days == 0 && seats == 0;
        // Whoever has taken a town makes of it what they would, once they have it in hand.
        if how == TAKEN && days == 3 {
            let high = one.dial(MOTIVE_IDEALISM) + one.dial(MOTIVE_HONOR);
            return match (grasps, high >= 130) {
                (true, _) => self.known(alone),
                (_, true) => self.known(shares).filter(|_| !shares(now)),
                _ => None,
            };
        }
        // And whoever is about to have to ask for it again may not care to.
        let [_, term, _] = now;
        let soon = term > 0 && term - days == 5;
        let dares = one.style(STYLE_BOLDNESS) >= ORDINARY;
        self.known(alone).filter(|_| soon && grasps && dares)
    }
}

impl System for Politics {
    fn id(&self) -> SystemId {
        SystemId::new("minds.politics")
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
        if ctx.tick() % self.clock.step(HOUR_MS).period_ticks.max(1) != 0 {
            return Vec::new();
        }
        let hour = self.clock.ms_at(ctx.tick()) / HOUR_MS;
        let mut out = Vec::new();
        let mut push = |key: FactKey, change: Change, why: &'static str, from: Option<FactKey>| {
            let cause = Cause::new(why);
            out.push(
                Proposal::new(self.id(), key, ctx.basis_tick(), change, cause).because_of(from),
            );
        };
        for me in view.entities_with(TEMPERAMENT) {
            let one = One {
                view,
                clock: self.clock,
                rules: self.rules,
                me,
            };
            let key = |fact| FactKey::new(me, fact);
            let alive = one.own(FELT_HEALTH).is_some_and(|h| h != Value::Int(0));
            let decides = one.own(WALK_SPEED).is_some() && one.own(DIRECTED).is_none();
            if !alive || one.own(FELT_YOUTH).is_some() {
                continue;
            }
            let head = one.whom(TOWN_HEAD);
            let rising = one.vec(TOWN_RISING);
            let governed = one.vec(TOWN_GOVERNMENT).unwrap_or([1, 0, 0]);
            // Each at an hour of the day of their own.
            let today = (hour + me.raw()) % 24 == 0;
            // It comes to stand with nobody when it is over.
            if rising.is_none() && one.own(SIDED).is_some() {
                push(key(SIDED), Change::Tombstone, "over", None);
            }
            let heads = one.own(FELT_HEADS).is_some();
            if !heads && one.own(MEANS).is_some() {
                push(key(MEANS), Change::Tombstone, "heads_nothing", None);
            }
            for (other, _) in view.read_about(me, STANDING) {
                if head.is_some() && Some(other) != head {
                    let gone = FactKey::pair(me, STANDING, other);
                    push(gone, Change::Tombstone, "heads_nothing", None);
                }
            }
            if let (Some(head), true) = (head, today) {
                // What one does not get over becomes a grudge, and goes the slower; and not at all, while one
                // is afraid to show it (Amendment A-128).
                let r = &self.rules;
                let stand = one.stands(head);
                let more = one.feels(FELT_ANGER, head) * r.grudge_percent / 100
                    * one.dial(MOTIVE_VENGEANCE)
                    / ORDINARY;
                let less = match stand.fear > 0 {
                    true => 0,
                    false => {
                        let forgives = one.style(STYLE_FORGIVENESS);
                        (stand.grudge * r.ease_per_myriad / FULL * forgives / ORDINARY)
                            .max(i64::from(stand.grudge > 0))
                    }
                };
                let grudge = (stand.grudge + more - less).clamp(0, FULL);
                let heart = stand.heart + stand.grudge - grudge;
                let now = Value::Vec3([heart, grudge, stand.custom]);
                let mine = FactKey::pair(me, STANDING, head);
                if view.read(mine).map(|f| f.value) != Some(now) {
                    let from = Some(FactKey::pair(me, FELT_ANGER, head));
                    let from = from.filter(|k| view.read(*k).is_some());
                    push(mine, Change::Set(now), "makes_of_them", from);
                }
            }
            if !decides {
                continue;
            }
            // Someone has risen: one stands with them, or with the head, or stays out of it (Amendment
            // A-130).
            if let (Some(head), Some(now)) = (head, rising) {
                if now[0] != me.raw() as i64 {
                    let with = one.sides_with(head, now);
                    // Having come out for one of them, one does not go home again; one may go over.
                    if let Some(with) = with.filter(|w| one.whom(SIDED) != Some(*w)) {
                        let mine = Some(FactKey::pair(me, STANDING, head));
                        let mine = mine.filter(|k| view.read(*k).is_some());
                        let side = Change::Set(Value::Entity(with));
                        push(key(SIDED), side, "takes_sides", mine);
                        push(key(ACT_SIDE), side, "takes_sides", mine);
                    }
                }
            }
            if let (Some(head), None, true) = (head, rising, today) {
                let sworn = one.sworn_to(head);
                let people = one.own(TOWN_PEOPLE).and_then(|v| v.as_int()).unwrap_or(0);
                let enough = people * self.rules.call_percent / 100 * one.needs() / 100;
                let stand = one.stands(head);
                // With enough behind one, or past caring.
                let ill = (-stand.heart - stand.fear) * 100;
                // To know that one is not alone in it is half of what it takes (Amendment A-130).
                let with = match ill >= self.rules.rise_above * one.needs() {
                    true => one.aggrieved(head) * self.rules.shared * 100,
                    false => 0,
                };
                let past = ill + with >= self.rules.call_above * one.needs();
                if (sworn >= enough.max(2) || past) && !one.rose_lately() {
                    let mine = Some(FactKey::pair(me, STANDING, head));
                    let mine = mine.filter(|k| view.read(*k).is_some());
                    push(
                        key(ACT_RISE),
                        Change::Set(Value::Entity(head)),
                        "rises",
                        mine,
                    );
                    let side = Change::Set(Value::Entity(me));
                    push(key(SIDED), side, "rises", mine);
                    push(key(ACT_SIDE), side, "rises", mine);
                }
            }
            // One votes when it is time to, each at their own hour of the last day (Amendment A-129); and
            // whoever sits on a council may have someone else at any time.
            let [by, term, seats] = governed;
            let seated = one.own(FELT_SEAT).is_some();
            let left = one.vec(TOWN_TERM).map_or(0, |[_, since, _]| {
                term * 24 - (one.ago(since) / HOUR_MS) as i64
            });
            let polls = by == BY_VOTE && seats == 0 && term > 0;
            let votes = polls && left == 2 + (me.raw() % 20) as i64;
            if votes || (seated && today) {
                let heart = head.map_or(0, |h| one.stands(h).heart);
                // A council is rid of a head only for a reason, as good as anyone needs to rise.
                let bears = -heart * 100 < self.rules.rise_above * one.needs();
                let content = seated && head.is_some() && bears;
                let whom = match content {
                    true => head,
                    false => one.would_have(head),
                };
                if let Some(whom) = whom {
                    let vote = Change::Set(Value::Entity(whom));
                    push(key(ACT_VOTE), vote, "would_have_them", None);
                }
            }
            if !heads {
                continue;
            }
            // What one does to stay (Amendment A-131).
            if today || one.own(MEANS).is_none() {
                let means = Value::Int(one.means(one.own(MEANS)));
                if one.own(MEANS) != Some(means) {
                    push(key(MEANS), Change::Set(means), "would_stay", None);
                }
            }
            let r = &self.rules;
            if let Some([_, for_, against]) = rising {
                // Few enough have the nerve to sit it out when more are against them than with them.
                let nerve = one.drive() + one.style(STYLE_FIRMNESS) + one.style(STYLE_BOLDNESS);
                let from = Some(key(TOWN_RISING));
                if for_ - against < 2 {
                    continue;
                }
                if nerve < r.nerve {
                    push(
                        key(ACT_YIELD),
                        Change::Set(Value::Bool(true)),
                        "gives_way",
                        from,
                    );
                } else if nerve < r.proud {
                    if let Some(new) = self.ordains(&one, governed, rising) {
                        push(
                            key(ACT_GOVERN),
                            Change::Set(Value::Vec3(new)),
                            "gives_ground",
                            from,
                        );
                    }
                }
                continue;
            }
            if !today {
                continue;
            }
            if let Some(new) = self
                .ordains(&one, governed, None)
                .filter(|n| *n != governed)
            {
                push(
                    key(ACT_GOVERN),
                    Change::Set(Value::Vec3(new)),
                    "would_have_it_so",
                    None,
                );
                continue;
            }
            // Someone who never cared for it, and is low, lets it go.
            let low = one.own(FELT_MOOD).and_then(|v| v.as_int()).unwrap_or(0) < 0;
            let since = one
                .vec(TOWN_TERM)
                .map_or(0, |[_, _, since]| one.ago(since) / DAY_MS);
            if one.drive() < r.weary_below && low && since >= r.weary_days as u64 {
                push(
                    key(ACT_YIELD),
                    Change::Set(Value::Bool(true)),
                    "has_had_enough",
                    None,
                );
            }
        }
        out
    }
}
