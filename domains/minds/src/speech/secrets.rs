//! Secrets (Amendment A-108): what one keeps to oneself for a friend's sake, what one owns up to in
//! confidence, and what one can be made to pay for.

use super::*;

/// A day, in seconds.
const DAY: i64 = 86_400;

impl Speech {
    /// Whether `s` keeps `tale`, of what `by` did to `whom`, to itself: told it in confidence, by
    /// someone it is not the angrier with, unless honour means little to it; or out of fondness for
    /// whoever did it; or for as long as it has been paid to, or may yet be.
    pub(super) fn keeps_quiet(
        &self,
        s: &Speaker,
        tale: EntityId,
        by: Option<EntityId>,
        whom: EntityId,
    ) -> bool {
        let Some(r) = self.bearing.secrets else {
            return false;
        };
        if let Some(Value::Entity(friend)) = s.known(tale).and_then(|k| k.confided).map(|f| f.value)
        {
            let sore = s.feels(FELT_ANGER, friend) > s.fond(friend);
            // It takes honour to mean to, and discretion to manage it (Amendment A-123).
            let keeps = s.dial(MOTIVE, MOTIVE_HONOR) + s.dial(STYLE, STYLE_DISCRETION) - ORDINARY;
            if !sore && keeps >= ORDINARY / 2 {
                return true;
            }
        }
        let Some(by) = by.filter(|b| *b != s.me) else {
            return false;
        };
        let wrong = s.kind_of(tale).is_some_and(|k| WRONGS.contains(&k));
        let least = r.keep_above * (2 * ORDINARY - s.dial(STYLE, STYLE_DISCRETION)) / ORDINARY;
        // Nor does a stickler shield a friend.
        let shields = s.dial(STYLE, STYLE_LAWFULNESS) < 3 * ORDINARY / 2;
        let friend = s.fond(by) >= least && s.fond(by) > s.is_for(whom);
        if wrong && shields && whom != s.me && friend {
            return true;
        }
        let hushed = s.known(tale).and_then(|k| k.hushed);
        hushed.is_some_and(|f| !s.refused_since(by, f.provenance.tick))
    }

    /// How much more `tale` is worth telling, in percent, to one who would not be paid to keep it.
    pub(super) fn spite(&self, s: &Speaker, tale: EntityId) -> i64 {
        let spite = self.bearing.secrets.map_or(0, |r| r.spite_percent);
        match s.known(tale).and_then(|k| k.hushed) {
            Some(_) => 100 + spite,
            None => 100,
        }
    }

    /// What `s` did, owned up to in confidence: to someone it is fond of and does not distrust, with
    /// nobody else by, when it weighs on it enough. Not to whoever it was done to: that is an apology.
    pub(super) fn confide(&self, s: &Speaker, near: &[EntityId], to: EntityId) -> Option<Saying> {
        let r = self.bearing.secrets?;
        let trust = s.about(TRUST, to).and_then(|f| f.value.as_int());
        if near.len() != 1 || s.fond(to) < r.confide_above || trust.unwrap_or(0) < 0 {
            return None;
        }
        // Nor to one it takes for a gossip (Amendment A-125).
        if s.thinks(to, OF_STYLE + STYLE_DISCRETION) < ORDINARY - 10 {
            return None;
        }
        let mine = s.tales().iter().filter(|t| t.by == Some(s.me));
        let heaviest = mine
            .filter(|t| t.told.is_empty() && t.kind.is_some_and(|k| WRONGS.contains(&k)))
            .filter_map(|t| {
                let whom = t.to.filter(|w| *w != to)?;
                Some((s.feels(FELT_GUILT, whom), std::cmp::Reverse(t.tale)))
            })
            .max();
        let (guilt, tale) = heaviest.filter(|(guilt, _)| *guilt >= r.guilt_above)?;
        Some(Saying {
            worth: self.rules.tale_points + guilt / 10,
            to,
            kind: SAY_CONFIDE,
            of: Some(tale.0),
            laid_on: None,
        })
    }

    /// Something `s` knows of `to` that they would pay to have kept quiet, if there is such a thing:
    /// the worst of it. What it was itself told in confidence will do.
    pub(super) fn hold_over(&self, s: &Speaker, to: EntityId) -> Option<EntityId> {
        self.bearing.secrets?;
        let of_them = s.tales().iter().filter(|t| t.by == Some(to));
        of_them
            .filter(|t| t.hushed.is_none() && t.told.is_empty())
            .filter(|t| {
                t.kind.is_some_and(|k| {
                    [TALE_TOOK, TALE_STRUCK, TALE_BURNED, TALE_BROKE, TALE_KILLED].contains(&k)
                })
            })
            .max_by_key(|t| (t.kind == Some(TALE_KILLED), std::cmp::Reverse(t.tale)))
            .map(|t| t.tale)
    }

    /// How much it is to `s` that `tale` should not come out: nothing, if it did no such thing.
    pub(super) fn exposed(&self, s: &Speaker, tale: EntityId) -> i64 {
        let Some(r) = self.bearing.secrets else {
            return 0;
        };
        let mine = s.of_tale(tale, TALE_BY) == Some(s.me)
            && s.about(TALE, tale).is_some()
            && s.kind_of(tale).is_some_and(|k| WRONGS.contains(&k));
        if !mine {
            return 0;
        }
        let name = s.dial(MOTIVE, MOTIVE_STATUS) + s.dial(MOTIVE, MOTIVE_HONOR);
        r.exposed * name / (2 * ORDINARY)
    }

    /// What `s` was to keep quiet about so long ago that it no longer does.
    pub(super) fn no_longer_hushed(&self, s: &Speaker) -> Vec<FactKey> {
        let days = self.bearing.secrets.map_or(0, |r| r.hush_days);
        let hushed = s.view.read_about(s.me, HUSHED).into_iter();
        hushed
            .filter(|(tale, f)| {
                s.about(TALE, *tale).is_none() || s.seconds_since(f.provenance.tick) > days * DAY
            })
            .map(|(tale, _)| FactKey::pair(s.me, HUSHED, tale))
            .collect()
    }
}

impl Speaker<'_> {
    /// What kind of deed a tale tells of.
    pub(super) fn kind_of(&self, tale: EntityId) -> Option<i64> {
        if let Some(known) = self.known(tale) {
            return known.kind;
        }
        self.view
            .read(FactKey::new(tale, TALE_KIND))?
            .value
            .as_int()
    }

    /// Whether `by` has refused it something since `tick`.
    fn refused_since(&self, by: EntityId, tick: u64) -> bool {
        self.tales().iter().any(|t| {
            t.tick >= tick
                && t.kind == Some(TALE_REFUSED)
                && t.by == Some(by)
                && t.to == Some(self.me)
        })
    }
}
