//! Gravity and travel: how bodies move under the world's constraints (Vol. III Ch. 1 §1.11;
//! Appendix A, Rulings 4 and 13; Amendment A-4).
//!
//! **Who decides, who moves.** A decider — a player's validated action, an NPC's choice —
//! proposes where a body should go ([`TRAVEL_TO`]) and how fast ([`TRAVEL_SPEED`]). Physical
//! Reality alone moves it (Ruling 13): [`Travel`] finds the way and lays down motion segments,
//! one straight leg at a time; [`Gravity`] drops whatever nothing holds up. Neither ever decides
//! *whether* to go anywhere.
//!
//! **What Travel honours.**
//! - Between regions, it routes only through portals that are **open**, that the body **fits**
//!   (no wider and no taller than the opening; an opening without a size constrains nothing),
//!   and that it can **reach** (no higher above the floor than the body is tall), and passes
//!   through an opening to its **far side** — the linked face, or else the nearest face back. If
//!   no such way exists it reports the travel **blocked** ([`TRAVEL_BLOCKED`]), and keeps the
//!   intent: open the door and it goes on. An intent for a body that is not mobile, or with no
//!   speed, is reported blocked too — it can never be carried out.
//! - Within a region, it walks straight when nothing **solid** and taller than a step stands in
//!   the way and the ground is not too steep; otherwise it plans around obstacles on a grid
//!   (A*, eight-connected, never cutting a corner) and walks to the farthest point of that path
//!   it can reach in a straight line. Waypoints sit on the ground (or on a low solid top), and
//!   on terrain no leg is longer than half a sample spacing, so a walker stays on the ground.
//!   Planning state — each region's obstacles, its grid, the ways between places — is built
//!   once per tick, as travellers need it, and shared by every traveller.
//! - **One body per opening at a time**: if two would pass through the same opening at the same
//!   moment, the lower id goes and the other waits a moment.
//! - A journey takes the time it takes, however long the world's ticks are (Amendment A-69). It is
//!   made of moments — a second, or a tick where ticks are shorter — and in one tick a body walks,
//!   passes openings, and walks on for as many moments as the tick holds. Where it was in between
//!   is nowhere written, for no one could have seen it there.
//! - It acts only on a body that is standing on something and not mid-leg; a body that is
//!   falling is gravity's, and a body between waypoints keeps walking.
//!
//! **What Gravity does.** A [`MOBILE`] body that is not moving and stands higher than its
//! support (the ground, or a solid top within a step) starts a fall straight down to that
//! support, taking the time gravity takes (`√(2h/g)`, rounded up to whole ticks), and records how
//! far it fell ([`FALL_HEIGHT`]) for anyone who cares what a fall does to a body. The fall is a
//! motion segment like any other — kinematic, not a rigid-body simulation.
//!
//! The two systems never act on the same body in the same tick: Travel acts only on supported
//! bodies and Gravity only on unsupported ones, judged by the same [`support`] on the same view.

use crate::index::{container_of, size_of};
use crate::motion::{compass, depart, halt, is_moving, segment};
use crate::schema::{
    BODY_SIZE, CONTAINED_IN, ELEVATION, ENCLOSED, FALL_HEIGHT, HAS_PORTAL, HEADING, LEADS_TO,
    MOBILE, MOTION_END, MOTION_START, MOTION_TARGET, PLACE, PORTAL_FAR_SIDE, PORTAL_OPEN, POSITION,
    SOLID, TERRAIN_SAMPLE, TERRAIN_SPACING, TRAVEL_BLOCKED, TRAVEL_CLEAR, TRAVEL_SPEED, TRAVEL_TO,
};
use crate::shape::{body_box, BodyBox};
use crate::space::{far_side, local_position, portal_destination, portals_in, rotate};
use crate::terrain::{ground, is_true, slope_percent, support, support_at};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::fixed::isqrt;
use kernel::identity::EntityId;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::SimClock;
use kernel::value::Value;
use std::collections::{BTreeMap, BTreeSet};

/// How close counts as "there", in centimetres, beyond the bodies' own sizes. A representation
/// tolerance — the gap below which two placements are the same place — not a world rule.
const ARRIVAL_TOLERANCE: i64 = 5;

/// How far above its support a body may hover before it counts as unsupported, in centimetres:
/// the same kind of tolerance, absorbing the centimetre that rounding can leave.
const SUPPORT_TOLERANCE: i64 = 1;

/// The most cells a planning grid may have along either side; larger areas use coarser cells,
/// so planning cost is bounded whatever the region's size.
const MAX_GRID: i64 = 256;

/// The longest moment a journey is carried out in, in milliseconds (Amendment A-69): a leg, or
/// passing through an opening, takes a whole number of them. Ticks shorter than this are moments
/// themselves.
const MOMENT_MS: u64 = 1_000;

/// The movement rules both systems share, all world-package data (Vol. IV Ch. 2 §2.2).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MoveRules {
    /// The world's clock.
    pub clock: SimClock,
    /// Gravitational acceleration, in centimetres per second squared.
    pub gravity_cm_s2: i64,
    /// The highest a body steps up without climbing, in centimetres.
    pub step_height_cm: i64,
    /// The steepest ground a body walks over, as a percentage grade.
    pub max_slope_percent: i64,
    /// The steepest ground a body clambers over where there is no way it can walk, as a percentage
    /// grade (Amendment A-75).
    pub clamber_slope_percent: i64,
    /// How fast it clambers, as a percentage of its walk.
    pub clamber_speed_percent: i64,
    /// The cell size of a travel planning grid, in centimetres.
    pub nav_cell_cm: i64,
    /// How far beyond its own body a body can reach to operate something, in centimetres.
    pub reach_cm: i64,
    /// The deepest water, in centimetres, a body walks through (Amendment A-39).
    pub wade_depth_cm: i64,
    /// How thick ice must be, in millimetres, to bear a walker.
    pub ice_bears_mm: i64,
}

impl MoveRules {
    /// How long a moment is, in milliseconds: a second, or a tick if that is shorter.
    fn moment_ms(&self) -> i64 {
        self.clock.tick_ms().clamp(1, MOMENT_MS) as i64
    }

    /// How many moments a tick holds.
    fn moments(&self) -> i64 {
        (self.clock.tick_ms() as i64 / self.moment_ms()).max(1)
    }

    /// How many moments it takes to go `dist` centimetres at `speed`: at least one.
    fn moments_for(&self, dist: i64, speed: i64) -> i64 {
        let each = speed.max(1) as i128 * self.moment_ms() as i128;
        ((dist as i128 * 1000 + each - 1) / each).max(1) as i64
    }

    /// How far a body goes in `moments` at `speed`, in centimetres.
    fn reach_in(&self, moments: i64, speed: i64) -> i64 {
        (speed as i128 * self.moment_ms() as i128 * moments as i128 / 1000) as i64
    }
}

/// Where a traveller has got to: the place it is in, and where in it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Spot {
    here: EntityId,
    at: [i64; 3],
}

/// A body's horizontal radius: the larger of its half-width and half-depth (0 for a point).
fn radius(view: &dyn CommittedView, e: EntityId) -> i64 {
    size_of(view, e).map_or(0, |s| s[0].max(s[1]))
}

/// Horizontal distance between two points.
fn flat_distance(a: [i64; 3], b: [i64; 3]) -> i64 {
    let dx = (a[0] - b[0]) as i128;
    let dy = (a[1] - b[1]) as i128;
    isqrt((dx * dx + dy * dy) as u128) as i64
}

/// The straight-line distance between two points.
fn distance(a: [i64; 3], b: [i64; 3]) -> i64 {
    let sq: i128 = (0..3).map(|i| (a[i] as i128 - b[i] as i128).pow(2)).sum();
    isqrt(sq as u128) as i64
}

/// Whether `body` is standing on its support (within the tolerance) or below it.
pub fn supported(view: &dyn CommittedView, body: EntityId, step: i64) -> bool {
    let z = local_position(view, body)[2];
    z - support(view, body, step) <= SUPPORT_TOLERANCE
}

/// Whether `portal` is open (absent means open).
pub fn is_open(view: &dyn CommittedView, portal: EntityId) -> bool {
    !matches!(
        view.read(FactKey::new(portal, PORTAL_OPEN))
            .map(|f| f.value),
        Some(Value::Bool(false))
    )
}

/// Whether `body` fits through `portal`: no wider and no taller than the opening. An opening or
/// a body without a size constrains nothing.
pub fn fits(view: &dyn CommittedView, body: EntityId, portal: EntityId) -> bool {
    match (size_of(view, body), size_of(view, portal)) {
        (Some(b), Some(p)) => b[0] <= p[0] && b[2] <= p[2],
        _ => true,
    }
}

/// Whether `body` can get up into `portal` from the floor beneath it: the opening's base stands
/// no higher above that floor than the body is tall (or a step, for something shorter than a
/// step). A cat can hop onto a low sill; nobody walks into a bedroom window from the yard.
pub fn reachable(view: &dyn CommittedView, body: EntityId, portal: EntityId, step: i64) -> bool {
    let Some(host) = container_of(view, portal) else {
        return false;
    };
    let at = local_position(view, portal);
    let climb = size_of(view, body).map_or(0, |s| s[2]).max(step);
    at[2] - ground(view, host, at[0], at[1]) <= climb
}

/// A planning grid over one region: which cells a walker of a given radius may stand in. Cell
/// `(i, j)` is centred at `lo + (i, j) · cell + cell/2` in the region's frame.
struct Grid {
    lo: [i64; 2],
    cell: i64,
    nx: i64,
    ny: i64,
    blocked: Vec<bool>,
}

impl Grid {
    fn centre(&self, i: i64, j: i64, z: i64) -> [i64; 3] {
        [
            self.lo[0] + i * self.cell + self.cell / 2,
            self.lo[1] + j * self.cell + self.cell / 2,
            z,
        ]
    }

    fn cell_of(&self, p: [i64; 3]) -> (i64, i64) {
        (
            ((p[0] - self.lo[0]) / self.cell).clamp(0, self.nx - 1),
            ((p[1] - self.lo[1]) / self.cell).clamp(0, self.ny - 1),
        )
    }

    fn is_blocked(&self, i: i64, j: i64) -> bool {
        self.blocked[(j * self.nx + i) as usize]
    }
}

/// Planning state built during one evaluation of [`Travel`] and shared by every traveller in it:
/// each region's tall solids, its terrain cells' slopes, and its planning grids. Nothing here outlives the evaluation — systems hold no state between ticks
/// (Vol. II Ch. 3) — but within a tick a crowd crossing one room plans against one grid instead
/// of each rebuilding it (sweep D8). Every cache is a `BTreeMap`, so nothing depends on hash
/// order.
struct Planner<'v> {
    view: &'v dyn CommittedView,
    rules: MoveRules,
    walls: BTreeMap<EntityId, Vec<(EntityId, BodyBox)>>,
    slopes: BTreeMap<(EntityId, i64, i64), Option<i64>>,
    grids: BTreeMap<(EntityId, i64, i64), Grid>,
    routes: BTreeMap<(EntityId, EntityId, Option<[i64; 3]>), Option<Vec<Way>>>,
    /// The places no one can walk into this tick: water or flood too deep to wade, not frozen
    /// hard (Amendment A-39). Found once per tick from the few places with water.
    impassable: BTreeSet<EntityId>,
}

/// One step of a way from place to place (Amendment A-30): through an opening, into a place
/// without walls from the place around it, or out of one into the place around it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Way {
    /// Through this opening.
    Portal(EntityId),
    /// Into this place, which has no walls, anywhere along its edge.
    Into(EntityId),
    /// Out of the place one is in, which has no walls, into the place around it.
    OutOf,
}

/// Whether `place` is a place without walls (Amendment A-30): open ground, a street, a ruin.
fn open_place(view: &dyn CommittedView, place: EntityId) -> bool {
    is_true(view, place, PLACE) && !is_true(view, place, ENCLOSED)
}

/// The way from place `from` to place `to`, through openings `usable` accepts, and across the edges
/// of places without walls (Amendment A-30): out of any open place one is in, and into any open
/// place that holds where one is going. Breadth first; openings before edges, and openings in
/// ascending id, so the answer is deterministic. Edges are taken only along the lines of
/// containers — up from where one is, down toward where one is going, and down toward any
/// opening that leads onto that line, or into the rooms that do (Amendment A-47: a hall whose door
/// opens from the grounds beside the house) — so a search across a city's open ground does not wander into every street
/// in it.
fn ways_between(
    view: &dyn CommittedView,
    from: EntityId,
    to: EntityId,
    usable: impl Fn(EntityId) -> bool,
    passable: impl Fn(EntityId) -> bool,
) -> Option<Vec<Way>> {
    if from == to {
        return Some(Vec::new());
    }
    let mut toward: Vec<EntityId> = kernel::hierarchy::ancestry(view, to, CONTAINED_IN);
    let mut beside: Vec<EntityId> = Vec::new();
    // Through as many rooms as there are between it and open ground (Amendment A-71): the cellar
    // under the hall is reached from those grounds too.
    let mut onto: Vec<EntityId> = toward.clone();
    let mut looked = 0;
    while let Some(&place) = onto.get(looked) {
        looked += 1;
        for opening in view.holding(LEADS_TO, Value::Entity(place)) {
            let Some(from_place) = container_of(view, opening) else {
                continue;
            };
            for p in kernel::hierarchy::ancestry(view, from_place, CONTAINED_IN) {
                if !toward.contains(&p) && !beside.contains(&p) {
                    beside.push(p);
                    if is_true(view, p, ENCLOSED) {
                        onto.push(p);
                    }
                }
            }
        }
    }
    toward.extend(beside);
    let mut came_by: BTreeMap<EntityId, (EntityId, Way)> = BTreeMap::new();
    let mut queue = std::collections::VecDeque::from([from]);
    while let Some(place) = queue.pop_front() {
        let mut next: Vec<(EntityId, Way)> = Vec::new();
        for portal in portals_in(view, place) {
            if usable(portal) {
                if let Some(dest) = portal_destination(view, portal) {
                    next.push((dest, Way::Portal(portal)));
                }
            }
        }
        if open_place(view, place) {
            if let Some(around) = container_of(view, place) {
                next.push((around, Way::OutOf));
            }
        }
        for &inner in &toward {
            if inner != place && container_of(view, inner) == Some(place) && open_place(view, inner)
            {
                next.push((inner, Way::Into(inner)));
            }
        }
        for (dest, way) in next {
            // Not into water too deep to wade, or onto ground flooded so (Amendment A-39).
            if dest == from || came_by.contains_key(&dest) || !passable(dest) {
                continue;
            }
            came_by.insert(dest, (place, way));
            if dest == to {
                let mut path = Vec::new();
                let mut here = to;
                while here != from {
                    let (previous, way) = came_by[&here];
                    path.push(way);
                    here = previous;
                }
                path.reverse();
                return Some(path);
            }
            queue.push_back(dest);
        }
    }
    None
}

/// Where, in `around`'s frame, one standing at `at` steps into open place `inner` (Amendment
/// A-30): the nearest point of its footprint — where one stands, if already over it — or, for a
/// place with no size, where it is.
fn way_in(view: &dyn CommittedView, inner: EntityId, at: [i64; 3]) -> [i64; 3] {
    let origin = local_position(view, inner);
    let Some([hw, hd, _]) = size_of(view, inner) else {
        return [origin[0], origin[1], at[2]];
    };
    let turn = crate::space::heading(view, inner);
    let rel = rotate(
        (36_000 - turn).rem_euclid(36_000),
        [at[0] - origin[0], at[1] - origin[1], 0],
    );
    let clamped = [rel[0].clamp(-hw, hw), rel[1].clamp(-hd, hd), 0];
    let back = rotate(turn, clamped);
    [origin[0] + back[0], origin[1] + back[1], at[2]]
}

/// Where, in open place `here`'s own frame, one standing at `at` steps out of it (Amendment
/// A-30): the nearest point of its edge, or, for a place with no size, its middle.
fn way_out(view: &dyn CommittedView, here: EntityId, at: [i64; 3]) -> [i64; 3] {
    let Some([hw, hd, _]) = size_of(view, here) else {
        return [0, 0, at[2]];
    };
    let (x, y) = (at[0].clamp(-hw, hw), at[1].clamp(-hd, hd));
    let edges = [
        (hw - x, [hw, y]),
        (x + hw, [-hw, y]),
        (hd - y, [x, hd]),
        (y + hd, [x, -hd]),
    ];
    let (_, [ex, ey]) = edges
        .into_iter()
        .min_by_key(|(d, _)| *d)
        .expect("four edges");
    [ex, ey, at[2]]
}

impl<'v> Planner<'v> {
    fn new(view: &'v dyn CommittedView, rules: MoveRules) -> Self {
        let impassable = view
            .entities_with(crate::schema::WATER_LEVEL)
            .into_iter()
            .chain(view.entities_with(crate::schema::FLOOD_DEPTH))
            .filter(|p| !crate::water::passable(view, *p, rules.wade_depth_cm, rules.ice_bears_mm))
            .collect();
        Self {
            view,
            rules,
            walls: BTreeMap::new(),
            slopes: BTreeMap::new(),
            grids: BTreeMap::new(),
            routes: BTreeMap::new(),
            impassable,
        }
    }

    /// The way from region `from` to region `to` for `body`, through openings it fits that are
    /// open and in reach — [`route_where`], found once per tick for every body of one size: which
    /// openings are usable depends on nothing else about the body, so a crowd leaving one street
    /// for another searches the city's openings once, not once each.
    fn route(&mut self, body: EntityId, from: EntityId, to: EntityId) -> Option<Vec<Way>> {
        let view = self.view;
        let step = self.rules.step_height_cm;
        let impassable = &self.impassable;
        let key = (from, to, size_of(view, body));
        self.routes
            .entry(key)
            .or_insert_with(|| {
                let usable = |p: EntityId| {
                    is_open(view, p) && fits(view, body, p) && reachable(view, body, p, step)
                };
                let passable = |p: EntityId| !impassable.contains(&p);
                ways_between(view, from, to, usable, passable)
            })
            .clone()
    }

    /// Whether `target` is a place one goes into, rather than a thing one walks up to: a place, a
    /// region with openings, or one an opening leads to — asked of the index of where openings
    /// lead, not by reading every opening in the world each tick.
    fn is_place(&self, target: EntityId) -> bool {
        let view = self.view;
        is_true(view, target, PLACE)
            || view.read(FactKey::new(target, HAS_PORTAL)).is_some()
            || !view.holding(LEADS_TO, Value::Entity(target)).is_empty()
    }

    /// The solid bodies in `frame` too tall to step onto from the ground beneath them — what a
    /// walker goes around — computed once per frame per tick.
    fn walls_in(&mut self, frame: EntityId) -> Vec<(EntityId, BodyBox)> {
        let view = self.view;
        let step = self.rules.step_height_cm;
        self.walls
            .entry(frame)
            .or_insert_with(|| {
                crate::nearby::contents(view, frame)
                    .into_iter()
                    .filter(|e| is_true(view, *e, SOLID))
                    .filter_map(|e| Some((e, body_box(view, e)?)))
                    .filter(|(_, b)| b.top() > ground(view, frame, b.base[0], b.base[1]) + step)
                    .collect()
            })
            .clone()
    }

    /// The slope of the terrain cell under `(x, y)` in `frame`, cached by terrain cell — the
    /// grade is one value per cell, so every planning cell inside it shares the answer.
    fn slope(&mut self, frame: EntityId, x: i64, y: i64) -> Option<i64> {
        let sp = crate::terrain::spacing(self.view, frame)?;
        let key = (frame, x.div_euclid(sp), y.div_euclid(sp));
        let view = self.view;
        *self
            .slopes
            .entry(key)
            .or_insert_with(|| slope_percent(view, frame, x, y))
    }

    /// Whether a walker of horizontal radius `r` can go straight from `a` to `b` in `frame`: no
    /// obstacle's footprint (grown by `r`) crosses the track, and no ground along it is steeper
    /// than `max`.
    fn clear(
        &mut self,
        frame: EntityId,
        walls: &[BodyBox],
        r: i64,
        a: [i64; 3],
        b: [i64; 3],
        max: i64,
    ) -> bool {
        if walls.iter().any(|w| w.track_hits(a, b, r)) {
            return false;
        }
        if crate::terrain::spacing(self.view, frame).is_none() {
            return true;
        }
        let (steep, _) = self.steeper(frame, a, b, max, true);
        steep == 0
    }

    /// How many of the points looked at along the straight line from `a` to `b` in `frame` lie on
    /// ground steeper than `max`, and how many were looked at; if `any` will do, up to the first.
    fn steeper(
        &mut self,
        frame: EntityId,
        a: [i64; 3],
        b: [i64; 3],
        max: i64,
        any: bool,
    ) -> (i64, i64) {
        let run = flat_distance(a, b);
        let samples = (run / self.rules.nav_cell_cm.max(1)).clamp(1, 4096);
        let mut steep = 0;
        for k in 0..=samples {
            let x = a[0] + (b[0] - a[0]) * k / samples;
            let y = a[1] + (b[1] - a[1]) * k / samples;
            if self.slope(frame, x, y).is_some_and(|s| s > max) {
                steep += 1;
                if any {
                    break;
                }
            }
        }
        (steep, samples + 1)
    }

    /// How fast a body that walks at `speed` goes straight from `a` to `b` in `frame`, clambering
    /// where the ground is too steep to walk (Amendment A-75).
    fn pace(&mut self, frame: EntityId, a: [i64; 3], b: [i64; 3], speed: i64) -> i64 {
        if crate::terrain::spacing(self.view, frame).is_none() {
            return speed;
        }
        let (steep, all) = self.steeper(frame, a, b, self.rules.max_slope_percent, false);
        let slow = self.rules.clamber_speed_percent.clamp(1, 100);
        // Each steep part takes as long as `100 / slow` parts that are not.
        (speed * all * slow / ((all - steep) * slow + steep * 100)).max(1)
    }

    /// A grid over `lo..hi` of `frame`, with every cell blocked that lies inside one of `walls`'
    /// footprints (grown by `r`) or on ground steeper than `max`. Obstacles are
    /// stamped onto only the cells under their own extent, so building costs the obstacles'
    /// area, not cells × obstacles.
    fn build_grid(
        &mut self,
        frame: EntityId,
        lo: [i64; 2],
        hi: [i64; 2],
        walls: &[BodyBox],
        r: i64,
        max: i64,
    ) -> Grid {
        let span = (hi[0] - lo[0]).max(hi[1] - lo[1]).max(1);
        let cell = self
            .rules
            .nav_cell_cm
            .max(1)
            .max((span + MAX_GRID - 1) / MAX_GRID);
        let (nx, ny) = ((hi[0] - lo[0]) / cell + 1, (hi[1] - lo[1]) / cell + 1);
        let mut grid = Grid {
            lo,
            cell,
            nx,
            ny,
            blocked: vec![false; (nx * ny) as usize],
        };
        for w in walls {
            // The turned footprint's enclosing box, grown by r, in grid cells.
            let (mut x0, mut y0, mut x1, mut y1) = (i64::MAX, i64::MAX, i64::MIN, i64::MIN);
            for (cx, cy) in [(-1, -1), (-1, 1), (1, -1), (1, 1)] {
                let c = rotate(w.heading, [cx * (w.size[0] + r), cy * (w.size[1] + r), 0]);
                x0 = x0.min(w.base[0] + c[0]);
                x1 = x1.max(w.base[0] + c[0]);
                y0 = y0.min(w.base[1] + c[1]);
                y1 = y1.max(w.base[1] + c[1]);
            }
            let (i0, j0) = grid.cell_of([x0, y0, 0]);
            let (i1, j1) = grid.cell_of([x1, y1, 0]);
            for j in j0..=j1 {
                for i in i0..=i1 {
                    if w.footprint_contains(grid.centre(i, j, w.base[2]), r) {
                        grid.blocked[(j * nx + i) as usize] = true;
                    }
                }
            }
        }
        if crate::terrain::spacing(self.view, frame).is_some() {
            for j in 0..ny {
                for i in 0..nx {
                    let c = grid.centre(i, j, 0);
                    if self.slope(frame, c[0], c[1]).is_some_and(|s| s > max) {
                        grid.blocked[(j * nx + i) as usize] = true;
                    }
                }
            }
        }
        grid
    }

    /// Where a walker at `start` in `frame` should walk straight to, to stand `far` from `from`
    /// (Amendment A-57): the nearest spot so far from it that it can walk to in a straight line;
    /// failing any, the farthest from it. `None` if it stands clear already, or can get no farther.
    fn clear_of(
        &mut self,
        frame: EntityId,
        walker: EntityId,
        start: [i64; 3],
        from: [i64; 3],
        far: i64,
    ) -> Option<[i64; 2]> {
        let away = flat_distance(start, from);
        if away >= far {
            return None;
        }
        let r = radius(self.view, walker);
        let bounds = size_of(self.view, frame).map(|s| [(s[0] - r).max(0), (s[1] - r).max(0)]);
        // Around the thing, at that distance, or as near to it as the place's walls let one be.
        let spots: Vec<[i64; 2]> = (0..16)
            .map(|k| {
                let [x, y, _] = rotate(k * 2_250, [far + 1, 0, 0]);
                let spot = [from[0] + x, from[1] + y];
                match bounds {
                    Some([hw, hd]) => [spot[0].clamp(-hw, hw), spot[1].clamp(-hd, hd)],
                    None => spot,
                }
            })
            .collect();
        let step = self.rules.step_height_cm;
        let max = self.rules.max_slope_percent;
        let walls: Vec<BodyBox> = self
            .walls_in(frame)
            .into_iter()
            .filter(|(e, b)| {
                *e != walker && !(b.footprint_contains(start, 0) && b.top() <= start[2] + step)
            })
            .map(|(_, b)| b)
            .collect();
        spots
            .into_iter()
            .filter_map(|s| {
                let at = [s[0], s[1], start[2]];
                let gap = flat_distance(at, from);
                (gap > away + ARRIVAL_TOLERANCE && self.clear(frame, &walls, r, start, at, max))
                    .then(|| (gap < far, -gap.min(far), flat_distance(start, at), s))
            })
            .min()
            .map(|(_, _, _, s)| s)
    }

    /// The next point a walker standing at `start` in `frame` should walk straight to on its way
    /// to `goal`, stopping `stop` short of it: the goal itself if the way is clear, else the
    /// farthest clear point along a planned path around the obstacles. `None` if no path exists.
    /// `target` is the thing walked up to, if any — not an obstacle to its own approach. Where no
    /// way can be walked, one that can be clambered will do (Amendment A-75).
    fn next_waypoint(
        &mut self,
        frame: EntityId,
        walker: EntityId,
        start: [i64; 3],
        goal: [i64; 3],
        stop: i64,
        target: Option<EntityId>,
    ) -> Option<[i64; 2]> {
        let (walk, clamber) = (
            self.rules.max_slope_percent,
            self.rules.clamber_slope_percent,
        );
        let way = self.waypoint_over(frame, walker, start, goal, stop, target, walk);
        if way.is_some() || clamber <= walk || !has_terrain(self.view, frame) {
            return way;
        }
        self.waypoint_over(frame, walker, start, goal, stop, target, clamber)
    }

    /// [`Self::next_waypoint`], over ground no steeper than `max`.
    #[allow(clippy::too_many_arguments)]
    fn waypoint_over(
        &mut self,
        frame: EntityId,
        walker: EntityId,
        start: [i64; 3],
        goal: [i64; 3],
        stop: i64,
        target: Option<EntityId>,
        max: i64,
    ) -> Option<[i64; 2]> {
        let r = radius(self.view, walker);
        let step = self.rules.step_height_cm;
        // Obstacles for this walker: the region's tall solids, less the walker itself, what it is
        // walking up to, and whatever it is standing on (someone on a shed's roof walks across
        // it, and off its edge).
        let all = self.walls_in(frame);
        let walls: Vec<BodyBox> = all
            .iter()
            .filter(|(e, b)| {
                *e != walker
                    && Some(*e) != target
                    && !(b.footprint_contains(start, 0) && b.top() <= start[2] + step)
            })
            .map(|(_, b)| *b)
            .collect();
        let personal = walls.len() != all.len();

        // The goal, shortened by `stop` along the straight line to it.
        let len = flat_distance(start, goal);
        let end = if stop > 0 && len > stop {
            let keep = (len - stop) as i128;
            [
                start[0] + ((goal[0] - start[0]) as i128 * keep / len as i128) as i64,
                start[1] + ((goal[1] - start[1]) as i128 * keep / len as i128) as i64,
            ]
        } else {
            [goal[0], goal[1]]
        };
        let end3 = [end[0], end[1], start[2]];
        if self.clear(frame, &walls, r, start, end3, max) {
            return Some(end);
        }

        // Plan on a grid over the region — its size, if it has one; else the ground its terrain
        // covers; else the area around the walker, the goal, and the obstacles. A region with
        // fixed bounds and no walker-specific exclusions shares one grid per walker size.
        let fixed = match (size_of(self.view, frame), terrain_extent(self.view, frame)) {
            (Some(s), _) => Some(([-s[0], -s[1]], [s[0], s[1]])),
            (None, Some(far)) => Some(([0, 0], far)),
            (None, None) => None,
        };
        let shared_key = (frame, r, max);
        let grid = match fixed {
            Some(_) if !personal && self.grids.contains_key(&shared_key) => {
                self.grids.remove(&shared_key).expect("checked present")
            }
            Some((lo, hi)) if !personal => {
                // Shared: the region's own bounds only, never stretched to fit one walker (a
                // point outside them plans from the nearest edge cell).
                self.build_grid(frame, lo, hi, &walls, r, max)
            }
            Some((lo, hi)) => {
                let lo = [
                    lo[0].min(start[0]).min(goal[0]),
                    lo[1].min(start[1]).min(goal[1]),
                ];
                let hi = [
                    hi[0].max(start[0]).max(goal[0]),
                    hi[1].max(start[1]).max(goal[1]),
                ];
                self.build_grid(frame, lo, hi, &walls, r, max)
            }
            None => {
                let mut lo = [start[0].min(goal[0]), start[1].min(goal[1])];
                let mut hi = [start[0].max(goal[0]), start[1].max(goal[1])];
                for w in &walls {
                    let far = w.size[0].max(w.size[1]) + r;
                    lo = [lo[0].min(w.base[0] - far), lo[1].min(w.base[1] - far)];
                    hi = [hi[0].max(w.base[0] + far), hi[1].max(w.base[1] + far)];
                }
                let pad = 4 * self.rules.nav_cell_cm.max(1);
                self.build_grid(
                    frame,
                    [lo[0] - pad, lo[1] - pad],
                    [hi[0] + pad, hi[1] + pad],
                    &walls,
                    r,
                    max,
                )
            }
        };
        let (si, sj) = grid.cell_of(start);
        let (gi, gj) = grid.cell_of(goal);
        let blocked =
            |i: i64, j: i64| (i, j) != (si, sj) && (i, j) != (gi, gj) && grid.is_blocked(i, j);
        let path = astar(grid.nx, grid.ny, (si, sj), (gi, gj), blocked);
        let mut answer = None;
        if let Some(path) = &path {
            // Walk to the farthest point of the path reachable in a straight line.
            for &(i, j) in path.iter().rev() {
                let target_pt = if (i, j) == (gi, gj) {
                    end3
                } else {
                    grid.centre(i, j, start[2])
                };
                if self.clear(frame, &walls, r, start, target_pt, max) {
                    answer = Some([target_pt[0], target_pt[1]]);
                    break;
                }
            }
            // Failing that, the first step of the path is adjacent and clear of corners.
            if answer.is_none() {
                answer = path.get(1).map(|&(i, j)| {
                    let c = grid.centre(i, j, start[2]);
                    [c[0], c[1]]
                });
            }
        }
        if fixed.is_some() && !personal {
            self.grids.insert(shared_key, grid);
        }
        if path.is_some() {
            answer
        } else {
            None
        }
    }
}

/// Whether `place` has a shape of its own to its ground.
fn has_terrain(view: &dyn CommittedView, place: EntityId) -> bool {
    terrain_extent(view, place).is_some()
}

/// The far corner of `frame`'s terrain grid (its last column and row, in centimetres), if it has
/// terrain: a region with terrain and no declared size is the ground its terrain covers.
fn terrain_extent(view: &dyn CommittedView, frame: EntityId) -> Option<[i64; 2]> {
    let sp = crate::terrain::spacing(view, frame)?;
    let samples = view.read_all(FactKey::new(frame, TERRAIN_SAMPLE));
    let (mut cols, mut rows) = (0i64, 0i64);
    for f in samples {
        if let Some([c, r, _]) = f.value.as_vec3() {
            cols = cols.max(c);
            rows = rows.max(r);
        }
    }
    Some([cols * sp, rows * sp])
}

/// Deterministic A* over an `nx × ny` grid, eight-connected, never cutting a blocked corner:
/// straight steps cost 10, diagonal 14, under the octile heuristic. Ties are broken by the
/// remaining estimate and then by cell coordinates, so the same grid always yields the same
/// path. Returns the path from `start` to `goal` inclusive.
fn astar(
    nx: i64,
    ny: i64,
    start: (i64, i64),
    goal: (i64, i64),
    blocked: impl Fn(i64, i64) -> bool,
) -> Option<Vec<(i64, i64)>> {
    let idx = |(i, j): (i64, i64)| (j * nx + i) as usize;
    let h = |(i, j): (i64, i64)| {
        let (dx, dy) = ((i - goal.0).abs(), (j - goal.1).abs());
        10 * dx.max(dy) + 4 * dx.min(dy)
    };
    let n = (nx * ny) as usize;
    let mut g = vec![i64::MAX; n];
    let mut from: Vec<Option<(i64, i64)>> = vec![None; n];
    let mut closed = vec![false; n];
    let mut open = BTreeSet::new();
    g[idx(start)] = 0;
    open.insert((h(start), h(start), start.1, start.0));
    while let Some((_, _, j, i)) = open.pop_first() {
        let here = (i, j);
        if closed[idx(here)] {
            continue;
        }
        closed[idx(here)] = true;
        if here == goal {
            let mut path = vec![here];
            let mut at = here;
            while let Some(prev) = from[idx(at)] {
                path.push(prev);
                at = prev;
            }
            path.reverse();
            return Some(path);
        }
        for (di, dj) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ] {
            let next = (i + di, j + dj);
            if next.0 < 0 || next.1 < 0 || next.0 >= nx || next.1 >= ny || blocked(next.0, next.1) {
                continue;
            }
            let diagonal = di != 0 && dj != 0;
            if diagonal && (blocked(i + di, j) || blocked(i, j + dj)) {
                continue;
            }
            let cost = g[idx(here)] + if diagonal { 14 } else { 10 };
            if cost < g[idx(next)] {
                g[idx(next)] = cost;
                from[idx(next)] = Some(here);
                open.insert((cost + h(next), h(next), next.1, next.0));
            }
        }
    }
    None
}

const GRAVITY_READS: &[FactType] = &[
    MOBILE,
    SOLID,
    CONTAINED_IN,
    POSITION,
    BODY_SIZE,
    HEADING,
    MOTION_TARGET,
    MOTION_START,
    MOTION_END,
    TERRAIN_SPACING,
    TERRAIN_SAMPLE,
];
const GRAVITY_WRITES: &[FactType] = &[
    POSITION,
    MOTION_TARGET,
    MOTION_START,
    MOTION_END,
    FALL_HEIGHT,
];

/// A fall: where a thing stands, where it lands, how long the drop takes, and how far it is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Fall {
    /// Where it stands, in its container's frame.
    pub from: [i64; 3],
    /// Where it lands.
    pub landing: [i64; 3],
    /// How many ticks the drop takes — at least one.
    pub ticks: u64,
    /// How far it falls, in centimetres.
    pub drop: i64,
}

/// How `body` would fall to what is under it — not counting `gone`, which no longer holds it up
/// (Amendment A-27) — or `None` if it stands on something. The time is gravity's: √(2h/g),
/// rounded up to whole ticks.
pub fn fall_of(
    view: &dyn CommittedView,
    body: EntityId,
    rules: &MoveRules,
    gone: Option<EntityId>,
) -> Option<Fall> {
    let frame = container_of(view, body)?;
    let here = local_position(view, body);
    let mut ignore = vec![body];
    ignore.extend(gone);
    let floor = support_at(view, frame, here, rules.step_height_cm, &ignore);
    let drop = here[2] - floor;
    if drop <= SUPPORT_TOLERANCE {
        return None;
    }
    // Time to fall h from rest: √(2h/g) seconds = √(2h·10⁶/g) milliseconds.
    let g = rules.gravity_cm_s2.max(1) as u128;
    let fall_ms = isqrt(2 * drop as u128 * 1_000_000 / g) as u64;
    let ticks = fall_ms.div_ceil(rules.clock.tick_ms()).max(1);
    Some(Fall {
        from: here,
        landing: [here[0], here[1], floor],
        ticks,
        drop,
    })
}

/// Drops every unsupported mobile body to whatever is under it (Amendment A-4).
pub struct Gravity {
    rules: MoveRules,
}

impl Gravity {
    /// Gravity under the world's movement rules.
    pub const fn new(rules: MoveRules) -> Self {
        Self { rules }
    }
}

impl System for Gravity {
    fn id(&self) -> SystemId {
        SystemId::new("physical.gravity")
    }
    fn reads(&self) -> &'static [FactType] {
        GRAVITY_READS
    }
    fn writes(&self) -> &'static [FactType] {
        GRAVITY_WRITES
    }
    fn cadence(&self) -> Cadence {
        Cadence::EveryTick
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let mut out = Vec::new();
        for body in view.entities_with(MOBILE) {
            if !is_true(view, body, MOBILE) || container_of(view, body).is_none() {
                continue;
            }
            if is_moving(view, body) || supported(view, body, self.rules.step_height_cm) {
                continue;
            }
            let here = local_position(view, body);
            let floor = support(view, body, self.rules.step_height_cm);
            let drop = here[2] - floor;
            // Time to fall h from rest: √(2h/g) seconds = √(2h·10⁶/g) milliseconds.
            let g = self.rules.gravity_cm_s2.max(1) as u128;
            let fall_ms = isqrt(2 * drop as u128 * 1_000_000 / g) as u64;
            let tick_ms = self.rules.clock.tick_ms();
            let ticks = fall_ms.div_ceil(tick_ms).max(1);
            let now = view.tick() as i64;
            let landing = [here[0], here[1], floor];
            let cause = Cause::new("fall");
            let mut push = |key: FactKey, change: Change| {
                out.push(Proposal::new(
                    self.id(),
                    key,
                    ctx.basis_tick(),
                    change,
                    cause,
                ));
            };
            push(FactKey::new(body, POSITION), Change::Set(Value::Vec3(here)));
            push(
                FactKey::new(body, MOTION_TARGET),
                Change::Set(Value::Vec3(landing)),
            );
            push(
                FactKey::new(body, MOTION_START),
                Change::Set(Value::Int(now)),
            );
            push(
                FactKey::new(body, MOTION_END),
                Change::Set(Value::Int(now + ticks as i64)),
            );
            push(
                FactKey::new(body, FALL_HEIGHT),
                Change::Set(Value::Int(drop)),
            );
        }
        out
    }
}

const TRAVEL_READS: &[FactType] = &[
    ELEVATION,
    crate::schema::WATER_LEVEL,
    crate::schema::FLOOD_DEPTH,
    crate::schema::ICE,
    PLACE,
    ENCLOSED,
    TRAVEL_TO,
    TRAVEL_CLEAR,
    TRAVEL_SPEED,
    TRAVEL_BLOCKED,
    crate::schema::CAME_BY,
    MOBILE,
    SOLID,
    CONTAINED_IN,
    POSITION,
    BODY_SIZE,
    HEADING,
    MOTION_TARGET,
    MOTION_START,
    MOTION_END,
    HAS_PORTAL,
    LEADS_TO,
    PORTAL_OPEN,
    PORTAL_FAR_SIDE,
    TERRAIN_SPACING,
    TERRAIN_SAMPLE,
];
const TRAVEL_WRITES: &[FactType] = &[
    TRAVEL_TO,
    TRAVEL_CLEAR,
    TRAVEL_BLOCKED,
    crate::schema::CAME_BY,
    CONTAINED_IN,
    POSITION,
    HEADING,
    MOTION_TARGET,
    MOTION_START,
    MOTION_END,
];

/// Carries out travel intents (Ruling 13): routes, walks, passes through openings, arrives, or
/// reports the way blocked.
pub struct Travel {
    rules: MoveRules,
}

impl Travel {
    /// Travel under the world's movement rules.
    pub const fn new(rules: MoveRules) -> Self {
        Self { rules }
    }
}

/// What a traveller does this tick.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Step {
    /// Nothing yet (mid-leg, falling, waiting its turn at an opening, no speed given).
    Wait,
    /// It is where it was asked to be.
    Arrive,
    /// No open way it fits through leads there.
    Blocked,
    /// Walk straight to this point in its current region.
    Walk([i64; 2]),
    /// Pass through this portal now.
    Pass(EntityId),
    /// Step into this place without walls, here (Amendment A-30).
    Enter(EntityId),
    /// Step out of the place without walls one is in, into the place around it.
    Leave,
}

impl Travel {
    /// Decide one traveller's step from `spot`, where it has got to. `taken` says whether an
    /// opening is already being passed at that moment.
    fn step_for(
        &self,
        plan: &mut Planner,
        body: EntityId,
        spot: Spot,
        taken: &dyn Fn(EntityId) -> bool,
    ) -> Step {
        let view = plan.view;
        let Some(Value::Entity(target)) = view.read(FactKey::new(body, TRAVEL_TO)).map(|f| f.value)
        else {
            return Step::Wait;
        };
        let speed = view
            .read(FactKey::new(body, TRAVEL_SPEED))
            .and_then(|f| f.value.as_int())
            .unwrap_or(0);
        // Only a free body can travel, and only at some speed: an intent without either can
        // never be carried out, and the decider is told so rather than left waiting (sweep D5).
        if speed <= 0 || !is_true(view, body, MOBILE) {
            return Step::Blocked;
        }
        let Spot { here, at } = spot;
        // On rough ground a leg is short, so that a walker stays on it — or as long as a tick's
        // walk, for where it is within a tick no one sees.
        let most = match self.rules.moments() {
            1 => 0,
            n => self.rules.reach_in(n, speed),
        };

        // Where must it be? Inside a place, or beside a thing.
        let (goal_region, approach) = if plan.is_place(target) {
            (target, None)
        } else {
            let Some(region) = container_of(view, target) else {
                return Step::Blocked;
            };
            (region, Some(target))
        };
        // A waypoint where the body already stands is no step at all: it can get no closer, and
        // is as blocked as one with no way — told so, rather than left waiting for a leg that
        // never begins.
        let walk =
            |plan: &mut Planner, goal: [i64; 3], stop: i64, thing: Option<EntityId>| match plan
                .next_waypoint(here, body, at, goal, stop, thing)
            {
                Some(w) => match cap_on_terrain(view, here, at, w, most) {
                    w if w == [at[0], at[1]] => Step::Blocked,
                    w => Step::Walk(w),
                },
                None => Step::Blocked,
            };
        if here == goal_region {
            let Some(thing) = approach else {
                return Step::Arrive;
            };
            let goal = local_position(view, thing);
            // To stand clear of it, not beside it (Amendment A-57).
            let clear = view
                .read(FactKey::new(body, TRAVEL_CLEAR))
                .and_then(|f| f.value.as_int());
            if let Some(clear) = clear {
                let far = clear + radius(view, body) + radius(view, thing);
                return match plan.clear_of(here, body, at, goal, far) {
                    Some(w) => Step::Walk(cap_on_terrain(view, here, at, w, most)),
                    None => Step::Arrive,
                };
            }
            let reach = radius(view, body) + radius(view, thing) + ARRIVAL_TOLERANCE;
            if flat_distance(at, goal) <= reach {
                return Step::Arrive;
            }
            return walk(plan, goal, reach - ARRIVAL_TOLERANCE, Some(thing));
        }

        // Another region: the way out, through openings it fits that are open and in reach, or
        // across the edge of a place without walls (Amendment A-30).
        let Some(route) = plan.route(body, here, goal_region) else {
            return Step::Blocked;
        };
        let portal = match route[0] {
            Way::Portal(portal) => portal,
            Way::Into(inner) => {
                let edge = way_in(view, inner, at);
                if flat_distance(at, edge) <= ARRIVAL_TOLERANCE {
                    return Step::Enter(inner);
                }
                return walk(plan, edge, 0, None);
            }
            Way::OutOf => {
                let edge = way_out(view, here, at);
                if flat_distance(at, edge) <= ARRIVAL_TOLERANCE {
                    return Step::Leave;
                }
                return walk(plan, edge, 0, None);
            }
        };
        let door = local_position(view, portal);
        if flat_distance(at, door) <= ARRIVAL_TOLERANCE {
            let dest = portal_destination(view, portal);
            let partner = dest.and_then(|d| far_side(view, portal, d));
            if taken(portal) || partner.is_some_and(taken) {
                return Step::Wait;
            }
            return Step::Pass(portal);
        }
        walk(plan, door, 0, None)
    }
}

/// On terrain, a leg is at most half a sample spacing long. A leg is a straight line and ground
/// is curved, so a long leg over a hill would cut through it or float above a hollow; short legs
/// keep a walker on the ground (sweep D10) at the cost of a few more writes per journey. A leg of
/// `most` is allowed whatever the ground: one that is over within a tick, and seen by no one.
fn cap_on_terrain(
    view: &dyn CommittedView,
    frame: EntityId,
    at: [i64; 3],
    w: [i64; 2],
    most: i64,
) -> [i64; 2] {
    let Some(sp) = crate::terrain::spacing(view, frame) else {
        return w;
    };
    let limit = (sp / 2).max(most).max(1);
    let len = flat_distance(at, [w[0], w[1], at[2]]);
    if len <= limit {
        return w;
    }
    [
        at[0] + ((w[0] - at[0]) as i128 * limit as i128 / len as i128) as i64,
        at[1] + ((w[1] - at[1]) as i128 * limit as i128 / len as i128) as i64,
    ]
}

impl System for Travel {
    fn id(&self) -> SystemId {
        SystemId::new("physical.travel")
    }
    fn reads(&self) -> &'static [FactType] {
        TRAVEL_READS
    }
    fn writes(&self) -> &'static [FactType] {
        TRAVEL_WRITES
    }
    fn cadence(&self) -> Cadence {
        Cadence::EveryTick
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let mut out = Vec::new();
        // The openings being passed, each at which moment of the tick.
        let mut taken: BTreeSet<(EntityId, i64)> = BTreeSet::new();
        let mut plan = Planner::new(view, self.rules);
        // Ascending id: when two bodies reach one opening at one moment, the lower id goes first.
        for body in view.entities_with(TRAVEL_TO) {
            for (fact, change, cause) in self.journey(&mut plan, body, &mut taken) {
                let key = FactKey::new(body, fact);
                out.push(
                    Proposal::new(self.id(), key, ctx.basis_tick(), change, Cause::new(cause))
                        .because(FactKey::new(body, TRAVEL_TO)),
                );
            }
        }
        out
    }
}

impl Travel {
    /// What comes of one tick of `body`'s journey: step after step, for as many moments as the
    /// tick holds (Amendment A-69).
    fn journey(
        &self,
        plan: &mut Planner,
        body: EntityId,
        taken: &mut BTreeSet<(EntityId, i64)>,
    ) -> Vec<(FactType, Change, &'static str)> {
        let view = plan.view;
        let rules = &self.rules;
        let height = rules.step_height_cm;
        let speed = view
            .read(FactKey::new(body, TRAVEL_SPEED))
            .and_then(|f| f.value.as_int())
            .unwrap_or(0);
        let mut changes: Vec<(FactType, Change, &'static str)> = Vec::new();
        let was_blocked = is_true(view, body, TRAVEL_BLOCKED);
        let blocked = |changes: &mut Vec<(FactType, Change, &'static str)>| {
            if !was_blocked {
                let yes = Change::Set(Value::Bool(true));
                changes.push((TRAVEL_BLOCKED, yes, "way_blocked"));
            }
        };
        let can_go = speed > 0 && is_true(view, body, MOBILE);
        if can_go && (is_moving(view, body) || !supported(view, body, height)) {
            return changes;
        }
        let Some(here) = container_of(view, body) else {
            blocked(&mut changes);
            return changes;
        };
        let start = Spot {
            here,
            at: local_position(view, body),
        };
        let mut spot = start;
        // Where it came into the place it is in, the last way it changed places, and the way it
        // last faced.
        let mut from = start.at;
        let mut crossed: Option<&'static str> = None;
        // Everything it passed on the way (Amendment A-71).
        let mut came_by: BTreeSet<EntityId> = BTreeSet::new();
        let mut facing: Option<i64> = None;
        let mut stopped = false;
        let moments = rules.moments();
        let mut now = 0;
        while now < moments {
            let step = self.step_for(plan, body, spot, &|p| taken.contains(&(p, now)));
            if was_blocked && now == 0 && !matches!(step, Step::Blocked | Step::Wait) {
                changes.push((TRAVEL_BLOCKED, Change::Tombstone, "way_open"));
            }
            match step {
                Step::Wait => now += 1,
                Step::Blocked => {
                    blocked(&mut changes);
                    break;
                }
                Step::Arrive => {
                    changes.push((TRAVEL_TO, Change::Tombstone, "arrived"));
                    if view.read(FactKey::new(body, TRAVEL_CLEAR)).is_some() {
                        changes.push((TRAVEL_CLEAR, Change::Tombstone, "arrived"));
                    }
                    stopped = true;
                    break;
                }
                Step::Walk(to) => {
                    let end = self.footing(view, body, spot, to);
                    facing = compass(end[0] - spot.at[0], end[1] - spot.at[1]).or(facing);
                    let dist = distance(spot.at, end);
                    let speed = plan.pace(spot.here, spot.at, end, speed);
                    let takes = rules.moments_for(dist, speed);
                    if takes <= moments - now && moments > 1 {
                        spot.at = end;
                        now += takes;
                        // Off a ledge: the rest is gravity's.
                        if !self.stands(view, body, spot) {
                            break;
                        }
                        continue;
                    }
                    if now == 0 {
                        // A leg of a tick or more, as one segment. Where ticks are long it ends on
                        // a whole one, and what is left of the way is walked in the tick after.
                        let whole = takes / moments * moments;
                        let end = if moments > 1 && whole < takes {
                            self.part_way(view, body, spot, end, rules.reach_in(whole, speed))
                        } else {
                            end
                        };
                        for (key, change) in depart(view, body, end, speed, &rules.clock) {
                            changes.push((key.fact_type, change, "walk"));
                        }
                        if let Some(facing) = facing {
                            changes.push((HEADING, Change::Set(Value::Int(facing)), "walk"));
                        }
                        return changes;
                    }
                    // As far as the rest of the tick takes it.
                    let far = rules.reach_in(moments - now, speed);
                    spot.at = self.part_way(view, body, spot, end, far);
                    break;
                }
                Step::Pass(portal) => {
                    let dest =
                        portal_destination(view, portal).expect("a routed portal leads somewhere");
                    let face = far_side(view, portal, dest);
                    taken.insert((portal, now));
                    came_by.insert(portal);
                    came_by.extend(face);
                    if let Some(q) = face {
                        taken.insert((q, now));
                    }
                    // Emerge at the far face: its spot in the destination — a window's sill, a
                    // doorway's threshold. Gravity takes it from there if that is off the floor.
                    spot = Spot {
                        here: dest,
                        at: face.map_or([0; 3], |q| local_position(view, q)),
                    };
                    (from, crossed) = (spot.at, Some("pass_through"));
                    now += 1;
                    if !self.stands(view, body, spot) {
                        break;
                    }
                }
                Step::Enter(_) | Step::Leave => {
                    let into = match step {
                        Step::Enter(inner) => Some(inner),
                        _ => container_of(view, spot.here),
                    };
                    let Some(into) = into else { break };
                    came_by.insert(match step {
                        Step::Enter(inner) => inner,
                        _ => spot.here,
                    });
                    let why = match step {
                        Step::Enter(_) => "entered",
                        _ => "left",
                    };
                    spot = Self::across_the_edge(view, spot, into);
                    (from, crossed) = (spot.at, Some(why));
                    now += 1;
                    if !self.stands(view, body, spot) {
                        break;
                    }
                }
            }
        }
        // Where it has got to: the place, and the last of the way in it as a leg a tick long.
        let had_leg = segment(view, body).is_some();
        let still = spot == start;
        if spot.here != start.here || crossed.is_some() {
            let place = Change::Set(Value::Entity(spot.here));
            changes.push((CONTAINED_IN, place, crossed.unwrap_or("walk")));
        }
        if !came_by.is_empty() {
            let before: BTreeSet<EntityId> = view
                .read_all(FactKey::new(body, crate::schema::CAME_BY))
                .into_iter()
                .filter_map(|f| match f.value {
                    Value::Entity(e) => Some(e),
                    _ => None,
                })
                .collect();
            for gone in before.difference(&came_by) {
                let gone = Change::Remove(Value::Entity(*gone));
                changes.push((crate::schema::CAME_BY, gone, "another_way"));
            }
            for passed in came_by.difference(&before) {
                let passed = Change::Add(Value::Entity(*passed));
                changes.push((crate::schema::CAME_BY, passed, "came_by"));
            }
        }
        if still && crossed.is_none() {
            if stopped && had_leg {
                for (key, change) in halt(view, body) {
                    changes.push((key.fact_type, change, "arrived"));
                }
            }
            return changes;
        }
        let leg = !stopped && from != spot.at;
        let why = match crossed {
            Some(why) if from == spot.at => why,
            _ if stopped => "arrived",
            _ => "walk",
        };
        let at = if leg { from } else { spot.at };
        changes.push((POSITION, Change::Set(Value::Vec3(at)), why));
        if leg {
            let tick = view.tick() as i64;
            changes.push((MOTION_TARGET, Change::Set(Value::Vec3(spot.at)), why));
            changes.push((MOTION_START, Change::Set(Value::Int(tick)), why));
            changes.push((MOTION_END, Change::Set(Value::Int(tick + 1)), why));
        } else if had_leg {
            for fact in [MOTION_TARGET, MOTION_START, MOTION_END] {
                changes.push((fact, Change::Tombstone, why));
            }
        }
        if let Some(facing) = facing {
            changes.push((HEADING, Change::Set(Value::Int(facing)), "walk"));
        }
        changes
    }

    /// Whether `body`, got to `spot`, stands on something there.
    fn stands(&self, view: &dyn CommittedView, body: EntityId, spot: Spot) -> bool {
        let under = support_at(view, spot.here, spot.at, self.rules.step_height_cm, &[body]);
        spot.at[2] - under <= SUPPORT_TOLERANCE
    }

    /// The point `body` walks to when it goes from `spot` to `[x, y]`: on whatever is underfoot
    /// there. The one exception is a walker standing on top of something solid — a roof, a boulder
    /// — whose waypoint lies more than a step below: it goes on level, off the edge, and gravity
    /// takes it when the leg ends (a leg is walked through; gravity acts between legs). Walking
    /// down a slope is not a ledge: the planner has already judged the ground walkable, so the
    /// walker follows it down.
    fn footing(
        &self,
        view: &dyn CommittedView,
        body: EntityId,
        spot: Spot,
        [x, y]: [i64; 2],
    ) -> [i64; 3] {
        let Spot { here, at } = spot;
        let step = self.rules.step_height_cm;
        let below = support_at(view, here, [x, y, at[2]], step, &[body]);
        let on_top_of_something =
            support_at(view, here, at, step, &[body]) > ground(view, here, at[0], at[1]) + 1;
        let z = if on_top_of_something && at[2] - below > step {
            at[2]
        } else {
            below
        };
        [x, y, z]
    }

    /// The point `far` along the way from `spot` to `end`, on the ground there.
    fn part_way(
        &self,
        view: &dyn CommittedView,
        body: EntityId,
        spot: Spot,
        end: [i64; 3],
        far: i64,
    ) -> [i64; 3] {
        let len = distance(spot.at, end);
        if far >= len {
            return end;
        }
        let along = |i: usize| {
            spot.at[i] + ((end[i] - spot.at[i]) as i128 * far as i128 / len as i128) as i64
        };
        self.footing(view, body, spot, [along(0), along(1)])
    }

    /// Where one stands on having stepped across the edge of a place without walls into `into`,
    /// the place within or around it (Amendment A-30): the same spot, in the frame on the other
    /// side.
    fn across_the_edge(view: &dyn CommittedView, spot: Spot, into: EntityId) -> Spot {
        let Spot { here, at } = spot;
        let mut position = if container_of(view, here) == Some(into) {
            let origin = local_position(view, here);
            let turned = rotate(crate::space::heading(view, here), at);
            [
                origin[0] + turned[0],
                origin[1] + turned[1],
                origin[2] + turned[2],
            ]
        } else {
            let origin = local_position(view, into);
            let turn = crate::space::heading(view, into);
            rotate(
                (36_000 - turn).rem_euclid(36_000),
                [at[0] - origin[0], at[1] - origin[1], at[2] - origin[2]],
            )
        };
        // Between one country and another the ground slopes, however far apart they lie
        // (Amendment A-68): one walks down into the fens, and does not step off an edge.
        let country = |place| view.read(FactKey::new(place, ELEVATION)).is_some();
        if (country(into) || country(here)) && !has_terrain(view, into) {
            position[2] = 0;
        }
        Spot {
            here: into,
            at: position,
        }
    }
}
