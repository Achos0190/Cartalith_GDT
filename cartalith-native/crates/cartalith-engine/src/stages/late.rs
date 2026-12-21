//! Stages S21 to S24: the repairs and the late volcano forms on the finished field. All four move it after the rivers and
//! the climate were computed from it. See the parent module for the rules these functions keep.

use crate::{breach_leaves_deep_sea, WorldParams};
use std::sync::Arc;

/// **S21, the edifice pit fill** (owner Ruling CO): fills the closed hollows on volcano flanks. DERIVES.
///
/// Reads `volcanic_field`; writes `field`. After every stage that can cut them again, which is why it is this late; flow,
/// rivers and climate are not recomputed after it. R1.5's C-2 moves it before the trace.
pub(crate) fn edifice_pit_fill(p: &WorldParams, volcanic_field: &[f32], field: &mut [f32]) {
    let (gw, gh) = (p.gw, p.gh);
    // Owner Ruling CO (2026-10-18): fill the closed hollows left on edifice
    // flanks in the FINAL field, after every stage that can re-cut them (a
    // stamp-time fill measured almost no change in the 1-3-cell lakes on
    // edifices: erosion and the carve cut them again downstream). Flow,
    // channels and climate are not recomputed -- integrated drainage already
    // routes over a filled surface -- so this moves only `field` and what is
    // derived from it later. See `VolcanismParams::fill_edifice_pits`; off in
    // `WorldParams::defaults`, so the parity path skips it by control flow.
    if p.volc.fill_edifice_pits && p.volc.edifice_model {
        cartalith_terrain::edifice_pits::fill_edifice_pits(gw, gh, field, volcanic_field);
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S21 edifice pit fill", "ran" => p.volc.fill_edifice_pits && p.volc.edifice_model, "field" => field);
}

/// **S22, the late breach of the orogen belt** (Ruling CU item 1; CB-0, CB-4): drains the closed hollows the relief and the
/// stages after it left there. DERIVES.
///
/// - Reads: `orogen_belt` (S6's cells, by value: this is their last reader; `None` without the relief stage, and nothing
///   runs), `volcanic_field`, `sea_level`, and `causal_sea` for whether a causal belt was drawn.
/// - Writes: `field` (notched sills, filled hollows below the sea). Must never touch the open sea.
///
/// After the carve, so it can move a river cell; R1.5's C-2 moves it before the trace. Its flood reads the world seam as a
/// map edge (F-05, Ruling LC item 18: fixed after C-2).
pub(crate) fn late_belt_breach(
    p: &WorldParams,
    sea_level: f64,
    causal_sea: Option<f64>,
    orogen_belt: Option<Vec<u8>>,
    volcanic_field: &[f32],
    field: &mut [f32],
) {
    let (gw, gh) = (p.gw, p.gh);
    // Ruling CU item 1, the late drain over the orogen belt: the dissected
    // relief and every stage after it (light pass, carve, glacial) leave
    // closed hollows there, which the water-body classifier pools into
    // 1-3-cell lakes (measured: 63-355 per world against 16-61 with the term
    // off; `MOUNTAIN_RELIEF_INVESTIGATION_2026-10-17.md` §7). Drained by
    // `orogen::breach_belt_pits` over the belt's land and its enclosed
    // below-sea hollows (never the open sea; a volcano's summit depression is
    // never touched). Until the 2026-10-19 follow-up (§7.7) this was the CO
    // fill's Priority-Flood+ε, which left every filled hollow dead flat (flat
    // basins at x4-x16); the breach notches the sill instead and fills only
    // what it must (below-sea floors, the part of a hollow deeper than the
    // notch cap). Off (`tect.orogen_relief` false: the parity path),
    // `orogen_belt` is `None`. Under CB-0 (`tect.belt_causal`) the mask also
    // takes every belt zone cell ([`late_breach_cells`]); and, with a causal belt drawn (CB-4), a cell more than the notch cap
    // under the sea is left out of the mask whatever put it in (an enclosed forearc sea is a sea, not a hollow to fill).
    if let Some(belt) = orogen_belt {
        use cartalith_terrain::edifice_pits::{flank_mask_from_volcanic_field, FLANK_CALDERA, FLANK_FLANK, FLANK_NONE};
        let flank = flank_mask_from_volcanic_field(volcanic_field, gw, gh);
        // The open sea: below-sea cells 4-connected to the map edge. A
        // below-sea cell the sea does not reach is a closed hollow too (a
        // carved gorge floor dropping under sea level inland -- measured on
        // 24601's archipelago, where those were most of the remaining
        // 1-3-cell lakes), so it is drained like one (the breach fills a
        // below-sea floor rather than opening it to the sea); the open sea
        // never is.
        let open_sea = {
            let n = gw * gh;
            let mut sea_open = vec![false; n];
            let mut stack: Vec<usize> = (0..n)
                .filter(|&i| {
                    let (x, y) = (i % gw, i / gw);
                    (x == 0 || y == 0 || x + 1 == gw || y + 1 == gh) && (field[i] as f64) < sea_level
                })
                .collect();
            for &i in &stack {
                sea_open[i] = true;
            }
            while let Some(i) = stack.pop() {
                let (x, y) = (i % gw, i / gw);
                for j in [(x > 0).then(|| i - 1), (x + 1 < gw).then(|| i + 1), (y > 0).then(|| i - gw), (y + 1 < gh).then(|| i + gw)]
                    .into_iter()
                    .flatten()
                {
                    if !sea_open[j] && (field[j] as f64) < sea_level {
                        sea_open[j] = true;
                        stack.push(j);
                    }
                }
            }
            sea_open
        };
        let tune = cartalith_terrain::orogen::OrogenTuning::default();
        let max_depth = cartalith_terrain::geology::m_to_norm(tune.breach_max_depth_m, sea_level, p.peak_m);
        // CB-4 (`tect.belt_causal`, a causal belt drawn): a below-sea cell deeper than the notch cap under the sea is a
        // sea, not a hollow, even where the belt's arc and the continent enclose it (the front tier's forearc basin: an
        // 800 km window whose ocean-continent margin shut off 3.5 % of the map, which the fill raised out of the sea,
        // land share 0.30 -> 0.336, 800 km seed 2; `cartalith-native/docs/evidence/causal-belts-cb4-2026-12-15/README.md`
        // section 2). The hollows this mask is for (a carved gorge floor dropping under the sea inland) are within the
        // cap of it. Off, `deep_sea` is false everywhere and the mask is the old one ([`breach_leaves_deep_sea`]).
        let causal_drawn = causal_sea.is_some();
        let deep_sea = |i: usize| breach_leaves_deep_sea(causal_drawn, field[i], sea_level, max_depth);
        let mask: Vec<u8> = (0..gw * gh)
            .map(|i| {
                if flank[i] == FLANK_CALDERA {
                    FLANK_CALDERA
                } else if belt[i] != 0 && !open_sea[i] && !deep_sea(i) {
                    FLANK_FLANK
                } else {
                    FLANK_NONE
                }
            })
            .collect();
        cartalith_terrain::orogen::breach_belt_pits(gw, gh, field, &mask, sea_level, max_depth);
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S22 late belt breach", "field" => field);
}

/// **S23, the late volcano rows and field steps**, in their order: the supervolcano's row (Ruling DJ item 3), domes and maars
/// (VA-6), the flood basalt's row (Ruling DJ item 4), dry active craters (Ruling CX item 6), lava benches (Ruling DB
/// item 2). ADDS.
///
/// - Reads: `super_site` (S13's), `base_raw`, `rainfall`, `chan` (the river cells, `None` without a carve), `sea_level`,
///   `world_top`.
/// - Writes: `volcanoes` (rows) and `field` (domes, maars, craters, benches).
///
/// Late so the young forms stand uncut and off the rivers; the climate and the discharge do not see them. R1.5's C-2 moves
/// all but the flood basalt's row before the trace.
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn late_volcano_rows(
    p: &WorldParams,
    sea_level: f64,
    world_top: f32,
    super_site: Option<&cartalith_terrain::volcano_kinds::SuperSite>,
    base_raw: &[f32],
    rainfall: &[f32],
    chan: Option<&[u8]>,
    volcanoes: &mut Option<Arc<Vec<cartalith_terrain::PlacedEdifice>>>,
    field: &mut [f32],
) {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    // Ruling DJ item 3: the supervolcano stamped above becomes its hotspot
    // parent's row (an old quiet caldera), before the late kinds read the
    // table's summit zones and before the dry craters and the flows read
    // activity. Moves no cell. See `VolcanismParams::kind_supervolcano`.
    if let (Some(s), Some(v)) = (super_site, volcanoes.as_mut()) {
        let m_per_unit = p.peak_m / (1.0 - sea_level).max(1e-6);
        cartalith_terrain::volcano_kinds::record_supervolcano(Arc::make_mut(v), s, m_per_unit);
    }
    // VA-6 young volcano kinds (lava domes, maars): stamped on the finished
    // field, off river cells, and appended to the volcano table, before the
    // dry craters and the benches read it. Off in `WorldParams::defaults`.
    // See `VolcanismParams::kind_dome`.
    if (p.volc.kind_dome || p.volc.kind_maar)
        && let Some(v) = volcanoes.as_mut()
    {
        let m_per_unit = p.peak_m / (1.0 - sea_level).max(1e-6);
        let which = cartalith_terrain::volcano_kinds::LateKinds { dome: p.volc.kind_dome, maar: p.volc.kind_maar, maar_water: p.volc.maar_water_sites };
        cartalith_terrain::volcano_kinds::late_kinds(which, Arc::make_mut(v), field, gw, gh, sea_level, rainfall, chan, p.map_width_km / gw as f64, m_per_unit, world_top);
    }
    // Ruling DJ item 4: the flood basalt, render-only -- one row appended
    // last (no index moves), placed on the finished field; it never moves a
    // cell. Off in `WorldParams::defaults`. See
    // `VolcanismParams::kind_flood_basalt`.
    if p.volc.kind_flood_basalt
        && let Some(v) = volcanoes.as_mut()
        && let Some(row) = cartalith_terrain::volcano_kinds::flood_basalt_row(v, field, base_raw, gw, gh, sea_level, p.map_width_km / gw as f64)
    {
        Arc::make_mut(v).push(row);
    }
    // Owner Ruling CX item 6 (2026-10-24): an active volcano keeps a dry
    // crater. Last of the field's shaping steps, so nothing after it can pool
    // the crater again; it reads the volcano table (so it needs the geology
    // model's trace) and moves only active summit zones. Off in
    // `WorldParams::defaults` (the parity path skips it by control flow).
    // See `VolcanismParams::dry_active_craters`.
    if p.volc.dry_active_craters
        && let Some(v) = volcanoes.as_deref()
    {
        cartalith_terrain::edifice_pits::dry_active_craters(gw, gh, world, field, sea_level, v);
    }
    // Owner Ruling DB item 2 (2026-10-25): lava benches where young flows
    // meet the sea, after every other field step (`VolcanismParams::
    // lava_bench`). Off in `WorldParams::defaults` by control flow.
    if p.volc.lava_bench
        && let Some(v) = volcanoes.as_deref()
    {
        let m_per_unit = p.peak_m / (1.0 - sea_level).max(1e-6);
        cartalith_terrain::lava_flows::lava_benches(v, field, gw, gh, sea_level, p.map_width_km / gw as f64, m_per_unit);
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S23 late volcano rows", "field" => field, "volcanoes" => format!("{volcanoes:?}"));
}

/// **S24, the coast hold** (Ruling IH): land the remap kept that has since sunk to the sea is set one metre above it. ADDS.
///
/// Reads `sea_level` and `land_at_remap` (S12's, by value: this is its last reader; `None` without the remap, and nothing
/// runs). Writes `field`. The last field writer, so it holds the coast against every stage above; it can lift a carved
/// river cell, which R1.5's C-2 ends by carving last (C-3 counts them).
pub(crate) fn coast_hold(p: &WorldParams, sea_level: f64, land_at_remap: Option<Vec<bool>>, field: &mut [f32]) {
    // Ruling IH keeps the coastline: the remap lowers the coastal fringe to tens of metres, and the
    // carve and erosion passes then cut 200-850 of its cells per world under the sea (measured
    // 2026-11-29 on `peak_refit_harness::measure_height_distribution`'s 32 worlds: all but a handful
    // within two cells of the sea). Any cell that was land when the remap ran and is now at or under
    // the sea is set one metre above it. Off (`hypsometry_earth` false), nothing runs.
    if let Some(land) = land_at_remap {
        let lift = (sea_level + cartalith_terrain::geology::m_to_norm(1.0, sea_level, p.peak_m)) as f32;
        for (h, _) in field.iter_mut().zip(&land).filter(|(h, l)| **l && **h as f64 <= sea_level) {
            *h = lift;
        }
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S24 coast hold", "field" => field);
}
