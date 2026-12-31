//! Schemes: what is said to get something by it. Money demanded with threats (Amendment A-96), wrongs
//! that nobody did (Amendment A-97), and plots against the head of one's town (Amendment A-98).

use super::*;
use crate::schema::{MOTIVE_ACQUISITIVENESS, STYLE_BOLDNESS, TALE_EXTORTED};

/// A day, in seconds.
const DAY: i64 = 86_400;

impl Speaker<'_> {
    pub(super) fn whom(&self, f: Option<Fact>) -> Option<EntityId> {
        match f?.value {
            Value::Entity(e) => Some(e),
            _ => None,
        }
    }

    /// Whether it did `kind` to anyone in so many `seconds`, by its own tales.
    fn did_within(&self, kind: i64, seconds: i64) -> bool {
        self.tales().iter().any(|t| {
            t.kind == Some(kind) && t.by == Some(self.me) && self.seconds_since(t.tick) < seconds
        })
    }

    /// How far it is against `head`, all in all: angry with them, or wanting their place; less how
    /// fond of them it is, how thankful, how afraid, and how much honour matters to it.
    fn against(&self, head: EntityId) -> i64 {
        let angry = self.feels(FELT_ANGER, head) * self.dial(MOTIVE, MOTIVE_VENGEANCE) / ORDINARY;
        let ambition =
            (self.dial(MOTIVE, MOTIVE_STATUS) + self.dial(MOTIVE, MOTIVE_POWER)) / 2 - ORDINARY;
        let honour = self.dial(MOTIVE, MOTIVE_HONOR) - ORDINARY;
        angry + ambition.max(0) * 100
            - self.fond(head)
            - self.feels(FELT_GRATITUDE, head)
            - self.feels(FELT_FEAR, head)
            - honour * 40
            + self.grudge_and_custom(head)
    }

    /// What grudge it bears `head`, less what being used to them counts for (Amendment A-128).
    fn grudge_and_custom(&self, head: EntityId) -> i64 {
        let stands = self.about(STANDING, head).and_then(|f| f.value.as_vec3());
        stands.map_or(0, |[_, grudge, custom]| grudge - custom)
    }

    /// How far it is for `head`, all in all (Amendment A-128).
    pub(super) fn stands_to(&self, head: EntityId) -> i64 {
        let stands = self.about(STANDING, head).and_then(|f| f.value.as_vec3());
        stands.map_or(0, |[heart, _, _]| heart)
    }

    /// How far it is for `who`: as a friend, or as the head of its town.
    pub(super) fn is_for(&self, who: EntityId) -> i64 {
        self.fond(who).max(self.stands_to(who))
    }

    /// Who heads its town, if someone else does.
    fn head(&self) -> Option<EntityId> {
        self.whom(self.own(TOWN_HEAD))
    }

    /// With whom it is in a plot against `head`, if with anyone.
    pub(super) fn sworn(&self, head: EntityId) -> Option<EntityId> {
        self.whom(self.about(SWORN, head))
    }
}

impl Speech {
    /// Money, or else (Amendment A-96): by whoever wants it and does not mind how, of someone they are
    /// not fond of, nor afraid of, with nobody by.
    pub(super) fn demand(&self, s: &Speaker, near: &[EntityId], to: EntityId) -> Option<Saying> {
        let r = self.schemes?;
        let ruthless = s.dial(MOTIVE, MOTIVE_ACQUISITIVENESS) + s.dial(MOTIVE, MOTIVE_POWER)
            - s.dial(MOTIVE, MOTIVE_COMPASSION)
            - s.dial(MOTIVE, MOTIVE_HONOR);
        if ruthless < r.demand_above
            || near.len() != 1
            || s.fond(to) > FULL / 2
            || s.feels(FELT_FEAR, to) > 0
            // Nor of anyone they take to be the sort to stand up to them (Amendment A-125).
            || s.thinks(to, OF_STYLE + STYLE_FIRMNESS) >= 3 * ORDINARY / 2
            || s.did_within(TALE_EXTORTED, r.demand_days * DAY)
        {
            return None;
        }
        Some(Saying {
            worth: self.rules.ask_points + ruthless + ORDINARY
                - s.thinks(to, OF_STYLE + STYLE_FIRMNESS),
            to,
            kind: SAY_DEMAND,
            // With something to hold over them, so much the better (Amendment A-108).
            of: self.hold_over(s, to),
            laid_on: None,
        })
    }

    /// Whether `s` gives in to a demand of `to`'s: how afraid of them it is, and how timid; and how
    /// much it is to it that what they hold `over` it should not come out.
    pub(super) fn yields(&self, s: &Speaker, to: EntityId, over: EntityId) -> i64 {
        let Some(r) = self.schemes else {
            return 0;
        };
        let timid = (2 * ORDINARY - s.dial(STYLE, STYLE_BOLDNESS)) * 20;
        let dread = timid + s.feels(FELT_FEAR, to) + self.exposed(s, over) + self.soft(s);
        let dread = dread.clamp(0, FULL);
        match dread >= r.yield_above {
            true => dread,
            false => 0,
        }
    }

    /// A blow that was never struck (Amendment A-97): told by one with little honour, of whom they
    /// have it in for, behind their back, and behind the back of whoever is said to have been struck.
    pub(super) fn slander(&self, s: &Speaker, near: &[EntityId], to: EntityId) -> Option<Saying> {
        let r = self.schemes?;
        let shameless = (ORDINARY - s.honesty()).max(0);
        if shameless == 0 {
            return None;
        }
        let other = s.grudge().filter(|g| !near.contains(g))?;
        let roused = s.feels(FELT_ANGER, other) * s.dial(MOTIVE, MOTIVE_VENGEANCE) / ORDINARY;
        // The less honour matters to one, the less it takes.
        if roused * 2 * shameless / ORDINARY < r.slander_above
            || s.about(MADE_UP, other).is_some()
            || s.caught_lying_about(other)
        {
            return None;
        }
        // Of whom one knows, whoever one is fondest of is the first to come to mind.
        let known = s.view.read_about(s.me, AFFECTION).into_iter();
        let struck = known
            .filter(|(who, _)| *who != other && !near.contains(who))
            .filter_map(|(who, f)| Some((f.value.as_int()?, std::cmp::Reverse(who))))
            .max()?;
        Some(Saying {
            worth: self.rules.tale_points + roused / 10,
            to,
            kind: SAY_SLANDER,
            of: Some(struck.1 .0),
            laid_on: Some(other),
        })
    }

    /// A word against the head of their town (Amendment A-98), to a friend, with nobody by.
    pub(super) fn sound_out(&self, s: &Speaker, near: &[EntityId], to: EntityId) -> Option<Saying> {
        let r = self.schemes?;
        let head = s.head().filter(|h| *h != to)?;
        if near.len() != 1 || s.fond(to) < r.confide_above || s.about(SOUNDED_OUT, to).is_some() {
            return None;
        }
        // One in someone else's plot leaves it to them.
        let least = match s.sworn(head) {
            Some(leader) if leader != s.me => return None,
            Some(_) => 1,
            None => r.plot_above,
        };
        let against =
            s.against(head) - self.stands_by(s, head) + self.eager(s, crate::ambition::TO_LEAD);
        (against >= least).then_some(Saying {
            worth: self.rules.ask_points + against / 20,
            to,
            kind: SAY_PLOT,
            of: Some(head),
            laid_on: None,
        })
    }

    /// How much `s`'s respect for `head` keeps it from being against them (Amendment A-105); what it
    /// despises in them tells the other way.
    fn stands_by(&self, s: &Speaker, head: EntityId) -> i64 {
        let r = self.bearing.esteem.map_or(0, |r| r.plot_percent);
        s.respect(head) * r / 100
    }

    /// Whether `s` joins `to` against `head`: how far it is against them already, and how much it
    /// thinks of whoever asks, or fears them.
    pub(super) fn joins(&self, s: &Speaker, to: EntityId, head: EntityId) -> i64 {
        let Some(r) = self.schemes.filter(|_| s.head() == Some(head)) else {
            return 0;
        };
        if let Some(leader) = s.sworn(head) {
            return if leader == to { FULL } else { 0 };
        }
        let against = s.against(head) - self.stands_by(s, head);
        let much = against + s.fond(to) / 2 + s.feels(FELT_FEAR, to) + self.soft(s) / 2;
        match much >= r.join_above {
            true => much.min(FULL),
            false => 0,
        }
    }

    /// Schemes that are over: a plot against whoever is head no longer, or that came to nothing; and
    /// what one said so long ago that one might say it again.
    pub(super) fn let_go(&self, s: &Speaker) -> Vec<FactKey> {
        let Some(r) = self.schemes else {
            return Vec::new();
        };
        let mut gone = Vec::new();
        for (fact, days) in [
            (SWORN, r.plot_days),
            (SOUNDED_OUT, r.plot_days),
            (MADE_UP, r.slander_days),
        ] {
            for (about, f) in s.view.read_about(s.me, fact) {
                let over = fact == SWORN && s.head() != Some(about);
                if over || s.seconds_since(f.provenance.tick) > days * DAY {
                    gone.push(FactKey::pair(s.me, fact, about));
                }
            }
        }
        gone
    }
}
