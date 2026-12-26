//! Evaluating one system on many cores (Vol. V Ch. 5 §5.1; Vol. V Ch. 4, Door 5; Amendment A-53).
//!
//! A system that treats each of its subjects apart — what one body sees, what one mind decides —
//! says so through [`System::per_entity`]. The kernel then splits the subjects into runs, evaluates
//! each run against the same committed view on whichever core is free, and joins what they proposed
//! in the order of the subjects. Nothing about the answer depends on how many cores there were:
//! every run reads the same committed tick, writes nothing, and lands in its own place.
//!
//! How many workers there are is a fact about the machine, not the world: it is kept outside
//! reality, and no system can read it.

use crate::fact::FactType;
use crate::proposal::Proposal;
use crate::system::{CommittedView, ScopedView, System, TickContext};
use std::sync::atomic::{AtomicUsize, Ordering};

/// How many workers evaluate a sharded system; 0 until first asked, then the machine's cores, at
/// most [`MOST_WORKERS`].
static WORKERS: AtomicUsize = AtomicUsize::new(0);
/// Past this many the runs grow too short to share what they work out.
const MOST_WORKERS: usize = 16;
/// At most this many runs. A run is a stretch of the subjects themselves — so many, in their order —
/// never what a worker happened to grab, so how the work is split is the same on every machine
/// (Vol. V Ch. 5 §5.1); and there are enough of them that one slow run, a crowd, leaves no worker
/// waiting.
const MOST_RUNS: usize = 48;

/// Evaluate sharded systems on `n` workers from now on (1: on the calling thread alone). A setting
/// of the machine: reality is the same, to the bit, whatever it is.
pub fn set_workers(n: usize) {
    WORKERS.store(n.clamp(1, MOST_WORKERS), Ordering::Relaxed);
}

/// How many workers evaluate sharded systems: as set, or `CARDINAL_WORKERS`, or the machine's cores.
pub fn workers() -> usize {
    let set = WORKERS.load(Ordering::Relaxed);
    if set > 0 {
        return set;
    }
    let n = std::env::var("CARDINAL_WORKERS")
        .ok()
        .and_then(|v| v.parse().ok())
        .or_else(|| std::thread::available_parallelism().ok().map(usize::from))
        .unwrap_or(1)
        .clamp(1, MOST_WORKERS);
    WORKERS.store(n, Ordering::Relaxed);
    n
}

/// What evaluating one system came to: what it proposed, and any way it broke its contract.
pub(crate) struct Evaluated {
    /// What it proposed, in the order it would have proposed it alone.
    pub proposals: Vec<Proposal>,
    /// The first fact type it read without declaring, if any.
    pub violation: Option<FactType>,
    /// Whether it asked for more new ids than it may take.
    pub exhausted: bool,
}

/// Evaluate `sys` against `view`, each run of subjects with a context from `context` — on several
/// workers if the system treats its subjects apart and there are enough of them.
pub(crate) fn evaluate(
    sys: &dyn System,
    view: &dyn CommittedView,
    context: &(dyn Fn() -> TickContext + Sync),
) -> Evaluated {
    let ctx = context();
    let reads = sys.reads();
    let scoped = ScopedView::new(view, reads);
    if let Some(apart) = sys.per_entity().filter(|_| workers() > 1) {
        let subjects = apart.subjects(&scoped, &ctx);
        if let Some(violation) = scoped.violation() {
            return Evaluated {
                proposals: Vec::new(),
                violation: Some(violation),
                exhausted: false,
            };
        }
        // Too few to be worth a second worker, they are evaluated where they are.
        let workers = workers().min(subjects.len() / apart.worth_a_worker().max(1));
        if workers < 2 {
            let proposals = apart.evaluate_for(&scoped, &ctx, &subjects);
            return Evaluated {
                proposals,
                violation: scoped.violation(),
                exhausted: ctx.exhausted(),
            };
        }
        let length = apart
            .worth_a_worker()
            .max(subjects.len().div_ceil(MOST_RUNS))
            .max(1);
        let runs: Vec<_> = subjects.chunks(length).collect();
        let next = AtomicUsize::new(0);
        let work = || {
            let mut done = Vec::new();
            loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(run) = runs.get(i) else {
                    return done;
                };
                let scoped = ScopedView::new(view, reads);
                // A run mints nothing: two runs would number their new entities alike.
                let ctx = context().barren();
                let proposals = apart.evaluate_for(&scoped, &ctx, run);
                done.push((
                    i,
                    Evaluated {
                        proposals,
                        violation: scoped.violation(),
                        exhausted: ctx.exhausted(),
                    },
                ));
            }
        };
        let mut done: Vec<(usize, Evaluated)> = std::thread::scope(|s| {
            let others: Vec<_> = (1..workers.min(runs.len()))
                .map(|_| s.spawn(work))
                .collect();
            let mut all = work();
            for other in others {
                match other.join() {
                    Ok(theirs) => all.extend(theirs),
                    Err(panic) => std::panic::resume_unwind(panic),
                }
            }
            all
        });
        done.sort_by_key(|(i, _)| *i);
        let mut whole = Evaluated {
            proposals: Vec::with_capacity(done.iter().map(|(_, e)| e.proposals.len()).sum()),
            violation: None,
            exhausted: false,
        };
        for (_, part) in done {
            whole.proposals.extend(part.proposals);
            whole.violation = whole.violation.or(part.violation);
            whole.exhausted |= part.exhausted;
        }
        return whole;
    }
    let proposals = sys.evaluate(&scoped, &ctx);
    Evaluated {
        proposals,
        violation: scoped.violation(),
        exhausted: ctx.exhausted(),
    }
}
