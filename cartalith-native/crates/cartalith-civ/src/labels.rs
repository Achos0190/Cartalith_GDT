//! Region-name labels — `UNIFIED_TOOL_PLAN.md` milestone E, the Label (`T`)
//! tool's engine half.
//!
//! Ports `drawArcLabel` (reference line 15244), `_civLabelBox` (15280),
//! `_civLabelHitTest` (15296), `_civSelectLabel`/`_civConfirmLabel`/
//! `_civCancelLabel` (15356-15367) and the three on-canvas handle formulas
//! inline in the pointer-move handler (9686-9717).
//!
//! **Why `cartalith-civ`.** Milestone A's placement rule sends generic
//! machinery to `cartalith-spatial`, pipeline knowledge to `cartalith-engine`
//! and subsystem-domain work to the owning crate; milestone D put the whole
//! Civilization tool group here for the same reason. Labels are the reference's
//! own `_civ`-prefixed family, they live in `state.labels` beside
//! `state.places`, and they draw in `drawCivLayer` beside settlements, ways and
//! territory — all of which this crate already owns. There is no second
//! consumer that would justify a crate of their own (milestone B's argument
//! against `cartalith-sculpt`), and nothing here is generic: a label's box is
//! sized from *this map's* zoom-relative icon scale.
//!
//! # The one thing that cannot live in Rust: text measurement
//!
//! Both `drawArcLabel` and `_civLabelBox` call `ctx.measureText`. Glyph
//! advances are a property of the loaded font, not of the geometry, so this
//! module takes measured widths as **inputs** and computes everything else.
//! That is the whole seam: [`arc_label_layout`] returns where each glyph goes
//! in the label's own frame, and the renderer draws it. Nothing here touches a
//! canvas, and this crate stays free of Godot exactly as `ARCHITECTURE.md`
//! requires.
//!
//! # Two commit semantics in one tool, deliberately
//!
//! The reference's own comment on `_civSelectLabel` is explicit: *"x,y are
//! deliberately excluded — dragging to reposition commits immediately, like it
//! always did; only the form fields are revertible."* So [`LabelEditSession`]
//! snapshots the seven style fields and never the position, and a cancel
//! restores the label to how it looked when the session **started**, not to
//! the most recent tweak — re-selecting an already-selected label does not
//! retake the snapshot.
//!
//! # No `PassBuffer`, for milestone D's reason
//!
//! The plan predicted it (*"arguably unnecessary for the same reason as Place
//! settlement — placing/editing one label is a discrete action with its own
//! confirm/cancel, not a brush stroke"*) and it holds: [`LabelEditSession`] is
//! the staging mechanism the reference itself uses, and layering
//! `PassBuffer<…>` on top would be a second one over the same data with nobody
//! asking for it.

// Our own maths, not the platform's: one seed gives one world on every device (Ruling LE, FX-10b/c).
use cartalith_jsmath::{js_atan2, js_cos, js_sin};
use crate::js_hypot;

/// How a label's on-screen size responds to zoom.
///
/// **The variant docs below use the REFERENCE's vocabulary, and the shell uses
/// the reverse.** The reference's `'zoom'` is the constant-on-screen mode (it
/// applies `_civZoomK()`), its `'fixed'` the grows-with-the-terrain one. The
/// native shell (`map_overlay.gd::_label_unit`, `label_bridge.rs::
/// shell_label_box`) reads [`Self::Fixed`] as constant ON-SCREEN size and
/// [`Self::Zoom`] as growing with the map -- the UI says "Fixed" and "Zoom with
/// map", the owner's 2026-09-21 default is "fixed" for settlements and
/// landmarks, and Ruling AP (2026-09-23) made "fixed" actually stay fixed.
/// Nothing in this crate's own golden-pinned code (`label_font_size`,
/// `label_box`) was changed to match: those remain the reference's reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LabelSizeMode {
    /// `sizeMode: 'zoom'` (the default). Holds a constant *on-screen* size as
    /// the map zooms — the `_civZoomK()` factor is applied.
    #[default]
    Zoom,
    /// `sizeMode: 'fixed'`. Drops the zoom factor, so the label grows and
    /// shrinks with the terrain like text printed on the map.
    Fixed,
}

/// The reference's default label font, applied wherever `lb.font` is absent.
pub const DEFAULT_LABEL_FONT: &str = "Georgia, serif";
/// The reference's default label colour (`lb.color || '#f0e4c8'`).
pub const DEFAULT_LABEL_COLOR: &str = "#f0e4c8";
/// The reference's default label size (`lb.size || 16`).
pub const DEFAULT_LABEL_SIZE: f64 = 16.0;
/// The floor and ceiling the resize handle clamps `size` to.
pub const LABEL_SIZE_MIN: f64 = 8.0;
/// Upper clamp of `size` in [`label_resize_size`] (the pair with
/// [`LABEL_SIZE_MIN`]); the reference's resize-handle bounds, 8 and 48 px.
pub const LABEL_SIZE_MAX: f64 = 48.0;

/// One placed region-name label — the reference's `state.labels[i]`.
///
/// `angle` is degrees; `arc` is the `[-1, 1]` bow (`+` domes, `-` valleys),
/// clamped at layout time rather than on assignment because the reference
/// clamps at use.
#[derive(Debug, Clone, PartialEq)]
pub struct MapLabel {
    pub x: f64,
    pub y: f64,
    pub name: String,
    pub angle: f64,
    pub arc: f64,
    pub size: f64,
    /// `None` renders as [`DEFAULT_LABEL_FONT`].
    pub font: Option<String>,
    /// `None` renders as [`DEFAULT_LABEL_COLOR`].
    pub color: Option<String>,
    pub size_mode: LabelSizeMode,
    /// Which of the design's five typographic classes this label belongs to
    /// ([`LabelClass`]).
    ///
    /// **Deliberately absent from [`LabelStyleSnapshot`]**, and for the same
    /// reason `x`/`y` are: the seven snapshot fields are the ones
    /// `_civLabelEditSnapshot` reverts, and this is not one of them — it did
    /// not exist in the reference at all. A class change commits immediately,
    /// like a reposition.
    ///
    /// [`LabelClass::Settlement`] on every hand-placed label, matching the
    /// design's own fallback (`parts.js:378` falls back to `CL[2]`, which is
    /// settlement).
    pub class: LabelClass,
    /// The [`LabelCandidate::weight`] this row was placed from — **rank within
    /// its own class only**, never comparable across classes (a continent's
    /// cell count and a landmark's `0..1` importance are not the same
    /// quantity; see [`LabelCandidate::weight`]'s own doc).
    ///
    /// `0.0` for a hand-placed label (no candidate produced it — [`MapLabel::
    /// new`] and a restored save both leave it at the default), which a
    /// renderer must not read as "least important"; it means "not applicable".
    /// This is the one place that rule bends for a real reason: nothing reads
    /// this field for a hand-placed row, ever — a renderer keying zoom-LOD
    /// bias off `weight` must gate on `generated` first, the same way
    /// `map_overlay.gd::_apply_generated_size_mode_override` already only
    /// touches `generated == true` rows.
    pub weight: f64,
    /// `LABEL_MANAGER_SCOPE.md` section 4.3 (Ruling JK, Q3 at its default): a **hand-placed** label the user hid. A hidden
    /// label is neither drawn nor picked, takes no space from the generated pass, and stays in the hand-placed list so the
    /// Label manager lists it and can show it again. `false` on every label [`MapLabel::new`] makes and on every saved label
    /// written before the field existed (absent = shown), so nothing an older world drew changes.
    ///
    /// Not used for a **generated** label: hiding one is an override's `hidden` flag in the shell's bridge
    /// (`LabelBridge::overrides`), because a regenerate rebuilds the generated row itself. Not a snapshot field either
    /// ([`LabelStyleSnapshot`]): like a reposition, a hide commits at once.
    pub hidden: bool,
}

impl MapLabel {
    /// The object `_labelMode`'s click handler pushes: everything default
    /// except position and name (reference line 9771,
    /// `{x, y, name, angle: 0, arc: 0, size: 16}`).
    pub fn new(x: f64, y: f64, name: impl Into<String>) -> Self {
        MapLabel {
            x,
            y,
            name: name.into(),
            angle: 0.0,
            arc: 0.0,
            size: DEFAULT_LABEL_SIZE,
            font: None,
            color: None,
            size_mode: LabelSizeMode::Zoom,
            class: LabelClass::Settlement,
            weight: 0.0,
            hidden: false,
        }
    }

    /// The label's own font, or [`DEFAULT_LABEL_FONT`] when none was set -- the
    /// reference's `lb.font || 'Georgia, serif'`. Never returns an empty string
    /// unless the caller stored one.
    pub fn font_or_default(&self) -> &str {
        self.font.as_deref().unwrap_or(DEFAULT_LABEL_FONT)
    }

    /// The label's own colour, or [`DEFAULT_LABEL_COLOR`] when none was set -- the
    /// reference's `lb.color || '#f0e4c8'`.
    pub fn color_or_default(&self) -> &str {
        self.color.as_deref().unwrap_or(DEFAULT_LABEL_COLOR)
    }
}

// ---------------------------------------------------------------------------
// Arc text layout
// ---------------------------------------------------------------------------

/// One glyph's placement in the label's own frame, *before* the whole-label
/// rotation by `angle`.
///
/// Reproduces the reference's inner `translate(gx, gy); rotate(dir*theta)`
/// pair exactly, so a renderer applies them in that order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArcGlyph {
    pub dx: f64,
    pub dy: f64,
    /// Radians.
    pub rot: f64,
}

/// What [`arc_label_layout`] decided to do with a label: draw it straight, or place each glyph on an arc. Why a separate `Straight`
/// arm: a near-zero bow would give an astronomically large radius and unusable numbers.
#[derive(Debug, Clone, PartialEq)]
pub enum ArcLayout {
    /// `|arc| < 0.01`: the whole string is drawn once at the origin, straight
    /// (still rotated as a whole by the label's `angle`). This is not an
    /// optimisation — an arc radius derived from a near-zero bow would be
    /// astronomically large and numerically useless.
    Straight,
    /// One entry per `char`, in order.
    Arc(Vec<ArcGlyph>),
}

/// The threshold below which `drawArcLabel` draws straight text (the reference's own `|arc| < 0.01`). It is the comparison in
/// [`ArcLayout::Straight`]'s doc; it must never be loosened, or a slightly bowed label would suddenly draw flat.
pub const ARC_STRAIGHT_THRESHOLD: f64 = 0.01;

/// `drawArcLabel`'s glyph layout (reference line 15244), minus the canvas.
///
/// The reference's own description: *"straight/rotated (arc≈0) or laid along a
/// virtual circular arc (WordArt "arch up"/"arch down" style) so map names can
/// hug a coastline, mountain range or sea the way hand-drawn cartouches do."*
///
/// `char_widths` are the per-`char` advances and `total_w` is
/// `measureText(text).width` — **both** are needed and they are not the same
/// number, because a real font kerns: the reference reads `total_w` once for
/// the centring offset and the per-char widths inside the loop. A port that
/// summed the char widths instead would drift on any kerned string.
///
/// `size_px` is the *untruncated* size; note the reference truncates it only
/// for the CSS font string (`${sizePx|0}px`), so the measured widths come from
/// the truncated size while the arc radius floor uses the full one. Ported as
/// written.
pub fn arc_label_layout(char_widths: &[f64], total_w: f64, arc: f64, size_px: f64) -> ArcLayout {
    let a = arc.clamp(-1.0, 1.0);
    if a.abs() < ARC_STRAIGHT_THRESHOLD {
        return ArcLayout::Straight;
    }
    // The radius is whichever is larger: a floor proportional to the text
    // height (so a short string on a hard bow does not curl into a knot), or
    // the radius that spreads the string over ~1/2.2 of a circle at |a| = 1.
    let r = f64::max(size_px * 1.2, total_w / (2.2 * a.abs()));
    let dir = if a > 0.0 { 1.0 } else { -1.0 };
    let mut acc = -total_w / 2.0;
    let mut glyphs = Vec::with_capacity(char_widths.len());
    for &w in char_widths {
        let mid = acc + w / 2.0;
        let theta = mid / r;
        glyphs.push(ArcGlyph {
            dx: r * theta.sin(),
            dy: dir * r * (1.0 - theta.cos()),
            rot: dir * theta,
        });
        acc += w;
    }
    ArcLayout::Arc(glyphs)
}

/// `ctx.lineWidth = Math.max(1, sizePx * 0.16)` — the label's halo stroke. The 0.16 and the 1-px floor are the reference's own;
/// the floor keeps a tiny label's halo at least one pixel wide.
pub fn arc_label_line_width(size_px: f64) -> f64 {
    f64::max(1.0, size_px * 0.16)
}

// ---------------------------------------------------------------------------
// Labels that follow a line (Ruling IT item 2, owner 2026-12-05)
// ---------------------------------------------------------------------------
//
// A river's name laid glyph by glyph along its drawn run. Not a port of the
// reference (which arches a label on one circle at most, `drawArcLabel`
// above). The three placement rules and their constants are LEARNED from
// opengeos/RustGIS `crates/render/src/line_labels.rs` (Apache-2.0, `main` at
// 9d25bd8a, read 2026-12-05; `RUSTGIS_STUDY.md` section 3 row 1): a turn limit
// between neighbouring glyphs, a floor on how far glyphs may close up when the
// label sits off its line, and an upright flip. No code was copied: the code
// below is this project's own, written against `PROVENANCE.md`'s entry.

/// The largest turn allowed between two neighbouring glyphs, in radians:
/// 0.436 rad = 25 degrees, RustGIS's `MAX_TURN`, which its doc names as QGIS's
/// default for curved labels [RustGIS `line_labels.rs`, read 2026-12-05]. A
/// placement that turns more at a sharp bend is refused, not drawn kinked.
pub const LINE_LABEL_MAX_TURN: f64 = 0.436;

/// The floor on glyph spacing: two neighbours' drawn centres must stay at least
/// this share of their spacing measured along the line. RustGIS's
/// `MIN_SPREAD` (0.8, same file): inside a bend a label set off its line closes
/// up, and below this its glyphs run into each other.
pub const LINE_LABEL_MIN_SPREAD: f64 = 0.8;

/// One glyph of a line-following label: its centre and its baseline's angle,
/// in the units of the polyline handed to [`line_label_layout`] (the shell
/// passes local pixels). `angle` is radians, `atan2(dy, dx)` with `y` growing
/// downward as on screen, so `0` reads left to right.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineGlyph {
    pub x: f64,
    pub y: f64,
    pub angle: f64,
}

/// Lays a name along `line` glyph by glyph, or answers `None` when no stretch
/// of the line can carry it under the rules below.
///
/// * `line`: the drawn run, in any planar units; consecutive duplicates are
///   ignored. `advances`: each glyph's advance in the same units (from the
///   shell's `Font`: Rust has no font, see this module's header).
///   `offset`: how far each glyph's centre sits off the line, along the
///   normal to the LEFT of the reading direction (on a y-down screen, above
///   the line for text read left to right); `0` puts it on the line.
/// * **Where:** every centre from `L/2` to `T - L/2` in steps of `L/4` (and the
///   middle) is a candidate (`L` the text's length, `T` the line's); they are
///   tried straightest first, straightness being the chord over the text's
///   window divided by `L`, ties going to the one nearer the middle (RustGIS's
///   `straightest` rule). The first that passes is returned. The step is a
///   labelled judgement: fine enough that a straight stretch half a name long
///   is not stepped over, coarse enough that a long river costs few tries.
/// * **The course:** everything below is measured on the run smoothed over
///   [`LINE_LABEL_SMOOTH_ADV`] glyph advances either side (`smooth_course`),
///   not on the raw line, so a river's cell-scale wiggle does not refuse its
///   name; `T` is the smoothed course's length.
/// * **Each glyph** is centred at its arc position (plus `offset`) and turned
///   to the chord across its own advance, not to the tangent at one point, so
///   a vertex inside a glyph does not snap it.
/// * **Refused** when two neighbours' angles differ by more than
///   [`LINE_LABEL_MAX_TURN`], when a glyph would stand more than a right angle
///   plus that turn from upright, when two neighbours' centres close below
///   [`LINE_LABEL_MIN_SPREAD`] of their spacing along the line, or when a
///   glyph's point on the course is more than [`LINE_LABEL_SMOOTH_ADV`]
///   advances from the raw run.
/// * **Upright:** if the window's chord points leftward (or straight up), the
///   window is laid along the reversed line instead, so a name never reads
///   upside down; a vertical run reads downward.
///
/// Pure and deterministic. Must never return glyphs off the line's own extent
/// (no extrapolation past an end) and never a partial label.
pub fn line_label_layout(line: &[(f64, f64)], advances: &[f64], offset: f64) -> Option<Vec<LineGlyph>> {
    line_label_layouts(line, advances, offset, 1).into_iter().next()
}

/// `LABEL_MANAGER_SCOPE.md` LM-6, "try other places along the line" (RustGIS PR #1411's idea, learned and not copied):
/// up to `max` placements of the name along `line`, in [`line_label_layout`]'s own rank order (straightest first, ties
/// nearest the middle), each passing every refusal that function states. The first is exactly [`line_label_layout`]'s
/// answer, so a caller that takes only the first changes nothing; a caller whose first place collides with something
/// already drawn may try the next. Candidate centres a quarter of the name apart overlap, so the placements returned
/// overlap each other: the caller keeps one. Empty when no place passes or `max` is 0. Pure and deterministic; must never
/// return a partial label or a duplicate placement.
pub fn line_label_layouts(line: &[(f64, f64)], advances: &[f64], offset: f64, max: usize) -> Vec<Vec<LineGlyph>> {
    let mut found: Vec<Vec<LineGlyph>> = Vec::new();
    if max == 0 {
        return found;
    }
    let mut pts: Vec<(f64, f64)> = Vec::with_capacity(line.len());
    for &p in line {
        if !(p.0.is_finite() && p.1.is_finite()) {
            return found;
        }
        if pts.last() != Some(&p) {
            pts.push(p);
        }
    }
    if pts.len() < 2 || advances.is_empty() || advances.iter().any(|a| !a.is_finite() || *a < 0.0) {
        return found;
    }
    let len: f64 = advances.iter().sum();
    // Glyphs are laid on a smoothed course of the run, not on the raw line (RustGIS's rule: a drawn river's
    // cell-scale wiggles would otherwise refuse every placement at the turn limit), and a course that strays too far
    // from the run is refused in `place_along`.
    let raw = pts;
    let mean = len / advances.len() as f64;
    let pts = smooth_course(&raw, mean);
    let cum = cumulative(&pts);
    let Some(&total) = cum.last() else { return found };
    // A relative slack so a line exactly one name long is not refused by a rounding.
    if len <= 0.0 || len > total * (1.0 + 1e-9) {
        return found;
    }
    let step = len / 4.0;
    let mut centres: Vec<f64> = Vec::new();
    let mut c = len / 2.0;
    while c <= total - len / 2.0 + 1e-9 {
        centres.push(c.min(total - len / 2.0));
        c += step;
    }
    centres.push(total / 2.0);
    let straight = |c: f64| {
        let (a, b) = (point_at(&pts, &cum, c - len / 2.0), point_at(&pts, &cum, c + len / 2.0));
        (b.0 - a.0).hypot(b.1 - a.1) / len
    };
    let mut ranked: Vec<(f64, f64, f64)> = centres.iter().map(|&c| (straight(c), (c - total / 2.0).abs(), c)).collect();
    // NaN cannot occur: every term is a finite length (checked above). `total_cmp` keeps the sort total anyway.
    ranked.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.total_cmp(&b.1)));
    let rev: Vec<(f64, f64)> = pts.iter().rev().copied().collect();
    let rcum = cumulative(&rev);
    for &(_, _, c) in &ranked {
        let (a, b) = (point_at(&pts, &cum, c - len / 2.0), point_at(&pts, &cum, c + len / 2.0));
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        // Reads leftward, or straight up: lay it along the reversed line, where it reads rightward or down.
        let flip = dx < -1e-9 * len || (dx.abs() <= 1e-9 * len && dy < 0.0);
        let placed = if flip {
            place_along(&rev, &rcum, total - c, advances, len, offset, &raw, mean)
        } else {
            place_along(&pts, &cum, c, advances, len, offset, &raw, mean)
        };
        // The middle is pushed once more after the quarter-step grid and may land on it: one place is one answer.
        if let Some(g) = placed
            && !found.contains(&g)
        {
            found.push(g);
            if found.len() >= max {
                break;
            }
        }
    }
    found
}

/// How far either side of a point the course is averaged, and how far the course may stray from the raw run, both in
/// the name's mean glyph advances (about half an em each, so two is about one letter height). A labelled judgement:
/// RustGIS smooths and bounds the stray too, but its window was not read; two advances smooth a drawn river's
/// cell-scale wiggle at the zooms where its name fits, and keep the name within a letter of its river.
pub const LINE_LABEL_SMOOTH_ADV: f64 = 2.0;

/// `pts` resampled every quarter of `mean` along its length and box-averaged over `LINE_LABEL_SMOOTH_ADV` advances
/// either side, the window shrinking symmetrically at the two ends so they stay put. `pts` itself when `mean` is not
/// positive. Pure.
fn smooth_course(pts: &[(f64, f64)], mean: f64) -> Vec<(f64, f64)> {
    if mean <= 0.0 {
        return pts.to_vec();
    }
    let cum = cumulative(pts);
    let total = cum[cum.len() - 1];
    let step = mean / 4.0;
    let n = (total / step).ceil() as usize;
    let samples: Vec<(f64, f64)> = (0..=n).map(|k| point_at(pts, &cum, (k as f64 * step).min(total))).collect();
    let half = (LINE_LABEL_SMOOTH_ADV * 4.0) as usize;
    let last = samples.len() - 1;
    (0..=last)
        .map(|i| {
            let w = half.min(i).min(last - i);
            let (mut x, mut y) = (0.0, 0.0);
            for p in &samples[i - w..=i + w] {
                x += p.0;
                y += p.1;
            }
            let k = (2 * w + 1) as f64;
            (x / k, y / k)
        })
        .collect()
}

/// The distance from `p` to the nearest point of the polyline `pts`. Pure.
fn distance_to_line(p: (f64, f64), pts: &[(f64, f64)]) -> f64 {
    pts.windows(2)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let l2 = dx * dx + dy * dy;
            let t = if l2 > 0.0 { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
            (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
        })
        .fold(f64::INFINITY, f64::min)
}

/// Running arc length at each vertex of `pts` (first `0`). Pure.
fn cumulative(pts: &[(f64, f64)]) -> Vec<f64> {
    let mut cum = Vec::with_capacity(pts.len());
    let mut acc = 0.0;
    cum.push(0.0);
    for w in pts.windows(2) {
        acc += (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
        cum.push(acc);
    }
    cum
}

/// The point at arc length `s` along `pts`, clamped to its two ends. Pure.
fn point_at(pts: &[(f64, f64)], cum: &[f64], s: f64) -> (f64, f64) {
    let s = s.clamp(0.0, cum[cum.len() - 1]);
    let i = cum.partition_point(|&c| c <= s).clamp(1, pts.len() - 1);
    let seg = cum[i] - cum[i - 1];
    let t = if seg > 0.0 { (s - cum[i - 1]) / seg } else { 0.0 };
    (pts[i - 1].0 + (pts[i].0 - pts[i - 1].0) * t, pts[i - 1].1 + (pts[i].1 - pts[i - 1].1) * t)
}

/// One candidate: the text centred at arc length `c` of the smoothed course `pts`, laid in its own direction under
/// [`line_label_layout`]'s refusals, plus one: a glyph whose point on the course is more than
/// [`LINE_LABEL_SMOOTH_ADV`] advances from the raw run `raw` (the course cut a bend). Pure.
#[allow(clippy::too_many_arguments)]
fn place_along(pts: &[(f64, f64)], cum: &[f64], c: f64, advances: &[f64], len: f64, offset: f64, raw: &[(f64, f64)], mean: f64) -> Option<Vec<LineGlyph>> {
    let start = c - len / 2.0;
    // A glyph narrower than a quarter of the mean advance (a thin `i`) still gets that much chord, so its angle
    // is a direction and not the noise of one vertex. A labelled judgement.
    let min_half = 0.125 * len / advances.len() as f64;
    let mut out: Vec<LineGlyph> = Vec::with_capacity(advances.len());
    let mut acc = start;
    let mut prev_mid = 0.0;
    for &adv in advances {
        let mid = acc + adv / 2.0;
        let half = (adv / 2.0).max(min_half);
        let (a, b) = (point_at(pts, cum, mid - half), point_at(pts, cum, mid + half));
        let angle = (b.1 - a.1).atan2(b.0 - a.0);
        if angle.abs() > std::f64::consts::FRAC_PI_2 + LINE_LABEL_MAX_TURN {
            return None;
        }
        let m = point_at(pts, cum, mid);
        if distance_to_line(m, raw) > LINE_LABEL_SMOOTH_ADV * mean {
            return None;
        }
        // The left normal of the direction `(cos, sin)` on a y-down plane is `(sin, -cos)`.
        let g = LineGlyph { x: m.0 + offset * angle.sin(), y: m.1 - offset * angle.cos(), angle };
        if let Some(p) = out.last() {
            let mut turn = angle - p.angle;
            if turn > std::f64::consts::PI {
                turn -= std::f64::consts::TAU;
            } else if turn < -std::f64::consts::PI {
                turn += std::f64::consts::TAU;
            }
            if turn.abs() > LINE_LABEL_MAX_TURN {
                return None;
            }
            let along = mid - prev_mid;
            if (g.x - p.x).hypot(g.y - p.y) < LINE_LABEL_MIN_SPREAD * along {
                return None;
            }
        }
        out.push(g);
        prev_mid = mid;
        acc += adv;
    }
    Some(out)
}

// The lines a lake's and a ridge's name follow (the rest of Ruling IT item 2): `labels/follow.rs`, a child module so
// this file's tests stay where they are.
/// The lines a lake's and a ridge's name follow (`labels/follow.rs`), kept as a child module so this file's tests stay where they are.
mod follow;
pub use follow::{crest_line, lake_axis_line, FollowLine, CREST_KEEP_FRAC, CREST_MAX_STEPS, LAKE_AXIS_MIN_ELONGATION, LAKE_AXIS_SMOOTH_BINS, LAKE_AXIS_WIDE_FRAC};
pub(crate) use follow::seam_shift;
// Ruling JI: the major mountain ranges whose generated names follow their spine.
/// The major mountain ranges whose generated names follow their spine (Ruling JI; `labels/range.rs`).
mod range;
pub use range::{range_features, range_min_len_km, RangeFeature, RANGE_MIN_ELONGATION, RANGE_MIN_LEN_KM, RANGE_MIN_LEN_MAP_FRAC, RANGE_MIN_M};

// ---------------------------------------------------------------------------
// Box geometry
// ---------------------------------------------------------------------------

/// The view state a label's box depends on: grid width, raw zoom and the icon scale `_civLabelBox` reads. A value object so a
/// box is a pure function of its inputs; the caller must pass the same zoom the renderer used, or a handle will not sit on its label.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LabelViewEnv {
    /// `GW`, the grid width in cells.
    pub grid_w: usize,
    /// `viewT.scale`, the raw zoom before `_civZoomK`'s clamp.
    ///
    /// **This port's shell does not pass `viewT.scale`.** `label_handles`'
    /// callers (`cartography_workspace.gd`, three sites) pass
    /// `viewport_host.gd::zoom()` -- the *deep* camera zoom, whose ceiling is
    /// `max(64, width_km / ZOOM_TARGET_SPAN_KM)`. In the reference the two are
    /// different numbers: `viewT.scale` stays at 1 under Tiled LOD and the
    /// deep zoom lives in `_lodZoom`, which is why `_civZoomK`'s upper clamp
    /// is free there. Here it is not free -- see [`civ_zoom_k`] for what
    /// saturates.
    pub zoom_scale: f64,
    /// `state.viz.civIconScale`.
    pub icon_scale: f64,
}

impl Default for LabelViewEnv {
    /// The engine-neutral defaults: a 512-cell-wide grid at zoom 1 and icon scale 1,
    /// neutral values. A caller that knows the real grid width must
    /// override `grid_w`, since the font size scales with it.
    fn default() -> Self {
        LabelViewEnv { grid_w: 512, zoom_scale: 1.0, icon_scale: 1.0 }
    }
}

/// `_civZoomK()` (reference line 14980) — the reciprocal of the zoom, clamped
/// to `[0.35, 5]` first, so screen-constant elements stop growing without
/// bound at either extreme.
///
/// # The shell dropped the upper clamp and this copy keeps it
///
/// Recorded 2026-09-01, having been an undisclosed divergence. There are
/// three ports of this one reference function: here, `cartalith-assets`'
/// `manual::civ_zoom_k` (an identical copy, for the reason its own doc
/// gives), and `godot-project/map_overlay.gd::_civ_zoom_k`, which is
/// `1.0 / maxf(_camera_zoom, 0.35)` -- **no `min(5, ...)`**, deliberately,
/// since 2026-08-24. That decision is measured and sound on its own terms:
/// the shell's zoom really does run past 5, and the clamp turned every pin
/// and glyph into magnified mush at deep zoom.
///
/// The consequence for *this* copy is the part that was never written down.
/// Above `zoom_scale == 5` the term saturates at `0.2` here while the
/// shell's keeps shrinking, so anything the engine sizes off it --
/// [`label_font_size`], [`label_box`]'s `side`, and through them
/// `label_handles`' handle radii -- describes a label larger than the one
/// the shell draws, and the gap widens with depth.
///
/// **The clamp is not removed here, and should not be.** It is what
/// `_civLabelBox` does, [`LabelViewEnv::zoom_scale`] documents the input as
/// `viewT.scale` (which never reaches 5 in the reference), and this module's
/// own `zoom_k_clamps_at_both_ends` test pins it. The honest fix is on the
/// caller's side of the boundary -- either the shell passes a
/// `viewT.scale`-equivalent, or handle geometry is read back from the engine
/// instead of being redrawn from a second formula. Until one of those lands,
/// treat engine-computed label geometry as faithful only for
/// `zoom_scale <= 5`.
pub fn civ_zoom_k(zoom_scale: f64) -> f64 {
    1.0 / zoom_scale.clamp(0.35, 5.0)
}

/// The rendered font size in pixels for a label — `_civLabelBox`'s `fsz`.
///
/// Needed **before** the text can be measured (the caller measures at
/// `fsz as i32` px, matching the reference's `${fsz|0}px`), which is why it is
/// public separately from [`label_box`].
///
/// **This is not the size this port's shell draws a label at.**
/// `map_overlay.gd`'s `_label_font_px` computes its own -- `size *
/// (rect.size.x / GW) / LABEL_ZOOM_BASE_PX_PER_CELL`, clamped to
/// `[LABEL_FONT_PX_MIN, LABEL_FONT_PX_MAX]` -- and never calls this. Two
/// formulas over one quantity, so the hit box and the on-canvas handles are
/// sized against a label nobody renders wherever they disagree;
/// [`civ_zoom_k`]'s note names the widest source of disagreement. Disclosed
/// 2026-09-01: choosing one owner for the number is a change on both sides of
/// the gdext boundary, not a change here.
pub fn label_font_size(lb: &MapLabel, env: &LabelViewEnv) -> f64 {
    let base = f64::max(1.0, env.grid_w as f64 / 512.0) * env.icon_scale;
    let lsc = match lb.size_mode {
        LabelSizeMode::Fixed => base,
        LabelSizeMode::Zoom => base * civ_zoom_k(env.zoom_scale),
    };
    let size = if lb.size == 0.0 { DEFAULT_LABEL_SIZE } else { lb.size };
    f64::max(9.0, size * lsc)
}

/// The line-box multiple a label's height is taken at — `_civLabelBox`'s own
/// `fsz * 1.3`, shared with [`label_cull_rect`] and restated by
/// `map_overlay.gd::_seed_label_occupancy` (`h = font_px * 1.3`).
pub const LABEL_BOX_LINE_HEIGHT: f64 = 1.3;

/// A label's screen box — `_civLabelBox`'s return value: anchor, hit-box side and font size in screen pixels. The hit box is a
/// square (`side`, the full width, not the half-side); hit-testing compares against `side / 2` on each axis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LabelBox {
    pub px: f64,
    pub py: f64,
    /// The **full** side of the square hit box; hit-testing compares against
    /// `side / 2` on each axis.
    pub side: f64,
    pub fsz: f64,
}

/// `_civLabelBox(lb)` with the default identity mapping `(x+0.5, y+0.5)`.
///
/// `meas_w` is `measureText(lb.name).width` at [`label_font_size`]'s truncated
/// size. The reference's own note on why the box is measured rather than a
/// fixed circle: it *"fixes the old fixed-radius-circle hit-test that missed a
/// large/arched label's actual rendered footprint and fell through to 'add a
/// new label.'"*
pub fn label_box(lb: &MapLabel, env: &LabelViewEnv, meas_w: f64) -> LabelBox {
    label_box_at(lb.x + 0.5, lb.y + 0.5, lb, env, meas_w)
}

/// `_civLabelBox(lb, toScreenFn)` — the render-time call site, which supplies
/// its own LOD-aware screen mapping. Hit-testing always uses [`label_box`]'s
/// identity mapping, because label editing is gated off while LOD is on.
pub fn label_box_at(px: f64, py: f64, lb: &MapLabel, env: &LabelViewEnv, meas_w: f64) -> LabelBox {
    let fsz = label_font_size(lb, env);
    let side = f64::max(meas_w, fsz * LABEL_BOX_LINE_HEIGHT) * 1.25;
    LabelBox { px, py, side, fsz }
}

// ---------------------------------------------------------------------------
// Hit testing
// ---------------------------------------------------------------------------

/// A circular on-canvas handle or button: centre and radius in screen pixels. Hit-testing against it is a distance comparison
/// (inclusive, with the slack the caller passes); the corners of its bounding square do not count.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HandleCircle {
    pub x: f64,
    pub y: f64,
    pub r: f64,
}

impl HandleCircle {
    /// True when (px, py) lies within `r * slack` of the centre (inclusive). The
    /// slack is 1.0 for the drawn handles and [`LABEL_BUTTON_SLACK`] for the check
    /// and cross buttons; it widens the tap target, never the drawn circle.
    fn hit(&self, px: f64, py: f64, slack: f64) -> bool {
        js_hypot(px - self.x, py - self.y) <= self.r * slack
    }
}

/// The transient on-canvas controls the renderer publishes for the selected
/// label, all `None` when nothing is selected.
///
/// The order these are tested in is load-bearing and is the reference's:
/// resize, then rotate, then arc, then the ✓/✗ buttons, and only then the
/// label boxes. A handle sitting over another label's box must win.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LabelHandles {
    pub resize: Option<HandleCircle>,
    pub rotate: Option<HandleCircle>,
    pub arc: Option<HandleCircle>,
    pub check: Option<HandleCircle>,
    pub cross: Option<HandleCircle>,
}

/// What `_civLabelHitTest` found: which handle or button, or the label body. The variants map one to one onto the reference's
/// string results; a caller must handle every one, and must never treat a miss as a hit on the label.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabelHitKind {
    /// `'handle'` — the resize handle.
    Resize,
    /// `'rotateHandle'`.
    Rotate,
    /// `'arcHandle'`.
    Arc,
    /// `'check'` — confirm.
    Check,
    /// `'cross'` — cancel.
    Cross,
    /// `'box'` — the label's own rendered footprint.
    Box,
}

/// A hit, with the label index for [`LabelHitKind::Box`] only (the handle
/// kinds carry their own label reference in the reference, which the caller
/// here already knows because it armed them).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LabelHit {
    pub kind: LabelHitKind,
    pub index: Option<usize>,
}

/// The slack multiplier on the ✓/✗ buttons' radius (`b.check.r * 1.3`) — a
/// deliberately fatter tap target than the drawn circle.
pub const LABEL_BUTTON_SLACK: f64 = 1.3;

/// `_civLabelHitTest(px, py)` (reference line 15296).
///
/// `boxes` must be parallel to `labels` (the caller measured them). Labels are
/// scanned **back to front**, so the most recently added label wins an overlap
/// — the same "topmost wins" rule the renderer's draw order implies.
pub fn label_hit_test(
    boxes: &[LabelBox],
    handles: &LabelHandles,
    px: f64,
    py: f64,
) -> Option<LabelHit> {
    let no_index = |kind| Some(LabelHit { kind, index: None });
    if let Some(h) = handles.resize
        && h.hit(px, py, 1.0)
    {
        return no_index(LabelHitKind::Resize);
    }
    if let Some(h) = handles.rotate
        && h.hit(px, py, 1.0)
    {
        return no_index(LabelHitKind::Rotate);
    }
    if let Some(h) = handles.arc
        && h.hit(px, py, 1.0)
    {
        return no_index(LabelHitKind::Arc);
    }
    if let Some(b) = handles.check
        && b.hit(px, py, LABEL_BUTTON_SLACK)
    {
        return no_index(LabelHitKind::Check);
    }
    if let Some(b) = handles.cross
        && b.hit(px, py, LABEL_BUTTON_SLACK)
    {
        return no_index(LabelHitKind::Cross);
    }
    for (k, b) in boxes.iter().enumerate().rev() {
        if (px - b.px).abs() <= b.side / 2.0 && (py - b.py).abs() <= b.side / 2.0 {
            return Some(LabelHit { kind: LabelHitKind::Box, index: Some(k) });
        }
    }
    None
}

// ---------------------------------------------------------------------------
// The edit session
// ---------------------------------------------------------------------------

/// The seven revertible fields — `_civLabelEditSnapshot`'s exact contents.
/// `x`/`y` are deliberately absent.
#[derive(Debug, Clone, PartialEq)]
pub struct LabelStyleSnapshot {
    pub name: String,
    pub angle: f64,
    pub arc: f64,
    pub size: f64,
    pub font: String,
    pub color: String,
    pub size_mode: LabelSizeMode,
}

impl LabelStyleSnapshot {
    /// Capture the label's style fields (not its position) at the moment editing
    /// begins. A stored size of 0 reads as [`DEFAULT_LABEL_SIZE`] and an unset font
    /// or colour as its default, so a later cancel restores concrete values.
    fn of(lb: &MapLabel) -> Self {
        LabelStyleSnapshot {
            name: lb.name.clone(),
            angle: lb.angle,
            arc: lb.arc,
            size: if lb.size == 0.0 { DEFAULT_LABEL_SIZE } else { lb.size },
            font: lb.font_or_default().to_string(),
            color: lb.color_or_default().to_string(),
            size_mode: lb.size_mode,
        }
    }
}

/// `_civSelectedLabel` + `_civLabelEditSnapshot`, as one value. Why one value: selection and snapshot must never disagree (a
/// snapshot without a selection, or the reverse), so every transition goes through its methods.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LabelEditSession {
    selected: Option<usize>,
    snapshot: Option<LabelStyleSnapshot>,
}

impl LabelEditSession {
    /// An idle session: nothing selected, no snapshot.
    pub fn new() -> Self {
        Self::default()
    }

    /// The index currently being edited, if any. An index into the caller's label list; the session does not own the labels.
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// The snapshot [`LabelEditSession::cancel`] would restore: the label's style at the moment it was selected, or `None` when idle.
    pub fn snapshot(&self) -> Option<&LabelStyleSnapshot> {
        self.snapshot.as_ref()
    }

    /// `_civSelectLabel(lb)`.
    ///
    /// Re-selecting the label that is **already** selected is a no-op, which is
    /// the whole point: the reference's own comment says the snapshot is taken
    /// *"once per edit session (re-clicking/dragging an ALREADY-selected label
    /// does not retake the snapshot, so ✗ always reverts back to how it looked
    /// when the session started, not just the most recent tweak)."*
    /// Selecting `None` always clears, even from `None`.
    pub fn select(&mut self, labels: &[MapLabel], index: Option<usize>) {
        if let Some(i) = index {
            if self.selected == Some(i) {
                return;
            }
            self.selected = Some(i);
            self.snapshot = labels.get(i).map(LabelStyleSnapshot::of);
        } else {
            self.selected = None;
            self.snapshot = None;
        }
    }

    /// `_civConfirmLabel()` — keep the edits, end the session. Drops the snapshot, so a later `cancel` has nothing to restore.
    pub fn confirm(&mut self) {
        self.snapshot = None;
        self.selected = None;
    }

    /// `_civCancelLabel()` — restore the seven style fields from the snapshot
    /// and end the session. The label's **position is not restored**: dragging
    /// to reposition committed immediately.
    ///
    /// Returns whether anything was actually reverted.
    pub fn cancel(&mut self, labels: &mut [MapLabel]) -> bool {
        let reverted = match (self.selected, self.snapshot.take()) {
            (Some(i), Some(snap)) => match labels.get_mut(i) {
                Some(lb) => {
                    lb.name = snap.name;
                    lb.angle = snap.angle;
                    lb.arc = snap.arc;
                    lb.size = snap.size;
                    lb.font = Some(snap.font);
                    lb.color = Some(snap.color);
                    lb.size_mode = snap.size_mode;
                    true
                }
                None => false,
            },
            _ => false,
        };
        self.selected = None;
        reverted
    }
}

// ---------------------------------------------------------------------------
// Handle drag math
// ---------------------------------------------------------------------------

/// The resize handle: `size = clamp(startSize * dist / startDist, 8, 48)`,
/// with `dist` floored at 1 so a drag onto the label's own centre does not
/// divide the size to nothing.
///
/// Transcribed from the pointer-move handler (reference lines 9686-9689), not
/// sliced — it is inline in a DOM event listener, not a callable function.
pub fn label_resize_size(start_size: f64, cx: f64, cy: f64, gx: f64, gy: f64, start_dist: f64) -> f64 {
    let dist = f64::max(1.0, js_hypot(gx + 0.5 - cx, gy + 0.5 - cy));
    (start_size * dist / start_dist).clamp(LABEL_SIZE_MIN, LABEL_SIZE_MAX)
}

/// The rotate handle: the whole-label angle in degrees, recomputed
/// **absolutely** every move rather than relative to a grab angle — the
/// reference's own note says this matches how a corner-resize handle behaves
/// in an office app.
///
/// The derivation, from the reference's comment: for `ctx.rotate(θ)`, a point
/// at local `(0, -1)` (straight up, the handle's neutral direction) maps to
/// world `(sinθ, -cosθ)`; solving for θ from a world delta gives
/// `atan2(wx, -wy)`, equivalently `atan2(wy, wx) + 90°`. Normalised to
/// `[-180, 180]`.
///
/// Transcribed (reference lines 9698-9702).
pub fn label_rotate_deg(cx: f64, cy: f64, gx: f64, gy: f64) -> f64 {
    let wx = gx + 0.5 - cx;
    let wy = gy + 0.5 - cy;
    let deg = js_atan2(wy, wx) * 180.0 / std::f64::consts::PI + 90.0;
    ((deg + 180.0) % 360.0 + 360.0) % 360.0 - 180.0
}

/// The arc/curve handle: bows the label per `drawArcLabel`'s
/// *"+ = dome, - = valley"* convention.
///
/// The handle sits at local `(0, -side/2)`. The pointer is inverse-rotated
/// into the label's own frame by `angle` — **captured at grab time**, since
/// letting it track a changing angle mid-drag would make the two handles fight
/// — and the local-Y delta from neutral maps to arc, dragging up (more
/// negative `ly`) giving a more positive (dome) arc.
///
/// Transcribed (reference lines 9711-9716).
pub fn label_arc_value(cx: f64, cy: f64, grab_angle_deg: f64, side: f64, gx: f64, gy: f64) -> f64 {
    let wx = gx + 0.5 - cx;
    let wy = gy + 0.5 - cy;
    let th = grab_angle_deg * std::f64::consts::PI / 180.0;
    let ly = -wx * js_sin(th) + wy * js_cos(th);
    let neutral_ly = -side / 2.0;
    let drag_range = f64::max(20.0, side * 0.9);
    ((neutral_ly - ly) / drag_range).clamp(-1.0, 1.0)
}

// ===========================================================================
// The five label classes, their typography, and the generated labelling pass
// ===========================================================================
//
// `LARGE_ITEM_RULINGS.md`, owner ruling 2026-08-31, "CARTO ▸ Labels: the whole
// panel — all three steps, in order": (1) a `label_class` field on `MapLabel`,
// (2) a generated labelling pass emitting per-class placements, (3) a per-class
// typography record carrying size/halo/tracking.
//
// Everything above this line is a port of the reference. **Everything below it
// is not**, and cannot be: the reference has no label classes, no generated
// labelling pass and no per-class typography — `state.labels` is a flat array
// every entry of which got there through `_labelMode`'s click handler. The
// design that does describe those three things is the DCC prototype
// (`ENV:698`-`721`, `parts.js:363`/`:376`-`:398`), and the numeric values below
// are transcribed from it rather than invented here. Nothing in this section is
// golden-parity constrained, because there is no reference behaviour to match.
//
// ## The collision culler, and the one number it has to be given
//
// The same ruling files *"Label collision culling — build with the labelling
// pass. Measure-and-suppress rides in the same pass that places labels"*, and
// [`generate_labels`] is where it rides: [`LabelRect`], [`LabelCullMetrics`]
// and [`label_cull_rect`] below are its geometry, and
// [`LabelClassCount::suppressed`] is what it reports through.
//
// It needed one thing this module cannot have (see the header: glyph advances
// belong to the loaded font) and it takes that as an input rather than
// pretending to know it — [`LabelCullMetrics::advance_ratio`], a *mean* advance
// per glyph as a fraction of the font size. That makes every box here an
// estimate, and it is labelled an estimate everywhere it surfaces rather than
// dressed up as a measurement. What it is not is a guess: the shell measures
// the ratio off the font it actually draws with and sends it
// (`cartography_workspace.gd::_label_advance_ratio`).

/// One of the design's five typographic label classes (`parts.js:363`'s `CL`).
///
/// Ordered as the design lists them, largest-reading class first, and that
/// order is load-bearing twice: [`generate_labels`] emits in it, so a
/// continental name is drawn under a settlement name rather than over it, and
/// [`LabelClass::index`] indexes every `[T; 5]` table in this section.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Hash)]
pub enum LabelClass {
    Continental,
    Region,
    /// The default for a hand-placed label — `parts.js:378`'s own fallback.
    #[default]
    Settlement,
    Water,
    Landmark,
}

/// Every class, in drawing order.
pub const LABEL_CLASSES: [LabelClass; 5] =
    [LabelClass::Continental, LabelClass::Region, LabelClass::Settlement, LabelClass::Water, LabelClass::Landmark];

impl LabelClass {
    /// The stable key crossing the gdext boundary. Never shown to a user.
    pub const fn key(self) -> &'static str {
        match self {
            LabelClass::Continental => "continental",
            LabelClass::Region => "region",
            LabelClass::Settlement => "settlement",
            LabelClass::Water => "water",
            LabelClass::Landmark => "landmark",
        }
    }

    /// The row label the dock draws (`parts.js:363`).
    pub const fn label(self) -> &'static str {
        match self {
            LabelClass::Continental => "Continental",
            LabelClass::Region => "Region",
            LabelClass::Settlement => "Settlement",
            LabelClass::Water => "Water",
            LabelClass::Landmark => "Landmark",
        }
    }

    /// Position in [`LABEL_CLASSES`] and in every `[T; 5]` table here.
    pub const fn index(self) -> usize {
        match self {
            LabelClass::Continental => 0,
            LabelClass::Region => 1,
            LabelClass::Settlement => 2,
            LabelClass::Water => 3,
            LabelClass::Landmark => 4,
        }
    }

    /// `None` for an unrecognised key — including the empty string a project
    /// archive written before this field existed deserialises to, which is why
    /// callers resolve `None` to [`LabelClass::default`] rather than failing.
    pub fn from_key(key: &str) -> Option<Self> {
        LABEL_CLASSES.into_iter().find(|c| c.key() == key)
    }
}

/// A class's type spec — the three dials the design draws under the class list
/// plus the two fixed attributes that are not dials.
///
/// `parts.js:363`'s `spec` column is the compact form of exactly this:
/// `26/2.5 · .28 em` reads size / halo / tracking.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LabelTypography {
    /// Nominal glyph size in px. The design's slider domain is
    /// [`LABEL_CLASS_SIZE_RANGE`].
    pub size: f64,
    /// Halo (outline) width in px **at [`size`](Self::size)**, not at the
    /// rendered size — see [`LabelTypography::halo_px`], which is what a
    /// renderer should call.
    pub halo: f64,
    /// Letter spacing in em. Applied by the renderer, for the reason this
    /// module's header gives: glyph advances belong to the loaded font, so
    /// there is nothing here to add them to.
    pub tracking: f64,
    /// `parts.js:363`'s water row is the only one whose spec says `italic`.
    pub italic: bool,
    /// The class's ink, straight from the design's own swatch column
    /// (`ENV:702`). Literals, deliberately: `#a9adb0` and `#6f9fb5` are not in
    /// the shell's token palette and routing them through it would substitute
    /// the nearest token.
    pub ink: &'static str,
}

impl LabelTypography {
    /// The halo width to stroke at an actual rendered `font_px`.
    ///
    /// The design states one halo px figure per class, measured at that class's
    /// own nominal [`size`](Self::size); a label drawn at another size (zoom
    /// mode, or a size override) needs the halo to travel with it, or a
    /// zoomed-out continental name ends up with an outline thicker than its
    /// stems. So the stored figure is used as a *ratio* of the nominal size.
    ///
    /// Floored at 1 px exactly as [`arc_label_line_width`] floors the
    /// reference's own halo — a sub-pixel outline does not survive
    /// rasterisation. `halo == 0` is the design's own "no halo" end of the
    /// slider ([`LABEL_CLASS_HALO_RANGE`] starts at 0) and returns `0`, not the
    /// floor: the floor exists to keep a halo visible, not to force one on.
    pub fn halo_px(&self, font_px: f64) -> f64 {
        if self.halo <= 0.0 || self.size <= 0.0 {
            return 0.0;
        }
        f64::max(1.0, font_px * self.halo / self.size)
    }

    /// Extra advance in px after each glyph at an actual rendered `font_px`.
    pub fn tracking_px(&self, font_px: f64) -> f64 {
        font_px * self.tracking
    }

    /// Write one of the three dials, clamped to its design range. Returns the
    /// stored value, or `None` for an unknown field or a non-finite input —
    /// the same "never let a NaN in" rule every setter at this port's bridge
    /// layer follows.
    pub fn set_field(&mut self, field: &str, value: f64) -> Option<f64> {
        if !value.is_finite() {
            return None;
        }
        let (slot, range) = match field {
            "size" => (&mut self.size, LABEL_CLASS_SIZE_RANGE),
            "halo" => (&mut self.halo, LABEL_CLASS_HALO_RANGE),
            "tracking" => (&mut self.tracking, LABEL_CLASS_TRACKING_RANGE),
            _ => return None,
        };
        *slot = value.clamp(range.0, range.1);
        Some(*slot)
    }
}

/// The design's own slider domains, read off the inverse maps in
/// `parts.js:383`-`:385`: `size` is `Math.round(8 + p*26)`, `halo` is `p*4`,
/// `track` is `p*0.4`.
pub const LABEL_CLASS_SIZE_RANGE: (f64, f64) = (8.0, 34.0);
/// Halo slider domain in px: `p * 4` for `p` in `[0, 1]` (`parts.js:383`-`:385`).
/// Zero is a real setting meaning "no halo".
pub const LABEL_CLASS_HALO_RANGE: (f64, f64) = (0.0, 4.0);
/// Tracking slider domain in em: `p * 0.4` for `p` in `[0, 1]` (`parts.js:383`-`:385`).
pub const LABEL_CLASS_TRACKING_RANGE: (f64, f64) = (0.0, 0.40);

/// `parts.js:363`'s `CL` table, transcribed. Indexed by
/// [`LabelClass::index`].
///
/// **The design's per-class *counts* are not here**, and must not be added:
/// `4 · 11 · 48 · 22 · 37` is the prototype's mock data over its mock world.
/// The real counts come from [`generate_labels`] running over the real one.
pub const LABEL_TYPOGRAPHY_DEFAULTS: [LabelTypography; 5] = [
    LabelTypography { size: 26.0, halo: 2.5, tracking: 0.28, italic: false, ink: "#e0a34a" },
    LabelTypography { size: 18.0, halo: 2.0, tracking: 0.20, italic: false, ink: "#c8cbcd" },
    LabelTypography { size: 13.0, halo: 1.5, tracking: 0.06, italic: false, ink: "#a9adb0" },
    LabelTypography { size: 15.0, halo: 1.5, tracking: 0.14, italic: true, ink: "#6f9fb5" },
    LabelTypography { size: 11.0, halo: 1.2, tracking: 0.06, italic: false, ink: "#8d9296" },
];

/// This class's shipped type spec.
pub const fn label_typography_default(class: LabelClass) -> LabelTypography {
    LABEL_TYPOGRAPHY_DEFAULTS[class.index()]
}

// ---------------------------------------------------------------------------
// The generated pass
// ---------------------------------------------------------------------------

/// A label's axis-aligned footprint in **grid-cell** space, centred on the
/// label's own point — the unit the culler compares in.
///
/// Cell space, not screen space, and that is what makes a zoom-independent
/// pass able to answer a screen-space question at all. `map_overlay.gd` sizes a
/// zoom-mode label at `px = size * ppc / LABEL_ZOOM_BASE_PX_PER_CELL` where
/// `ppc` is the live pixels-per-cell, so its width in *cells* is
/// `px * ratio / ppc = size * ratio / LABEL_ZOOM_BASE_PX_PER_CELL` — the live
/// zoom cancels out exactly. Two zoom-mode labels that overlap at one zoom
/// overlap at every zoom, so there is one answer and the pass may compute it
/// without a camera.
///
/// Two things break that invariance and are stated rather than hidden:
/// `_label_font_px`'s `[LABEL_FONT_PX_MIN, LABEL_FONT_PX_MAX]` clamp, which
/// bites at any small fit (8 px floor at 0.464 px/cell on a 2048 grid) and is
/// modelled whenever [`LabelCullMetrics::px_per_cell`] is known, and [`LabelSizeMode::Fixed`], whose cell footprint
/// really does shrink as you zoom in — [`label_cull_rect`] measures a fixed
/// label at the one zoom where the two modes agree.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LabelRect {
    pub cx: f64,
    pub cy: f64,
    pub w: f64,
    pub h: f64,
}

impl LabelRect {
    /// True when the two boxes share any area. Touching edges do not count.
    ///
    /// **A non-finite box never overlaps anything**, which is deliberate and is
    /// the NaN rule this workspace applies everywhere: `<` is false on NaN, so
    /// an unmeasurable label falls through to *drawn*. Culling is a
    /// simplification of the map and must fail towards showing the name, not
    /// towards silently deleting it.
    pub fn overlaps(&self, other: &LabelRect) -> bool {
        (self.cx - other.cx).abs() * 2.0 < self.w + other.w
            && (self.cy - other.cy).abs() * 2.0 < self.h + other.h
    }
}

/// The mean glyph advance as a fraction of the font size, used when the caller
/// supplies none.
///
/// Half an em is the standard rule of thumb for mixed-case Latin text and is
/// deliberately a round number: a spuriously precise default would read as a
/// measurement of a font this crate has never seen. The shell replaces it with
/// a real measurement of its own face.
pub const DEFAULT_LABEL_ADVANCE_RATIO: f64 = 0.5;

/// What [`label_cull_rect`] needs to turn a name into a box, and — being
/// `Some` — the switch that turns culling on at all.
///
/// Every field mirrors a constant on the renderer's side of the boundary and
/// says which, because two numbers over one quantity is how this module's
/// `civ_zoom_k`/`_civ_zoom_k` disagreement started.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LabelCullMetrics {
    /// Mean glyph advance / font px. [`DEFAULT_LABEL_ADVANCE_RATIO`] until a
    /// caller measures its own font.
    pub advance_ratio: f64,
    /// Line-box height as a multiple of the font size —
    /// [`LABEL_BOX_LINE_HEIGHT`], which is `map_overlay.gd`'s own
    /// `h = font_px * 1.3`.
    pub line_height: f64,
    /// `map_overlay.gd::LABEL_ZOOM_BASE_PX_PER_CELL`. A zoom-mode label's font
    /// px is `size * ppc / this`, so this is the divisor that survives when
    /// `ppc` cancels; see [`LabelRect`].
    pub zoom_base_px_per_cell: f64,
    /// The shell's **local** pixels-per-cell at the fit the labels are generated
    /// for — `map_overlay.gd::label_px_per_cell()` (`displayed_rect().size.x /
    /// _gw`), never the camera zoom. `Some(p)` makes the box follow the drawn
    /// font exactly, **including its `[LABEL_FONT_PX_MIN, LABEL_FONT_PX_MAX]`
    /// clamp and truncation** (`_label_font_px`): at a small `p` the drawn font
    /// sits on the floor while a pure `size * p / base` model keeps shrinking,
    /// so the culler believed two names fitted that collided on screen
    /// (measured at 0.464 px/cell, 2048 grid: 5 px boxes against 10 px
    /// drawn text).
    ///
    /// **`None` is "unknown", not a plausible number.** It keeps the legacy
    /// unclamped model, in which `p` cancels (see [`LabelRect`]); a non-positive
    /// or non-finite `Some` is treated the same way. The engine default stays
    /// `None` because only the shell knows its own fit — every caller that is
    /// not the shell (golden tests, headless callers) is byte-identical to
    /// before this field existed.
    pub px_per_cell: Option<f64>,
}

impl Default for LabelCullMetrics {
    /// Culling metrics at the shipped values: half an em of advance per glyph
    /// ([`DEFAULT_LABEL_ADVANCE_RATIO`]), the renderer's 1.3 line box
    /// ([`LABEL_BOX_LINE_HEIGHT`]) and 2 px per cell at the base fit, which
    /// `map_overlay.gd` restates and must be kept in step with.
    fn default() -> Self {
        LabelCullMetrics {
            advance_ratio: DEFAULT_LABEL_ADVANCE_RATIO,
            line_height: LABEL_BOX_LINE_HEIGHT,
            zoom_base_px_per_cell: 2.0,
            px_per_cell: None,
        }
    }
}

/// `map_overlay.gd::LABEL_FONT_PX_MIN`: the floor on a label's NOMINAL font px
/// (a judgement constant there, kept legible at tiny fits). **That file owns the
/// value**; `cartalith-godot`'s `SHELL_LABEL_FONT_PX_MIN` mirrors it too and a
/// test there pins the two copies to each other and to the literal.
pub const LABEL_FONT_PX_MIN: f64 = 8.0;
/// `map_overlay.gd::LABEL_FONT_PX_MAX`: the ceiling on the nominal font px (a
/// judgement constant; that file owns the value). See [`LABEL_FONT_PX_MIN`].
pub const LABEL_FONT_PX_MAX: f64 = 96.0;

/// One label's estimated footprint, in cells.
///
/// `tracking` is the label's **class's** tracking, which is how the renderer
/// resolves it too (`labels_render_list` stamps `tracking_em` from the class on
/// hand-placed and generated labels alike), so a hand-placed label is measured
/// the way it is drawn.
///
/// The box is centred on `(lb.x, lb.y)` — `map_overlay.gd::_point_to_screen`'s
/// frame, without [`label_box`]'s `+0.5`. The half-cell is uniform across every
/// box the culler compares, so it cancels in [`LabelRect::overlaps`]; using the
/// renderer's frame keeps the numbers comparable to what is on screen.
///
/// **`arc` is not modelled.** An arched label's glyphs bow outside this
/// rectangle. Generated labels are never arched ([`generate_labels`] leaves
/// `arc` at 0), so this only under-covers a hand-placed label the user bowed,
/// and it under-covers towards drawing.
pub fn label_cull_rect(lb: &MapLabel, tracking: f64, m: &LabelCullMetrics) -> LabelRect {
    let n = lb.name.chars().count() as f64;
    let size = if lb.size == 0.0 { DEFAULT_LABEL_SIZE } else { lb.size };
    // A degenerate base would hand the culler an infinity, and an infinite box
    // suppresses the entire map. Fall back rather than divide.
    let base = if m.zoom_base_px_per_cell > 0.0 {
        m.zoom_base_px_per_cell
    } else {
        LabelCullMetrics::default().zoom_base_px_per_cell
    };
    let advance = f64::max(0.0, m.advance_ratio);
    let (mut w, mut h) = match m.px_per_cell.filter(|p| p.is_finite() && *p > 0.0) {
        // The drawn font, as `_label_font_px` computes it: nominal size, clamped,
        // then truncated (`int(clampf(..))`; the floor is positive so `floor`
        // agrees). A zoom-mode label's nominal size follows the fit; a fixed one
        // holds `size` px on screen -- measured at camera zoom 1, where its
        // `_label_unit()` is 1 and the two modes agree (see [`LabelRect`]).
        Some(ppc) => {
            let nominal = match lb.size_mode {
                LabelSizeMode::Fixed => size,
                LabelSizeMode::Zoom => size * ppc / base,
            };
            let fpx = nominal.clamp(LABEL_FONT_PX_MIN, LABEL_FONT_PX_MAX).floor();
            // Pixels over pixels-per-cell is cells, the frame the boxes live in.
            (fpx * (n * advance + tracking * f64::max(0.0, n - 1.0)) / ppc, fpx * m.line_height / ppc)
        }
        // Legacy: unclamped, `ppc` cancelled out.
        None => (
            size * (n * advance + tracking * f64::max(0.0, n - 1.0)) / base,
            size * m.line_height / base,
        ),
    };
    // The rotated box's own AABB. Skipped at angle 0 so the common path — every
    // generated label, and every hand-placed one nobody turned — stays exact
    // rather than passing through a sin/cos that returns 1.0 and 0.0 the long
    // way round.
    if lb.angle != 0.0 && lb.angle.is_finite() {
        let rad = lb.angle.to_radians();
        let (s, c) = (cartalith_jsmath::js_sin(rad).abs(), cartalith_jsmath::js_cos(rad).abs());
        let (w0, h0) = (w, h);
        w = w0 * c + h0 * s;
        h = w0 * s + h0 * c;
    }
    LabelRect { cx: lb.x, cy: lb.y, w, h }
}

/// One thing in the world that could carry a name, before the pass decides
/// whether it gets one.
///
/// Deliberately not any of the five entity types it is built from: the pass
/// needs a class, a string, a point and a rank, and taking whole records would
/// couple the labelling layer to the shape of five unrelated ones.
#[derive(Debug, Clone, PartialEq)]
pub struct LabelCandidate {
    pub class: LabelClass,
    pub name: String,
    /// Grid-cell coordinates, the same frame [`MapLabel::x`]/`y` use.
    pub x: f64,
    pub y: f64,
    /// Rank **within the class**, larger first. Never compared across classes:
    /// a continent's cell count and a landmark's `0..1` importance are not the
    /// same quantity and the pass never puts them on one scale.
    pub weight: f64,
}

/// What the pass was asked to place: which label classes are on and the per-class caps. `0` for a cap means "no cap" and every class ships
/// uncapped (see the field), never a plausible limit.
#[derive(Debug, Clone, PartialEq)]
pub struct LabelGenSettings {
    /// Per class, indexed by [`LabelClass::index`].
    pub enabled: [bool; 5],
    /// Per class; `0` means no cap.
    ///
    /// **Every class ships uncapped**, and that is the honest default rather
    /// than a missing one: a cap drops labels by rank alone, with no reference
    /// to what is actually on the map. [`Self::cull`] is the principled
    /// thinning, and the two are reported separately (`over_cap` against
    /// `suppressed`) precisely so a caller can tell which one took a name away.
    pub max_per_class: [usize; 5],
    /// Which size mode generated labels are emitted in. `Zoom` matches
    /// `MapLabel::new`'s own default, so a generated label and a hand-placed
    /// one behave the same way under the camera.
    pub size_mode: LabelSizeMode,
    /// Collision culling: `Some(metrics)` measures every label's box and
    /// suppresses one that overlaps a label already placed; `None` places
    /// everything.
    ///
    /// **`None` here and `Some` on the shell's side**, which is this
    /// workspace's standing rule for anything that changes what the engine
    /// emits: `LabelBridge::new` turns it on, matching the design's own toggle
    /// (drawn checked, `parts.js:387`), while an engine caller that asked for
    /// nothing gets every candidate it offered. One `Option` rather than a
    /// `bool` beside a metrics struct so "culling on, measured with nothing" is
    /// not a state anyone can construct.
    pub cull: Option<LabelCullMetrics>,
}

impl Default for LabelGenSettings {
    /// The engine default: all five classes on, no per-class cap (0 = uncapped),
    /// zoom-mode sizing and culling **off** (`cull: None`), so a caller that asks for
    /// nothing gets every candidate it offered. The shell turns culling on through
    /// `LabelBridge::new`.
    fn default() -> Self {
        LabelGenSettings {
            enabled: [true; 5],
            max_per_class: [0; 5],
            size_mode: LabelSizeMode::Zoom,
            cull: None,
        }
    }
}

/// What one class contributed to a run — the design's drawn-count column
/// (`ENV:706`), made real.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LabelClassCount {
    pub class: LabelClass,
    /// Candidates this class offered.
    pub available: usize,
    /// Labels emitted.
    pub drawn: usize,
    /// Dropped by the caller's own `max_per_class`.
    pub over_cap: usize,
    /// Dropped by collision culling — this class's labels whose boxes hit
    /// something already placed. `0` when [`LabelGenSettings::cull`] is `None`,
    /// and `0` when nothing overlapped; those are the same number and the panel
    /// says which by whether the toggle is on.
    ///
    /// A label suppressed by a *different* class's label is counted here, on
    /// its own class's row — the row is "what this class lost", not "what this
    /// class did".
    pub suppressed: usize,
}

/// [`generate_labels`]'s whole answer: the labels placed and one [`LabelClassCount`] per class, so the dialog can show what was
/// offered, drawn and dropped (over the cap, or culled by collision).
#[derive(Debug, Clone, PartialEq)]
pub struct GeneratedLabels {
    /// In [`LABEL_CLASSES`] order, and within a class by descending weight.
    pub labels: Vec<MapLabel>,
    pub counts: [LabelClassCount; 5],
}

/// Turn candidates into placed labels: filter by class, rank, cap, measure,
/// suppress what collides, and stamp each survivor with its class's typography.
///
/// The placement is the candidate's own point. That is stated rather than
/// dressed up: this culler suppresses, it never *displaces*. Nudging a label
/// off its feature to make room is a different feature with a different failure
/// mode (a name that no longer sits on the thing it names), and nothing asked
/// for it.
///
/// # Ordering, and why suppression is stable
///
/// Ordering is total and reproducible — classes in [`LABEL_CLASSES`] order,
/// then descending `weight`, ties broken by name and then by `(x, y)` — so two
/// runs over one world emit byte-identical lists and the drawn counts do not
/// flicker. The culler adds nothing to that: a label is kept exactly when its
/// box misses everything accepted *before* it, which is a pure function of the
/// prefix, so the same world and the same dials produce the same suppressed
/// set in the same order.
///
/// That the class order is also the design's own largest-reading-first order is
/// what makes the outcome sensible rather than merely stable: a continental
/// name wins against the landmark descriptor under it, never the other way
/// round.
///
/// # `reserved`
///
/// Boxes that are already on the map and are **not** the pass's to move — in
/// practice every hand-placed label ([`LabelBridge::place`] supplies them). A
/// generated label that hits one is suppressed; nothing in `reserved` is ever
/// suppressed, counted, or returned. The author put it there.
///
/// [`LabelBridge::place`]: ../../cartalith_godot/label_bridge/struct.LabelBridge.html#method.place
pub fn generate_labels(
    candidates: &[LabelCandidate],
    settings: &LabelGenSettings,
    typography: &[LabelTypography; 5],
    reserved: &[LabelRect],
) -> GeneratedLabels {
    let mut labels: Vec<MapLabel> = Vec::new();
    let mut counts = [LabelClassCount { class: LabelClass::Continental, available: 0, drawn: 0, over_cap: 0, suppressed: 0 }; 5];
    // Accepted boxes, in emit order, seeded with the untouchable ones. Only
    // built when culling is on: with `cull: None` this stays empty and the
    // measure/scan below never runs.
    let mut placed: Vec<LabelRect> = Vec::new();
    if settings.cull.is_some() {
        placed.extend_from_slice(reserved);
    }

    for class in LABEL_CLASSES {
        let ci = class.index();
        counts[ci].class = class;

        let mut mine: Vec<&LabelCandidate> =
            candidates.iter().filter(|c| c.class == class && !c.name.is_empty()).collect();
        counts[ci].available = mine.len();
        if !settings.enabled[ci] {
            continue;
        }
        mine.sort_by(|a, b| {
            // `total_cmp`, not `partial_cmp(..).unwrap_or(Equal)`. The latter is
            // not a total order: a NaN weight compares Equal to everything, so it
            // ties by *name* against every element while the rest tie by weight,
            // and that closes an intransitive cycle. Rust's sort detects the
            // broken invariant and **panics** -- measured at n=40 with one NaN --
            // and a panic crossing the gdext boundary takes the whole Godot
            // process down, not just the call (`cartalith-rust-conventions`).
            //
            // Reachability is narrow today and was not demonstrated live: four of
            // the five weight sources are integer-derived (`cells as f64`,
            // `pop as f64`), and the fifth, `lm.importance`, is `.clamp(0.0, 1.0)`
            // at its only writer. So this is a latent hazard, closed at the sort
            // rather than defended by an upstream invariant nobody restates here.
            // `total_cmp` is identical on every non-NaN input, so no ordering,
            // no golden and no suppressed set moves -- `x` and `y` below already
            // use it.
            b.weight
                .total_cmp(&a.weight)
                .then_with(|| a.name.cmp(&b.name))
                .then_with(|| a.x.total_cmp(&b.x))
                .then_with(|| a.y.total_cmp(&b.y))
        });

        let cap = settings.max_per_class[ci];
        let keep = if cap == 0 { mine.len() } else { cap.min(mine.len()) };
        counts[ci].over_cap = mine.len() - keep;

        let ty = typography[ci];
        for c in mine.into_iter().take(keep) {
            let mut lb = MapLabel::new(c.x, c.y, c.name.clone());
            lb.class = class;
            lb.size = ty.size;
            lb.size_mode = settings.size_mode;
            lb.color = Some(ty.ink.to_string());
            lb.weight = c.weight;

            if let Some(m) = settings.cull.as_ref() {
                let r = label_cull_rect(&lb, ty.tracking, m);
                if placed.iter().any(|p| r.overlaps(p)) {
                    counts[ci].suppressed += 1;
                    continue;
                }
                placed.push(r);
            }

            labels.push(lb);
            counts[ci].drawn += 1;
        }
    }
    GeneratedLabels { labels, counts }
}

// ---------------------------------------------------------------------------
// Where the candidates come from
// ---------------------------------------------------------------------------

/// A named water body — the one class of the five whose entity did not already
/// exist.
///
/// The other four label something the civilisation layer already names
/// ([`crate::Continent`], [`crate::Province`], [`crate::NamedSettlement`]) or
/// already types ([`crate::landmark::Landmark`]). `build_water_bodies` returns
/// a per-cell `0 = land / 1 = ocean / 2 = lake` classification and nothing
/// carries a name, so [`lake_features`] is what makes the Water class capable
/// of drawing anything at all.
#[derive(Debug, Clone, PartialEq)]
pub struct LakeFeature {
    pub name: String,
    /// Cell-space label anchor: the body's centroid, or, when the centroid
    /// falls off the body (a crescent or ring lake), the body's own cell
    /// nearest it — [`lake_label_anchors`].
    pub cx: f64,
    pub cy: f64,
    /// The cells under this label: the lake's, or this side's of a lake that crosses the date line
    /// ([`lake_features_styled`]), so a small half's label ranks as the small water it stands on.
    pub cells: usize,
}

/// A separate naming stream, for exactly the reason [`crate::civ_continent_name_rng`]
/// documents at length: a fixed-seed generator shared between two entity kinds
/// hands them the same first name, and the map then says one word twice and
/// reads as a defect. `13579` through the same `*31337 + 999` derivation the
/// reference uses, so this is that generator started elsewhere, not a second
/// scheme. Nothing golden-parity depends on it — the reference has no named
/// lakes.
pub const CIV_LAKE_NAME_RNG_SEED_INPUT: u32 = 13579;

/// The lake-naming generator: the reference's `*31337 + 999` seed derivation
/// applied to [`CIV_LAKE_NAME_RNG_SEED_INPUT`]. A zero result is bumped to 1 so
/// the stream never starts degenerate. Must stay a separate stream from the
/// continent and settlement ones, or a lake and a continent share a first name.
pub fn civ_lake_name_rng() -> cartalith_rng::Mulberry32 {
    let raw = CIV_LAKE_NAME_RNG_SEED_INPUT.wrapping_mul(31337).wrapping_add(999);
    cartalith_rng::Mulberry32::new(if raw == 0 { 1 } else { raw })
}

/// The smallest lake worth a name.
///
/// A label needs a body big enough to sit on. The Water class's nominal size is
/// 15 px and `map_overlay.gd` renders a zoom-mode label at
/// `size * px_per_cell / LABEL_ZOOM_BASE_PX_PER_CELL` — 2 px per cell at the
/// base fit — so 15 px is about seven and a half cells of glyph height, and a
/// body under a 5x5-cell footprint cannot carry one without the text spilling
/// onto land. 24 cells is that footprint. Below it a pond gets no name, which
/// is what a real map does with a pond.
pub const LAKE_LABEL_MIN_CELLS: usize = 24;

/// Connected lake bodies in `water` (`build_water_bodies`' `2`), largest first,
/// dropping anything under `min_cells`, each named in its own stream.
///
/// 4-connected and non-wrapping, matching [`crate::label_land_components`]'s own
/// choice rather than `build_landmass_quality`'s 8-connected fill: a lake that
/// touches another diagonally is two lakes. [`lake_features_styled`] is the one
/// that can join a planet's lakes over the date line.
///
/// Returns no per-cell raster, for the memory reason [`crate::civ_continents`]
/// gives for the identical decision.
pub fn lake_features(water: &[u8], gw: usize, gh: usize, min_cells: usize) -> Vec<LakeFeature> {
    lake_features_styled(water, gw, gh, min_cells, None, false)
}

/// The first `n` lake names of a world: what [`lake_features_styled`] deals out, the largest lake first. The n-th name
/// never depends on `n` or on the lakes, so a longer list also holds the names an earlier count of the same world gave.
/// `style` as in [`lake_features_styled`].
pub fn lake_names(n: usize, style: Option<&crate::name_style::NameStyle>) -> Vec<String> {
    let mut rng = civ_lake_name_rng();
    let mut seen: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    (0..n)
        .map(|_| match style {
            Some(st) => st.feature_name(&mut rng, "Lakes", &mut seen),
            None => crate::naming::decorate(
                &crate::naming::civ_settle_name_bounded(&mut rng, 1, &mut seen),
                crate::naming::FeatureKind::Lake,
                &mut rng,
            ),
        })
        .collect()
}

/// Every cell of the lake (`water` value `2`) holding cell `start`, 4-connected, over the date line with `wrap`: the body
/// [`lake_features_styled`] names with the same `wrap`. Ascending order.
pub fn lake_cells(water: &[u8], gw: usize, gh: usize, start: usize, wrap: bool) -> Vec<usize> {
    let mut seen = std::collections::BTreeSet::from([start]);
    let mut stack = vec![start];
    while let Some(i) = stack.pop() {
        let (x, y) = (i % gw, i / gw);
        let west = if x > 0 { Some(i - 1) } else { wrap.then(|| i + gw - 1) };
        let east = if x + 1 < gw { Some(i + 1) } else { wrap.then(|| i + 1 - gw) };
        for j in [west, east, (y > 0).then(|| i - gw), (y + 1 < gh).then(|| i + gw)].into_iter().flatten() {
            if water[j] == 2 && seen.insert(j) {
                stack.push(j);
            }
        }
    }
    seen.into_iter().collect()
}

/// [`lake_features`] with Ruling FZ's name style: given one, every lake is named by its `[Lakes]` section
/// (same stream, same bound, same uniqueness); `None` is the original function byte for byte.
///
/// `wrap` (R1.5 OG-11d, Ruling LC item 18; a planet's) joins the lakes over the date line: such a lake is measured and
/// ranked whole, takes one name, and yields **one row for each visible part**, all of that name, each over its own water,
/// the largest part first. A part under `min_cells` gets no row, unless every part is, and then the largest has it.
/// Names follow the whole lakes' sizes, so turning the map does not rename them (only two lakes of exactly one size,
/// begun in one row, may change places). Without `wrap` each part is a lake of its own.
pub fn lake_features_styled(water: &[u8], gw: usize, gh: usize, min_cells: usize, style: Option<&crate::name_style::NameStyle>, wrap: bool) -> Vec<LakeFeature> {
    if gw == 0 || gh == 0 || water.len() < gw * gh {
        return Vec::new();
    }
    let mut comp = vec![-1i32; gw * gh];
    let mut acc: Vec<(usize, f64, f64)> = Vec::new(); // cells, sum x, sum y
    let mut stack: Vec<usize> = Vec::new();
    for start in 0..gw * gh {
        if water[start] != 2 || comp[start] >= 0 {
            continue;
        }
        let id = acc.len() as i32;
        acc.push((0, 0.0, 0.0));
        comp[start] = id;
        stack.push(start);
        while let Some(i) = stack.pop() {
            let (x, y) = (i % gw, i / gw);
            let a = &mut acc[id as usize];
            a.0 += 1;
            a.1 += x as f64;
            a.2 += y as f64;
            let visit = |j: usize, comp: &mut Vec<i32>, stack: &mut Vec<usize>| {
                if water[j] == 2 && comp[j] < 0 {
                    comp[j] = id;
                    stack.push(j);
                }
            };
            if x > 0 {
                visit(i - 1, &mut comp, &mut stack);
            }
            if x + 1 < gw {
                visit(i + 1, &mut comp, &mut stack);
            }
            if y > 0 {
                visit(i - gw, &mut comp, &mut stack);
            }
            if y + 1 < gh {
                visit(i + gw, &mut comp, &mut stack);
            }
        }
    }

    // `lake_of[c]`: the lowest component of the lake component `c` is part of. Itself, except over the date line.
    let mut lake_of: Vec<usize> = (0..acc.len()).collect();
    if wrap {
        for y in 0..gh {
            let (Ok(w), Ok(e)) = (usize::try_from(comp[y * gw]), usize::try_from(comp[y * gw + gw - 1])) else { continue };
            let (a, b) = (lake_of[w].min(lake_of[e]), lake_of[w].max(lake_of[e]));
            if a != b {
                lake_of.iter_mut().filter(|l| **l == b).for_each(|l| *l = a);
            }
        }
    }
    let mut parts: Vec<Vec<usize>> = vec![Vec::new(); acc.len()];
    for (c, &l) in lake_of.iter().enumerate() {
        parts[l].push(c);
    }

    let floor = min_cells.max(1);
    let size = |l: &[usize]| l.iter().map(|&c| acc[c].0).sum::<usize>();
    // One size test for the whole lake; largest first, ties by component index so the order is total and does not
    // depend on sort stability -- `civ_continents`' own rule.
    parts.retain(|l| size(l) >= floor);
    parts.sort_by(|a, b| size(b).cmp(&size(a)).then(a[0].cmp(&b[0])));
    let names = lake_names(parts.len(), style);
    for l in &mut parts {
        l.sort_by(|&a, &b| acc[b].0.cmp(&acc[a].0).then(a.cmp(&b)));
        let shown = l.iter().take_while(|&&c| acc[c].0 >= floor).count().max(1);
        l.truncate(shown);
    }
    let order: Vec<usize> = parts.iter().flatten().copied().collect();

    let anchors = lake_label_anchors(&comp, &acc, &order, gw, gh);
    let named = parts.iter().zip(names).flat_map(|(l, name)| l.iter().map(move |_| name.clone()));
    order
        .iter()
        .zip(anchors)
        .zip(named)
        .map(|((&c, (cx, cy)), name)| LakeFeature { name, cx, cy, cells: acc[c].0 })
        .collect()
}

/// Where each lake in `order` is labelled: its centroid, **unless the centroid
/// is not on the lake**, in which case the lake's own cell nearest to it.
///
/// A crescent, ring or branched lake has a centroid on the land it curls
/// round, and a label anchored there names a lake the map does not show under
/// it — one cause of the owner's "lakes get labelled when there isn't a lake
/// visible" (2026-09-27). Measured that day on 16 worlds generated with
/// `cartalith_engine::WorldParams::defaults(512, 320, seed)`, CPU (seeds 1, 2,
/// 3, 7, 42, 1234, 9999, 31337, each bounded and wrapped): 2 of 93 named
/// lakes had their centroid on land. A lake whose centroid is its own cell keeps it exactly,
/// so a compact lake's label does not move.
///
/// Nearest by squared Euclidean distance, ties to the lower cell index, so
/// the answer is total. One pass over the grid covers every lake that needs
/// it, and none runs when none does.
fn lake_label_anchors(comp: &[i32], acc: &[(usize, f64, f64)], order: &[usize], gw: usize, gh: usize) -> Vec<(f64, f64)> {
    let centroid = |c: usize| (acc[c].1 / acc[c].0 as f64, acc[c].2 / acc[c].0 as f64);
    let on_lake = |c: usize| {
        let (cx, cy) = centroid(c);
        let (x, y) = ((cx.round() as usize).min(gw - 1), (cy.round() as usize).min(gh - 1));
        comp[y * gw + x] == c as i32
    };
    // Per component: `None` keeps the centroid; `Some((best d2, best cell))`
    // is being searched.
    let mut search: Vec<Option<(f64, usize)>> = vec![None; acc.len()];
    for &c in order {
        if !on_lake(c) {
            search[c] = Some((f64::INFINITY, usize::MAX));
        }
    }
    if search.iter().any(Option::is_some) {
        for (i, &id) in comp.iter().enumerate() {
            let Some(c) = usize::try_from(id).ok() else { continue };
            let Some((best, cell)) = search[c].as_mut() else { continue };
            let (cx, cy) = centroid(c);
            let (dx, dy) = ((i % gw) as f64 - cx, (i / gw) as f64 - cy);
            let d2 = dx * dx + dy * dy;
            if d2 < *best {
                *best = d2;
                *cell = i;
            }
        }
    }
    order
        .iter()
        .map(|&c| match search[c] {
            Some((_, cell)) if cell != usize::MAX => ((cell % gw) as f64, (cell / gw) as f64),
            _ => centroid(c),
        })
        .collect()
}

/// Everything the candidate sweep reads. Every field is optional in the sense
/// that an empty slice contributes nothing — a world with no civilisation layer
/// yields a settlement, region and water class that are honestly empty rather
/// than absent.
#[derive(Debug, Default, Clone, Copy)]
pub struct LabelWorld<'a> {
    pub continents: &'a [crate::Continent],
    pub provinces: &'a [crate::Province],
    pub settlements: &'a [crate::NamedSettlement],
    pub landmarks: &'a [crate::landmark::Landmark],
    /// `build_water_bodies`' per-cell classification, plus the grid it is over.
    /// `None` skips the Water class entirely, which is what a caller that has
    /// not run the water pass should pass.
    pub water: Option<&'a [u8]>,
    pub gw: usize,
    pub gh: usize,
    /// Floor for [`lake_features`]; [`LAKE_LABEL_MIN_CELLS`] is the default.
    pub lake_min_cells: usize,
    /// Ruling FZ: the world's default name style, naming the lakes; `None` is the built-in lake names.
    pub lake_style: Option<&'a crate::name_style::NameStyle>,
    /// R1.5 OG-11d: a planet's lakes are joined over the date line ([`lake_features_styled`]'s `wrap`). `false` (the
    /// `Default`) on a region, and on a planet from a project saved before, which keeps its names.
    pub lakes_wrap: bool,
    /// Ruling HM (owner, 2026-11-23): where each settlement stands on the
    /// map, as a **point** (a cell's centre is `x + 0.5`), parallel to
    /// `settlements`: the bank its town is laid on, for a settlement whose
    /// cell is in its drawn river. A settlement label and a region's seat
    /// are anchored there. Empty (the `Default`, and a host with the
    /// `civ.bank_sites` switch off) anchors every one at its cell centre, as
    /// before the ruling.
    pub settlement_at: &'a [(f64, f64)],
    /// Ruling JI (owner, 2026-12-07): the named major mountain ranges, each a landmark-class candidate at its anchor
    /// ([`RangeName`]). Empty (the `Default`, and a host with `labels_follow_lines` off) offers none and leaves every
    /// ridge's descriptor as before.
    pub ranges: &'a [RangeName],
}

/// Ruling JI: one named range for the candidate sweep: its generated name, its label anchor (a point, cell centre at
/// `x + 0.5`; [`RangeFeature::anchor`]) and its cells (ascending), which say which ridge landmarks stand on it.
#[derive(Debug, Clone, PartialEq)]
pub struct RangeName {
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub cells: Vec<usize>,
}

/// Ruling JI: a range name's rank within the Landmark class. Landmark weights are importances clamped to `0..=1`, so
/// 1.0 ranks a range with the most important landmarks (it is culled last and, in the shell's zoom floor
/// `map_overlay.gd::_label_weight_bias`, drawn from the class's own floor) without stretching the class's weight
/// range, which would push every other landmark name to a deeper zoom. A labelled judgement.
pub const RANGE_LABEL_WEIGHT: f64 = 1.0;

/// Half a cell: the offset from a **cell index** -- the frame every feature
/// source below is in (a settlement's `placement`, a landmark's `x`/`y`, a
/// continent's and a lake's centroid of cell indices) -- to the **point** at
/// that cell's centre, the frame a [`MapLabel`]'s `x`/`y` is drawn in
/// (`map_overlay.gd::_draw_labels` projects it with `_point_to_screen`, no
/// `+0.5`, the same continuous grid point a hand-placed label is created at).
///
/// Why it exists: every generated label was anchored at its feature's cell
/// index and drawn as a point, so all five classes sat half a cell up and
/// left of what they name -- invisible at fit zoom, a visible miss at deep
/// zoom (`OUTSTANDING_WORK.md` "Four map-data defects", item 3). The value is
/// the geometry of a unit cell, not a tuning: cell `i` spans `[i, i + 1)`.
/// Must be added exactly once, here, where a cell becomes a label anchor --
/// never again downstream, or the label moves half a cell the other way.
pub const CELL_CENTRE: f64 = 0.5;

/// Sweep a world for everything nameable, one [`LabelCandidate`] per feature.
///
/// Five sources, one per class:
///
/// | Class | Source | Text | Weight |
/// |---|---|---|---|
/// | Continental | [`crate::Continent`] | its name | cells |
/// | Region | [`crate::Province`] | its name | its capital's population |
/// | Settlement | [`crate::NamedSettlement`] | its name | population |
/// | Water | [`lake_features`] | its name | cells |
/// | Landmark | [`crate::landmark::Landmark`] | its **type label** | importance |
///
/// **The landmark row is the one that is not a proper name, and says so.**
/// `Landmark` carries `kind`, `class`, `importance` and a stable `seed`, and no
/// name — §27 of the landmark scope reserves that seed for "a later cultural or
/// naming pass", which does not exist. A generic descriptor is what a real map
/// puts on an unnamed feature ("Falls", "The Pass"), so the kind's own label is
/// used verbatim and nothing is invented. When the naming pass lands, this is
/// the one line that changes.
///
/// A province whose `capital_settlement_index` is out of range is skipped
/// rather than placed at the origin: it has no position to be labelled at.
pub fn label_candidates(world: &LabelWorld<'_>) -> Vec<LabelCandidate> {
    let mut out: Vec<LabelCandidate> = Vec::new();

    for c in world.continents {
        out.push(LabelCandidate {
            class: LabelClass::Continental,
            name: c.name.clone(),
            x: c.cx + CELL_CENTRE,
            y: c.cy + CELL_CENTRE,
            weight: c.cells as f64,
        });
    }

    // Ruling HM: a settlement's anchor is where it stands (`settlement_at`), else its cell centre.
    let at = |i: usize, s: &crate::NamedSettlement| world.settlement_at.get(i).copied().unwrap_or((s.placement.x as f64 + CELL_CENTRE, s.placement.y as f64 + CELL_CENTRE));
    for p in world.provinces {
        let Some(seat) = world.settlements.get(p.capital_settlement_index) else { continue };
        let (x, y) = at(p.capital_settlement_index, seat);
        out.push(LabelCandidate { class: LabelClass::Region, name: p.name.clone(), x, y, weight: seat.pop as f64 });
    }

    for (i, s) in world.settlements.iter().enumerate() {
        let (x, y) = at(i, s);
        out.push(LabelCandidate { class: LabelClass::Settlement, name: s.name.clone(), x, y, weight: s.pop as f64 });
    }

    if let Some(water) = world.water {
        let floor = if world.lake_min_cells == 0 { LAKE_LABEL_MIN_CELLS } else { world.lake_min_cells };
        for lake in lake_features_styled(water, world.gw, world.gh, floor, world.lake_style, world.lakes_wrap) {
            out.push(LabelCandidate {
                class: LabelClass::Water,
                name: lake.name,
                x: lake.cx + CELL_CENTRE,
                y: lake.cy + CELL_CENTRE,
                weight: lake.cells as f64,
            });
        }
    }

    // Ruling JI: a range's name, and only it, on a ridge that stands on the range. One spine carries one name: the
    // range's proper name supersedes the generic "Ridge" descriptor (the ridge's pin stays). A ridge off every named
    // range keeps its descriptor.
    for r in world.ranges {
        out.push(LabelCandidate { class: LabelClass::Landmark, name: r.name.clone(), x: r.x, y: r.y, weight: RANGE_LABEL_WEIGHT });
    }
    for lm in world.landmarks {
        let Some(spec) = crate::landmark::kind_spec(&lm.kind) else { continue };
        if lm.kind == "ridge" && world.ranges.iter().any(|r| r.cells.binary_search(&(lm.y * world.gw + lm.x)).is_ok()) {
            continue;
        }
        out.push(LabelCandidate {
            class: LabelClass::Landmark,
            name: spec.label.to_string(),
            x: lm.x as f64 + CELL_CENTRE,
            y: lm.y as f64 + CELL_CENTRE,
            weight: lm.importance,
        });
    }

    out
}

/// Tests for arc layout, hit testing, the edit session, class typography, the generated-label pass with culling, and lake/candidate extraction.
#[cfg(test)]
mod tests {
    use super::*;

    /// `n` glyph advances of `w` each, the uniform-width input most layout tests use.
    fn widths(n: usize, w: f64) -> Vec<f64> {
        vec![w; n]
    }

    /// Protects: `arc_label_layout` with arc 0 returns `Straight`, not a degenerate arc.
    #[test]
    fn a_flat_label_lays_out_straight() {
        assert_eq!(arc_label_layout(&widths(5, 10.0), 50.0, 0.0, 16.0), ArcLayout::Straight);
    }

    /// Protects: the straight branch covers |arc| < 0.01 on both signs; 0.01 itself is already
    /// an arc (the reference's threshold).
    #[test]
    fn the_straight_branch_extends_just_below_the_threshold() {
        assert_eq!(arc_label_layout(&widths(5, 10.0), 50.0, 0.009, 16.0), ArcLayout::Straight);
        assert!(matches!(arc_label_layout(&widths(5, 10.0), 50.0, 0.01, 16.0), ArcLayout::Arc(_)));
        // and symmetrically on the negative side
        assert_eq!(arc_label_layout(&widths(5, 10.0), 50.0, -0.009, 16.0), ArcLayout::Straight);
        assert!(matches!(arc_label_layout(&widths(5, 10.0), 50.0, -0.01, 16.0), ArcLayout::Arc(_)));
    }

    /// Protects: an arc layout returns exactly one glyph per measured width.
    #[test]
    fn one_glyph_out_per_measured_width_in() {
        let ArcLayout::Arc(g) = arc_label_layout(&widths(7, 9.0), 63.0, 0.5, 16.0) else {
            panic!("expected an arc")
        };
        assert_eq!(g.len(), 7);
    }

    /// Protects: empty text with a non-zero arc yields an empty glyph list, not a panic or error.
    #[test]
    fn empty_text_lays_out_to_no_glyphs_rather_than_erroring() {
        let ArcLayout::Arc(g) = arc_label_layout(&[], 0.0, 0.7, 16.0) else { panic!("expected an arc") };
        assert!(g.is_empty());
    }

    /// Protects: arcs beyond +/-1 give the identical layout to +/-1 (clamped, not extrapolated).
    #[test]
    fn arc_beyond_one_is_clamped_not_extrapolated() {
        let a = arc_label_layout(&widths(6, 10.0), 60.0, 1.0, 20.0);
        let b = arc_label_layout(&widths(6, 10.0), 60.0, 5.0, 20.0);
        assert_eq!(a, b);
        let c = arc_label_layout(&widths(6, 10.0), 60.0, -1.0, 20.0);
        let d = arc_label_layout(&widths(6, 10.0), 60.0, -3.0, 20.0);
        assert_eq!(c, d);
    }

    /// Protects: +arc and -arc are mirror images: dx unchanged, dy and rotation negated.
    #[test]
    fn a_positive_arc_domes_and_a_negative_one_valleys() {
        let ArcLayout::Arc(up) = arc_label_layout(&widths(5, 10.0), 50.0, 0.6, 16.0) else {
            panic!()
        };
        let ArcLayout::Arc(down) = arc_label_layout(&widths(5, 10.0), 50.0, -0.6, 16.0) else {
            panic!()
        };
        // Mirror images in y and in rotation; x is untouched by `dir`.
        for (u, d) in up.iter().zip(down.iter()) {
            assert!((u.dx - d.dx).abs() < 1e-12);
            assert!((u.dy + d.dy).abs() < 1e-12);
            assert!((u.rot + d.rot).abs() < 1e-12);
        }
    }

    /// Protects: symmetric widths put the first and last glyph symmetrically about x = 0.
    #[test]
    fn the_string_is_centred_on_the_label_origin() {
        let ArcLayout::Arc(g) = arc_label_layout(&widths(4, 10.0), 40.0, 0.5, 16.0) else { panic!() };
        // Symmetric widths -> the first and last glyph sit symmetrically about x=0.
        assert!((g[0].dx + g[3].dx).abs() < 1e-12);
        assert!((g[0].rot + g[3].rot).abs() < 1e-12);
    }

    /// Protects: the string's measured total width is an input in its own right (kerning), not
    /// the sum of the advances: changing it changes the layout.
    #[test]
    fn total_width_is_read_separately_from_the_char_widths() {
        // A kerned string measures narrower than the sum of its glyph advances.
        // If the port summed the widths instead, these two would agree.
        let cw = widths(4, 10.0);
        let a = arc_label_layout(&cw, 40.0, 0.5, 16.0);
        let b = arc_label_layout(&cw, 37.0, 0.5, 16.0);
        assert_ne!(a, b);
    }

    /// Protects: the radius floor (sizePx * 1.2): a short string at full arc keeps small
    /// glyph rotations instead of wrapping into a knot.
    #[test]
    fn the_radius_floor_stops_a_short_string_curling_into_a_knot() {
        // total_w/(2.2*1) = 4.5 would be below sizePx*1.2 = 48, so the floor wins
        // and the glyph offsets stay small relative to the text height.
        let ArcLayout::Arc(g) = arc_label_layout(&[5.0, 5.0], 10.0, 1.0, 40.0) else { panic!() };
        assert!(g.iter().all(|p| p.rot.abs() < 0.11), "{g:?}");
    }

    /// Protects: the arc halo line width is 0.16 * size with a 1 px floor (3.84 at 24, 1.0 at 4).
    #[test]
    fn the_halo_stroke_never_goes_below_one_pixel() {
        assert_eq!(arc_label_line_width(24.0), 3.84);
        assert_eq!(arc_label_line_width(4.0), 1.0);
    }

    /// Protects: `civ_zoom_k` is 1/zoom clamped to zoom in [0.35, 5] at both ends.
    #[test]
    fn zoom_k_clamps_at_both_ends() {
        assert_eq!(civ_zoom_k(1.0), 1.0);
        assert_eq!(civ_zoom_k(0.2), 1.0 / 0.35);
        assert_eq!(civ_zoom_k(9.0), 1.0 / 5.0);
    }

    /// Protects: fixed-size labels ignore the zoom factor (font == the label's size) while
    /// zoom-mode labels do not.
    #[test]
    fn fixed_size_mode_ignores_zoom_and_zoom_mode_does_not() {
        let mut lb = MapLabel::new(1.0, 1.0, "A");
        let env = LabelViewEnv { grid_w: 512, zoom_scale: 4.0, icon_scale: 1.0 };
        let zoomed = label_font_size(&lb, &env);
        lb.size_mode = LabelSizeMode::Fixed;
        let fixed = label_font_size(&lb, &env);
        assert_ne!(zoomed, fixed);
        assert_eq!(fixed, DEFAULT_LABEL_SIZE);
    }

    /// Protects: the rendered font size has a 9 px floor even for the minimum label size at high zoom.
    #[test]
    fn the_font_size_never_drops_below_nine_pixels() {
        let mut lb = MapLabel::new(0.0, 0.0, "A");
        lb.size = 8.0;
        let env = LabelViewEnv { grid_w: 512, zoom_scale: 5.0, icon_scale: 1.0 };
        assert_eq!(label_font_size(&lb, &env), 9.0);
    }

    /// Protects: an empty name's box side is the text height times its padding (16 * 1.3 * 1.25),
    /// not zero.
    #[test]
    fn the_box_never_narrows_past_the_text_height() {
        let lb = MapLabel::new(0.0, 0.0, "");
        let b = label_box(&lb, &LabelViewEnv::default(), 0.0);
        assert_eq!(b.side, 16.0 * 1.3 * 1.25);
    }

    /// Protects: a measured name width 400 widens the box side to 500 (width * 1.25).
    #[test]
    fn a_wide_name_widens_the_box() {
        let lb = MapLabel::new(0.0, 0.0, "a very long region name");
        let b = label_box(&lb, &LabelViewEnv::default(), 400.0);
        assert_eq!(b.side, 500.0);
    }

    /// Protects: the default screen mapping puts a label at its cell centre (+0.5, +0.5).
    #[test]
    fn the_default_screen_mapping_is_the_cell_centre() {
        let lb = MapLabel::new(10.0, 8.0, "A");
        let b = label_box(&lb, &LabelViewEnv::default(), 10.0);
        assert_eq!((b.px, b.py), (10.5, 8.5));
    }

    /// `n` 4-unit square boxes 10 apart along y = 0, so none overlap.
    fn boxes(n: usize) -> Vec<LabelBox> {
        (0..n).map(|i| LabelBox { px: 10.0 * i as f64, py: 0.0, side: 4.0, fsz: 16.0 }).collect()
    }

    /// Protects: a point outside every box and handle hits nothing.
    #[test]
    fn a_miss_returns_nothing() {
        assert_eq!(label_hit_test(&boxes(3), &LabelHandles::default(), 100.0, 100.0), None);
    }

    /// Protects: labels are scanned back to front, so the last label wins an overlap.
    #[test]
    fn the_topmost_label_wins_an_overlap() {
        let bs = vec![
            LabelBox { px: 0.0, py: 0.0, side: 20.0, fsz: 16.0 },
            LabelBox { px: 1.0, py: 1.0, side: 20.0, fsz: 16.0 },
        ];
        let h = label_hit_test(&bs, &LabelHandles::default(), 0.5, 0.5).expect("hit");
        assert_eq!(h.index, Some(1));
    }

    /// Protects: a handle takes priority over a label box beneath it, and a handle hit carries
    /// no label index.
    #[test]
    fn a_handle_beats_a_label_box_underneath_it() {
        let bs = vec![LabelBox { px: 0.0, py: 0.0, side: 100.0, fsz: 16.0 }];
        let handles = LabelHandles {
            resize: Some(HandleCircle { x: 5.0, y: 5.0, r: 2.0 }),
            ..Default::default()
        };
        let h = label_hit_test(&bs, &handles, 5.0, 5.0).expect("hit");
        assert_eq!(h.kind, LabelHitKind::Resize);
        assert_eq!(h.index, None);
    }

    /// Protects: handles are tested in the reference's order: resize, rotate, arc, check,
    /// cross (each removed in turn reveals the next).
    #[test]
    fn the_handle_priority_order_is_resize_rotate_arc_check_cross() {
        let all = HandleCircle { x: 0.0, y: 0.0, r: 5.0 };
        let mut h = LabelHandles {
            resize: Some(all),
            rotate: Some(all),
            arc: Some(all),
            check: Some(all),
            cross: Some(all),
        };
        assert_eq!(label_hit_test(&[], &h, 0.0, 0.0).unwrap().kind, LabelHitKind::Resize);
        h.resize = None;
        assert_eq!(label_hit_test(&[], &h, 0.0, 0.0).unwrap().kind, LabelHitKind::Rotate);
        h.rotate = None;
        assert_eq!(label_hit_test(&[], &h, 0.0, 0.0).unwrap().kind, LabelHitKind::Arc);
        h.arc = None;
        assert_eq!(label_hit_test(&[], &h, 0.0, 0.0).unwrap().kind, LabelHitKind::Check);
        h.check = None;
        assert_eq!(label_hit_test(&[], &h, 0.0, 0.0).unwrap().kind, LabelHitKind::Cross);
    }

    /// Protects: the check/cross buttons hit out to 1.3x their radius (1.29 hits, 1.31 misses).
    #[test]
    fn the_buttons_get_a_fatter_tap_target_than_the_drawn_circle() {
        let h = LabelHandles {
            check: Some(HandleCircle { x: 0.0, y: 0.0, r: 1.0 }),
            ..Default::default()
        };
        assert!(label_hit_test(&[], &h, 1.29, 0.0).is_some());
        assert!(label_hit_test(&[], &h, 1.31, 0.0).is_none());
    }

    /// A single label "Aldar" at (5, 5) with angle 3, arc 0.1, size 20, so a snapshot has non-default values to capture.
    fn one_label() -> Vec<MapLabel> {
        let mut lb = MapLabel::new(5.0, 5.0, "Aldar");
        lb.angle = 3.0;
        lb.arc = 0.1;
        lb.size = 20.0;
        vec![lb]
    }

    /// Protects: selecting a label snapshots its style (name, size, font) for a later cancel.
    #[test]
    fn selecting_snapshots_the_style_fields_and_not_the_position() {
        let labels = one_label();
        let mut s = LabelEditSession::new();
        s.select(&labels, Some(0));
        let snap = s.snapshot().expect("snapshot");
        assert_eq!(snap.name, "Aldar");
        assert_eq!(snap.size, 20.0);
        assert_eq!(snap.font, DEFAULT_LABEL_FONT);
    }

    /// Protects: re-selecting the label already being edited keeps the original snapshot, so
    /// cancel still restores the pre-edit state.
    #[test]
    fn reselecting_the_same_label_does_not_retake_the_snapshot() {
        let mut labels = one_label();
        let mut s = LabelEditSession::new();
        s.select(&labels, Some(0));
        labels[0].name = "Aldar Reach".into();
        s.select(&labels, Some(0));
        assert_eq!(s.snapshot().expect("snapshot").name, "Aldar");
    }

    /// Protects: cancel restores name/angle/size but not x/y (dragging commits at once), ends the
    /// session and returns true.
    #[test]
    fn cancel_restores_the_style_and_leaves_the_position_alone() {
        let mut labels = one_label();
        let mut s = LabelEditSession::new();
        s.select(&labels, Some(0));
        labels[0].name = "Aldar Reach".into();
        labels[0].angle = 45.0;
        labels[0].size = 33.0;
        labels[0].x = 11.0;
        labels[0].y = 12.0;
        assert!(s.cancel(&mut labels));
        assert_eq!(labels[0].name, "Aldar");
        assert_eq!(labels[0].angle, 3.0);
        assert_eq!(labels[0].size, 20.0);
        assert_eq!((labels[0].x, labels[0].y), (11.0, 12.0));
        assert_eq!(s.selected(), None);
    }

    /// Protects: confirm keeps the edits and clears the selection and the snapshot.
    #[test]
    fn confirm_keeps_the_edits() {
        let mut labels = one_label();
        let mut s = LabelEditSession::new();
        s.select(&labels, Some(0));
        labels[0].name = "Aldar Reach".into();
        s.confirm();
        assert_eq!(labels[0].name, "Aldar Reach");
        assert_eq!(s.selected(), None);
        assert!(s.snapshot().is_none());
    }

    /// Protects: cancel with nothing selected reverts nothing and returns false.
    #[test]
    fn cancelling_with_nothing_selected_reverts_nothing() {
        let mut labels = one_label();
        let mut s = LabelEditSession::new();
        assert!(!s.cancel(&mut labels));
    }

    /// Protects: selecting `None` clears both the selection and the snapshot.
    #[test]
    fn deselecting_clears_the_snapshot() {
        let labels = one_label();
        let mut s = LabelEditSession::new();
        s.select(&labels, Some(0));
        s.select(&labels, None);
        assert!(s.snapshot().is_none());
        assert_eq!(s.selected(), None);
    }

    /// Protects: selecting a different label takes a fresh snapshot of that label.
    #[test]
    fn selecting_a_different_label_retakes_the_snapshot() {
        let mut labels = one_label();
        labels.push(MapLabel::new(1.0, 1.0, "Bree"));
        let mut s = LabelEditSession::new();
        s.select(&labels, Some(0));
        s.select(&labels, Some(1));
        assert_eq!(s.snapshot().expect("snapshot").name, "Bree");
    }

    /// Protects: `label_resize_size` clamps its result to [8, 48] at both ends.
    #[test]
    fn resizing_clamps_between_eight_and_forty_eight() {
        assert_eq!(label_resize_size(16.0, 10.0, 10.0, 10.0, 10.0, 5.0), 8.0);
        assert_eq!(label_resize_size(16.0, 10.0, 10.0, 60.0, 60.0, 3.0), 48.0);
    }

    /// Protects: a pointer directly above the centre reads as 0 degrees.
    #[test]
    fn rotating_straight_up_is_zero_degrees() {
        // The handle's neutral direction: directly above the centre.
        assert!(label_rotate_deg(10.0, 10.0, 9.5, 0.0).abs() < 1e-12);
    }

    /// Protects: `label_rotate_deg` always returns a value in [-180, 180] for pointers in every quadrant.
    #[test]
    fn rotation_is_normalised_into_minus_180_to_180() {
        for (gx, gy) in [(0.0, 0.0), (20.0, 0.0), (0.0, 20.0), (20.0, 20.0), (9.5, 20.0)] {
            let d = label_rotate_deg(10.0, 10.0, gx, gy);
            assert!((-180.0..=180.0).contains(&d), "{d}");
        }
    }

    /// Protects: the arc handle at its neutral position (half a box above the centre, with the
    /// reference's +0.5 cell-centre pointer offset) reads zero.
    #[test]
    fn the_arc_handle_at_its_neutral_position_reads_zero() {
        // Neutral is local (0, -side/2): directly above the centre by half the
        // box. Pointer coordinates carry the +0.5 cell-centre offset the
        // reference applies to every hit test, so the neutral grid y is
        // cy - side/2 - 0.5, not cy - side/2.
        let side = 20.0;
        let v = label_arc_value(10.0, 10.0, 0.0, side, 9.5, 10.0 - side / 2.0 - 0.5);
        assert!(v.abs() < 1e-12, "{v}");
    }

    /// Protects: dragging the arc handle up gives a positive arc and down a negative one.
    #[test]
    fn dragging_the_arc_handle_up_domes_and_down_valleys() {
        let side = 20.0;
        let up = label_arc_value(10.0, 10.0, 0.0, side, 9.5, -20.0);
        let down = label_arc_value(10.0, 10.0, 0.0, side, 9.5, 30.0);
        assert!(up > 0.0);
        assert!(down < 0.0);
    }

    /// Protects: the arc handle value is clamped to [-1, 1] however far it is dragged.
    #[test]
    fn the_arc_handle_clamps_to_the_unit_range() {
        for gy in [-1000.0, 1000.0] {
            let v = label_arc_value(10.0, 10.0, 0.0, 20.0, 9.5, gy);
            assert!((-1.0..=1.0).contains(&v));
        }
    }

    /// Protects: `MapLabel::new` carries the reference's defaults (angle 0, arc 0, size 16, zoom
    /// mode, Georgia, #f0e4c8) and the design's fallback class Settlement.
    #[test]
    fn a_new_label_carries_the_references_own_defaults() {
        let lb = MapLabel::new(3.0, 4.0, "Aldar");
        assert_eq!((lb.angle, lb.arc, lb.size), (0.0, 0.0, 16.0));
        assert_eq!(lb.size_mode, LabelSizeMode::Zoom);
        assert_eq!(lb.font_or_default(), "Georgia, serif");
        assert_eq!(lb.color_or_default(), "#f0e4c8");
        // Step 1 of the ruling: the field exists, and a hand-placed label takes
        // the design's own fallback class rather than a sixth "none" state.
        assert_eq!(lb.class, LabelClass::Settlement);
    }

    // =======================================================================
    // Label classes, typography, and the generated pass
    // =======================================================================

    /// Protects: each class's key round-trips through `from_key`, its `index` equals its slot in
    /// `LABEL_CLASSES`, unknown and empty keys resolve to `None`, and the default class is Settlement.
    #[test]
    fn every_class_key_round_trips_and_indexes_its_own_slot() {
        assert_eq!(LABEL_CLASSES.len(), 5);
        for (i, c) in LABEL_CLASSES.into_iter().enumerate() {
            assert_eq!(c.index(), i, "{} indexes the wrong slot", c.key());
            assert_eq!(LabelClass::from_key(c.key()), Some(c));
            assert!(!c.label().is_empty());
        }
        assert_eq!(LabelClass::from_key("nope"), None);
        // What a project archive written before the field existed deserialises
        // to. It must not resolve to a class by accident.
        assert_eq!(LabelClass::from_key(""), None);
        assert_eq!(LabelClass::default(), LabelClass::Settlement);
    }

    /// Protects: `parts.js:363`'s `spec` column, pinned digit for digit. Mutating any one
    /// of these fifteen numbers changes what the map looks like and nothing
    /// else in the workspace would notice, which is exactly why they are here.
    #[test]
    fn the_typography_table_is_the_designs_own_five_specs() {
        // Protects: the five default type specs (size/halo/tracking, italic only for Water, five
        // distinct well-formed inks) match `parts.js:363` digit for digit.
        let t = |c| label_typography_default(c);
        // 26/2.5 · .28 em
        assert_eq!((t(LabelClass::Continental).size, t(LabelClass::Continental).halo, t(LabelClass::Continental).tracking), (26.0, 2.5, 0.28));
        // 18/2 · .20 em
        assert_eq!((t(LabelClass::Region).size, t(LabelClass::Region).halo, t(LabelClass::Region).tracking), (18.0, 2.0, 0.20));
        // 13/1.5 · .06 em
        assert_eq!((t(LabelClass::Settlement).size, t(LabelClass::Settlement).halo, t(LabelClass::Settlement).tracking), (13.0, 1.5, 0.06));
        // 15/1.5 · .14 em italic  -- the only italic row
        assert_eq!((t(LabelClass::Water).size, t(LabelClass::Water).halo, t(LabelClass::Water).tracking), (15.0, 1.5, 0.14));
        // 11/1.2 · .06 em
        assert_eq!((t(LabelClass::Landmark).size, t(LabelClass::Landmark).halo, t(LabelClass::Landmark).tracking), (11.0, 1.2, 0.06));

        for c in LABEL_CLASSES {
            assert_eq!(t(c).italic, c == LabelClass::Water, "{} disagrees about italic", c.key());
            let ink = t(c).ink;
            assert!(ink.len() == 7 && ink.starts_with('#'), "{} has a malformed swatch {ink}", c.key());
        }
        // ENV:702's five swatches, and they are all different -- five classes
        // sharing an ink would make the class list unreadable.
        let inks: std::collections::BTreeSet<&str> = LABEL_CLASSES.into_iter().map(|c| t(c).ink).collect();
        assert_eq!(inks.len(), 5);
        assert_eq!(t(LabelClass::Continental).ink, "#e0a34a");
        assert_eq!(t(LabelClass::Water).ink, "#6f9fb5");
    }

    /// Protects: every shipped spec lies within the slider ranges, and the ranges are the
    /// design's own 8..34, 0..4 and 0..0.40.
    #[test]
    fn every_shipped_spec_sits_inside_its_own_slider_range() {
        for c in LABEL_CLASSES {
            let t = label_typography_default(c);
            assert!((LABEL_CLASS_SIZE_RANGE.0..=LABEL_CLASS_SIZE_RANGE.1).contains(&t.size), "{}", c.key());
            assert!((LABEL_CLASS_HALO_RANGE.0..=LABEL_CLASS_HALO_RANGE.1).contains(&t.halo), "{}", c.key());
            assert!((LABEL_CLASS_TRACKING_RANGE.0..=LABEL_CLASS_TRACKING_RANGE.1).contains(&t.tracking), "{}", c.key());
        }
        // `parts.js:383`-`:385`'s own inverse maps: 8+p*26, p*4, p*0.4.
        assert_eq!(LABEL_CLASS_SIZE_RANGE, (8.0, 34.0));
        assert_eq!(LABEL_CLASS_HALO_RANGE, (0.0, 4.0));
        assert_eq!(LABEL_CLASS_TRACKING_RANGE, (0.0, 0.40));
    }

    /// Protects: the halo scales with the rendered size, floors at 1 px, and a halo setting of 0
    /// stays 0 (no halo).
    #[test]
    fn the_halo_travels_with_the_rendered_size_and_floors_at_one_pixel() {
        let t = label_typography_default(LabelClass::Continental); // 26 px / 2.5 px
        assert!((t.halo_px(26.0) - 2.5).abs() < 1e-12, "at nominal size the halo is the stated figure");
        assert!((t.halo_px(52.0) - 5.0).abs() < 1e-12, "doubling the glyph doubles the halo");
        // 4 px of glyph would give 0.38 px of halo, which does not rasterise.
        assert!((t.halo_px(4.0) - 1.0).abs() < 1e-12);
        // The slider's own zero end means no halo, not a one-pixel one.
        let off = LabelTypography { halo: 0.0, ..t };
        assert_eq!(off.halo_px(26.0), 0.0);
    }

    /// Protects: tracking is expressed in ems: 0.28 em at 100 px is 28 px, and 0 px stays 0.
    #[test]
    fn tracking_is_ems_of_the_rendered_size() {
        let t = label_typography_default(LabelClass::Continental); // .28 em
        assert!((t.tracking_px(100.0) - 28.0).abs() < 1e-12);
        assert_eq!(label_typography_default(LabelClass::Settlement).tracking_px(0.0), 0.0);
    }

    /// Protects: `set_field` clamps size/halo/tracking to their own ranges, rejects italic,
    /// unknown names and NaN, and a rejected write changes nothing.
    #[test]
    fn set_field_clamps_each_dial_to_its_own_range_and_rejects_the_rest() {
        let mut t = label_typography_default(LabelClass::Region);
        assert_eq!(t.set_field("size", 999.0), Some(LABEL_CLASS_SIZE_RANGE.1));
        assert_eq!(t.set_field("size", -5.0), Some(LABEL_CLASS_SIZE_RANGE.0));
        assert_eq!(t.set_field("halo", 3.0), Some(3.0));
        assert_eq!(t.halo, 3.0);
        assert_eq!(t.set_field("tracking", 9.0), Some(LABEL_CLASS_TRACKING_RANGE.1));
        assert_eq!(t.set_field("italic", 1.0), None, "italic is a spec attribute, not a dial");
        assert_eq!(t.set_field("nope", 1.0), None);
        let before = t;
        assert_eq!(t.set_field("size", f64::NAN), None);
        assert_eq!(t, before, "a rejected write leaves every field alone");
    }

    // ---- generate_labels ----

    /// Shorthand constructor for a [`LabelCandidate`].
    fn cand(class: LabelClass, name: &str, x: f64, y: f64, w: f64) -> LabelCandidate {
        LabelCandidate { class, name: name.to_string(), x, y, weight: w }
    }

    /// Protects: A NaN weight must not panic the sort.
    ///
    /// Pins the `total_cmp` at the comparator: with the old
    /// `partial_cmp(..).unwrap_or(Equal)` the relation is intransitive, Rust's
    /// sort detects the broken invariant, and the panic crosses the gdext
    /// boundary and takes the Godot process down. Reverting that one call makes
    /// this test panic rather than fail, which is still a red test.
    ///
    /// `n` is 40 because the panic is size-gated: the sort only runs its
    /// order-check on the larger merges, so a three-element case passes even
    /// with a broken comparator and would pin nothing.
    #[test]
    fn a_nan_weight_does_not_panic_the_sort() {
        // Protects: a NaN weight must not panic the candidate sort (`total_cmp`), drops no
        // candidates, and leaves the order stable across runs.
        let mut cands: Vec<LabelCandidate> = (0..40)
            .map(|i| cand(LabelClass::Settlement, &format!("T{i:03}"), i as f64, 0.0, i as f64))
            .collect();
        cands[7].weight = f64::NAN;

        let g = generate_labels(&cands, &LabelGenSettings::default(), &LABEL_TYPOGRAPHY_DEFAULTS, &[]);

        // Every candidate still comes out -- culling is off in the default
        // settings, so nothing may be dropped on the way through.
        assert_eq!(
            g.labels.len(),
            40,
            "a NaN weight must not swallow candidates, only order oddly"
        );
        // And the answer is stable: the NaN sorts to one definite place rather
        // than wherever the merge happened to leave it.
        let once: Vec<String> = g.labels.iter().map(|l| l.name.clone()).collect();
        let twice = generate_labels(&cands, &LabelGenSettings::default(), &LABEL_TYPOGRAPHY_DEFAULTS, &[]);
        let twice: Vec<String> = twice.labels.iter().map(|l| l.name.clone()).collect();
        assert_eq!(once, twice, "NaN must not make the order run-dependent");
    }

    /// Protects: output order is class order, then descending weight within a class, with
    /// nothing dropped by an uncapped run.
    #[test]
    fn the_pass_emits_in_class_order_and_by_descending_weight_within_a_class() {
        let cands = vec![
            cand(LabelClass::Settlement, "Small", 1.0, 1.0, 100.0),
            cand(LabelClass::Continental, "Landmass", 5.0, 5.0, 9000.0),
            cand(LabelClass::Settlement, "Big", 2.0, 2.0, 5000.0),
            cand(LabelClass::Landmark, "Peak", 3.0, 3.0, 0.9),
        ];
        let g = generate_labels(&cands, &LabelGenSettings::default(), &LABEL_TYPOGRAPHY_DEFAULTS, &[]);
        assert_eq!(g.labels.len(), 4, "nothing is dropped by an uncapped run");
        let seq: Vec<(&str, &str)> = g.labels.iter().map(|l| (l.class.key(), l.name.as_str())).collect();
        assert_eq!(
            seq,
            vec![("continental", "Landmass"), ("settlement", "Big"), ("settlement", "Small"), ("landmark", "Peak")]
        );
    }

    /// Protects: a generated label takes its class's size and ink, sits on its feature, is
    /// unrotated and unarched, and uses zoom-mode sizing.
    #[test]
    fn a_generated_label_carries_its_classs_own_type_spec() {
        let g = generate_labels(
            &[cand(LabelClass::Water, "Lake Enn", 4.0, 6.0, 40.0)],
            &LabelGenSettings::default(),
            &LABEL_TYPOGRAPHY_DEFAULTS,
            &[],
        );
        assert_eq!(g.labels.len(), 1);
        let lb = &g.labels[0];
        assert_eq!(lb.class, LabelClass::Water);
        assert_eq!(lb.size, 15.0, "the Water class's own nominal size, not MapLabel::new's 16");
        assert_eq!(lb.color_or_default(), "#6f9fb5");
        assert_eq!((lb.x, lb.y), (4.0, 6.0), "placed on its own feature");
        assert_eq!((lb.angle, lb.arc), (0.0, 0.0), "generated labels are never arched or angled");
        assert_eq!(lb.size_mode, LabelSizeMode::Zoom);
    }

    /// Protects: a per-class cap keeps the heaviest labels and reports the rest as `over_cap`,
    /// not as `suppressed`.
    #[test]
    fn a_cap_reports_what_it_dropped_rather_than_hiding_it() {
        let cands: Vec<LabelCandidate> =
            (0..10).map(|i| cand(LabelClass::Settlement, &format!("S{i}"), i as f64, 0.0, i as f64)).collect();
        let mut s = LabelGenSettings::default();
        s.max_per_class[LabelClass::Settlement.index()] = 3;
        let g = generate_labels(&cands, &s, &LABEL_TYPOGRAPHY_DEFAULTS, &[]);
        let c = g.counts[LabelClass::Settlement.index()];
        assert_eq!((c.available, c.drawn, c.over_cap), (10, 3, 7));
        assert_eq!(c.suppressed, 0, "a cap is not a cull, and must not be reported as one");
        // The three kept are the three heaviest, in order.
        assert_eq!(g.labels.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), vec!["S9", "S8", "S7"]);
    }

    /// Protects: a disabled class draws nothing yet still reports its `available` count.
    #[test]
    fn a_disabled_class_draws_nothing_but_still_reports_what_it_had() {
        let mut s = LabelGenSettings::default();
        s.enabled[LabelClass::Landmark.index()] = false;
        let g = generate_labels(
            &[cand(LabelClass::Landmark, "Gorge", 1.0, 1.0, 0.5), cand(LabelClass::Settlement, "Town", 2.0, 2.0, 500.0)],
            &s,
            &LABEL_TYPOGRAPHY_DEFAULTS,
            &[],
        );
        assert_eq!(g.labels.len(), 1);
        assert_eq!(g.labels[0].class, LabelClass::Settlement);
        let c = g.counts[LabelClass::Landmark.index()];
        assert_eq!((c.available, c.drawn, c.over_cap, c.suppressed), (1, 0, 0, 0));
    }

    /// Protects: an empty input still reports five class-ordered, zeroed count rows.
    #[test]
    fn an_empty_world_reports_five_zeroed_classes_rather_than_nothing() {
        let g = generate_labels(&[], &LabelGenSettings::default(), &LABEL_TYPOGRAPHY_DEFAULTS, &[]);
        assert!(g.labels.is_empty());
        assert_eq!(g.counts.len(), 5);
        for (i, c) in g.counts.iter().enumerate() {
            assert_eq!(c.class, LABEL_CLASSES[i], "the counts array is class-ordered");
            assert_eq!((c.available, c.drawn, c.over_cap, c.suppressed), (0, 0, 0, 0));
        }
    }

    /// Protects: equal weights are ordered totally (name, then x), so the output does not depend
    /// on input order.
    #[test]
    fn equal_weights_still_order_totally_so_two_runs_agree() {
        let cands = vec![
            cand(LabelClass::Settlement, "Bee", 9.0, 9.0, 1.0),
            cand(LabelClass::Settlement, "Ant", 1.0, 1.0, 1.0),
            cand(LabelClass::Settlement, "Ant", 0.0, 5.0, 1.0),
        ];
        let run = |c: &[LabelCandidate]| {
            generate_labels(c, &LabelGenSettings::default(), &LABEL_TYPOGRAPHY_DEFAULTS, &[])
                .labels
                .iter()
                .map(|l| (l.name.clone(), l.x))
                .collect::<Vec<_>>()
        };
        assert_eq!(run(&cands), vec![("Ant".to_string(), 0.0), ("Ant".to_string(), 1.0), ("Bee".to_string(), 9.0)]);
        let mut reversed = cands.clone();
        reversed.reverse();
        assert_eq!(run(&cands), run(&reversed), "input order must not reach the output");
    }

    /// Protects: a candidate with an empty name is not placed and not counted as available.
    #[test]
    fn an_unnamed_candidate_is_not_placed() {
        let g = generate_labels(&[cand(LabelClass::Region, "", 1.0, 1.0, 1.0)], &LabelGenSettings::default(), &LABEL_TYPOGRAPHY_DEFAULTS, &[]);
        assert!(g.labels.is_empty());
        assert_eq!(g.counts[LabelClass::Region.index()].available, 0);
    }

    // ---- collision culling ----

    /// The default metrics, with one number pinned so a drifting constant is a
    /// failing test rather than a quietly different map.
    fn cull_on() -> LabelGenSettings {
        let m = LabelCullMetrics::default();
        assert_eq!(
            (m.advance_ratio, m.line_height, m.zoom_base_px_per_cell),
            (0.5, 1.3, 2.0),
            "map_overlay.gd restates all three; a change here is a change there"
        );
        LabelGenSettings { cull: Some(m), ..Default::default() }
    }

    /// A settlement label's estimated box, in cells, at the shipped metrics.
    /// `13 px * (n*0.5 + 0.06*(n-1)) / 2` wide, `13 * 1.3 / 2 = 8.45` tall.
    fn settlement_box_w(chars: usize) -> f64 {
        let n = chars as f64;
        13.0 * (n * 0.5 + 0.06 * (n - 1.0)) / 2.0
    }

    /// Protects: the culling rect is the renderer's box formula over its px-per-cell: centred on the
    /// label, width from advance ratio and tracking, height from the line box.
    #[test]
    fn the_box_is_the_renderers_own_formula_divided_by_its_own_px_per_cell() {
        let mut lb = MapLabel::new(10.0, 20.0, "Ashfen");
        lb.class = LabelClass::Settlement;
        lb.size = 13.0;
        let r = label_cull_rect(&lb, 0.06, &LabelCullMetrics::default());
        assert_eq!((r.cx, r.cy), (10.0, 20.0), "the renderer's frame, no half-cell");
        assert!((r.w - settlement_box_w(6)).abs() < 1e-12, "w = {}", r.w);
        assert!((r.h - 13.0 * LABEL_BOX_LINE_HEIGHT / 2.0).abs() < 1e-12, "h = {}", r.h);
    }

    /// Protects: the invariance [`LabelRect`] claims: doubling the on-screen scale
    /// doubles the font px and the px-per-cell together, so the cell footprint
    /// is unchanged and the overlap answer cannot depend on the camera.
    #[test]
    fn a_zoom_mode_boxs_cell_footprint_does_not_move_with_the_zoom() {
        // Protects: `zoom_base_px_per_cell` is the only scale in the cull rect, so the cell
        // footprint cannot depend on the camera (halving it doubles the box).
        let lb = MapLabel::new(0.0, 0.0, "Ashfen");
        let base = label_cull_rect(&lb, 0.06, &LabelCullMetrics::default());
        // px_per_cell doubles => font px doubles => width in px doubles =>
        // width in cells is the same. That is the division this struct folds
        // into one constant, so the check is that the constant is the only
        // scale in the formula: halving it doubles the box exactly.
        let m = LabelCullMetrics { zoom_base_px_per_cell: 1.0, ..Default::default() };
        let half = label_cull_rect(&lb, 0.06, &m);
        assert!((half.w - base.w * 2.0).abs() < 1e-12);
        assert!((half.h - base.h * 2.0).abs() < 1e-12);
    }

    /// Protects: the measured advance ratio matters: at 0.5 two labels 6 cells apart collide, at
    /// 0.25 they do not.
    #[test]
    fn a_wider_font_makes_wider_boxes_and_culls_more() {
        // Two 3-glyph settlement names, 6 cells apart. At the shipped half-em
        // the boxes are 10.53 cells wide and 6 < 10.53 collides; at a quarter
        // em they are 5.655 and 6 clears. The measured ratio the shell sends is
        // therefore load-bearing, not decorative.
        let cands = vec![
            cand(LabelClass::Settlement, "Aaa", 0.0, 0.0, 9.0),
            cand(LabelClass::Settlement, "Bbb", 6.0, 0.0, 8.0),
        ];
        assert!((settlement_box_w(3) - 10.53).abs() < 1e-9, "{}", settlement_box_w(3));
        let narrow = LabelGenSettings {
            cull: Some(LabelCullMetrics { advance_ratio: 0.25, ..Default::default() }),
            ..Default::default()
        };
        assert_eq!(generate_labels(&cands, &narrow, &LABEL_TYPOGRAPHY_DEFAULTS, &[]).labels.len(), 2);
        assert_eq!(generate_labels(&cands, &cull_on(), &LABEL_TYPOGRAPHY_DEFAULTS, &[]).labels.len(), 1);
    }

    /// Protects: of two colliding labels the heavier survives and the lighter is counted in
    /// `suppressed`, never silently dropped.
    #[test]
    fn the_heavier_candidate_survives_and_the_lighter_one_is_counted_suppressed() {
        let cands = vec![
            cand(LabelClass::Settlement, "Small", 1.0, 1.0, 10.0),
            cand(LabelClass::Settlement, "Big", 1.0, 1.0, 5000.0),
        ];
        let g = generate_labels(&cands, &cull_on(), &LABEL_TYPOGRAPHY_DEFAULTS, &[]);
        assert_eq!(g.labels.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), vec!["Big"]);
        let c = g.counts[LabelClass::Settlement.index()];
        assert_eq!(
            (c.available, c.drawn, c.over_cap, c.suppressed),
            (2, 1, 0, 1),
            "a suppressed label is counted, never silently dropped"
        );
    }

    /// Protects: the whole reason culling is off by default in this crate: the same
    /// world, the same dials, one flag apart.
    #[test]
    fn culling_off_places_the_overlapping_pair_and_reports_no_suppression() {
        // Protects: with culling off (the engine default) overlapping labels are all placed and
        // nothing is reported suppressed.
        let cands = vec![
            cand(LabelClass::Settlement, "Small", 1.0, 1.0, 10.0),
            cand(LabelClass::Settlement, "Big", 1.0, 1.0, 5000.0),
        ];
        let g = generate_labels(&cands, &LabelGenSettings::default(), &LABEL_TYPOGRAPHY_DEFAULTS, &[]);
        assert_eq!(g.labels.len(), 2);
        assert_eq!(g.counts[LabelClass::Settlement.index()].suppressed, 0);
        assert!(LabelGenSettings::default().cull.is_none(), "the engine default is off");
    }

    /// Protects: the class order is largest-reading first, and the culler inherits it:
    /// the continental name is placed before the landmark descriptor under it,
    /// so the descriptor is the one that goes.
    #[test]
    fn a_bigger_class_wins_against_a_smaller_one_under_it() {
        // Protects: class order carries into culling: a continental name beats a landmark under it,
        // and the suppression is counted on the landmark's row.
        let cands = vec![
            cand(LabelClass::Landmark, "Falls", 40.0, 40.0, 0.9),
            cand(LabelClass::Continental, "Ardenne", 40.0, 40.0, 9000.0),
        ];
        let g = generate_labels(&cands, &cull_on(), &LABEL_TYPOGRAPHY_DEFAULTS, &[]);
        assert_eq!(g.labels.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), vec!["Ardenne"]);
        assert_eq!(g.counts[LabelClass::Landmark.index()].suppressed, 1, "counted on its own class's row");
        assert_eq!(g.counts[LabelClass::Continental.index()].suppressed, 0);
    }

    /// Protects: the lane's second hard rule. A hand-placed label is not in `candidates`
    /// and is not the pass's to move; it only ever takes space away.
    #[test]
    fn a_hand_placed_label_is_never_culled_by_a_generated_one() {
        // Protects: a hand-placed label is never culled or counted: it only reserves space, and the
        // generated label yields to it.
        let mut hand = MapLabel::new(40.0, 40.0, "Author's own name");
        hand.class = LabelClass::Settlement;
        let reserved = vec![label_cull_rect(&hand, 0.06, &LabelCullMetrics::default())];
        let cands = vec![cand(LabelClass::Continental, "Ardenne", 40.0, 40.0, 9000.0)];

        let g = generate_labels(&cands, &cull_on(), &LABEL_TYPOGRAPHY_DEFAULTS, &reserved);
        assert!(g.labels.is_empty(), "the continental name yields to the hand-placed one, not the reverse");
        assert_eq!(g.counts[LabelClass::Continental.index()].suppressed, 1);
        // And nothing in `reserved` is ever counted or returned.
        let total: usize = g.counts.iter().map(|c| c.available).sum();
        assert_eq!(total, 1, "a reservation is not a candidate");
    }

    /// Protects: reserved boxes have no effect when culling is off.
    #[test]
    fn a_reservation_is_ignored_entirely_when_culling_is_off() {
        let hand = MapLabel::new(40.0, 40.0, "Author's own name");
        let reserved = vec![label_cull_rect(&hand, 0.06, &LabelCullMetrics::default())];
        let cands = vec![cand(LabelClass::Continental, "Ardenne", 40.0, 40.0, 9000.0)];
        let g = generate_labels(&cands, &LabelGenSettings::default(), &LABEL_TYPOGRAPHY_DEFAULTS, &reserved);
        assert_eq!(g.labels.len(), 1);
    }

    /// Protects: deterministic and stable, which is the lane's first hard rule: input
    /// order must not reach the suppressed set either.
    #[test]
    fn the_suppressed_set_is_the_same_set_in_the_same_order_however_the_input_arrives() {
        // Protects: the culled set and the drawn order do not depend on input order, even with
        // many tied weights (the fixture is checked to collide).
        let cands: Vec<LabelCandidate> = (0..40)
            .map(|i| {
                cand(
                    LabelClass::Settlement,
                    &format!("Town{i:02}"),
                    (i % 8) as f64 * 5.0,
                    (i / 8) as f64 * 5.0,
                    // Deliberately many ties, so the name/x/y tie-break carries
                    // the whole ordering and with it the whole cull decision.
                    (i % 3) as f64,
                )
            })
            .collect();
        let run = |c: &[LabelCandidate]| {
            let g = generate_labels(c, &cull_on(), &LABEL_TYPOGRAPHY_DEFAULTS, &[]);
            (g.labels.iter().map(|l| l.name.clone()).collect::<Vec<_>>(), g.counts[LabelClass::Settlement.index()])
        };
        let forward = run(&cands);
        assert!(forward.1.suppressed > 0, "the fixture has to actually collide, or it proves nothing");
        assert_eq!(forward.1.drawn + forward.1.suppressed, 40);

        let mut reversed = cands.clone();
        reversed.reverse();
        assert_eq!(forward, run(&reversed), "input order must not reach the suppressed set");
        assert_eq!(forward, run(&cands), "and two identical runs agree");
    }

    /// Protects: a hand-placed label turned 90 degrees reserves a rect with its sides swapped,
    /// so it culls a label the unrotated box would have missed.
    #[test]
    fn a_rotated_hand_placed_box_reserves_the_space_it_actually_covers() {
        let mut flat = MapLabel::new(0.0, 0.0, "Long name here");
        flat.size = 20.0;
        let m = LabelCullMetrics::default();
        let a = label_cull_rect(&flat, 0.0, &m);
        let mut turned = flat.clone();
        turned.angle = 90.0;
        let b = label_cull_rect(&turned, 0.0, &m);
        assert!((b.w - a.h).abs() < 1e-9, "a quarter turn swaps the sides: {b:?} vs {a:?}");
        assert!((b.h - a.w).abs() < 1e-9);
        // A label the user turned 90 degrees now blocks a tall column, and a
        // generated label above it is suppressed where the unrotated box would
        // have missed.
        let above = vec![cand(LabelClass::Settlement, "Under", 0.0, a.w * 0.4, 100.0)];
        assert!(generate_labels(&above, &cull_on(), &LABEL_TYPOGRAPHY_DEFAULTS, &[b]).labels.is_empty());
        assert_eq!(generate_labels(&above, &cull_on(), &LABEL_TYPOGRAPHY_DEFAULTS, &[a]).labels.len(), 1);
    }

    /// Protects: culling must fail towards drawing. A box it cannot measure is not a
    /// licence to delete a name.
    #[test]
    fn an_unmeasurable_box_overlaps_nothing_and_suppresses_nothing() {
        // Protects: culling fails towards drawing: a NaN rect overlaps nothing, and a zero
        // `zoom_base_px_per_cell` falls back to the shipped scale.
        let nan = LabelRect { cx: f64::NAN, cy: 0.0, w: 10.0, h: 10.0 };
        let real = LabelRect { cx: 0.0, cy: 0.0, w: 10.0, h: 10.0 };
        assert!(!nan.overlaps(&real));
        assert!(!real.overlaps(&nan));
        assert!(real.overlaps(&real));
        // And a caller that hands the metrics a degenerate scale gets the
        // shipped one back rather than an infinite box that culls the world.
        let lb = MapLabel::new(0.0, 0.0, "Ashfen");
        let bad = LabelCullMetrics { zoom_base_px_per_cell: 0.0, ..Default::default() };
        assert_eq!(label_cull_rect(&lb, 0.06, &bad), label_cull_rect(&lb, 0.06, &LabelCullMetrics::default()));
    }

    /// A zoom-mode label's box with a known fit, as a literal. Size 15 at 0.464
    /// px/cell is 3.48 nominal px, which `_label_font_px` lifts to the 8 px floor.
    fn fitted(ppc: f64) -> LabelCullMetrics {
        LabelCullMetrics { px_per_cell: Some(ppc), ..Default::default() }
    }

    /// Protects: with `px_per_cell` known, the box is the DRAWN label's -- font
    /// clamped to [8, 96] and truncated -- not an unclamped `size*ppc/base`
    /// one. 8 px * 1.3 / 0.464 = 22.41 cells tall where the legacy box is
    /// 15 * 1.3 / 2 = 9.75; ceiling and unclamped regimes are literals too.
    #[test]
    fn the_cull_box_follows_the_drawn_font_clamp() {
        let mut lb = MapLabel::new(0.0, 0.0, "Lake Valarccastra"); // 17 glyphs
        lb.size = 15.0;
        let floor = label_cull_rect(&lb, 0.0, &fitted(0.464));
        assert!((floor.h - 8.0 * 1.3 / 0.464).abs() < 1e-9, "floor h {floor:?}");
        assert!((floor.w - 8.0 * 17.0 * 0.5 / 0.464).abs() < 1e-9, "floor w {floor:?}");
        let legacy = label_cull_rect(&lb, 0.0, &LabelCullMetrics::default());
        assert!((legacy.h - 9.75).abs() < 1e-9 && (legacy.w - 63.75).abs() < 1e-9, "legacy {legacy:?}");
        // Unclamped regime: 15 * 4 / 2 = 30 px, truncated 30.
        let mid = label_cull_rect(&lb, 0.0, &fitted(4.0));
        assert!((mid.h - 30.0 * 1.3 / 4.0).abs() < 1e-9, "mid {mid:?}");
        // Ceiling: 15 * 40 / 2 = 300 nominal -> 96.
        let top = label_cull_rect(&lb, 0.0, &fitted(40.0));
        assert!((top.h - 96.0 * 1.3 / 40.0).abs() < 1e-9, "top {top:?}");
        // Truncation, as `int(clampf(..))`: 15 * 2.5 / 2 = 18.75 -> 18.
        let trunc = label_cull_rect(&lb, 0.0, &fitted(2.5));
        assert!((trunc.h - 18.0 * 1.3 / 2.5).abs() < 1e-9, "trunc {trunc:?}");
    }

    /// Protects: `LabelSizeMode::Fixed` holds `size` px (`_label_font_px`'s
    /// fixed branch), so its box does not follow the fit's scaling -- 15 px
    /// over 0.464 px/cell, not the 8 px floor a zoom label gets there.
    #[test]
    fn a_fixed_label_is_boxed_at_its_own_pixel_size_whatever_the_fit() {
        let mut lb = MapLabel::new(0.0, 0.0, "Ashfen");
        lb.size = 15.0;
        lb.size_mode = LabelSizeMode::Fixed;
        let r = label_cull_rect(&lb, 0.0, &fitted(0.464));
        assert!((r.h - 15.0 * 1.3 / 0.464).abs() < 1e-9, "{r:?}");
        lb.size_mode = LabelSizeMode::Zoom;
        let z = label_cull_rect(&lb, 0.0, &fitted(0.464));
        assert!(z.h < r.h, "the zoom label sits on the 8 px floor: {z:?} vs {r:?}");
    }

    /// Protects: `None` ("unknown") and a non-positive / non-finite `Some` fall
    /// back to the unclamped model rather than a plausible-looking scale.
    #[test]
    fn an_unknown_or_degenerate_fit_keeps_the_legacy_box() {
        let mut lb = MapLabel::new(0.0, 0.0, "Ashfen");
        lb.size = 15.0;
        let legacy = label_cull_rect(&lb, 0.06, &LabelCullMetrics::default());
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(label_cull_rect(&lb, 0.06, &fitted(bad)), legacy, "{bad}");
        }
    }

    /// Protects: the shipped defect end to end. Two water labels 15 cells
    /// apart: the legacy boxes are 9.75 tall and miss; the drawn labels (8 px
    /// floor at 0.464 px/cell, 22.4 cells tall) collide, so one is culled.
    #[test]
    fn a_pair_that_fits_unclamped_is_culled_once_the_drawn_font_is_known() {
        let pair = vec![
            cand(LabelClass::Water, "Lake Valarccastra", 100.0, 100.0, 10.0),
            cand(LabelClass::Water, "Lake Impvalcastra", 100.0, 115.0, 5.0),
        ];
        let mut s = LabelGenSettings { cull: Some(LabelCullMetrics::default()), ..Default::default() };
        assert_eq!(generate_labels(&pair, &s, &LABEL_TYPOGRAPHY_DEFAULTS, &[]).labels.len(), 2);
        s.cull = Some(fitted(0.464));
        let g = generate_labels(&pair, &s, &LABEL_TYPOGRAPHY_DEFAULTS, &[]);
        assert_eq!(g.labels.len(), 1);
        assert_eq!(g.counts[LabelClass::Water.index()].suppressed, 1);
    }

    /// Protects: two rects that only share an edge do not overlap; 0.01 of overlap does.
    #[test]
    fn touching_edges_do_not_count_as_a_collision() {
        let a = LabelRect { cx: 0.0, cy: 0.0, w: 10.0, h: 4.0 };
        let b = LabelRect { cx: 10.0, cy: 0.0, w: 10.0, h: 4.0 };
        assert!(!a.overlaps(&b), "centres exactly one full width apart share an edge, not an area");
        let c = LabelRect { cx: 9.99, cy: 0.0, w: 10.0, h: 4.0 };
        assert!(a.overlaps(&c));
    }

    /// Protects: the culler is a linear scan of the accepted set per candidate, and the
    /// obvious objection is that this is quadratic. It is not, in the shape
    /// that matters: the accepted set *saturates* at roughly map area over box
    /// area, because a label that fits has to fit somewhere nothing else is.
    /// Measured here, spread over a 900x900 world, **debug build**:
    ///
    /// | candidates | drawn | suppressed | time |
    /// |---|---|---|---|
    /// | 500 | 500 | 0 | 0.18 ms |
    /// | 2 000 | 1 022 | 978 | 1.3 ms |
    /// | 5 000 | 1 690 | 3 310 | 4.2 ms |
    /// | 12 000 | 1 540 | 10 460 | 9.6 ms |
    ///
    /// `drawn` stops growing while `n` keeps going, which is the saturation.
    /// Against the water class's own connected-component fill over the whole
    /// raster — which is why `_label_class_dial` defers the re-run to a
    /// slider's *release* — this is not the expensive half of the pass, and a
    /// spatial index would be complexity bought for nothing.
    ///
    /// Kept `#[ignore]`d and assertion-free for `landmark_timing.rs`' reason: a
    /// wall-clock bound in CI is a flake, and the number above is a record, not
    /// a contract. Re-run with
    /// `cargo test -p cartalith-civ --lib cull_timing_probe -- --ignored --nocapture`.
    #[test]
    #[ignore = "timing probe, not an assertion"]
    fn cull_timing_probe() {
        // Protects: nothing: an `#[ignore]`d timing probe with no assertions, kept to record the
        // culler's cost; its numbers are a record, not a contract.
        for n in [500usize, 2000, 5000, 12000] {
            let cands: Vec<LabelCandidate> = (0..n)
                .map(|i| {
                    let s = (n as f64).sqrt().ceil() as usize;
                    let pitch = 900.0 / s as f64;
                    cand(
                        LabelClass::Settlement,
                        &format!("Town{i:05}"),
                        (i % s) as f64 * pitch,
                        (i / s) as f64 * pitch,
                        i as f64,
                    )
                })
                .collect();
            let t = std::time::Instant::now();
            let g = generate_labels(&cands, &cull_on(), &LABEL_TYPOGRAPHY_DEFAULTS, &[]);
            let c = g.counts[LabelClass::Settlement.index()];
            println!("n={n} drawn={} suppressed={} in {:?}", c.drawn, c.suppressed, t.elapsed());
        }
    }

    // ---- lake_features ----

    /// `gw x gh` of land with the listed cells set to lake.
    fn water_grid(gw: usize, gh: usize, lake: &[(usize, usize)]) -> Vec<u8> {
        let mut w = vec![0u8; gw * gh];
        for &(x, y) in lake {
            w[y * gw + x] = 2;
        }
        w
    }

    /// Protects: lake components are 4-connected: a diagonal touch is two lakes, largest first,
    /// with exact centroids.
    #[test]
    fn two_lakes_touching_only_diagonally_are_two_lakes() {
        // A 3x3 block at (1,1) and a single cell at (4,4) -- diagonal from the
        // block's corner (3,3) is (4,4), so an 8-connected fill would merge
        // them. 4-connected must not.
        let mut cells: Vec<(usize, usize)> = Vec::new();
        for y in 1..4 {
            for x in 1..4 {
                cells.push((x, y));
            }
        }
        cells.push((4, 4));
        let w = water_grid(8, 8, &cells);
        let lakes = lake_features(&w, 8, 8, 1);
        assert_eq!(lakes.len(), 2);
        assert_eq!(lakes[0].cells, 9, "largest first");
        assert_eq!(lakes[1].cells, 1);
        assert!((lakes[0].cx - 2.0).abs() < 1e-12 && (lakes[0].cy - 2.0).abs() < 1e-12);
        assert!((lakes[1].cx - 4.0).abs() < 1e-12);
    }

    /// Protects: A U-shaped lake's centroid is on the land inside the U; its label must
    /// sit on the lake instead. A compact lake alongside keeps its fractional
    /// centroid exactly — the snap is for bodies that need it, not a rounding.
    #[test]
    fn a_crescent_lake_is_labelled_on_its_own_water_not_its_centroid() {
        // Protects: a crescent lake's anchor snaps to the nearest lake cell when its centroid is on
        // land, while a compact lake keeps its fractional centroid.
        let mut cells: Vec<(usize, usize)> = (1..=7).map(|x| (x, 1)).collect(); // the bar
        for y in 2..=6 {
            cells.push((1, y));
            cells.push((7, y));
        }
        // 17 cells; centroid (4, 47/17 = 2.76), which rounds to (4, 3): land.
        cells.extend([(9, 5), (10, 5), (9, 6), (10, 6)]); // 2x2, centroid (9.5, 5.5)
        let w = water_grid(12, 9, &cells);
        let lakes = lake_features(&w, 12, 9, 1);
        assert_eq!(lakes.len(), 2);
        assert_eq!(lakes[0].cells, 17);
        assert_eq!((lakes[0].cx, lakes[0].cy), (4.0, 1.0), "nearest lake cell to (4, 2.76)");
        assert_eq!(w[lakes[0].cy as usize * 12 + lakes[0].cx as usize], 2, "the anchor is lake");
        assert_eq!((lakes[1].cx, lakes[1].cy), (9.5, 5.5), "a compact lake keeps its centroid");
    }

    /// Protects: bodies under `min_cells` get no name, and a `min_cells` of 0 is raised to 1
    /// rather than admitting an empty body.
    #[test]
    fn a_pond_under_the_floor_gets_no_name() {
        let w = water_grid(8, 8, &[(2, 2), (2, 3)]);
        assert!(lake_features(&w, 8, 8, 3).is_empty());
        assert_eq!(lake_features(&w, 8, 8, 2).len(), 1);
        // `min_cells = 0` must not admit a zero-cell body; the floor is raised
        // to 1 rather than trusted.
        assert_eq!(lake_features(&w, 8, 8, 0).len(), 1);
    }

    /// Protects: the constant a caller gets when it does not choose one. It is a design
    /// value, so it is pinned; see `LAKE_LABEL_MIN_CELLS`' own reasoning for
    /// where 24 comes from.
    #[test]
    fn the_lake_floor_is_the_stated_footprint() {
        // Protects: `LAKE_LABEL_MIN_CELLS` is 24, 25 cells qualify and 23 do not.
        assert_eq!(LAKE_LABEL_MIN_CELLS, 24);
        let mut cells: Vec<(usize, usize)> = Vec::new();
        for y in 0..5 {
            for x in 0..5 {
                cells.push((x + 1, y + 1)); // 25 cells, one over the floor
            }
        }
        let w = water_grid(16, 16, &cells);
        assert_eq!(lake_features(&w, 16, 16, LAKE_LABEL_MIN_CELLS).len(), 1);
        cells.truncate(23);
        let w = water_grid(16, 16, &cells);
        assert!(lake_features(&w, 16, 16, LAKE_LABEL_MIN_CELLS).is_empty());
    }

    /// Protects: lake names are non-empty, unique, read as water ("Lake X", "X Mere" or "X
    /// Water") and deterministic for the same grid.
    #[test]
    fn lake_names_are_non_empty_unique_and_read_as_water() {
        // Twelve separated single-cell lakes on a 16x16 grid.
        let cells: Vec<(usize, usize)> = (0..12).map(|i| (1 + (i % 4) * 4, 1 + (i / 4) * 4)).collect();
        let w = water_grid(16, 16, &cells);
        let lakes = lake_features(&w, 16, 16, 1);
        assert_eq!(lakes.len(), 12);
        let mut seen: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
        for l in &lakes {
            assert!(!l.name.trim().is_empty(), "an unnamed lake is not a labellable feature");
            assert!(seen.insert(l.name.as_str()), "duplicate lake name {}", l.name);
            let watery = l.name.starts_with("Lake ") || l.name.ends_with(" Mere") || l.name.ends_with(" Water");
            assert!(watery, "{} does not read as a lake", l.name);
        }
        // Deterministic: the same grid names the same lakes.
        assert_eq!(lake_features(&w, 16, 16, 1), lakes);
    }

    /// Protects: what [`CIV_LAKE_NAME_RNG_SEED_INPUT`] exists for, asserted rather than
    /// assumed.
    ///
    /// [`crate::civ_continent_name_rng`]'s own doc records the bug that
    /// produced this rule: two entity kinds drawing from one fixed-seed
    /// generator get the *same first name*, and the map says one word twice.
    /// A test that only checked uniqueness within the lake list would pass on a
    /// seed that collided with the continent stream, so the assertion has to be
    /// across streams.
    #[test]
    fn the_lake_naming_stream_does_not_start_where_the_other_two_do() {
        // Protects: the lake name stream's first name differs from the continent and settlement
        // streams', so one word is not said twice on the map.
        let mut seen = std::collections::BTreeSet::new();
        let lake = crate::naming::civ_settle_name_bounded(&mut civ_lake_name_rng(), 1, &mut seen);
        let mut seen2 = std::collections::BTreeSet::new();
        let continent = crate::naming::civ_settle_name_bounded(&mut crate::civ_continent_name_rng(), 1, &mut seen2);
        let mut seen3 = std::collections::BTreeSet::new();
        let settlement = crate::naming::civ_settle_name_bounded(&mut crate::civ_name_rng(), 1, &mut seen3);
        assert_ne!(lake, continent, "a lake and a continent would be named the same thing");
        assert_ne!(lake, settlement, "a lake and a settlement would be named the same thing");
    }

    /// Protects: every one of `FeatureKind::Lake`'s three forms is reachable. A weight
    /// driven to an endpoint would silently make a map's lakes all read alike,
    /// and nothing else here would notice.
    #[test]
    fn all_three_lake_forms_actually_occur() {
        // Protects: all three lake name forms occur over 40 lakes, with "Lake X" the most common.
        let cells: Vec<(usize, usize)> = (0..40).map(|i| (1 + (i % 8) * 4, 1 + (i / 8) * 4)).collect();
        let w = water_grid(36, 36, &cells);
        let lakes = lake_features(&w, 36, 36, 1);
        assert_eq!(lakes.len(), 40);
        let (mut lake_form, mut mere, mut water) = (0, 0, 0);
        for l in &lakes {
            if l.name.starts_with("Lake ") {
                lake_form += 1;
            } else if l.name.ends_with(" Mere") {
                mere += 1;
            } else if l.name.ends_with(" Water") {
                water += 1;
            }
        }
        assert_eq!(lake_form + mere + water, 40, "every name took one of the three forms");
        assert!(lake_form > 0 && mere > 0 && water > 0, "forms: {lake_form}/{mere}/{water}");
        // "Lake X" is meant to dominate -- see `decorate`'s own comment.
        assert!(lake_form > mere && lake_form > water, "forms: {lake_form}/{mere}/{water}");
    }

    /// Protects: a named lake's line is drawn over that lake only: the flood stops at land and does not cross to a
    /// lake touching it diagonally (`lake_features`' 4-connected rule). MUTATION: adding the diagonal neighbours joins
    /// the two lakes.
    #[test]
    fn lake_cells_takes_one_four_connected_lake() {
        // 0 land, 2 lake: a 2x2 lake and a lake touching it only at a corner.
        #[rustfmt::skip]
        let w = [
            2, 2, 0, 0,
            2, 2, 0, 0,
            0, 0, 2, 2,
            0, 0, 1, 2,
        ];
        assert_eq!(lake_cells(&w, 4, 4, 5, false), vec![0, 1, 4, 5]);
        assert_eq!(lake_cells(&w, 4, 4, 15, false), vec![10, 11, 15]);
    }

    /// Rows of `f` as `(name, cx, cy, cells)`.
    fn lake_rows(f: Vec<LakeFeature>) -> Vec<(String, f64, f64, usize)> {
        f.into_iter().map(|l| (l.name, l.cx, l.cy, l.cells)).collect()
    }

    /// Protects (OG-11d): a planet's lake over the date line is one lake: one size, one name, a row for each visible part;
    /// a region's two lakes at its sides stay two. MUTATIONS: `if wrap` as `if false` or `if true`; `size` as the largest
    /// part's; `take_while` floor left out; `.max(1)` as `.max(0)`.
    #[test]
    fn a_lake_over_the_date_line_is_one_lake() {
        // Row 1: six cells in the west and four in the east, 10 together. Row 4: a lake of 8 in the middle.
        let mut cells: Vec<(usize, usize)> = (0..6).chain(16..20).map(|x| (x, 1)).collect();
        cells.extend((6..14).map(|x| (x, 4)));
        let w = water_grid(20, 8, &cells);
        let n = lake_names(3, None);
        let row = |i: usize, x: f64, y: f64, c: usize| (n[i].clone(), x, y, c);
        let at = |floor, wrap| lake_rows(lake_features_styled(&w, 20, 8, floor, None, wrap));
        assert_eq!(at(1, false), [row(0, 9.5, 4.0, 8), row(1, 2.5, 1.0, 6), row(2, 17.5, 1.0, 4)]);
        assert_eq!(at(1, true), [row(0, 2.5, 1.0, 6), row(0, 17.5, 1.0, 4), row(1, 9.5, 4.0, 8)]);
        assert_eq!(at(5, true), [row(0, 2.5, 1.0, 6), row(1, 9.5, 4.0, 8)], "the small part has no label, the lake its name");
        assert_eq!(at(9, true), [row(0, 2.5, 1.0, 6)], "neither part is large enough, the lake is: one label");
        assert!(at(11, true).is_empty());
        assert_eq!(lake_cells(&w, 20, 8, 20, true).len(), 10);
        assert_eq!(lake_cells(&w, 20, 8, 39, true).len(), 10);
        assert_eq!(lake_cells(&w, 20, 8, 20, false).len(), 6);
    }

    /// Protects (OG-11d): three parts that meet only over the date line are one lake (two joins, the second onto a lake
    /// already joined). MUTATION: relabel only component `b` itself, not all that were joined to it.
    #[test]
    fn a_lake_of_three_parts_over_the_date_line_is_one_lake() {
        // By first cell: the bracket that reaches the west side in row 3, the west part of row 1, the east part of rows 1 to 3.
        let bracket = [(3, 0), (3, 1), (3, 2), (3, 3), (2, 3), (1, 3), (0, 3)];
        let w = water_grid(9, 6, &[&bracket[..], &[(0, 1), (1, 1)], &[(8, 1), (8, 2), (8, 3)]].concat());
        let lakes = lake_features_styled(&w, 9, 6, 1, None, true);
        assert_eq!(lakes.iter().map(|l| l.cells).collect::<Vec<_>>(), [7, 3, 2]);
        assert!(lakes.iter().all(|l| l.name == lakes[0].name));
        assert_eq!(lake_cells(&w, 9, 6, 9, true).len(), 12);
    }

    /// Protects (OG-11d): turning a planet's map renames no lake. Every start column of a planet with a lake over the date
    /// line and lakes of other sizes gives each lake the name it has at column 0. MUTATION: `if wrap` as `if false`.
    #[test]
    fn turning_the_map_renames_no_lake() {
        let (gw, gh) = (24usize, 12usize);
        let mut cells: Vec<(usize, usize)> = (0..5).chain(20..24).map(|x| (x, 2)).collect(); // 9, over the line
        cells.extend((6..13).map(|x| (x, 5))); // 7
        cells.extend((14..20).map(|x| (x, 8))); // 6
        let w = water_grid(gw, gh, &cells);
        let name_at = |w: &[u8], x: usize, y: usize| {
            let body = lake_cells(w, gw, gh, y * gw + x, true);
            let on = |l: &LakeFeature| body.contains(&(l.cy.round() as usize * gw + l.cx.round() as usize));
            lake_features_styled(w, gw, gh, 1, None, true).into_iter().find(on).map(|l| l.name)
        };
        for off in 0..gw {
            let turned: Vec<u8> = (0..gw * gh).map(|i| w[i / gw * gw + (i % gw + off) % gw]).collect();
            for (x, y) in [(0, 2), (8, 5), (16, 8)] {
                let now = name_at(&turned, (x + gw - off) % gw, y);
                assert!(now.is_some() && now == name_at(&w, x, y), "lake at {x},{y} turned by {off}: {now:?}");
            }
        }
    }

    /// Protects: a water grid whose length does not match gw * gh (or an empty grid) yields no lakes.
    #[test]
    fn lake_features_refuse_a_grid_that_does_not_match_its_own_dimensions() {
        assert!(lake_features(&[2, 2, 2], 8, 8, 1).is_empty());
        assert!(lake_features(&[], 0, 0, 1).is_empty());
    }

    /// Protects: ocean cells (classification 1) are never lake bodies; only code 2 counts.
    #[test]
    fn ocean_is_not_a_lake() {
        let mut w = vec![1u8; 64]; // all ocean
        w[9] = 2;
        let lakes = lake_features(&w, 8, 8, 1);
        assert_eq!(lakes.len(), 1);
        assert_eq!(lakes[0].cells, 1);
    }

    // ---- label_candidates ----

    /// A town named `name` at (x, y) with `pop`, faction 1, suitability 0.5, not coastal.
    fn settlement(name: &str, x: usize, y: usize, pop: u32) -> crate::NamedSettlement {
        crate::NamedSettlement {
            tid: 0,
            placement: crate::SettlementPlacement {
                x,
                y,
                suit: 0.5,
                faction: 1,
                capital: false,
                kind: crate::SettlementKind::Town,
                coastal: false,
            },
            name: name.to_string(),
            pop,
        }
    }

    /// Protects: `label_candidates` yields one candidate per named feature of every class
    /// (skipping a province with no seat), at the documented anchors, and the whole
    /// chain places all six.
    #[test]
    fn the_sweep_finds_one_candidate_per_named_feature() {
        let settlements = vec![settlement("Aldar", 10, 20, 5000), settlement("Bryn", 30, 40, 900)];
        let continents = vec![crate::Continent {
            id: 1,
            name: "Greater Enn".to_string(),
            cells: 4000,
            min_x: 0,
            min_y: 0,
            max_x: 63,
            max_y: 63,
            cx: 31.5,
            cy: 31.5,
            faction: 1,
        }];
        let provinces = vec![
            crate::Province { id: 1, faction: 1, name: "Aldar Province".to_string(), capital_settlement_index: 0 },
            // Out of range: no seat, so no position to be labelled at.
            crate::Province { id: 2, faction: 1, name: "Nowhere".to_string(), capital_settlement_index: 99 },
        ];
        let landmarks = vec![crate::landmark::Landmark {
            id: 1,
            kind: "waterfall".to_string(),
            class: crate::landmark::LandmarkClass::Regional,
            x: 7,
            y: 8,
            elevation: 300.0,
            score: 0.8,
            importance: 0.6,
            causal: Vec::new(),
            seed: 1,
            label: None,
            figure: None,
        }];
        let water = water_grid(16, 16, &(0..5).flat_map(|y| (0..5).map(move |x| (x + 1, y + 1))).collect::<Vec<_>>());

        let world = LabelWorld {
            continents: &continents,
            provinces: &provinces,
            settlements: &settlements,
            landmarks: &landmarks,
            water: Some(&water),
            gw: 16,
            gh: 16,
            lakes_wrap: false,
            lake_min_cells: 0, // -> LAKE_LABEL_MIN_CELLS
            lake_style: None,
            settlement_at: &[],
            ranges: &[],
        };
        let cands = label_candidates(&world);
        let by_class = |c: LabelClass| cands.iter().filter(|k| k.class == c).count();
        assert_eq!(by_class(LabelClass::Continental), 1);
        assert_eq!(by_class(LabelClass::Region), 1, "the seatless province is skipped, not placed at the origin");
        assert_eq!(by_class(LabelClass::Settlement), 2);
        assert_eq!(by_class(LabelClass::Water), 1);
        assert_eq!(by_class(LabelClass::Landmark), 1);
        assert_eq!(cands.len(), 6);

        let region = cands.iter().find(|k| k.class == LabelClass::Region).unwrap();
        // The capital sits in cell (10, 20); its label is at that cell's
        // centre, the point frame `_draw_labels` projects (item 3 of
        // "Four map-data defects": this was (10, 20), the cell's corner).
        assert_eq!((region.x, region.y), (10.5, 20.5), "a region is labelled at its capital's cell centre");
        assert_eq!(region.weight, 5000.0);
        let lm = cands.iter().find(|k| k.class == LabelClass::Landmark).unwrap();
        assert_eq!(lm.name, "Waterfall", "no landmark naming pass exists; the kind's own label is used");
        assert_eq!((lm.x, lm.y), (7.5, 8.5), "landmark cell (7, 8), anchored at its centre");
        assert_eq!(lm.weight, 0.6);

        // And the whole chain: candidates in, placed labels out.
        let g = generate_labels(&cands, &LabelGenSettings::default(), &LABEL_TYPOGRAPHY_DEFAULTS, &[]);
        assert_eq!(g.labels.len(), 6);
        assert_eq!(g.counts.iter().map(|c| c.drawn).sum::<usize>(), 6);
        assert_eq!(g.labels[0].name, "Greater Enn");
    }

    /// Protects: item 3 of `OUTSTANDING_WORK.md`'s "Four map-data defects":
    /// **every one of the five classes** is anchored at its feature's cell
    /// centre, the point frame `map_overlay.gd::_draw_labels` draws in. Each
    /// feature sits in a known cell, and each expected anchor is that cell
    /// plus a literal half -- not `CELL_CENTRE`, so mutating the constant (or
    /// dropping it from any one class) turns this red. The continent and the
    /// lake exercise the centroid path: a 5 x 5 lake over cells 1..=5 has its
    /// centroid at cell 3, whose centre is 3.5.
    #[test]
    fn every_class_is_anchored_at_its_cell_centre() {
        // Protects: all five classes anchor at the feature's cell centre (cell + a literal 0.5), so
        // the offset constant cannot be dropped from any class unnoticed.
        let settlements = vec![settlement("Aldar", 10, 20, 5000)];
        let continents = vec![crate::Continent {
            id: 1,
            name: "Greater Enn".to_string(),
            cells: 4000,
            min_x: 0,
            min_y: 0,
            max_x: 62,
            max_y: 62,
            cx: 31.0,
            cy: 12.0,
            faction: 1,
        }];
        let provinces = vec![crate::Province { id: 1, faction: 1, name: "Aldar Province".to_string(), capital_settlement_index: 0 }];
        let landmarks = vec![crate::landmark::Landmark {
            id: 1,
            kind: "waterfall".to_string(),
            class: crate::landmark::LandmarkClass::Regional,
            x: 7,
            y: 8,
            elevation: 300.0,
            score: 0.8,
            importance: 0.6,
            causal: Vec::new(),
            seed: 1,
            label: None,
            figure: None,
        }];
        let water = water_grid(16, 16, &(0..5).flat_map(|y| (0..5).map(move |x| (x + 1, y + 1))).collect::<Vec<_>>());
        let world = LabelWorld {
            continents: &continents,
            provinces: &provinces,
            settlements: &settlements,
            landmarks: &landmarks,
            water: Some(&water),
            gw: 16,
            gh: 16,
            lakes_wrap: false,
            lake_min_cells: 0,
            lake_style: None,
            settlement_at: &[],
            ranges: &[],
        };
        let cands = label_candidates(&world);
        let at = |c: LabelClass| cands.iter().find(|k| k.class == c).map(|k| (k.x, k.y)).expect("one per class");
        assert_eq!(at(LabelClass::Continental), (31.5, 12.5));
        assert_eq!(at(LabelClass::Region), (10.5, 20.5));
        assert_eq!(at(LabelClass::Settlement), (10.5, 20.5));
        assert_eq!(at(LabelClass::Water), (3.5, 3.5));
        assert_eq!(at(LabelClass::Landmark), (7.5, 8.5));
    }

    /// Protects: an empty `LabelWorld` yields no candidates and no labels, without panicking.
    #[test]
    fn a_world_with_no_civilisation_layer_yields_nothing_and_does_not_panic() {
        let cands = label_candidates(&LabelWorld::default());
        assert!(cands.is_empty());
        let g = generate_labels(&cands, &LabelGenSettings::default(), &LABEL_TYPOGRAPHY_DEFAULTS, &[]);
        assert!(g.labels.is_empty());
    }

    /// Protects: the pass over a **real generated world**, not a hand-built fixture.
    ///
    /// This exists because of this port's own repeated failure mode: four
    /// subsystems shipped tests that passed on silently-empty golden output.
    /// Every other test above builds its own water grid, so all of them would
    /// still pass if `build_water_bodies`' real classification never produced a
    /// single lake component this fill could find. This one asserts it does,
    /// against terrain the engine actually generated.
    #[test]
    fn a_real_generated_world_yields_real_water_labels() {
        // Protects: the label pass over a real generated world (not a fixture) finds real lake
        // bodies: every lake cell lands in exactly one body, sorted largest first, and
        // the Water class draws them all. Guards against silently-empty output.
        let (gw, gh) = (192, 192);
        let mut p = cartalith_engine::WorldParams::defaults(gw, gh, 7);
        p.world = false;
        let ws = cartalith_engine::generate_terrain(&p);
        let wb = crate::build_water_bodies(&ws.field, gw, gh, ws.sea_level, p.world, Some(&ws.rainfall));

        // The fixture itself has to be non-degenerate, or the assertion below
        // would be vacuous: this world must actually contain lake cells.
        let lake_cells = wb.classification.iter().filter(|&&c| c == 2).count();
        assert!(lake_cells > 0, "the fixture world has no lake cells at all -- pick another seed");

        // At `min_cells = 1` every component is a feature, so the count is the
        // fill's own answer about this raster.
        let all = lake_features(&wb.classification, gw, gh, 1);
        assert!(!all.is_empty(), "{lake_cells} lake cells produced no components");
        assert_eq!(all.iter().map(|l| l.cells).sum::<usize>(), lake_cells, "every lake cell landed in exactly one body");
        for l in &all {
            assert!(l.cells > 0 && !l.name.is_empty());
            assert!(l.cx >= 0.0 && l.cx < gw as f64 && l.cy >= 0.0 && l.cy < gh as f64, "centroid off the grid");
        }
        // Sorted largest first, and the sort is total.
        for pair in all.windows(2) {
            assert!(pair[0].cells >= pair[1].cells);
        }

        let world = LabelWorld { water: Some(&wb.classification), gw, gh, lake_min_cells: 1, ..Default::default() };
        let g = generate_labels(&label_candidates(&world), &LabelGenSettings::default(), &LABEL_TYPOGRAPHY_DEFAULTS, &[]);
        let water = g.counts[LabelClass::Water.index()];
        assert_eq!(water.available, all.len());
        assert_eq!(water.drawn, all.len(), "uncapped, so every candidate is placed");
        assert!(g.labels.iter().all(|lb| lb.class == LabelClass::Water && lb.size == 15.0));
    }

    /// Protects: a landmark with an unknown kind is skipped, not labelled with its raw key.
    #[test]
    fn an_unknown_landmark_kind_is_skipped_rather_than_labelled_with_its_key() {
        let landmarks = vec![crate::landmark::Landmark {
            id: 1,
            kind: "not_a_kind".to_string(),
            class: crate::landmark::LandmarkClass::Local,
            x: 1,
            y: 1,
            elevation: 0.0,
            score: 0.0,
            importance: 0.0,
            causal: Vec::new(),
            seed: 0,
            label: None,
            figure: None,
        }];
        let world = LabelWorld { landmarks: &landmarks, ..Default::default() };
        assert!(label_candidates(&world).is_empty());
    }

    /// Protects: Ruling JI's one-name-per-spine rule: a named range is offered as a landmark-class candidate at its anchor
    /// with [`RANGE_LABEL_WEIGHT`], a ridge landmark standing on one of its cells loses its "Ridge" descriptor, and a ridge
    /// off the range keeps it; with no ranges (the switch off) both ridges keep it. MUTATION: dropping the `ridge` skip
    /// offers three ridge rows; dropping the range push offers no range.
    #[test]
    fn a_ridge_on_a_named_range_gives_its_spine_to_the_range_name() {
        let ridge = |x: usize, y: usize| crate::landmark::Landmark {
            id: 1,
            kind: "ridge".to_string(),
            class: crate::landmark::LandmarkClass::Local,
            x,
            y,
            elevation: 0.0,
            score: 0.0,
            importance: 0.4,
            causal: Vec::new(),
            seed: 0,
            label: None,
            figure: None,
        };
        let landmarks = vec![ridge(3, 2), ridge(8, 8)];
        let ranges = vec![RangeName { name: "The Ash Range".into(), x: 5.5, y: 2.5, cells: vec![2 * 10 + 2, 2 * 10 + 3, 2 * 10 + 4, 2 * 10 + 5] }];
        let names = |w: &LabelWorld<'_>| label_candidates(w).into_iter().map(|c| (c.name, c.x, c.y, c.weight)).collect::<Vec<_>>();
        let on = names(&LabelWorld { landmarks: &landmarks, ranges: &ranges, gw: 10, gh: 10, ..Default::default() });
        assert_eq!(on, vec![("The Ash Range".to_string(), 5.5, 2.5, 1.0), ("Ridge".to_string(), 8.5, 8.5, 0.4)]);
        let off = names(&LabelWorld { landmarks: &landmarks, gw: 10, gh: 10, ..Default::default() });
        assert_eq!(off, vec![("Ridge".to_string(), 3.5, 2.5, 0.4), ("Ridge".to_string(), 8.5, 8.5, 0.4)]);
    }
    /// Protects: Ruling HM's label anchor: with `settlement_at` a settlement's label and its region's seat are
    /// anchored at the point given (the bank its town is on), and with none at the cell centre (cell + 0.5).
    #[test]
    fn a_settlement_label_is_anchored_where_the_settlement_stands() {
        let s = crate::NamedSettlement {
            tid: 1,
            placement: crate::SettlementPlacement { x: 4, y: 7, suit: 0.5, faction: 1, capital: false, kind: crate::SettlementKind::Town, coastal: false },
            name: "Ford".into(),
            pop: 900,
        };
        let settlements = [s];
        let at = |w: &LabelWorld| label_candidates(w).iter().find(|c| c.class == LabelClass::Settlement).map(|c| (c.x, c.y));
        assert_eq!(at(&LabelWorld { settlements: &settlements, ..Default::default() }), Some((4.5, 7.5)));
        assert_eq!(at(&LabelWorld { settlements: &settlements, settlement_at: &[(4.9, 7.25)], ..Default::default() }), Some((4.9, 7.25)));
    }

    // --- line_label_layout (Ruling IT item 2) ---

    /// A dome: an arc of radius `r` over `deg` degrees, centre below it, read left to right, sampled every degree.
    fn dome(r: f64, deg: f64) -> Vec<(f64, f64)> {
        let n = deg as i32;
        (0..=n).map(|k| (-deg / 2.0 + k as f64).to_radians()).map(|t| (r * t.sin(), -r * t.cos())).collect()
    }

    /// Protects: the source of the turn limit: RustGIS's `MAX_TURN`, which it cites as QGIS's 25 degree default.
    /// Pinned to the cited degrees, not to the constant.
    #[test]
    fn the_turn_limit_is_the_cited_25_degrees_and_the_spread_floor_0_8() {
        assert!((LINE_LABEL_MAX_TURN.to_degrees() - 25.0).abs() < 0.02, "{}", LINE_LABEL_MAX_TURN.to_degrees());
        assert_eq!(LINE_LABEL_MIN_SPREAD, 0.8);
    }

    /// Protects: the turn limit. Five 10-unit glyphs on a dome: the smoothed course of a radius-30 arc (about 27.8
    /// after the two-advance box average) turns them about 0.36 rad a pair and is laid; a radius-20 arc (about 16.8
    /// smoothed, 0.6 rad a pair) is refused at every window. Arcs, not corners, so the course's stray limit cannot be
    /// what refuses. MUTATION: `LINE_LABEL_MAX_TURN` 0.436 -> 0.65 lays the radius-20 arc and this goes red.
    #[test]
    fn a_bend_sharper_than_the_turn_limit_is_refused() {
        let adv = [10.0; 5];
        let ok = line_label_layout(&dome(30.0, 120.0), &adv, 0.0).expect("a radius-30 dome is laid");
        assert_eq!(ok.len(), 5);
        assert!(ok.windows(2).all(|w| (w[1].angle - w[0].angle).abs() <= LINE_LABEL_MAX_TURN), "{ok:?}");
        assert!(ok.windows(2).all(|w| (w[1].angle - w[0].angle) > 0.25), "it does bend: {ok:?}");
        assert_eq!(line_label_layout(&dome(20.0, 180.0), &adv, 0.0), None);
    }

    /// Protects: the smoothing: a straight run with a one-unit zigzag every 4 units (a drawn river's cell-scale wiggle
    /// under 8-unit glyphs) turns the raw line 26 degrees at every vertex, and is laid flat on its smoothed course.
    /// MUTATION: `LINE_LABEL_SMOOTH_ADV` 2.0 -> 0.0 (no smoothing) refuses it and this goes red.
    #[test]
    fn a_wiggle_finer_than_a_glyph_is_smoothed_away() {
        let run: Vec<(f64, f64)> = (0..=40).map(|k| (k as f64 * 4.0, if k % 2 == 0 { 0.0 } else { 1.0 })).collect();
        let g = line_label_layout(&run, &[8.0; 6], 0.0).expect("laid on the smoothed course");
        assert!(g.iter().all(|c| c.angle.abs() < 0.1), "{g:?}");
    }

    /// Protects: the upright flip. A run traced right to left still reads left to right (glyph x rising, angle 0),
    /// and a run traced upward reads downward (angle +90 degrees, glyph y rising).
    /// MUTATION: `let flip = dx < -1e-9 * len || ...` -> `let flip = false && ...` and this goes red.
    #[test]
    fn a_run_traced_backwards_reads_upright() {
        let adv = [8.0, 8.0, 8.0];
        let g = line_label_layout(&[(100.0, 50.0), (0.0, 50.0)], &adv, 0.0).expect("laid");
        assert!(g.windows(2).all(|w| w[1].x > w[0].x), "{g:?}");
        assert!(g.iter().all(|c| c.angle.abs() < 1e-9), "{g:?}");
        let up = line_label_layout(&[(5.0, 100.0), (5.0, 0.0)], &adv, 0.0).expect("laid");
        assert!(up.windows(2).all(|w| w[1].y > w[0].y), "{up:?}");
        assert!(up.iter().all(|c| (c.angle - std::f64::consts::FRAC_PI_2).abs() < 1e-9), "{up:?}");
    }

    /// Protects: the spacing floor. A dome of radius 30 (centre below the run, the run read left to right) carries
    /// five 10-unit glyphs within the turn limit (10/30 rad a pair). Set 10 units above it (outside the bend)
    /// the glyphs spread to 4/3 of their spacing along the line and are laid; set 10 below (inside), they close
    /// to 2/3, under the 0.8 floor, and every window is refused.
    /// MUTATION: `LINE_LABEL_MIN_SPREAD` 0.8 -> 0.6 lays the inside label and this goes red.
    #[test]
    fn glyphs_set_inside_a_bend_may_not_close_below_the_spacing_floor() {
        let dome: Vec<(f64, f64)> = (0..=120)
            .map(|k| (-60.0 + k as f64).to_radians())
            .map(|t| (30.0 * t.sin(), 30.0 - 30.0 * t.cos()))
            .map(|(x, y)| (x, y - 30.0))
            .collect();
        let adv = [10.0; 5];
        let out = line_label_layout(&dome, &adv, 10.0).expect("outside the bend is laid");
        let gap = (out[1].x - out[0].x).hypot(out[1].y - out[0].y);
        assert!(gap > 12.5 && gap < 14.0, "spread to ~4/3 of 10: {gap}");
        assert_eq!(line_label_layout(&dome, &adv, -10.0), None);
    }

    /// Protects: (`LABEL_MANAGER_SCOPE.md` LM-6) "try other places along the line". The first of `line_label_layouts`
    /// is `line_label_layout`'s own answer (so "other places" off changes nothing), later ones are other, distinct places
    /// along the same line in rank order, and `max` bounds the count. A straight 100-unit line under a 24-unit name: the
    /// quarter-step grid gives centres 12, 18, ... 84 and the middle, 14 distinct places, all equally straight, tried
    /// nearest the middle first. MUTATION: `if found.len() >= max { break; }` removed lets `max` 3 return 14 and this
    /// goes red. (The middle, 50, is not on this grid; `a_middle_on_the_grid_is_one_place` covers the repeat.)
    #[test]
    fn other_places_along_the_line_follow_the_first_in_rank_order() {
        let line = [(0.0, 50.0), (100.0, 50.0)];
        let adv = [8.0; 3];
        let all = line_label_layouts(&line, &adv, 0.0, usize::MAX);
        assert_eq!(all.len(), 14, "{all:?}");
        assert_eq!(Some(all[0].clone()), line_label_layout(&line, &adv, 0.0));
        assert!((all[0][1].x - 50.0).abs() < 1e-9, "the middle first: {:?}", all[0]);
        for (i, a) in all.iter().enumerate() {
            assert!(all[i + 1..].iter().all(|b| b != a), "place {i} repeated");
        }
        assert_eq!(line_label_layouts(&line, &adv, 0.0, 3).len(), 3);
        assert!(line_label_layouts(&line, &adv, 0.0, 0).is_empty());
    }

    /// Protects: LM-6's "one place is one answer". a 40-unit name on a straight 100-unit line has quarter-step centres 20,
    /// 30, ... 80, and the middle (50) pushed after the grid lands on it, so the middle would be offered twice. Seven
    /// distinct places, never eight. MUTATION: `!found.contains(&g)` dropped offers eight (the middle twice); red.
    #[test]
    fn a_middle_on_the_grid_is_one_place() {
        let line = [(0.0, 50.0), (100.0, 50.0)];
        let all = line_label_layouts(&line, &[10.0; 4], 0.0, 99);
        assert_eq!(all.len(), 7, "centres 20..80 by 10, the middle once");
        for (i, a) in all.iter().enumerate() {
            assert!(all[i + 1..].iter().all(|b| b != a), "place {i} repeats");
        }
    }

    /// Protects: (LM-6) the line offset's sign, the scope's "positive above, negative below". On a line read left to
    /// right (y down, as on screen) an offset of +0.75 em of a 10-unit name puts every glyph 7.5 units above the line
    /// (y 42.5) and -0.75 em 7.5 below (y 57.5); the glyphs stay upright (angle 0). MUTATION: `y: m.1 - offset *
    /// angle.cos()` -> `y: m.1 + offset * angle.cos()` and this goes red.
    #[test]
    fn a_positive_offset_sets_the_name_above_its_line_and_a_negative_one_below() {
        let line = [(0.0, 50.0), (100.0, 50.0)];
        let adv = [8.0; 3];
        let above = line_label_layout(&line, &adv, 7.5).expect("laid");
        let below = line_label_layout(&line, &adv, -7.5).expect("laid");
        assert!(above.iter().all(|g| (g.y - 42.5).abs() < 1e-9 && g.angle.abs() < 1e-9), "{above:?}");
        assert!(below.iter().all(|g| (g.y - 57.5).abs() < 1e-9 && g.angle.abs() < 1e-9), "{below:?}");
    }

    /// Protects: the choice of stretch: a run that bends gently (a quarter circle of radius 40, layable: 6/40 rad a
    /// glyph pair) and then runs straight puts the name on the straight reach, not on the bend. MUTATION: sort
    /// ascending by straightness (`a.0` and `b.0` swapped) and the label lands on the bend.
    #[test]
    fn the_straightest_stretch_carries_the_name() {
        let mut run: Vec<(f64, f64)> = (0..=90).map(|k| (-90.0 + k as f64).to_radians()).map(|t| (40.0 * t.sin(), -40.0 * t.cos())).collect();
        run.push((100.0, -40.0));
        let g = line_label_layout(&run, &[6.0; 6], 0.0).expect("laid");
        assert!(g.iter().all(|c| c.x > 0.0 && (c.y + 40.0).abs() < 1e-9), "{g:?}");
    }

    /// Protects: the refusals that are not rules: a run shorter than the name, a single point, a non-finite
    /// vertex. Each answers `None`, never a partial label.
    #[test]
    fn a_run_too_short_or_degenerate_carries_no_name() {
        assert_eq!(line_label_layout(&[(0.0, 0.0), (20.0, 0.0)], &[8.0, 8.0, 8.0], 0.0), None);
        assert_eq!(line_label_layout(&[(0.0, 0.0), (0.0, 0.0)], &[1.0], 0.0), None);
        assert_eq!(line_label_layout(&[(0.0, 0.0), (f64::NAN, 0.0)], &[1.0], 0.0), None);
        assert_eq!(line_label_layout(&[(0.0, 0.0), (24.0, 0.0)], &[8.0, 8.0, 8.0], 0.0).map(|g| g.len()), Some(3));
    }
}
