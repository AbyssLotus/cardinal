//! What a mind could do, what each need makes of it, and how urgent a need is.

use super::*;

/// One option a mind weighs (Amendment A-51): what it is for, every need it meets, and the way
/// there.
#[derive(Clone, Debug)]
pub(crate) struct Choice {
    pub(crate) target: EntityId,
    /// The lead need: the one whose plan the choice follows.
    pub(crate) reason: i64,
    /// Every need's points, less the way there.
    pub(crate) score: i64,
    /// For a craving: the substance the goal is for.
    pub(crate) about: Option<EntityId>,
    /// Every need it meets, `(reason, points)`, weighed; the lead's first.
    pub(crate) parts: Vec<(i64, i64)>,
    /// What the way there costs.
    pub(crate) effort: i64,
    /// Where it happens, for the presence needs met there.
    pub(crate) place: Option<EntityId>,
}

impl Choice {
    pub(crate) fn new(
        target: EntityId,
        reason: i64,
        points: i64,
        effort: i64,
        place: Option<EntityId>,
    ) -> Self {
        Self {
            target,
            reason,
            score: points - effort,
            about: None,
            parts: vec![(reason, points)],
            effort,
            place,
        }
    }

    pub(crate) fn about(mut self, substance: EntityId) -> Self {
        self.about = Some(substance);
        self
    }

    pub(crate) fn rescore(&mut self) {
        self.score = self.parts.iter().map(|(_, p)| p).sum::<i64>() - self.effort;
    }

    /// Led by the need that weighs most in it, the lower reason among equals.
    pub(crate) fn lead_by_points(&mut self) {
        if let Some(&(reason, _)) = self.parts.iter().max_by_key(|(r, p)| (*p, -*r)) {
            self.reason = reason;
        }
    }
}

/// How much each need weighs for one mind, in percent, by reason (Amendment A-51): the mean of the
/// motives that weigh it, 2% a point, so an ordinary dial weighs 100%. A need no motive weighs —
/// a craving — weighs 100%.
pub(crate) struct Weights([i64; 32]);

impl Weights {
    pub(crate) fn of(mind: &Mind) -> Self {
        let dial = |m: i64| mind.dial(MOTIVE, m);
        let mut w = [100; 32];
        for (reason, motives) in [
            (REASON_WARMTH, &[MOTIVE_COMFORT][..]),
            (REASON_ROUTINE, &[MOTIVE_ORDER]),
            (REASON_NEED, &[MOTIVE_ROMANCE]),
            (REASON_HUNGER, &[MOTIVE_APPETITE]),
            (REASON_WORK, &[MOTIVE_INDUSTRY]),
            (
                REASON_POST,
                &[MOTIVE_INDUSTRY, MOTIVE_ACQUISITIVENESS, MOTIVE_STATUS],
            ),
            (REASON_CURIOSITY, &[MOTIVE_CURIOSITY]),
            (REASON_WANT, &[MOTIVE_ACQUISITIVENESS]),
            (REASON_REPAIR, &[MOTIVE_ORDER]),
            (REASON_SAFETY, &[MOTIVE_CAUTION]),
            (REASON_COMPANY, &[MOTIVE_SOCIABILITY]),
            (crate::schema::REASON_GATHER, &[MOTIVE_SOCIABILITY]),
            (REASON_REVENGE, &[MOTIVE_VENGEANCE]),
        ] {
            let mean = motives.iter().map(|m| dial(*m)).sum::<i64>() / motives.len() as i64;
            w[reason as usize] = mean * 100 / ORDINARY;
        }
        Self(w)
    }

    /// The same, where whatever can wait weighs only `percent` as much (Amendments A-101, A-102).
    pub(crate) fn listless(mut self, percent: i64) -> Self {
        for reason in [
            REASON_WORK,
            REASON_POST,
            REASON_CURIOSITY,
            REASON_WANT,
            REASON_REPAIR,
        ] {
            let slot = &mut self.0[reason as usize];
            *slot = *slot * percent.clamp(0, 200) / 100;
        }
        self
    }

    /// The same, where one thing weighs `percent` as much.
    pub(crate) fn driven(mut self, reason: i64, percent: i64) -> Self {
        let slot = &mut self.0[reason as usize];
        *slot = *slot * percent / 100;
        self
    }

    pub(crate) fn weigh(&self, reason: i64, points: i64) -> i64 {
        points * self.0.get(reason as usize).copied().unwrap_or(100) / 100
    }
}

impl Think {
    /// How much each need weighs for `mind` now: low, or grieving, it has little heart for whatever
    /// can wait (Amendments A-101, A-102).
    pub(crate) fn weights(&self, mind: &Mind, tick: u64) -> Weights {
        let full = 10_000;
        let mood = mind.own_int(crate::schema::FELT_MOOD).unwrap_or(0);
        let spirits = self.rules.spirits.map_or(0, |r| r.listless_percent);
        let grief = mind.view.read_about(mind.me, crate::schema::FELT_GRIEF);
        let grief = grief
            .iter()
            .filter_map(|(_, f)| kernel::level::Level::from_value(f.value))
            .map(|l| l.at(self.clock, tick, 0, full));
        let still = self.rules.mourning.map_or(0, |r| r.still_percent);
        let heart = 100 + spirits * mood / full;
        let weights = Weights::of(mind).listless(heart - still * grief.max().unwrap_or(0) / full);
        // What brings one nearer to what one wants of one's life is worth the more (Amendment A-113).
        let want = mind.own(crate::schema::AMBITION);
        let towards = match want
            .and_then(|f| f.value.as_vec3())
            .map(|[kind, _, _]| kind)
        {
            Some(crate::ambition::RICHES) => REASON_WORK,
            Some(crate::ambition::A_TRADE) => REASON_POST,
            _ => return weights,
        };
        let yearning = mind.own_level(crate::schema::YEARNING, self.clock, tick);
        let drive = self.rules.ambitions.map_or(0, |r| r.drive_percent);
        weights.driven(towards, 100 + drive * yearning.unwrap_or(0) / full)
    }
}

/// What a mind's work or wants ask of it next (Amendments A-18, A-19).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Work {
    /// Put this down in the store.
    Deliver(EntityId),
    /// Get this: take it, or pick from it if it bears.
    Get(EntityId),
    /// Make this recipe at its workplace.
    Make(EntityId),
    /// Claim this, which no one owns (Amendment A-19).
    Claim(EntityId),
    /// Dig the ground of this place, where it is what is wanted (Amendment A-45).
    Dig(EntityId),
    /// Take this material from this store (Amendment A-50).
    Take(EntityId, EntityId),
    /// Wait at the workplace for this, which the making needs, to be brought (Amendment A-52).
    Await(EntityId),
}

/// What a mind has to work something with (Amendment A-45).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Hand {
    /// Its hand, or a tool it carries, will do.
    Ready,
    /// It must fetch this tool first.
    Fetch(EntityId),
    /// It must take a tool of this material from this store first (Amendment A-50).
    Take(EntityId, EntityId),
    /// It knows of no tool hard enough.
    Lacking,
}

/// `2^(x / every) − 1`, in thousandths (Amendment A-52): nothing at 0, a thousand at `every`,
/// three thousand at twice it — exact at whole doublings and straight between them, so it is
/// the same on every machine. Past forty doublings it holds.
pub(crate) fn doubling(x: i64, every: i64) -> i64 {
    if x <= 0 {
        return 0;
    }
    let every = every.max(1);
    let whole = (x / every).min(40);
    let part = if whole == 40 { 0 } else { x % every };
    let low = 1i64 << whole;
    // Between 2^n and 2^(n+1), in a straight line.
    (low * 1000 + low * 1000 * part / every) - 1000
}

/// How urgent a need is `distance` past where it is first felt, doubling every `every`, at
/// `points` one doubling past (Amendment A-52).
pub(crate) fn urgency(distance: i64, every: i64, points: i64) -> i64 {
    (doubling(distance, every) as i128 * points as i128 / 1000).min(i64::MAX as i128) as i64
}

/// Whether `t` (seconds into the day) lies in the window `[from, to)`, which wraps past midnight
/// when `from > to`.
pub(crate) fn in_window(t: i64, from: i64, to: i64) -> bool {
    if from <= to {
        from <= t && t < to
    } else {
        t >= from || t < to
    }
}

/// Whether a reason presses: anything but a want or curiosity, which fill the hours when nothing
/// presses (Amendment A-19). In the sleeping hours only what presses gets a sleeper up
/// (Amendment A-40).
pub(crate) const fn presses(reason: i64) -> bool {
    !matches!(
        reason,
        REASON_WANT
            | REASON_CURIOSITY
            | REASON_REPAIR
            | REASON_COMPANY
            | REASON_AMENDS
            | REASON_GRIEVANCE
            | REASON_ERRAND
            | REASON_FOLLOW
            | REASON_KINDNESS
            | REASON_POST
            | REASON_LEAVING
            | REASON_MENACE
            | REASON_MOURN
            | REASON_COMFORT
            | crate::schema::REASON_NURSE
            | crate::schema::REASON_GATHER
            | crate::schema::REASON_RETURN
    )
}
