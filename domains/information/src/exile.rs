//! Being cast out (Amendment A-95): whoever is, knows it, and is told the way to the next town, and
//! what there is there, by someone who knows.
//!
//! Before, a sentence of banishment took someone's household, post and town from them, and they went
//! on walking its streets, there being nowhere else they had ever heard of.

use crate::schema::*;
use crate::tales::{entity, int};
use crate::talk::Hearing;
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::hierarchy::ancestry;
use kernel::identity::EntityId;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::value::Value;
use std::collections::BTreeSet;

/// [`SOC_SENTENCE`]: cast out of the town — Society's.
const BANISHED: i64 = 2;
/// [`MIND_AMBITION`]: to live somewhere else — Minds'.
const AWAY: i64 = 5;
/// How many places deep in a town a thing may be.
const DEEP: usize = 6;

/// What is told of the way.
const OF_THE_WAY: &[FactType] = &[PLACE_OF, LEADS_TO, LIES_AT, OPEN, WALLED];
/// What is told of what is there.
const OF_THE_PLACE: &[FactType] = &[
    PLACE_OF, LEADS_TO, LIES_AT, OPEN, WALLED, OWNER, FIXTURE, YIELDS, STOCK, HELD, WARMTH_OF,
];

const READS: &[FactType] = &[
    MIND_AMBITION,
    SOC_GATHERING,
    SOC_GATHERS_AT,
    SOC_MEMBER,
    SOC_SENTENCE,
    SOC_HEAD,
    LIVING_HEALTH,
    PHYS_MOBILE,
    PHYS_CONTAINED_IN,
    CAST_OUT,
    LET_BACK,
    REFUGE,
    PLACE_OF,
    LEADS_TO,
    LIES_AT,
    OPEN,
    WALLED,
    OWNER,
    FIXTURE,
    YIELDS,
    STOCK,
    HELD,
    WARMTH_OF,
    NUTRITION,
];
const WRITES: &[FactType] = &[
    CAST_OUT, LET_BACK, REFUGE, PLACE_OF, LEADS_TO, LIES_AT, OPEN, WALLED, OWNER, FIXTURE, YIELDS,
    STOCK, HELD, WARMTH_OF, NUTRITION,
];

/// Whoever is cast out knows it, and where else to go.
pub struct Exile;

impl Exile {
    /// Whether `mind` believes `thing` is somewhere in `town`.
    fn within(view: &dyn CommittedView, mind: EntityId, thing: EntityId, town: EntityId) -> bool {
        let up = |at: &EntityId| entity(view, FactKey::pair(mind, PLACE_OF, *at));
        std::iter::successors(up(&thing), up)
            .take(DEEP)
            .any(|at| at == town)
    }

    /// Whether `mind` is alive.
    fn lives(view: &dyn CommittedView, mind: EntityId) -> bool {
        int(view, FactKey::new(mind, LIVING_HEALTH)).is_some_and(|h| h > 0)
    }

    /// Of those living, someone who knows where `place` is.
    fn knower(view: &dyn CommittedView, place: EntityId) -> Option<EntityId> {
        let mut minds = view.entities_with(PLACE_OF).into_iter();
        minds.find(|m| {
            view.read(FactKey::pair(*m, PLACE_OF, place)).is_some() && Self::lives(view, *m)
        })
    }

    /// Of those living, someone who knows a way from `from` to `to`, and that way.
    fn guide(
        view: &dyn CommittedView,
        from: EntityId,
        to: EntityId,
    ) -> Option<(EntityId, Vec<EntityId>)> {
        let minds = view.entities_with(PLACE_OF).into_iter();
        minds
            .filter(|m| view.read(FactKey::pair(*m, PLACE_OF, to)).is_some())
            .filter(|m| Self::lives(view, *m))
            .map(|m| (m, Hearing::way(view, m, from, to)))
            .find(|(_, way)| !way.is_empty())
    }

    /// Whoever is of `town` and does not know the way to `spot`, where it is gathered (Amendment A-133),
    /// is told it by someone who does; but nobody in `busy`.
    fn tell_where(
        view: &dyn CommittedView,
        town: EntityId,
        spot: EntityId,
        busy: &BTreeSet<EntityId>,
        push: &mut impl FnMut(FactKey, Change, &'static str, FactKey),
    ) {
        let from = FactKey::new(town, SOC_GATHERING);
        // Nobody may know the whole way, but between them they do.
        let mut members = view.holding(SOC_MEMBER, Value::Entity(town));
        members.retain(|who| Self::lives(view, *who));
        // The spot is a place, or a thing in one.
        let within = entity(view, FactKey::new(spot, PHYS_CONTAINED_IN));
        for &who in &members {
            let Some(here) = entity(view, FactKey::new(who, PHYS_CONTAINED_IN)) else {
                continue;
            };
            let places = || [Some(spot), within].into_iter().flatten();
            let there = |minds: &[EntityId]| {
                places().find_map(|place| {
                    let way = Hearing::way_by(minds, view, here, place);
                    (place == here || !way.is_empty()).then_some((place, way))
                })
            };
            let placed = view.read(FactKey::pair(who, PLACE_OF, spot)).is_some();
            if busy.contains(&who) || (placed && there(&[who]).is_some()) {
                continue;
            }
            let Some((place, way)) = there(&members) else {
                continue; // nobody could say where it is
            };
            for about in way
                .into_iter()
                .chain([place, spot])
                .collect::<BTreeSet<_>>()
            {
                for fact in OF_THE_WAY {
                    let mine = FactKey::pair(who, *fact, about);
                    if about == who || view.read(mine).is_some() {
                        continue; // one knows better oneself
                    }
                    let mut said = members.iter();
                    let said = said.find_map(|m| view.read(FactKey::pair(*m, *fact, about)));
                    if let Some(f) = said {
                        push(mine, Change::Set(f.value), "told", from);
                    }
                }
            }
        }
    }

    /// `who`, leaving `town`, is told by those who know them of the other towns there are, the way there,
    /// and what is there.
    fn tell_the_way(
        view: &dyn CommittedView,
        who: EntityId,
        town: EntityId,
        sentence: FactKey,
        push: &mut impl FnMut(FactKey, Change, &'static str, FactKey),
    ) {
        let mut said: BTreeSet<FactKey> = BTreeSet::new();
        for other in view.entities_with(SOC_HEAD) {
            if other == town {
                continue;
            }
            let Some((guide, way)) = Self::guide(view, town, other) else {
                continue; // nobody has ever been there
            };
            let refuge = FactKey::pair(who, REFUGE, other);
            push(refuge, Change::Set(Value::Entity(guide)), "told", sentence);
            // Where in the town one stands, as whoever knows it says; the way on from
            // there; what is there; and what of that is food.
            let mut told: BTreeSet<(FactType, EntityId, EntityId)> = BTreeSet::new();
            let around = ancestry(view, who, PHYS_CONTAINED_IN).into_iter().skip(1);
            for at in around.take_while(|at| *at != town) {
                if let Some(one) = Self::knower(view, at) {
                    told.extend(OF_THE_WAY.iter().map(|f| (*f, at, one)));
                }
            }
            for by in way.into_iter().chain([other]) {
                told.extend(OF_THE_WAY.iter().map(|f| (*f, by, guide)));
            }
            for (thing, _) in view.read_about(guide, PLACE_OF) {
                let moves = view.read(FactKey::new(thing, PHYS_MOBILE)).is_some();
                if moves || !Self::within(view, guide, thing, other) {
                    continue;
                }
                told.extend(OF_THE_PLACE.iter().map(|f| (*f, thing, guide)));
                for f in view.read_all(FactKey::pair(guide, HELD, thing)) {
                    if let Some([good, _, _]) = f.value.as_vec3() {
                        told.insert((NUTRITION, EntityId::from_raw(good as u64), guide));
                    }
                }
                if let Some(good) = entity(view, FactKey::pair(guide, YIELDS, thing)) {
                    told.insert((NUTRITION, good, guide));
                }
            }
            for (fact, about, by) in told {
                let mine = FactKey::pair(who, fact, about);
                let again = !said.insert(mine);
                if again || about == who || view.read(mine).is_some() {
                    continue; // one knows better oneself
                }
                let theirs = FactKey::pair(by, fact, about);
                for f in view.read_all(theirs) {
                    let change = match fact == HELD {
                        true => Change::Add(f.value),
                        false => Change::Set(f.value),
                    };
                    push(mine, change, "told", theirs);
                }
            }
        }
    }
}

impl System for Exile {
    fn id(&self) -> SystemId {
        // Before perception, so that what is seen stands over what is told (as with hearing).
        SystemId::new("information.exile")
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
        let towns = match basis {
            0 => None,
            b => view.changed_since(SOC_SENTENCE, b - 1),
        };
        let mut out = Vec::new();
        // Who has been told something already.
        let told = std::cell::RefCell::new(BTreeSet::new());
        let mut push = |key: FactKey, change: Change, why: &'static str, from: FactKey| {
            told.borrow_mut().insert(key.entity);
            let cause = Cause::new(why);
            out.push(Proposal::new(self.id(), key, basis, change, cause).because(from));
        };
        for town in towns.unwrap_or_else(|| view.entities_with(SOC_SENTENCE)) {
            for (who, f) in view.read_about(town, SOC_SENTENCE) {
                let sentence = FactKey::pair(town, SOC_SENTENCE, who);
                let out_now = matches!(f.value.as_vec3(), Some([BANISHED, _, _]));
                let knows = FactKey::pair(who, CAST_OUT, town);
                match (out_now, view.read(knows).is_some()) {
                    (true, false) => {}
                    (false, true) => {
                        push(knows, Change::Tombstone, "let_back", sentence);
                        let back = FactKey::pair(who, LET_BACK, town);
                        push(back, Change::Set(Value::Bool(true)), "let_back", sentence);
                        for (other, _) in view.read_about(who, REFUGE) {
                            let there = FactKey::pair(who, REFUGE, other);
                            push(there, Change::Tombstone, "let_back", sentence);
                        }
                        continue;
                    }
                    _ => continue,
                }
                push(knows, Change::Set(Value::Bool(true)), "cast_out", sentence);
                Self::tell_the_way(view, who, town, sentence, &mut push);
            }
        }
        // Whoever is of the town again need not be told that they may be.
        for who in view.entities_with(LET_BACK) {
            for (town, _) in view.read_about(who, LET_BACK) {
                let of = FactKey::new(who, SOC_MEMBER);
                if entity(view, of) == Some(town) {
                    let back = FactKey::pair(who, LET_BACK, town);
                    push(back, Change::Tombstone, "belongs", of);
                }
            }
        }
        // And whoever wants to be gone asks after the same (Amendment A-114).
        let restless = match basis {
            0 => None,
            b => view.changed_since(MIND_AMBITION, b - 1),
        };
        for who in restless.unwrap_or_else(|| view.entities_with(MIND_AMBITION)) {
            let wish = FactKey::new(who, MIND_AMBITION);
            let away = view.read(wish).and_then(|f| f.value.as_vec3());
            let known = !view.read_about(who, REFUGE).is_empty();
            if let Some([AWAY, town, _]) = away.filter(|_| !known) {
                let town = EntityId::from_raw(town.max(0) as u64);
                Self::tell_the_way(view, who, town, wish, &mut push);
            }
        }
        // And where one's town is gathered (Amendment A-133).
        let called = match basis {
            0 => None,
            b => view.changed_since(SOC_GATHERING, b - 1),
        };
        for town in called.unwrap_or_else(|| view.entities_with(SOC_GATHERING)) {
            let on = view.read(FactKey::new(town, SOC_GATHERING)).is_some();
            let at = view.read(FactKey::new(town, SOC_GATHERS_AT));
            if let (true, Some([at, _, _])) = (on, at.and_then(|f| f.value.as_vec3())) {
                let busy = told.borrow().clone();
                let spot = EntityId::from_raw(at.max(0) as u64);
                Self::tell_where(view, town, spot, &busy, &mut push);
            }
        }
        out
    }
}
