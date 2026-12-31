//! # Culture domain -- Vol. III Ch. 6
//!
//! Owns (Appendix A): values, norms, customs, language, lore, transmission. First, customs (Amendment
//! A-134): what people hold is done, and is not done, and when.
//!
//! Must be cleanly absent when disabled (Vol. IV Ch. 2 selection): worlds that switch
//! this domain off carry no trace of it -- Pelagia is watching (Vol. IV Ch. 8 §8.3).
//!
//! **Domains never import domains** (Vol. V Ch. 1 §1.1, rule 2). This crate depends on
//! `kernel` and nothing else in the workspace; cross-domain effect happens through
//! committed proposals and events, never direct calls (Vol. III Ch. 12 §12.1).
//!
//! A custom is a kind of deed, an occasion, and how strongly it is held: that nobody is struck when the
//! town is gathered, that whoever is not from here is fed. There is no list of them. Whatever people do,
//! at whatever time, may come to be something that is done, or is not.

use kernel::domain::{Domain, ResolveError, Resolved, ValidationError};
use kernel::fact::{Cardinality, FactType};
use kernel::proposal::Change;
use kernel::system::System;
use kernel::time::SimClock;
use kernel::value::Value;

pub mod names;
pub mod passing;

/// Fact-type declarations owned by the Culture domain (Appendix A).
pub mod schema {
    use kernel::fact::FactType;

    /// What someone holds to (Amendment A-134), a set of `[deed, occasion, how strongly]`: below nothing,
    /// that it is not done; above, that it does one credit; in hundredths of a percent. The deeds are
    /// those tales tell of, and the occasions those in [`crate::OCCASIONS`].
    pub const KEEPS: FactType = FactType::new("culture.keeps");

    /// What a town holds to (Amendment A-135), for enough of its people do: a set of `[deed, occasion, -1 or
    /// 1]`, as [`KEEPS`] is.
    pub const CUSTOM: FactType = FactType::new("culture.custom");

    /// Every fact type this domain owns.
    pub const OWNED: &[FactType] = &[KEEPS, CUSTOM, NAME];

    /// What a town knows someone for (Amendment A-136; a fact about a pair: the town, and them): `[how much it
    /// is for them, or against, in hundredths of a percent, what deed most of all, how many knew of it]`.
    pub const NAME: FactType = FactType::new("culture.name");

    /// The town someone is of — **Society's**.
    pub const MEMBER: FactType = FactType::new("society.member_of");
    /// Whether one lives — **Living's**.
    pub const HEALTH: FactType = FactType::new("living.vital.health");
    /// How far one is from grown — **Living's**.
    pub const YOUTH: FactType = FactType::new("living.vital.youth");
    /// Whose child one is — **Living's**.
    pub const PARENT: FactType = FactType::new("living.parent");
    /// What one is moved by — **Minds'**.
    pub const MOTIVE: FactType = FactType::new("mind.motive");
    /// How fond one is of another — **Information's**.
    pub const AFFECTION: FactType = FactType::new("info.affection");
    /// A tale one believes — **Information's**.
    pub const TALE: FactType = FactType::new("info.belief.tale");
    /// What was done, in a tale — **Information's**.
    pub const TALE_KIND: FactType = FactType::new("info.tale.kind");
    /// To whom — **Information's**.
    pub const TALE_TO: FactType = FactType::new("info.tale.to");
    /// Who did it — **Information's**.
    pub const TALE_BY: FactType = FactType::new("info.tale.by");
    /// What it was done amid — **Information's**.
    pub const TALE_AMID: FactType = FactType::new("info.tale.amid");
}

/// At any time.
pub const ALWAYS: i64 = 0;
/// Where a town is gathered, while it is.
pub const GATHERED: i64 = 1;
/// To someone who is not of the town it is done in.
pub const GUEST: i64 = 2;
/// While the town it is done in mourns.
pub const MOURNING: i64 = 4;
/// To one's own kin, or whom one is married to.
pub const KINDRED: i64 = 8;

/// What a world calls each occasion.
pub const OCCASIONS: &[(&str, i64)] = &[
    ("always", ALWAYS),
    ("gathered", GATHERED),
    ("guest", GUEST),
    ("mourning", MOURNING),
    ("kin", KINDRED),
];

/// To make merry, when a town comes together for anything but its dead: no deed that is told of, but one
/// may hold that it is not done.
pub const FEASTED: i64 = 100;

const STRUCK: i64 = 3;
/// A tale of having killed someone: there are no customs about it but those about blows.
pub const KILLED: i64 = 7;

/// A tale of someone cast out of a town, by its head: what is known of whom it was done to.
pub const CAST_OUT: i64 = 14;

/// What tales tell of that one may come to be known for (Amendment A-136): theft, gifts, blows, mending,
/// fires, breakage, killing, a broken word, a threat, a lie, extortion, comfort, a word kept, a confidence
/// betrayed, unfaithfulness, having been cast out, and tending the sick.
pub const RENOWNED: &[i64] = &[
    1, 2, 3, 4, 5, 6, 7, CAST_OUT, 15, 22, 23, 25, 27, 28, 29, 35, 36,
];

/// What a world calls each deed there may be a custom about.
pub const DEEDS: &[(&str, i64)] = &[
    ("took", 1),
    ("gave", 2),
    ("struck", 3),
    ("burned", 5),
    ("broke", 6),
    ("reproached", 9),
    ("refused", 12),
    ("insulted", 18),
    ("threatened", 22),
    ("extorted", 25),
    ("courted", 32),
    ("feasted", FEASTED),
];

/// What a world configures the domain with.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CultureConfig {
    /// The world's clock.
    pub clock: SimClock,
    /// How customs pass from one to another (Amendment A-135), if they do.
    pub passing: Option<passing::PassingRules>,
    /// What each kind of tale there may be a custom about is worth: `(the kind of tale, its worth)`.
    pub worth: Vec<(i64, i64)>,
    /// What it takes to have a name in a town (Amendment A-136), if anyone has one.
    pub names: Option<names::NameRules>,
    /// What each kind of deed one may be known for is worth.
    pub renown: Vec<(i64, i64)>,
}

/// The Culture domain, plugged into the kernel as the owner of what people hold to.
pub struct CultureDomain {
    config: CultureConfig,
}

impl CultureDomain {
    /// Configure the domain.
    pub const fn new(config: CultureConfig) -> Self {
        Self { config }
    }
}

impl Domain for CultureDomain {
    fn name(&self) -> &'static str {
        "culture"
    }
    fn owns(&self, fact_type: FactType) -> bool {
        schema::OWNED.contains(&fact_type)
    }
    fn cardinality(&self, fact_type: FactType) -> Cardinality {
        match fact_type == schema::NAME {
            true => Cardinality::One,
            false => Cardinality::Many,
        }
    }
    fn systems(&self) -> Vec<Box<dyn System>> {
        let c = &self.config;
        let mut systems: Vec<Box<dyn System>> = Vec::new();
        if let Some(rules) = c.names {
            let names = names::Names::new(c.clock, rules, c.renown.clone());
            systems.push(Box::new(names));
        }
        let Some(rules) = c.passing else {
            return systems;
        };
        // To kill someone is to have struck them, and worse.
        let deed = |kind| if kind == KILLED { STRUCK } else { kind };
        let worth = c.worth.iter();
        let worth = worth.map(|&(kind, worth)| (kind, deed(kind), worth));
        systems.push(Box::new(passing::Passing::new(
            c.clock,
            rules,
            worth.collect(),
        )));
        systems
    }
    fn compose(
        &self,
        _: FactType,
        _: Option<Value>,
        changes: &[Change],
    ) -> Result<Resolved, ResolveError> {
        match changes {
            [Change::Set(name)] if name.as_vec3().is_some() => Ok(Resolved::Write(*name)),
            [Change::Tombstone] => Ok(Resolved::Tombstone),
            _ => Err(ResolveError::new("someone has one name in a town")),
        }
    }
    fn validate_many(&self, _: FactType, values: &[Value]) -> Result<(), ValidationError> {
        let mut held: Vec<[i64; 2]> = Vec::new();
        for value in values {
            let Some([deed, when, _]) = value.as_vec3() else {
                return Err(ValidationError::new(
                    "a custom is a deed, when, and how much",
                ));
            };
            if held.contains(&[deed, when]) {
                return Err(ValidationError::new(
                    "one holds one thing of a deed at a time",
                ));
            }
            held.push([deed, when]);
        }
        Ok(())
    }
}
