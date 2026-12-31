//! Judgement (Vol. III Ch. 9 *Law*, *Jurisdiction*; Amendment A-67): what the head of a town does
//! about a wrong. The head decides, by what they believe; here it takes effect, if the one judged is
//! of their town. To be cast out is to have no part in it: no household, post, or dues, and no relief;
//! until, some time after, one is let back.

use crate::schema::{ACT_JUDGE, HEAD, HOUSEHOLD, MEMBER, ROLE, SENTENCE};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::SimClock;
use kernel::value::Value;

kernel::world_rules! {
    /// What becomes of the judged (Amendment A-67). Without these no judgement takes effect.
    pub struct JudgementRules in "rules.judgement" {
        /// How many days one who is cast out stays out.
        banish_days,
    }
}

/// [`SENTENCE`]: a fine, of so much coin.
pub const FINED: i64 = 1;
/// [`SENTENCE`]: cast out of the town.
pub const BANISHED: i64 = 2;
/// [`SENTENCE`]: cast out once, and let back.
pub const LET_BACK: i64 = 3;

const READS: &[FactType] = &[ACT_JUDGE, HEAD, HOUSEHOLD, MEMBER, ROLE, SENTENCE];
const WRITES: &[FactType] = &[ACT_JUDGE, HOUSEHOLD, MEMBER, ROLE, SENTENCE];

/// Puts judgements into effect.
pub struct Judgement {
    clock: SimClock,
    rules: JudgementRules,
    returning: bool,
}

impl Judgement {
    /// By `rules`, on `clock`; where whoever is let back has yet to come home, if they are `returning`
    /// (Amendment A-139), or is of the town again as they are.
    pub const fn new(clock: SimClock, rules: JudgementRules, returning: bool) -> Self {
        Self {
            clock,
            rules,
            returning,
        }
    }
}

impl System for Judgement {
    fn id(&self) -> SystemId {
        SystemId::new("society.judgement")
    }
    fn reads(&self) -> &'static [FactType] {
        READS
    }
    fn writes(&self) -> &'static [FactType] {
        WRITES
    }
    fn cadence(&self) -> Cadence {
        Cadence::EveryTick
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let basis = ctx.basis_tick();
        let mut out = Vec::new();
        let mut push = |key: FactKey, change: Change, why: &'static str, from: Option<FactKey>| {
            let cause = Cause::new(why);
            out.push(Proposal::new(self.id(), key, basis, change, cause).because_of(from));
        };
        let mut judged: Vec<FactKey> = Vec::new();
        for judge in view.entities_with(ACT_JUDGE) {
            let heads = view.holding(HEAD, Value::Entity(judge));
            for (who, f) in view.read_about(judge, ACT_JUDGE) {
                let ask = FactKey::pair(judge, ACT_JUDGE, who);
                push(ask, Change::Tombstone, "considered", None);
                let town = match view.read(FactKey::new(who, MEMBER)).map(|f| f.value) {
                    Some(Value::Entity(town)) if heads.contains(&town) && who != judge => town,
                    _ => continue,
                };
                let Some([kind, coin, to]) = f.value.as_vec3() else {
                    continue;
                };
                let key = FactKey::pair(town, SENTENCE, who);
                if judged.contains(&key) {
                    continue;
                }
                judged.push(key);
                let sentence = Change::Set(Value::Vec3([kind, coin.max(0), to]));
                if kind != BANISHED {
                    push(key, sentence, "fined", Some(ask));
                    continue;
                }
                push(key, sentence, "banished", Some(ask));
                for fact in [MEMBER, HOUSEHOLD, ROLE] {
                    let theirs = FactKey::new(who, fact);
                    if view.read(theirs).is_some() {
                        push(theirs, Change::Tombstone, "banished", Some(ask));
                    }
                }
            }
        }
        let hour = self.clock.step(3_600_000).period_ticks.max(1);
        if ctx.tick() % hour != 0 {
            return out;
        }
        let now = self.clock.ms_at(basis);
        let term = self.rules.banish_days.max(0) as u64 * 86_400_000;
        for town in view.entities_with(SENTENCE) {
            for (who, f) in view.read_about(town, SENTENCE) {
                let served = now.saturating_sub(self.clock.ms_at(f.provenance.tick)) >= term;
                let Some([BANISHED, coin, to]) = f.value.as_vec3().filter(|_| served) else {
                    continue;
                };
                let key = FactKey::pair(town, SENTENCE, who);
                if judged.contains(&key) {
                    continue;
                }
                let back = Change::Set(Value::Vec3([LET_BACK, coin, to]));
                push(key, back, "let_back", Some(key));
                if !self.returning && view.read(FactKey::new(who, MEMBER)).is_none() {
                    let home = Change::Set(Value::Entity(town));
                    push(FactKey::new(who, MEMBER), home, "let_back", Some(key));
                }
            }
        }
        out
    }
}

/// Whom a sentence's fine goes to in part: whoever was wronged, if anyone.
pub fn wronged(sentence: [i64; 3]) -> Option<EntityId> {
    (sentence[2] != 0).then(|| EntityId::from_raw(sentence[2] as u64))
}
