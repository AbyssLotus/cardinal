//! What happens to people changes them (Vol. V Ch. 9 §9.3; Amendment A-112): a wrong or a kindness that
//! goes deep enough moves the dials of whoever it was done to, for good.

use crate::schema::*;
use crate::CharacterRules;
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::value::Value;
use std::collections::BTreeMap;

const READS: &[FactType] = &[
    AFFECTION,
    FELT_HEALTH,
    FELT_MOOD,
    MOTIVE,
    NATURE,
    STYLE,
    TALE,
    TALE_BY,
    TALE_KIND,
    TALE_TO,
    TEMPERAMENT,
];
const WRITES: &[FactType] = &[MOTIVE, NATURE, STYLE];

/// How a dial of the style is told from one of the motives, in [`NATURE`].
const OF_STYLE: i64 = 100;

/// Moves people's dials by what they live through.
pub struct Character {
    rules: CharacterRules,
}

impl Character {
    /// By `rules`.
    pub const fn new(rules: CharacterRules) -> Self {
        Self { rules }
    }

    /// What learning of `kind`, done by `by` to `to`, does to `mind`: which dials it moves, and how far.
    fn leaves(
        &self,
        view: &dyn CommittedView,
        mind: EntityId,
        kind: i64,
        by: Option<EntityId>,
        to: EntityId,
    ) -> Vec<(FactType, i64, i64)> {
        let r = &self.rules;
        let fond = view.read(FactKey::pair(mind, AFFECTION, to));
        let fond = fond.and_then(|f| f.value.as_int()).unwrap_or(0);
        let mood = view.read(FactKey::new(mind, FELT_MOOD));
        let mood = mood.and_then(|f| f.value.as_int()).unwrap_or(0);
        let bitter = (MOTIVE, MOTIVE_VENGEANCE, r.embittered);
        if by == Some(mind) {
            return match kind {
                // It is easier the second time.
                TALE_KILLED => vec![(MOTIVE, MOTIVE_COMPASSION, -r.hardened)],
                _ => Vec::new(),
            };
        }
        if to == mind {
            return match kind {
                TALE_STRUCK | TALE_THREATENED | TALE_EXTORTED => {
                    vec![(STYLE, STYLE_BOLDNESS, -r.cowed)]
                }
                TALE_LEFT => vec![(MOTIVE, MOTIVE_ROMANCE, -r.guarded)],
                TALE_UNFAITHFUL => vec![(MOTIVE, MOTIVE_ROMANCE, -r.guarded), bitter],
                TALE_BETRAYED => vec![(STYLE, STYLE_CANDOUR, -r.guarded), bitter],
                TALE_BANISHED => vec![(MOTIVE, MOTIVE_HONOR, -r.embittered), bitter],
                // Kindness is remembered when one was in need of it.
                TALE_GAVE | TALE_COMFORTED if mood < 0 => {
                    vec![(MOTIVE, MOTIVE_KINDNESS, r.softened)]
                }
                _ => Vec::new(),
            };
        }
        match kind {
            TALE_KILLED if fond >= r.near_above => {
                vec![bitter, (MOTIVE, MOTIVE_SOCIABILITY, -r.bereaved)]
            }
            TALE_DIED if fond >= r.near_above => vec![
                (MOTIVE, MOTIVE_COMPASSION, r.bereaved),
                (MOTIVE, MOTIVE_SOCIABILITY, -r.bereaved),
            ],
            _ => Vec::new(),
        }
    }
}

impl System for Character {
    fn id(&self) -> SystemId {
        SystemId::new("minds.character")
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
        if basis == 0 {
            return Vec::new();
        }
        let mut out = Vec::new();
        for mind in view.changed_since(TALE, basis - 1).unwrap_or_default() {
            let person = view.read(FactKey::new(mind, TEMPERAMENT)).is_some();
            let health = view.read(FactKey::new(mind, FELT_HEALTH));
            if !person || health.map(|f| f.value) == Some(Value::Int(0)) {
                continue;
            }
            let mut moves: BTreeMap<(FactType, i64), (i64, FactKey)> = BTreeMap::new();
            for (tale, f) in view.read_about(mind, TALE) {
                // Once for each thing that happens, when one first hears of it.
                let news = matches!(f.value.as_vec3(), Some([_, _, 0]));
                if f.provenance.tick != basis || !news {
                    continue;
                }
                let read = |fact| view.read(FactKey::new(tale, fact)).map(|f| f.value);
                let who = |fact| match read(fact) {
                    Some(Value::Entity(e)) => Some(e),
                    _ => None,
                };
                let kind = read(TALE_KIND).and_then(|v| v.as_int());
                let (Some(kind), Some(to)) = (kind, who(TALE_TO)) else {
                    continue;
                };
                let from = FactKey::pair(mind, TALE, tale);
                for (fact, which, by) in self.leaves(view, mind, kind, who(TALE_BY), to) {
                    moves.entry((fact, which)).or_insert((0, from)).0 += by;
                }
            }
            for ((fact, which), (by, from)) in moves {
                let dials = view.read_all(FactKey::new(mind, fact));
                let held = dials.iter().find_map(|f| {
                    let [w, dial, _] = f.value.as_vec3()?;
                    (w == which).then_some((dial, f.value))
                });
                let now = held.map_or(ORDINARY, |(dial, _)| dial);
                // Nobody becomes someone else altogether.
                let nature = if fact == STYLE {
                    OF_STYLE + which
                } else {
                    which
                };
                let born = view.read_all(FactKey::new(mind, NATURE));
                let born = born.iter().find_map(|f| {
                    let [w, dial, _] = f.value.as_vec3()?;
                    (w == nature).then_some(dial)
                });
                let most = self.rules.most.max(0);
                let was = born.unwrap_or(now);
                let then = (now + by).clamp((was - most).max(0), (was + most).min(2 * ORDINARY));
                if then == now {
                    continue;
                }
                let mut push = |fact, change| {
                    let (key, why) = (FactKey::new(mind, fact), Cause::new("marked_by_it"));
                    out.push(Proposal::new(self.id(), key, basis, change, why).because(from));
                };
                if born.is_none() {
                    push(NATURE, Change::Add(Value::Vec3([nature, now, 0])));
                }
                if let Some((_, old)) = held {
                    push(fact, Change::Remove(old));
                }
                push(fact, Change::Add(Value::Vec3([which, then, 0])));
            }
        }
        out
    }
}
