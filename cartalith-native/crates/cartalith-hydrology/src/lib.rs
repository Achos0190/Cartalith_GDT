//! flow accumulation, river network, channel width
//!
//! Ported in pipeline order starting Phase 1 (MVP_SCOPE.md).

pub mod tile;
pub mod rough;

pub use rough::Roughness;

use rayon::prelude::*;

// `js_atan2` -- `Math.atan2` as V8 computes it, which is FDLIBM's
// `__ieee754_atan2` and not the platform libm `f64::atan2` reaches. It was
// written here because this is where the live bug was (`build_channels` below
// was picking the wrong receiver cell), and `JS_SEMANTICS_AUDIT.md` §5 recorded
// at the time that a private module here was an *eighth* copy site for the
// FDLIBM family and the wrong steady state. It now lives in
// `cartalith-jsmath`, where `cartalith-terrain` and `cartalith-urban` -- which
// both needed `atan2` and neither of which could see this module -- reach it
// too. The two `node`-derived goldens moved with it, unchanged, which is the
// check that the move was pure.
// Our own maths, not the platform's: one seed gives one world on every device (Ruling LE, FX-10b/c).
use cartalith_jsmath::{js_atan2, js_cos, js_exp, js_hypot, js_log, js_min, js_pow, js_sin};
use cartalith_terrain::d8_table;

/// Descending-height, ascending-index-on-tie comparison — the ordering
/// [`flow_sort_desc`] must produce. **The oracle, not the implementation**:
/// this is what `compute_flow` used to sort by directly, kept as the
/// reference definition the radix sort is tested against
/// (`flow_sort_desc_is_element_identical_to_the_comparison_sort`).
///
/// JS explicitly normalizes `-0.0`'s sort key to match `+0.0`
/// (`if(b===0x80000000) b=0`), which `f32::total_cmp` does not do on its
/// own (`total_cmp` treats `-0.0 < +0.0`) — normalized here before
/// comparing.
#[cfg(test)]
fn flow_cmp_desc(a: f32, b: f32) -> std::cmp::Ordering {
    let na = if a == 0.0 { 0.0f32 } else { a };
    let nb = if b == 0.0 { 0.0f32 } else { b };
    nb.total_cmp(&na)
}

/// `_flowRadixSortDesc()` (reference HTML lines 4846-4861): a stable LSD
/// radix sort over the raw `f32` bit patterns, producing cell indices in
/// descending height with ties in ascending index.
///
/// **Why this is a legitimate substitution at all.** Flow accumulation is
/// downstream of the heightmap pixels, so per `PROVENANCE.md` only the
/// *ordering guarantee* is part of the parity contract, not the sort
/// algorithm — the reference's own comment says the same thing from the
/// other side, calling its radix sort "BIT-IDENTICAL to the old
/// `order.sort((a,b)=>field[b]-field[a])` … by construction." This port
/// carried the comparison form until now; the reference replaced it in
/// v0.148 after measuring the comparator sort as *"the single hottest
/// `generate()` line"* (~1,005 ms per call at 2048², 1,005 → 120 ms).
///
/// **The key transform, verbatim from the reference.** Three steps on the
/// `u32` bit pattern:
/// 1. `if b == 0x8000_0000 { b = 0 }` — canonicalise `-0.0` to `+0.0`.
///    Without this one line the radix would order them deterministically by
///    sign and split a tie the comparator treats as equal.
/// 2. sign-flip so ascending `u32` means ascending `f32`: negatives get
///    `!b`, non-negatives get `b | 0x8000_0000`. (This is the same total
///    order `f32::total_cmp` implements, NaNs included — checked, not
///    assumed: `+NaN` maps above `+inf` and `-NaN` below `-inf` under both.)
/// 3. `!b` — invert, so ascending `u32` now means **descending** `f32`.
///
/// **Stability is load-bearing, and it is a property of the construction,
/// not an accident.** Counting sort per byte is stable, and the initial
/// permutation is ascending index, so equal keys come out in ascending
/// index order — matching JS's spec-stable `Array#sort`. Tie order is not
/// cosmetic: equal-height cells draining into one receiver add their
/// `f32` discharge in this order, and float addition rounding depends on
/// it (`cartalith-rust-conventions`: do not reorder float operations).
///
/// Four 8-bit passes end back in the buffer they started in, so the result
/// is `src` after the last swap, not a fixed one of the two.
fn flow_sort_desc(field: &[f32], n: usize) -> Vec<u32> {
    assert!(
        n <= u32::MAX as usize,
        "flow_sort_desc indexes cells with u32; {n} cells is beyond that (a >4-billion-cell grid is not a shape this engine ships)"
    );
    let mut keys = vec![0u32; n];
    for (key, &v) in keys.iter_mut().zip(&field[..n]) {
        let mut b = v.to_bits();
        if b == 0x8000_0000 {
            b = 0;
        }
        b = if b & 0x8000_0000 != 0 { !b } else { b | 0x8000_0000 };
        *key = !b;
    }

    let mut src: Vec<u32> = (0..n as u32).collect();
    let mut dst = vec![0u32; n];
    let mut cnt = [0u32; 256];
    for shift in [0u32, 8, 16, 24] {
        cnt.fill(0);
        for &k in &keys {
            cnt[((k >> shift) & 255) as usize] += 1;
        }
        let mut sum = 0u32;
        for c in cnt.iter_mut() {
            let here = *c;
            *c = sum;
            sum += here;
        }
        for &id in &src {
            let bucket = &mut cnt[((keys[id as usize] >> shift) & 255) as usize];
            dst[*bucket as usize] = id;
            *bucket += 1;
        }
        std::mem::swap(&mut src, &mut dst);
    }
    src
}

/// `computeFlow()` (reference HTML lines 4862-4890): D8 steepest-descent
/// flow accumulation. Processes cells in descending-height order so that
/// by the time a cell is visited, every upstream contribution has already
/// accumulated into it (classic drainage-order trick) — each cell then
/// pushes its full accumulated flow to its single steepest downhill
/// neighbor.
///
/// `useRain=true` seeds discharge from rainfall (mean-normalized, floor
/// `0.05`) rather than bare cell count — rivers accumulate runoff, not
/// area (Whipple & Tucker 1999). `useRain=false` (the `acc.fill(1)`
/// path) is the area-only seeding `computeFlow()`'s first call in
/// `generate()` uses, before climate exists yet.
///
/// `acc[best]+=acc[i]` is the same "multiple cells can write to one
/// target within a pass" trap `erode_thermal`'s `delta[j]+=` needed —
/// a downhill cell can receive accumulated flow from several different
/// upstream cells, each JS write rounding to `f32` individually. Kept as
/// per-write rounding here too, not an `f64` accumulator.
///
/// NOT parallelized (`CPU_MULTITHREADING_SCOPE.md`): the descending-order
/// accumulation loop below is exactly the flow-accumulation hazard this
/// project's own scope docs already named — each cell scatters into its
/// single downstream receiver in strict descending-height order, a genuine
/// wavefront dependency, confirmed here rather than assumed. `sm` is also
/// a running sum (not a max), so left sequential for the same
/// floating-point-reordering reason `stream_power_kernel::ss` is. Only the
/// per-cell receivers (and, beside them, the sort) run in parallel
/// (2026-11-15), which moves no value.
pub fn compute_flow(gw: usize, gh: usize, field: &[f32], rain: Option<&[f32]>, use_rain: bool, world: bool) -> Vec<f32> {
    compute_flow_with(gw, gh, field, rain, use_rain, world, None)
}

/// [`compute_flow`] with an optional [`Roughness`] (Ruling ER, the world's
/// `rough_routing`): with `None` it is `compute_flow` itself, the same code
/// path cell for cell (the goldens' path); with `Some` each cell's receiver is
/// [`rough::rough_receiver`]'s pick instead of [`d8_receiver`]'s. Both pick a
/// strictly lower neighbour, so the descending-height accumulation order is
/// valid for either. Must never be handed a roughness on a JS-parity path.
pub fn compute_flow_with(gw: usize, gh: usize, field: &[f32], rain: Option<&[f32]>, use_rain: bool, world: bool, rough: Option<&Roughness>) -> Vec<f32> {
    let n = gw * gh;
    // Every cell's receiver, in parallel, while the (serial) radix sort runs
    // beside it; then the accumulation alone in the serial descending order
    // (2026-11-15, `PERFORMANCE_BENCHMARKS.md` §12.6). The receiver is a pure
    // function of `field` (and the roughness noise), so computing it ahead
    // changes no value; the additions into each `acc[best]` still happen in
    // exactly the reference's order, which is what decides their f32
    // rounding. `rayon::join` returns both results whatever ran first.
    let (order, recv) = rayon::join(|| flow_sort_desc(field, n), || flow_receivers_with(field, gw, gh, world, rough));

    let mut acc = vec![0f32; n];
    if use_rain {
        let rain = rain.expect("rain field required when use_rain is true");
        let mut sm = 0.0f64;
        for i in 0..n {
            let r = (rain[i] as f64).max(0.05);
            acc[i] = r as f32;
            sm += r;
        }
        let k = n as f64 / sm.max(1e-6);
        // Per-cell rescale, independent -- safe.
        acc.par_iter_mut().for_each(|v| *v = (*v as f64 * k) as f32);
    } else {
        acc.fill(1.0);
    }

    for &i in &order {
        let i = i as usize;
        let best = recv[i];
        if best >= 0 {
            let best = best as usize;
            acc[best] = (acc[best] as f64 + acc[i] as f64) as f32;
        }
    }

    acc
}

/// The depression-filled **routing surface** that integrated drainage routes
/// over (`RC_ENGINE_CHANGES.md` §6g, the source's `buildRoutingSurface`,
/// v2.41; default-on in the source from v2.59, §6k).
///
/// **Not a line-by-line port.** The source's JavaScript postdates every
/// reference snapshot in this repository (v2.10/v2.11), so there is nothing to
/// diff against. What §6g specifies — and what this implements — is the
/// standard published algorithm it names: Barnes, Lehman & Mulla (2014),
/// *Priority-Flood: An Optimal Depression-Filling and Watershed-Labeling
/// Algorithm for Digital Elevation Models*, Algorithm 3, "Priority-Flood+ε",
/// in the shape of Barnes' own RichDEM implementation (`PriorityFloodEpsilon`,
/// including its equal-elevation check that pops the open queue before the pit
/// queue). The spec's disclosed before/after numbers are the validation
/// target, not the algorithm.
///
/// - **Seeds**: every sub-sea cell (`field < sea`) and every map edge — the
///   `y` edges always, the `x` edges only when not wrapping, since a
///   cylindrical world has no east/west boundary for water to leave by (the
///   same `x`-wraps/`y`-does-not rule [`d8_receiver`] applies). Seeds keep
///   their own height.
/// - **The ε tilt is the whole fix** (§6g: "a fill without the tilt is not a
///   fix"). A plain fill leaves a basin flat, and [`d8_receiver`] requires a
///   *strictly* positive drop, so a flat terminates accumulation exactly as
///   the pit did. Each raised cell takes `next_up` of the cell it was reached
///   from — the smallest representable `f32` step, which is Barnes' own
///   `nextafter` — so every non-seed cell ends with a neighbour strictly below
///   it and every land cell drains, by a strictly descending chain, to a seed.
///   At `f32` in `[0.25, 1)` one step is at most `5.96e-8` of the normalised
///   range: a flat 1 000 cells across rises by `6e-5`, i.e. 0.24 m at the
///   default 4 000 m peak.
/// - **It never modifies the heightmap.** The return value is a separate grid;
///   the terrain keeps its pits, so the water-body classifier still reads the
///   real surface and a lake stays a lake, while routing sees it filled and a
///   river flows *through* it to its outflow. Cells outside every depression
///   come back bit-identical to `field`.
///
/// Deterministic: the open queue orders by `(height, index)`, height taken
/// under the same total-order bit transform [`flow_sort_desc`] uses, so equal
/// heights pop in ascending index whatever the heap's internal layout.
///
/// Seeds whose eight neighbours are all seeds are never pushed — popping one
/// could only visit closed cells — so the heap holds the coastline and the map
/// edge, not the ocean. `O(n log n)` worst case.
///
/// This is [`build_routing_surface_with`] at [`FillTilt::Breadth`], the tilt
/// every golden and every world made before the 2026-11-13 basin-routing
/// change routes over.
pub fn build_routing_surface(field: &[f32], gw: usize, gh: usize, sea: f64, world: bool) -> Vec<f32> {
    build_routing_surface_with(field, gw, gh, sea, world, FillTilt::Breadth)
}

/// **How [`build_routing_surface_with`] tilts the ground it fills**, which
/// decides where water goes inside a filled depression. Both give every filled
/// cell a neighbour strictly below it, so every land cell drains to a seed
/// either way; they differ in which neighbour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FillTilt {
    /// **Breadth-first from the spill, one `f32` ULP a ring**: Barnes, Lehman
    /// & Mulla (2014)'s Priority-Flood+ε with its first-in-first-out pit queue
    /// (RichDEM's `PriorityFloodEpsilon`). A filled cell's height is the spill
    /// plus its ring count from the spill, a chessboard distance, so every
    /// cell's lowest neighbour is one ring nearer the spill: water crosses the
    /// basin on shortest grid paths, parallel runs on a grid axis that join
    /// 45-degree diagonals, and on such a diagonal only one neighbour is lower,
    /// so not even rough routing can bend it. Measured as the owner's
    /// 2026-11-13 comb (`DELTA_GEOMETRY_RESEARCH.md` section 14). The
    /// reference-path and pre-change tilt, kept for them by control flow.
    #[default]
    Breadth,
    /// **The basin's own floor first, in chamfer steps** (owner Ruling EV,
    /// 2026-11-13: the basin-routing switch, `WorldParams::basin_routing`). The pit queue is a
    /// priority queue on the cell's OWN terrain height (then its raised
    /// height, then its index), so from the spill the fill runs down the
    /// lowest ground to the basin's floor and spreads up from there, the way a
    /// basin fills and spills; a cell is raised by [`FLOOR_TILT_ORTH_ULPS`]
    /// ULPs above the cell that reached it orthogonally and
    /// [`FLOOR_TILT_DIAG_ULPS`] diagonally, so the raised heights grow like a
    /// Euclidean distance, not a chessboard one. Water inside the basin then
    /// runs down its real slopes to its floor (and through each nested
    /// sub-basin's sill) and leaves by one path to the spill: least-cost
    /// routing through the depression (Metz, Mitasova & Harmon 2011,
    /// *Hydrology and Earth System Sciences* 15, 667-678), carried as an ε
    /// tilt so every consumer's steepest-descent or rough receiver follows it.
    /// A cell has several strictly lower neighbours almost everywhere, so
    /// rough routing can turn the flow, and no diagonal ruler line is forced.
    /// Its rise is larger than Breadth's, so it also fills a little more over
    /// a basin's rim and can capture a basin behind a low saddle
    /// ([`build_routing_surface_with`]'s doc has the measurement).
    Floor,
}

/// The [`FillTilt::Floor`] raise of a cell reached **orthogonally**, in `f32`
/// ULPs above the cell it was reached from. With [`FLOOR_TILT_DIAG_ULPS`] it
/// is Borgefors (1986)'s 5-7 chamfer (*Computer Vision, Graphics, and Image
/// Processing* 34, 344-371): 7/5 = 1.4 against the diagonal's true 1.414, so
/// a raised height grows like Euclidean distance within about 2 %, and a
/// steepest-descent pick compares a drop per distance of 5 orthogonally and
/// 4.95 diagonally: nearly isotropic, where a 1-and-1 step makes every
/// diagonal cell's only lower neighbour its diagonal one. Integer steps keep
/// the tilt exact in `f32` (`next_up`, no real-valued ε). Cost: the tilt rises
/// up to 7 ULPs a step instead of 1 (measured in `DELTA_GEOMETRY_RESEARCH.md`
/// section 14: under 1 m above the spill at a 4 000 m peak on the four
/// measured worlds), and a larger rise is a larger creep over a basin's rim
/// ([`build_routing_surface_with`]'s doc has what that moves). Labelled
/// judgement on the published weights.
pub const FLOOR_TILT_ORTH_ULPS: u32 = 5;

/// The [`FillTilt::Floor`] raise of a cell reached **diagonally**, in `f32`
/// ULPs; see [`FLOOR_TILT_ORTH_ULPS`] for why 7.
pub const FLOOR_TILT_DIAG_ULPS: u32 = 7;

/// `v` raised by `k` representable `f32` steps (`next_up` `k` times): exact,
/// monotone and the same on every machine.
fn next_up_by(v: f32, k: u32) -> f32 {
    let mut x = v;
    for _ in 0..k {
        x = x.next_up();
    }
    x
}

/// [`build_routing_surface`] with the tilt chosen: [`FillTilt::Breadth`] is
/// that function exactly (the same statements: a first-in-first-out pit queue
/// and one `next_up` a step); [`FillTilt::Floor`] processes the pit queue by
/// the cell's own terrain height and raises in chamfer steps (see the
/// variant's doc). The seeds, the open queue, RichDEM's equal-height tie rule
/// (checked against the pit queue's next cell) and the raise test
/// (`surf[j] <= up`) are shared.
///
/// **The two tilts do not always fill the same depressions to the same
/// spill** (corrected 2026-11-13, after a verifier disproved the claim that
/// they did). The raise test compares a neighbour's terrain with the RAISED
/// height of the cell that reached it, so a cell standing less than the
/// tilt's rise above a spill is filled with the depression -- the creep every
/// Priority-Flood+ε has (Barnes, Lehman & Mulla 2014) -- and the Floor tilt
/// rises 5 to 7 ULPs a step along floor-first paths where Breadth rises one
/// ULP a ring: on the four worlds of `DELTA_GEOMETRY_RESEARCH.md` section 14,
/// at most 0.94 m above a spill at a 4 000 m peak against Breadth's 0.06 m.
/// So Floor fills a few more rim cells, and where a saddle stands within its
/// rise it tops the saddle and the basin behind drains through this basin's
/// spill instead of its own
/// (`the_floor_tilt_can_capture_a_basin_behind_a_saddle_within_its_rise`).
/// Measured on those worlds' final fields (`river_basin_routing_measurement.rs`,
/// `floor_tilt_against_breadth_on_the_final_field`, `use_gpu` off): Floor
/// raises 577 to 1 991 cells Breadth leaves at their terrain and Breadth none
/// that Floor leaves, and 0.056 to 0.090 % of land cells drain to another seed.
///
/// **The `open` queue holds one packed `u64` a cell** (Ruling JP,
/// `PERFORMANCE_TECHNIQUES_RESEARCH.md` sections 6.2 and 7.2): the order key
/// in the high 32 bits, the cell index in the low 32. `(key << 32) | index`
/// orders exactly as the pair `(key, index)` did (the key is compared first,
/// then the index, for every key and index below 2^32, which the grid sizes
/// this port offers stay under), so the heap makes the same comparisons and
/// pops the same cell sequence; it is one 8-byte compare instead of a
/// two-field one, and the heap's entries are half the size. A pit-queue
/// comparison reads the key back with `>> 32`. `routing_surface_tests` holds
/// the whole surface to the previous form on noisy fields, both tilts, wrapped
/// and not.
///
/// **Must never** lower a cell, change a cell no fill reaches (a cell more
/// than a tilt step above every raised cell beside it when the fill comes to
/// it, which on a field with nothing enclosed is every cell: those come back
/// bit-identical to `field`), leave a non-seed cell without a strictly lower
/// neighbour, or depend on anything but its arguments: every filled cell is
/// raised strictly above the cell that reached it, and every cell the open
/// queue keeps is higher than the cell that reached it.
///
/// **Not one flood with `cartalith_civ::build_water_bodies`** (`DECISIONS.md` §7o; REFACTOR_PLAN.md D-9): that one
/// draws the lakes with the reference's own heap and raise; its doc says what a merge would move.
pub fn build_routing_surface_with(field: &[f32], gw: usize, gh: usize, sea: f64, world: bool, tilt: FillTilt) -> Vec<f32> {
    use std::cmp::Reverse;
    use std::collections::{BinaryHeap, VecDeque};

    let n = gw * gh;
    let mut surf = field[..n].to_vec();
    if n == 0 {
        return surf;
    }
    let key = |v: f32| -> u32 {
        let mut b = v.to_bits();
        if b == 0x8000_0000 {
            b = 0;
        }
        if b & 0x8000_0000 != 0 { !b } else { b | 0x8000_0000 }
    };
    // Up to eight neighbours of `i`, `x` wrapping under `world`; returns the count.
    let neighbours = |i: usize, out: &mut [usize; 8]| -> usize {
        let (x, y) = ((i % gw) as i64, (i / gw) as i64);
        let mut k = 0;
        for dy in -1i64..=1 {
            let ny = y + dy;
            if ny < 0 || ny >= gh as i64 {
                continue;
            }
            for dx in -1i64..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let mut nx = x + dx;
                if world {
                    nx = cartalith_jsmath::wrap_index(nx, gw as i64);
                } else if nx < 0 || nx >= gw as i64 {
                    continue;
                }
                let j = (ny * gw as i64 + nx) as usize;
                // A 1- or 2-wide wrapped grid reaches a cell through both
                // sides; visiting it twice is harmless, but never itself.
                if j != i {
                    out[k] = j;
                    k += 1;
                }
            }
        }
        k
    };

    let mut closed = vec![false; n];
    for (i, c) in closed.iter_mut().enumerate() {
        let (x, y) = (i % gw, i / gw);
        *c = (field[i] as f64) < sea || y == 0 || y + 1 == gh || (!world && (x == 0 || x + 1 == gw));
    }
    let mut nb = [0usize; 8];
    let mut open: BinaryHeap<Reverse<u64>> = BinaryHeap::new();
    // See the function's doc: one comparison orders (key, index) as the pair did.
    let pack = |k: u32, i: u32| -> u64 { ((k as u64) << 32) | i as u64 };
    for i in 0..n {
        if closed[i] {
            let k = neighbours(i, &mut nb);
            if nb[..k].iter().any(|&j| !closed[j]) {
                open.push(Reverse(pack(key(surf[i]), i as u32)));
            }
        }
    }

    // Breadth's first-in-first-out pit queue, or Floor's pit queue ordered by
    // (terrain height, raised height, index) -- the terrain height read from
    // `field`, which raising never touches. Only the tilt's own one is used.
    let floor = tilt == FillTilt::Floor;
    let mut pit: VecDeque<u32> = VecDeque::new();
    let mut floor_pit: BinaryHeap<Reverse<(u32, u32, u32)>> = BinaryHeap::new();
    loop {
        let front = if floor { floor_pit.peek().map(|&Reverse((_, _, p))| p) } else { pit.front().copied() };
        let c = match (front, open.peek().copied()) {
            // RichDEM's tie rule: an open cell at exactly the pit front's
            // height goes first, so a flat that meets unraised ground of the
            // same height drains into it rather than being raised over it.
            (Some(p), Some(Reverse(top))) if (top >> 32) as u32 == key(surf[p as usize]) => {
                open.pop();
                top as u32
            }
            (Some(p), _) => {
                if floor {
                    floor_pit.pop();
                } else {
                    pit.pop_front();
                }
                p
            }
            (None, Some(Reverse(top))) => {
                open.pop();
                top as u32
            }
            (None, None) => break,
        } as usize;
        let k = neighbours(c, &mut nb);
        if !floor {
            let up = surf[c].next_up();
            for &j in &nb[..k] {
                if closed[j] {
                    continue;
                }
                closed[j] = true;
                if surf[j] <= up {
                    surf[j] = up;
                    pit.push_back(j as u32);
                } else {
                    open.push(Reverse(pack(key(surf[j]), j as u32)));
                }
            }
        } else {
            let (up_orth, up_diag) = (next_up_by(surf[c], FLOOR_TILT_ORTH_ULPS), next_up_by(surf[c], FLOOR_TILT_DIAG_ULPS));
            for &j in &nb[..k] {
                if closed[j] {
                    continue;
                }
                closed[j] = true;
                // Diagonal when both coordinates differ (on a wrapped grid the
                // seam's x step is still a different column).
                let up = if j % gw != c % gw && j / gw != c / gw { up_diag } else { up_orth };
                if surf[j] <= up {
                    surf[j] = up;
                    floor_pit.push(Reverse((key(field[j]), key(up), j as u32)));
                } else {
                    open.push(Reverse(pack(key(surf[j]), j as u32)));
                }
            }
        }
    }
    surf
}

/// The routing surface to use for a world: [`build_routing_surface`] when
/// `integrate` is on, `field` itself when it is off — borrowed, so the
/// off-path costs nothing and routes on the raw field exactly as before.
/// [`routing_view_with`] at [`FillTilt::Breadth`].
pub fn routing_view<'a>(
    field: &'a [f32],
    gw: usize,
    gh: usize,
    sea: f64,
    world: bool,
    integrate: bool,
) -> std::borrow::Cow<'a, [f32]> {
    routing_view_with(field, gw, gh, sea, world, integrate, FillTilt::Breadth)
}

/// [`routing_view`] with the world's [`FillTilt`]: the tilt matters only when
/// `integrate` is on (with it off there is no fill to tilt, and `field` is
/// returned borrowed whatever `tilt` says). Every consumer that rebuilds a
/// world's receiver tree passes the tilt that world was routed with
/// (`cartalith_engine::fill_tilt_of`), never the live parameters'.
pub fn routing_view_with<'a>(
    field: &'a [f32],
    gw: usize,
    gh: usize,
    sea: f64,
    world: bool,
    integrate: bool,
    tilt: FillTilt,
) -> std::borrow::Cow<'a, [f32]> {
    if integrate {
        std::borrow::Cow::Owned(build_routing_surface_with(field, gw, gh, sea, world, tilt))
    } else {
        std::borrow::Cow::Borrowed(field)
    }
}

/// [`compute_flow`] over [`routing_view`]: integrated drainage when
/// `integrate`, the raw-field accumulation — the same call, bit for bit — when
/// not. `compute_flow` reads its height argument only to order cells and pick
/// each one's receiver, so routing is purely a matter of which surface it is
/// handed; the discharge seeding (`rain`) is unaffected.
#[allow(clippy::too_many_arguments)]
pub fn compute_flow_routed(
    gw: usize,
    gh: usize,
    field: &[f32],
    rain: Option<&[f32]>,
    use_rain: bool,
    world: bool,
    sea: f64,
    integrate: bool,
) -> Vec<f32> {
    compute_flow(gw, gh, &routing_view(field, gw, gh, sea, world, integrate), rain, use_rain, world)
}

/// [`compute_flow_routed`] with the world's optional [`Roughness`] (Ruling
/// ER) and its [`FillTilt`] (the 2026-11-13 basin routing): `None` with
/// [`FillTilt::Breadth`] is `compute_flow_routed` exactly.
#[allow(clippy::too_many_arguments)]
pub fn compute_flow_routed_with(
    gw: usize,
    gh: usize,
    field: &[f32],
    rain: Option<&[f32]>,
    use_rain: bool,
    world: bool,
    sea: f64,
    integrate: bool,
    rough: Option<&Roughness>,
    tilt: FillTilt,
) -> Vec<f32> {
    compute_flow_with(gw, gh, &routing_view_with(field, gw, gh, sea, world, integrate, tilt), rain, use_rain, world, rough)
}

/// Every cell's single D8 receiver over `field` — the tree [`compute_flow`]
/// accumulates along, `-1` where the cell has no strictly lower neighbour.
/// Exposed for measurement: walking it to each chain's terminus is how §6g
/// says integrated drainage must be verified ("do not verify this with a flow
/// ratio").
pub fn flow_receivers(field: &[f32], gw: usize, gh: usize, world: bool) -> Vec<i32> {
    flow_receivers_with(field, gw, gh, world, None)
}

/// [`flow_receivers`] with the world's optional [`Roughness`] (Ruling ER):
/// the tree [`compute_flow_with`] accumulates along with the same argument.
/// `None` is `flow_receivers` exactly.
///
/// Parallel per cell (2026-11-15): each receiver reads only `field` and, with
/// roughness, the precomputed noise, so the cells are independent and the
/// result is the serial one bit for bit (`collect` keeps index order).
pub fn flow_receivers_with(field: &[f32], gw: usize, gh: usize, world: bool, rough: Option<&Roughness>) -> Vec<i32> {
    let d8 = d8_table();
    (0..gw * gh)
        .into_par_iter()
        .map(|i| match rough {
            None => d8_receiver(field, gw, gh, i, world, &d8) as i32,
            Some(r) => rough::rough_receiver(field, gw, gh, i, world, &d8, r) as i32,
        })
        .collect()
}

/// The single steepest-descent D8 receiver of cell `i`, or `-1` where the cell
/// is a pit (no neighbour strictly below it). `(h - h_n) / d8_dist`, first
/// strictly-greater wins, scanned `dy` then `dx` ascending — the reference's
/// own order, so a tie between two equal drops goes to the earlier offset.
///
/// **Extracted from [`compute_flow`]'s own inner loop, unchanged**, so that
/// [`tile::tile_flow`]'s tile-bounded accumulation resolves flow direction by
/// the *identical* rule the world pass used rather than a second
/// implementation that could drift from it. The arithmetic is the same
/// expression in the same order (`cartalith-rust-conventions`: float
/// operations are not reordered), and the three `compute_flow` golden cases
/// are what checks that.
///
/// `world` wraps `x` only, matching the reference — `y` never wraps, because a
/// cylindrical world has poles, not a torus.
#[inline]
pub(crate) fn d8_receiver(field: &[f32], gw: usize, gh: usize, i: usize, world: bool, d8: &[f64; 9]) -> i64 {
    let x = (i % gw) as i64;
    let y = (i / gw) as i64;
    let h = field[i] as f64;
    let mut best: i64 = -1;
    let mut best_drop = 0.0f64;
    for dy in -1i64..=1 {
        for dx in -1i64..=1 {
            if dx == 0 && dy == 0 {
                continue;
            }
            let mut nx = x + dx;
            let ny = y + dy;
            if world {
                nx = cartalith_jsmath::wrap_index(nx, gw as i64);
            } else if nx < 0 || nx >= gw as i64 {
                continue;
            }
            if ny < 0 || ny >= gh as i64 {
                continue;
            }
            let j = ny * gw as i64 + nx;
            let drop = (h - field[j as usize] as f64) / d8[((dy + 1) * 3 + (dx + 1)) as usize];
            if drop > best_drop {
                best_drop = drop;
                best = j;
            }
        }
    }
    best
}

/// Slope-dependent multiplier on the channel-initiation threshold
/// (reference HTML line 4549) — steep ground channelizes with less
/// accumulated area.
const RIVER_SLOPE_K: f64 = 8.0;

/// `riverFlowThresh()` (reference HTML line 4493): the canonical
/// channel-initiation threshold, replacing ~14 independently
/// re-implemented copies the reference's own history found drifting.
/// `world_gw`/`map_width_km` are the *world's own* grid width and real
/// km extent — deliberately separate from `gw`/`gh` (the grid actually
/// being classified), since an LOD tile's threshold must stay anchored
/// to the real world's detail level, not a tile-local guess. For the
/// MVP path (no tiled LOD), `world_gw` is always the same value as `gw`.
pub fn river_flow_thresh(gw: usize, gh: usize, world_gw: usize, map_width_km: f64) -> f64 {
    (gw * gh) as f64 * 0.0004
        / (cartalith_terrain::terrain_detail_k(world_gw, map_width_km) * cartalith_terrain::river_coarse_ease(map_width_km))
}

/// `channelThreshold()` (reference HTML lines 4550-4554): scales the
/// base threshold by slope (steeper ⇒ lower threshold) and by
/// `riverDensity` (a density≠1 also re-shapes the slope response via
/// `dexp`, not just a flat rescale).
///
/// The reference's law, kept verbatim for the JS-parity path
/// (`golden_parity_river`). The app's integrated-drainage path does not use
/// its slope factor away from density 1 — see [`build_channels_routed`]'s
/// `integrated` section. Must never be edited to carry that divergence: it is
/// this function's job to stay the reference.
fn channel_threshold(base_thresh: f64, slope_n: f64, density: f64) -> f64 {
    let density = if density > 0.0 { density } else { 1.0 };
    let dexp = js_log(density).abs();
    (base_thresh / density) * js_pow(1.0 + RIVER_SLOPE_K * slope_n, -dexp)
}

/// Output of `build_channels` — the channel mask, single-receiver tree,
/// and slope field `buildRiverNetwork`'s channelization loop produces
/// (reference HTML lines 4503-4522), bundled since they're computed
/// together in one pass.
pub struct ChannelResult {
    pub recv: Vec<i32>,
    pub chan: Vec<u8>,
    pub slope: Vec<f32>,
    /// The stamped disc raster from [`stamp_river_intensity`], or empty.
    ///
    /// **Empty as `build_channels` returns it**, and filled by the caller
    /// afterwards: the stamp needs Strahler order, which is
    /// `strahler_from_receivers`' output and therefore not available until
    /// after this function has returned its `recv`. `generate_terrain` fills
    /// it two statements later. A consumer must treat an empty vector as "no
    /// stamp on this world". A project archive stores the stamp beside the
    /// channel topology since 2026-09-24 (`SAVEFILE_COMPAT.md` §8.3), and a
    /// reopened project gets it back, empty if it was saved empty.
    pub intensity: Vec<f32>,
}

/// `buildRiverNetwork()`'s channelization loop (reference HTML lines
/// 4503-4522) — **not the whole function**. This covers the network's
/// *topology*: which cells channelize (slope-area threshold,
/// `channel_threshold`) and each channel cell's single downstream
/// receiver, picked via a D∞-style continuous-aspect projection
/// (Tarboton 1997) rather than raw steepest-D8-of-8, to avoid the
/// 45°/90° staircase bias a pure D8 receiver tree would carry into the
/// traced polylines. Falls back to steepest-descent when no neighbor is
/// well-aligned with the true gradient aspect.
///
/// Width/depth/intensity stamping and polyline tracing (the rest of
/// `buildRiverNetwork`) are deferred — this piece was ported first
/// because it's what `MVP_SCOPE.md`'s own "Strahler ordering" bullet
/// names, and because `strahler_from_receivers` needs exactly this
/// output (`recv`/`chan`) and nothing more.
///
/// **The aspect chain uses [`js_atan2`], not `f64::atan2`, and that is
/// load-bearing.** `best` here is a discrete argmax — the cell a river
/// flows into — so a one-ulp difference in the steering weight is not
/// absorbed by a later `f32` store the way most of this workspace's
/// libm divergences are (`JS_SEMANTICS_AUDIT.md` §4.2). It changes which
/// cell the river takes, and everything downstream of that cell moves.
///
/// The reachable case is narrow but structural, not accidental: when a
/// cell's 3x3 is left-right symmetric, `gx` is exactly `0.0`, `aspect`
/// comes out at exactly `-pi/2` off the signed-zero branch, and the two
/// symmetric downhill diagonals get **exactly equal** `drop` and
/// mathematically equal `da`. The argmax is then settled by which of two
/// last bits is larger, and `f64::atan2` settles it differently from V8.
/// Measured over 1 200 000 randomly generated 3x3 blocks on a quantised
/// height lattice, `f64::atan2` picks a different receiver from V8 on 84;
/// `js_atan2` picks V8's on all 1 200 000. See
/// `build_channels_receiver_follows_v8_not_rust_atan2`.
///
/// `sin`/`cos` are `js_sin`/`js_cos` too since 2026-12-22, so that one seed
/// gives one river network on every device (Ruling LE). It moved no receiver:
/// over 600 000 blocks spanning four terrain regimes, `js_atan2` with Rust's
/// own `sin`/`cos` had already agreed with V8 on every one.
#[allow(clippy::too_many_arguments)]
pub fn build_channels(
    fld: &[f32],
    flow: &[f32],
    w: usize,
    h: usize,
    sea: f64,
    world: bool,
    river_density: f64,
    map_width_km: f64,
) -> ChannelResult {
    build_channels_with_threshold(fld, flow, w, h, sea, world, river_density, w, river_flow_thresh(w, h, w, map_width_km))
}

/// [`build_channels`] with the channel-initiation threshold and the slope
/// normalisation width supplied rather than derived from the grid being
/// classified.
///
/// **Why this exists, and why it is not a convenience.** `build_channels`
/// computes `river_flow_thresh(w, h, w, map_width_km)` — `0.04 %` of *its
/// own* grid's cell count. That is right for the world pass, where the grid
/// being classified *is* the world, and wrong for a tile: a 64×64 tile cut
/// out of a 256×256 world would set its threshold from 4 096 cells instead of
/// 65 536 and call a hillslope a river 16× too eagerly.
/// [`tile::tile_channel_thresh`] is the world-anchored number a tile wants,
/// and this entry point is how it reaches the classifier. `river_flow_thresh`'s
/// existing `world_gw` argument cannot express it — that one anchors
/// `terrain_detail_k` only, leaving the `(gw*gh)` area term tile-sized.
///
/// **`slope_w` is the second half of the same problem.** `slope_n` below is
/// `hypot(gx, gy) * w` — a *rise across the whole map*, and therefore
/// resolution-independent, only because the reference's `w` is the world's own
/// grid width. Hand the function a tile and both halves shrink: the gradient
/// is per *fine* cell and the multiplier is the *tile's* width, so a tile of
/// `cols` coarse columns reports `cols/gw` of the world's `slope_n` for the
/// same physical slope. `slope_w` is what that multiplier should be —
/// `gw * refine` for a tile, the world's own width expressed at the tile's
/// resolution, which is the same anchoring [`tile::tile_channel_thresh`]
/// applies to the threshold. It reaches `channel_threshold`'s
/// `(1 + 8*slope_n)^(-|ln density|)` factor, so at the default
/// `river_density == 1` it cannot change an outcome (the exponent is `0`) and
/// away from `1` it decides whether a steep tile channelizes as readily as the
/// same ground does at world scale.
///
/// `build_channels` itself is unchanged: it computes the same threshold from
/// the same expression, passes its own `w` as `slope_w`, and hands both here.
/// All three `golden_parity_river` cases assert `slope` cell for cell against
/// the JS reference, so any change to what the wrapper passes fails there
/// immediately; `build_channels_case_2`'s `river_density = 2.0` is
/// additionally the one fixture where `slope_w` reaches `chan` as well.
#[allow(clippy::too_many_arguments)]
pub fn build_channels_with_threshold(
    fld: &[f32],
    flow: &[f32],
    w: usize,
    h: usize,
    sea: f64,
    world: bool,
    river_density: f64,
    slope_w: usize,
    thresh: f64,
) -> ChannelResult {
    build_channels_core(fld, fld, flow, w, h, sea, world, river_density, slope_w, thresh, false)
}

/// [`build_channels`] with the receiver tree built over a separate routing
/// surface — integrated drainage's half of the channel network
/// (`RC_ENGINE_CHANGES.md` §6g: "both trees need the same surface").
///
/// `fld` is the **real** terrain and still decides everything that is a
/// statement about the ground: the sub-sea skip, and the gradient — so the
/// slope field is unchanged, which is §6g's one named exception. The
/// channel-initiation threshold is unchanged too **except** for the
/// slope-ease divergence described below, which `integrated` switches on.
/// `route` (normally
/// [`build_routing_surface`] of `fld`) decides only which neighbours are
/// downhill: every `drop` in the receiver search is measured on it. So the
/// aspect that steers the pick is the real ground's, choosing among neighbours
/// that are strictly lower *on the routing surface* — which can never make a
/// cycle or a pit, because every candidate strictly descends there.
///
/// **Except inside a filled depression** (`route[i] > fld[i]`), where a cell
/// takes the plain steepest-descent receiver on `route` — the very tree
/// [`compute_flow`] accumulated along. There the real gradient points at the
/// basin floor rather than the outlet, and every drop is the ε tilt (a few
/// `f32` steps), so aspect steering picks a neighbour off the accumulation path
/// whose discharge is below the channel threshold, and the channel breaks
/// mid-lake. Following the accumulation tree cannot break: the receiver's
/// discharge is at least the donor's. Measured on four generated worlds
/// (`cartalith-civ/tests/civ_it/integrated_drainage.rs`): steering by the real
/// aspect everywhere left 579 / 1 398 / 4 175 / 2 875 channel mouths ending
/// on dry, non-channel land against 254 / 221 / 361 / 2 197 without the fill,
/// and the longest main stem only ×1.22 / ×1.10 / ×1.19 / ×1.20; steepest
/// inside filled cells gives 285 / 382 / 856 / 2 097 and ×1.22 / ×1.86 /
/// ×2.83 / ×2.00 (§6k's own figure is ×1.80). Steering by the ROUTED aspect
/// instead was measured too (406 / 755 / 2 379 / 2 412 alone; within 1 % of
/// this rule when combined with it) and is not used. The source's own choice
/// here is not recoverable from §6g; this one is chosen by that measurement.
///
/// With `route == fld` and `integrated == false` no cell is filled and this
/// is `build_channels` exactly.
///
/// # `integrated`: the slope ease is dropped (deliberate divergence, §7p)
///
/// `integrated` is the world's own `WorldState::integrated_drainage` (the
/// `integrate_drainage` divergence flag: `false` in
/// `cartalith_engine::WorldParams::defaults()`, `true` in the app's
/// `cartalith_engine::params::defaults()`). When it is `true` and
/// `river_density != 1`, a cell channelizes when its discharge exceeds
/// `thresh / density` — [`channel_threshold`] **without** its
/// `(1 + 8·slope_n)^(-|ln density|)` factor. When it is `false`, or at
/// `river_density == 1` (where that factor is exactly `1`), the reference's
/// [`channel_threshold`] runs unchanged, so the JS-parity path and every
/// density-1 world are identical by control flow, not by arithmetic.
///
/// **Why** (owner, 2026-10-05, "Follow up with 1", after the river-comb
/// diagnosis): the reference's ease lowers the threshold on steep ground for
/// *any* density away from 1, in **both** directions, because of the `abs`.
/// On the owner's world (seed 246371, 2048x1311, 40 075 km, app parameters)
/// smooth coastal and ridge ramps (median `slope_n` ~22 against a land
/// median of ~1.1) drain as parallel one-cell strips; with the threshold
/// eased to ~0.10x at density 1.55 (~0.34x at 0.8) every strip became its own
/// river, drawn as a hatched comb into every shore. Measured on that world
/// (drawn runs that are order 1, >= 4 cells, >= 90 % one D8 step and end at
/// water): 762 / 228 / 518 at density 1.55 / 1.0 / 0.8 with the ease — more
/// at 0.8 than at 1.0 — and 400 / 228 / 177 without it, monotone in density.
/// Density still scales the threshold uniformly (`/ density`), so a denser
/// setting still means more rivers everywhere, just not a comb on every ramp.
///
/// # `integrated`: the receiver guard (deliberate divergence, §7p, Ruling CF addendum)
///
/// When `integrated` is `true`, a channel cell whose aspect-steered receiver
/// is **not a channel cell**, or carries **less discharge than the cell
/// itself**, takes its plain steepest-descent receiver on `route` instead —
/// the same receiver the filled-depression rule above already takes, i.e.
/// the D8 tree [`compute_flow`] accumulated the discharge along. A steered
/// receiver that is a channel cell carrying at least the cell's own
/// discharge is kept, so the guard leaves the D-infinity steering (and its
/// anti-staircase purpose) wherever steering agrees with where the water goes.
///
/// **Why** (owner, 2026-10-12, Ruling CF addendum, option F1, after
/// `RIVER_GATE_MEASUREMENTS.md` "Chain breaks"): aspect steering sent big
/// rivers to neighbours the water does not flow to, so an order >= 3 chain
/// dropped to order 0-2 downstream (a "break") 3 759 times across 37 app
/// worlds; in every break the receiver was not the D8 receiver. The breaks
/// fragmented the planner's navigable network (River Transport portaged on
/// rivers drawn continuous) and the drawn network alike. With the guard the
/// same 37 worlds measured 0 breaks, re-pointing 1.9 to 7.1 % of channel
/// cells. It also makes the shipped ascending-discharge order in
/// [`strahler_from_receivers`] an upstream-before-downstream order on every
/// guarded edge, since a D8 receiver carries at least its donor's discharge.
///
/// Must never: run when `integrated` is `false` (the reference path stays
/// `buildRiverNetwork` by control flow, so `golden_parity_river` cannot move);
/// replace a steered receiver that is a channel carrying at least the cell's
/// own discharge; look at anything but `chan` and `flow` to decide.
///
/// Must never: change the threshold when `integrated` is `false` (the
/// golden-pinned reference path) or when `river_density == 1`; touch the
/// slope field, which is still written from the real gradient.
#[allow(clippy::too_many_arguments)]
pub fn build_channels_routed(
    fld: &[f32],
    route: &[f32],
    flow: &[f32],
    w: usize,
    h: usize,
    sea: f64,
    world: bool,
    river_density: f64,
    map_width_km: f64,
    integrated: bool,
) -> ChannelResult {
    build_channels_routed_with(fld, route, flow, w, h, sea, world, river_density, map_width_km, integrated, None)
}

/// [`build_channels_routed`] with the world's optional [`Roughness`] (Ruling
/// ER, `DELTA_GEOMETRY_RESEARCH.md` section 13). `None` is
/// `build_channels_routed` exactly. With `Some`, every channel cell's receiver
/// is its rough receiver on `route` -- the very tree
/// [`compute_flow_with`] accumulated `flow` along with the same roughness --
/// and the real-aspect steering is not used: steering toward the planar
/// slope's aspect is what draws the ruler line back, and a channel that
/// follows its own accumulation tree cannot break (its receiver carries at
/// least its discharge). The channel mask, the threshold and the slope field
/// are unchanged. Must never be called with `Some` while `integrated` is
/// `false` (the reference path).
#[allow(clippy::too_many_arguments)]
pub fn build_channels_routed_with(
    fld: &[f32],
    route: &[f32],
    flow: &[f32],
    w: usize,
    h: usize,
    sea: f64,
    world: bool,
    river_density: f64,
    map_width_km: f64,
    integrated: bool,
    rough: Option<&Roughness>,
) -> ChannelResult {
    let mut ch = build_channels_core(fld, route, flow, w, h, sea, world, river_density, w, river_flow_thresh(w, h, w, map_width_km), integrated);
    if let Some(r) = rough {
        let tree = flow_receivers_with(route, w, h, world, Some(r));
        for (i, rv) in ch.recv.iter_mut().enumerate() {
            if ch.chan[i] != 0 {
                *rv = tree[i];
            }
        }
    }
    ch
}

/// The shared body [`build_channels_with_threshold`] and [`build_channels_routed`]
/// both call: per cell, the slope/threshold test that decides whether it
/// channelizes at all (always read off the real terrain `fld`), then the
/// D-infinity aspect argmax that picks its receiver (read off `route`, which
/// is `fld` itself for the unrouted callers and the depression-filled
/// routing surface for [`build_channels_routed`]). Kept private and taking
/// both a threshold and a slope-normalisation width explicitly, so neither
/// public entry point can drift from the other by re-deriving either.
///
/// `integrated`: `false` is the reference's `buildRiverNetwork` loop — the
/// slope-eased [`channel_threshold`] and the steered receiver as picked.
/// `true` (only [`build_channels_routed`] on the integrated-drainage path)
/// switches on that function's two documented divergences: the slope ease is
/// dropped away from density 1, and the receiver guard re-points a channel
/// cell whose steered receiver is off the network or carries less discharge
/// to its D8 receiver (Ruling CF addendum). Must never be `true` from a
/// JS-parity caller.
#[allow(clippy::too_many_arguments)]
pub(crate) fn build_channels_core(
    fld: &[f32],
    route: &[f32],
    flow: &[f32],
    w: usize,
    h: usize,
    sea: f64,
    world: bool,
    river_density: f64,
    slope_w: usize,
    thresh: f64,
    integrated: bool,
) -> ChannelResult {
    let wrap = world;
    let n = w * h;
    let density = if river_density > 0.0 { river_density } else { 1.0 };

    let mut recv = vec![-1i32; n];
    let mut chan = vec![0u8; n];
    let mut slope = vec![0f32; n];
    // Each channel cell's plain steepest-descent receiver on `route`, kept for
    // the receiver guard below; allocated only on the integrated path, so the
    // reference path's work and memory are unchanged.
    let mut steepest: Vec<i32> = if integrated { vec![-1i32; n] } else { Vec::new() };

    let mut d8 = [0f64; 9];
    for dy in -1i32..=1 {
        for dx in -1i32..=1 {
            d8[((dy + 1) * 3 + (dx + 1)) as usize] = js_hypot(dx as f64, dy as f64);
        }
    }

    // Per-cell: writes only `slope[i]`/`chan[i]`/`recv[i]`, reads only a
    // fixed 3x3 neighbourhood of the frozen `fld`/`flow` inputs -- no
    // cross-cell write, no dependency on any other output cell. Unlike
    // `compute_flow` above (a real downstream-accumulation scatter), this
    // is genuinely independent -- the one real win in this crate.
    // One row slice of `steepest` per grid row, or an empty slice per row on
    // the reference path (where nothing is written to it).
    let mut steepest_rows: Vec<&mut [i32]> =
        if integrated { steepest.chunks_mut(w).collect() } else { (0..h).map(|_| &mut [][..]).collect() };
    recv.par_chunks_mut(w)
        .zip(chan.par_chunks_mut(w))
        .zip(slope.par_chunks_mut(w))
        .zip(steepest_rows.par_iter_mut())
        .enumerate()
        .for_each(|(y, (((recv_row, chan_row), slope_row), steepest_row))| {
            for x in 0..w {
                let i = y * w + x;
                if (fld[i] as f64) < sea {
                    continue;
                }
                let xl = if wrap {
                    (x + w - 1) % w
                } else if x > 0 {
                    x - 1
                } else {
                    x
                };
                let xr = if wrap {
                    (x + 1) % w
                } else if x < w - 1 {
                    x + 1
                } else {
                    x
                };
                let gx = (fld[y * w + xr] as f64 - fld[y * w + xl] as f64) * 0.5;
                let above = if y < h - 1 { fld[(y + 1) * w + x] as f64 } else { fld[i] as f64 };
                let below = if y > 0 { fld[(y - 1) * w + x] as f64 } else { fld[i] as f64 };
                let gy = (above - below) * 0.5;
                // `Math.hypot(gx, gy) * W`, not `f64::hypot` -- the reference
                // writes `Math.hypot` here (line 4507; 4506 is the gx/gy line
                // above it, which is what this comment used to cite) and this
                // port did not.
                // `slope_n` goes straight into `channel_threshold`, whose
                // result is compared `flow[i] <=`, so a one-ulp difference
                // could flip whether the cell channelizes at all.
                //
                // **Measured, and the measurement is smaller than the worry**
                // (`slope_hypot_divergence_is_measured_not_assumed`): over
                // 400 000 sampled gradients the two hypots differ on 125 490
                // -- 31 % -- but on none of those does the difference move
                // `channel_threshold` far enough to flip the `<=`. All three
                // node-derived `golden_parity_river` cases stayed green across
                // the swap, which is the same answer from the oracle side. It
                // is corrected anyway: being one ulp more accurate than the
                // reference is the wrong answer here, and the next fixture
                // is not obliged to be as forgiving as these.
                // `* slope_w`, not `* w`: the grid the slope is normalised
                // against is the world's, which is the same grid for every
                // caller but a tile (this function's own doc comment).
                let slope_n = js_hypot(gx, gy) * slope_w as f64;
                slope_row[x] = slope_n as f32;
                // The reference's slope-eased threshold unless the
                // integrated path asked for it dropped AND density is not 1:
                // density 1 takes this same `channel_threshold` call either
                // way (`build_channels_routed`'s `integrated` section).
                let t = if !integrated || density == 1.0 { channel_threshold(thresh, slope_n, density) } else { thresh / density };
                if flow[i] as f64 <= t {
                    continue;
                }
                chan_row[x] = 1;

                // Drops are measured on the routing surface (`route == fld`
                // unless integrated drainage is on) -- see
                // `build_channels_routed`.
                let hh = route[i] as f64;
                let aspect = js_atan2(-gy, -gx);
                let mut best: i64 = -1;
                let mut best_score = 0.0f64;
                let mut s_best: i64 = -1;
                let mut s_drop = 0.0f64;
                for dy in -1i64..=1 {
                    for dx in -1i64..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let mut nx = x as i64 + dx;
                        let ny = y as i64 + dy;
                        if wrap {
                            nx = cartalith_jsmath::wrap_index(nx, w as i64);
                        } else if nx < 0 || nx >= w as i64 {
                            continue;
                        }
                        if ny < 0 || ny >= h as i64 {
                            continue;
                        }
                        let j = ny * w as i64 + nx;
                        let drop = (hh - route[j as usize] as f64) / d8[((dy + 1) * 3 + (dx + 1)) as usize];
                        if drop <= 0.0 {
                            continue;
                        }
                        if drop > s_drop {
                            s_drop = drop;
                            s_best = j;
                        }
                        let mut da = js_atan2(dy as f64, dx as f64) - aspect;
                        da = js_atan2(js_sin(da), js_cos(da)).abs();
                        let score = drop * (0.5 + 0.5 * js_cos(da));
                        if score > best_score {
                            best_score = score;
                            best = j;
                        }
                    }
                }
                // A cell the fill raised has no real gradient to steer by --
                // its drops are the ε tilt, a few ULPs -- so it takes the
                // plain steepest receiver: exactly `d8_receiver`'s pick (same
                // drops, same scan order, same strict `>`), i.e. the tree
                // `compute_flow` accumulated along. See
                // `build_channels_routed` for why and what it measured.
                let filled = route[i] > fld[i];
                recv_row[x] = if best >= 0 && !filled { best as i32 } else { s_best as i32 };
                if integrated {
                    steepest_row[x] = s_best as i32;
                }
            }
        });
    drop(steepest_rows);

    // The receiver guard (integrated path only; `build_channels_routed`'s
    // "receiver guard" section, Ruling CF addendum). A second pass because it
    // reads the finished `chan` mask of the neighbour. Per cell it reads only
    // frozen `chan`/`flow`/`steepest` and writes only its own `recv`, so the
    // order of the pass cannot matter.
    if integrated {
        recv.par_iter_mut().enumerate().for_each(|(i, r)| {
            let s = steepest[i];
            if chan[i] == 0 || *r < 0 || s < 0 {
                return;
            }
            let j = *r as usize;
            if chan[j] == 0 || flow[j] < flow[i] {
                *r = s;
            }
        });
    }

    ChannelResult { recv, chan, slope, intensity: Vec::new() }
}

/// `strahlerFromReceivers()` (reference HTML lines 4454-4464): standard
/// Strahler stream ordering over the single-receiver tree
/// `build_channels` produces — a channel cell's order bumps by 1 only
/// when *at least two* same-order tributaries converge into it, matching
/// the classical definition.
///
/// Processes channel cells sorted ascending by flow (JS: `Array.sort`,
/// stable since ES2019, so ties keep their original — ascending index —
/// relative order; Rust's `sort_by` is also stable, and building `cells`
/// by iterating `0..n` ascending reproduces the same starting order, so
/// no explicit index tiebreak is needed in the comparator itself).
///
/// NOT parallelized (`CPU_MULTITHREADING_SCOPE.md`): a genuine sequential
/// graph accumulation — each channel cell's own order depends on
/// `max_in`/`max_cnt` at its receiver having already been updated by
/// every one of its own upstream tributaries. Also channel-cell-count
/// sized, not grid-sized, so the real payoff would be small even if it
/// were parallelizable.
pub fn strahler_from_receivers(recv: &[i32], flow: &[f32], chan: &[u8]) -> Vec<i16> {
    let n = chan.len();
    let mut order = vec![0i16; n];
    let mut max_in = vec![0i16; n];
    let mut max_cnt = vec![0i16; n];

    let mut cells: Vec<usize> = (0..n).filter(|&i| chan[i] != 0).collect();
    cells.sort_by(|&a, &b| flow[a].total_cmp(&flow[b]));

    for &i in &cells {
        let o = if max_in[i] == 0 {
            1
        } else if max_cnt[i] >= 2 {
            max_in[i] + 1
        } else {
            max_in[i]
        };
        order[i] = o;
        let r = recv[i];
        if r >= 0 && chan[r as usize] != 0 {
            let r = r as usize;
            if o > max_in[r] {
                max_in[r] = o;
                max_cnt[r] = 1;
            } else if o == max_in[r] {
                max_cnt[r] += 1;
            }
        }
    }

    order
}

/// `riverWidthScaleK()` (reference HTML lines 2731-2734): channel-width
/// scale factor, real-km-aware like `river_coarse_ease`/`terrain_detail_k`
/// — but on the inverse side: a wider real map does not widen the literal
/// channel, so this divides `800/mapWidthKm` rather than multiplying, and
/// floors at `1/TERRAIN_DETAIL_MAX_K` rather than `1`. Deliberately
/// `map_width_km` alone, never blended with grid width, per the reference
/// comment's own explanation (matches `riverCoarseEase`'s established
/// reasoning). No-op (returns 1) at the literal default `mapWidthKm=800`,
/// at any resolution.
pub fn river_width_scale_k(map_width_km: f64) -> f64 {
    /// Clamp ceiling/floor reciprocal for the width scale below -- the
    /// reference's own cap, matching `terrain_detail_k`'s ceiling so neither
    /// factor can run away independently at extreme map widths.
    const TERRAIN_DETAIL_MAX_K: f64 = 16.0;
    let mwk = if map_width_km > 0.0 { map_width_km } else { 800.0 };
    (800.0 / mwk).clamp(1.0 / TERRAIN_DETAIL_MAX_K, TERRAIN_DETAIL_MAX_K)
}

/// `RIVER_RENDER_AREA_K` (recorded from the reference HTML as "v2.72's own
/// comment above the constant" — **v2.72 is not a real source version**;
/// owner, 2026-09-28, v2.72 and v2.73 do not exist, v2.71 is the latest. This
/// port's use of the constant stands as a port-original improvement, not a
/// v2.72 port; see `STATUS.md`): the raster river renderer's own bar, and the
/// reason it exists at all is the recorded line — *"A DETECTION EASE IS NOT A
/// DISPLAY THRESHOLD"*. [`river_flow_thresh`] eases `river_coarse_ease`'s factor into
/// whether a cell channelizes at all (so a genuine minor stream on a coarse
/// map is not missed); this constant, scaled the same way, is a second,
/// independent gate on whether a channelized cell is worth **painting**.
/// Without it, easing the detection threshold for a 40 000 km world also
/// eased what got drawn, and the whole 16x came out as ink: measured on the
/// reference at that extent, 13.02% of the map painted as channel against an
/// 800 km region's 4.27% — a dense, blocky network at a uniform floored
/// width in an opaque colour, which is the "solid block" the owner reported.
///
/// `2.0` is the reference's own literal, carried verbatim.
pub const RIVER_RENDER_AREA_K: f64 = 2.0;

/// `RIVER_RENDER_AREA_K * riverCoarseEase(mapWidthKm)` — the drainage bar
/// [`stamp_river_intensity`] gates its disc stamp on, centralised the same
/// way [`river_flow_thresh`] centralises the detection threshold: one
/// canonical call rather than every caller re-deriving the product.
///
/// **Why this stays cheap at the default extent.** `river_coarse_ease` is a
/// no-op (`1.0`) at or below 800 km, so here the bar is just `2.0` — enough
/// to drop a channel cell with no upstream channel neighbour of its own (a
/// literal one-cell dead-end source) but nothing more. A fixed bar sized for
/// the 40 000 km case (`~32`) applied uniformly would instead have gutted an
/// ordinary 800 km world's network — measured on the reference as a stem
/// count dropping 761 -> 93 (88%) there, the "fixes one world by gutting
/// every other" the source comment names. Scaling by the same ease that
/// eased detection is what keeps the two calibrated together.
pub fn river_render_area_bar(map_width_km: f64) -> f64 {
    RIVER_RENDER_AREA_K * cartalith_terrain::river_coarse_ease(map_width_km)
}

/// `traceRiverPolylines()` (reference HTML lines 4559-4575): walks each
/// channel cell's single receiver downstream from every *source* (a
/// channelized cell with no channelized upstream donor) until it either
/// runs off the channel network or rejoins an already-traced trunk —
/// sources ordered main-stems-first (descending Strahler order, stable on
/// ties) so trunks trace as long contiguous polylines rather than being
/// fragmented by a tributary trace claiming shared cells first.
///
/// Returns cell-center points (`{x: col+0.5, y: row+0.5}` in JS); this
/// port returns the same as `(f64, f64)` tuples rather than re-threading
/// a Godot/UI point type through a pure-Rust crate (`ARCHITECTURE.md`:
/// only `cartalith-godot` may depend on a rendering type).
///
/// NOT parallelized (`CPU_MULTITHREADING_SCOPE.md`): a sequential
/// downstream graph walk per source (`visited` also gates cross-source
/// sharing, so sources aren't even independent of each other) —
/// source-count sized, not grid-sized.
pub fn trace_river_polylines(order: &[i16], recv: &[i32], w: usize, h: usize, min_order: i32) -> Vec<Vec<(f64, f64)>> {
    let min_order = if min_order > 1 { min_order } else { 1 };
    let n = w * h;
    let mut has_up = vec![0u8; n];
    for i in 0..n {
        if (order[i] as i32) < min_order {
            continue;
        }
        let r = recv[i];
        if r >= 0 && (order[r as usize] as i32) >= min_order {
            has_up[r as usize] = 1;
        }
    }
    let mut sources: Vec<usize> = (0..n).filter(|&i| (order[i] as i32) >= min_order && has_up[i] == 0).collect();
    // JS `Array#sort` is stable (ES2019); `sources` was built by iterating
    // 0..n ascending, so this reproduces JS's ascending-index tiebreak
    // without an explicit secondary key, same reasoning
    // `strahler_from_receivers`'s own doc comment already applies.
    sources.sort_by(|&a, &b| order[b].cmp(&order[a]));
    let mut visited = vec![0u8; n];
    let mut polys = Vec::new();
    for &s in &sources {
        if visited[s] != 0 {
            continue;
        }
        let mut pts = Vec::new();
        let mut cur: i64 = s as i64;
        while cur >= 0 && (order[cur as usize] as i32) >= min_order {
            let ci = cur as usize;
            pts.push(((ci % w) as f64 + 0.5, (ci / w) as f64 + 0.5));
            if visited[ci] != 0 {
                break;
            }
            visited[ci] = 1;
            cur = recv[ci] as i64;
        }
        if pts.len() >= 2 {
            polys.push(pts);
        }
    }
    polys
}

/// `splitRiverPolylines()` (reference HTML lines 4596-4608): cuts a traced
/// chain wherever the next point is not reachable by a straight stroke from
/// the previous one, so a wrapped receiver chain is not drawn (or exported)
/// as one `LineString` running back across the whole map.
///
/// Two cuts, matching the reference's two reasons: `skip` (an optional
/// predicate — the renderer passes "is this point inside an open-water body",
/// so a river disappears under a lake surface; `exportGeoJSON` passes `null`,
/// because a lake reach is real hydrology and belongs in the geometry) and
/// the antimeridian seam, an x-jump of more than half the grid width.
///
/// Runs at the render/export sites only — `trace_river_polylines` itself is
/// untouched, so the `generate()`/carve pipeline stays bit-identical. Runs of
/// fewer than two points are dropped, exactly as the tracer drops them.
pub fn split_river_polylines(
    polys: &[Vec<(f64, f64)>],
    w: usize,
    skip: Option<&dyn Fn((f64, f64)) -> bool>,
) -> Vec<Vec<(f64, f64)>> {
    /// End the current run: keep it only if it is drawable, then start fresh.
    fn cut(run: &mut Vec<(f64, f64)>, out: &mut Vec<Vec<(f64, f64)>>) {
        if run.len() >= 2 {
            out.push(std::mem::take(run));
        } else {
            run.clear();
        }
    }

    let half = w as f64 * 0.5;
    let mut out: Vec<Vec<(f64, f64)>> = Vec::new();
    for pl in polys {
        let mut run: Vec<(f64, f64)> = Vec::new();
        for &p in pl {
            if skip.is_some_and(|f| f(p)) {
                cut(&mut run, &mut out);
                continue;
            }
            if run.last().is_some_and(|&last| (p.0 - last.0).abs() > half) {
                cut(&mut run, &mut out);
            }
            run.push(p);
        }
        cut(&mut run, &mut out);
    }
    out
}

/// One addressable river — a traced, drawable run of the receiver tree with
/// the readings that belong to the *run* rather than to a cell.
///
/// # There was no river entity, and this is the shape the reference implies
///
/// `buildRiverNetwork` returns rasters (`order`, `intensity`, `depth`, `recv`,
/// `slope`, `omax`); nothing in the reference aggregates a channel run into a
/// named object. What it does have is `drawRiverWays` (reference line 9473),
/// which per polyline computes `maxO` — *"the reference rescans the polyline
/// rather than trusting the source cell's order"*, as `geojson_bridge.rs`
/// already puts it — and colours the stroke by it. So a river here is exactly
/// what the reference draws as one: a `split_river_polylines` run, carrying
/// `maxO`. Everything else on this struct is read off rasters the engine
/// already retains, at cells this run already owns.
///
/// `pts` are cell centres (`col+0.5`, `row+0.5`), head first and mouth last —
/// `trace_river_polylines`' own downstream order.
pub struct River {
    pub pts: Vec<(f64, f64)>,
    /// Highest Strahler order anywhere on the run (`drawRiverWays`' `maxO`).
    pub order: i16,
    /// Summed segment length in grid cells.
    pub length_cells: f64,
    /// The largest `flow_discharge` anywhere on the run — the same
    /// rescan-the-polyline rule `order` follows (`drawRiverWays`' `maxO`).
    ///
    /// **Not the value at the mouth, and that is a correction rather than a
    /// preference.** The polyline follows `build_channels`' receiver tree,
    /// which is a D∞ *aspect* projection (Tarboton 1997); `flow_discharge`
    /// accumulated along `compute_flow`'s plain D8 steepest-descent tree, and
    /// the carve pass then moved the field under both. Those are different
    /// trees, so discharge is **not monotone** down a traced run. Measured on
    /// a real 192x144 world (`cartalith-godot/tests/godot_it/river_entities.rs`): a run
    /// whose head carries 11.29 and whose mouth carries 3.32. Reporting the
    /// mouth would have shown a trunk as a trickle.
    pub discharge: f32,
    /// `flow_discharge` at the outlet cell specifically — kept alongside
    /// [`River::discharge`] because the two genuinely differ (see above) and a
    /// caller asking "what leaves this river" means this one.
    pub mouth_discharge: f32,
    /// Channel half-width in cells ([`channel_disc`]) at the run's last OWN
    /// cell -- the mouth for an outlet, the cell above the confluence for a
    /// tributary (whose mouth belongs to its trunk) -- or `None` when that
    /// cell carries no positive flow.
    pub half_width_cells: Option<f64>,
    /// How many other runs end on a cell of this one.
    pub tributaries: u32,
    /// Cell index of the first point (the headwater).
    pub head: u32,
    /// Cell index of the last point (the outlet).
    pub mouth: u32,
    /// Which traced chain the run was cut from: runs with one value are the pieces of one river, cut where it crosses a
    /// wrapping world's date line, in flow order (the last holds the mouth). On a world that does not wrap, every run has
    /// its own. Identity across runs of one call only; never stored.
    pub chain: u32,
}

/// Every river on the world, as [`River`] entities.
///
/// Reuses the pair the GeoJSON exporter and the urban pass already run —
/// `trace_river_polylines` then `split_river_polylines(.., None)` — so an
/// entity is one *drawable* run: a receiver chain that wraps the antimeridian
/// becomes two rivers rather than one that streaks back across the map, which
/// is the same cut `export_geojson` makes and for the same reason. No lake
/// predicate, again matching the exporter: a lake reach is real hydrology.
///
/// `min_order` is clamped to `>= 1` by `trace_river_polylines` itself. Order 1
/// is thousands of headwater trickles on a large world; 2 is what
/// `EXPORT_MIN_RIVER_ORDER` uses.
///
/// # Tributaries are counted, not estimated
///
/// `trace_river_polylines` traces main stems first and stops a run at the
/// first already-visited cell, pushing that shared cell as the run's last
/// point — so a tributary's mouth *is* a cell of its trunk. Counting is
/// therefore exact: map every cell to the run that claimed it first (trunks
/// claim first, by that same ordering), then charge each run's mouth to the
/// run that owns it. A run whose mouth cell is its own is an outlet to sea,
/// lake or off-network, and charges nobody.
#[allow(clippy::too_many_arguments)]
pub fn river_entities(
    order: &[i16],
    recv: &[i32],
    flow: &[f32],
    fld: &[f32],
    w: usize,
    h: usize,
    min_order: i32,
    thresh: f64,
    width_k: f64,
    wrap: bool,
) -> Vec<River> {
    let n = w * h;
    if n == 0 || order.len() < n || recv.len() < n || flow.len() < n || fld.len() < n {
        return Vec::new();
    }
    // Cut chain by chain, so each piece keeps the number of the chain it came from ([`River::chain`]); the pieces and
    // their order are those of one cut over all chains.
    let (polys, chains): (Vec<_>, Vec<u32>) = trace_river_polylines(order, recv, w, h, min_order)
        .into_iter()
        .zip(0u32..)
        .flat_map(|(chain, k)| split_river_polylines(&[chain], w, None).into_iter().map(move |piece| (piece, k)))
        .unzip();
    let lmax = channel_lmax(n);

    // Cell -> owning run, first writer wins (see the doc comment: trunks are
    // traced first, so a shared junction cell belongs to the trunk).
    let mut owner = vec![u32::MAX; n];
    let cell_of = |p: (f64, f64)| -> usize { (p.1 as usize).min(h - 1) * w + (p.0 as usize).min(w - 1) };
    for (ri, pl) in polys.iter().enumerate() {
        for &p in pl {
            let c = cell_of(p);
            if owner[c] == u32::MAX {
                owner[c] = ri as u32;
            }
        }
    }

    let mut out: Vec<River> = polys
        .iter()
        .enumerate()
        .map(|(ri, pl)| {
            let head = cell_of(pl[0]);
            let mouth = cell_of(pl[pl.len() - 1]);
            // A tributary's mouth is a cell of its TRUNK (see the doc comment),
            // so `channel_disc` there is the width *below* the confluence, and
            // every tributary drew as wide as the river it joins -- two equal
            // bands side by side into every junction. Its own last cell is
            // the width it actually has.
            let width_cell = if owner[mouth] as usize != ri { cell_of(pl[pl.len() - 2]) } else { mouth };
            let mut max_o = 0i16;
            let mut max_q = 0.0f32;
            let mut length_cells = 0.0f64;
            for (k, &p) in pl.iter().enumerate() {
                let c = cell_of(p);
                let o = order[c];
                if o > max_o {
                    max_o = o;
                }
                if flow[c] > max_q {
                    max_q = flow[c];
                }
                if k > 0 {
                    let q = pl[k - 1];
                    length_cells += js_hypot(p.0 - q.0, p.1 - q.1);
                }
            }
            River {
                pts: pl.clone(),
                order: max_o,
                length_cells,
                discharge: max_q,
                mouth_discharge: flow[mouth],
                half_width_cells: channel_disc(fld, flow, order, w, h, wrap, thresh, width_k, lmax, width_cell)
                    .map(|d| d.half_w),
                tributaries: 0,
                head: head as u32,
                mouth: mouth as u32,
                chain: chains[ri],
            }
        })
        .collect();

    for ri in 0..out.len() {
        let trunk = owner[out[ri].mouth as usize];
        if trunk != u32::MAX && trunk as usize != ri {
            out[trunk as usize].tributaries += 1;
        }
    }
    out
}

/// How [`river_entities`]' runs are DRAWN, without changing what they are.
///
/// Owner, 2026-09-22, on the vector river strokes: *"make sure that rivers
/// don't become interrupted lines visually and connect them. Neither the tons
/// of parallel rivers."* Both are real properties of the traced runs, measured
/// on the shell's own 2048x1312 world (`_riverconnect_probe.gd`) before this
/// existed: 344 runs ended on dry land one D8 step from another run, and 56
/// ran alongside a heavier one.
///
/// * **Interrupted.** A run does not only end at a confluence or the sea: the
///   channel receiver tree has land pits (`recv == -1`), and the river resumes
///   as a new "source" a cell away. Following `recv` past such a mouth never
///   reached another run in 9 steps on either measured world, so the tree
///   itself offers no link -- the bridge is drawn, to the nearest cell of
///   another drawn run within ONE D8 step, the same reach the trace itself
///   links cells across. Never from a coastal mouth (it or a neighbour at or
///   below `sea_level`), where the adjacent run is a different river's mouth.
///   Never to one of the run's own tributaries, which would draw a loop, nor
///   to any run that already drains into this one (so two runs are never
///   bridged onto each other's mouths), nor -- given receiver data -- to a run
///   whose water flows downhill into this one without being traced into it:
///   that bridge would run backwards (seed 24601, a 2-cell fragment bridged
///   onto the end of the run that drains through it); the upstream run joins
///   the fragment instead.
///   **Where no run is that close the river is continued DOWNHILL** -- see
///   [`RiverDrawPlan::extension`]: the channel mask is a D-infinity aspect
///   projection and the flow tree a D8 steepest descent, two different trees,
///   so a traced run routinely stops 1.5-12 cells short of where the water
///   goes (measured: 111-150 of 900-1140 drawn runs per world, median undrawn
///   path 5 cells; `tests/params_it/river_gap_harness.rs`).
/// * **Parallel.** The channel mask is often more than one cell wide, and
///   each column traces as its own run beside the others. Runs are visited
///   heaviest first -- weight is the largest `flow` over the run's OWN cells,
///   excluding a mouth that belongs to its trunk (that cell is shared, so
///   counting it gives a tributary its trunk's discharge; measured, pairs of
///   runs tied at exactly that value) -- and a run is hidden when at least
///   [`PARALLEL_MIN_CELLS`] of its own cells, and at least half of them, lie
///   within the two strokes' half-widths plus [`PARALLEL_GAP_CELLS`] of a
///   single already-kept run -- close enough to draw as one band. A real
///   tributary meets its trunk at an angle and approaches it for only its
///   last few cells. A run that ended on a now-hidden run reconnects to what
///   is drawn by that same reach.
/// * **Comb.** (Ruling BW item 3, 2026-10-10.) The hug rule only sees strokes
///   a couple of cells apart; on steep smooth coastal ramps the flow runs in
///   parallel one-cell strips a few cells further apart than that and still
///   reads as a comb into the shore. A coastal order-1 run with no tributary
///   and a discharge under [`COMB_DISCHARGE_FRAC`] of the grid is hidden when a
///   heavier kept coastal run runs within [`COMB_SPACING_FACTOR`] x its own
///   length (at most [`COMB_MAX_SPACING_CELLS`]) of at least half its cells
///   and of its outlet: about one river per two stream lengths (spacing factor `2.0`
///   since Ruling CA item 4, a labelled judgement; the Ruling BW pass used
///   `0.5`, the order of the ratio Hovius 1996 reports -- see
///   [`COMB_SPACING_FACTOR`] for what that citation does and does not support).
///   Draw-side only: channels, flow and every golden are untouched, and a
///   thinned run is a `parallel_of` run like any other (so the map, the tiles
///   and the export, which all go through this plan, thin identically).
///
/// Nothing here moves a run's `pts`, so the entity list, its indices and
/// `pick_river` are unchanged; the caller decides what to draw.
pub struct RiverDrawPlan {
    /// `Some(j)`: this run hugs the heavier run `j` and is not drawn.
    pub parallel_of: Vec<Option<usize>>,
    /// A cell centre this run's stroke continues to past its traced end: the
    /// cell of another drawn run (or of another run's [`Self::extension`]) it
    /// joins. After any [`Self::extension`] cells, when the run has some.
    pub bridge: Vec<Option<(f64, f64)>>,
    /// Land cell centres this run's stroke is carried through, in order, after
    /// its last traced cell and before [`Self::bridge`] (or before the shore,
    /// where `bridge` is `None` -- the renderer's `coast_end` carries the last
    /// one to the water). Empty for almost every run.
    ///
    /// **Why** (owner, 2026-09-23, "rivers render as disconnected segments"):
    /// the traced run ended on land with nothing within a D8 step, so the
    /// plan had nothing to bridge to. The water does not stop there: the cell's
    /// channel receiver, then the steepest-descent tree over the depression-
    /// filled routing surface that discharge was accumulated along
    /// (`next`, the `combined_receivers` tree `trace_branch` already follows --
    /// Ruling BA, "branch to its mouth"), leads to the next river or to water.
    /// That path is drawn, at the run's own width (the renderer's width profile
    /// carries the last own reading past a run's own points; it is never
    /// widened), and **only along a path that actually arrives**.
    ///
    /// **Never** drawn on a guess: a walk that has no receiver, steps across
    /// the x seam, loops, runs past [`BRIDGE_WALK_CELLS`], or would join a run
    /// that drains into this one is abandoned whole -- no partial stub, the run
    /// keeps its traced end (the pre-existing, honest, loose end). Hidden
    /// parallel runs stay hidden: [`Self::parallel_of`] is decided before and
    /// untouched, and a walk joins any drawn cell within the same hug reach
    /// that hides a parallel run, so it never runs alongside a river. A run
    /// whose own water flows downhill into this one is no join (it is
    /// upstream): the walk steps past it.
    pub extension: Vec<Vec<(f64, f64)>>,
}

/// Most cells [`RiverDrawPlan::extension`] walks downhill from a run's end
/// before giving up on it. A labelled judgement from the measured undrawn
/// path lengths (`tests/params_it/river_gap_harness.rs`, 2048x1311 at 800 km, three
/// seeds): 87-94% of loose ends reach the next river or water within 24 cells
/// (median 5-6), which was the first cap. The ones that did not were
/// diagnosed one by one (OUTSTANDING_WORK.md "Residual river loose ends after
/// the downhill bridge"): two ORDER-2 rivers (flows ~16 000 and ~10 000) whose
/// receiver paths join an order-3 trunk after 32 and 41 cells, a heavy river
/// continuing into its own trunk rather than an invented river across plains.
/// 48 closes both. Measured at 24 / 48 / 96 on the three seeds: drawn length
/// growth +2.65/+2.10/+2.28% -> +2.82/+2.10/+2.48% (bar 10%), loose ends
/// 2/1/2 -> 0/1/1, new loose ends 0, crossings 0, runs doubled 0, and 96 is
/// identical to 48 (nothing arrives between 49 and 96 cells, so a longer cap
/// buys nothing). Cost: on seed 71077345 the longest walk adds 17 uphill
/// steps against the raw field, max rise 5.6e-4 against the bar's 1e-3.
/// Mutation-tested: `river_gap_bars` and the plan's unit tests fail when it is
/// 0 or 1, and the boundary test pins it exactly.
pub const BRIDGE_WALK_CELLS: usize = 48;

/// Fewest own cells alongside another run before a run counts as a parallel
/// duplicate rather than a tributary meeting it (see [`RiverDrawPlan`]).
pub const PARALLEL_MIN_CELLS: usize = 3;

/// Ground, in cells, between two strokes' edges below which they read as one
/// band (see [`RiverDrawPlan`]). Sized on the owner's own example: the
/// shell's 2048x1312 world draws an order-3 trunk and an order-1 stream side
/// by side for ~20 cells at centre distances of mostly 2.83 cells (two
/// diagonal steps) -- 1.83 cells of ground between 1-cell strokes. `1.0`
/// leaves that pair drawn; `2.0` is the smallest whole value that hides it.
/// Measured share of river cells hidden at `2.0`: 10% there, but 40% on an
/// 800 km / 384x288 world, where the channel mask is dense per cell.
pub const PARALLEL_GAP_CELLS: f64 = 2.0;

/// Comb thinning's spacing, as a fraction of a stream's own length `L`:
/// two coastal order-1 streams whose lines run within `2.0 * L` of each other
/// are one comb, and only the heavier is drawn.
///
/// **What the citation supports, and what it does not.** Hovius (1996),
/// "Regular spacing of drainage outlets from linear mountain belts" (Basin
/// Research 8, 29-44) -- the owner's stated reference for Ruling BW item 3
/// (2026-10-10) -- gives the ORDER of the ratio: outlets along a range front
/// sit at a spacing of roughly half the length of the streams between divide
/// and front. The first value here, `0.5`, was that ratio as the owner gave
/// it. **`2.0` is NOT in the paper**: it is a **labelled judgement**, chosen
/// from a measured (factor, cap) grid after the owner asked in Ruling CA item
/// 4 for combs to be thinned MORE strongly than the `0.5` pass did
/// (`cartalith-godot/tests/params_it/river_comb_harness.rs`, `river_comb_grid`, four
/// worlds, 2026-10-11). On seed 246371 (512x328, 40 075 km) factor 1.0 -> 2.0
/// raised the strands removed from 28 to 52 and cut straight order-1 strips
/// with a parallel neighbour (within 8 cells) from 54 to 39 (unthinned: 78);
/// factors 4 and 8 removed only 66 and 69 and left the same 39, so 2.0 is the
/// first-step knee. Connectivity damage (shore rivers lost, tributaries
/// orphaned, hosts themselves hidden) was 0 at every one of the 16 pairs on
/// every world, and order >= 3, trunk and fan-mouth length did not move.
/// Reverting to `0.5` (with cap 24) restores the Ruling BW pass exactly.
///
/// **Limit.** The pass cannot reach the interior hatching on that world: its
/// guards, not this spacing, bind (see [`COMB_DISCHARGE_FRAC`]).
///
/// Why it is needed: on steep smooth coastal and ridge ramps the D8 and
/// D-infinity trees run in parallel one-cell strips (after Ruling BV: 400
/// streak runs at density 1.55 and 228 at 1.0 on seed 246371), each a
/// separate river a cell or two from the next, far closer than any real range
/// front spaces its outlets. See [`COMB_MAX_ORDER`] for what is never thinned.
pub const COMB_SPACING_FACTOR: f64 = 2.0;

/// Upper bound on the comb spacing, in cells. A **labelled judgement** whose
/// only job is to bound the neighbour search (a run's `L` can be hundreds of
/// cells) and to keep one long order-1 trickle from hiding every stream on a
/// whole coast: 32 cells is ~630 km on the owner's 2048-wide 40 075 km world
/// (it was 24 cells, ~470 km, under Ruling BW; raised in step with
/// [`COMB_SPACING_FACTOR`], Ruling CA item 4). The grid above found it
/// non-binding on every harness world (the longest comb strand measured 24 to
/// 44 cells; raising it to 64, 100 and 200 changed nothing there beyond one
/// strand on seed 24601). Not from a citation: a labelled judgement.
pub const COMB_MAX_SPACING_CELLS: f64 = 32.0;

/// The Ruling BW (2026-10-10) comb parameters, `(factor, cap in cells)`,
/// before Ruling CA item 4 strengthened them. Kept only so
/// `cartalith-godot/tests/params_it/river_comb_harness.rs` can draw the before/after
/// comparison the owner approves on; the app never uses it.
pub const COMB_RULING_BW: (f64, f64) = (0.5, 24.0);

/// The highest Strahler order a run can have and still be thinned as a comb
/// tooth. **A labelled judgement**: a comb is made of order-1 strips (the
/// measured streak runs are order 1 by definition), and an order-2 run has
/// absorbed two order-1 streams -- a small but real drainage system whose
/// parallel neighbour is a genuine second river. Together with
/// [`COMB_DISCHARGE_FRAC`] and "no tributaries" this is the cap that keeps a
/// real, lighter parallel river from being hidden: a run with any tributary,
/// order 2 or more, or a heavy discharge is never a comb tooth.
pub const COMB_MAX_ORDER: i16 = 1;

/// A run whose discharge reaches this share of the grid's cell count is never
/// thinned. **A labelled judgement, deliberately the same value as
/// `cartalith_render::river_delta::MIN_DISCHARGE_FRAC`** (2e-4: the owner
/// world's own 90th percentile over all its river mouths; that constant's doc
/// has the measurement), so every river big enough to get a delta fan is also
/// too big to thin and thinning can never remove a fan-bearing mouth. **Known
/// limit (measured 2026-10-11, seed 246371 at 512x328):** this share is only
/// ~34 cells of discharge there, so most order-2 runs without tributaries count
/// as heavy or join another run and are never teeth; the comb pass cannot reach
/// that world's interior hatching whatever the spacing, and raising this is a
/// river-threshold change (Ruling BV) needing an owner ruling. It also
/// protects the largest single-run order-1 outlets, which the order cap alone
/// would not (the owner world's biggest, 1.5 % of its grid, is order 1).
pub const COMB_DISCHARGE_FRAC: f32 = 2.0e-4;

/// See [`RiverDrawPlan`], including its comb-thinning paragraph.
///
/// The plan the app draws: [`river_draw_plan_unthinned`] plus the comb
/// thinning (Ruling BW item 3). The map, the deep-zoom tiles and the export
/// all reach this one call through `WorldGen::river_draws`.
#[allow(clippy::too_many_arguments)]
pub fn river_draw_plan(
    rivers: &[River],
    flow: &[f32],
    fld: &[f32],
    sea_level: f64,
    w: usize,
    h: usize,
    next: &[i32],
    water: &[u8],
) -> RiverDrawPlan {
    draw_plan(rivers, flow, fld, sea_level, w, h, next, water, Some((COMB_SPACING_FACTOR, COMB_MAX_SPACING_CELLS)))
}

/// [`river_draw_plan`] with the comb spacing `(factor, cap in cells)` given
/// instead of read from [`COMB_SPACING_FACTOR`] / [`COMB_MAX_SPACING_CELLS`].
/// Exists only so a measurement can compare two strengths on one world
/// (`cartalith-godot/tests/params_it/river_comb_harness.rs`); the app never calls it.
#[allow(clippy::too_many_arguments)]
pub fn river_draw_plan_with_comb(
    rivers: &[River],
    flow: &[f32],
    fld: &[f32],
    sea_level: f64,
    w: usize,
    h: usize,
    next: &[i32],
    water: &[u8],
    comb: (f64, f64),
) -> RiverDrawPlan {
    draw_plan(rivers, flow, fld, sea_level, w, h, next, water, Some(comb))
}

/// The plan as it was before comb thinning: only the hug rule
/// ([`PARALLEL_GAP_CELLS`]). Exists so a measurement can put the two plans of
/// one world side by side (`cartalith-godot/tests/params_it/river_comb_harness.rs`); the
/// app never calls it.
#[allow(clippy::too_many_arguments)]
pub fn river_draw_plan_unthinned(
    rivers: &[River],
    flow: &[f32],
    fld: &[f32],
    sea_level: f64,
    w: usize,
    h: usize,
    next: &[i32],
    water: &[u8],
) -> RiverDrawPlan {
    draw_plan(rivers, flow, fld, sea_level, w, h, next, water, None)
}

/// The shared body of the public plans; `comb` is `Some((spacing factor, cap
/// in cells))` to switch the comb pass on at that strength, `None` for off.
/// Everything but that pass is identical, so the two plans differ
/// only in `parallel_of` entries the pass added (and the bridges and
/// extensions that follow from them).
///
/// `next` is the downhill receiver of every cell (`n` entries, `-1` for none,
/// the repository's receiver convention): the channel receiver where a cell has
/// one, the steepest-descent one otherwise (`combined_receivers` in
/// `cartalith-godot`). `water` is the DRAWN water classification (`0` land,
/// nonzero ocean or lake, `n` entries). Both feed only
/// [`RiverDrawPlan::extension`]; a slice that is not `n` long (the empty slice,
/// say) means "no downhill data" and yields no extension -- never a guessed one
/// -- which is exactly the plan as it was before the extension existed.
#[allow(clippy::too_many_arguments)]
fn draw_plan(
    rivers: &[River],
    flow: &[f32],
    fld: &[f32],
    sea_level: f64,
    w: usize,
    h: usize,
    next: &[i32],
    water: &[u8],
    comb: Option<(f64, f64)>,
) -> RiverDrawPlan {
    let n = w * h;
    let mut plan = RiverDrawPlan {
        parallel_of: vec![None; rivers.len()],
        bridge: vec![None; rivers.len()],
        extension: vec![Vec::new(); rivers.len()],
    };
    if n == 0 || flow.len() < n || fld.len() < n {
        return plan;
    }
    let cell_of = |p: (f64, f64)| -> usize { (p.1 as usize).min(h - 1) * w + (p.0 as usize).min(w - 1) };
    let neighbours = |c: usize| {
        let (x, y) = ((c % w) as i64, (c / w) as i64);
        // Orthogonal first, so a nearest-first scan prefers distance 1 over sqrt 2.
        [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)]
            .into_iter()
            .map(move |(dx, dy)| (x + dx, y + dy))
            .filter(|&(x, y)| x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h)
            .map(|(x, y)| y as usize * w + x as usize)
    };
    // First writer owns a cell -- `river_entities`' own rule, so a tributary's
    // mouth resolves to its trunk.
    let mut owner = vec![usize::MAX; n];
    for (i, r) in rivers.iter().enumerate() {
        for &p in &r.pts {
            let c = cell_of(p);
            if owner[c] == usize::MAX {
                owner[c] = i;
            }
        }
    }
    let own_cells = |i: usize| -> Vec<usize> {
        let r = &rivers[i];
        let joins = owner[r.mouth as usize] != i;
        r.pts[..r.pts.len() - usize::from(joins)].iter().map(|&p| cell_of(p)).collect()
    };
    let weight: Vec<f32> =
        (0..rivers.len()).map(|i| own_cells(i).iter().map(|&c| flow[c]).fold(0.0f32, f32::max)).collect();
    // Drawn stroke width in cells -- what `get_rivers()` hands the renderer,
    // with the `channel_disc` floor (half-width 0.5) where it has none.
    let wid = |i: usize| rivers[i].half_width_cells.map_or(1.0, |hw| 2.0 * hw);
    let max_w = (0..rivers.len()).map(wid).fold(1.0f64, f64::max);
    // Two strokes read as one band when their centrelines are closer than
    // their half-widths plus `PARALLEL_GAP_CELLS` of ground.
    let reach = |i: usize, o: usize| (wid(i) + wid(o)) * 0.5 + PARALLEL_GAP_CELLS;
    // Every cell within `r` of `c`, nearest first (row-major on ties).
    let window = |c: usize, r: f64| -> Vec<(f64, usize)> {
        let (x, y) = ((c % w) as i64, (c / w) as i64);
        let k = r.floor() as i64;
        let mut v: Vec<(f64, usize)> = (-k..=k)
            .flat_map(|dy| (-k..=k).map(move |dx| (dx, dy)))
            .map(|(dx, dy)| (((dx * dx + dy * dy) as f64).sqrt(), x + dx, y + dy))
            .filter(|&(d, nx, ny)| d <= r && nx >= 0 && ny >= 0 && (nx as usize) < w && (ny as usize) < h)
            .map(|(d, nx, ny)| (d, ny as usize * w + nx as usize))
            .collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v
    };

    let mut order: Vec<usize> = (0..rivers.len()).collect();
    order.sort_by(|&a, &b| weight[b].total_cmp(&weight[a]).then(a.cmp(&b)));
    // Kept cells in WEIGHT order, for the hug test and the comb test only.
    let mut kept = vec![usize::MAX; n];
    // The same cells restricted to runs that are actually DRAWN (not
    // comb-thinned): the comb test's candidate hosts.
    let mut drawn_kept = vec![usize::MAX; n];
    // Whether cell `c` or a neighbour is drawn water or at/below sea level:
    // the shore a comb tooth ends on. `water` is honoured only when it is `n`
    // long (the empty slice means "no water data", as everywhere in this fn).
    let shore = |c: usize| {
        let wet = |q: usize| fld[q] as f64 <= sea_level || (water.len() == n && water[q] != 0);
        wet(c) || neighbours(c).any(wet)
    };
    // Discharge at or above which a run is never a comb tooth.
    let comb_cap = COMB_DISCHARGE_FRAC * n as f32;
    // **Comb thinning: the kept run that hides run `i` as a comb tooth, if
    // any.** `i` is a tooth when ALL of: it is order <= [`COMB_MAX_ORDER`],
    // has no tributary, carries less than `comb_cap`, owns its outlet cell
    // (it is not itself a tributary) and that outlet is on a shore -- a comb
    // is a row of independent streams reaching one coast, never a stream that
    // joins something. And a heavier KEPT run `j`, which also ends on a shore,
    // has at least [`PARALLEL_MIN_CELLS`] and at least half of `i`'s own cells
    // within the spacing `S = COMB_SPACING_FACTOR * L` (capped, see
    // [`COMB_MAX_SPACING_CELLS`]) of its cells, with `i`'s OWN outlet among
    // them (so the pair reaches the shore together, rather than `i` merely
    // passing `j`'s flank). Runs are visited heaviest first, so the heaviest of
    // a comb is kept and each next tooth survives only once it is `S` clear of
    // every kept one: about one river per `S`. Inert for a run whose
    // `length_cells` is under 2 (a hand-built fixture without one). Never
    // hides a trunk, a long river, a tributary-bearing run or any run big
    // enough for a delta fan.
    let comb_host = |i: usize, own: &[usize], kept: &[usize]| -> Option<usize> {
        let r = &rivers[i];
        if r.order > COMB_MAX_ORDER
            || r.tributaries > 0
            || r.discharge >= comb_cap
            || owner[r.mouth as usize] != i
            || !shore(r.mouth as usize)
        {
            return None;
        }
        let (factor, cap) = comb?;
        let s = (factor * r.length_cells).min(cap);
        if s < 1.0 {
            return None;
        }
        let k = s.floor() as i64;
        let mouth_cell = *own.last()?;
        let mut alongside: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
        let mut at_mouth: Vec<usize> = Vec::new();
        for &c in own {
            let (x, y) = ((c % w) as i64, (c / w) as i64);
            let mut seen: Vec<usize> = Vec::new();
            for dy in -k..=k {
                let ny = y + dy;
                if ny < 0 || ny >= h as i64 {
                    continue;
                }
                for dx in -k..=k {
                    let nx = x + dx;
                    if nx < 0 || nx >= w as i64 || ((dx * dx + dy * dy) as f64).sqrt() > s {
                        continue;
                    }
                    let o = kept[ny as usize * w + nx as usize];
                    if o != usize::MAX && o != i && !seen.contains(&o) {
                        seen.push(o);
                        *alongside.entry(o).or_insert(0) += 1;
                        if c == mouth_cell {
                            at_mouth.push(o);
                        }
                    }
                }
            }
        }
        alongside
            .iter()
            .filter(|&(&j, &cnt)| {
                cnt >= PARALLEL_MIN_CELLS && 2 * cnt >= own.len() && at_mouth.contains(&j) && shore(rivers[j].mouth as usize)
            })
            .max_by_key(|&(&j, &cnt)| (cnt, std::cmp::Reverse(j)))
            .map(|(&j, _)| j)
    };
    for &i in &order {
        let own = own_cells(i);
        let mut alongside: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
        let r_max = wid(i) * 0.5 + max_w * 0.5 + PARALLEL_GAP_CELLS;
        for &c in &own {
            let mut seen: Vec<usize> = Vec::new();
            for (d, q) in window(c, r_max) {
                let o = kept[q];
                if o != usize::MAX && o != i && !seen.contains(&o) && d <= reach(i, o) {
                    seen.push(o);
                    *alongside.entry(o).or_insert(0) += 1;
                }
            }
        }
        let hug = alongside
            .iter()
            .filter(|&(_, &k)| k >= PARALLEL_MIN_CELLS && 2 * k >= own.len())
            .max_by_key(|&(&j, &k)| (k, std::cmp::Reverse(j)));
        if let Some((&j, _)) = hug {
            // `j` can be a comb-thinned run (it stays in `kept`, below): point
            // at the drawn run that hides IT, so a host is never itself hidden.
            plan.parallel_of[i] = Some(plan.parallel_of[j].unwrap_or(j));
            continue;
        }
        for &p in &rivers[i].pts {
            let c = cell_of(p);
            if kept[c] == usize::MAX {
                kept[c] = i;
            }
        }
        // Comb thinning (Ruling BW item 3): a run the hug rule kept can still
        // be one tooth of a coastal comb -- see `comb_host`. Its cells went
        // into `kept` ABOVE regardless, so every later hug decision is the one
        // the unthinned plan makes (a thinned tooth must not let a run it hid
        // reappear); only `drawn_kept`, the comb test's host cells, leaves it
        // out.
        if comb.is_some() {
            if let Some(j) = comb_host(i, &own, &drawn_kept) {
                plan.parallel_of[i] = Some(j);
                continue;
            }
        }
        for &p in &rivers[i].pts {
            let c = cell_of(p);
            if drawn_kept[c] == usize::MAX {
                drawn_kept[c] = i;
            }
        }
    }
    // Drawn cells in TRACE order -- the `owner` rule restricted to drawn runs,
    // so a tributary's mouth resolves to its trunk whichever was heavier.
    let mut drawn = vec![usize::MAX; n];
    for (i, r) in rivers.iter().enumerate() {
        if plan.parallel_of[i].is_some() {
            continue;
        }
        for &p in &r.pts {
            let c = cell_of(p);
            if drawn[c] == usize::MAX {
                drawn[c] = i;
            }
        }
    }

    // The run each drawn run drains into (its trunk, or the run a bridge or an
    // extension joined), so a bridge or a walk never joins a run that already
    // drains into it -- that would draw a loop, and a two-run loop is the false
    // confluence this plan must not create. Built here, BEFORE the pit-bridge
    // pass, and extended by every bridge that pass sets, so that pass cannot
    // bridge two runs onto each other's mouths either (seed 483920, runs 577
    // and 583, OUTSTANDING_WORK.md "Residual river loose ends after the
    // downhill bridge"): the first of the pair bridges onto the second; the
    // second sees that the first already drains into it and refuses.
    let mut down: Vec<Option<usize>> = (0..rivers.len())
        .map(|i| {
            if plan.parallel_of[i].is_some() {
                return None;
            }
            let m = rivers[i].mouth as usize;
            if drawn[m] != i {
                Some(drawn[m]).filter(|&j| j != usize::MAX)
            } else {
                None // a bridge or an extension sets it below
            }
        })
        .collect();
    let drains_into = |down: &[Option<usize>], mut j: usize, i: usize| -> bool {
        for _ in 0..=down.len() {
            if j == i {
                return true;
            }
            match down[j] {
                Some(k) => j = k,
                None => return false,
            }
        }
        // A cycle among the runs that never reaches `i`: `j` does not drain
        // into `i`, so a join is no loop. Refusing here (the first version
        // returned `true`) abandoned every walk that met such a cycle, two of
        // the seven residual loose ends. Since the pit-bridge pass stopped
        // creating such cycles (above) this is a safety net, kept so that a
        // cycle from any other source cannot cancel a walk.
        false
    };
    // Does the water at cell `q` run DOWNHILL into run `i`'s own line? Follows
    // `next` from `q` for at most [`BRIDGE_WALK_CELLS`] steps and reports
    // whether it lands on a cell drawn as run `i`. A bridge or a walk must
    // never join such a cell: the run there is UPSTREAM of `i` (its water
    // flows into `i`), so joining it draws `i` flowing backwards into its own
    // source -- seed 24601 (2017, 1119), where a 2-cell fragment bridged onto
    // the end of the longer run that drains through it, after which that run's
    // own walk was refused as "drains into this one". Answers `false` with no
    // receiver data (`next` empty or not `n` long): the plan without downhill
    // data is the plan it always was, never a guess. A step that is not to an
    // adjacent cell is the x seam, and ends the chain, as it ends a walk.
    let flows_into_run = |q: usize, i: usize| -> bool {
        if next.len() != n {
            return false;
        }
        let mut c = q;
        for _ in 0..BRIDGE_WALK_CELLS {
            let Some(nx) = usize::try_from(next[c]).ok().filter(|&c2| c2 < n) else { return false };
            if (nx % w).abs_diff(c % w) > 1 || (nx / w).abs_diff(c / w) > 1 {
                return false;
            }
            if drawn[nx] == i {
                return true;
            }
            c = nx;
        }
        false
    };

    for i in 0..rivers.len() {
        if plan.parallel_of[i].is_some() {
            continue;
        }
        let m = rivers[i].mouth as usize;
        if drawn[m] != i {
            continue; // ends on another drawn run: already connected
        }
        let coastal = std::iter::once(m).chain(neighbours(m)).any(|c| fld[c] as f64 <= sea_level);
        if coastal {
            continue;
        }
        // A run whose mouth sat on a now-hidden run lost its trunk by the
        // hug's reach, so it reconnects by that reach; a land pit by one D8
        // step (the doc comment's two cases).
        let orphan = owner[m] != i;
        let r_max = if orphan { wid(i) * 0.5 + max_w * 0.5 + PARALLEL_GAP_CELLS } else { std::f64::consts::SQRT_2 };
        let target = window(m, r_max).into_iter().find(|&(d, q)| {
            let j = drawn[q];
            // `drains_into` covers the run whose mouth is on `i` (a tributary)
            // and every longer or cyclic chain onto `i`; `flows_into_run` the
            // run whose WATER reaches `i` through the receiver tree without
            // being traced into it (see `flows_into_run`).
            j != usize::MAX
                && j != i
                && !drains_into(&down, j, i)
                && (!orphan || d <= reach(i, j))
                && !flows_into_run(q, i)
        });
        if let Some((_, q)) = target {
            plan.bridge[i] = Some(((q % w) as f64 + 0.5, (q / w) as f64 + 0.5));
            down[i] = Some(drawn[q]);
        }
    }
    if next.len() != n || water.len() != n {
        return plan;
    }

    // -- The downstream continuation (`RiverDrawPlan::extension`) ------------
    let centre = |c: usize| ((c % w) as f64 + 0.5, (c / w) as f64 + 0.5);
    // A cell on water: drawn water, or at/below sea level. Whether an end
    // BESIDE water has reached it is `mouth_water_cell`'s question, not this.
    let wet = |c: usize| water[c] != 0 || fld[c] as f64 <= sea_level;
    // Cell -> the run whose extension walked over it (`down`, above, says where
    // each run drains).
    let mut claimed = vec![usize::MAX; n];
    // Cell -> the drawn run a HIDDEN parallel run's cell hugs (`parallel_of`),
    // for the cells no drawn run owns. A hidden run is hidden because at least
    // half of it lies within the hug reach of a heavier river, but its other
    // cells can wander off; a walk that steps onto one of the near cells has
    // reached a band the plan hid on purpose, and must join that river there
    // rather than draw the stretch the plan decided not to draw.
    let mut hug = vec![usize::MAX; n];
    for (h_run, r) in rivers.iter().enumerate() {
        let Some(j) = plan.parallel_of[h_run] else { continue };
        for &p in &r.pts {
            let c = cell_of(p);
            if drawn[c] == usize::MAX && hug[c] == usize::MAX {
                hug[c] = j;
            }
        }
    }
    for &i in &order {
        if plan.parallel_of[i].is_some() || plan.bridge[i].is_some() {
            continue;
        }
        let m = rivers[i].mouth as usize;
        // Only a run's own end (not one that joined a trunk), never a mouth on
        // water, and never one whose water `coast_end` carries the stroke into
        // -- the SAME rule, `mouth_water_cell`, over the same receivers
        // (`next`; the renderer passes it the same tree). Not "any water in
        // the 3x3" (the test until 2026-10-12): water only beside or behind
        // the end is not where it drains, `coast_end` refuses it, and the end
        // was left half a cell short (see `mouth_water_cell`'s doc).
        if drawn[m] != i || wet(m) || mouth_water_cell(&rivers[i].pts, |c| water[c] != 0, Some(next), w, h).is_some() {
            continue;
        }
        let r_max = wid(i) * 0.5 + max_w * 0.5 + PARALLEL_GAP_CELLS;
        let mut path: Vec<usize> = Vec::new();
        let mut join: Option<usize> = None;
        let mut arrived = false;
        let mut cur = m;
        for _ in 0..BRIDGE_WALK_CELLS {
            let Some(nx) = usize::try_from(next[cur]).ok().filter(|&c| c < n) else { break };
            // x wraps, y does not, and the runs are cut at the seam: a step
            // that is not to an adjacent cell is the seam, and this run stops.
            if (nx % w).abs_diff(cur % w) > 1 || (nx / w).abs_diff(cur / w) > 1 {
                break;
            }
            // A loop, or back onto the run's own water: no arrival. (Mutation-
            // equivalent: the cap and the arrival test alone give the same plan;
            // the guard names the case and stops a cycle at once.)
            if nx == m || drawn[nx] == i || path.contains(&nx) {
                break;
            }
            // Join the nearest cell of another drawn run, or of an earlier
            // run's extension, within the reach that hides a parallel run.
            let target = window(nx, r_max).into_iter().find(|&(d, q)| {
                let j = if drawn[q] != usize::MAX { drawn[q] } else { claimed[q] };
                // `flows_into_run`: a run found within reach can be UPSTREAM of
                // this one (seed 24601: the fragment's walk met the end of the
                // run that drains through it); joining it is backwards.
                j != usize::MAX && j != i && d <= reach(i, j) && !drains_into(&down, j, i) && !flows_into_run(q, i)
            });
            if let Some((_, q)) = target {
                if q != nx {
                    path.push(nx);
                }
                join = Some(q);
                arrived = true;
                break;
            }
            // A hidden parallel run's cell that is within the walk's reach of
            // the heavier run it hugs: join that run at its nearest cell, or
            // give up if it drains into this one -- never run along the band
            // (`PARALLEL_MIN_CELLS`). A hidden cell beyond that reach is no
            // band at all (the hidden run's own far tail, measured on seeds
            // 483920/24601/71077345) and is walked like any other land cell.
            // A hidden run hugging THIS run's own line is no band to join and no
            // river that drains into it: it is the run's own hidden twin lying
            // along its mouth (seed 483920, run 1080), so the walk steps over
            // it like any land cell instead of giving up beside the join.
            if hug[nx] != usize::MAX && hug[nx] != i {
                let hj = hug[nx];
                if drains_into(&down, hj, i) {
                    break;
                }
                if let Some((_, q)) = window(nx, r_max).into_iter().find(|&(_, q)| drawn[q] == hj) {
                    path.push(nx);
                    join = Some(q);
                    arrived = true;
                    break;
                }
            }
            // The cell is another run's, one that drains into this run (a
            // join would be a loop): no arrival.
            if drawn[nx] != usize::MAX || claimed[nx] != usize::MAX {
                break;
            }
            path.push(nx);
            // Arrived at the water when the walked end is on it, or when
            // `coast_end` will carry the stroke from here into it: the same
            // `mouth_water_cell` question as the mouth's skip above, asked of
            // the last step (`coast_end` reads the extended run's last two
            // points). Not "any water in the 3x3" (the test until
            // 2026-10-12): a walk that stopped beside a lake it was not
            // draining into left the stroke short of it, as the mouth did.
            if wet(nx) || mouth_water_cell(&[centre(cur), centre(nx)], |c| water[c] != 0, Some(next), w, h).is_some() {
                arrived = true;
                break;
            }
            cur = nx;
        }
        if !arrived {
            continue;
        }
        for &c in &path {
            if drawn[c] == usize::MAX && claimed[c] == usize::MAX {
                claimed[c] = i;
            }
        }
        plan.extension[i] = path.iter().map(|&c| centre(c)).collect();
        if let Some(q) = join {
            plan.bridge[i] = Some(centre(q));
            let j = if drawn[q] != usize::MAX { drawn[q] } else { claimed[q] };
            down[i] = Some(j).filter(|&j| j != usize::MAX);
        }
    }
    plan
}

/// The water cell a river ending on dry land runs into, or `None`: **the one
/// rule** both [`RiverDrawPlan::extension`] (which leaves an end with such a
/// cell to the renderer) and the renderer's `coast_end` (`cartalith-godot`
/// `river_stroke_core.rs`, which carries the stroke on to that cell's shore) read,
/// so the two cannot disagree about which ends meet water.
///
/// - `pts`: the run's drawn points, cell centres, mouth last.
/// - `is_water(c)`: whether cell `c` is drawn water.
/// - `recv`: each cell's downhill receiver (`-1` for none), or `None`.
///
/// The answer, for the last point's cell `m`:
/// - `None` when `m` is itself water (the caller's shoreline cut ends that
///   stroke) or out of the arrays;
/// - `recv[m]`, when that is a water neighbour: the water goes there, whichever
///   way the run was heading;
/// - otherwise the water neighbour most nearly straight on from the run's last
///   step, **strictly ahead** (`cos > 0`): a river does not turn back, or
///   sideways, to reach water it is not flowing into;
/// - `None` when nothing qualifies, even with water beside or behind `m`.
///
/// **Why the plan reads it** (2026-10-12, after the Ruling CF addendum's
/// receiver guard; `RIVER_GATE_MEASUREMENTS.md` "After the fix"): the plan
/// used to skip the downhill walk for any end with water anywhere in its 3x3,
/// trusting `coast_end` to reach it. Three ends `_riverzoom_probe` (since deleted) found (seed
/// 483920 at 512x328, two on the owner's world) were tributaries ending on a
/// trunk the plan had hidden as a parallel run, beside a lake cell behind or
/// beside them; `coast_end` rightly refused that water, the walk never ran,
/// and the stroke stopped half a cell from the lake while the water carried on
/// downhill along the hidden trunk. Asking this function instead sends exactly
/// those ends down the walk and leaves every end `coast_end` carries as it was.
///
/// Neighbours do not wrap in x (the runs are cut at the seam). Must never
/// return a cell that is not one of `m`'s eight neighbours.
pub fn mouth_water_cell(
    pts: &[(f64, f64)],
    is_water: impl Fn(usize) -> bool,
    recv: Option<&[i32]>,
    w: usize,
    h: usize,
) -> Option<usize> {
    if w == 0 || h == 0 {
        return None;
    }
    let last = *pts.last()?;
    let (mx, my) = ((last.0.floor().max(0.0) as usize).min(w - 1), (last.1.floor().max(0.0) as usize).min(h - 1));
    let m = my * w + mx;
    if is_water(m) {
        return None;
    }
    let centre = |c: usize| ((c % w) as f64 + 0.5, (c / w) as f64 + 0.5);
    let wet_nbs: Vec<usize> = (-1i64..=1)
        .flat_map(|dy| (-1i64..=1).map(move |dx| (dx, dy)))
        .filter(|&d| d != (0, 0))
        .map(|(dx, dy)| (mx as i64 + dx, my as i64 + dy))
        .filter(|&(x, y)| x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h)
        .map(|(x, y)| y as usize * w + x as usize)
        .filter(|&c| is_water(c))
        .collect();
    let by_recv = recv.and_then(|r| r.get(m)).and_then(|&r| usize::try_from(r).ok()).filter(|r| wet_nbs.contains(r));
    by_recv.or_else(|| {
        let prev = *pts.get(pts.len().checked_sub(2)?)?;
        let (dx, dy) = (last.0 - prev.0, last.1 - prev.1);
        let cos = |c: usize| {
            let q = centre(c);
            let (ex, ey) = (q.0 - last.0, q.1 - last.1);
            (dx * ex + dy * ey) / ((dx * dx + dy * dy).sqrt() * (ex * ex + ey * ey).sqrt())
        };
        wet_nbs.iter().copied().filter(|&c| cos(c) > 0.0).max_by(|&a, &b| cos(a).total_cmp(&cos(b)))
    })
}

/// Nearest river to a grid-space point, within `radius_cells` of one of its
/// segments — the engine half of viewport river hit-testing.
///
/// Distance is to the polyline, not to its vertices: a click between two cell
/// centres of the same reach must select that reach, and at
/// `ViewportHost.ZOOM_MAX` a one-cell gap is ~29 screen px (`get_roads()`'s
/// own measurement of the same problem).
///
/// Ties go to the nearer run, and where two runs are equidistant, to the
/// higher `order` — a trunk and the tributary that ends on it share exactly
/// one cell (see [`river_entities`]), and selecting the trunk there is what a
/// pointer means.
///
/// Comparisons are on squared distances and no `hypot` appears: this is a
/// pointer pick with no counterpart in the reference, so there is no JS result
/// to match and nothing to spend a compensated sum on.
pub fn pick_river(rivers: &[River], gx: f64, gy: f64, radius_cells: f64) -> Option<usize> {
    /// Squared distance from `p` to segment `a..b`.
    fn seg_d2(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
        let (vx, vy) = (b.0 - a.0, b.1 - a.1);
        let len2 = vx * vx + vy * vy;
        let t = if len2 > 0.0 { (((p.0 - a.0) * vx + (p.1 - a.1) * vy) / len2).clamp(0.0, 1.0) } else { 0.0 };
        let (dx, dy) = (p.0 - (a.0 + t * vx), p.1 - (a.1 + t * vy));
        dx * dx + dy * dy
    }

    let p = (gx, gy);
    let r2 = radius_cells * radius_cells;
    let mut best: Option<(usize, f64, i16)> = None;
    for (i, r) in rivers.iter().enumerate() {
        let mut d2 = f64::INFINITY;
        for seg in r.pts.windows(2) {
            let d = seg_d2(p, seg[0], seg[1]);
            if d < d2 {
                d2 = d;
            }
        }
        if d2 > r2 {
            continue;
        }
        match best {
            Some((_, bd, bo)) if !(d2 < bd || (d2 == bd && r.order > bo)) => {}
            _ => best = Some((i, d2, r.order)),
        }
    }
    best.map(|(i, _, _)| i)
}

/// `enforceChannelDescent()` (reference HTML lines 8725-8739): walks an
/// ordered (downstream) polyline and carves a channel whose centreline
/// descends monotonically — cutting through any rises so the carved
/// valley actually drains to its outlet — stamping a parabolic cross-
/// section (floor at centre, blending to existing terrain at `half_w`)
/// per point. Returns the carved cell indices so the caller can lock them
/// against later deposition refill (JS: `riverMask`/`riverFloor`).
///
/// `drop` is the JS default `opts.drop` (`0.0006`) inlined as an explicit
/// parameter rather than an `Option` — this port has no caller yet that
/// needs a different value, and an unused-override knob would exist
/// solely to mirror JS's options-object shape.
///
/// NOT parallelized (`CPU_MULTITHREADING_SCOPE.md`): each point's `floor`
/// is bounded by `prev`, the previous (upstream) point's own floor — a
/// genuine sequential dependency along the polyline. Adjacent points'
/// `half_w`-radius stamps can also overlap the same cells, a real
/// scatter-write hazard between iterations. One river's polyline at a
/// time anyway, not grid-sized.
pub fn enforce_channel_descent(
    fld: &mut [f32],
    w: usize,
    h: usize,
    pts: &[(f64, f64)],
    sea: f64,
    half_w: f64,
    drop: f64,
) -> Vec<usize> {
    let floor_lim = sea - 0.06;
    let mut out = Vec::new();
    let mut prev = f64::INFINITY;
    for (k, &(px_f, py_f)) in pts.iter().enumerate() {
        let px = (px_f as i64).clamp(0, w as i64 - 1) as usize;
        let py = (py_f as i64).clamp(0, h as i64 - 1) as usize;
        // never higher than the previous (upstream) point
        let mut floor = (fld[py * w + px] as f64).min(prev - if k > 0 { drop } else { 0.0 });
        if floor < floor_lim {
            floor = floor_lim;
        }
        prev = floor;
        let r = half_w.ceil() as i64;
        let x0 = (px as i64 - r).max(0) as usize;
        let x1 = (px as i64 + r).min(w as i64 - 1) as usize;
        let y0 = (py as i64 - r).max(0) as usize;
        let y1 = (py as i64 + r).min(h as i64 - 1) as usize;
        for y in y0..=y1 {
            for x in x0..=x1 {
                // `Math.hypot`, not `f64::hypot` (reference line 8733). The
                // offsets are small integers, which is *not* enough to make
                // the two agree: over the 400 integer pairs `0..19` they
                // differ on **108**, e.g. `(1,5)` gives 5.099019513592785
                // under V8 and 5.0990195135927845 correctly rounded. Reached
                // whenever `half_w` exceeds ~4 cells, which
                // `river_width_scale_k` makes ordinary below ~200 km.
                //
                // Worse here than at the two slope call sites: `d` does not
                // merely cross a branch, it becomes `t = d / half_w` and is
                // written into the terrain field as
                // `floor + (fld[i] - floor) * t * t`. See
                // `enforce_channel_descent_carves_the_v8_hypot_disc`.
                let d = js_hypot(x as f64 - px as f64, y as f64 - py as f64);
                if d > half_w {
                    continue;
                }
                let t = d / half_w;
                let i = y * w + x;
                // parabolic: floor at centre -> terrain at edge
                let target = floor + (fld[i] as f64 - floor) * t * t;
                if target < fld[i] as f64 {
                    fld[i] = target as f32;
                    out.push(i);
                }
            }
        }
    }
    out
}

/// How far above sea level [`carve_channel_network`] may cut a channel through
/// land: a land cell is never carved below `sea + CARVE_LAND_MARGIN`.
///
/// The margin exists only so the carved floor survives the `f32` store and
/// `build_water_bodies`' strict `field < sea` test as land. `f32` resolves
/// ~3e-8 at sea level 0.42, so `1e-4` is three orders of magnitude clear of
/// rounding and well under `build_water_bodies`' 0.004 lake depth — a reach
/// flattened onto this floor reads as land at depth 0, never as water.
pub const CARVE_LAND_MARGIN: f64 = 1e-4;

/// How deep a depression must be, on the routing surface handed to
/// [`carve_channel_network`], for a run crossing it to leave it standing as a
/// lake rather than trench through its rim. `0.004` is the same depth
/// `cartalith_civ::build_water_bodies` requires before it calls an above-sea
/// depression a lake (its `lake_depth`), so the carve keeps exactly the
/// depressions that classifier would show as water, and trenches only the
/// shallower ones it would not.
pub const CARVE_KEEP_LAKE_DEPTH: f64 = 0.004;

/// Carves a whole traced river network at once — the port's replacement for
/// calling [`enforce_channel_descent`] once per run (`LARGE_ITEM_RULINGS.md`
/// Ruling BD, RV-1; `DECISIONS.md` §7p). The cross-section, the per-point
/// `drop` and the `sea - 0.06` bed limit inside water are the reference's; what
/// changes is that the carve no longer leaves closed depressions along the
/// channels it cuts, which `cartalith_civ::build_water_bodies` then reads as
/// lakes. Four sources of those, each measured on generated worlds before
/// this existed:
///
/// 1. **Junctions.** Runs were carved one at a time, trunk first
///    ([`trace_river_polylines`] orders sources main-stem first), each with
///    its own descending floor. A tributary whose own floor had fallen below
///    the trunk's at the confluence cut the confluence cell — and its own
///    lower reach — below everything the trunk had already carved downstream:
///    a pit. Here floors are settled over the whole network before anything is
///    cut: runs are visited last-traced first, so every tributary reports the
///    floor it arrives at before the run that owns its confluence cell is
///    floored, and that run's floor there is the minimum of its own and every
///    inflow. Floors therefore never rise downstream across a confluence.
/// 2. **Diagonal steps.** The channel tree is D8, but water bodies are found
///    with 4-connected components and a 4-connected priority flood. A diagonal
///    step between two carved cells whose shared orthogonal neighbours were
///    not cut as deep left the downstream cell sealed on all four sides; below
///    one cell of half-width (ordinary above 800 km, where
///    [`river_width_scale_k`] drops under 1) the disc cuts only the centre
///    cell, so every diagonal step did this. Each diagonal step here also cuts
///    one orthogonal connector — the lower of the two — to the downstream
///    point's floor.
/// 3. **Cutting below sea level through land.** The reference's floor limit is
///    `sea - 0.06` everywhere, and `drop` accumulates per point, so a long
///    lowland trunk walked its floor under sea level: an inland strip of
///    below-sea cells (a string of lakes) or, where it reached the coast, a
///    valley the ocean flooded. Here no cut -- centreline, disc or diagonal
///    connector -- takes a cell whose terrain is land below
///    `sea + CARVE_LAND_MARGIN`. A point whose own terrain is already water
///    (the run crossing a real lake, or its mouth) keeps the reference's
///    `sea - 0.06` bed limit; the carve can deepen water there but never turn
///    land into water.
/// 4. **Runs that stop short of their outlet.** A traced run ends where the
///    next cell fails the channel test -- most often on the flat lip of a
///    depression, where the routing surface's slope vanishes -- and that next
///    cell is never carved. The run's accumulated `drop` had already cut its
///    last reach below it: a closed trench, typically 10-30 cells long, that
///    classified as one long channel-shaped lake. Here no run is floored below
///    the level it drains to: a dead-end run's own receiver's terrain, or, for
///    a tributary, its confluence's settled floor (runs are visited trunk
///    first for this). Where that bound is above the terrain the run is not cut
///    at all, and a depression that was there before the carve stays one.
///
/// **Lakes a run crosses are kept.** Under integrated drainage a run is routed
/// straight through filled depressions; the reference's carve then trenched
/// every one of their rims, draining lakes the routing surface's own doc
/// comment says stay lakes. Where `lake_surface` stands more than
/// [`CARVE_KEEP_LAKE_DEPTH`] above a point's terrain the run's floor is that
/// surface, no disc is cut there, and the next point's floor falls from the
/// lake's level -- so the outlet is cut by one `drop` at most.
///
/// Floors are read from the terrain as it stood before this call, not from the
/// field part-way through carving, so the result does not depend on the order
/// in which neighbouring runs' discs happen to be stamped.
///
/// `half_ws[r]` is run `r`'s disc half-width. `recv` is the channel tree's
/// receiver grid the runs were traced along (`-1` for none). `lake_surface` is
/// the routing surface the runs were routed over, or `None` when routing used
/// the raw field (there are then no filled depressions to keep). `world` wraps
/// the x axis for the diagonal-step test. `disc_wraps` (LC-32, `WorldParams::seam_fit`; a
/// planet only) lets the valley's disc go on across the date line; `false` clamps it at the
/// edge, as [`enforce_channel_descent`]'s does, which leaves a valley beside the line with a
/// cliff for its far side where a cell is smaller than about 2 km. Returns every lowered cell
/// index (with repeats, as [`enforce_channel_descent`] returns them) for the
/// caller to lock.
#[allow(clippy::too_many_arguments)]
pub fn carve_channel_network(
    fld: &mut [f32],
    w: usize,
    h: usize,
    world: bool,
    disc_wraps: bool,
    polys: &[Vec<(f64, f64)>],
    half_ws: &[f64],
    recv: &[i32],
    lake_surface: Option<&[f32]>,
    sea: f64,
    drop: f64,
) -> Vec<usize> {
    carve_network(fld, w, h, world, disc_wraps, polys, half_ws, recv, lake_surface, sea, drop, None)
}

/// Discharge per km2 of catchment, m3/s: `0.01` (10 l/s a km2, about 315 mm of runoff a year). The figure of
/// `cartalith_civ::river_class::RUNOFF_M3S_PER_KM2` (a labelled judgement, `RIVER_LEG_CURRENT_SCOPE.md` §3.1), so the planner's
/// river and the bed it runs in carry one discharge; this crate cannot read that one, and a test of `cartalith-civ` holds them equal.
pub const RIVER_RUNOFF_M3S_PER_KM2: f64 = 0.01;

/// The fall of a river on level ground, m a m, as `1 / (LACEY_SLOPE Q^(1/6))` with `Q` in m3/s: `3340`. Lacey's regime slope
/// (1930), the gradient at which a river neither digs into its own sand nor buries it, for a silt factor of 1 (medium sand of
/// 0.32 mm, `f = 1.76 sqrt(d)`). It gives 0.65 m a km at 0.01 m3/s, 0.30 at 1, 0.08 at 2 200 (the Rhine where it enters the
/// Netherlands) and 0.04 at 100 000.
const LACEY_SLOPE: f64 = 3340.0;

/// The depth of a river's bed below its banks, m, as `BED_DEPTH_C Q^BED_DEPTH_F`: the downstream depth law of Leopold and Maddock
/// (1953), with the coefficient `cartalith_civ::river_class::DEPTH_COEFF_C` judges for it (5.9 m at the Rhine's 2 200 m3/s). The
/// same test holds the two crates' figures equal.
pub const BED_DEPTH_C: f64 = 0.27;
/// See [`BED_DEPTH_C`].
pub const BED_DEPTH_F: f64 = 0.4;

/// The half-width of the valley a river of Strahler order `order` lies in, in units of [`river_width_scale_k`]'s scale: the
/// reference's `0.8 + 0.5 (order - 1)`, at most 4 (`carveRiverValleys`, HTML lines 8761-8789). Order 0, a cell that is no
/// channel, reads as 1, as there.
pub fn valley_half_width(order: i16) -> f64 {
    (0.8 + 0.5 * (f64::from(order.max(1)) - 1.0)).min(4.0)
}

/// What the rivers of [`carve_graded_network`] know of themselves and of the map's scale: from it every point of a river gets its
/// fall, the depth of its bed and the width of its valley. All of it is per kilometre and per m3/s, never per cell, so a finer grid
/// or a closer map draws the same river.
pub struct RiverGrade<'a> {
    /// Strahler order per cell; 0 off the network.
    pub order: &'a [i16],
    /// Discharge per cell as the trace routed it: rain-weighted cells.
    pub flow: &'a [f32],
    /// The width of a cell, km.
    pub cell_km: f64,
    /// Metres to one unit of the height field.
    pub unit_m: f64,
}

impl RiverGrade<'_> {
    /// The discharge at cell `i`, m3/s. At least one cell's rain: a river point without a routed discharge must not fall infinitely.
    fn discharge_m3s(&self, i: usize) -> f64 {
        f64::from(self.flow[i]).max(1.0) * self.cell_km * self.cell_km * RIVER_RUNOFF_M3S_PER_KM2
    }

    /// How far the bed falls over the step that ends in cell `i`, in field units: [`LACEY_SLOPE`] times the step's length.
    fn fall(&self, i: usize, diagonal: bool) -> f64 {
        let step_m = self.cell_km * 1000.0 * if diagonal { std::f64::consts::SQRT_2 } else { 1.0 };
        step_m / (LACEY_SLOPE * power(self.discharge_m3s(i), 1.0 / 6.0)) / self.unit_m
    }

    /// How deep the bed at cell `i` lies under its banks, in field units ([`BED_DEPTH_C`]).
    fn depth(&self, i: usize) -> f64 {
        BED_DEPTH_C * power(self.discharge_m3s(i), BED_DEPTH_F) / self.unit_m
    }

    /// The valley's half-width at cell `i` as a share of the one at its run's last cell `last`, by the order of each: a run is
    /// the whole main stem, and its valley is narrow where the river is still a brook. At most 1.
    fn taper(&self, i: usize, last: usize) -> f64 {
        (valley_half_width(self.order[i]) / valley_half_width(self.order[last])).min(1.0)
    }
}

/// `x^e` for a positive `x`, the same on every machine: the platform's own `powf` differs in the last bit from one libm to the
/// next, and the result goes into the terrain (Ruling LE).
fn power(x: f64, e: f64) -> f64 {
    js_exp(e * js_log(x))
}

/// **The causal order's river carve** (Ruling LC items 31 and 38): [`carve_channel_network`] with every rule of its doc but four.
///
/// 1. **A bed falls by the river's discharge and the distance** ([`RiverGrade`]), not by a share of the height scale at every
///    cell. That share was 3 to 34 m a cell on the maps it was measured on, whatever the ground, so a river over level land sank
///    into a trench: one crossed a plateau at 2 500 m in a slot 3 m above the sea. Here a river is only ever cut as deep as it needs
///    to run on downhill.
/// 2. **A bed lies a river's depth under its banks**, so a river over level ground has one.
/// 3. **A valley is as wide as its river is there**, by the order at each point; the reference gives a whole main stem the width
///    of its mouth, which cut a kilometre away on either side of a brook in the mountains.
/// 4. **A last step to the sea over a corner is opened** as any other diagonal step is. The sea cell is no point of the run, so
///    nothing cut the cell beside that step and the river ended behind a wall, 439 m high on one world.
///
/// Must never lower land to the sea or leave a bed that rises downstream, as there.
#[allow(clippy::too_many_arguments)]
pub fn carve_graded_network(
    fld: &mut [f32],
    w: usize,
    h: usize,
    world: bool,
    disc_wraps: bool,
    polys: &[Vec<(f64, f64)>],
    half_ws: &[f64],
    recv: &[i32],
    lake_surface: Option<&[f32]>,
    sea: f64,
    grade: &RiverGrade,
) -> Vec<usize> {
    carve_network(fld, w, h, world, disc_wraps, polys, half_ws, recv, lake_surface, sea, 0.0, Some(grade))
}

/// The one body of [`carve_channel_network`] (`drop` a cell, no `grade`) and [`carve_graded_network`] (by its `grade`; `drop` is not read).
#[allow(clippy::too_many_arguments)]
fn carve_network(
    fld: &mut [f32],
    w: usize,
    h: usize,
    world: bool,
    disc_wraps: bool,
    polys: &[Vec<(f64, f64)>],
    half_ws: &[f64],
    recv: &[i32],
    lake_surface: Option<&[f32]>,
    sea: f64,
    drop: f64,
    grade: Option<&RiverGrade>,
) -> Vec<usize> {
    use std::collections::{HashMap, HashSet};
    // A point standing in a depression `lake_surface` fills deeper than
    // `CARVE_KEEP_LAKE_DEPTH` is in a lake that was there before the carve.
    let in_lake = |i: usize, terrain: f64| -> Option<f64> {
        let s = lake_surface?[i] as f64;
        (s - terrain > CARVE_KEEP_LAKE_DEPTH).then_some(s)
    };
    let mut kept: HashSet<usize> = HashSet::new();
    assert_eq!(polys.len(), half_ws.len(), "one half-width per run");
    let water_floor = sea - 0.06;
    let land_floor = sea + CARVE_LAND_MARGIN;
    let cell = |&(px_f, py_f): &(f64, f64)| -> (usize, usize) {
        ((px_f as i64).clamp(0, w as i64 - 1) as usize, (py_f as i64).clamp(0, h as i64 - 1) as usize)
    };

    // Whether two cells of a run touch only at a corner.
    let diagonal = |(ax, ay): (usize, usize), (bx, by): (usize, usize)| -> bool {
        let dx = ax.abs_diff(bx);
        ay.abs_diff(by) == 1 && (dx == 1 || (world && dx == w - 1))
    };

    // A run's last point is a confluence when some run passes THROUGH that
    // cell (holds it as a non-last point): the tracer stopped there because an
    // earlier run had already claimed it.
    let mut through: HashSet<usize> = HashSet::new();
    for pts in polys {
        for p in &pts[..pts.len().saturating_sub(1)] {
            let (x, y) = cell(p);
            through.insert(y * w + x);
        }
    }

    // ---- pass 1: floors over the whole network, before anything is cut ----
    let mut floor: HashMap<usize, f64> = HashMap::new();
    let mut inflow: HashMap<usize, f64> = HashMap::new();
    for pts in polys.iter().rev() {
        let mut prev = f64::INFINITY;
        let last = pts.len().saturating_sub(1);
        for (k, p) in pts.iter().enumerate() {
            let (x, y) = cell(p);
            let i = y * w + x;
            let want = if k > 0 { prev - grade.map_or(drop, |g| g.fall(i, diagonal(cell(&pts[k - 1]), (x, y)))) } else { prev };
            if k == last && k > 0 && through.contains(&i) {
                // Report the floor this run arrives at; the run that owns the
                // confluence floors it (it is visited later in this loop).
                let e = inflow.entry(i).or_insert(f64::INFINITY);
                if want < *e {
                    *e = want;
                }
                continue;
            }
            let terrain = fld[i] as f64;
            if let Some(level) = in_lake(i, terrain) {
                // The run crosses a lake: its floor is the lake's own surface,
                // and nothing is cut here or at the lake's outlet below it.
                kept.insert(i);
                floor.insert(i, level);
                prev = level;
                continue;
            }
            let mut f = (terrain - grade.map_or(0.0, |g| g.depth(i))).min(want);
            if let Some(&inf) = inflow.get(&i) {
                f = f.min(inf);
            }
            if let Some(&g) = floor.get(&i) {
                // A cell two runs both END on (neither passes through it).
                f = f.min(g);
            }
            // In water the reference's bed limit holds. On land the floor may
            // run on below sea level here -- it is only a level to descend
            // from -- because the cut itself is what never goes below
            // `land_floor` on a land cell (pass 2), the one place that rule is
            // enforced.
            if terrain < sea {
                f = f.max(water_floor);
            }
            floor.insert(i, f);
            prev = f;
        }
    }

    // ---- pass 1b: never below the level a run can drain to ----
    //
    // A run's descending floor is only a channel if something downstream
    // takes the water at that level. Trunk first (trace order), so the floor
    // a tributary must stay above -- its confluence's, already settled -- is
    // known when it is visited. A run that ends on land where the channel
    // network simply stops (the next cell failed the slope-area test, most
    // often on the flat lip of a depression) drains through that next cell,
    // its receiver, which the carve does not touch: its terrain is the floor.
    // Walking the run back upstream, every kept lake it crosses raises that
    // floor to the lake's surface: upstream of a lake the run drains INTO the
    // lake, and a trench cut below the lake's bed on its shallow margin (too
    // shallow to be kept itself) was measured sealing 173-cell lakes of its own.
    for pts in polys {
        let last = pts.len().saturating_sub(1);
        let (tx, ty) = cell(&pts[last]);
        let t = ty * w + tx;
        let bound = if last > 0 && through.contains(&t) {
            floor.get(&t).copied()
        } else if (fld[t] as f64) < sea {
            None
        } else {
            match recv.get(t).copied().unwrap_or(-1) {
                r if r >= 0 => {
                    let r = r as usize;
                    let rt = fld[r] as f64;
                    let rt = floor.get(&r).map_or(rt, |&g| g.min(rt));
                    (rt >= sea).then_some(rt)
                }
                _ => None,
            }
        };
        let mut bound = bound.unwrap_or(f64::NEG_INFINITY);
        let end = if last > 0 && through.contains(&t) { last } else { last + 1 };
        for p in pts[..end].iter().rev() {
            let (x, y) = cell(p);
            let i = y * w + x;
            if kept.contains(&i) {
                if let Some(&level) = floor.get(&i) {
                    bound = bound.max(level);
                }
                continue;
            }
            if let Some(f) = floor.get_mut(&i)
                && *f < bound
            {
                *f = bound;
            }
        }
    }

    // ---- pass 2: cut the discs and the diagonal connectors ----
    let mut out = Vec::new();
    // A diagonal step: the lower of the two cells sharing an edge with both ends is cut to the floor `f`.
    let connect = |fld: &mut [f32], out: &mut Vec<usize>, (ax, ay): (usize, usize), (px, py): (usize, usize), f: f64| {
        if !diagonal((ax, ay), (px, py)) {
            return;
        }
        let c1 = ay * w + px;
        let c2 = py * w + ax;
        let c = if fld[c2] < fld[c1] { c2 } else { c1 };
        let cur = fld[c] as f64;
        // A held coast lies one metre above the sea, on a tall world under `land_floor`: the cell beside a step goes as low as the
        // land the river comes from, or the river would end behind a sill of two metres.
        let from = fld[ay * w + ax] as f64;
        let land_floor = if grade.is_some() && from >= sea { land_floor.min(from) } else { land_floor };
        let target = if cur >= sea { f.max(land_floor) } else { f };
        if target < cur {
            fld[c] = target as f32;
            out.push(c);
        }
    };
    for (pts, &half_w) in polys.iter().zip(half_ws) {
        let run_half_w = half_w;
        let last = pts.last().map_or(0, |p| {
            let (x, y) = cell(p);
            y * w + x
        });
        let mut prev_cell: Option<(usize, usize)> = None;
        for p in pts {
            let (px, py) = cell(p);
            let f = floor[&(py * w + px)];
            if let Some(a) = prev_cell {
                connect(fld, &mut out, a, (px, py), f);
            }
            prev_cell = Some((px, py));
            if kept.contains(&(py * w + px)) {
                // No channel inside a lake: the run is on its surface.
                continue;
            }
            let half_w = run_half_w * grade.map_or(1.0, |g| g.taper(py * w + px, last));
            let r = half_w.ceil() as i64;
            let y0 = (py as i64 - r).max(0) as usize;
            let y1 = (py as i64 + r).min(h as i64 - 1) as usize;
            for y in y0..=y1 {
                // `at`: the place as the disc sees it, past the edge of the map where it goes on; `x`: its column.
                for at in px as i64 - r..=px as i64 + r {
                    if !disc_wraps && !(0..w as i64).contains(&at) {
                        continue;
                    }
                    let x = at.rem_euclid(w as i64) as usize;
                    // `Math.hypot`, for the reason `enforce_channel_descent`
                    // gives at the same line.
                    let d = js_hypot(at as f64 - px as f64, y as f64 - py as f64);
                    if d > half_w {
                        continue;
                    }
                    let t = d / half_w;
                    let i = y * w + x;
                    let cur = fld[i] as f64;
                    let mut target = f + (cur - f) * t * t;
                    if cur >= sea {
                        target = target.max(land_floor);
                    }
                    if target < cur {
                        fld[i] = target as f32;
                        out.push(i);
                    }
                }
            }
        }
    }

    // ---- pass 3: each river's last step, into the sea or whatever else takes it ----
    //
    // No point of a run stands in the cell it ends towards, so nothing above opened a last step over a corner. After every disc,
    // because a neighbour's valley may have cut the end deeper than its own run did. (A tributary's last step is its trunk's.)
    for pts in polys.iter().filter(|_| grade.is_some()) {
        let Some((x, y)) = pts.last().map(cell) else { continue };
        let end = y * w + x;
        if let Some(to) = recv.get(end).and_then(|&to| usize::try_from(to).ok()).filter(|_| !kept.contains(&end)) {
            let f = fld[end] as f64;
            connect(fld, &mut out, (x, y), (to % w, to / w), f);
        }
    }
    out
}

/// `enforceRiverChannels()` (reference HTML lines 8742-8745): clamp every
/// locked river cell back down to its carved floor.
///
/// The reference's own framing is "England-style entrenchment" — protect a
/// carved channel from being refilled by later deposition, isostatic rebound
/// or (`UNIFIED_TOOL_PLAN.md` milestone C, the new caller) a Sculpt stamp
/// that raises terrain straight over an already-locked channel. It is a
/// no-op until something has actually locked cells, which is what
/// `_riverAny` guards; here the caller's `river_any` flag carries that, and
/// an all-zero mask makes the loop a no-op anyway.
///
/// Deliberately one-directional: it only ever *lowers*. A cell that erosion
/// cut *below* its recorded floor keeps the deeper value.
pub fn enforce_river_channels(field: &mut [f32], river_mask: &[u8], river_floor: &[f32]) {
    for i in 0..field.len().min(river_mask.len()).min(river_floor.len()) {
        if river_mask[i] != 0 && field[i] > river_floor[i] {
            field[i] = river_floor[i];
        }
    }
}

/// `lmax = Math.log(W*H*0.05)` (reference HTML line 4495) — the discharge
/// log-scale every channel cell's `mag` is normalised against. One definition,
/// because [`stamp_river_intensity`] and [`channel_disc`] must agree on it and
/// a caller of the second has no other way to obtain it.
pub fn channel_lmax(n: usize) -> f64 {
    js_log((n as f64) * 0.05)
}

/// One channel cell's stamped disc: how wide the channel is drawn there, how
/// bright, and the normalised discharge both come from.
pub struct ChannelDisc {
    /// Channel half-width in **grid cells**, `[0.5, 9·width_k]`. Double it for
    /// a full width; multiply by `map_width_km / gw` for kilometres.
    pub half_w: f64,
    /// Peak ink at the centreline, `[0, 1]`.
    pub amp: f64,
    /// Normalised discharge, `log(flow/thresh)/lmax` capped at 1. **Not floored
    /// at 0** — see below.
    pub mag: f64,
}

/// `buildRiverNetwork`'s per-cell disc geometry (reference HTML lines
/// **4532-4537**), lifted verbatim out of [`stamp_river_intensity`]'s loop.
/// (`half_w_cap` is the same expression the reference hoists to 4530.)
///
/// The range used to read "4534-4540" — which **excludes 4532**, the `mag`
/// line the `.max(0.0)` correction below is entirely about, and runs three
/// lines past `amp` into the stamp loop this function does not contain.
///
/// # Why it is its own function
///
/// The channel-width law had exactly one consumer — the intensity raster — so
/// "how wide is this river?" could not be asked about a *river*, only inked
/// per cell. `right_dock.gd`'s River context said so in as many words
/// (*"strahler_from_receivers, compute_flow's flow_discharge,
/// river_width_scale_k … only ever as per-CELL rasters"*). [`river_entities`]
/// is the second caller, and it reads the same arithmetic in the same order
/// rather than restating it — the reference's own history is the argument
/// here, having found ~14 drifting re-implementations of `riverFlowThresh`.
///
/// Returns `None` for a cell with no positive flow, which is the loop's own
/// `continue`. The caller checks `chan[i]` itself: [`stamp_river_intensity`]
/// needs that test to skip the cell entirely, and a river entity's cells are
/// channel cells by construction.
///
/// # `mag` is not floored at zero, and that is a fix
///
/// This port had `mag = ln(f/thresh).max(0).min(lmax) / lmax`; the reference
/// is `Math.min(1, Math.log(f/thresh)/lmax)` — **no lower clamp**. The
/// `.min(lmax)/lmax` half is exactly equivalent to `.min(1)` after the divide;
/// the `.max(0)` was not in the reference at all.
///
/// It is reachable, not theoretical. A cell channelizes when `flow >
/// channel_threshold(thresh, slope_n, density)`, and at `river_density != 1`
/// that threshold sits *below* `thresh` — so a channel cell can carry
/// `flow < thresh`, giving a negative `mag`. `half_w` is unaffected (`mag` only
/// enters it squared), but `amp = min(1, 0.45 + 0.7·mag)` is: the reference
/// dims a barely-channelized trickle below `0.45` ink and this port did not.
/// At the default `river_density = 1` the two forms are identical, because
/// `channel_threshold` is then exactly `thresh` — which is why no golden moved.
#[allow(clippy::too_many_arguments)]
pub fn channel_disc(
    fld: &[f32],
    flow: &[f32],
    order: &[i16],
    w: usize,
    h: usize,
    wrap: bool,
    thresh: f64,
    width_k: f64,
    lmax: f64,
    i: usize,
) -> Option<ChannelDisc> {
    // Total rather than panicking: this is `pub`, and a panic here would cross
    // the gdext boundary and take the Godot process down with it
    // (`cartalith-rust-conventions`).
    let n = w * h;
    if i >= n || fld.len() < n || flow.len() < n || order.len() < n || !(lmax > 0.0) || !(thresh > 0.0) {
        return None;
    }
    let f = flow[i] as f64;
    if !(f > 0.0) {
        return None;
    }
    let (x, y) = (i % w, i / w);
    let o = order[i].max(1) as f64;
    let mag = js_min(1.0, js_log(f / thresh) / lmax);

    let xl = if wrap { (x + w - 1) % w } else { x.saturating_sub(1) };
    let xr = if wrap { (x + 1) % w } else { (x + 1).min(w - 1) };
    let gx = (fld[y * w + xr] as f64 - fld[y * w + xl] as f64) * 0.5;
    let up = if y > 0 { fld[(y - 1) * w + x] as f64 } else { fld[i] as f64 };
    let dn = if y < h - 1 { fld[(y + 1) * w + x] as f64 } else { fld[i] as f64 };
    let gy = (dn - up) * 0.5;
    // `Math.hypot`, as in `build_channels`' own slope above -- `slope_fac`
    // reaches the `d > half_w` test that decides which cells the disc inks.
    let slope_fac = 1.0 / (1.0 + 5.0 * js_hypot(gx, gy) * w as f64);

    let mut half_w = (0.6 + 3.0 * mag * mag + 0.45 * (o - 1.0)) * slope_fac * width_k;
    let half_w_cap = 9.0 * width_k;
    if half_w < 0.5 {
        half_w = 0.5;
    } else if half_w > half_w_cap {
        half_w = half_w_cap;
    }
    let amp = js_min(1.0, 0.45 + mag * 0.7);
    Some(ChannelDisc { half_w, amp, mag })
}

/// A drawn river's half-width at **every** point of `pts`, head to mouth, in
/// grid cells (RV-2, owner 2026-09-29: *"rivers must always be smooth"*).
///
/// Until this existed a river was stroked at one width, [`River::half_width_cells`],
/// read at its mouth — so a trunk was as wide at its source as at the sea, and
/// a long headwater arm continued as trunk drew as wide as the trunk.
///
/// **No new width law.** Each of the first `own` points reads [`channel_disc`]'s
/// `half_w` at its own cell — the width law the intensity stamp and
/// `half_width_cells` already use — and the profile is the running maximum of
/// those readings from the head down. The running maximum is what makes the
/// drawn river taper *monotonically*: `half_w` depends on `flow`, and on a
/// traced run `flow` is **not** monotone downstream ([`River::discharge`]'s doc
/// comment measures a run falling from 11.29 to 3.32, because the trace follows
/// `build_channels`' D∞ receiver tree while `flow` accumulated along D8), and on
/// the local slope, which varies cell to cell. A river does not get narrower
/// downstream; its drawn symbol should not either. No smoothing constant is
/// involved: the running maximum is parameter-free.
///
/// Points past `own` — a tributary's last point, which is its trunk's cell, or a
/// `river_draw_plan` bridge target — are not the run's own water, so they
/// carry the last own reading rather than the trunk's.
///
/// A cell `channel_disc` answers `None` for (no positive flow) takes the
/// running maximum so far, or, before the first real reading, that first
/// reading. **`None` when no own point has a reading at all**, rather than a
/// profile of a plausible-looking floor: the caller then draws nothing, as it
/// always has for a run without `half_width_cells`.
#[allow(clippy::too_many_arguments)]
pub fn river_half_width_profile(
    pts: &[(f64, f64)],
    own: usize,
    fld: &[f32],
    flow: &[f32],
    order: &[i16],
    w: usize,
    h: usize,
    wrap: bool,
    thresh: f64,
    width_k: f64,
) -> Option<Vec<f64>> {
    let n = w * h;
    if n == 0 || pts.is_empty() {
        return None;
    }
    let own = own.min(pts.len());
    let lmax = channel_lmax(n);
    let cell_of = |p: (f64, f64)| -> usize { (p.1.max(0.0) as usize).min(h - 1) * w + (p.0.max(0.0) as usize).min(w - 1) };
    let raw: Vec<Option<f64>> = pts[..own]
        .iter()
        .map(|&p| channel_disc(fld, flow, order, w, h, wrap, thresh, width_k, lmax, cell_of(p)).map(|d| d.half_w))
        .collect();
    let mut m = raw.iter().flatten().copied().next()?;
    let mut out: Vec<f64> = raw
        .iter()
        .map(|r| {
            if let Some(v) = *r {
                m = m.max(v);
            }
            m
        })
        .collect();
    out.resize(pts.len(), m);
    Some(out)
}

/// Each channel cell's own upstream drainage, counted in **channel cells**
/// off the `recv`/`chan` receiver tree — the reference's `buildMainStems`
/// Kahn accumulation (v2.72's `st.area`), never `flow`
/// ([`stamp_river_intensity`]'s own doc comment explains why that
/// substitution would be wrong).
///
/// Processed in the same ascending-`flow` order
/// [`strahler_from_receivers`] already establishes as a valid topological
/// order for this tree (see that function's own doc comment: a channel
/// cell's own accumulated value is complete only after every upstream
/// tributary that drains into it has already been folded in, and sorting by
/// ascending discharge visits upstream cells first because discharge only
/// grows downstream).
///
/// A non-channel cell reads `0`; a channel cell with no channelized upstream
/// neighbour of its own reads `1` (itself, only).
fn channel_cell_drainage(recv: &[i32], flow: &[f32], chan: &[u8]) -> Vec<i32> {
    let n = chan.len();
    let mut area = vec![0i32; n];
    let mut cells: Vec<usize> = (0..n).filter(|&i| chan[i] != 0).collect();
    cells.sort_by(|&a, &b| flow[a].total_cmp(&flow[b]));
    for &i in &cells {
        area[i] += 1;
        let r = recv[i];
        if r >= 0 && (r as usize) < n && chan[r as usize] != 0 {
            area[r as usize] += area[i];
        }
    }
    area
}

/// The stamped channel *intensity* raster — `buildRiverNetwork`'s disc stamp
/// (reference HTML lines 4528-4543), which this port had never carried.
///
/// # Why this exists
///
/// Owner, 2026-08-30: *"As soon as the map width/size becomes lower the size
/// width and length of a river should become bigger and more visible."*
///
/// Until now the port drew a river as `chan[i] != 0` — a binary flag, so
/// **every river was exactly one grid cell wide** regardless of its Strahler
/// order or the world's real extent. At a 2048 grid in a 1400 px viewport that
/// is 0.68 screen pixels: the "barely visible" in the report. The km-aware
/// width law already existed ([`river_width_scale_k`]) and was used **only to
/// carve terrain**; the mask it produced was never the mask that got drawn.
///
/// # What it computes
///
/// Per channel cell, a parabolic disc of half-width
/// `(0.6 + 3·mag² + 0.45·(o−1)) · slope_fac · width_k`, clamped to
/// `[0.5, 9·width_k]`, where `mag` is normalised discharge, `o` is Strahler
/// order and `slope_fac = 1/(1 + 5·|∇field|·w)` narrows a river on steep
/// ground. Discs composite by `max`, exactly as the reference does.
///
/// `width_k` is [`river_width_scale_k`]'s inverse-extent factor, so a 200 km
/// world stamps 4× the half-width of an 800 km one. Measured against this
/// formula at `w = 2048`: an order-7 river is ~1.1 cells wide at 800 km, ~4.5
/// at 200 km and ~18 at 50 km, while an order-1 stream stays at the 0.5 floor
/// until about 100 km. That floor is the reference's own literal and is
/// **not** scaled by `width_k` — so at world scale it binds and rivers stay
/// one cell, which is the intended "a world-scale map stops exaggerating a
/// river" behaviour rather than an oversight.
///
/// # Deliberately not ported
///
/// The reference computes `depth` and `omax` in the same loop. Both are
/// omitted: `depth` feeds a terrain-shading path this port does not have, and
/// `omax` exists to let a biome overlay filter by minimum stream order — a
/// filter this port does not implement anywhere (`min_river_order` has no
/// consumer outside the GeoJSON exporter's own constant). Adding either now
/// would be a second grid with no reader.
///
/// The per-cell disc geometry itself moved out to [`channel_disc`], which is
/// the loop body's first half unchanged — see that function for why it has a
/// second caller.
///
/// `Math.sqrt(dx*dx+dy*dy)`, not `Math.hypot`, is what the reference's own
/// inner stamp loop uses (reference line 4539), and this port matches it. On
/// the small exact integers `dx`/`dy` take here the two agree to the bit, but
/// the reference is the reference.
///
/// # `area_bar` — recorded as v2.72's display-side gate (`RIVER_RENDER_AREA_K`)
///
/// **v2.72 is not a real source version** (owner, 2026-09-28); this gate is a
/// port-original improvement, not a v2.72 port — see `STATUS.md`. A second
/// reason a channel cell can go un-inked, independent of `thresh`:
/// [`river_render_area_bar`], applied to [`channel_cell_drainage`] — each
/// channel cell's own upstream drainage **in channel-cell count**, off this
/// exact receiver tree (`recv`/`chan`), never `flow`. The reference is
/// explicit that `flow`/`flowField` is a *different* tree
/// (`compute_flow`'s plain D8 accumulation) from the one `chan`'s
/// channel-cell topology walks (`build_channels`' D-infinity aspect
/// projection) — "v2.58/v2.41: they are two different trees" is the
/// reference's own words for the same distinction this port already draws
/// between `compute_flow` and `build_channels`.
///
/// **A per-cell gate, not a per-stem one, and that is a real translation, not
/// an oversight.** The reference groups traced polylines into stems
/// (`buildMainStems`) and keeps or drops a *whole* stem on its own area. This
/// port's disc stamp has no stem grouping — it inks per channel cell, as it
/// always has — so the natural gate is per cell on the same metric. Because
/// `channel_cell_drainage` only grows going downstream (a confluence sums its
/// tributaries), the practical effect is the same shape: a headwater cell
/// with no upstream channel neighbour of its own (`area == 1`) drops out
/// first, and a trunk downstream of enough confluences keeps drawing even
/// where an individual tributary above it did not clear the bar. `area_bar
/// <= 0.0` disables the gate entirely (every channel cell inks, the pre-v2.72
/// behaviour), which is what a caller that has not computed
/// [`river_render_area_bar`] gets by passing `0.0`.
///
/// # Connectivity across a diagonal receiver step
///
/// Each channel cell stamps its own disc independently, with no reference to
/// its neighbours in the receiver chain — so a cell with `half_w < 1.0`
/// (common: the floor in [`channel_disc`] is 0.5, and `slope_fac` narrows a
/// disc further on steep ground) inks *only* its own centre, since `d==1`
/// for an orthogonal neighbour and `d~=1.414` for a diagonal one both exceed
/// `half_w`. A D8 chain steps diagonally about 42% of the time (measured in
/// the reference, `RC_ENGINE_CHANGES.md` §6l), so two consecutive narrow
/// channel cells one diagonal step apart can paint two discs that never
/// touch — a visible break. This is v2.60's fix in the reference, ported
/// forward here after this port shipped ahead of it: after the main stamp
/// loop, a second pass finds every channel cell whose receiver is a genuine
/// diagonal step away (wrap-aware in `x`, matching [`d8_receiver`]'s own "`x`
/// only" rule) and raises the two cells common to both endpoints to the
/// dimmer of the two centres, guaranteeing 4-connectivity along the actual
/// flow chain without touching any river's rendered width elsewhere. An
/// orthogonal or same-cell receiver is already 4-connected on its own and
/// untouched by this pass; a receiver that is not a true grid neighbour at
/// all cannot occur (`d8_receiver` only ever returns one of the 8 immediate
/// neighbours or `-1`), so this is not a heuristic distance cutoff — it is
/// the complete set of steps a receiver chain can take that are not already
/// connected.
/// The shortest signed offset from grid coordinate `a` to `b` along one axis,
/// wrapping through the seam when `wrap` is set (mirrors `d8_receiver`'s own
/// "`world` wraps `x` only" rule — call this only for the `x` axis, never
/// `y`). Used by [`stamp_river_intensity`]'s connectivity bridge to tell a
/// genuine one-cell diagonal step (raw index difference near `w`, because the
/// step crosses the antimeridian) from any other receiver relationship.
#[inline]
fn wrapped_axis_delta(a: usize, b: usize, w: usize, wrap: bool) -> i64 {
    let raw = b as i64 - a as i64;
    if !wrap || w == 0 {
        return raw;
    }
    let w = w as i64;
    let half = w / 2;
    if raw > half {
        raw - w
    } else if raw < -half {
        raw + w
    } else {
        raw
    }
}

/// Computes the channel *intensity* raster the essay above (attached to
/// [`wrapped_axis_delta`], the helper just above this function, because the
/// design rationale needed a home and this is where it was written) describes
/// in full: a per-cell parabolic disc from [`channel_disc`], gated by the
/// v2.72 `area_bar` on [`channel_cell_drainage`], then bridged across
/// sub-1-cell diagonal receiver steps so a narrow river chain stays
/// 4-connected. Read that essay for the *why* of every clause below; this
/// comment only marks where the function itself begins.
#[allow(clippy::too_many_arguments)]
pub fn stamp_river_intensity(
    fld: &[f32],
    flow: &[f32],
    chan: &[u8],
    recv: &[i32],
    order: &[i16],
    w: usize,
    h: usize,
    wrap: bool,
    thresh: f64,
    width_k: f64,
    area_bar: f64,
) -> Vec<f32> {
    let n = w * h;
    let mut intensity = vec![0f32; n];
    if n == 0 || fld.len() < n || flow.len() < n || chan.len() < n || recv.len() < n || order.len() < n {
        return intensity;
    }
    let lmax = channel_lmax(n);
    if !(lmax > 0.0) || !(thresh > 0.0) {
        return intensity;
    }
    let area = if area_bar > 0.0 { Some(channel_cell_drainage(recv, flow, chan)) } else { None };

    for i in 0..n {
        if chan[i] == 0 {
            continue;
        }
        if let Some(a) = &area
            && (a[i] as f64) < area_bar
        {
            continue;
        }
        let Some(disc) = channel_disc(fld, flow, order, w, h, wrap, thresh, width_k, lmax, i) else {
            continue;
        };
        let ChannelDisc { half_w, amp, .. } = disc;
        let (x, y) = (i % w, i / w);

        let r = half_w.ceil() as isize;
        let (xi, yi) = (x as isize, y as isize);
        for yy in (yi - r).max(0)..=(yi + r).min(h as isize - 1) {
            for xx in (xi - r).max(0)..=(xi + r).min(w as isize - 1) {
                let (dx, dy) = ((xx - xi) as f64, (yy - yi) as f64);
                let d = (dx * dx + dy * dy).sqrt();
                if d > half_w {
                    continue;
                }
                let v = (amp * (1.0 - d / half_w)) as f32;
                let j = yy as usize * w + xx as usize;
                if v > intensity[j] {
                    intensity[j] = v;
                }
            }
        }
    }

    // Connectivity bridge (v2.60's reference fix this port never carried,
    // `RC_ENGINE_CHANGES.md` §6l): each channel cell stamps its own disc
    // independently, so a `half_w < 1.0` cell (an order-1 headwater at the
    // 0.5 floor, or any cell narrowed by `slope_fac`) inks *only* its own
    // centre — `d==1` for an orthogonal neighbour and `d~=1.414` for a
    // diagonal one are both `> half_w`. A D8 receiver chain steps diagonally
    // about 42% of the time (the reference's own measurement), and when two
    // consecutive channel cells with sub-1 half-widths are a diagonal step
    // apart, their discs do not touch even at a shared corner: the rendered
    // river breaks.
    //
    // Fix, scoped to exactly that gap: for each channel cell `i` whose
    // receiver `recv[i]` is a diagonal step away (wrap-aware in `x`, per
    // `wrapped_axis_delta`; never in `y`, which never wraps) and whose own
    // centre and its receiver's centre both actually inked, raise the two
    // cells common to both -- `(recv.x, i.y)` and `(i.x, recv.y)`, the only
    // cells 4-adjacent to *both* endpoints of a diagonal step -- to at most
    // the dimmer of the two centres. That guarantees a 4-connected path
    // `i -> bridge -> recv[i]` without touching `half_w`, `amp`, or any other
    // river's rendered width: an orthogonal or non-adjacent receiver (the
    // v2.72 "cut the stem where it wraps" case this port already tests) is
    // untouched, because `d8_receiver` only ever points at one of the 8
    // immediate neighbours, so every *other* receiver relationship already
    // has `|dx|<=1 && |dy|<=1` with at least one of them 0 -- already
    // 4-connected on its own.
    for i in 0..n {
        if chan[i] == 0 || intensity[i] <= 0.0 {
            continue;
        }
        let r = recv[i];
        if r < 0 {
            continue;
        }
        let r = r as usize;
        if r >= n || chan[r] == 0 || intensity[r] <= 0.0 {
            continue;
        }
        let (x, y) = (i % w, i / w);
        let (rx, ry) = (r % w, r / w);
        let dx = wrapped_axis_delta(x, rx, w, wrap);
        let dy = ry as i64 - y as i64;
        if dx.abs() != 1 || dy.abs() != 1 {
            continue;
        }
        let bridge_val = intensity[i].min(intensity[r]);
        let b1 = y * w + rx;
        if bridge_val > intensity[b1] {
            intensity[b1] = bridge_val;
        }
        let b2 = ry * w + x;
        if bridge_val > intensity[b2] {
            intensity[b2] = bridge_val;
        }
    }

    intensity
}

/// Unit tests for this crate's channel/flow/river building blocks — golden
/// fixtures against the reference plus property tests for the pieces the
/// reference has no direct equivalent for (e.g. wrap-seam bridging).
#[cfg(test)]
mod tests {
    use super::{build_channels, enforce_river_channels, flow_cmp_desc, flow_sort_desc};

    /// Protects: the shared D8 table (`cartalith_terrain::d8_table`) is the table this crate and `cartalith-erosion`
    /// each built for themselves until step X1 of `REFACTOR_PLAN.md`, bit for bit, the centre's `+0.0` with it. The
    /// old body stands here test-only, as the oracle: it must never be changed to follow the shared one.
    #[test]
    fn the_shared_d8_table_is_the_one_both_crates_built() {
        let mut old = [0f64; 9];
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                old[((dy + 1) * 3 + (dx + 1)) as usize] = super::js_hypot(dx as f64, dy as f64);
            }
        }
        assert_eq!(super::d8_table().map(f64::to_bits), old.map(f64::to_bits));
    }

    /// A run over cell centres `(x, y)` with every cell at `q` in `flow`.
    fn run(cells: &[(usize, usize)], w: usize, flow: &mut [f32], q: f32) -> super::River {
        for &(x, y) in cells {
            flow[y * w + x] = flow[y * w + x].max(q);
        }
        let c = |i: usize| (cells[i].1 * w + cells[i].0) as u32;
        super::River {
            pts: cells.iter().map(|&(x, y)| (x as f64 + 0.5, y as f64 + 0.5)).collect(),
            order: 1,
            length_cells: 0.0,
            discharge: q,
            mouth_discharge: q,
            half_width_cells: Some(0.5),
            tributaries: 0,
            head: c(0),
            mouth: c(cells.len() - 1),
            chain: 0,
        }
    }

    /// Protects: `river_draw_plan` on a hand-built network, each rule exercised once.
    /// Strokes are 1 cell wide (so the hug reach is `1 + PARALLEL_GAP_CELLS`
    /// = 3 cells) except `coast_b`, whose 4-cell width widens every search
    /// window to 4.5 cells without changing any 1-cell pair's reach. Runs
    /// meant not to interact sit further apart than their reach.
    #[test]
    fn river_draw_plan_hides_parallels_and_bridges_land_pits() {
        // Protects: the owner's ruling on connected, non-parallel river strokes: hug-hiding, land-pit bridging and every named guard against a false loop or an out-of-reach bridge, each rule exercised once on one hand-built network.
        let (w, h) = (30usize, 16usize);
        let n = w * h;
        let mut flow = vec![0f32; n];
        let mut fld = vec![0.8f32; n];
        // Sea along the bottom row.
        for x in 0..w {
            fld[(h - 1) * w + x] = 0.1;
        }
        let trunk: Vec<(usize, usize)> = (0..10).map(|x| (x, 5)).collect();
        // Exactly 3 rows below the trunk (the reach, to the cell), then onto
        // it: one band with it. Its head (0,9) is 4 cells off.
        let beside: Vec<(usize, usize)> =
            [(0, 9)].into_iter().chain((0..6).map(|x| (x, 8))).chain([(6, 7), (7, 6), (8, 5)]).collect();
        // Onto the trunk's end with 2 of 4 own cells in reach -- half its
        // length, but under `PARALLEL_MIN_CELLS`, so it stays drawn.
        let trib: Vec<(usize, usize)> = vec![(11, 1), (11, 2), (10, 3), (10, 4), (9, 5)];
        // 3 own cells, all in reach of the trunk: exactly the count floor.
        let stub: Vec<(usize, usize)> = vec![(8, 7), (9, 7), (10, 7)];
        // Onto the trunk with its last 3 of 8 own cells in reach: at the count
        // floor but under half, so it is a tributary, not a duplicate.
        let long_trib: Vec<(usize, usize)> =
            vec![(1, 0), (2, 0), (3, 0), (4, 0), (5, 1), (5, 2), (5, 3), (5, 4), (5, 5)];
        // Both end on `beside`, which is hidden, so both are outlets now.
        // `orphan` ends 3 cells from the trunk and reconnects to it; `orphan2`
        // ends 4 cells off -- inside the 4.5-cell window, outside the reach.
        let orphan: Vec<(usize, usize)> = vec![(4, 12), (4, 11), (4, 10), (4, 9), (4, 8)];
        let orphan2: Vec<(usize, usize)> = vec![(0, 13), (0, 12), (0, 11), (0, 10), (0, 9)];
        // A land pit at (17,3); the river resumes diagonally at (18,4).
        let upper: Vec<(usize, usize)> = (14..18).map(|x| (x, 3)).collect();
        let lower: Vec<(usize, usize)> = (18..23).map(|x| (x, 4)).collect();
        // Ends on `upper`'s cell (16,3), so it is `upper`'s tributary, and its
        // (17,2) is an ORTHOGONAL step from `upper`'s pit -- scanned before
        // `lower`'s diagonal (18,4). It must be skipped, or the bridge draws a
        // loop. (The trunk's end (9,5) exercises the same guard: `trib` ends
        // there, and its (10,4) is diagonal to it.)
        let upper_trib: Vec<(usize, usize)> = vec![(17, 1), (17, 2), (16, 3)];
        // Ends at (26,14), beside the sea row and one step from `coast_b`.
        let coast_a: Vec<(usize, usize)> = (2..15).map(|y| (26, y)).collect();
        let coast_b: Vec<(usize, usize)> = vec![(27, 14), (28, 14), (29, 14)];
        let mut rivers = vec![
            run(&trunk, w, &mut flow, 100.0),
            run(&beside, w, &mut flow, 40.0),
            run(&trib, w, &mut flow, 30.0),
            run(&upper, w, &mut flow, 5.0),
            run(&lower, w, &mut flow, 20.0),
            run(&coast_a, w, &mut flow, 10.0),
            run(&coast_b, w, &mut flow, 12.0),
            run(&upper_trib, w, &mut flow, 1.0),
            run(&long_trib, w, &mut flow, 25.0),
            run(&orphan, w, &mut flow, 15.0),
            run(&orphan2, w, &mut flow, 14.0),
            run(&stub, w, &mut flow, 8.0),
        ];
        rivers[6].half_width_cells = Some(2.0);
        // `beside`'s shared mouth (8,5) carries the trunk's 100: its weight
        // comes from its own cells.
        // No downhill data: this test pins the hug and the one-D8-step bridge,
        // exactly the plan as it was before `extension` existed.
        let plan = super::river_draw_plan(&rivers, &flow, &fld, 0.42, w, h, &[], &[]);
        assert!(plan.extension.iter().all(|e| e.is_empty()), "no `next` slice, no extension");
        let hidden: Vec<usize> = (0..rivers.len()).filter(|&i| plan.parallel_of[i].is_some()).collect();
        assert_eq!(hidden, vec![1, 11], "`beside` and `stub` hide, nothing else");
        assert_eq!((plan.parallel_of[1], plan.parallel_of[11]), (Some(0), Some(0)), "both behind the trunk");
        assert_eq!(plan.bridge[9], Some((4.5, 5.5)), "a hidden run's tributary reconnects to what is drawn");
        assert_eq!(plan.bridge[10], None, "but not from beyond the reach, however wide the window");
        assert_eq!(plan.bridge[3], Some((18.5, 4.5)), "the land pit continues onto the next run, not its own tributary");
        assert_eq!(plan.bridge[5], None, "a coastal mouth is a river mouth, not a pit");
        assert_eq!(plan.bridge[4], None, "`lower` has nothing within one D8 step of its end");
        assert_eq!(plan.bridge[0], None, "the trunk's only neighbour is its own tributary");
        assert_eq!(plan.bridge[2], None, "a tributary already ends on its trunk");
        assert_eq!(plan.bridge[7], None, "`upper_trib` already ends on `upper`");
    }

    /// Five vertical order-1 strips 5 cells apart (outside the 3-cell hug
    /// reach), each 24 cells long and ending beside the sea row: a comb. Built
    /// on a 200x40 grid so the discharge cap (`2e-4 * 8000 = 1.6`) is above the
    /// strips' 0.5-1.0 and below a "heavy" 2.0. Returns the grid and runs.
    fn comb_fixture(xs: &[usize], q: &[f32]) -> (usize, usize, Vec<f32>, Vec<f32>, Vec<super::River>) {
        let (w, h) = (200usize, 40usize);
        let mut flow = vec![0f32; w * h];
        let mut fld = vec![0.8f32; w * h];
        for x in 0..w {
            fld[(h - 1) * w + x] = 0.1;
        }
        let mut rivers: Vec<super::River> = xs
            .iter()
            .zip(q)
            .map(|(&x, &q)| {
                let cells: Vec<(usize, usize)> = (4..=38).map(|y| (x, y)).collect();
                let mut r = run(&cells, w, &mut flow, q);
                r.length_cells = 24.0;
                r
            })
            .collect();
        // Heaviest first by construction (q descending), so run index = rank.
        rivers.iter_mut().for_each(|r| r.order = 1);
        (w, h, flow, fld, rivers)
    }

    /// Protects: the comb pass, each rule once: spacing, the three caps, the shore, the
    /// host never being hidden, and the unthinned plan staying the old one.
    #[test]
    fn comb_thinning_keeps_one_river_per_length_and_never_a_capped_one() {
        // Protects: Ruling BW item 3 as strengthened by Ruling CA item 4 -- a coastal comb is thinned to about one river per length (factor 2.0, capped at 32 cells; pinned by literal distances below), while a heavy run, an order-2 run, a run with a tributary, an inland run and a run farther than the spacing are never hidden, and a hidden run's host is always itself drawn.
        let xs = [5usize, 10, 15, 20, 25];
        let q = [1.0f32, 0.9, 0.8, 0.7, 0.6];
        let (w, h, flow, fld, mut rivers) = comb_fixture(&xs, &q);
        let plan = |rivers: &[super::River]| super::river_draw_plan(rivers, &flow, &fld, 0.42, w, h, &[], &[]);
        let hidden = |p: &super::RiverDrawPlan| -> Vec<usize> { (0..xs.len()).filter(|&i| p.parallel_of[i].is_some()).collect() };

        let raw = super::river_draw_plan_unthinned(&rivers, &flow, &fld, 0.42, w, h, &[], &[]);
        assert!(hidden(&raw).is_empty(), "5 cells apart is outside the hug reach: the old plan draws all five");

        // Length 24, factor 2.0: 2.0 * 24 = 48, capped at 32 -> S = 32 cells.
        // x=5 kept; 10, 15, 20 and 25 are all within 32 of it (hidden, host 0).
        let p = plan(&rivers);
        assert_eq!(hidden(&p), vec![1, 2, 3, 4], "one river per 32 cells");
        assert_eq!((p.parallel_of[1], p.parallel_of[2], p.parallel_of[3], p.parallel_of[4]), (Some(0), Some(0), Some(0), Some(0)));
        for i in hidden(&p) {
            let host = p.parallel_of[i].unwrap();
            assert!(p.parallel_of[host].is_none(), "run {i}'s host {host} is itself hidden");
        }

        // The spacing's edge, by literal distances worked out by hand (not
        // derived from the constants): length 10 -> 2.0 * 10 = 20 (below the
        // cap, so the FACTOR binds): 20 apart hides, 21 does not. Length 24 and
        // length 100 -> 48 and 200, both capped at 32 (the CAP binds): 32 apart
        // hides, 33 does not.
        let edge = |xs: &[usize], len: f64| -> Vec<usize> {
            let (w, h, flow, fld, mut rs) = comb_fixture(xs, &[1.0, 0.9]);
            rs.iter_mut().for_each(|r| r.length_cells = len);
            let p = super::river_draw_plan(&rs, &flow, &fld, 0.42, w, h, &[], &[]);
            (0..xs.len()).filter(|&i| p.parallel_of[i].is_some()).collect()
        };
        assert_eq!(edge(&[5, 25], 10.0), vec![1], "20 apart at length 10 (factor x length = 20): one comb");
        assert!(edge(&[5, 26], 10.0).is_empty(), "21 apart at length 10: two rivers");
        assert_eq!(edge(&[5, 37], 24.0), vec![1], "32 apart at length 24 (capped at 32): one comb");
        assert!(edge(&[5, 38], 24.0).is_empty(), "33 apart at length 24: two rivers");
        assert_eq!(edge(&[5, 37], 100.0), vec![1], "32 apart at length 100 (capped at 32): one comb");
        assert!(edge(&[5, 38], 100.0).is_empty(), "33 apart at length 100: two rivers");

        // Each cap, on the run (index 1) that would otherwise be thinned.
        rivers[1].discharge = 2.0; // >= 2e-4 of 8000 cells = 1.6
        assert!(plan(&rivers).parallel_of[1].is_none(), "a heavy run is never thinned");
        rivers[1].discharge = 0.9;
        rivers[1].order = 2;
        assert!(plan(&rivers).parallel_of[1].is_none(), "an order-2 run is never thinned");
        rivers[1].order = 1;
        rivers[1].tributaries = 1;
        assert!(plan(&rivers).parallel_of[1].is_none(), "a run with a tributary is never thinned");

        // Far apart: 40 cells > S = 32, nothing is a comb.
        let (w2, h2, flow2, fld2, far) = comb_fixture(&[5, 45, 85], &[1.0, 0.9, 0.8]);
        let pf = super::river_draw_plan(&far, &flow2, &fld2, 0.42, w2, h2, &[], &[]);
        assert!((0..3).all(|i| pf.parallel_of[i].is_none()), "rivers farther apart than the spacing stay");

        // Inland: the same comb with no sea (every cell high) is not a shore comb.
        let high = vec![0.8f32; w * h];
        rivers[1].tributaries = 0;
        let pi = super::river_draw_plan(&rivers, &flow, &high, 0.42, w, h, &[], &[]);
        assert!((0..5).all(|i| pi.parallel_of[i].is_none()), "a run that does not end on a shore is never a comb tooth");
    }

    /// Protects: the two *slope* `Math.hypot` call sites (`build_channels`' `slope_n`
    /// and `channel_disc`'s `slope_fac`) take arbitrary `f64` gradients, so V8's
    /// scaled Kahan sum and Rust's `f64::hypot` are free to disagree by an ulp
    /// — and `slope_n` lands in `flow[i] <= channel_threshold(..)`, a discrete
    /// branch. **Measured, not asserted from theory:** this counts how often
    /// the two differ at all, and how often the difference flips the
    /// channelization decision. Last run: **125 490 of 400 000 gradients
    /// differ (31 %), 0 flip the threshold.** The divergence is real and
    /// common; its reach into this particular branch is not.
    ///
    /// The `d8` tables in `compute_flow`/`build_channels` are the same
    /// `Math.hypot` in the reference but take only `{-1,0,1}`; the second half
    /// of this test pins that those nine values are bit-identical either way,
    /// so their switch to `js_hypot` (Ruling LE, 2026-12-22) moved nothing.
    ///
    /// **This test measures; it does not pin either call site**, and saying so
    /// is the point — reverting `channel_disc`'s `js_hypot` to `f64::hypot`
    /// scored green against it. `channel_disc_width_law_is_bit_exact_against_the_reference`
    /// is the pin for that one, and
    /// `enforce_channel_descent_carves_the_v8_hypot_disc` for the carve radius.
    ///
    /// `build_channels`' own `slope_n` has **no** such pin, and not for want of
    /// looking: at `density == 1` `channel_threshold` collapses to exactly
    /// `thresh` (reference line 4508's own comment), so `slope_n` cannot reach
    /// `chan` at all there, and the only other output it feeds is
    /// `slope[i] = slope_n as f32` — a cast that swallows a one-ulp `f64`
    /// difference unless the two straddle an `f32` rounding midpoint.
    /// Searched: **600 000 000 random `f32` height quads, 0 produced a
    /// differing `slope` entry.** The correction there stands on the two
    /// call sites that *are* pinned plus this measurement, and a future
    /// reverter of that one line will not be caught by a test.
    #[test]
    fn slope_hypot_divergence_is_measured_not_assumed() {
        // Protects: the D8 offset table stays bit-identical under both hypots, and records (does not gate on) how often the two slope call sites' Math.hypot/f64::hypot disagree and whether that disagreement ever flips a channelization decision.
        use cartalith_jsmath::js_hypot;

        // The nine D8 offsets: identical under both, so the tables need no
        // change.
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                let (a, b) = (dx as f64, dy as f64);
                assert_eq!(
                    js_hypot(a, b).to_bits(),
                    a.hypot(b).to_bits(),
                    "D8 offset ({dx},{dy}) must be bit-identical under both hypots"
                );
            }
        }

        // Gradients of the size `build_channels` actually sees: a central
        // difference of two `f32` heights, halved, so O(1e-4)..O(1e-2).
        let mut state = 0x2545_f491_4f6c_dd1du64;
        let mut rng = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 11) as f64 / (1u64 << 53) as f64
        };
        let (w, density) = (384usize, 1.0f64);
        let thresh = super::river_flow_thresh(w, 288, w, 800.0);
        let (mut differ, mut flips) = (0usize, 0usize);
        /// Sample count for the measurement below -- large enough that the
        /// divergence rate reported in the doc comment above is a stable estimate,
        /// not a coin flip on a handful of draws.
        const N: usize = 400_000;
        for _ in 0..N {
            let gx = (rng() - 0.5) * 0.02;
            let gy = (rng() - 0.5) * 0.02;
            let (js, rs) = (js_hypot(gx, gy) * w as f64, gx.hypot(gy) * w as f64);
            if js != rs {
                differ += 1;
                // A flow sitting exactly on the JS threshold is the worst
                // case, and the one a real world reaches whenever a cell's
                // accumulation lands between the two thresholds.
                let tj = super::channel_threshold(thresh, js, density);
                let tr = super::channel_threshold(thresh, rs, density);
                if tj != tr {
                    let f = tj.min(tr);
                    if (f <= tj) != (f <= tr) {
                        flips += 1;
                    }
                }
            }
        }
        // The measurement itself is the point; assert only that it ran on a
        // real sample and that the divergence is real rather than zero.
        assert!(differ > 0, "js_hypot and f64::hypot must actually differ on {N} sampled gradients");
        println!("hypot: {differ}/{N} gradients differ, {flips} flip the channelization threshold");
    }

    /// Protects: `channel_disc`'s `mag` must be the reference's `Math.min(1, log(f/t)/lmax)`
    /// with **no lower clamp** — see that function's own doc comment for why
    /// the `.max(0.0)` this port carried was wrong and where it is reachable.
    ///
    /// A channel cell with `flow < thresh` is reachable only at
    /// `river_density != 1`, so the fixture drives `channel_disc` directly at
    /// the sub-threshold flow such a cell has.
    #[test]
    fn a_sub_threshold_channel_cell_dims_its_ink_as_the_reference_does() {
        // Protects: channel_disc's mag has no lower clamp, matching the reference's own Math.min(1, ...) with no floor -- a sub-threshold channel cell dims rather than floors at the reference's own amp.
        // 64x64, so `lmax = ln(4096*0.05)` is the ~5.3 a real grid gives
        // rather than the degenerate sub-1 a toy grid would.
        let (w, h) = (64usize, 64usize);
        let n = w * h;
        let fld = vec![0.5f32; n];
        let mut flow = vec![0f32; n];
        let order = vec![1i16; n];
        let mid = 32 * w + 32;
        let thresh = 100.0f64;
        flow[mid] = 10.0; // an order-of-magnitude below `thresh`
        let lmax = super::channel_lmax(n);
        let d = super::channel_disc(&fld, &flow, &order, w, h, false, thresh, 1.0, lmax, mid)
            .expect("a positive-flow cell must produce a disc");

        let expect_mag = (10.0f64 / thresh).ln() / lmax;
        assert!(expect_mag < 0.0, "the fixture must actually reach a negative mag, got {expect_mag}");
        assert_eq!(d.mag.to_bits(), expect_mag.to_bits(), "mag must not be floored at 0");
        assert_eq!(
            d.amp.to_bits(),
            (0.45 + expect_mag * 0.7).to_bits(),
            "amp must carry the negative mag through, as Math.min(1, 0.45+0.7*mag) does"
        );
        assert!(d.amp < 0.45, "the reference dims a barely-channelized trickle; the old floor did not");

        // And at the default density a channel cell is above `thresh` by
        // construction, where both forms agree exactly.
        flow[mid] = 1000.0;
        let above = super::channel_disc(&fld, &flow, &order, w, h, false, thresh, 1.0, lmax, mid).unwrap();
        assert!(above.mag > 0.0 && above.amp > 0.45);
    }

    /// Protects: the pieces of a river cut at the date line share their `chain` and no other run does; on a region the
    /// same cells are not cut. MUTATION: numbering the pieces instead of the chains gives the two pieces two numbers.
    #[test]
    fn the_pieces_of_a_river_over_the_date_line_share_a_chain() {
        let (w, h) = (8usize, 4usize);
        let (mut order, mut recv) = (vec![0i16; w * h], vec![-1i32; w * h]);
        // Row 1 flows east from column 5 over the line to column 2; row 3 is a river of its own.
        let course: Vec<usize> = [5, 6, 7, 0, 1, 2].map(|x| w + x).to_vec();
        for pair in course.windows(2) {
            recv[pair[0]] = pair[1] as i32;
        }
        for x in 1..4 {
            recv[3 * w + x] = (3 * w + x + 1) as i32;
        }
        course.iter().copied().chain((1..5).map(|x| 3 * w + x)).for_each(|i| order[i] = 1);
        let (flow, fld) = (vec![1.0f32; w * h], vec![0.5f32; w * h]);
        let runs = super::river_entities(&order, &recv, &flow, &fld, w, h, 1, 1.0, 1.0, true);
        assert_eq!(runs.len(), 3);
        let at = |head: usize| runs.iter().find(|r| r.head as usize == head).unwrap().chain;
        assert_eq!(at(w + 5), at(w), "the two sides of one river");
        assert_ne!(at(w + 5), at(3 * w + 1), "another river");
        assert_eq!(runs.iter().position(|r| r.head as usize == w + 5).unwrap() + 1, runs.iter().position(|r| r.head as usize == w).unwrap(), "the mouth's piece follows");
    }

    /// Protects: the entity itself, on a synthetic tree: three headwater arms and one
    /// trunk running to the south edge. Asserts **shape and non-emptiness**,
    /// not just "no panic" — four subsystems in this port shipped tests that
    /// passed on empty golden output.
    ///
    /// **The trunk is not its own entity, and that is `traceRiverPolylines`'
    /// definition rather than a shortcoming.** A trunk cell has an upstream
    /// donor, so it is never a *source*; the first arm traced walks straight
    /// through the junction and down the trunk to the outlet, and the other
    /// two arms stop on its cells. So there are three runs — one main stem
    /// (arm A + trunk, `order` 2 by the rescan) and two tributaries — which is
    /// exactly what `drawRiverWays` strokes.
    #[test]
    fn river_entities_aggregate_a_confluence_into_a_main_stem_and_two_tributaries() {
        // Protects: river_entities aggregates a traced confluence into one main stem and its tributaries with non-empty, correctly shaped output -- not just no panic -- and that pick_river finds a run by its segment, not only its vertices.
        let (w, h) = (9usize, 9usize);
        let n = w * h;
        let mut fld = vec![0f32; n];
        for y in 0..h {
            for x in 0..w {
                fld[y * w + x] = 0.9 - 0.05 * y as f32 + 0.001 * (x as f32 - 4.0).abs();
            }
        }
        let mut recv = vec![-1i32; n];
        let mut order = vec![0i16; n];
        let mut chan = vec![0u8; n];
        let mut mark = |c: usize, r: i32, o: i16| {
            recv[c] = r;
            order[c] = o;
            chan[c] = 1;
        };
        // Arm A (x=2) and arm B (x=6) run down to y=3 and both feed (4,4).
        for y in 0..3 {
            mark(y * w + 2, ((y + 1) * w + 2) as i32, 1);
            mark(y * w + 6, ((y + 1) * w + 6) as i32, 1);
        }
        mark(3 * w + 2, (4 * w + 4) as i32, 1);
        mark(3 * w + 6, (4 * w + 4) as i32, 1);
        // Arm C (x=7) joins the trunk lower down, at (4,6).
        mark(4 * w + 7, (5 * w + 7) as i32, 1);
        mark(5 * w + 7, (6 * w + 4) as i32, 1);
        // The trunk, (4,4) down to the outlet at (4,8).
        for y in 4..h - 1 {
            mark(y * w + 4, ((y + 1) * w + 4) as i32, 2);
        }
        mark((h - 1) * w + 4, -1, 2);

        let flow: Vec<f32> = (0..n).map(|i| if chan[i] != 0 { 10.0 * order[i] as f32 } else { 0.0 }).collect();
        let rivers = super::river_entities(&order, &recv, &flow, &fld, w, h, 1, 1.0, 1.0, false);

        assert_eq!(rivers.len(), 3, "one main stem plus two tributaries");
        // Picked by identity, not by `order`: **all three runs report order 2**,
        // because a tributary's last point IS its trunk's junction cell and
        // `maxO` rescans every point of the run. That is the reference's own
        // `drawRiverWays` loop, verbatim, not a defect here -- pinned so a
        // later "tidy-up" that excludes the shared point knows it is a
        // divergence.
        let ti = rivers.iter().position(|r| r.head == 2).expect("arm A's headwater seeds the main stem");
        let trunk = &rivers[ti];
        assert!(rivers.iter().all(|r| r.order == 2), "every run touches an order-2 cell");
        assert_eq!(trunk.tributaries, 2, "arms B and C both end on it");
        assert!(trunk.length_cells > 0.0, "a >=2-point run has a real length");
        assert_eq!(trunk.mouth as usize, (h - 1) * w + 4, "the main stem's mouth is the outlet cell");
        assert!(trunk.pts.len() >= 2, "every entity is a drawable run");
        assert_eq!(trunk.discharge, flow[trunk.mouth as usize]);
        assert!(trunk.half_width_cells.is_some(), "a positive-flow mouth has a channel width");

        // Every tributary charges exactly one trunk, and no run charges itself.
        let charged: u32 = rivers.iter().map(|r| r.tributaries).sum();
        assert_eq!(charged, 2, "exactly the two arms are tributaries, got {charged}");

        // A tributary's width is its OWN last cell's, not the junction's (the
        // junction is a trunk cell carrying the combined flow). The fixture
        // must be able to tell them apart for this to mean anything.
        let lmax = super::channel_lmax(n);
        let disc = |c: usize| super::channel_disc(&fld, &flow, &order, w, h, false, 1.0, 1.0, lmax, c).map(|d| d.half_w);
        for r in rivers.iter().filter(|r| r.head != 2) {
            let last = r.pts[r.pts.len() - 2];
            let own = (last.1 as usize) * w + last.0 as usize;
            assert_ne!(disc(own), disc(r.mouth as usize), "fixture cannot distinguish the two widths");
            assert_eq!(r.half_width_cells, disc(own), "tributary width is sampled at its own last cell");
        }

        // The pick: a point on the main stem's own line selects it, and a
        // point far off the network selects nothing.
        let p = rivers[ti].pts[1];
        assert_eq!(super::pick_river(&rivers, p.0, p.1, 1.5), Some(ti));
        // Between two cell centres of the same reach -- the segment case that
        // a vertex-only pick would miss.
        let mid = ((rivers[ti].pts[0].0 + p.0) * 0.5, (rivers[ti].pts[0].1 + p.1) * 0.5);
        assert_eq!(super::pick_river(&rivers, mid.0, mid.1, 0.4), Some(ti));
        assert_eq!(super::pick_river(&rivers, 0.5, 0.5, 0.5), None, "bare ground selects nothing");
    }

    /// Protects: RV-2: the drawn width at every point is `channel_disc`'s own `half_w`
    /// where that is a new high, and holds the high through every dip, gap and
    /// junction point -- so it never narrows downstream.
    #[test]
    fn river_half_width_profile_is_the_running_maximum_of_channel_disc() {
        // Protects: RV-2: river_half_width_profile never narrows downstream, holding its high through a real dip, a no-flow gap and a junction point, and returns None where no reading exists anywhere on the run.
        // 64x64 so `lmax = ln(204.8)`: `mag` does not saturate below ~200 flow
        // and different flows really give different widths. Flat field, so
        // `slope_fac` is 1 and only discharge moves the width.
        let (w, h) = (64usize, 64usize);
        let n = w * h;
        let fld = vec![0.5f32; n];
        let order = vec![1i16; n];
        let mut flow = vec![0f32; n];
        // Head with no flow, rises, a dip, a no-flow gap, another dip, rises.
        // The last point is a junction cell (not the run's own) carrying more.
        let q = [0.0, 3.0, 12.0, 6.0, 40.0, 0.0, 25.0, 90.0, 150.0, 400.0];
        let pts: Vec<(f64, f64)> = (0..q.len()).map(|x| (x as f64 + 0.5, 1.5)).collect();
        for (x, &f) in q.iter().enumerate() {
            flow[w + x] = f;
        }
        let lmax = super::channel_lmax(n);
        let disc = |x: usize| super::channel_disc(&fld, &flow, &order, w, h, false, 1.0, 1.0, lmax, w + x).map(|d| d.half_w);
        // The fixture must really dip, or "holds through a dip" tests nothing.
        assert!(disc(3).unwrap() < disc(2).unwrap() && disc(6).unwrap() < disc(4).unwrap());
        assert!(disc(9).unwrap() > disc(8).unwrap(), "the junction cell must be wider, or the tail rule is untested");

        let p = super::river_half_width_profile(&pts, 9, &fld, &flow, &order, w, h, false, 1.0, 1.0).unwrap();
        assert_eq!(p.len(), pts.len());
        // A no-flow head takes the first real reading, not a floor.
        assert_eq!(p[0], disc(1).unwrap());
        assert_eq!(p[1], disc(1).unwrap());
        assert_eq!(p[2], disc(2).unwrap());
        assert_eq!(p[3], disc(2).unwrap(), "a dip holds the high");
        assert_eq!(p[4], disc(4).unwrap());
        assert_eq!(p[5], disc(4).unwrap(), "a no-flow cell holds the high");
        assert_eq!(p[6], disc(4).unwrap());
        assert_eq!(p[8], disc(8).unwrap());
        assert_eq!(p[9], disc(8).unwrap(), "the junction point carries the last OWN reading");
        assert!(p.windows(2).all(|v| v[1] >= v[0]), "never narrows downstream: {p:?}");
        // Widths genuinely differ along the run (not one number per run).
        assert!(p[8] > p[0] * 1.5, "{p:?}");

        // No reading anywhere -> no profile, never a made-up floor.
        let dry = vec![0f32; n];
        assert!(super::river_half_width_profile(&pts, 9, &fld, &dry, &order, w, h, false, 1.0, 1.0).is_none());
    }

    /// Protects: A world with no channels at all must produce no rivers and refuse a
    /// pick, rather than panicking or returning a phantom entity — the loaded
    /// -save case (`SAVEFILE_COMPAT.md` stores no channel topology).
    #[test]
    fn no_channels_means_no_river_entities() {
        // Protects: a channel-free world (the loaded-save case with no stored topology) produces no river entities and pick_river refuses a pick rather than panicking or fabricating a phantom run.
        let (w, h) = (8usize, 8usize);
        let n = w * h;
        let rivers = super::river_entities(
            &vec![0i16; n], &vec![-1i32; n], &vec![0f32; n], &vec![0.5f32; n], w, h, 1, 1.0, 1.0, false,
        );
        assert!(rivers.is_empty());
        assert_eq!(super::pick_river(&rivers, 4.0, 4.0, 8.0), None);
        // Short slices are refused, not indexed.
        assert!(super::river_entities(&[0i16; 4], &[-1i32; 4], &[0f32; 4], &[0.5f32; 4], w, h, 1, 1.0, 1.0, false).is_empty());
    }

    /// Protects: the whole contract of the radix substitution: **element-identical**,
    /// not merely value-identical. `assert_eq!` on the index vector itself,
    /// because tie order decides the order equal-height cells add their
    /// `f32` discharge into a shared receiver, and float addition is not
    /// associative (`cartalith-rust-conventions`).
    ///
    /// The oracle is the comparison sort this replaced, verbatim:
    /// `sort_by(flow_cmp_desc(field[a], field[b]).then(a.cmp(&b)))`.
    ///
    /// The fixtures are shaped to *reach* the two quirks rather than to look
    /// varied. `field` is `f32` throughout, which is what `WorldState.field`
    /// is — the reference's `Float32Array`.
    #[test]
    fn flow_sort_desc_is_element_identical_to_the_comparison_sort() {
        // Protects: the radix substitution for _flowRadixSortDesc is element-identical, not merely value-identical, to the comparison-sort oracle it replaced, across signed zeros, ties, NaN/inf and wide random and quantised fields -- tie order decides float-addition rounding downstream, so this is not a cosmetic check.
        let oracle = |field: &[f32]| -> Vec<u32> {
            let mut order: Vec<u32> = (0..field.len() as u32).collect();
            order.sort_by(|&a, &b| flow_cmp_desc(field[a as usize], field[b as usize]).then(a.cmp(&b)));
            order
        };

        let cases: Vec<(&str, Vec<f32>)> = vec![
            ("empty", vec![]),
            ("one", vec![0.5]),
            // Negative zero next to positive zero, in both orders, with a
            // duplicate of each: the one quirk the reference calls out by
            // name. `total_cmp` alone would order these by sign.
            ("signed zeros", vec![-0.0, 0.0, -0.0, 0.5, 0.0, -0.0, -0.25, 0.0]),
            ("all zeros, mixed sign", vec![-0.0, 0.0, -0.0, -0.0, 0.0, 0.0, -0.0, 0.0]),
            // Every element tied: the sort degenerates to "is it stable?".
            ("all equal", vec![0.375f32; 64]),
            // Many ties in runs, so a non-stable radix would scramble
            // within a run without changing any *value*.
            (
                "long tied runs",
                (0..300).map(|i| ((i / 7) as f32) * 0.125 - 8.0).collect(),
            ),
            // Signs, subnormals, infinities and NaN (both signs). NaN cannot
            // occur in a generated `field` -- the reference asserts as much
            // ("all fields are finite, Invariant 2") -- but the two orderings
            // must still agree on it, or the equivalence claim is narrower
            // than it reads.
            (
                "the awkward IEEE values",
                vec![
                    f32::NAN,
                    -f32::NAN,
                    f32::INFINITY,
                    f32::NEG_INFINITY,
                    f32::MIN_POSITIVE,
                    -f32::MIN_POSITIVE,
                    f32::from_bits(1),
                    f32::from_bits(0x8000_0001),
                    0.0,
                    -0.0,
                    1.0,
                    -1.0,
                    f32::MAX,
                    f32::MIN,
                ],
            ),
            // Quantised heights: a real heightmap's ties come from a coarse
            // lattice, not from bit-identical randomness.
            (
                "quantised lattice",
                (0..1024).map(|i| ((i * 37) % 19) as f32 / 19.0).collect(),
            ),
            // A monotone ramp and its reverse: no ties at all, so any
            // failure here is the key transform, not the stability.
            ("ramp up", (0..500).map(|i| i as f32 * 1e-3 - 0.25).collect()),
            ("ramp down", (0..500).map(|i| 0.25 - i as f32 * 1e-3).collect()),
        ];

        for (label, field) in &cases {
            let got = flow_sort_desc(field, field.len());
            assert_eq!(got, oracle(field), "{label}");
        }

        // A pseudo-random f32 field spanning the whole exponent range, so
        // every byte of every key actually varies -- the ten curated cases
        // above are narrow by design and would not catch a wrong shift.
        let mut s = 0x12345678u32;
        let mut wide: Vec<f32> = Vec::with_capacity(5000);
        for _ in 0..5000 {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            let v = f32::from_bits(s);
            wide.push(if v.is_finite() { v } else { (s as f32) * 1e-9 });
        }
        assert_eq!(flow_sort_desc(&wide, wide.len()), oracle(&wide), "wide random");

        // And the same field quantised hard, to force thousands of ties on
        // top of that spread.
        let tied: Vec<f32> = wide.iter().map(|v| (v.signum() * (v.abs().log2().floor())).max(-40.0)).collect();
        assert_eq!(flow_sort_desc(&tied, tied.len()), oracle(&tied), "wide random, quantised");
    }


    // ---- Math.atan2 fidelity (JS_SEMANTICS_AUDIT.md §4.4) ----------------
    //
    // Every expectation below was read off `node` v24.19.0 as raw IEEE-754
    // bits, never from a paraphrase of ECMA-262 — the audit's §5
    // recommendation, written after a `toFixed` unit test spent two
    // milestones asserting a bug it had reasoned its way into.

    /// Protects: the whole reason `js_atan2` exists: `build_channels`'s receiver
    /// argmax picks a **different cell** on a real input, and the cell
    /// `f64::atan2` picks is the wrong one.
    ///
    /// The mechanism is structural, not a freak coincidence. A cell whose
    /// 3x3 is left-right symmetric has `gx == 0.0` exactly, so
    /// `aspect = atan2(-gy, -0.0)` lands on the signed-zero branch and
    /// comes out at exactly `-pi/2`. Its two downhill diagonals then have
    /// **exactly equal** `drop`, and `|wrap(atan2(dy,dx) - aspect)|` is
    /// mathematically `3*pi/4` for both — so the argmax is decided purely
    /// by which of two last bits comes out larger, and `f64::atan2` and V8
    /// break that tie differently. `score > best_score` is strict, so the
    /// tie goes to whichever neighbour the loop reached first.
    ///
    /// Both fixtures below are 3x3 grids, which makes the centre cell's
    /// 3x3 neighbourhood the whole grid and the block index equal to the
    /// grid index. `flow` is zero everywhere but the centre, so only the
    /// centre channelizes and `recv` is `-1` elsewhere — the assertion is
    /// on one number, the receiver.
    ///
    /// Expected receivers were computed by running the reference's own
    /// `buildRiverNetwork` channelization loop (HTML lines 4504-4525),
    /// transcribed verbatim, under `node` v24.19.0 on these exact `f32`
    /// bit patterns. Before the `js_atan2` change both cases returned `8`;
    /// V8 returns `6`.
    #[test]
    fn build_channels_receiver_follows_v8_not_rust_atan2() {
        // Protects: on a symmetric 3x3 cell where two downhill diagonals are exactly tied, build_channels steers by js_atan2 and picks V8's receiver, not f64::atan2's -- the one case measured to actually change which cell a river flows into.
        // (a) A near-flat plateau cell — ordinary generated-terrain f32
        // values, symmetric to the bit in the left/right pairs.
        // Shortest round-tripping `f32` literals; each is bit-identical to
        // the value the search produced.
        let field: Vec<f32> = vec![
            0.5790264, 0.57902455, 0.5790278, 0.5790286, 0.5790234, 0.5790286, 0.5790227, 0.5790266,
            0.5790227,
        ];
        let flow = vec![0.0f32, 0.0, 0.0, 0.0, 1.0e9, 0.0, 0.0, 0.0, 0.0];
        let r = build_channels(&field, &flow, 3, 3, 0.0, false, 1.0, 800.0);
        assert_eq!(r.chan, vec![0u8, 0, 0, 0, 1, 0, 0, 0, 0], "only the centre channelizes");
        assert_eq!(
            r.recv,
            vec![-1i32, -1, -1, -1, 6, -1, -1, -1, -1],
            "V8 steers the centre cell into cell 6; f64::atan2 steers it into cell 8"
        );

        // (b) The same mechanism on exactly-representable heights, so the
        // symmetry is obvious by eye: columns 0 and 2 are equal in the top
        // and bottom rows, and the middle row is flat.
        let field: Vec<f32> = vec![0.8125, 0.5, 0.5625, 0.25, 0.25, 0.25, 0.125, 0.625, 0.125];
        let r = build_channels(&field, &flow, 3, 3, 0.0, false, 1.0, 800.0);
        assert_eq!(r.recv[4], 6, "V8 picks cell 6; f64::atan2 picks cell 8");
    }

    /// Protects: enforce_river_channels re-applies a stored river floor after a later
    /// pass (deposition) may have raised the terrain back over it -- see that
    /// function's own doc comment for the deposition-refill problem this guards
    /// against.
    #[test]
    fn enforce_river_channels_clamps_only_raised_masked_cells() {
        // Protects: enforce_river_channels clamps a masked cell down to its stored floor only when the field has since been raised above it, and leaves an already-deeper masked cell and every unmasked cell untouched.
        let mut field = vec![0.9f32, 0.9, 0.9, 0.1];
        let mask = vec![1u8, 0, 1, 1];
        let floor = vec![0.3f32, 0.3, 0.3, 0.3];
        enforce_river_channels(&mut field, &mask, &floor);
        assert_eq!(field[0], 0.3, "masked and raised -> clamped");
        assert_eq!(field[1], 0.9, "unmasked -> untouched");
        assert_eq!(field[2], 0.3);
        assert_eq!(field[3], 0.1, "already below the floor -> kept deeper");
    }

    /// Protects: an empty river mask must leave the field bit-identical, not merely
    /// mostly unchanged.
    #[test]
    fn enforce_river_channels_is_a_no_op_on_an_empty_mask() {
        // Protects: with no masked cells at all, enforce_river_channels changes nothing -- the trivial case a non-empty-mask test alone would not cover.
        let mut field = vec![0.9f32; 4];
        let before = field.clone();
        enforce_river_channels(&mut field, &[0u8; 4], &[0f32; 4]);
        assert_eq!(field, before);
    }

    /// Protects: the owner's requirement, pinned: *"As soon as the map width/size becomes
    /// lower the size width and length of a river should become bigger and
    /// more visible."*
    ///
    /// `width_k` is `river_width_scale_k(map_width_km)` -- 1.0 at 800 km, 4.0
    /// at 200 km, 16.0 at 50 km -- so a strictly larger `width_k` must ink a
    /// strictly larger area. Before this stamp existed the renderer tested
    /// `chan[i] != 0` and the answer was the same single cell at every extent,
    /// which is exactly what this test would now catch.
    #[test]
    fn a_smaller_map_stamps_a_wider_river() {
        // Protects: the owner's own requirement -- a smaller real-world extent inks a strictly wider river -- and that the stamped ink is a soft radial falloff (brightest at the channel cell) rather than a flat, hard-edged disc.
        // A flat 41x41 world with one channel cell dead centre. Flat on
        // purpose: `slope_fac` is 1/(1+5*|grad|*w), so a gradient would damp
        // the very term under test and could hide a regression.
        let (w, h) = (41usize, 41usize);
        let n = w * h;
        let mid = (h / 2) * w + w / 2;
        let fld = vec![0.5f32; n];
        let mut flow = vec![0f32; n];
        let mut chan = vec![0u8; n];
        let recv = vec![-1i32; n]; // the sole channel cell has no receiver -- irrelevant to width
        let mut order = vec![0i16; n];
        let thresh = 4.0f64;
        flow[mid] = 4000.0; // well above thresh, so `mag` is near its ceiling
        chan[mid] = 1;
        order[mid] = 5;

        // `area_bar = 0.0`: this test is about `width_k`, not the v2.72 area
        // gate, so the gate stays off (its own coverage is
        // `a_channel_cell_below_the_area_bar_does_not_ink` below).
        let inked = |k: f64| -> usize {
            super::stamp_river_intensity(&fld, &flow, &chan, &recv, &order, w, h, false, thresh, k, 0.0)
                .iter()
                .filter(|&&v| v > 0.0)
                .count()
        };

        let world_scale = inked(1.0); // 800 km
        let regional = inked(4.0); //  200 km
        let local = inked(16.0); //   50 km

        assert!(world_scale > 0, "the stamp must ink at least the channel cell itself");
        assert!(
            regional > world_scale,
            "200 km ({regional} cells) must ink more than 800 km ({world_scale})"
        );
        assert!(
            local > regional,
            "50 km ({local} cells) must ink more than 200 km ({regional})"
        );

        // And the ink is a falloff, not a flat disc -- the centre is the
        // brightest cell, which is what gives a wide river a soft bank
        // instead of a hard edge.
        let v = super::stamp_river_intensity(&fld, &flow, &chan, &recv, &order, w, h, false, thresh, 16.0, 0.0);
        let peak = v.iter().cloned().fold(0.0f32, f32::max);
        assert_eq!(v[mid], peak, "the channel cell itself must carry the peak ink");
        assert!(peak > 0.0 && peak <= 1.0, "ink stays in [0,1], got {peak}");
    }

    /// Protects: A cell with no channel must ink nothing at all, and an empty/mismatched
    /// input must not panic -- the renderer calls this on whatever a world
    /// happens to carry.
    #[test]
    fn no_channels_means_no_ink_and_bad_input_is_refused_quietly() {
        // Protects: a world with no channel cells inks nothing, and mismatched/short input slices return a correctly-sized all-zero grid instead of panicking or indexing out of bounds.
        let (w, h) = (8usize, 8usize);
        let n = w * h;
        let out = super::stamp_river_intensity(
            &vec![0.5f32; n], &vec![1.0f32; n], &vec![0u8; n], &vec![-1i32; n], &vec![0i16; n], w, h, false, 1.0, 4.0,
            0.0,
        );
        assert_eq!(out.len(), n);
        assert!(out.iter().all(|&v| v == 0.0), "no channel cells must ink nothing");

        // Short slices: return a correctly-sized zero grid rather than panic.
        let short = super::stamp_river_intensity(
            &[0.5f32; 4], &[1.0f32; 4], &[1u8; 4], &[-1i32; 4], &[1i16; 4], w, h, false, 1.0, 4.0, 0.0,
        );
        assert_eq!(short.len(), n);
        assert!(short.iter().all(|&v| v == 0.0));
    }

    /// Protects: `RIVER_RENDER_AREA_K` pinned as a **literal**, not against itself
    /// (`MISTAKES.md`'s "write a test that pins a constant" row) -- this is
    /// the literal recorded as the reference's v2.72 value, carried verbatim.
    /// v2.72 is not a real source version (owner, 2026-09-28); this constant
    /// is a port-original improvement, not a v2.72 port -- see `STATUS.md`.
    #[test]
    fn river_render_area_k_is_the_references_literal_two() {
        // Protects: RIVER_RENDER_AREA_K is pinned to the reference's own v2.72 literal 2.0 as a bare literal, not against the constant itself, so a change to the constant cannot silently pass its own pin.
        assert_eq!(super::RIVER_RENDER_AREA_K, 2.0);
    }

    /// Protects: [`super::river_render_area_bar`] at the default extent and at the
    /// reference's own measured large-extent case, pinned as literals.
    /// `river_coarse_ease` is a no-op (`1.0`) at/below 800 km and caps at
    /// `16.0`, so the bar is `2.0` at 800 km and `32.0` at 40 000 km (already
    /// past the 12 800 km point the ease saturates).
    #[test]
    fn river_render_area_bar_scales_with_the_same_ease_river_flow_thresh_uses() {
        // Protects: river_render_area_bar reproduces the reference's no-op floor at and below 800 km and its measured saturated value at extreme extent, pinned as literals rather than re-derived from the function under test.
        assert_eq!(super::river_render_area_bar(800.0), 2.0);
        assert_eq!(super::river_render_area_bar(40_000.0), 32.0);
        // Below the reference default: still the no-op floor, same as
        // `river_coarse_ease` itself.
        assert_eq!(super::river_render_area_bar(200.0), 2.0);
    }

    /// Protects: the core claim under test for the v2.72 "a detection ease is not a
    /// display threshold" fix: a channelized cell with no channelized
    /// upstream neighbour of its own (`area == 1`) must not ink once
    /// `area_bar` is active, while the cell it drains into -- whose own
    /// accumulated drainage clears the bar -- still does.
    ///
    /// `head` and `mouth` are placed far apart in the grid (not spatial
    /// neighbours) specifically so neither cell's disc can physically
    /// overlap the other's coordinate -- what is under test is
    /// [`super::channel_cell_drainage`]'s topology-only gate, not disc
    /// geometry, and a false pass from disc overlap would be exactly the
    /// silently-wrong-oracle `MISTAKES.md` warns against.
    #[test]
    fn a_channel_cell_below_the_area_bar_does_not_ink_but_its_receiver_does() {
        // Protects: the v2.72 a-detection-ease-is-not-a-display-threshold fix: a channel cell with no channelized upstream neighbour of its own (area == 1) is un-inked once area_bar is active, while the receiver whose accumulated drainage clears the bar still inks, and the same two cells both ink with the gate off.
        let (w, h) = (21usize, 21usize);
        let n = w * h;
        let fld = vec![0.5f32; n];
        let mut flow = vec![0f32; n];
        let mut chan = vec![0u8; n];
        let mut recv = vec![-1i32; n];
        let order = vec![1i16; n];
        let thresh = 4.0f64;

        let head = 2 * w + 2; // upstream: area == 1 (no channelized upstream donor)
        let mouth = 18 * w + 18; // downstream: area == 2 (head drains into it)
        flow[head] = 50.0; // smaller flow -> visited first in ascending order (upstream)
        flow[mouth] = 200.0;
        chan[head] = 1;
        chan[mouth] = 1;
        recv[head] = mouth as i32;

        let area = super::channel_cell_drainage(&recv, &flow, &chan);
        assert_eq!(area[head], 1, "a headwater cell with no channelized donor must read area == 1");
        assert_eq!(area[mouth], 2, "the receiver must accumulate its own donor's count");

        let area_bar = 2.0; // river_render_area_bar(800.0)
        let out = super::stamp_river_intensity(&fld, &flow, &chan, &recv, &order, w, h, false, thresh, 1.0, area_bar);
        assert_eq!(out[head], 0.0, "area 1 < area_bar 2.0 must not ink");
        assert!(out[mouth] > 0.0, "area 2 >= area_bar 2.0 must still ink");

        // And with the gate off (`area_bar == 0.0`, the pre-v2.72 behaviour),
        // both cells ink -- proving the difference above is the gate, not
        // some other input.
        let ungated = super::stamp_river_intensity(&fld, &flow, &chan, &recv, &order, w, h, false, thresh, 1.0, 0.0);
        assert!(ungated[head] > 0.0, "with the gate off, the headwater cell must ink too");
    }

    /// Protects: v2.72's *second* reference fix — "cut the stem where it wraps"
    /// (`splitRiverPolylines` applied to the raster path) — measured against
    /// the disc-stamp technique, on a **real generated wrap regime**, not by
    /// reasoning about the code shape alone (`MISTAKES.md`: "write an oracle
    /// for a ported function" and the general discipline of measuring before
    /// concluding).
    ///
    /// A world-wrapped field with a single valley straddling the antimeridian
    /// (`1 - cos(2*pi*x/w)`, periodic, so the terrain is smooth and
    /// physically continuous across the `x=0`/`x=w-1` seam): run the real
    /// [`super::compute_flow`] and [`super::build_channels`] pipeline with
    /// `world: true`, exactly as `generate_terrain` does, and confirm two
    /// things at once —
    ///
    /// 1. the receiver tree genuinely crosses the seam (a channel cell near
    ///    `x=w-1` whose receiver sits near `x=0`), so the wrap regime is
    ///    actually reached and this is not a vacuous pass; and
    /// 2. [`super::stamp_river_intensity`] paints **nothing** in the middle
    ///    of the map, far from either side of the valley — which is what the
    ///    reference's bug would have failed: a stroked polyline renderer
    ///    draws a straight line between two consecutive points regardless of
    ///    their distance in flat pixel-space, so a wrap-crossing step there
    ///    paints one long band clean across the map. The disc stamp has no
    ///    such step: each channel cell inks a small, locally-bounded disc
    ///    around its own coordinate (`stamp_river_intensity`'s inner loop
    ///    clamps to `[0, w-1]`/`[0, h-1]`, never wraps, and never draws
    ///    between two cells at all) — this test is the empirical
    ///    confirmation that conclusion actually holds on generated output,
    ///    not just on a reading of the loop bounds.
    #[test]
    fn wrap_crossing_receivers_do_not_paint_a_line_across_the_map() {
        // Protects: v2.72's Fix 1 on generated (not hand-built) output: a receiver tree that genuinely crosses the antimeridian seam paints no ink in the map's middle, because the disc stamp has no cross-map stroke step to draw -- and that the valley itself still inks on both sides of the seam, so the empty middle is a real finding, not an all-zero stamp.
        let (w, h) = (101usize, 101usize);
        let n = w * h;
        let sea = 0.3f64;
        let band = 10.0f64; // slope band width in cells, each side of the seam

        // A narrow valley straddling the seam (minimum at x=0, which is also
        // x=w since it wraps) and a flat plateau everywhere else: every row
        // is `0.5 + 0.02*min(d, band)` where `d` is the wrapped distance to
        // the seam. Only the `band`-wide strip on each side of x=0 has any
        // slope at all -- the plateau is exactly flat, so `d8_receiver`
        // (strictly-greater-drop-required) finds no receiver there and it
        // stays unchannelized, giving a real, honest "far from the river"
        // middle to check rather than one hand-picked to be empty.
        let mut fld = vec![0f32; n];
        for y in 0..h {
            for x in 0..w {
                let d = x.min(w - x) as f64; // wrapped distance to the seam
                fld[y * w + x] = (0.5 + 0.02 * d.min(band)) as f32;
            }
        }
        assert!(fld.iter().all(|&v| (v as f64) > sea), "fixture must be all-land, or sea masking hides the seam cells");

        let flow = super::compute_flow(w, h, &fld, None, false, true);
        let ch = super::build_channels(&fld, &flow, w, h, sea, true, 1.0, 800.0);
        let chan_count = ch.chan.iter().filter(|&&c| c != 0).count();
        assert!(chan_count > 0, "the fixture must actually channelize somewhere, or this test is vacuous");

        // Condition 1: the wrap regime is genuinely reached -- a channelized
        // cell whose receiver's x is on the *other* side of the seam from its
        // own x (a jump of more than half the grid width, the same test
        // `split_river_polylines` itself uses to detect a wrap).
        let half = w as f64 * 0.5;
        let wrap_edge = (0..n).find(|&i| {
            if ch.chan[i] == 0 {
                return false;
            }
            let r = ch.recv[i];
            if r < 0 {
                return false;
            }
            let (xi, xr) = ((i % w) as f64, (r as usize % w) as f64);
            (xi - xr).abs() > half
        });
        assert!(
            wrap_edge.is_some(),
            "the fixture must produce at least one receiver that crosses the seam, or the wrap regime was never reached \
             (chan_count={chan_count})"
        );

        let order = super::strahler_from_receivers(&ch.recv, &flow, &ch.chan);
        let thresh = super::river_flow_thresh(w, h, w, 800.0);
        let width_k = super::river_width_scale_k(800.0);
        let area_bar = super::river_render_area_bar(800.0);
        let intensity = super::stamp_river_intensity(&fld, &flow, &ch.chan, &ch.recv, &order, w, h, true, thresh, width_k, area_bar);

        // Condition 2: nothing paints in the middle of the map, deep in the
        // flat plateau and far (>30 cells, well past the disc's own 9-cell
        // cap) from either edge of the slope band.
        let mid_inked: Vec<usize> = (0..h)
            .flat_map(|y| (40..=60).map(move |x| y * w + x))
            .filter(|&i| intensity[i] > 0.0)
            .collect();
        assert!(
            mid_inked.is_empty(),
            "a wrap-crossing receiver painted ink in the map's middle (x in 40..=60): {} cells, e.g. index {:?} -- \
             this is exactly the defect Fix 2 exists to prevent",
            mid_inked.len(),
            mid_inked.first()
        );

        // And the valley itself, on both sides of the seam, does ink -- so
        // the empty middle above is a real finding and not an all-zero stamp.
        let seam_inked = (0..h).any(|y| intensity[y * w] > 0.0 || intensity[y * w + w - 1] > 0.0);
        assert!(seam_inked, "the valley straddling the seam must ink on at least one side, or nothing channelized there");
    }

    /// Protects: the port's own defect (`RC_ENGINE_CHANGES.md` §6l, ported forward
    /// unfixed until now): each channel cell stamps its disc independently of
    /// its neighbours in the receiver chain, so a diagonal receiver step
    /// between two `half_w < 1.0` cells left two discs that never touch, not
    /// even at a shared corner.
    ///
    /// # Proving the gap exists before the fix
    ///
    /// A disc only inks a cell at grid distance `d <= half_w`. The nearest
    /// possible *other* grid cell is `d == 1` (orthogonal); a diagonal
    /// neighbour is `d == sqrt(2)`. So **`half_w < 1.0` is not a heuristic
    /// trigger, it is a mathematical guarantee that a disc centred on cell
    /// `i` paints nothing but `i` itself** — no separate "run the old code"
    /// step is possible (the old, unbridged loop no longer exists to run),
    /// so this test establishes the gap the same way the fix's own doc
    /// comment does: by computing each fixture cell's real `half_w` through
    /// [`super::channel_disc`] (the exact function the stamp loop calls) and
    /// asserting it is under 1.0, which makes "the two centres' own discs
    /// cannot reach each other or the cell between them" a certainty rather
    /// than an assumption.
    ///
    /// # The fixture
    ///
    /// A flat field (`slope_fac == 1`, so `half_w` is driven by `mag` alone)
    /// with four channel cells on a straight diagonal, `(5,5)->(6,6)->(7,7)
    /// ->(8,8)`, `recv` chained exactly along that diagonal (the same D8 step
    /// shape the reference measured at ~42% of a real chain) and `flow` just
    /// above `thresh` at each, which keeps `mag` small and `half_w` in
    /// `[0.6, 0.66]` -- comfortably under the 1.0 bound the proof above needs,
    /// and nowhere near `channel_disc`'s own 0.5 floor, so this is an ordinary
    /// reachable case, not an edge one.
    #[test]
    fn diagonal_channel_steps_are_bridged_to_stay_4_connected() {
        // Protects: this port's own diagonal-step defect (RC_ENGINE_CHANGES.md section 6l): four channel cells one D8-diagonal step apart, each proven to have half_w < 1.0 so their own discs cannot mathematically touch, still end up 4-connected end to end through the bridge cells the fix adds, each bridge no brighter than the dimmer of the two centres it connects.
        let (w, h) = (20usize, 20usize);
        let n = w * h;
        let fld = vec![0.5f32; n]; // flat: gx=gy=0, slope_fac=1 exactly
        let mut flow = vec![0f32; n];
        let mut chan = vec![0u8; n];
        let mut recv = vec![-1i32; n];
        let order = vec![1i16; n];

        let chain = [(5usize, 5usize), (6, 6), (7, 7), (8, 8)];
        let flows = [120.0f32, 130.0, 140.0, 150.0]; // all > thresh, mag small and positive
        let idx = |x: usize, y: usize| y * w + x;
        for (k, &(x, y)) in chain.iter().enumerate() {
            let i = idx(x, y);
            chan[i] = 1;
            flow[i] = flows[k];
            recv[i] = if k + 1 < chain.len() {
                let (nx, ny) = chain[k + 1];
                idx(nx, ny) as i32
            } else {
                -1 // the chain's own pit
            };
        }

        let thresh = 100.0f64;
        let width_k = 1.0f64;
        let lmax = super::channel_lmax(n);

        // The proof: every fixture cell's own half-width is under 1.0, so its
        // disc cannot reach any other grid cell on its own.
        for &(x, y) in &chain {
            let i = idx(x, y);
            let d = super::channel_disc(&fld, &flow, &order, w, h, false, thresh, width_k, lmax, i)
                .expect("every fixture cell has positive flow and must produce a disc");
            assert!(
                d.half_w < 1.0,
                "fixture cell ({x},{y}) must have half_w < 1.0 for the proof to hold, got {}",
                d.half_w
            );
        }

        let intensity = super::stamp_river_intensity(&fld, &flow, &chan, &recv, &order, w, h, false, thresh, width_k, 0.0);

        // Each centre still inks itself.
        for &(x, y) in &chain {
            assert!(intensity[idx(x, y)] > 0.0, "channel cell ({x},{y}) must ink its own centre");
        }

        // The bridge cells the fix adds: for the (5,5)->(6,6) step, the two
        // cells 4-adjacent to both endpoints are (6,5) and (5,6). Grid
        // distance from either endpoint to either bridge cell is exactly 1,
        // which is `> half_w` for every fixture cell proven above -- so
        // under disc-only painting these would be 0. After the fix, at least
        // one must be > 0 (the doc comment raises both, so assert both here
        // to pin that, not just "at least one").
        assert!(intensity[idx(6, 5)] > 0.0, "bridge cell (6,5) between (5,5) and (6,6) must be inked");
        assert!(intensity[idx(5, 6)] > 0.0, "bridge cell (5,6) between (5,5) and (6,6) must be inked");
        assert!(intensity[idx(7, 6)] > 0.0, "bridge cell (7,6) between (6,6) and (7,7) must be inked");
        assert!(intensity[idx(6, 7)] > 0.0, "bridge cell (6,7) between (6,6) and (7,7) must be inked");
        assert!(intensity[idx(8, 7)] > 0.0, "bridge cell (8,7) between (7,7) and (8,8) must be inked");
        assert!(intensity[idx(7, 8)] > 0.0, "bridge cell (7,8) between (7,7) and (8,8) must be inked");

        // The bridge value must never exceed the dimmer of the two centres it
        // connects -- the fix must not brighten a river, only connect it.
        for w2 in chain.windows(2) {
            let (ax, ay) = w2[0];
            let (bx, by) = w2[1];
            let dimmer = intensity[idx(ax, ay)].min(intensity[idx(bx, by)]);
            assert!(
                intensity[idx(bx, ay)] <= dimmer + f32::EPSILON,
                "bridge ({bx},{ay}) must not exceed the dimmer of its two endpoints"
            );
            assert!(
                intensity[idx(ax, by)] <= dimmer + f32::EPSILON,
                "bridge ({ax},{by}) must not exceed the dimmer of its two endpoints"
            );
        }

        // Whole-chain 4-connectivity: flood-fill from the first channel cell
        // over every nonzero-intensity cell and confirm all four chain cells
        // land in the same connected component.
        let mut seen = vec![false; n];
        let mut stack = vec![idx(chain[0].0, chain[0].1)];
        seen[stack[0]] = true;
        while let Some(i) = stack.pop() {
            let (x, y) = (i % w, i / w);
            let mut push4 = |nx: i64, ny: i64| {
                if nx < 0 || ny < 0 || nx as usize >= w || ny as usize >= h {
                    return;
                }
                let j = ny as usize * w + nx as usize;
                if !seen[j] && intensity[j] > 0.0 {
                    seen[j] = true;
                    stack.push(j);
                }
            };
            push4(x as i64 - 1, y as i64);
            push4(x as i64 + 1, y as i64);
            push4(x as i64, y as i64 - 1);
            push4(x as i64, y as i64 + 1);
        }
        for &(x, y) in &chain {
            assert!(
                seen[idx(x, y)],
                "channel cell ({x},{y}) must be 4-connected to the rest of the chain through nonzero intensity"
            );
        }
    }

    /// Protects: [`super::wrapped_axis_delta`] is what tells the connectivity bridge a
    /// genuine one-cell diagonal step (short via the wrap) from any other
    /// receiver relationship, and it must give the *same* short-distance
    /// answer the existing wrap-crossing test's own seam-detection code uses
    /// (`(xi - xr).abs() > half`) — this test exercises the bridge itself,
    /// not just the helper in isolation, on a receiver step that actually
    /// crosses the seam.
    #[test]
    fn diagonal_step_across_the_wrap_seam_is_bridged_without_reaching_the_map_middle() {
        // Protects: the diagonal-step bridge fires correctly when the diagonal step is only a diagonal because x wraps -- wrapped_axis_delta must give the short wrap distance, not the long raw one, or the bridge cells land far from the seam instead of beside it.
        let (w, h) = (10usize, 10usize);
        let n = w * h;
        let fld = vec![0.5f32; n];
        let mut flow = vec![0f32; n];
        let mut chan = vec![0u8; n];
        let mut recv = vec![-1i32; n];
        let order = vec![1i16; n];
        let idx = |x: usize, y: usize| y * w + x;

        // (9,5) -> (0,6): a diagonal step only because x wraps (raw dx is -9,
        // wrapped it is +1).
        let a = (9usize, 5usize);
        let b = (0usize, 6usize);
        chan[idx(a.0, a.1)] = 1;
        chan[idx(b.0, b.1)] = 1;
        flow[idx(a.0, a.1)] = 120.0;
        flow[idx(b.0, b.1)] = 130.0;
        recv[idx(a.0, a.1)] = idx(b.0, b.1) as i32;
        recv[idx(b.0, b.1)] = -1;

        let thresh = 100.0f64;
        let width_k = 1.0f64;
        let lmax = super::channel_lmax(n);
        for &(x, y) in &[a, b] {
            let d = super::channel_disc(&fld, &flow, &order, w, h, true, thresh, width_k, lmax, idx(x, y)).unwrap();
            assert!(d.half_w < 1.0, "fixture cell ({x},{y}) must have half_w < 1.0, got {}", d.half_w);
        }

        let intensity = super::stamp_river_intensity(&fld, &flow, &chan, &recv, &order, w, h, true, thresh, width_k, 0.0);

        // The bridge cells for a wrapped (9,5)->(0,6) step are (0,5) and
        // (9,6) -- both 4-adjacent to (9,5) through the wrap and to (0,6)
        // directly or through the wrap.
        assert!(intensity[idx(0, 5)] > 0.0, "wrap bridge cell (0,5) must be inked");
        assert!(intensity[idx(9, 6)] > 0.0, "wrap bridge cell (9,6) must be inked");

        // And the bridge must not have painted anywhere near the map's own
        // middle column -- confirming `wrapped_axis_delta` picked the short
        // wrap distance (1), not the long raw one (9), which would place a
        // bridge cell far from the seam.
        for y in 0..h {
            assert_eq!(intensity[idx(4, y)], 0.0, "the wrap bridge must stay local to the seam, not reach column 4");
            assert_eq!(intensity[idx(5, y)], 0.0, "the wrap bridge must stay local to the seam, not reach column 5");
        }
    }

    /// Protects: `enforce_channel_descent`'s carve radius is `Math.hypot(x-px, y-py)`
    /// (reference line 8733), and this port wrote `f64::hypot` until today.
    ///
    /// **Small integers are not safe here.** Over the 400 offset pairs in
    /// `0..19` the two hypots differ on 108; `(2,3)` is one of them —
    /// 3.6055512754639896 under V8, 3.605551275463989 correctly rounded, V8's
    /// being the *larger*.
    ///
    /// So the fixture sets `half_w` to V8's own value for that offset, which
    /// puts the eight `(±2,±3)/(±3,±2)` cells exactly **on** the rim: under
    /// `js_hypot` `d == half_w`, so `t == 1.0`, `target == fld[i]`, and
    /// `target < fld[i]` is false — the rim is not carved and not returned.
    /// Under `f64::hypot` `d` is one ulp *below* `half_w`, `t < 1`, and all
    /// eight get carved. 36 cells versus 44: a discrete difference in the
    /// terrain this writes, not a float epsilon a later `f32` store absorbs.
    #[test]
    fn enforce_channel_descent_carves_the_v8_hypot_disc() {
        // Protects: enforce_channel_descent's carve radius test (d > half_w) uses Math.hypot/js_hypot, not f64::hypot: on an offset the two disagree about, the exact cell count and which rim cells are and are not carved differ between them, a discrete difference in written terrain rather than a float epsilon.
        use cartalith_jsmath::js_hypot;

        let (dx, dy) = (2.0f64, 3.0f64);
        let half_w = js_hypot(dx, dy);
        assert_ne!(
            half_w.to_bits(),
            dx.hypot(dy).to_bits(),
            "the fixture must sit on an offset the two hypots disagree about"
        );
        assert!(half_w > dx.hypot(dy), "V8 is the larger here, which is what puts the rim outside");

        let (w, h) = (16usize, 16usize);
        let n = w * h;
        let (px, py) = (8usize, 8usize);
        let mut fld = vec![0.5f32; n];
        fld[py * w + px] = 0.2; // the centreline sits below its banks, so the disc carves
        let sea = 0.0f64; // floor_lim = -0.06, well below the 0.2 floor

        let carved = super::enforce_channel_descent(&mut fld, w, h, &[(px as f64, py as f64)], sea, half_w, 0.0006);

        // The rim: eight cells that `f64::hypot` would carve and V8 does not.
        for &(ox, oy) in &[(2i64, 3i64), (-2, 3), (2, -3), (-2, -3), (3, 2), (-3, 2), (3, -2), (-3, -2)] {
            let i = (py as i64 + oy) as usize * w + (px as i64 + ox) as usize;
            assert_eq!(
                fld[i], 0.5,
                "({ox},{oy}) is exactly on the V8 rim and must keep its terrain height"
            );
            assert!(!carved.contains(&i), "({ox},{oy}) must not be reported as carved");
        }

        // Non-emptiness and the exact count, so a revert cannot pass by
        // carving *more*: 36 under `js_hypot`, 44 under `f64::hypot`.
        assert_eq!(carved.len(), 36, "the V8 disc carves 36 cells; the f64::hypot disc carves 44");
        let inside = (py + 1) * w + px + 1;
        assert!(fld[inside] < 0.5 && carved.contains(&inside), "cells well inside the rim are still carved");
        assert!(fld[py * w + px] <= 0.2, "the centreline is never raised");
    }

    // ---- RV-1 (Ruling BD): the carve must not leave closed depressions ----
    //
    // Each fixture below reaches one mechanism, and each is run through BOTH
    // carves: the per-run `enforce_channel_descent` loop generation used to
    // call must show the defect (the positive control that the fixture
    // reaches it), and `carve_channel_network` must not. "Closed depression"
    // is measured the way `cartalith_civ::build_water_bodies` measures an
    // above-sea lake -- a 4-connected priority flood seeded from the map edge
    // and every sub-sea cell, depth > 0.004 -- re-implemented here because
    // this crate cannot see `cartalith-civ`; the civ-side test
    // (`cartalith-civ/tests/civ_it/carve_leaves_no_pits.rs`) runs the real classifier.

    /// Sea level shared by every RV-1 fixture below -- an arbitrary mid-range
    /// value; what matters is that every fixture's land sits above it and every
    /// fixture's `x == w-1` column (the sea each valley drains to) sits below.
    const RV1_SEA: f64 = 0.42;

    /// Cells whose 4-connected fill level stands more than `0.004` above them.
    fn rv1_pits(fld: &[f32], w: usize, h: usize, sea: f64) -> Vec<usize> {
        use std::cmp::Reverse;
        use std::collections::BinaryHeap;
        let n = w * h;
        let key = |v: f32| (v as f64 * 1e9) as i64;
        let mut fill: Vec<f32> = fld.to_vec();
        let mut done = vec![false; n];
        let mut heap = BinaryHeap::new();
        for i in 0..n {
            let (x, y) = (i % w, i / w);
            if x == 0 || y == 0 || x + 1 == w || y + 1 == h || (fld[i] as f64) < sea {
                done[i] = true;
                heap.push(Reverse((key(fill[i]), i)));
            }
        }
        while let Some(Reverse((_, i))) = heap.pop() {
            let (x, y) = (i % w, i / w);
            let mut nb = Vec::with_capacity(4);
            if x > 0 { nb.push(i - 1) }
            if x + 1 < w { nb.push(i + 1) }
            if y > 0 { nb.push(i - w) }
            if y + 1 < h { nb.push(i + w) }
            for j in nb {
                if !done[j] {
                    done[j] = true;
                    fill[j] = fill[j].max(fill[i]);
                    heap.push(Reverse((key(fill[j]), j)));
                }
            }
        }
        (0..n).filter(|&i| fill[i] as f64 - fld[i] as f64 > 0.004).collect()
    }

    /// A fixture: terrain, width, height, and the runs over it.
    type Rv1Fixture = (Vec<f32>, usize, usize, Vec<Vec<(f64, f64)>>);

    /// Cell coordinates to the cell-centre points [`carve_channel_network`] and
    /// [`enforce_channel_descent`] both expect a traced polyline to carry.
    fn rv1_centres(cells: &[(usize, usize)]) -> Vec<(f64, f64)> {
        cells.iter().map(|&(x, y)| (x as f64 + 0.5, y as f64 + 0.5)).collect()
    }

    /// The receiver grid the runs were traced along: each point's receiver is
    /// the next point, and every run's last point drains east (every fixture
    /// here runs east to its sea or on to its outlet).
    fn rv1_recv(w: usize, h: usize, polys: &[Vec<(f64, f64)>]) -> Vec<i32> {
        let mut recv = vec![-1i32; w * h];
        let at = |p: &(f64, f64)| p.1 as usize * w + p.0 as usize;
        for p in polys {
            for k in 0..p.len() - 1 {
                recv[at(&p[k])] = at(&p[k + 1]) as i32;
            }
            let (x, y) = (p[p.len() - 1].0 as usize, p[p.len() - 1].1 as usize);
            if recv[y * w + x] < 0 && x + 1 < w {
                recv[y * w + x] = (y * w + x + 1) as i32;
            }
        }
        recv
    }

    /// The old generation carve: one `enforce_channel_descent` per run, in
    /// trace order.
    fn rv1_old_carve(fld: &mut [f32], w: usize, h: usize, polys: &[Vec<(f64, f64)>], half_w: f64) {
        for p in polys {
            super::enforce_channel_descent(fld, w, h, p, RV1_SEA, half_w, 0.0006);
        }
    }

    /// Mechanism 2: a lowland valley stepping diagonally. Its floor falls
    /// 0.0002 a step, slower than the carve's own 0.0006 `drop`, and its walls
    /// stand only 0.001 high -- under the 0.004 lake depth, so the untouched
    /// terrain holds no lake at all. The old carve trenches the centre cells
    /// alone (half-width 0.5), and a trench cell reached only diagonally is
    /// sealed on all four sides once the trench is 0.004 deep.
    fn rv1_diagonal_fixture() -> Rv1Fixture {
        let (w, h) = (20usize, 20usize);
        let mut fld = vec![0f32; w * h];
        for y in 0..h {
            for x in 0..w {
                // The x > y wall stands 0.0005 higher than the x < y one, so
                // the two orthogonal cells of every diagonal step differ and
                // the carve's choice between them is observable.
                let wall = if x > y { 0.0015 } else { 0.001 };
                let diag = 0.50 - 0.0002 * x.max(y) as f64 + wall * (x as f64 - y as f64).abs();
                let east = 0.50 - 0.0002 * x as f64 + 0.001 * (y as f64 - 16.0).abs();
                fld[y * w + x] = if x == w - 1 { 0.30 } else { diag.min(if x >= 16 { east } else { f64::INFINITY }) as f32 };
            }
        }
        let mut cells: Vec<(usize, usize)> = (1..=16).map(|k| (k, k)).collect();
        cells.extend([(17, 16), (18, 16)]);
        (fld, w, h, vec![rv1_centres(&cells)])
    }

    /// Mechanism 1: a tributary crosses a deep hole, so the floor it arrives
    /// at the confluence with is far below the trunk's there. Trunk traced
    /// (and so carved) first, exactly as `trace_river_polylines` orders them.
    fn rv1_junction_fixture() -> Rv1Fixture {
        let (w, h) = (16usize, 12usize);
        let mut fld = vec![0f32; w * h];
        for y in 0..h {
            for x in 0..w {
                let trunk = 0.60 - 0.005 * x as f64 + 0.03 * (y as f64 - 6.0).abs();
                let trib = if y < 6 { 0.56 + 0.004 * (6 - y) as f64 + 0.03 * (x as f64 - 8.0).abs() } else { f64::INFINITY };
                fld[y * w + x] = if x == w - 1 { 0.30 } else { trunk.min(trib) as f32 };
            }
        }
        fld[2 * w + 8] = 0.50; // the hole on the tributary
        let trunk: Vec<(usize, usize)> = (1..=14).map(|x| (x, 6)).collect();
        let trib: Vec<(usize, usize)> = (0..=6).map(|y| (8, y)).collect();
        (fld, w, h, vec![rv1_centres(&trunk), rv1_centres(&trib)])
    }

    /// Mechanism 3: a long trunk across a coastal plain 0.005 above sea
    /// level, falling slower than `drop`, so its accumulated floor walks under
    /// sea level well before the coast.
    fn rv1_lowland_fixture() -> Rv1Fixture {
        let (w, h) = (32usize, 9usize);
        let mut fld = vec![0f32; w * h];
        for y in 0..h {
            for x in 0..w {
                fld[y * w + x] = if x == w - 1 { 0.30 } else { (0.425 - 0.00005 * x as f64 + 0.01 * (y as f64 - 4.0).abs()) as f32 };
            }
        }
        // The last point is the sea cell itself, as a run reaching the coast
        // ends: its disc reaches back onto the land it leaves.
        let trunk: Vec<(usize, usize)> = (1..=31).map(|x| (x, 4)).collect();
        (fld, w, h, vec![rv1_centres(&trunk)])
    }

    /// Protects: RV-1 mechanism 2 (diagonal steps): the old per-run carve seals a
    /// diagonal trench; the network carve opens it by cutting one orthogonal
    /// connector per step. See [`rv1_diagonal_fixture`] for the terrain.
    #[test]
    fn carve_network_opens_every_diagonal_step() {
        // Protects: RV-1 mechanism 2: the per-run carve (positive control) seals a diagonal trench on all four sides and creates a closed depression; carve_channel_network cuts the lower of each diagonal step's two orthogonal connectors and leaves none, while leaving the centreline floor and the untouched higher connector exactly as the old carve left them.
        let (base, w, h, polys) = rv1_diagonal_fixture();
        assert!(rv1_pits(&base, w, h, RV1_SEA).is_empty(), "the uncarved valley holds no lake");

        let mut old = base.clone();
        rv1_old_carve(&mut old, w, h, &polys, 0.5);
        let old_pits = rv1_pits(&old, w, h, RV1_SEA);
        assert!(old_pits.len() >= 4, "positive control: the per-run carve seals diagonal trench cells, got {old_pits:?}");

        let mut new = base.clone();
        let carved = super::carve_channel_network(&mut new, w, h, false, false, &polys, &[0.5], &rv1_recv(w, h, &polys), None, RV1_SEA, 0.0006);
        assert!(!carved.is_empty(), "the network carve still cuts the trench");
        assert_eq!(rv1_pits(&new, w, h, RV1_SEA), Vec::<usize>::new(), "no closed depression along the carved channel");
        // The trench is as deep as the old one: the fix opens it, it does not fill it.
        let end = 16 * w + 16;
        assert_eq!(new[end], old[end], "the centreline floor itself is unchanged");
        // Each step cuts the LOWER of its two connectors -- (k, k+1) here --
        // and leaves the higher wall, (k+1, k), as it was.
        // (Steps up to (15,15); past x = 15 the east valley's own floor
        // makes the other side the lower one.)
        for k in 1..15 {
            assert_eq!(new[k * w + k + 1], base[k * w + k + 1], "higher connector ({}, {k}) untouched", k + 1);
            assert!(new[(k + 1) * w + k] < base[(k + 1) * w + k], "lower connector ({k}, {}) is cut", k + 1);
        }
    }

    /// Protects: RV-1 mechanism 1 (junctions): a tributary's floor at the confluence can
    /// be lower than the trunk's own descending floor there. See
    /// [`rv1_junction_fixture`] for the terrain.
    #[test]
    fn carve_network_floors_a_confluence_at_its_lowest_inflow() {
        // Protects: RV-1 mechanism 1: the old per-run carve (positive control) leaves the confluence cell above a tributary whose own floor arrived lower, a closed pit; carve_channel_network floors the confluence at the lowest inflow and carries that floor on down the trunk, falling drop a step.
        let (base, w, h, polys) = rv1_junction_fixture();
        let mut old = base.clone();
        rv1_old_carve(&mut old, w, h, &polys, 0.5);
        let old_pits = rv1_pits(&old, w, h, RV1_SEA);
        let junction = 6 * w + 8;
        assert!(old_pits.contains(&junction), "positive control: the tributary sinks the confluence below the trunk, got {old_pits:?}");

        let mut new = base.clone();
        super::carve_channel_network(&mut new, w, h, false, false, &polys, &[0.5, 0.5], &rv1_recv(w, h, &polys), None, RV1_SEA, 0.0006);
        assert_eq!(rv1_pits(&new, w, h, RV1_SEA), Vec::<usize>::new(), "no pit at or above the confluence");
        // The trunk below the confluence carries the tributary's floor on
        // down to the coast, falling `drop` a step.
        for x in 8..14 {
            let (a, b) = (new[6 * w + x], new[6 * w + x + 1]);
            assert!(b < a, "trunk floor must fall below the confluence: x={x} {a} -> {b}");
        }
        assert!((new[junction] as f64) < 0.5, "the confluence is cut to the tributary's floor, not the trunk's 0.56");
    }

    /// Protects: RV-1 mechanism 3 (coastal plains): the per-point drop can walk a long,
    /// gently-falling trunk's floor under sea level well inland. See
    /// [`rv1_lowland_fixture`] for the terrain.
    #[test]
    fn carve_network_never_cuts_land_below_sea_level() {
        // Protects: RV-1 mechanism 3: the old per-run carve (positive control) walks a long, gently-falling trunk's accumulated floor under sea level through real land; carve_channel_network never takes any cell -- centreline, disc or diagonal connector -- below sea + CARVE_LAND_MARGIN when the underlying terrain there is land, flattening the lower reach onto that margin instead.
        let (base, w, h, polys) = rv1_lowland_fixture();
        let mut old = base.clone();
        rv1_old_carve(&mut old, w, h, &polys, 1.2);
        let sunk = (0..w * h).filter(|&i| (base[i] as f64) >= RV1_SEA && (old[i] as f64) < RV1_SEA).count();
        assert!(sunk >= 10, "positive control: the per-run carve drowns the lowland trunk, {sunk} land cells went under");

        let mut new = base.clone();
        let carved = super::carve_channel_network(&mut new, w, h, false, false, &polys, &[1.2], &rv1_recv(w, h, &polys), None, RV1_SEA, 0.0006);
        assert!(!carved.is_empty());
        for i in 0..w * h {
            if (base[i] as f64) >= RV1_SEA {
                assert!((new[i] as f64) >= RV1_SEA, "land cell {i} carved to {} under sea level {RV1_SEA}", new[i]);
            }
        }
        // It is the margin, not an untouched cell, that holds the line: the
        // lower trunk is flattened onto sea + 1e-4.
        let mouth = 4 * w + 30;
        assert!((new[mouth] as f64 - (RV1_SEA + 1e-4)).abs() < 1e-6, "mouth floor {} is sea + 1e-4", new[mouth]);
        assert_eq!(rv1_pits(&new, w, h, RV1_SEA), Vec::<usize>::new());
    }

    /// Protects: mechanism 4: a run that stops short of its outlet. The channel ends at
    /// x = 15 (the next cell failed the channel test), and the valley carries
    /// on down to the sea uncarved. The run's own floor falls `drop` a step --
    /// faster than this valley -- so the old carve left its last reach below
    /// the receiver it drains through: a closed trench.
    #[test]
    fn carve_network_never_floors_a_run_below_its_outlet() {
        // Protects: RV-1 mechanism 4: a run whose channel mask stops short of the coast still drains, because the network carve floors its last cell at exactly its downstream receiver's own terrain rather than continuing to fall drop past where the channel mask itself ended.
        let (w, h) = (24usize, 9usize);
        let mut base = vec![0f32; w * h];
        for y in 0..h {
            for x in 0..w {
                let v = 0.50 - 0.0002 * x as f64 + 0.01 * (y as f64 - 4.0).abs();
                base[y * w + x] = if x == w - 1 { 0.30 } else { v as f32 };
            }
        }
        assert!(rv1_pits(&base, w, h, RV1_SEA).is_empty(), "the uncarved valley drains");
        let polys = vec![rv1_centres(&(1..=15).map(|x| (x, 4)).collect::<Vec<_>>())];

        let mut old = base.clone();
        rv1_old_carve(&mut old, w, h, &polys, 0.5);
        assert!(rv1_pits(&old, w, h, RV1_SEA).contains(&(4 * w + 15)), "positive control: the per-run carve dead-ends in a pit");

        let mut new = base.clone();
        super::carve_channel_network(&mut new, w, h, false, false, &polys, &[0.5], &rv1_recv(w, h, &polys), None, RV1_SEA, 0.0006);
        assert_eq!(rv1_pits(&new, w, h, RV1_SEA), Vec::<usize>::new(), "the run drains through its receiver");
        let outlet = base[4 * w + 16];
        assert_eq!(new[4 * w + 15], outlet, "the run's last cell is floored exactly at its receiver's terrain");
        assert!(new[4 * w + 8] < base[4 * w + 8], "upstream the run is still cut");
    }

    /// Protects: A run crossing a kept lake is floored at the lake's surface upstream of
    /// it, not only inside it. The valley falls 0.0002 a cell, slower than
    /// `drop`, so by the time a 40-cell run reaches a basin 0.006 deep its own
    /// floor is 0.016 under the terrain -- under the basin's bed. Cut there, the
    /// trench above the lake is a pit the lake cannot drain.
    #[test]
    fn carve_network_drains_into_a_crossed_lake_at_its_surface() {
        // Protects: a run crossing a kept lake (handed the routing surface) is floored at the lake's surface level upstream of the basin, not only inside it, so the reach above the lake is not left as its own closed pit.
        let (w, h) = (60usize, 9usize);
        let mut base = vec![0f32; w * h];
        for y in 0..h {
            for x in 0..w {
                let mut v = 0.50 - 0.0002 * x as f64 + 0.01 * (y as f64 - 4.0).abs();
                if (42..=46).contains(&x) && (3..=5).contains(&y) {
                    v -= 0.006;
                }
                base[y * w + x] = if x == w - 1 { 0.30 } else { v as f32 };
            }
        }
        let lake_before = rv1_pits(&base, w, h, RV1_SEA);
        assert!(!lake_before.is_empty(), "fixture: the basin is a lake");
        let polys = vec![rv1_centres(&(1..=57).map(|x| (x, 4)).collect::<Vec<_>>())];
        let surface = super::build_routing_surface(&base, w, h, RV1_SEA, false);

        let mut new = base.clone();
        super::carve_channel_network(&mut new, w, h, false, false, &polys, &[0.5], &rv1_recv(w, h, &polys), Some(&surface), RV1_SEA, 0.0006);
        let after = rv1_pits(&new, w, h, RV1_SEA);
        assert!(after.iter().all(|&i| (42..=46).contains(&(i % w))), "no pit outside the basin: {after:?}");
        assert!(!after.is_empty(), "the basin itself is still a lake");
        let level = surface[4 * w + 44] as f64;
        assert!(new[4 * w + 41] as f64 >= level, "the run is floored at the lake's surface just above it");
    }

    /// Protects: the same rule for the diagonal connectors: a lowland run stepping
    /// diagonally across a plain 0.003 above sea level walks its floor under
    /// sea level within a few steps, and the connector it cuts at every step
    /// is land.
    #[test]
    fn carve_network_connectors_never_cut_land_below_sea_level() {
        // Protects: the sea-level floor (CARVE_LAND_MARGIN) applies to the diagonal connector cuts too, not only the centreline: a lowland run stepping diagonally across a plain just above sea level never takes a connector cell below sea level.
        let (w, h) = (24usize, 24usize);
        let mut base = vec![0f32; w * h];
        for y in 0..h {
            for x in 0..w {
                let v = 0.423 - 0.00002 * x.max(y) as f64 + 0.002 * (x as f64 - y as f64).abs();
                base[y * w + x] = if x == w - 1 || y == h - 1 { 0.30 } else { v as f32 };
            }
        }
        let polys = vec![rv1_centres(&(1..=22).map(|k| (k, k)).collect::<Vec<_>>())];
        let mut new = base.clone();
        let carved = super::carve_channel_network(&mut new, w, h, false, false, &polys, &[0.5], &rv1_recv(w, h, &polys), None, RV1_SEA, 0.0006);
        let connectors = carved.iter().filter(|&&i| i % w != i / w).count();
        assert!(connectors >= 10, "the run cut its diagonal connectors ({connectors})");
        for i in 0..w * h {
            if (base[i] as f64) >= RV1_SEA {
                assert!((new[i] as f64) >= RV1_SEA, "land cell ({},{}) cut to {} under sea level", i % w, i / w, new[i]);
            }
        }
    }

    /// The causal order's carve of one run of order `order` everywhere, half-width `half_w`, over cells of `cell_km` that each carry
    /// `cells` of rain, on a world of 10 000 m to a unit of height.
    #[allow(clippy::too_many_arguments)]
    fn graded(fld: &mut [f32], w: usize, h: usize, poly: &[Vec<(f64, f64)>], recv: &[i32], half_w: f64, cells: f32, cell_km: f64, order: &[i16]) -> Vec<usize> {
        let flow = vec![cells; w * h];
        let grade = super::RiverGrade { order, flow: &flow, cell_km, unit_m: 10_000.0 };
        super::carve_graded_network(fld, w, h, false, false, poly, &[half_w], recv, None, RV1_SEA, &grade)
    }

    /// Protects Ruling LC item 31: a river over 40 km of level land sinks by what a river of its discharge falls, and by the same
    /// on cells of 200 m and of 100 m. The fixed fall a cell (the control) digs 1 200 m and 2 400 m there. The
    /// literals: 0.1 m3/s falls 0.44 m a km by Lacey's slope, 17.6 m in all, in a bed 0.11 m deep.
    /// MUTATION: `cell_km * 1000.0` to `100.0` in `fall`; red.
    #[test]
    fn a_river_on_level_land_falls_by_the_kilometre() {
        for (cell_km, cells) in [(0.2, 250.0), (0.1, 1000.0)] {
            let (w, h) = ((40.0 / cell_km) as usize + 3, 5usize);
            let mut base = vec![0.60f32; w * h];
            (0..h).for_each(|y| base[y * w + w - 1] = 0.30);
            let polys = vec![rv1_centres(&(1..=w - 2).map(|x| (x, 2)).collect::<Vec<_>>())];
            let recv = rv1_recv(w, h, &polys);
            let end = 2 * w + w - 2;
            let mut old = base.clone();
            super::carve_channel_network(&mut old, w, h, false, false, &polys, &[0.5], &recv, None, RV1_SEA, 0.0006);
            assert!((0.60 - f64::from(old[end])) * 10_000.0 > 1000.0, "control: the fixed fall digs a trench");
            let mut new = base.clone();
            graded(&mut new, w, h, &polys, &recv, 0.5, cells, cell_km, &vec![1; w * h]);
            let cut = (0.60 - f64::from(new[end])) * 10_000.0;
            assert!((cut - 17.7).abs() < 0.2, "cells of {cell_km} km: the bed lies {cut:.2} m under the land at the coast");
            assert!((1..w - 2).all(|x| new[2 * w + x + 1] < new[2 * w + x]), "the bed falls at every step");
        }
    }

    /// Protects the two laws at a river everyone can look up: 2 200 m3/s, the Rhine where it enters the Netherlands, falls 0.08 m a
    /// km and lies 5.9 m deep; a brook of 1 m3/s falls 0.30 m a km and lies 0.27 m deep. MUTATION: `1.0 / 6.0` to `0.5`; red.
    #[test]
    fn a_big_river_falls_less_and_lies_deeper() {
        for (q, fall, depth) in [(2200.0f32, 0.083, 5.87), (1.0, 0.299, 0.27)] {
            // A cell of 10 km carries one m3/s for each cell of rain.
            let g = super::RiverGrade { order: &[1], flow: &[q], cell_km: 10.0, unit_m: 10_000.0 };
            assert!((g.fall(0, false) * 1000.0 - fall).abs() < 0.001, "{q} m3/s falls {} m a km", g.fall(0, false) * 1000.0);
            assert!(((g.fall(0, true) / g.fall(0, false)).powi(2) - 2.0).abs() < 1e-9, "a diagonal step is longer by the square's diagonal");
            assert!((g.depth(0) * 10_000.0 - depth).abs() < 0.01, "{q} m3/s lies {} m deep", g.depth(0) * 10_000.0);
        }
    }

    /// Protects Ruling LC item 38: a river whose last step into the sea goes over a corner reaches it over four neighbours. The
    /// reference's carve (the control) leaves it behind a wall. MUTATION: drop the last `connect` of `carve_network`; red.
    #[test]
    fn a_diagonal_mouth_is_open_to_the_sea() {
        let (w, h) = (12usize, 12usize);
        // A plateau at 0.50 with the sea in its south-east corner; the valley runs along the diagonal to it.
        let mut base = vec![0.50f32; w * h];
        for (i, v) in base.iter_mut().enumerate() {
            let (x, y) = (i % w, i / w);
            if x >= 8 && y >= 8 {
                *v = 0.30;
            } else if x == y {
                *v = 0.47 - 0.004 * x as f32;
            }
        }
        let mouth = 7 * w + 7;
        // The last land cell is a held coast: above the sea, and under the lowest a carve may take land.
        base[mouth] = (RV1_SEA + 0.5 * super::CARVE_LAND_MARGIN) as f32;
        let polys = vec![rv1_centres(&(1..=7).map(|k| (k, k)).collect::<Vec<_>>())];
        let mut recv = rv1_recv(w, h, &polys);
        recv[mouth] = (8 * w + 8) as i32;
        let mut old = base.clone();
        super::carve_channel_network(&mut old, w, h, false, false, &polys, &[0.5], &recv, None, RV1_SEA, 0.0006);
        assert!(rv1_pits(&old, w, h, RV1_SEA).contains(&mouth), "control: the old carve ends behind a wall");
        let mut new = base.clone();
        graded(&mut new, w, h, &polys, &recv, 0.5, 100.0, 0.4, &vec![1; w * h]);
        assert_eq!(new[7 * w + 8].min(new[8 * w + 7]), new[mouth], "the cell beside the last step is as low as the mouth");
        assert_eq!(rv1_pits(&new, w, h, RV1_SEA), Vec::<usize>::new(), "the river reaches the sea");
        assert!((0..w * h).all(|i| f64::from(base[i]) < RV1_SEA || f64::from(new[i]) >= RV1_SEA), "and no land went under it");
    }

    /// Protects: a river that crosses a planet's seam is the river it would be anywhere else. A river that falls over corners all
    /// the way is carved in the middle of a wrapped map and again with the map turned so that it crosses the date line: the two
    /// must be each other's turn, cell for cell, by either carve, and no step of it may be shut.
    /// MUTATION: `diagonal` without its `world && dx == w - 1` arm, which leaves the step at the seam shut; red.
    #[test]
    fn a_river_across_the_seam_is_carved_like_any_other() {
        let (w, h) = (24usize, 14usize);
        // The river runs from (6, 1) to (17, 12); turned by 12 columns it crosses from column 23 to column 0 between its 6th and 7th cell.
        let at = |turn: usize| {
            let mut f = vec![0.60f32; w * h];
            let cells: Vec<(usize, usize)> = (0..12).map(|k| ((6 + k + turn) % w, 1 + k)).collect();
            for (k, &(x, y)) in cells.iter().enumerate() {
                f[y * w + x] = 0.55 - 0.004 * k as f32;
            }
            // The sea it falls to, east of its last cell.
            f[12 * w + (18 + turn) % w] = 0.30;
            let polys = vec![rv1_centres(&cells)];
            let recv = rv1_recv(w, h, &polys);
            let (mut old, mut new) = (f.clone(), f);
            super::carve_channel_network(&mut old, w, h, true, false, &polys, &[0.5], &recv, None, RV1_SEA, 0.0006);
            let flow = vec![100.0f32; w * h];
            let grade = super::RiverGrade { order: &vec![1; w * h], flow: &flow, cell_km: 0.4, unit_m: 10_000.0 };
            super::carve_graded_network(&mut new, w, h, true, false, &polys, &[0.5], &recv, None, RV1_SEA, &grade);
            [old, new]
        };
        for (plain, turned) in at(0).into_iter().zip(at(12)) {
            for (i, v) in plain.iter().enumerate() {
                let j = i / w * w + (i % w + 12) % w;
                assert_eq!(v.to_bits(), turned[j].to_bits(), "cell ({}, {})", i % w, i / w);
            }
            // (23, 6) to (0, 7): the lower of the two cells beside the step lies no higher than the bed it comes from.
            assert!(turned[6 * w].min(turned[7 * w + 23]) <= turned[6 * w + 23], "the step across the seam is shut");
        }
    }

    /// Protects: the reference's cap on a valley's width (`carveRiverValleys`, HTML lines 8761-8789: `Math.min(4, ..)`): an
    /// order-8 river has a valley of 4 units, not 4.3, and every greater one the same. MUTATION: the cap at 8; red.
    #[test]
    fn an_order_8_river_has_the_widest_valley() {
        for (order, want) in [(1, 0.8), (7, 3.8), (8, 4.0), (12, 4.0)] {
            assert!((super::valley_half_width(order) - want).abs() < 1e-12, "order {order}: {}", super::valley_half_width(order));
        }
    }

    /// Protects: a valley is as wide as its river is there. Order 1 upstream and 5 at the mouth, half-widths 1.6 and 5.6 cells: a bank
    /// four cells off is cut beside the mouth and left beside the brook. MUTATION: `taper` answers 1; red.
    #[test]
    fn a_valley_widens_with_its_river() {
        let (w, h) = (60usize, 15usize);
        let ground = |i: usize| {
            let (x, y) = (i % w, i / w);
            if x == w - 1 { 0.30 } else { (0.60 - 0.002 * x as f64 + 0.01 * (y as f64 - 7.0).abs()) as f32 }
        };
        let base: Vec<f32> = (0..w * h).map(ground).collect();
        let order: Vec<i16> = (0..w * h).map(|i| if i % w < 30 { 1 } else { 5 }).collect();
        let polys = vec![rv1_centres(&(1..=w - 2).map(|x| (x, 7)).collect::<Vec<_>>())];
        let mut new = base.clone();
        graded(&mut new, w, h, &polys, &rv1_recv(w, h, &polys), 5.6, 1000.0, 0.2, &order);
        assert_eq!(new[11 * w + 10], base[11 * w + 10], "a bank four cells from the brook");
        assert!(new[11 * w + 50] < base[11 * w + 50], "a bank four cells from the river");
    }

    #[test]
    fn a_valley_beside_the_date_line_has_both_sides() {
        // Protects (LC-32): on a planet a wide river that runs down beside the date line cuts the same valley, with the same bed, as
        // the same river inland, moved along bit for bit, under both rules of the carve. The control: without `disc_wraps` the ground
        // on the far side stays uncut and the step to it is a cliff. MUTATION: `at.rem_euclid(w as i64)` read with `disc_wraps` as
        // `false` in either wrapper.
        let (w, h) = (48usize, 40usize);
        let ground: Vec<f32> = (0..w * h).map(|i| 0.9 - 0.005 * (i / w) as f32).collect();
        let moved = |v: &[f32]| -> Vec<f32> { (0..w * h).map(|i| v[i / w * w + (i % w + 24) % w]).collect() };
        let carve = |x: usize, wraps: bool, graded: bool| {
            let run: Vec<(f64, f64)> = (2..h - 2).map(|y| (x as f64 + 0.5, y as f64 + 0.5)).collect();
            let polys = [run];
            let recv = rv1_recv(w, h, &polys);
            let mut f = ground.clone();
            if graded {
                // A big river: discharge 5e4 cells on 1 km cells, order 5 all along.
                let (order, flow) = (vec![5i16; w * h], vec![5e4f32; w * h]);
                let grade = super::RiverGrade { order: &order, flow: &flow, cell_km: 1.0, unit_m: 9000.0 };
                super::carve_graded_network(&mut f, w, h, true, wraps, &polys, &[5.0], &recv, None, RV1_SEA, &grade);
            } else {
                super::carve_channel_network(&mut f, w, h, true, wraps, &polys, &[5.0], &recv, None, RV1_SEA, 0.004);
            }
            f
        };
        for graded in [false, true] {
            let (line, inland, old) = (carve(1, true, graded), carve(25, true, graded), carve(1, false, graded));
            assert!(line == moved(&inland), "graded {graded}");
            assert!((0..h).any(|y| line[y * w + w - 1] < ground[y * w + w - 1]), "graded {graded}: the far side is cut");
            assert!((0..h).all(|y| old[y * w + w - 1] == ground[y * w + w - 1]), "graded {graded}: the control");
        }
    }

    /// Protects: real lakes survive: a run routed THROUGH a depression (integrated
    /// drainage) leaves it standing when handed the routing surface, and
    /// trenches through its rim -- the old behaviour -- without one.
    #[test]
    fn carve_network_keeps_a_lake_the_run_crosses() {
        // Protects: a real lake a run is routed through (handed the routing surface) survives the carve, while the same run without the surface trenches through the rim -- and a wide disc costs the lake only its shallowest margin cells, never its outlet.
        let (w, h) = (24usize, 9usize);
        let mut base = vec![0f32; w * h];
        for y in 0..h {
            for x in 0..w {
                let mut v = 0.60 - 0.004 * x as f64 + 0.03 * (y as f64 - 4.0).abs();
                if (8..=12).contains(&x) && (3..=5).contains(&y) {
                    v -= 0.05; // a basin 0.05 deep on the valley floor
                }
                base[y * w + x] = if x == w - 1 { 0.30 } else { v as f32 };
            }
        }
        let polys = vec![rv1_centres(&(1..=22).map(|x| (x, 4)).collect::<Vec<_>>())];
        let lake_before = rv1_pits(&base, w, h, RV1_SEA).len();
        assert!(lake_before >= 10, "fixture: the basin is a lake before any carve ({lake_before} cells)");

        let surface = super::build_routing_surface(&base, w, h, RV1_SEA, false);
        let mut kept = base.clone();
        super::carve_channel_network(&mut kept, w, h, false, false, &polys, &[0.8], &rv1_recv(w, h, &polys), Some(&surface), RV1_SEA, 0.0006);
        let lake_after = rv1_pits(&kept, w, h, RV1_SEA).len();
        assert!(lake_after >= lake_before - 1, "the crossed lake survives: {lake_before} -> {lake_after} cells");

        // No disc is cut from a point on the lake: at half-width 2.5, (10,2)
        // and (10,6) are shore cells only the lake's own points reach. (That
        // wide a disc does cut into the outlet from the points just below it,
        // lowering the spill a little: measured here, 11 lake cells -> 9. The
        // lake stays; its shallowest margin does not.)
        let mut wide = base.clone();
        super::carve_channel_network(&mut wide, w, h, false, false, &polys, &[2.5], &rv1_recv(w, h, &polys), Some(&surface), RV1_SEA, 0.0006);
        for &(x, y) in &[(10usize, 2usize), (10, 6)] {
            assert_eq!(wide[y * w + x], base[y * w + x], "shore ({x},{y}) beside the lake is not cut");
        }
        assert_eq!(rv1_pits(&wide, w, h, RV1_SEA).len(), 9, "the wide disc costs the lake its two shallowest cells, no more");

        let mut drained = base.clone();
        super::carve_channel_network(&mut drained, w, h, false, false, &polys, &[0.8], &rv1_recv(w, h, &polys), None, RV1_SEA, 0.0006);
        assert!(rv1_pits(&drained, w, h, RV1_SEA).len() < lake_before / 2, "without the surface the run trenches the rim");
    }

    /// Protects: the channel-width law, bit-for-bit against reference lines 4532-4537 —
    /// the pin `slope_hypot_divergence_is_measured_not_assumed` never was.
    ///
    /// The fixture's gradient is one of the 33 475-in-160 000 `f32` height
    /// pairs whose central differences make V8's `Math.hypot` and
    /// `f64::hypot` disagree, and `width_k = 4` (200 km) keeps the result off
    /// both clamps, so the disagreement survives into `half_w` instead of
    /// being clamped or rounded away. Three `assert_ne!`s state what the
    /// fixture discriminates rather than leaving it to be assumed:
    ///
    /// - `f64::hypot` in `slope_fac` — the revert that scored green before,
    /// - `5.0` → `6.0` in `slope_fac` — a survived mutant,
    /// - `mag`'s `0.05` inside `channel_lmax` — reached through `mag²`.
    #[test]
    fn channel_disc_width_law_is_bit_exact_against_the_reference() {
        // Protects: channel_disc's width law is bit-for-bit against the reference's own formula on a gradient chosen to split V8's Math.hypot from f64::hypot, with explicit mutants (f64::hypot, slope_fac's 5.0, channel_lmax's 0.05) each proven to move the result -- so this pins the exact bits, not merely close enough.
        use cartalith_jsmath::{js_hypot, js_min};

        let (w, h) = (64usize, 64usize);
        let n = w * h;
        let (cx, cy) = (32usize, 32usize);
        let i = cy * w + cx;

        let mut fld = vec![0.5f32; n];
        fld[cy * w + cx + 1] = 0.50003; // gx = 1.4990568161010742e-5
        fld[(cy + 1) * w + cx] = 0.50019; // gy = 9.500980377197266e-5
        let mut flow = vec![0f32; n];
        flow[i] = 1500.0;
        let mut order = vec![1i16; n];
        order[i] = 3;
        let (thresh, width_k) = (100.0f64, 4.0f64);
        let lmax = super::channel_lmax(n);

        let d = super::channel_disc(&fld, &flow, &order, w, h, false, thresh, width_k, lmax, i)
            .expect("a positive-flow cell must produce a disc");

        // Reference 4534/4532, transcribed: central differences, then `mag`.
        let gx = (fld[cy * w + cx + 1] as f64 - fld[cy * w + cx - 1] as f64) * 0.5;
        let gy = (fld[(cy + 1) * w + cx] as f64 - fld[(cy - 1) * w + cx] as f64) * 0.5;
        let mag = js_min(1.0, (1500.0f64 / thresh).ln() / lmax);
        assert!(mag > 0.0 && mag < 1.0, "the fixture must reach the interior of `mag`, got {mag}");

        // Reference 4535/4536, in the reference's own operation order.
        let law = |k: f64, hyp: f64| {
            (0.6 + 3.0 * mag * mag + 0.45 * (3.0 - 1.0)) * (1.0 / (1.0 + k * hyp * w as f64)) * width_k
        };
        let (js, rs) = (js_hypot(gx, gy), gx.hypot(gy));
        assert_ne!(js.to_bits(), rs.to_bits(), "the fixture gradient must actually split the two hypots");

        let expect = law(5.0, js);
        assert!(expect > 0.5 && expect < 9.0 * width_k, "the fixture must sit off both clamps, got {expect}");
        assert_eq!(
            d.half_w.to_bits(),
            expect.to_bits(),
            "half_w must be (0.6+3*mag^2+0.45*(o-1))*slope_fac*width_k with V8's hypot"
        );

        assert_ne!(d.half_w.to_bits(), law(5.0, rs).to_bits(), "f64::hypot in slope_fac would change half_w");
        assert_ne!(d.half_w.to_bits(), law(6.0, js).to_bits(), "slope_fac's 5.0 is load-bearing");
        let wrong_lmax = js_min(1.0, (1500.0f64 / thresh).ln() / (0.06 * n as f64).ln());
        assert_ne!(
            d.half_w.to_bits(),
            ((0.6 + 3.0 * wrong_lmax * wrong_lmax + 0.9) * (1.0 / (1.0 + 5.0 * js * w as f64)) * width_k).to_bits(),
            "channel_lmax's 0.05 reaches half_w through mag^2"
        );
    }

    /// Protects: `if(halfW<0.5)halfW=0.5` (reference line 4536) — the floor, and the
    /// fact that it is **not** scaled by `width_k`, which is what keeps a
    /// world-scale map's rivers one cell wide.
    ///
    /// Reaching it needs the unclamped value to land *between* the real floor
    /// and the mutant's: `mag == 0` (flow exactly at `thresh`) and order 1
    /// give the bare `0.6`, and a 0.001 gradient at `w = 64` damps that to
    /// ~0.4545 — inside `(0.4, 0.5)`. A 0.4 floor would leave it unclamped.
    ///
    /// This fixture is deliberately separate from the width-law test above:
    /// here `slope_fac`'s own constant is *not* observable, because 6.0 would
    /// give ~0.4335 and clamp to the same 0.5.
    #[test]
    fn the_channel_half_width_floor_is_the_references_own_half_cell() {
        // Protects: the reference's if(halfW<0.5)halfW=0.5 floor fires on a fixture chosen to land strictly between the real floor and a plausible wrong one, and the floor is unscaled by width_k -- which is what keeps a world-scale river one cell wide.
        let (w, h) = (64usize, 64usize);
        let n = w * h;
        let (cx, cy) = (32usize, 32usize);
        let i = cy * w + cx;

        // A pure x-ramp of 0.001 per cell: gx = 0.001, gy = 0.
        let mut fld = vec![0f32; n];
        for y in 0..h {
            for x in 0..w {
                fld[y * w + x] = 0.5 + 0.001 * x as f32;
            }
        }
        let mut flow = vec![0f32; n];
        let thresh = 100.0f64;
        flow[i] = 100.0; // f/thresh == 1 exactly, so mag == 0 and 3*mag^2 vanishes
        let order = vec![1i16; n];
        let lmax = super::channel_lmax(n);

        let d = super::channel_disc(&fld, &flow, &order, w, h, false, thresh, 1.0, lmax, i)
            .expect("a positive-flow cell must produce a disc");
        assert_eq!(d.mag, 0.0, "the fixture must sit exactly on `thresh`");

        let gx = (fld[cy * w + cx + 1] as f64 - fld[cy * w + cx - 1] as f64) * 0.5;
        let unclamped = 0.6 * (1.0 / (1.0 + 5.0 * cartalith_jsmath::js_hypot(gx, 0.0) * w as f64)) * 1.0;
        assert!(
            unclamped > 0.4 && unclamped < 0.5,
            "the fixture must land between the mutant floor and the real one, got {unclamped}"
        );
        assert_eq!(d.half_w.to_bits(), 0.5f64.to_bits(), "the floor is half a cell, unscaled by width_k");

        // And the floor really is unscaled: the same cell at 800 km
        // (`width_k = 1`) and at a hypothetical narrower width_k both bottom
        // out at 0.5 rather than at `0.5*width_k`.
        let narrow = super::channel_disc(&fld, &flow, &order, w, h, false, thresh, 0.5, lmax, i).unwrap();
        assert_eq!(narrow.half_w.to_bits(), 0.5f64.to_bits());
    }

    /// Protects: `lmax = Math.log(W*H*0.05)` (reference line 4495). Every channel cell's
    /// `mag` is divided by this, so the coefficient sets both `amp` and — through
    /// `mag²` — `half_w`.
    ///
    /// The expected side writes `0.05 * n` rather than `n * 0.05` so that a
    /// literal-replace mutation of the function's own text stays unique in the
    /// file; `f64` multiplication is commutative to the bit, so nothing moved.
    #[test]
    fn channel_lmax_is_the_log_of_five_percent_of_the_grid() {
        // Protects: channel_lmax's 0.05 coefficient, pinned against a literal at three grid sizes and against a 0.06 mutant, plus one worked numeric value so the two assertions cannot drift together undetected.
        for &(w, h) in &[(64usize, 64usize), (384, 288), (2048, 2048)] {
            let n = w * h;
            assert_eq!(
                super::channel_lmax(n).to_bits(),
                (0.05f64 * n as f64).ln().to_bits(),
                "{w}x{h}"
            );
            assert_ne!(
                super::channel_lmax(n).to_bits(),
                (0.06f64 * n as f64).ln().to_bits(),
                "{w}x{h}: the coefficient is 0.05, not 0.06"
            );
        }
        // A stated value, so the assertions above cannot both drift together:
        // ln(4096*0.05) = ln(204.8).
        assert!(
            (super::channel_lmax(4096) - 5.322_033_893_165_353).abs() < 1e-12,
            "64x64 gives lmax = ln(204.8), got {}",
            super::channel_lmax(4096)
        );
    }

    // ---- integrated drainage: `build_routing_surface` (§6g) ------------------

    /// Deterministic noisy terrain, heights in `[0.3, 0.9)`.
    fn lcg_field(w: usize, h: usize, seed: u64) -> Vec<f32> {
        let mut s = seed;
        (0..w * h)
            .map(|_| {
                s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                0.3 + 0.6 * ((s >> 40) as f32 / (1u64 << 24) as f32)
            })
            .collect()
    }

    /// [`build_routing_surface`]'s own seed predicate, re-stated here so a test
    /// can check where a chain of receivers is *supposed* to end without
    /// reaching into that function's private state.
    fn is_seed(field: &[f32], w: usize, h: usize, i: usize, sea: f64, world: bool) -> bool {
        let (x, y) = (i % w, i / w);
        (field[i] as f64) < sea || y == 0 || y + 1 == h || (!world && (x == 0 || x + 1 == w))
    }

    /// A 5x5 bowl with one low outlet on the top edge: the raw field holds the
    /// whole interior in a pit at the centre, the routed surface sends it out.
    fn bowl() -> Vec<f32> {
        let mut f = vec![0.9f32; 25];
        f[2] = 0.3; // (2,0): the outlet, an edge seed
        for y in 1..4 {
            for x in 1..4 {
                f[y * 5 + x] = 0.5;
            }
        }
        f[12] = 0.2; // (2,2): the pit
        f
    }

    /// Protects: the epsilon tilt itself: a pit is raised one f32 ULP above the ring cell
    /// it is first reached from, never to a flat and never by a real-valued step,
    /// and every seed and every cell outside the depression is untouched.
    #[test]
    fn routing_surface_fills_a_pit_with_a_strict_tilt() {
        // Protects: build_routing_surface's epsilon tilt: the interior pit is raised to exactly one f32 ULP above the ring cell it is first reached from (never to a flat, and never by a real-valued epsilon), every seed and every cell outside the depression is left bit-identical, and the routed surface's interior is no longer a pit where the raw field's was.
        let f = bowl();
        let s = super::build_routing_surface(&f, 5, 5, 0.0, false);
        // The pit is raised to exactly one f32 step above the 0.5 ring cell it
        // is first reached from -- not to 0.5 (a flat, which would still stop
        // the water), and not by a real-valued epsilon.
        assert_eq!(s[12], 0.5f32.next_up(), "pit must sit one ULP above the ring");
        assert!(s[12] > 0.5, "a fill without the tilt is not a fix");
        // Every seed, and every cell not in the depression, is bit-identical.
        for i in 0..25 {
            if is_seed(&f, 5, 5, i, 0.0, false) {
                assert_eq!(s[i].to_bits(), f[i].to_bits(), "seed {i} moved");
            }
            assert!(s[i] >= f[i], "cell {i} was lowered");
        }
        // Raw: the centre is a pit. Routed: nothing interior is.
        assert_eq!(super::flow_receivers(&f, 5, 5, false)[12], -1);
        let r = super::flow_receivers(&s, 5, 5, false);
        for y in 1..4 {
            for x in 1..4 {
                assert!(r[y * 5 + x] >= 0, "interior ({x},{y}) is still a pit on the routed surface");
            }
        }
    }

    /// Protects: `integrate = false` is `compute_flow` bit for bit; `integrate = true`
    /// carries a filled pit's whole catchment out to the routing surface's edge
    /// outlet instead of stopping at the pit.
    #[test]
    fn routed_flow_carries_the_pits_catchment_to_the_outlet() {
        // Protects: with integrate = false, compute_flow_routed is compute_flow itself bit for bit; with it on, a pit's whole accumulated catchment reaches the routing surface's edge outlet instead of stopping at the pit.
        let f = bowl();
        let raw = super::compute_flow_routed(5, 5, &f, None, false, false, 0.0, false);
        let routed = super::compute_flow_routed(5, 5, &f, None, false, false, 0.0, true);
        // `integrate = false` is `compute_flow` itself, bit for bit.
        assert_eq!(raw, super::compute_flow(5, 5, &f, None, false, false));
        // Raw: the pit keeps its own cell, the eight ring cells and the
        // thirteen rim cells that drain inward over them.
        assert_eq!(raw[12], 22.0);
        // Routed: all of it arrives at the edge outlet instead.
        assert_eq!(routed[2] - raw[2], raw[12]);
    }

    /// Protects: A field with no depression anywhere returns bit-identical to the input --
    /// the fill must not perturb terrain it had no reason to touch.
    #[test]
    fn routing_surface_is_identity_where_nothing_is_enclosed() {
        // Protects: a field with no depression at all (a monotone ramp to a real edge) returns bit-identical to the input -- the routing surface must not perturb terrain that needed no fill.
        // A monotone ramp down to the y = 0 edge has no depression anywhere.
        let (w, h) = (9, 7);
        let f: Vec<f32> = (0..w * h).map(|i| 0.4 + 0.05 * (i / w) as f32 + 0.001 * (i % w) as f32).collect();
        let s = super::build_routing_surface(&f, w, h, 0.0, false);
        assert!(s.iter().zip(&f).all(|(a, b)| a.to_bits() == b.to_bits()));
    }

    /// Protects: A below-sea-level cell is already an outlet by the seed rule; nothing
    /// around it is filled and the surface is the field, bit for bit.
    #[test]
    fn sub_sea_cells_are_outlets_and_keep_their_height() {
        // Protects: a below-sea-level cell is already an outlet by the seed rule (field < sea), so nothing around it is filled and the surface is the field, bit for bit.
        // The bowl again, but its pit is below sea level: it IS the sea, so
        // nothing is filled and the surface is the field.
        let f = bowl();
        let s = super::build_routing_surface(&f, 5, 5, 0.25, false);
        assert!(s.iter().zip(&f).all(|(a, b)| a.to_bits() == b.to_bits()));
    }

    /// Protects: the `x`-wrap rule: a low `x = 0` cell is a kept edge outlet unwrapped and
    /// must be filled over like interior ground once the world wraps; the `y`
    /// edge is unaffected either way, matching `d8_receiver`'s own asymmetry.
    #[test]
    fn a_wrapped_world_has_no_east_west_outlet() {
        // Protects: the x-wrap rule: a low cell on the x = 0 column is a kept edge outlet when unwrapped and must be filled over like any interior cell once the world wraps, while a y-edge outlet is unaffected either way -- matching d8_receiver's own x wraps, y never does rule.
        // An 8x5 plateau with its only real outlet on the top edge, and a low
        // cell on the x = 0 column. Unwrapped, that column is a map edge -- an
        // outlet that keeps its height. Wrapped, it is interior ground and must
        // be filled over the plateau.
        let (w, h) = (8, 5);
        let mut f = vec![0.8f32; w * h];
        f[5] = 0.1; // (5,0)
        f[2 * w] = 0.2; // (0,2)
        let flat = super::build_routing_surface(&f, w, h, 0.0, false);
        assert_eq!(flat[2 * w], 0.2, "unwrapped: x = 0 is an edge seed");
        let wrapped = super::build_routing_surface(&f, w, h, 0.0, true);
        assert!(wrapped[2 * w] > 0.8, "wrapped: x = 0 is interior and must be filled, got {}", wrapped[2 * w]);
        assert_eq!(wrapped[5], 0.1, "the y edge is still an outlet under wrap");
    }

    /// Protects: on generated terrain, in every wrap/sea-level combination: every cell's
    /// receiver chain on the routed surface strictly descends and terminates at
    /// a genuine seed, never a cycle or an interior pit.
    #[test]
    fn every_cell_drains_to_a_seed_on_the_routed_surface() {
        // Protects: on generated (not hand-built) terrain, in both wrapped and unwrapped, sea-level-zero and non-zero regimes: every cell's receiver chain on the routed surface strictly descends and terminates at a genuine seed, never at a cycle or an interior pit -- section 6g's own required verification (do not verify this with a flow ratio), walked here to its terminus for real fixtures.
        for &(w, h, world, sea) in &[(40usize, 30usize, false, 0.0f64), (40, 30, true, 0.0), (33, 21, false, 0.45), (33, 21, true, 0.45)] {
            let f = lcg_field(w, h, 0xC0FFEE ^ w as u64 ^ (world as u64) << 8);
            let raw_pits = super::flow_receivers(&f, w, h, world)
                .iter()
                .enumerate()
                .filter(|&(i, &r)| r < 0 && !is_seed(&f, w, h, i, sea, world))
                .count();
            assert!(raw_pits > 0, "fixture must contain interior pits to be a test ({w}x{h} world={world})");
            let s = super::build_routing_surface(&f, w, h, sea, world);
            let r = super::flow_receivers(&s, w, h, world);
            for start in 0..w * h {
                let mut i = start;
                let mut steps = 0;
                while r[i] >= 0 {
                    assert!(s[r[i] as usize] < s[i], "receiver must be strictly lower");
                    i = r[i] as usize;
                    steps += 1;
                    assert!(steps <= w * h, "cycle");
                }
                assert!(
                    is_seed(&f, w, h, i, sea, world),
                    "cell {start} ends in a non-seed pit at {i} ({w}x{h} world={world} sea={sea})"
                );
            }
        }
    }

    // ---- the basin-routing tilt: `FillTilt::Floor` (2026-11-13) -------------

    /// `cells` steps of `next_up` above `v`: the expected value written out
    /// independently of `next_up_by`.
    fn ulps_above(v: f32, cells: u32) -> f32 {
        f32::from_bits(v.to_bits() + cells)
    }

    /// Protects: the Floor tilt keeps every promise the Breadth tilt makes, on the same
    /// generated fixtures: every cell's receiver chain strictly descends to a
    /// genuine seed, no cell is lowered, and a field with no depression comes
    /// back bit-identical.
    #[test]
    fn the_floor_tilt_drains_every_cell_to_a_seed_and_never_lowers() {
        // Protects: build_routing_surface_with(.., FillTilt::Floor)'s must-nevers -- in wrapped and unwrapped, sea-level-zero and non-zero worlds, every cell's D8 receiver chain on the Floor surface strictly descends and ends at a genuine seed (no cycle, no interior pit), no cell ends below its terrain, and a depression-free ramp is returned bit for bit.
        for &(w, h, world, sea) in &[(40usize, 30usize, false, 0.0f64), (40, 30, true, 0.0), (33, 21, false, 0.45), (33, 21, true, 0.45)] {
            let f = lcg_field(w, h, 0xC0FFEE ^ w as u64 ^ (world as u64) << 8);
            let s = super::build_routing_surface_with(&f, w, h, sea, world, super::FillTilt::Floor);
            let breadth = super::build_routing_surface(&f, w, h, sea, world);
            assert_ne!(s, breadth, "the fixture must have a depression the two tilts fill differently ({w}x{h} world={world})");
            let r = super::flow_receivers(&s, w, h, world);
            for start in 0..w * h {
                assert!(s[start] >= f[start], "cell {start} was lowered");
                let mut i = start;
                let mut steps = 0;
                while r[i] >= 0 {
                    assert!(s[r[i] as usize] < s[i], "receiver must be strictly lower");
                    i = r[i] as usize;
                    steps += 1;
                    assert!(steps <= w * h, "cycle");
                }
                assert!(is_seed(&f, w, h, i, sea, world), "cell {start} ends in a non-seed pit at {i} ({w}x{h} world={world} sea={sea})");
            }
        }
        let (w, h) = (9, 7);
        let ramp: Vec<f32> = (0..w * h).map(|i| 0.4 + 0.05 * (i / w) as f32 + 0.001 * (i % w) as f32).collect();
        let s = super::build_routing_surface_with(&ramp, w, h, 0.0, false, super::FillTilt::Floor);
        assert!(s.iter().zip(&ramp).all(|(a, b)| a.to_bits() == b.to_bits()), "a field with nothing enclosed must come back unchanged");
    }

    /// Protects: **The Floor tilt's stated limit** (verifier finding, 2026-11-13): its
    /// larger rise can top a saddle that the breadth-first fill leaves alone,
    /// and then the basin behind the saddle drains out through this one's
    /// spill. Both tilts still drain every cell; they differ in WHERE.
    #[test]
    fn the_floor_tilt_can_capture_a_basin_behind_a_saddle_within_its_rise() {
        // Protects: the corrected claim in `build_routing_surface_with`'s doc and `FillTilt::Floor`'s -- the two tilts do NOT always fill the same depressions to the same spill. The verifier's 123 x 5 corridor: basin A (floor 0.49, 59 cells) spills at 0.5 toward x = 0; a saddle 1e-5 above that spill; basin B (floor 0.49) has its own spill 5e-6 above A's, toward x = 122. Breadth rises 59 ULPs across A (3.5e-6 < 1e-5): the saddle stays open ground and B leaves by its own spill. Floor rises 5 ULPs a cell (1.76e-5 > 1e-5): the saddle is raised into A's fill and B leaves by A's spill. If a change makes Floor stop capturing here, the doc's limit is stale: update it with this test.
        let (w, h) = (123usize, 5usize);
        let s = 0.5f32;
        let mut f = vec![1.0f32; w * h];
        let row = 2 * w;
        f[row] = 0.4;
        f[row + 1] = s;
        for x in 2..=60 {
            f[row + x] = 0.49;
        }
        f[row + 61] = s + 1e-5;
        for x in 62..=120 {
            f[row + x] = 0.49;
        }
        f[row + 121] = s + 5e-6;
        f[row + 122] = 0.4;
        // The column a D8 path from `start` leaves the corridor by (x = 0 or x = 122).
        let exit = |surf: &[f32], start: usize| -> usize {
            let r = super::flow_receivers(surf, w, h, false);
            let mut i = start;
            while r[i] >= 0 && i % w != 0 && i % w != w - 1 {
                i = r[i] as usize;
            }
            i % w
        };
        let b = super::build_routing_surface_with(&f, w, h, 0.0, false, super::FillTilt::Breadth);
        let fl = super::build_routing_surface_with(&f, w, h, 0.0, false, super::FillTilt::Floor);
        assert_eq!((exit(&b, row + 30), exit(&b, row + 90)), (0, 122), "Breadth: A leaves west, B by its own spill east");
        assert_eq!(b[row + 61], f[row + 61], "Breadth leaves the saddle at its terrain");
        assert_eq!((exit(&fl, row + 30), exit(&fl, row + 90)), (0, 0), "Floor: B is captured over the saddle and leaves west");
        assert!(fl[row + 61] > f[row + 61], "Floor raises the saddle into A's fill");
        // The rises, worked by hand: 59 cells at 1 ULP (5.96e-8 each at 0.5) and at 5 ULPs.
        assert!((b[row + 60] - s - 59.0 * 5.960_464_5e-8).abs() < 1e-9, "Breadth's rise at A's far end: {}", b[row + 60] - s);
        assert!((fl[row + 60] - s - 295.0 * 5.960_464_5e-8).abs() < 1e-9, "Floor's rise at A's far end: {}", fl[row + 60] - s);
    }

    /// Protects: the Floor tilt's steps, by literal: a cell reached orthogonally sits
    /// exactly 5 ULPs above the cell that reached it, one reached diagonally 7.
    #[test]
    fn the_floor_tilt_raises_five_ulps_orthogonally_and_seven_diagonally() {
        // Protects: FLOOR_TILT_ORTH_ULPS = 5 and FLOOR_TILT_DIAG_ULPS = 7 (Borgefors' 5-7 chamfer) as LITERALS, and the diagonal test that picks between them: in a corridor whose fill order is forced, the first pit cell is reached orthogonally from the open cell at 0.5 (5 ULPs) and the next orthogonally from it (10), while a pit cell whose only unclosed reacher is diagonal sits 7 ULPs above it.
        assert_eq!((super::FLOOR_TILT_ORTH_ULPS, super::FLOOR_TILT_DIAG_ULPS), (5, 7));
        // 5 x 3: the y = 0 and y = 2 rows are edge seeds at 0.9, (0,1) is the
        // outlet seed at 0.3; (1,1) is open ground at 0.5 and (2,1), (3,1) a
        // pit at 0.4 behind it.
        let (w, h) = (5usize, 3usize);
        let mut f = vec![0.9f32; w * h];
        f[w] = 0.3;
        f[w + 1] = 0.5;
        f[w + 2] = 0.4;
        f[w + 3] = 0.4;
        let s = super::build_routing_surface_with(&f, w, h, 0.0, false, super::FillTilt::Floor);
        assert_eq!(s[w + 1], 0.5, "open ground keeps its height");
        assert_eq!(s[w + 2], ulps_above(0.5, 5), "reached orthogonally from (1,1)");
        assert_eq!(s[w + 3], ulps_above(0.5, 10), "reached orthogonally from (2,1)");
        // The same corridor bent by one diagonal step: (3,2) is reached only
        // from (2,1), diagonally (its other neighbours are seeds or closed
        // later). 5 x 4, rows 0 and 3 seeds.
        let (w, h) = (5usize, 4usize);
        let mut f = vec![0.9f32; w * h];
        f[w] = 0.3; // (0,1) outlet
        f[w + 1] = 0.5; // (1,1) open
        f[w + 2] = 0.4; // (2,1) pit
        f[2 * w + 3] = 0.4; // (3,2) pit, diagonal from (2,1)
        let s = super::build_routing_surface_with(&f, w, h, 0.0, false, super::FillTilt::Floor);
        assert_eq!(s[w + 2], ulps_above(0.5, 5));
        assert_eq!(s[2 * w + 3], ulps_above(0.5, 12), "5 to (2,1), then 7 diagonally to (3,2)");
        // Breadth on the first corridor is one ULP a step (its own literals).
        let (w, h) = (5usize, 3usize);
        let mut f = vec![0.9f32; w * h];
        f[w] = 0.3;
        f[w + 1] = 0.5;
        f[w + 2] = 0.4;
        f[w + 3] = 0.4;
        let b = super::build_routing_surface(&f, w, h, 0.0, false);
        assert_eq!((b[w + 2], b[w + 3]), (ulps_above(0.5, 1), ulps_above(0.5, 2)));
    }

    /// Protects: A basin whose floor lies far from its spill: the Breadth tilt sends the
    /// far side's water straight at the spill, past the floor; the Floor tilt
    /// sends it down to the floor first.
    #[test]
    fn the_floor_tilt_sends_a_basins_water_to_its_floor_before_the_spill() {
        // Protects: the point of FillTilt::Floor -- its pit queue is ordered by the TERRAIN height, so the fill runs from the spill down to the basin's floor and spreads up from there, and the D8 path from the basin's far side passes the floor (within one cell) before leaving by the spill; on the same basin the Breadth tilt's path never comes within three cells of the floor (a shortest grid path to the spill). Keying the Floor queue by the raised height instead of the terrain makes the first half fail.
        let (w, h) = (44usize, 34usize);
        let (fx, fy) = (30i64, 20i64); // the basin floor
        let mut f = vec![0.9f32; w * h];
        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let d = (((x as i64 - fx).pow(2) + (y as i64 - fy).pow(2)) as f64).sqrt();
                f[y * w + x] = (0.5 + 0.002 * d) as f32;
            }
        }
        f[5] = 0.3; // (5,0): the outlet on the top edge
        let floor = fy as usize * w + fx as usize;
        let far = 27 * w + 30; // (30,27), on the floor's far side from the spill
        let path = |s: &[f32]| -> Vec<usize> {
            let r = super::flow_receivers(s, w, h, false);
            let mut out = vec![far];
            let mut i = far;
            while r[i] >= 0 {
                i = r[i] as usize;
                out.push(i);
            }
            out
        };
        let nearest = |p: &[usize]| -> i64 {
            p.iter().map(|&i| ((i % w) as i64 - fx).abs().max(((i / w) as i64 - fy).abs())).min().unwrap()
        };
        let floor_path = path(&super::build_routing_surface_with(&f, w, h, 0.0, false, super::FillTilt::Floor));
        let breadth_path = path(&super::build_routing_surface(&f, w, h, 0.0, false));
        assert_eq!(*floor_path.last().unwrap(), 5, "the Floor path leaves by the outlet");
        assert_eq!(*breadth_path.last().unwrap(), 5, "the Breadth path leaves by the outlet");
        assert!(floor_path.len() > 2 && breadth_path.len() > 2, "both paths must cross the basin to be a test");
        assert!(nearest(&floor_path) <= 1, "Floor: the far side's water must pass the floor, came within {} cells", nearest(&floor_path));
        assert!(nearest(&breadth_path) >= 3, "Breadth (positive control): the path must miss the floor, came within {} cells", nearest(&breadth_path));
        assert!(!breadth_path.contains(&floor));
    }

    /// Protects: on an exactly flat basin floor the Breadth tilt is a chessboard
    /// distance, so every cell on its 45-degree lines has ONE strictly lower
    /// neighbour (a forced ruler line, whatever the receiver rule); the Floor
    /// tilt's chamfer steps leave exactly one such cell, the one beside the
    /// open cell the flat spills through, whose only lower neighbour is that
    /// open cell.
    #[test]
    fn the_floor_tilt_leaves_no_filled_cell_a_single_way_down_on_a_flat() {
        // Protects: the chamfer half of FillTilt::Floor and its diagonal test -- on a flat 31 x 31 basin with one outlet at (16,0), the Breadth surface has filled cells with exactly one strictly lower neighbour (the 45-degree lines rough routing cannot bend; positive control), and the Floor surface has exactly one, (14,1): the outlet makes (15,1), (16,1) and (17,1) open ground at the flat's own height, the open queue pops (15,1) first (lowest index), the whole flat is filled from it, and (14,1) beside it has (15,1) as its only lower neighbour -- a convergence on the spill, not a ruler line. Making the Floor step 1 ULP in both directions, or reading every neighbour as orthogonal, brings the diagonals back.
        let (w, h) = (33usize, 33usize);
        let mut f = vec![0.9f32; w * h];
        for y in 1..h - 1 {
            for x in 1..w - 1 {
                f[y * w + x] = 0.5;
            }
        }
        f[16] = 0.3; // (16,0): the outlet
        let lower = |s: &[f32], i: usize| -> usize {
            let (x, y) = ((i % w) as i64, (i / w) as i64);
            let mut n = 0;
            for dy in -1i64..=1 {
                for dx in -1i64..=1 {
                    let (nx, ny) = (x + dx, y + dy);
                    if (dx, dy) != (0, 0) && nx >= 0 && ny >= 0 && nx < w as i64 && ny < h as i64 && s[ny as usize * w + nx as usize] < s[i] {
                        n += 1;
                    }
                }
            }
            n
        };
        let singles = |s: &[f32]| (0..w * h).filter(|&i| s[i] > f[i] && lower(s, i) == 1).collect::<Vec<usize>>();
        let filled = |s: &[f32]| (0..w * h).filter(|&i| s[i] > f[i]).count();
        let b = super::build_routing_surface(&f, w, h, 0.0, false);
        let fl = super::build_routing_surface_with(&f, w, h, 0.0, false, super::FillTilt::Floor);
        assert!(filled(&fl) > 800 && filled(&b) > 800, "the flat must be filled to be a test ({} / {})", filled(&fl), filled(&b));
        assert!(singles(&b).len() > 20, "Breadth (positive control): the chessboard diagonals must have one way down, {}", singles(&b).len());
        assert_eq!(singles(&fl), vec![w + 14], "Floor: only the cell beside the open spill cell (15,1) may have a single way down");
    }

    /// Protects: inside a filled depression, `build_channels_routed`'s receiver for a
    /// channel cell matches `compute_flow`'s own D8 tree exactly, and always
    /// points at another channel cell.
    #[test]
    fn inside_a_filled_basin_the_channel_follows_the_accumulation_tree() {
        // Protects: inside a filled depression, build_channels_routed's receiver for a channel cell matches compute_flow's own D8 accumulation tree exactly (not the aspect-steered pick), and such a cell's receiver is always itself a channel cell -- the guarantee build_channels_routed's doc comment states and measures.
        let (w, h) = (48, 36);
        let f = lcg_field(w, h, 11);
        let s = super::build_routing_surface(&f, w, h, 0.0, false);
        let flow = super::compute_flow(w, h, &s, None, false, false);
        let d8 = super::flow_receivers(&s, w, h, false);
        let c = super::build_channels_routed(&f, &s, &flow, w, h, 0.0, false, 1.0, 800.0, true);
        let filled: Vec<usize> = (0..w * h).filter(|&i| c.chan[i] != 0 && s[i] > f[i]).collect();
        assert!(filled.len() > 20, "fixture must route channels through filled cells ({})", filled.len());
        for &i in &filled {
            assert_eq!(c.recv[i], d8[i], "filled channel cell {i} left the accumulation tree");
            // ...and so never steps off the channel mask (density 1: the
            // threshold is flat, and the receiver's discharge is >= its own).
            assert_ne!(c.chan[c.recv[i] as usize], 0, "filled channel cell {i} steps onto a non-channel cell");
        }
    }

    /// Protects: with `route == fld`, `build_channels_routed` reproduces `build_channels`
    /// exactly -- same receivers, mask and slope field, bit for bit.
    #[test]
    fn build_channels_routed_over_the_field_is_build_channels() {
        // Protects: with route == fld, build_channels_routed reproduces build_channels exactly -- same receivers, same channel mask, same slope field bit for bit -- so the routed entry point changes nothing when nothing was filled.
        let (w, h) = (36, 28);
        let f = lcg_field(w, h, 7);
        let flow = super::compute_flow(w, h, &f, None, false, false);
        let a = super::build_channels(&f, &flow, w, h, 0.35, false, 1.0, 800.0);
        let b = super::build_channels_routed(&f, &f, &flow, w, h, 0.35, false, 1.0, 800.0, false);
        assert_eq!(a.recv, b.recv);
        assert_eq!(a.chan, b.chan);
        assert!(a.slope.iter().zip(&b.slope).all(|(x, y)| x.to_bits() == y.to_bits()));
    }

    /// Protects: the raw network genuinely dead-ends in interior pits on this fixture (the
    /// positive control); the routed network's mask and slope are identical to
    /// the raw one's and none of its channel cells end in an interior pit.
    #[test]
    fn routed_channels_never_end_in_an_interior_pit_and_keep_the_real_slope() {
        // Protects: the raw (unrouted) channel network genuinely dead-ends in interior pits on this fixture (the positive control), while the routed network's channel mask and slope field are identical to the raw one's and none of its channel cells end in an interior pit.
        let (w, h) = (48, 36);
        let f = lcg_field(w, h, 11);
        let s = super::build_routing_surface(&f, w, h, 0.0, false);
        let flow = super::compute_flow(w, h, &s, None, false, false);
        let raw = super::build_channels(&f, &flow, w, h, 0.0, false, 1.0, 800.0);
        let routed = super::build_channels_routed(&f, &s, &flow, w, h, 0.0, false, 1.0, 800.0, true);
        // Slope and channel initiation are statements about the ground.
        assert_eq!(raw.chan, routed.chan);
        assert!(raw.slope.iter().zip(&routed.slope).all(|(x, y)| x.to_bits() == y.to_bits()));
        let dead = |c: &super::ChannelResult| {
            (0..w * h).filter(|&i| c.chan[i] != 0 && c.recv[i] < 0 && !is_seed(&f, w, h, i, 0.0, false)).count()
        };
        assert!(dead(&raw) > 0, "fixture must have channel cells ending in a raw pit to be a test");
        assert_eq!(dead(&routed), 0);
    }

    /// Protects: the integrated path's channel threshold on a steep planar ramp is the
    /// plain `thresh / density`: density never lowers it further on steep
    /// ground, so channel count is monotone in density, while the reference
    /// path keeps its slope ease.
    #[test]
    fn integrated_channels_drop_the_slope_ease_away_from_density_one() {
        // Protects: build_channels_routed's `integrated` divergence (owner 2026-10-05, the river-comb fix) -- on a steep planar ramp, density 1.55 must not channelize more than thresh/1.55 allows and density 0.8 must not channelize more than density 1.0 (the reference's |ln d| ease did both, drawing a comb of parallel rivers into every shore); the reference path (integrated = false) must still apply the ease.
        // A 128x128 plane falling 0.3 per row towards y = h-1: every column
        // drains straight down as its own one-cell strip, `slope_n` = 0.3 *
        // 128 = 38.4 everywhere inside, the regime the owner's comb lived in.
        let (w, h) = (128usize, 128usize);
        let f: Vec<f32> = (0..w * h).map(|i| 0.5 + 0.3 * (h - 1 - i / w) as f32).collect();
        let s = super::build_routing_surface(&f, w, h, 0.0, false);
        let flow = super::compute_flow(w, h, &s, None, false, false);
        let count = |c: &super::ChannelResult| c.chan.iter().filter(|&&v| v != 0).count();
        let routed = |d: f64, integrated: bool| count(&super::build_channels_routed(&f, &s, &flow, w, h, 0.0, false, d, 800.0, integrated));
        let thresh = super::river_flow_thresh(w, h, w, 800.0);
        // Independent expectation: every cell whose discharge clears the
        // un-eased threshold, and no other.
        let plain = |d: f64| flow.iter().filter(|&&q| q as f64 > thresh / d).count();
        for d in [0.8, 1.0, 1.55] {
            assert_eq!(routed(d, true), plain(d), "integrated threshold at density {d} is not thresh/density");
        }
        assert!(routed(1.55, true) > routed(1.0, true) && routed(1.0, true) > routed(0.8, true), "integrated channel count must rise with density");
        // Positive controls: the fixture is steep enough that the reference's
        // ease moves both densities, the 0.8 one past density 1.0 itself.
        assert!(routed(1.55, false) > routed(1.55, true), "fixture must be steep enough for the ease to add channels at 1.55");
        assert!(routed(0.8, false) > routed(1.0, false), "the reference ease must still make 0.8 out-channel 1.0 here");
        // Density 1 is the same call on both paths.
        let a = super::build_channels_routed(&f, &s, &flow, w, h, 0.0, false, 1.0, 800.0, true);
        let b = super::build_channels_routed(&f, &s, &flow, w, h, 0.0, false, 1.0, 800.0, false);
        assert_eq!((a.chan, a.recv), (b.chan, b.recv));
    }

    /// A 5x5 fixture where aspect steering and steepest descent disagree at the
    /// centre cell (2,2): the real ground `fld` falls east only, so the aspect
    /// is due east; the routing surface `route` also falls 0.03 a row south, so
    /// its steepest neighbour is due south (drop 0.030) while the steering
    /// score prefers south-east (0.0283 x 0.854 = 0.024 against south's
    /// 0.015 and east's 0.010). `route <= fld` everywhere, so no cell counts
    /// as filled. `flow` is supplied by hand: 100 at the centre, 101 to the
    /// south, `se_q` at the south-east cell, 0 elsewhere. `se_sea` drops the
    /// real ground at the south-east cell to 0.5, below the 0.6 sea level the
    /// callers pass in that case, leaving `route` (and so the steering)
    /// unchanged: the steered receiver is then off the network because it is
    /// sea, whatever its discharge. No other cell is near 0.6.
    fn guard_fixture(se_q: f32, se_sea: bool) -> (Vec<f32>, Vec<f32>, Vec<f32>) {
        let (w, h) = (5usize, 5usize);
        let mut fld: Vec<f32> = (0..w * h).map(|i| 1.0 - 0.01 * (i % w) as f32).collect();
        let route: Vec<f32> = (0..w * h).map(|i| fld[i] - 0.03 * (i / w) as f32).collect();
        if se_sea {
            fld[3 * w + 3] = 0.5;
        }
        let mut flow = vec![0f32; w * h];
        flow[2 * w + 2] = 100.0;
        flow[3 * w + 2] = 101.0; // (2,3): south, the D8 receiver
        flow[3 * w + 3] = se_q; // (3,3): south-east, the steered receiver
        (fld, route, flow)
    }

    /// Protects: the receiver guard (Ruling CF addendum, option F1): on the integrated
    /// path a channel cell whose steered receiver is off the network, or
    /// carries less discharge, takes the D8 receiver; a steered receiver that
    /// is a channel with at least the cell's discharge is kept; the reference
    /// path keeps the steered receiver in all three cases.
    #[test]
    fn the_receiver_guard_takes_the_d8_receiver_when_steering_leaves_the_water() {
        // Protects: build_channels_routed's receiver guard (RIVER_GATE_MEASUREMENTS.md "Chain breaks") -- the integrated path must re-point a channel cell to its steepest (D8) receiver when the steered one is not a channel or carries less discharge, must keep a steered channel receiver that carries at least as much, and the reference path (integrated = false, golden_parity_river's) must never re-point. Reverting the guard turns the integrated asserts red; dropping its discharge clause or its channel clause each turns at least one red (the sea case covers the channel clause).
        let (w, h) = (5usize, 5usize);
        let centre = 2 * w + 2;
        let (south, south_east) = ((3 * w + 2) as i32, (3 * w + 3) as i32);
        let run = |se_q: f32, se_sea: bool, integrated: bool| {
            let (fld, route, flow) = guard_fixture(se_q, se_sea);
            let sea = if se_sea { 0.6 } else { -10.0 };
            let c = super::build_channels_routed(&fld, &route, &flow, w, h, sea, false, 1.0, 800.0, integrated);
            // The fixture premise: the centre and the D8 receiver channelize.
            assert!(c.chan[centre] != 0 && c.chan[south as usize] != 0, "fixture: centre and south must be channel cells");
            (c.recv[centre], c.chan[south_east as usize])
        };
        let recv_at = |se_q: f32, integrated: bool| run(se_q, false, integrated);
        // Steered receiver is not a channel (discharge 0).
        assert_eq!(recv_at(0.0, false), (south_east, 0), "reference path must keep the steered pick (positive control)");
        assert_eq!(recv_at(0.0, true), (south, 0), "integrated: an off-network steered receiver must give way to D8");
        // Steered receiver is a channel carrying less than the centre.
        assert_eq!(recv_at(50.0, false), (south_east, 1));
        assert_eq!(recv_at(50.0, true), (south, 1), "integrated: a smaller steered receiver must give way to D8");
        // Steered receiver is a channel carrying more: kept on both paths.
        assert_eq!(recv_at(200.0, true), (south_east, 1), "integrated: a larger steered receiver must be kept");
        assert_eq!(recv_at(200.0, false), (south_east, 1));
        // Steered receiver is sea: off the network although it carries more,
        // so the `chan` half of the guard (not the discharge half) re-points it.
        assert_eq!(run(200.0, true, false), (south_east, 0), "reference path keeps a steered sea receiver");
        assert_eq!(run(200.0, true, true), (south, 0), "integrated: an off-network (sea) steered receiver must give way to D8");
    }

    /// A smooth tilted test terrain: a plane falling towards the bottom row
    /// plus LCG noise, box-blurred three times so rivers form branching trees
    /// rather than the one-cell strips white noise gives.
    fn smooth_field(w: usize, h: usize, seed: u64) -> Vec<f32> {
        let noise = lcg_field(w, h, seed);
        let mut f: Vec<f32> = (0..w * h).map(|i| 0.4 * (h - i / w) as f32 / h as f32 + 0.25 * noise[i]).collect();
        for _ in 0..3 {
            let g = f.clone();
            for y in 1..h - 1 {
                for x in 1..w - 1 {
                    let mut s = 0.0;
                    for dy in 0..3 {
                        for dx in 0..3 {
                            s += g[(y + dy - 1) * w + x + dx - 1];
                        }
                    }
                    f[y * w + x] = s / 9.0;
                }
            }
        }
        f
    }

    /// Protects: over several seeds, on the integrated path with the shipped Strahler,
    /// no order >= 3 channel cell hands on to a receiver that carries less
    /// discharge or is off the network: the property whose violations were the
    /// River Transport chain breaks.
    #[test]
    fn no_order_three_channel_cell_hands_on_to_a_smaller_receiver() {
        // Protects: the receiver guard's measured outcome (RIVER_GATE_MEASUREMENTS.md "Chain breaks", Ruling CF addendum) -- on the integrated path no order>=3 channel cell's receiver is a non-channel cell or carries less discharge than it, over six seeds; the reference path on the same fixtures is the positive control that such hand-offs exist to be prevented.
        let (w, h) = (96usize, 72usize);
        let (mut o3_cells, mut unguarded_bad) = (0usize, 0usize);
        for seed in [1u64, 2, 3, 5, 8, 13] {
            let f = smooth_field(w, h, seed);
            let s = super::build_routing_surface(&f, w, h, 0.0, false);
            let flow = super::compute_flow(w, h, &s, None, false, false);
            let bad = |c: &super::ChannelResult, order: &[i16]| -> (usize, usize) {
                let (mut cells, mut bad) = (0, 0);
                for i in 0..w * h {
                    if order[i] < 3 || c.recv[i] < 0 {
                        continue;
                    }
                    cells += 1;
                    let r = c.recv[i] as usize;
                    if c.chan[r] == 0 || flow[r] < flow[i] {
                        bad += 1;
                    }
                }
                (cells, bad)
            };
            let g = super::build_channels_routed(&f, &s, &flow, w, h, 0.0, false, 1.0, 800.0, true);
            let (cells, b) = bad(&g, &super::strahler_from_receivers(&g.recv, &flow, &g.chan));
            assert_eq!(b, 0, "seed {seed}: {b} order>=3 channel cells hand on to a smaller or off-network receiver");
            o3_cells += cells;
            let u = super::build_channels_routed(&f, &s, &flow, w, h, 0.0, false, 1.0, 800.0, false);
            unguarded_bad += bad(&u, &super::strahler_from_receivers(&u.recv, &flow, &u.chan)).1;
        }
        assert!(o3_cells > 200, "fixture must grow order>=3 rivers to be a test ({o3_cells})");
        assert!(unguarded_bad > 0, "positive control: without the guard some order>=3 cell must hand on to a smaller receiver");
    }

    /// Cells of `recv` that sit on a receiver cycle (any length): a walk from
    /// every cell, three-colour marking, O(cells). `-1` and self-receivers end
    /// a walk.
    fn cycle_cells(recv: &[i32]) -> usize {
        let n = recv.len();
        let mut state = vec![0u8; n]; // 0 unseen, 1 on the current walk, 2 done
        let mut on_cycle = 0;
        for s in 0..n {
            let mut path = Vec::new();
            let mut cur = s;
            let mut ended = false; // the walk left the grid or hit a pit
            while state[cur] == 0 {
                state[cur] = 1;
                path.push(cur);
                let r = recv[cur];
                if r < 0 || r as usize == cur || r as usize >= n {
                    ended = true;
                    break;
                }
                cur = r as usize;
            }
            if !ended && state[cur] == 1 {
                // `cur` is on the current walk: the cycle is path[pos..].
                let pos = path.iter().position(|&c| c == cur).expect("cur is on the walk");
                on_cycle += path.len() - pos;
            }
            for c in path {
                state[c] = 2;
            }
        }
        on_cycle
    }

    /// Protects: the tree the drawn network walks (`combined_receivers` in
    /// `cartalith-godot`'s `context_pick_bridge.rs`, repeated here because a
    /// cdylib cannot be linked): a cell's channel receiver where it has one,
    /// its steepest-descent receiver on the routing surface otherwise. On the
    /// integrated path the receiver guard leaves it with no cycle.
    ///
    /// **This test has no positive control on its own fixtures**: with the
    /// guard disabled these six smooth fields (and 59 quantised ones, tried
    /// 2026-10-13) show no cycle either, so it cannot see the guard reverted.
    /// It pins acyclicity against a future change to the steering or the
    /// guard; the guard-off positive control is the real world, in
    /// `cartalith-godot/tests/params_it/river_gap_harness.rs`'s `river_gap_bars`
    /// (seed 71077345: 8 cycle cells with the guard off, 0 with it on).
    #[test]
    fn the_integrated_combined_receiver_tree_has_no_cycle() {
        // Protects: acyclicity of the integrated combined receiver tree (the tree `trace_branch`, `catchment_mask` and `river_draw_plan` walk) over six synthetic seeds; see the doc above for why the guard's own regression bar lives in `river_gap_bars`. The steepest-descent tree alone is asserted acyclic as the premise.
        let (w, h) = (96usize, 72usize);
        for seed in [1u64, 2, 3, 5, 8, 13] {
            let f = smooth_field(w, h, seed);
            let s = super::build_routing_surface(&f, w, h, 0.0, false);
            let flow = super::compute_flow(w, h, &s, None, false, false);
            let d8 = super::flow_receivers(&s, w, h, false);
            let combined = |c: &super::ChannelResult| -> Vec<i32> {
                (0..w * h).map(|i| if c.recv[i] >= 0 { c.recv[i] } else { d8[i] }).collect()
            };
            assert_eq!(cycle_cells(&d8), 0, "seed {seed}: the steepest-descent tree alone must be acyclic");
            let g = super::build_channels_routed(&f, &s, &flow, w, h, 0.0, false, 1.0, 800.0, true);
            let c = cycle_cells(&combined(&g));
            assert_eq!(c, 0, "seed {seed}: {c} cells of the integrated combined receiver tree sit on a cycle");
        }
    }

    /// Protects: `cycle_cells`, the counter the test above relies on: a 2-cycle
    /// and a 3-cycle are counted cell by cell, a tail leading into a cycle is
    /// not, and a tree counts 0.
    #[test]
    fn cycle_cells_counts_only_cells_on_a_cycle() {
        // 0->1->0 (2-cycle), 2->0 (tail), 3->4->5->3 (3-cycle), 6->-1, 7->7.
        assert_eq!(cycle_cells(&[1, 0, 0, 4, 5, 3, -1, 7]), 5);
        assert_eq!(cycle_cells(&[1, 2, -1, 2]), 0);
    }

    /// A land grid `w x h` at height 0.8 whose bottom row is sea (0.1), with
    /// the flow raster the runs are drawn into, an all-`-1` receiver table and
    /// the drawn-water classification (1 where the field is at or below the
    /// 0.42 sea level). The fixture of the extension tests below.
    fn ext_grid(w: usize, h: usize) -> (Vec<f32>, Vec<f32>, Vec<i32>, Vec<u8>) {
        let mut fld = vec![0.8f32; w * h];
        for x in 0..w {
            fld[(h - 1) * w + x] = 0.1;
        }
        let water: Vec<u8> = fld.iter().map(|&f| u8::from(f as f64 <= 0.42)).collect();
        (fld, vec![0f32; w * h], vec![-1i32; w * h], water)
    }

    /// Sets `next[c_k] = c_{k+1}` along `cells` (`(x, y)`), the receiver chain
    /// a hand-built downhill path stands for.
    fn ext_chain(next: &mut [i32], w: usize, cells: &[(usize, usize)]) {
        for pair in cells.windows(2) {
            next[pair[0].1 * w + pair[0].0] = (pair[1].1 * w + pair[1].0) as i32;
        }
    }

    /// Protects: the downstream continuation itself (the owner's "rivers render
    /// as disconnected segments"): a run that ends on land with no run within a
    /// D8 step is carried down its receiver path, cell by cell, to the first
    /// cell within the hug reach of another drawn run and then bridged onto
    /// that run's cell; and the plan WITHOUT downhill data (the pre-extension
    /// behaviour) leaves the same run loose, so the test fails on the code that
    /// has the defect. Also pins that the hug decisions do not move.
    #[test]
    fn extension_carries_a_loose_end_down_to_the_next_river() {
        let (w, h) = (40usize, 20usize);
        let (fld, mut flow, mut next, water) = ext_grid(w, h);
        let trunk: Vec<(usize, usize)> = (5..30).map(|x| (x, 10)).collect();
        let tributary: Vec<(usize, usize)> = (1..5).map(|y| (20, y)).collect();
        let rivers = vec![run(&trunk, w, &mut flow, 100.0), run(&tributary, w, &mut flow, 10.0)];
        // The water's own path: straight down from the tributary's mouth (20,4).
        ext_chain(&mut next, w, &[(20, 4), (20, 5), (20, 6), (20, 7), (20, 8), (20, 9)]);
        let before = super::river_draw_plan(&rivers, &flow, &fld, 0.42, w, h, &[], &[]);
        assert_eq!((before.bridge[1], before.extension[1].len()), (None, 0), "pre-extension: the loose end is left on land");
        let plan = super::river_draw_plan(&rivers, &flow, &fld, 0.42, w, h, &next, &water);
        // (20,5) and (20,6) are 5 and 4 cells from the trunk; (20,7) is 3 cells
        // away: exactly the hug reach of two 1-cell strokes (1 + PARALLEL_GAP_CELLS).
        assert_eq!(plan.extension[1], vec![(20.5, 5.5), (20.5, 6.5), (20.5, 7.5)], "carried down to the reach, no further");
        assert_eq!(plan.bridge[1], Some((20.5, 10.5)), "then bridged onto the trunk cell straight below");
        assert!(plan.extension[0].is_empty() && plan.bridge[0].is_none(), "the trunk's own end has no receiver chain: untouched");
        assert_eq!(plan.parallel_of, before.parallel_of, "the hug decisions are made before, and untouched");
    }

    /// Protects: a continuation that reaches water ends beside it with NO
    /// bridge (the renderer's `coast_end` carries it on to the shore), and a
    /// mouth whose receiver is that water is skipped (it is a river mouth, not
    /// a gap; water only behind or beside a mouth is the next test's case).
    #[test]
    fn extension_that_reaches_water_stops_beside_it_without_a_bridge() {
        let (w, h) = (40usize, 20usize);
        let (fld, mut flow, mut next, water) = ext_grid(w, h);
        let c: Vec<(usize, usize)> = (12..15).map(|y| (35, y)).collect();
        let coastal: Vec<(usize, usize)> = (14..18).map(|y| (5, y)).collect();
        let rivers = vec![run(&c, w, &mut flow, 10.0), run(&coastal, w, &mut flow, 9.0)];
        // Row 19 is the sea: (35,18) is the last land cell and has water in its 3x3.
        ext_chain(&mut next, w, &[(35, 14), (35, 15), (35, 16), (35, 17), (35, 18), (35, 19)]);
        // The second run's mouth (5,17) is one row above the last land row.
        ext_chain(&mut next, w, &[(5, 17), (5, 18), (5, 19)]);
        let plan = super::river_draw_plan(&rivers, &flow, &fld, 0.42, w, h, &next, &water);
        assert_eq!(plan.extension[0].last(), Some(&(35.5, 18.5)), "ends on the last land cell, beside the sea");
        assert_eq!(plan.extension[0].len(), 4);
        assert_eq!(plan.bridge[0], None, "water is not a bridge target");
        assert_eq!(plan.extension[1], vec![(5.5, 18.5)], "a mouth one row up still has its one land cell to carry");
        // A mouth that is itself beside the water gets nothing.
        let touching: Vec<(usize, usize)> = (15..19).map(|y| (10, y)).collect();
        let rivers = vec![run(&touching, w, &mut flow, 9.0)];
        ext_chain(&mut next, w, &[(10, 18), (10, 19)]);
        let plan = super::river_draw_plan(&rivers, &flow, &fld, 0.42, w, h, &next, &water);
        assert!(plan.extension[0].is_empty() && plan.bridge[0].is_none(), "a coastal mouth is left to `coast_end`");
    }

    /// Protects: "never invent a river where no channel leads" -- every way a
    /// walk can fail abandons it WHOLE (no stub): no receiver, a step across
    /// the x seam (the runs are cut there; the helpers do not wrap x), a loop,
    /// and one cell past [`BRIDGE_WALK_CELLS`] (48); while a walk that arrives on
    /// exactly the last allowed step is kept (the cap's boundary, so a
    /// mutation of the constant in either direction fails).
    #[test]
    fn extension_is_abandoned_whole_when_it_cannot_arrive() {
        let (w, h) = (60usize, 20usize);
        let target_x = |steps: usize| 3 + steps + 3; // arrives `steps` cells east of the mouth (3,2)
        // The literals are the cap and one past it (48, see the constant's doc), not
        // the constant itself: a test that reads the constant back cannot fail when it moves.
        for (steps, kept) in [(48, true), (49, false)] {
            let (fld, mut flow, mut next, water) = ext_grid(w, h);
            let f: Vec<(usize, usize)> = (1..4).map(|x| (x, 2)).collect();
            let g: Vec<(usize, usize)> = (0..5).map(|y| (target_x(steps), y)).collect();
            let rivers = vec![run(&f, w, &mut flow, 5.0), run(&g, w, &mut flow, 50.0)];
            let chain: Vec<(usize, usize)> = (3..=3 + steps).map(|x| (x, 2)).collect();
            ext_chain(&mut next, w, &chain);
            let plan = super::river_draw_plan(&rivers, &flow, &fld, 0.42, w, h, &next, &water);
            assert_eq!(plan.extension[0].len(), if kept { steps } else { 0 }, "walk of {steps} cells");
            assert_eq!(plan.bridge[0].is_some(), kept, "walk of {steps} cells");
        }
        // No receiver: the chain stops one cell on.
        let (fld, mut flow, mut next, water) = ext_grid(w, h);
        let a: Vec<(usize, usize)> = (1..4).map(|x| (x, 2)).collect();
        let b: Vec<(usize, usize)> = (0..5).map(|y| (9, y)).collect();
        let rivers = vec![run(&a, w, &mut flow, 5.0), run(&b, w, &mut flow, 50.0)];
        ext_chain(&mut next, w, &[(3, 2), (4, 2)]);
        let plan = super::river_draw_plan(&rivers, &flow, &fld, 0.42, w, h, &next, &water);
        assert!(plan.extension[0].is_empty() && plan.bridge[0].is_none(), "a dead end draws nothing");
        // A seam step: the mouth is on column 0, its receiver on the last column.
        let (fld, mut flow, mut next, water) = ext_grid(w, h);
        let a: Vec<(usize, usize)> = (3..6).map(|y| (0, y)).collect();
        let b: Vec<(usize, usize)> = (0..5).map(|y| (w - 3, y + 4)).collect();
        let rivers = vec![run(&a, w, &mut flow, 5.0), run(&b, w, &mut flow, 50.0)];
        ext_chain(&mut next, w, &[(0, 5), (w - 1, 5), (w - 2, 5)]);
        let plan = super::river_draw_plan(&rivers, &flow, &fld, 0.42, w, h, &next, &water);
        assert!(plan.extension[0].is_empty() && plan.bridge[0].is_none(), "x wraps and y does not: the seam step is abandoned");
        // A loop.
        let (fld, mut flow, mut next, water) = ext_grid(w, h);
        let a: Vec<(usize, usize)> = (1..4).map(|x| (x + 20, 8)).collect();
        let rivers = vec![run(&a, w, &mut flow, 5.0)];
        ext_chain(&mut next, w, &[(23, 8), (24, 9), (25, 9), (24, 9)]);
        let plan = super::river_draw_plan(&rivers, &flow, &fld, 0.42, w, h, &next, &water);
        assert!(plan.extension[0].is_empty() && plan.bridge[0].is_none(), "a receiver loop never arrives");
    }

    /// Protects: the no-false-confluence guard. `u` drains into `v` (a one-step
    /// land-pit bridge); `v`'s own downhill path runs back past `u`. Joining
    /// `u` would draw a loop and a river flowing into one that flows into it,
    /// so the walk is abandoned. Also pins that a hidden parallel run stays
    /// hidden and no extension cell is placed on its cells.
    #[test]
    fn extension_never_joins_a_run_that_drains_into_it_and_leaves_hidden_runs_hidden() {
        let (w, h) = (40usize, 20usize);
        let (fld, mut flow, mut next, water) = ext_grid(w, h);
        let u: Vec<(usize, usize)> = (5..10).map(|x| (x, 3)).collect();
        let v: Vec<(usize, usize)> = (10..16).map(|x| (x, 4)).collect();
        // `u`'s mouth (9,3) is diagonal to `v`'s head (10,4): the pit bridge.
        // A trunk with a hidden run 3 rows below it, far from `u` and `v`.
        let trunk: Vec<(usize, usize)> = (5..16).map(|x| (x, 12)).collect();
        let beside: Vec<(usize, usize)> = (5..12).map(|x| (x, 15)).collect();
        let rivers = vec![
            run(&u, w, &mut flow, 4.0),
            run(&v, w, &mut flow, 6.0),
            run(&trunk, w, &mut flow, 100.0),
            run(&beside, w, &mut flow, 40.0),
        ];
        ext_chain(&mut next, w, &[(15, 4), (14, 3), (13, 3), (12, 3), (11, 3), (10, 3), (9, 3)]);
        let plan = super::river_draw_plan(&rivers, &flow, &fld, 0.42, w, h, &next, &water);
        assert_eq!(plan.bridge[0], Some((10.5, 4.5)), "`u` drains into `v` by the pit bridge");
        assert!(plan.extension[1].is_empty() && plan.bridge[1].is_none(), "`v` must not be carried back onto `u`");
        assert_eq!(plan.parallel_of[3], Some(2), "the run beside the trunk stays hidden");
        let none = super::river_draw_plan(&rivers, &flow, &fld, 0.42, w, h, &[], &[]);
        assert_eq!(plan.parallel_of, none.parallel_of, "extension never changes what is hidden");
    }

    /// Protects: a pit-bridge pair is bridged ONE way, never both (the pass-1
    /// cycle measured on seed 483920, runs 577 and 583). `x` and `y` end on
    /// each other's mouths -- each is the nearest other run to the other's
    /// mouth. Run alone (no downhill data, so the extension cannot have a
    /// hand in it) the pass must bridge `x` onto `y` and leave `y` unbridged
    /// (it already drains into nothing but `x` drains into it), and the bridge
    /// graph must have no two runs bridged onto each other. The first version
    /// bridged both and relied on `drains_into` to tolerate the cycle later.
    #[test]
    fn pit_bridge_pass_never_bridges_a_pair_onto_each_other() {
        let (w, h) = (40usize, 20usize);
        let (fld, mut flow, _next, _water) = ext_grid(w, h);
        let x: Vec<(usize, usize)> = (5..10).map(|px| (px, 8)).collect();
        let y: Vec<(usize, usize)> = (10..16).rev().map(|px| (px, 9)).collect();
        let rivers = vec![run(&x, w, &mut flow, 50.0), run(&y, w, &mut flow, 40.0)];
        let plan = super::river_draw_plan(&rivers, &flow, &fld, 0.42, w, h, &[], &[]);
        assert_eq!(plan.parallel_of, vec![None, None], "the fixture's pair is two drawn runs");
        assert_eq!(plan.bridge[0], Some((10.5, 9.5)), "the first of the pair bridges onto the second's mouth");
        assert_eq!(plan.bridge[1], None, "the second must not bridge back onto the run that already drains into it");
    }

    /// Protects: pass 1 never bridges a run onto one whose water flows INTO it
    /// (seed 24601, (2017, 1119): a 2-cell fragment bridged BACKWARDS onto the
    /// end of the longer run that drains through it, so the fragment drew as
    /// flowing into its own source and that run's walk was refused). `f` is a
    /// 2-cell fragment ending at (10, 6); `u` ends at (11, 7), one D8 step
    /// away, and its receiver is `f`'s mouth: `u` is upstream. The bridge goes
    /// `u` -> `f`, the way the water runs. With no receiver data there is no
    /// way to tell, and the plan is what it always was (the positive control:
    /// the old direction).
    #[test]
    fn pit_bridge_goes_the_way_the_water_runs() {
        let (w, h) = (40usize, 20usize);
        let (fld, mut flow, mut next, water) = ext_grid(w, h);
        let f: Vec<(usize, usize)> = vec![(10, 5), (10, 6)];
        let u: Vec<(usize, usize)> = (11..15).rev().map(|px| (px, if px == 11 { 7 } else { 8 })).collect();
        let rivers = vec![run(&f, w, &mut flow, 60.0), run(&u, w, &mut flow, 10.0)];
        ext_chain(&mut next, w, &[(11, 7), (10, 6)]);
        let blind = super::river_draw_plan(&rivers, &flow, &fld, 0.42, w, h, &[], &[]);
        assert_eq!(blind.bridge[0], Some((11.5, 7.5)), "no receiver data: the nearest run is joined, as before");
        let plan = super::river_draw_plan(&rivers, &flow, &fld, 0.42, w, h, &next, &water);
        assert_eq!(plan.bridge[0], None, "the fragment must not bridge onto the run whose water flows into it");
        assert_eq!(plan.bridge[1], Some((10.5, 6.5)), "the upstream run joins the fragment's mouth instead");
    }

    /// Protects: the downhill walk, like the pit bridge, never joins a run whose
    /// water flows into the walking run (seed 24601's fragment would have
    /// joined the same upstream run backwards through this path once the pit
    /// bridge refused it). `f` ends at (10, 6) and its receiver chain runs down
    /// to the trunk `t` (row 12); `u`'s end (13, 7) is within the walk's reach
    /// of the first step (10, 7) but its water runs (12, 7), (11, 7), (10, 6):
    /// into `f`. The walk steps past it and joins `t` three cells on.
    #[test]
    fn extension_walk_skips_a_run_whose_water_flows_into_it() {
        let (w, h) = (40usize, 20usize);
        let (fld, mut flow, mut next, water) = ext_grid(w, h);
        let f: Vec<(usize, usize)> = vec![(10, 5), (10, 6)];
        let u: Vec<(usize, usize)> = (13..17).rev().map(|px| (px, 7)).collect();
        let t: Vec<(usize, usize)> = (5..25).map(|px| (px, 12)).collect();
        let rivers = vec![run(&f, w, &mut flow, 60.0), run(&u, w, &mut flow, 10.0), run(&t, w, &mut flow, 100.0)];
        ext_chain(&mut next, w, &[(13, 7), (12, 7), (11, 7), (10, 6)]);
        ext_chain(&mut next, w, &[(10, 6), (10, 7), (10, 8), (10, 9), (10, 10), (10, 11)]);
        let plan = super::river_draw_plan(&rivers, &flow, &fld, 0.42, w, h, &next, &water);
        assert_eq!(plan.extension[0], vec![(10.5, 7.5), (10.5, 8.5), (10.5, 9.5)], "carried past the upstream run to the trunk's reach");
        assert_eq!(plan.bridge[0], Some((10.5, 12.5)), "and joined onto the trunk, not onto the run that drains into it");
    }

    /// Protects: a walk joins a run that is merely PART of a bridged pit pair.
    /// `x` and `y` (a pit-bridge pair measured on seed 483920) end on each
    /// other's mouths; `x` bridges onto `y` and `y` stays unbridged (see
    /// `pit_bridge_pass_never_bridges_a_pair_onto_each_other`), so `y` sits at
    /// the end of a drains-into chain that never contains a third run `i`;
    /// `i`'s walk arrives within reach of `y` and must join it. The first
    /// version of `drains_into` answered "refuse" for any cycle (and the pit
    /// pass then built a real one here) and abandoned the walk, so the pair
    /// was a cycle and this failed. The cycle can no longer be built by the
    /// plan; `drains_into`'s tolerance of one is a safety net no input
    /// reaches, so what this pins is the join.
    #[test]
    fn extension_joins_a_run_that_sits_in_a_bridged_pair() {
        let (w, h) = (40usize, 20usize);
        let (fld, mut flow, mut next, water) = ext_grid(w, h);
        let x: Vec<(usize, usize)> = (5..10).map(|px| (px, 8)).collect();
        let y: Vec<(usize, usize)> = (10..16).rev().map(|px| (px, 9)).collect();
        let i: Vec<(usize, usize)> = (1..4).map(|py| (20, py)).collect();
        let rivers = vec![run(&x, w, &mut flow, 50.0), run(&y, w, &mut flow, 40.0), run(&i, w, &mut flow, 10.0)];
        ext_chain(&mut next, w, &[(20, 3), (19, 4), (18, 5), (17, 6), (16, 7)]);
        let plan = super::river_draw_plan(&rivers, &flow, &fld, 0.42, w, h, &next, &water);
        assert!(
            plan.bridge[0].is_some() && plan.bridge[1].is_none() && plan.parallel_of[..2] == [None, None],
            "the fixture's pair is bridged one way, both drawn: {:?} {:?}",
            plan.bridge[0],
            plan.bridge[1]
        );
        assert!(plan.bridge[2].is_some(), "`i` joins a run that is only the end of a bridged pair, not one that drains into it");
        assert_eq!(plan.extension[2].last(), Some(&(16.5, 7.5)));
    }

    /// Protects: a walk steps over the hidden twin of its OWN run. `t` is
    /// hidden because it lies alongside `i` (the heavier run) for most of its
    /// length, but its tail reaches past `i`'s mouth, onto the receiver path
    /// `i` must take. That is neither a band to join nor a run that drains
    /// into `i`; abandoning there (the first version did, treating a hug of
    /// `i` as a drain into `i`) left `i` loose beside a trunk 4 cells on.
    #[test]
    fn extension_steps_over_the_hidden_twin_of_its_own_run() {
        let (w, h) = (40usize, 20usize);
        let (fld, mut flow, mut next, water) = ext_grid(w, h);
        let i: Vec<(usize, usize)> = (5..15).map(|px| (px, 10)).collect();
        let t: Vec<(usize, usize)> = (10..17).map(|px| (px, 11)).collect();
        let z: Vec<(usize, usize)> = (10..17).map(|py| (19, py)).collect();
        let rivers = vec![run(&i, w, &mut flow, 50.0), run(&t, w, &mut flow, 20.0), run(&z, w, &mut flow, 100.0)];
        ext_chain(&mut next, w, &[(14, 10), (15, 11), (16, 12), (17, 13)]);
        let plan = super::river_draw_plan(&rivers, &flow, &fld, 0.42, w, h, &next, &water);
        assert_eq!(plan.parallel_of, vec![None, Some(0), None], "the fixture's `t` is the hidden twin of `i`");
        assert_eq!(plan.extension[0], vec![(15.5, 11.5), (16.5, 12.5)], "stepped over `t`'s tail to the trunk");
        assert_eq!(plan.bridge[0], Some((19.5, 12.5)));
    }

    /// Protects: `mouth_water_cell`'s rule, which the renderer's `coast_end`
    /// and the plan's walk both read -- the receiver's water wins whatever the
    /// heading; otherwise only water strictly ahead counts (`cos > 0`, so a
    /// cell exactly beside the end does not), the most nearly straight-on of
    /// it; an end on water, or with water only beside or behind it, has none.
    #[test]
    fn mouth_water_cell_takes_the_receiver_or_water_strictly_ahead() {
        let (w, h) = (5usize, 5usize);
        // A run heading south (+y) down column 2, ending at (2, 2).
        let pts = [(2.5, 0.5), (2.5, 1.5), (2.5, 2.5)];
        let at = |x: usize, y: usize| y * w + x;
        let with = |cells: &[(usize, usize)]| {
            let mut wv = vec![0u8; w * h];
            for &(x, y) in cells {
                wv[at(x, y)] = 1;
            }
            wv
        };
        let ask = |wv: &[u8], recv: Option<&[i32]>| super::mouth_water_cell(&pts, |c| wv[c] != 0, recv, w, h);
        let behind = with(&[(1, 1)]);
        assert_eq!(ask(&behind, None), None, "water diagonally behind is not where the run goes");
        let mut recv = vec![-1i32; w * h];
        recv[at(2, 2)] = at(1, 1) as i32;
        assert_eq!(ask(&behind, Some(&recv)), Some(at(1, 1)), "unless the receiver drains there");
        assert_eq!(ask(&with(&[(1, 2)]), None), None, "exactly beside (cos 0) is not ahead");
        assert_eq!(ask(&with(&[(1, 3)]), None), Some(at(1, 3)), "diagonally ahead is");
        assert_eq!(ask(&with(&[(1, 3), (2, 3)]), None), Some(at(2, 3)), "the most nearly straight on wins");
        assert_eq!(ask(&with(&[(2, 2), (2, 3)]), None), None, "an end ON water has no shore to be carried to");
        // A receiver that is land falls back to the heading rule, not to `None`.
        recv[at(2, 2)] = at(3, 3) as i32;
        assert_eq!(ask(&with(&[(1, 3)]), Some(&recv)), Some(at(1, 3)));
    }

    /// Protects: the 2026-10-12 fix for ends left half a cell short of water
    /// (`_riverzoom_probe` (since deleted), seed 483920 at 512x328 and the owner's world). A
    /// run whose mouth has water only BEHIND or BESIDE it (a lake it passed),
    /// while its receiver leads on over land, is walked downhill like any loose
    /// end -- before, any water in the 3x3 skipped the walk and `coast_end`
    /// refused that water, so the stroke stopped short. Controls: a mouth whose
    /// receiver IS water, and a mouth on water, are still left alone.
    #[test]
    fn extension_walks_an_end_whose_only_water_is_behind_or_beside_it() {
        let (w, h) = (40usize, 20usize);
        for (lake, case) in [((19usize, 7usize), "diagonally behind"), ((19, 8), "beside")] {
            let (fld, mut flow, mut next, mut water) = ext_grid(w, h);
            water[lake.1 * w + lake.0] = 2;
            let r: Vec<(usize, usize)> = (2..9).map(|y| (20, y)).collect();
            let rivers = vec![run(&r, w, &mut flow, 10.0)];
            let chain: Vec<(usize, usize)> = (8..20).map(|y| (20, y)).collect();
            ext_chain(&mut next, w, &chain);
            let plan = super::river_draw_plan(&rivers, &flow, &fld, 0.42, w, h, &next, &water);
            let want: Vec<(f64, f64)> = (9..19).map(|y| (20.5, y as f64 + 0.5)).collect();
            assert_eq!(plan.extension[0], want, "water {case}: carried down its receivers to the sea row");
            assert_eq!(plan.bridge[0], None);
            // And the renderer's rule now finds water at the new end.
            let mut drawn = rivers[0].pts.clone();
            drawn.extend(plan.extension[0].iter().copied());
            assert_eq!(super::mouth_water_cell(&drawn, |c| water[c] != 0, Some(&next), w, h), Some(19 * w + 20));
        }
        // Control: the receiver drains straight into the lake behind the end.
        let (fld, mut flow, mut next, mut water) = ext_grid(w, h);
        water[7 * w + 19] = 2;
        let r: Vec<(usize, usize)> = (2..9).map(|y| (20, y)).collect();
        let rivers = vec![run(&r, w, &mut flow, 10.0)];
        next[8 * w + 20] = (7 * w + 19) as i32;
        let plan = super::river_draw_plan(&rivers, &flow, &fld, 0.42, w, h, &next, &water);
        assert!(plan.extension[0].is_empty(), "its water is that lake: `coast_end` carries it there");
        // Control: a mouth that is itself a water cell is never walked.
        let mut water2 = water.clone();
        water2[8 * w + 20] = 2;
        let chain: Vec<(usize, usize)> = (8..20).map(|y| (20, y)).collect();
        ext_chain(&mut next, w, &chain);
        let plan = super::river_draw_plan(&rivers, &flow, &fld, 0.42, w, h, &next, &water2);
        assert!(plan.extension[0].is_empty(), "a mouth on water is the shoreline cut's, not a loose end");
    }

    /// Protects: later walks join an earlier run's extension instead of drawing
    /// the same water twice. The heavier run's walk claims its cells; the
    /// lighter run, whose path is within reach of those, bridges onto one of
    /// THEM, and the claimed cell is on the heavier run's extension.
    #[test]
    fn a_later_walk_joins_an_earlier_extension_instead_of_doubling_it() {
        let (w, h) = (40usize, 20usize);
        let (fld, mut flow, mut next, water) = ext_grid(w, h);
        let trunk: Vec<(usize, usize)> = (5..30).map(|x| (x, 14)).collect();
        let heavy: Vec<(usize, usize)> = (1..3).map(|y| (20, y)).collect();
        let light: Vec<(usize, usize)> = (1..3).map(|y| (26, y)).collect();
        let rivers = vec![
            run(&trunk, w, &mut flow, 100.0),
            run(&heavy, w, &mut flow, 20.0),
            run(&light, w, &mut flow, 10.0),
        ];
        ext_chain(&mut next, w, &[(20, 2), (20, 3), (20, 4), (20, 5), (20, 6), (20, 7), (20, 8), (20, 9), (20, 10), (20, 11)]);
        ext_chain(&mut next, w, &[(26, 2), (25, 3), (24, 4), (23, 5), (22, 6), (21, 7), (20, 8)]);
        let plan = super::river_draw_plan(&rivers, &flow, &fld, 0.42, w, h, &next, &water);
        assert!(plan.extension[1].contains(&(20.5, 3.5)), "the heavier run claims its water first");
        let b = plan.bridge[2].expect("the lighter run arrives");
        assert!(plan.extension[1].contains(&b) || b.1 > 13.0, "and the lighter run's join is on that extension, not a second line down to the trunk: {b:?}");
        assert!(plan.extension[2].len() < 7, "it stopped at the first claimed cell within reach");
    }
}

/// Tests that the packed-key routing surface and the division-free wrap are
/// the previous implementation's output bit for bit (Ruling JP).
#[cfg(test)]
mod routing_surface_tests {
    use super::*;

    /// The routing surface exactly as it stood before Ruling JP: the `open`
    /// queue a `(u32, u32)` pair, the wrap `rem_euclid`. Kept test-only as the
    /// old implementation; the body below is a verbatim copy of it.
    fn build_routing_surface_with_reference(field: &[f32], gw: usize, gh: usize, sea: f64, world: bool, tilt: FillTilt) -> Vec<f32> {
        use std::cmp::Reverse;
        use std::collections::{BinaryHeap, VecDeque};

        let n = gw * gh;
        let mut surf = field[..n].to_vec();
        if n == 0 {
            return surf;
        }
        let key = |v: f32| -> u32 {
            let mut b = v.to_bits();
            if b == 0x8000_0000 {
                b = 0;
            }
            if b & 0x8000_0000 != 0 { !b } else { b | 0x8000_0000 }
        };
        // Up to eight neighbours of `i`, `x` wrapping under `world`; returns the count.
        let neighbours = |i: usize, out: &mut [usize; 8]| -> usize {
            let (x, y) = ((i % gw) as i64, (i / gw) as i64);
            let mut k = 0;
            for dy in -1i64..=1 {
                let ny = y + dy;
                if ny < 0 || ny >= gh as i64 {
                    continue;
                }
                for dx in -1i64..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let mut nx = x + dx;
                    if world {
                        nx = nx.rem_euclid(gw as i64);
                    } else if nx < 0 || nx >= gw as i64 {
                        continue;
                    }
                    let j = (ny * gw as i64 + nx) as usize;
                    // A 1- or 2-wide wrapped grid reaches a cell through both
                    // sides; visiting it twice is harmless, but never itself.
                    if j != i {
                        out[k] = j;
                        k += 1;
                    }
                }
            }
            k
        };

        let mut closed = vec![false; n];
        for (i, c) in closed.iter_mut().enumerate() {
            let (x, y) = (i % gw, i / gw);
            *c = (field[i] as f64) < sea || y == 0 || y + 1 == gh || (!world && (x == 0 || x + 1 == gw));
        }
        let mut nb = [0usize; 8];
        let mut open: BinaryHeap<Reverse<(u32, u32)>> = BinaryHeap::new();
        for i in 0..n {
            if closed[i] {
                let k = neighbours(i, &mut nb);
                if nb[..k].iter().any(|&j| !closed[j]) {
                    open.push(Reverse((key(surf[i]), i as u32)));
                }
            }
        }

        // Breadth's first-in-first-out pit queue, or Floor's pit queue ordered by
        // (terrain height, raised height, index) -- the terrain height read from
        // `field`, which raising never touches. Only the tilt's own one is used.
        let floor = tilt == FillTilt::Floor;
        let mut pit: VecDeque<u32> = VecDeque::new();
        let mut floor_pit: BinaryHeap<Reverse<(u32, u32, u32)>> = BinaryHeap::new();
        loop {
            let front = if floor { floor_pit.peek().map(|&Reverse((_, _, p))| p) } else { pit.front().copied() };
            let c = match (front, open.peek().copied()) {
                // RichDEM's tie rule: an open cell at exactly the pit front's
                // height goes first, so a flat that meets unraised ground of the
                // same height drains into it rather than being raised over it.
                (Some(p), Some(Reverse((k, o)))) if k == key(surf[p as usize]) => {
                    open.pop();
                    o
                }
                (Some(p), _) => {
                    if floor {
                        floor_pit.pop();
                    } else {
                        pit.pop_front();
                    }
                    p
                }
                (None, Some(Reverse((_, o)))) => {
                    open.pop();
                    o
                }
                (None, None) => break,
            } as usize;
            let k = neighbours(c, &mut nb);
            if !floor {
                let up = surf[c].next_up();
                for &j in &nb[..k] {
                    if closed[j] {
                        continue;
                    }
                    closed[j] = true;
                    if surf[j] <= up {
                        surf[j] = up;
                        pit.push_back(j as u32);
                    } else {
                        open.push(Reverse((key(surf[j]), j as u32)));
                    }
                }
            } else {
                let (up_orth, up_diag) = (next_up_by(surf[c], FLOOR_TILT_ORTH_ULPS), next_up_by(surf[c], FLOOR_TILT_DIAG_ULPS));
                for &j in &nb[..k] {
                    if closed[j] {
                        continue;
                    }
                    closed[j] = true;
                    // Diagonal when both coordinates differ (on a wrapped grid the
                    // seam's x step is still a different column).
                    let up = if j % gw != c % gw && j / gw != c / gw { up_diag } else { up_orth };
                    if surf[j] <= up {
                        surf[j] = up;
                        floor_pit.push(Reverse((key(field[j]), key(up), j as u32)));
                    } else {
                        open.push(Reverse((key(surf[j]), j as u32)));
                    }
                }
            }
        }
        surf
    }

    /// A noisy field with pits, flats (eight height levels), a sea and a
    /// ridge, so the fill meets ties, raises, and cells at the open queue's
    /// equal-key tie rule. Deterministic from the seed.
    fn field(w: usize, h: usize, seed: u32) -> Vec<f32> {
        let mut s = seed as u64 | 1;
        (0..w * h)
            .map(|i| {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                let x = (i % w) as f32;
                let q = ((s >> 41) % 8) as f32 / 8.0;
                0.3 + 0.2 * (x * 0.9).sin() + q * 0.4 + (i / w) as f32 * 0.002
            })
            .collect()
    }

    /// A field of a few coarse levels whose cells sit 0, 1 or 2 `f32` steps
    /// above their level, so a cell the fill raises to `next_up` of its
    /// neighbour lands **exactly** on the height of an unraised cell in the
    /// open queue: the equal-key case RichDEM's tie rule (and the packed
    /// key's `>> 32` read of it) exists for. The smooth `field` above almost
    /// never makes that tie.
    fn field_ulp(w: usize, h: usize, seed: u32) -> Vec<f32> {
        let mut s = seed as u64 | 1;
        (0..w * h)
            .map(|i| {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                let level = 0.3 + ((s >> 40) % 3) as f32 * 0.1 + (i / w) as f32 * 0.0;
                f32::from_bits(level.to_bits() + ((s >> 20) % 3) as u32)
            })
            .collect()
    }

    /// Protects: `build_routing_surface_with` returns the previous form's
    /// surface bit for bit, for both tilts, wrapped and not, on shapes that
    /// include 1- and 2-wide grids (a wrapped step reaches a cell through
    /// both sides) and a wide one. A mutant that packs the index above the
    /// key, drops the `>> 32` of the tie rule, or moves the wrap by one
    /// column fails here.
    #[test]
    fn the_packed_key_surface_matches_the_pair_key_surface() {
        let mut nonflat = 0;
        for (si, &(w, h)) in [(1usize, 9usize), (2, 9), (3, 3), (17, 11), (64, 33), (97, 61)].iter().enumerate() {
            // 40 more tie-rich seeds a shape: the equal-key case is rare per field.
            let tie_rich = (0..40u32).map(|k| field_ulp(w, h, 0x7E57_0000 + k * 101 + si as u32));
            for f in [field(w, h, 0x1234_5678 + si as u32 * 977), field_ulp(w, h, 0x0BAD_CAFE + si as u32 * 31)].into_iter().chain(tie_rich) {
                for world in [false, true] {
                    for tilt in [FillTilt::Breadth, FillTilt::Floor] {
                        for sea in [0.0, 0.45] {
                            let new = build_routing_surface_with(&f, w, h, sea, world, tilt);
                            let old = build_routing_surface_with_reference(&f, w, h, sea, world, tilt);
                            assert!(
                                new.iter().zip(&old).all(|(a, b)| a.to_bits() == b.to_bits()),
                                "surface differs at {w}x{h} world {world} sea {sea}"
                            );
                            if new.iter().zip(&f).any(|(a, b)| a.to_bits() != b.to_bits()) {
                                nonflat += 1;
                            }
                        }
                    }
                }
            }
        }
        assert!(nonflat > 10, "the fixtures must make the fill raise cells ({nonflat} did)");
    }
}
