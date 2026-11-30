//! Categorical override painting — `UNIFIED_TOOL_PLAN.md` milestone C's
//! Biome-paint half.
//!
//! A direct port of the reference HTML engine's Cartography paint brush
//! (`reference/Cartalith Gen1 v2.10.html`, `_paintAt`/`getPaintLayer`/
//! `_paintSampleAt`, lines 4754-4795, plus the sparse persistence at
//! ~26230). The reference's own header states the contract exactly:
//!
//! > `paintBiome`/`paintSplat`/`paintTerrain` are lazily-allocated
//! > `Uint8Array(GW*GH)`, like `civTerritory`: **0 = unpainted** (render
//! > falls through to the existing procedural pipeline), else a **1-based
//! > index** into `CART_BIOMES` / `SPLAT_PAINT_SLOTS` / `CART_TERRAINS`
//! > respectively.
//!
//! ## Why this is in `cartalith-spatial` and not a domain crate
//!
//! Milestone A's split was: generic machinery here, pipeline knowledge in
//! `cartalith-engine`, subsystem-domain math in the owning subsystem crate.
//! A hard-edged categorical disc over a `u8` grid, gated by a caller-supplied
//! exclusion mask, is generic machinery with no Cartalith semantics in it at
//! all — this module never learns what a biome is, only that `0` means
//! "unpainted" and that the caller may veto cells. That is the same
//! caller-defined-semantics precedent [`crate::DirtyTracker`]'s reason string
//! already set, and [`crate::pass`]'s own module doc anticipated this exact
//! type: *"a biome-paint disc, a territory-paint disc, and a 13-feature
//! landform stamp can all implement it"*.
//!
//! The palettes themselves (`CART_BIOMES`, `CART_TERRAINS`) stay where they
//! were ported, in `cartalith-civ`; a caller supplies indices into them.
//!
//! ## Two things reading the reference corrected
//!
//! 1. **There are three paint layers, not one.** `UNIFIED_TOOL_PLAN.md`
//!    describes only `paintBiome`. The reference ships biome, *splat* (asset-
//!    pack ground textures) and *terrain* (`CART_TERRAINS`, the "surface
//!    underfoot" palette) as three peer arrays through one brush, switched by
//!    `_paintLayer`. They differ only in which palette the value indexes, so
//!    one [`PaintStamp`] type serves all three and the caller owns which
//!    array it is applied to.
//! 2. **The read-time merge is not one thing.** See [`PaintLayer::merge_over`].

use std::sync::Arc;

use crate::pass::Stamp;
use crate::Region;

/// One circular paint dab — the reference's `_paintAt` (line 4783), re-shaped
/// as a [`Stamp`] so a paint stroke gets milestone A's draft/commit/discard
/// and draft-scoped undo for free.
///
/// **Categorical data has no half-painted state**, which is the reference's
/// own stated reason (verbatim: *"unlike `sculpt()`/`brushHeight` there's no
/// soft falloff here"*) for shipping a hard disc rather than the smoothstep
/// coverage every [`crate::pass::Stamp`] in `cartalith-terrain`'s sculpt
/// registry uses. **That reasoning is still correct, and this port has not
/// touched it**: no palette index is ever blended with another; every
/// painted cell still carries exactly one clean index, always. What this
/// port adds (`DECISIONS.md` §7k, owner ruling 2026-08-31,
/// `LARGE_ITEM_RULINGS.md` — the highest-severity row in
/// `UNWIRED_FUNCTIONS.md`, bound rather than deleted) is falloff at the
/// disc's own *edge* — which cells get touched at all — never at its
/// *interior* — what value a touched cell receives. See
/// [`PaintStamp::with_falloff`] for the mechanism.
///
/// **Two divergences from the reference, both disclosed, and this is the
/// complete list:**
///
/// 1. `_paintAt` writes the override array *immediately*, with no draft
///    stage — the reference has no pass buffer for paint at all. Routing it
///    through [`crate::PassBuffer`] is this port's addition, per
///    `UNIFIED_TOOL_PLAN.md`'s shared editing model, and it is purely
///    additive: committing a buffer of `PaintStamp`s in stack order
///    produces exactly what the same sequence of `_paintAt` calls would.
/// 2. The edge falloff itself. The reference has no falloff of any kind for
///    this brush, hard or soft. A stamp built through [`PaintStamp::new`]/
///    [`PaintStamp::ungated`] and never handed to [`PaintStamp::
///    with_falloff`] is the historical hard disc, bit-for-bit — this is a
///    strict superset of the old behaviour, not a replacement for it, and
///    every pre-existing golden/regression test for the hard-disc case
///    (this crate's own, `cartalith-civ`'s territory brush, which does not
///    use falloff at all, and `cartalith-godot`'s) keeps passing unchanged.
#[derive(Debug, Clone, PartialEq)]
pub struct PaintStamp {
    /// Disc centre in grid cells. Signed because a stroke legitimately runs
    /// off the edge of the map; [`PaintStamp::bounds`] clips.
    pub cx: i64,
    pub cy: i64,
    /// Radius in cells (`_paintRadius`, reference default 6). The gate is
    /// `hypot(dx, dy) > R` — **inclusive** at exactly `R`.
    ///
    /// One divergence, in a case the reference cannot reach: `_paintAt`
    /// iterates `for(let dy=-R; dy<=R; dy++)`, so a *fractional* `R` would
    /// step in fractional offsets and index the array at fractional
    /// positions — garbage. It never happens there because `_paintRadius`
    /// comes from an integer-step slider. Here the loop bound is
    /// `radius.floor()` while the distance test keeps the raw `radius`, so a
    /// fractional value degrades sensibly instead. For every integer radius,
    /// which is every radius the reference can produce, the two are
    /// identical.
    ///
    /// The distance test itself uses [`js_hypot`], not `f64::hypot` — see
    /// that function for the measured rim-cell divergence this fixes.
    pub radius: f64,
    /// The 1-based palette index to write, or `0` to erase (`_paintErase`).
    pub value: u8,
    /// Cells where `mask[i] != 0` are skipped.
    ///
    /// In Cartography this is the water-body classification, and the gate is
    /// **hard, not a toggle**: the reference's own comment is explicit that
    /// `wb[i] !== 0` *"excludes BOTH ocean(1) and lake(2), never a bare
    /// `field[i] < sea` check, which misses above-sea-level lakes"*. Callers
    /// painting Cartography layers must pass it.
    ///
    /// `None` means "no gate". That is **not** a reference behaviour — the
    /// reference always gates. It exists because `UI_SHELL_DESIGN.md`'s tool
    /// options bar shows a *"respect water mask"* switch that the reference
    /// has no equivalent for (milestone B recorded the same mockup-vs-
    /// reference gap for Freehand raise/lower). Leaving the gate optional
    /// makes that switch buildable later without a redesign, flagged as a
    /// **new affordance** rather than parity (`DECISIONS.md` §7d).
    ///
    /// `Arc` so every dab in one stroke shares one classification array.
    pub mask: Option<Arc<[u8]>>,

    /// Falloff inputs for [`PaintStamp::apply`]'s own edge band,
    /// `0.0..=1.0` each — the `DCC_SHELL_SPEC.md` §4.5.2 `Hardness`/
    /// `Softness` sliders, verbatim and uncombined. **Not reference
    /// values** — there is nothing in the reference to port here; see this
    /// type's own doc. Set through [`PaintStamp::with_falloff`], never
    /// directly: [`PaintStamp::new`]/[`PaintStamp::ungated`] default both
    /// to the pair that keeps this a hard disc (`hardness: 1.0, softness:
    /// 0.0`), so every existing caller — including `cartalith-civ`'s
    /// territory brush, which this falloff was never meant to reach — is
    /// unaffected by these fields' existence unless it explicitly opts in.
    ///
    /// The two combine into one *softening* amount at read time
    /// (`PaintStamp::feather_width`): `((1.0 - hardness) +
    /// softness).clamp(0.0, 1.0)`. Moving either slider away from "fully
    /// hard" (`hardness = 1`, `softness = 0`) softens the edge a little —
    /// both push the same needle the same way, the plain-English meaning of
    /// both words, rather than one being forced into the other's exact
    /// inverse.
    pub hardness: f64,
    pub softness: f64,
    /// The shape of the edge band's pass-probability ramp (ET-D2,
    /// `EDITING_TOOLS_SCOPE.md`). [`EdgeShape::Linear`] is today's ramp and the
    /// construction default, so a stamp that never calls
    /// [`PaintStamp::with_edge_shape`] is bit-identical to the pre-ET-D2 one.
    /// Has no effect when the band is zero-width (`feather_width() == 0.0`).
    pub shape: EdgeShape,
}

/// The shape of a [`PaintStamp`]'s soft-edge band: how the probability that a
/// band cell is painted falls from `1` at the band's inner edge to `0` at the
/// disc's rim (ET-D2, `EDITING_TOOLS_SCOPE.md`).
///
/// Modelled on the sculpt brush's `Falloff` (`cartalith-terrain`'s `sculpt.rs`),
/// re-declared here because this crate must not depend on `cartalith-terrain`
/// and the two are different quantities: that one is a *coverage weight*, this
/// one is a *pass probability* thresholded against `cell_dither`, so no
/// palette index is ever blended (`DECISIONS.md` section 7k is untouched).
///
/// **Never** change [`EdgeShape::Linear`]'s arm: it must return `t` itself, by
/// control flow and not by an algebraic identity, because that is what keeps
/// `golden_parity_paint` and the section 7k bit-identity test unmoved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EdgeShape {
    /// `t`: the original linear ramp, and the default.
    #[default]
    Linear,
    /// `smoothstep(t) = t^2 (3 - 2t)`: dense near the interior, thin at the rim.
    Smooth,
    /// `t^3`: the band thins out fast, so the ragged skirt is narrow and sparse.
    Sharp,
    /// `1` everywhere in the band: the band paints fully, which is the hard
    /// disc (the same picture the zero-width band gives), whatever the width.
    Constant,
}

impl EdgeShape {
    /// Every shape, in a stable order.
    pub const ALL: [EdgeShape; 4] = [EdgeShape::Linear, EdgeShape::Smooth, EdgeShape::Sharp, EdgeShape::Constant];

    /// The key a caller (the shell's options dictionary) names the shape by.
    pub fn key(self) -> &'static str {
        match self {
            EdgeShape::Linear => "linear",
            EdgeShape::Smooth => "smooth",
            EdgeShape::Sharp => "sharp",
            EdgeShape::Constant => "constant",
        }
    }

    /// The inverse of [`EdgeShape::key`]; `None` for an unknown key, so a
    /// mistyped key is refused instead of silently defaulting.
    pub fn from_key(key: &str) -> Option<EdgeShape> {
        EdgeShape::ALL.into_iter().find(|s| s.key() == key)
    }

    /// The pass probability for the ramp coordinate `t = (radius - dist) /
    /// width`, `0 <= t < 1` inside the band.
    fn weight(self, t: f64) -> f64 {
        match self {
            EdgeShape::Linear => t,
            EdgeShape::Smooth => t * t * (3.0 - 2.0 * t),
            EdgeShape::Sharp => t * t * t,
            EdgeShape::Constant => 1.0,
        }
    }
}

impl PaintStamp {
    /// Sets the shape of the edge band's pass-probability ramp (ET-D2). Only
    /// meaningful together with [`PaintStamp::with_falloff`] at a non-hard
    /// setting; at the hard default the band has no width and the shape is
    /// never read.
    pub fn with_edge_shape(mut self, shape: EdgeShape) -> Self {
        self.shape = shape;
        self
    }

    /// A gated dab — the Cartography default. `mask` is the water-body
    /// classification (`0` = land). Constructs with `hardness: 1.0,
    /// softness: 0.0` — the historical hard disc; see [`PaintStamp::
    /// with_falloff`] to opt into a soft edge.
    pub fn new(cx: i64, cy: i64, radius: f64, value: u8, mask: Arc<[u8]>) -> Self {
        Self { cx, cy, radius, value, mask: Some(mask), hardness: 1.0, softness: 0.0, shape: EdgeShape::Linear }
    }

    /// An ungated dab. See [`PaintStamp::mask`] — this is the new affordance,
    /// not the reference's behaviour. Constructs with `hardness: 1.0,
    /// softness: 0.0`, same as [`PaintStamp::new`].
    pub fn ungated(cx: i64, cy: i64, radius: f64, value: u8) -> Self {
        Self { cx, cy, radius, value, mask: None, hardness: 1.0, softness: 0.0, shape: EdgeShape::Linear }
    }

    /// True when this dab erases rather than paints.
    pub fn is_erase(&self) -> bool {
        self.value == 0
    }

    /// Opts this dab into a soft-edged falloff band at the outer rim of the
    /// disc — `DECISIONS.md` §7k, bound by the owner 2026-08-31
    /// (`LARGE_ITEM_RULINGS.md`) as a deliberate divergence from the
    /// reference, which has no falloff for this brush at all.
    ///
    /// `hardness`/`softness` are the two `DCC_SHELL_SPEC.md` §4.5.2 sliders,
    /// verbatim — not pre-combined by the caller. See [`PaintStamp::
    /// feather_width`] for how they turn into a band width, and this type's
    /// own doc for why never calling this method (or calling it with
    /// `hardness: 1.0, softness: 0.0`, [`PaintStamp::new`]/[`PaintStamp::
    /// ungated`]'s own construction default) is a documented, tested no-op:
    /// the historical hard disc, bit-for-bit.
    pub fn with_falloff(mut self, hardness: f64, softness: f64) -> Self {
        self.hardness = hardness;
        self.softness = softness;
        self
    }

    /// Width, in cells, of the probabilistic falloff band at the outer edge
    /// of the disc — `0.0` (the exact float, not merely small) means no
    /// band at all, and every cell inside `radius` paints unconditionally.
    ///
    /// [`PaintStamp::new`]/[`PaintStamp::ungated`] construct with
    /// `hardness: 1.0, softness: 0.0`: `(1.0 - 1.0) + 0.0` is `0.0` with no
    /// rounding (IEEE 754 subtraction of two equal finite operands is
    /// exact), so `softening` below is exactly `0.0`, and `0.0 * radius` is
    /// exactly `0.0` for any finite `radius` — every dab that never calls
    /// `with_falloff` gets a literal, not merely approximate, zero-width
    /// band, and [`PaintStamp::apply`] skips the falloff branch for it
    /// entirely rather than evaluating a probability that always comes out
    /// to 1.
    fn feather_width(&self) -> f64 {
        let softening = ((1.0 - self.hardness) + self.softness).clamp(0.0, 1.0);
        softening * self.radius
    }
}

/// Whether the cell at absolute grid position `(x, y)`, measured `dist`
/// cells from the stamp's own centre by the same [`js_hypot`] the disc's
/// own boundary test uses, survives a falloff band `width` cells wide at
/// the outer edge of a disc of the given `radius`.
///
/// The interior — everything closer than `radius - width` — always passes,
/// which is what keeps the disc's centre solid instead of fading it
/// uniformly; only the band itself is probabilistic. Inside the band the
/// pass probability ramps linearly from 1 (at the band's own inner edge) to
/// 0 (at `radius`, the disc's existing hard boundary), decided against
/// [`cell_dither`]: a deterministic hash of the cell's own absolute
/// position, not a per-frame random draw, so repainting the same spot with
/// the same brush settings keeps (or drops) exactly the same cells every
/// time. The brush stipples the map; it does not flicker.
fn passes_falloff(x: i64, y: i64, dist: f64, radius: f64, width: f64, shape: EdgeShape) -> bool {
    let inner = radius - width;
    if dist <= inner {
        return true;
    }
    let t = (radius - dist) / width;
    cell_dither(x, y) < shape.weight(t)
}

/// A fast, deterministic `[0, 1)` value from a cell's own absolute grid
/// position — the mottled edge's own source of "randomness".
///
/// **Not a port.** No reference brush falloff exists to match (this whole
/// mechanism is new engine work, `DECISIONS.md` §7k), so there is no JS
/// behaviour this needs to reproduce and none of `cartalith-rust-
/// conventions`' precision-matching rules govern it — only a good, stable
/// avalanche is required. This is MurmurHash3's 64-bit finalizer
/// (`fmix64`, public domain): small, well known, and already avalanches
/// well from one multiply-xor-shift-multiply-xor-shift-multiply-xor-shift
/// pass. `cartalith_noise::hash` next door does the equivalent job for
/// terrain noise, but pulling it into this crate would add a
/// `cartalith-spatial` → `cartalith-noise` dependency edge for one
/// comparison, and this crate's own module doc is explicit about staying
/// free of dependencies it does not need.
///
/// Salted with a fixed odd constant before the mix so the origin cell
/// `(0, 0)` — whose raw key is `0`, and `fmix64(0) == 0` — does not become
/// the one grid cell that always deterministically passes every falloff
/// test; every other cell already avalanches away from its own key without
/// help.
fn cell_dither(x: i64, y: i64) -> f64 {
    let key = ((x as u32 as u64) << 32) | (y as u32 as u64);
    let mut h = key ^ 0x9E37_79B9_7F4A_7C15;
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^= h >> 33;
    h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    h ^= h >> 33;
    (h >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
}

impl Stamp for PaintStamp {
    type Cell = u8;

    /// The `-r..=r` bounding box clamped to the grid, or a zero-area
    /// [`Region`] when the box does not overlap the grid at all (a disc
    /// entirely off-grid) or `radius` is negative.
    fn bounds(&self, width: usize, height: usize) -> Region {
        if width == 0 || height == 0 || self.radius < 0.0 {
            return Region::new(0, 0, 0, 0);
        }
        // The reference scans the full `-R..=R` box and rejects per cell;
        // the box is what this stamp can touch, so it is also the bounds.
        // `R` is used unrounded here (not `ceil`) precisely because the
        // per-cell test is `hypot > R`: a cell at integer offset `ceil(R)`
        // can never pass it.
        let r = self.radius.floor() as i64;
        let x0 = (self.cx - r).clamp(0, width as i64 - 1);
        let x1 = (self.cx + r).clamp(0, width as i64 - 1);
        let y0 = (self.cy - r).clamp(0, height as i64 - 1);
        let y1 = (self.cy + r).clamp(0, height as i64 - 1);
        // A disc entirely off-grid still clamps to a 1x1 box, so re-check
        // that the unclamped box actually overlapped the grid at all.
        if self.cx + r < 0
            || self.cx - r > width as i64 - 1
            || self.cy + r < 0
            || self.cy - r > height as i64 - 1
        {
            return Region::new(0, 0, 0, 0);
        }
        Region::new(
            x0 as usize,
            y0 as usize,
            (x1 - x0 + 1) as usize,
            (y1 - y0 + 1) as usize,
        )
    }

    /// Writes `value` into every cell inside the disc (subject to the
    /// falloff band and the mask gate), following `_paintAt`'s own gate
    /// order: bounds check, then `js_hypot` distance, then falloff, then
    /// mask.
    fn apply(&self, dst: &mut [u8], width: usize, height: usize) {
        if width == 0 || height == 0 {
            return;
        }
        let r = self.radius.floor() as i64;
        let feather = self.feather_width();
        for dy in -r..=r {
            for dx in -r..=r {
                let (x, y) = (self.cx + dx, self.cy + dy);
                if x < 0 || x >= width as i64 || y < 0 || y >= height as i64 {
                    continue;
                }
                // JS `Math.hypot(dx,dy) > R` -- the comparison, and so the
                // exact set of rim cells, is on the raw radius, and on V8's
                // `Math.hypot` rather than Rust's (see `js_hypot`).
                let dist = js_hypot(dx as f64, dy as f64);
                if dist > self.radius {
                    continue;
                }
                // `feather == 0.0` -- the exact float, not merely small --
                // is the construction default, and skips this branch
                // (including the `passes_falloff` call, so no hash is ever
                // computed) entirely: see `feather_width`'s own doc for why
                // that keeps this loop bit-for-bit identical to the
                // pre-falloff code for every caller that never opted in.
                if feather > 0.0 && !passes_falloff(x, y, dist, self.radius, feather, self.shape) {
                    continue;
                }
                let i = y as usize * width + x as usize;
                if let Some(m) = &self.mask
                    && m.get(i).is_some_and(|&v| v != 0)
                {
                    continue;
                }
                dst[i] = self.value;
            }
        }
    }
}

// V8's `Math.hypot`, from `cartalith-jsmath`. `_paintAt`'s brush gate is
// `if(Math.hypot(dx,dy)>R) continue`, and `JS_SEMANTICS_AUDIT.md` §2.1 found
// that `f64::hypot` skips a different set of rim cells: the two disagree on
// 1 398 of the 4 096 integer offsets in `[0,64)^2`, and an exhaustive scan of
// every integer radius `1..=512` finds 25 radii where a painted cell actually
// changes, the first at `R = 125` on the Pythagorean triple `(35, 120)`. The
// exhaustive tests below are this module's own and stay here.
use cartalith_jsmath::js_hypot;

/// One override grid: `0` = unpainted, else a 1-based palette index.
///
/// Lazily allocated, exactly like `getPaintLayer` — an unpainted layer costs
/// nothing, and a resolution change reallocates rather than serving the old
/// grid (the reference's own `arr.length !== GW*GH` guard, which its v0.148
/// comment records as a real bug fix).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PaintLayer {
    cells: Option<Vec<u8>>,
}

impl PaintLayer {
    /// An unallocated layer — no cell has ever been painted.
    pub const fn new() -> Self {
        Self { cells: None }
    }

    /// True when nothing has ever been painted (the array is unallocated).
    /// Note this stays `false` after every cell is erased back to `0` —
    /// same as the reference, whose array also survives being erased.
    pub fn is_unallocated(&self) -> bool {
        self.cells.is_none()
    }

    /// True when no cell currently carries an override.
    pub fn is_empty(&self) -> bool {
        self.cells.as_ref().is_none_or(|c| c.iter().all(|&v| v == 0))
    }

    /// The raw grid, or `None` if unallocated. `Some` slice may still be
    /// all-zero (see [`PaintLayer::is_empty`]).
    pub fn cells(&self) -> Option<&[u8]> {
        self.cells.as_deref()
    }

    /// `getPaintLayer` (line 4765): the grid, allocated on demand and
    /// reallocated if `len` no longer matches the field.
    pub fn cells_mut(&mut self, len: usize) -> &mut [u8] {
        match &self.cells {
            Some(c) if c.len() == len => {}
            _ => self.cells = Some(vec![0u8; len]),
        }
        self.cells.as_mut().expect("just allocated")
    }

    /// `paintBiome = null` (line 3353): *"hand-painted Cartography overrides
    /// don't survive a terrain rebuild"*.
    ///
    /// The reference only ever had one `generate()`, so "cleared on rebuild"
    /// was unambiguous there. This port also has *incremental* terrain edits
    /// (milestone B), and whether a Sculpt commit should clear the paint
    /// under it was a policy question with no reference answer until the
    /// owner ruled it (Ruling AS, 2026-09-24): it does, cell by cell, under
    /// each committed stamp -- `cartalith-godot`'s
    /// `PaintEditor::clear_cells_under`, not this method. This method is the
    /// whole-layer clear for a full regenerate, the reference-faithful floor.
    pub fn clear(&mut self) {
        self.cells = None;
    }

    /// `_paintSampleAt` (line 4774): nearest-neighbour, clamped.
    ///
    /// Nearest and **not** bilinear on purpose — the reference's own comment:
    /// *"paint layers are categorical indices, so bilinear (`sampleArr`'s
    /// usual behaviour) would blend two unrelated palette entries into a
    /// meaningless third index."*
    pub fn sample_nearest(&self, wx: f64, wy: f64, gw: usize, gh: usize) -> u8 {
        let Some(cells) = &self.cells else { return 0 };
        if gw == 0 || gh == 0 {
            return 0;
        }
        // JS `Math.round` is half-up (toward +inf), not Rust's half-away-
        // from-zero. They differ only at negative halves, which the clamp
        // then swallows -- but match it anyway rather than rely on that.
        let ix = (wx + 0.5).floor().clamp(0.0, gw as f64 - 1.0) as usize;
        let iy = (wy + 0.5).floor().clamp(0.0, gh as f64 - 1.0) as usize;
        cells.get(iy * gw + ix).copied().unwrap_or(0)
    }

    /// Composite this layer over a computed classification, in place:
    /// `if painted[i] != 0 { base[i] = painted[i] }`.
    ///
    /// **This is where reading the reference corrected the plan.**
    /// `UNIFIED_TOOL_PLAN.md` describes one merge — *"the painted layer takes
    /// precedence over the computed classification, cell by cell"* — and
    /// expects an audit of *"every current `classify_biome` call site"*. The
    /// reference actually has **two different merges, at two different
    /// altitudes**, and the per-cell replace this method implements is the
    /// *rarer* of them:
    ///
    /// * **Replace (this method)** happens in exactly one place: the
    ///   Cartalith editor export (line 12435), which copies
    ///   `buildCartBiome()`/`buildCartTerrain()` and overwrites painted
    ///   cells before encoding.
    /// * **A 0.60 alpha tint** is what the renderer does (`landColorCore`
    ///   lines 7898-7900): the painted index's palette colour is blended over
    ///   the *fully shaded* procedural colour at weight `0.60`, deliberately
    ///   *"not a rewrite of the `materialWeights` mix ... so hillshade/AO/
    ///   crest/splat/haze still show through and painted cells don't read as
    ///   flat pasted stickers"*. That belongs to the renderer, not here.
    ///
    /// And the audit's real answer is that **no analysis consumer merges at
    /// all**: `buildEcoregions`, and every Journey Planner
    /// `currentCartBiome()` reader, take the unpainted classifier output.
    /// Painted overrides are presentation and export in the reference, never
    /// an input to simulation — so wiring them into `classify_biome`'s
    /// callers, as the plan's phrasing invites, would have changed behaviour
    /// the reference does not have.
    pub fn merge_over(&self, base: &mut [u8]) {
        let Some(cells) = &self.cells else { return };
        for (b, &p) in base.iter_mut().zip(cells.iter()) {
            if p != 0 {
                *b = p;
            }
        }
    }

    /// `_paintSyncToState`'s `enc` (line 26236): sparse `[index, value, ...]`
    /// pairs, skipping unpainted cells — the shape `state.cartoPaint` stores,
    /// copied from the `civTerritory` persistence pattern.
    pub fn encode_sparse(&self) -> Vec<u32> {
        let mut out = Vec::new();
        let Some(cells) = &self.cells else { return out };
        for (i, &v) in cells.iter().enumerate() {
            if v != 0 {
                out.push(i as u32);
                out.push(v as u32);
            }
        }
        out
    }

    /// `_paintSyncFromState`'s `dec` (line 26240). An empty pair list decodes
    /// to an unallocated layer, and out-of-range indices are dropped — both
    /// verbatim from the reference (`if(!pairs||!pairs.length) return null`,
    /// `if(pairs[k]<a.length)`).
    pub fn decode_sparse(pairs: &[u32], len: usize) -> Self {
        if pairs.is_empty() {
            return Self::new();
        }
        let mut cells = vec![0u8; len];
        for pair in pairs.chunks_exact(2) {
            let (i, v) = (pair[0] as usize, pair[1]);
            if i < len {
                cells[i] = v as u8;
            }
        }
        Self { cells: Some(cells) }
    }
}

/// Golden and boundary tests for the categorical-override paint brush
/// (`UNIFIED_TOOL_PLAN.md` milestone C), ported against the reference's
/// `_paintAt`/`getPaintLayer`/`_paintSampleAt` (see the module doc comment
/// above for exact line numbers).
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DirtyTracker, PassBuffer};

    const W: usize = 16; // arbitrary small test grid, big enough for a brush stamp with margin
    const H: usize = 16; // matches W: this crate's tests use square grids throughout

    /// Protects: the rim-cell divergence [`js_hypot`] exists for, at the smallest radius
    /// that can reach it.
    ///
    /// `(35, 120, 125)` is a Pythagorean triple, so the true distance from the
    /// brush centre to those cells is *exactly* the radius. V8's `Math.hypot`
    /// is one ulp high there — `125.00000000000001421` — so `_paintAt`'s
    /// `if(Math.hypot(dx,dy)>R) continue` **skips** them. Rust's `f64::hypot`
    /// is correctly rounded, returns exactly `125.0`, and paints them. Eight
    /// cells per stamp, on the exact rim the module doc claims to reproduce.
    ///
    /// Verified against V8 directly (`node -e "Math.hypot(35,120)"`), not
    /// against this port's own output.
    ///
    /// No pre-existing fixture could have caught this: every `PaintStamp` test
    /// in this crate, and `cartalith-civ`'s territory-brush golden, uses a
    /// radius of 6 or less, and an exhaustive scan of `1..=512` shows the
    /// first radius where the two algorithms disagree *about a cell* is 125.
    #[test]
    fn rim_cells_on_a_pythagorean_triple_follow_v8_not_rust_hypot() {
        // Protects: apply() gating on js_hypot, not f64::hypot -- the one
        // ulp difference at R=125 that changes which rim cells paint.
        const G: usize = 251; // 2*125 + 1
        const C: i64 = 125; // the brush centre; see the test's own doc comment above for why 125 specifically
        let mut dst = vec![0u8; G * G];
        PaintStamp::ungated(C, C, 125.0, 7).apply(&mut dst, G, G);

        let at = |dx: i64, dy: i64| dst[((C + dy) as usize) * G + (C + dx) as usize];
        for (dx, dy) in [(35, 120), (120, 35)] {
            for (sx, sy) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
                assert_eq!(
                    at(dx * sx, dy * sy),
                    0,
                    "cell ({}, {}) is at distance exactly 125; V8's Math.hypot                      reports 125.00000000000001421, so the reference skips it",
                    dx * sx,
                    dy * sy
                );
            }
        }
        // ... and the cells just inside it are still painted, so the test is
        // not passing because the whole stamp went missing.
        assert_eq!(at(35, 119), 7);
        assert_eq!(at(34, 120), 7);
        assert_eq!(at(0, 125), 7); // exactly on the rim, but not a triple
    }

    /// Protects: the other half of the same claim: for every radius the reference's own
    /// sliders can produce (`_paintRadius` 1..=40, `_civTerRadius` 1..=20),
    /// [`js_hypot`] and `f64::hypot` choose the *same* cells — so this change
    /// cannot have moved any existing golden.
    #[test]
    fn below_radius_125_the_two_hypots_agree_on_every_cell() {
        // Protects: js_hypot and f64::hypot choosing the same cells for
        // every radius the reference's own sliders can produce, so the
        // js_hypot switch cannot have moved any pre-existing golden.
        for r in 1..=124i64 {
            for dx in -r..=r {
                for dy in -r..=r {
                    let (a, b) = (dx as f64, dy as f64);
                    assert_eq!(
                        js_hypot(a, b) > r as f64,
                        a.hypot(b) > r as f64,
                        "r={r} dx={dx} dy={dy}"
                    );
                }
            }
        }
    }

    /// An all-land mask (every cell `0`) — the ungated-equivalent water
    /// classification used by most fixtures in this file.
    fn land() -> Arc<[u8]> {
        vec![0u8; W * H].into()
    }

    /// Rows 7..=9 are water (classification 2 = lake, deliberately not 1 —
    /// the gate is `!= 0`, not `== 1`).
    fn lake_band() -> Arc<[u8]> {
        let mut m = vec![0u8; W * H];
        for y in 7..=9 {
            for x in 0..W {
                m[y * W + x] = 2;
            }
        }
        m.into()
    }

    /// Counts non-zero (painted) cells in a fixture grid.
    fn painted(dst: &[u8]) -> usize {
        dst.iter().filter(|&&v| v != 0).count()
    }

    /// Protects: the reference's own hard-disc contract -- every painted
    /// cell carries exactly one clean index, the radius test is `> R`
    /// not `>= R`, and cells outside the bounding box stay untouched.
    #[test]
    fn a_dab_is_a_hard_disc_with_no_falloff() {
        let mut dst = vec![0u8; W * H];
        PaintStamp::new(8, 8, 3.0, 5, land()).apply(&mut dst, W, H);
        // Every painted cell carries the same index -- no intermediate
        // values exist, which is the whole point of categorical paint.
        assert!(dst.iter().all(|&v| v == 0 || v == 5));
        assert_eq!(dst[8 * W + 8], 5);
        // Exactly at the radius: painted (the test is `> R`, not `>= R`).
        assert_eq!(dst[8 * W + 11], 5);
        // Just past it: not.
        assert_eq!(dst[8 * W + 12], 0);
        // The corner of the bounding box is outside the disc.
        assert_eq!(dst[11 * W + 11], 0);
    }

    // ---- with_falloff (`DECISIONS.md` §7k) ----

    /// Protects: the exact claim `DECISIONS.md` §7k rests on: `hardness=1.0,
    /// softness=0.0` -- both the type's own construction default AND an
    /// explicit `with_falloff` call at those values -- must reproduce
    /// the untouched hard-disc output, cell for cell.
    #[test]
    fn with_falloff_at_the_construction_defaults_is_bit_identical_to_the_hard_disc() {
        let mut baseline = vec![0u8; W * H];
        PaintStamp::new(8, 8, 6.0, 5, land()).apply(&mut baseline, W, H);

        let mut explicit_default = vec![0u8; W * H];
        PaintStamp::new(8, 8, 6.0, 5, land())
            .with_falloff(1.0, 0.0)
            .apply(&mut explicit_default, W, H);

        assert_eq!(baseline, explicit_default);
        // A second radius, away from the 6.0 this test already uses and the
        // 3.0 `a_dab_is_a_hard_disc_with_no_falloff` uses above -- the
        // invariant is `feather_width() == 0.0`, not "holds at one radius".
        let mut baseline2 = vec![0u8; W * H];
        PaintStamp::new(8, 8, 4.0, 5, land()).apply(&mut baseline2, W, H);
        let mut explicit2 = vec![0u8; W * H];
        PaintStamp::new(8, 8, 4.0, 5, land()).with_falloff(1.0, 0.0).apply(&mut explicit2, W, H);
        assert_eq!(baseline2, explicit2);
    }

    /// Protects: falloff only softening the outer band -- the deep
    /// interior stays solid, the band is a genuine mix of painted and
    /// unpainted cells, and falloff never extends the disc past its
    /// hard radius.
    #[test]
    fn a_softer_edge_keeps_the_interior_solid_but_mottles_the_rim() {
        // Radius 20 in a grid big enough to hold it -- the small radii
        // (3..6) the rest of this file uses don't leave enough rim cells
        // for "mottled, not merely smaller" to be a meaningful measurement.
        const G: usize = 48; // see the comment above: big enough to hold radius 20 plus rim
        const C: i64 = 24; // grid centre, G/2
        const R: f64 = 20.0; // see the comment above: large enough to leave a measurable mottled band
        let mut hard = vec![0u8; G * G];
        PaintStamp::ungated(C, C, R, 7).apply(&mut hard, G, G);

        let mut soft = vec![0u8; G * G];
        // hardness=0.4 -> softening = 0.6 -> a 12-cell-wide band (inner
        // edge at distance 8, disc's own edge at 20).
        PaintStamp::ungated(C, C, R, 7).with_falloff(0.4, 0.0).apply(&mut soft, G, G);

        // The deep interior -- inside distance ~7.07, well short of the
        // band's own inner edge at 8 -- is untouched by the falloff: every
        // cell the hard disc painted there, the soft one does too.
        for dy in -5i64..=5 {
            for dx in -5i64..=5 {
                let i = ((C + dy) as usize) * G + (C + dx) as usize;
                assert_eq!(soft[i], hard[i], "interior cell ({dx},{dy}) must be unaffected by falloff");
            }
        }

        // The band itself (distance in (8, 20]) is sampled over the full
        // annulus -- hundreds of cells, not one ray -- so "some painted,
        // some not" is a real structural check, not a coin flip this test
        // could get unlucky on.
        let mut band_painted = 0;
        let mut band_total = 0;
        for dy in -20i64..=20 {
            for dx in -20i64..=20 {
                let dist = js_hypot(dx as f64, dy as f64);
                if dist > 8.0 && dist <= R {
                    band_total += 1;
                    let i = ((C + dy) as usize) * G + (C + dx) as usize;
                    if soft[i] != 0 {
                        band_painted += 1;
                    }
                }
            }
        }
        assert!(band_total > 100, "sanity: the annulus should be a few hundred cells, got {band_total}");
        assert!(band_painted > 0, "some of the band must still be painted");
        assert!(band_painted < band_total, "and some of it must not -- a mottled edge, not a shrunk disc");

        // Falloff only ever *removes* cells the hard disc painted; it never
        // extends the disc past its own radius.
        for i in 0..G * G {
            if soft[i] != 0 {
                assert_ne!(hard[i], 0, "cell {i} painted soft but not hard -- falloff must not extend the disc");
            }
        }
    }

    /// Protects: hardness stays at its own "fully hard" default; softness alone
    /// must still be able to open a falloff band -- the two sliders add,
    /// rather than softness being hardness-in-disguise.
    #[test]
    fn softness_alone_softens_the_edge_even_at_full_hardness() {
        const G: usize = 48; // same grid as the falloff-band test above, for consistency
        const C: i64 = 24; // grid centre, G/2
        const R: f64 = 20.0; // same radius as the falloff-band test above
        let mut hard = vec![0u8; G * G];
        PaintStamp::ungated(C, C, R, 7).apply(&mut hard, G, G);
        let mut soft = vec![0u8; G * G];
        PaintStamp::ungated(C, C, R, 7).with_falloff(1.0, 0.5).apply(&mut soft, G, G);
        assert_ne!(hard, soft, "softness=0.5 at hardness=1.0 must still feather the edge");
    }

    /// Protects: "a deterministic, position-seeded threshold so repeated passes
    /// are stable" -- the property a per-frame random draw would not
    /// have. Applying the same stamp twice (independent scratch buffers,
    /// same stamp value reused) must paint exactly the same cells both
    /// times.
    #[test]
    fn falloff_is_deterministic_across_repeated_applications() {
        // Grid side of this test: 48 cells, large enough for a radius-20 stamp centred at 24 with margin. Test geometry, not a tuned value.
        const G: usize = 48;
        let stamp = PaintStamp::ungated(24, 24, 20.0, 3).with_falloff(0.4, 0.0);
        let mut a = vec![0u8; G * G];
        let mut b = vec![0u8; G * G];
        stamp.apply(&mut a, G, G);
        stamp.apply(&mut b, G, G);
        assert_eq!(a, b, "the same stamp applied twice must paint exactly the same cells");
    }

    /// The ET-D2 band-shape oracle: re-derives, from the band geometry and the
    /// documented formulas written out literally (not through `EdgeShape::weight`),
    /// which cells of a disc survive. `weight` is the shape's formula as a closure.
    fn oracle_disc(g: usize, c: i64, r: f64, hardness: f64, weight: impl Fn(f64) -> f64) -> Vec<u8> {
        let width = ((1.0 - hardness).clamp(0.0, 1.0)) * r;
        let mut out = vec![0u8; g * g];
        for y in 0..g as i64 {
            for x in 0..g as i64 {
                let d = ((x - c) as f64).hypot((y - c) as f64);
                if d > r {
                    continue;
                }
                if d > r - width && cell_dither(x, y) >= weight((r - d) / width) {
                    continue;
                }
                out[y as usize * g + x as usize] = 7;
            }
        }
        out
    }

    /// Protects: the band shapes being exactly t, t^2(3-2t), t^3 and 1 (ET-D2).
    #[test]
    fn each_edge_shape_matches_its_literal_formula() {
        // The oracle writes each formula out inline; a changed arm in
        // `EdgeShape::weight` (or a swapped pair) paints a different cell set.
        // Radius 20 on a 48 grid keeps hypot-vs-js_hypot rim differences out
        // (none occur at this radius; the oracle would also fail on that).
        const G: usize = 48;
        // The stamp centre: the middle of the 48-cell grid.
        const C: i64 = 24;
        // Stamp radius in cells; see the comment above about keeping rim differences out.
        const R: f64 = 20.0;
        let cases: [(EdgeShape, fn(f64) -> f64); 4] = [
            (EdgeShape::Linear, |t| t),
            (EdgeShape::Smooth, |t| t * t * (3.0 - 2.0 * t)),
            (EdgeShape::Sharp, |t| t * t * t),
            (EdgeShape::Constant, |_| 1.0),
        ];
        for (shape, w) in cases {
            let mut got = vec![0u8; G * G];
            PaintStamp::ungated(C, C, R, 7).with_falloff(0.4, 0.0).with_edge_shape(shape).apply(&mut got, G, G);
            assert_eq!(got, oracle_disc(G, C, R, 0.4, w), "{shape:?} must follow its literal formula");
        }
    }

    /// Protects: the shapes being genuinely different pictures (so a shape
    /// that silently fell through to Linear is caught) in the expected order
    /// of band density, and `Constant` painting the full hard disc even with
    /// a wide band. Counts are over one 48 x 48 disc, radius 20, hardness 0.4.
    #[test]
    fn edge_shapes_order_the_band_density_and_constant_is_the_hard_disc() {
        // Side of the test grid, 48 cells: the doc above says one 48 x 48 disc of radius 20.
        const G: usize = 48;
        let count = |shape: EdgeShape| {
            let mut v = vec![0u8; G * G];
            PaintStamp::ungated(24, 24, 20.0, 7).with_falloff(0.4, 0.0).with_edge_shape(shape).apply(&mut v, G, G);
            v.iter().filter(|&&c| c != 0).count()
        };
        let mut hard = vec![0u8; G * G];
        PaintStamp::ungated(24, 24, 20.0, 7).apply(&mut hard, G, G);
        let hard_n = hard.iter().filter(|&&c| c != 0).count();
        let (lin, smooth, sharp, constant) =
            (count(EdgeShape::Linear), count(EdgeShape::Smooth), count(EdgeShape::Sharp), count(EdgeShape::Constant));
        assert_eq!(constant, hard_n, "Constant fills the band: it is the hard disc");
        // Smooth sits BELOW Linear in cell count (measured 643 vs 662): its weight is under t for
        // t < 0.5, and the band's area is concentrated at small t (near the rim).
        assert!(constant > lin && lin > smooth && smooth > sharp, "{constant} > {lin} > {smooth} > {sharp}");
    }

    /// Protects: `from_key` being the inverse of `key` for every shape, and
    /// refusing a mistyped key rather than defaulting to Linear.
    #[test]
    fn edge_shape_keys_round_trip_and_an_unknown_key_is_refused() {
        for s in EdgeShape::ALL {
            assert_eq!(EdgeShape::from_key(s.key()), Some(s));
        }
        assert_eq!(EdgeShape::from_key("Linear"), None);
        assert_eq!(EdgeShape::from_key(""), None);
        assert_eq!(EdgeShape::default(), EdgeShape::Linear);
    }

    /// Protects: the hypot gate at radius 1 excluding the diagonal
    /// neighbours (dist sqrt(2) > 1), so the shape is a plus, not the
    /// 3x3 square the bounding box alone would suggest.
    #[test]
    fn radius_one_paints_a_plus_not_a_square() {
        let mut dst = vec![0u8; W * H];
        PaintStamp::new(8, 8, 1.0, 3, land()).apply(&mut dst, W, H);
        assert_eq!(painted(&dst), 5);
        assert_eq!(dst[7 * W + 7], 0, "diagonal is hypot(1,1)=1.41 > 1");
    }

    /// Protects: the mask gate being `!= 0`, not `== 1` -- excluding
    /// lakes (classification 2) as well as ocean, per the reference's
    /// own stated comment.
    #[test]
    fn the_mask_gate_excludes_lakes_not_just_ocean() {
        let mut dst = vec![0u8; W * H];
        PaintStamp::new(8, 8, 4.0, 5, lake_band()).apply(&mut dst, W, H);
        for y in 7..=9 {
            for x in 0..W {
                assert_eq!(dst[y * W + x], 0, "painted over water at ({x},{y})");
            }
        }
        assert!(painted(&dst) > 0, "everything outside the band still painted");
    }

    /// Protects: the new affordance (an optional mask) actually painting
    /// more than a gated dab, kept honestly separate from the port.
    #[test]
    fn an_ungated_dab_paints_where_a_gated_one_would_not() {
        let mut gated = vec![0u8; W * H];
        PaintStamp::new(8, 8, 4.0, 5, lake_band()).apply(&mut gated, W, H);
        let mut free = vec![0u8; W * H];
        PaintStamp::ungated(8, 8, 4.0, 5).apply(&mut free, W, H);
        assert!(painted(&free) > painted(&gated));
    }

    /// Protects: `is_erase()`/apply() erasing (value 0) over a
    /// previously painted index inside the eraser's own radius, and
    /// leaving cells outside it untouched.
    #[test]
    fn erase_writes_zero_over_an_existing_index() {
        let mut dst = vec![0u8; W * H];
        PaintStamp::new(8, 8, 4.0, 5, land()).apply(&mut dst, W, H);
        let before = painted(&dst);
        let eraser = PaintStamp::new(8, 8, 2.0, 0, land());
        assert!(eraser.is_erase());
        eraser.apply(&mut dst, W, H);
        assert_eq!(dst[8 * W + 8], 0);
        assert!(painted(&dst) < before);
        assert_eq!(dst[8 * W + 12], 5, "outside the eraser, untouched");
    }

    /// Protects: categorical last-write-wins semantics -- apply() does
    /// not accumulate or blend two indices.
    #[test]
    fn a_later_dab_overwrites_an_earlier_one() {
        let mut dst = vec![0u8; W * H];
        PaintStamp::new(8, 8, 4.0, 5, land()).apply(&mut dst, W, H);
        PaintStamp::new(8, 8, 2.0, 9, land()).apply(&mut dst, W, H);
        assert_eq!(dst[8 * W + 8], 9);
    }

    /// Protects: bounds() clamping a partially off-grid disc to the
    /// grid, and returning a zero-area Region when it is fully outside
    /// rather than a bogus clamped 1x1 box.
    #[test]
    fn bounds_clip_to_the_grid_and_go_empty_when_fully_outside() {
        let s = PaintStamp::new(1, 1, 6.0, 2, land());
        assert_eq!(s.bounds(W, H), Region::new(0, 0, 8, 8));
        let off = PaintStamp::new(-40, -40, 3.0, 2, land());
        let b = off.bounds(W, H);
        assert!(b.w == 0 && b.h == 0);
    }

    /// Protects: the contract PassBuffer's tile marking depends on --
    /// apply() never writes a cell outside what bounds() reported,
    /// across on-grid, edge and off-grid centres.
    #[test]
    fn a_dab_never_writes_outside_its_own_bounds() {
        for (cx, cy) in [(0i64, 0i64), (8, 8), (15, 15), (-2, 8), (8, 20)] {
            let s = PaintStamp::new(cx, cy, 5.0, 7, land());
            let b = s.bounds(W, H);
            let mut dst = vec![0u8; W * H];
            s.apply(&mut dst, W, H);
            for y in 0..H {
                for x in 0..W {
                    if dst[y * W + x] != 0 {
                        assert!(
                            x >= b.x && x < b.x + b.w && y >= b.y && y < b.y + b.h,
                            "({cx},{cy}) wrote ({x},{y}) outside bounds {b:?}"
                        );
                    }
                }
            }
        }
    }

    /// Protects: the whole reason PaintStamp is a Stamp -- draft,
    /// preview, discard, commit and undo come from milestone A
    /// unchanged, and commit writes into a PaintLayer's own cells.
    #[test]
    fn a_paint_stroke_runs_through_the_pass_buffer() {
        let mut buf: PassBuffer<PaintStamp> = PassBuffer::new(W, H, 8);
        buf.push(PaintStamp::new(4, 4, 3.0, 5, land()));
        buf.push(PaintStamp::new(12, 12, 3.0, 6, land()));

        let base = vec![0u8; W * H];
        let mut scratch = vec![0u8; W * H];
        buf.preview_into(&base, &mut scratch);
        assert_eq!(scratch[4 * W + 4], 5);
        assert_eq!(scratch[12 * W + 12], 6);
        assert_eq!(base, vec![0u8; W * H], "preview never mutates");

        let mut layer = PaintLayer::new();
        let mut tracker = DirtyTracker::new(buf.tile_count());
        let summary = buf.commit(layer.cells_mut(W * H), &mut tracker, "biome_painted");
        assert_eq!(summary.stamps_applied, 2);
        assert_eq!(summary.tiles_marked, vec![0, 3], "opposite corner tiles");
        assert_eq!(layer.cells().unwrap()[4 * W + 4], 5);
    }

    /// Protects: discard() never having reached the committed layer at
    /// all -- the layer is exactly what it was before the draft existed.
    #[test]
    fn discarding_a_paint_draft_leaves_the_layer_untouched() {
        let mut layer = PaintLayer::new();
        layer.cells_mut(W * H)[0] = 3;
        let before = layer.clone();
        let mut buf: PassBuffer<PaintStamp> = PassBuffer::new(W, H, 8);
        buf.push(PaintStamp::new(4, 4, 3.0, 5, land()));
        buf.discard();
        assert_eq!(layer, before);
    }

    // ---- the layer itself ----

    /// Protects: PaintLayer::new() being genuinely lazy -- unallocated,
    /// empty, no cells, sampling and encoding all behave as "nothing
    /// painted" without ever touching a Vec.
    #[test]
    fn a_fresh_layer_allocates_nothing() {
        let l = PaintLayer::new();
        assert!(l.is_unallocated());
        assert!(l.is_empty());
        assert_eq!(l.cells(), None);
        assert_eq!(l.sample_nearest(4.0, 4.0, W, H), 0);
        assert!(l.encode_sparse().is_empty());
    }

    /// Protects: the reference's own v0.148 length guard: a resolution change must
    /// never serve the old grid.
    #[test]
    fn cells_mut_reallocates_when_the_resolution_changes() {
        let mut l = PaintLayer::new();
        l.cells_mut(W * H)[5] = 7;
        assert_eq!(l.cells().unwrap().len(), W * H);
        let bigger = l.cells_mut(W * H * 4);
        assert_eq!(bigger.len(), W * H * 4);
        assert!(bigger.iter().all(|&v| v == 0), "stale data must not survive");
    }

    /// Protects: cells_mut() not reallocating (and so not clearing
    /// existing data) when the requested length already matches.
    #[test]
    fn cells_mut_keeps_the_grid_when_the_size_is_unchanged() {
        let mut l = PaintLayer::new();
        l.cells_mut(W * H)[5] = 7;
        assert_eq!(l.cells_mut(W * H)[5], 7);
    }

    /// Protects: merge_over() replacing only the cells the layer
    /// actually painted, leaving the rest of `base` untouched.
    #[test]
    fn merge_over_replaces_only_painted_cells() {
        let mut l = PaintLayer::new();
        {
            let c = l.cells_mut(4);
            c[1] = 9;
            c[3] = 2;
        }
        let mut base = vec![5u8, 5, 5, 5];
        l.merge_over(&mut base);
        assert_eq!(base, vec![5, 9, 5, 2]);
    }

    /// Protects: merge_over() on a never-painted layer leaving `base`
    /// completely unchanged, rather than treating None as all-zero data.
    #[test]
    fn merge_over_an_unallocated_layer_is_a_no_op() {
        let mut base = vec![5u8, 5, 5, 5];
        PaintLayer::new().merge_over(&mut base);
        assert_eq!(base, vec![5, 5, 5, 5]);
    }

    /// Protects: sample_nearest()'s JS-style half-up rounding and
    /// clamping to the grid at both extremes, matching `_paintSampleAt`.
    #[test]
    fn sample_nearest_rounds_and_clamps() {
        let mut l = PaintLayer::new();
        {
            let c = l.cells_mut(W * H);
            c[4 * W + 4] = 8;
            c[0] = 3;
        }
        assert_eq!(l.sample_nearest(4.0, 4.0, W, H), 8);
        assert_eq!(l.sample_nearest(3.6, 4.4, W, H), 8, "rounds to (4,4)");
        assert_eq!(l.sample_nearest(-99.0, -99.0, W, H), 3, "clamped to (0,0)");
        assert_eq!(l.sample_nearest(1e6, 1e6, W, H), 0, "clamped to the far corner");
    }

    /// Protects: encode_sparse()/decode_sparse() round-tripping a
    /// partially painted layer, with unpainted cells contributing no
    /// pairs.
    #[test]
    fn sparse_encoding_round_trips() {
        let mut l = PaintLayer::new();
        {
            let c = l.cells_mut(W * H);
            c[0] = 1;
            c[100] = 13;
            c[W * H - 1] = 7;
        }
        let pairs = l.encode_sparse();
        assert_eq!(pairs.len(), 6, "three painted cells -> three pairs");
        let back = PaintLayer::decode_sparse(&pairs, W * H);
        assert_eq!(back, l);
    }

    /// Protects: verbatim from the reference's `if(pairs[k] < a.length)` -- loading
    /// a save made at a higher resolution must not panic.
    #[test]
    fn decoding_drops_indices_past_the_grid() {
        let l = PaintLayer::decode_sparse(&[2, 5, 9_999, 6], 4);
        assert_eq!(l.cells().unwrap(), &[0, 0, 5, 0]);
    }

    /// Protects: `if(!pairs||!pairs.length) return null` -- an empty
    /// pair list decodes to unallocated, not an allocated all-zero grid.
    #[test]
    fn decoding_an_empty_pair_list_yields_an_unallocated_layer() {
        assert!(PaintLayer::decode_sparse(&[], 64).is_unallocated());
    }

    /// Protects: clear() deallocating the grid outright (paint does not
    /// survive a full terrain rebuild, per the reference's `paintBiome
    /// = null`).
    #[test]
    fn clear_drops_the_grid_entirely() {
        let mut l = PaintLayer::new();
        l.cells_mut(W * H)[0] = 4;
        l.clear();
        assert!(l.is_unallocated());
    }

    /// Protects: is_empty()/is_unallocated() staying distinct -- erasing
    /// every painted cell back to 0 makes the layer empty, but the
    /// reference's array (and this port's) survives allocated.
    #[test]
    fn an_erased_layer_is_empty_but_still_allocated() {
        let mut l = PaintLayer::new();
        l.cells_mut(W * H)[0] = 4;
        l.cells_mut(W * H)[0] = 0;
        assert!(l.is_empty());
        assert!(!l.is_unallocated(), "the reference's array survives erasing too");
    }
}
