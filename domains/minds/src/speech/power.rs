//! What a head says to stay one (Amendment A-131): each by the means of someone like them.

use super::*;
use crate::politics::{DRIFT, FAVOUR, FEAR, JUSTICE};

/// A day, in seconds.
const DAY: i64 = 86_400;
/// For how many days a head remembers who has had something against them.
const MINDFUL: i64 = 30 * DAY;

impl Speaker<'_> {
    /// Whether it did `kind` to `to` in so many `days`, by its own tales.
    fn did_to(&self, kind: i64, to: EntityId, days: i64) -> bool {
        self.tales().iter().any(|t| {
            t.kind == Some(kind)
                && t.by == Some(self.me)
                && t.to == Some(to)
                && self.seconds_since(t.tick) < days * DAY
        })
    }

    /// Whether `to` has something against it, for all it knows: by what they have said and done to it, or
    /// it to them as their head.
    pub(super) fn critic(&self, to: EntityId) -> bool {
        self.tales().iter().any(|t| {
            let (by, whom) = (t.by, t.to);
            let to_me = by == Some(to) && whom == Some(self.me);
            let by_me = by == Some(self.me) && whom == Some(to);
            let kind = t.kind.unwrap_or(0);
            let against = [
                TALE_REPROACHED,
                TALE_REFUSED,
                TALE_INSULTED,
                TALE_THREATENED,
                TALE_STRUCK,
                TALE_PLOTTED,
                TALE_ROSE,
            ];
            (to_me && against.contains(&kind)
                || by_me && [TALE_FINED, TALE_BANISHED].contains(&kind))
                && self.seconds_since(t.tick) < MINDFUL
        })
    }
}

impl Speech {
    /// What `s`, who heads a town, says to `to` to stay its head, if anything.
    pub(super) fn hold(&self, s: &Speaker, near: &[EntityId], to: EntityId) -> Option<Saying> {
        let r = self.bearing.power?;
        let means = s.own(MEANS)?.value.as_int()?;
        let (kind, of) = match means {
            // Whoever has something against them had better keep it to themself.
            FEAR if s.critic(to) && !s.did_to(TALE_THREATENED, to, r.cow_days) => {
                (SAY_THREATEN, None)
            }
            // Something for whoever might be won, and out of their own purse.
            FAVOUR => {
                let has = s.own(FELT_PURSE).and_then(|f| f.value.as_int());
                let can = has.unwrap_or(0) >= 2 * r.favour && r.favour > 0;
                // Not while there is something else between them to be seen to.
                let paying = s
                    .about(DUTY, to)
                    .is_some_and(|f| f.value.as_vec3().is_some_and(|[_, _, much]| much > 0));
                if !can || paying || s.did_to(TALE_GAVE, to, r.favour_days) {
                    return None;
                }
                (SAY_FAVOUR, None)
            }
            JUSTICE if s.critic(to) && !s.did_to(TALE_HEARD_OUT, to, r.hear_days) => {
                (SAY_HEAR_OUT, None)
            }
            // It was never them: it was whoever they care for least, who is not there.
            DRIFT if s.critic(to) && s.honesty() < ORDINARY => {
                if s.did_to(TALE_BLAMED, to, r.hear_days) {
                    return None;
                }
                let known = s.view.read_about(s.me, AFFECTION).into_iter();
                let known = known.filter(|(who, _)| !near.contains(who) && !s.a_child(*who));
                let least = known
                    .filter_map(|(who, f)| Some((f.value.as_int()?, who)))
                    .map(|(fond, who)| (fond - s.feels(FELT_ANGER, who), who))
                    .min()?;
                (SAY_BLAME, Some(least.1))
            }
            _ => return None,
        };
        Some(Saying {
            worth: r.hold_points,
            to,
            kind,
            of,
            laid_on: None,
        })
    }
}
