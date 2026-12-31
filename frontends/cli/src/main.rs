//! # Cardinal CLI frontend
//!
//! A consumer at the frontend seam (Vol. V Ch. 1; Vol. V Ch. 10 §10.1). It loads a world
//! through the `packages` service and reads entitled streams from `observe`, submitting
//! validated actions through the front door -- it never reaches into the tick's interior
//! (Vol. V Ch. 10 §10.1: no sixth seam).
//!
//! It lets a world run with no one playing, and tells what happened and why (Amendment A-56).

use narrator::lines::Weight;
use narrator::{Narrator, Notable};
use observe::{Event, History};
use packages::{engine_version, load, parse_world, LoadedWorld};
use std::io::Write;
use std::process::ExitCode;

const USAGE: &str = "\
cardinal tell WORLD [options]        let the world run, and tell what happens
cardinal people WORLD [options]      what everyone is like, and who rules; and what they are taken for, after --days
cardinal why WORLD NUMBER [options]  let it run until that event, and tell what led to it

  --days N      how long to let it run (tell: 7; people: 0; why: 400 at most)
  --tick N      seconds of the world's time to a tick (the world's own, if not given)
  --seed N      the run's seed (1)
  --who NAME    only what concerns this person, place, or thing
  --all         everyday happenings too, not only what is worth telling
  --great       only what a town remembers: deaths, loves, fires
  --why         with each, what led to it
";

struct Options {
    days: Option<u64>,
    tick: Option<u64>,
    seed: u64,
    who: Option<String>,
    least: Weight,
    why: bool,
    plain: Vec<String>,
}

impl Options {
    fn parse(args: &[String]) -> Result<Self, String> {
        let mut o = Self {
            days: None,
            tick: None,
            seed: 1,
            who: None,
            least: Weight::Telling,
            why: false,
            plain: Vec::new(),
        };
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            let mut number = || -> Result<u64, String> {
                let v = args.next().ok_or(format!("{arg} needs a number"))?;
                v.parse().map_err(|_| format!("{arg} needs a number"))
            };
            match arg.as_str() {
                "--days" => o.days = Some(number()?),
                "--tick" => o.tick = Some(number()?.max(1)),
                "--seed" => o.seed = number()?,
                "--who" => o.who = Some(args.next().ok_or("--who needs a name")?.clone()),
                "--all" => o.least = Weight::Everyday,
                "--great" => o.least = Weight::Great,
                "--why" => o.why = true,
                other if other.starts_with("--") => return Err(format!("no option {other}")),
                _ => o.plain.push(arg.clone()),
            }
        }
        Ok(o)
    }
}

/// A world running with its history being told.
struct Run {
    world: LoadedWorld,
    narrator: Narrator,
    history: History<Notable>,
    names: packages::Names,
    package: packages::WorldPackage,
    seed: u64,
    ticks_a_day: u64,
    tick: u64,
}

impl Run {
    fn new(o: &Options) -> Result<Self, String> {
        let path = o.plain.first().ok_or("which world?")?;
        let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        let mut package = parse_world(&text).map_err(|e| format!("{path}: {e}"))?;
        if let Some(seconds) = o.tick {
            package.clock.tick_ms = seconds * 1000;
        }
        let world = load(&package, engine_version()).map_err(|e| format!("{path}: {e}"))?;
        let tick_ms = package.clock.tick_ms;
        let narrator = Narrator::new(package.names.clone(), tick_ms, world.store(), o.least);
        Ok(Self {
            history: narrator.history(),
            world,
            narrator,
            names: package.names.clone(),
            package,
            seed: o.seed,
            ticks_a_day: 86_400_000 / tick_ms.max(1),
            tick: 0,
        })
    }

    /// One tick; what happened in it worth telling.
    fn step(&mut self) -> Result<Vec<u64>, String> {
        self.tick += 1;
        let mut chronicle = Vec::new();
        self.world
            .tick(self.tick, self.seed, &mut chronicle)
            .map_err(|e| format!("tick {}: {e:?}", self.tick))?;
        self.narrator.learn(&chronicle);
        Ok(self.history.watch(&chronicle))
    }

    fn tell(&self, out: &mut impl Write, event: &Event, depth: usize) -> std::io::Result<()> {
        let said = self.narrator.say(event).unwrap_or_default();
        let when = self.narrator.when(event.tick);
        if depth == 0 {
            writeln!(out, "{when}  {said}  [{}]", event.id)
        } else {
            let indent = "  ".repeat(depth);
            writeln!(out, "    {indent}because {said} ({when}) [{}]", event.id)
        }
    }

    fn explain(&self, out: &mut impl Write, event: &Event, deep: usize) -> std::io::Result<()> {
        for (depth, id) in self.narrator.why(&self.history, event, deep) {
            if let Some(cause) = self.history.event(id) {
                self.tell(out, cause, depth)?;
            }
        }
        Ok(())
    }
}

fn tell(o: &Options) -> Result<(), String> {
    let mut run = Run::new(o)?;
    let who = match &o.who {
        Some(name) => Some(
            run.names
                .find(name)
                .ok_or(format!("no one called {name}"))?,
        ),
        None => None,
    };
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for _ in 0..o.days.unwrap_or(7) * run.ticks_a_day {
        for id in run.step()? {
            let Some(event) = run.history.event(id) else {
                continue;
            };
            let concerns = who.map_or(true, |w| {
                event.subject() == w || event.about() == Some(w) || event.names() == Some(w)
            });
            if !concerns {
                continue;
            }
            run.tell(&mut out, event, 0).map_err(|e| e.to_string())?;
            if o.why {
                run.explain(&mut out, event, 4).map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}

fn people(o: &Options) -> Result<(), String> {
    let mut run = Run::new(o)?;
    let before = packages::people::people(&run.package, run.world.store());
    for _ in 0..o.days.unwrap_or(0) * run.ticks_a_day {
        run.step()?;
    }
    let mut out = std::io::stdout().lock();
    let list = |words: &[String]| match words.is_empty() {
        true => "like anyone".to_string(),
        false => words.join(", "),
    };
    for now in packages::people::people(&run.package, run.world.store()) {
        let name = run.narrator.name(now.who);
        let mut line = format!("{name}: {}", list(&now.is));
        if let Some(was) = before.iter().find(|p| p.who == now.who && p.is != now.is) {
            line += &format!(" (was: {})", list(&was.is));
        }
        if !now.seems.is_empty() {
            line += &format!("; taken to be: {}", list(&now.seems));
        }
        writeln!(out, "{line}").map_err(|e| e.to_string())?;
    }
    for now in packages::people::towns(&run.package, run.world.store()) {
        let mut line = run.narrator.name(now.town);
        line += &match now.governed {
            Some(how) => format!(" ({how}), {} people", now.people),
            None => format!(", {} people", now.people),
        };
        if let Some(head) = now.head {
            line += &format!("; headed by {}", run.narrator.name(head));
        }
        if let Some(means) = now.means {
            line += &format!(", who stays {means}");
        }
        writeln!(out, "{line}").map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn why(o: &Options) -> Result<(), String> {
    let wanted: u64 = o
        .plain
        .get(1)
        .and_then(|n| n.parse().ok())
        .ok_or("which event? give its number, as `tell` prints it")?;
    let mut run = Run::new(o)?;
    let mut out = std::io::stdout().lock();
    for _ in 0..o.days.unwrap_or(400) * run.ticks_a_day {
        run.step()?;
        if let Some(event) = run.history.event(wanted) {
            run.tell(&mut out, event, 0).map_err(|e| e.to_string())?;
            return run.explain(&mut out, event, 12).map_err(|e| e.to_string());
        }
    }
    Err(format!("nothing numbered {wanted} happened"))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let done = match args.first().map(String::as_str) {
        Some("tell") => Options::parse(&args[1..]).and_then(|o| tell(&o)),
        Some("people") => Options::parse(&args[1..]).and_then(|o| people(&o)),
        Some("why") => Options::parse(&args[1..]).and_then(|o| why(&o)),
        _ => {
            print!("{USAGE}");
            return ExitCode::SUCCESS;
        }
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{problem}\n\n{USAGE}");
            ExitCode::FAILURE
        }
    }
}
