//! Exile (Amendment A-95): whoever is cast out of a town goes to another they have heard of, and has
//! no more business in the old one.

use crate::schema::{CAST_OUT, REFUGE};
use crate::think::*;

/// How many places deep in a town a thing may be.
const DEEP: usize = 6;

impl Mind<'_> {
    /// Whether the mind believes `place` is `whole`, or somewhere in it.
    pub(crate) fn within(&self, place: EntityId, whole: EntityId) -> bool {
        let up = |at: &EntityId| self.belief_entity(BELIEF_PLACE_OF, *at);
        std::iter::successors(Some(place), up)
            .take(DEEP)
            .any(|at| at == whole)
    }
}

impl Think {
    /// Offer what this need asks for, and take away what there is no more going back for.
    pub(crate) fn weigh_exile(&self, w: &mut Weighing) {
        let Some(r) = self.rules.exile else {
            return;
        };
        let mind = w.mind;
        let from: Vec<EntityId> = mind
            .view
            .read_about(mind.me, CAST_OUT)
            .into_iter()
            .map(|(town, _)| town)
            // Or whoever leaves of their own will (Amendment A-114).
            .chain(mind.own_entity(crate::schema::LEAVING))
            .collect();
        if from.is_empty() {
            return;
        }
        // To where one belongs by now, or else the nearest one knows of that has not cast one out.
        let known = match mind
            .own_entity(crate::schema::FELT_TOWN)
            .filter(|t| !from.contains(t))
        {
            Some(town) => vec![town],
            None => {
                let refuges = mind.view.read_about(mind.me, REFUGE).into_iter();
                refuges.map(|(town, _)| town).collect()
            }
        };
        let to = known
            .into_iter()
            .filter(|t| !from.contains(t) && !mind.no_way_to.contains(t))
            .filter_map(|t| Some((w.effort_to(t)?, t)))
            .min();
        let Some((effort, to)) = to else {
            return; // there is nowhere else to go
        };
        // What one must have one takes where it is; and whoever will have their revenge goes back
        // for it.
        w.options.retain(|o| {
            matches!(o.reason, REASON_HUNGER | REASON_SAFETY | REASON_REVENGE)
                || !o
                    .place
                    .is_some_and(|p| from.iter().any(|t| mind.within(p, *t)))
        });
        if !mind.within(w.here, to) {
            // Nor is there anything to stay for.
            w.stay = 0;
            w.had_here = 0;
            let points = r.leave_points;
            w.options
                .push(Choice::new(to, REASON_LEAVING, points, effort, Some(to)));
        }
    }
}
