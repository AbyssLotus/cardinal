//! What a world calls its people, places, and things (Amendment A-56).
//!
//! Names are for whoever reads the world: no system reads them, and no fact holds them, so nothing
//! that happens can depend on what anyone is called.

use kernel::identity::EntityId;
use std::collections::BTreeMap;

/// The names a world gives.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Names {
    names: BTreeMap<u64, String>,
    /// What one piece of a material is called: a loaf of bread, a lump of clay.
    pieces: BTreeMap<u64, String>,
    /// Names nobody has yet, for whoever is born.
    spare: Vec<String>,
}

impl Names {
    /// What the world names, what it calls `pieces` of its materials, and names from its lists for
    /// the `residents` it does not name: `(resident, home)`, each given the next name of `given` no one named has, and each home the next of
    /// `family`.
    pub fn new(
        names: BTreeMap<u64, String>,
        pieces: BTreeMap<u64, String>,
        given: &[String],
        family: &[String],
        residents: &[(u64, u64)],
    ) -> Self {
        let mut names = names;
        let taken: Vec<String> = names
            .values()
            .filter_map(|n| n.split_whitespace().next().map(str::to_string))
            .collect();
        let mut free = given.iter().filter(|g| !taken.contains(g));
        let mut families: BTreeMap<u64, &String> = BTreeMap::new();
        let mut next = family.iter();
        for (resident, home) in residents {
            if names.contains_key(resident) {
                continue;
            }
            if !families.contains_key(home) {
                if let Some(name) = next.next() {
                    families.insert(*home, name);
                }
            }
            let Some(given) = free.next() else {
                break;
            };
            let full = match families.get(home) {
                Some(family) => format!("{given} {family}"),
                None => given.clone(),
            };
            names.insert(*resident, full);
        }
        let spare = free.cloned().collect();
        Self {
            names,
            pieces,
            spare,
        }
    }

    /// Name `child`, born to `parent`: the next name nobody has, and its parent's family's, if they have
    /// one (Amendment A-118).
    pub fn christen(&mut self, child: EntityId, parent: EntityId) {
        if self.spare.is_empty() || self.names.contains_key(&child.raw()) {
            return;
        }
        let given = self.spare.remove(0);
        let family = self.of(parent).and_then(|n| n.split_once(' '));
        let full = match family {
            Some((_, family)) => format!("{given} {family}"),
            None => given,
        };
        self.names.insert(child.raw(), full);
    }

    /// What the world calls `who`, if it calls them anything.
    pub fn of(&self, who: EntityId) -> Option<&str> {
        self.names.get(&who.raw()).map(String::as_str)
    }

    /// What one piece of `material` is called: as the world says, or its name with an article.
    pub fn piece(&self, material: EntityId) -> Option<String> {
        if let Some(piece) = self.pieces.get(&material.raw()) {
            return Some(piece.clone());
        }
        let name = self.of(material)?;
        let an = name.starts_with(['a', 'e', 'i', 'o', 'u']);
        Some(format!("{} {name}", if an { "an" } else { "a" }))
    }

    /// The one called `name`, or whose name starts with it, whatever its case.
    pub fn find(&self, name: &str) -> Option<EntityId> {
        let name = name.to_lowercase();
        let whole = self.names.iter().find(|(_, n)| n.to_lowercase() == name);
        whole
            .or_else(|| {
                self.names
                    .iter()
                    .find(|(_, n)| n.to_lowercase().split_whitespace().any(|word| word == name))
            })
            .map(|(id, _)| EntityId::from_raw(*id))
    }
}
