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
        let points = urgency(lonely, r.urgency_doubling, r.urgency_points);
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
            w.stay += w.weights.weigh(REASON_COMPANY, points);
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
            if place == w.here || anger(who) > 0 {
                continue;
            }
            let Some(hops) = w.hops_to(place) else {
                continue;
            };
            let trust = self.trust(w.tick, at.provenance.tick);
            let fond = fond.value.as_int().unwrap_or(0).clamp(0, 10_000);
            let worth = points * trust / 10_000 * (10_000 + fond) / 20_000;
            let points = w.weights.weigh(REASON_COMPANY, worth);
            if points > 0 {
                let effort = r.hop_cost * hops;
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
}
