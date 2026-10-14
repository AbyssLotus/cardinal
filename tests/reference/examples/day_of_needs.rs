//! A day of needs: Ashford left to itself for one day at minute ticks, ten people's needs sampled
//! every half hour, printed as JSON — each person's hunger, fatigue, how far below the cold line
//! their body is, any longing or craving, their health, where they are, and what they chose and
//! why (Amendment A-51's parts). Meals eaten between samples are listed with the minute.
//!
//! ```text
//! cargo run --release -p reference --example day_of_needs > day.json
//! ```

use kernel::fact::FactKey;
use kernel::system::CommittedView;
use kernel::value::Value;
use minds::schema::{GOAL, PARTS, REASON, RESTING, SCORE};
use physical::schema::{CONSUMED, MADE_OF};
use reference::{e, with_tick_seconds, City};

/// Who is watched: a household, its neighbours, and the trades.
const PEOPLE: [(u64, &str); 10] = [
    (2001, "Alice"),
    (2002, "Bob"),
    (2003, "Carol"),
    (2005, "Erin"),
    (2013, "Finn"),
    (2014, "Gwen"),
    (2015, "The steward"),
    (2062, "The miller"),
    (2080, "Jory"),
    (2081, "Kit"),
];

fn main() {
    let mut pkg = with_tick_seconds(60);
    pkg.physical_rules.temperature_variability_centi_c = 0;
    let cold_line = pkg.minds_rules.map_or(2300, |r| r.cold_below_centi_c);
    let mut city = City::from(pkg);
    let mut samples: Vec<String> = Vec::new();
    let mut meals: Vec<String> = Vec::new();
    let mut seen = 0;
    for minute in 0..=24 * 60u64 {
        if minute > 0 {
            city.run(1);
        }
        for c in &city.chronicle[seen..] {
            let who = c.subject().raw();
            if c.fact_type() != CONSUMED || !PEOPLE.iter().any(|(p, _)| *p == who) {
                continue;
            }
            if let Some(Value::Entity(t)) = city.read(who, CONSUMED) {
                let made: Vec<String> = city
                    .store()
                    .read_all(FactKey::new(t, MADE_OF))
                    .into_iter()
                    .filter_map(|m| match m.value {
                        Value::Entity(m) => Some(m.raw().to_string()),
                        _ => None,
                    })
                    .collect();
                meals.push(format!(
                    "{{\"who\":{who},\"minute\":{minute},\"made_of\":[{}]}}",
                    made.join(",")
                ));
            }
        }
        seen = city.chronicle.len();
        if minute % 30 != 0 {
            continue;
        }
        for (who, _) in PEOPLE {
            let int = |fact| city.int(who, fact);
            let body = int(living::schema::BODY_HEAT).unwrap_or(cold_line);
            let needs: Vec<String> = city
                .store()
                .read_about(e(who), living::schema::NEED)
                .into_iter()
                .filter_map(|(about, f)| Some(format!("[{},{}]", about.raw(), f.value.as_int()?)))
                .collect();
            let parts: Vec<String> = city
                .store()
                .read_all(FactKey::new(e(who), PARTS))
                .into_iter()
                .filter_map(|f| f.value.as_vec3().map(|[r, p, _]| format!("[{r},{p}]")))
                .collect();
            let goal = match city.read(who, GOAL) {
                Some(Value::Entity(g)) => g.raw().to_string(),
                _ => "null".into(),
            };
            let opt = |v: Option<i64>| v.map_or("null".to_string(), |v| v.to_string());
            samples.push(format!(
                "{{\"who\":{who},\"minute\":{minute},\"hunger\":{},\"fatigue\":{},\"body\":{body},\
                 \"cold\":{},\"health\":{},\"room\":{},\"resting\":{},\"goal\":{goal},\
                 \"reason\":{},\"score\":{},\"parts\":[{}],\"needs\":[{}]}}",
                opt(int(living::schema::HUNGER)),
                opt(int(living::schema::FATIGUE)),
                (cold_line - body).max(0),
                opt(int(living::schema::HEALTH)),
                city.room_of(who),
                city.read(who, RESTING) == Some(Value::Bool(true)),
                opt(int(REASON)),
                opt(int(SCORE)),
                parts.join(","),
                needs.join(","),
            ));
        }
    }
    let people: Vec<String> = PEOPLE
        .iter()
        .map(|(id, name)| format!("{{\"id\":{id},\"name\":\"{name}\"}}"))
        .collect();
    println!(
        "{{\"cold_line\":{cold_line},\"people\":[{}],\"samples\":[{}],\"meals\":[{}]}}",
        people.join(","),
        samples.join(","),
        meals.join(",")
    );
}
