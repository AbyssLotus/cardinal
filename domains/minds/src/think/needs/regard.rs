//! Regard: what is owed between people — amends to whom one has wronged, and a word, or a blow, for
//! whoever wronged one (Amendment A-62).

use crate::customs::tempered;
use crate::schema::*;
use crate::think::*;
use crate::RegardRules;

/// A tale the mind has, of a wrong: which, who did it, to whom, and with or to what.
pub(crate) struct Wrong {
    pub(crate) tale: EntityId,
    pub(crate) kind: i64,
    pub(crate) by: Option<EntityId>,
    pub(crate) to: Option<EntityId>,
    pub(crate) of: Option<EntityId>,
}

impl Mind<'_> {
    /// The wrongs the mind has tales of.
    pub(crate) fn wrongs(&self) -> Vec<Wrong> {
        self.view
            .read_about(self.me, TALE)
            .into_iter()
            .filter_map(|(tale, _)| {
                let read = |fact| self.view.read(FactKey::new(tale, fact)).map(|f| f.value);
                let who = |fact| match read(fact) {
                    Some(Value::Entity(e)) => Some(e),
                    _ => None,
                };
                let kind = read(TALE_KIND)?.as_int()?;
                WRONGS.contains(&kind).then(|| Wrong {
                    tale,
                    kind,
                    by: who(TALE_BY),
                    to: who(TALE_TO),
                    of: who(TALE_OF),
                })
            })
            .collect()
    }

    /// Whether the mind has a tale of `who` having died.
    pub(crate) fn knows_dead(&self, who: EntityId) -> bool {
        self.view
            .read_about(self.me, TALE)
            .into_iter()
            .any(|(t, _)| {
                let read = |fact| self.view.read(FactKey::new(t, fact)).map(|f| f.value);
                read(TALE_TO) == Some(Value::Entity(who))
                    && matches!(read(TALE_KIND), Some(Value::Int(TALE_KILLED | TALE_DIED)))
            })
    }

    /// Whether the mind has said its piece about `tale` to `who`.
    pub(crate) fn has_told(&self, tale: EntityId, who: EntityId) -> bool {
        self.view
            .read_all(FactKey::pair(self.me, TOLD, tale))
            .iter()
            .any(|f| f.value == Value::Entity(who))
    }

    /// How much it feels about someone now.
    pub(crate) fn feels(&self, fact: FactType, about: EntityId, clock: SimClock) -> i64 {
        self.view
            .read(FactKey::pair(self.me, fact, about))
            .and_then(|f| kernel::level::Level::from_value(f.value))
            .map_or(0, |l| l.at(clock, self.view.tick(), 0, 10_000))
    }

    /// How fond the mind is of someone.
    pub(crate) fn fondness(&self, who: EntityId) -> i64 {
        self.view
            .read(FactKey::pair(self.me, AFFECTION, who))
            .and_then(|f| f.value.as_int())
            .unwrap_or(0)
    }

    /// Whether it has anything to pay `who` back for (Amendment A-127): what they did to it, or to someone
    /// it is at least as fond of as `dear`, and more of it than it has struck them for. Words may earn a
    /// first blow; what is said to one for having struck it is no new cause. What was done to anyone else
    /// is not its to pay back. Whoever did nobody any harm that it knows of, and it is angry
    /// with all the same, for what their family did, it may strike once.
    fn has_to_avenge(&self, who: EntityId, dear: i64) -> bool {
        let (mut due, mut words, mut paid, mut knows_of) = (0, 0, 0, false);
        for (tale, _) in self.view.read_about(self.me, TALE) {
            let read = |fact| self.view.read(FactKey::new(tale, fact)).map(|f| f.value);
            let (Some(Value::Entity(by)), Some(Value::Entity(to))) = (read(TALE_BY), read(TALE_TO))
            else {
                continue;
            };
            let kind = read(TALE_KIND).and_then(|v| v.as_int()).unwrap_or(0);
            if by == self.me && to == who && kind == crate::schema::TALE_STRUCK {
                paid += 1;
            }
            if by != who || !(WRONGS.contains(&kind) || crate::schema::SLIGHTS.contains(&kind)) {
                continue;
            }
            knows_of = true;
            if to == self.me || (to != who && self.fondness(to) >= dear) {
                // For a death no one is ever quits.
                match kind {
                    TALE_KILLED => due += i64::from(i32::MAX),
                    _ if WRONGS.contains(&kind) => due += 1,
                    _ => words += 1,
                }
            }
        }
        due > paid || (paid == 0 && (words > 0 || !knows_of))
    }

    /// How much one's conscience weighs with one, in percent of the ordinary.
    pub(crate) fn conscience(&self) -> i64 {
        (self.dial(MOTIVE, MOTIVE_HONOR) + self.dial(MOTIVE, MOTIVE_COMPASSION)) * 100
            / (2 * ORDINARY)
    }
}

/// All one can feel.
const FULL: i64 = 10_000;

impl Think {
    /// What it costs a mind to hurt someone (Amendment A-62); `None` where the world has no such
    /// rules, and no one ever does.
    pub(crate) fn scruple(&self, mind: &Mind) -> Option<i64> {
        let r = self.rules.regard?;
        Some(r.scruple_points * mind.conscience() / 100)
    }

    /// What it costs a mind to take `thing`, which it believes is another's: the more, for each time
    /// it remembers having taken what was theirs before. One is known for it by then.
    pub(crate) fn theft(&self, mind: &Mind, thing: EntityId) -> Option<i64> {
        let owner = mind.belief_entity(BELIEF_OWNER, thing);
        // From a store it is the stuff in it that one took (Amendment A-64).
        let stock = mind.held(thing);
        let same = |t: &Wrong| t.to == owner || stock.iter().any(|(m, _, _)| t.of == Some(*m));
        let before = mind
            .wrongs()
            .into_iter()
            .filter(|t| t.kind == TALE_TOOK && t.by == Some(mind.me) && same(t))
            .count() as i64;
        // To a stickler what is another's is another's, and to some a rule is only a rule (A-123).
        let lawful = mind.dial(STYLE, crate::schema::STYLE_LAWFULNESS);
        // And from some it is not done to take (Amendment A-134).
        let held = owner.map_or(0, |o| mind.holds(TALE_TOOK, o)).min(0);
        let cost = self.scruple(mind)? * (1 + before) * lawful / ORDINARY * (FULL - held) / FULL;
        // And people keep an eye on whoever is known for no good (Amendment A-136).
        let name = mind.view.read(FactKey::pair(mind.me, NAME, mind.me));
        let name = name.and_then(|f| f.value.as_int()).unwrap_or(0).min(0);
        let watched = self.rules.watched.map_or(0, |r| r.theft_percent);
        Some(cost * (100 - watched * name / FULL) / 100)
    }

    /// Offer what this need asks for.
    pub(crate) fn weigh_regard(&self, w: &mut Weighing) {
        let Some(r) = self.rules.regard else {
            return;
        };
        if w.mind.own(TEMPERAMENT).is_none() {
            return; // a beast has nothing out with anyone (Amendment A-68)
        }
        let guilty = w.mind.view.read_about(w.mind.me, FELT_GUILT);
        let angry = w.mind.view.read_about(w.mind.me, FELT_ANGER);
        if guilty.is_empty() && angry.is_empty() {
            return;
        }
        let wrongs = w.mind.wrongs();
        for (who, _) in guilty {
            self.weigh_amends(w, r, who, &wrongs);
        }
        for (who, _) in angry {
            self.weigh_grievance(w, r, who, &wrongs);
        }
    }

    /// To whom one has wronged: with what one took, if one has it or knows where it is; else to say
    /// one is sorry, once.
    fn weigh_amends(&self, w: &mut Weighing, r: RegardRules, who: EntityId, wrongs: &[Wrong]) {
        let mind = w.mind;
        let guilt = mind.feels(FELT_GUILT, who, self.clock) * mind.conscience() / 100;
        // The proud are slow to own that they were wrong (Amendment A-104).
        let proud = mind.own_level(FELT_PRIDE, self.clock, w.tick).unwrap_or(0);
        let stubborn = self.rules.pride.map_or(0, |p| p.stubborn_percent);
        let guilt = guilt * (100 - stubborn * proud / FULL).max(0) / 100;
        // Those it is known of are the more anxious to put it right (Amendment A-107).
        let shame = mind.own_level(crate::schema::FELT_SHAME, self.clock, w.tick);
        let anxious = self.rules.disgrace.map_or(0, |r| r.amends_percent);
        let guilt = guilt * (100 + anxious * shame.unwrap_or(0) / FULL) / 100;
        if guilt < r.amends_above || mind.shut.contains(&who) || mind.knows_dead(who) {
            return;
        }
        let mine: Vec<&Wrong> = wrongs
            .iter()
            .filter(|t| t.by == Some(mind.me) && t.to == Some(who))
            .collect();
        let give_back = mine
            .iter()
            .filter(|t| t.kind == TALE_TOOK)
            .filter_map(|t| t.of)
            .find(|thing| {
                let at = mind.belief_entity(BELIEF_PLACE_OF, *thing);
                at.is_some_and(|p| p != who)
                    && mind.belief_entity(BELIEF_OWNER, *thing) == Some(who)
                    && !mind.gave_up_on(*thing)
            });
        let unsaid = !mind.gave_up_on(who) && mine.iter().any(|t| !mind.has_told(t.tale, who));
        if give_back.is_none() && !unsaid {
            return;
        }
        let points = urgency(
            guilt,
            self.rules.urgency_doubling,
            self.rules.urgency_points,
        );
        self.offer(w, who, REASON_AMENDS, points, give_back);
    }

    /// To whoever wronged one: to have it out with them; or, angry enough and with little to hold
    /// one back, to strike them.
    fn weigh_grievance(&self, w: &mut Weighing, r: RegardRules, who: EntityId, wrongs: &[Wrong]) {
        let mind = w.mind;
        let anger = mind.feels(FELT_ANGER, who, self.clock);
        if anger < r.confront_above || mind.shut.contains(&who) || mind.knows_dead(who) {
            return;
        }
        let vengeance = mind.dial(MOTIVE, MOTIVE_VENGEANCE);
        // The vengeful come to blows sooner, and honour holds one back.
        let honour = mind.dial(MOTIVE, MOTIVE_HONOR);
        let roused = anger * vengeance / ORDINARY * (2 * ORDINARY - honour) / ORDINARY;
        // Whom one fears one lets be (Amendment A-87).
        let roused = roused - mind.feels(FELT_FEAR, who, self.clock);
        let points = |v| urgency(v, self.rules.urgency_doubling, self.rules.urgency_points);
        if roused >= r.revenge_above
            && !mind.gave_up_on(who)
            && mind.has_to_avenge(who, r.avenge_above)
        {
            let held_back = 2 * self.scruple(mind).unwrap_or(0);
            // And there are times and places for it (Amendment A-134).
            let points = tempered(points(roused) - held_back, mind.holds(TALE_STRUCK, who));
            self.offer(w, who, REASON_REVENGE, points, None);
        }
        let unsaid = wrongs
            .iter()
            .any(|t| t.by == Some(who) && t.to == Some(mind.me) && !mind.has_told(t.tale, who));
        if unsaid && !mind.gave_up_on(who) {
            let candour = mind.dial(STYLE, STYLE_CANDOUR);
            // Whoever cannot stand up for themself lets it be (Amendment A-123).
            let firm = mind.dial(STYLE, crate::schema::STYLE_FIRMNESS);
            let worth = points(anger) * candour / ORDINARY * firm / ORDINARY;
            self.offer(w, who, REASON_GRIEVANCE, worth, None);
        }
    }

    /// One has come to have something out with `who`, or to say one is sorry, and they cannot hear
    /// it: asleep, or a beast, or gone from there. It rests for a while (Amendment A-69).
    pub(crate) fn unheard(mind: &Mind, acts: &mut Acts, who: EntityId) {
        let reason = mind.own_int(REASON);
        if !matches!(
            reason,
            Some(REASON_GRIEVANCE | REASON_AMENDS | REASON_COMFORT)
        ) {
            return;
        }
        let near = mind.view.read_all(FactKey::new(mind.me, IN_EARSHOT));
        if !near.iter().any(|f| f.value == Value::Entity(who)) {
            acts.give_up_on(who);
        }
    }

    /// Offer going to `who`, for `reason`, about `about`.
    pub(crate) fn offer(
        &self,
        w: &mut Weighing,
        who: EntityId,
        reason: i64,
        points: i64,
        about: Option<EntityId>,
    ) {
        let Some(place) = w.mind.belief_entity(BELIEF_PLACE_OF, who) else {
            return;
        };
        // Nobody goes after a child (Amendment A-117).
        let harm = [REASON_REVENGE, REASON_MENACE, REASON_BIDDING].contains(&reason);
        if harm && w.mind.belief_int(crate::schema::SEEMS_YOUNG, who) > Some(0) {
            return;
        }
        let (true, Some(effort)) = (points > 0, w.effort_to(place)) else {
            return;
        };
        let mut points = w.weights.weigh(reason, points);
        if reason == REASON_REVENGE {
            // However vengeful, nobody is more set on it than the starving are on food (Amendment
            // A-100).
            let most = urgency(FULL, self.rules.urgency_doubling, self.rules.urgency_points);
            points = points.min(most);
        }
        let choice = Choice::new(who, reason, points, effort, Some(place));
        w.options.push(match about {
            Some(about) => choice.about(about),
            None => choice,
        });
    }
}
