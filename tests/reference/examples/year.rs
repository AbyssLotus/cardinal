//! Ashford left to itself: how long it takes to run, and what its reality comes to hold
//! (Amendments A-53, A-54).
//!
//! `DAYS` sets how long it runs (default 7) and `SECONDS` caps it on the clock (default 60);
//! `TICK_SECONDS` is its clock (default 60). It prints a line a day — the time taken, and how many facts there are — and at the end what each
//! system cost and what the facts are of, most first.
//!
//! `cargo run --release -p reference --example year`

use kernel::store::RealityStore;
use reference::{with_tick_seconds, City};
use std::time::Instant;

fn env(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

fn main() {
    let (days, seconds) = (env("DAYS", 7), env("SECONDS", 60));
    let tick_seconds = env("TICK_SECONDS", 60);
    let mut city = City::from(with_tick_seconds(tick_seconds));
    let per_day = 86_400 / tick_seconds;
    let began = Instant::now();
    println!("{:>5} {:>9} {:>9}", "day", "ms/tick", "facts");
    let mut before = city.store().census();
    let start = before.clone();
    let mut spent: std::collections::BTreeMap<&str, (u128, usize)> = Default::default();
    let mut ran = 0u64;
    'days: for day in 1..=days {
        let t = Instant::now();
        for _ in 0..per_day {
            city.chronicle.clear();
            city.run(1);
            for m in city.meters() {
                let spent = spent.entry(m.system.name()).or_insert((0, 0));
                spent.0 += m.nanos;
                spent.1 += m.proposals;
            }
            ran += 1;
            if began.elapsed().as_secs() >= seconds {
                println!("stopped on the clock during day {day}");
                break 'days;
            }
        }
        println!(
            "{day:>5} {:>9.3} {:>9}",
            t.elapsed().as_secs_f64() * 1e3 / per_day as f64,
            city.store().len()
        );
        before = city.store().census();
    }
    let mut rows: Vec<_> = spent.into_iter().collect();
    rows.sort_by_key(|(_, (nanos, _))| std::cmp::Reverse(*nanos));
    for (name, (nanos, proposals)) in rows.iter().take(14) {
        println!(
            "{:>9.3} ms/tick {:>7.2} proposals/tick  {name}",
            *nanos as f64 / 1e6 / ran as f64,
            *proposals as f64 / ran as f64
        );
    }
    if std::env::var("HASH").is_ok() {
        println!("state {:?}", city.store().state_hash());
    }
    println!("{:>9} {:>9}  fact", "at first", "at last");
    for (name, n) in before.iter().take(24) {
        let first = start.iter().find(|(s, _)| s == name).map_or(0, |(_, n)| *n);
        println!("{first:>9} {n:>9}  {name}");
    }
}
