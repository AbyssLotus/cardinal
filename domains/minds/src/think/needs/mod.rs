//! The needs a mind weighs (Amendment A-51), each in a module of its own.
//!
//! A need offers its candidates to a [`Weighing`]: things to do, each with the points this need gives
//! it and what the way there costs. A need met by *being* somewhere also says where, and how well, so
//! that whatever else takes the mind there counts it too. Adding a need is adding a module here and a
//! line to [`Think::options`]; its plan, if it has one of its own, lives beside it.

mod company;
mod craving;
mod curiosity;
mod favour;
mod forage;
mod hunger;
mod longing;
mod post;
mod regard;
mod routine;
mod safety;
mod upkeep;
mod wants;
mod warmth;
mod work;

use crate::think::*;

/// One mind weighing what to do: what it could do so far, and what it knows that several needs ask.
pub(crate) struct Weighing<'a> {
    pub(crate) mind: &'a Mind<'a>,
    /// Where it stands.
    pub(crate) here: EntityId,
    pub(crate) tick: u64,
    /// How much each need weighs for this mind.
    pub(crate) weights: Weights,
    /// What it could do.
    pub(crate) options: Vec<Choice>,
    /// Presence needs, by the place where they are met: `(reason, points)`, weighed.
    pub(crate) presence: BTreeMap<EntityId, Vec<(i64, i64)>>,
    /// What staying put is worth.
    pub(crate) stay: i64,
    /// How far below the cold line it feels, and how urgent that is.
    pub(crate) cold: i64,
    pub(crate) chill: i64,
    /// How warm the air is here.
    pub(crate) air_here: Option<i64>,
}

impl Weighing<'_> {
    /// The openings on the way to `place`: none to where the mind is, or to its own hand.
    pub(crate) fn hops_to(&self, place: EntityId) -> Option<i64> {
        if place == self.here || place == self.mind.me {
            Some(0)
        } else {
            self.mind.route(self.here, place).map(|r| r.len() as i64)
        }
    }
}

impl Think {
    /// What the mind could do, best first, and what staying put is worth (Amendment A-51).
    ///
    /// Each need offers its candidates, each with its lead need's points and the way there. Every
    /// need's points are weighed by the mind's motives. Then each candidate also scores the
    /// presence needs — warmth, habit, longing — met where it goes; of the candidates for one
    /// target, the best is kept.
    pub(crate) fn options(&self, mind: &Mind, here: EntityId, tick: u64) -> (Vec<Choice>, i64) {
        let r = &self.rules;
        let cold = mind
            .own_int(FELT_BODY_HEAT)
            .map_or(0, |body| (r.cold_below_centi_c - body).max(0));
        let mut weighing = Weighing {
            mind,
            here,
            tick,
            weights: Weights::of(mind),
            options: Vec::new(),
            presence: BTreeMap::new(),
            stay: 0,
            cold,
            chill: urgency(cold, r.warmth_doubling_centi_c, r.warmth_urgency),
            air_here: mind.belief_int(BELIEF_WARMTH_OF, here),
        };
        let w = &mut weighing;
        self.weigh_warmth(w);
        self.weigh_routine(w);
        self.weigh_longing(w);
        self.weigh_craving(w);
        self.weigh_hunger(w);
        self.weigh_forage(w);
        self.weigh_work(w);
        self.weigh_post(w);
        self.weigh_curiosity(w);
        self.weigh_wants(w);
        self.weigh_upkeep(w);
        self.weigh_safety(w);
        self.weigh_company(w);
        self.weigh_regard(w);
        self.weigh_favours(w);

        // Presence needs met where each goes (Amendment A-51): warmth, habit, longing, added to
        // whatever else takes the mind there. A choice to go somewhere is led by whichever of
        // them weighs most there. And going somewhere colder while cold counts against it: a
        // share of the warmth the way back would be worth, as far ahead as the mind looks. What
        // pulls a mind out of the cold also holds it out until it has warmed enough.
        let foresight = mind.dial(STYLE, STYLE_FORESIGHT);
        let cold_cost = r.cold_cost_percent * foresight / ORDINARY;
        for o in &mut w.options {
            if let Some(at) = o.place.filter(|p| *p != here) {
                for &(reason, points) in w.presence.get(&at).into_iter().flatten() {
                    if !o.parts.iter().any(|(r, _)| *r == reason) {
                        o.parts.push((reason, points));
                    }
                }
                let colder = (w.cold > 0)
                    .then(|| mind.view.read(FactKey::pair(mind.me, BELIEF_WARMTH_OF, at)))
                    .flatten()
                    .and_then(|felt| {
                        let loss = w.air_here? - felt.value.as_int()?;
                        let worth = w.chill as i128 * loss as i128 / 100
                            * self.trust(tick, felt.provenance.tick) as i128
                            / 10_000
                            * cold_cost as i128
                            / 100;
                        (loss > 0).then_some(worth as i64)
                    });
                if let Some(worth) = colder {
                    if !o.parts.iter().any(|(r, _)| *r == REASON_WARMTH) {
                        o.parts
                            .push((REASON_WARMTH, -w.weights.weigh(REASON_WARMTH, worth)));
                    }
                }
            }
            if matches!(
                o.reason,
                REASON_WARMTH | REASON_ROUTINE | REASON_NEED | REASON_COMPANY
            ) {
                o.lead_by_points();
            }
            o.rescore();
        }

        self.weigh_danger(w);
        // A place there proved to be no way to is left be for a while (Amendment A-61).
        w.options
            .retain(|o| o.place != Some(o.target) || !mind.shut.contains(&o.target));

        // Best first; among equals, the lower id; of the choices for one target, the best.
        w.options
            .sort_by(|a, b| b.score.cmp(&a.score).then(a.target.cmp(&b.target)));
        let mut targets: BTreeSet<EntityId> = BTreeSet::new();
        w.options.retain(|o| targets.insert(o.target));
        (weighing.options, weighing.stay)
    }
}
