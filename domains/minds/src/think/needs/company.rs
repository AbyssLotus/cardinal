//! Company: being where there is someone to talk to (Amendment A-61).

use crate::think::*;

impl Think {
    /// Offer what this need asks for.
    pub(crate) fn weigh_company(&self, w: &mut Weighing) {
        let mind = w.mind;
        let r = &self.rules;
        let lonely = mind
            .own_level(FELT_LONELINESS, self.clock, w.tick)
            .unwrap_or(0);
        if r.speech.map_or(true, |s| lonely <= s.lonely_above) {
            return;
        }
        // Nobody dies of it: half as pressing as a body's need (Amendment A-65).
        let points = urgency(lonely, r.urgency_doubling, r.urgency_points) / 2;
        // The ashamed would sooner not be seen (Amendment A-107).
        let shame = mind.own_level(crate::schema::FELT_SHAME, self.clock, w.tick);
        let shy = r.disgrace.map_or(0, |d| d.shy_percent);
        let points = points * (100 - shy * shame.unwrap_or(0) / 10_000).max(0) / 100;
        let anger = |who| {
            mind.view
                .read(FactKey::pair(mind.me, FELT_ANGER, who))
                .and_then(|f| kernel::level::Level::from_value(f.value))
                .map_or(0, |l| l.at(self.clock, w.tick, 0, 10_000))
        };
        // In company already, one stays.
        let company = mind.view.read_all(FactKey::new(mind.me, IN_EARSHOT));
        if company
            .iter()
            .any(|f| matches!(f.value, Value::Entity(who) if anger(who) == 0))
        {
            let points = w.weights.weigh(REASON_COMPANY, points);
            w.stay += points;
            w.had_here += points;
            return;
        }
        // Whomever one knows, where one last knew them to be; the fonder the better.
        for (who, fond) in mind.view.read_about(mind.me, AFFECTION) {
            let Some(at) = mind.view.read(FactKey::pair(mind.me, BELIEF_PLACE_OF, who)) else {
                continue;
            };
            let Value::Entity(place) = at.value else {
                continue;
            };
            if place == w.here || anger(who) > 0 || mind.gave_up_on(who) {
                continue;
            }
            let Some(effort) = w.effort_to(place) else {
                continue;
            };
            let trust = self.trust(w.tick, at.provenance.tick);
            let fond = fond.value.as_int().unwrap_or(0).clamp(0, 10_000);
            let worth = points * trust / 10_000 * (10_000 + fond) / 20_000;
            let points = w.weights.weigh(REASON_COMPANY, worth);
            if points > 0 {
                w.options.push(Choice::new(
                    place,
                    REASON_COMPANY,
                    points,
                    effort,
                    Some(place),
                ));
            }
        }
    }

    /// Having come to `place` for company and found nobody, stop looking for them there (Amendment
    /// A-65), until one hears of or sees them again.
    pub(crate) fn nobody_here(mind: &Mind, acts: &mut Acts, place: EntityId) {
        if !mind
            .view
            .read_all(FactKey::new(mind.me, IN_EARSHOT))
            .is_empty()
        {
            return;
        }
        for (who, _) in mind.view.read_about(mind.me, AFFECTION) {
            if mind.belief_entity(BELIEF_PLACE_OF, who) == Some(place) {
                acts.give_up_on(who);
            }
        }
    }
}
