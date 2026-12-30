//! History (Vol. V Ch. 6 §6.1; Amendment A-55): what happened that is worth remembering, and
//! everything it came of.
//!
//! The chronicle records every change, far more than anyone could keep for a year. A [`History`]
//! reads it as it is written. It remembers the last event of every fact, since anything new follows
//! from one of those; it keeps for good the events its reader finds worth keeping, and with each the
//! chain of events that led to it; and it lets go of the rest.

use kernel::events::{ChronicleEntry, EventRef};
use kernel::fact::{FactKey, FactType};
use kernel::identity::EntityId;
use kernel::proposal::Change;
use kernel::value::Value;
use std::collections::{BTreeSet, HashMap};

/// One remembered event, with its number: numbers rise in the order things were recorded, and the
/// same world run again numbers them the same.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Event {
    /// Its number.
    pub id: u64,
    /// When it was committed.
    pub tick: u64,
    /// The fact that changed.
    pub key: FactKey,
    /// The cause its proposal gave.
    pub cause: &'static str,
    /// What was asked for.
    pub change: Change,
    /// What the fact came to be; `None` if it ended.
    pub value: Option<Value>,
    /// The events it followed from, by number.
    pub because: Vec<u64>,
}

impl Event {
    /// The entity it concerns.
    pub const fn subject(&self) -> EntityId {
        self.key.entity
    }
    /// The second entity, for a fact about a pair.
    pub const fn about(&self) -> Option<EntityId> {
        self.key.about
    }
    /// The entity the fact came to name, if it names one.
    pub const fn names(&self) -> Option<EntityId> {
        match self.value {
            Some(Value::Entity(e)) => Some(e),
            _ => None,
        }
    }
}

/// What a reader finds worth keeping.
pub trait Notice {
    /// Facts whose changes are neither remembered nor followed: where a walker is each step, how
    /// warm the air is.
    fn ignores(&self, fact: FactType) -> bool;
    /// Whether an event is worth keeping for good. `since` is how many ticks ago the same fact last
    /// changed for the same cause, if it is an event of a kind that goes on (see [`Notice::goes_on`])
    /// and it did.
    fn keeps(&self, event: &Event, since: Option<u64>) -> bool;
    /// Whether this is a kind of event that goes on — an illness, a storm — so that when it last
    /// happened matters.
    fn goes_on(&self, event: &Event) -> bool;
}

/// How many links back from an event worth keeping its causes are kept, and from the last event of
/// a fact, in case something worth keeping follows from it.
const LINKS: u32 = 24;
/// How many events may gather before the ones nothing leads back to are let go.
const GATHER: usize = 200_000;

/// What happened, and what it came of.
pub struct History<N> {
    notice: N,
    next: u64,
    events: HashMap<u64, Event>,
    /// The last event of each fact.
    latest: HashMap<FactKey, (u64, u64)>, // (tick, id)
    kept: BTreeSet<u64>,
    /// When each thing that goes on last did.
    going_on: HashMap<(FactKey, &'static str), u64>,
    sweep_at: usize,
}

impl<N: Notice> History<N> {
    /// A history that keeps what `notice` finds worth keeping.
    pub fn new(notice: N) -> Self {
        Self {
            notice,
            next: 1,
            events: HashMap::new(),
            latest: HashMap::new(),
            kept: BTreeSet::new(),
            going_on: HashMap::new(),
            sweep_at: GATHER,
        }
    }

    /// Read one tick of the chronicle; returns the numbers of the events in it worth keeping.
    pub fn watch(&mut self, tick: &[ChronicleEntry]) -> Vec<u64> {
        // What each follows from is what was so before this tick: found before any of it is noted.
        let mut new: Vec<Event> = Vec::new();
        let mut seen: BTreeSet<FactKey> = BTreeSet::new();
        for entry in tick {
            if self.notice.ignores(entry.fact_type()) {
                continue;
            }
            // A value many systems add to is one event a tick for each fact, told by the first; a
            // set, one for each value.
            let one = !matches!(entry.change(), Change::Add(_) | Change::Remove(_));
            // What was to be cleared, and was set anew in the same tick, was not cleared: it is the
            // setting that happened.
            if matches!(entry.change(), Change::Tombstone) && entry.value().is_some() {
                continue;
            }
            if one && !seen.insert(entry.key()) {
                continue;
            }
            let because = entry.because().filter_map(|e| self.find(e)).collect();
            new.push(Event {
                id: self.next,
                tick: entry.tick(),
                key: entry.key(),
                cause: entry.cause().event(),
                change: entry.change(),
                value: entry.value(),
                because,
            });
            self.next += 1;
        }
        let mut worth = Vec::new();
        for event in new {
            let since = if self.notice.goes_on(&event) {
                self.going_on
                    .insert((event.key, event.cause), event.tick)
                    .map(|last| event.tick - last)
            } else {
                None
            };
            if self.notice.keeps(&event, since) {
                self.kept.insert(event.id);
                worth.push(event.id);
            }
            self.latest.insert(event.key, (event.tick, event.id));
            self.events.insert(event.id, event);
        }
        if self.events.len() > self.sweep_at {
            self.let_go();
        }
        worth
    }

    /// The number of the event `at` refers to, if it is remembered.
    fn find(&self, at: EventRef) -> Option<u64> {
        self.latest
            .get(&at.key)
            .filter(|(tick, _)| *tick == at.tick)
            .map(|(_, id)| *id)
    }

    /// Let go of every event that neither is worth keeping, nor led to one that is, nor could yet
    /// lead to anything. It is done as events gather; ask for it to have it done now.
    pub fn let_go(&mut self) {
        // The most links still to be followed back from each event reached.
        let mut reach: HashMap<u64, u32> = HashMap::new();
        let mut next: Vec<(u64, u32)> = self
            .kept
            .iter()
            .copied()
            .chain(self.latest.values().map(|(_, id)| *id))
            .map(|id| (id, LINKS))
            .collect();
        while let Some((id, links)) = next.pop() {
            match reach.get(&id) {
                Some(already) if *already >= links => continue,
                _ => reach.insert(id, links),
            };
            if links == 0 {
                continue;
            }
            if let Some(event) = self.events.get(&id) {
                next.extend(event.because.iter().map(|b| (*b, links - 1)));
            }
        }
        self.events.retain(|id, _| reach.contains_key(id));
        self.sweep_at = self.events.len() + GATHER;
    }

    /// An event by its number, if it is still remembered.
    pub fn event(&self, id: u64) -> Option<&Event> {
        self.events.get(&id)
    }

    /// Every event kept, in order.
    pub fn kept(&self) -> impl Iterator<Item = &Event> + '_ {
        self.kept.iter().filter_map(|id| self.events.get(id))
    }

    /// The events an event followed from that are still remembered.
    pub fn because<'a>(&'a self, event: &'a Event) -> impl Iterator<Item = &'a Event> + 'a {
        event.because.iter().filter_map(|id| self.events.get(id))
    }

    /// How many events are remembered.
    pub fn len(&self) -> usize {
        self.events.len()
    }

    /// Whether nothing is remembered.
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }
}
