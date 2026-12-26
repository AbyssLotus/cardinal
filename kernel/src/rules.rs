//! Rules a world declares, as tables of whole numbers (Vol. IV Ch. 2 §2.2; Amendment A-54).
//!
//! Every tunable of a system lives in the world package, never in the engine (Vol. V Ch. 6), and a
//! missing one is an error, never a default. A domain states a group of them once, with
//! [`world_rules!`](crate::world_rules): a struct whose fields are the keys of one section of a
//! world file. The package service reads the section into a [`Table`] and asks the struct for
//! itself. A world that leaves the whole section out does without what it governs.

use std::collections::BTreeMap;

/// One section of a world file: each key's value, and the line it was written on.
pub type Table = BTreeMap<String, (i64, usize)>;

/// What is wrong with a section of rules.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RuleError {
    /// The line at fault; 0 when something is missing.
    pub line: usize,
    /// What is wrong, naming the rule.
    pub reason: String,
}

/// Take rule `key` of `section` out of `table`, or say that it is missing.
pub fn take(table: &mut Table, section: &str, key: &str) -> Result<i64, RuleError> {
    table
        .remove(key)
        .map(|(value, _)| value)
        .ok_or_else(|| RuleError {
            line: 0,
            reason: format!("missing required field {section}.{key}"),
        })
}

/// Say which rule left in `table` no one knows, if any is.
pub fn none_left(table: &Table, section: &str) -> Result<(), RuleError> {
    match table.iter().next() {
        None => Ok(()),
        Some((key, (_, line))) => Err(RuleError {
            line: *line,
            reason: format!("unknown rule {key:?} in [{section}]"),
        }),
    }
}

/// Declare a group of world rules: a struct of whole numbers, each documented, read from one
/// section of a world file. Every field must be there, and nothing else may be.
///
/// ```
/// kernel::world_rules! {
///     /// How long things are remembered.
///     pub struct Memory in "rules.memory" {
///         /// Days a thing unseen is remembered.
///         remember_days,
///     }
/// }
/// let mut table = kernel::rules::Table::new();
/// table.insert("remember_days".into(), (7, 1));
/// assert_eq!(Memory::from_table(table).unwrap().remember_days, 7);
/// assert!(Memory::from_table(Default::default()).is_err());
/// ```
#[macro_export]
macro_rules! world_rules {
    ($(#[$doc:meta])* pub struct $name:ident in $section:literal {
        $($(#[$field_doc:meta])* $field:ident,)*
    }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub struct $name {
            $($(#[$field_doc])* pub $field: i64,)*
        }

        impl $name {
            /// The section of a world file that declares these rules.
            pub const SECTION: &'static str = $section;

            /// These rules, from their section: every one of them, and nothing else.
            pub fn from_table(
                mut table: $crate::rules::Table,
            ) -> Result<Self, $crate::rules::RuleError> {
                let rules = Self {
                    $($field: $crate::rules::take(&mut table, $section, stringify!($field))?,)*
                };
                $crate::rules::none_left(&table, $section)?;
                Ok(rules)
            }
        }
    };
}
