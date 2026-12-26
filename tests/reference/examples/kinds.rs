//! What happens in Ashford left to itself, by kind: how many times each fact changed for each cause.
//! The rare kinds are the ones worth telling (Amendment A-56).
//!
//! `DAYS` (default 10), `TICK_SECONDS` (default 300).
//!
//! `cargo run --release -p reference --example kinds`

use reference::{with_tick_seconds, City};
use std::collections::BTreeMap;

fn main() {
    let env = |name: &str, default: u64| {
        std::env::var(name)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    };
    let (days, tick) = (env("DAYS", 10), env("TICK_SECONDS", 300));
    let mut city = City::from(with_tick_seconds(tick));
    let mut kinds: BTreeMap<(&str, &str), u64> = BTreeMap::new();
    for _ in 0..days * 86_400 / tick {
        city.chronicle.clear();
        city.run(1);
        for c in &city.chronicle {
            *kinds
                .entry((c.fact_type().name(), c.cause().event()))
                .or_insert(0) += 1;
        }
    }
    let mut rows: Vec<_> = kinds.into_iter().collect();
    rows.sort_by_key(|(k, n)| (*n, *k));
    for ((fact, cause), n) in rows {
        println!("{n:>9}  {fact}  {cause}");
    }
}
