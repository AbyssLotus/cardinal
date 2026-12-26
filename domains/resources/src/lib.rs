//! # Resources domain -- Vol. III Ch. 3
//!
//! Owns (Appendix A): definitions, deposits, grades, non-living stocks, regeneration. First,
//! deposits that regrow and yield items when picked (Amendment A-15): a fruit tree's stock of
//! fruit, ripening at its declared rate up to a cap; each pick Physical Reality reports takes one
//! unit and brings a new item into the picker's hand. Then stores (Amendment A-50): store rooms
//! and bins holding quantities of many materials, filled by what is put in them unit by unit,
//! and taken from by the handful.
//!
//! Must be cleanly absent when disabled (Vol. IV Ch. 2 selection): worlds that switch
//! this domain off carry no trace of it -- Pelagia is watching (Vol. IV Ch. 8 §8.3).
//!
//! **Domains never import domains** (Vol. V Ch. 1 §1.1, rule 2). This crate depends on
//! `kernel` and nothing else in the workspace; cross-domain effect happens through
//! committed proposals and events, never direct calls (Vol. III Ch. 12 §12.1). The picks it
//! judges, and the items it brings into being, are Physical Reality's facts, named by id.

use kernel::domain::{Domain, ResolveError, Resolved, ValidationError};
use kernel::fact::FactType;
use kernel::proposal::Change;
use kernel::system::System;
use kernel::time::SimClock;
use kernel::value::Value;

/// Fact-type declarations owned by the Resources domain (Appendix A), and the facts of other
/// owners it reads or proposes by id.
pub mod schema {
    use kernel::fact::FactType;

    /// A deposit's stock, in hundredths of a unit — so slow regrowth accumulates between whole
    /// units. A pick takes a whole unit.
    pub const STOCK: FactType = FactType::new("resources.stock");
    /// What each unit a deposit yields is made of (a material entity).
    pub const YIELD_MADE_OF: FactType = FactType::new("resources.yield.made_of");
    /// How big each unit is, as a body's size `[half-width, half-depth, height]`, cm.
    pub const YIELD_SIZE: FactType = FactType::new("resources.yield.size");
    /// How many units regrow per day.
    pub const YIELD_PER_DAY: FactType = FactType::new("resources.yield.per_day");
    /// The most units a deposit holds.
    pub const YIELD_CAP: FactType = FactType::new("resources.yield.cap");
    /// The tick of the last pick judged for a picker, so each pick yields once.
    pub const PICK_JUDGED: FactType = FactType::new("resources.pick_judged");
    /// Whole units of a material delivered to a store, to be added to what it holds (Amendments
    /// A-26, A-50): a fact about the pair (store, material), an intent open to anyone. Deliveries
    /// proposed in one tick add up; the store takes them in the next.
    pub const RESTOCK: FactType = FactType::new("resources.act.restock");

    /// That a place or a thing is a store (Amendment A-50): a store room, a bin, a pantry. It
    /// holds quantities of any number of materials, taken from by hand as they are.
    pub const STORE: FactType = FactType::new("resources.store");
    /// How much of a material a store holds, in hundredths of a unit (Amendment A-50): a fact
    /// about the pair (store, material).
    pub const HELD: FactType = FactType::new("resources.held");
    /// What a body last took from a store: `[store, material, units]` (Amendment A-64).
    pub const TAKEN: FactType = FactType::new("resources.taken");
    /// The size of a unit of a material kept in stores, as a body's size `[half-width,
    /// half-depth, height]`, cm (Amendment A-50): a log, a loaf, a scoop of flour. A fact on the
    /// material; world data. A material without one is not kept in stores.
    pub const UNIT_SIZE: FactType = FactType::new("resources.unit");

    /// How a deposit renews (Vol. III Ch. 3 §3.4; Amendment A-41): [`NONRENEWABLE`],
    /// [`RENEWABLE`], [`THRESHOLD`], or [`FLOW`]. Absent, renewable.
    pub const RENEWAL: FactType = FactType::new("resources.renewal");
    /// The stock, in whole units, below which a threshold deposit collapses and never regrows.
    pub const FLOOR: FactType = FactType::new("resources.floor");
    /// A node's rate (Amendment A-49): the units a worker with a tool of quality 100 works loose
    /// from its stock in an hour. Present, the deposit is a node, worked into a pile; absent, a
    /// store, taken from as it is.
    pub const RATE: FactType = FactType::new("resources.rate");
    /// How many work a node at once (Amendment A-49): past that, more do not add.
    pub const SLOTS: FactType = FactType::new("resources.slots");
    /// What lies worked loose at a node, in hundredths of a unit (Amendment A-49): taken by hand.
    pub const LOOSE: FactType = FactType::new("resources.loose");
    /// That a deposit grows as living things do (Amendment A-41): `[from, full, water]` — no
    /// regrowth at or below `from` centidegrees, full regrowth from `full`, and only as much as
    /// the ground holds of `water` (hundredths of a percent of ground water).
    pub const GROWS: FactType = FactType::new("resources.grows");
    /// That a threshold deposit was taken below its floor and will never regrow.
    pub const COLLAPSED: FactType = FactType::new("resources.collapsed");
    /// How many units a pit dug in ground of this material holds (Amendment A-42): a fact on the
    /// material. World data.
    pub const QUARRY_RESERVE: FactType = FactType::new("resources.quarry.reserve");
    /// How big each unit cut from such a pit is, as a body's size `[half-width, half-depth,
    /// height]`, cm.
    pub const QUARRY_SIZE: FactType = FactType::new("resources.quarry.size");
    /// The units an hour such a pit is worked at, by a worker with a good tool (Amendment A-49).
    pub const QUARRY_RATE: FactType = FactType::new("resources.quarry.rate");

    /// Stock only falls: ore, stone.
    pub const NONRENEWABLE: i64 = 1;
    /// Regrows toward its cap at its rate.
    pub const RENEWABLE: i64 = 2;
    /// Regrows as renewable stock does, until it is taken below its floor; then never.
    pub const THRESHOLD: i64 = 3;
    /// Refills to its cap each step, and cannot be stockpiled at the source: a well.
    pub const FLOW: i64 = 4;

    /// Every fact type this domain owns.
    pub const OWNED: &[FactType] = &[
        STOCK,
        YIELD_MADE_OF,
        YIELD_SIZE,
        YIELD_PER_DAY,
        YIELD_CAP,
        PICK_JUDGED,
        RESTOCK,
        RENEWAL,
        FLOOR,
        RATE,
        SLOTS,
        LOOSE,
        GROWS,
        COLLAPSED,
        QUARRY_RESERVE,
        QUARRY_SIZE,
        QUARRY_RATE,
        STORE,
        HELD,
        TAKEN,
        UNIT_SIZE,
    ];

    /// One whole unit of stock, in the stock's hundredths.
    pub const UNIT: i64 = 100;

    /// The deposit a body last picked from — **Physical Reality's** report.
    pub const PICKED: FactType = FactType::new("physical.body.picked");
    /// The node a body is working — **Physical Reality's** report (Amendment A-49).
    pub const WORKING_AT: FactType = FactType::new("physical.body.working_at");
    /// The quality of the tool it works with, in hundredths — **Physical Reality's** (A-49).
    pub const WORK_QUALITY: FactType = FactType::new("physical.body.work_quality");
    /// How many goes of work a body's last report at a deposit covers — **Physical Reality's**
    /// (Amendment A-48).
    pub const PICK_GOES: FactType = FactType::new("physical.body.pick_goes");
    /// How many more units the body's hands have room for — **Physical Reality's** (A-48).
    pub const PICK_ROOM: FactType = FactType::new("physical.body.pick_room");
    /// The material a body's last pick at a store asked for — **Physical Reality's** (A-50).
    pub const PICK_OF: FactType = FactType::new("physical.body.pick_of");
    /// A place's air temperature — **Physical Reality's**.
    pub const TEMPERATURE: FactType = FactType::new("physical.environment.temperature");
    /// How wet a climate's ground is — **Physical Reality's** (A-38).
    pub const GROUND_WATER: FactType = FactType::new("physical.environment.ground_water");
    /// Where a thing is — **Physical Reality's**.
    pub const CONTAINED_IN: FactType = FactType::new("physical.space.contained_in");
    /// That a thing is a pit dug in the ground — **Physical Reality's** (A-42).
    pub const PIT: FactType = FactType::new("physical.space.pit");
    /// What a thing is made of — **Physical Reality's**.
    pub const MADE_OF: FactType = FactType::new("physical.material.made_of");
    /// A body's size — **Physical Reality's**.
    pub const BODY_SIZE: FactType = FactType::new("physical.body.size");
    /// A request that a thing arrive in the world — **Physical Reality's**.
    pub const ACT_ARRIVE: FactType = FactType::new("physical.act.arrive");

    /// A household's larder coming into the scene as its pantry, naming the home it stands in —
    /// **Society's** (Amendment A-26).
    pub const PANTRY_CROSSING: FactType = FactType::new("society.pantry.crossing");
    /// A household's pantry leaving the scene — **Society's**.
    pub const PANTRY_LEAVING: FactType = FactType::new("society.pantry.leaving");
    /// How many meals a household's larder holds, on its home — **Society's**.
    pub const LARDER: FactType = FactType::new("society.household.larder");
}

/// Hermetic transformations owned by the Resources domain (Vol. V Ch. 3 §3.1).
pub mod systems {
    use crate::schema::{
        ACT_ARRIVE, BODY_SIZE, COLLAPSED, CONTAINED_IN, FLOOR, FLOW, GROUND_WATER, GROWS, HELD,
        LARDER, LOOSE, MADE_OF, NONRENEWABLE, PANTRY_CROSSING, PANTRY_LEAVING, PICKED, PICK_GOES,
        PICK_JUDGED, PICK_OF, PICK_ROOM, RATE, RENEWAL, RESTOCK, SLOTS, STOCK, STORE, TEMPERATURE,
        THRESHOLD, UNIT, UNIT_SIZE, WORKING_AT, WORK_QUALITY, YIELD_CAP, YIELD_MADE_OF,
        YIELD_PER_DAY, YIELD_SIZE,
    };
    use kernel::fact::{Cause, FactKey, FactType, SystemId};
    use kernel::fixed::div_dither;
    use kernel::identity::EntityId;
    use kernel::proposal::{Change, Proposal};
    use kernel::system::{Cadence, CommittedView, System, TickContext};
    use kernel::value::Value;
    use std::cell::Cell;
    use std::collections::{BTreeMap, BTreeSet};

    const DEPOSIT_READS: &[FactType] = &[
        STORE,
        HELD,
        UNIT_SIZE,
        PICK_OF,
        STOCK,
        LOOSE,
        RATE,
        SLOTS,
        WORKING_AT,
        WORK_QUALITY,
        YIELD_MADE_OF,
        YIELD_SIZE,
        YIELD_PER_DAY,
        YIELD_CAP,
        PICKED,
        PICK_JUDGED,
        RESTOCK,
        PICK_GOES,
        PICK_ROOM,
        RENEWAL,
        FLOOR,
        GROWS,
        COLLAPSED,
        TEMPERATURE,
        GROUND_WATER,
        CONTAINED_IN,
    ];
    const DEPOSIT_WRITES: &[FactType] = &[
        HELD,
        crate::schema::TAKEN,
        STOCK,
        LOOSE,
        PICK_JUDGED,
        MADE_OF,
        BODY_SIZE,
        ACT_ARRIVE,
        RESTOCK,
        COLLAPSED,
    ];

    /// Full, in hundredths of a percent.
    const FULL: i64 = 10_000;

    /// The nearest of `thing` and what encloses it to carry `fact`, and its value.
    fn ambient(view: &dyn CommittedView, thing: EntityId, fact: FactType) -> Option<i64> {
        kernel::hierarchy::ancestry(view, thing, CONTAINED_IN)
            .into_iter()
            .find_map(|place| int(view, FactKey::new(place, fact)))
    }

    /// How fast a growing deposit regrows now, in hundredths of a percent of its rate
    /// (Amendment A-41): as warm as it stands between its `from` and `full`, and as much as the
    /// ground holds of the water it needs. A deposit that does not grow regrows at its rate.
    fn growth(view: &dyn CommittedView, deposit: EntityId) -> i64 {
        let Some([from, full, water]) = view
            .read(FactKey::new(deposit, GROWS))
            .and_then(|f| f.value.as_vec3())
        else {
            return FULL;
        };
        let air = ambient(view, deposit, TEMPERATURE).unwrap_or(from);
        let warmth = ((air - from) * FULL / (full - from).max(1)).clamp(0, FULL);
        let wet = if water <= 0 {
            FULL
        } else {
            let ground = ambient(view, deposit, GROUND_WATER).unwrap_or(0);
            (ground * FULL / water).clamp(0, FULL)
        };
        warmth * wet / FULL
    }

    /// Deposits and stores (Vol. III Ch. 3; Amendments A-15, A-41, A-49, A-50).
    ///
    /// **Nodes are worked.** Every tick, each node's workers — the bodies Physical Reality
    /// reports working it, up to its slots, the lower ids first — each work its rate times their
    /// tool's quality, for the tick's length, dithered: that many hundredths of a unit leave its
    /// stock and lie loose at it, as much as the stock holds.
    ///
    /// **Taking.** Each go at a deposit Physical Reality reported and this domain has not judged
    /// takes, the lower picker id first, a unit a go, no more than the hands have room for, from
    /// the node's loose pile. Each unit is a new item, made of the deposit's material and of its
    /// size, in the hand.
    ///
    /// **Stores** (Amendment A-50). Units of a material delivered to a store (Amendment A-26) are
    /// taken into what it holds of that material. Then each pick at it, the lower picker id first,
    /// takes a unit a go of the material the pick asked for (or, asking for none, the first the
    /// store holds a whole unit of), as many as the hands have room for and the store holds: each a
    /// new item of that material, a unit of it in size, in the hand.
    ///
    /// **Renewal.** Every `regrow_ticks` ticks the stock renews as its class says: a
    /// nonrenewable deposit never; a flow refills to its cap; a renewable or threshold deposit
    /// regrows at its daily rate up to its cap — as it grows, if it does (warmth and water) — and
    /// a threshold deposit taken below its floor has collapsed, and never regrows again.
    pub struct Deposits {
        regrow_ticks: u64,
        regrow_ms: u64,
        tick_ms: u64,
    }

    impl Deposits {
        /// Regrow every `regrow_ticks` ticks, each step `regrow_ms` of simulated time; work for
        /// `tick_ms` a tick.
        pub const fn new(regrow_ticks: u64, regrow_ms: u64, tick_ms: u64) -> Self {
            Self {
                regrow_ticks,
                regrow_ms,
                tick_ms,
            }
        }
    }

    fn int(view: &dyn CommittedView, key: FactKey) -> Option<i64> {
        view.read(key).and_then(|f| f.value.as_int())
    }

    impl System for Deposits {
        fn id(&self) -> SystemId {
            SystemId::new("resources.deposits")
        }
        fn reads(&self) -> &'static [FactType] {
            DEPOSIT_READS
        }
        fn writes(&self) -> &'static [FactType] {
            DEPOSIT_WRITES
        }
        fn cadence(&self) -> Cadence {
            Cadence::EveryTick
        }
        fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
            let mut out = Vec::new();
            // What the change being made follows from (Amendment A-55).
            let from: Cell<Option<FactKey>> = Cell::new(None);
            let mut push = |key: FactKey, change: Change, why: &'static str| {
                out.push(
                    Proposal::new(self.id(), key, ctx.basis_tick(), change, Cause::new(why))
                        .because_of(from.get()),
                );
            };
            // The picks not yet judged, by deposit, pickers in ascending id.
            let mut picks: BTreeMap<EntityId, Vec<EntityId>> = BTreeMap::new();
            for picker in view.entities_with(PICKED) {
                let Some(f) = view.read(FactKey::new(picker, PICKED)) else {
                    continue;
                };
                let judged = int(view, FactKey::new(picker, PICK_JUDGED)).unwrap_or(0);
                if let (Value::Entity(deposit), true) = (f.value, f.provenance.tick as i64 > judged)
                {
                    picks.entry(deposit).or_default().push(picker);
                    let tick = Value::Int(f.provenance.tick as i64);
                    push(
                        FactKey::new(picker, PICK_JUDGED),
                        Change::Set(tick),
                        "pick_judged",
                    );
                }
            }
            // The tool qualities working each node, workers in ascending id (Amendment A-49).
            let mut workers: BTreeMap<EntityId, Vec<i64>> = BTreeMap::new();
            for worker in view.entities_with(WORKING_AT) {
                let Some(Value::Entity(node)) =
                    view.read(FactKey::new(worker, WORKING_AT)).map(|f| f.value)
                else {
                    continue;
                };
                let quality = int(view, FactKey::new(worker, WORK_QUALITY))
                    .unwrap_or(0)
                    .max(0);
                workers.entry(node).or_default().push(quality);
            }
            let regrowing = ctx.tick() % self.regrow_ticks.max(1) == 0;
            for deposit in view.entities_with(STOCK) {
                from.set(None);
                let before = int(view, FactKey::new(deposit, STOCK)).unwrap_or(0);
                let mut stock = before;
                let loose_before = int(view, FactKey::new(deposit, LOOSE));
                let node = int(view, FactKey::new(deposit, RATE));
                let mut loose = loose_before.unwrap_or(0);
                // Worked: x × t for each worker it has room for, for the tick's length.
                if let (Some(rate), Some(qualities)) = (node, workers.remove(&deposit)) {
                    let slots = int(view, FactKey::new(deposit, SLOTS)).unwrap_or(1).max(0);
                    let quality: i64 = qualities.into_iter().take(slots as usize).sum();
                    let worked = div_dither(
                        rate.max(0) as i128 * quality as i128 * UNIT as i128 * self.tick_ms as i128,
                        100 * 3_600_000,
                        &mut ctx.rng(deposit.raw() ^ (1 << 62)),
                    ) as i64;
                    let worked = worked.min(stock).max(0);
                    stock -= worked;
                    loose += worked;
                }
                // Taken: a unit a go, from the pile, as the hands have room. A deposit with no
                // rate is worked by no one, and nothing lies loose at it (Amendment A-50).
                for picker in picks.remove(&deposit).unwrap_or_default() {
                    from.set(Some(FactKey::new(picker, PICKED)));
                    let goes = int(view, FactKey::new(picker, PICK_GOES))
                        .unwrap_or(1)
                        .max(0);
                    let room = int(view, FactKey::new(picker, PICK_ROOM))
                        .unwrap_or(1)
                        .max(0);
                    let units = goes.min(room).min(loose / UNIT);
                    for _ in 0..units {
                        loose -= UNIT;
                        let item = ctx.new_entity();
                        if let Some(Value::Entity(m)) = view
                            .read(FactKey::new(deposit, YIELD_MADE_OF))
                            .map(|f| f.value)
                        {
                            push(
                                FactKey::new(item, MADE_OF),
                                Change::Add(Value::Entity(m)),
                                "grown",
                            );
                        }
                        if let Some(size) = view
                            .read(FactKey::new(deposit, YIELD_SIZE))
                            .map(|f| f.value)
                        {
                            push(FactKey::new(item, BODY_SIZE), Change::Set(size), "grown");
                        }
                        push(
                            FactKey::new(item, ACT_ARRIVE),
                            Change::Set(Value::Entity(picker)),
                            "picked",
                        );
                    }
                }
                if node.is_some() && Some(loose) != loose_before {
                    push(
                        FactKey::new(deposit, LOOSE),
                        Change::Set(Value::Int(loose)),
                        "worked_loose",
                    );
                }
                // A threshold stock taken below its floor collapses, for good.
                let renewal = int(view, FactKey::new(deposit, RENEWAL)).unwrap_or(0);
                let mut collapsed = view.read(FactKey::new(deposit, COLLAPSED)).is_some();
                let floor = int(view, FactKey::new(deposit, FLOOR)).unwrap_or(0) * UNIT;
                if renewal == THRESHOLD && !collapsed && stock < floor {
                    collapsed = true;
                    push(
                        FactKey::new(deposit, COLLAPSED),
                        Change::Set(Value::Bool(true)),
                        "taken_below_its_floor",
                    );
                }
                let cap = int(view, FactKey::new(deposit, YIELD_CAP)).unwrap_or(0) * UNIT;
                if regrowing && renewal == FLOW {
                    stock = stock.max(cap);
                } else if regrowing && renewal != NONRENEWABLE && !collapsed {
                    let per_day = int(view, FactKey::new(deposit, YIELD_PER_DAY)).unwrap_or(0);
                    let grow = div_dither(
                        per_day as i128
                            * UNIT as i128
                            * self.regrow_ms as i128
                            * growth(view, deposit) as i128,
                        86_400_000 * FULL as i128,
                        &mut ctx.rng(deposit.raw()),
                    ) as i64;
                    stock = (stock + grow).min(cap.max(stock));
                }
                if stock != before {
                    push(
                        FactKey::new(deposit, STOCK),
                        Change::Set(Value::Int(stock)),
                        "ripening",
                    );
                }
            }
            // Stores (Amendment A-50): only those delivered to or picked from this tick.
            let mut stores: BTreeSet<EntityId> = view.entities_with(RESTOCK).into_iter().collect();
            stores.extend(
                picks
                    .keys()
                    .filter(|s| view.read(FactKey::new(**s, STORE)).is_some()),
            );
            for store in stores {
                let before: BTreeMap<EntityId, i64> = view
                    .read_about(store, HELD)
                    .into_iter()
                    .filter_map(|(m, f)| Some((m, f.value.as_int()?)))
                    .collect();
                let mut held = before.clone();
                for (material, units) in view.read_about(store, RESTOCK) {
                    *held.entry(material).or_insert(0) +=
                        units.value.as_int().unwrap_or(0).max(0) * UNIT;
                    push(
                        FactKey::pair(store, RESTOCK, material),
                        Change::Tombstone,
                        "restocked",
                    );
                }
                for picker in picks.remove(&store).unwrap_or_default() {
                    from.set(Some(FactKey::new(picker, PICKED)));
                    let asked = match view.read(FactKey::new(picker, PICK_OF)).map(|f| f.value) {
                        Some(Value::Entity(m)) => Some(m),
                        _ => held.iter().find(|(_, n)| **n >= UNIT).map(|(m, _)| *m),
                    };
                    let Some(material) = asked else {
                        continue;
                    };
                    let goes = int(view, FactKey::new(picker, PICK_GOES))
                        .unwrap_or(1)
                        .max(0);
                    let room = int(view, FactKey::new(picker, PICK_ROOM))
                        .unwrap_or(1)
                        .max(0);
                    let there = held.entry(material).or_insert(0);
                    let units = goes.min(room).min(*there / UNIT);
                    *there -= units * UNIT;
                    if units > 0 {
                        let took = [store.raw() as i64, material.raw() as i64, units];
                        push(
                            FactKey::new(picker, crate::schema::TAKEN),
                            Change::Set(Value::Vec3(took)),
                            "taken_from_store",
                        );
                    }
                    let size = view
                        .read(FactKey::new(material, UNIT_SIZE))
                        .map(|f| f.value);
                    for _ in 0..units {
                        let item = ctx.new_entity();
                        push(
                            FactKey::new(item, MADE_OF),
                            Change::Add(Value::Entity(material)),
                            "taken_from_store",
                        );
                        if let Some(size) = size {
                            push(
                                FactKey::new(item, BODY_SIZE),
                                Change::Set(size),
                                "taken_from_store",
                            );
                        }
                        push(
                            FactKey::new(item, ACT_ARRIVE),
                            Change::Set(Value::Entity(picker)),
                            "taken_from_store",
                        );
                    }
                }
                for (material, now) in held {
                    let key = FactKey::pair(store, HELD, material);
                    match (before.get(&material), now) {
                        (Some(_), 0) => push(key, Change::Tombstone, "emptied"),
                        (None, 0) => {}
                        (was, n) if was != Some(&n) => {
                            push(key, Change::Set(Value::Int(n)), "stored")
                        }
                        _ => {}
                    }
                }
            }
            out
        }
    }

    const QUARRY_READS: &[FactType] = &[
        crate::schema::PIT,
        MADE_OF,
        STOCK,
        crate::schema::QUARRY_RESERVE,
        crate::schema::QUARRY_SIZE,
        crate::schema::QUARRY_RATE,
    ];
    const QUARRY_WRITES: &[FactType] = &[
        STOCK,
        YIELD_MADE_OF,
        YIELD_SIZE,
        YIELD_PER_DAY,
        YIELD_CAP,
        RENEWAL,
        RATE,
        SLOTS,
        LOOSE,
    ];

    /// Quarries (Vol. III Ch. 3; Amendment A-42): a pit Physical Reality reports dug, not yet a
    /// deposit, becomes one — a nonrenewable stock of the ground's material, holding the reserve
    /// the world declares for a pit of that material, each unit of its declared size and work. A
    /// pit in ground the world declares nothing to be got from holds nothing.
    pub struct Quarries;

    impl System for Quarries {
        fn id(&self) -> SystemId {
            SystemId::new("resources.quarries")
        }
        fn reads(&self) -> &'static [FactType] {
            QUARRY_READS
        }
        fn writes(&self) -> &'static [FactType] {
            QUARRY_WRITES
        }
        fn cadence(&self) -> Cadence {
            Cadence::EveryTick
        }
        fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
            let mut out = Vec::new();
            for pit in view.entities_with(crate::schema::PIT) {
                if view.read(FactKey::new(pit, STOCK)).is_some() {
                    continue;
                }
                let Some(Value::Entity(ground)) =
                    view.read(FactKey::new(pit, MADE_OF)).map(|f| f.value)
                else {
                    continue;
                };
                let reserve = int(view, FactKey::new(ground, crate::schema::QUARRY_RESERVE))
                    .unwrap_or(0)
                    .max(0);
                let size = view
                    .read(FactKey::new(ground, crate::schema::QUARRY_SIZE))
                    .map_or(Value::Vec3([10, 10, 10]), |f| f.value);
                let rate = int(view, FactKey::new(ground, crate::schema::QUARRY_RATE)).unwrap_or(0);
                // A node (Amendment A-49): worked at the quarry's rate, by two at once — a pit two
                // metres across — into a pile beside it.
                for (fact, value) in [
                    (STOCK, Value::Int(reserve * UNIT)),
                    (YIELD_MADE_OF, Value::Entity(ground)),
                    (YIELD_SIZE, size),
                    (YIELD_PER_DAY, Value::Int(0)),
                    (YIELD_CAP, Value::Int(reserve)),
                    (RENEWAL, Value::Int(NONRENEWABLE)),
                    (RATE, Value::Int(rate)),
                    (SLOTS, Value::Int(2)),
                    (LOOSE, Value::Int(0)),
                ] {
                    out.push(Proposal::new(
                        self.id(),
                        FactKey::new(pit, fact),
                        ctx.basis_tick(),
                        Change::Set(value),
                        Cause::new("pit_dug"),
                    ));
                }
            }
            out
        }
    }

    /// How a household's larder stands in the scene as its pantry (Amendment A-26): what each
    /// meal is made of. A meal is a unit of it (Amendment A-50).
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub struct PantryRules {
        /// The material a meal is made of.
        pub meal_material: EntityId,
    }

    const SEAM_READS: &[FactType] = &[PANTRY_CROSSING, PANTRY_LEAVING, LARDER];
    const SEAM_WRITES: &[FactType] = &[STORE, HELD];

    /// Resources' side of the seam for larders (Amendments A-26, A-50): a household's larder
    /// coming into the scene becomes its pantry, a store holding the larder's meals; a pantry
    /// leaving the scene is retired from this domain's keeping, and Society counts what is left
    /// back into the larder.
    pub struct Seam {
        rules: PantryRules,
    }

    impl Seam {
        /// Pantries of meals by `rules`.
        pub const fn new(rules: PantryRules) -> Self {
            Self { rules }
        }
    }

    impl System for Seam {
        fn id(&self) -> SystemId {
            SystemId::new("resources.seam")
        }
        fn reads(&self) -> &'static [FactType] {
            SEAM_READS
        }
        fn writes(&self) -> &'static [FactType] {
            SEAM_WRITES
        }
        fn cadence(&self) -> Cadence {
            Cadence::EveryTick
        }
        fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
            let r = &self.rules;
            let mut out: Vec<Proposal> = view
                .entities_with(PANTRY_LEAVING)
                .into_iter()
                .map(|pantry| {
                    Proposal::new(
                        self.id(),
                        FactKey::new(pantry, STORE),
                        ctx.basis_tick(),
                        Change::Retire,
                        Cause::new("left_the_scene"),
                    )
                })
                .collect();
            for pantry in view.entities_with(PANTRY_CROSSING) {
                let Some(Value::Entity(home)) = view
                    .read(FactKey::new(pantry, PANTRY_CROSSING))
                    .map(|f| f.value)
                else {
                    continue;
                };
                let meals = int(view, FactKey::new(home, LARDER)).unwrap_or(0).max(0);
                let mut set = |key: FactKey, value: Value| {
                    out.push(Proposal::new(
                        self.id(),
                        key,
                        ctx.basis_tick(),
                        Change::Set(value),
                        Cause::new("crossed"),
                    ));
                };
                set(FactKey::new(pantry, STORE), Value::Bool(true));
                if meals > 0 {
                    let key = FactKey::pair(pantry, HELD, r.meal_material);
                    set(key, Value::Int(meals * UNIT));
                }
            }
            out
        }
    }
}

/// The rules deposits follow, from the world package (Vol. IV Ch. 2 §2.2).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ResourcesConfig {
    /// The world's clock.
    pub clock: SimClock,
    /// How often deposits regrow, in seconds of simulated time.
    pub regrow_step_seconds: u64,
    /// How households' larders stand in the scene as pantries (Amendment A-26), if the world's
    /// residents have them.
    pub pantries: Option<systems::PantryRules>,
}

/// The Resources domain, plugged into the kernel as the owner of deposits and their stocks.
pub struct ResourcesDomain {
    config: ResourcesConfig,
}

impl ResourcesDomain {
    /// Configure the domain.
    pub fn new(config: ResourcesConfig) -> Self {
        Self { config }
    }
}

impl Domain for ResourcesDomain {
    fn name(&self) -> &'static str {
        "resources"
    }

    fn owns(&self, fact_type: FactType) -> bool {
        schema::OWNED.contains(&fact_type)
    }

    fn systems(&self) -> Vec<Box<dyn System>> {
        let c = self.config;
        let step = c.clock.step(c.regrow_step_seconds.saturating_mul(1000));
        let mut systems: Vec<Box<dyn System>> = vec![
            Box::new(systems::Deposits::new(
                step.period_ticks,
                step.dt_ms,
                c.clock.tick_ms(),
            )),
            // Pits dug in the ground become deposits of it (Amendment A-42).
            Box::new(systems::Quarries),
        ];
        if let Some(pantries) = c.pantries {
            systems.push(Box::new(systems::Seam::new(pantries)));
        }
        systems
    }

    fn compose(
        &self,
        fact_type: FactType,
        _current: Option<Value>,
        changes: &[Change],
    ) -> Result<Resolved, ResolveError> {
        // Deliveries add up; the store taking in the last tick's clears it, and any made in
        // the same tick are the next to be taken in (Amendments A-26, A-50).
        if fact_type == schema::RESTOCK {
            let mut units = 0i64;
            let mut taken = false;
            for change in changes {
                match change {
                    Change::Delta(n) => units = units.saturating_add(*n),
                    Change::Tombstone => taken = true,
                    _ => return Err(ResolveError::new("a delivery is a number of units")),
                }
            }
            return match (units, taken) {
                (0, true) => Ok(Resolved::Tombstone),
                (0, false) => Err(ResolveError::new("an empty delivery")),
                (n, _) => Ok(Resolved::Write(Value::Int(n))),
            };
        }
        match changes {
            [Change::Set(v) | Change::Create(v)] => Ok(Resolved::Write(*v)),
            [Change::Tombstone] => Ok(Resolved::Tombstone),
            [_] => Err(ResolveError::new("a stock is set, never nudged")),
            _ => Err(ResolveError::new("two competing changes to one deposit")),
        }
    }

    fn validate(&self, fact_type: FactType, value: &Resolved) -> Result<(), ValidationError> {
        if fact_type == schema::STOCK || fact_type == schema::HELD {
            if let Resolved::Write(Value::Int(v)) = value {
                if *v < 0 {
                    return Err(ValidationError::new("a stock cannot fall below nothing"));
                }
            }
        }
        Ok(())
    }
}
