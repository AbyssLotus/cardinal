//! Rearing (Amendment A-119): a child too young to walk is fed and looked after by whoever it belongs to.

use crate::schema::{BONDED, KIN, NURSED, REASON_REAR, SEEMS_YOUNG};
use crate::think::*;

const FULL: i64 = 10_000;
const HOUR_MS: u64 = 3_600_000;

impl Think {
    /// To a little one of one's own, or one one is as fond of, the longer it is since one last saw to them.
    pub(crate) fn weigh_rearing(&self, w: &mut Weighing) {
        let Some(r) = self.rules.rearing else {
            return;
        };
        let mind = w.mind;
        if mind.own(crate::schema::FELT_YOUTH).is_some() {
            return; // a child oneself
        }
        for (child, seems) in mind.view.read_about(mind.me, SEEMS_YOUNG) {
            // Past being as young as can be, that is, too young to walk.
            let little = seems.value.as_int().unwrap_or(0) > FULL;
            let mine = mind.belief_int(BONDED, child) == Some(KIN);
            if !little
                || mind.knows_dead(child)
                || mind.shut.contains(&child)
                || (!mine && mind.fondness(child) < r.fond_above)
            {
                continue;
            }
            let last = mind.view.read(FactKey::pair(mind.me, NURSED, child));
            let last = last.map_or(seems.provenance.tick, |f| f.provenance.tick);
            let hours = (self.ms_since(w.tick, last) / HOUR_MS) as i64;
            let every = r.every_hours.max(1);
            if hours < every {
                continue;
            }
            let points = r.go_points * hours.min(4 * every) / every;
            self.offer(w, child, REASON_REAR, points, None);
        }
    }
}
