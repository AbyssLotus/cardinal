//! Strangers (Vol. III Ch. 9; Amendment A-95): whoever belongs nowhere, and lives in a town for long
//! enough, comes to be of it.

use crate::judgement::BANISHED;
use crate::schema::{
    ANGER, CONTAINED_IN, HEAD, HEALTH, MEMBER, NAME, RESIDENT_IN_SCENE, SENTENCE, STAYING,
    TEMPERAMENT,
};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::hierarchy::ancestry;
use kernel::identity::EntityId;
use kernel::level::Level;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::{SimClock, Step};
use kernel::value::Value;

kernel::world_rules! {
    /// When a stranger comes to belong to a town (Amendment A-95). Without these, only by taking up a
    /// post there.
    pub struct StrangerRules in "rules.strangers" {
        /// How many days one must have lived there.
        stay_days,
        /// How angry its head may be with one, in hundredths of a percent, and still have one.
        anger_below,
        /// How ill a name one may have there, and still come to belong (Amendment A-138): below nothing.
        name_above,
    }
}

const READS: &[FactType] = &[
    ANGER,
    CONTAINED_IN,
    HEAD,
    HEALTH,
    MEMBER,
    NAME,
    RESIDENT_IN_SCENE,
    SENTENCE,
    STAYING,
    TEMPERAMENT,
];
const WRITES: &[FactType] = &[MEMBER, STAYING];

/// Strangers coming to belong.
pub struct Strangers {
    clock: SimClock,
    step: Step,
    rules: StrangerRules,
}

impl Strangers {
    /// By `rules`, looking as often as `step` says.
    pub const fn new(clock: SimClock, step: Step, rules: StrangerRules) -> Self {
        Self { clock, step, rules }
    }

    /// The town `who` is in and could come to belong to: one that has not cast them out.
    fn town(view: &dyn CommittedView, who: EntityId) -> Option<EntityId> {
        let around = ancestry(view, who, CONTAINED_IN).into_iter().skip(1);
        let mut towns = around.filter(|at| view.read(FactKey::new(*at, HEAD)).is_some());
        towns.next().filter(|town| {
            let sentence = view.read(FactKey::pair(*town, SENTENCE, who));
            let sentence = sentence.and_then(|f| f.value.as_vec3());
            !matches!(sentence, Some([BANISHED, _, _]))
        })
    }
}

impl System for Strangers {
    fn id(&self) -> SystemId {
        SystemId::new("society.strangers")
    }
    fn reads(&self) -> &'static [FactType] {
        READS
    }
    fn writes(&self) -> &'static [FactType] {
        WRITES
    }
    fn cadence(&self) -> Cadence {
        self.step.cadence()
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let now = self.clock.ms_at(view.tick());
        let mut out = Vec::new();
        let mut push = |key: FactKey, change: Change, why: &'static str, from: Option<FactKey>| {
            let cause = Cause::new(why);
            out.push(
                Proposal::new(self.id(), key, ctx.basis_tick(), change, cause).because_of(from),
            );
        };
        for who in view.entities_with(TEMPERAMENT) {
            let key = FactKey::new(who, STAYING);
            let staying = view.read(key);
            let lives = view.read(FactKey::new(who, HEALTH));
            let lives = lives.is_some_and(|f| f.value != Value::Int(0));
            let free = lives
                && view.read(FactKey::new(who, MEMBER)).is_none()
                && view.read(FactKey::new(who, RESIDENT_IN_SCENE)).is_none();
            let Some(town) = free.then(|| Self::town(view, who)).flatten() else {
                if staying.is_some() {
                    push(key, Change::Tombstone, "gone", None);
                }
                continue;
            };
            let Some(since) = staying.filter(|f| f.value == Value::Entity(town)) else {
                push(key, Change::Set(Value::Entity(town)), "came", None);
                continue;
            };
            let held = now.saturating_sub(self.clock.ms_at(since.provenance.tick));
            if held < self.rules.stay_days.max(0) as u64 * 86_400_000 {
                continue;
            }
            let head = view.read(FactKey::new(town, HEAD)).map(|f| f.value);
            let angry = match head {
                Some(Value::Entity(head)) => view
                    .read(FactKey::pair(head, ANGER, who))
                    .and_then(|f| Level::from_value(f.value))
                    .map_or(0, |l| l.at(self.clock, view.tick(), 0, 10_000)),
                _ => 0,
            };
            let name = view.read(FactKey::pair(town, NAME, who));
            let name = name
                .and_then(|f| f.value.as_vec3())
                .map_or(0, |[n, _, _]| n);
            if angry < self.rules.anger_below && name >= self.rules.name_above {
                let one_of_them = Change::Set(Value::Entity(town));
                push(FactKey::new(who, MEMBER), one_of_them, "settled", Some(key));
                push(key, Change::Tombstone, "settled", None);
            }
        }
        out
    }
}
