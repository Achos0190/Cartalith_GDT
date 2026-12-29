//! The Godot side of the drawn rivers: the `#[func]`s through which the shell reads the base view's stroke, its textures and
//! the numbers its shader draws by.
//!
//! The drawing itself (the stroke's geometry, the visibility law, the rasterizers) names no Godot type and stands in
//! `river_stroke_core.rs` since R2 T3-0 (`REFACTOR_PLAN.md`), so that T3-b can move that file whole to `cartalith-render`.
//! This module passes its names on: `crate::river_stroke::RiverGeometry` is the core's from everywhere.
//!
//! **Must never** draw: a line here that decides a width, a colour or a place belongs in the core.

use godot::prelude::*;

use crate::WorldGen;
pub(crate) use cartalith_render::river_stroke_core::*;

#[godot_api(secondary)]
impl WorldGen {
    /// **The base view's rivers** (below the deep-zoom switch): RV-2's
    /// stroke in SCREEN pixels, one triangle list, each vertex carrying the
    /// UV of its own ground position in the map texture, for
    /// `map_overlay.gd::_draw_rivers` to draw textured with
    /// [`Self::river_color_texture`]. So the shape, the width, the 1 px floor
    /// and the antialiasing are the vector's at the screen's resolution --
    /// smooth at fit zoom on any grid, which the one-texel-per-cell raster
    /// was not (coordinator, 2026-09-27) -- and the colour is the style's.
    ///
    /// - `scale`, `offset`: grid to screen, `screen = offset + point * scale`
    ///   (`map_overlay.gd`'s own `_point_to_screen` times its crisp `k`).
    /// - `view`: the visible screen rectangle; segments missing it are culled.
    ///
    /// Width and visibility go through [`river_px_width`] at the screen's own
    /// pixels per cell, exactly as a tile's go through it at the tile's.
    /// Vertex colour is white at the seam's alpha (the order-1 de-emphasis);
    /// the preset's opacity is already in the colour texture. Empty (all
    /// three arrays) before any world and for a
    /// loaded save. Must never be called mid-generation (the bridge's
    /// wrapper refuses, for the `Gd<T>::bind()` reason `get_rivers()` has).
    #[func]
    fn river_view_mesh(&self, scale: Vector2, offset: Vector2, view: Rect2) -> VarDictionary {
        self.river_view_mesh_range(scale, offset, view, 0..usize::MAX)
    }

    /// [`Self::river_view_mesh`] for the runs `first .. first + count` of the
    /// network only (clamped to it; negative arguments read as 0), in draw
    /// order -- one CHUNK of the base view's stroke. `map_overlay.gd`'s layer
    /// cache (2026-09-28, Ruling BP's 16.7 ms bar) rebuilds the stroke after a
    /// zoom a few chunks a frame, each chunk its own canvas item drawn in
    /// chunk order, instead of the whole ~24 ms mesh inside one frame.
    /// Consecutive ranges covering [`Self::river_run_count`] give exactly the
    /// triangles of one whole call, in the same order (each chunk's indices
    /// are its own, from 0). Same refusals and empties as the whole call.
    #[func]
    fn river_view_mesh_runs(&self, scale: Vector2, offset: Vector2, view: Rect2, first: i64, count: i64) -> VarDictionary {
        let lo = first.max(0) as usize;
        let hi = lo.saturating_add(count.max(0) as usize);
        self.river_view_mesh_range(scale, offset, view, lo..hi)
    }

    /// How many runs the base view's stroke has ([`RiverGeometry::runs`]),
    /// the range [`Self::river_view_mesh_runs`] chunks over. 0 with no
    /// network (before any world, a loaded save). Reads only.
    #[func]
    fn river_run_count(&self) -> i64 {
        self.river_geometry().map_or(0, |g| g.runs.len() as i64)
    }

    /// **RZ-6 (Ruling EN item 4): is a river DRAWN within `radius_cells` of
    /// `(gx, gy)` at `ppc` screen pixels per grid cell?** The pick calls this
    /// beside `river_at` and refuses a river the zoom rule hides, so a click
    /// never selects what the map does not show. `true` when there is no
    /// network to ask (never hides a river for lack of data). Reads only.
    #[func]
    fn river_visible_near(&self, gx: f64, gy: f64, radius_cells: f64, ppc: f64) -> bool {
        self.river_geometry().is_none_or(|g| visible_near(&g, gx, gy, radius_cells, ppc as f32))
    }
}

impl WorldGen {
    /// The shared body of [`Self::river_view_mesh`] and
    /// [`Self::river_view_mesh_runs`]: [`view_mesh`] into Godot arrays.
    fn river_view_mesh_range(&self, scale: Vector2, offset: Vector2, view: Rect2, runs: std::ops::Range<usize>) -> VarDictionary {
        let m = match self.river_geometry() {
            Some(g) => view_mesh(&g, &self.appearance(), self.gw as usize, self.gh as usize, (scale.x, scale.y), (offset.x, offset.y),
                (view.position.x, view.position.y, view.size.x, view.size.y), runs),
            None => ViewMesh { points: Vec::new(), colors: Vec::new(), uvs: Vec::new(), indices: Vec::new() },
        };
        let p: Vec<Vector2> = m.points.iter().map(|q| Vector2::new(q.0, q.1)).collect();
        let uv: Vec<Vector2> = m.uvs.iter().map(|q| Vector2::new(q.0, q.1)).collect();
        let c: Vec<Color> = m.colors.iter().map(|k| Color::from_rgba(k[0], k[1], k[2], k[3])).collect();
        vdict! {
            "points" => &PackedVector2Array::from(p.as_slice()),
            "colors" => &PackedColorArray::from(c.as_slice()),
            "uvs" => &PackedVector2Array::from(uv.as_slice()),
            "indices" => &PackedInt32Array::from(m.indices.as_slice()),
        }
    }
}

#[godot_api(secondary)]
impl WorldGen {

    /// The last river colour field's size: `covered` pixels and the
    /// `allocated_bytes` its sparse blocks hold (`render::RiverLayer`). A
    /// probe's memory reading; nothing in the shell reads it.
    #[func]
    fn river_field_stats(&self) -> VarDictionary {
        let (c, b) = self.river_field_stats.get();
        vdict! { "covered" => c as i64, "allocated_bytes" => b as i64 }
    }

    /// The base map with every river drawn at full coverage in its styled
    /// colour ([`rasterize_colour_field`] through `render::land_color` and
    /// every stage after), built by the last `build_color_texture`. The base
    /// view's river stroke is textured with it ([`Self::river_view_mesh`]).
    /// `null` for a loaded save and before any world. Must never be shown
    /// on its own: every pixel near a river carries river colour.
    #[func]
    fn river_color_texture(&self) -> Option<Gd<godot::classes::ImageTexture>> {
        self.river_color_tex.borrow().clone()
    }

    /// **Water above rivers, in the base view** (owner, 2026-09-27: *"the
    /// ocean texture should be drawn above the river graphic"*): a `gw x gh`
    /// `L8` texture, 255 on every cell the map texture draws as water
    /// (`drawn_water_classification() != 0` -- the classification
    /// `render::cell_color` draws its ocean and lakes from), 0 on land. Built
    /// by the last `build_color_texture` beside [`Self::river_color_texture`].
    ///
    /// `map_overlay.gd::_draw_rivers` hands it to the stroke's shader, which
    /// samples it NEAREST at the stroke's own UV -- the same texel the base
    /// map's nearest-filtered `TextureRect` shows at that screen pixel -- and
    /// discards the stroke there. So the river is hidden exactly on the pixels
    /// drawn as water, and the end carried into the water
    /// ([`extend_shore_ends`]) never shows. `null` whenever the river colour
    /// texture is (a loaded save, before any world). Must never be drawn
    /// itself.
    ///
    /// **Since RV-4 (2026-09-27) the stroke's shader uses this only as the
    /// fallback**: when the map draws its smooth shoreline
    /// ([`Self::shore_field_texture`]) the shader hides the stroke under that
    /// water instead, and this mask stays the classification the probes read
    /// open water from (`_rivstyle_probe.gd` section M, `_shorestep_probe.gd`).
    #[func]
    fn river_water_mask(&self) -> Option<Gd<godot::classes::ImageTexture>> {
        self.river_water_mask_tex.borrow().clone()
    }

    /// **RV-4: the base map's smooth shoreline** -- a `gw x gh` half-float
    /// (`RH`) texture of `render::shore_field`: per cell, the water surface
    /// minus the ground, positive on every cell the map draws as water and
    /// negative on every land cell, so its bilinear interpolation crosses zero
    /// on a sub-cell shoreline (the height field's own coastline at sea level,
    /// a lake's pooled surface on a lake shore). Built by the last
    /// `build_color_texture`, beside the map texture it describes.
    ///
    /// `viewport_host.gd::_apply_shore_field` gives it to the base map's
    /// `map_shore.gdshader`, which redraws only the pixels between a water and
    /// a land cell centre along that contour, antialiased; the river stroke's
    /// shader (`river_under_water.gdshader`) reads the same field so the water
    /// still sits above the river. `null` for a look drawing the reference's
    /// cell coast (`TerrainAppearance::smooth_shores` false) and before any
    /// world. Must never be drawn itself, nor read as a classification.
    #[func]
    fn shore_field_texture(&self) -> Option<Gd<godot::classes::ImageTexture>> {
        self.shore_field_tex.borrow().clone()
    }

    /// **RIM-1: the river as water in the base map's own pixels** -- a
    /// half-float RGBA texture (`river_field::build`), `gw * scale` by
    /// `gh * scale` texels, `scale` 2 or 1 (see `river_field`'s module doc for
    /// the channels): per texel the distance in cells to the nearest drawn
    /// river centreline, that river's half-width, and its order-1 weight.
    /// Built by the last `build_color_texture` beside the shore field it
    /// merges into. `map_shore.gdshader` paints the river from it with the
    /// shore's own antialiased edge (`river_color_texture` supplies the
    /// colour), `viewport_host.gd::_apply_river_paint` hands it over.
    ///
    /// `null` when the look keeps the stroke (`rivers_as_water` or
    /// `smooth_shores` off), for a loaded save, before any world, and for a
    /// grid over `river_field::MAX_TEXELS` -- in every such case the vector
    /// stroke is drawn, as before ([`Self::rivers_painted`]). Must never be
    /// drawn itself.
    #[func]
    fn river_field_texture(&self) -> Option<Gd<godot::classes::ImageTexture>> {
        self.river_field_tex.borrow().clone()
    }

    /// **RR-3/RR-4 (Ruling ES): the painted river's detail texture** -- `gw x
    /// gh` RGBA8, R a point's white water, G a fall's lip mark, B its head ramp
    /// (255 = full weight), the drawn network's [`DrawnRun::detail`] rasterized
    /// as the colour field is ([`rasterize_detail_field`]). `map_shore.gdshader`
    /// reads it with `river_detail_on`; `null` when the river is not painted or
    /// no run carries detail (the shader then draws no fade, white water or
    /// fall). Built by the last `build_color_texture`. Must never be drawn itself.
    #[func]
    fn river_detail_texture(&self) -> Option<Gd<godot::classes::ImageTexture>> {
        self.river_detail_tex.borrow().clone()
    }

    /// Whether the base map paints the rivers itself (a river field and the
    /// shore field both built), which is the one condition under which
    /// `map_overlay.gd` stops drawing the vector stroke (RIM-6). Hit-testing
    /// (`get_rivers`, `river_catchment`, the picks) never reads this: it is
    /// geometry, not drawing.
    #[func]
    fn rivers_painted(&self) -> bool {
        self.river_field_tex.borrow().is_some() && self.shore_field_tex.borrow().is_some()
    }

    /// The shader's river uniforms in one read: `{width, bank, bank_color}`.
    /// `width` is the preset's river width multiplier the field was built for
    /// (`river_width_factor`); `{}` when no field. The shader takes the SAME
    /// number the build used, so a width slider rebuilds the field with the
    /// colour texture rather than leaving the two to disagree.
    ///
    /// **RIM-2**: `bank` is the live preset's bank-outline opacity
    /// ([`crate::render::TerrainAppearance::river_bank`], clamped to 0..1; `0.0` = off,
    /// the default) and `bank_color` its ink, `river_ink_r/g/b` as a 0..1
    /// `Vector3`. Both are read from the current appearance each call, not
    /// from the field's cache key: the outline is a shader-only treatment, so
    /// changing it must not rebuild the field. The ink is a real colour even
    /// when `bank` is 0 (the shader never reads it then) -- never a sentinel
    /// standing in for "no outline".
    #[func]
    fn river_paint_params(&self) -> VarDictionary {
        if self.river_field_tex.borrow().is_none() {
            return VarDictionary::new();
        }
        let a = self.appearance();
        let ink = |v: f64| (v / 255.0).clamp(0.0, 1.0) as f32;
        vdict! {
            "width" => self.river_field_width.get() as f64,
            "bank" => a.river_bank.clamp(0.0, 1.0),
            "bank_color" => Vector3::new(ink(a.river_ink_r), ink(a.river_ink_g), ink(a.river_ink_b)),
            "fit_ppc" => scale().0 as f64,
            "open_start" => scale().1 as f64,
            // RR-2 (Ruling ES): the look's translucency and arid-floodplain strengths,
            // shader-only like `bank` (read live, never part of the field's key).
            "translucency" => a.river_translucency.clamp(0.0, 1.0),
            "floodplain_arid" => a.river_floodplain_arid.clamp(0.0, 1.0),
            // Ruling ES RR-2 part 3: the wet bank's strength, shader-only like `bank`.
            "wet_bank" => a.river_wet_bank.clamp(0.0, 1.0),
        }
    }

    /// **Ruling EQ item 4: the live window the river opening share is taken in** (owner, 2026-11-11: "The river
    /// opening share follows the live window, not a fixed reference window"). `w` x `h` is the map view's size in
    /// pixels. Sets the visibility law's fit at once (`set_scale`), so the next shader parameters
    /// (`river_paint_params`) and every tile built after it read it; the deep-zoom key carries it (`vf`), so the
    /// shell must drop its live tiles (`invalidate_lod_tiles`) for a change to show there. Returns whether the fit
    /// moved (a resize that keeps the fit, or a non-positive size, changes nothing and returns false). Never saved.
    #[func]
    fn set_river_view_size(&self, w: f64, h: f64) -> bool {
        let v = (w as f32, h as f32);
        if !(v.0 > 0.0 && v.1 > 0.0) {
            return false;
        }
        let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        let before = fit_ppc_in(self.river_view_px.get(), gw, gh);
        self.river_view_px.set(v);
        let after = fit_ppc_in(v, gw, gh);
        if after == before {
            return false;
        }
        set_scale(after, start_share(self.map_width_km as f32));
        true
    }

    /// **RR-1's probe knob** (Ruling ES item 1, *"Show me 1 and 2 cella"*): the
    /// full width in cells of the world's largest drawn river
    /// (`river_realism::W_MAX_CELLS` 1.0 by default), for the owner's
    /// comparison frames. A value that is not a positive finite number is
    /// refused (returns `false`, nothing changes) rather than drawn. The next
    /// repaint rebuilds every river raster (the value is in the network's
    /// cache key); the shell must still repaint and drop live tiles. A probe
    /// switch: nothing in the shell calls it, and it is never saved.
    #[func]
    fn set_river_width_max_cells(&self, w: f64) -> bool {
        if !(w.is_finite() && w > 0.0) {
            return false;
        }
        self.river_width_max_cells.set(w);
        true
    }

    /// **Parallel river combs, measured on the drawn map** (owner, 2026-11-13: *"Still see some heavy combing"*;
    /// `DELTA_GEOMETRY_RESEARCH.md` section 14), for a probe. `river_straight::comb_stats` and `straight_stats`
    /// (stretches of at least 8 cells within 0.5 cells of their chord: the display meander moves a ruler line by
    /// 0.3 cells, so 0.25 would hide it) over `traced` (every traced river, `rivers_now(1)`) and over `z<zoom>`,
    /// for each camera zoom of `zooms` (a multiple of the opening fit view, as the readout's `zoom NN%` / the
    /// fit's): the drawn pieces' points that Ruling EN's law draws at that zoom at half strength or more
    /// (`river_visibility >= 0.5`). `window` (`x0, y0, x1, y1` in cells; empty for the whole map) keeps only
    /// the points inside it, splitting a line where it leaves. Lines are split where they cross a wrapped
    /// world's seam. `traced_lake` is the traced network where it lies on a cell the map draws as lake, so a drawn
    /// total that falls between two arms can be told apart as rivers a new lake covers or rivers the law ranks out
    /// (verifier finding, 2026-11-13). Keys per stage: `_total`, `_comb`, `_comb_runs`, `_comb_longest`, `_straight`,
    /// `_straight_longest` (cells). A stage with nothing drawn has `_total` 0 and no other key. `{}` with no
    /// rivers. Diagnostic; nothing in the shell reads it.
    #[func]
    fn river_comb(&self, zooms: PackedFloat32Array, window: PackedFloat32Array) -> VarDictionary {
        use crate::river_straight::{comb_stats, straight_stats};
        let mut d = VarDictionary::new();
        let win = window.as_slice();
        let inside = |p: (f64, f64)| win.len() != 4 || (p.0 >= win[0] as f64 && p.1 >= win[1] as f64 && p.0 <= win[2] as f64 && p.1 <= win[3] as f64);
        // Cut every line at the window's edge and at a wrapped seam (a step of more than 2.5 cells).
        let cut = |lines: Vec<Vec<(f64, f64)>>| -> Vec<Vec<(f64, f64)>> {
            let mut out = Vec::new();
            for l in lines {
                let mut cur: Vec<(f64, f64)> = Vec::new();
                for p in l {
                    let jump = cur.last().is_some_and(|q: &(f64, f64)| (p.0 - q.0).abs() > 2.5);
                    if !inside(p) || jump {
                        if cur.len() > 1 {
                            out.push(std::mem::take(&mut cur));
                        } else {
                            cur.clear();
                        }
                    }
                    if inside(p) {
                        cur.push(p);
                    }
                }
                if cur.len() > 1 {
                    out.push(cur);
                }
            }
            out
        };
        let mut put = |k: &str, lines: &[Vec<(f64, f64)>]| {
            let c = comb_stats(lines.iter().map(|v| v.as_slice()));
            d.set(format!("{k}_total").as_str(), c.total);
            if c.total <= 0.0 {
                return;
            }
            let s = straight_stats(lines.iter().map(|v| v.as_slice()), 8.0, 0.5);
            d.set(format!("{k}_comb").as_str(), c.comb);
            d.set(format!("{k}_comb_runs").as_str(), c.runs as i64);
            d.set(format!("{k}_comb_longest").as_str(), c.longest);
            d.set(format!("{k}_straight").as_str(), s.straight);
            d.set(format!("{k}_straight_longest").as_str(), s.longest);
        };
        let rivers = self.rivers_now(1);
        if rivers.is_empty() {
            return VarDictionary::new();
        }
        let traced: Vec<Vec<(f64, f64)>> = rivers.iter().map(|r| r.pts.clone()).collect();
        // `traced_lake`: the traced network where it lies on a cell the map draws as lake (verifier finding,
        // 2026-11-13: a drawn total that falls between two arms can be a network the law ranks out or one a new lake
        // covers, and only this tells them apart). Lines cut where they leave a lake cell. Absent with no drawn
        // classification (never a plausible zero).
        if let Some(class) = self.drawn_water_classification() {
            let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
            let on_lake = |p: (f64, f64)| -> bool {
                let (x, y) = (p.0.floor() as i64, p.1.floor() as i64);
                if gw == 0 || y < 0 || y >= gh as i64 {
                    return false;
                }
                class.get(y as usize * gw + x.rem_euclid(gw as i64) as usize).is_some_and(|&c| c == 2)
            };
            let mut lake: Vec<Vec<(f64, f64)>> = Vec::new();
            for l in &traced {
                let mut cur: Vec<(f64, f64)> = Vec::new();
                for &p in l {
                    if on_lake(p) {
                        cur.push(p);
                    } else if cur.len() > 1 {
                        lake.push(std::mem::take(&mut cur));
                    } else {
                        cur.clear();
                    }
                }
                if cur.len() > 1 {
                    lake.push(cur);
                }
            }
            put("traced_lake", &cut(lake));
        }
        put("traced", &cut(traced));
        if let Some(g) = self.river_geometry() {
            let (fit, _) = scale();
            for &z in zooms.as_slice() {
                let mut seen: Vec<Vec<(f64, f64)>> = Vec::new();
                for r in &g.runs {
                    for &(a, b) in &r.pieces {
                        let mut cur: Vec<(f64, f64)> = Vec::new();
                        for k in a..b.min(r.pts.len()) {
                            let u = r.ranks.get(k).copied().unwrap_or(0.0);
                            if river_visibility(u, fit * z) >= 0.5 {
                                cur.push((r.pts[k].0 as f64, r.pts[k].1 as f64));
                            } else if !cur.is_empty() {
                                seen.push(std::mem::take(&mut cur));
                            }
                        }
                        if !cur.is_empty() {
                            seen.push(cur);
                        }
                    }
                }
                put(&format!("z{z}"), &cut(seen));
            }
        }
        d
    }

    /// The last [`Self::river_delta_fans`] build, for a probe: `{built, mouths,
    /// eligible, no_discharge, fans, branches, dropped_dry, collided, splits,
    /// kind_river, kind_lobate, kind_wave, skipped, min_order,
    /// min_discharge_frac, ms}` (`ms` is the derivation time), plus the fans' measured shape
    /// (`river_delta::shape_of`: `shape_channels`, `sinuosity_p10/p50/p90`,
    /// `parallel_frac`, `shape_splits`, `split_angle_mean/sd`,
    /// `minor_share_mean`; a NaN statistic -- no channel or no split to
    /// measure -- is omitted, never written as a number); `{}` before one.
    /// Diagnostic; nothing in the shell reads it.
    #[func]
    fn river_delta_stats(&self) -> VarDictionary {
        let Some((st, ms, fans)) = self.river_delta_cache.borrow().as_ref().map(|c| (c.2.clone(), c.3, c.1.clone())) else {
            return VarDictionary::new();
        };
        let mut d = vdict! {
            "built" => true, "mouths" => st.mouths as i64, "eligible" => st.eligible as i64, "no_discharge" => st.no_discharge as i64,
            "fans" => st.fans as i64, "branches" => st.branches as i64, "dropped_dry" => st.dropped_dry as i64, "skipped" => st.skipped as i64,
            "collided" => st.collided as i64, "splits" => st.splits as i64, "rejoined" => st.rejoined as i64,
            "kind_river" => st.kinds[0] as i64, "kind_lobate" => st.kinds[1] as i64, "kind_wave" => st.kinds[2] as i64,
            "min_order" => crate::river_delta::MIN_ORDER as i64, "min_discharge_frac" => crate::river_delta::MIN_DISCHARGE_FRAC as f64,
            "ms" => ms,
        };
        // Section 12 (owner, 2026-11-11: "the deltas seem to have gone"): what of the fans the one visibility law
        // draws at x1, x4, x16 and x64 over the opening fit view, at the scale in force and the default river width
        // (1.0; the probe's presets keep it). `seen_zNN_<key>`; a NaN width (nothing drawn) is omitted.
        let (fit, start) = scale();
        for z in [1u32, 4, 16, 64] {
            let s = crate::river_delta::fan_seen(&fans, &st, fit * z as f32, fit, start, 1.0);
            let k = |name: &str| format!("seen_z{z:02}_{name}");
            d.set(k("mouths").as_str(), s.mouths as i64);
            d.set(k("river_shown").as_str(), s.river_shown as i64);
            d.set(k("generated").as_str(), s.generated as i64);
            d.set(k("drawn").as_str(), s.drawn as i64);
            d.set(k("shown_with_channel").as_str(), s.shown_with_channel as i64);
            for (name, v) in [("width_px_p50", s.width_px_p50), ("width_px_p10", s.width_px_p10), ("rank_p50", s.rank_p50), ("apex_rank_p50", s.apex_rank_p50)] {
                if v.is_finite() {
                    d.set(k(name).as_str(), v as f64);
                }
            }
        }
        let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        if let Some(water) = self.drawn_water_classification().filter(|w| w.len() >= gw * gh) {
            let wet = |x: i64, y: i64| x >= 0 && y >= 0 && (x as usize) < gw && (y as usize) < gh && water[y as usize * gw + x as usize] != 0;
            let sh = crate::river_delta::shape_of(&fans, &wet);
            d.set("shape_channels", sh.channels as i64);
            d.set("shape_splits", sh.splits as i64);
            for (k, v) in [
                ("sinuosity_p10", sh.sinuosity[0]),
                ("sinuosity_p50", sh.sinuosity[1]),
                ("sinuosity_p90", sh.sinuosity[2]),
                ("parallel_frac", sh.parallel_frac),
                ("split_angle_mean", sh.split_angle_mean),
                ("split_angle_sd", sh.split_angle_sd),
                ("minor_share_mean", sh.minor_share_mean),
            ] {
                if v.is_finite() {
                    d.set(k, v as f64);
                }
            }
        }
        d
    }

    /// **Diagnostic, probe-only**: `on = false` forces `rivers_as_water` off in
    /// every appearance this object builds, so the stroke path renders the
    /// same world and a probe can compare the two (coverage, seams, cost). The
    /// next repaint (`generate`, a width or look change) rebuilds the map; this
    /// does not repaint by itself. Nothing in the shell calls it.
    #[func]
    fn debug_set_river_paint(&self, on: bool) {
        self.river_paint_off.set(!on);
    }
}
