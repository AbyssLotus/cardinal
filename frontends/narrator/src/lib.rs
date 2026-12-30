//! # Narrator frontend -- Vol. V Ch. 9
//!
//! Describes committed reality; it never computes it. The narrator consumes entitled
//! observation streams and turns committed state into prose -- and a full tick runs with it
//! DISABLED (Vol. V Ch. 9 §9.5.2). LLM output is never a dependency of state computation.
//!
//! This is the plain renderer of §9.1 (Amendment A-56): each kind of event has a sentence, written
//! down in [`lines`], and the names in it are the world's own. The same world tells the same
//! chronicle, word for word.

pub mod lines;

use kernel::events::ChronicleEntry;
use kernel::fact::{FactKey, FactType};
use kernel::identity::EntityId;
use kernel::proposal::Change;
use kernel::store::RealityStore;
use kernel::value::Value;
use lines::{Line, Weight, DEEDS, IGNORED, LINES};
use observe::{Event, History, Notice};
use packages::Names;
use std::collections::{BTreeMap, BTreeSet, HashMap};

const MADE_OF: FactType = FactType::new("physical.material.made_of");
const TALE_KIND: FactType = FactType::new("info.tale.kind");
const TALE_BY: FactType = FactType::new("info.tale.by");
const TALE_TO: FactType = FactType::new("info.tale.to");
const TALE_OF: FactType = FactType::new("info.tale.of");
const BIRTH: FactType = FactType::new("living.birth");
const PIT: FactType = FactType::new("physical.space.pit");

/// The line for each fact and cause.
#[derive(Clone, Debug)]
pub struct Notable {
    lines: HashMap<(&'static str, &'static str), &'static Line>,
    ignored: BTreeSet<&'static str>,
    least: Weight,
    day_ticks: u64,
}

impl Notable {
    /// Keep events whose lines weigh at least `least`, on a clock of `day_ticks` ticks a day.
    pub fn new(least: Weight, day_ticks: u64) -> Self {
        Self {
            day_ticks,
            lines: LINES.iter().map(|l| ((l.fact, l.cause), l)).collect(),
            ignored: IGNORED.iter().copied().collect(),
            least,
        }
    }

    /// The line for an event, if there is one. A deed is told when it is done, and not again when
    /// the last who knew of it has forgotten it (Amendment A-68).
    pub fn line(&self, event: &Event) -> Option<&'static Line> {
        if event.key.fact_type == TALE_KIND && event.change == Change::Retire {
            return None;
        }
        let fact = event.key.fact_type.name();
        self.lines
            .get(&(fact, event.cause))
            .or_else(|| self.lines.get(&(fact, "")))
            .copied()
    }
}

impl Notice for Notable {
    fn ignores(&self, fact: FactType) -> bool {
        self.ignored.contains(fact.name())
    }
    fn goes_on(&self, event: &Event) -> bool {
        self.line(event).is_some_and(|l| l.once)
    }
    fn keeps(&self, event: &Event, since: Option<u64>) -> bool {
        let Some(line) = self.line(event) else {
            return false;
        };
        // The same thing going on is told once, when it begins; it is over when a day has gone by
        // without it.
        let going_on = since.is_some_and(|ticks| ticks < self.day_ticks);
        // What two hold between them is told of the first.
        let told = line.mutual && event.about().is_some_and(|a| a < event.subject());
        line.weight >= self.least && !going_on && !told
    }
}

/// What a tale says.
#[derive(Clone, Copy, Default, Debug)]
struct Tale {
    kind: i64,
    by: Option<EntityId>,
    to: Option<EntityId>,
    of: Option<EntityId>,
}

/// Tells what happens in a world, and why.
#[derive(Debug)]
pub struct Narrator {
    names: Names,
    /// What each thing is made of, remembered past its end.
    made_of: BTreeMap<EntityId, EntityId>,
    pits: BTreeSet<EntityId>,
    /// What each tale says, remembered past its end (Amendment A-59): kind, by, to, of.
    tales: BTreeMap<EntityId, Tale>,
    notable: Notable,
    tick_ms: u64,
}

/// `thing`, said to be `whose`: "Bob's lamp" of "the lamp"; and what is already called someone's, as
/// it is.
fn theirs(whose: &str, thing: &str) -> String {
    if thing.contains("'s ") {
        return thing.to_string();
    }
    let bare = ["the ", "an ", "a "]
        .iter()
        .find_map(|article| thing.strip_prefix(article))
        .unwrap_or(thing);
    format!("{whose}'s {bare}")
}

impl Narrator {
    /// A narrator of the world whose `names` these are, on a clock of `tick_ms`, as it stands.
    pub fn new(names: Names, tick_ms: u64, store: &dyn RealityStore, least: Weight) -> Self {
        let mut made_of = BTreeMap::new();
        for thing in store.entities_with(MADE_OF) {
            if let Some(Value::Entity(m)) =
                store.read(FactKey::new(thing, MADE_OF)).map(|f| f.value)
            {
                made_of.insert(thing, m);
            }
        }
        Self {
            names,
            made_of,
            pits: BTreeSet::new(),
            tales: BTreeMap::new(),
            notable: Notable::new(least, 86_400_000 / tick_ms.max(1)),
            tick_ms,
        }
    }

    /// A history that keeps what this narrator has a line for.
    pub fn history(&self) -> History<Notable> {
        History::new(self.notable.clone())
    }

    /// Learn what came into the world this tick, to name it by.
    pub fn learn(&mut self, tick: &[ChronicleEntry]) {
        for entry in tick {
            if let (true, Change::Add(Value::Entity(m))) =
                (entry.fact_type() == MADE_OF, entry.change())
            {
                self.made_of.entry(entry.subject()).or_insert(m);
            }
            if let (true, Change::Set(Value::Entity(bore))) =
                (entry.fact_type() == BIRTH, entry.change())
            {
                self.names.christen(entry.subject(), bore);
            }
            if entry.fact_type() == PIT {
                self.pits.insert(entry.subject());
            }
            if let Change::Set(value) = entry.change() {
                let fact = entry.fact_type();
                if [TALE_KIND, TALE_BY, TALE_TO, TALE_OF].contains(&fact) {
                    let tale = self.tales.entry(entry.subject()).or_default();
                    match value {
                        Value::Int(kind) => tale.kind = kind,
                        Value::Entity(e) if fact == TALE_BY => tale.by = Some(e),
                        Value::Entity(e) if fact == TALE_TO => tale.to = Some(e),
                        Value::Entity(e) => tale.of = Some(e),
                        Value::Bool(_) | Value::Vec3(_) => {}
                    }
                }
            }
        }
    }

    /// What `who` is called: their name; or, for a thing no one named, what it is made of.
    pub fn name(&self, who: EntityId) -> String {
        if let Some(name) = self.names.of(who) {
            return name.to_string();
        }
        if self.pits.contains(&who) {
            return "a pit".to_string();
        }
        if let Some(tale) = self.tales.get(&who) {
            return self.tell(tale);
        }
        self.made_of
            .get(&who)
            .and_then(|m| self.names.piece(*m))
            .unwrap_or_else(|| format!("#{}", who.raw()))
    }

    /// What a tale says (Amendment A-59).
    fn tell(&self, tale: &Tale) -> String {
        let name = |e: Option<EntityId>| e.map_or("someone".to_string(), |e| self.name(e));
        let (by, to) = (name(tale.by), name(tale.to));
        let theirs = match tale.of {
            Some(of) => theirs(&to, &self.name(of)),
            None => format!("something of {to}'s"),
        };
        match DEEDS.iter().find(|(kind, _)| *kind == tale.kind) {
            Some((_, say)) => say
                .replace("{by}", &by)
                .replace("{to}", &to)
                .replace("{theirs}", &theirs),
            None => format!("{by} did something to {to}"),
        }
    }

    /// When a tick is: the day, from one, and the hour.
    pub fn when(&self, tick: u64) -> String {
        let minutes = tick * self.tick_ms / 60_000;
        format!(
            "day {}, {:02}:{:02}",
            minutes / 1440 + 1,
            minutes / 60 % 24,
            minutes % 60
        )
    }

    /// The sentence for an event, if there is one.
    pub fn say(&self, event: &Event) -> Option<String> {
        Some(self.fill(self.notable.line(event)?.say, event))
    }

    /// How much an event weighs, if it has a line.
    pub fn weight(&self, event: &Event) -> Option<Weight> {
        self.notable.line(event).map(|l| l.weight)
    }

    fn fill(&self, say: &str, event: &Event) -> String {
        let mut out = say.replace("{s}", &self.name(event.subject()));
        if out.contains("{a}") {
            let about = event.about().map_or("something".into(), |a| self.name(a));
            out = out.replace("{a}", &about);
        }
        if out.contains("{v}") {
            let value = match event.change {
                Change::Remove(Value::Entity(e)) => self.name(e),
                _ => event.names().map_or("something".into(), |v| self.name(v)),
            };
            out = out.replace("{v}", &value);
        }
        if out.contains("{m}") {
            let cm = event.value.and_then(|v| v.as_int()).unwrap_or(0);
            out = out.replace("{m}", &format!("{}.{} m", cm / 100, cm % 100 / 10));
        }
        out
    }

    /// Why an event happened: the events it followed from that can be told, nearest first, each
    /// with how many tellings back it is. What cannot be told is passed over, and what it followed
    /// from told instead.
    pub fn why(&self, history: &History<Notable>, event: &Event, deep: usize) -> Vec<(usize, u64)> {
        let mut told = Vec::new();
        let mut seen: BTreeSet<u64> = BTreeSet::from([event.id]);
        self.trace(history, event, 1, deep, &mut seen, &mut told);
        told
    }

    fn trace(
        &self,
        history: &History<Notable>,
        event: &Event,
        depth: usize,
        deep: usize,
        seen: &mut BTreeSet<u64>,
        told: &mut Vec<(usize, u64)>,
    ) {
        if depth > deep {
            return;
        }
        for cause in history.because(event) {
            if !seen.insert(cause.id) {
                continue;
            }
            let next = if self.notable.line(cause).is_some() {
                told.push((depth, cause.id));
                depth + 1
            } else {
                depth
            };
            self.trace(history, cause, next, deep, seen, told);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_deed_forgotten_is_not_told_as_if_done_again() {
        let notable = Notable::new(Weight::Telling, 288);
        let of = |cause, change| Event {
            id: 1,
            tick: 1,
            key: FactKey::new(EntityId::from_raw(1), TALE_KIND),
            cause,
            change,
            value: None,
            because: Vec::new(),
        };
        let done = of("witnessed", Change::Set(Value::Int(1)));
        assert!(notable.line(&done).is_some());
        assert!(notable.line(&of("forgotten", Change::Retire)).is_none());
    }

    #[test]
    fn whose_a_thing_is_reads_as_one_would_say_it() {
        assert_eq!(theirs("Bob", "the lamp"), "Bob's lamp");
        assert_eq!(theirs("Erin", "a piece of glass"), "Erin's piece of glass");
        assert_eq!(theirs("Nell", "an apple"), "Nell's apple");
        assert_eq!(theirs("Jory", "Jory's pick"), "Jory's pick");
    }
}
