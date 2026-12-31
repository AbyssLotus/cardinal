//! The needs a mind weighs (Amendment A-51), each in a module of its own.
//!
//! A need offers its candidates to a [`Weighing`]: things to do, each with the points this need gives
//! it and what the way there costs. A need met by *being* somewhere also says where, and how well, so
//! that whatever else takes the mind there counts it too. Adding a need is adding a module here and a
//! line to [`Think::options`]; its plan, if it has one of its own, lives beside it.

mod company;
mod craving;
mod curiosity;
mod exile;
mod favour;
mod forage;
mod gathering;
mod hunger;
mod longing;
mod menace;
mod nursing;
mod post;
mod rearing;
mod regard;
mod returning;
mod routine;
mod safety;
mod solace;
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
    /// How much of that one has anywhere here, whatever one does here (Amendment A-73): company,
    /// not a post one keeps.
    pub(crate) had_here: i64,
    /// How far below the cold line it feels, and how urgent that is.
    pub(crate) cold: i64,
    pub(crate) chill: i64,
    /// How warm the air is here.
    pub(crate) air_here: Option<i64>,
}

impl Weighing<'_> {
    /// What the way to `place` costs a choice (Amendment A-70).
    pub(crate) fn effort_to(&self, place: EntityId) -> Option<i64> {
        self.mind.effort_to(place)
    }
}

impl Think {
    /// What the mind could do, best first, what staying put is worth (Amendment A-51), and how much
    /// of that it has whatever it does here (Amendment A-73).
    ///
    /// Each need offers its candidates, each with its lead need's points and the way there. Every
    /// need's points are weighed by the mind's motives. Then each candidate also scores the
    /// presence needs — warmth, habit, longing — met where it goes; of the candidates for one
    /// target, the best is kept.
    pub(crate) fn options(
        &self,
        mind: &Mind,
        here: EntityId,
        tick: u64,
    ) -> (Vec<Choice>, i64, i64) {
        let r = &self.rules;
        let cold = mind
            .own_int(FELT_BODY_HEAT)
            .map_or(0, |body| (r.cold_below_centi_c - body).max(0));
        let mut weighing = Weighing {
            mind,
            here,
            tick,
            weights: self.weights(mind, tick),
            options: Vec::new(),
            presence: BTreeMap::new(),
            stay: 0,
            had_here: 0,
            cold,
            chill: self.chill(cold),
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
        self.weigh_gathering(w);
        self.weigh_regard(w);
        self.weigh_favours(w);
        self.weigh_menace(w);
        self.weigh_return(w);
        self.weigh_exile(w);
        self.weigh_mourning(w);
        self.weigh_comfort(w);
        self.weigh_nursing(w);
        self.weigh_rearing(w);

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
                        let there = felt.value.as_int()?;
                        let here = w.air_here?;
                        let worth = w.chill as i128 * self.spared(there, here) as i128 / 10_000
                            * self.trust(tick, felt.provenance.tick) as i128
                            / 10_000
                            * cold_cost as i128
                            / 100;
                        (here > there).then_some(worth as i64)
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
            // What one has by being here one has while doing this here (Amendment A-73): it counted
            // for this place from everywhere else, and must not vanish on coming to it.
            if o.place == Some(here) {
                o.effort -= w.had_here;
            }
            o.rescore();
        }

        self.weigh_danger(w);
        // A place there proved to be no way to is left be for a while (Amendment A-61), and so is
        // all that is there (Amendment A-74), unless one stands in it.
        w.options.retain(|o| {
            o.place
                .map_or(true, |p| p == here || !mind.no_way_to.contains(&p))
        });
        w.options
            .retain(|o| o.place != Some(o.target) || !mind.shut.contains(&o.target));

        // Best first; among equals, the lower id; of the choices for one target, the best.
        w.options
            .sort_by(|a, b| b.score.cmp(&a.score).then(a.target.cmp(&b.target)));
        let mut targets: BTreeSet<EntityId> = BTreeSet::new();
        w.options.retain(|o| targets.insert(o.target));
        (weighing.options, weighing.stay, weighing.had_here)
    }

    /// How urgent it is to be warmer, `cold` centidegrees of body heat below where one first feels
    /// it: on the one scale of hunger and tiredness (Amendment A-73). Cold first felt weighs as
    /// hunger first felt does, and where the cold does harm, as much as hunger at its worst.
    fn chill(&self, cold: i64) -> i64 {
        let r = &self.rules;
        self.bitterness(cold)
            .min(urgency(10_000, r.urgency_doubling, r.urgency_points))
    }

    /// [`Self::chill`], with no end to it: past where the cold does harm, colder is worse still.
    fn bitterness(&self, cold: i64) -> i64 {
        let r = &self.rules;
        if cold <= 0 {
            return 0;
        }
        let to_harm = (r.cold_below_centi_c - r.cold_harms_centi_c).max(1) as i128;
        let felt = r.hungry_above as i128;
        let share = felt + cold as i128 * (10_000 - felt) / to_harm;
        urgency(share as i64, r.urgency_doubling, r.urgency_points)
    }

    /// The share of what the cold of air at `colder` does to one that air at `warmer` spares, in
    /// hundredths of a percent (Amendment A-73): each by how urgent the cold would become to one
    /// who stayed in it. A room a few degrees above a freezing yard spares one most of it.
    pub(crate) fn spared(&self, colder: i64, warmer: i64) -> i64 {
        let ends = |air: i64| self.bitterness(self.rules.cold_below_centi_c - air) as i128;
        if warmer <= colder || ends(colder) <= 0 {
            return 0;
        }
        (10_000 - ends(warmer) * 10_000 / ends(colder)) as i64
    }
}
