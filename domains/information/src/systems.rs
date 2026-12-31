//! Perception (Vol. II Ch. 4 *Observation*; Vol. I Ch. 4 §10.1; Amendment A-8): reality, as
//! Physical Reality and Living Systems publish it, turned into what one mind observes, believes,
//! and remembers.

use crate::schema::{
    AFFECTION, BLOCKED, ECON_OWNER, FELT_BODY_HEAT, FELT_FATIGUE, FELT_HEALTH, FELT_HUNGER,
    FELT_NEED, FELT_NEED_MET_BY, GOING_TO, IN_SIGHT, LEADS_TO, LIVING_BODY_HEAT, LIVING_FATIGUE,
    LIVING_HEALTH, LIVING_HUNGER, LIVING_KIND_MET_BY, LIVING_NEED, LIVING_NEED_KIND,
    LIVING_SIGHT_RANGE, MADE_OF, MIND_TEMPERAMENT, NUTRITION, OPEN, OWNER, PHYS_ACT_REFUSED,
    PHYS_CONTAINED_IN, PHYS_IN_VIEW, PHYS_LEADS_TO, PHYS_MADE_OF, PHYS_MOBILE, PHYS_NUTRITION,
    PHYS_PICKED, PHYS_PORTAL_OPEN, PHYS_SEEN_WHOLE, PHYS_SOLID, PHYS_TEMPERATURE,
    PHYS_TRAVEL_BLOCKED, PHYS_TRAVEL_TO, PLACE_OF, REFUSED, RES_STOCK, RES_YIELD, SOC_JOB_CARRIES,
    SOC_JOB_FROM, SOC_JOB_HOURS, SOC_JOB_KEEP, SOC_JOB_MAKES, SOC_JOB_TO, SOC_ROLE, STOCK,
    WARMTH_OF, WORK_CARRIES, WORK_FROM, WORK_HOURS, WORK_KEEP, WORK_MAKES, WORK_ROLE, WORK_TO,
    YIELDS,
};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::hierarchy::ancestry;
use kernel::identity::EntityId;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, PerEntity, System, TickContext};
use kernel::time::Step;
use kernel::value::Value;
use std::collections::{BTreeMap, BTreeSet};

// Perception reads what is in view and the facts it reports about what is seen, the air and
// the body it feels, the body's own intent and reports — and its own beliefs, to write only
// what changed.
const PERCEPTION_READS: &[FactType] = &[
    crate::schema::SOC_JOB_OPEN,
    crate::schema::SOC_JOB_LAST,
    crate::schema::OPEN_POST,
    crate::schema::TALE,
    crate::schema::TALE_TO,
    crate::schema::TALE_KIND,
    crate::schema::ECON_COIN,
    crate::schema::ECON_PRICE,
    crate::schema::SOC_HOUSEHOLD,
    crate::schema::SOC_MEMBER,
    crate::schema::SOC_HEAD,
    crate::schema::SOC_GOVERNMENT,
    crate::schema::SOC_TERM,
    crate::schema::SOC_PEOPLE,
    crate::schema::SOC_RISING,
    crate::schema::SOC_GATHERING,
    crate::schema::SOC_GATHERS_AT,
    crate::schema::SOC_MOURNS,
    crate::schema::CULTURE_KEEPS,
    crate::schema::CULTURE_NAME,
    crate::schema::SOC_SIDES,
    crate::schema::SOC_SEAT,
    crate::schema::FELT_HEADS,
    crate::schema::TOWN_HEAD,
    crate::schema::TOWN_GOVERNMENT,
    crate::schema::TOWN_TERM,
    crate::schema::TOWN_PEOPLE,
    crate::schema::TOWN_RISING,
    crate::schema::TOWN_GATHERING,
    crate::schema::TOWN_GATHERS_AT,
    crate::schema::TOWN_MOURNS,
    crate::schema::KEEPS,
    crate::schema::NAME,
    crate::schema::FELT_SEAT,
    crate::schema::FELT_PURSE,
    crate::schema::FELT_COIN,
    crate::schema::FELT_HOUSEHOLD,
    crate::schema::FELT_TOWN,
    crate::schema::FELT_RESTLESSNESS,
    crate::schema::LIVING_RESTLESSNESS,
    crate::schema::LIVING_PRIDE,
    crate::schema::LIVING_MOOD,
    crate::schema::LIVING_SICKNESS,
    crate::schema::LIVING_VIGOUR,
    crate::schema::LIVING_YOUTH,
    crate::schema::LIVING_INFANT,
    crate::schema::LIVING_PARENT,
    crate::schema::LIVING_SHAME,
    crate::schema::SOC_BOND,
    crate::schema::FELT_MOOD,
    crate::schema::FELT_SICKNESS,
    crate::schema::FELT_VIGOUR,
    crate::schema::FELT_YOUTH,
    crate::schema::BORN_OF,
    crate::schema::FELT_SHAME,
    crate::schema::BONDED,
    crate::schema::LIVING_LONELINESS,
    crate::schema::FELT_LONELINESS,
    crate::schema::FEELINGS[0].0,
    crate::schema::FEELINGS[1].0,
    crate::schema::FEELINGS[2].0,
    crate::schema::FEELINGS[3].0,
    crate::schema::FEELINGS[4].0,
    crate::schema::FELT_ANGER,
    crate::schema::FELT_GRATITUDE,
    crate::schema::FELT_GUILT,
    crate::schema::FELT_FEAR,
    crate::schema::FELT_GRIEF,
    crate::schema::FELT_PRIDE,
    crate::schema::FELT_HEAT,
    crate::schema::FELT_HEAT_FROM,
    crate::schema::PERIL_OF,
    crate::schema::PHYS_HEAT_EXPOSURE,
    crate::schema::PHYS_HEAT_FROM,
    crate::schema::PHYS_SMOKE,
    crate::schema::PHYS_BURNING,
    crate::schema::PHYS_KEPT_FIRE,
    crate::schema::HELD,
    crate::schema::RES_HELD,
    crate::schema::RES_RESTOCK,
    crate::schema::RES_STORE,
    crate::schema::PHYS_WORKING_AT,
    crate::schema::LOOSE,
    crate::schema::TOOL_QUALITY,
    crate::schema::RES_LOOSE,
    crate::schema::PHYS_TOOL_QUALITY,
    crate::schema::HARDNESS,
    crate::schema::FIXTURE,
    crate::schema::WALLED,
    crate::schema::LIES_AT,
    crate::schema::GROUND,
    crate::schema::INTEGRITY,
    crate::schema::PHYS_HARDNESS,
    crate::schema::PHYS_ENCLOSED,
    crate::schema::PHYS_PLACE,
    crate::schema::PHYS_GROUND,
    crate::schema::PHYS_PAVED,
    crate::schema::PHYS_INTEGRITY,
    ECON_OWNER,
    OWNER,
    PHYS_SOLID,
    PHYS_PICKED,
    SOC_ROLE,
    SOC_JOB_CARRIES,
    SOC_JOB_MAKES,
    SOC_JOB_FROM,
    SOC_JOB_TO,
    SOC_JOB_KEEP,
    SOC_JOB_HOURS,
    WORK_ROLE,
    WORK_CARRIES,
    WORK_MAKES,
    WORK_FROM,
    WORK_TO,
    WORK_KEEP,
    WORK_HOURS,
    FELT_HUNGER,
    LIVING_HUNGER,
    NUTRITION,
    PHYS_NUTRITION,
    RES_YIELD,
    YIELDS,
    RES_STOCK,
    STOCK,
    PHYS_MADE_OF,
    MADE_OF,
    LIVING_NEED,
    LIVING_NEED_KIND,
    LIVING_KIND_MET_BY,
    PHYS_MOBILE,
    FELT_NEED,
    FELT_NEED_MET_BY,
    LIVING_SIGHT_RANGE,
    PHYS_IN_VIEW,
    PHYS_SEEN_WHOLE,
    PHYS_CONTAINED_IN,
    crate::schema::PHYS_POSITION,
    PHYS_LEADS_TO,
    PHYS_PORTAL_OPEN,
    PHYS_TEMPERATURE,
    PHYS_TRAVEL_TO,
    PHYS_TRAVEL_BLOCKED,
    crate::schema::PHYS_CAME_BY,
    PHYS_ACT_REFUSED,
    LIVING_BODY_HEAT,
    LIVING_FATIGUE,
    LIVING_HEALTH,
    FELT_FATIGUE,
    FELT_HEALTH,
    IN_SIGHT,
    PLACE_OF,
    LEADS_TO,
    OPEN,
    WARMTH_OF,
    FELT_BODY_HEAT,
    GOING_TO,
    BLOCKED,
    REFUSED,
];
const PERCEPTION_WRITES: &[FactType] = &[
    crate::schema::OPEN_POST,
    crate::schema::FELT_COIN,
    crate::schema::FELT_HOUSEHOLD,
    crate::schema::FELT_TOWN,
    crate::schema::FELT_HEADS,
    crate::schema::TOWN_HEAD,
    crate::schema::TOWN_GOVERNMENT,
    crate::schema::TOWN_TERM,
    crate::schema::TOWN_PEOPLE,
    crate::schema::TOWN_RISING,
    crate::schema::TOWN_GATHERING,
    crate::schema::TOWN_GATHERS_AT,
    crate::schema::TOWN_MOURNS,
    crate::schema::KEEPS,
    crate::schema::NAME,
    crate::schema::FELT_SEAT,
    crate::schema::FELT_PURSE,
    crate::schema::FELT_ANGER,
    crate::schema::FELT_GRATITUDE,
    crate::schema::FELT_GUILT,
    crate::schema::FELT_FEAR,
    crate::schema::FELT_GRIEF,
    crate::schema::FELT_LONELINESS,
    crate::schema::FELT_MOOD,
    crate::schema::FELT_SICKNESS,
    crate::schema::FELT_VIGOUR,
    crate::schema::FELT_YOUTH,
    crate::schema::BORN_OF,
    crate::schema::FELT_SHAME,
    crate::schema::BONDED,
    crate::schema::FELT_PRIDE,
    crate::schema::FELT_RESTLESSNESS,
    crate::schema::FELT_HEAT,
    crate::schema::FELT_HEAT_FROM,
    crate::schema::PERIL_OF,
    crate::schema::HELD,
    crate::schema::LOOSE,
    crate::schema::TOOL_QUALITY,
    crate::schema::HARDNESS,
    crate::schema::FIXTURE,
    crate::schema::WALLED,
    crate::schema::LIES_AT,
    crate::schema::GROUND,
    crate::schema::INTEGRITY,
    OWNER,
    WORK_ROLE,
    WORK_CARRIES,
    WORK_MAKES,
    WORK_FROM,
    WORK_TO,
    WORK_KEEP,
    WORK_HOURS,
    FELT_HUNGER,
    NUTRITION,
    YIELDS,
    STOCK,
    MADE_OF,
    FELT_NEED,
    FELT_NEED_MET_BY,
    FELT_FATIGUE,
    FELT_HEALTH,
    IN_SIGHT,
    PLACE_OF,
    LEADS_TO,
    OPEN,
    WARMTH_OF,
    FELT_BODY_HEAT,
    GOING_TO,
    BLOCKED,
    REFUSED,
];

/// Every mind with senses perceives, each step:
///
/// - **itself** — where it stands, how warm the air is there, how warm its body feels, how tired
///   and how well it feels, where it is trying to go, whether its way is blocked, and what it
///   last could not do (the dead feel only that they are dead, and perceive nothing more);
/// - **what is in view** — where each thing it sees is (stamped *seen* as it comes into sight),
///   and for an opening, where it leads and whether it is open;
/// - **what it lost sight of** — the belief about it is stamped with this moment, the last time
///   it was seen, and then left alone: memory.
///
/// A belief is written only when it changes (or, losing sight, once to stamp it), so a still
/// world writes nothing. Warmth, felt or remembered, is only noticed in steps of the world's
/// declared resolution.
pub struct Perception {
    step: Step,
    warmth_resolution: i64,
    need_resolution: i64,
}

impl Perception {
    /// Perceive as `step` says, noticing changes of warmth of at least `warmth_resolution`
    /// centidegrees, and of fatigue or health of at least `need_resolution` hundredths of a
    /// percent.
    pub const fn new(step: Step, warmth_resolution: i64, need_resolution: i64) -> Self {
        Self {
            step,
            warmth_resolution,
            need_resolution,
        }
    }
}

fn int(view: &dyn CommittedView, key: FactKey) -> Option<i64> {
    view.read(key).and_then(|f| f.value.as_int())
}

fn value(view: &dyn CommittedView, key: FactKey) -> Option<Value> {
    view.read(key).map(|f| f.value)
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

/// How far `who` is from being grown, if at all: past all the way, while too young to walk (Amendment
/// A-117).
pub(crate) fn young(view: &dyn CommittedView, who: EntityId) -> Option<i64> {
    let youth = int(view, FactKey::new(who, crate::schema::LIVING_YOUTH))?;
    let infant = view.read(FactKey::new(who, crate::schema::LIVING_INFANT));
    Some(if infant.is_some() {
        10_000 + youth
    } else {
        youth
    })
}

/// The air temperature where `entity` stands: its place's, or the nearest enclosing place's.
fn air_around(view: &dyn CommittedView, entity: EntityId) -> Option<i64> {
    ancestry(view, entity, PHYS_CONTAINED_IN)
        .into_iter()
        .skip(1)
        .find_map(|place| int(view, FactKey::new(place, PHYS_TEMPERATURE)))
}

// What a mind feels of itself, and what of itself that is.
const FELT_OF: &[(FactType, FactType)] = &[
    (FELT_HEALTH, LIVING_HEALTH),
    (FELT_HUNGER, LIVING_HUNGER),
    (FELT_FATIGUE, LIVING_FATIGUE),
    (
        crate::schema::FELT_RESTLESSNESS,
        crate::schema::LIVING_RESTLESSNESS,
    ),
    (crate::schema::FELT_PRIDE, crate::schema::LIVING_PRIDE),
    (crate::schema::FELT_MOOD, crate::schema::LIVING_MOOD),
    (crate::schema::FELT_SICKNESS, crate::schema::LIVING_SICKNESS),
    (crate::schema::FELT_VIGOUR, crate::schema::LIVING_VIGOUR),
    (crate::schema::FELT_SHAME, crate::schema::LIVING_SHAME),
    (
        crate::schema::FELT_LONELINESS,
        crate::schema::LIVING_LONELINESS,
    ),
    (FELT_BODY_HEAT, LIVING_BODY_HEAT),
    (WORK_ROLE, SOC_ROLE),
    (GOING_TO, PHYS_TRAVEL_TO),
    (BLOCKED, PHYS_TRAVEL_BLOCKED),
    (REFUSED, PHYS_ACT_REFUSED),
    (crate::schema::FELT_HEAT, crate::schema::PHYS_HEAT_EXPOSURE),
    (crate::schema::FELT_HEAT_FROM, crate::schema::PHYS_HEAT_FROM),
];
// What a mind believes of a thing, and what of the thing that is.
const BELIEVED_OF: &[(FactType, FactType)] = &[
    (PLACE_OF, PHYS_CONTAINED_IN),
    (WARMTH_OF, PHYS_TEMPERATURE),
    (STOCK, RES_STOCK),
    (crate::schema::LOOSE, crate::schema::RES_LOOSE),
    (crate::schema::INTEGRITY, crate::schema::PHYS_INTEGRITY),
    (crate::schema::WALLED, crate::schema::PHYS_ENCLOSED),
    (crate::schema::LIES_AT, crate::schema::PHYS_POSITION),
    (OWNER, ECON_OWNER),
    (OPEN, PHYS_PORTAL_OPEN),
    (crate::schema::PERIL_OF, crate::schema::PHYS_SMOKE),
];

/// The fact a belief is about (Amendment A-55): a mind comes to believe a thing is somewhere because
/// it is, and feels hungry because its body is. What it believes follows from what came to be so.
fn about_fact(belief: FactKey) -> Option<FactKey> {
    let of = |table: &[(FactType, FactType)]| {
        table
            .iter()
            .find(|(mine, _)| *mine == belief.fact_type)
            .map(|(_, theirs)| *theirs)
    };
    match belief.about {
        None => of(FELT_OF).map(|fact| FactKey::new(belief.entity, fact)),
        Some(whom)
            if crate::schema::FEELINGS
                .iter()
                .any(|(_, m)| *m == belief.fact_type) =>
        {
            crate::schema::FEELINGS
                .iter()
                .find(|(_, mine)| *mine == belief.fact_type)
                .map(|(theirs, _)| FactKey::pair(belief.entity, *theirs, whom))
        }
        Some(object) if belief.fact_type == FELT_NEED => {
            Some(FactKey::pair(belief.entity, LIVING_NEED, object))
        }
        Some(thing) => of(BELIEVED_OF).map(|fact| FactKey::new(thing, fact)),
    }
}

impl Perception {
    /// Where an opening or a place lies within what holds it (Amendment A-70).
    fn know_where(
        &self,
        view: &dyn CommittedView,
        ctx: &TickContext,
        out: &mut Vec<Proposal>,
        mind: EntityId,
        thing: EntityId,
        why: &'static str,
    ) {
        let lies = value(view, FactKey::new(thing, crate::schema::PHYS_POSITION));
        let key = FactKey::pair(mind, crate::schema::LIES_AT, thing);
        self.mirror(view, ctx, out, key, lies, why);
    }

    /// The way one just came (Amendment A-71): whoever goes through a door knows that it is there,
    /// where it leads, and that it leads back, light or dark; and whoever crosses open ground knows
    /// what it lies in, though it never stopped there. What is in sight is known by sight.
    #[allow(clippy::too_many_arguments)]
    fn know_way_back(
        &self,
        view: &dyn CommittedView,
        ctx: &TickContext,
        out: &mut Vec<Proposal>,
        mind: EntityId,
        here: Option<Value>,
        in_sight: &BTreeSet<EntityId>,
    ) {
        for passed in view.read_all(FactKey::new(mind, crate::schema::PHYS_CAME_BY)) {
            let Value::Entity(by) = passed.value else {
                continue;
            };
            // Only as it happens: a door far behind may have been shut since.
            let ago = view.tick().saturating_sub(passed.provenance.tick);
            if ago > self.step.period_ticks || in_sight.contains(&by) {
                continue;
            }
            let about = |fact| FactKey::pair(mind, fact, by);
            let place = value(view, FactKey::new(by, PHYS_CONTAINED_IN));
            if place.is_some() {
                self.mirror(view, ctx, out, about(PLACE_OF), place, "came_by");
            }
            if let Some(leads) = value(view, FactKey::new(by, PHYS_LEADS_TO)) {
                self.know_where(view, ctx, out, mind, by, "came_by");
                self.mirror(view, ctx, out, about(LEADS_TO), Some(leads), "came_by");
                let open = Some(Value::Bool(true));
                self.mirror(view, ctx, out, about(OPEN), open, "came_by");
            } else if here != Some(passed.value) {
                self.know_where(view, ctx, out, mind, by, "came_by");
                let walled = value(view, FactKey::new(by, crate::schema::PHYS_ENCLOSED))
                    == Some(Value::Bool(true));
                let walled = Some(Value::Bool(walled));
                self.mirror(
                    view,
                    ctx,
                    out,
                    about(crate::schema::WALLED),
                    walled,
                    "came_by",
                );
            }
        }
    }

    fn propose(
        &self,
        ctx: &TickContext,
        key: FactKey,
        change: Change,
        why: &'static str,
    ) -> Proposal {
        Proposal::new(
            SystemId::new("information.perception"),
            key,
            ctx.basis_tick(),
            change,
            Cause::new(why),
        )
        .because_of(about_fact(key))
    }

    /// Write `now` at `key` if it differs from what is held (removing it when `now` is `None`).
    fn mirror(
        &self,
        view: &dyn CommittedView,
        ctx: &TickContext,
        out: &mut Vec<Proposal>,
        key: FactKey,
        now: Option<Value>,
        why: &'static str,
    ) {
        match (value(view, key), now) {
            (held, Some(v)) if held != Some(v) => {
                out.push(self.propose(ctx, key, Change::Set(v), why));
            }
            (Some(_), None) => out.push(self.propose(ctx, key, Change::Tombstone, why)),
            _ => {}
        }
    }

    /// Which posts nobody holds (Amendment A-65), as far as one knows: one learns it of a store one is
    /// at, or by knowing whoever held the post to be dead.
    fn know_posts(
        &self,
        view: &dyn CommittedView,
        ctx: &TickContext,
        out: &mut Vec<Proposal>,
        mind: EntityId,
        here: Option<Value>,
    ) {
        use crate::schema::{OPEN_POST, SOC_JOB_LAST, SOC_JOB_OPEN};
        let mut jobs: BTreeSet<EntityId> = view.entities_with(SOC_JOB_OPEN).into_iter().collect();
        jobs.extend(view.read_about(mind, OPEN_POST).into_iter().map(|(j, _)| j));
        for job in jobs {
            let store = value(view, FactKey::new(job, SOC_JOB_TO));
            let Some(Value::Entity(at)) = store else {
                continue;
            };
            let key = FactKey::pair(mind, OPEN_POST, job);
            let there = here == store || here == value(view, FactKey::new(at, PHYS_CONTAINED_IN));
            let open = view.read(FactKey::new(job, SOC_JOB_OPEN)).is_some();
            let mine = value(view, FactKey::new(mind, SOC_ROLE)) == Some(Value::Entity(job));
            if there || mine {
                self.mirror(view, ctx, out, key, store.filter(|_| open && !mine), "seen");
            } else if open && value(view, key).is_none() {
                let last = value(view, FactKey::new(job, SOC_JOB_LAST));
                let Some(Value::Entity(last)) = last else {
                    continue;
                };
                if crate::tales::knows_dead(view, mind, last) {
                    self.mirror(view, ctx, out, key, store, "knew_who_held_it");
                }
            }
        }
    }

    /// Write a warmth at `key` if none is held or it has moved by the world's resolution.
    #[allow(clippy::too_many_arguments)]
    fn feel(
        &self,
        view: &dyn CommittedView,
        ctx: &TickContext,
        out: &mut Vec<Proposal>,
        key: FactKey,
        now: i64,
        resolution: i64,
    ) {
        // A change smaller than the resolution goes unnoticed — except reaching zero, which
        // always is.
        let changed = int(view, key).map_or(true, |held| {
            (now - held).abs() >= resolution || (now == 0 && held != 0)
        });
        if changed {
            out.push(self.propose(ctx, key, Change::Set(Value::Int(now)), "felt"));
        }
    }

    /// Bring what `mind` believes `store` holds in line with what it holds (Amendment A-50): so
    /// many whole units of each material, counting what was just put in and is not yet taken in.
    /// `afresh` — come into sight, or arrived in it — every value is written again, so the belief
    /// is as fresh as the look. Returns the materials held.
    #[allow(clippy::too_many_arguments)]
    fn know_held(
        &self,
        view: &dyn CommittedView,
        ctx: &TickContext,
        out: &mut Vec<Proposal>,
        mind: EntityId,
        store: EntityId,
        afresh: bool,
        why: &'static str,
    ) -> Vec<EntityId> {
        let mut held: std::collections::BTreeMap<EntityId, i64> = Default::default();
        for (m, f) in view.read_about(store, crate::schema::RES_HELD) {
            *held.entry(m).or_insert(0) += f.value.as_int().unwrap_or(0);
        }
        for (m, f) in view.read_about(store, crate::schema::RES_RESTOCK) {
            *held.entry(m).or_insert(0) += f.value.as_int().unwrap_or(0) * 100;
        }
        let now: BTreeSet<Value> = held
            .into_iter()
            .filter_map(|(m, hundredths)| {
                let units = hundredths / 100;
                // And what it costs there, if anything (Amendment A-64).
                let price = FactKey::pair(store, crate::schema::ECON_PRICE, m);
                let price = int(view, price).unwrap_or(0);
                (units > 0).then_some(Value::Vec3([m.raw() as i64, units, price]))
            })
            .collect();
        let key = FactKey::pair(mind, crate::schema::HELD, store);
        let believed: BTreeSet<Value> = view.read_all(key).into_iter().map(|f| f.value).collect();
        for v in &now {
            if afresh || !believed.contains(v) {
                out.push(self.propose(ctx, key, Change::Add(*v), why));
            }
        }
        for v in believed.difference(&now) {
            out.push(self.propose(ctx, key, Change::Remove(*v), why));
        }
        now.iter()
            .filter_map(|v| v.as_vec3())
            .map(|[m, _, _]| EntityId::from_raw(m as u64))
            .collect()
    }

    fn perceive(
        &self,
        view: &dyn CommittedView,
        ctx: &TickContext,
        mind: EntityId,
        out: &mut Vec<Proposal>,
    ) {
        // One's health first: the dead feel that, and then nothing more (Amendment A-10).
        if let Some(health) = int(view, FactKey::new(mind, LIVING_HEALTH)) {
            let key = FactKey::new(mind, FELT_HEALTH);
            self.feel(view, ctx, out, key, health, self.need_resolution);
            if health == 0 {
                return;
            }
        }
        // Hunger and fatigue are levels (Amendment A-20): one knows them as they are, the body's
        // level copied when it changes course — nothing to feel anew every step.
        for (body, felt) in [
            (LIVING_HUNGER, FELT_HUNGER),
            (LIVING_FATIGUE, FELT_FATIGUE),
            (
                crate::schema::LIVING_RESTLESSNESS,
                crate::schema::FELT_RESTLESSNESS,
            ),
            (crate::schema::LIVING_PRIDE, crate::schema::FELT_PRIDE),
            (crate::schema::LIVING_MOOD, crate::schema::FELT_MOOD),
            (crate::schema::LIVING_SICKNESS, crate::schema::FELT_SICKNESS),
            (crate::schema::LIVING_VIGOUR, crate::schema::FELT_VIGOUR),
            (crate::schema::LIVING_SHAME, crate::schema::FELT_SHAME),
            (
                crate::schema::LIVING_LONELINESS,
                crate::schema::FELT_LONELINESS,
            ),
        ] {
            let level = value(view, FactKey::new(mind, body));
            self.mirror(view, ctx, out, FactKey::new(mind, felt), level, "felt");
        }
        // How old one is, as far as it matters, and whose one is (Amendments A-117, A-118).
        let youth = young(view, mind).map(Value::Int);
        let key = FactKey::new(mind, crate::schema::FELT_YOUTH);
        self.mirror(view, ctx, out, key, youth, "felt");
        for (parent, f) in view.read_about(mind, crate::schema::LIVING_PARENT) {
            let key = FactKey::pair(mind, crate::schema::BORN_OF, parent);
            self.mirror(view, ctx, out, key, Some(f.value), "felt");
        }
        // Whom one lives among, and what one has to spend (Amendment A-64).
        let house = value(view, FactKey::new(mind, crate::schema::SOC_HOUSEHOLD));
        let town = value(view, FactKey::new(mind, crate::schema::SOC_MEMBER));
        let heads = view.holding(crate::schema::SOC_HEAD, Value::Entity(mind));
        let heads = heads.first().map(|t| Value::Entity(*t));
        let head = match town {
            Some(Value::Entity(town)) => value(view, FactKey::new(town, crate::schema::SOC_HEAD)),
            _ => None,
        };
        let head = head.filter(|h| *h != Value::Entity(mind));
        // How it is governed, and what becomes of that (Amendments A-129, A-130).
        let of_town = |fact| match town {
            Some(Value::Entity(town)) => view.read(FactKey::new(town, fact)),
            _ => None,
        };
        let since = |f: Option<kernel::fact::Fact>| f.map_or(0, |f| f.provenance.tick as i64);
        let right = of_town(crate::schema::SOC_TERM);
        let headed = of_town(crate::schema::SOC_HEAD);
        let term = headed.map(|_| {
            let how = right.and_then(|f| f.value.as_int()).unwrap_or(1);
            Value::Vec3([how, since(right), since(headed)])
        });
        let rising = of_town(crate::schema::SOC_RISING).and_then(|f| f.value.as_vec3());
        let sides = of_town(crate::schema::SOC_SIDES).and_then(|f| f.value.as_vec3());
        let rising = rising.map(|[who, _, _]| {
            let [for_, against, _] = sides.unwrap_or([1, 1, 0]);
            Value::Vec3([who, for_, against])
        });
        let government = of_town(crate::schema::SOC_GOVERNMENT).map(|f| f.value);
        // Whether it is gathered, and where (Amendment A-133).
        let gathering = of_town(crate::schema::SOC_GATHERING).map(|f| f.value);
        let mourns = of_town(crate::schema::SOC_MOURNS).map(|f| f.value);
        let gathers_at = of_town(crate::schema::SOC_GATHERS_AT).and_then(|f| f.value.as_vec3());
        let gathers_at = gathers_at.map(|[at, _, _]| Value::Entity(EntityId::from_raw(at as u64)));
        let people = of_town(crate::schema::SOC_PEOPLE).map(|f| f.value);
        let seat = value(view, FactKey::new(mind, crate::schema::SOC_SEAT));
        let purse = |e| int(view, FactKey::new(e, crate::schema::ECON_COIN));
        let shared = match house {
            Some(Value::Entity(h)) => purse(h),
            _ => None,
        };
        let coin = match (purse(mind), shared) {
            (None, None) => None,
            (mine, ours) => Some(Value::Int(mine.unwrap_or(0) + ours.unwrap_or(0))),
        };
        for (fact, now) in [
            (crate::schema::FELT_HOUSEHOLD, house),
            (crate::schema::FELT_TOWN, town),
            (crate::schema::FELT_HEADS, heads),
            (crate::schema::TOWN_HEAD, head),
            (crate::schema::TOWN_GOVERNMENT, government),
            (crate::schema::TOWN_TERM, term),
            (crate::schema::TOWN_PEOPLE, people),
            (crate::schema::TOWN_RISING, rising),
            (crate::schema::TOWN_GATHERING, gathering),
            (crate::schema::TOWN_GATHERS_AT, gathers_at),
            (crate::schema::TOWN_MOURNS, mourns),
            (crate::schema::FELT_SEAT, seat),
            (crate::schema::FELT_COIN, coin),
            (crate::schema::FELT_PURSE, purse(mind).map(Value::Int)),
        ] {
            self.mirror(view, ctx, out, FactKey::new(mind, fact), now, "felt");
        }
        // Whom its town has a name for, and what name (Amendment A-136): to the nearest hundredth.
        let mut named: BTreeMap<EntityId, i64> = match town {
            Some(Value::Entity(town)) => view
                .read_about(town, crate::schema::CULTURE_NAME)
                .into_iter()
                .filter_map(|(who, f)| Some((who, f.value.as_vec3()?[0] / 100 * 100)))
                .collect(),
            _ => BTreeMap::new(),
        };
        for (who, _) in view.read_about(mind, crate::schema::NAME) {
            named.entry(who).or_insert(0);
        }
        for (who, name) in named {
            let key = FactKey::pair(mind, crate::schema::NAME, who);
            let name = Some(Value::Int(name)).filter(|_| name != 0);
            self.mirror(view, ctx, out, key, name, "common_knowledge");
        }
        // What one holds to, one knows (Amendment A-134).
        let set = |fact| -> BTreeSet<Value> {
            let all = view.read_all(FactKey::new(mind, fact)).into_iter();
            all.map(|f| f.value).collect()
        };
        let (held, knew) = (set(crate::schema::CULTURE_KEEPS), set(crate::schema::KEEPS));
        let key = FactKey::new(mind, crate::schema::KEEPS);
        for v in knew.difference(&held) {
            out.push(self.propose(ctx, key, Change::Remove(*v), "felt"));
        }
        for v in held.difference(&knew) {
            out.push(self.propose(ctx, key, Change::Add(*v), "felt"));
        }
        // What it feels about people (Amendment A-60): each a level, copied when it changes.
        let bonds = [(crate::schema::SOC_BOND, crate::schema::BONDED)];
        for (theirs, mine) in crate::schema::FEELINGS.iter().chain(&bonds) {
            let felt = view.read_about(mind, *theirs);
            for (about, level) in &felt {
                let key = FactKey::pair(mind, *mine, *about);
                self.mirror(view, ctx, out, key, Some(level.value), "felt");
            }
            for (about, _) in view.read_about(mind, *mine) {
                if !felt.iter().any(|(a, _)| *a == about) {
                    let key = FactKey::pair(mind, *mine, about);
                    out.push(self.propose(ctx, key, Change::Tombstone, "faded"));
                }
            }
        }
        // Needs that arose (Amendment A-11): how strongly, and how they are met — and letting go
        // of those that are gone.
        let needs = view.read_about(mind, LIVING_NEED);
        for (object, level) in &needs {
            let Some(level) = level.value.as_int() else {
                continue;
            };
            let key = FactKey::pair(mind, FELT_NEED, *object);
            self.feel(view, ctx, out, key, level, self.need_resolution);
            let met_by = match value(view, FactKey::pair(mind, LIVING_NEED_KIND, *object)) {
                Some(Value::Entity(kind)) => value(view, FactKey::new(kind, LIVING_KIND_MET_BY)),
                _ => None,
            };
            let key = FactKey::pair(mind, FELT_NEED_MET_BY, *object);
            self.mirror(view, ctx, out, key, met_by, "felt");
        }
        for (object, _) in view.read_about(mind, FELT_NEED) {
            if !needs.iter().any(|(o, _)| *o == object) {
                let key = FactKey::pair(mind, FELT_NEED, object);
                out.push(self.propose(ctx, key, Change::Tombstone, "eased"));
                let key = FactKey::pair(mind, FELT_NEED_MET_BY, object);
                if value(view, key).is_some() {
                    out.push(self.propose(ctx, key, Change::Tombstone, "eased"));
                }
            }
        }
        // One's work (Amendment A-18): the job one holds, as Society records it, and what it
        // asks — known as one knows oneself.
        let job = match value(view, FactKey::new(mind, SOC_ROLE)) {
            Some(Value::Entity(job)) => Some(job),
            _ => None,
        };
        let role = job.map(Value::Entity);
        self.mirror(
            view,
            ctx,
            out,
            FactKey::new(mind, WORK_ROLE),
            role,
            "my_work",
        );
        for (mine, society) in [
            (WORK_CARRIES, SOC_JOB_CARRIES),
            (WORK_MAKES, SOC_JOB_MAKES),
            (WORK_FROM, SOC_JOB_FROM),
            (WORK_TO, SOC_JOB_TO),
            (WORK_KEEP, SOC_JOB_KEEP),
            (WORK_HOURS, SOC_JOB_HOURS),
        ] {
            let now = job.and_then(|j| value(view, FactKey::new(j, society)));
            self.mirror(view, ctx, out, FactKey::new(mind, mine), now, "my_work");
        }
        // Oneself: where one stands, the air there, one's body, one's own intent and reports.
        let here = value(view, FactKey::new(mind, PHYS_CONTAINED_IN));
        self.mirror(
            view,
            ctx,
            out,
            FactKey::pair(mind, PLACE_OF, mind),
            here,
            "felt",
        );
        self.know_posts(view, ctx, out, mind, here);
        // The place one stands in: whether it is walled, and what its ground is (Amendment A-45),
        // known underfoot, light or dark.
        if let Some(Value::Entity(place)) = here {
            let walled = value(view, FactKey::new(place, crate::schema::PHYS_ENCLOSED))
                == Some(Value::Bool(true));
            let key = FactKey::pair(mind, crate::schema::WALLED, place);
            self.mirror(view, ctx, out, key, Some(Value::Bool(walled)), "felt");
            self.know_where(view, ctx, out, mind, place, "felt");
            // Under a floor or a pavement there is no ground to know of.
            let paved = value(view, FactKey::new(place, crate::schema::PHYS_PAVED))
                == Some(Value::Bool(true));
            let ground = ancestry(view, place, PHYS_CONTAINED_IN)
                .into_iter()
                .find_map(|p| value(view, FactKey::new(p, crate::schema::PHYS_GROUND)))
                .filter(|_| !walled && !paved);
            let key = FactKey::pair(mind, crate::schema::GROUND, place);
            self.mirror(view, ctx, out, key, ground, "felt");
        }
        if let (Some(Value::Entity(place)), Some(air)) = (here, air_around(view, mind)) {
            self.feel(
                view,
                ctx,
                out,
                FactKey::pair(mind, WARMTH_OF, place),
                air,
                self.warmth_resolution,
            );
        }
        if let Some(body) = int(view, FactKey::new(mind, LIVING_BODY_HEAT)) {
            self.feel(
                view,
                ctx,
                out,
                FactKey::new(mind, FELT_BODY_HEAT),
                body,
                self.warmth_resolution,
            );
        }
        for (theirs, mine) in [
            (PHYS_TRAVEL_TO, GOING_TO),
            (PHYS_TRAVEL_BLOCKED, BLOCKED),
            (PHYS_ACT_REFUSED, REFUSED),
        ] {
            let now = value(view, FactKey::new(mind, theirs));
            self.mirror(view, ctx, out, FactKey::new(mind, mine), now, "felt");
        }

        // The heat of a fire on one's body, and which (Amendment A-57).
        for (theirs, mine) in [
            (crate::schema::PHYS_HEAT_EXPOSURE, crate::schema::FELT_HEAT),
            (crate::schema::PHYS_HEAT_FROM, crate::schema::FELT_HEAT_FROM),
        ] {
            let now = value(view, FactKey::new(mind, theirs));
            self.mirror(view, ctx, out, FactKey::new(mind, mine), now, "felt");
        }

        // What is in view now, against what the mind was watching.
        let now = entities(view, FactKey::new(mind, PHYS_IN_VIEW));
        let before = entities(view, FactKey::new(mind, IN_SIGHT));
        // Every material seen this step, in anything — each learned once (Amendment A-16).
        let mut materials: BTreeSet<EntityId> = BTreeSet::new();
        let is_store = |e: EntityId| {
            view.read(FactKey::new(e, crate::schema::RES_STORE))
                .is_some()
        };
        // How dangerous each place is that one sees into (Amendment A-57): what burns there with no
        // one keeping it, and the smoke one breathes where one stands. Of the place one stands in,
        // one knows too that there is no danger, or no more.
        let mut peril: std::collections::BTreeMap<EntityId, i64> = Default::default();
        if let Some(Value::Entity(place)) = here {
            let smoke = int(view, FactKey::new(place, crate::schema::PHYS_SMOKE)).unwrap_or(0);
            peril.insert(place, smoke);
        }
        for &seen in &now {
            let fierce = int(view, FactKey::new(seen, crate::schema::PHYS_BURNING)).unwrap_or(0);
            let kept = value(view, FactKey::new(seen, crate::schema::PHYS_KEPT_FIRE))
                == Some(Value::Bool(true));
            if fierce <= 0 || kept {
                continue;
            }
            let walls = value(view, FactKey::new(seen, crate::schema::PHYS_PLACE))
                == Some(Value::Bool(true));
            let place = if walls {
                Some(Value::Entity(seen))
            } else {
                value(view, FactKey::new(seen, PHYS_CONTAINED_IN))
            };
            if let Some(Value::Entity(place)) = place {
                *peril.entry(place).or_insert(0) += fierce;
            }
        }
        for (place, how) in peril {
            let key = FactKey::pair(mind, crate::schema::PERIL_OF, place);
            if how == 0 {
                self.mirror(view, ctx, out, key, None, "safe_again");
            } else {
                self.feel(view, ctx, out, key, how, self.need_resolution);
            }
        }
        // The store one stands in (Amendment A-50): what it holds is known by sight or by feel, as
        // the ground underfoot is — afresh on arriving.
        if let Some(Value::Entity(place)) =
            here.filter(|p| matches!(p, Value::Entity(e) if is_store(*e)))
        {
            let arrived = value(view, FactKey::pair(mind, PLACE_OF, mind)) != here;
            let held = self.know_held(view, ctx, out, mind, place, arrived, "felt");
            // Whose place it is one learns by being there (Amendment A-64).
            let owner = value(view, FactKey::new(place, ECON_OWNER));
            let key = FactKey::pair(mind, OWNER, place);
            self.mirror(view, ctx, out, key, owner, "felt");
            materials.extend(held);
        }
        self.know_way_back(view, ctx, out, mind, here, &now);
        for &seen in now.iter().filter(|e| **e != mind) {
            let place = value(view, FactKey::new(seen, PHYS_CONTAINED_IN));
            let key = FactKey::pair(mind, PLACE_OF, seen);
            match place {
                // Come into sight: seen now, whether or not it is where it was last seen.
                Some(place) if !before.contains(&seen) => {
                    out.push(self.propose(ctx, key, Change::Set(place), "seen"));
                }
                Some(_) => self.mirror(view, ctx, out, key, place, "seen"),
                None => {}
            }
            // How much a deposit holds, in whole units (Amendment A-15).
            // And, at a node, what lies worked loose (Amendment A-49).
            if let Some(loose) = int(view, FactKey::new(seen, crate::schema::RES_LOOSE)) {
                let key = FactKey::pair(mind, crate::schema::LOOSE, seen);
                self.mirror(view, ctx, out, key, Some(Value::Int(loose / 100)), "seen");
            }
            if let Some(held) = int(view, FactKey::new(seen, RES_STOCK)) {
                let units = Some(Value::Int(held / 100));
                self.mirror(
                    view,
                    ctx,
                    out,
                    FactKey::pair(mind, STOCK, seen),
                    units,
                    "seen",
                );
            }
            // What a store holds, afresh as it comes into sight (Amendment A-50).
            if is_store(seen) && here != Some(Value::Entity(seen)) {
                let came = !before.contains(&seen);
                materials.extend(self.know_held(view, ctx, out, mind, seen, came, "seen"));
            }
            // How whole it is, and, for a place, whether it is walled (Amendment A-45).
            let whole = value(view, FactKey::new(seen, crate::schema::PHYS_INTEGRITY));
            let whole_key = FactKey::pair(mind, crate::schema::INTEGRITY, seen);
            self.mirror(view, ctx, out, whole_key, whole, "seen");
            // Whether it is a fixture: solid, not a piece to carry off (Amendment A-45).
            let fixed = value(view, FactKey::new(seen, PHYS_SOLID)) == Some(Value::Bool(true));
            let fixed_key = FactKey::pair(mind, crate::schema::FIXTURE, seen);
            self.mirror(
                view,
                ctx,
                out,
                fixed_key,
                fixed.then_some(Value::Bool(true)),
                "seen",
            );
            // (The place one stands in is known underfoot, below.)
            let underfoot = here == Some(Value::Entity(seen));
            if !underfoot
                && value(view, FactKey::new(seen, crate::schema::PHYS_PLACE))
                    == Some(Value::Bool(true))
            {
                let walled = value(view, FactKey::new(seen, crate::schema::PHYS_ENCLOSED))
                    == Some(Value::Bool(true));
                let key = FactKey::pair(mind, crate::schema::WALLED, seen);
                self.mirror(view, ctx, out, key, Some(Value::Bool(walled)), "seen");
                self.know_where(view, ctx, out, mind, seen, "seen");
            }
            // Whose it is (Amendment A-19).
            let owner = value(view, FactKey::new(seen, ECON_OWNER));
            let owner_key = FactKey::pair(mind, OWNER, seen);
            self.mirror(view, ctx, out, owner_key, owner, "seen");
            // What it is made of, as far as can be seen (Amendment A-12).
            let made_of = entities(view, FactKey::new(seen, PHYS_MADE_OF));
            let believed = entities(view, FactKey::pair(mind, MADE_OF, seen));
            let key = FactKey::pair(mind, MADE_OF, seen);
            for m in made_of.difference(&believed) {
                out.push(self.propose(ctx, key, Change::Add(Value::Entity(*m)), "seen"));
            }
            // The materials it shows, for what they feed (Amendment A-16).
            materials.extend(made_of.iter().copied());
            // What a deposit yields (Amendment A-16).
            if let Some(yields) = value(view, FactKey::new(seen, RES_YIELD)) {
                let yields_key = FactKey::pair(mind, YIELDS, seen);
                self.mirror(view, ctx, out, yields_key, Some(yields), "seen");
                if let Value::Entity(m) = yields {
                    materials.insert(m);
                }
            }
            for m in believed.difference(&made_of) {
                out.push(self.propose(ctx, key, Change::Remove(Value::Entity(*m)), "seen"));
            }
            if let Some(leads) = value(view, FactKey::new(seen, PHYS_LEADS_TO)) {
                self.know_where(view, ctx, out, mind, seen, "seen");
                self.mirror(
                    view,
                    ctx,
                    out,
                    FactKey::pair(mind, LEADS_TO, seen),
                    Some(leads),
                    "seen",
                );
                let open = !matches!(
                    value(view, FactKey::new(seen, PHYS_PORTAL_OPEN)),
                    Some(Value::Bool(false))
                );
                self.mirror(
                    view,
                    ctx,
                    out,
                    FactKey::pair(mind, OPEN, seen),
                    Some(Value::Bool(open)),
                    "seen",
                );
            }
        }
        // A store just picked from, out of sight, is known by feel (Amendment A-50).
        if let Some(picked) = view.read(FactKey::new(mind, PHYS_PICKED)) {
            if let (Value::Entity(store), true) =
                (picked.value, view.tick() <= picked.provenance.tick + 2)
            {
                if is_store(store) && !now.contains(&store) && here != Some(picked.value) {
                    materials.extend(self.know_held(view, ctx, out, mind, store, false, "felt"));
                }
            }
        }
        for m in materials {
            // How hard it is (Amendment A-45).
            let hard = value(view, FactKey::new(m, crate::schema::PHYS_HARDNESS));
            if hard.is_some() {
                let key = FactKey::pair(mind, crate::schema::HARDNESS, m);
                self.mirror(view, ctx, out, key, hard, "seen");
            }
            // How good a tool it makes (Amendment A-49).
            let quality = value(view, FactKey::new(m, crate::schema::PHYS_TOOL_QUALITY));
            if quality.is_some() {
                let key = FactKey::pair(mind, crate::schema::TOOL_QUALITY, m);
                self.mirror(view, ctx, out, key, quality, "seen");
            }
            let fed = value(view, FactKey::new(m, PHYS_NUTRITION));
            if fed.is_some() {
                self.mirror(
                    view,
                    ctx,
                    out,
                    FactKey::pair(mind, NUTRITION, m),
                    fed,
                    "seen",
                );
            }
        }
        // What one picks from, digs, or works, one knows by feel, though too dark to see it: what
        // it yields, where it is, how much is left in it, and, at a node, what lies worked loose
        // (Amendments A-18, A-49) — for a pick, the steps after the pick and after its yield.
        let mut felt: Vec<EntityId> = Vec::new();
        if let Some(picked) = view.read(FactKey::new(mind, PHYS_PICKED)) {
            if let (Value::Entity(deposit), true) =
                (picked.value, view.tick() <= picked.provenance.tick + 2)
            {
                felt.push(deposit);
            }
        }
        if let Some(Value::Entity(node)) =
            value(view, FactKey::new(mind, crate::schema::PHYS_WORKING_AT))
        {
            felt.push(node);
        }
        for deposit in felt {
            // Seen, it is known already.
            if now.contains(&deposit) {
                continue;
            }
            if let Some(held) = int(view, FactKey::new(deposit, RES_STOCK)) {
                let key = FactKey::pair(mind, STOCK, deposit);
                self.mirror(view, ctx, out, key, Some(Value::Int(held / 100)), "felt");
            }
            if let Some(loose) = int(view, FactKey::new(deposit, crate::schema::RES_LOOSE)) {
                let key = FactKey::pair(mind, crate::schema::LOOSE, deposit);
                self.mirror(view, ctx, out, key, Some(Value::Int(loose / 100)), "felt");
            }
            if let Some(yields) = value(view, FactKey::new(deposit, RES_YIELD)) {
                let key = FactKey::pair(mind, YIELDS, deposit);
                self.mirror(view, ctx, out, key, Some(yields), "felt");
            }
            if let Some(place) = value(view, FactKey::new(deposit, PHYS_CONTAINED_IN)) {
                let key = FactKey::pair(mind, PLACE_OF, deposit);
                self.mirror(view, ctx, out, key, Some(place), "felt");
            }
        }
        // Lost sight of: stamp the belief with the last moment it was seen — then leave it be.
        // Except what was in one's own hand: one feels that it is gone (Amendment A-13) — and,
        // if it was put down where one stands, where it lies (Amendment A-18).
        let standing = value(view, FactKey::new(mind, PHYS_CONTAINED_IN));
        for &gone in before.difference(&now) {
            let key = FactKey::pair(mind, PLACE_OF, gone);
            match value(view, key) {
                Some(Value::Entity(holder)) if holder == mind => {
                    let lies = value(view, FactKey::new(gone, PHYS_CONTAINED_IN));
                    if lies.is_some() && lies == standing {
                        out.push(self.propose(ctx, key, Change::Set(lies.unwrap()), "put_down"));
                    } else {
                        out.push(self.propose(ctx, key, Change::Tombstone, "gone_from_hand"));
                    }
                }
                Some(last) => out.push(self.propose(ctx, key, Change::Set(last), "lost_sight")),
                None => {}
            }
        }
        // Absence (Amendment A-11): standing somewhere one takes in whole — lit, all of it in
        // sight, nothing in it to hide behind, and the view taken here, not on the way in
        // (Amendment A-40) — a person, a movable thing, or a thing one could carry off (made of
        // something, and no fixture: Amendment A-18) believed here and not seen is not here.
        if let Some(Value::Entity(here)) = value(view, FactKey::new(mind, PHYS_CONTAINED_IN)) {
            if value(view, FactKey::new(mind, PHYS_SEEN_WHOLE)) == Some(Value::Entity(here)) {
                for (thing, place) in view.read_about(mind, PLACE_OF) {
                    let portable = view.read(FactKey::new(thing, PHYS_MADE_OF)).is_some()
                        && value(view, FactKey::new(thing, PHYS_SOLID)) != Some(Value::Bool(true));
                    // A thing used up has nothing left to say of itself (Amendment A-54).
                    let gone = view.read(FactKey::new(thing, PHYS_CONTAINED_IN)).is_none();
                    let movable = gone
                        || view.read(FactKey::new(thing, LIVING_BODY_HEAT)).is_some()
                        || value(view, FactKey::new(thing, PHYS_MOBILE)) == Some(Value::Bool(true))
                        || portable;
                    if place.value == Value::Entity(here)
                        && thing != mind
                        && movable
                        && !now.contains(&thing)
                        && !before.contains(&thing)
                    {
                        let key = FactKey::pair(mind, PLACE_OF, thing);
                        out.push(self.propose(ctx, key, Change::Tombstone, "not_there"));
                    }
                }
            }
        }
        let sight = FactKey::new(mind, IN_SIGHT);
        for &came in now.difference(&before) {
            out.push(self.propose(ctx, sight, Change::Add(Value::Entity(came)), "seen"));
        }
        for &went in before.difference(&now) {
            out.push(self.propose(
                ctx,
                sight,
                Change::Remove(Value::Entity(went)),
                "lost_sight",
            ));
        }
    }
}

impl System for Perception {
    fn id(&self) -> SystemId {
        SystemId::new("information.perception")
    }
    fn reads(&self) -> &'static [FactType] {
        PERCEPTION_READS
    }
    fn writes(&self) -> &'static [FactType] {
        PERCEPTION_WRITES
    }
    fn cadence(&self) -> Cadence {
        self.step.cadence()
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        self.evaluate_for(view, ctx, &self.subjects(view, ctx))
    }
    fn per_entity(&self) -> Option<&dyn PerEntity> {
        Some(self)
    }
}

// What one mind perceives does not depend on what another does (Amendment A-53).
impl PerEntity for Perception {
    fn subjects(&self, view: &dyn CommittedView, _ctx: &TickContext) -> Vec<EntityId> {
        // The minds: everything with senses (Living Systems' sight range) — and anything still
        // watching something, so a mind that loses its senses also loses its view.
        let mut minds: BTreeSet<EntityId> =
            view.entities_with(LIVING_SIGHT_RANGE).into_iter().collect();
        minds.extend(view.entities_with(IN_SIGHT));
        // And anyone who has felt their own health — so a mind that dies, losing its senses,
        // still feels its death.
        minds.extend(view.entities_with(FELT_HEALTH));
        minds.into_iter().collect()
    }
    fn evaluate_for(
        &self,
        view: &dyn CommittedView,
        ctx: &TickContext,
        subjects: &[EntityId],
    ) -> Vec<Proposal> {
        let mut out = Vec::new();
        for &mind in subjects {
            self.perceive(view, ctx, mind, &mut out);
        }
        out
    }
}

// Fondness reads who each mind is watching, both minds' temperaments, and what it already feels.
const FONDNESS_READS: &[FactType] = &[
    crate::schema::MIND_MOTIVE,
    crate::schema::MIND_STYLE,
    crate::schema::LIVING_PARENT,
    IN_SIGHT,
    MIND_TEMPERAMENT,
    AFFECTION,
    LIVING_HEALTH,
    crate::schema::FELT_ANGER,
    crate::schema::FELT_GRATITUDE,
];
const FONDNESS_WRITES: &[FactType] = &[AFFECTION];

/// How compatible two temperaments are, in hundredths of a percent: 100% less the mean
/// difference of their three traits (Amendment A-11).
pub fn compatibility(a: [i64; 3], b: [i64; 3]) -> i64 {
    let differ: i64 = (0..3).map(|i| (a[i] - b[i]).abs()).sum();
    (10_000 - differ / 3).clamp(0, 10_000)
}

/// Fondness (Vol. II Ch. 4; Appendix A, Ruling 2; Amendment A-11): every mind with a temperament
/// grows fonder of each other one it watches — at the world's rate times how compatible they are,
/// never past their compatibility — and cooler toward those it has not seen, at the world's rate
/// of fading. One-way: what Finn feels for Gwen is his alone.
///
/// Being thankful to someone warms one to them all the faster; being angry with them sours it, seen
/// or not, faster than time together makes it grow (Amendment A-62).
pub struct Fondness {
    clock: kernel::time::SimClock,
    step: Step,
    per_hour: i64,
    fade_per_day: i64,
    kinship: Option<KinshipRules>,
    affinity: Option<AffinityRules>,
}

kernel::world_rules! {
    /// How what people are like bears on how they get on (Amendment A-124), in hundredths of a percent
    /// of fondness for each point of a dial. Without these, only temperament does.
    pub struct AffinityRules in "rules.affinity" {
        /// How much less they come to be fond of each other for each point they differ, on the whole, in
        /// what matters to them: honour, kindness, compassion, ideals, work, their own way, the rules.
        differ,
        /// How much more one comes to be fond of someone for each point that they are, on the whole,
        /// easier to like than most: kind, cheerful, forgiving, and not hot-tempered.
        likeable,
        /// How much less two come to be fond of each other for each point that both of them, and so the
        /// lesser of the two, would have things their own way more than most: in power, and in firmness.
        rivals,
    }
}

/// What someone is like, as it bears on who gets on with them.
#[derive(Clone, Copy)]
struct Manner {
    /// What matters to them.
    values: [i64; 7],
    /// How much easier to like than most.
    easy: i64,
    /// How much they would have things their own way.
    masterful: i64,
}

impl Manner {
    fn of(view: &dyn CommittedView, who: EntityId) -> Self {
        use crate::schema::{MIND_MOTIVE, MIND_STYLE, ORDINARY};
        let read = |fact| -> Vec<[i64; 3]> {
            let held = view.read_all(FactKey::new(who, fact)).into_iter();
            held.filter_map(|f| f.value.as_vec3()).collect()
        };
        let (motives, styles) = (read(MIND_MOTIVE), read(MIND_STYLE));
        let of = |held: &[[i64; 3]], which: i64| {
            let one = held.iter().find(|[w, _, _]| *w == which);
            one.map_or(ORDINARY, |[_, dial, _]| *dial)
        };
        let (m, s) = (|w| of(&motives, w), |w| of(&styles, w));
        Self {
            values: [m(12), m(14), m(15), m(13), m(8), m(17), s(9)],
            easy: (m(14) + s(12) + s(6) - s(5)) / 4 - ORDINARY / 2,
            masterful: (m(11) + s(8)) / 2 - ORDINARY,
        }
    }
}

impl AffinityRules {
    /// How much more, or less, than their temperaments allow, `a` comes to be fond of `b`.
    fn between(&self, a: &Manner, b: &Manner) -> i64 {
        let pairs = a.values.iter().zip(&b.values);
        let differ: i64 = pairs.map(|(a, b)| (a - b).abs()).sum();
        let both = a.masterful.min(b.masterful).max(0);
        b.easy * self.likeable - differ * self.differ / 7 - both * self.rivals
    }
}

kernel::world_rules! {
    /// What parents and children are to each other (Amendment A-118). Without these, no more than others.
    pub struct KinshipRules in "rules.kinship" {
        /// How fond of each other they are from the first.
        from_birth,
        /// How fond they stay however long they are apart, if nothing comes between them.
        always,
    }
}

impl Fondness {
    /// Grow fond at `per_hour` and fade at `fade_per_day` (hundredths of a percent), stepping as
    /// `step` says; parents and children by `kinship`; and by what they are like as `affinity` says.
    pub const fn new(
        clock: kernel::time::SimClock,
        step: Step,
        per_hour: i64,
        fade_per_day: i64,
        kinship: Option<KinshipRules>,
        affinity: Option<AffinityRules>,
    ) -> Self {
        Self {
            clock,
            step,
            per_hour,
            fade_per_day,
            kinship,
            affinity,
        }
    }
}

impl System for Fondness {
    fn id(&self) -> SystemId {
        SystemId::new("information.fondness")
    }
    fn reads(&self) -> &'static [FactType] {
        FONDNESS_READS
    }
    fn writes(&self) -> &'static [FactType] {
        FONDNESS_WRITES
    }
    fn cadence(&self) -> Cadence {
        self.step.cadence()
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let temperament = |e: EntityId| {
            view.read(FactKey::new(e, MIND_TEMPERAMENT))
                .and_then(|f| f.value.as_vec3())
        };
        let dt = self.step.dt_ms as i128;
        let mut out = Vec::new();
        // Parents and children, both ways (Amendment A-118).
        let mut own: BTreeSet<(EntityId, EntityId)> = BTreeSet::new();
        for child in view.entities_with(crate::schema::LIVING_PARENT) {
            for (parent, _) in view.read_about(child, crate::schema::LIVING_PARENT) {
                own.extend([(child, parent), (parent, child)]);
            }
        }
        let manners: BTreeMap<EntityId, Manner> = match self.affinity {
            Some(_) => {
                let who = view.entities_with(MIND_TEMPERAMENT).into_iter();
                who.map(|e| (e, Manner::of(view, e))).collect()
            }
            None => BTreeMap::new(),
        };
        for mind in view.entities_with(MIND_TEMPERAMENT) {
            let Some(mine) = temperament(mind) else {
                continue;
            };
            // The dead are no company (Amendment A-63).
            let lives = |e: &EntityId| int(view, FactKey::new(*e, LIVING_HEALTH)) != Some(0);
            let mut watching = entities(view, FactKey::new(mind, IN_SIGHT));
            watching.retain(lives);
            if !lives(&mind) {
                watching.clear();
            }
            let mut others: BTreeSet<EntityId> = watching.clone();
            others.extend(view.read_about(mind, AFFECTION).into_iter().map(|(o, _)| o));
            if self.kinship.is_some() && lives(&mind) {
                others.extend(own.iter().filter(|(a, _)| *a == mind).map(|(_, b)| *b));
            }
            for other in others.into_iter().filter(|o| *o != mind) {
                let Some(theirs) = temperament(other) else {
                    continue;
                };
                let key = FactKey::pair(mind, AFFECTION, other);
                let held = int(view, key).unwrap_or(0);
                let mut rng = ctx.rng(mind.raw() ^ other.raw().rotate_left(32));
                let feels = |fact| {
                    view.read(FactKey::pair(mind, fact, other))
                        .and_then(|f| kernel::level::Level::from_value(f.value))
                        .map_or(0, |l| l.at(self.clock, view.tick(), 0, 10_000))
                };
                let angry = feels(crate::schema::FELT_ANGER);
                let kin = self.kinship.filter(|_| own.contains(&(mind, other)));
                let new = view.read(key).is_none();
                let next = if let (Some(k), true, 0) = (kin, new, angry) {
                    k.from_birth
                } else if angry > 0 {
                    let loss = kernel::fixed::div_dither(
                        4 * self.per_hour as i128 * angry as i128 * dt / 10_000,
                        3_600_000,
                        &mut rng,
                    ) as i64;
                    (held - loss).max(0)
                } else if watching.contains(&other) {
                    // Fonder for the time together — never past how well they fit.
                    let thankful = feels(crate::schema::FELT_GRATITUDE);
                    let fit = compatibility(mine, theirs) + thankful / 4;
                    let suits = self.affinity.map_or(0, |r| {
                        let (a, b) = (manners.get(&mind), manners.get(&other));
                        a.zip(b).map_or(0, |(a, b)| r.between(a, b))
                    });
                    let fit = (fit + suits).clamp(0, 10_000);
                    let gain = kernel::fixed::div_dither(
                        self.per_hour as i128 * (fit + thankful) as i128 * dt / 10_000,
                        3_600_000,
                        &mut rng,
                    ) as i64;
                    if held >= fit {
                        held
                    } else {
                        (held + gain).min(fit)
                    }
                } else {
                    let loss = kernel::fixed::div_dither(
                        self.fade_per_day as i128 * dt,
                        86_400_000,
                        &mut rng,
                    ) as i64;
                    (held - loss).max(kin.map_or(0, |k| k.always.min(held)))
                };
                if next == held {
                    continue;
                }
                let (change, why) = match next {
                    0 => (Change::Tombstone, "forgotten"),
                    n if n > held => (Change::Set(Value::Int(n)), "time_together"),
                    n if angry > 0 => (Change::Set(Value::Int(n)), "soured"),
                    n => (Change::Set(Value::Int(n)), "time_apart"),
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
