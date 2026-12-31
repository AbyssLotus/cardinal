//! Coming back (Amendment A-139): whether whoever was cast out of a town goes home, once it would have
//! them.

use crate::road::{BITTER, HUMBLED};
use crate::schema::{EXILED, LET_BACK, REASON_RETURN};
use crate::think::*;

impl Think {
    /// Offer what this need asks for. The humbled go to put it right, though they live elsewhere by now;
    /// the bitter to have their own back, if they are the sort, and are angry still; and the rest only if
    /// they have come to belong nowhere else.
    pub(crate) fn weigh_return(&self, w: &mut Weighing) {
        let Some(r) = self.rules.returning else {
            return;
        };
        let mind = w.mind;
        let let_back = mind.view.read_about(mind.me, LET_BACK).into_iter().next();
        let Some((town, _)) = let_back else {
            return;
        };
        let taken = mind.own(EXILED).and_then(|f| f.value.as_vec3());
        let elsewhere = mind.own_entity(crate::schema::FELT_TOWN).is_some();
        let goes = match taken {
            Some([HUMBLED, _, _]) => true,
            Some([BITTER, judge, _]) => {
                let judge = EntityId::from_raw(judge.max(0) as u64);
                mind.dial(MOTIVE, MOTIVE_VENGEANCE) >= r.vengeful_above
                    && mind.feels(FELT_ANGER, judge, self.clock) > 0
            }
            // It is behind them, or they never thought much of it.
            _ => !elsewhere,
        };
        if !goes {
            return;
        }
        if mind.within(w.here, town) {
            // To stay, for as long as it takes.
            w.stay += r.return_points;
            w.had_here += r.return_points;
        } else if let Some(effort) = w.effort_to(town) {
            let points = r.return_points;
            let home = Choice::new(town, REASON_RETURN, points, effort, Some(town));
            w.options.push(home);
        }
    }
}
