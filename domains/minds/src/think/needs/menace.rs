//! Menace (Amendment A-96): paying whoever one is afraid of, and making good a threat.

use crate::customs::tempered;
use crate::schema::{
    ACT_PAY_MUCH, FELT_PURSE, MOTIVE_COMPASSION, MOTIVE_HONOR, MOTIVE_POWER, SAY_DEMAND,
    SAY_FAVOUR, TALE_EXTORTED, TALE_REFUSED, TALE_STRUCK, TALE_WHEN,
};
use crate::think::*;

const DAY_MS: i64 = 86_400_000;

impl Think {
    /// Hand over what one agreed to under threat. Whether one did: nothing else is done meanwhile, and
    /// it waits until one has paid for what one is buying.
    pub(crate) fn hand_over(&self, mind: &Mind, acts: &mut Acts) -> bool {
        let share = self.rules.schemes.map_or(0, |r| r.share_percent);
        // Or a present one has made of it (Amendment A-131).
        let owed = mind.view.read_about(mind.me, DUTY).into_iter();
        let mut owed = owed.filter_map(|(to, f)| match f.value.as_vec3() {
            Some([kind @ (SAY_DEMAND | SAY_FAVOUR), _, much]) if much > 0 => Some((to, kind, much)),
            _ => None,
        });
        let Some((to, kind, much)) = owed.next() else {
            return false;
        };
        if mind.own_int(STEP) == Some(STEP_PICK) {
            return false;
        }
        let has = mind.own_int(FELT_PURSE).unwrap_or(0).max(0);
        let (much, why) = match kind {
            SAY_FAVOUR => (much.min(has), "a_favour"),
            _ => (has * share / 100, "afraid"),
        };
        acts.from = [Some(FactKey::pair(mind.me, DUTY, to)), None];
        acts.set(ACT_PAY, Value::Entity(to), why);
        acts.set(ACT_PAY_MUCH, Value::Int(much), why);
        // Answered, and nothing more owed: were it forgotten, one would answer the same demand again.
        acts.set_about(DUTY, to, Value::Vec3([kind, 0, 0]), "paid_up");
        true
    }

    /// Whoever demanded money and was refused it today sees to it that they were not speaking idly,
    /// once, if they are bold and stop at nothing. From most it was an idle threat.
    pub(crate) fn weigh_menace(&self, w: &mut Weighing) {
        let Some(r) = self.rules.schemes else {
            return;
        };
        let mind = w.mind;
        let ruthless = mind.dial(MOTIVE, MOTIVE_ACQUISITIVENESS) + mind.dial(MOTIVE, MOTIVE_POWER)
            - mind.dial(MOTIVE, MOTIVE_COMPASSION)
            - mind.dial(MOTIVE, MOTIVE_HONOR);
        if ruthless < r.make_good_above || mind.dial(STYLE, STYLE_BOLDNESS) < ORDINARY {
            return;
        }
        // When each of these was last done between the two.
        let now = self.clock.ms_at(w.tick) as i64;
        let (mut asked, mut refused, mut struck) =
            (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
        for (tale, _) in mind.view.read_about(mind.me, TALE) {
            let read = |fact| mind.view.read(FactKey::new(tale, fact)).map(|f| f.value);
            let (Some(kind), Some(when)) = (
                read(TALE_KIND).and_then(|v| v.as_int()),
                read(TALE_WHEN).and_then(|v| v.as_int()),
            ) else {
                continue;
            };
            let (Some(Value::Entity(by)), Some(Value::Entity(to))) = (read(TALE_BY), read(TALE_TO))
            else {
                continue;
            };
            let (done, whom) = match kind {
                TALE_EXTORTED if by == mind.me => (&mut asked, to),
                TALE_REFUSED if to == mind.me => (&mut refused, by),
                TALE_STRUCK if by == mind.me => (&mut struck, to),
                _ => continue,
            };
            let last = done.entry(whom).or_insert(when);
            *last = when.max(*last);
        }
        for (who, no) in refused {
            let demanded = asked.get(&who).is_some_and(|when| *when <= no);
            let settled = struck.get(&who).is_some_and(|when| *when >= no);
            if demanded && !settled && now - no < DAY_MS && !mind.gave_up_on(who) {
                let points = tempered(r.make_good_points, mind.holds(TALE_STRUCK, who));
                self.offer(w, who, REASON_MENACE, points, None);
            }
        }
    }
}
