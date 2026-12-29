//! What one mind does this tick: proposals on its own facts, and on nothing else.

use super::*;

/// A list of proposals from one mind, all from this system.
pub(crate) struct Acts<'a> {
    pub(crate) ctx: &'a TickContext,
    pub(crate) me: EntityId,
    pub(crate) out: &'a mut Vec<Proposal>,
    pub(crate) view: &'a dyn CommittedView,
    /// What this mind does now follows from (Amendment A-55): its goal, or what gave it a new one.
    pub(crate) from: [Option<FactKey>; 2],
}

impl Acts<'_> {
    pub(crate) fn push(&mut self, fact: FactType, change: Change, why: &'static str) {
        self.out.push(
            Proposal::new(
                SystemId::new("minds.think"),
                FactKey::new(self.me, fact),
                self.ctx.basis_tick(),
                change,
                Cause::new(why),
            )
            .because_of(self.from[0])
            .because_of(self.from[1]),
        );
    }
    pub(crate) fn set(&mut self, fact: FactType, value: Value, why: &'static str) {
        self.push(fact, Change::Set(value), why);
    }
    pub(crate) fn clear(&mut self, fact: FactType, why: &'static str) {
        self.push(fact, Change::Tombstone, why);
    }
    /// Whatever the mind does next is no longer a standing clear of something (Amendment A-57).
    pub(crate) fn done_backing_off(&mut self, why: &'static str) {
        let step = self.view.read(FactKey::new(self.me, STEP));
        if step.map(|f| f.value) == Some(Value::Int(STEP_BACK_OFF)) {
            self.clear(TRAVEL_CLEAR, why);
        }
    }
    /// One more of a set the act holds: one more thing to put down in one go (Amendment A-48).
    pub(crate) fn add(&mut self, fact: FactType, value: Value, why: &'static str) {
        self.push(fact, Change::Add(value), why);
    }
    /// The trace's parts (Amendment A-51): the set becomes `parts`, value by value.
    pub(crate) fn set_parts(&mut self, parts: &[(i64, i64)], why: &'static str) {
        let now: BTreeSet<Value> = parts
            .iter()
            .map(|&(reason, points)| Value::Vec3([reason, points, 0]))
            .collect();
        let held: BTreeSet<Value> = self
            .view
            .read_all(FactKey::new(self.me, PARTS))
            .into_iter()
            .map(|f| f.value)
            .collect();
        for v in held.difference(&now) {
            self.push(PARTS, Change::Remove(*v), why);
        }
        for v in now.difference(&held) {
            self.push(PARTS, Change::Add(*v), why);
        }
    }
    /// Let go of what `fact` holds about `about`.
    pub(crate) fn clear_about(&mut self, fact: FactType, about: EntityId, why: &'static str) {
        let key = FactKey::pair(self.me, fact, about);
        let tick = self.ctx.basis_tick();
        let id = SystemId::new("minds.think");
        self.out.push(Proposal::new(
            id,
            key,
            tick,
            Change::Tombstone,
            Cause::new(why),
        ));
    }
    /// Hold `value` in `fact` about `about`.
    pub(crate) fn set_about(
        &mut self,
        fact: FactType,
        about: EntityId,
        value: Value,
        why: &'static str,
    ) {
        self.out.push(
            Proposal::new(
                SystemId::new("minds.think"),
                FactKey::pair(self.me, fact, about),
                self.ctx.basis_tick(),
                Change::Set(value),
                Cause::new(why),
            )
            .because_of(self.from[0]),
        );
    }
    /// Give up trying to get `thing`, for now (Amendment A-18).
    pub(crate) fn give_up_on(&mut self, thing: EntityId) {
        let now = Value::Int(self.ctx.tick() as i64);
        self.set_about(GAVE_UP_ON, thing, now, "could_not_reach_it");
    }
}
