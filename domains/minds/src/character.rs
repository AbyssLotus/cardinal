//! What happens to people changes them (Vol. V Ch. 9 §9.3; Amendment A-112): a wrong or a kindness that
//! goes deep enough moves the dials of whoever it was done to, for good.

use crate::road::takes_it;
use crate::schema::*;
use crate::traits::OF_STYLE;
use crate::CharacterRules;
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::{SimClock, Step};
use kernel::value::Value;
use std::collections::{BTreeMap, BTreeSet};

const READS: &[FactType] = &[
    AFFECTION,
    CAST_OUT,
    EXILED,
    FELT_GUILT,
    FELT_HEALTH,
    FELT_MOOD,
    FELT_TOWN,
    MOTIVE,
    NATURE,
    STYLE,
    TALE,
    TALE_BY,
    TALE_KIND,
    TALE_TO,
    TALE_WHEN,
    TEMPERAMENT,
    TOLD,
];
const WRITES: &[FactType] = &[EXILED, MOTIVE, NATURE, STYLE];

/// Moves people's dials by what they live through.
pub struct Character {
    clock: SimClock,
    daily: Step,
    hourly: Step,
    rules: CharacterRules,
}

impl Character {
    /// By `rules`, on `clock`.
    pub fn new(clock: SimClock, rules: CharacterRules) -> Self {
        Self {
            clock,
            daily: clock.step(86_400_000),
            hourly: clock.step(3_600_000),
            rules,
        }
    }

    /// What `mind` becomes by having done `kind` again (Amendment A-126): every so many times, a little
    /// more like someone who does.
    fn habit(
        &self,
        view: &dyn CommittedView,
        mind: EntityId,
        kind: i64,
    ) -> Vec<(FactType, i64, i64)> {
        let by = self.rules.habit;
        let more: &[(FactType, i64, i64)] = match kind {
            TALE_TOOK => &[(MOTIVE, MOTIVE_HONOR, -1), (STYLE, STYLE_LAWFULNESS, -1)],
            TALE_LIED => &[(STYLE, STYLE_CANDOUR, -1)],
            TALE_STRUCK | TALE_INSULTED => &[(STYLE, STYLE_TEMPER, 1)],
            TALE_THREATENED | TALE_EXTORTED => &[(MOTIVE, MOTIVE_COMPASSION, -1)],
            TALE_GAVE | TALE_MENDED | TALE_COMFORTED | TALE_TENDED => {
                &[(MOTIVE, MOTIVE_KINDNESS, 1)]
            }
            TALE_KEPT => &[(MOTIVE, MOTIVE_HONOR, 1)],
            TALE_REFUSED | TALE_REPROACHED => &[(STYLE, STYLE_FIRMNESS, 1)],
            _ => return Vec::new(),
        };
        let is = |tale, fact, v| view.read(FactKey::new(tale, fact)).map(|f| f.value) == Some(v);
        let times = view.read_about(mind, TALE).into_iter();
        let times = times
            .filter(|(t, _)| is(*t, TALE_KIND, Value::Int(kind)))
            .filter(|(t, _)| is(*t, TALE_BY, Value::Entity(mind)))
            .count() as i64;
        match by > 0 && times % self.rules.habit_times.max(1) == 0 {
            true => more.iter().map(|(f, w, way)| (*f, *w, way * by)).collect(),
            false => Vec::new(),
        }
    }

    /// Everyone comes back, a little at a time, to what they were (Amendment A-126); but for those in
    /// `moved`, who have just been given cause not to.
    fn mellow(
        &self,
        view: &dyn CommittedView,
        basis: u64,
        moved: &BTreeSet<EntityId>,
    ) -> Vec<Proposal> {
        let mut out = Vec::new();
        for mind in view.entities_with(NATURE) {
            let alive = view.read(FactKey::new(mind, FELT_HEALTH));
            // Nor whoever is still cast out: that goes on being so (Amendment A-137).
            let out_there = !view.read_about(mind, CAST_OUT).is_empty();
            if moved.contains(&mind) || out_there || alive.map(|f| f.value) == Some(Value::Int(0)) {
                continue;
            }
            for f in view.read_all(FactKey::new(mind, NATURE)) {
                let Some([which, was, _]) = f.value.as_vec3() else {
                    continue;
                };
                let (fact, code) = match which >= OF_STYLE {
                    true => (STYLE, which - OF_STYLE),
                    false => (MOTIVE, which),
                };
                let now = crate::traits::dial_of(view, mind, which);
                let then = now + (was - now).signum();
                if then == now {
                    // What one is again, one need not remember having been.
                    let (key, why) = (FactKey::new(mind, NATURE), Cause::new("time"));
                    let gone = Change::Remove(f.value);
                    out.push(Proposal::new(self.id(), key, basis, gone, why));
                    continue;
                }
                for change in [
                    Change::Remove(Value::Vec3([code, now, 0])),
                    Change::Add(Value::Vec3([code, then, 0])),
                ] {
                    let (key, why) = (FactKey::new(mind, fact), Cause::new("time"));
                    let from = FactKey::new(mind, NATURE);
                    out.push(Proposal::new(self.id(), key, basis, change, why).because(from));
                }
            }
        }
        out
    }

    /// What learning of `kind`, done by `by` to `to`, does to `mind`: which dials it moves, and how far.
    fn leaves(
        &self,
        view: &dyn CommittedView,
        mind: EntityId,
        kind: i64,
        by: Option<EntityId>,
        to: EntityId,
    ) -> Vec<(FactType, i64, i64)> {
        let r = &self.rules;
        let fond = view.read(FactKey::pair(mind, AFFECTION, to));
        let fond = fond.and_then(|f| f.value.as_int()).unwrap_or(0);
        let mood = view.read(FactKey::new(mind, FELT_MOOD));
        let mood = mood.and_then(|f| f.value.as_int()).unwrap_or(0);
        let bitter = (MOTIVE, MOTIVE_VENGEANCE, r.embittered);
        if by == Some(mind) {
            let mut moves = self.habit(view, mind, kind);
            moves.extend(match kind {
                // It is easier the second time.
                TALE_KILLED => vec![(MOTIVE, MOTIVE_COMPASSION, -r.hardened)],
                _ => Vec::new(),
            });
            return moves;
        }
        if to == mind {
            return match kind {
                TALE_STRUCK | TALE_THREATENED | TALE_EXTORTED => {
                    vec![(STYLE, STYLE_BOLDNESS, -r.cowed)]
                }
                TALE_LEFT => vec![(MOTIVE, MOTIVE_ROMANCE, -r.guarded)],
                TALE_UNFAITHFUL => vec![(MOTIVE, MOTIVE_ROMANCE, -r.guarded), bitter],
                TALE_BETRAYED => vec![(STYLE, STYLE_CANDOUR, -r.guarded), bitter],
                // According to how one takes it (Amendment A-137).
                TALE_BANISHED => {
                    let judge = by.unwrap_or(mind);
                    let [how, _, _] = takes_it(view, self.clock, mind, judge);
                    crate::road::leaves(how, r.embittered)
                }
                // Kindness is remembered when one was in need of it.
                TALE_GAVE | TALE_COMFORTED if mood < 0 => {
                    vec![(MOTIVE, MOTIVE_KINDNESS, r.softened)]
                }
                _ => Vec::new(),
            };
        }
        match kind {
            TALE_KILLED if fond >= r.near_above => {
                vec![bitter, (MOTIVE, MOTIVE_SOCIABILITY, -r.bereaved)]
            }
            TALE_DIED if fond >= r.near_above => vec![
                (MOTIVE, MOTIVE_COMPASSION, r.bereaved),
                (MOTIVE, MOTIVE_SOCIABILITY, -r.bereaved),
            ],
            _ => Vec::new(),
        }
    }
}

impl System for Character {
    fn id(&self) -> SystemId {
        SystemId::new("minds.character")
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
        let basis = ctx.basis_tick();
        if basis == 0 {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut moved = BTreeSet::new();
        let mut exiled = BTreeSet::new();
        for mind in view.changed_since(TALE, basis - 1).unwrap_or_default() {
            let person = view.read(FactKey::new(mind, TEMPERAMENT)).is_some();
            let health = view.read(FactKey::new(mind, FELT_HEALTH));
            if !person || health.map(|f| f.value) == Some(Value::Int(0)) {
                continue;
            }
            let mut moves: BTreeMap<(FactType, i64), (i64, FactKey)> = BTreeMap::new();
            for (tale, f) in view.read_about(mind, TALE) {
                // Once for each thing that happens, when one first hears of it.
                let news = matches!(f.value.as_vec3(), Some([_, _, 0]));
                if f.provenance.tick != basis || !news {
                    continue;
                }
                let read = |fact| view.read(FactKey::new(tale, fact)).map(|f| f.value);
                let who = |fact| match read(fact) {
                    Some(Value::Entity(e)) => Some(e),
                    _ => None,
                };
                let kind = read(TALE_KIND).and_then(|v| v.as_int());
                let (Some(kind), Some(to)) = (kind, who(TALE_TO)) else {
                    continue;
                };
                let from = FactKey::pair(mind, TALE, tale);
                if let (TALE_BANISHED, true, Some(judge)) = (kind, to == mind, who(TALE_BY)) {
                    let taken = Value::Vec3(takes_it(view, self.clock, mind, judge));
                    let (key, why) = (FactKey::new(mind, EXILED), Cause::new("cast_out"));
                    let set = Change::Set(taken);
                    out.push(Proposal::new(self.id(), key, basis, set, why).because(from));
                    exiled.insert(mind);
                }
                for (fact, which, by) in self.leaves(view, mind, kind, who(TALE_BY), to) {
                    moves.entry((fact, which)).or_insert((0, from)).0 += by;
                }
            }
            if !moves.is_empty() {
                moved.insert(mind);
            }
            for ((fact, which), (by, from)) in moves {
                let dials = view.read_all(FactKey::new(mind, fact));
                let held = dials.iter().find_map(|f| {
                    let [w, dial, _] = f.value.as_vec3()?;
                    (w == which).then_some((dial, f.value))
                });
                let now = held.map_or(ORDINARY, |(dial, _)| dial);
                // Nobody becomes someone else altogether.
                let nature = if fact == STYLE {
                    OF_STYLE + which
                } else {
                    which
                };
                let born = view.read_all(FactKey::new(mind, NATURE));
                let born = born.iter().find_map(|f| {
                    let [w, dial, _] = f.value.as_vec3()?;
                    (w == nature).then_some(dial)
                });
                let most = self.rules.most.max(0);
                let was = born.unwrap_or(now);
                let then = (now + by).clamp((was - most).max(0), (was + most).min(2 * ORDINARY));
                if then == now {
                    continue;
                }
                let mut push = |fact, change| {
                    let (key, why) = (FactKey::new(mind, fact), Cause::new("marked_by_it"));
                    out.push(Proposal::new(self.id(), key, basis, change, why).because(from));
                };
                if born.is_none() {
                    push(NATURE, Change::Add(Value::Vec3([nature, now, 0])));
                }
                if let Some((_, old)) = held {
                    push(fact, Change::Remove(old));
                }
                push(fact, Change::Add(Value::Vec3([which, then, 0])));
            }
        }
        // What is behind one is behind one (Amendment A-139).
        if ctx.tick() % self.hourly.period_ticks.max(1) == 0 {
            for mind in view.entities_with(EXILED) {
                if !exiled.contains(&mind) && crate::road::is_behind(view, self.clock, mind) {
                    let (key, why) = (FactKey::new(mind, EXILED), Cause::new("behind_them"));
                    out.push(Proposal::new(self.id(), key, basis, Change::Tombstone, why));
                }
            }
        }
        let every = self.daily.period_ticks.max(1) * self.rules.mellow_days.max(1) as u64;
        if ctx.tick() % every == 0 {
            out.extend(self.mellow(view, basis, &moved));
        }
        out
    }
}
