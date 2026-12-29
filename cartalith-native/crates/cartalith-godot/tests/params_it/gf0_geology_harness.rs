//! **GF-0: the geology-first measurement harness** (`GEOLOGY_FIRST_SCOPE.md`
//! §5 and §7, owner Rulings BH and BJ).
//!
//! It measures; it changes no generated output. Nothing here is called by the
//! engine, and no golden reads it.
//!
//! # What runs
//!
//! - **The metric functions** (`relief_m`, `interior_land`, `spearman`, the
//!   bar functions `b1`...`b8`) take *any* strength map, so they exist before
//!   the lithology model does. GF-1 onward passes the model's `s`; GF-0 passes
//!   the stand-in below.
//! - **The validity controls** run as ordinary fast tests
//!   (`positive_control_*`, `negative_control_*`). A harness that cannot fail
//!   proves nothing, so they are part of `cargo test --workspace`.
//! - **The measurement** is `#[ignore]`d. Run it alone, in release:
//!
//!   ```text
//!   cargo test --release -p cartalith-godot --test params_it -- --ignored --nocapture --test-threads=1 gf0_geology_harness::gf0_bars
//!   cargo test --release -p cartalith-godot --test params_it -- --ignored --nocapture --test-threads=1 gf0_geology_harness::gf0_b9_cost
//!   ```
//!
//!   Optional environment overrides, for a quick smoke run only (the recorded
//!   baseline uses none of them): `GF0_GW` (grid width; height is derived as
//!   the app derives it), `GF0_SEEDS` (comma list), `GF0_EXTENTS` (comma list
//!   of km). An unparsable value panics rather than falling back.
//!
//! # The two arms
//!
//! Arm 1 is today's pipeline at `cartalith_engine::params::defaults()`. Arm 2 needs the lithology
//! model, which does not exist until GF-1, so every bar here is **arm 1's
//! baseline value**. The strength map is a **stand-in**, labelled as one
//! everywhere it prints: `resistance_field` (`compute_resistance`), with
//! "strong" its top quartile and "weak" its bottom quartile over the bar's own
//! population. It is not the control arm the scope defines (that arm runs the
//! GF-1 geology stage with `c = 0`).
//!
//! **Since GF-1** the app's parameters build the rock column and no process
//! reads it, so the harness also prints the control arm: B1 to B3 on the
//! model's own `s` (§5.2's strong `s >= 0.7` / weak `s <= 0.4` split), B4
//! (cap-edge scarps, and its input-selected twin, which this derivation
//! cannot populate), and B10's rock-type count and two-layer share. The
//! stand-in lines above are unchanged, byte for byte.
//!
//! **Since GF-2** the processes can read the column, behind
//! `WorldParams::geology_processes`, which is off in `params::defaults()`
//! until §5.6's bars pass. So arm 1 (`gf0_bars`, `gf0_b9_cost`) is the app's
//! own world -- the GF-1 column, built and read by nothing -- and keeps
//! printing exactly what it printed at GF-1. Arm 2, the treatment, turns the
//! switch on ([`treated`]): `gf2_arms` (B1-B3 on the
//! pre-erosion rock map for both arms, B3 on the stream-power call alone too,
//! B8, B10 and the column's evolution) and `gf2_b9_cost`;
//! `positive_control_through_the_rock_kernel` is the fast controlled check
//! that the rock kernel's effect is visible to the metrics.
//!
//!   ```text
//!   cargo test --release -p cartalith-godot --test params_it -- --ignored --nocapture --test-threads=1 --exact gf0_geology_harness::gf2_arms
//!   cargo test --release -p cartalith-godot --test params_it -- --ignored --nocapture --test-threads=1 --exact gf0_geology_harness::gf2_b9_cost
//!   ```
//!
//! **Since GF-3** the same switch also runs the threshold hillslope stage
//! (`cartalith_erosion::threshold_hillslope`, §4.3), so `gf2_arms`'
//! treatment is GF-2 plus GF-3, and it prints B4 (cap-edge scarps) for both
//! arms, each on its own final column and surface. The command is unchanged.
//!
//! **GF-10 and GF-11** (Rulings BM, BN and BY; `GEOLOGY_FIRST_SCOPE.md` §5.10): the construction and the uplift-driven
//! stage written apart from the engine, with their controls B13 and B14, and GF-11's go/no-go rule. The runs that measured
//! whole arms replayed the HTML's order of the surface processes and went with it (RR-5a, 2026-12-29).
//!
//! **Since GF-7** (the geological clock, `GEOLOGY_FIRST_SCOPE.md` §4.12) the "GF-7"
//! section holds `gf7_clock_sweep` (B1-B4, B8, B10 and B12's rise-with-tau clauses at
//! each tau against the control) and `gf7_b9_cost`, both ignored.
//!
//! Bars that need something only a later milestone provides are printed as
//! **not measurable, with the reason** -- never as a number: B5 (no
//! dissolution pass before GF-5). B7 is measured on an extra, labelled arm with
//! the coastal pass forced on, because arm 1 has it off (Ruling BJ turns it on
//! at GF-4).
//!
//! # Derived surfaces, each obtained without touching the engine
//!
//! - **Pre-erosion surface (B3):** the same seed and parameters with
//!   `carve_rivers = false` and every pass off. On that path nothing after the
//!   volcanism clamp writes `field` (`generate_terrain_inner`: the priming
//!   climate reads it, the `[EROSION]` block is skipped, `passes.any()` is
//!   false), so its final field is exactly the surface the erosion stage
//!   starts from. The harness asserts the two runs share `age_field` and
//!   `plate_id`, which every stage before erosion fixes.

use crate::params;

use cartalith_engine::{generate_terrain, WorldParams, WorldState};

/// `_riverzoom_probe` (since deleted)'s three seeds (also the RV-1 measurement's), then the
/// two golden seeds. `GEOLOGY_FIRST_SCOPE.md` §5.1.
const SEEDS: [i32; 5] = [483_920, 24_601, 71_077_345, 12_345, 314_159];
/// The map extents in km the bars are measured at: the scope's three scales (80, 800 and
/// 8 000 km, `GEOLOGY_FIRST_SCOPE.md` §5.1 'Extents'). B4, B7 and B10 read `km == 800.0`
/// below, so 800 is the one the bars are defined at.
const EXTENTS_KM: [f64; 3] = [80.0, 800.0, 8000.0];
/// The app's default grid: `engine_bridge.gd` requests `grid_w` 2048 and the
/// height `reference_grid_h(2048, false)` = round(2048 x 0.64) = 1311.
const APP_GW: usize = 2048;
/// A population under this is "not measurable on this seed" (§5.1).
const MIN_POP: usize = 100;
/// B1's window: 9 x 9, so a half-width of 4.
const RELIEF_HALF: usize = 4;
/// B1's coast margin: at least 5 cells from the nearest ocean cell.
const COAST_MARGIN: usize = 5;

// ===========================================================================
// Readings
// ===========================================================================

/// One metric's result. `value` is `None` whenever the metric could not be
/// computed, and `reason` says why; a missing value is never printed as a
/// number (`MISTAKES.md`: never encode "no value" as a plausible value).
#[derive(Clone, Debug)]
struct Reading {
    value: Option<f64>,
    /// `(label, cell count)` for every population the value was built from.
    pops: Vec<(&'static str, usize)>,
    reason: Option<String>,
    /// The ratio's numerator and denominator, or whatever else a reader needs
    /// to judge the value. Empty when there is nothing to add.
    detail: String,
}

impl Reading {
    /// A measured reading: `value` set, no reason, empty `detail`. `pops` lists every population
    /// the value was built from, so [`Reading::floored`] and the log can judge it.
    fn ok(value: f64, pops: Vec<(&'static str, usize)>) -> Self {
        Reading { value: Some(value), pops, reason: None, detail: String::new() }
    }
    /// A reading that could not be computed: `value` is `None` and `reason` says why.
    /// The only way to report "not measurable"; it must never carry a number in its place
    /// (`MISTAKES.md`: never encode "no value" as a plausible value).
    fn none(reason: impl Into<String>, pops: Vec<(&'static str, usize)>) -> Self {
        Reading { value: None, pops, reason: Some(reason.into()), detail: String::new() }
    }
    /// Applies the population floor: any population below [`MIN_POP`] makes
    /// the reading "not measurable on this seed", whatever the arithmetic gave.
    fn floored(self) -> Self {
        if let Some(&(label, n)) = self.pops.iter().find(|&&(_, n)| n < MIN_POP) {
            let reason = format!("not measurable on this seed: population `{label}` = {n} < {MIN_POP}");
            return Reading { value: None, pops: self.pops, reason: Some(reason), detail: self.detail };
        }
        self
    }
    /// The log form of a reading: the value to four places with its detail and populations,
    /// or `--` with the reason. A missing value is never printed as a number.
    fn show(&self) -> String {
        let pops = self.pops.iter().map(|(l, n)| format!("{l}={n}")).collect::<Vec<_>>().join(" ");
        match (self.value, &self.reason) {
            (Some(v), _) if !self.detail.is_empty() => format!("{v:.4}  ({})  [{pops}]", self.detail),
            (Some(v), _) => format!("{v:.4}  [{pops}]"),
            (None, Some(r)) => format!("--  ({r})  [{pops}]"),
            (None, None) => format!("--  [{pops}]"),
        }
    }
}

// ===========================================================================
// Field helpers
// ===========================================================================

/// Sliding max and min over a `(2·half+1)` window along one axis. `stride`
/// and `len` describe the axis; `wrap` wraps it (x on a world map).
fn sliding_1d(src: &[f32], dst_max: &mut [f32], dst_min: &mut [f32], gw: usize, gh: usize, half: usize, along_x: bool, wrap: bool) {
    let (outer, len) = if along_x { (gh, gw) } else { (gw, gh) };
    let idx = |o: usize, k: usize| if along_x { o * gw + k } else { k * gw + o };
    for o in 0..outer {
        for k in 0..len {
            let (mut mx, mut mn) = (f32::NEG_INFINITY, f32::INFINITY);
            for d in -(half as i64)..=(half as i64) {
                let kk = k as i64 + d;
                let kk = if wrap {
                    kk.rem_euclid(len as i64)
                } else if kk < 0 || kk >= len as i64 {
                    continue;
                } else {
                    kk
                };
                let v = src[idx(o, kk as usize)];
                if v > mx {
                    mx = v;
                }
                if v < mn {
                    mn = v;
                }
            }
            dst_max[idx(o, k)] = mx;
            dst_min[idx(o, k)] = mn;
        }
    }
}

/// B1's local relief: max − min of the normalised field over a 9 × 9 window,
/// in metres (`m_per_unit` = `peak_m / (1 − sea)`, the Sample panel's
/// `elevation_m` scale). The window is clipped at the map edge, wrapped in x
/// on a world map.
fn relief_m(field: &[f32], gw: usize, gh: usize, world: bool, half: usize, m_per_unit: f64) -> Vec<f32> {
    let n = gw * gh;
    let (mut rmax, mut rmin) = (vec![0f32; n], vec![0f32; n]);
    sliding_1d(field, &mut rmax, &mut rmin, gw, gh, half, true, world);
    let (mut cmax, mut cmin_of_max) = (vec![0f32; n], vec![0f32; n]);
    sliding_1d(&rmax, &mut cmax, &mut cmin_of_max, gw, gh, half, false, false);
    let (mut cmax_of_min, mut cmin) = (vec![0f32; n], vec![0f32; n]);
    sliding_1d(&rmin, &mut cmax_of_min, &mut cmin, gw, gh, half, false, false);
    (0..n).map(|i| ((cmax[i] - cmin[i]) as f64 * m_per_unit) as f32).collect()
}

/// Land cells (water-body class 0) with no ocean cell (class 1) within
/// Chebyshev distance `margin − 1` -- "at least `margin` cells from the coast".
/// Lakes (class 2) are neither in the population nor a coast.
fn interior_land(class: &[u8], gw: usize, gh: usize, world: bool, margin: usize) -> Vec<bool> {
    let n = gw * gh;
    let ocean: Vec<f32> = class.iter().map(|&c| if c == 1 { 1.0 } else { 0.0 }).collect();
    let half = margin.saturating_sub(1);
    let (mut rmax, mut scratch) = (vec![0f32; n], vec![0f32; n]);
    sliding_1d(&ocean, &mut rmax, &mut scratch, gw, gh, half, true, world);
    let (mut near, mut scratch2) = (vec![0f32; n], vec![0f32; n]);
    sliding_1d(&rmax, &mut near, &mut scratch2, gw, gh, half, false, false);
    (0..n).map(|i| class[i] == 0 && near[i] == 0.0).collect()
}

/// Physical slope in degrees, the Sample panel's `grade` formula
/// (`sample_bridge::sample_cell`): `atan(slope_n / gw · m_per_unit / cell_m)`,
/// with `slope_n` from `cartalith_civ::build_slope_field`, which
/// `slope_at_matches_build_slope_field` pins to the panel's own copy.
fn slope_deg(field: &[f32], gw: usize, gh: usize, world: bool, m_per_unit: f64, cell_m: f64) -> Vec<f32> {
    let s = cartalith_civ::build_slope_field(field, gw, gh, world);
    s.iter().map(|&v| ((v as f64 / gw as f64) * m_per_unit / cell_m).atan().to_degrees() as f32).collect()
}

/// Average ranks (ties share the mean of their positions), 1-based.
fn ranks(v: &[f64]) -> Vec<f64> {
    let mut ix: Vec<usize> = (0..v.len()).collect();
    ix.sort_by(|&a, &b| v[a].total_cmp(&v[b]));
    let mut r = vec![0f64; v.len()];
    let mut k = 0;
    while k < ix.len() {
        let mut j = k;
        while j + 1 < ix.len() && v[ix[j + 1]] == v[ix[k]] {
            j += 1;
        }
        let avg = (k + j) as f64 / 2.0 + 1.0;
        for &p in &ix[k..=j] {
            r[p] = avg;
        }
        k = j + 1;
    }
    r
}

/// Spearman's ρ: Pearson's r of the average ranks. `None` when either side
/// has no variance, where ρ is undefined rather than zero.
fn spearman(x: &[f64], y: &[f64]) -> Option<f64> {
    assert_eq!(x.len(), y.len());
    if x.len() < 2 {
        return None;
    }
    let (rx, ry) = (ranks(x), ranks(y));
    let n = rx.len() as f64;
    let (mx, my) = (rx.iter().sum::<f64>() / n, ry.iter().sum::<f64>() / n);
    let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
    for i in 0..rx.len() {
        let (dx, dy) = (rx[i] - mx, ry[i] - my);
        sxy += dx * dy;
        sxx += dx * dx;
        syy += dy * dy;
    }
    if sxx == 0.0 || syy == 0.0 {
        return None;
    }
    Some(sxy / (sxx * syy).sqrt())
}

/// Linear-interpolated quantile of an unsorted sample. `None` when empty.
fn quantile(v: &[f64], q: f64) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.total_cmp(b));
    let pos = q * (s.len() - 1) as f64;
    let (lo, hi) = (pos.floor() as usize, pos.ceil() as usize);
    Some(s[lo] + (s[hi] - s[lo]) * (pos - lo as f64))
}

/// Median of an unsorted sample ([`quantile`] at 0.5); `None` when empty.
fn median(v: &[f64]) -> Option<f64> {
    quantile(v, 0.5)
}

/// Arithmetic mean; `None` when empty, never NaN or 0.
fn mean(v: &[f64]) -> Option<f64> {
    if v.is_empty() {
        None
    } else {
        Some(v.iter().sum::<f64>() / v.len() as f64)
    }
}

/// The stand-in's strong/weak split over a population: strong is `s ≥ Q3`,
/// weak is `s ≤ Q1`, both taken over that population. `None` when the
/// quartiles coincide, where the split cannot separate anything.
fn quartile_split(s: &[f32], pop: &[usize]) -> Option<(f64, f64)> {
    let vals: Vec<f64> = pop.iter().map(|&i| s[i] as f64).collect();
    let (q1, q3) = (quantile(&vals, 0.25)?, quantile(&vals, 0.75)?);
    if q1 >= q3 {
        None
    } else {
        Some((q1, q3))
    }
}

/// splitmix64, for the negative control's permutation. Seeded, so the control
/// is reproducible.
struct Mix(u64);
impl Mix {
    /// One splitmix64 step (Steele, Lea and Flood's published constants `0x9E3779B97F4A7C15`,
    /// `0xBF58476D1CE4E5B9`, `0x94D049BB133111EB`); returns the next 64-bit value.
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

/// The negative control's rock map: `s` with its values shuffled among the
/// population's own cells (Fisher-Yates), everything outside untouched.
fn permuted(s: &[f32], pop: &[usize], seed: u64) -> Vec<f32> {
    let mut out = s.to_vec();
    let mut vals: Vec<f32> = pop.iter().map(|&i| s[i]).collect();
    let mut rng = Mix(seed);
    for k in (1..vals.len()).rev() {
        let j = (rng.next() % (k as u64 + 1)) as usize;
        vals.swap(k, j);
    }
    for (k, &i) in pop.iter().enumerate() {
        out[i] = vals[k];
    }
    out
}

// ===========================================================================
// The bars (§5.2), each on any strength map
// ===========================================================================

/// B1: Spearman ρ between strength and 9 × 9 relief, over `pop`.
fn b1(s: &[f32], relief: &[f32], pop: &[usize]) -> Reading {
    let x: Vec<f64> = pop.iter().map(|&i| s[i] as f64).collect();
    let y: Vec<f64> = pop.iter().map(|&i| relief[i] as f64).collect();
    match spearman(&x, &y) {
        Some(r) => Reading::ok(r, vec![("land>=5 from coast", pop.len())]).floored(),
        None => Reading::none("rho undefined: no variance in one variable", vec![("land>=5 from coast", pop.len())]),
    }
}

/// B2: median slope on strong rock ÷ median on weak rock, selected by the
/// input strength.
fn b2(s: &[f32], slope: &[f32], pop: &[usize]) -> Reading {
    let Some((q1, q3)) = quartile_split(s, pop) else {
        return Reading::none("strength quartiles coincide", vec![("pop", pop.len())]);
    };
    let strong: Vec<f64> = pop.iter().filter(|&&i| s[i] as f64 >= q3).map(|&i| slope[i] as f64).collect();
    let weak: Vec<f64> = pop.iter().filter(|&&i| s[i] as f64 <= q1).map(|&i| slope[i] as f64).collect();
    let pops = vec![("strong", strong.len()), ("weak", weak.len())];
    match (median(&strong), median(&weak)) {
        (Some(a), Some(b)) if b > 0.0 => {
            let mut r = Reading::ok(a / b, pops).floored();
            r.detail = format!("median slope strong {a:.3} deg, weak {b:.3} deg");
            r
        }
        (Some(_), Some(_)) => Reading::none("weak-rock median slope is 0", pops),
        _ => Reading::none("empty population", pops),
    }
}

/// B3: mean erosion depth (pre − final, metres) on weak rock ÷ the same on
/// strong rock.
fn b3(s: &[f32], pre: &[f32], post: &[f32], pop: &[usize], m_per_unit: f64) -> Reading {
    let Some((q1, q3)) = quartile_split(s, pop) else {
        return Reading::none("strength quartiles coincide", vec![("pop", pop.len())]);
    };
    let depth = |i: usize| (pre[i] as f64 - post[i] as f64) * m_per_unit;
    let weak: Vec<f64> = pop.iter().filter(|&&i| s[i] as f64 <= q1).map(|&i| depth(i)).collect();
    let strong: Vec<f64> = pop.iter().filter(|&&i| s[i] as f64 >= q3).map(|&i| depth(i)).collect();
    let pops = vec![("weak", weak.len()), ("strong", strong.len())];
    match (mean(&weak), mean(&strong)) {
        // A ratio of depths means something only when both are depths: a
        // non-positive mean is net raising (rebound, deposition), and a ratio
        // with it is a sign, not a contrast.
        (Some(a), Some(b)) if a > 0.0 && b > 0.0 => {
            let mut r = Reading::ok(a / b, pops).floored();
            r.detail = format!("mean depth weak {a:.2} m, strong {b:.2} m");
            r
        }
        (Some(a), Some(b)) => Reading::none(
            format!("ratio undefined: mean depth weak {a:.2} m, strong {b:.2} m (a non-positive mean is net raising)"),
            pops,
        ),
        _ => Reading::none("empty population", pops),
    }
}

// ===========================================================================
// GF-1: the column's own bars (control arm: the column exists, no process
// reads it)
// ===========================================================================

/// §5.2's own strong/weak split of the model's `s`: strong `s ≥ 0.7`, weak
/// `s ≤ 0.4` (B2's definition). Fixed thresholds, not quartiles: the model's
/// `s` takes eleven values, and its quartiles can coincide.
const S_STRONG: f32 = 0.7;
/// §5.2's weak side of the same split: `s <= 0.4` (see [`S_STRONG`]).
const S_WEAK: f32 = 0.4;

/// `median(num) / median(den)` (or the means with `use_mean`) as a [`Reading`], floored by
/// [`MIN_POP`]. A side that is empty gives "empty population"; a side that is zero or
/// negative gives "ratio undefined" with the values, because a ratio of non-positive
/// numbers is a sign, not a contrast. `what` labels the printed detail.
fn ratio_reading(num: &[f64], den: &[f64], pops: Vec<(&'static str, usize)>, what: &str, use_mean: bool) -> Reading {
    let (a, b) = if use_mean { (mean(num), mean(den)) } else { (median(num), median(den)) };
    match (a, b) {
        (Some(a), Some(b)) if a > 0.0 && b > 0.0 => {
            let mut r = Reading::ok(a / b, pops).floored();
            r.detail = format!("{what} {a:.3} / {b:.3}");
            r
        }
        (Some(a), Some(b)) => Reading::none(format!("ratio undefined: {what} {a:.3} / {b:.3} (non-positive)"), pops),
        _ => Reading::none("empty population", pops),
    }
}

/// B2 on the model's `s`, §5.2's split.
fn b2_model(s: &[f32], slope: &[f32], pop: &[usize]) -> Reading {
    let strong: Vec<f64> = pop.iter().filter(|&&i| s[i] >= S_STRONG).map(|&i| slope[i] as f64).collect();
    let weak: Vec<f64> = pop.iter().filter(|&&i| s[i] <= S_WEAK).map(|&i| slope[i] as f64).collect();
    let pops = vec![("strong s>=0.7", strong.len()), ("weak s<=0.4", weak.len())];
    ratio_reading(&strong, &weak, pops, "median slope deg strong/weak", false)
}

/// B1′ (Ruling IU item 2, adopted 2026-12-05; `GEOLOGY_FIRST_SCOPE.md` §7 "GF-9 after Ruling IR"): Spearman ρ
/// between the input strength `s` and Δrelief = treatment − control local relief, over `pop`. Why a
/// difference: both arms share the tectonic and height-remap relief, which B1 alone measured (control ρ −0.25
/// to −0.38 on 2026-11-30); the difference cancels it, so ρ reads only what the switch under test moved. It
/// must never be read on two different worlds (different seed or extent): the cancellation is the point.
fn b1_prime(s: &[f32], relief_c: &[f32], relief_t: &[f32], pop: &[usize]) -> Reading {
    let d: Vec<f32> = relief_t.iter().zip(relief_c).map(|(t, c)| t - c).collect();
    b1(s, &d, pop)
}

/// B3 on the model's `s`, §5.2's split.
fn b3_model(s: &[f32], pre: &[f32], post: &[f32], pop: &[usize], m_per_unit: f64) -> Reading {
    let depth = |i: usize| (pre[i] as f64 - post[i] as f64) * m_per_unit;
    let weak: Vec<f64> = pop.iter().filter(|&&i| s[i] <= S_WEAK).map(|&i| depth(i)).collect();
    let strong: Vec<f64> = pop.iter().filter(|&&i| s[i] >= S_STRONG).map(|&i| depth(i)).collect();
    let pops = vec![("weak s<=0.4", weak.len()), ("strong s>=0.7", strong.len())];
    ratio_reading(&weak, &strong, pops, "mean depth m weak/strong", true)
}

/// The exposed rock index per cell (`u8::MAX` where the column has none),
/// through the column's own exposure rule.
fn exposed_map(col: &cartalith_terrain::geology::GeologyColumn, field: &[f32], sea: f64, peak_m: f64) -> Vec<u8> {
    let r = cartalith_terrain::geology::m_to_norm(cartalith_terrain::geology::R_EXPOSE_M, sea, peak_m) as f32;
    (0..field.len()).map(|i| col.exposed(i, field[i], r).map_or(u8::MAX, |k| k as u8)).collect()
}

/// B4: median slope at cap-edge cells ÷ median slope of substrate-exposed
/// cells within 5 cells of one; the share of cap-edge cells in land's top
/// slope decile; and the input-selected twin (two-layer against single-layer
/// cells of the same top rock, median over rocks of the per-rock ratio of
/// median slopes). Land is water-body class 0.
fn b4(
    col: &cartalith_terrain::geology::GeologyColumn,
    exposed: &[u8],
    slope: &[f32],
    class: &[u8],
    gw: usize,
    gh: usize,
    world: bool,
) -> (Reading, Option<f64>, Reading) {
    let n = gw * gh;
    let land = |i: usize| class[i] == 0;
    let mut edge = vec![false; n];
    for i in 0..n {
        if !land(i) || col.substrate(i).is_none() {
            continue;
        }
        let (x, y) = (i % gw, i / gw);
        let mut nb = Vec::with_capacity(4);
        if x > 0 {
            nb.push(i - 1);
        } else if world {
            nb.push(i + gw - 1);
        }
        if x + 1 < gw {
            nb.push(i + 1);
        } else if world {
            nb.push(i + 1 - gw);
        }
        if y > 0 {
            nb.push(i - gw);
        }
        if y + 1 < gh {
            nb.push(i + gw);
        }
        edge[i] = nb.iter().any(|&j| exposed[j] != u8::MAX && exposed[j] != exposed[i]);
    }
    let edge_f: Vec<f32> = edge.iter().map(|&e| if e { 1.0 } else { 0.0 }).collect();
    let (mut rmax, mut s1) = (vec![0f32; n], vec![0f32; n]);
    sliding_1d(&edge_f, &mut rmax, &mut s1, gw, gh, 5, true, world);
    let (mut near, mut s2) = (vec![0f32; n], vec![0f32; n]);
    sliding_1d(&rmax, &mut near, &mut s2, gw, gh, 5, false, false);
    let edge_slope: Vec<f64> = (0..n).filter(|&i| edge[i]).map(|i| slope[i] as f64).collect();
    let sub_slope: Vec<f64> = (0..n)
        .filter(|&i| land(i) && !edge[i] && near[i] > 0.0 && col.substrate(i).is_some_and(|(r, _)| exposed[i] == r as u8))
        .map(|i| slope[i] as f64)
        .collect();
    let main = ratio_reading(
        &edge_slope,
        &sub_slope,
        vec![("cap-edge cells", edge_slope.len()), ("substrate cells within 5", sub_slope.len())],
        "median slope deg edge/substrate",
        false,
    );
    let land_slopes: Vec<f64> = (0..n).filter(|&i| land(i)).map(|i| slope[i] as f64).collect();
    let top_decile = quantile(&land_slopes, 0.9)
        .filter(|_| edge_slope.len() >= MIN_POP)
        .map(|p90| edge_slope.iter().filter(|&&v| v >= p90).count() as f64 / edge_slope.len() as f64);
    // The twin, selected by input only.
    let mut ratios = Vec::new();
    let mut used = Vec::new();
    for k in 0..cartalith_terrain::geology::ROCK_COUNT as u8 {
        let two: Vec<f64> =
            (0..n).filter(|&i| land(i) && col.rock_top[i] == k && col.substrate(i).is_some()).map(|i| slope[i] as f64).collect();
        let one: Vec<f64> =
            (0..n).filter(|&i| land(i) && col.rock_top[i] == k && col.substrate(i).is_none()).map(|i| slope[i] as f64).collect();
        if two.len() >= MIN_POP && one.len() >= MIN_POP {
            if let (Some(a), Some(b)) = (median(&two), median(&one)) {
                if b > 0.0 {
                    ratios.push(a / b);
                    used.push(format!("{} {:.3}", cartalith_terrain::geology::ROCK_PROPS[k as usize].name, a / b));
                }
            }
        }
    }
    let twin = match median(&ratios) {
        Some(v) => {
            let mut r = Reading::ok(v, vec![("rocks with both groups >= 100", ratios.len())]);
            r.detail = used.join("; ");
            r
        }
        None => Reading::none("no top rock has >= 100 two-layer and >= 100 single-layer land cells", vec![("rocks", 0)]),
    };
    (main.floored(), top_decile, twin)
}

/// B7: land cells lost to the sea per coastline cell, weak ÷ strong.
/// `coast` is the land cells 4-adjacent to ocean in the world without the
/// pass; `lost` is every cell that was land there and is below sea after.
fn b7(s: &[f32], coast: &[usize], lost: &[usize]) -> Reading {
    let Some((q1, q3)) = quartile_split(s, coast) else {
        return Reading::none("strength quartiles coincide on the coastline", vec![("coast", coast.len())]);
    };
    let cw = coast.iter().filter(|&&i| s[i] as f64 <= q1).count();
    let cs = coast.iter().filter(|&&i| s[i] as f64 >= q3).count();
    let lw = lost.iter().filter(|&&i| s[i] as f64 <= q1).count();
    let ls = lost.iter().filter(|&&i| s[i] as f64 >= q3).count();
    let pops = vec![("coast weak", cw), ("coast strong", cs), ("lost weak", lw), ("lost strong", ls)];
    if cw < MIN_POP || cs < MIN_POP {
        return Reading::none("not measurable on this seed: a coastline population is under 100", pops);
    }
    if ls == 0 {
        return Reading::none("no strong-rock land lost, so the ratio is unbounded", pops);
    }
    Reading::ok((lw as f64 / cw as f64) / (ls as f64 / cs as f64), pops)
}

/// B8's three RV-1 metrics, on the rivers `get_rivers(1)` draws from
/// (`cartalith_hydrology::river_entities`, min order 1) and the water-body
/// classification `sample_cell` reads:
/// `(ocean cells on river paths, % of river path cells that are lake,
/// count of 4-connected lakes of 1-3 cells, river path cells)`.
///
/// One disclosed difference from `_riverzoom_probe` (since deleted): the probe skips rivers
/// the Godot-side draw plan marks `parallel_of` or leaves without
/// `width_cells`. That plan is built in `lib.rs` from `WorldGen` state a test
/// cannot construct, so this counts every traced run -- a superset.
fn b8(ws: &WorldState, class: &[u8], gw: usize, gh: usize, km: f64) -> (usize, Option<f64>, usize, usize) {
    let (Some(order), Some(ch)) = (ws.stream_order.as_ref(), ws.channels.as_ref()) else {
        return (0, None, 0, 0);
    };
    let rivers = cartalith_hydrology::river_entities(
        order,
        &ch.recv,
        &ws.flow_discharge,
        &ws.field,
        gw,
        gh,
        1,
        cartalith_hydrology::river_flow_thresh(gw, gh, gw, km),
        cartalith_hydrology::river_width_scale_k(km),
        false,
    );
    let (mut cells, mut ocean, mut lake) = (0usize, 0usize, 0usize);
    for r in &rivers {
        // The probe's own walk: every point but the last (the trunk's or the
        // sea cell).
        for &(x, y) in r.pts.iter().take(r.pts.len().saturating_sub(1)) {
            let i = (y as usize).min(gh - 1) * gw + (x as usize).min(gw - 1);
            cells += 1;
            match class[i] {
                1 => ocean += 1,
                2 => lake += 1,
                _ => {}
            }
        }
    }
    // `_lake_totals`' 4-connected lake bodies of 1-3 cells.
    let mut seen = vec![false; gw * gh];
    let mut small = 0usize;
    let mut stack = Vec::new();
    for s0 in 0..gw * gh {
        if class[s0] != 2 || seen[s0] {
            continue;
        }
        seen[s0] = true;
        stack.push(s0);
        let mut k = 0usize;
        while let Some(i) = stack.pop() {
            k += 1;
            let (x, y) = (i % gw, i / gw);
            let mut push = |j: usize| {
                if class[j] == 2 && !seen[j] {
                    seen[j] = true;
                    stack.push(j);
                }
            };
            if x > 0 {
                push(i - 1);
            }
            if x + 1 < gw {
                push(i + 1);
            }
            if y > 0 {
                push(i - gw);
            }
            if y + 1 < gh {
                push(i + gw);
            }
        }
        if k <= 3 {
            small += 1;
        }
    }
    let pct = if cells > 0 { Some(100.0 * lake as f64 / cells as f64) } else { None };
    (ocean, pct, small, cells)
}

// ===========================================================================
// Validity controls (fast; part of the ordinary suite)
// ===========================================================================

/// A synthetic fixture whose answer is known by construction: 64-cell blocks
/// in a checkerboard, strong (`s` = 0.9) and weak (`s` = 0.2); the surface is
/// a flat plateau plus white noise whose amplitude is proportional to `s`, so
/// relief and slope are high exactly where the rock is strong; the "final"
/// surface is lowered by `0.01 + 0.03·(1 − s)`, so weak rock is lowered more.
/// No ocean, so every cell at least 5 from the edge is in B1's population.
///
/// This controls the **metric code** -- windowing, ranking, the quartile
/// split, units. GF-0 has no treatment to run it through; GF-2 re-runs the
/// same fixture through the rock-reading kernel (`GEOLOGY_FIRST_SCOPE.md` §7).
fn fixture(gw: usize, gh: usize) -> (Vec<f32>, Vec<f32>, Vec<f32>, Vec<u8>) {
    let mut rng = Mix(0x6f0);
    let (mut s, mut pre, mut post) = (vec![0f32; gw * gh], vec![0f32; gw * gh], vec![0f32; gw * gh]);
    for y in 0..gh {
        for x in 0..gw {
            let i = y * gw + x;
            let strong = ((x / 64) + (y / 64)) % 2 == 0;
            s[i] = if strong { 0.9 } else { 0.2 };
            let u = (rng.next() >> 11) as f64 / (1u64 << 53) as f64;
            pre[i] = (0.7 + 0.05 * s[i] as f64 * u) as f32;
            post[i] = (pre[i] as f64 - (0.01 + 0.03 * (1.0 - s[i] as f64))) as f32;
        }
    }
    (s, pre, post, vec![0u8; gw * gh])
}

/// The indices of the true cells of `mask`, in order: the population form every bar takes.
fn pop_of(mask: &[bool]) -> Vec<usize> {
    mask.iter().enumerate().filter(|&(_, &m)| m).map(|(i, _)| i).collect()
}

/// Protects: the B1/B2/B3 metric code (windowing, ranking, quartile split, units) on a fixture
/// whose answer is built in: B1 rho > 0.5, the sign flipping when strength is inverted, B2 > 1.5,
/// and B3 recovering the built ratio 0.034 / 0.013. A harness that cannot see a known effect
/// proves nothing about a real one.
#[test]
fn positive_control_b1_b2_b3_see_a_built_in_effect() {
    let (gw, gh) = (256, 192);
    let (s, pre, post, class) = fixture(gw, gh);
    let mpu = 4000.0 / (1.0 - 0.42);
    let pop = pop_of(&interior_land(&class, gw, gh, false, COAST_MARGIN));
    assert_eq!(pop.len(), gw * gh, "no ocean in the fixture, so every cell is interior land");
    let relief = relief_m(&post, gw, gh, false, RELIEF_HALF, mpu);
    let r1 = b1(&s, &relief, &pop).value.expect("B1 must be measurable on the fixture");
    assert!(r1 > 0.5, "the positive control must give B1 rho > 0.5 (GEOLOGY_FIRST_SCOPE §5.1); got {r1}");
    // Sign twin: the same fixture with strength inverted must read the
    // opposite way, or the metric is blind to direction.
    let inv: Vec<f32> = s.iter().map(|&v| 1.1 - v).collect();
    let r1i = b1(&inv, &relief, &pop).value.unwrap();
    assert!(r1i < -0.5, "inverted strength must invert rho; got {r1i}");
    let slope = slope_deg(&post, gw, gh, false, mpu, 390.625);
    let r2 = b2(&s, &slope, &pop).value.expect("B2 must be measurable on the fixture");
    assert!(r2 > 1.5, "strong rock is built rougher, so B2 must exceed 1.5; got {r2}");
    let r3 = b3(&s, &pre, &post, &pop, mpu).value.expect("B3 must be measurable on the fixture");
    // Built: weak lowered 0.01 + 0.03·0.8 = 0.034, strong 0.01 + 0.03·0.1 =
    // 0.013 (normalised units), so the ratio is 0.034 / 0.013.
    assert!((r3 - 0.034 / 0.013).abs() < 1e-3, "B3 must recover the built ratio 2.615; got {r3}");
}

/// Protects: the harness not inventing an effect: with the fixture's rock map shuffled among its
/// own cells (a permutation, checked to keep the multiset and to move something) B1 reads
/// |rho| < 0.05 and B3 reads within 0.1 of 1.
#[test]
fn negative_control_a_permuted_rock_map_reads_no_effect() {
    let (gw, gh) = (256, 192);
    let (s, pre, post, class) = fixture(gw, gh);
    let mpu = 4000.0 / (1.0 - 0.42);
    let pop = pop_of(&interior_land(&class, gw, gh, false, COAST_MARGIN));
    let relief = relief_m(&post, gw, gh, false, RELIEF_HALF, mpu);
    let sp = permuted(&s, &pop, 17);
    // The permutation must keep the population's values (a shuffle, not a
    // resample) and must actually move them.
    let mut a: Vec<f32> = pop.iter().map(|&i| s[i]).collect();
    let mut b: Vec<f32> = pop.iter().map(|&i| sp[i]).collect();
    assert_ne!(a, b, "the permutation moved nothing");
    a.sort_by(|x, y| x.total_cmp(y));
    b.sort_by(|x, y| x.total_cmp(y));
    assert_eq!(a, b, "a permutation must keep the multiset of values");
    let r = b1(&sp, &relief, &pop).value.unwrap();
    assert!(r.abs() < 0.05, "a permuted rock map must read |rho| < 0.05 (GEOLOGY_FIRST_SCOPE §5.1); got {r}");
    let r3 = b3(&sp, &pre, &post, &pop, mpu).value.unwrap();
    assert!((r3 - 1.0).abs() < 0.1, "a permuted rock map must read B3 near 1; got {r3}");
}

/// Protects: B1′'s difference metric ([`b1_prime`]). On the fixture the control already has relief tracking
/// strength (B1 alone reads > 0.5 there); the treatment amplifies the strong rock's roughness, so Δrelief grows
/// with `s` and B1′ must read > 0.5; the identity arm (treatment = control) must read "not measurable" (no
/// variance in Δrelief), never a number; a permuted rock map must read |ρ| < 0.05. A mutant that reads the
/// treatment's relief alone passes the first clause but reads the control's ρ on the identity arm.
#[test]
fn b1_prime_reads_only_what_the_treatment_moved() {
    let (gw, gh) = (256, 192);
    let (s, pre, _, class) = fixture(gw, gh);
    let mpu = 4000.0 / (1.0 - 0.42);
    let pop = pop_of(&interior_land(&class, gw, gh, false, COAST_MARGIN));
    let rel_c = relief_m(&pre, gw, gh, false, RELIEF_HALF, mpu);
    let treat: Vec<f32> = pre.iter().zip(&s).map(|(&z, &si)| 0.7 + (z - 0.7) * (1.0 + 2.0 * si)).collect();
    let rel_t = relief_m(&treat, gw, gh, false, RELIEF_HALF, mpu);
    let r = b1_prime(&s, &rel_c, &rel_t, &pop).value.expect("B1′ measurable on the fixture");
    assert!(r > 0.5, "amplified strong-rock relief must read B1′ > 0.5; got {r}");
    let same = b1_prime(&s, &rel_c, &rel_c, &pop);
    assert!(same.value.is_none(), "no change between the arms must be 'not measurable', got {:?}", same.value);
    let rp = b1_prime(&permuted(&s, &pop, 31), &rel_c, &rel_t, &pop).value.unwrap();
    assert!(rp.abs() < 0.05, "a permuted rock map must read |B1′| < 0.05; got {rp}");
}

/// Protects: the metric helpers on inputs checked by hand: Spearman (monotone 1, reversed -1,
/// ties averaged, no variance undefined), `relief_m` on a single spike, `interior_land` against
/// an ocean column, `quantile` interpolation, and the population floor turning a value into
/// "not measurable".
#[test]
fn metric_helpers_hold_on_hand_checked_inputs() {
    // Spearman: a monotone transform is 1, a reversed one -1, ties averaged.
    let x = [1.0, 2.0, 3.0, 4.0, 5.0];
    assert_eq!(spearman(&x, &[10.0, 20.0, 30.0, 40.0, 50.0]), Some(1.0));
    assert_eq!(spearman(&x, &[5.0, 4.0, 3.0, 2.0, 1.0]), Some(-1.0));
    assert_eq!(ranks(&[3.0, 1.0, 3.0, 2.0]), vec![3.5, 1.0, 3.5, 2.0]);
    assert_eq!(spearman(&x, &[1.0, 1.0, 1.0, 1.0, 1.0]), None, "no variance must be undefined, not 0");
    // Relief: a single 1.0 spike in zeros reads 1.0·mpu within 4 cells of it
    // and 0 beyond, clipped at the edge.
    let (gw, gh) = (20, 12);
    let mut f = vec![0f32; gw * gh];
    f[6 * gw + 10] = 1.0;
    let r = relief_m(&f, gw, gh, false, 4, 100.0);
    assert_eq!(r[6 * gw + 14], 100.0);
    assert_eq!(r[6 * gw + 15], 0.0);
    assert_eq!(r[2 * gw + 10], 100.0);
    assert_eq!(r[1 * gw + 10], 0.0);
    // Interior land: an ocean column at x = 0 excludes x = 0..=4 and keeps x = 5.
    let mut class = vec![0u8; gw * gh];
    for y in 0..gh {
        class[y * gw] = 1;
    }
    let m = interior_land(&class, gw, gh, false, 5);
    assert!(!m[3 * gw + 4]);
    assert!(m[3 * gw + 5]);
    // Quantile: linear interpolation.
    assert_eq!(quantile(&[0.0, 10.0], 0.25), Some(2.5));
    assert_eq!(quantile(&[], 0.5), None);
    // The population floor turns a value into "not measurable".
    assert!(Reading::ok(0.9, vec![("x", 99)]).floored().value.is_none());
    assert_eq!(Reading::ok(0.9, vec![("x", 100)]).floored().value, Some(0.9));
}

// ===========================================================================
// The measurement (ignored; run alone, in release)
// ===========================================================================

/// A comma list from environment variable `key`, or `default` when it is unset. An
/// unparsable element panics rather than falling back, so a typo cannot silently run the
/// wrong seeds, extents or ages.
fn env_list<T: std::str::FromStr>(key: &str, default: &[T]) -> Vec<T>
where
    T: Clone,
{
    match std::env::var(key) {
        Ok(v) => v
            .split(',')
            .map(|t| t.trim().parse::<T>().unwrap_or_else(|_| panic!("{key}: cannot parse `{t}`")))
            .collect(),
        Err(_) => default.to_vec(),
    }
}

/// The grid under test: `GF0_GW` wide (default [`APP_GW`]) with the height derived as the app
/// derives it (`reference_grid_h`: round(0.64 x width), at least 4).
fn grid() -> (usize, usize) {
    let gw = match std::env::var("GF0_GW") {
        Ok(v) => v.parse::<usize>().unwrap_or_else(|_| panic!("GF0_GW: cannot parse `{v}`")),
        Err(_) => APP_GW,
    };
    // `reference_grid_h(gw, false)` in `cartalith_engine::params`.
    (gw, ((gw as f64 * 0.64).round() as usize).max(4))
}

/// `params::defaults()` (the app's own world, arm 1) at the given seed, extent and grid.
/// It never sets a geology switch; callers assert the ones they depend on.
fn app_params(seed: i32, km: f64, gw: usize, gh: usize) -> WorldParams {
    app_params_world(seed, km, gw, gh, today_world())
}

/// [`app_params`] with the world chosen by the caller: `today` keeps the orogen relief and the height
/// remap as `params::defaults()` sets them (GF-9), otherwise both are off (every GF table before GF-9).
fn app_params_world(seed: i32, km: f64, gw: usize, gh: usize, today: bool) -> WorldParams {
    let mut p = params::defaults();
    p.gw = gw;
    p.gh = gh;
    p.tect.seed = seed;
    p.map_width_km = km;
    // R1.5's fixes stay OFF here: every GF bar was measured with the older craters and volcanoes. (Until RR-5 also on the
    // HTML's order of the surface processes; that order is gone, so the older tables cannot be measured again.)
    (p.crater.own_age, p.volc.age_weathering) = (false, false);
    // And SW-2's: the sediments, the lifted beds and the sunken calderas (C-10, C-8, C-9).
    (p.geology_cover, p.rebound_lifts_beds, p.collapse_below_sea) = (false, false, false);
    // And C-4 (on in the app since 2026-12-26): the replay does not wear the country by its rock.
    p.relief_reads_rock = false;
    // And C-7 (on in the app since 2026-12-27): off as the others are.
    p.volc.young_after_ice = false;
    // And C-11, the lava's course and C-13 (on in the app since 2026-12-27): the replay knows no height limit and no settled sea floor.
    (p.volc.height_limit, p.volc.lava_course, p.sea_floor_earth) = (false, false, false);
    // The orogen relief term (Ruling CU item 1) and the height remap (`hypsometry_earth`, Ruling IH) stay OFF: the bars in
    // `GEOLOGY_FIRST_SCOPE.md` were measured on smooth belts and linear land heights. `GF0_TODAY=1` keeps both as the app has them
    // (GF-9, Ruling EA item 5).
    if !today {
        p.tect.orogen_relief = false;
        p.hypsometry_earth = false;
    }
    // GF-5's karst and GF-6's rock-dependent carve width stay OFF too: every GF table before 2026-12-05 was measured without them. A
    // measurement that wants the app's world turns them back on ([`gf2_arms`] with `GF0_TODAY=1`).
    p.geology_karst = false;
    p.geology_carve = false;
    p
}

/// `GF0_TODAY=1`: measure on today's `params::defaults()` world (orogen relief and the height remap as the
/// app ships them) rather than the smooth-belt, linear-height world the GF tables up to 2026-10 used. Any
/// other value panics, so a typo cannot silently measure the old world.
fn today_world() -> bool {
    match std::env::var("GF0_TODAY").as_deref() {
        Err(_) | Ok("0") => false,
        Ok("1") => true,
        Ok(v) => panic!("GF0_TODAY={v}: expected 0 or 1"),
    }
}

/// A metric to three places, or `--` when it is not measurable.
fn fmt_opt(v: Option<f64>) -> String {
    v.map(|x| format!("{x:.3}")).unwrap_or_else(|| "--".into())
}

/// The GF-0 baseline: B1-B10 on arm 1 (the app's own world) at every seed and extent, printed
/// with the stand-in strength, the model's `s`, a permuted negative control and the extra
/// coastal arm for B7. See the module header for the command.
///
/// Protects: only the measurement's own validity, never a bar's value. It panics if the
/// pre-erosion run diverged before erosion (`age_field`, `plate_id`), if `passes.any()` is true
/// with glacial off, if kernel + rebound + clamp does not reproduce the generated world bit for
/// bit (on the same world without volcanoes, [`glacial_twin_is_exact`]), if the permuted negative control reads |B1| >= 0.05, or if the same seed twice is not
/// byte-identical (fields and the column).
#[test]
#[ignore = "GF-0 measurement: minutes at 2048x1311; run alone in release (see the module doc)"]
fn gf0_bars() {
    let (gw, gh) = grid();
    let seeds = env_list("GF0_SEEDS", &SEEDS);
    let extents = env_list("GF0_EXTENTS", &EXTENTS_KM);
    println!("GF-0 baseline, arm 1 (today's pipeline, cartalith_engine::params::defaults), grid {gw}x{gh}");
    println!("strength stand-in: resistance_field; strong = top quartile, weak = bottom quartile of each bar's population");
    println!("NOT the scope's control arm (that needs GF-1's column with c = 0).");
    println!("GF-1: the column exists and no process reads it, so every 'control arm' line below IS the control arm (c = 0, no new stages).");
    println!("GF-2: arm 1 is params::defaults() with geology_processes off (the GF-1 world); the treatment arm is gf2_arms.");
    for &km in &extents {
        for &seed in &seeds {
            let p = app_params(seed, km, gw, gh);
            let world = p.world;
            let ws = generate_terrain(&p);
            let sea = ws.sea_level;
            let mpu = p.peak_m / (1.0 - sea);
            let cell_m = km * 1000.0 / gw as f64;
            let class = cartalith_civ::build_water_bodies(&ws.field, gw, gh, sea, world, Some(&ws.rainfall)).classification;
            let s: &[f32] = &ws.resistance_field;
            let col = ws.geology.column().expect("params::defaults() runs the geology model (Ruling BH)");
            let exposed = exposed_map(col, &ws.field, sea, p.peak_m);
            let s_model: Vec<f32> = exposed
                .iter()
                .map(|&k| cartalith_terrain::geology::ROCK_PROPS.get(k as usize).map_or(f32::NAN, |r| r.s))
                .collect();

            // Pre-erosion surface: carve off, passes off.
            let mut pp = p.clone();
            pp.carve_rivers = false;
            pp.passes = cartalith_engine::ErosionPassParams::off();
            let pre_ws = generate_terrain(&pp);
            assert_eq!(*pre_ws.age_field, *ws.age_field, "pre-erosion run diverged before erosion");
            assert_eq!(pre_ws.plate_id, ws.plate_id, "pre-erosion run diverged before erosion");

            let pop = pop_of(&interior_land(&class, gw, gh, world, COAST_MARGIN));
            let relief = relief_m(&ws.field, gw, gh, world, RELIEF_HALF, mpu);
            let slope = slope_deg(&ws.field, gw, gh, world, mpu, cell_m);

            println!("\n==== seed {seed}  extent {km} km  (cell {cell_m:.1} m, sea {sea:.3}, peak {} m) ====", p.peak_m);
            let r1 = b1(s, &relief, &pop);
            let r2 = b2(s, &slope, &pop);
            let r3 = b3(s, &pre_ws.field, &ws.field, &pop, mpu);
            println!("B1 rho(strength, 9x9 relief m)      {}", r1.show());
            println!("B2 median slope strong/weak         {}", r2.show());
            println!("B3 mean erosion depth weak/strong   {}", r3.show());
            println!("   control arm (GF-1 model s of the exposed rock; strong s>=0.7, weak s<=0.4):");
            println!("   B1 {}", b1(&s_model, &relief, &pop).show());
            println!("   B2 {}", b2_model(&s_model, &slope, &pop).show());
            println!("   B3 {}", b3_model(&s_model, &pre_ws.field, &ws.field, &pop, mpu).show());
            // Negative control on the real world: the same bars on a permuted
            // rock map.
            let sp = permuted(s, &pop, seed as u64 ^ 0x6f0);
            let n1 = b1(&sp, &relief, &pop);
            let n2 = b2(&sp, &slope, &pop);
            let n3 = b3(&sp, &pre_ws.field, &ws.field, &pop, mpu);
            let n1_ok = n1.value.map(|v| v.abs() < 0.05);
            println!(
                "   negative control (permuted): B1 {}  B2 {}  B3 {}  |B1|<0.05: {}",
                fmt_opt(n1.value),
                fmt_opt(n2.value),
                fmt_opt(n3.value),
                match n1_ok {
                    Some(true) => "PASS",
                    Some(false) => "FAIL",
                    None => "not measurable",
                }
            );
            if let Some(false) = n1_ok {
                panic!("negative control failed on seed {seed} at {km} km: B1 permuted rho {:?}", n1.value);
            }
            let (r4, r4_decile, r4_twin) = b4(col, &exposed, &slope, &class, gw, gh, world);
            println!("B4 cap-edge scarps (control arm)    {}", r4.show());
            println!("   share of cap-edge cells in land's top slope decile: {}", fmt_opt(r4_decile));
            println!("   input-selected twin, two-layer/single-layer same top rock: {}", r4_twin.show());
            println!("B5 karst on soluble rock            --  (not measurable: no dissolution pass exists before GF-5)");

            println!("B6 glacial lowering weak/strong      --  (not measurable from outside: the rivers carve after the ice, so no finished world is the land the ice left)");

            // B7: an extra arm with the coastal pass on (800 km only, where
            // the bar applies).
            if km == 800.0 {
                let mut cp = p.clone();
                cp.passes.coastal = true;
                let c_ws = generate_terrain(&cp);
                let coast: Vec<usize> = (0..gw * gh)
                    .filter(|&i| {
                        if class[i] != 0 {
                            return false;
                        }
                        let (x, y) = (i % gw, i / gw);
                        (x > 0 && class[i - 1] == 1)
                            || (x + 1 < gw && class[i + 1] == 1)
                            || (y > 0 && class[i - gw] == 1)
                            || (y + 1 < gh && class[i + gw] == 1)
                    })
                    .collect();
                let lost: Vec<usize> =
                    (0..gw * gh).filter(|&i| class[i] == 0 && (c_ws.field[i] as f64) < sea).collect();
                let r7 = b7(s, &coast, &lost);
                println!("B7 coastal loss/coast cell weak/strong {}  (extra arm: arm 1 + passes.coastal = true; arm 1 itself has the pass off)", r7.show());
            } else {
                println!("B7 coastal retreat                  --  (bar is defined at 800 km; the extra coastal arm runs there only)");
            }

            // B8: RV-1's hydrology guards.
            let (ocean, lake_pct, small, cells) = b8(&ws, &class, gw, gh, km);
            println!(
                "B8 ocean cells on river paths {ocean}; river path cells that are lake {} % (of {cells}); 1-3-cell lakes {small}",
                fmt_opt(lake_pct)
            );

            // Land slope distribution (settles §4.3's expectation).
            let land: Vec<f64> = (0..gw * gh).filter(|&i| class[i] == 0).map(|i| slope[i] as f64).collect();
            let over40 = land.iter().filter(|&&v| v > 40.0).count();
            println!(
                "slope deg over land (n={}): p50 {} p90 {} p99 {} p99.9 {} max {}; share > 40 deg {:.5}",
                land.len(),
                fmt_opt(quantile(&land, 0.5)),
                fmt_opt(quantile(&land, 0.9)),
                fmt_opt(quantile(&land, 0.99)),
                fmt_opt(quantile(&land, 0.999)),
                fmt_opt(quantile(&land, 1.0)),
                over40 as f64 / land.len().max(1) as f64
            );

            // B10 at 800 km: determinism, and the (legacy) class shares.
            if km == 800.0 {
                let again = generate_terrain(&p);
                let same = *again.field == *ws.field
                    && *again.temperature == *ws.temperature
                    && *again.rainfall == *ws.rainfall
                    && *again.flow_discharge == *ws.flow_discharge
                    && again.river_mask == ws.river_mask
                    && *again.resistance_field == *ws.resistance_field;
                println!("B10 same seed twice byte-identical (field, temperature, rainfall, flow, river_mask, resistance): {same}");
                assert!(same, "generation is not deterministic on seed {seed}");
                let col2 = again.geology.column().expect("column");
                let same_col = col.rock_top == col2.rock_top
                    && col.rock_sub == col2.rock_sub
                    && col.contact.iter().map(|v| v.to_bits()).eq(col2.contact.iter().map(|v| v.to_bits()))
                    && col.regolith.iter().map(|v| v.to_bits()).eq(col2.regolith.iter().map(|v| v.to_bits()))
                    && col.volcanic_setting == col2.volcanic_setting;
                println!("B10 same seed twice byte-identical column (top, sub, contact, regolith, setting): {same_col}");
                assert!(same_col, "the column is not deterministic on seed {seed}");
                let land_cells: Vec<usize> = (0..gw * gh).filter(|&i| class[i] == 0).collect();
                let nl = land_cells.len().max(1) as f64;
                let mut exp_counts = [0usize; cartalith_terrain::geology::ROCK_COUNT];
                let mut top_counts = [0usize; cartalith_terrain::geology::ROCK_COUNT];
                let mut two = 0usize;
                for &i in &land_cells {
                    if let Some(c) = exp_counts.get_mut(exposed[i] as usize) {
                        *c += 1;
                    }
                    top_counts[col.rock_top[i] as usize] += 1;
                    if col.substrate(i).is_some() {
                        two += 1;
                    }
                }
                let types = exp_counts.iter().filter(|&&c| c > 0).count();
                let share = two as f64 / nl;
                println!(
                    "B10 rock types exposed on land: {types} (bar >= 4: {}); two-layer share of land {share:.4} (bar >= 0.05: {})",
                    if types >= 4 { "PASS" } else { "FAIL" },
                    if share >= 0.05 { "PASS" } else { "FAIL" }
                );
                let fmt_shares = |c: &[usize]| {
                    c.iter()
                        .enumerate()
                        .map(|(k, &v)| format!("{} {:.4}", cartalith_terrain::geology::ROCK_PROPS[k].name, v as f64 / nl))
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                println!("    exposed-rock land shares: {}", fmt_shares(&exp_counts));
                println!("    top-unit land shares:     {}", fmt_shares(&top_counts));
                let settings: Vec<String> = (0..5u8)
                    .map(|k| format!("{k}:{}", col.volcanic_setting.iter().filter(|&&v| v == k).count()))
                    .collect();
                println!("    volcanic_setting cell counts (0 none, 1 arc, 2 rift, 3 hotspot, 4 unclassified): {}", settings.join(" "));
                let lith = cartalith_civ::build_lithology(
                    &ws.field,
                    &ws.age_field,
                    &ws.volcanic_field,
                    &ws.crust_field,
                    &ws.resistance_field,
                    &ws.rainfall,
                    sea,
                );
                let nland = (0..gw * gh).filter(|&i| class[i] == 0).count().max(1);
                let shares: Vec<String> = cartalith_civ::LITH_NAMES
                    .iter()
                    .enumerate()
                    .map(|(k, name)| {
                        let c = (0..gw * gh).filter(|&i| class[i] == 0 && lith[i] as usize == k).count();
                        format!("{name} {:.3}", c as f64 / nland as f64)
                    })
                    .collect();
                println!("    legacy build_lithology land shares (post-erosion labels, NOT the model): {}", shares.join(", "));
            }
        }
    }
}

// ===========================================================================
// GF-2: arm 2, the treatment (processes read rock)
// ===========================================================================
//
// `GEOLOGY_FIRST_SCOPE.md` §5.1's two arms on one binary (§6.1):
// - **control** = `params::defaults()` as shipped, `geology_processes` off:
//   the GF-1 column is built and stored, no process reads it -- the world the
//   app generates, and the arm §5.5 measured;
// - **treatment** = the same with `geology_processes` on ([`treated`]):
//   stream power reads κ of the exposed
//   rock with the in-loop contact switch, rebound lifts the column,
//   deposition writes regolith (§4.1, §4.2, §4.9).
//
// **The strength map both arms are judged by is the same input map**: `s` of
// the rock exposed on the *pre-erosion* surface (the carve-off, passes-off
// world, which holds the column exactly as derived). §5.1: "Both arms use the
// same pre-erosion rock map, so every difference is the processes' doing";
// and it is an input, never selected by the value under test (`MISTAKES.md`).
// The population (interior land) is the control's, so the two arms are
// compared over the same cells.

/// The GF-2 treatment: `p` with `geology_processes` on. It is off in
/// `params::defaults()` until `GEOLOGY_FIRST_SCOPE.md` §5.6's bars pass, so
/// the harness turns it on explicitly here and nowhere else.
fn treated(p: &WorldParams) -> WorldState {
    generate_terrain(&WorldParams { geology_processes: true, ..p.clone() })
}

/// §5.2's bars, evaluated on one seed. `None` in, "not measurable" out --
/// never a pass.
fn verdict(ok: Option<bool>) -> &'static str {
    match ok {
        Some(true) => "PASS",
        Some(false) => "FAIL",
        None => "not measurable",
    }
}

/// `s` of the rock the column exposes on `field` (NaN where no column cell),
/// through §2.5's rule.
fn s_of_exposed(col: &cartalith_terrain::geology::GeologyColumn, field: &[f32], sea: f64, peak_m: f64) -> Vec<f32> {
    exposed_map(col, field, sea, peak_m)
        .iter()
        .map(|&k| cartalith_terrain::geology::ROCK_PROPS.get(k as usize).map_or(f32::NAN, |r| r.s))
        .collect()
}

/// The light stream-power pass's parameters exactly as
/// `generate_terrain_inner` builds them (`light_iters = max(4,
/// round(iters·0.6))`, `js_round` = round-half-up on these positive values).
fn light_stream_params(p: &WorldParams, sea: f64) -> cartalith_erosion::StreamPowerParams {
    cartalith_erosion::StreamPowerParams {
        k: p.stream.k,
        uplift: p.stream.uplift,
        deposit: p.stream.deposit,
        climate_k: p.stream.climate_k,
        iters: ((p.stream.iters as f64 * 0.6 + 0.5).floor() as i32).max(4),
        resist: p.tect.resist,
        g: p.planet.g,
        world: p.world,
        sea,
    }
}

/// §5.4 item 3's advice, taken: B3 on the stream-power call **alone**, before
/// rebound, the carve and glacial. Replays the light pass on the pre-erosion
/// world (field, priming rainfall, stress, resistance, column), legacy kernel
/// for the control and the rock kernel for the treatment. Returns
/// `(control after, treatment after)`.
fn stream_power_alone(p: &WorldParams, pre: &WorldState) -> (Vec<f32>, Vec<f32>) {
    let (gw, gh) = (p.gw, p.gh);
    let sp = light_stream_params(p, pre.sea_level);
    let mut ctrl = pre.field.to_vec();
    cartalith_erosion::stream_power_kernel(&mut ctrl, &pre.stress_field, &pre.resistance_field, &pre.rainfall, gw, gh, &sp);
    let mut treat = pre.field.to_vec();
    let mut col = pre.geology.column().expect("pre-erosion world has the column").clone();
    let r_expose = cartalith_terrain::geology::m_to_norm(cartalith_terrain::geology::R_EXPOSE_M, pre.sea_level, p.peak_m) as f32;
    cartalith_erosion::stream_power_kernel_rock(
        &mut treat,
        &pre.stress_field,
        &pre.rainfall,
        gw,
        gh,
        &sp,
        &mut cartalith_erosion::StreamPowerRock { column: &mut col, contrast: p.tect.resist, r_expose },
    );
    (ctrl, treat)
}

/// The synthetic positive control of §5.1, now run **through the kernels**
/// (§5.4: "GF-2 re-runs it through the rock-reading kernel"): 64-cell
/// checkerboard blocks of granite (strong, s = 0.85) and shale (weak,
/// s = 0.30) on a tilted, noisy plateau under uniform rain. Control = the
/// rock kernel at contrast 0 (uniform rock); treatment = contrast 0.5, the
/// app default `tect.resist`. Returns `(s, pre, control after, treatment
/// after)`.
fn rock_fixture(gw: usize, gh: usize) -> (Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>) {
    use cartalith_terrain::geology::{GeologyColumn, Rock, NO_LAYER};
    let n = gw * gh;
    let mut rng = Mix(0x6f2);
    let mut col = GeologyColumn {
        rock_top: vec![0; n],
        rock_sub: vec![NO_LAYER; n],
        contact: vec![f32::NAN; n],
        regolith: vec![0.0; n],
        volcanic_setting: vec![0; n],
        construction: cartalith_terrain::geology::Construction::Off,
        painted: None,
    };
    let (mut s, mut pre) = (vec![0f32; n], vec![0f32; n]);
    for y in 0..gh {
        for x in 0..gw {
            let i = y * gw + x;
            let rock = if ((x / 64) + (y / 64)) % 2 == 0 { Rock::Granite } else { Rock::Shale };
            col.rock_top[i] = rock as u8;
            s[i] = rock.props().s;
            let u = (rng.next() >> 11) as f64 / (1u64 << 53) as f64;
            pre[i] = (0.5 + 0.3 * y as f64 / gh as f64 + 0.01 * u) as f32;
        }
    }
    let zeros = vec![0f32; n];
    let rain = vec![0.5f32; n];
    let sp = cartalith_erosion::StreamPowerParams {
        k: 0.012,
        uplift: 0.0,
        deposit: 0.3,
        climate_k: 0.5,
        iters: 9,
        resist: 0.5,
        g: 1.0,
        world: false,
        sea: 0.42,
    };
    let run = |contrast: f64| {
        let mut f = pre.clone();
        let mut c = col.clone();
        cartalith_erosion::stream_power_kernel_rock(
            &mut f,
            &zeros,
            &rain,
            gw,
            gh,
            &sp,
            &mut cartalith_erosion::StreamPowerRock { column: &mut c, contrast, r_expose: 0.001 },
        );
        f
    };
    (s, pre.clone(), run(0.0), run(0.5))
}

/// Protects: the GF-2 metric chain end to end on a fixture whose answer is
/// known: through the rock kernel, weak rock must be lowered more than strong
/// (B3 ≥ 2.0, and ≥ 1.6 × the uniform-rock control's), and a permuted map must
/// read no contrast. B1 and B2 are printed, not asserted: see the scope's
/// §5.6 for what they read on this fixture.
#[test]
fn positive_control_through_the_rock_kernel() {
    let (gw, gh) = (256, 192);
    let (s, pre, ctrl, treat) = rock_fixture(gw, gh);
    let mpu = 4000.0 / (1.0 - 0.42);
    let class = vec![0u8; gw * gh];
    let pop = pop_of(&interior_land(&class, gw, gh, false, COAST_MARGIN));
    let b3c = b3_model(&s, &pre, &ctrl, &pop, mpu).value.expect("control B3 measurable");
    let b3t = b3_model(&s, &pre, &treat, &pop, mpu).value.expect("treatment B3 measurable");
    let rel_t = relief_m(&treat, gw, gh, false, RELIEF_HALF, mpu);
    let rel_c = relief_m(&ctrl, gw, gh, false, RELIEF_HALF, mpu);
    let slope_t = slope_deg(&treat, gw, gh, false, mpu, 390.625);
    let slope_c = slope_deg(&ctrl, gw, gh, false, mpu, 390.625);
    println!(
        "rock-kernel fixture: B3 control {b3c:.4} treatment {b3t:.4}; B1 control {:?} treatment {:?}; B2 control {:?} treatment {:?}",
        b1(&s, &rel_c, &pop).value,
        b1(&s, &rel_t, &pop).value,
        b2_model(&s, &slope_c, &pop).value,
        b2_model(&s, &slope_t, &pop).value
    );
    assert!((b3c - 1.0).abs() < 0.05, "uniform rock (contrast 0) must lower both rocks alike; got {b3c}");
    assert!(b3t >= 2.0 && b3t >= 1.6 * b3c, "the rock kernel must lower shale more than granite; got {b3t} vs control {b3c}");
    let sp = permuted(&s, &pop, 29);
    let b3p = b3_model(&sp, &pre, &treat, &pop, mpu).value.expect("permuted B3 measurable");
    assert!((b3p - 1.0).abs() < 0.1, "a permuted rock map must read B3 near 1; got {b3p}");
}

/// GF-2/GF-3 arm 2: control (the app's world, processes off) against treatment (processes on)
/// on one shared pre-erosion rock map, printing B1-B4, B8, B10 and the column's evolution with
/// each bar's PASS/FAIL/not-measurable verdict.
///
/// Protects: only the measurement's own validity. It panics if `params::defaults()` does not run
/// the geology model with processes off, if the pre-erosion run shares no `age_field` or sea
/// level with the treatment, or (at 800 km) if the treatment is not deterministic.
#[test]
#[ignore = "GF-2 measurement: control vs treatment; minutes at 2048x1311; run alone in release"]
fn gf2_arms() {
    let (gw, gh) = grid();
    let seeds = env_list("GF0_SEEDS", &SEEDS);
    let extents = env_list("GF0_EXTENTS", &EXTENTS_KM);
    println!("GF-2 arms, grid {gw}x{gh}: control = params::defaults() (geology_processes off), treatment = the same with geology_processes on");
    println!("karst and carve in both arms: {} (on exactly on the GF0_TODAY world, as the app ships them)", today_world());
    println!("strength map for BOTH arms: s of the rock exposed on the PRE-EROSION surface (§5.1); population = control's interior land");
    for &km in &extents {
        for &seed in &seeds {
            let mut p = app_params(seed, km, gw, gh);
            // Both arms run `generate_terrain` only, so on today's world they take the app's karst and carve
            // (Ruling IU item 1); see [`app_params_world`] for why the replay-based arms cannot.
            if today_world() {
                (p.geology_karst, p.geology_carve) = (params::defaults().geology_karst, params::defaults().geology_carve);
            }
            assert!(p.geology_model, "params::defaults() must run the geology model");
            assert!(!p.geology_processes, "the control arm is the app's world: processes off (§5.6)");
            let world = p.world;
            let ctrl = generate_terrain(&p);
            let treat = treated(&p);
            let mut pp = p.clone();
            pp.carve_rivers = false;
            pp.passes = cartalith_engine::ErosionPassParams::off();
            let pre = generate_terrain(&pp);
            assert_eq!(*pre.age_field, *treat.age_field, "pre-erosion run diverged before erosion");
            assert_eq!(pre.sea_level.to_bits(), treat.sea_level.to_bits());
            let sea = treat.sea_level;
            let mpu = p.peak_m / (1.0 - sea);
            let cell_m = km * 1000.0 / gw as f64;
            let pre_col = pre.geology.column().expect("column");
            let s_in = s_of_exposed(pre_col, &pre.field, sea, p.peak_m);
            let class_c = cartalith_civ::build_water_bodies(&ctrl.field, gw, gh, sea, world, Some(&ctrl.rainfall)).classification;
            let class_t = cartalith_civ::build_water_bodies(&treat.field, gw, gh, sea, world, Some(&treat.rainfall)).classification;
            let pop = pop_of(&interior_land(&class_c, gw, gh, world, COAST_MARGIN));

            println!("\n==== GF-2 seed {seed}  extent {km} km  (cell {cell_m:.1} m) ====");
            let arm = |label: &str, f: &[f32]| {
                let relief = relief_m(f, gw, gh, world, RELIEF_HALF, mpu);
                let slope = slope_deg(f, gw, gh, world, mpu, cell_m);
                let r1 = b1(&s_in, &relief, &pop);
                let r2 = b2_model(&s_in, &slope, &pop);
                let r3 = b3_model(&s_in, &pre.field, f, &pop, mpu);
                println!("  {label:9} B1 {}", r1.show());
                println!("  {label:9} B2 {}", r2.show());
                println!("  {label:9} B3 {}", r3.show());
                (r1.value, r2.value, r3.value)
            };
            let (c1, c2, c3) = arm("control", &ctrl.field);
            let (t1, t2, t3) = arm("treatment", &treat.field);
            let (sp_c, sp_t) = stream_power_alone(&p, &pre);
            let b3sp_c = b3_model(&s_in, &pre.field, &sp_c, &pop, mpu);
            let b3sp_t = b3_model(&s_in, &pre.field, &sp_t, &pop, mpu);
            println!("  control   B3 stream power alone {}", b3sp_c.show());
            println!("  treatment B3 stream power alone {}", b3sp_t.show());
            let both = |a: Option<f64>, b: Option<f64>| a.zip(b);
            println!(
                "  BAR B1 (t >= 0.25 and t - c >= 0.15): {}   B2 (t >= 1.5 and t >= 1.25 c): {}   B3 full (t >= 2.0 and t >= 1.6 c): {}   B3 stream power alone: {}",
                verdict(both(t1, c1).map(|(t, c)| t >= 0.25 && t - c >= 0.15)),
                verdict(both(t2, c2).map(|(t, c)| t >= 1.5 && t >= 1.25 * c)),
                verdict(both(t3, c3).map(|(t, c)| t >= 2.0 && t >= 1.6 * c)),
                verdict(both(b3sp_t.value, b3sp_c.value).map(|(t, c)| t >= 2.0 && t >= 1.6 * c)),
            );

            // Ruling IY item 5 (2026-12-06): the rock processes are judged by B1′ ALONE; B2′ is printed for
            // information (its weak class is mostly volcano flank, so it reads "not measurable"), never as a bar.
            // B1′ and B2′ (Ruling IU item 2, adopted 2026-12-05; `GEOLOGY_FIRST_SCOPE.md` §7 "GF-9 after
            // Ruling IR"): the processes' own effect, read as treatment against control on this one world, with
            // edifices (`volcanic_field > V_TH` on the pre-erosion input) left out of the population. The
            // negative control is the same ρ on the rock map permuted among the population's cells.
            let vth = cartalith_terrain::geology::V_TH as f32;
            let pop_ne: Vec<usize> = pop.iter().copied().filter(|&i| pre.volcanic_field[i] <= vth).collect();
            let rel_c = relief_m(&ctrl.field, gw, gh, world, RELIEF_HALF, mpu);
            let rel_t = relief_m(&treat.field, gw, gh, world, RELIEF_HALF, mpu);
            let r1p = b1_prime(&s_in, &rel_c, &rel_t, &pop_ne);
            let r1n = b1_prime(&permuted(&s_in, &pop_ne, 31), &rel_c, &rel_t, &pop_ne);
            let b2c = b2_model(&s_in, &slope_deg(&ctrl.field, gw, gh, world, mpu, cell_m), &pop_ne);
            let b2t = b2_model(&s_in, &slope_deg(&treat.field, gw, gh, world, mpu, cell_m), &pop_ne);
            let b2p = both(b2t.value, b2c.value).map(|(t, c)| t / c);
            println!("  B1′ rho(s, Δrelief), edifices out {}", r1p.show());
            println!("  B1′ negative control (rock map permuted) {}", r1n.show());
            println!("  B2′ edifices out: control {}  treatment {}  t/c {}", b2c.show(), b2t.show(), fmt_opt(b2p));
            println!(
                "  BAR B1′ (rho >= 0.15 and |permuted| < 0.05; the processes' ONLY bar, Ruling IY item 5): {}   B2′ (t/c >= 1.25; informational, not a bar: weak rock off the edifices is unreadable): {}",
                verdict(both(r1p.value, r1n.value).map(|(r, n)| r >= 0.15 && n.abs() < 0.05)),
                verdict(b2p.map(|q| q >= 1.25)),
            );

            // B4 (GF-3's bar, §5.2): each arm on its own final column and
            // surface, since a cap edge is where *that* surface exposes two
            // rocks. The main metric selects by the output, so its
            // input-selected twin is printed beside it (§5.2); §5.5 found the
            // twin unpopulated by this derivation, and it is reported, never
            // replaced by a number.
            let b4_arm = |label: &str, ws: &WorldState, class: &[u8]| {
                let col = ws.geology.column().expect("column");
                let exp = exposed_map(col, &ws.field, sea, p.peak_m);
                let slope = slope_deg(&ws.field, gw, gh, world, mpu, cell_m);
                let (main, top, twin) = b4(col, &exp, &slope, class, gw, gh, world);
                println!(
                    "  {label:9} B4 cap-edge/substrate {}; cap-edge share in land top slope decile {}; twin {}",
                    main.show(),
                    fmt_opt(top),
                    twin.show()
                );
                (main.value, top)
            };
            let _ = b4_arm("control", &ctrl, &class_c);
            let (b4t, b4top) = b4_arm("treatment", &treat, &class_t);
            println!(
                "  BAR B4 (t >= 2.0 and >= 40 % of cap-edge cells in the top decile): {}",
                verdict(b4t.zip(b4top).map(|(r, s)| r >= 2.0 && s >= 0.40))
            );

            // B8, each arm on its own classification.
            let (oc, lc, sc, nc) = b8(&ctrl, &class_c, gw, gh, km);
            let (ot, lt, st, nt) = b8(&treat, &class_t, gw, gh, km);
            println!("  control   B8 ocean on paths {oc}; lake {} % of {nc}; 1-3-cell lakes {sc}", fmt_opt(lc));
            println!("  treatment B8 ocean on paths {ot}; lake {} % of {nt}; 1-3-cell lakes {st}", fmt_opt(lt));
            let b8ok = both(lt, lc).map(|(t, c)| ot == 0 && t <= c + 2.0 && (st as f64) <= 1.25 * sc as f64);
            println!("  BAR B8 (ocean 0; lake% <= c + 2 pp; small lakes <= 1.25 c): {}", verdict(b8ok));

            // B10 and the column's evolution, treatment arm.
            if km == 800.0 {
                let again = treated(&p);
                let tc = treat.geology.column().unwrap();
                let ac = again.geology.column().unwrap();
                let same = *again.field == *treat.field
                    && again.river_mask == treat.river_mask
                    && tc.regolith.iter().map(|v| v.to_bits()).eq(ac.regolith.iter().map(|v| v.to_bits()))
                    && tc.contact.iter().map(|v| v.to_bits()).eq(ac.contact.iter().map(|v| v.to_bits()));
                assert!(same, "treatment is not deterministic on seed {seed}");
                let land: Vec<usize> = (0..gw * gh).filter(|&i| class_t[i] == 0).collect();
                let nl = land.len().max(1) as f64;
                let exp = exposed_map(tc, &treat.field, sea, p.peak_m);
                let mut counts = [0usize; cartalith_terrain::geology::ROCK_COUNT];
                for &i in &land {
                    if let Some(c) = counts.get_mut(exp[i] as usize) {
                        *c += 1;
                    }
                }
                let types = counts.iter().filter(|&&c| c > 0).count();
                let two = land.iter().filter(|&&i| tc.substrate(i).is_some()).count() as f64 / nl;
                let r_exp = cartalith_terrain::geology::m_to_norm(cartalith_terrain::geology::R_EXPOSE_M, sea, p.peak_m) as f32;
                let thin = land.iter().filter(|&&i| tc.regolith[i] > 0.0 && tc.regolith[i] <= r_exp).count() as f64 / nl;
                let thick = land.iter().filter(|&&i| tc.regolith[i] > r_exp).count() as f64 / nl;
                let breached = land
                    .iter()
                    .filter(|&&i| tc.substrate(i).is_some_and(|(r, _)| exp[i] == r as u8))
                    .count() as f64
                    / nl;
                let pre_exp = exposed_map(pre_col, &pre.field, sea, p.peak_m);
                let pre_sub = land.iter().filter(|&&i| pre_col.substrate(i).is_some_and(|(r, _)| pre_exp[i] == r as u8)).count() as f64 / nl;
                println!(
                    "  B10 deterministic: {same}; rock types exposed on land {types} ({}); two-layer share {two:.4} ({})",
                    verdict(Some(types >= 4)),
                    verdict(Some(two >= 0.05))
                );
                println!(
                    "  column: land with regolith in (0, R_EXPOSE] {thin:.4}; > R_EXPOSE (reads unconsolidated) {thick:.4}; substrate exposed {breached:.4} (pre-erosion {pre_sub:.4})"
                );
                println!(
                    "  exposed-rock land shares: {}",
                    counts
                        .iter()
                        .enumerate()
                        .map(|(k, &v)| format!("{} {:.4}", cartalith_terrain::geology::ROCK_PROPS[k].name, v as f64 / nl))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                // Arrays for the screenshots' companion render (scratch only).
                if let Ok(dir) = std::env::var("GF2_DUMP") {
                    let w = |name: &str, bytes: Vec<u8>| std::fs::write(format!("{dir}/{seed}_{name}.bin"), bytes).expect("dump");
                    let f32b = |v: &[f32]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
                    w("ctrl_field", f32b(&ctrl.field));
                    w("treat_field", f32b(&treat.field));
                    w("pre_exposed", pre_exp.clone());
                    w("class", class_c.clone());
                }
            }
        }
    }
}

/// Protects: nothing by assertion -- an ignored diagnostic that measures only.
///
/// GF-2 diagnostic for B8's small-lake count: where are the 1-3-cell lakes
/// the treatment has and the control does not? Prints, over those cells, the
/// exposed rock (pre-erosion input map and the final column), whether the
/// final column reads unconsolidated, and whether the cell touches a
/// different input rock (a rock boundary). Measures only.
#[test]
#[ignore = "GF-2 diagnostic; run alone in release"]
fn gf2_small_lake_diag() {
    let (gw, gh) = grid();
    for &seed in &env_list("GF0_SEEDS", &SEEDS) {
        let mut p = app_params(seed, 800.0, gw, gh);
        // `GF2_RESIST` overrides `tect.resist` (= the contrast c) in BOTH arms,
        // for isolating what moves the count. At 0 the two arms' stream-power
        // coefficients are equal by arithmetic, so the fields must agree.
        if let Ok(v) = std::env::var("GF2_RESIST") {
            p.tect.resist = v.parse().unwrap_or_else(|_| panic!("GF2_RESIST: cannot parse `{v}`"));
        }
        let ctrl = generate_terrain(&p);
        let treat = treated(&p);
        let mut pp = p.clone();
        pp.carve_rivers = false;
        pp.passes = cartalith_engine::ErosionPassParams::off();
        let pre = generate_terrain(&pp);
        let sea = treat.sea_level;
        let lakes = |ws: &WorldState| {
            let class = cartalith_civ::build_water_bodies(&ws.field, gw, gh, sea, p.world, Some(&ws.rainfall)).classification;
            // Label 4-connected lake bodies, keep those of 1-3 cells.
            let mut lab = vec![0u32; gw * gh];
            let mut small = vec![false; gw * gh];
            let mut next = 1u32;
            for s0 in 0..gw * gh {
                if class[s0] != 2 || lab[s0] != 0 {
                    continue;
                }
                let mut stack = vec![s0];
                let mut cells = vec![];
                lab[s0] = next;
                while let Some(i) = stack.pop() {
                    cells.push(i);
                    let (x, y) = (i % gw, i / gw);
                    for j in [(x > 0).then(|| i - 1), (x + 1 < gw).then(|| i + 1), (y > 0).then(|| i - gw), (y + 1 < gh).then(|| i + gw)].into_iter().flatten() {
                        if class[j] == 2 && lab[j] == 0 {
                            lab[j] = next;
                            stack.push(j);
                        }
                    }
                }
                if cells.len() <= 3 {
                    for &i in &cells {
                        small[i] = true;
                    }
                }
                next += 1;
            }
            small
        };
        let same = ctrl.field.iter().zip(treat.field.iter()).filter(|(a, b)| a.to_bits() != b.to_bits()).count();
        println!("seed {seed}: resist {} -- cells whose final height differs between arms: {same}", p.tect.resist);
        let sc = lakes(&ctrl);
        let st = lakes(&treat);
        let pre_col = pre.geology.column().unwrap();
        let pre_exp = exposed_map(pre_col, &pre.field, sea, p.peak_m);
        let tcol = treat.geology.column().unwrap();
        let t_exp = exposed_map(tcol, &treat.field, sea, p.peak_m);
        let new: Vec<usize> = (0..gw * gh).filter(|&i| st[i] && !sc[i]).collect();
        let mut by_in = [0usize; 11];
        let mut by_out = [0usize; 12];
        let (mut boundary, mut unc, mut near_river) = (0, 0, 0);
        let rm = treat.river_mask.as_ref().unwrap();
        for &i in &new {
            by_in[pre_exp[i] as usize] += 1;
            by_out[(t_exp[i] as usize).min(11)] += 1;
            let (x, y) = (i % gw, i / gw);
            let mut b = false;
            let mut r = false;
            for dy in -1i64..=1 {
                for dx in -1i64..=1 {
                    let (nx, ny) = (x as i64 + dx, y as i64 + dy);
                    if nx < 0 || ny < 0 || nx >= gw as i64 || ny >= gh as i64 {
                        continue;
                    }
                    let j = ny as usize * gw + nx as usize;
                    b |= pre_exp[j] != pre_exp[i];
                    r |= rm[j] != 0;
                }
            }
            boundary += b as usize;
            near_river += r as usize;
            unc += (tcol.regolith[i] > 0.0 && t_exp[i] == 10) as usize;
        }
        let depth: Vec<f64> = new.iter().map(|&i| (ctrl.field[i] as f64 - treat.field[i] as f64) * p.peak_m / (1.0 - sea)).collect();
        println!(
            "seed {seed}: small-lake cells control {} treatment {}; new in treatment {} -- input rock {:?}; final exposed {:?}; on an input rock boundary {boundary}; final reads unconsolidated {unc}; within 1 of a river cell {near_river}; treatment minus control height m median {:?}",
            sc.iter().filter(|&&v| v).count(),
            st.iter().filter(|&&v| v).count(),
            new.len(),
            by_in,
            by_out,
            median(&depth).map(|v| -v)
        );
    }
}

/// Protects: nothing by assertion -- an ignored timing; the bar (ratio of medians <= 1.20) is
/// printed, not asserted.
///
/// B9 for GF-2: control and treatment timed in the same process, alternating
/// run by run so drift lands on both, one untimed warm-up each.
#[test]
#[ignore = "GF-2 B9: timing; run ALONE in release"]
fn gf2_b9_cost() {
    let (gw, gh) = grid();
    let seed = env_list("GF0_SEEDS", &SEEDS)[0];
    let p = app_params(seed, 800.0, gw, gh);
    // GF-9: `GF0_B9_RELIEF=1` times the production world with rock-aware construction on too (G5 / B9 for
    // `relief_model`), directly: `gf11_b9_cost`'s projection sums replay stages, and on a `GF0_TODAY` world its
    // pre-erosion stage pays a second generation to read the structural surface, so it over-counts there.
    let relief = match std::env::var("GF0_B9_RELIEF").as_deref() {
        Err(_) | Ok("0") => false,
        Ok("1") => true,
        Ok(v) => panic!("GF0_B9_RELIEF={v}: expected 0 or 1"),
    };
    let tp = WorldParams { geology_processes: true, relief_model: relief, ..p.clone() };
    let _ = generate_terrain(&p);
    let _ = generate_terrain(&tp);
    let (mut tc, mut tt) = (Vec::new(), Vec::new());
    for _ in 0..7 {
        let t0 = std::time::Instant::now();
        let _ = generate_terrain(&p);
        tc.push(t0.elapsed().as_secs_f64());
        let t0 = std::time::Instant::now();
        let _ = generate_terrain(&tp);
        tt.push(t0.elapsed().as_secs_f64());
    }
    let stat = |v: &[f64]| {
        let mut s = v.to_vec();
        s.sort_by(|a, b| a.total_cmp(b));
        (s[s.len() / 2], s[0], s[s.len() - 1])
    };
    let (mc, lc, hc) = stat(&tc);
    let (mt, lt, ht) = stat(&tt);
    println!("B9 seed {seed} 800 km {gw}x{gh}, 7 alternating runs each; treatment = processes on, relief_model {relief}");
    println!("  control   median {mc:.3} s ({lc:.3} .. {hc:.3})");
    println!("  treatment median {mt:.3} s ({lt:.3} .. {ht:.3})");
    println!("  ratio of medians {:.3} (bar <= 1.20)", mt / mc);
}

/// Protects: only that each run produced a non-empty field; the timing is printed, not asserted.
///
/// B9 for GF-0: `generate_terrain` at the app defaults, one untimed warm-up then five timed runs.
#[test]
#[ignore = "GF-0 B9: timing; run ALONE in release (see the module doc)"]
fn gf0_b9_cost() {
    let (gw, gh) = grid();
    let seed = env_list("GF0_SEEDS", &SEEDS)[0];
    let p = app_params(seed, 800.0, gw, gh);
    // One untimed warm-up, then five timed runs.
    let _ = generate_terrain(&p);
    let mut t = Vec::new();
    for _ in 0..5 {
        let t0 = std::time::Instant::now();
        let ws = generate_terrain(&p);
        t.push(t0.elapsed().as_secs_f64());
        assert!(!ws.field.is_empty());
    }
    let mut s = t.clone();
    s.sort_by(|a, b| a.total_cmp(b));
    println!(
        "B9 generate_terrain, seed {seed}, 800 km, {gw}x{gh}, app defaults: median {:.3} s (min {:.3} .. max {:.3}) over {} runs: {:?}",
        s[s.len() / 2],
        s[0],
        s[s.len() - 1],
        s.len(),
        t.iter().map(|v| format!("{v:.3}")).collect::<Vec<_>>()
    );
}

// ===========================================================================
// GF-7: the geological clock (`GEOLOGY_FIRST_SCOPE.md` §4.12, §5.2 B12)
// ===========================================================================
//
// The sweep §5.7 asked for: with `geology_processes` on, τ ∈ {0.5, 1, 2, 4}
// (`GF7_AGES` overrides), 800 km, the five seeds, each τ against the same
// control (the app's own world, processes off, where τ is inert by the gate)
// and judged on the same pre-erosion rock map as `gf2_arms`.
//
//   cargo test --release -p cartalith-godot --test params_it -- --ignored --nocapture --test-threads=1 --exact gf0_geology_harness::gf7_clock_sweep
//   cargo test --release -p cartalith-godot --test params_it -- --ignored --nocapture --test-threads=1 --exact gf0_geology_harness::gf7_b9_cost

/// The GF-7 treatment: processes on at geological age `age`.
fn treated_at(p: &WorldParams, age: f64) -> WorldState {
    generate_terrain(&WorldParams { geology_processes: true, geo_age: age, ..p.clone() })
}

/// Protects: only its own validity -- the control must be the app's world (geology model on,
/// processes off, age 1.0) and, at 800 km, every treated tau must be deterministic. The bars are
/// printed with verdicts, not asserted.
///
/// Measures (never asserts a bar): per τ, B1, B2, B3, B4, B8, B10 against
/// the control, and B12's three rise-with-τ clauses -- mean incision over the
/// control's channel cells on the generated worlds, and the glacial and
/// coastal kernels replayed alone on the control's final surface at the
/// clock's pass counts (so their saturation is the count law's plus the
/// kernels' own response, isolated from everything generation does after).
/// The channel population is the control's, fixed across τ, so it is never
/// selected by the output under test.
#[test]
#[ignore = "GF-7 measurement: tau sweep; many minutes at 2048x1311; run alone in release"]
fn gf7_clock_sweep() {
    let (gw, gh) = grid();
    let seeds = env_list("GF0_SEEDS", &SEEDS);
    let extents = env_list("GF0_EXTENTS", &[800.0f64]);
    let ages = env_list("GF7_AGES", &[0.5f64, 1.0, 2.0, 4.0]);
    println!("GF-7 sweep, grid {gw}x{gh}: control = params::defaults() (processes off); treatment = processes on at each tau");
    for &km in &extents {
        for &seed in &seeds {
            let p = app_params(seed, km, gw, gh);
            assert!(p.geology_model && !p.geology_processes && p.geo_age == 1.0, "control is the app's world");
            let world = p.world;
            let ctrl = generate_terrain(&p);
            let mut pp = p.clone();
            pp.carve_rivers = false;
            pp.passes = cartalith_engine::ErosionPassParams::off();
            let pre = generate_terrain(&pp);
            let sea = pre.sea_level;
            let mpu = p.peak_m / (1.0 - sea);
            let cell_m = km * 1000.0 / gw as f64;
            let pre_col = pre.geology.column().expect("column");
            let s_in = s_of_exposed(pre_col, &pre.field, sea, p.peak_m);
            let class_c = cartalith_civ::build_water_bodies(&ctrl.field, gw, gh, sea, world, Some(&ctrl.rainfall)).classification;
            let pop = pop_of(&interior_land(&class_c, gw, gh, world, COAST_MARGIN));
            let channels: Vec<usize> = ctrl
                .river_mask
                .as_ref()
                .map(|m| (0..gw * gh).filter(|&i| m[i] != 0).collect())
                .unwrap_or_default();
            println!("\n==== GF-7 seed {seed}  extent {km} km  (cell {cell_m:.1} m; control channel cells {}) ====", channels.len());

            let relief_c = relief_m(&ctrl.field, gw, gh, world, RELIEF_HALF, mpu);
            let slope_c = slope_deg(&ctrl.field, gw, gh, world, mpu, cell_m);
            let c1 = b1(&s_in, &relief_c, &pop).value;
            let c2 = b2_model(&s_in, &slope_c, &pop).value;
            let c3 = b3_model(&s_in, &pre.field, &ctrl.field, &pop, mpu).value;
            let (oc, lc, sc, _) = b8(&ctrl, &class_c, gw, gh, km);
            let ctrl_col = ctrl.geology.column().expect("column");
            let (b4c, b4ctop, _) = b4(ctrl_col, &exposed_map(ctrl_col, &ctrl.field, sea, p.peak_m), &slope_c, &class_c, gw, gh, world);
            println!(
                "  control      B1 {}  B2 {}  B3 {}  B4 {} top {}  B8 ocean {oc} lake% {} small {sc}",
                fmt_opt(c1),
                fmt_opt(c2),
                fmt_opt(c3),
                fmt_opt(b4c.value),
                fmt_opt(b4ctop),
                fmt_opt(lc)
            );

            let mut incision = Vec::new();
            for &age in &ages {
                let t = treated_at(&p, age);
                let class_t = cartalith_civ::build_water_bodies(&t.field, gw, gh, sea, world, Some(&t.rainfall)).classification;
                let relief = relief_m(&t.field, gw, gh, world, RELIEF_HALF, mpu);
                let slope = slope_deg(&t.field, gw, gh, world, mpu, cell_m);
                let t1 = b1(&s_in, &relief, &pop).value;
                let t2 = b2_model(&s_in, &slope, &pop).value;
                let t3 = b3_model(&s_in, &pre.field, &t.field, &pop, mpu).value;
                let tcol = t.geology.column().expect("column");
                let exp = exposed_map(tcol, &t.field, sea, p.peak_m);
                let (b4t, b4top, _) = b4(tcol, &exp, &slope, &class_t, gw, gh, world);
                let (ot, lt, st, _) = b8(&t, &class_t, gw, gh, km);
                let inc = channels.iter().map(|&i| (pre.field[i] as f64 - t.field[i] as f64) * mpu).sum::<f64>()
                    / channels.len().max(1) as f64;
                incision.push(inc);
                let both = |a: Option<f64>, b: Option<f64>| a.zip(b);
                let v1 = verdict(both(t1, c1).map(|(t, c)| t >= 0.25 && t - c >= 0.15));
                let v2 = verdict(both(t2, c2).map(|(t, c)| t >= 1.5 && t >= 1.25 * c));
                let v3 = verdict(both(t3, c3).map(|(t, c)| t >= 2.0 && t >= 1.6 * c));
                let v4 = verdict(b4t.value.zip(b4top).map(|(r, s)| r >= 2.0 && s >= 0.40));
                let v8 = verdict(both(lt, lc).map(|(t, c)| ot == 0 && t <= c + 2.0 && (st as f64) <= 1.25 * sc as f64));
                println!(
                    "  tau {age:4.2}     B1 {} [{v1}]  B2 {} [{v2}]  B3 {} [{v3}]  B4 {} top {} [{v4}]  B8 ocean {ot} lake% {} small {st} [{v8}]  B12 channel incision {inc:.2} m",
                    fmt_opt(t1),
                    fmt_opt(t2),
                    fmt_opt(t3),
                    fmt_opt(b4t.value),
                    fmt_opt(b4top),
                    fmt_opt(lt)
                );
                if km == 800.0 {
                    let again = treated_at(&p, age);
                    let ac = again.geology.column().unwrap();
                    let same = *again.field == *t.field
                        && again.river_mask == t.river_mask
                        && tcol.regolith.iter().map(|v| v.to_bits()).eq(ac.regolith.iter().map(|v| v.to_bits()))
                        && tcol.contact.iter().map(|v| v.to_bits()).eq(ac.contact.iter().map(|v| v.to_bits()));
                    let land: Vec<usize> = (0..gw * gh).filter(|&i| class_t[i] == 0).collect();
                    let mut counts = [0usize; cartalith_terrain::geology::ROCK_COUNT];
                    for &i in &land {
                        if let Some(c) = counts.get_mut(exp[i] as usize) {
                            *c += 1;
                        }
                    }
                    let types = counts.iter().filter(|&&c| c > 0).count();
                    let nl = land.len().max(1) as f64;
                    let two = land.iter().filter(|&&i| tcol.substrate(i).is_some()).count() as f64 / nl;
                    let breached =
                        land.iter().filter(|&&i| tcol.substrate(i).is_some_and(|(r, _)| exp[i] == r as u8)).count() as f64 / nl;
                    println!(
                        "               B10 deterministic {same}; rock types {types} [{}]; two-layer share {two:.4} [{}]; substrate exposed {breached:.4}",
                        verdict(Some(types >= 4)),
                        verdict(Some(two >= 0.05))
                    );
                    assert!(same, "tau {age} is not deterministic on seed {seed}");
                }
            }
            let rising = incision.windows(2).all(|w| w[1] > w[0]);
            println!("  B12 channel incision rises strictly with tau: {}", verdict(Some(rising)));

            // B12 glacial and coastal: the kernels alone, on the control's
            // final surface, at the clock's counts for each tau.
            let q = &p.passes;
            let land0: Vec<usize> = (0..gw * gh).filter(|&i| ctrl.field[i] as f64 > sea).collect();
            let (mut glac, mut coast) = (Vec::new(), Vec::new());
            for &age in &ages {
                let clock = cartalith_engine::geo_clock::GeoClock::new(true, age);
                let mut g = ctrl.field.to_vec();
                cartalith_erosion::glacial_kernel(
                    &mut g,
                    &ctrl.temperature,
                    gw,
                    gh,
                    &cartalith_erosion::GlacialParams {
                        kg: q.glacial_kg,
                        mg: q.glacial_mg,
                        snowline: q.glacial_snowline,
                        u_factor: q.glacial_u_factor,
                        passes: clock.glacial_passes(q.glacial_passes).n,
                        g: p.planet.g,
                        sea,
                        world,
                    },
                );
                let gl = land0.iter().map(|&i| (ctrl.field[i] as f64 - g[i] as f64) * mpu).sum::<f64>() / land0.len().max(1) as f64;
                let mut c = ctrl.field.to_vec();
                cartalith_erosion::coastal_process(
                    &mut c,
                    &ctrl.flow_discharge,
                    gw,
                    gh,
                    sea,
                    world,
                    p.planet.g,
                    &cartalith_erosion::CoastalParams {
                        wave_str: q.wave_str,
                        estuary_depth: q.estuary_depth,
                        marsh_band: q.marsh_band,
                        passes: clock.coastal_passes(q.coastal_passes).n,
                    },
                );
                let lost = land0.iter().filter(|&&i| c[i] as f64 <= sea).count();
                println!(
                    "  B12 tau {age:4.2}: glacial passes {} mean land lowering {gl:.4} m; coastal passes {} land cells lost {lost}",
                    clock.glacial_passes(q.glacial_passes).n,
                    clock.coastal_passes(q.coastal_passes).n
                );
                glac.push((age, gl));
                coast.push((age, lost as f64));
            }
            let sat = |v: &[(f64, f64)]| {
                let rises = v.windows(2).all(|w| w[1].1 > w[0].1);
                let a2 = v.iter().find(|x| x.0 == 2.0).map(|x| x.1);
                let a4 = v.iter().find(|x| x.0 == 4.0).map(|x| x.1);
                (rises, a2.zip(a4).filter(|(a, _)| *a > 0.0).map(|(a, b)| b / a))
            };
            let (gr, gu) = sat(&glac);
            let (cr, cu) = sat(&coast);
            println!(
                "  B12 glacial rises [{}]; 2->4 ratio {} (< 2: {})   coastal rises [{}]; 2->4 ratio {} (< 2: {})",
                verdict(Some(gr)),
                fmt_opt(gu),
                verdict(gu.map(|r| r < 2.0)),
                verdict(Some(cr)),
                fmt_opt(cu),
                verdict(cu.map(|r| r < 2.0))
            );
        }
    }
}

/// Protects: nothing by assertion -- an ignored timing; the ratios are printed, not asserted.
///
/// B9 for GF-7: the control against the treatment at each τ, alternating in
/// one process, one untimed warm-up each. Disclosed, not gated, except at
/// τ = 1, which is B9's own bar (§4.12 "Cost").
#[test]
#[ignore = "GF-7 B9: timing; run ALONE in release"]
fn gf7_b9_cost() {
    let (gw, gh) = grid();
    let seed = env_list("GF0_SEEDS", &SEEDS)[0];
    let ages = env_list("GF7_AGES", &[0.5f64, 1.0, 2.0, 4.0]);
    let runs: usize = std::env::var("GF7_RUNS").ok().and_then(|v| v.parse().ok()).unwrap_or(5);
    let p = app_params(seed, 800.0, gw, gh);
    let _ = generate_terrain(&p);
    for &a in &ages {
        let _ = treated_at(&p, a);
    }
    let mut tc = Vec::new();
    let mut tt = vec![Vec::new(); ages.len()];
    for _ in 0..runs {
        let t0 = std::time::Instant::now();
        let _ = generate_terrain(&p);
        tc.push(t0.elapsed().as_secs_f64());
        for (k, &a) in ages.iter().enumerate() {
            let t0 = std::time::Instant::now();
            let _ = treated_at(&p, a);
            tt[k].push(t0.elapsed().as_secs_f64());
        }
    }
    let stat = |v: &[f64]| {
        let mut s = v.to_vec();
        s.sort_by(|a, b| a.total_cmp(b));
        (s[s.len() / 2], s[0], s[s.len() - 1])
    };
    let (mc, lc, hc) = stat(&tc);
    println!("GF-7 B9 seed {seed} 800 km {gw}x{gh}, {runs} alternating runs each");
    println!("  control        median {mc:.3} s ({lc:.3} .. {hc:.3})");
    for (k, &a) in ages.iter().enumerate() {
        let (m, l, h) = stat(&tt[k]);
        println!("  tau {a:4.2}       median {m:.3} s ({l:.3} .. {h:.3}); ratio of medians {:.3}", m / mc);
    }
}

// ===========================================================================
// GF-10: what stands of the Ruling BM prototype (`GEOLOGY_FIRST_SCOPE.md` §4.14-§4.16, §5.10). Harness code only.
// ===========================================================================
//
// [`construct`] is §4.14's layer-through lowering and [`bm_stage`] §4.15's uplift-driven stage, both written from the
// scope and apart from the engine; `b13_` and `b14_` check them on made ground. The three measured arms and the replay
// of the pipeline they ran on went with the HTML's order of the surface processes (RR-5a, 2026-12-29); their numbers
// stand in §5.10. Must never be called by the engine.

use cartalith_terrain::geology::{GeologyColumn, Rock};

/// §4.14: the budget weight's clamp. **Judgements** (scope).
const W_MIN: f64 = 0.25;
/// §4.14: the budget weight's upper clamp. **Judgement** (scope); see [`W_MIN`].
const W_MAX: f64 = 4.0;
/// `build_water_bodies`' `lake_depth`, the depth below which a filled
/// depression is not a lake; §4.15 pins cells deeper than it, and B14 counts
/// new depressions deeper than it.
const PIN_DEPTH: f64 = 0.004;
/// Fill-loop tolerance in normalised units: an excess below it is float
/// rounding, not a pit. 1e-6 is 7 mm at the app's 4 000 m peak and 0.42 sea
/// (arithmetic: 1e-6 × 4000 / 0.58).
const FILL_TOL: f64 = 1e-6;

/// §4.14's two breach rules. `Step` is the scope's construction (the breached
/// cell has spent the whole budget as substrate); `Continuous` is the
/// vertical rule the scope rejects because it makes no scarp. GF-10 measures
/// both so that the choice is evidence.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Breach {
    Step,
    Continuous,
    /// `Step` with Ruling CG item 2's sub-cell edge: the lowering factor's
    /// jumps (rock and breach edges) blended by area share
    /// (`cartalith_erosion::construction::subcell_edge_factor`). The built
    /// stage's rule since 2026-10-12.
    StepSubCell,
}

/// A total order on `f32` for the priority flood below (`total_cmp`), so the
/// heap's order is defined for every bit pattern.
#[derive(Clone, Copy, PartialEq)]
struct OrdF32(f32);
impl Eq for OrdF32 {}
impl PartialOrd for OrdF32 {
    /// The total order's `partial_cmp`, so the heap sees a defined order for every bit pattern.
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for OrdF32 {
    /// `f32::total_cmp`: NaN and signed zeros order deterministically.
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&o.0)
    }
}

/// The map's real outlets: every cell on a non-wrapping edge (on a world map,
/// only the polar rows). A drop off the map edge is an outlet in every routing
/// this engine does, so a depression is measured against it too.
fn boundary_cells(gw: usize, gh: usize, world: bool) -> Vec<bool> {
    (0..gw * gh)
        .map(|i| {
            let (x, y) = (i % gw, i / gw);
            y == 0 || y + 1 == gh || (!world && (x == 0 || x + 1 == gw))
        })
        .collect()
}

/// A priority-flood fill over **4-neighbours**, seeded at `seed`: each cell's
/// value is the lowest level at which water standing in it could leave for a
/// seed, so `fill − z` is the depression depth.
///
/// Why 4-neighbours: `build_water_bodies` joins below-sea water 4-connected,
/// so a bay the fill calls open must be one the classifier calls ocean; an
/// 8-neighbour fill would pass a diagonal-only mouth the classifier calls a
/// lake. Must never be used as a routing surface (the engine's is
/// `build_routing_surface`: 8-neighbour, with an ε tilt).
fn flood4(z: &[f32], seed: &[bool], gw: usize, gh: usize, world: bool) -> Vec<f32> {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let n = gw * gh;
    let mut f = z.to_vec();
    let mut done = seed.to_vec();
    let mut heap = BinaryHeap::new();
    for i in 0..n {
        if seed[i] {
            heap.push(Reverse((OrdF32(f[i]), i)));
        }
    }
    while let Some(Reverse((OrdF32(fi), i))) = heap.pop() {
        let (x, y) = (i % gw, i / gw);
        let mut nb = [usize::MAX; 4];
        if x > 0 {
            nb[0] = i - 1;
        } else if world {
            nb[0] = i + gw - 1;
        }
        if x + 1 < gw {
            nb[1] = i + 1;
        } else if world {
            nb[1] = i + 1 - gw;
        }
        if y > 0 {
            nb[2] = i - gw;
        }
        if y + 1 < gh {
            nb[3] = i + gw;
        }
        for j in nb {
            if j == usize::MAX || done[j] {
                continue;
            }
            done[j] = true;
            if f[j] < fi {
                f[j] = fi;
            }
            heap.push(Reverse((OrdF32(f[j]), j)));
        }
    }
    f
}

/// §4.14's construction budget in metres, per land cell of the structural
/// surface (0 elsewhere): `B = τ·D₁·clamp(Ū / mean_land(Ū), W_MIN, W_MAX)`,
/// `Ū` the uplift shape blurred at `3·blur_r` so the budget varies over the
/// plate scale and the rock map supplies all the short-wavelength contrast.
/// Separate from [`construct`] so B14's `c = 0` identity can be checked
/// against it rather than restated.
fn budget_m(p: &WorldParams, pre: &WorldState, shape: &[f64], d1_m: f64, tau: f64) -> Vec<f64> {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    let n = gw * gh;
    let sea = pre.sea_level;
    let shape_f: Vec<f32> = shape.iter().map(|&v| v as f32).collect();
    let ubar = cartalith_terrain::gauss_blur(&shape_f, 3.0 * p.tect.blur_r, gw, gh, world);
    let land: Vec<f64> = (0..n).filter(|&i| pre.field[i] as f64 > sea).map(|i| ubar[i] as f64).collect();
    let m = mean(&land).expect("the world has land");
    (0..n)
        .map(|i| if pre.field[i] as f64 > sea { tau * d1_m * (ubar[i] as f64 / m).clamp(W_MIN, W_MAX) } else { 0.0 })
        .collect()
}

/// One construction's product and its B14 bookkeeping.
#[allow(dead_code)] // some of its bookkeeping was read by the runs that went with the older order alone
struct Constructed {
    field: Vec<f32>,
    col: GeologyColumn,
    /// The surface before the fill step (B14's `c = 0` identity reads it).
    pre_fill: Vec<f32>,
    fill_passes: usize,
    raised_cells: usize,
    /// Land cells of the structural surface now at or below sea (Ruling BN's
    /// bays).
    land_to_sea: usize,
    /// Land cells the old "land stays land" floor would have caught
    /// (`z < sea + 1 m` before the fill), so Q14's reversal is visible.
    would_floor: usize,
    /// Two-layer land cells whose budget breached the cap (`B·k_t > h`).
    breached: usize,
    two_layer_land: usize,
    arc_exempt: usize,
    land: usize,
    /// Land cells whose depression is still deeper than on the structural
    /// surface by more than [`PIN_DEPTH`] after the loop (B14: must be 0).
    new_pits: usize,
}

/// §4.14's rock-aware construction, with Ruling BN's coast (§9 Q14 answered
/// yes). For each land cell of the structural surface `z0`:
///
/// ```text
/// B = budget_m(...)                                        (metres)
/// k_t = κ(top)^c, k_s = κ(sub)^c, h = z0 − contact         (metres)
/// single layer:              D = B·k_t
/// cap survives (B·k_t ≤ h):  D = B·k_t
/// cap breached, Step:        D = B·k_s
/// cap breached, Continuous:  D = h + (B − h/k_t)·k_s
/// arc edifice (exposed andesite or tuff, §9 Q17): D = 0
/// z = z0 − D
/// ```
///
/// Then the fill step: both surfaces are filled from the ocean ([`flood4`],
/// seeded at the structural surface's ocean cells and the map's outlets), and
/// every cell whose depression is deeper than it was on `z0` is raised by the
/// excess, which is added to `regolith`: a basin differential erosion opens is
/// a basin sediment fills. Repeated until no excess remains.
///
/// **Ruling BN's coast.** There is no floor at sea level. A land cell may end
/// below sea, but only where the fill leaves it there, i.e. where it is
/// 4-connected through below-sea cells to the ocean: a new bay or inlet. An
/// inland cell lowered below sea is a closed depression and is filled back to
/// its spill point like any other pit, so construction still makes no inland
/// pit, and a hard headland stands because strong rock is lowered least.
///
/// Must never write `contact` (construction is erosion in the past, and
/// erosion does not move a contact, §4.14), and must never touch an ocean
/// cell.
#[allow(clippy::too_many_arguments)]
fn construct(p: &WorldParams, pre: &WorldState, shape: &[f64], ocean0: &[bool], d1_m: f64, tau: f64, c: f64, rule: Breach) -> Constructed {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    let n = gw * gh;
    let sea = pre.sea_level;
    let mpu = p.peak_m / (1.0 - sea);
    let r_expose = cartalith_terrain::geology::m_to_norm(cartalith_terrain::geology::R_EXPOSE_M, sea, p.peak_m) as f32;
    let z0: &[f32] = &pre.field;
    let col0 = pre.geology.column().expect("the app world has the GF-1 column");
    let mut col = col0.clone();
    let land0: Vec<bool> = (0..n).map(|i| z0[i] as f64 > sea).collect();
    let budget = budget_m(p, pre, shape, d1_m, tau);
    let kc = |r: Rock| (r.props().kappa as f64).powf(c);
    let mut z: Vec<f32> = z0.to_vec();
    // Cells the rule lowered (land, a column, not arc-exempt).
    let mut lowered = vec![false; n];
    let (mut breached, mut two, mut arc, mut land) = (0usize, 0usize, 0usize, 0usize);
    for i in 0..n {
        if !land0[i] {
            continue;
        }
        land += 1;
        let top = col0.top(i).expect("every cell has a top rock");
        let exposed = col0.exposed(i, z0[i], r_expose).expect("every cell exposes a rock");
        // §9 Q17 (default kept by Ruling BN): an arc edifice's relief is the
        // stamper's, and young.
        if matches!(exposed, Rock::Andesite | Rock::Tuff) {
            arc += 1;
            continue;
        }
        let b = budget[i];
        let kt = kc(top);
        let d = match col0.substrate(i) {
            None => b * kt,
            Some((sub, contact)) => {
                two += 1;
                let h = (z0[i] as f64 - contact as f64) * mpu;
                if b * kt <= h {
                    b * kt
                } else {
                    breached += 1;
                    match rule {
                        Breach::Step | Breach::StepSubCell => b * kc(sub),
                        Breach::Continuous => h + (b - h / kt) * kc(sub),
                    }
                }
            }
        };
        z[i] = (z0[i] as f64 - d / mpu) as f32;
        lowered[i] = true;
    }
    if rule == Breach::StepSubCell {
        // Ruling CG item 2: `D = B·k` with `k`'s edges at sub-cell precision.
        // `k` is the step rule's factor (`κ_top^c`, or `κ_sub^c` where the
        // budget breaches the cap), re-derived from the column, and blended by
        // the production `subcell_edge_factor`, which carries its own unit
        // tests; everything else in this arm stays an independent
        // transcription. Cells off an edge keep `B·k`, the `Step` arm's `D`.
        let kx: Vec<f64> = (0..n)
            .map(|i| {
                if !lowered[i] {
                    return 0.0;
                }
                let kt = kc(col0.top(i).expect("top rock"));
                match col0.substrate(i) {
                    Some((sub, contact)) if budget[i] * kt > (z0[i] as f64 - contact as f64) * mpu => kc(sub),
                    _ => kt,
                }
            })
            .collect();
        let ka = cartalith_erosion::construction::subcell_edge_factor(&kx, &lowered, gw, gh, world, cartalith_erosion::construction::EDGE_BLUR_R);
        for i in 0..n {
            if lowered[i] {
                z[i] = (z0[i] as f64 - budget[i] * ka[i] / mpu) as f32;
            }
        }
    }
    let pre_fill = z.clone();
    let would_floor = (0..n).filter(|&i| land0[i] && (z[i] as f64) < sea + 1.0 / mpu).count();
    let edge = boundary_cells(gw, gh, world);
    let seed: Vec<bool> = (0..n).map(|i| ocean0[i] || edge[i]).collect();
    let f0 = flood4(z0, &seed, gw, gh, world);
    let d_old: Vec<f64> = (0..n).map(|i| f0[i] as f64 - z0[i] as f64).collect();
    let mut passes = 0usize;
    let mut raised = vec![false; n];
    loop {
        let f = flood4(&z, &seed, gw, gh, world);
        let mut any = false;
        for i in 0..n {
            if !land0[i] {
                continue;
            }
            let excess = (f[i] as f64 - z[i] as f64) - d_old[i];
            if excess > FILL_TOL {
                let before = z[i];
                z[i] = (z[i] as f64 + excess) as f32;
                // §4.14: the raise is regolith, exactly what was added.
                col.regolith[i] = (col.regolith[i] as f64 + (z[i] as f64 - before as f64)) as f32;
                raised[i] = true;
                any = true;
            }
        }
        passes += 1;
        // 64 passes is a guard against a loop that never settles, never a
        // result: `new_pits` below reports whatever it left.
        if !any || passes >= 64 {
            break;
        }
    }
    let f = flood4(&z, &seed, gw, gh, world);
    let new_pits = (0..n).filter(|&i| land0[i] && (f[i] as f64 - z[i] as f64) - d_old[i] > PIN_DEPTH).count();
    let land_to_sea = (0..n).filter(|&i| land0[i] && (z[i] as f64) <= sea).count();
    Constructed {
        field: z,
        col,
        pre_fill,
        fill_passes: passes,
        raised_cells: raised.iter().filter(|&&r| r).count(),
        land_to_sea,
        would_floor,
        breached,
        two_layer_land: two,
        arc_exempt: arc,
        land,
        new_pits,
    }
}

/// One uplift-driven stage's report.
#[allow(dead_code)] // some of its bookkeeping was read by the runs that went with the older order alone
struct StageOut {
    /// Cells below 1.0 on the stage's input that the kernel's final clamp
    /// held at 1.0 in any step (B15: must be 0).
    clamped: usize,
    /// Unpinned cells already at the 1.0 ceiling on the stage's input (the
    /// structural surface's own clamped summits). Reported apart from
    /// `clamped`: the stage did not put them there. A first recorded run
    /// counted them in `clamped`, and §5.10 discloses it.
    at_ceiling_in: usize,
    pinned: usize,
    /// Land-mean surface change over the stage, metres (B15's balance, and
    /// the quantity the prototype solved the background uplift for).
    land_mean_change_m: f64,
    /// Cells the subsidence basin fill raised (Ruling BN).
    basin_filled: usize,
}

/// §4.15's uplift-driven stage, **emulated with the existing
/// `stream_power_kernel_rock`**, `steps` steps of `dt = T/steps`:
///
/// ```text
/// pin: cells below sea, and cells whose depression on the input surface is
///      deeper than PIN_DEPTH (build_routing_surface's fill)
/// each step:
///   subsidence (U < 0): z += U·dt and contact += U·dt, before the call
///   one kernel call, iters = 1 (so fill, receivers and area are recomputed
///   every step), k = K·dt, uplift = max(U⁺)·dt, stress = U⁺ / max(U⁺),
///   deposit = 0, contrast = c
///   restore every pinned cell's height and contact
/// regolith: §4.9's rule once, on the net change less the uplift (U·T)
/// basin fill (Ruling BN): new closed depressions inside the subsiding
///   footprint are filled to spill, the fill added to regolith
/// ```
///
/// How each emulation differs from §4.15, and why each is acceptable:
/// - **`dt` by scaling `k` and the uplift, not by the step count.** The
///   kernel's update is `(z + dt·u + c·z_r) / (1 + c)` with `c = dt·C` and
///   `dt = 1` fixed; `k' = k·dt` and `uplift' = U·dt` give exactly that update
///   at the scope's `dt` (arithmetic). §7 suggested the step count, which at a
///   `T₁` of order 10² would cost ~10² routing refreshes per stage; this is the
///   same equation in `steps` of them.
/// - **Pinning by restore-after-call.** The rock entry point takes no `pinned`
///   mask. A donor of a pinned cell reads that cell's *moved* height within a
///   call, for one step at a time; height and contact are restored before the
///   next.
/// - **Subsidence split out of the implicit update.** The kernel's `u` is
///   `max(stress, 0)`. Subtracting `U⁻·dt` first gives exactly the kernel's
///   formula with a signed `u` (the term enters only as `z + dt·u`), except that
///   the step's routing is computed on the subsided surface rather than the
///   pre-step one.
/// - **Deposition off** (`deposit = 0`), as §4.15 specifies.
///
/// Must never apply rebound (§4.15, §9 Q15: `U` is rock uplift net of isostasy).
#[allow(clippy::too_many_arguments)]
fn bm_stage(p: &WorldParams, sea: f64, field: &mut Vec<f32>, col: &mut GeologyColumn, u_norm: &[f64], rain: &[f32], c: f64, t_model: f64, steps: usize) -> StageOut {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    let n = gw * gh;
    let r_expose = cartalith_terrain::geology::m_to_norm(cartalith_terrain::geology::R_EXPOSE_M, sea, p.peak_m) as f32;
    let z_in = field.clone();
    let route = cartalith_hydrology::build_routing_surface(&z_in, gw, gh, sea, world);
    let pinned: Vec<bool> = (0..n).map(|i| (z_in[i] as f64) < sea || route[i] as f64 - z_in[i] as f64 > PIN_DEPTH).collect();
    let pin_c: Vec<f32> = col.contact.clone();
    let dt = t_model / steps as f64;
    let umax = u_norm.iter().fold(0f64, |m, &v| m.max(v));
    // The kernel scales its stress slice by its own maximum, so a unit-max
    // slice times `uplift = umax·dt` gives each cell exactly `U⁺·dt`.
    let stress: Vec<f32> = u_norm.iter().map(|&v| if umax > 0.0 { (v.max(0.0) / umax) as f32 } else { 0.0 }).collect();
    let mut clamped = vec![false; n];
    for _ in 0..steps {
        for i in 0..n {
            if !pinned[i] && u_norm[i] < 0.0 {
                let d = u_norm[i] * dt;
                field[i] = (field[i] as f64 + d) as f32;
                if !col.contact[i].is_nan() {
                    col.contact[i] = (col.contact[i] as f64 + d) as f32;
                }
            }
        }
        let sp = cartalith_erosion::StreamPowerParams {
            k: p.stream.k * dt,
            uplift: umax * dt,
            deposit: 0.0,
            climate_k: p.stream.climate_k,
            iters: 1,
            resist: c,
            g: p.planet.g,
            world,
            sea,
        };
        cartalith_erosion::stream_power_kernel_rock(field, &stress, rain, gw, gh, &sp, &mut cartalith_erosion::StreamPowerRock { column: &mut *col, contrast: c, r_expose });
        for i in 0..n {
            if pinned[i] {
                field[i] = z_in[i];
                col.contact[i] = pin_c[i];
            } else if field[i] >= 1.0 && z_in[i] < 1.0 {
                clamped[i] = true;
            }
        }
    }
    // §4.9 on the erosional part only: uplift raises the column, it deposits
    // nothing.
    let adj: Vec<f32> = (0..n).map(|i| if pinned[i] { z_in[i] } else { (z_in[i] as f64 + u_norm[i] * t_model) as f32 }).collect();
    cartalith_erosion::account_regolith(col, &adj, &field[..], true);
    // Ruling BN: subsidence makes accommodation, and accommodation fills.
    let edge = boundary_cells(gw, gh, world);
    let seed: Vec<bool> = (0..n).map(|i| (z_in[i] as f64) < sea || edge[i]).collect();
    let f_in = flood4(&z_in, &seed, gw, gh, world);
    let mut basin = vec![false; n];
    for _ in 0..64 {
        let f = flood4(&field[..], &seed, gw, gh, world);
        let mut any = false;
        for i in 0..n {
            if pinned[i] || u_norm[i] >= 0.0 {
                continue;
            }
            let excess = (f[i] as f64 - field[i] as f64) - (f_in[i] as f64 - z_in[i] as f64);
            if excess > FILL_TOL {
                let before = field[i];
                field[i] = (field[i] as f64 + excess) as f32;
                col.regolith[i] = (col.regolith[i] as f64 + (field[i] as f64 - before as f64)) as f32;
                basin[i] = true;
                any = true;
            }
        }
        if !any {
            break;
        }
    }
    let mpu = p.peak_m / (1.0 - sea);
    let land: Vec<f64> = (0..n).filter(|&i| z_in[i] as f64 > sea).map(|i| (field[i] as f64 - z_in[i] as f64) * mpu).collect();
    StageOut {
        clamped: clamped.iter().filter(|&&v| v).count(),
        at_ceiling_in: (0..n).filter(|&i| !pinned[i] && z_in[i] >= 1.0).count(),
        pinned: pinned.iter().filter(|&&v| v).count(),
        land_mean_change_m: mean(&land).unwrap_or(f64::NAN),
        basin_filled: basin.iter().filter(|&&v| v).count(),
    }
}

/// Protects: §5.2's B13 on the prototype stage: on a tilted plane under
/// uniform uplift and no rain, a granite block beside a shale block, the stage
/// reaches the steady state stream power predicts. At matched drainage area
/// (the same row of each block's interior, which a plane under uniform uplift
/// makes equal) the ratio of granite's slope to shale's is
/// `(κ_shale/κ_granite)^c`: **2.887 at c = 0.5** (`(2.5/0.3)^0.5`, a literal)
/// and 1 at c = 0, each within 5 %. Dropping `κ` from the stage (the contrast
/// ignored) or its uplift (no steady relief) turns it red.
#[test]
fn b13_the_prototype_stage_reaches_the_stream_power_steady_state() {
    let (gw, gh) = (128usize, 48usize);
    let n = gw * gh;
    let mut p = params::defaults();
    p.gw = gw;
    p.gh = gh;
    p.world = true;
    p.map_width_km = 800.0;
    p.stream.k = 0.012;
    p.planet.g = 1.0;
    let sea = 0.0;
    let col = GeologyColumn {
        rock_top: (0..n).map(|i| if i % gw < gw / 2 { Rock::Granite as u8 } else { Rock::Shale as u8 }).collect(),
        rock_sub: vec![cartalith_terrain::geology::NO_LAYER; n],
        contact: vec![f32::NAN; n],
        regolith: vec![0.0; n],
        volcanic_setting: vec![0; n],
        construction: cartalith_terrain::geology::Construction::Off,
        painted: None,
    };
    let z0: Vec<f32> = (0..n).map(|i| (0.3 + 0.004 * (i / gw) as f64) as f32).collect();
    let rain = vec![0f32; n];
    // Smallest channel C: a head cell (A = 1) on granite at c = 0.5,
    // 0.012 · 0.3^0.5 = 0.006573 (arithmetic); §5.2 asks T ≥ 10 / C.
    let t = 10.0 / (0.012 * 0.3f64.powf(0.5));
    let run = |c: f64| {
        let mut f = z0.clone();
        let mut cc = col.clone();
        let u = vec![1e-4f64; n];
        let out = bm_stage(&p, sea, &mut f, &mut cc, &u, &rain, c, t, 64);
        assert_eq!(out.clamped, 0, "the fixture's relief must stay under the ceiling");
        // Median over interior rows (away from the outlet row, the top row
        // and each block's edges) of the row-to-row drop.
        let drop = |x: usize, y: usize| f[y * gw + x] as f64 - f[(y - 1) * gw + x] as f64;
        let mut ratios = Vec::new();
        for y in 8..gh - 4 {
            let g: Vec<f64> = (16..gw / 2 - 16).map(|x| drop(x, y)).collect();
            let s: Vec<f64> = (gw / 2 + 16..gw - 16).map(|x| drop(x, y)).collect();
            ratios.push(median(&g).unwrap() / median(&s).unwrap());
        }
        median(&ratios).unwrap()
    };
    let r = run(0.5);
    assert!((r / 2.887 - 1.0).abs() < 0.05, "B13: granite/shale slope ratio at c = 0.5 must be 2.887 within 5 %; got {r}");
    let r0 = run(0.0);
    assert!((r0 - 1.0).abs() < 0.05, "B13: at c = 0 the ratio must be 1 within 5 %; got {r0}");
}

/// A hand-built pre-erosion world for [`construct`]'s fixture test: every
/// array the construction reads, the rest inert.
fn fixture_world(z0: Vec<f32>, col: GeologyColumn, sea: f64) -> WorldState {
    let n = z0.len();
    WorldState {
        sea_level: sea,
        field: std::sync::Arc::new(z0),
        plate_id: vec![0; n],
        boundary_mask: vec![0; n],
        stress_field: vec![0.0; n],
        age_field: std::sync::Arc::new(vec![0.0; n]),
        resistance_field: std::sync::Arc::new(vec![0.0; n]),
        crust_field: std::sync::Arc::new(vec![1.0; n]),
        boundary_type: vec![0; n],
        shear_field: vec![0.0; n],
        volcanic_field: std::sync::Arc::new(vec![0.0; n]),
        impact_field: vec![0.0; n],
        temperature: std::sync::Arc::new(vec![10.0; n]),
        rainfall: std::sync::Arc::new(vec![0.5; n]),
        flow_discharge: std::sync::Arc::new(vec![0.0; n]),
        integrated_drainage: true,
        routing_roughness: None,
        basin_routing: false,
        channels: None,
        stream_order: None,
        river_mask: None,
        river_floor: None,
        gpu_stages_used: Vec::new(),
        geology: cartalith_engine::Geology::Column(Box::new(col)),
        volcanoes: None,
        volcanoes_aged: false,
        sea_floor_settled: false,
    }
}

/// Protects: §5.2's B14 on [`construct`], on a fixture whose answer is known: a
/// sandstone-over-shale basin in granite beside an ocean strip (a 20 m cap in
/// its seaward half that the budget breaches, 400 m in its landward half), and
/// an inland 10 m-cap patch whose breach would be a pit below sea level. Checks: `contact`
/// bit-identical; at `c = 0` the unfilled surface is `z0 − m_to_norm(B)` bit
/// for bit; no new closed depression deeper than the lake threshold; every
/// raised cell's regolith rose by exactly its raise; the inland pit was filled;
/// and Ruling BN's coast -- no land cell ends below sea without being joined
/// to the ocean, and the breached coastal basin does open a bay.
#[test]
fn b14_construction_keeps_the_column_and_makes_no_inland_pits() {
    let (gw, gh) = (96usize, 64usize);
    let n = gw * gh;
    let mut p = params::defaults();
    p.gw = gw;
    p.gh = gh;
    p.world = false;
    let sea = 0.42f64;
    let mpu = p.peak_m / (1.0 - sea);
    let m = |x: f64| x / mpu;
    let mut top = vec![Rock::Granite as u8; n];
    let mut sub = vec![cartalith_terrain::geology::NO_LAYER; n];
    let mut contact = vec![f32::NAN; n];
    let mut z0 = vec![0f32; n];
    for i in 0..n {
        let (x, y) = (i % gw, i / gw);
        // Ocean strip at x < 8; land rises gently inland (0.0002 per cell,
        // 1.4 m at this sea and peak).
        z0[i] = if x < 8 { 0.40 } else { (sea + 0.0005 + 0.0002 * x as f64) as f32 };
        let cap_m = if (8..60).contains(&x) && (16..48).contains(&y) {
            Some(if x < 34 { 20.0 } else { 400.0 })
        } else if (62..69).contains(&x) && (52..60).contains(&y) {
            // Inland, ringed by granite: at c = 0.5 its breach drops it about
            // 2 m below sea (93 m up, 94.9 m of shale budget: arithmetic),
            // while the granite around it stays ~60 m up. An inland pit
            // below sea, which the ocean-seeded fill must refill.
            Some(10.0)
        } else {
            None
        };
        if let Some(h) = cap_m {
            top[i] = Rock::Sandstone as u8;
            sub[i] = Rock::Shale as u8;
            contact[i] = (z0[i] as f64 - m(h)) as f32;
        }
    }
    let col = GeologyColumn { rock_top: top, rock_sub: sub, contact: contact.clone(), regolith: vec![0.0; n], volcanic_setting: vec![0; n], construction: cartalith_terrain::geology::Construction::Off, painted: None };
    let pre = fixture_world(z0.clone(), col, sea);
    let ocean0: Vec<bool> = (0..n).map(|i| (z0[i] as f64) < sea).collect();
    let shape = vec![1.0f64; n];
    let d1 = 60.0;
    let bits = |a: &[f32], b: &[f32]| a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits());
    let budget = budget_m(&p, &pre, &shape, d1, 1.0);
    for (c, rule) in [(0.0, Breach::Step), (0.5, Breach::Step), (0.5, Breach::Continuous)] {
        let out = construct(&p, &pre, &shape, &ocean0, d1, 1.0, c, rule);
        assert!(bits(&out.col.contact, &contact), "B14: construction wrote the contact (c {c}, {rule:?})");
        let rock_blind: Vec<f32> = (0..n).map(|i| (z0[i] as f64 - budget[i] / mpu) as f32).collect();
        assert_eq!(bits(&out.pre_fill, &rock_blind), c == 0.0, "B14: the unfilled surface is z0 - m_to_norm(B) exactly when c = 0 (c {c}, {rule:?})");
        assert_eq!(out.new_pits, 0, "B14: construction made a closed depression (c {c}, {rule:?})");
        for i in 0..n {
            let raise = out.field[i] as f64 - out.pre_fill[i] as f64;
            assert!((out.col.regolith[i] as f64 - raise.max(0.0)).abs() < 1e-7, "B14: cell {i}: regolith must rise by exactly the raise");
        }
        let cls = cartalith_civ::build_water_bodies(&out.field, gw, gh, sea, false, Some(&pre.rainfall)).classification;
        let stranded = (0..n).filter(|&i| !ocean0[i] && (out.field[i] as f64) < sea && cls[i] != 1).count();
        assert_eq!(stranded, 0, "Ruling BN: a land cell went below sea without opening onto the ocean (c {c}, {rule:?})");
        if c == 0.5 {
            // The breach rule, against literals (§4.14 arithmetic with B = 60 m
            // and §2.3's κ): a surviving 400 m sandstone cap is lowered
            // 60·0.8^0.5 = 53.666 m; a breached 20 m cap 60·2.5^0.5 = 94.868 m
            // under Step, and 20 + (60 − 20/0.8^0.5)·2.5^0.5 = 79.510 m under
            // Continuous.
            let low = |x: usize, y: usize| (z0[y * gw + x] as f64 - out.pre_fill[y * gw + x] as f64) * mpu;
            assert!((low(45, 30) - 53.666).abs() < 0.01, "a surviving cap must lower by B·k_t; got {}", low(45, 30));
            let want = if rule == Breach::Step { 94.868 } else { 79.510 };
            assert!((low(20, 30) - want).abs() < 0.01, "a breached cap under {rule:?} must lower by {want} m; got {}", low(20, 30));
            assert!(out.land_to_sea > 0, "the breached coastal basin must open a bay at c = 0.5, or the coast rule is not exercised");
            assert!(out.raised_cells > 0, "the inland breach must be filled at c = 0.5, or the fill is not exercised");
        }
    }
}

// ===========================================================================
// GF-11: rock-aware construction ALONE (owner Ruling BY item 1, 2026-10-10;
// `GEOLOGY_FIRST_SCOPE.md` §4.14, §5.2, §5.9, §5.10, §7 GF-11). Harness only.
// ===========================================================================
//
// The rule construction was shipped by ([`GF11_RULE`], verbatim) and the constants that mirror it. Its measured arms ran
// on the HTML's order of the surface processes and went with it (RR-5a, 2026-12-29); their numbers stand in §5.10.

/// **GF-11's pre-registered go/no-go rule, verbatim (v3).** v1 was written
/// 2026-10-10 before any GF-11 run (sha256 of its snapshot `fba82360...`,
/// recorded in `STATUS.md`) and judged the first run NO-GO. v2 (`fa0b4de3...`)
/// is Ruling BY item 3's amendment of G4 alone, written **after** that first
/// run's numbers were seen, and judged the second run NO-GO on G3. v3 is Ruling
/// BY item 4's amendment of G3 alone (the same existing-depression exemption,
/// applied to arms A and C alike), written **after** both runs' numbers were
/// seen (disclosed in its own text), snapshotted before the third run.
/// No threshold in it may move after a result is seen.
///
/// What differs between the versions, read from the rule text itself (the string
/// is the authority and must not be edited): v1 to v2 changes only G4 (a
/// below-sea land cell that sat in an existing depression of the structural
/// surface is counted and reported, not judged, and the c = 0 identity is stated
/// over non-arc-exempt cells); v2 to v3 changes only G3 (the same
/// existing-depression exemption on the lake share and the 1-3-cell lake count,
/// applied to arms A and C alike, with v2's unexempted readings printed beside
/// them). G1, G2 and G5 and every threshold are v1's, word for word. The
/// `GF11_*` constants below (and the shared `PIN_DEPTH`/`FILL_TOL`) mirror
/// numbers in the string; [`gf11_constants_agree_with_the_rule_text`] reads
/// each number back out of this text and fails if any constant disagrees
/// (found-bug sweep 2026-10-11, R5). The text stays the authority.
const GF11_RULE: &str = "\
GF-11 PRE-REGISTERED RULE v3 (construction alone; Ruling BY items 1, 3 and 4). v1 was written 2026-10-10 before any GF-11 run; v2 was written 2026-10-10 AFTER the first run's numbers were seen, and before the second run; v3 was written 2026-10-10 AFTER the first two runs' numbers were seen, and before the third run.
Disclosure: GF-10 (GEOLOGY_FIRST_SCOPE.md 5.10) already measured this arm once, so this rule is written knowing those numbers. No threshold below is lower than the scope's; every bar dropped is dropped for a reason in the scope's own text, not for its GF-10 result.
Disclosure (v2): the first GF-11 run, judged by v1, read G1 on 3 of 5 seeds, G2 on 5 of 5, G3 failing on seed 24601 at every tau (lake share 6.75 % at tau 1 against A's 2.23 %), G4 failing on every seed (stranded below-sea cells, all inside depressions of z0), G5 1.194 and 1.195; verdict NO-GO. v2 changes ONLY G4, as Ruling BY item 3 directs (owner, 2026-10-10: existing lakes are exempt from B14), and states the population of the c = 0 identity (non-exempt cells only), which v1's code already used. G1, G2, G3 and G5 and every threshold are v1's, word for word.
Disclosure (v3): the second GF-11 run, judged by v2, read G1 on 3 of 5 seeds (fails 12345: top-decile share 0.310; 314159: ratio 1.503), G2 on 5 of 5, G4 passing on every seed, arm and tau, and G3 failing on seed 24601 at every tau (lake share on river paths 6.754 % at tau 1, 6.328 at 0.5, 6.679 at 2, 6.587 at 4, against A's 2.232 %; 1-3-cell lakes 51 against A's 65); G3 passed on the other four seeds at every tau; G5 was not re-run (v1's 1.194 and 1.195 stand as the first run's); verdict NO-GO. A diagnostic outside the rule (gf11_g3_lake_diag) then read, for seed 24601 arm C at tau 1: 2 130 lake cells on river paths, 0 below sea, 1 871 in existing depressions of z0, 259 outside; arm A 700, of which 698 in existing depressions, 2 outside. v3 changes ONLY G3, as Ruling BY item 4 directs (owner, 2026-10-10: the existing-depression exemption extends to G3), and applies the exemption to arms A and C on equal terms. G1, G2, G4 and G5 and every threshold are v2's, word for word.
Setting: 800 km, 2048x1311, five seeds (483920, 24601, 71077345, 12345, 314159); D1 by its rule (median input cap thickness); step breach rule; tau = 1 unless stated; arms A (app world), B (construction alone, c = 0), C (construction alone, c = 0.5).
GO only if ALL of G1-G5 hold. A reading that is not measurable counts as a fail.
 G1  B4, construction's own bar (5.2 revised; 4.14: 'B4 is therefore expected to pass at 800 km'): in arm C, median slope at breach lines / median slope of substrate cells within 5 >= 2.0 AND top-decile share >= 0.40 over input-qualified breach lines, on >= 3 of 5 seeds (GF-10's build-rule seed count, 7 GF-10).
 G2  B4's input-selected twin, replaced: at the cells 4.14's rule PREDICTS from inputs alone to be breach lines at c = 0.5 (two-layer land, not arc-exempt, cap survives B*k_t <= h, with a 4-neighbour two-layer land cell where B*k_t > h), median slope in C / median slope in B over the SAME cells >= 1.2 (5.2's twin relative bar), population >= 100, on >= 3 of 5 seeds.
 G3  B8 (5.2 with its BM extension; amended by Ruling BY item 4): for arm C against A, ocean cells on river paths = 0, river cells that are lake <= A + 2 percentage points, 1-3-cell lakes <= 1.25 x A, on ALL five seeds at EVERY tau in {0.5, 1, 2, 4} (tau scales construction's budget, 4.16). Lake cells in an existing depression of the structural surface (the same mask as G4: flood4(z0) - z0 > 0, seeded at z0's ocean cells and the map's non-wrapping edges, computed once per seed from inputs only) are counted and reported, NOT judged, in BOTH arms A and C, by the same mask: (a) lake share = river-path cells that are lake AND outside that mask, divided by ALL river-path cells (the denominator is v2's, unchanged); (b) 1-3-cell lakes = v2's 4-connected lake bodies of 1-3 cells (found on the full classification, unchanged) that have at least one cell outside that mask; a body wholly inside the mask is exempt. Ocean cells on river paths are judged as in v2 (no exemption). v2's unexempted readings are printed beside them, reported, not gated.
 G4  B14 (GF-11's own bar, amended by Ruling BY item 3), on B and C at tau 1 and on C at every tau, all five seeds: contact bit-identical after construction; 0 new closed depressions deeper than 0.004; every land cell now below sea that was NOT in an existing depression of the structural surface is ocean by build_water_bodies (existing depression: flood4(z0) - z0 > 0, the 4-connected priority flood seeded at z0's ocean cells and the map's non-wrapping edges, the same fill construction uses; such an existing lake bed may go below sea as a lake: its cells are counted and reported, not judged); every cell's regolith rose by exactly its fill raise (within 1e-6 normalised); no cell ends above its structural height (replaces B15's clamp); and on B, the unfilled surface equals z0 - m_to_norm(B) bit for bit on every cell except the arc-exempt ones (9 Q17: land whose exposed rock is andesite or tuff has D = 0 by rule, so the identity is judged on non-exempt cells only; 5.2's 'on every cell' is read this way; 9 Q17's exemption applies in both arms).
 G5  B9 (5.2, unchanged at tau 1): projected construction-alone generation <= 1.20 x the app's median, in EACH of two runs made as separate processes, alone.
Not gated, and why:
 - B13: tests the uplift-driven stage's steady state (5.2: 'GF-12; the positive control through the BM stage'). There is no stage. Dropped.
 - B15: its clamp count and its U0 balance are the stage's (5.2: '(GF-12)'). Construction only lowers, and its fill raises a cell at most back to z0 (the fill is monotone: z <= z0 gives f(z) <= f(z0)), so G4's headroom check replaces the clamp; U0 cancels from B = tau*D1*clamp(Ubar/mean_land(Ubar)) and is not computed. Dropped.
 - B1 and B2: reported, not gated. 4.15: 'That is the relation B1 and B2 test, and it needs U > 0'; B2's 'why 1.5 is principled' is the stage's steady state; their uplift banding (5.9) exists to read that steady state. Under construction alone U = 0 after construction. B1 is also blind to a scarp by arithmetic: a step inside a 9 x 9 window gives the cap cells and the substrate cells beside it the same window relief.
 - B4's scope twin (thin- vs thick-cap quartile): reported, not gated, replaced by G2. Under 4.14 every cell off a breach line is lowered uniformly (a surviving cap by B*k_t, a breached cell by B*k_s), so a quartile's median cell is flat in both arms and the twin cannot see a one-cell scarp (arithmetic from 4.14's table); 5.10 item 3 recorded the quartiles split by geography. G2 keeps the twin's purpose (a population selected by inputs, never by the output) and its relative threshold.
 - B3: reported (unrevised, 5.9).
 - B5-B7, B10-B12: other milestones' bars. 80 and 8000 km: not run for this rule (5.2 applies B4 at 800 km).
Anything else is NO-GO.";

/// G1 and G2's seed count: GF-10's build rule (§7 GF-10, "on at least three
/// of five seeds"), inherited because this, like GF-10's, is a decision to
/// build behind an off switch; GF-13's switch-on still needs §5.2's five.
const GF11_LANDFORM_SEEDS: usize = 3;
/// G1: §5.2's B4 ratio bar (unrevised by §5.9).
const GF11_B4_RATIO: f64 = 2.0;
/// G1: §5.2's B4 top-decile share bar.
const GF11_B4_SHARE: f64 = 0.40;
/// G2: §5.2's twin relative bar ("≥ 1.2 × the rock-blind arm's").
const GF11_TWIN_REL: f64 = 1.2;
/// G5: §5.2's B9 bar.
const GF11_B9_RATIO: f64 = 1.20;
/// G3: §5.2's BM extension of B8, "at every τ in {0.5, 1, 2, 4}".
const GF11_TAUS: [f64; 4] = [0.5, 1.0, 2.0, 4.0];
/// G3: "ocean cells on river paths = 0" (rule v3, unchanged since v1).
const GF11_G3_OCEAN: usize = 0;
/// G3: "river cells that are lake <= A + 2 percentage points" (rule v3).
const GF11_G3_LAKE_PP: f64 = 2.0;
/// G3: "1-3-cell lakes <= 1.25 x A" (rule v3).
const GF11_G3_SMALL_RATIO: f64 = 1.25;

/// The first number written in [`GF11_RULE`] right after `anchor`, for
/// [`gf11_constants_agree_with_the_rule_text`]. Panics if the anchor is absent
/// or occurs more than once (the test would then not know which number it
/// read), or if no number follows it.
fn gf11_rule_number_after(anchor: &str) -> f64 {
    let hits: Vec<usize> = GF11_RULE.match_indices(anchor).map(|(i, _)| i).collect();
    assert_eq!(hits.len(), 1, "anchor {anchor:?} must occur exactly once in GF11_RULE");
    let rest = &GF11_RULE[hits[0] + anchor.len()..];
    let tok: String = rest.chars().take_while(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | '-')).collect();
    let tok = tok.trim_end_matches('.');
    tok.parse().unwrap_or_else(|_| panic!("no number after {anchor:?} (read {tok:?})"))
}

/// Protects: found-bug sweep R5. The `GF11_*` (and the shared `PIN_DEPTH` /
/// `FILL_TOL`) constants the GF-11 measurement judges by must equal the numbers
/// written in the pre-registered rule text [`GF11_RULE`], read out of that text
/// at anchored phrases; the rule text is the authority and neither side may be
/// edited alone. Each anchor is a verbatim fragment of the rule, so a change to
/// either side turns this red. Not ignored: it is pure string parsing.
#[test]
fn gf11_constants_agree_with_the_rule_text() {
    let n = gf11_rule_number_after;
    assert_eq!(n("median slope of substrate cells within 5 >= "), GF11_B4_RATIO, "G1 B4 ratio");
    assert_eq!(n("top-decile share >= "), GF11_B4_SHARE, "G1 top-decile share");
    assert_eq!(n("over input-qualified breach lines, on >= "), GF11_LANDFORM_SEEDS as f64, "G1 seed count");
    assert_eq!(n("over the SAME cells >= "), GF11_TWIN_REL, "G2 twin relative bar");
    assert_eq!(n("population >= 100, on >= "), GF11_LANDFORM_SEEDS as f64, "G2 seed count");
    assert_eq!(n("for arm C against A, ocean cells on river paths = "), GF11_G3_OCEAN as f64, "G3 ocean");
    assert_eq!(n("river cells that are lake <= A + "), GF11_G3_LAKE_PP, "G3 lake share");
    assert_eq!(n("1-3-cell lakes <= "), GF11_G3_SMALL_RATIO, "G3 small lakes");
    assert_eq!(n("0 new closed depressions deeper than "), PIN_DEPTH, "G4 pit depth");
    assert_eq!(n("by exactly its fill raise (within "), FILL_TOL, "G4 fill tolerance");
    assert_eq!(n("projected construction-alone generation <= "), GF11_B9_RATIO, "G5 cost ratio");
    // The tau list, read whole.
    let taus = {
        let anchor = "at EVERY tau in {";
        assert_eq!(GF11_RULE.matches(anchor).count(), 1);
        let start = GF11_RULE.find(anchor).unwrap() + anchor.len();
        let end = start + GF11_RULE[start..].find('}').expect("closing brace");
        GF11_RULE[start..end].split(',').map(|t| t.trim().parse::<f64>().expect("a tau")).collect::<Vec<f64>>()
    };
    assert_eq!(taus, GF11_TAUS.to_vec(), "G3 tau list");
}

// ---------------------------------------------------------------------------
// GF-11 built (2026-10-12): the engine's own construction (`cartalith_erosion::construction`)
// ---------------------------------------------------------------------------

/// Protects: `cartalith_erosion::construction::structural_ocean`, the
/// engine's copy of the classifier's ocean rule (the engine cannot call
/// `cartalith-civ`), equals `build_water_bodies`' class 1 cell for cell: on
/// three seeds' structural surfaces, bounded and whole-world (Rulings Q and
/// T take different branches), and on a constructed surface with its new
/// bays.
#[test]
fn gf11_structural_ocean_is_the_classifiers() {
    for &seed in &[483_920, 24_601, 314_159] {
        for world in [false, true] {
            let mut p = app_params(seed, 800.0, 192, 123);
            p.world = world;
            let bare = WorldParams { carve_rivers: false, passes: cartalith_engine::ErosionPassParams::off(), ..p.clone() };
            let pre = generate_terrain(&bare);
            let mut surfaces = vec![pre.field.to_vec()];
            let built = generate_terrain(&WorldParams { geology_processes: true, relief_model: true, ..bare });
            surfaces.push(built.field.to_vec());
            for f in &surfaces {
                let want: Vec<bool> = cartalith_civ::build_water_bodies(f, p.gw, p.gh, pre.sea_level, world, None).classification.iter().map(|&c| c == 1).collect();
                let got = cartalith_erosion::construction::structural_ocean(f, p.gw, p.gh, pre.sea_level, world);
                assert!(want.iter().any(|&o| o), "seed {seed} world {world}: the fixture must have ocean");
                assert_eq!(got, want, "seed {seed} world {world}: structural_ocean must equal the classifier's ocean");
            }
        }
    }
}
