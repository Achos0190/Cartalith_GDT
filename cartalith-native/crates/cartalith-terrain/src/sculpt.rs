//! The Sculpt editor's landform-stamp registry — `UNIFIED_TOOL_PLAN.md`
//! milestone B, the Terrain group.
//!
//! A direct port of the reference HTML's own shipped Sculpt editor core
//! (`reference/Cartalith Gen1 v2.10.html` lines 8821-9081: `sculptFbm`/
//! `sculptRidged`/`sculptBillow`, `sculptNearestOnStroke`,
//! `SCULPT_GLOBAL_DEF`, `_sculptCtx`, the 13-entry `SCULPT_FEATURES`
//! registry, the 8 `SCULPT_PRESETS`, `sculptStampRadius`/`sculptStampBBox`/
//! `sculptApplyStamp`). That block is flagged in the reference itself as
//! *"pure, DOM-free core"* — it touches no DOM, no module globals, no
//! `field` — which is exactly why the whole of it ports as plain functions
//! and why it is headlessly golden-verifiable (see
//! `tests/terrain_it/golden_parity_sculpt.rs`).
//!
//! ## Where this lives, and why
//!
//! `cartalith-terrain`, not a new crate and not `cartalith-engine`.
//! Milestone A's split — generic stack machinery into `cartalith-spatial`,
//! Cartalith *pipeline* knowledge into `cartalith-engine` — leaves a third
//! category this belongs to: subsystem-domain math. Every one of the
//! thirteen features is a height-field formula; `ARCHITECTURE.md`'s "one
//! crate per subsystem" already names `cartalith-terrain` as the crate that
//! owns the height formula, and the reference itself keeps `SCULPT_FEATURES`
//! in script block 1 next to tectonics rather than anywhere near its UI. A
//! new `cartalith-sculpt` crate would buy a `Cargo.toml` and nothing else:
//! there is no second consumer, no independent test boundary (these tests
//! need `cartalith-noise`, which terrain already depends on), and no
//! dependency it would break. `cartalith-engine` would be wrong for the
//! opposite reason to milestone A's — this is computation, and
//! *"`cartalith-engine` orchestrates; it does not compute"*
//! (`ARCHITECTURE.md`).
//!
//! [`SculptStamp`] implements `cartalith_spatial::Stamp`, so it drops
//! straight into milestone A's `PassBuffer` with its draft/preview/commit/
//! discard and draft-scoped undo. That is this crate's first dependency on
//! `cartalith-spatial` (`cartalith-engine`'s, added in milestone A, was the
//! workspace's first).
//!
//! ## Determinism
//!
//! Every noise call here goes through `cartalith-noise`'s **JS-matching**
//! `vnoise`/`hash`, never the GPU-safe PCG3D `gpu_vnoise`. `DECISIONS.md`
//! §7/§7a govern: §7's golden-parity requirement applies to any CPU path
//! that has a reference ancestor, and §7a's principled-equivalence
//! relaxation is scoped to GPU/optimized paths specifically. A sculpt stamp
//! has a reference ancestor and runs on the CPU, so it must reproduce the
//! reference's own result bit-for-bit at a given seed — verified, not
//! assumed, by `tests/terrain_it/golden_parity_sculpt.rs`.
//!
//! A stamp's effective noise seed is derived exactly as the reference does:
//! `(stamp.seed ^ ((feature_index + 1) * 1013)) >>> 0`, where
//! `feature_index` is the feature's position in [`FEATURE_KEYS`]. **That
//! order is load-bearing** — it is `Object.keys(SCULPT_FEATURES)` order in
//! the reference, and reordering [`FEATURE_KEYS`] would silently change
//! every stamp's noise.

use cartalith_spatial::{Region, Stamp};

use crate::js_round;

// ---------------------------------------------------------------------------
// JS-exact scalar helpers
// ---------------------------------------------------------------------------

/// Reference `clamp01` (line 7568). `f64::clamp` is the exact equivalent of
/// JS's `x<0?0:x>1?1:x` — including NaN, which both propagate because both
/// comparisons are false — and it is what `cartalith-civ`'s own `clamp01`
/// already uses. (`f64::min`/`max` would *not* be equivalent: they swallow
/// NaN.)
pub(crate) fn clamp01(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}

/// The height a stamp writes: the reference's `clamp01(nh)`, except that a
/// cell already above 1 (a summit under owner Ruling DB item 3's higher
/// world ceiling, `TectonicParams::high_ceiling`) is bounded by its own
/// height instead of 1, so a brush passing over it never cuts it back to a
/// flat cap at 1. For `h0 <= 1` this is `clamp01(nh)` exactly (the bound is
/// 1.0), so every reference-path stamp keeps its bits by control flow. A
/// stamp cannot raise a cell above `max(1, h0)`: the old top stays the
/// brush's ceiling.
pub(crate) fn clamp_height(nh: f64, h0: f64) -> f64 {
    nh.clamp(0.0, h0.max(1.0))
}

/// Reference `smoothstep(a,b,x)` (line 7569):
/// `t=clamp01((x-a)/((b-a)||1e-6)); return t*t*(3-2*t)`.
///
/// This copy carried the whole rule and the other three did not, so it is the
/// one that moved to `cartalith-jsmath`; re-exported here because `cliff`
/// genuinely reaches the guard (`smoothstep(-transW, transW, sd)` with
/// `transW == 0` would divide by zero).
pub(crate) use cartalith_jsmath::smoothstep;

/// Reference `lerp` (line 8304).
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

// V8's compensated `Math.hypot`, and its variadic form. Both were written
// here on `UNIFIED_TOOL_PLAN.md` milestone B and re-derived in four other
// crates afterwards; `JS_SEMANTICS_AUDIT.md` §3.2 found three of the four
// copies had lost the specification preamble along the way. One
// implementation now, in `cartalith-jsmath`.
//
// Re-exported rather than imported so `sculpt::js_hypot` keeps meaning what it
// meant to `amplify` and `tile_render`, which both reach it by that path. The
// honesty note milestone B attached still holds and is worth keeping: swapping
// this for plain `sqrt(x*x + y*y)` leaves all 23 cases of
// `tests/terrain_it/golden_parity_sculpt.rs` passing bit-exactly, so it is not
// test-enforced *here*; `cartalith-civ` milestone D found the fixture that
// does enforce it, and `nearest_on_stroke`'s `dist < best` is the comparison
// that would bite if it were simplified.
pub(crate) use cartalith_jsmath::js_hypot;

// ---------------------------------------------------------------------------
// Noise: the three sculpt-specific FBM families
// ---------------------------------------------------------------------------

/// The per-octave seed the reference forms as `s + o*131`, where `s` is a
/// JS Number holding a `>>>0` uint32 and `hash` re-narrows with `(s|0)`.
/// A wrapping `u32` add followed by a reinterpreting cast is exactly that
/// `ToInt32`, for every magnitude these seeds reach.
fn octave_seed(s: u32, o: u32) -> i32 {
    s.wrapping_add(o.wrapping_mul(131)) as i32
}

/// Reference `sculptFbm` (line 8837).
///
/// Deliberately **not** `cartalith_noise::fbm`: that one hardcodes 6
/// octaves / 0.5 persistence / 2.0 lacunarity and returns `[0,1]`, whereas
/// every sculpt feature needs all three as live parameters and was tuned
/// against a `~[-1,1]` range. The reference's own comment says exactly this
/// and calls the range convention deliberate — *"changing it would silently
/// alter results already visually verified"* — so the `*2-1` remap stays.
pub fn sculpt_fbm(x: f64, y: f64, oct: u32, pers: f64, lac: f64, s: u32) -> f64 {
    let (mut amp, mut freq, mut sum, mut nrm) = (1.0f64, 1.0f64, 0.0f64, 0.0f64);
    for o in 0..oct {
        sum += amp * (cartalith_noise::vnoise(x * freq, y * freq, octave_seed(s, o)) * 2.0 - 1.0);
        nrm += amp;
        amp *= pers;
        freq *= lac;
    }
    // JS `return nrm?sum/nrm:0` — falsy covers 0 and NaN.
    if nrm != 0.0 && !nrm.is_nan() {
        sum / nrm
    } else {
        0.0
    }
}

/// Reference `sculptRidged` (line 8838). The `prev` term is a
/// multifractal weight carried between octaves, so octave order matters.
pub fn sculpt_ridged(x: f64, y: f64, oct: u32, pers: f64, lac: f64, s: u32) -> f64 {
    let (mut amp, mut freq, mut sum, mut nrm, mut prev) = (1.0f64, 1.0f64, 0.0f64, 0.0f64, 1.0f64);
    for o in 0..oct {
        let n = cartalith_noise::vnoise(x * freq, y * freq, octave_seed(s, o)) * 2.0 - 1.0;
        let n = 1.0 - n.abs();
        let n = n * n;
        sum += amp * n * prev;
        prev = clamp01(n * 1.6);
        nrm += amp;
        amp *= pers;
        freq *= lac;
    }
    if nrm != 0.0 && !nrm.is_nan() {
        sum / nrm
    } else {
        0.0
    }
}

/// Reference `sculptBillow` (line 8839).
pub fn sculpt_billow(x: f64, y: f64, oct: u32, pers: f64, lac: f64, s: u32) -> f64 {
    let (mut amp, mut freq, mut sum, mut nrm) = (1.0f64, 1.0f64, 0.0f64, 0.0f64);
    for o in 0..oct {
        sum += amp
            * (cartalith_noise::vnoise(x * freq, y * freq, octave_seed(s, o)) * 2.0 - 1.0).abs();
        nrm += amp;
        amp *= pers;
        freq *= lac;
    }
    if nrm != 0.0 && !nrm.is_nan() {
        sum / nrm
    } else {
        0.0
    }
}

// ---------------------------------------------------------------------------
// Stroke geometry
// ---------------------------------------------------------------------------

/// A captured stroke point, in **grid cell** coordinates at the current
/// resolution (the reference captures via `evtToGridLOD` precisely so a
/// stroke behaves identically at any zoom or LOD level).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    /// A stroke point at `(x, y)`, in grid-cell coordinates.
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

/// What [`nearest_on_stroke`] reports about a query point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StrokeHit {
    /// Unsigned distance to the polyline.
    pub dist: f64,
    /// Signed distance — which side of the stroke, by the 2D cross product.
    pub sd: f64,
    /// Arclength along the stroke at the projection (drives `meander`).
    pub s: f64,
    pub tx: f64,
    pub ty: f64,
}

/// Reference `sculptNearestOnStroke` (line 8845).
///
/// A **1-point stroke degenerates to plain radial distance**, which is not
/// an edge case to tidy up but the mechanism by which one registry entry
/// serves both drag strokes and tap-once stamps (the reference's own
/// comment: *"so a single registry entry can serve both stroke- and
/// tap-interactions without a second geometry path"* — Freehand's `mesa`
/// and `volcano` sub-modes rely on it).
pub fn nearest_on_stroke(px: f64, py: f64, pts: &[Point]) -> StrokeHit {
    if pts.len() == 1 {
        let dx = px - pts[0].x;
        let dy = py - pts[0].y;
        let dd = js_hypot(dx, dy);
        return StrokeHit {
            dist: dd,
            sd: dd,
            s: 0.0,
            tx: 1.0,
            ty: 0.0,
        };
    }
    let mut best = f64::INFINITY;
    let mut sd = 0.0f64;
    let mut s_arc = 0.0f64;
    let mut tx = 1.0f64;
    let mut ty = 0.0f64;
    let mut acc = 0.0f64;
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let dx = b.x - a.x;
        let dy = b.y - a.y;
        let l2 = dx * dx + dy * dy;
        // JS `(dx*dx+dy*dy)||1e-9` — a zero-length segment (duplicate
        // captured point) must not divide by zero.
        let l2 = if l2 == 0.0 || l2.is_nan() { 1e-9 } else { l2 };
        let t = (((px - a.x) * dx + (py - a.y) * dy) / l2).clamp(0.0, 1.0);
        let cx = a.x + t * dx;
        let cy = a.y + t * dy;
        let ex = px - cx;
        let ey = py - cy;
        let dist = js_hypot(ex, ey);
        if dist < best {
            best = dist;
            let cross = dx * ey - dy * ex;
            sd = if cross < 0.0 { -dist } else { dist };
            let seg_len = l2.sqrt();
            s_arc = acc + t * seg_len;
            tx = dx / seg_len;
            ty = dy / seg_len;
        }
        acc += l2.sqrt();
    }
    StrokeHit {
        dist: best,
        sd,
        s: s_arc,
        tx,
        ty,
    }
}

// ---------------------------------------------------------------------------
// The registry
// ---------------------------------------------------------------------------

/// One slider in a feature's control set — the reference's
/// `[key, label, min, max, step, default]` tuple, kept as real data rather
/// than folded away, because the Godot options bar / Properties panel
/// milestone F builds needs exactly these ranges and defaults and there is
/// no second source for them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Control {
    pub key: &'static str,
    pub label: &'static str,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub default: f64,
}

const fn ctl(
    key: &'static str,
    label: &'static str,
    min: f64,
    max: f64,
    step: f64,
    default: f64,
) -> Control {
    Control {
        key,
        label,
        min,
        max,
        step,
        default,
    }
}

/// The non-parameter half of a `SCULPT_FEATURES` entry.
#[derive(Debug, Clone, Copy)]
pub struct FeatureMeta {
    /// The reference's own object key — the string a save file or a UI
    /// preset refers to.
    pub key: &'static str,
    pub label: &'static str,
    pub icon: &'static str,
    /// Radial features (Lake, Volcano) measure distance from the stroke's
    /// **centroid**; everything else measures signed distance to the
    /// polyline, so a stroke can meander.
    pub radial: bool,
    /// Per-landform character of the domain-warped edge noise: coastlines
    /// and lakes ragged, mountain ridgelines tight, rivers/valleys clean
    /// (their shape already comes from `meander`), Cliff wandering like a
    /// fault trace.
    pub edge_char: f64,
    pub edge_freq_mul: f64,
    pub hint: &'static str,
    pub controls: &'static [Control],
    /// Sub-modes, only Freehand has any.
    pub modes: &'static [&'static str],
}

/// The thirteen registered landform features.
///
/// The reference consolidated three earlier systems into this one list (its
/// own comment: the PoC's 11, a retired plotline's 7 and a retired
/// direct-paint's 9 *"into ONE list"*), with `ridge` and `freehand` as the
/// two genuinely new entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Feature {
    Mountains,
    Hills,
    Ridge,
    Plateau,
    Cliff,
    Canyon,
    Valley,
    River,
    Lake,
    Basin,
    Coastline,
    Volcano,
    Freehand,
}

/// `Object.keys(SCULPT_FEATURES)` order. **Load-bearing**: the index feeds
/// each stamp's noise seed (`(seed ^ ((i+1)*1013)) >>> 0`), so reordering
/// this array changes every stamp's output.
pub const FEATURE_KEYS: [Feature; 13] = [
    Feature::Mountains,
    Feature::Hills,
    Feature::Ridge,
    Feature::Plateau,
    Feature::Cliff,
    Feature::Canyon,
    Feature::Valley,
    Feature::River,
    Feature::Lake,
    Feature::Basin,
    Feature::Coastline,
    Feature::Volcano,
    Feature::Freehand,
];

/// Freehand's eight sub-modes. `Raise`/`Lower`/`Smooth` follow the drag,
/// `Cliff`/`Ridge`/`Canyon` follow the drag *direction*, `Mesa`/`Volcano`
/// stamp once at a tap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FreehandMode {
    Raise,
    Lower,
    Smooth,
    Cliff,
    Ridge,
    Canyon,
    Mesa,
    Volcano,
}

impl FreehandMode {
    /// The reference's own sub-mode string (`FREEHAND_MODES`' order and
    /// spelling), the one a save file or the UI carries.
    pub fn key(self) -> &'static str {
        match self {
            Self::Raise => "raise",
            Self::Lower => "lower",
            Self::Smooth => "smooth",
            Self::Cliff => "cliff",
            Self::Ridge => "ridge",
            Self::Canyon => "canyon",
            Self::Mesa => "mesa",
            Self::Volcano => "volcano",
        }
    }

    /// The reverse of [`FreehandMode::key`] — added for milestone F's
    /// Godot binding layer, which needs to turn a GDScript-supplied
    /// sub-mode string back into a `FreehandMode` the same way
    /// [`Feature::from_key`] already lets it turn a feature string into a
    /// [`Feature`]. `None` for anything not one of the eight keys.
    pub fn from_key(key: &str) -> Option<Self> {
        Some(match key {
            "raise" => Self::Raise,
            "lower" => Self::Lower,
            "smooth" => Self::Smooth,
            "cliff" => Self::Cliff,
            "ridge" => Self::Ridge,
            "canyon" => Self::Canyon,
            "mesa" => Self::Mesa,
            "volcano" => Self::Volcano,
            _ => return None,
        })
    }
}

const FREEHAND_MODES: &[&str] = &[
    "raise", "lower", "smooth", "cliff", "ridge", "canyon", "mesa", "volcano",
];

const MOUNTAIN_CTL: &[Control] = &[
    ctl("mtnHeight", "Height", 0.1, 0.55, 0.01, 0.42),
    ctl("peakSharpness", "Peak sharpness", 0.6, 3.0, 0.05, 1.5),
    ctl("ridgeFrequency", "Ridge freq", 0.6, 5.0, 0.1, 1.6),
    ctl("ruggedness", "Ruggedness", 0.0, 1.0, 0.01, 0.55),
];
const HILLS_CTL: &[Control] = &[
    ctl("amplitude", "Amplitude", 0.02, 0.3, 0.005, 0.11),
    ctl("rollingFrequency", "Rolling freq", 0.5, 4.0, 0.1, 1.4),
    ctl("softness", "Softness", 0.0, 1.0, 0.01, 0.7),
];
const RIDGE_CTL: &[Control] = &[
    ctl("ridgeHeight", "Height", 0.02, 0.35, 0.005, 0.15),
    ctl("ridgeWidth", "Width frac", 0.1, 0.6, 0.01, 0.28),
    ctl("ridgeFreq", "Detail freq", 0.5, 4.0, 0.1, 1.5),
];
const PLATEAU_CTL: &[Control] = &[
    ctl("plateauHeight", "Rise", 0.03, 0.45, 0.005, 0.26),
    ctl("terraces", "Terraces", 1.0, 8.0, 1.0, 4.0),
    ctl("plateauFreq", "Detail freq", 0.4, 3.0, 0.1, 1.1),
];
const CLIFF_CTL: &[Control] = &[
    ctl("cliffHeight", "Rise", 0.05, 0.45, 0.005, 0.22),
    ctl("cliffSteep", "Steepness", 0.2, 1.0, 0.01, 0.75),
];
const CANYON_CTL: &[Control] = &[
    ctl("canyonDepth", "Depth", 0.03, 0.35, 0.005, 0.18),
    ctl("wallSteepness", "Wall steepness", 0.0, 1.0, 0.01, 0.7),
    ctl("meander", "Meander", 0.0, 0.8, 0.01, 0.35),
];
const VALLEY_CTL: &[Control] = &[
    ctl("valleyDepth", "Depth", 0.03, 0.3, 0.005, 0.14),
    ctl("valleyWidth", "Width frac", 0.3, 1.0, 0.02, 0.85),
    ctl("meander", "Meander", 0.0, 0.8, 0.01, 0.3),
];
const RIVER_CTL: &[Control] = &[
    ctl("riverWidth", "Width (px)", 2.0, 26.0, 1.0, 7.0),
    ctl("riverDepth", "Depth", 0.02, 0.22, 0.005, 0.09),
    ctl("riverMeander", "Meander", 0.0, 0.6, 0.01, 0.28),
    ctl("branchNoise", "Branch noise", 0.0, 1.0, 0.01, 0.5),
];
const LAKE_CTL: &[Control] = &[
    ctl("lakeDepth", "Depth", 0.03, 0.3, 0.005, 0.13),
    ctl("lakeShore", "Shore", 0.05, 0.6, 0.01, 0.25),
];
const BASIN_CTL: &[Control] = &[
    ctl("basinDepth", "Depth", 0.02, 0.25, 0.005, 0.1),
    ctl("basinRough", "Floor rough", 0.0, 1.0, 0.01, 0.4),
];
const COASTLINE_CTL: &[Control] = &[
    ctl("coastAmount", "Amount", 0.1, 1.0, 0.01, 0.85),
    ctl("coastRagged", "Raggedness", 0.4, 4.0, 0.1, 1.6),
];
const VOLCANO_CTL: &[Control] = &[
    ctl("volcHeight", "Cone height", 0.15, 0.6, 0.01, 0.45),
    ctl("craterDepth", "Crater depth", 0.0, 0.9, 0.01, 0.5),
    ctl("volcRadius", "Radius (px)", 30.0, 200.0, 2.0, 110.0),
    ctl("flankRough", "Flank rough", 0.0, 1.0, 0.01, 0.6),
];
// Freehand's one control, "Amount" -- the reference's `SCULPT_FEATURES.freehand.controls` tuple, transcribed like every other feature's *_CTL table above.
const FREEHAND_CTL: &[Control] = &[ctl("amount", "Amount", 0.02, 0.3, 0.005, 0.12)];

impl Feature {
    /// Position in [`FEATURE_KEYS`] — the index the seed derivation uses.
    pub fn index(self) -> usize {
        FEATURE_KEYS
            .iter()
            .position(|&f| f == self)
            .expect("in FEATURE_KEYS")
    }

    /// Look a feature up by the reference's own object key.
    pub fn from_key(key: &str) -> Option<Self> {
        FEATURE_KEYS.iter().copied().find(|f| f.meta().key == key)
    }

    /// Kept as a compact table on purpose (`rustfmt::skip`): it is a
    /// transcription of the reference's own `SCULPT_FEATURES` object
    /// literal, and one line per entry is what makes it diffable against
    /// that source. Expanded to one field per line it runs past 200 lines
    /// and stops reading like the registry it is.
    #[rustfmt::skip]
    pub fn meta(self) -> &'static FeatureMeta {
        match self {
            Self::Mountains => &FeatureMeta {
                key: "mountains", label: "Mountains", icon: "\u{26f0}\u{fe0f}",
                radial: false, edge_char: 1.4, edge_freq_mul: 1.5,
                hint: "Ridged multifractal. Peak sharpness powers the crests; ruggedness adds billow detail.",
                controls: MOUNTAIN_CTL, modes: &[],
            },
            Self::Hills => &FeatureMeta {
                key: "hills", label: "Hills", icon: "\u{1f304}",
                radial: false, edge_char: 0.55, edge_freq_mul: 0.9,
                hint: "Smooth rolling FBM. Softness blends coarse and fine octaves.",
                controls: HILLS_CTL, modes: &[],
            },
            Self::Ridge => &FeatureMeta {
                key: "ridge", label: "Ridge", icon: "\u{26f0}",
                radial: false, edge_char: 1.3, edge_freq_mul: 1.4,
                hint: "A single raised crest along your stroke \u{2014} a linear ridge, distinct from a mountain mass.",
                controls: RIDGE_CTL, modes: &[],
            },
            Self::Plateau => &FeatureMeta {
                key: "plateau", label: "Plateau", icon: "\u{1f7eb}",
                radial: false, edge_char: 1.15, edge_freq_mul: 0.65,
                hint: "Terraced FBM mesa. Sets a flat top; terraces quantize the surface. Never lowers existing terrain.",
                controls: PLATEAU_CTL, modes: &[],
            },
            Self::Cliff => &FeatureMeta {
                key: "cliff", label: "Cliff / Escarpment", icon: "\u{1f9f1}",
                radial: false, edge_char: 0.6, edge_freq_mul: 0.45,
                hint: "The one hard-edge tool: a one-sided escarpment. Steepness sets the transition width; the high side is the left of your stroke direction.",
                controls: CLIFF_CTL, modes: &[],
            },
            Self::Canyon => &FeatureMeta {
                key: "canyon", label: "Canyon", icon: "\u{1faa8}",
                radial: false, edge_char: 0.95, edge_freq_mul: 1.2,
                hint: "Inverted ridged carve with steep walls. Meander offsets the centerline.",
                controls: CANYON_CTL, modes: &[],
            },
            Self::Valley => &FeatureMeta {
                key: "valley", label: "Valley", icon: "\u{1f3de}\u{fe0f}",
                radial: false, edge_char: 0.65, edge_freq_mul: 0.85,
                hint: "Broad U-shaped glacial trough. Gentler and wider than a canyon.",
                controls: VALLEY_CTL, modes: &[],
            },
            Self::River => &FeatureMeta {
                key: "river", label: "River", icon: "\u{1f3de}",
                radial: false, edge_char: 0.4, edge_freq_mul: 0.8,
                hint: "Semi-automatic: carves a bed along your stroke, lowers banks, auto-fills water on commit (locked into riverMask/riverFloor, same as the region-route river tool). Width varies with branch noise; meander wanders the channel.",
                controls: RIVER_CTL, modes: &[],
            },
            Self::Lake => &FeatureMeta {
                key: "lake", label: "Lake", icon: "\u{1f4a7}",
                radial: true, edge_char: 1.25, edge_freq_mul: 0.75,
                hint: "Radial basin (brush = radius). Lowers a bowl and fills it with water on commit (deposited into lakeMask, same as the Water tool used to); shoreline feathers.",
                controls: LAKE_CTL, modes: &[],
            },
            Self::Basin => &FeatureMeta {
                key: "basin", label: "Basin", icon: "\u{1f6d6}",
                radial: false, edge_char: 0.85, edge_freq_mul: 0.9,
                hint: "Broad shallow depression with an FBM floor \u{2014} endorheic sinks, playas. No outlet, unlike Lake.",
                controls: BASIN_CTL, modes: &[],
            },
            Self::Coastline => &FeatureMeta {
                key: "coastline", label: "Coastline", icon: "\u{1f30a}",
                radial: false, edge_char: 1.5, edge_freq_mul: 0.55,
                hint: "Pulls terrain down toward sea level with a ragged fractal edge \u{2014} carves bays and beaches.",
                controls: COASTLINE_CTL, modes: &[],
            },
            Self::Volcano => &FeatureMeta {
                key: "volcano", label: "Volcano", icon: "\u{1f30b}",
                radial: true, edge_char: 1.3, edge_freq_mul: 1.1,
                hint: "Radial cone + crater with ridged flanks. Crater depth carves the summit caldera.",
                controls: VOLCANO_CTL, modes: &[],
            },
            Self::Freehand => &FeatureMeta {
                key: "freehand", label: "Freehand", icon: "\u{270f}\u{fe0f}",
                radial: false, edge_char: 0.3, edge_freq_mul: 0.6,
                hint: "Continuous quick touch-up, no preset landform \u{2014} pick a sub-mode below. Raise/Lower/Smooth follow the drag; Cliff/Ridge/Canyon follow drag direction; Mesa/Volcano stamp once at a tap (a 1-point stroke degenerates to radial distance, so the same geometry serves both interactions).",
                controls: FREEHAND_CTL, modes: FREEHAND_MODES,
            },
        }
    }

    /// The feature's control defaults, as the reference's
    /// `sculptDefaultParams` builds them (each control's 6th tuple element,
    /// plus `modes[0]` where a feature has sub-modes).
    pub fn default_params(self) -> FeatureParams {
        let c = self.meta().controls;
        let d = |i: usize| c[i].default;
        match self {
            Self::Mountains => FeatureParams::Mountains {
                mtn_height: d(0),
                peak_sharpness: d(1),
                ridge_frequency: d(2),
                ruggedness: d(3),
            },
            Self::Hills => FeatureParams::Hills {
                amplitude: d(0),
                rolling_frequency: d(1),
                softness: d(2),
            },
            Self::Ridge => FeatureParams::Ridge {
                ridge_height: d(0),
                ridge_width: d(1),
                ridge_freq: d(2),
            },
            Self::Plateau => FeatureParams::Plateau {
                plateau_height: d(0),
                terraces: d(1),
                plateau_freq: d(2),
            },
            Self::Cliff => FeatureParams::Cliff {
                cliff_height: d(0),
                cliff_steep: d(1),
            },
            Self::Canyon => FeatureParams::Canyon {
                canyon_depth: d(0),
                wall_steepness: d(1),
                meander: d(2),
            },
            Self::Valley => FeatureParams::Valley {
                valley_depth: d(0),
                valley_width: d(1),
                meander: d(2),
            },
            Self::River => FeatureParams::River {
                river_width: d(0),
                river_depth: d(1),
                river_meander: d(2),
                branch_noise: d(3),
            },
            Self::Lake => FeatureParams::Lake {
                lake_depth: d(0),
                lake_shore: d(1),
            },
            Self::Basin => FeatureParams::Basin {
                basin_depth: d(0),
                basin_rough: d(1),
            },
            Self::Coastline => FeatureParams::Coastline {
                coast_amount: d(0),
                coast_ragged: d(1),
            },
            Self::Volcano => FeatureParams::Volcano {
                volc_height: d(0),
                crater_depth: d(1),
                volc_radius: d(2),
                flank_rough: d(3),
            },
            Self::Freehand => FeatureParams::Freehand {
                amount: d(0),
                sub_mode: FreehandMode::Raise,
            },
        }
    }
}

/// A feature's own control values — the reference's per-stamp `f:{...}`
/// bag, typed. Modelled as an enum rather than a `HashMap<String, f64>`
/// because the registry is closed (thirteen entries, fixed keys) and a
/// typo'd key in an untyped bag would silently read as `undefined` and
/// produce `NaN` heights.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FeatureParams {
    Mountains {
        mtn_height: f64,
        peak_sharpness: f64,
        ridge_frequency: f64,
        ruggedness: f64,
    },
    Hills {
        amplitude: f64,
        rolling_frequency: f64,
        softness: f64,
    },
    Ridge {
        ridge_height: f64,
        ridge_width: f64,
        ridge_freq: f64,
    },
    Plateau {
        plateau_height: f64,
        terraces: f64,
        plateau_freq: f64,
    },
    Cliff {
        cliff_height: f64,
        cliff_steep: f64,
    },
    Canyon {
        canyon_depth: f64,
        wall_steepness: f64,
        meander: f64,
    },
    Valley {
        valley_depth: f64,
        valley_width: f64,
        meander: f64,
    },
    River {
        river_width: f64,
        river_depth: f64,
        river_meander: f64,
        branch_noise: f64,
    },
    Lake {
        lake_depth: f64,
        lake_shore: f64,
    },
    Basin {
        basin_depth: f64,
        basin_rough: f64,
    },
    Coastline {
        coast_amount: f64,
        coast_ragged: f64,
    },
    Volcano {
        volc_height: f64,
        crater_depth: f64,
        volc_radius: f64,
        flank_rough: f64,
    },
    Freehand {
        amount: f64,
        sub_mode: FreehandMode,
    },
}

impl FeatureParams {
    /// Which [`Feature`] this params bag belongs to -- the enum variant
    /// carries the answer, so this is a plain projection, never a lookup
    /// that could disagree with it.
    pub fn feature(&self) -> Feature {
        match self {
            Self::Mountains { .. } => Feature::Mountains,
            Self::Hills { .. } => Feature::Hills,
            Self::Ridge { .. } => Feature::Ridge,
            Self::Plateau { .. } => Feature::Plateau,
            Self::Cliff { .. } => Feature::Cliff,
            Self::Canyon { .. } => Feature::Canyon,
            Self::Valley { .. } => Feature::Valley,
            Self::River { .. } => Feature::River,
            Self::Lake { .. } => Feature::Lake,
            Self::Basin { .. } => Feature::Basin,
            Self::Coastline { .. } => Feature::Coastline,
            Self::Volcano { .. } => Feature::Volcano,
            Self::Freehand { .. } => Feature::Freehand,
        }
    }
}

/// The shape of the brush's coverage ramp — **a port addition, not in the
/// reference**, which hardwires [`Falloff::Smooth`]'s `smoothstep` at all
/// three of its coverage sites and offers no choice.
///
/// ## Why this is an enum and not "a preset over `hardness`"
///
/// `hardness` was checked first, because a named preset over a control that
/// already ships is a much smaller row than a new formula. It is not enough,
/// and the reason is structural rather than a matter of taste: `hardness`
/// feeds exactly one quantity, `feather` (`max(2, rad*(1-hardness))` radial,
/// `max(1.5, R*(1-hardness))` otherwise), and `feather` is the *denominator*
/// of the ramp coordinate. So the whole `hardness` slider traces a
/// one-parameter family of **horizontally scaled copies of one S curve** — it
/// moves the band's *width* and can never change its *shape*.
///
/// Measured, not asserted (`falloff_shapes_are_not_reachable_by_hardness`
/// below sweeps all 101 hardness steps at 0.01 against each shape, at
/// `rad = 32`): the closest smoothstep to Linear is still **0.0962** off in
/// coverage, to Sharp **0.1071**, and Constant is unreachable outright
/// because `feather` is *floored* at 2 cells, so even `hardness = 1.0` keeps
/// a ~2-cell ramp. All three needed a branch; none was a preset in disguise.
///
/// ## Why there is no curve editor here, and there should not be one
///
/// A user-drawn falloff curve is the obvious next ask and it is the wrong
/// one. Blender 5's brush-asset conversion is the evidence: brushes whose
/// hand-authored curve merely *approximated* smoothstep were converted back
/// to the built-in Smooth preset, because the curve widget had earned less
/// than the presets it was drawn to imitate. Four named shapes cover what
/// the curve was being used for, are one enum wide in a save file, and can
/// be reasoned about in a doc comment. A curve cannot.
///
/// ## The other three brush asks, scoped and not started
///
/// All three are cheap to *name* and expensive to *build*, and the reason
/// is the same in each case: [`SculptStamp::apply_into`] is a
/// **per-pixel-independent** function of one distance, and each of these
/// breaks that invariant somewhere all thirteen feature formulas can see.
/// Written down here so the next reader inherits the estimate instead of
/// re-deriving it.
///
/// * **Elliptical tip.** The stamp's shape enters as a single scalar — `r_c`
///   for radial features, `d`/`sd`/`s` for stroke ones — and every one of the
///   thirteen `eval` arms is written against that scalar (Ridge's gaussian
///   over `sd`, Volcano's cone over `r_c`, Canyon's walls over `d`). An
///   anisotropic tip means those distances stop being isotropic, so it is not
///   one new branch in `coverage` but a review of all thirteen formulas plus
///   `bbox`, which currently pads a square from one radius. Golden-relevant:
///   every one of `golden_parity_sculpt.rs`'s 22 hashes runs through those
///   same arms.
/// * **Stroke spacing / jitter.** Both need a **stroke accumulator** — state
///   carried between points — where today a stroke is a polyline resolved by
///   `nearest_on_stroke` in one pass with no memory. Spacing also changes
///   what a stamp *is*: one stamp per dab rather than one per stroke, which
///   the draft (`PassBuffer<SculptStamp>`), the stamp stack UI, undo and the
///   save format all count.
/// * **Airbrush.** Time-dependent, so identical input produces different
///   output — the one property this engine's whole golden-parity discipline
///   is built on not having. It would need its own accumulation buffer and
///   its own testing story before a line of it was written.
///
/// The falloff shapes above avoid all of that precisely because they change
/// only how one already-computed distance becomes a weight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Falloff {
    /// `smoothstep(0, 1, t)` — the reference's own ramp and the default, so
    /// an untouched brush is bit-identical to the pre-`Falloff` engine.
    #[default]
    Smooth,
    /// `t` — a constant-slope cone. Reads as a chamfer rather than a fillet.
    Linear,
    /// `t³` — coverage collapses fast off the crest, so the interior stays
    /// full and the skirt is thin.
    ///
    /// Cubic rather than square, and the reason is a measurement rather than
    /// taste. Both are legitimate — a square-law Sharp is **0.102** of full
    /// height from `Smooth` at its peak, far above the 1/255 an 8-bit
    /// channel can show — but the cube separates further from *both* of its
    /// neighbours: 0.154 from `Smooth` against the square's 0.102, and 0.128
    /// from `Linear` against 0.083. Four names spread over more picture is
    /// worth more than four names crowded into less. Measured on a Mountains
    /// stroke, brush 12, `edge_noise` 0, 96×96, by building each variant and
    /// diffing the fields; **not** on a Ridge one, which would have shown
    /// ~0 for every shape (see
    /// `ridge_is_immune_to_the_falloff_because_its_own_gaussian_is_narrower`).
    Sharp,
    /// `1` inside the radius, `0` outside — no ramp at all. Deliberately
    /// aliased: this is the shape you pick when you want a mesa wall or a
    /// stencil edge, and softening it is what the other three are for.
    Constant,
}

impl Falloff {
    /// Registry order, and the integer a save file and the globals bag carry.
    pub const ALL: [Falloff; 4] =
        [Falloff::Smooth, Falloff::Linear, Falloff::Sharp, Falloff::Constant];

    /// The save-file / globals-bag integer for this shape, in registry order.
    pub fn index(self) -> u32 {
        match self {
            Falloff::Smooth => 0,
            Falloff::Linear => 1,
            Falloff::Sharp => 2,
            Falloff::Constant => 3,
        }
    }

    /// An out-of-range index is [`Falloff::Smooth`], not an error: an index
    /// this build does not have came from a newer file, and the reference's
    /// own ramp is the honest thing to draw instead of refusing to open it.
    pub fn from_index(i: u32) -> Falloff {
        *Falloff::ALL.get(i as usize).unwrap_or(&Falloff::Smooth)
    }

    /// The save-file / preset-key string for this shape.
    pub fn key(self) -> &'static str {
        match self {
            Falloff::Smooth => "smooth",
            Falloff::Linear => "linear",
            Falloff::Sharp => "sharp",
            Falloff::Constant => "constant",
        }
    }

    /// The shape's display label for the brush options bar.
    pub fn label(self) -> &'static str {
        match self {
            Falloff::Smooth => "Smooth",
            Falloff::Linear => "Linear",
            Falloff::Sharp => "Sharp",
            Falloff::Constant => "Constant",
        }
    }

    /// Coverage for a ramp coordinate `t = (radius - distance) / feather`.
    ///
    /// `Smooth`'s arm is the **same call expression** the three `cov =`
    /// sites used before this enum existed, so identity is by control flow
    /// rather than by arithmetic (`MISTAKES.md`: "identity by control flow
    /// beats identity by arithmetic") — there is no re-derivation that could
    /// round differently.
    pub fn coverage(self, t: f64) -> f64 {
        match self {
            Falloff::Smooth => smoothstep(0.0, 1.0, t),
            Falloff::Linear => clamp01(t),
            Falloff::Sharp => {
                let u = clamp01(t);
                u * u * u
            }
            // `> 0.0`, matching where `smoothstep(0,1,t)` first leaves zero,
            // so the covered set is the same set — only its ramp is gone.
            Falloff::Constant => f64::from(u8::from(t > 0.0)),
        }
    }
}

/// The eight shared brush/noise globals — the reference's `SCULPT_GLOBAL_DEF`
/// (line 8862) and per-stamp `g:{...}` bag — **plus one this port added**,
/// [`SculptGlobals::falloff`], which the reference has no equivalent of.
///
/// `brush_size` is in **grid cells** at the current resolution (the
/// reference converted the PoC's fixed-512-canvas pixel convention on
/// purpose, matching every other brush-radius slider in the file); a km
/// readout is derived at UI time from `mapWidthKm / gw`, never stored.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SculptGlobals {
    /// Slider range 6..200, step 1 (cells).
    pub brush_size: f64,
    /// 0..1, step 0.01. Narrows the falloff band as it rises (harder edge).
    pub hardness: f64,
    /// 0..1.5, step 0.01. Scales the coverage weight into an effect
    /// strength — coverage *shape* and effect *strength* are independently
    /// tunable, which is why the reference has both sliders.
    pub intensity: f64,
    /// 1..20, step 0.5.
    pub noise_scale: f64,
    /// 1..8, step 1.
    pub octaves: u32,
    /// 0.20..0.90, step 0.01.
    pub persistence: f64,
    /// 1.40..3.20, step 0.05.
    pub lacunarity: f64,
    /// 0..1, step 0.01. Amplitude of the domain warp applied to the
    /// coverage mask itself.
    pub edge_noise: f64,
    /// **Port addition, no reference counterpart.** The ramp's *shape*, where
    /// `hardness` above is only its *width* — see [`Falloff`] for the
    /// measurement that showed the two are not substitutes. Defaults to
    /// [`Falloff::Smooth`], which is what the reference hardwires, so every
    /// pinned golden keeps its value.
    pub falloff: Falloff,
}

impl Default for SculptGlobals {
    /// `SCULPT_GLOBAL_DEF`, verbatim, plus `falloff` at the shape the
    /// reference hardwires.
    fn default() -> Self {
        Self {
            brush_size: 32.0,
            hardness: 0.5,
            intensity: 1.0,
            noise_scale: 5.0,
            octaves: 5,
            persistence: 0.5,
            lacunarity: 2.0,
            edge_noise: 0.55,
            falloff: Falloff::Smooth,
        }
    }
}

/// One of the eight one-click presets (`SCULPT_PRESETS`, line 9005) — a
/// parameter seed; **the user still paints the stroke**.
///
/// Every one of the eight overrides exactly one global (`noiseScale`) and
/// nothing else — checked, not assumed — so this models that one override
/// concretely rather than carrying a general override bag no preset uses.
#[derive(Debug, Clone, Copy)]
pub struct Preset {
    pub name: &'static str,
    pub feature: Feature,
    pub noise_scale: f64,
    params: PresetParams,
}

/// One [`Preset`]'s feature-specific override values, positional in each
/// feature's own control order (see that feature's `*_CTL` table) -- kept
/// private and un-labelled because only [`Preset::apply`] ever unpacks one,
/// straight into the matching [`FeatureParams`] variant.
#[derive(Debug, Clone, Copy)]
enum PresetParams {
    Hills(f64, f64, f64),
    Mountains(f64, f64, f64, f64),
    Canyon(f64, f64, f64),
    Volcano(f64, f64, f64, f64),
    Plateau(f64, f64, f64),
    Valley(f64, f64, f64),
}

impl Preset {
    /// The preset's feature params, and its `noiseScale` written into
    /// `globals` — the reference applies both together when a preset button
    /// is clicked.
    pub fn apply(&self, globals: &mut SculptGlobals) -> FeatureParams {
        globals.noise_scale = self.noise_scale;
        match self.params {
            PresetParams::Hills(amplitude, rolling_frequency, softness) => FeatureParams::Hills {
                amplitude,
                rolling_frequency,
                softness,
            },
            PresetParams::Mountains(mtn_height, peak_sharpness, ridge_frequency, ruggedness) => {
                FeatureParams::Mountains {
                    mtn_height,
                    peak_sharpness,
                    ridge_frequency,
                    ruggedness,
                }
            }
            PresetParams::Canyon(canyon_depth, wall_steepness, meander) => FeatureParams::Canyon {
                canyon_depth,
                wall_steepness,
                meander,
            },
            PresetParams::Volcano(volc_height, crater_depth, volc_radius, flank_rough) => {
                FeatureParams::Volcano {
                    volc_height,
                    crater_depth,
                    volc_radius,
                    flank_rough,
                }
            }
            PresetParams::Plateau(plateau_height, terraces, plateau_freq) => {
                FeatureParams::Plateau {
                    plateau_height,
                    terraces,
                    plateau_freq,
                }
            }
            PresetParams::Valley(valley_depth, valley_width, meander) => FeatureParams::Valley {
                valley_depth,
                valley_width,
                meander,
            },
        }
    }
}

/// `SCULPT_PRESETS`, all eight, in the reference's own order.
pub const SCULPT_PRESETS: [Preset; 8] = [
    Preset {
        name: "Rolling Hills",
        feature: Feature::Hills,
        noise_scale: 6.0,
        params: PresetParams::Hills(0.1, 1.5, 0.8),
    },
    Preset {
        name: "Alps",
        feature: Feature::Mountains,
        noise_scale: 5.0,
        params: PresetParams::Mountains(0.52, 1.9, 2.2, 0.55),
    },
    Preset {
        name: "Rockies",
        feature: Feature::Mountains,
        noise_scale: 4.0,
        params: PresetParams::Mountains(0.44, 1.15, 1.6, 0.85),
    },
    Preset {
        name: "Badlands",
        feature: Feature::Canyon,
        noise_scale: 9.0,
        params: PresetParams::Canyon(0.2, 0.85, 0.5),
    },
    Preset {
        name: "Volcanic Isle",
        feature: Feature::Volcano,
        noise_scale: 5.0,
        params: PresetParams::Volcano(0.5, 0.55, 110.0, 0.7),
    },
    Preset {
        name: "Mesa",
        feature: Feature::Plateau,
        noise_scale: 4.0,
        params: PresetParams::Plateau(0.3, 5.0, 0.9),
    },
    Preset {
        name: "Karst",
        feature: Feature::Hills,
        noise_scale: 15.0,
        params: PresetParams::Hills(0.13, 2.4, 0.2),
    },
    Preset {
        name: "Glacial Valley",
        feature: Feature::Valley,
        noise_scale: 4.0,
        params: PresetParams::Valley(0.17, 0.95, 0.2),
    },
];

// ---------------------------------------------------------------------------
// The stamp
// ---------------------------------------------------------------------------

/// How a feature's `val` combines with the cell's existing height.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// `h = h0 + k * val` — a coverage-weighted delta.
    Add,
    /// `h = h0 + k * (val - h0)` — a coverage-weighted lerp toward `val`.
    Set,
}

/// The per-pixel context the reference shares across a whole stamp
/// application (`_sculptCtx`, line 8866 — one object, no per-pixel
/// allocation). Here it is a plain stack value, which costs nothing and
/// removes the shared-mutable-global hazard entirely.
struct Ctx {
    seed: u32,
    octaves: u32,
    persistence: f64,
    lacunarity: f64,
    /// Noise frequency band, `noiseScale / gw` — resolution-independent,
    /// so a stamp looks the same at any grid size.
    nb: f64,
    /// `brush_size`.
    r: f64,
    /// The feature's own radius (Volcano's `volcRadius`, else `brush_size`).
    radius: f64,
    px: f64,
    py: f64,
    /// Unsigned distance to the stroke.
    d: f64,
    /// Signed distance to the stroke.
    sd: f64,
    /// Arclength at the projection.
    s: f64,
    /// Radial distance from the centroid (radial features only).
    r_c: f64,
    /// The destination cell's current height.
    h0: f64,
    /// Coverage weight scaled by intensity.
    k: f64,
    sea_level: f64,
}

impl Ctx {
    /// [`sculpt_fbm`] at this cell, `nb * scale` as the base frequency and
    /// the stamp's own seed -- every feature's plain-FBM detail term.
    fn fbm(&self, scale: f64) -> f64 {
        let b = self.nb * scale;
        sculpt_fbm(
            self.px * b,
            self.py * b,
            self.octaves,
            self.persistence,
            self.lacunarity,
            self.seed,
        )
    }
    /// [`sculpt_ridged`] at this cell, seeded `+700` off the base seed so it
    /// samples a different noise stream than [`Ctx::fbm`] at the same point.
    fn ridged(&self, scale: f64) -> f64 {
        let b = self.nb * scale;
        sculpt_ridged(
            self.px * b,
            self.py * b,
            self.octaves,
            self.persistence,
            self.lacunarity,
            self.seed.wrapping_add(700),
        )
    }
    /// [`sculpt_billow`] at this cell, seeded `+1400` off the base seed for
    /// the same reason [`Ctx::ridged`] is `+700`.
    fn billow(&self, scale: f64) -> f64 {
        let b = self.nb * scale;
        sculpt_billow(
            self.px * b,
            self.py * b,
            self.octaves,
            self.persistence,
            self.lacunarity,
            self.seed.wrapping_add(1400),
        )
    }
    /// Sinusoidal centerline offset along arclength — what lets River,
    /// Canyon and Valley wander instead of tracking the raw stroke.
    fn meander(&self, amp: f64) -> f64 {
        let s = self.s;
        amp * (0.7 * (s * 0.04).sin() + 0.3 * (s * 0.11 + 1.3).sin())
    }
}

/// What one feature's `apply()` decided for one cell.
struct Effect {
    mode: Mode,
    val: f64,
    /// The water-surface height this cell wants, if any — River and Lake
    /// are the only two features that produce one (`c.waterOut`, `NaN` for
    /// "none" in the reference, `None` here).
    water_out: Option<f64>,
}

/// One finished stroke: the reference's stamp object
/// `{type, seed, pts, g, f, hidden}`, minus `hidden` (milestone A moved
/// that onto `PassEntry`, where a stack edit belongs) and minus the cached
/// `_cx`/`_cy` (recomputed by [`SculptStamp::centroid`], which is four
/// arithmetic ops and removes a mutate-during-bbox side effect).
///
/// **It stores no pixel data.** A stamp is a recipe, re-evaluated over its
/// own padded bounding box every time it is previewed or baked, which is
/// what makes milestone A's draft stack cheap to snapshot, reorder and
/// throw away.
#[derive(Debug, Clone, PartialEq)]
pub struct SculptStamp {
    pub seed: u32,
    /// The captured stroke polyline in grid coordinates. A single point is
    /// legal and means a tap.
    pub points: Vec<Point>,
    pub globals: SculptGlobals,
    pub params: FeatureParams,
    /// **Divergence from the reference, deliberate.** The reference reads
    /// `state.seaLevel` live at apply time (`P.seaLevel = seaLevel`, passed
    /// into `sculptApplyStamp` per call) so that moving the sea-level slider
    /// mid-draft re-renders existing Plateau/Coastline stamps against the new
    /// level. `cartalith_spatial::Stamp::apply` takes only a destination, so
    /// the value has to live on the recipe. To reproduce the live-read
    /// behaviour a caller re-stamps the draft's sea level (see
    /// [`SculptStamp::with_sea_level`]) when the slider moves — the same
    /// result, an explicit step instead of an implicit global read.
    ///
    /// Since Ruling AQ (2026-09-24) the sea level is a live control
    /// (`WorldGen::set_sea_level_live`, `cartalith-godot/src/sea_live_bridge.rs`),
    /// and it re-stamps every draft stamp through `with_sea_level`
    /// (`PassBuffer::rewrite_stamps`, undo/redo snapshots included) as it
    /// moves -- owner ruling 17's live read. A **committed** stamp is
    /// already baked into the height field and does not follow a later move:
    /// there is no stamp left to re-read.
    ///
    /// Only Plateau and Coastline read it.
    pub sea_level: f64,
    /// **ET-D3 (`EDITING_TOOLS_SCOPE.md`).** Optional pointer pressure, one
    /// value in `[0, 1]` per entry of [`SculptStamp::points`], in the same order.
    ///
    /// **`None` means "the device reported no pressure" and nothing else.** It
    /// is never `1.0` and never `0.0` (`MISTAKES.md`: never encode no value as a
    /// plausible value). Where it is `None` the coverage weight is **not
    /// multiplied at all** (control flow, not `x 1.0`: see [`weigh`]), so every
    /// stamp built without pressure -- every `golden_parity_sculpt` fixture, every
    /// pre-ET-D3 save -- evaluates exactly the arithmetic it always did.
    ///
    /// Where it is `Some`, the coverage weight `k` becomes
    /// `cov x intensity x p(s)`, `p(s)` being the pressure interpolated linearly
    /// along the stroke's arclength at `s` (the arclength
    /// [`nearest_on_stroke`] reports for the cell). Radial features (Lake,
    /// Volcano) have no `s`; they use the **mean** of the stroke's pressure
    /// (a labelled judgement, matching their centroid-of-points centre).
    ///
    /// A vector whose length differs from `points` is treated as absent at apply
    /// time ([`SculptStamp::pressure_table`]) rather than guessed at. Build one
    /// through [`SculptStamp::with_pressure`], which validates.
    ///
    /// Pressure does **not** change the stamp's radius or [`SculptStamp::bbox`]
    /// (that is the elliptical-tip cost `Falloff`'s doc names; out of ET-D3).
    pub pressure: Option<Vec<f32>>,
}

impl SculptStamp {
    /// A stamp with a feature's default controls and the default globals, and
    /// **no pressure** ([`SculptStamp::pressure`] is `None`).
    pub fn new(feature: Feature, seed: u32, points: Vec<Point>, sea_level: f64) -> Self {
        Self {
            seed,
            points,
            globals: SculptGlobals::default(),
            params: feature.default_params(),
            sea_level,
            pressure: None,
        }
    }

    /// This stamp with `pressure` attached -- **only if it is valid**: exactly
    /// one finite value per point (and at least one point). Each value is
    /// clamped to `[0, 1]`. An invalid vector leaves the stamp's pressure
    /// **absent** (`None`), never a repaired or defaulted one: a length that
    /// does not match the polyline cannot say which point a value belongs to.
    pub fn with_pressure(mut self, pressure: Vec<f32>) -> Self {
        let ok = !pressure.is_empty()
            && pressure.len() == self.points.len()
            && pressure.iter().all(|p| p.is_finite());
        self.pressure = ok.then(|| pressure.into_iter().map(|p| p.clamp(0.0, 1.0)).collect());
        self
    }

    /// The per-stamp pressure lookup, or `None` when the stamp has no usable
    /// pressure (absent, empty, or not one value per point).
    ///
    /// The cumulative arclength is built with **the same arithmetic as
    /// [`nearest_on_stroke`]'s `acc`** (including its `1e-9` stand-in for a
    /// zero-length segment), so the `s` a cell reports lands exactly on this
    /// table's knots at a vertex.
    fn pressure_table(&self) -> Option<PressureTable> {
        let p = self.pressure.as_ref()?;
        if p.is_empty() || p.len() != self.points.len() {
            return None;
        }
        let mut cum = Vec::with_capacity(p.len());
        let mut acc = 0.0f64;
        cum.push(0.0);
        for w in self.points.windows(2) {
            let (dx, dy) = (w[1].x - w[0].x, w[1].y - w[0].y);
            let l2 = dx * dx + dy * dy;
            let l2 = if l2 == 0.0 || l2.is_nan() { 1e-9 } else { l2 };
            acc += l2.sqrt();
            cum.push(acc);
        }
        let p: Vec<f64> = p.iter().map(|&v| f64::from(v)).collect();
        let mean = p.iter().sum::<f64>() / p.len() as f64;
        Some(PressureTable { cum, p, mean, radial: self.feature().meta().radial })
    }

    /// This stamp's feature -- a thin forward to [`FeatureParams::feature`]
    /// so a caller holding a `SculptStamp` need not reach into `.params`.
    pub fn feature(&self) -> Feature {
        self.params.feature()
    }

    /// Rebuilt copy at a new sea level — the explicit stand-in for the
    /// reference's live `state.seaLevel` read (see [`SculptStamp::sea_level`]).
    pub fn with_sea_level(&self, sea_level: f64) -> Self {
        Self {
            sea_level,
            ..self.clone()
        }
    }

    /// `sculptStampRadius` (line 9020): Volcano alone sizes itself from its
    /// own `volcRadius` control rather than the shared brush size, because
    /// its cone profile is defined in terms of that radius.
    pub fn radius(&self) -> f64 {
        match self.params {
            FeatureParams::Volcano { volc_radius, .. } => volc_radius,
            _ => self.globals.brush_size,
        }
    }

    /// Mean of the stroke points — the centre radial features measure from.
    /// Returns `(0, 0)` for an empty stroke (which never reaches `apply`).
    pub fn centroid(&self) -> (f64, f64) {
        if self.points.is_empty() {
            return (0.0, 0.0);
        }
        let n = self.points.len() as f64;
        let (mut cx, mut cy) = (0.0, 0.0);
        for p in &self.points {
            cx += p.x;
            cy += p.y;
        }
        (cx / n, cy / n)
    }

    /// `sculptStampBBox` (line 9021), as the reference's inclusive
    /// `{x0,y0,x1,y1}` clipped to the grid. `None` when the padded box falls
    /// entirely outside.
    ///
    /// The padding is `radius + feather + edgeAmp + 3` precisely so a
    /// domain-warped edge cannot spill outside the box a stamp promises to
    /// touch. Note the reference computes `feather` here as
    /// `max(2, rad*(1-hardness))` for *every* feature, while `apply` uses
    /// `max(1.5, R*(1-hardness))` for non-radial ones — ported as-is: the
    /// bbox's floor is the larger of the two, so the box always covers what
    /// `apply` writes, and "fixing" the inconsistency would change which
    /// tiles a stamp reports as touched.
    ///
    /// [`Falloff`] deliberately does **not** enter this calculation. Every
    /// shape's support is a subset of `Smooth`'s (each is zero wherever
    /// `t <= 0`), so the box this returns still covers what `apply_into`
    /// writes for all four — and narrowing it for `Constant`, whose skirt is
    /// genuinely empty, would move every pinned bbox in
    /// `golden_parity_sculpt.rs` the moment someone tidied the two cases into
    /// one. The box is allowed to be generous; it is not allowed to be wrong.
    fn bbox(&self, w: usize, h: usize) -> Option<(usize, usize, usize, usize)> {
        if self.points.is_empty() || w == 0 || h == 0 {
            return None;
        }
        let meta = self.feature().meta();
        let rad = self.radius();
        let feather = 2.0f64.max(rad * (1.0 - self.globals.hardness));
        let edge_amp = self.globals.edge_noise * rad * 0.34 * meta.edge_char;
        let m = rad + feather + edge_amp + 3.0;

        let (x0, y0, x1, y1) = if meta.radial {
            let (cx, cy) = self.centroid();
            (cx - m, cy - m, cx + m, cy + m)
        } else {
            let (mut lx, mut ly, mut hx, mut hy) = (
                f64::INFINITY,
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::NEG_INFINITY,
            );
            for p in &self.points {
                lx = lx.min(p.x);
                ly = ly.min(p.y);
                hx = hx.max(p.x);
                hy = hy.max(p.y);
            }
            (lx - m, ly - m, hx + m, hy + m)
        };
        if !(x0.is_finite() && y0.is_finite() && x1.is_finite() && y1.is_finite()) {
            return None;
        }
        // JS `Math.max(0, x0|0)`: `|0` is ToInt32, i.e. truncation toward
        // zero, and only then the clamp to 0.
        let ix0 = (x0.trunc() as i64).max(0);
        let iy0 = (y0.trunc() as i64).max(0);
        let ix1 = (x1.ceil() as i64).min(w as i64 - 1);
        let iy1 = (y1.ceil() as i64).min(h as i64 - 1);
        if ix1 < ix0 || iy1 < iy0 {
            return None;
        }
        Some((ix0 as usize, iy0 as usize, ix1 as usize, iy1 as usize))
    }

    /// Applies this stamp into `field` (and optionally a water-surface
    /// array), the direct port of `sculptApplyStamp` (line 9033).
    ///
    /// * `field` — full grid, row-major, `f32` exactly like the reference's
    ///   `Float32Array field`. Each write rounds to `f32` at the same point
    ///   the JS assignment would, which later stamps in the stack then read
    ///   back — so the rounding point is parity-relevant, not incidental.
    /// * `water` — the optional `W` array (`-1` = no water). Only River and
    ///   Lake ever write it, and only where their own `waterOut` exceeds
    ///   what is already there.
    /// * `water_only` — the commit-time Lake hook: compute the water-surface
    ///   test against the **already-baked** height without writing `field`
    ///   again. The reference's own comment is explicit that calling this a
    ///   second time with `water_only = false` *"would double-carve the
    ///   bowl"*. (Consumed by milestone C; ported now because it is one
    ///   branch inside the function this milestone owns, and splitting it out
    ///   would mean porting the function twice.)
    pub fn apply_into(
        &self,
        field: &mut [f32],
        mut water: Option<&mut [f32]>,
        w: usize,
        h: usize,
        water_only: bool,
    ) {
        let Some((x0, y0, x1, y1)) = self.bbox(w, h) else {
            return;
        };
        assert_eq!(field.len(), w * h, "field length must equal w * h");
        let g = self.globals;
        let brush_r = g.brush_size;
        let rad = self.radius();
        // ET-D3: `None` for every stamp without pressure, in which case
        // `weigh` below returns `k` untouched.
        let ptab = self.pressure_table();

        // Freehand/Smooth is the one feature that bypasses the per-pixel
        // apply() path entirely: a 4-neighbour blur over a stable pre-loop
        // snapshot. The reference's comment says why, and it is a real
        // correctness point, not a style one -- "the generic
        // per-pixel-independent apply() path can't read stable neighbour
        // state mid-scan". Reading the live-mutating buffer would make the
        // blur direction-dependent (already-smoothed cells feeding the next
        // cell's average), which is exactly the artifact this avoids.
        if let FeatureParams::Freehand {
            sub_mode: FreehandMode::Smooth,
            ..
        } = self.params
        {
            let full = field.to_vec();
            for py in y0..=y1 {
                for px in x0..=x1 {
                    let (cov, s_arc) = self.smooth_hit(px, py);
                    if cov <= 0.0 {
                        continue;
                    }
                    let i = py * w + px;
                    let l = if px > 0 { full[i - 1] } else { full[i] };
                    let rt = if px < w - 1 { full[i + 1] } else { full[i] };
                    let u = if py > 0 { full[i - w] } else { full[i] };
                    let dn = if py < h - 1 { full[i + w] } else { full[i] };
                    // Coverage site 1 of 2 (ET-D3): `cov x intensity x p(s)`.
                    let k = weigh(ptab.as_ref(), cov * g.intensity, s_arc);
                    let avg = (l as f64 + rt as f64 + u as f64 + dn as f64) * 0.25;
                    field[i] = clamp_height(full[i] as f64 + (avg - full[i] as f64) * k, full[i] as f64) as f32;
                }
            }
            // Note: the reference returns here regardless of `water_only`,
            // so a smooth stamp writes height even on a water-only pass.
            // Only Lake stamps are ever passed `water_only`, so this is
            // unreachable in practice; ported as-is rather than "fixed".
            return;
        }

        let cc = self.cover_ctx();
        let seed = cc.seed;
        let nb = g.noise_scale / w as f64;

        for py in y0..=y1 {
            for px in x0..=x1 {
                let Some(hit) = self.cover_at(&cc, px, py) else {
                    continue;
                };
                let i = py * w + px;
                let ctx = Ctx {
                    seed,
                    octaves: g.octaves,
                    persistence: g.persistence,
                    lacunarity: g.lacunarity,
                    nb,
                    r: brush_r,
                    radius: rad,
                    px: px as f64,
                    py: py as f64,
                    d: hit.d,
                    sd: hit.sd,
                    s: hit.s,
                    r_c: hit.r_c,
                    h0: field[i] as f64,
                    // Coverage site 2 of 2 (ET-D3): `cov x intensity x p(s)`,
                    // `s` being the arclength `cover_at` read off `hit`.
                    k: weigh(ptab.as_ref(), hit.cov * g.intensity, hit.s),
                    sea_level: self.sea_level,
                };
                let eff = self.eval(&ctx);
                if !water_only {
                    let nh = match eff.mode {
                        Mode::Add => ctx.h0 + ctx.k * eff.val,
                        Mode::Set => ctx.h0 + ctx.k * (eff.val - ctx.h0),
                    };
                    field[i] = clamp_height(nh, ctx.h0) as f32;
                }
                if let (Some(wa), Some(wo)) = (water.as_deref_mut(), eff.water_out)
                    && wo > wa[i] as f64
                {
                    wa[i] = wo as f32;
                }
            }
        }
    }

    /// Freehand/Smooth's coverage at one cell -- the blur branch of
    /// [`SculptStamp::apply_into`] and [`SculptStamp::footprint`] share it, so
    /// the cells a Smooth stamp reports are by construction the cells it blurs.
    fn smooth_cov(&self, px: usize, py: usize) -> f64 {
        self.smooth_hit(px, py).0
    }

    /// [`SculptStamp::smooth_cov`]'s coverage **and** the arclength `s` of the
    /// nearest stroke point, which ET-D3's pressure lookup needs. The coverage
    /// expression is the one `smooth_cov` always had, moved here verbatim.
    fn smooth_hit(&self, px: usize, py: usize) -> (f64, f64) {
        let g = &self.globals;
        let brush_r = g.brush_size;
        let feather = 1.5f64.max(brush_r * (1.0 - g.hardness));
        let hit = nearest_on_stroke(px as f64, py as f64, &self.points);
        (g.falloff.coverage((brush_r - hit.dist) / feather), hit.s)
    }

    /// The per-stamp constants the per-pixel coverage test needs, computed
    /// once per stamp. Moved out of [`SculptStamp::apply_into`] verbatim --
    /// same expressions, same order -- so [`SculptStamp::footprint`] can ask
    /// the same question without a second transcription of it.
    fn cover_ctx(&self) -> CoverCtx {
        let g = self.globals;
        let meta = self.feature().meta();
        let brush_r = g.brush_size;
        let rad = self.radius();
        let feather = if meta.radial {
            2.0f64.max(rad * (1.0 - g.hardness))
        } else {
            1.5f64.max(brush_r * (1.0 - g.hardness))
        };
        let (cx, cy) = self.centroid();
        let edge_amp = g.edge_noise * rad * 0.34 * meta.edge_char;
        let warp = edge_amp > 0.01;
        let wf = (2.3 / 8.0f64.max(rad)) * meta.edge_freq_mul;
        let wf2 = wf * 3.4;
        // `(st.seed ^ ((index+1)*1013)) >>> 0` -- FEATURE_KEYS order is
        // load-bearing here.
        let seed = self.seed ^ ((self.feature().index() as u32 + 1) * 1013);
        let warp_seed = seed.wrapping_add(2100);
        let detail_oct = g.octaves.saturating_sub(1).max(2);
        CoverCtx {
            radial: meta.radial,
            edge_char: meta.edge_char,
            brush_r,
            rad,
            feather,
            cx,
            cy,
            edge_amp,
            warp,
            wf,
            wf2,
            seed,
            warp_seed,
            detail_oct,
        }
    }

    /// One cell's coverage on the per-pixel path, or `None` where the stamp
    /// gives it none -- exactly the cells [`SculptStamp::apply_into`] skips
    /// with `continue`. Moved out of that loop verbatim.
    fn cover_at(&self, cc: &CoverCtx, px: usize, py: usize) -> Option<CoverHit> {
        let g = &self.globals;
        let (fx, fy) = (px as f64, py as f64);
        let (mut qx, mut qy) = (fx, fy);
        if cc.warp {
            let wx = sculpt_fbm(
                fx * cc.wf,
                fy * cc.wf,
                g.octaves,
                g.persistence,
                g.lacunarity,
                cc.warp_seed,
            );
            let wy = sculpt_fbm(
                (fx + 211.3) * cc.wf,
                (fy + 57.7) * cc.wf,
                g.octaves,
                g.persistence,
                g.lacunarity,
                cc.warp_seed,
            );
            qx = fx + wx * cc.edge_amp;
            qy = fy + wy * cc.edge_amp;
        }
        let (mut d, mut sd, mut s_arc, mut r_c) = (0.0, 0.0, 0.0, 0.0);
        let mut cov;
        if cc.radial {
            r_c = js_hypot(qx - cc.cx, qy - cc.cy);
            cov = g.falloff.coverage((cc.rad - r_c) / cc.feather);
        } else {
            let hit = nearest_on_stroke(qx, qy, &self.points);
            d = hit.dist;
            sd = hit.sd;
            s_arc = hit.s;
            cov = g.falloff.coverage((cc.brush_r - d) / cc.feather);
        }
        if cov <= 0.0 {
            return None;
        }
        // A second, higher-frequency noise term roughens only the
        // partially-covered rim (`cov < 1`), so the interior stays
        // solid while the silhouette breaks up.
        //
        // Under `Falloff::Constant` this block is unreachable by
        // construction rather than by a guard: that shape only ever
        // returns 0 or 1, and 0 has already returned above. A hard
        // edge therefore stays hard however high `edge_noise` is set,
        // which is the behaviour that name promises.
        if cc.warp && cov < 1.0 {
            let detail = sculpt_fbm(
                fx * cc.wf2 + 500.7,
                fy * cc.wf2 - 330.2,
                cc.detail_oct,
                g.persistence,
                g.lacunarity,
                cc.warp_seed,
            );
            cov = clamp01(cov + detail * 0.17 * g.edge_noise * cc.edge_char);
            if cov <= 0.0 {
                return None;
            }
        }
        Some(CoverHit { d, sd, s: s_arc, r_c, cov })
    }

    /// Calls `visit(i)` for every cell index `i = y * w + x` this stamp gives
    /// a **non-zero weight** -- the cells [`SculptStamp::apply_into`] actually
    /// computes a new height for, not its padded [`SculptStamp::bbox`].
    ///
    /// The weight is `coverage * intensity` (`Ctx::k`), so a stamp at
    /// intensity `0` -- the control's legal minimum -- writes nothing and
    /// reports nothing. Coverage is decided by the same
    /// [`SculptStamp::cover_at`] / [`SculptStamp::smooth_cov`] calls
    /// `apply_into` makes, and it never reads the field, so the footprint is
    /// a property of the recipe alone: it can be taken before a commit bakes
    /// the stamp, and it does not depend on what earlier stamps did.
    ///
    /// **Pressure-agnostic (ET-D3).** The footprint is decided by coverage and
    /// intensity alone. A stamp whose [`SculptStamp::pressure`] is `0.0` at some
    /// point therefore still reports the cells near it although their weight is
    /// `0`: a deliberate superset (a pressure-0 point is a real touch of the
    /// pen, and Ruling AS clears paint where the user drew).
    ///
    /// Added for Ruling AS (2026-09-24): a sculpt commit clears the painted
    /// override cells under each committed stamp, and this is "under".
    pub fn footprint(&self, w: usize, h: usize, mut visit: impl FnMut(usize)) {
        let Some((x0, y0, x1, y1)) = self.bbox(w, h) else {
            return;
        };
        if !(self.globals.intensity > 0.0) {
            return;
        }
        let smooth = matches!(
            self.params,
            FeatureParams::Freehand {
                sub_mode: FreehandMode::Smooth,
                ..
            }
        );
        let cc = self.cover_ctx();
        for py in y0..=y1 {
            for px in x0..=x1 {
                let hit = if smooth {
                    self.smooth_cov(px, py) > 0.0
                } else {
                    self.cover_at(&cc, px, py).is_some()
                };
                if hit {
                    visit(py * w + px);
                }
            }
        }
    }

    /// The thirteen `apply(c, P)` bodies, transcribed one for one.
    fn eval(&self, c: &Ctx) -> Effect {
        let add = |val: f64| Effect {
            mode: Mode::Add,
            val,
            water_out: None,
        };
        let set = |val: f64| Effect {
            mode: Mode::Set,
            val,
            water_out: None,
        };
        match self.params {
            // Ridged multifractal: peak sharpness powers the crests,
            // ruggedness adds billow detail scaled *by the peak* so the
            // roughness lands on the ridges rather than the flats.
            FeatureParams::Mountains {
                mtn_height,
                peak_sharpness,
                ridge_frequency,
                ruggedness,
            } => {
                let r = c.ridged(ridge_frequency);
                let peak = r.powf(peak_sharpness);
                let rug = (c.billow(ridge_frequency * 3.5) * 0.5 + 0.5) * ruggedness * 0.3;
                add((peak + rug * peak) * mtn_height)
            }
            // Softness blends a fine octave band toward a coarse one.
            FeatureParams::Hills {
                amplitude,
                rolling_frequency,
                softness,
            } => {
                let coarse = c.fbm(rolling_frequency) * 0.5 + 0.5;
                let fine = c.fbm(rolling_frequency * 2.6) * 0.5 + 0.5;
                add(amplitude * lerp(fine, coarse, softness))
            }
            // A gaussian crest across the stroke's signed distance.
            FeatureParams::Ridge {
                ridge_height,
                ridge_width,
                ridge_freq,
            } => {
                let wid = 1.0f64.max(c.r * ridge_width);
                let perp_fall = (-(c.sd * c.sd) / (wid * wid * 0.5)).exp();
                let detail = 0.65 + 0.35 * (c.fbm(ridge_freq) * 0.5 + 0.5);
                add(ridge_height * perp_fall * detail)
            }
            // `set` to `max(h0, level)`, NOT `add` -- this monotonic "never
            // lowers existing terrain" behaviour (the reference's own hint
            // string says so) is what makes Plateau a flatten/terrace tool
            // rather than another raise brush.
            FeatureParams::Plateau {
                plateau_height,
                terraces,
                plateau_freq,
            } => {
                let mut terr = c.fbm(plateau_freq) * 0.5 + 0.5;
                // JS `Math.max(1, P.terraces|0)` -- truncate, then floor at 1.
                let steps = 1.0f64.max(terraces.trunc());
                terr = js_round(terr * steps) / steps;
                let level = c.sea_level + plateau_height + (terr - 0.5) * 0.03;
                set(c.h0.max(level))
            }
            // The one hard-edge tool: a one-sided step across the stroke,
            // centred on zero so it raises one side and lowers the other.
            FeatureParams::Cliff {
                cliff_height,
                cliff_steep,
            } => {
                let trans_w = 1.0f64.max((1.02 - cliff_steep) * c.r * 0.5);
                let step = smoothstep(-trans_w, trans_w, c.sd);
                add(cliff_height * (step - 0.5))
            }
            FeatureParams::Canyon {
                canyon_depth,
                wall_steepness,
                meander,
            } => {
                let lat = c.meander(meander * c.r);
                let dd = (c.sd - lat).abs();
                let t = clamp01(dd / c.r);
                let floor_frac = 0.22;
                let wall = if t < floor_frac {
                    1.0
                } else {
                    1.0 - smoothstep(floor_frac, 1.0, t)
                };
                let wall = wall.powf(1.0 / (0.35 + wall_steepness * 1.4));
                let floor_n = (c.fbm(3.0) * 0.5 + 0.5) * 0.03;
                add(-(canyon_depth * wall) + floor_n * wall)
            }
            // cos^2 across the trough gives the broad U profile that
            // distinguishes a glacial valley from a canyon's steep V.
            FeatureParams::Valley {
                valley_depth,
                valley_width,
                meander,
            } => {
                let lat = c.meander(meander * c.r);
                let dd = (c.sd - lat).abs();
                let t = clamp01(dd / (c.r * valley_width));
                let u = (t * std::f64::consts::PI * 0.5).cos();
                add(-(valley_depth * u * u))
            }
            FeatureParams::River {
                river_width,
                river_depth,
                river_meander,
                branch_noise,
            } => {
                let lat = c.meander(river_meander * c.r);
                let dd = (c.sd - lat).abs();
                // Shadows the brush radius: a river is never narrower than
                // its own channel plus two cells of bank.
                let r = c.r.max(river_width + 2.0);
                let hw = river_width * (1.0 + 0.45 * branch_noise * c.fbm(0.7));
                let bank_f = 1.0 - smoothstep(hw, r, dd);
                let mut target = c.h0 - river_depth * 0.45 * bank_f;
                let mut water_out = None;
                if dd < hw {
                    let chan = 1.0 - smoothstep(hw * 0.5, hw, dd);
                    target -= river_depth * 0.55 * chan;
                    // The water surface is computed against the bank height
                    // this stamp will actually produce (h0 lerped by k),
                    // not against the raw target -- otherwise a
                    // low-intensity stroke would flood above its own banks.
                    let final_bank = c.h0 + c.k * ((c.h0 - river_depth * 0.45 * bank_f) - c.h0);
                    water_out = Some(final_bank - river_depth * 0.12);
                }
                Effect {
                    mode: Mode::Set,
                    val: target,
                    water_out,
                }
            }
            FeatureParams::Lake {
                lake_depth,
                lake_shore,
            } => {
                let r = clamp01(c.r_c / c.radius);
                let bowl = 1.0 - r * r;
                let floor = c.h0 - lake_depth * bowl;
                let surf = c.h0 - lake_depth * lake_shore;
                let final_h = c.h0 + c.k * (floor - c.h0);
                Effect {
                    mode: Mode::Set,
                    val: floor,
                    water_out: if final_h < surf { Some(surf) } else { None },
                }
            }
            FeatureParams::Basin {
                basin_depth,
                basin_rough,
            } => {
                let t = clamp01(c.d / c.r);
                let bowl = (1.0 - t).powf(1.6);
                let floor_n = c.fbm(2.2) * 0.04 * basin_rough;
                add(-(basin_depth * bowl) + floor_n * bowl)
            }
            // Defined entirely in terms of sea level: it pulls terrain
            // toward it, which is why Coastline needs no water-mask gate.
            FeatureParams::Coastline {
                coast_amount,
                coast_ragged,
            } => {
                let rag = c.fbm(coast_ragged) * 0.06;
                let target = c.sea_level - 0.05 + rag;
                set(lerp(c.h0, target, coast_amount))
            }
            FeatureParams::Volcano {
                volc_height,
                crater_depth,
                volc_radius: _,
                flank_rough,
            } => {
                let r = clamp01(c.r_c / c.radius);
                let rim = 0.55;
                let profile = if r >= rim {
                    1.0 - smoothstep(rim, 1.0, r)
                } else {
                    lerp(1.0 - crater_depth, 1.0, smoothstep(0.0, rim, r))
                };
                let rr = r / rim;
                // Fade the ridged flank noise in over the crater floor with
                // a smoothstep written out inline (the reference's own
                // `(r/rim)*(r/rim)*(3-2*(r/rim))`).
                let fade = if rr < 1.0 {
                    rr * rr * (3.0 - 2.0 * rr)
                } else {
                    1.0
                };
                let flank = c.ridged(3.5) * 0.12 * flank_rough * fade;
                add(volc_height * profile + flank)
            }
            FeatureParams::Freehand { amount, sub_mode } => match sub_mode {
                FreehandMode::Raise => add(amount),
                FreehandMode::Lower => add(-amount),
                // Unreachable: apply_into's dedicated blur pass returns
                // before eval() for this sub-mode. Kept because the
                // reference keeps it, and because a no-op is the right
                // answer if it ever is reached.
                FreehandMode::Smooth => set(c.h0),
                // The five shaped sub-modes live in `freehand_shape` so that the
                // assistant's region edit (`region_edit::Op::Stamp`, Ruling FW item 1)
                // evaluates the very same formulas rather than a second transcription.
                FreehandMode::Cliff
                | FreehandMode::Ridge
                | FreehandMode::Canyon
                | FreehandMode::Mesa
                | FreehandMode::Volcano => match freehand_shape(sub_mode, amount, c.r, c.sd, c.d, c.h0) {
                    Some((true, v)) => set(v),
                    Some((false, v)) => add(v),
                    None => set(c.h0),
                },
            },
        }
    }
}

/// The closed forms of Freehand's five shaped sub-modes (`Cliff`, `Ridge`, `Canyon`, `Mesa`,
/// `Volcano`), moved verbatim out of [`SculptStamp::eval`] (Ruling FW item 1) so the sculpt stamp and
/// the assistant's region edit share one formula. `amount` is the sub-mode's own control, `r` the brush
/// radius, `sd` the signed and `d` the unsigned distance to the path (a one-point path makes both the
/// radial distance), `h0` the cell's height. Returns `(is_set, value)`: `false` means add `value` to the
/// cell (weighted by coverage), `true` means lerp the cell toward `value`; `None` for a sub-mode that is
/// not one of the five. **No noise and no randomness**: the result is a function of its arguments alone,
/// which is why a preview of it can equal its Apply.
pub fn freehand_shape(mode: FreehandMode, amount: f64, r: f64, sd: f64, d: f64, h0: f64) -> Option<(bool, f64)> {
    Some(match mode {
        FreehandMode::Cliff => {
            let edge = sd / (r * 0.12);
            (false, amount * (edge / (1.0 + edge * edge).sqrt()))
        }
        FreehandMode::Ridge => {
            let pf = (-(sd * sd) / (r * r * 0.08)).exp();
            (false, amount * pf)
        }
        FreehandMode::Canyon => {
            let c_w = r * 0.18;
            let w_w = r * 0.45;
            let ad = sd.abs();
            (
                false,
                if ad < c_w {
                    -amount * 1.5 * (1.0 - ad / c_w)
                } else if ad < w_w {
                    amount * 0.35 * (1.0 - (ad - c_w) / (w_w - c_w))
                } else {
                    0.0
                },
            )
        }
        FreehandMode::Mesa => {
            let t = clamp01(d / r);
            let mesa_h = h0 + amount * 1.25;
            (
                true,
                if t < 0.6 {
                    h0.max(mesa_h)
                } else {
                    let u = (t - 0.6) / 0.4;
                    h0.max(mesa_h * (1.0 - u * u) + h0 * (u * u))
                },
            )
        }
        FreehandMode::Volcano => {
            let t = clamp01(d / r);
            (false, amount * 1.5 * 0.0f64.max(1.0 - t).powf(1.8))
        }
        FreehandMode::Raise | FreehandMode::Lower | FreehandMode::Smooth => return None,
    })
}

/// The pressure lookup of one stamp ([`SculptStamp::pressure_table`]): the
/// polyline's cumulative arclength at each vertex and the pressure there.
struct PressureTable {
    /// Arclength at each vertex, `cum[0] == 0`, built exactly as
    /// [`nearest_on_stroke`] accumulates `s`.
    cum: Vec<f64>,
    /// Pressure at each vertex, in `[0, 1]`.
    p: Vec<f64>,
    /// Mean of `p`: what a radial feature (no `s`) reads. Labelled judgement.
    mean: f64,
    /// Whether the stamp's feature is radial (Lake, Volcano).
    radial: bool,
}

impl PressureTable {
    /// `p(s)`: linear interpolation along arclength, held constant beyond the
    /// ends (a cell whose nearest point is an end cap reads the end's value).
    /// A radial feature ignores `s` and gets [`PressureTable::mean`].
    fn at(&self, s: f64) -> f64 {
        if self.radial {
            return self.mean;
        }
        let last = self.p.len() - 1;
        // The last vertex whose arclength is <= s.
        let i = self.cum.partition_point(|&c| c <= s).saturating_sub(1);
        if i >= last {
            return self.p[last];
        }
        let seg = self.cum[i + 1] - self.cum[i];
        let t = if seg > 0.0 { ((s - self.cum[i]) / seg).clamp(0.0, 1.0) } else { 0.0 };
        self.p[i] + (self.p[i + 1] - self.p[i]) * t
    }
}

// `SCALE_CALLS`: how many times [`scale`] has run on this thread -- a test-only
// counter, so a test can assert the **control flow** ("the pressure-absent path
// never multiplies") that a hash comparison cannot see: `x * 1.0 == x` bit for
// bit. (A plain comment: rustc rejects a doc comment on `thread_local!`.)
#[cfg(test)]
thread_local! {
    static SCALE_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The one place the coverage weight is multiplied by pressure. Counted under
/// `cfg(test)` ([`SCALE_CALLS`]).
fn scale(k: f64, p: f64) -> f64 {
    #[cfg(test)]
    SCALE_CALLS.with(|c| c.set(c.get() + 1));
    k * p
}

/// The coverage weight with pressure applied: `k` **untouched** (not `k * 1.0`)
/// when the stamp has no pressure, `k x p(s)` when it does. See
/// [`SculptStamp::pressure`] for why the absent case must skip by control flow.
fn weigh(table: Option<&PressureTable>, k: f64, s: f64) -> f64 {
    match table {
        None => k,
        Some(t) => scale(k, t.at(s)),
    }
}

/// [`SculptStamp::cover_ctx`]'s per-stamp constants.
struct CoverCtx {
    radial: bool,
    edge_char: f64,
    brush_r: f64,
    rad: f64,
    feather: f64,
    cx: f64,
    cy: f64,
    edge_amp: f64,
    warp: bool,
    wf: f64,
    wf2: f64,
    seed: u32,
    warp_seed: u32,
    detail_oct: u32,
}

/// [`SculptStamp::cover_at`]'s answer for one covered cell: the coverage and
/// the stroke-distance terms `eval` reads.
struct CoverHit {
    d: f64,
    sd: f64,
    s: f64,
    r_c: f64,
    cov: f64,
}

impl Stamp for SculptStamp {
    type Cell = f32;

    /// [`SculptStamp::bbox`], reshaped into `cartalith_spatial`'s
    /// half-open `Region` -- an empty (zero-size) region for the "touches
    /// nothing" case, which `bbox` reports as `None`.
    fn bounds(&self, width: usize, height: usize) -> Region {
        match self.bbox(width, height) {
            Some((x0, y0, x1, y1)) => Region::new(x0, y0, x1 - x0 + 1, y1 - y0 + 1),
            None => Region::new(0, 0, 0, 0),
        }
    }

    /// [`PassBuffer`](cartalith_spatial::PassBuffer)'s entry point: a height-only
    /// bake with no water-surface array and no `water_only` dry run -- the
    /// common case [`SculptStamp::apply_into`] exists to generalise.
    fn apply(&self, dst: &mut [f32], width: usize, height: usize) {
        self.apply_into(dst, None, width, height, false);
    }
}

/// Unit coverage for the registry's shape (thirteen features in the
/// reference's own order, control ranges/defaults, sub-modes), the stroke
/// geometry helpers, `bbox`/`footprint`, each feature's defining property
/// (Plateau never lowers, Cliff is one-sided, carve vs. build direction),
/// determinism, `PassBuffer` integration, and `Falloff`. The bit-exact
/// per-feature values are `tests/terrain_it/golden_parity_sculpt.rs`'s job, not this
/// file's -- these tests check *shape*, not the reference's own numbers.
#[cfg(test)]
mod tests {
    use super::*;
    use cartalith_spatial::{DirtyTracker, PassBuffer};

    /// Protects: Ruling DB's stamp bound -- at or under 1 it is the
    /// reference's `clamp01` (both ends), and a cell above 1 is neither cut
    /// to 1 by a small change nor raised above itself.
    #[test]
    fn a_stamp_never_cuts_a_summit_above_one() {
        assert_eq!(clamp_height(1.3, 0.9), 1.0);
        assert_eq!(clamp_height(-0.2, 0.5), 0.0);
        assert_eq!(clamp_height(0.7, 0.6), 0.7);
        assert_eq!(clamp_height(1.29, 1.3), 1.29);
        assert_eq!(clamp_height(1.5, 1.3), 1.3);
    }

    /// A flat field of `w * h` cells, all at height `v`.
    fn flat(w: usize, h: usize, v: f32) -> Vec<f32> {
        vec![v; w * h]
    }

    /// A two-point horizontal stroke, `(10,32) -> (54,32)` on a grid large
    /// enough to hold it with room for a stamp's padding.
    fn stroke() -> Vec<Point> {
        vec![Point::new(10.0, 32.0), Point::new(54.0, 32.0)]
    }

    /// `feature`'s default-params stamp over [`stroke`], seed `1234`,
    /// `brush_size` narrowed to 12 cells so a 64x64+ grid has visible
    /// padded-vs-not-padded structure around it.
    fn stamp(feature: Feature) -> SculptStamp {
        let mut s = SculptStamp::new(feature, 1234, stroke(), 0.5);
        s.globals.brush_size = 12.0;
        s
    }

    // ---- footprint (Ruling AS) ----

    /// Protects: every cell `apply_into` changes is in the footprint, for every feature
    /// and every Freehand sub-mode; the footprint is strictly smaller than the
    /// padded bbox; and intensity 0 reports nothing.
    #[test]
    fn footprint_covers_every_cell_apply_changes_and_is_not_the_bbox() {
        // Protects: footprint is a superset of every cell apply_into
        // actually changes, for every feature and Freehand sub-mode; it is
        // strictly smaller than the padded bbox when the bbox is not itself
        // clipped to the grid; and intensity 0 reports an empty footprint.
        let (w, h) = (160usize, 160usize);
        // `stamp()`'s stroke moved 50 cells in from the edge, so the padded box
        // is not clipped and "smaller than the box" means something.
        let shifted = |f: Feature| {
            let mut s = stamp(f);
            for p in &mut s.points {
                *p = Point::new(p.x + 50.0, p.y + 50.0);
            }
            s
        };
        let mut cases: Vec<SculptStamp> = FEATURE_KEYS.iter().map(|&f| shifted(f)).collect();
        for &m in FREEHAND_MODES {
            let mut s = shifted(Feature::Freehand);
            if let FeatureParams::Freehand { sub_mode, .. } = &mut s.params {
                *sub_mode = FreehandMode::from_key(m).unwrap();
            }
            cases.push(s);
        }
        for s in &cases {
            // A non-flat base so Smooth's blur has something to move.
            let base: Vec<f32> = (0..w * h).map(|i| 0.3 + 0.4 * (((i * 7919) % 97) as f32 / 97.0)).collect();
            let mut f = base.clone();
            s.apply_into(&mut f, None, w, h, false);
            let mut fp = vec![false; w * h];
            s.footprint(w, h, |i| fp[i] = true);
            let changed_outside = (0..w * h).filter(|&i| f[i] != base[i] && !fp[i]).count();
            assert_eq!(changed_outside, 0, "{:?}: a changed cell lies outside the footprint", s.params);
            let covered = fp.iter().filter(|&&v| v).count();
            let (x0, y0, x1, y1) = s.bbox(w, h).unwrap();
            let boxed = (x1 - x0 + 1) * (y1 - y0 + 1);
            assert!(covered > 0, "{:?}: empty footprint", s.params);
            // Volcano sizes itself from its own 110-cell radius, so its box is
            // clipped to the whole grid and there is no corner to leave out.
            let clipped = x0 == 0 || y0 == 0 || x1 == w - 1 || y1 == h - 1;
            if !clipped {
                assert!(covered < boxed, "{:?}: footprint {covered} vs bbox {boxed}", s.params);
            }
        }
        let mut s = stamp(Feature::Mountains);
        s.globals.intensity = 0.0;
        let mut any = false;
        s.footprint(w, h, |_| any = true);
        assert!(!any, "intensity 0 writes nothing, so it covers nothing");
    }

    // ---- registry shape ----

    /// Protects: FEATURE_KEYS' key order and count against the
    /// reference's SCULPT_FEATURES, and that Feature::index() agrees
    /// with each feature's position -- the order the noise-seed
    /// derivation depends on.
    #[test]
    fn the_registry_has_the_reference_s_thirteen_features_in_order() {
        let keys: Vec<&str> = FEATURE_KEYS.iter().map(|f| f.meta().key).collect();
        assert_eq!(
            keys,
            vec![
                "mountains",
                "hills",
                "ridge",
                "plateau",
                "cliff",
                "canyon",
                "valley",
                "river",
                "lake",
                "basin",
                "coastline",
                "volcano",
                "freehand",
            ]
        );
        for (i, f) in FEATURE_KEYS.iter().enumerate() {
            assert_eq!(f.index(), i, "index feeds the seed derivation");
        }
    }

    /// Protects: exactly Lake and Volcano carry `radial: true` in the
    /// registry -- the flag that switches a feature between centroid
    /// distance and stroke signed-distance.
    #[test]
    fn only_lake_and_volcano_are_radial() {
        let radial: Vec<&str> = FEATURE_KEYS
            .iter()
            .filter(|f| f.meta().radial)
            .map(|f| f.meta().key)
            .collect();
        assert_eq!(radial, vec!["lake", "volcano"]);
    }

    /// Protects: every non-Freehand feature's `modes` list is empty, and
    /// Freehand's has exactly the eight registered sub-modes.
    #[test]
    fn only_freehand_has_sub_modes_and_it_has_eight() {
        for f in FEATURE_KEYS {
            let n = f.meta().modes.len();
            if f == Feature::Freehand {
                assert_eq!(n, 8);
            } else {
                assert_eq!(n, 0, "{} should have no sub-modes", f.meta().key);
            }
        }
    }

    /// Protects: every registered control's `default` lies within its
    /// own `[min, max]`, for all thirteen features -- a transcription
    /// slip in a `*_CTL` table would open a slider already out of range.
    #[test]
    fn every_control_default_is_inside_its_own_range() {
        for f in FEATURE_KEYS {
            for c in f.meta().controls {
                assert!(
                    c.default >= c.min && c.default <= c.max,
                    "{}.{} default {} outside [{}, {}]",
                    f.meta().key,
                    c.key,
                    c.default,
                    c.min,
                    c.max
                );
            }
        }
    }

    /// Protects: Feature::from_key round-trips every registered feature's
    /// own key, and rejects a key not in the registry.
    #[test]
    fn from_key_round_trips_every_feature() {
        for f in FEATURE_KEYS {
            assert_eq!(Feature::from_key(f.meta().key), Some(f));
        }
        assert_eq!(Feature::from_key("nope"), None);
    }

    /// Protects: FreehandMode::from_key round-trips every one of the
    /// eight sub-mode keys, and rejects an unknown one.
    #[test]
    fn freehand_mode_from_key_round_trips_every_sub_mode() {
        for &m in FREEHAND_MODES {
            let mode = FreehandMode::from_key(m).unwrap_or_else(|| panic!("no FreehandMode for {m}"));
            assert_eq!(mode.key(), m);
        }
        assert_eq!(FreehandMode::from_key("nope"), None);
    }

    /// Protects: all eight presets exist, each `apply()`s params for its
    /// own declared feature and writes its own `noise_scale`, and touches
    /// no other global -- a preset overrides exactly one shared value.
    #[test]
    fn the_eight_presets_name_features_that_exist_and_seed_real_params() {
        assert_eq!(SCULPT_PRESETS.len(), 8);
        for p in SCULPT_PRESETS {
            let mut g = SculptGlobals::default();
            let params = p.apply(&mut g);
            assert_eq!(params.feature(), p.feature, "preset {}", p.name);
            assert_eq!(g.noise_scale, p.noise_scale);
            // A preset only touches noiseScale among the globals.
            let d = SculptGlobals::default();
            assert_eq!(g.brush_size, d.brush_size);
            assert_eq!(g.hardness, d.hardness);
            assert_eq!(g.octaves, d.octaves);
        }
    }

    // ---- geometry ----

    /// Protects: a 1-point stroke reports plain radial distance (dist ==
    /// sd, s == 0) from nearest_on_stroke.
    /// This is the mechanism Freehand's tap-once mesa/volcano sub-modes
    /// rely on, not an incidental edge case.
    #[test]
    fn a_one_point_stroke_degenerates_to_radial_distance() {
        let pts = vec![Point::new(4.0, 4.0)];
        let hit = nearest_on_stroke(7.0, 8.0, &pts);
        assert_eq!(hit.dist, 5.0);
        assert_eq!(hit.sd, 5.0, "degenerate case reports dist as sd");
        assert_eq!(hit.s, 0.0);
    }

    /// Protects: nearest_on_stroke's signed distance has opposite sign on
    /// opposite sides of the polyline -- what Cliff's one-sided step
    /// depends on.
    #[test]
    fn signed_distance_flips_across_the_stroke() {
        let pts = stroke(); // left-to-right along y = 32
        let above = nearest_on_stroke(30.0, 20.0, &pts);
        let below = nearest_on_stroke(30.0, 44.0, &pts);
        assert_eq!(above.dist, 12.0);
        assert_eq!(below.dist, 12.0);
        assert!(
            above.sd.signum() != below.sd.signum(),
            "the two sides must get opposite signs -- Cliff depends on it"
        );
    }

    /// Protects: nearest_on_stroke's `s` (arclength at the projection)
    /// increases as the query point moves further along the stroke, and
    /// its absolute value is the real distance from the first point --
    /// what `meander`'s sinusoidal offset is computed against.
    #[test]
    fn arclength_grows_along_the_stroke() {
        let pts = stroke();
        let a = nearest_on_stroke(15.0, 32.0, &pts);
        let b = nearest_on_stroke(45.0, 32.0, &pts);
        assert!(b.s > a.s);
        assert!((a.s - 5.0).abs() < 1e-9);
    }

    /// Protects: a duplicate captured point (a zero-length segment) does
    /// not produce NaN/Inf from the `l2` division -- the JS `||1e-9`
    /// guard's Rust equivalent.
    #[test]
    fn a_zero_length_segment_does_not_divide_by_zero() {
        let pts = vec![Point::new(5.0, 5.0), Point::new(5.0, 5.0)];
        let hit = nearest_on_stroke(8.0, 9.0, &pts);
        assert!(hit.dist.is_finite());
        assert!((hit.dist - 5.0).abs() < 1e-9);
    }

    // ---- bounds ----

    /// Protects: bbox's padding formula (`radius + feather + edgeAmp + 3`)
    /// against the same expression computed independently here.
    #[test]
    fn bounds_pad_by_radius_feather_and_edge_noise() {
        let s = stamp(Feature::Hills);
        let b = s.bounds(64, 64);
        // The stroke spans x 10..54 at y 32; padding is
        // rad + max(2, rad*(1-hardness)) + edgeNoise*rad*0.34*edgeChar + 3.
        let rad = 12.0;
        let m = rad + (rad * 0.5f64).max(2.0) + 0.55 * rad * 0.34 * 0.55 + 3.0;
        assert_eq!(b.x, (10.0f64 - m).trunc().max(0.0) as usize);
        assert_eq!(b.y, (32.0f64 - m).trunc().max(0.0) as usize);
        assert!(b.w > 0 && b.h > 0);
    }

    /// Protects: a stroke near the grid origin clips its padded box to
    /// 0 rather than reporting a negative-origin region.
    #[test]
    fn bounds_clip_to_the_grid_and_never_exceed_it() {
        let mut s = stamp(Feature::Hills);
        s.points = vec![Point::new(1.0, 1.0)];
        let b = s.bounds(16, 16);
        assert_eq!(b.x, 0);
        assert_eq!(b.y, 0);
        assert!(b.x + b.w <= 16);
        assert!(b.y + b.h <= 16);
    }

    /// Protects: a stroke whose padded box falls wholly outside the grid
    /// reports a zero-size bounds and apply() leaves the field untouched.
    #[test]
    fn a_stamp_entirely_off_grid_touches_nothing() {
        let mut s = stamp(Feature::Hills);
        s.points = vec![Point::new(500.0, 500.0)];
        let b = s.bounds(64, 64);
        assert_eq!((b.w, b.h), (0, 0));
        let mut f = flat(64, 64, 0.5);
        let before = f.clone();
        s.apply(&mut f, 64, 64);
        assert_eq!(f, before);
    }

    /// Protects: Volcano's radius() reads its own `volc_radius` control,
    /// ignoring `brush_size`, and a larger `volc_radius` yields a larger
    /// bounds box.
    #[test]
    fn volcano_sizes_itself_from_volc_radius_not_brush_size() {
        let mut s = stamp(Feature::Volcano);
        s.globals.brush_size = 8.0;
        assert_eq!(s.radius(), 110.0, "volcRadius default");
        let big = s.bounds(512, 512);
        s.params = FeatureParams::Volcano {
            volc_height: 0.45,
            crater_depth: 0.5,
            volc_radius: 30.0,
            flank_rough: 0.6,
        };
        let small = s.bounds(512, 512);
        assert!(big.w > small.w);
    }

    // ---- apply: the properties each feature is defined by ----

    /// Protects: for all thirteen features, apply() changes at least one
    /// cell, and every changed cell lies within the bounds() it reported
    /// -- the bbox promise apply_into's per-pixel loop must keep.
    #[test]
    fn every_feature_writes_something_inside_its_bounds_and_nothing_outside() {
        for f in FEATURE_KEYS {
            let mut s = stamp(f);
            if f == Feature::Volcano {
                s.params = FeatureParams::Volcano {
                    volc_height: 0.45,
                    crater_depth: 0.5,
                    volc_radius: 20.0,
                    flank_rough: 0.6,
                };
            }
            let (w, h) = (64usize, 64usize);
            let base = flat(w, h, 0.5);
            let mut field = base.clone();
            s.apply(&mut field, w, h);
            let b = s.bounds(w, h);
            let mut changed = 0usize;
            for y in 0..h {
                for x in 0..w {
                    let i = y * w + x;
                    if field[i] != base[i] {
                        changed += 1;
                        assert!(
                            x >= b.x && x < b.x + b.w && y >= b.y && y < b.y + b.h,
                            "{} wrote ({x},{y}) outside its declared bounds {b:?}",
                            f.meta().key
                        );
                    }
                }
            }
            assert!(changed > 0, "{} changed nothing at all", f.meta().key);
        }
    }

    /// Protects: a tall starting field must come out unchanged, and a
    /// low field must be raised.
    /// The defining trait versus Raise/lower: `set` to max(h0, level),
    /// not `add`. A tall starting field must come out unchanged.
    #[test]
    fn plateau_never_lowers_existing_terrain() {
        let (w, h) = (64usize, 64usize);
        let mut s = stamp(Feature::Plateau);
        s.sea_level = 0.2;
        let base = flat(w, h, 0.95);
        let mut field = base.clone();
        s.apply(&mut field, w, h);
        for i in 0..w * h {
            assert!(
                field[i] >= base[i],
                "plateau lowered cell {i}: {} < {}",
                field[i],
                base[i]
            );
        }
        // ...and it does raise a low field.
        let mut low = flat(w, h, 0.05);
        s.apply(&mut low, w, h);
        assert!(low.iter().any(|&v| v > 0.05));
    }

    /// Protects: Plateau's `js_round(terr * steps) / steps` quantization
    /// produces at most `terraces + 1` distinct fully-covered height
    /// levels, not a continuous FBM surface.
    #[test]
    fn plateau_quantizes_its_top_into_the_requested_number_of_terraces() {
        let (w, h) = (96usize, 96usize);
        let mut s = stamp(Feature::Plateau);
        s.globals.brush_size = 20.0;
        s.globals.hardness = 1.0; // hard edge -> full coverage inside
        s.globals.edge_noise = 0.0; // no warp -> clean interior
        s.sea_level = 0.1;
        s.params = FeatureParams::Plateau {
            plateau_height: 0.3,
            terraces: 3.0,
            plateau_freq: 1.1,
        };
        let mut field = flat(w, h, 0.0);
        s.apply(&mut field, w, h);
        // Only fully-covered cells (k == 1) land exactly on a terrace; the
        // feathered rim is a partial lerp toward one, so count the levels
        // that recur across a real area rather than every distinct value.
        let mut counts: std::collections::BTreeMap<u32, usize> = std::collections::BTreeMap::new();
        for v in field.iter().copied().filter(|&v| v > 0.0) {
            *counts.entry(v.to_bits()).or_default() += 1;
        }
        let plateau_levels: Vec<f32> = counts
            .iter()
            .filter(|&(_, &n)| n >= 20)
            .map(|(&b, _)| f32::from_bits(b))
            .collect();
        // terr is rounded to k/3 for k in 0..=3 -> at most 4 distinct tops.
        assert!(
            !plateau_levels.is_empty() && plateau_levels.len() <= 4,
            "expected 1..=4 terrace levels, got {}: {plateau_levels:?}",
            plateau_levels.len()
        );
    }

    /// Protects: Cliff's smoothstep step is centred on zero, so it moves
    /// the two sides of the stroke in opposite directions -- the
    /// one-sided escarpment the reference's own hint string promises.
    #[test]
    fn cliff_raises_one_side_and_lowers_the_other() {
        let (w, h) = (64usize, 64usize);
        let mut s = stamp(Feature::Cliff);
        s.globals.edge_noise = 0.0;
        let base = flat(w, h, 0.5);
        let mut field = base.clone();
        s.apply(&mut field, w, h);
        let above = field[26 * w + 32]; // y < 32
        let below = field[38 * w + 32]; // y > 32
        assert!(
            (above - 0.5).signum() != (below - 0.5).signum(),
            "one-sided escarpment: {above} vs {below}"
        );
    }

    /// Protects: Canyon/Valley/Basin's minimum drops below the flat base,
    /// and Mountains/Hills/Ridge's maximum rises above it -- carve vs.
    /// build direction, per feature.
    #[test]
    fn carving_features_lower_the_field_and_building_features_raise_it() {
        let (w, h) = (64usize, 64usize);
        let base = flat(w, h, 0.5);
        let carve = [Feature::Canyon, Feature::Valley, Feature::Basin];
        let build = [Feature::Mountains, Feature::Hills, Feature::Ridge];
        for f in carve {
            let mut field = base.clone();
            stamp(f).apply(&mut field, w, h);
            let min = field.iter().copied().fold(f32::INFINITY, f32::min);
            assert!(min < 0.5, "{} did not carve", f.meta().key);
        }
        for f in build {
            let mut field = base.clone();
            stamp(f).apply(&mut field, w, h);
            let max = field.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            assert!(max > 0.5, "{} did not raise", f.meta().key);
        }
    }

    /// Protects: Coastline moves high ground down and low ground up (one cell checked, at
    /// sea level 0.5, with no water mask supplied). Only the direction is asserted; the
    /// target level `sea_level - 0.05` and the absence of a water-mask gate are not.
    #[test]
    fn coastline_pulls_terrain_toward_sea_level_from_both_directions() {
        let (w, h) = (64usize, 64usize);
        let mut s = stamp(Feature::Coastline);
        s.sea_level = 0.5;
        let mut high = flat(w, h, 0.9);
        s.apply(&mut high, w, h);
        let mut low = flat(w, h, 0.05);
        s.apply(&mut low, w, h);
        let i = 32 * w + 32;
        assert!(high[i] < 0.9, "high ground pulled down");
        assert!(low[i] > 0.05, "low ground pulled up toward the shore");
    }

    /// Protects: Raise(amount) and Lower(amount) move the same cells by
    /// equal and opposite deltas -- `add(amount)` vs. `add(-amount)`.
    #[test]
    fn freehand_raise_and_lower_are_symmetric() {
        let (w, h) = (64usize, 64usize);
        let mut up = stamp(Feature::Freehand);
        up.params = FeatureParams::Freehand {
            amount: 0.12,
            sub_mode: FreehandMode::Raise,
        };
        let mut down = up.clone();
        down.params = FeatureParams::Freehand {
            amount: 0.12,
            sub_mode: FreehandMode::Lower,
        };
        let mut a = flat(w, h, 0.5);
        let mut b = flat(w, h, 0.5);
        up.apply(&mut a, w, h);
        down.apply(&mut b, w, h);
        for i in 0..w * h {
            assert!(
                ((a[i] - 0.5) + (b[i] - 0.5)).abs() < 1e-6,
                "asymmetric at {i}: {} / {}",
                a[i],
                b[i]
            );
        }
    }

    /// Protects: the Smooth sub-mode reduces local roughness on a field of alternating 0.2 and
    /// 0.8 cells (`i % 2` over a row-major 64-wide grid). The comment below says the blur
    /// reads a pre-loop snapshot so the result cannot depend on scan direction; the
    /// assertion checks only the roughness drop, not scan-order independence.
    #[test]
    fn freehand_smooth_flattens_noise_and_reads_a_stable_snapshot() {
        let (w, h) = (64usize, 64usize);
        let mut s = stamp(Feature::Freehand);
        s.globals.brush_size = 20.0;
        s.params = FeatureParams::Freehand {
            amount: 0.12,
            sub_mode: FreehandMode::Smooth,
        };
        let mut field: Vec<f32> = (0..w * h)
            .map(|i| if i % 2 == 0 { 0.2 } else { 0.8 })
            .collect();
        let rough_before = roughness(&field, w, h);
        s.apply(&mut field, w, h);
        assert!(
            roughness(&field, w, h) < rough_before,
            "smooth did not reduce local variation"
        );
    }

    /// Sum of absolute horizontal differences between neighbouring cells,
    /// over the field's interior -- a cheap local-variation measure for
    /// [`freehand_smooth_flattens_noise_and_reads_a_stable_snapshot`].
    fn roughness(f: &[f32], w: usize, h: usize) -> f64 {
        let mut acc = 0.0;
        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let i = y * w + x;
                acc += (f[i] - f[i - 1]).abs() as f64;
            }
        }
        acc
    }

    /// Protects: of the thirteen features, exactly River and Lake ever
    /// produce a `water_out` and write the water array -- every other
    /// feature must leave it untouched.
    #[test]
    fn river_and_lake_are_the_only_features_that_write_water() {
        let (w, h) = (64usize, 64usize);
        for f in FEATURE_KEYS {
            let mut s = stamp(f);
            if f == Feature::Volcano {
                s.params = FeatureParams::Volcano {
                    volc_height: 0.45,
                    crater_depth: 0.5,
                    volc_radius: 20.0,
                    flank_rough: 0.6,
                };
            }
            if f == Feature::Lake {
                s.points = vec![Point::new(32.0, 32.0)];
            }
            let mut field = flat(w, h, 0.6);
            let mut water = vec![-1.0f32; w * h];
            s.apply_into(&mut field, Some(&mut water), w, h, false);
            let wrote = water.iter().any(|&v| v >= 0.0);
            let expected = matches!(f, Feature::River | Feature::Lake);
            assert_eq!(wrote, expected, "{} water-write expectation", f.meta().key);
        }
    }

    /// Protects: a `water_only = true` apply_into leaves `field` bit for
    /// bit identical to the already-baked height and still deposits the
    /// lake surface.
    /// sculptCommit's ordering depends on this: the dry-run runs AFTER
    /// the bake so it tests the final height, and must not carve again.
    #[test]
    fn the_lake_water_only_pass_never_touches_the_height_field() {
        let (w, h) = (64usize, 64usize);
        let mut s = stamp(Feature::Lake);
        s.points = vec![Point::new(32.0, 32.0)];
        let mut field = flat(w, h, 0.6);
        s.apply(&mut field, w, h); // the real bake
        let baked = field.clone();
        let mut water = vec![-1.0f32; w * h];
        s.apply_into(&mut field, Some(&mut water), w, h, true);
        assert_eq!(field, baked, "water-only pass double-carved the bowl");
        assert!(water.iter().any(|&v| v >= 0.0), "no lake surface deposited");
    }

    // ---- determinism ----

    /// Protects: applying the same stamp twice, from the same base field,
    /// produces bit-identical `f32` output -- no hidden time- or
    /// order-dependent state.
    #[test]
    fn the_same_stamp_at_the_same_seed_reproduces_exactly() {
        let (w, h) = (64usize, 64usize);
        let s = stamp(Feature::Mountains);
        let mut a = flat(w, h, 0.3);
        let mut b = flat(w, h, 0.3);
        s.apply(&mut a, w, h);
        s.apply(&mut b, w, h);
        let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        assert_eq!(bits(&a), bits(&b));
    }

    /// Protects: changing `seed` actually changes the noise the stamp
    /// samples -- the seed is not silently ignored somewhere in the chain.
    #[test]
    fn a_different_seed_gives_a_different_result() {
        let (w, h) = (64usize, 64usize);
        let mut s = stamp(Feature::Mountains);
        let mut a = flat(w, h, 0.3);
        s.apply(&mut a, w, h);
        s.seed = 999;
        let mut b = flat(w, h, 0.3);
        s.apply(&mut b, w, h);
        assert_ne!(a, b);
    }

    /// Protects: the stamp's real noise-seed derivation (`SculptStamp::cover_ctx().seed`,
    /// the reference's `(seed ^ ((feature_index + 1) * 1013)) >>> 0`) folds the feature's
    /// `FEATURE_KEYS` index in. Two stamps with the same user seed (1234) but different
    /// features must derive the literal seeds `1234 ^ 2026 = 824` (Hills, index 1) and
    /// `1234 ^ 10130 = 9024` (Basin, index 9); the literals are independent of the code, so
    /// dropping the index term (both would be 1234) or reordering `FEATURE_KEYS` fails here.
    #[test]
    fn the_feature_index_really_participates_in_the_seed() {
        let mut hills = stamp(Feature::Hills);
        hills.globals.edge_noise = 0.0;
        let basin = stamp(Feature::Basin);
        assert_eq!(hills.seed, 1234);
        assert_eq!(basin.seed, 1234);
        assert_eq!(hills.cover_ctx().seed, 824);
        assert_eq!(basin.cover_ctx().seed, 9024);
    }

    // ---- integration with milestone A's PassBuffer ----

    /// Protects: PassBuffer<SculptStamp> preview leaves the source field
    /// untouched and produces a non-trivial preview; commit applies the
    /// same stack and reproduces the preview bit for bit; and the buffer
    /// empties itself after commit.
    #[test]
    fn sculpt_stamps_drive_milestone_a_s_pass_buffer_end_to_end() {
        let (w, h) = (64usize, 64usize);
        let mut buf: PassBuffer<SculptStamp> = PassBuffer::new(w, h, 32);
        buf.push(stamp(Feature::Mountains));
        buf.push(stamp(Feature::Hills));

        let base = flat(w, h, 0.4);
        let mut scratch = vec![0.0f32; w * h];
        buf.preview_into(&base, &mut scratch);
        assert_eq!(base, flat(w, h, 0.4), "preview mutated the field");
        assert_ne!(scratch, base, "preview showed nothing");

        let mut field = base.clone();
        let mut tracker = DirtyTracker::new(buf.tile_count());
        let summary = buf.commit(&mut field, &mut tracker, "height_edited");
        assert_eq!(summary.stamps_applied, 2);
        assert_eq!(
            field.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            scratch.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            "commit must reproduce the preview bit for bit"
        );
        assert!(buf.is_empty());
    }

    /// Protects: a sculpt draft never writes to the real field, so discarding it leaves the
    /// field bit-identical. Two stamps are pushed on a `PassBuffer`; a preview over the field
    /// proves they genuinely change cells (into a separate scratch buffer, so the draft is
    /// non-trivial); `discard` reports 2 dropped and empties the buffer; the field's bits
    /// equal the pre-draft snapshot; and a later `commit` on the same field applies nothing
    /// and still leaves it bit-identical (a discard that left stamps behind would paint here).
    #[test]
    fn discarding_a_sculpt_draft_leaves_the_field_bit_identical() {
        let (w, h) = (64usize, 64usize);
        let mut buf: PassBuffer<SculptStamp> = PassBuffer::new(w, h, 32);
        let mut field = flat(w, h, 0.4);
        let before: Vec<u32> = field.iter().map(|v| v.to_bits()).collect();
        buf.push(stamp(Feature::Volcano));
        buf.push(stamp(Feature::Canyon));

        let mut scratch = vec![0.0f32; w * h];
        buf.preview_into(&field, &mut scratch);
        assert_ne!(scratch, field, "the draft must visibly change the preview");

        assert_eq!(buf.discard(), 2);
        assert!(buf.is_empty(), "discard must empty the stack");
        assert_eq!(
            field.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            before,
            "discard touched the field"
        );

        let mut tracker = DirtyTracker::new(buf.tile_count());
        let summary = buf.commit(&mut field, &mut tracker, "height_edited");
        assert_eq!(summary.stamps_applied, 0, "a discarded draft must not commit");
        assert_eq!(
            field.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            before,
            "commit after discard changed the field"
        );
    }

    /// Protects: previewing [Mountains, Coastline] and [Coastline,
    /// Mountains] on the same base field gives different results.
    /// Coastline is `set`-mode, so whichever of the two lands last wins
    /// -- the reason commit bakes the stack in order.
    #[test]
    fn stack_order_matters_for_set_mode_features() {
        let (w, h) = (64usize, 64usize);
        let mut a: PassBuffer<SculptStamp> = PassBuffer::new(w, h, 32);
        let mut mountains = stamp(Feature::Mountains);
        mountains.globals.brush_size = 20.0;
        let mut coast = stamp(Feature::Coastline);
        coast.globals.brush_size = 20.0;
        coast.sea_level = 0.2;
        a.push(mountains.clone());
        a.push(coast.clone());
        let base = flat(w, h, 0.5);
        let mut first = vec![0.0f32; w * h];
        a.preview_into(&base, &mut first);

        let mut b: PassBuffer<SculptStamp> = PassBuffer::new(w, h, 32);
        b.push(coast);
        b.push(mountains);
        let mut second = vec![0.0f32; w * h];
        b.preview_into(&base, &mut second);
        assert_ne!(first, second);
    }

    // ---- helpers ----

    /// Protects: smoothstep(0,0,x) does not divide by zero and instead
    /// returns the correct step (0 below, 1 at/above).
    /// JS `(b-a)||1e-6`. Without it, Cliff at transW == 0 divides by zero.
    #[test]
    fn smoothstep_substitutes_for_a_zero_width_band() {
        assert_eq!(smoothstep(0.0, 0.0, -1.0), 0.0);
        assert_eq!(smoothstep(0.0, 0.0, 1.0), 1.0);
    }

    /// Protects: sculpt_fbm's output spans both sides of zero and never
    /// leaves [-1, 1].
    /// ~[-1,1], deliberately not fbm()'s [0,1] -- every feature formula
    /// was tuned against the signed range.
    #[test]
    fn sculpt_fbm_stays_in_the_reference_s_signed_range() {
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        for i in 0..2000 {
            let v = sculpt_fbm(i as f64 * 0.31, i as f64 * 0.17, 5, 0.5, 2.0, 42);
            lo = lo.min(v);
            hi = hi.max(v);
        }
        assert!(lo < 0.0 && hi > 0.0, "range was [{lo}, {hi}]");
        assert!(lo >= -1.0 && hi <= 1.0);
    }

    /// Protects: all three noise families return exactly 0.0, not NaN,
    /// when `oct == 0` (so `nrm` stays 0.0) -- the JS `nrm?sum/nrm:0`
    /// falsy-covers-NaN rule.
    #[test]
    fn zero_octaves_returns_zero_rather_than_nan() {
        assert_eq!(sculpt_fbm(1.0, 1.0, 0, 0.5, 2.0, 1), 0.0);
        assert_eq!(sculpt_ridged(1.0, 1.0, 0, 0.5, 2.0, 1), 0.0);
        assert_eq!(sculpt_billow(1.0, 1.0, 0, 0.5, 2.0, 1), 0.0);
    }

    // ---- Falloff ----

    /// Protects: the regression this whole enum could cause: `Smooth` must be the ramp
    /// the engine drew before `Falloff` existed, to the bit.
    ///
    /// The *field-level* proof is `tests/terrain_it/golden_parity_sculpt.rs`, whose 22
    /// FNV-1a-64 folds over every `f32` bit pattern were taken from the JS
    /// reference and are built through `SculptStamp::new` — i.e. through
    /// `Falloff::Smooth`. This test pins the narrower claim the dispatch adds:
    /// routing through `coverage` changes no bit of the value itself, at any
    /// input including the two clamp shoulders and a NaN.
    #[test]
    fn smooth_falloff_is_the_pre_enum_smoothstep_bit_for_bit() {
        // Protects: Falloff::Smooth.coverage(t) matches smoothstep(0,1,t)
        // bit for bit across the swept range including both clamp shoulders
        // and NaN -- routing coverage through the enum dispatch changes no
        // bit of the value the pre-Falloff engine produced.
        for i in -400..=400 {
            let t = f64::from(i) / 200.0;
            assert_eq!(
                Falloff::Smooth.coverage(t).to_bits(),
                smoothstep(0.0, 1.0, t).to_bits(),
                "diverged at t = {t}"
            );
        }
        assert!(Falloff::Smooth.coverage(f64::NAN).is_nan() == smoothstep(0.0, 1.0, f64::NAN).is_nan());
    }

    /// Protects: the measurement behind [`Falloff`]'s "not a preset over `hardness`"
    /// claim, re-run on every `cargo test` rather than quoted from a session.
    ///
    /// For each shape, sweep all 101 `hardness` steps and find the *closest*
    /// smoothstep to it; the floors below are that closest distance, so they
    /// say "no setting of the shipped slider gets nearer than this". They are
    /// literals rather than `>= 0.0`-style tautologies, so they say something
    /// falsifiable about the slider rather than nothing.
    ///
    /// **What they do NOT do -- and this comment claimed they did until
    /// 2026-09-06 -- is pin a shape's exponent.** It said the floors turn red
    /// "say by changing `Sharp` from a cube to a square". A verifier made
    /// exactly that change and the whole crate stayed green: a square is still
    /// further from every smoothstep than the floor allows, so a FLOOR cannot
    /// catch it. `sharp_is_a_cube_and_not_merely_steeper_than_the_others` pins
    /// the exponent by value and does turn red on that mutation.
    #[test]
    fn falloff_shapes_are_not_reachable_by_hardness() {
        // Protects: no setting of the shipped `hardness` slider brings
        // `Smooth` within the stated floor of Linear/Sharp/Constant's own
        // coverage profile -- the measurement behind Falloff's own doc
        // comment's "not a preset over hardness" claim, re-run on every
        // `cargo test` rather than quoted from a session.
        const RAD: f64 = 32.0; // arbitrary reference brush radius for the sweep, not a cited value
        let profile = |shape: Falloff, hardness: f64| -> Vec<f64> {
            let feather = 2.0f64.max(RAD * (1.0 - hardness));
            (0..=1500)
                .map(|i| shape.coverage((RAD - f64::from(i) * RAD * 1.5 / 1500.0) / feather))
                .collect()
        };
        let smooths: Vec<Vec<f64>> = (0..=100)
            .map(|h| profile(Falloff::Smooth, f64::from(h) / 100.0))
            .collect();
        // The *easiest* target hardness for each shape: even the friendliest
        // case is this far from every smoothstep.
        for (shape, floor) in [
            (Falloff::Linear, 0.09),
            (Falloff::Sharp, 0.10),
            (Falloff::Constant, 0.99),
        ] {
            let mut easiest = f64::INFINITY;
            for h in 0..=100 {
                let target = profile(shape, f64::from(h) / 100.0);
                let closest = smooths
                    .iter()
                    .map(|s| {
                        s.iter()
                            .zip(&target)
                            .map(|(a, b)| (a - b).abs())
                            .fold(0.0f64, f64::max)
                    })
                    .fold(f64::INFINITY, f64::min);
                easiest = easiest.min(closest);
            }
            assert!(
                easiest > floor,
                "{} came within {easiest} of some smoothstep — it is a hardness \
                 preset, not a shape, and shipping it as a separate control \
                 would be a control with nothing behind it",
                shape.label()
            );
        }
    }

    const FALLOFF_W: usize = 96; // grid side for the falloff-render fixtures -- large enough to hold a 12-cell-brush stamp fully with its padding

    /// One stamp of `feature` under `shape`, on a flat field, with the edge
    /// warp switched off so what is measured is the ramp itself and not the
    /// domain-warp noise sitting on top of it.
    fn falloff_render(feature: Feature, shape: Falloff, params: Option<FeatureParams>) -> Vec<f32> {
        let pts = if feature.meta().radial {
            vec![Point::new(48.0, 48.0)]
        } else {
            vec![Point::new(20.0, 48.0), Point::new(76.0, 48.0)]
        };
        let mut s = SculptStamp::new(feature, 1234, pts, 0.5);
        if let Some(p) = params {
            s.params = p;
        }
        s.globals.brush_size = 12.0;
        s.globals.edge_noise = 0.0;
        s.globals.falloff = shape;
        let mut f = flat(FALLOFF_W, FALLOFF_W, 0.3);
        s.apply_into(&mut f, None, FALLOFF_W, FALLOFF_W, false);
        f
    }

    /// Peak `|Δ|` in height between two shapes of the same stamp.
    fn falloff_peak(feature: Feature, a: Falloff, b: Falloff, p: Option<FeatureParams>) -> f64 {
        falloff_render(feature, a, p)
            .iter()
            .zip(&falloff_render(feature, b, p))
            .map(|(x, y)| f64::from((x - y).abs()))
            .fold(0.0f64, f64::max)
    }

    /// Protects: the bound the row was given: *a new falloff must visibly change a
    /// profile*. Measured on a real `apply_into`, not on the coverage curve —
    /// coverage is multiplied by `intensity` and then by the feature's own
    /// height, so a difference in the ramp is not automatically a difference
    /// on the ground, and for two features it is not (see the test below).
    ///
    /// `1/255` is the threshold because the field is displayed through an
    /// 8-bit channel: a peak difference below one code point is a control
    /// that draws the same picture. Every *pair* is checked, not just each
    /// against `Smooth` — two new shapes that differ from the default and not
    /// from each other would be the same defect one step along.
    ///
    /// Mountains, Plateau and Volcano are the three measured strongest
    /// (weakest pair 0.0386 / 0.0448 / 0.0475 of full height, i.e. 10-12
    /// code points); one radial and two not, so the two `cov` branches are
    /// both exercised.
    #[test]
    fn every_falloff_pair_moves_a_stamp_by_more_than_an_8_bit_step() {
        // Protects: every pair of the four Falloff shapes, on a real
        // apply_into of Mountains/Plateau/Volcano, differs by more than one
        // 8-bit code point somewhere in the field -- so no two shapes draw
        // the same picture on these features.
        for feature in [Feature::Mountains, Feature::Plateau, Feature::Volcano] {
            for (i, &a) in Falloff::ALL.iter().enumerate() {
                for &b in &Falloff::ALL[i + 1..] {
                    let peak = falloff_peak(feature, a, b, None);
                    assert!(
                        peak > 1.0 / 255.0,
                        "on {} , {} and {} differ by at most {peak} of height — \
                         below one 8-bit code point, so they draw the same picture",
                        feature.meta().key,
                        a.label(),
                        b.label()
                    );
                }
            }
        }
    }

    /// Protects: **The exponent, pinned by value -- because the pair test above does
    /// NOT pin it, and its own comment used to claim otherwise.**
    ///
    /// That test asserts a FLOOR (`peak > 1/255`), so it answers "do these two
    /// draw differently", not "is Sharp a cube". A verifier changed `u * u * u`
    /// to `u * u` on 2026-09-06 and the whole crate stayed green, this file
    /// included. A floor cannot catch a shape change that stays above the
    /// floor, and believing it could is the coverage-claimed-but-not-given
    /// defect `MISTAKES.md` tracks.
    ///
    /// The expectations are **literals computed by hand**, never `powi(3)`
    /// re-derived from the arm under test: 0.25^3 = 0.015625, 0.5^3 = 0.125,
    /// 0.75^3 = 0.421875. Squaring would give 0.0625, 0.25 and 0.5625 -- each
    /// far outside the tolerance below.
    #[test]
    fn sharp_is_a_cube_and_not_merely_steeper_than_the_others() {
        // Protects: Falloff::Sharp.coverage(t) equals t^3 at hand-computed
        // literals, and Linear/Smooth do NOT satisfy the same cube -- the
        // floor test above cannot catch a change from cube to square, so
        // this pins the exponent by value instead.
        for (t, want) in [(0.25_f64, 0.015625_f64), (0.5, 0.125), (0.75, 0.421875)] {
            let got = Falloff::Sharp.coverage(t);
            assert!(
                (got - want).abs() < 1e-12,
                "Sharp.coverage({t}) is {got}, expected {want} -- not a cube"
            );
        }
        // And the other three must NOT satisfy the cube, or the assertion above
        // would pass for a shape that merely resembles it.
        assert!((Falloff::Linear.coverage(0.5) - 0.125).abs() > 0.3);
        assert!((Falloff::Smooth.coverage(0.5) - 0.125).abs() > 0.3);
    }

    /// Protects: **Ridge is immune to the falloff, and that is Ridge's own formula
    /// talking, not a bug in this enum.** Recorded as a test because it is
    /// the first thing a reader will try to reproduce and the easiest thing
    /// to misdiagnose.
    ///
    /// Ridge multiplies coverage by its own perpendicular gaussian,
    /// `exp(-sd²/(wid²·0.5))` with `wid = max(1, R·ridgeWidth)`. At the
    /// registry default `ridgeWidth = 0.28` and `R = 12` that gaussian is
    /// already down to 1.7e-3 at the inner edge of the coverage band, so the
    /// entire region where the four shapes disagree is multiplied by
    /// approximately nothing. Measured peaks: **5e-6** (Linear), **1.7e-5**
    /// (Sharp), **2e-6** (Constant). Widening to `ridgeWidth`'s maximum
    /// `0.6` only reaches **7.3e-3** at its most extreme pair.
    ///
    /// The floors below are upper bounds, so this test goes red if a future
    /// change makes the brush ramp start to dominate Ridge — which would be
    /// a real behaviour change and not a silent improvement.
    #[test]
    fn ridge_is_immune_to_the_falloff_because_its_own_gaussian_is_narrower() {
        // Protects: at Ridge's registry default, and even at its widest
        // `ridgeWidth`, no Falloff shape moves the field far from Smooth --
        // Ridge's own perpendicular gaussian dominates the coverage ramp, so
        // this control has near-zero effect on Ridge specifically, and that
        // stays true rather than silently growing into a real effect.
        for &shape in &Falloff::ALL[1..] {
            let peak = falloff_peak(Feature::Ridge, Falloff::Smooth, shape, None);
            assert!(
                peak < 1.0 / 255.0,
                "{} now moves a default Ridge by {peak} — the coverage ramp has \
                 started to reach past Ridge's own gaussian, which changes what \
                 the Falloff control means for this feature",
                shape.label()
            );
        }
        let widest = FeatureParams::Ridge {
            ridge_height: 0.15,
            ridge_width: 0.6,
            ridge_freq: 1.5,
        };
        let peak = falloff_peak(Feature::Ridge, Falloff::Smooth, Falloff::Sharp, Some(widest));
        assert!(
            peak < 0.01,
            "even at ridgeWidth 0.6 the gap should stay under a percent of \
             height; measured {peak}"
        );
    }

    /// Protects: A `Falloff` index that this build does not have opens as `Smooth`
    /// rather than panicking or being silently dropped — the save-file rule
    /// [`Falloff::from_index`] documents.
    #[test]
    fn an_unknown_falloff_index_reads_back_as_smooth() {
        // Protects: Falloff::from_index maps every real index to its shape,
        // and any out-of-range index (including u32::MAX) to Smooth rather
        // than panicking -- the save-file forward-compatibility rule
        // Falloff::from_index documents.
        for (i, expected) in [
            (0u32, Falloff::Smooth),
            (1, Falloff::Linear),
            (2, Falloff::Sharp),
            (3, Falloff::Constant),
            (4, Falloff::Smooth),
            (u32::MAX, Falloff::Smooth),
        ] {
            assert_eq!(Falloff::from_index(i), expected, "index {i}");
        }
        for f in Falloff::ALL {
            assert_eq!(Falloff::from_index(f.index()), f, "{} round trip", f.key());
        }
    }

    // ---- ET-D3: per-point pressure ----

    /// Grid edge of the pressure fixtures. **Judgement**: 64 holds a 44-cell
    /// stroke with a 12-cell brush and its padding without clipping.
    const PW: usize = 64;

    /// The uniform base height of the pressure fixtures. **Judgement**: low
    /// enough that no feature's `add` reaches the 1.0 clamp, so a delta is the
    /// raw `k x val` and pressure scales it linearly.
    const PBASE: f32 = 0.3;

    /// A horizontal 44-cell stroke `(10,32) -> (54,32)`: arclength `s` equals
    /// `x - 10`, so a literal pressure at a cell can be worked out by hand.
    fn pstroke() -> Vec<Point> {
        vec![Point::new(10.0, 32.0), Point::new(54.0, 32.0)]
    }

    /// `feature`'s stamp over [`pstroke`] with `edge_noise` 0 (so coverage has
    /// no domain warp and a mirror or a ratio is exact), brush 12.
    fn pstamp(feature: Feature) -> SculptStamp {
        let mut s = SculptStamp::new(feature, 99, pstroke(), 0.5);
        s.globals.brush_size = 12.0;
        s.globals.edge_noise = 0.0;
        s
    }

    /// `pstamp(Freehand)` in `mode` with `amount` 0.1.
    fn freehand_p(mode: FreehandMode) -> SculptStamp {
        let mut s = pstamp(Feature::Freehand);
        s.params = FeatureParams::Freehand { amount: 0.1, sub_mode: mode };
        s
    }

    /// `st` applied to a flat [`PBASE`] field.
    fn run_flat(st: &SculptStamp) -> Vec<f32> {
        let mut f = flat(PW, PW, PBASE);
        st.apply_into(&mut f, None, PW, PW, false);
        f
    }

    /// Protects: pressure scaling the delta by exactly `p(s)` at the general
    /// `Ctx` coverage site, pinned to LITERALS worked by hand: Freehand Raise
    /// adds `amount x k` on the centreline where coverage is 1, so over a 0.3
    /// field with amount 0.1, intensity 1 and pressure 1.0 -> 0.2 along 44 cells
    /// the centre cells read 0.4 (s = 0), 0.38 (s = 11, p = 0.8), 0.36 (s = 22,
    /// p = 0.6) and 0.32 (s = 44, p = 0.2).
    #[test]
    fn pressure_scales_the_delta_by_the_interpolated_value_pinned_literals() {
        let mut st = freehand_p(FreehandMode::Raise);
        st = st.with_pressure(vec![1.0, 0.2]);
        assert!(st.pressure.is_some(), "the fixture's pressure must have been accepted");
        let f = run_flat(&st);
        let at = |x: usize, y: usize| f[y * PW + x] as f64;
        assert!((at(10, 32) - 0.40).abs() < 1e-6, "start: 0.3 + 0.1 x 1.0, got {}", at(10, 32));
        assert!((at(32, 32) - 0.36).abs() < 1e-6, "middle: 0.3 + 0.1 x 0.6, got {}", at(32, 32));
        assert!((at(54, 32) - 0.32).abs() < 1e-6, "end: 0.3 + 0.1 x 0.2, got {}", at(54, 32));
        assert!((at(21, 32) - 0.38).abs() < 1e-6, "quarter: 0.3 + 0.1 x 0.8, got {}", at(21, 32));
    }

    /// Protects: the scope's bar "a Mountains stroke with pressure ramping 1 ->
    /// 0.2 commits a delta at the stroke's end <= 0.25 of its start", measured
    /// against the SAME stroke with pressure absent so the noise cancels (Mountains'
    /// delta is `k x ridged noise`, which differs cell to cell). The fixture was
    /// written first, then the bar, then measured (see the bounds below).
    #[test]
    fn a_mountains_pressure_ramp_cuts_the_end_delta_to_a_quarter_of_the_start() {
        let base = pstamp(Feature::Mountains);
        let ramp = base.clone().with_pressure(vec![1.0, 0.2]);
        let (f0, fp) = (run_flat(&base), run_flat(&ramp));
        // Sum of (value - PBASE) over `x0..=x1` on rows 30..=34.
        let window = |f: &Vec<f32>, x0: usize, x1: usize| -> f64 {
            let mut t = 0.0;
            for y in 30..=34 {
                for x in x0..=x1 {
                    t += f[y * PW + x] as f64 - PBASE as f64;
                }
            }
            t
        };
        let (s0, sp) = (window(&f0, 10, 12), window(&fp, 10, 12));
        let (e0, ep) = (window(&f0, 52, 54), window(&fp, 52, 54));
        assert!(s0.abs() > 0.01 && e0.abs() > 0.01, "the baseline windows must carry real signal: {s0} {e0}");
        let (start, end) = (sp / s0, ep / e0);
        assert!((0.95..=1.0).contains(&start), "start window keeps ~all of its delta: {start}");
        assert!((0.19..=0.25).contains(&end), "end window keeps ~0.2 of its delta: {end}");
        assert!(end <= 0.25 * start, "the scope's bar: end {end} <= 0.25 x start {start}");
    }

    /// Protects: the Freehand-Smooth branch (the first of the two coverage
    /// sites) honouring pressure: pressure 0 everywhere leaves the field
    /// bit-identical to its input, pressure 0.5 moves each cell exactly half as
    /// far as no pressure, and the unpressured blur genuinely moves something
    /// (a positive control, so "unchanged" cannot be a no-op fixture).
    #[test]
    fn pressure_reaches_the_smooth_blur_site() {
        let base: Vec<f32> = (0..PW * PW).map(|i| 0.3 + 0.4 * (((i * 7919) % 97) as f32 / 97.0)).collect();
        let smooth = freehand_p(FreehandMode::Smooth);
        let run = |st: &SculptStamp| {
            let mut f = base.clone();
            st.apply_into(&mut f, None, PW, PW, false);
            f
        };
        let none = run(&smooth);
        let zero = run(&smooth.clone().with_pressure(vec![0.0, 0.0]));
        let half = run(&smooth.clone().with_pressure(vec![0.5, 0.5]));
        assert!(none.iter().zip(&base).any(|(a, b)| a != b), "positive control: the blur moves cells");
        assert_eq!(zero, base, "pressure 0 means weight 0: nothing moves");
        let mut compared = 0;
        for i in 0..PW * PW {
            let d_none = none[i] as f64 - base[i] as f64;
            let d_half = half[i] as f64 - base[i] as f64;
            assert!((d_half - 0.5 * d_none).abs() < 1e-6, "cell {i}: {d_half} vs half of {d_none}");
            if d_none != 0.0 {
                compared += 1;
            }
        }
        assert!(compared > 100, "the comparison covered {compared} moved cells");
    }

    /// Protects: radial features (Lake) reading the MEAN of the stroke's
    /// pressure, since a radial stamp has no arclength: pressure [0.2, 1.0] has
    /// mean 0.6, and Lake's `Set` mode is linear in `k`, so the centroid cell
    /// moves by exactly 0.6 of what it moves with no pressure.
    #[test]
    fn a_radial_feature_uses_the_mean_pressure() {
        let base = pstamp(Feature::Lake);
        let pressed = base.clone().with_pressure(vec![0.2, 1.0]);
        let (f0, fp) = (run_flat(&base), run_flat(&pressed));
        let i = 32 * PW + 32; // the centroid of (10,32),(54,32)
        let (d0, dp) = (f0[i] as f64 - PBASE as f64, fp[i] as f64 - PBASE as f64);
        assert!(d0 < -0.01, "positive control: a lake carves the centre ({d0})");
        assert!((dp / d0 - 0.6).abs() < 1e-5, "ratio {} should be the mean 0.6", dp / d0);
    }

    /// Protects: the control-flow half of "pressure absent moves nothing" -- the
    /// multiplication is SKIPPED, not performed with 1.0. A hash comparison
    /// cannot see the difference (`x * 1.0 == x` bit for bit), so this counts
    /// calls to [`scale`], the one multiplication site: zero for a stamp with no
    /// pressure (across a general feature, the Smooth branch and a radial one)
    /// and non-zero for one with pressure (the positive control).
    #[test]
    fn absent_pressure_never_reaches_the_multiplication() {
        let calls = || SCALE_CALLS.with(|c| c.get());
        let before = calls();
        run_flat(&pstamp(Feature::Mountains));
        run_flat(&freehand_p(FreehandMode::Smooth));
        run_flat(&pstamp(Feature::Lake));
        assert_eq!(calls(), before, "no pressure: the multiplication site must never run");
        run_flat(&pstamp(Feature::Mountains).with_pressure(vec![1.0, 0.5]));
        assert!(calls() > before, "positive control: pressure does multiply");
    }

    /// Protects: a stamp with pressure `None`, and one whose pressure vector has
    /// the wrong length, evaluating bit-identically to the pre-ET-D3 arithmetic
    /// (the unpressured baseline) -- a malformed vector is ABSENT, never guessed.
    #[test]
    fn missing_or_malformed_pressure_is_the_unpressured_result() {
        let plain = pstamp(Feature::Mountains);
        let mut short = plain.clone();
        short.pressure = Some(vec![0.1]); // one value for two points
        let mut empty = plain.clone();
        empty.pressure = Some(Vec::new());
        let base = run_flat(&plain);
        assert_eq!(run_flat(&short), base, "a short vector is absent");
        assert_eq!(run_flat(&empty), base, "an empty vector is absent");
        assert!(base.iter().any(|&v| v != PBASE), "positive control: the stamp changed the field");
    }

    /// Protects: [`SculptStamp::with_pressure`]'s validation -- a wrong length,
    /// an empty vector or a non-finite value leaves the pressure ABSENT (never
    /// repaired), and finite values are clamped to `[0, 1]`.
    #[test]
    fn with_pressure_validates_and_clamps() {
        let s = || pstamp(Feature::Mountains);
        assert_eq!(s().with_pressure(vec![0.3]).pressure, None, "length 1 for 2 points");
        assert_eq!(s().with_pressure(vec![]).pressure, None);
        assert_eq!(s().with_pressure(vec![0.3, f32::NAN]).pressure, None);
        assert_eq!(s().with_pressure(vec![f32::INFINITY, 0.3]).pressure, None);
        assert_eq!(s().with_pressure(vec![-0.5, 7.0]).pressure, Some(vec![0.0, 1.0]));
        assert_eq!(s().with_pressure(vec![0.25, 0.75]).pressure, Some(vec![0.25, 0.75]));
    }

    /// Protects: [`PressureTable::at`] on its own, with literals: the vertex
    /// values, a linear interior over a two-segment stroke (arclengths 10 and
    /// 30), the held end values beyond either end, and a zero-length duplicate
    /// vertex not dividing by zero.
    #[test]
    fn the_pressure_table_interpolates_along_arclength() {
        let mut s = SculptStamp::new(
            Feature::Mountains,
            1,
            vec![Point::new(0.0, 0.0), Point::new(10.0, 0.0), Point::new(10.0, 20.0)],
            0.5,
        );
        s.pressure = Some(vec![0.0, 1.0, 0.5]);
        let t = s.pressure_table().expect("a valid pressure builds a table");
        assert_eq!(t.cum, vec![0.0, 10.0, 30.0]);
        for (arc, want) in [(0.0, 0.0), (5.0, 0.5), (10.0, 1.0), (20.0, 0.75), (30.0, 0.5), (-3.0, 0.0), (99.0, 0.5)] {
            assert!((t.at(arc) - want).abs() < 1e-12, "p({arc}) = {} want {want}", t.at(arc));
        }
        // A duplicated vertex carries the stroke's own 1e-9 stand-in length.
        let mut d = SculptStamp::new(Feature::Mountains, 1, vec![Point::new(0.0, 0.0), Point::new(0.0, 0.0), Point::new(4.0, 0.0)], 0.5);
        d.pressure = Some(vec![0.2, 0.2, 1.0]);
        let td = d.pressure_table().unwrap();
        assert!(td.at(2.0).is_finite() && (td.at(2.0) - 0.6).abs() < 1e-4, "p(2) = {}", td.at(2.0));

        // The table's knots must land EXACTLY where `nearest_on_stroke` puts `s`
        // at a vertex, duplicate vertex included (its 1e-9 stand-in length is
        // part of the arclength): a query sitting on vertex 2 or 3 reads that
        // vertex's own pressure to 1e-9. (An arclength that dropped the stand-in
        // would be off by ~3e-5 cells, i.e. ~2e-6 of pressure -- invisible to the
        // 1e-4 check above, caught here.)
        let pts = vec![Point::new(0.0, 0.0), Point::new(0.0, 0.0), Point::new(6.0, 0.0), Point::new(6.0, 8.0)];
        let mut k = SculptStamp::new(Feature::Mountains, 1, pts.clone(), 0.5);
        k.pressure = Some(vec![0.1, 0.1, 0.9, 0.3]);
        let tk = k.pressure_table().unwrap();
        // (`want` is the f32 the vector actually stores: 0.9f32 is not 0.9.)
        for (v, want) in [(2usize, f64::from(0.9f32)), (3, f64::from(0.3f32))] {
            let hit = nearest_on_stroke(pts[v].x, pts[v].y, &pts);
            assert!((tk.at(hit.s) - want).abs() < 1e-9, "vertex {v}: p(s = {}) = {} want {want}", hit.s, tk.at(hit.s));
        }
    }

    /// Protects: the Ruling AQ risk the scope names -- sea-level re-stamping
    /// (`PassBuffer::rewrite_stamps` with `with_sea_level`) carrying the
    /// pressure through: the re-stamped stamp has the new sea level AND an equal
    /// pressure vector, and evaluates like a pressured stamp built fresh at that
    /// level.
    #[test]
    fn restamping_a_draft_at_a_new_sea_level_keeps_its_pressure() {
        let st = pstamp(Feature::Plateau).with_pressure(vec![0.9, 0.3]);
        let mut buf: PassBuffer<SculptStamp> = PassBuffer::new(PW, PW, 16);
        buf.push(st.clone());
        let n = buf.rewrite_stamps(|s| s.with_sea_level(0.35));
        assert_eq!(n, 1);
        let got = &buf.entries()[0].stamp;
        assert_eq!(got.sea_level, 0.35);
        assert_eq!(got.pressure, Some(vec![0.9, 0.3]), "pressure survives the re-stamp");
        assert_eq!(run_flat(got), run_flat(&st.with_sea_level(0.35)));
    }
}
