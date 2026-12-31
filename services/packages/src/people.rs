//! What the people of a world are like, in its own words (Amendment A-122): for whoever writes a world,
//! or watches one. And how its towns are ruled, and by whom (Amendment A-129).

use crate::model::WorldPackage;
use information::schema::IMPRESSION;
use kernel::fact::FactKey;
use kernel::identity::EntityId;
use kernel::store::RealityStore;
use kernel::value::Value;
use minds::politics::{DRIFT, FAVOUR, FEAR, JUSTICE};
use minds::schema::{MEANS, MOTIVE, ORDINARY, STYLE, TEMPERAMENT};
use minds::traits::{called, OF_STYLE};
use society::schema::{GOVERNMENT, HEAD, MEMBER};
use std::collections::BTreeMap;

/// Someone, and what they are called.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Person {
    /// Who.
    pub who: EntityId,
    /// What they are, the most marked first, as [`word`] puts it.
    pub is: Vec<String>,
    /// What those who have any idea of them take them to be, between them.
    pub seems: Vec<String>,
}

/// A town, and how it is ruled.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Town {
    /// Which.
    pub town: EntityId,
    /// How many are of it.
    pub people: usize,
    /// Who heads it, if anyone.
    pub head: Option<EntityId>,
    /// What the world calls the way it is governed; if it has a name for it.
    pub governed: Option<String>,
    /// How its head goes about staying one (Amendment A-131), if they do.
    pub means: Option<&'static str>,
}

/// Every town of `package`, as it is in `store`.
pub fn towns(package: &WorldPackage, store: &dyn RealityStore) -> Vec<Town> {
    let read = |of, fact| store.read(FactKey::new(of, fact)).map(|f| f.value);
    let town = |id: u64| {
        let town = EntityId::from_raw(id);
        let head = match read(town, HEAD) {
            Some(Value::Entity(who)) => Some(who),
            _ => None,
        };
        let how = read(town, GOVERNMENT).and_then(|v| v.as_vec3());
        let named = package.governments.iter().find(|(_, g)| Some(*g) == how);
        let means = head
            .and_then(|h| read(h, MEANS)?.as_int())
            .and_then(|m| match m {
                FEAR => Some("by being feared"),
                FAVOUR => Some("by favours"),
                JUSTICE => Some("by doing right by people"),
                DRIFT => Some("by putting things off"),
                _ => None,
            });
        let of_it = |who: &EntityId| read(*who, MEMBER) == Some(Value::Entity(town));
        Town {
            town,
            people: store
                .entities_with(MEMBER)
                .iter()
                .filter(|w| of_it(w))
                .count(),
            head,
            governed: named.map(|(name, _)| name.replace('_', " ")),
            means,
        }
    };
    package.towns.iter().map(|(id, _)| town(*id)).collect()
}

/// `name`, as people say it, of someone who is `much` that, in percent.
pub fn word(name: &str, much: i64) -> String {
    let name = name.replace('_', " ");
    let thing = name.starts_with("a ");
    match much {
        i64::MIN..=79 if thing => format!("a bit of {name}"),
        130.. if thing => format!("very much {name}"),
        i64::MIN..=79 => format!("a little {name}"),
        130.. => format!("very {name}"),
        _ => name,
    }
}

/// Everyone in `store`, by the names `package` has for what people are like.
pub fn people(package: &WorldPackage, store: &dyn RealityStore) -> Vec<Person> {
    let minds = store.entities_with(TEMPERAMENT);
    let words = |dial: &dyn Fn(i64) -> i64| -> Vec<String> {
        let found = called(&package.traits, dial).into_iter();
        found.map(|(t, much)| word(&t.name, much)).collect()
    };
    let person = |who: &EntityId| {
        let read = |fact, code| {
            let dials = store.read_all(FactKey::new(*who, fact)).into_iter();
            let mut dials = dials.filter_map(|f| f.value.as_vec3());
            dials
                .find(|[w, _, _]| *w == code)
                .map_or(ORDINARY, |[_, dial, _]| dial)
        };
        // Each dial as they take it to stand, those who have any idea of it.
        let mut ideas: BTreeMap<i64, (i64, i64)> = BTreeMap::new();
        for other in &minds {
            for f in store.read_all(FactKey::pair(*other, IMPRESSION, *who)) {
                if let Some([which, dial, _]) = f.value.as_vec3() {
                    let sum = ideas.entry(which).or_default();
                    *sum = (sum.0 + dial, sum.1 + 1);
                }
            }
        }
        Person {
            who: *who,
            is: words(&|which| match which >= OF_STYLE {
                true => read(STYLE, which - OF_STYLE),
                false => read(MOTIVE, which),
            }),
            seems: words(&|which| ideas.get(&which).map_or(ORDINARY, |(sum, of)| sum / of)),
        }
    };
    minds.iter().map(person).collect()
}
