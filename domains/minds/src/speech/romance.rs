//! Love, as people speak of it (Amendments A-109 to A-111): telling someone, asking them to marry one,
//! being sweet to them, and telling them it is over.

use super::*;

const DAY: i64 = 86_400;

impl Speaker<'_> {
    /// Whom it is bound to, of those it does not know to be dead, and how.
    fn loves(&self) -> Vec<(EntityId, i64)> {
        let bonds = self.view.read_about(self.me, BONDED).into_iter();
        bonds
            .filter_map(|(who, f)| Some((who, f.value.as_int()?)))
            .filter(|(_, kind)| [LOVERS, SPOUSES].contains(kind))
            .filter(|(who, _)| !self.has_tale(|k, _, to| k == TALE_KILLED && to == *who))
            .filter(|(who, _)| !self.has_tale(|k, _, to| k == TALE_DIED && to == *who))
            .collect()
    }

    /// How it is bound to `who`, if it is.
    fn bound_to(&self, who: EntityId) -> Option<i64> {
        self.about(BONDED, who)?.value.as_int()
    }

    /// Whether it has a tale of such a kind, by one, to another.
    fn has_tale(&self, is: impl Fn(i64, Option<EntityId>, EntityId) -> bool) -> bool {
        let tales = self.view.read_about(self.me, TALE).into_iter();
        tales.into_iter().any(|(t, _)| {
            let (kind, to) = (self.kind_of(t), self.of_tale(t, TALE_TO));
            kind.zip(to)
                .is_some_and(|(kind, to)| is(kind, self.of_tale(t, TALE_BY), to))
        })
    }

    /// Whether, by its own tales, `by` has done `kind` to `to` within `seconds`.
    fn has_done(&self, by: EntityId, kind: i64, to: EntityId, seconds: i64) -> bool {
        let tales = self.view.read_about(self.me, TALE).into_iter();
        tales.into_iter().any(|(t, f)| {
            self.kind_of(t) == Some(kind)
                && self.of_tale(t, TALE_BY) == Some(by)
                && self.of_tale(t, TALE_TO) == Some(to)
                && self.seconds_since(f.provenance.tick) < seconds
        })
    }

    /// Whether, as far as it knows, `who` is married to someone else.
    fn spoken_for(&self, who: EntityId) -> bool {
        let wed = |a, b| {
            self.has_tale(|k, by, to| k == TALE_MARRIED && by == Some(a) && to == b)
                && !self.has_tale(|k, by, to| {
                    k == TALE_LEFT && [(Some(a), b), (Some(b), a)].contains(&(by, to))
                })
        };
        let tales = self.view.read_about(self.me, TALE).into_iter();
        tales.into_iter().any(|(t, _)| {
            let (by, to) = (self.of_tale(t, TALE_BY), self.of_tale(t, TALE_TO));
            let (Some(by), Some(to)) = (by, to) else {
                return false;
            };
            self.kind_of(t) == Some(TALE_MARRIED)
                && (by == who || to == who)
                && by != self.me
                && to != self.me
                && wed(by, to)
        })
    }
}

impl Speech {
    /// Whether `s` would have `to` for its own, being so fond of them at least: if it is bound to nobody
    /// else; or honour is little to it, and it is that much fonder of them than of whoever it is
    /// bound to.
    fn would_have(&self, s: &Speaker, to: EntityId, least: i64) -> bool {
        let Some(r) = self.bearing.courting else {
            return false;
        };
        let fond = s.fond(to);
        // Never a child, nor whom one knew as one (Amendment A-117).
        if fond < least || s.own(FELT_YOUTH).is_some() || s.about(SEEMS_YOUNG, to).is_some() {
            return false;
        }
        let held = s.loves().into_iter().filter(|(who, _)| *who != to);
        let held = held.map(|(who, _)| s.fond(who)).max();
        let loose = s.dial(MOTIVE, MOTIVE_HONOR) < ORDINARY;
        let free = held.map_or(true, |h| loose && fond >= h + r.stray_margin);
        s.feels(FELT_ANGER, to) < fond / 2 && free
    }

    /// Whether what `s` would say to `to` it would say before whoever else is there.
    fn alone_enough(s: &Speaker, near: &[EntityId]) -> bool {
        near.len() == 1
            || (s.loves().is_empty() && s.dial(STYLE, STYLE_BOLDNESS) >= 3 * ORDINARY / 2)
    }

    /// `s` tells `to` that it loves them: whom it is fondest of, if that is enough; the timid need to be
    /// fonder. Not twice in a while, once turned down; nor someone it knows is married, unless
    /// honour is little to it.
    pub(super) fn confess(&self, s: &Speaker, near: &[EntityId], to: EntityId) -> Option<Saying> {
        let r = self.bearing.courting?;
        let timid = (ORDINARY - s.dial(STYLE, STYLE_BOLDNESS)) * r.timid;
        let eager = self.eager(s, crate::ambition::A_FAMILY);
        let fond = s.fond(to);
        // Kin, or bound to them already.
        if s.bound_to(to).is_some()
            || !Self::alone_enough(s, near)
            || !self.would_have(s, to, r.confess_above + timid - eager)
            || s.has_done(to, TALE_SPURNED, s.me, r.again_days * DAY)
            || s.has_done(s.me, TALE_COURTED, to, DAY)
            || (s.dial(MOTIVE, MOTIVE_HONOR) >= ORDINARY && s.spoken_for(to))
        {
            return None;
        }
        Some(Saying {
            worth: self.rules.ask_points + fond / 20,
            to,
            kind: SAY_CONFESS,
            of: None,
            laid_on: None,
        })
    }

    /// `s` asks `to`, whom it has been with for long enough, to marry it.
    pub(super) fn propose(&self, s: &Speaker, to: EntityId) -> Option<Saying> {
        let r = self.bearing.courting?;
        let bond = s
            .about(BONDED, to)
            .filter(|f| f.value == Value::Int(LOVERS))?;
        let long = s.seconds_since(bond.provenance.tick) >= r.together_days * DAY;
        let others = s.loves().len() > 1;
        let eager = self.eager(s, crate::ambition::A_FAMILY);
        if !long
            || others
            || !self.would_have(s, to, r.propose_above - eager)
            || s.has_done(to, TALE_SPURNED, s.me, r.again_days * DAY)
        {
            return None;
        }
        Some(Saying {
            worth: self.rules.ask_points + s.fond(to) / 20,
            to,
            kind: SAY_PROPOSE,
            of: None,
            laid_on: None,
        })
    }

    /// What `s` says to being told that `to` loves it, or asked to marry them: nought for no.
    pub(super) fn accepts(&self, s: &Speaker, to: EntityId, kind: i64) -> i64 {
        let Some(r) = self.bearing.courting else {
            return 0;
        };
        let least = match kind {
            SAY_PROPOSE => r.marry_above,
            _ => r.accept_above,
        };
        let kin = s
            .bound_to(to)
            .is_some_and(|b| ![LOVERS, SPOUSES].contains(&b));
        match !kin && self.would_have(s, to, least) {
            true => s.fond(to),
            false => 0,
        }
    }

    /// A sweet word to whom `s` loves, now and then; and not before someone else it is bound to.
    pub(super) fn endear(&self, s: &Speaker, near: &[EntityId], to: EntityId) -> Option<Saying> {
        let r = self.bearing.courting?;
        let loves = s.loves();
        if !loves.iter().any(|(who, _)| *who == to)
            || loves
                .iter()
                .any(|(who, _)| *who != to && near.contains(who))
            || s.feels(FELT_ANGER, to) > s.fond(to) / 4
            || s.has_done(s.me, TALE_COURTED, to, r.endear_days * DAY)
        {
            return None;
        }
        Some(Saying {
            worth: r.endear_points * s.fond(to) / FULL,
            to,
            kind: SAY_ENDEAR,
            of: None,
            laid_on: None,
        })
    }

    /// `s` tells `to` that it is over: when it is angrier with them than it is fond of them, or cares
    /// for them little by now; or, honour mattering to it, when there is someone it is so much fonder
    /// of. It takes more to leave whom one has married.
    pub(super) fn part(&self, s: &Speaker, to: EntityId) -> Option<Saying> {
        let r = self.bearing.courting?;
        let wed = match s.loves().into_iter().find(|(who, _)| *who == to)? {
            (_, SPOUSES) => 2,
            _ => 1,
        };
        let (fond, angry) = (s.fond(to), s.feels(FELT_ANGER, to));
        let someone = s.view.read_about(s.me, AFFECTION).into_iter();
        let someone = someone
            .filter(|(who, _)| s.bound_to(*who).is_none() && s.about(SEEMS_YOUNG, *who).is_none())
            .filter_map(|(who, f)| Some((f.value.as_int()?, who)))
            .max();
        let honest = s.dial(MOTIVE, MOTIVE_HONOR) >= ORDINARY;
        let another = honest
            && someone.is_some_and(|(more, who)| {
                more >= r.confess_above
                    && more >= fond + wed * r.stray_margin
                    && !s.has_done(who, TALE_SPURNED, s.me, r.again_days * DAY)
            });
        if angry <= fond * wed && fond >= r.leave_below / wed && !another {
            return None;
        }
        Some(Saying {
            worth: self.rules.ask_points + angry / 20,
            to,
            kind: SAY_PART,
            of: None,
            laid_on: None,
        })
    }

    /// How much of a tale it is that someone is courting someone, in percent: a scandal, if one knows
    /// them to have been with another; and little, if one is oneself the other.
    pub(super) fn scandal(&self, s: &Speaker, tale: EntityId) -> i64 {
        if s.kind_of(tale) != Some(TALE_COURTED) {
            return 100;
        }
        let (by, to) = (s.of_tale(tale, TALE_BY), s.of_tale(tale, TALE_TO));
        let another = s.has_tale(|kind, a, b| {
            kind == TALE_MARRIED && ((a == by && Some(b) != to) || (Some(b) == by && a != to))
        });
        if another {
            300
        } else {
            100
        }
    }

    /// Whether `tale` is of what `s` had better not have known: that it courts one, bound to another.
    pub(super) fn hides_love(&self, s: &Speaker, tale: EntityId) -> bool {
        s.kind_of(tale) == Some(TALE_COURTED)
            && [TALE_BY, TALE_TO]
                .iter()
                .any(|f| s.of_tale(tale, *f) == Some(s.me))
            && s.loves().len() > 1
    }
}
