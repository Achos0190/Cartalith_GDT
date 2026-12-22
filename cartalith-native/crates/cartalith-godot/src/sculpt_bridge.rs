//! The Sculpt editor's Godot-facing bridge state — `UNIFIED_TOOL_PLAN.md`
//! milestone F (`STRANDED_TOOLS.md` rows 4-8: Raise/lower, Smooth,
//! Flatten/terrace, Stamp, River/water; `SCULPT_FUNCTION_CHART.md` §11's
//! "GDExtension binding — in progress" row).
//!
//! Deliberately **free of any `godot` dependency**, the same isolation
//! `params.rs`'s own doc comment argues for: `lib.rs` owns the thin
//! `Variant`<->`f64`/`String` conversion and the `#[func]` surface; this
//! module owns the actual state machine — current tool selection, the
//! draft stack, and the water hooks — with its own `#[cfg(test)]` suite
//! below, exercised by `cargo test -p cartalith-godot`'s ordinary unit-test
//! pass with no Godot runtime or engine process involved.
//!
//! ## Why this lives on `WorldGen`, not a second `GodotClass`
//!
//! [`SculptEditor`] is created and destroyed alongside a generated world
//! (see [`SculptEditor::new`], called from `WorldGen::absorb`) because
//! every one of its operations — preview, commit, the water hooks — needs
//! `WorldGen`'s own live `WorldState::field`, and only ever that one. A
//! sibling `GodotClass` would need its own `Gd<WorldGen>` handle and
//! re-borrow across the gdext boundary on every call for no benefit:
//! nothing about the Sculpt editor is independently constructible or
//! reusable across worlds, and `WorldGen` already keeps exactly this kind
//! of per-world layer as a plain field (`civ: Option<CivData>`,
//! `asset_pack: Option<pack::LoadedPack>`) rather than as a separate class.
//!
//! ## Registry vs. tool state vs. draft
//!
//! Three different things share this file, matching the reference's own
//! separation (`SCULPT_FUNCTION_CHART.md` §1/§5): the **registry**
//! (`SCULPT_FEATURES`/`SCULPT_PRESETS`, read-only, already public from
//! `cartalith_terrain::sculpt` and exposed by `lib.rs`'s
//! `get_sculpt_features`/`get_sculpt_presets`), the **current tool state**
//! (which feature is selected, its live parameter values, the shared
//! brush/noise globals, the in-progress stroke's captured points — the
//! reference's own `_sculptFeat`/`_sculptParams`/`_sculptGlobals`/
//! `_sculptPts` module globals), and the **draft** itself
//! (`PassBuffer<SculptStamp>`, milestone A). `sculpt_end_stroke` in
//! `lib.rs` is the seam: it freezes the current tool state plus the
//! captured points into one `SculptStamp` and pushes it.
//!
//! ## Defaults come from the engine, not the design spec — settled
//!
//! `SCULPT_FUNCTION_CHART.md` §4 found that five of the eight brush/noise
//! globals' defaults disagreed between `DCC_SHELL_SPEC.md` §5.2 (the design
//! team's own starting point) and `SculptGlobals::default()`
//! (`SCULPT_GLOBAL_DEF`, the reference's own value, golden-pinned). The
//! owner has since resolved this: the design numbers were placeholders,
//! and the engine's own set wins for all eight — on a concrete ground, not
//! just precedent: `cartalith-engine/tests/engine_it/golden_parity_sculpt_water.rs`
//! spreads `..SculptGlobals::default()` into its fixtures, so these eight
//! numbers are golden-parity *inputs*, and changing even one would
//! invalidate a pinned test. [`global_controls`] therefore reports the
//! engine's default, read live from `SculptGlobals::default()` rather than
//! hand-copied — so this table can never drift from the value the golden
//! suite actually depends on. `DCC_SHELL_SPEC.md` §5.2's differing numbers
//! will be corrected at the design end, not here.
//!
//! That whole paragraph is about the **eight** globals the reference has.
//! [`GLOBAL_RANGES`] carries a ninth, `falloff`, which this port added and
//! §5.2 has no row for at all — so there is nothing for it to disagree
//! with, and its default is `Falloff::Smooth` precisely so the golden
//! fixtures above keep spreading `..SculptGlobals::default()` unchanged.

use cartalith_engine::sculpt_commit::{commit_sculpt_pass, SculptCommitSummary, WaterState};
use cartalith_spatial::stroke::{Sample, StrokeConfig, StrokeEngine, StrokeError, Symmetry};
use cartalith_spatial::{DirtyTracker, PassBuffer};
use cartalith_terrain::sculpt::{
    Control, Falloff, Feature, FeatureParams, Point, SculptGlobals, SculptStamp,
};

use crate::selection::SelectionSet;

/// Tile granularity for the sculpt draft's `PassBuffer`/`DirtyTracker`
/// pair. The reference has no tiling concept at all for Sculpt (one
/// monolithic canvas), so there is no reference value to port — this
/// port's own choice, picked so a single stroke at the largest brush
/// (200px, `DCC_SHELL_SPEC.md` §5.2) touches a handful of tiles rather
/// than either one giant tile (no locality benefit for a future
/// partial-reupload renderer) or hundreds of tiny ones (bookkeeping
/// overhead for no reason at this port's typical 512-2048 grids).
pub const SCULPT_TILE_SIZE: usize = 64;

/// What writing one control value did — the same three-way shape
/// `params::Outcome` uses for generation parameters, kept as its own type
/// rather than reused so this module stays importable on its own (see the
/// module doc's isolation note) without pulling `params.rs` in too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Stored exactly as given.
    Applied,
    /// Stored, but clamped to the control's own range (or rounded to a
    /// whole number first, for a [`ROUNDED_KEYS`] control).
    Clamped,
    /// Not stored — unknown key, or a non-finite value.
    Rejected,
}

/// [`SculptGlobals`]' fields' `[min, max, step]`, transcribed from
/// `SculptGlobals`'s own field doc comments (themselves ported from the
/// reference's `SCULPT_GLOBAL_DEF` UI ranges — `DCC_SHELL_SPEC.md` §5.2's
/// "Brush & noise · global" table matches every one of the **eight**
/// reference ranges exactly, per `SCULPT_FUNCTION_CHART.md` §4). Only the
/// *range* is duplicated here; the *default* is never hand-copied — see
/// [`global_controls`].
///
/// `falloff` is the ninth row and the one §5.2 has no counterpart for: it
/// is this port's own addition (`cartalith_terrain::sculpt::Falloff`), and
/// its "range" is an ordinal — `0..=3` over `Falloff::ALL`, stepping by 1.
/// Carrying it here rather than on a surface of its own is what makes it
/// enumerate, clamp, marshal and round-trip through a save file with no new
/// plumbing at all; [`enum_options`] is the one place that knows the number
/// is an index and not a quantity.
const GLOBAL_RANGES: &[(&str, &str, f64, f64, f64)] = &[
    ("brush_size", "Brush size", 6.0, 200.0, 1.0),
    ("hardness", "Hardness", 0.0, 1.0, 0.01),
    ("intensity", "Intensity", 0.0, 1.5, 0.01),
    ("noise_scale", "Noise scale", 1.0, 20.0, 0.5),
    ("octaves", "Octaves", 1.0, 8.0, 1.0),
    ("persistence", "Persistence", 0.20, 0.90, 0.01),
    ("lacunarity", "Lacunarity", 1.40, 3.20, 0.05),
    ("edge_noise", "Edge noise", 0.0, 1.0, 0.01),
    ("falloff", "Falloff", 0.0, (Falloff::ALL.len() - 1) as f64, 1.0),
];

/// The [`GLOBAL_RANGES`] keys whose number is a **whole** one — an index or
/// a count, not a quantity — so [`set_global`] rounds before clamping and a
/// shell draws something other than a continuous slider.
///
/// `octaves` was already in this class and had the rounding hardcoded
/// against its own key; `falloff` joins it rather than adding a second
/// special case, because a third would then be written the same way again.
const ROUNDED_KEYS: &[&str] = &["octaves", "falloff"];

/// Of those, the ones that are an **index into a named set** rather than a
/// number a user reads — so a shell offers the names and never a spinner.
/// The labels are read live off the engine's own enum, never re-typed.
pub fn enum_options(key: &str) -> Option<Vec<&'static str>> {
    match key {
        "falloff" => Some(Falloff::ALL.iter().map(|f| f.label()).collect()),
        _ => None,
    }
}

/// Grid-snap steps a shell offers, in **grid cells**. There is no reference
/// counterpart to port: the reference captures raw pointer positions and
/// never snaps.
///
/// A fixed ladder rather than a free number because the useful values are
/// powers of two on a grid and the alternative — a 0-means-off spinner —
/// would encode "no snapping" as a plausible step, which is the one shape
/// `MISTAKES.md` names outright. Off is the *absence* of a value here
/// ([`SculptEditor::grid_snap`] is an `Option`), not a zero.
pub const GRID_SNAP_STEPS: &[f64] = &[1.0, 2.0, 4.0, 8.0];

/// `p` rounded onto a `step`-cell lattice; `p` unchanged when `step` is not
/// a positive finite number.
///
/// Plain `f64::round`, deliberately **not** `cartalith_jsmath::js_round`:
/// the JS tie rule exists to match a reference expression, and this feature
/// has no reference expression to match. Nothing downstream is golden-pinned
/// on it — a snapped stroke is just a stroke whose points happen to be
/// integers.
pub fn snap_point(p: Point, step: f64) -> Point {
    if !(step.is_finite() && step > 0.0) {
        return p;
    }
    Point::new((p.x / step).round() * step, (p.y / step).round() * step)
}

/// How a stroke is mirrored when it ends (ET-D3, `EDITING_TOOLS_SCOPE.md`):
/// the ET-D1 engine's [`Symmetry`] modes, a centre and an axis angle, snapshotted
/// at `sculpt_begin_stroke_with` so a mid-stroke control change cannot alter a
/// stroke already under the pointer.
///
/// `Symmetry::None` (the default) is the pre-ET-D3 behaviour: one stamp.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StrokeSymmetry {
    /// Which copies to make (`None`, `Vertical`, `Horizontal`, `Dual`, `Radial(n)`).
    pub mode: Symmetry,
    /// The symmetry centre in grid cells, or `None` for the **lattice centre**
    /// `((gw - 1) / 2, (gh - 1) / 2)`: the one axis that maps cell `x` to cell
    /// `gw - 1 - x` exactly, so a mirrored sculpt of a noise-free feature is
    /// cell-for-cell symmetric. (Paint's default is `gw / 2`, half a cell off;
    /// paint rounds each dab to a cell, sculpt does not.)
    pub centre: Option<(f64, f64)>,
    /// Mirror-axis rotation in radians (mirror modes only; a radial pattern ignores it).
    pub angle: f64,
}

impl Default for StrokeSymmetry {
    /// No symmetry, grid-centre axis, unrotated.
    fn default() -> Self {
        Self { mode: Symmetry::None, centre: None, angle: 0.0 }
    }
}

/// What [`SculptEditor::end_stroke`] pushed: the draft index of the **source**
/// stamp and how many stamps (source plus mirrors) the stroke became.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StrokeEnd {
    /// The draft index of the source stamp; mirrors follow at `first + 1 ..`.
    pub first: usize,
    /// Stamps pushed: `1` with no symmetry, otherwise the mode's copy count.
    pub count: usize,
}

/// The polyline's copies under `sym`, source first, each point exactly the
/// ET-D1 engine's own mirror of the source point (`StrokeEngine::emit`'s
/// symmetry step), so a mirrored stamp is the **exact** mirror of its source.
///
/// The engine runs with `per_sample` on and scatter and smoothing off, so each
/// input point yields exactly one dab per copy, in copy order, and copy 0 is the
/// untouched source. Its dynamics read no pressure here (`Sample::pressure` is
/// `None`): pressure is carried by the stamp, unchanged by reflection.
///
/// Errors are the engine's own ([`StrokeError`]) for a bad mode, count or
/// centre. A point count that does not divide evenly is reported as
/// `Invalid("symmetry")` rather than trusted; it cannot happen for a valid config.
pub fn mirrored_polylines(
    points: &[Point],
    sym: &StrokeSymmetry,
    gw: usize,
    gh: usize,
) -> Result<Vec<Vec<Point>>, StrokeError> {
    // `base_diameter` only scales spacing/scatter, both off here: 1.0 is arbitrary.
    let mut cfg = StrokeConfig::new(0, 1.0);
    cfg.per_sample = true;
    cfg.symmetry = sym.mode;
    let (cx, cy) = sym
        .centre
        .unwrap_or((gw.saturating_sub(1) as f64 / 2.0, gh.saturating_sub(1) as f64 / 2.0));
    cfg.symmetry_cx = cx;
    cfg.symmetry_cy = cy;
    cfg.symmetry_angle = sym.angle;
    let mut engine = StrokeEngine::new(cfg)?;
    let mut dabs = Vec::new();
    for (i, p) in points.iter().enumerate() {
        engine.feed_one(Sample { x: p.x, y: p.y, pressure: None, tilt: None, t_ms: i as u64 }, &mut dabs);
    }
    if points.is_empty() || dabs.is_empty() || dabs.len() % points.len() != 0 {
        return Err(StrokeError::Invalid("symmetry"));
    }
    let copies = dabs.len() / points.len();
    let mut out = vec![Vec::with_capacity(points.len()); copies];
    for (i, d) in dabs.iter().enumerate() {
        out[i % copies].push(Point::new(d.x, d.y));
    }
    Ok(out)
}

/// [`GLOBAL_RANGES`] joined with `SculptGlobals::default()`'s live values —
/// the same `Control` shape `Feature::meta().controls` uses per feature, so
/// a caller enumerates the shared brush/noise block exactly the way it
/// enumerates a feature's own parameters.
pub fn global_controls() -> Vec<Control> {
    let d = SculptGlobals::default();
    GLOBAL_RANGES
        .iter()
        .map(|&(key, label, min, max, step)| Control {
            key,
            label,
            min,
            max,
            step,
            default: get_global(&d, key).expect("GLOBAL_RANGES key must resolve against get_global"),
        })
        .collect()
}

/// Reads one field of `g` by [`GLOBAL_RANGES`] key. `None` for an unknown key.
pub fn get_global(g: &SculptGlobals, key: &str) -> Option<f64> {
    Some(match key {
        "brush_size" => g.brush_size,
        "hardness" => g.hardness,
        "intensity" => g.intensity,
        "noise_scale" => g.noise_scale,
        "octaves" => f64::from(g.octaves),
        "persistence" => g.persistence,
        "lacunarity" => g.lacunarity,
        "edge_noise" => g.edge_noise,
        "falloff" => f64::from(g.falloff.index()),
        _ => return None,
    })
}

/// Writes one field of `g` by key, clamped to [`GLOBAL_RANGES`]. Unknown
/// key -> [`Outcome::Rejected`]; non-finite value -> [`Outcome::Rejected`]
/// (same policy `params::set` documents, and for the same reason: a NaN
/// silently propagates through every stamp's noise —
/// `cartalith-rust-conventions`). Every [`ROUNDED_KEYS`] entry — `octaves`
/// and `falloff` — rounds before clamping, same as any `Kind::Int`
/// generation parameter.
pub fn set_global(g: &mut SculptGlobals, key: &str, value: f64) -> Outcome {
    let Some(&(_, _, min, max, _)) = GLOBAL_RANGES.iter().find(|(k, ..)| *k == key) else {
        return Outcome::Rejected;
    };
    if !value.is_finite() {
        return Outcome::Rejected;
    }
    let mut v = value;
    if ROUNDED_KEYS.contains(&key) {
        v = v.round();
    }
    let clamped = v.clamp(min, max);
    match key {
        "brush_size" => g.brush_size = clamped,
        "hardness" => g.hardness = clamped,
        "intensity" => g.intensity = clamped,
        "noise_scale" => g.noise_scale = clamped,
        "octaves" => g.octaves = clamped as u32,
        "persistence" => g.persistence = clamped,
        "lacunarity" => g.lacunarity = clamped,
        "edge_noise" => g.edge_noise = clamped,
        // `clamped` is already inside `0..=ALL.len()-1`, so `from_index`'s
        // out-of-range arm is unreachable from here — it is there for a save
        // file written by a build with more shapes than this one.
        "falloff" => g.falloff = Falloff::from_index(clamped as u32),
        _ => unreachable!("checked above against the same GLOBAL_RANGES table"),
    }
    if clamped == value { Outcome::Applied } else { Outcome::Clamped }
}

/// One [`FeatureParams`] variant's fields as `(control key, value)` pairs,
/// in [`Feature::meta`]'s own `controls` order — the reference's own
/// `f:{...}` bag, read back out. Freehand's `sub_mode` is not a numeric
/// control (`FREEHAND_CTL` has one entry, `amount`) and is reported
/// separately by the caller (`lib.rs`'s `sculpt_get_feature_params`), not
/// folded in here.
pub fn feature_param_pairs(p: &FeatureParams) -> Vec<(&'static str, f64)> {
    match *p {
        FeatureParams::Mountains { mtn_height, peak_sharpness, ridge_frequency, ruggedness } => vec![
            ("mtnHeight", mtn_height),
            ("peakSharpness", peak_sharpness),
            ("ridgeFrequency", ridge_frequency),
            ("ruggedness", ruggedness),
        ],
        FeatureParams::Hills { amplitude, rolling_frequency, softness } => vec![
            ("amplitude", amplitude),
            ("rollingFrequency", rolling_frequency),
            ("softness", softness),
        ],
        FeatureParams::Ridge { ridge_height, ridge_width, ridge_freq } => vec![
            ("ridgeHeight", ridge_height),
            ("ridgeWidth", ridge_width),
            ("ridgeFreq", ridge_freq),
        ],
        FeatureParams::Plateau { plateau_height, terraces, plateau_freq } => vec![
            ("plateauHeight", plateau_height),
            ("terraces", terraces),
            ("plateauFreq", plateau_freq),
        ],
        FeatureParams::Cliff { cliff_height, cliff_steep } => vec![
            ("cliffHeight", cliff_height),
            ("cliffSteep", cliff_steep),
        ],
        FeatureParams::Canyon { canyon_depth, wall_steepness, meander } => vec![
            ("canyonDepth", canyon_depth),
            ("wallSteepness", wall_steepness),
            ("meander", meander),
        ],
        FeatureParams::Valley { valley_depth, valley_width, meander } => vec![
            ("valleyDepth", valley_depth),
            ("valleyWidth", valley_width),
            ("meander", meander),
        ],
        FeatureParams::River { river_width, river_depth, river_meander, branch_noise } => vec![
            ("riverWidth", river_width),
            ("riverDepth", river_depth),
            ("riverMeander", river_meander),
            ("branchNoise", branch_noise),
        ],
        FeatureParams::Lake { lake_depth, lake_shore } => vec![
            ("lakeDepth", lake_depth),
            ("lakeShore", lake_shore),
        ],
        FeatureParams::Basin { basin_depth, basin_rough } => vec![
            ("basinDepth", basin_depth),
            ("basinRough", basin_rough),
        ],
        FeatureParams::Coastline { coast_amount, coast_ragged } => vec![
            ("coastAmount", coast_amount),
            ("coastRagged", coast_ragged),
        ],
        FeatureParams::Volcano { volc_height, crater_depth, volc_radius, flank_rough } => vec![
            ("volcHeight", volc_height),
            ("craterDepth", crater_depth),
            ("volcRadius", volc_radius),
            ("flankRough", flank_rough),
        ],
        FeatureParams::Freehand { amount, .. } => vec![("amount", amount)],
    }
}

/// The mirror of [`feature_param_pairs`]: writes one control value into
/// `p`, which must already be `feature`'s own variant (a caller switches
/// feature — which resets `p` to that feature's defaults — before tuning
/// its controls; see `lib.rs`'s `sculpt_set_feature`). Clamped to that
/// control's own `[min, max]` (`Feature::meta().controls`), same policy as
/// [`set_global`]. Unknown key -> [`Outcome::Rejected`] — including a key
/// that legitimately belongs to a *different* feature's controls (e.g.
/// `"riverWidth"` sent while Mountains is selected): a typo in a shell
/// control that silently did nothing would be worse than one that is
/// visibly rejected.
pub fn set_feature_param(p: &mut FeatureParams, feature: Feature, key: &str, value: f64) -> Outcome {
    let Some(c) = feature.meta().controls.iter().find(|c| c.key == key) else {
        return Outcome::Rejected;
    };
    if !value.is_finite() {
        return Outcome::Rejected;
    }
    let clamped = value.clamp(c.min, c.max);
    set_feature_field(p, key, clamped);
    if clamped == value { Outcome::Applied } else { Outcome::Clamped }
}

/// The actual field write `set_feature_param` delegates to, split out so
/// the range-check/clamp policy above stays in one place and this match is
/// pure plumbing. A `key` not recognised for `p`'s own variant is a no-op
/// — unreachable in practice, since `set_feature_param` already rejected
/// any key not in `feature.meta().controls`, but kept total rather than
/// panicking on the (impossible, but not type-enforced) mismatch.
fn set_feature_field(p: &mut FeatureParams, key: &str, v: f64) {
    match p {
        FeatureParams::Mountains { mtn_height, peak_sharpness, ridge_frequency, ruggedness } => match key {
            "mtnHeight" => *mtn_height = v,
            "peakSharpness" => *peak_sharpness = v,
            "ridgeFrequency" => *ridge_frequency = v,
            "ruggedness" => *ruggedness = v,
            _ => {}
        },
        FeatureParams::Hills { amplitude, rolling_frequency, softness } => match key {
            "amplitude" => *amplitude = v,
            "rollingFrequency" => *rolling_frequency = v,
            "softness" => *softness = v,
            _ => {}
        },
        FeatureParams::Ridge { ridge_height, ridge_width, ridge_freq } => match key {
            "ridgeHeight" => *ridge_height = v,
            "ridgeWidth" => *ridge_width = v,
            "ridgeFreq" => *ridge_freq = v,
            _ => {}
        },
        FeatureParams::Plateau { plateau_height, terraces, plateau_freq } => match key {
            "plateauHeight" => *plateau_height = v,
            "terraces" => *terraces = v,
            "plateauFreq" => *plateau_freq = v,
            _ => {}
        },
        FeatureParams::Cliff { cliff_height, cliff_steep } => match key {
            "cliffHeight" => *cliff_height = v,
            "cliffSteep" => *cliff_steep = v,
            _ => {}
        },
        FeatureParams::Canyon { canyon_depth, wall_steepness, meander } => match key {
            "canyonDepth" => *canyon_depth = v,
            "wallSteepness" => *wall_steepness = v,
            "meander" => *meander = v,
            _ => {}
        },
        FeatureParams::Valley { valley_depth, valley_width, meander } => match key {
            "valleyDepth" => *valley_depth = v,
            "valleyWidth" => *valley_width = v,
            "meander" => *meander = v,
            _ => {}
        },
        FeatureParams::River { river_width, river_depth, river_meander, branch_noise } => match key {
            "riverWidth" => *river_width = v,
            "riverDepth" => *river_depth = v,
            "riverMeander" => *river_meander = v,
            "branchNoise" => *branch_noise = v,
            _ => {}
        },
        FeatureParams::Lake { lake_depth, lake_shore } => match key {
            "lakeDepth" => *lake_depth = v,
            "lakeShore" => *lake_shore = v,
            _ => {}
        },
        FeatureParams::Basin { basin_depth, basin_rough } => match key {
            "basinDepth" => *basin_depth = v,
            "basinRough" => *basin_rough = v,
            _ => {}
        },
        FeatureParams::Coastline { coast_amount, coast_ragged } => match key {
            "coastAmount" => *coast_amount = v,
            "coastRagged" => *coast_ragged = v,
            _ => {}
        },
        FeatureParams::Volcano { volc_height, crater_depth, volc_radius, flank_rough } => match key {
            "volcHeight" => *volc_height = v,
            "craterDepth" => *crater_depth = v,
            "volcRadius" => *volc_radius = v,
            "flankRough" => *flank_rough = v,
            _ => {}
        },
        FeatureParams::Freehand { amount, .. } => {
            if key == "amount" {
                *amount = v;
            }
        }
    }
}

/// The live Sculpt-editor state for one generated world: current tool
/// selection (feature, its live parameters, the shared brush/noise
/// globals, the in-progress stroke's captured points), the non-destructive
/// draft stack, and the water-lock state the commit hooks read and write
/// across multiple commits (`WaterState`'s own doc comment: a second lake
/// painted on a later commit must still see the first's mask).
pub struct SculptEditor {
    /// The non-destructive stack of captured stamps awaiting [`Self::commit`]
    /// (milestone A's `PassBuffer`); emptied by a commit, never baked into the
    /// field until then.
    pub draft: PassBuffer<SculptStamp>,
    /// Which [`SCULPT_TILE_SIZE`] tiles a commit made stale; only
    /// `commit_sculpt_pass` writes it, through [`Self::commit`].
    pub tracker: DirtyTracker,
    /// The river/lake lock state the commit hooks read and write across
    /// commits. Sized to this editor's own `gw * gh` by [`Self::new`]; never
    /// carried over to a different world.
    pub water: WaterState,
    /// The feature the next stroke will paint. Defaults to `Mountains` —
    /// an arbitrary first selection (the reference's own panel opens on
    /// whichever `SCULPT_FEATURES` entry is first, which is also
    /// Mountains); a caller normally calls `sculpt_set_feature` or
    /// `sculpt_apply_preset` before painting.
    pub feature: Feature,
    /// `feature`'s own live control values — always the same variant as
    /// `feature` (`sculpt_set_feature`/`sculpt_apply_preset` keep the two
    /// in lockstep; nothing else in this module ever changes `feature`
    /// without also resetting `params`).
    pub params: FeatureParams,
    /// The shared brush/noise block (the reference's `_sculptGlobals`), frozen
    /// into each stamp at `sculpt_end_stroke`; written only through
    /// [`set_global`], which clamps.
    pub globals: SculptGlobals,
    /// The seed the *next* stroke captures into its `SculptStamp` — the
    /// reference's own project seed default, settable so a shell's dice
    /// button can randomise it before the next stroke.
    pub seed: u32,
    /// The in-progress stroke's captured points, grid-cell coordinates.
    /// Cleared by `sculpt_begin_stroke`/`sculpt_end_stroke`/
    /// `sculpt_cancel_stroke`.
    pub points: Vec<Point>,
    /// Which draft stamps are selected — [`crate::selection::SelectionSet`],
    /// whose `primary()` is what the old `selected: Option<usize>` field was
    /// and what `sculpt_get_selected_stamp` still reports. Step one of the
    /// owner's selection-sets ruling; see that module's own doc comment.
    pub selection: SelectionSet,
    /// Lattice each captured point is rounded onto, in grid cells; `None`
    /// is no snapping, which is what the reference always does.
    ///
    /// **Tool state, not stamp state, and deliberately not saved.** Snapping
    /// is applied where a point is *captured* ([`snap_point`], called from
    /// `WorldGen::sculpt_add_point`), so by the time a `SculptStamp` exists
    /// its points are already on the lattice and the setting has nothing
    /// left to affect. Writing it into the project document would record a
    /// value that could not change what re-opening the document draws — the
    /// same reason `brush_size` is *captured into* each stamp rather than
    /// re-read at apply time.
    ///
    /// One consequence, stated rather than hidden: for a multi-point stroke
    /// this snaps the *points*, so the centroid a radial feature measures
    /// from is the mean of snapped points and need not itself land on the
    /// lattice. For a tap — which is how every radial feature is actually
    /// used — the centroid is the one snapped point exactly.
    pub grid_snap: Option<f64>,
    /// ET-D3: the in-progress stroke's pressure, **parallel to
    /// [`Self::points`]** -- `None` for a point the device gave no pressure for
    /// (a mouse, `sculpt_add_point`, a non-finite reading). Written only by
    /// [`Self::add_point`] and cleared with the points.
    ///
    /// At [`Self::end_stroke`] the stamp gets a pressure vector **only when
    /// every point has one**. One missing reading drops the whole stroke's
    /// pressure to absent: filling the gap with `1.0` or an interpolation would
    /// invent a value the device never reported (`MISTAKES.md`).
    pub pressure: Vec<Option<f32>>,
    /// ET-D3: how the in-progress stroke is mirrored at its end; set by
    /// [`Self::begin_stroke`], reset to none by every begin/cancel/end.
    pub stroke_symmetry: StrokeSymmetry,
    /// Ruling JT item 2 (owner, 2026-12-08): this world's field holds at least one
    /// COMMITTED sculpt stamp. A commit bakes the stamps into the heightmap and
    /// empties the draft, so without this flag a reopened world could not know it
    /// was sculpted and Ruling JR's Generate lock would forget it.
    ///
    /// Set by `WorldGen::sculpt_commit` when a stamp applied; saved as
    /// `drafts/sculpt.json`'s `committed` member (written only when `true`) and
    /// restored by `project_open`. A fresh editor (every generate) starts `false`;
    /// a regenerate that keeps the user's data sets it again when it has baked the
    /// recorded commits (`regen_keep::replay_sculpt`, Ruling LC item 12).
    /// MUST NEVER be set by an import of another file's draft
    /// (`sculpt_restore_document`): that draft's commits are another world's.
    pub committed: bool,
}

impl SculptEditor {
    /// A fresh editor over a `gw x gh` world — called once per
    /// `generate()`/`generate_sized()` (`WorldGen::absorb`), never reused
    /// across worlds: a draft over one world's dimensions is meaningless
    /// over another's, and `river_mask`/`river_floor` are this world's own
    /// (`from_generated` when the just-finished generation actually
    /// carved rivers, an empty lock state otherwise — mirroring
    /// `WaterState::from_generated`'s own "guards `enforce_river_channels`
    /// the same way the reference's global does" doc comment).
    pub fn new(
        gw: usize,
        gh: usize,
        river_mask: Option<Vec<u8>>,
        river_floor: Option<Vec<f32>>,
        seed: u32,
    ) -> Self {
        let n = gw * gh;
        let draft = PassBuffer::new(gw, gh, SCULPT_TILE_SIZE);
        let tracker = DirtyTracker::new(draft.tile_count());
        let water = match (river_mask, river_floor) {
            (Some(m), Some(f)) if m.len() == n && f.len() == n => WaterState::from_generated(m, f),
            _ => WaterState::new(n),
        };
        let feature = Feature::Mountains;
        Self {
            draft,
            tracker,
            water,
            feature,
            params: feature.default_params(),
            globals: SculptGlobals::default(),
            seed,
            points: Vec::new(),
            selection: SelectionSet::new(),
            grid_snap: None,
            pressure: Vec::new(),
            stroke_symmetry: StrokeSymmetry::default(),
            committed: false,
        }
    }

    /// Starts a stroke: clears the captured points and pressure and snapshots
    /// `sym`. `Err` (the engine's own, naming the bad option) **changes
    /// nothing** -- the stroke already in progress, if any, is left alone -- so
    /// a refused option cannot silently turn a symmetric stroke into a plain one.
    ///
    /// Validation is the engine's: [`mirrored_polylines`] is run on a probe point
    /// so a bad radial count or non-finite centre is caught here and never at
    /// [`Self::end_stroke`], where the stroke would already be lost.
    pub fn begin_stroke(&mut self, sym: StrokeSymmetry) -> Result<(), StrokeError> {
        mirrored_polylines(&[Point::new(0.0, 0.0)], &sym, self.draft.width(), self.draft.height())?;
        self.points.clear();
        self.pressure.clear();
        self.stroke_symmetry = sym;
        Ok(())
    }

    /// Appends one captured point (snapped when snapping is on) with its
    /// optional pressure, returning the new point count. A non-finite `x`/`y` is
    /// dropped whole (count unchanged, and no pressure entry either, so the two
    /// vectors stay parallel). A non-finite pressure is stored as **absent**; a
    /// finite one is clamped to `[0, 1]` (a pen can overshoot).
    pub fn add_point(&mut self, p: Point, pressure: Option<f32>) -> usize {
        if p.x.is_finite() && p.y.is_finite() {
            self.points.push(self.snapped(p));
            self.pressure.push(pressure.filter(|v| v.is_finite()).map(|v| v.clamp(0.0, 1.0)));
        }
        self.points.len()
    }

    /// Drops the in-progress stroke: points, pressure and the symmetry snapshot.
    pub fn cancel_stroke(&mut self) {
        self.points.clear();
        self.pressure.clear();
        self.stroke_symmetry = StrokeSymmetry::default();
    }

    /// Freezes the current tool state plus the in-progress stroke into stamps and
    /// pushes them onto the draft -- `sculpt_end_stroke`'s whole body, here so it
    /// is reachable from a unit test. `None` for a stroke with no points.
    ///
    /// **No symmetry:** exactly one stamp, with `seed` and the stroke's points as
    /// before ET-D3 (plus the optional pressure). **Symmetry:** the source stamp
    /// is pushed first, then each mirror ([`mirrored_polylines`]) as its own stamp
    /// with seed `self.seed + k` (wrapping; a labelled judgement, so a noisy
    /// feature does not repeat the source's noise on its mirror) and the **same**
    /// pressure vector (a reflection keeps pressure). The stamp stack therefore
    /// lists N stamps, and the source is selected.
    ///
    /// **One undo step** for the whole stroke: the pushes share one
    /// [`PassBuffer::begin_group`], exactly as an ET-D2 paint stroke does (a
    /// half-undone symmetric stroke is not a state a user drew). `EDITING_TOOLS_SCOPE.md`
    /// ET-D3 words this as "undo sees N stamps"; this is the one deliberate
    /// departure from it (see the lane report).
    ///
    /// The pressure vector goes onto a stamp only when **every** captured point
    /// has a reading ([`Self::pressure`]).
    pub fn end_stroke(&mut self, sea_level: f64) -> Option<StrokeEnd> {
        if self.points.is_empty() {
            return None;
        }
        let points = std::mem::take(&mut self.points);
        let pressure = std::mem::take(&mut self.pressure);
        let sym = std::mem::take(&mut self.stroke_symmetry);
        let pressure: Option<Vec<f32>> = if pressure.len() == points.len() {
            pressure.into_iter().collect::<Option<Vec<f32>>>()
        } else {
            None
        };
        // The source first (by construction copy 0 of `mirrored_polylines`, but
        // taken from `points` directly so a plain stroke never touches the engine).
        let mut lines: Vec<Vec<Point>> = vec![points.clone()];
        if sym.mode != Symmetry::None {
            // Validated at begin; an `Err` here would be a programming error, and the
            // fallback (the source alone) loses a mirror rather than the stroke.
            if let Ok(copies) = mirrored_polylines(&points, &sym, self.draft.width(), self.draft.height()) {
                lines = copies;
            }
        }
        let grouped = lines.len() > 1;
        if grouped {
            self.draft.begin_group();
        }
        let mut first = 0;
        let count = lines.len();
        for (k, line) in lines.into_iter().enumerate() {
            let stamp = SculptStamp {
                seed: self.seed.wrapping_add(k as u32),
                points: line,
                globals: self.globals,
                params: self.params,
                sea_level,
                pressure: pressure.clone(),
            };
            let index = self.draft.push(stamp);
            if k == 0 {
                first = index;
            }
        }
        if grouped {
            self.draft.end_group();
        }
        self.selection.replace(first);
        Some(StrokeEnd { first, count })
    }

    /// Turns snapping on at `step` cells, or off when `step` is not one of
    /// [`GRID_SNAP_STEPS`] — including `0`, which is how a shell says "off"
    /// without a second call. Returns what is now in effect, so a caller
    /// never has to guess whether its value was accepted.
    ///
    /// An arbitrary positive step is refused rather than stored: the ladder
    /// is what a shell draws, and a stored 3.7 would be a state no control
    /// could show.
    pub fn set_grid_snap(&mut self, step: f64) -> Option<f64> {
        self.grid_snap = GRID_SNAP_STEPS.iter().copied().find(|&s| s == step);
        self.grid_snap
    }

    /// One captured stroke point, snapped if snapping is on. Non-finite
    /// coordinates are the caller's to reject — this only rounds.
    pub fn snapped(&self, p: Point) -> Point {
        match self.grid_snap {
            Some(step) => snap_point(p, step),
            None => p,
        }
    }

    /// The stamp a single-selection operation acts on — the set's primary.
    /// What `sculpt_get_selected_stamp` reports, and what the old `selected`
    /// field held before it became a set.
    pub fn selected(&self) -> Option<usize> {
        self.selection.primary()
    }

    /// Removes a stamp from the draft and re-points the selection at what
    /// survives — `WorldGen::sculpt_delete_stamp`'s whole body, moved here so
    /// the index bookkeeping is reachable from an ordinary unit test (a
    /// `#[func]` on `WorldGen` is not: it needs a Godot runtime). `false` for
    /// an out-of-range `index`.
    ///
    /// `PassBuffer::remove` renumbers every stamp after `index`, so the
    /// selection has to shift with them. See that binding's own doc comment
    /// for what the previous equal-case-only guard silently got wrong.
    pub fn delete_stamp(&mut self, index: usize) -> bool {
        if index >= self.draft.len() {
            return false;
        }
        self.draft.remove(index);
        self.selection.retain_after_remove(index);
        true
    }

    /// Bakes the whole draft into `field` — `commit_sculpt_pass` unchanged,
    /// see its own module doc for the exact five-step ordering
    /// (`SCULPT_FUNCTION_CHART.md` §7). Marks tiles stale in `self.tracker`
    /// via that call; deliberately does **not** recompute erosion,
    /// hydrology or climate itself — `WorldGen::sculpt_commit` re-runs
    /// hydrology and climate through the staleness graph afterwards, and
    /// `UNIFIED_TOOL_PLAN.md` milestone C rejected an eager cascade on cost.
    /// (No stroke was ever timed: the "~7s/stroke at 2048²" this said until
    /// 2026-09-24 is `CPU_MULTITHREADING_SCOPE.md`'s full terrain + civ
    /// generation at 2048², 7.07 s.) Clears the
    /// draft on return (`PassBuffer::commit`'s own contract) and, in the same
    /// call, clears [`Self::selection`]: every index it held named a stamp that
    /// no longer exists, so a commit is also a deselect.
    pub fn commit(&mut self, field: &mut [f32], sea_level: f64, reason: &str) -> SculptCommitSummary {
        let summary = commit_sculpt_pass(&mut self.draft, field, &mut self.water, &mut self.tracker, reason, sea_level);
        self.selection.clear();
        summary
    }

    /// The cells the **next** [`Self::commit`] will give a non-zero weight:
    /// the union of every visible draft stamp's
    /// [`SculptStamp::footprint`], one `bool` per cell, `gw * gh` long.
    /// Hidden stamps are left out because the commit skips them too
    /// (`commit_sculpt_pass`'s own filter).
    ///
    /// Ruling AS (2026-09-24): *"A sculpt commit clears painted override
    /// cells it covers."* This is "covers" -- the cells a stamp actually
    /// computes a new height for, not its padded bounding box, which is
    /// generous by design (`SculptStamp::bbox`'s own doc) and would clear a
    /// square ring of paint around every round stamp. Taken before the
    /// commit, because the commit empties the draft; a stamp's coverage never
    /// reads the field, so before and after are the same answer.
    ///
    /// The River commit hook carves along the stroke's own points at half
    /// width `max(1, brush_size * 0.13)`, well inside the brush radius the
    /// coverage already spans, so its carved cells are inside this set.
    /// Step (2) of the commit -- re-clamping channels an EARLIER commit
    /// locked -- is not this batch's stamps and is deliberately not in it.
    pub fn footprint(&self) -> Vec<bool> {
        let (w, h) = (self.draft.width(), self.draft.height());
        let mut out = vec![false; w * h];
        for e in self.draft.entries() {
            if e.hidden {
                continue;
            }
            e.stamp.footprint(w, h, |i| out[i] = true);
        }
        out
    }
}

/// Unit tests for the Godot-free sculpt bridge state: globals and feature
/// parameter clamping, editor construction, the selection bookkeeping around
/// `delete_stamp`, the commit footprint (Ruling AS), falloff and grid snap.
/// Nothing here needs a Godot runtime -- that is why the logic lives in this
/// file and not on `WorldGen`.
#[cfg(test)]
mod tests {
    use super::*;
    use cartalith_terrain::sculpt::FEATURE_KEYS;

    // ---- globals ----

    /// Protects: the module doc's "defaults come from the engine" claim -- every
    /// `global_controls()` default equals `SculptGlobals::default()` read live and
    /// lies inside its own range, so the table can never drift from the value the
    /// golden-parity fixtures spread in.
    #[test]
    fn global_controls_defaults_match_sculpt_globals_default() {
        let d = SculptGlobals::default();
        for c in global_controls() {
            let live = get_global(&d, c.key).unwrap();
            assert_eq!(c.default, live, "control {} default drifted from SculptGlobals::default()", c.key);
            assert!(c.min <= c.default && c.default <= c.max, "{} default outside its own range", c.key);
        }
    }

    /// Protects: `set_global`/`get_global` agreement -- writing each key's own
    /// default back is `Applied` (not `Clamped`) and reads back unchanged, for all
    /// nine keys including the ordinal `falloff`.
    #[test]
    fn set_global_round_trips_every_key_at_its_own_default() {
        let d = SculptGlobals::default();
        for c in global_controls() {
            let mut g = SculptGlobals::default();
            let before = get_global(&d, c.key).unwrap();
            assert_eq!(set_global(&mut g, c.key, before), Outcome::Applied, "{}", c.key);
            assert_eq!(get_global(&g, c.key), Some(before));
        }
    }

    /// Protects: clamping to the `GLOBAL_RANGES` bounds (brush_size 200 max,
    /// hardness 0 min) and the `Clamped` report, so a shell is told its value moved.
    #[test]
    fn set_global_clamps_out_of_range_and_reports_it() {
        let mut g = SculptGlobals::default();
        assert_eq!(set_global(&mut g, "brush_size", 9999.0), Outcome::Clamped);
        assert_eq!(g.brush_size, 200.0);
        assert_eq!(set_global(&mut g, "hardness", -5.0), Outcome::Clamped);
        assert_eq!(g.hardness, 0.0);
    }

    /// Protects: the whole-number rule for `ROUNDED_KEYS` -- 3.9 rounds to 4 before
    /// clamping, and is reported `Clamped` because the stored value differs.
    #[test]
    fn set_global_rounds_octaves() {
        let mut g = SculptGlobals::default();
        assert_eq!(set_global(&mut g, "octaves", 3.9), Outcome::Clamped);
        assert_eq!(g.octaves, 4);
    }

    /// Protects: the `Rejected` policy for an unknown key or a NaN, and that a
    /// rejected NaN is never written (it would propagate through every stamp's noise).
    #[test]
    fn set_global_rejects_unknown_key_and_non_finite() {
        let mut g = SculptGlobals::default();
        assert_eq!(set_global(&mut g, "nope", 1.0), Outcome::Rejected);
        assert_eq!(set_global(&mut g, "hardness", f64::NAN), Outcome::Rejected);
        assert!(!g.hardness.is_nan(), "a rejected NaN must not have been written");
    }

    // ---- feature params ----

    /// Protects: `feature_param_pairs` and `set_feature_field` staying total over
    /// every feature -- one pair per `Feature::meta().controls` entry, and each
    /// default written back is `Applied` and reads back identically.
    #[test]
    fn every_feature_param_round_trips_through_its_own_default() {
        for f in FEATURE_KEYS {
            let mut p = f.default_params();
            let pairs = feature_param_pairs(&p);
            assert_eq!(
                pairs.len(),
                f.meta().controls.len(),
                "{}: feature_param_pairs must report exactly one entry per control",
                f.meta().key
            );
            for (key, before) in pairs {
                assert_eq!(set_feature_param(&mut p, f, key, before), Outcome::Applied, "{}.{}", f.meta().key, key);
                let after = feature_param_pairs(&p).into_iter().find(|(k, _)| *k == key).unwrap().1;
                assert_eq!(before, after, "{}.{} did not round-trip", f.meta().key, key);
            }
        }
    }

    /// Protects: `set_feature_param` clamping to the control's own `max` (here
    /// Mountains' first control) and reporting `Clamped`.
    #[test]
    fn set_feature_param_clamps_to_the_controls_own_range() {
        let mut p = Feature::Mountains.default_params();
        let c = Feature::Mountains.meta().controls[0]; // mtnHeight, 0.10..0.55
        assert_eq!(set_feature_param(&mut p, Feature::Mountains, c.key, 999.0), Outcome::Clamped);
        assert_eq!(feature_param_pairs(&p)[0].1, c.max);
    }

    /// Protects: a real control key belonging to another feature (`riverWidth` on
    /// Mountains) being `Rejected` rather than silently ignored.
    #[test]
    fn set_feature_param_rejects_a_key_from_a_different_feature() {
        let mut p = Feature::Mountains.default_params();
        // "riverWidth" is a real control key, just not one of Mountains'.
        assert_eq!(set_feature_param(&mut p, Feature::Mountains, "riverWidth", 10.0), Outcome::Rejected);
    }

    // ---- SculptEditor ----

    /// Protects: `SculptEditor::new`'s fresh state -- empty draft, no selection, no
    /// stroke points, the given seed, and no river lock without generated water.
    #[test]
    fn new_editor_starts_with_an_empty_draft_and_no_selection() {
        let e = SculptEditor::new(16, 12, None, None, 42);
        assert!(e.draft.is_empty());
        assert_eq!(e.selected(), None);
        assert!(e.points.is_empty());
        assert_eq!(e.seed, 42);
        assert!(!e.water.river_any, "no generated river state -> nothing locked yet");
    }

    /// Protects: a correctly sized generated river mask/floor being adopted as the
    /// water lock (`river_any`), so later commits re-clamp the carved channels.
    #[test]
    fn new_editor_adopts_a_generated_river_lock() {
        let n = 16 * 12;
        let mut mask = vec![0u8; n];
        mask[5] = 1;
        let e = SculptEditor::new(16, 12, Some(mask), Some(vec![0.4f32; n]), 0);
        assert!(e.water.river_any);
    }

    /// Protects: the defensive fallback -- mismatched-length river arrays give an
    /// empty `gw * gh` water state, with no panic and no out-of-bounds index.
    #[test]
    fn new_editor_falls_back_to_empty_water_state_on_a_size_mismatch() {
        // Defensive: a caller passing mismatched-length arrays (should
        // never happen -- WorldState's own river_mask/river_floor are
        // always field-sized -- but this must not panic or index OOB).
        let e = SculptEditor::new(16, 12, Some(vec![1u8; 4]), Some(vec![0.5f32; 4]), 0);
        assert_eq!(e.water.river_mask.len(), 16 * 12);
    }

    /// Protects: Ruling AS (2026-09-24): paint under a committed stamp is cleared, paint
    /// outside it is kept -- and "under" is the stamp's weighted cells, not its
    /// padded bounding box. Literals throughout: value 3 on Biome, 7 on
    /// Terrain, and a radius-1 dab is the 5-cell plus `hypot <= 1` draws.
    #[test]
    fn sculpt_footprint_clears_paint_under_the_stamp_and_keeps_paint_outside() {
        use crate::paint_bridge::{PaintEditor, PaintTarget};
        use cartalith_spatial::Stamp;
        let (w, h) = (160usize, 160usize);
        let n = w * h;
        let mut e = SculptEditor::new(w, h, None, None, 7);
        let stamp = SculptStamp::new(Feature::Mountains, 7, vec![cartalith_terrain::sculpt::Point::new(80.0, 80.0)], 0.5);
        let b = stamp.bounds(w, h);
        e.draft.push(stamp);
        // The bbox corner cell is inside the box and far outside the 32-cell
        // brush: `m = 32 + 16 + edge + 3` per side, so the corner sits m*sqrt2
        // (> 70 cells) from the tap.
        let (kx, ky) = (b.x as f64 + 1.0, b.y as f64 + 1.0);
        assert!(b.x > 5 && b.y > 5, "the fixture needs a box that does not reach cell (2, 2): {b:?}");

        let mut p = PaintEditor::new(w, h, std::sync::Arc::from(vec![0u8; n].as_slice()));
        p.set_brush(3, 1.0, 1.0, 0.0, false, false);
        for (x, y) in [(80.0, 80.0), (kx, ky), (2.0, 2.0)] {
            p.stroke_at(x, y);
        }
        p.set_layer(PaintTarget::Terrain);
        p.set_brush(7, 1.0, 1.0, 0.0, false, false);
        p.stroke_at(80.0, 80.0);
        p.commit_all(n);
        let at = |x: usize, y: usize| y * w + x;
        let (kxi, kyi) = (kx as usize, ky as usize);
        let biome = p.layer_cells(PaintTarget::Biome).unwrap();
        assert_eq!([biome[at(80, 80)], biome[at(kxi, kyi)], biome[at(2, 2)]], [3, 3, 3], "fixture: all three dabs painted");
        let epoch_before = p.epoch();

        let fp = e.footprint();
        assert!(fp[at(80, 80)], "the tap cell is weighted");
        assert!(!fp[at(kxi, kyi)], "the bbox corner is NOT weighted -- the footprint is not the box");
        let cleared = p.clear_cells_under(n, &fp);

        assert_eq!(cleared, [5, 5, 0], "one 5-cell dab cleared from each painted layer; splat never painted");
        let biome = p.layer_cells(PaintTarget::Biome).unwrap();
        let terrain = p.layer_cells(PaintTarget::Terrain).unwrap();
        assert_eq!(biome[at(80, 80)], 0, "biome paint under the stamp is cleared");
        assert_eq!(terrain[at(80, 80)], 0, "terrain paint under the stamp is cleared");
        assert_eq!(biome[at(kxi, kyi)], 3, "paint inside the bbox but outside the footprint is kept");
        assert_eq!(biome[at(2, 2)], 3, "paint outside the stamp is kept");
        assert!(p.layer_cells(PaintTarget::Splat).is_none(), "an unpainted layer stays unallocated");
        assert_eq!(p.epoch(), epoch_before + 1, "a clear that changed cells moves the epoch");

        // A second clear over the same footprint finds nothing and leaves the epoch.
        assert_eq!(p.clear_cells_under(n, &fp), [0, 0, 0]);
        assert_eq!(p.epoch(), epoch_before + 1);
    }

    /// Protects: a hidden stamp being skipped by the commit, so it covers nothing.
    #[test]
    fn a_hidden_stamp_contributes_no_footprint() {
        let mut e = SculptEditor::new(64, 64, None, None, 7);
        let i = e.draft.push(SculptStamp::new(Feature::Mountains, 7, vec![cartalith_terrain::sculpt::Point::new(32.0, 32.0)], 0.5));
        assert!(e.footprint()[32 * 64 + 32]);
        e.draft.set_hidden(i, true);
        assert_eq!(e.footprint().iter().filter(|&&f| f).count(), 0);
    }

    /// Protects: `commit` emptying the draft and deselecting, so no selection index
    /// outlives the stamps it named.
    #[test]
    fn commit_clears_the_draft_and_the_selection() {
        let mut e = SculptEditor::new(8, 8, None, None, 7);
        let stamp = SculptStamp::new(Feature::Mountains, 7, vec![cartalith_terrain::sculpt::Point::new(2.0, 2.0)], 0.5);
        e.selection.replace(e.draft.push(stamp));
        let mut field = vec![0.2f32; 64];
        e.commit(&mut field, 0.5, "test");
        assert!(e.draft.is_empty());
        assert_eq!(e.selected(), None);
    }

    // ---- the selection set (step one of the selection-sets ruling) ----

    /// Test fixture: an 8 x 8 editor holding `n` Mountains stamps at x = 0..n, y = 2,
    /// with nothing selected. The stamps only need distinct draft indices; their
    /// geometry is never rendered.
    fn editor_with_stamps(n: usize) -> SculptEditor {
        let mut e = SculptEditor::new(8, 8, None, None, 7);
        for k in 0..n {
            let stamp = SculptStamp::new(Feature::Mountains, 7, vec![Point::new(k as f64, 2.0)], 0.5);
            e.draft.push(stamp);
        }
        e
    }

    /// Protects: deleting the selected stamp leaves no selection (the rule
    /// `sculpt_delete_stamp` always had).
    #[test]
    fn delete_stamp_clears_a_selection_on_the_removed_stamp() {
        // The rule `sculpt_delete_stamp` always had, unchanged.
        let mut e = editor_with_stamps(3);
        e.selection.replace(1);
        assert!(e.delete_stamp(1));
        assert_eq!(e.selected(), None);
        assert_eq!(e.draft.len(), 2);
    }

    /// Protects: a selection above the deleted index following its stamp down one
    /// slot, instead of silently naming the stamp that was renumbered into its place.
    #[test]
    fn delete_stamp_shifts_a_later_selection_down_instead_of_renaming_it() {
        // The hole the equal-case-only guard left: `PassBuffer::remove`
        // renumbers, so a selection at 2 with stamp 0 deleted used to keep
        // reporting 2 -- which by then was the stamp that had been at 3.
        let mut e = editor_with_stamps(4);
        e.selection.replace(2);
        assert!(e.delete_stamp(0));
        assert_eq!(e.selected(), Some(1), "the same logical stamp, one index down");
        assert_eq!(e.draft.len(), 3);
    }

    /// Protects: a selection below the deleted index staying put.
    #[test]
    fn delete_stamp_leaves_an_earlier_selection_alone() {
        let mut e = editor_with_stamps(4);
        e.selection.replace(1);
        assert!(e.delete_stamp(3));
        assert_eq!(e.selected(), Some(1));
    }

    /// Protects: an out-of-range delete returning `false` and leaving both the
    /// draft length and the selection untouched.
    #[test]
    fn delete_stamp_rejects_an_out_of_range_index_without_touching_anything() {
        let mut e = editor_with_stamps(2);
        e.selection.replace(1);
        assert!(!e.delete_stamp(9));
        assert_eq!(e.draft.len(), 2);
        assert_eq!(e.selected(), Some(1));
    }

    /// Protects: every member of a multi-selection shifting down together on a
    /// delete below them, with the primary still the last-added member.
    #[test]
    fn a_multi_selection_of_stamps_survives_a_delete_below_it() {
        let mut e = editor_with_stamps(5);
        e.selection.set_from([1, 3, 4], 5);
        assert!(e.delete_stamp(0));
        assert_eq!(e.selection.sorted(), vec![0, 2, 3]);
        assert_eq!(e.selected(), Some(3), "the primary is still the last-added member");
    }

    /// Protects: select-all followed by a delete keeping every survivor selected at
    /// its renumbered index, and dropping only the deleted one.
    #[test]
    fn select_all_then_delete_leaves_every_survivor_selected() {
        let mut e = editor_with_stamps(3);
        e.selection.select_all(3);
        assert_eq!(e.selection.sorted(), vec![0, 1, 2]);
        assert!(e.delete_stamp(1));
        assert_eq!(e.selection.sorted(), vec![0, 1], "2 became 1; the deleted one is gone");
    }

    // ---- falloff (a port addition; see `sculpt::Falloff`) ----

    /// Protects: every `Falloff` shape surviving the ordinal encoding through
    /// `set_global`/`get_global` as `Applied`.
    #[test]
    fn falloff_round_trips_through_set_global_at_every_shape() {
        for f in Falloff::ALL {
            let mut g = SculptGlobals::default();
            assert_eq!(
                set_global(&mut g, "falloff", f64::from(f.index())),
                Outcome::Applied,
                "{}",
                f.key()
            );
            assert_eq!(g.falloff, f);
            assert_eq!(get_global(&g, "falloff"), Some(f64::from(f.index())));
        }
    }

    /// Protects: the two halves of the ordinal encoding: a fractional index rounds
    /// (a shell that sends `2.0000001` back off its own control must not
    /// land on `Sharp`'s neighbour), and an out-of-range one clamps to a
    /// real shape rather than being silently dropped.
    #[test]
    fn a_fractional_or_out_of_range_falloff_index_lands_on_a_real_shape() {
        let mut g = SculptGlobals::default();
        assert_eq!(set_global(&mut g, "falloff", 1.4), Outcome::Clamped);
        assert_eq!(g.falloff, Falloff::Linear);
        assert_eq!(set_global(&mut g, "falloff", 2.6), Outcome::Clamped);
        assert_eq!(g.falloff, Falloff::Constant);
        assert_eq!(set_global(&mut g, "falloff", 99.0), Outcome::Clamped);
        assert_eq!(g.falloff, Falloff::Constant, "clamped to the last shape, not reset");
        assert_eq!(set_global(&mut g, "falloff", -3.0), Outcome::Clamped);
        assert_eq!(g.falloff, Falloff::Smooth);
    }

    /// Protects: `enum_options` naming every shape the ordinal range admits, or a
    /// shell's dropdown has an index a user can reach and cannot pick.
    #[test]
    fn the_falloff_option_labels_cover_the_whole_ordinal_range() {
        let opts = enum_options("falloff").expect("falloff is an enum control");
        let &(_, _, min, max, step) = GLOBAL_RANGES
            .iter()
            .find(|(k, ..)| *k == "falloff")
            .expect("falloff has a range row");
        assert_eq!(min, 0.0);
        assert_eq!(step, 1.0);
        assert_eq!(opts.len(), (max as usize) + 1);
        for (i, label) in opts.iter().enumerate() {
            assert_eq!(*label, Falloff::from_index(i as u32).label());
        }
        assert!(enum_options("hardness").is_none(), "a quantity is not an enum");
    }

    // ---- grid snap ----

    /// Protects: `snap_point`'s plain `f64::round` onto the lattice (negatives
    /// included) and its pass-through for a non-positive or non-finite step -- never
    /// a NaN or a collapse onto the origin.
    #[test]
    fn snap_point_rounds_onto_the_lattice_and_leaves_a_zero_step_alone() {
        assert_eq!(snap_point(Point::new(10.4, 31.6), 1.0), Point::new(10.0, 32.0));
        assert_eq!(snap_point(Point::new(10.4, 31.6), 4.0), Point::new(12.0, 32.0));
        assert_eq!(snap_point(Point::new(-3.2, -5.9), 2.0), Point::new(-4.0, -6.0));
        // Not a lattice: the point comes back untouched rather than turning
        // into a NaN or collapsing onto the origin.
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(snap_point(Point::new(10.4, 31.6), bad), Point::new(10.4, 31.6), "step {bad}");
        }
    }

    /// Protects: `set_grid_snap` accepting only the `GRID_SNAP_STEPS` ladder, turning
    /// snapping off for anything else (0, 3.7, negative, NaN), and returning what is
    /// actually in effect.
    #[test]
    fn set_grid_snap_accepts_only_the_ladder_and_reports_what_took_effect() {
        let mut e = SculptEditor::new(8, 8, None, None, 7);
        assert_eq!(e.grid_snap, None, "snapping is off until it is asked for");
        for &step in GRID_SNAP_STEPS {
            assert_eq!(e.set_grid_snap(step), Some(step));
            assert_eq!(e.snapped(Point::new(5.6, 5.6)), snap_point(Point::new(5.6, 5.6), step));
        }
        for off in [0.0, 3.7, -2.0, f64::NAN] {
            assert_eq!(e.set_grid_snap(off), None, "step {off}");
            assert_eq!(e.snapped(Point::new(5.6, 5.6)), Point::new(5.6, 5.6));
        }
    }

    // ---- ET-D3: stroke pressure, symmetry, one-undo-step ----

    /// Grid edge of the ET-D3 fixtures. **Judgement**: even (so the lattice
    /// centre `31.5` is a half-integer and mirrors are cell-for-cell) and large
    /// enough for a 10-cell brush with room to spare.
    const N: usize = 64;

    /// A [`N`] x [`N`] editor armed with Freehand Raise (amount 0.1, brush 10,
    /// `edge_noise` 0): a noise-free feature, so a mirrored stamp's height
    /// delta is a pure function of distance to the stroke and a mirror
    /// comparison cannot be defeated by position-keyed noise. Seed 7.
    fn raise_editor() -> SculptEditor {
        let mut e = SculptEditor::new(N, N, None, None, 7);
        e.feature = Feature::Freehand;
        e.params = FeatureParams::Freehand {
            amount: 0.1,
            sub_mode: cartalith_terrain::sculpt::FreehandMode::Raise,
        };
        e.globals.brush_size = 10.0;
        e.globals.edge_noise = 0.0;
        e
    }

    /// The fixture stroke: three points in the upper-left quadrant, so no mirror
    /// of it coincides with it, plus its pressures.
    const STROKE: [(f64, f64); 3] = [(10.0, 20.0), (15.0, 24.0), (20.0, 40.0)];
    /// Pressure for [`STROKE`]: values exact in `f32`, so a literal compare is fair.
    const PRESS: [f32; 3] = [0.25, 0.5, 0.75];

    /// Feeds [`STROKE`] with [`PRESS`] into `e`.
    fn draw(e: &mut SculptEditor) {
        for (&(x, y), &p) in STROKE.iter().zip(PRESS.iter()) {
            e.add_point(Point::new(x, y), Some(p));
        }
    }

    /// Commits `e`'s draft onto a flat 0.3 field and returns it.
    fn baked(e: &mut SculptEditor) -> Vec<f32> {
        let mut f = vec![0.3f32; N * N];
        e.commit(&mut f, 0.5, "et-d3 test");
        f
    }

    /// Protects: a plain stroke -- no pressure, no symmetry -- ending as exactly
    /// the one stamp it made before ET-D3 (the seed, points, globals, params and
    /// sea level it was captured with, `pressure: None`), selected, with the
    /// stroke state cleared. This is the "old callers unchanged" half of ET-D3.
    #[test]
    fn a_plain_stroke_ends_as_exactly_the_pre_et_d3_stamp() {
        let mut e = raise_editor();
        for &(x, y) in &STROKE {
            e.add_point(Point::new(x, y), None);
        }
        let end = e.end_stroke(0.5).expect("a stroke with points ends");
        assert_eq!(end, StrokeEnd { first: 0, count: 1 });
        assert_eq!(e.draft.len(), 1);
        let want = SculptStamp {
            seed: 7,
            points: STROKE.iter().map(|&(x, y)| Point::new(x, y)).collect(),
            globals: e.globals,
            params: e.params,
            sea_level: 0.5,
            pressure: None,
        };
        assert_eq!(e.draft.entries()[0].stamp, want);
        assert_eq!(e.selected(), Some(0));
        assert!(e.points.is_empty() && e.pressure.is_empty(), "the stroke state is consumed");
        assert_eq!(e.end_stroke(0.5), None, "a second end finds no stroke");
    }

    /// Protects: the all-or-nothing pressure rule and its sanitising: pressure
    /// rides onto the stamp only when EVERY point has a reading (one `None`, or a
    /// non-finite reading, makes the whole stroke pressure-less -- never a filled
    /// gap), finite readings clamp to `[0, 1]`, and a non-finite x/y drops the
    /// point from both vectors so they stay parallel.
    #[test]
    fn pressure_is_kept_only_when_every_point_has_one() {
        // All present.
        let mut e = raise_editor();
        draw(&mut e);
        e.end_stroke(0.5).unwrap();
        assert_eq!(e.draft.entries()[0].stamp.pressure, Some(vec![0.25, 0.5, 0.75]));

        // One missing in the middle: the whole stroke is pressure-less.
        let mut e = raise_editor();
        e.add_point(Point::new(10.0, 20.0), Some(0.25));
        e.add_point(Point::new(15.0, 24.0), None);
        e.add_point(Point::new(20.0, 40.0), Some(0.75));
        e.end_stroke(0.5).unwrap();
        assert_eq!(e.draft.entries()[0].stamp.pressure, None, "a gap is not filled with a plausible value");

        // A non-finite reading is absent; an overshoot clamps; a NaN position is dropped whole.
        let mut e = raise_editor();
        e.add_point(Point::new(10.0, 20.0), Some(f32::NAN));
        assert_eq!(e.pressure, vec![None], "NaN pressure is stored as absent");
        e.cancel_stroke();
        e.add_point(Point::new(10.0, 20.0), Some(1.7));
        e.add_point(Point::new(f64::NAN, 24.0), Some(0.5));
        e.add_point(Point::new(20.0, 40.0), Some(-3.0));
        assert_eq!((e.points.len(), e.pressure.len()), (2, 2), "the NaN point left both vectors alone");
        e.end_stroke(0.5).unwrap();
        assert_eq!(e.draft.entries()[0].stamp.pressure, Some(vec![1.0, 0.0]), "clamped to [0, 1]");
    }

    /// Protects: a vertical mirror pushing TWO stamps -- the source untouched and
    /// the mirror's points the lattice reflection `x -> 63 - x` (to the engine's
    /// own 1e-12 claim; asserted at 1e-9) -- with seeds `7` and `7 + 1` (the
    /// documented `seed + k`), the SAME pressure vector on both, and the source
    /// selected. Literals: `2 x 31.5 - 10 = 53`, `48`, `43`.
    #[test]
    fn a_vertical_mirror_pushes_the_lattice_reflection_with_seed_plus_k() {
        let mut e = raise_editor();
        e.begin_stroke(StrokeSymmetry { mode: Symmetry::Vertical, ..StrokeSymmetry::default() }).unwrap();
        draw(&mut e);
        let end = e.end_stroke(0.5).unwrap();
        assert_eq!(end, StrokeEnd { first: 0, count: 2 });
        let (src, mir) = (&e.draft.entries()[0].stamp, &e.draft.entries()[1].stamp);
        assert_eq!(src.points, STROKE.iter().map(|&(x, y)| Point::new(x, y)).collect::<Vec<_>>(), "copy 0 is untouched");
        for (m, (want_x, want_y)) in mir.points.iter().zip([(53.0, 20.0), (48.0, 24.0), (43.0, 40.0)]) {
            assert!((m.x - want_x).abs() < 1e-9 && (m.y - want_y).abs() < 1e-9, "{m:?} vs ({want_x}, {want_y})");
        }
        assert_eq!((src.seed, mir.seed), (7, 8));
        assert_eq!(src.pressure, Some(vec![0.25, 0.5, 0.75]));
        assert_eq!(mir.pressure, src.pressure, "a reflection keeps pressure");
        assert_eq!(e.selected(), Some(0), "the source stamp is the selected one");
    }

    /// Protects: the scope's acceptance "a mirror stroke's committed height deltas
    /// are mirror images to 1e-6" on a SQUARE grid with the default centre axis,
    /// for every mirror mode: vertical `f(x, y) = f(63 - x, y)`, horizontal
    /// `f(x, y) = f(x, 63 - y)`, dual both. The strokes carry a pressure ramp, so
    /// a mirror that dropped or re-derived pressure would break symmetry. Positive
    /// controls: the field really changed, and the same stroke WITHOUT symmetry is
    /// visibly asymmetric (so the assertion could fail).
    #[test]
    fn mirrored_strokes_commit_height_fields_that_are_exact_mirrors() {
        let m = N - 1;
        let worst = |f: &[f32], flip_x: bool, flip_y: bool| -> f64 {
            let mut w = 0.0f64;
            for y in 0..N {
                for x in 0..N {
                    let (mx, my) = (if flip_x { m - x } else { x }, if flip_y { m - y } else { y });
                    w = w.max((f64::from(f[y * N + x]) - f64::from(f[my * N + mx])).abs());
                }
            }
            w
        };
        // The control: no symmetry, one stamp.
        let mut plain = raise_editor();
        draw(&mut plain);
        plain.end_stroke(0.5).unwrap();
        let f_plain = baked(&mut plain);
        assert!(worst(&f_plain, true, false) > 0.05, "positive control: a lone stroke is not symmetric");
        assert!(f_plain.iter().any(|&v| (v - 0.3).abs() > 0.05), "positive control: the stroke raised terrain");

        for (mode, copies, fx, fy) in [
            (Symmetry::Vertical, 2, true, false),
            (Symmetry::Horizontal, 2, false, true),
            (Symmetry::Dual, 4, true, true),
        ] {
            let mut e = raise_editor();
            e.begin_stroke(StrokeSymmetry { mode, ..StrokeSymmetry::default() }).unwrap();
            draw(&mut e);
            assert_eq!(e.end_stroke(0.5).unwrap().count, copies, "{mode:?}");
            let f = baked(&mut e);
            assert!(worst(&f, fx, fy) < 1e-6, "{mode:?}: worst mirror error {}", worst(&f, fx, fy));
            if mode == Symmetry::Dual {
                assert!(worst(&f, true, true) < 1e-6 && worst(&f, true, false) < 1e-6, "dual is symmetric in both axes");
            }
        }
    }

    /// Protects: the copy counts of every symmetry mode (literals: none 1,
    /// vertical 2, horizontal 2, dual 4, radial N exactly N), with the radial
    /// copy `k` seeded `seed + k`.
    #[test]
    fn each_symmetry_mode_pushes_its_documented_number_of_stamps() {
        for (mode, want) in [
            (Symmetry::None, 1usize),
            (Symmetry::Vertical, 2),
            (Symmetry::Horizontal, 2),
            (Symmetry::Dual, 4),
            (Symmetry::Radial(1), 1),
            (Symmetry::Radial(3), 3),
            (Symmetry::Radial(7), 7),
        ] {
            let mut e = raise_editor();
            e.begin_stroke(StrokeSymmetry { mode, ..StrokeSymmetry::default() }).unwrap();
            draw(&mut e);
            let end = e.end_stroke(0.5).unwrap();
            assert_eq!((end.count, e.draft.len()), (want, want), "{mode:?}");
            let seeds: Vec<u32> = e.draft.entries().iter().map(|x| x.stamp.seed).collect();
            assert_eq!(seeds, (7..7 + want as u32).collect::<Vec<_>>(), "{mode:?}: seed + k");
        }
    }

    /// Protects: a whole symmetric stroke being ONE undo step (the documented
    /// departure from the scope's "undo sees N stamps"): one `undo` empties a
    /// 4-stamp stroke, one `redo` brings all four back. Positive control: two
    /// separate plain strokes are two steps (one undo leaves one stamp), so the
    /// grouping is what made the difference.
    #[test]
    fn a_symmetric_stroke_is_one_undo_step() {
        let mut e = raise_editor();
        e.begin_stroke(StrokeSymmetry { mode: Symmetry::Dual, ..StrokeSymmetry::default() }).unwrap();
        draw(&mut e);
        e.end_stroke(0.5).unwrap();
        assert_eq!(e.draft.len(), 4);
        assert!(e.draft.undo());
        assert_eq!(e.draft.len(), 0, "one undo removes the whole symmetric stroke");
        assert!(e.draft.redo());
        assert_eq!(e.draft.len(), 4, "one redo restores all of it");

        let mut two = raise_editor();
        for _ in 0..2 {
            draw(&mut two);
            two.end_stroke(0.5).unwrap();
        }
        assert!(two.draft.undo());
        assert_eq!(two.draft.len(), 1, "positive control: separate strokes are separate steps");
    }

    /// Protects: a refused symmetry leaving the stroke in progress alone -- a bad
    /// radial count or a non-finite centre is `Err`, and the points, pressure and
    /// symmetry snapshot already captured are exactly what they were (a refusal
    /// must not turn a symmetric stroke into a plain one, nor drop it).
    #[test]
    fn a_refused_symmetry_changes_nothing() {
        let mut e = raise_editor();
        e.begin_stroke(StrokeSymmetry { mode: Symmetry::Vertical, ..StrokeSymmetry::default() }).unwrap();
        e.add_point(Point::new(10.0, 20.0), Some(0.5));
        for bad in [
            StrokeSymmetry { mode: Symmetry::Radial(0), ..StrokeSymmetry::default() },
            StrokeSymmetry { mode: Symmetry::Radial(65), ..StrokeSymmetry::default() },
            StrokeSymmetry { mode: Symmetry::Vertical, centre: Some((f64::NAN, 1.0)), angle: 0.0 },
            StrokeSymmetry { mode: Symmetry::Vertical, centre: None, angle: f64::INFINITY },
        ] {
            assert!(e.begin_stroke(bad).is_err(), "{bad:?} must be refused");
            assert_eq!(e.points.len(), 1, "the stroke in progress survives a refused begin");
            assert_eq!(e.pressure, vec![Some(0.5)]);
            assert_eq!(e.stroke_symmetry.mode, Symmetry::Vertical, "the snapshot is untouched");
        }
        e.cancel_stroke();
        assert!(e.points.is_empty() && e.pressure.is_empty());
        assert_eq!(e.stroke_symmetry, StrokeSymmetry::default(), "cancel resets the snapshot");
    }

    /// Protects: River inheriting ET-D3 (the scope's "pressure deepens or shallows
    /// the carved bed through `k`; symmetry pushes mirrors"). On a flat 0.6 field a
    /// River stamp of uniform pressure 0.5 lowers the centreline by exactly half
    /// what the unpressured stamp does (River is a `Set`-mode feature, linear in
    /// `k`: ratio 0.5), a vertical mirror carves its own mirrored bed to the same
    /// depth, and the full commit (the River water hook included) runs over the
    /// mirrored, pressured draft and locks channel cells.
    #[test]
    fn river_inherits_pressure_and_symmetry() {
        let stroke: Vec<(f64, f64)> = (0..=40).map(|i| (12.0 + i as f64, 20.0)).collect();
        let river = |sym: Symmetry, pressure: Option<f32>| {
            let mut e = SculptEditor::new(N, N, None, None, 3);
            e.feature = Feature::River;
            let mut p = Feature::River.default_params();
            // No meander and no branch noise: both are position/sign dependent
            // (`sd` flips under reflection, the noise is keyed to position), so a
            // mirror comparison is only exact without them.
            if let FeatureParams::River { river_meander, branch_noise, .. } = &mut p {
                *river_meander = 0.0;
                *branch_noise = 0.0;
            }
            e.params = p;
            e.globals.edge_noise = 0.0;
            e.begin_stroke(StrokeSymmetry { mode: sym, ..StrokeSymmetry::default() }).unwrap();
            for &(x, y) in &stroke {
                e.add_point(Point::new(x, y), pressure);
            }
            e.end_stroke(0.2).unwrap();
            e
        };
        // Stamp `i` alone over a flat 0.6 field, read at `(x, y)`: stamps compose
        // order-dependently in `Set` mode, so a mirror is compared stamp by stamp.
        let bed_of = |e: &SculptEditor, i: usize, x: usize, y: usize| -> f64 {
            let mut f = vec![0.6f32; N * N];
            e.draft.entries()[i].stamp.apply_into(&mut f, None, N, N, false);
            f64::from(f[y * N + x])
        };
        let bed = |e: &SculptEditor, x: usize, y: usize| bed_of(e, 0, x, y);
        let none = river(Symmetry::None, None);
        let half = river(Symmetry::None, Some(0.5));
        let (drop0, drop_half) = (0.6 - bed(&none, 32, 20), 0.6 - bed(&half, 32, 20));
        assert!(drop0 > 0.01, "positive control: a river carves the centreline ({drop0})");
        assert!((drop_half / drop0 - 0.5).abs() < 1e-4, "pressure 0.5 halves the bed: ratio {}", drop_half / drop0);

        let mirrored = river(Symmetry::Vertical, Some(0.5));
        assert_eq!(mirrored.draft.len(), 2);
        // Source centreline cell (32, 20) <-> mirror cell (63 - 32, 20) = (31, 20).
        let (a, b) = (bed_of(&mirrored, 0, 32, 20), bed_of(&mirrored, 1, 31, 20));
        assert!((a - b).abs() < 1e-6 && 0.6 - a > 0.01, "mirror bed {b} vs source bed {a}");

        let mut e = river(Symmetry::Vertical, Some(0.5));
        let mut f = vec![0.6f32; N * N];
        let summary = e.commit(&mut f, 0.2, "river");
        assert_eq!(summary.rivers_carved, 2, "both the source and its mirror ran the river hook");
        assert!(summary.cells_locked > 0, "the hook locked channel cells");
    }
}
