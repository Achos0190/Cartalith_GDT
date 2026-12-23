//! Stages S21 to S24 and K2 to K4: the repairs and the late volcano forms on the eroded field. In the reference's order all four move it
//! after the rivers and the climate were computed from it; in the causal one the rivers and the closing climate follow them. See the parent module for the rules these functions keep.

use super::{Causal, Routing};
use crate::{breach_leaves_deep_sea, Geology, RockContext, WorldParams};
use std::sync::Arc;

/// **S21, the edifice pit fill** (owner Ruling CO): fills the closed hollows on volcano flanks. DERIVES.
///
/// Reads `volcanic_field`; writes `field`. After every stage that can cut them again, which is why it is this late. In the
/// reference's order flow, rivers and climate are not recomputed after it; the causal order runs it before the trace.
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
/// In the reference's order it runs after the carve and can move a river cell; the causal order runs it before the trace, so it finds
/// no valley the rivers have opened: with `causal` it opens those that step over a corner itself (`orogen::breach_belt_valleys`, Ruling LC item 38). Its flood reads the world seam as a
/// map edge (F-05, Ruling LC item 18: fixed after C-2).
pub(crate) fn late_belt_breach(
    p: &WorldParams,
    sea_level: f64,
    causal_sea: Option<f64>,
    orogen_belt: Option<Vec<u8>>,
    volcanic_field: &[f32],
    causal: Causal,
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
        if causal.0 {
            cartalith_terrain::orogen::breach_belt_valleys(gw, gh, field, &mask, sea_level, max_depth);
        } else {
            cartalith_terrain::orogen::breach_belt_pits(gw, gh, field, &mask, sea_level, max_depth);
        }
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S22 late belt breach", "field" => field);
}

/// **S23a, the supervolcano's row** (Ruling DJ item 3): writes the table row of the caldera S13 stamped. ADDS a row's data;
/// moves no cell and reads no field.
///
/// Reads `super_site` (S13's; `None` where none was stamped, and nothing runs) and `sea_level`; rewrites `volcanoes`. After
/// the geology column, which must read the rows as they were stamped; before the steps below, which read its summit and
/// its activity. S23a to S23e were one stage (S23) until R1.5's C-2 needed to place them apart.
pub(crate) fn supervolcano_row(
    p: &WorldParams,
    sea_level: f64,
    super_site: Option<&cartalith_terrain::volcano_kinds::SuperSite>,
    volcanoes: &mut Option<Arc<Vec<cartalith_terrain::PlacedEdifice>>>,
) {
    // Ruling DJ item 3: the supervolcano S13 stamped becomes its hotspot
    // parent's row (an old quiet caldera), before the late kinds read the
    // table's summit zones and before the dry craters and the flows read
    // activity. Moves no cell. See `VolcanismParams::kind_supervolcano`.
    if let (Some(s), Some(v)) = (super_site, volcanoes.as_mut()) {
        let m_per_unit = p.peak_m / (1.0 - sea_level).max(1e-6);
        cartalith_terrain::volcano_kinds::record_supervolcano(Arc::make_mut(v), s, m_per_unit);
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S23a supervolcano row", "volcanoes" => format!("{volcanoes:?}"));
}

/// **S23b, the late kinds** (VA-6): lava domes and maars, stamped on the field and appended to the table. ADDS.
///
/// - Reads: `sea_level`, `world_top`, `rainfall` and `chan` (the river cells: the traced ones in the reference's order, K2's mask of where
///   they will run in the causal one; `None` without a carve, which this reads as "no river anywhere", so it must never stand in
///   for "not traced yet").
/// - Writes: `field` and `volcanoes`.
///
/// Late so the young forms stand uncut by erosion and ice. In the reference's order the climate and the discharge do not see them.
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn late_kinds(
    p: &WorldParams,
    sea_level: f64,
    world_top: f32,
    rainfall: &[f32],
    chan: Option<&[u8]>,
    volcanoes: &mut Option<Arc<Vec<cartalith_terrain::PlacedEdifice>>>,
    field: &mut [f32],
) {
    let (gw, gh) = (p.gw, p.gh);
    // VA-6 young volcano kinds (lava domes, maars): stamped on the finished
    // field, off river cells, and appended to the volcano table, before the
    // dry craters and the benches read it. Off in `WorldParams::defaults`.
    // See `VolcanismParams::kind_dome`.
    if (p.volc.kind_dome || p.volc.kind_maar)
        && let Some(v) = volcanoes.as_mut()
    {
        let m_per_unit = p.peak_m / (1.0 - sea_level).max(1e-6);
        let which = cartalith_terrain::volcano_kinds::LateKinds { dome: p.volc.kind_dome, maar: p.volc.kind_maar, maar_water: p.volc.maar_water_sites, aged: p.volc.age_weathering, wrap: p.world && p.volc.age_weathering };
        cartalith_terrain::volcano_kinds::late_kinds(which, Arc::make_mut(v), field, gw, gh, sea_level, rainfall, chan, p.map_width_km / gw as f64, m_per_unit, world_top);
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S23b late kinds", "field" => field, "volcanoes" => format!("{volcanoes:?}"));
}

/// **S23c, the flood basalt's row** (Ruling DJ item 4): one table row, drawn and never stamped. ADDS a row; moves no cell.
///
/// Reads `field` and `base_raw` (its site) and `sea_level`; appends to `volcanoes`. Must stay the last stage that appends, so
/// no row's index moves. The causal order runs it on the finished land.
pub(crate) fn flood_basalt_row(
    p: &WorldParams,
    sea_level: f64,
    base_raw: &[f32],
    field: &[f32],
    volcanoes: &mut Option<Arc<Vec<cartalith_terrain::PlacedEdifice>>>,
) {
    let (gw, gh) = (p.gw, p.gh);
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
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S23c flood basalt row", "volcanoes" => format!("{volcanoes:?}"));
}

/// **S23d, dry active craters** (Ruling CX item 6): raises an active volcano's pooled crater to a dry floor. DERIVES.
///
/// Reads `sea_level` and `volcanoes`; writes `field`, summit zones of active edifices only. After every stage that can pool a
/// crater again. Its flood knows the sea by the map's edge rows; OG-11b gives it the classifier's ocean.
pub(crate) fn dry_active_craters(
    p: &WorldParams,
    sea_level: f64,
    volcanoes: Option<&Arc<Vec<cartalith_terrain::PlacedEdifice>>>,
    field: &mut [f32],
) {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    // Owner Ruling CX item 6 (2026-10-24): an active volcano keeps a dry
    // crater. After the field's other shaping steps, so nothing after it can pool
    // the crater again; it reads the volcano table (so it needs the geology
    // model's trace) and moves only active summit zones. Off in
    // `WorldParams::defaults` (the parity path skips it by control flow).
    // See `VolcanismParams::dry_active_craters`.
    if p.volc.dry_active_craters
        && let Some(v) = volcanoes
    {
        cartalith_terrain::edifice_pits::dry_active_craters(gw, gh, world, world && p.seam_fit, field, sea_level, v);
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S23d dry active craters", "field" => field);
}

/// **S23e, lava benches** (Ruling DB item 2): a lobe of new shore where a young flow meets the sea. ADDS.
///
/// Reads `sea_level` and `volcanoes`; writes `field`, sea cells only, and never lowers one. After S23d, so it traces the flows
/// over the craters as they stay.
pub(crate) fn lava_benches(p: &WorldParams, sea_level: f64, volcanoes: Option<&Arc<Vec<cartalith_terrain::PlacedEdifice>>>, field: &mut [f32]) {
    let (gw, gh) = (p.gw, p.gh);
    // Owner Ruling DB item 2 (2026-10-25): lava benches where young flows
    // meet the sea, after every other field step but the coast hold (`VolcanismParams::
    // lava_bench`). Off in `WorldParams::defaults` by control flow.
    if p.volc.lava_bench
        && let Some(v) = volcanoes
    {
        let m_per_unit = p.peak_m / (1.0 - sea_level).max(1e-6);
        cartalith_terrain::lava_flows::lava_benches(v, field, gw, gh, sea_level, p.map_width_km / gw as f64, m_per_unit);
    }
    // The table too, though this only reads it: the row then equals the old S23 row, value for value.
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S23e lava benches", "field" => field, "volcanoes" => format!("{volcanoes:?}"));
}

/// **S24, the coast hold** (Ruling IH): land the remap kept that has since sunk to the sea is set one metre above it. ADDS.
///
/// Reads `sea_level` and `land_at_remap` (S12's, by value: this is its last reader; `None` without the remap, and nothing
/// runs). Writes `field`. In the reference's order the last field writer, where it can lift a carved river cell. In the causal
/// order the river carve follows it: that never takes land under the sea (`carve_channel_network`'s `CARVE_LAND_MARGIN`), so the
/// coast stays held and no river cell is lifted (I-10).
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

/// **K2, the water sites** (the causal order's own stage): 1 on every cell where the rivers will run. DERIVES. [`late_kinds`] reads it
/// where the reference's order hands it the traced channels, because here the rivers are traced later.
///
/// It is the trace's own network ([`super::carve::network`]) on the land the vents are about to be sited on, so it cannot disagree
/// with the trace about what a river is. A first form thresholded K1's discharge, which costs nothing, and was dropped: with it a
/// river ran through 13 of 33 maars on 51 close worlds of 512 cells (`refactor-r1.5-c2-2026-12-22/README.md`).
///
/// `None` where the toggles or an empty table mean no dome or maar can come, and nothing reads it. It must never be `None`
/// otherwise: [`late_kinds`] reads that as "no river anywhere".
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn water_sites(
    p: &WorldParams,
    sea_level: f64,
    routing: &Routing,
    rock: &RockContext,
    rainfall: &[f32],
    geology: &Geology,
    volcanoes: Option<&Arc<Vec<cartalith_terrain::PlacedEdifice>>>,
    field: &[f32],
) -> Option<Vec<u8>> {
    let read = (p.volc.kind_dome || p.volc.kind_maar) && volcanoes.is_some_and(|v| !v.is_empty());
    let water = read.then(|| super::carve::network(p, sea_level, routing, rock, rainfall, geology, field).2.chan);
    cartalith_terrain::stage_trace!("generate_terrain_inner", "K2 water sites", "water" => water);
    water
}

/// **K3, the ground under the vents** (the causal order's own stage): every cell [`late_kinds`] moved, with its height before. DERIVES.
/// Empty where it moved none.
///
/// Reads `before`, the land it was handed (by value: this is its last reader; `None` where K2 found nothing to site), and `field`.
pub(crate) fn vent_ground(before: Option<Vec<f32>>, field: &[f32]) -> Vec<(usize, f32)> {
    let vents: Vec<(usize, f32)> = before.iter().flatten().zip(field).enumerate().filter(|(_, (g, h))| g != h).map(|(i, (g, _))| (i, *g)).collect();
    cartalith_terrain::stage_trace!("generate_terrain_inner", "K3 vent ground", "vents" => format!("{vents:?}"));
    vents
}

/// **K4, the land the rivers are traced on** (the causal order's own stage): `field` with its domes and maars taken off (K3). DERIVES.
///
/// A dome or a maar is sited beside a river, never in one (owner Ruling DJ item 2), and the river keeps its bed. Traced over the
/// maar itself, a hollow of a hundred metres and more, the river would turn into it: that happened to 16 of 36 maars on the worlds of K2's
/// doc, and with this to none. The carve then cuts the land as it stands, vents and all. `field` itself, borrowed, where there
/// is no vent.
pub(crate) fn land_to_trace<'a>(vents: &[(usize, f32)], field: &'a [f32]) -> std::borrow::Cow<'a, [f32]> {
    let mut land = std::borrow::Cow::Borrowed(field);
    for &(i, ground) in vents {
        land.to_mut()[i] = ground;
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "K4 land to trace", "land" => land.as_ref());
    land
}
