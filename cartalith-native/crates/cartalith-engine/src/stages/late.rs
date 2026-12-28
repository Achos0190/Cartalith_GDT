//! Stages S21 to S24, K2 to K4, K7 and K8: the young cones taken off and laid down, the repairs and the late volcano forms on the eroded field. In the reference's order all four move it
//! after the rivers and the climate were computed from it; in the causal one the rivers and the closing climate follow them. See the parent module for the rules these functions keep.

use super::{relief::stamped, Causal, Routing, YoungCones, YoungGround};
use crate::{breach_leaves_deep_sea, Geology, RockContext, WorldParams};
use cartalith_terrain::{geology::NO_LAYER, young_cones, PlacedEdifice};
use std::sync::Arc;

/// **K7, the young cones off** (the causal order's own stage; C-7, CO-2; `volc.young_after_ice`): lays bare the ground under the volcanoes younger than the
/// ice. DERIVES. Returns them for K8; `None` without K10's `ground`, and nothing moves.
///
/// - Reads: `ground` (K10's), the volcano table (before any dome or maar is in it), `volcanic_field`, `sea_level`, `world_top`.
/// - Writes: `field`, and the column: where such a cone is the top rock, the older rock under it is at the surface again.
///
/// The first stage of the tail: no river, frost, climate or ice of the past may meet a cone that had not erupted. After S14, so the sea level, the
/// land and the rock column are those of the land with every volcano on it. What the strong rock's relief (S15) took off the planned land it takes off the ground too.
pub(crate) fn young_cones_off(
    p: &WorldParams,
    sea_level: f64,
    world_top: f32,
    ground: Option<&YoungGround>,
    volcanic_field: &[f32],
    volcanoes: Option<&Arc<Vec<PlacedEdifice>>>,
    geology: &mut Geology,
    field: &mut [f32],
) -> Option<YoungCones> {
    let (ground, table) = (ground?, volcanoes?);
    let mut rock = Vec::new();
    if let Some(col) = geology.column_mut() {
        rock = young_cones::caps(table, &ground.rows, volcanic_field, &col.rock_top, &col.rock_sub, &stamped(p, sea_level, world_top));
        for &(i, _) in &rock {
            (col.rock_top[i], col.rock_sub[i], col.contact[i]) = (col.rock_sub[i], NO_LAYER, f32::NAN);
        }
    }
    for &(i, lift) in &ground.lift {
        field[i] = ((f64::from(field[i]) - lift) as f32).max(0.0);
    }
    Some(YoungCones { rows: ground.rows.clone(), rock })
}

/// **K8, the young cones on** (the causal order's own stage; C-7, CO-2): lays K7's cones on the ground the rivers and the ice have left. ADDS.
///
/// - Reads: `young` (by value: this is its last reader; `None`, and nothing moves), the volcano table, `sea_level`, `world_top`.
/// - Writes: `field`, and the column where such a cone is the top rock: its lava on the rock that is there now, from the height the
///   ground had, bare of soil.
///
/// After the last erosion pass and its clamp, before the repairs: the hollows, the sills, the domes and maars, the rivers and the closing climate all
/// see the cone.
pub(crate) fn young_cones_on(p: &WorldParams, sea_level: f64, world_top: f32, young: Option<YoungCones>, volcanoes: Option<&Arc<Vec<PlacedEdifice>>>, geology: &mut Geology, field: &mut [f32]) {
    let (Some(young), Some(table)) = (young, volcanoes) else { return };
    let ground: Vec<f32> = young.rock.iter().map(|c| field[c.0]).collect();
    young_cones::lay_down(field, table, &young.rows, &stamped(p, sea_level, world_top));
    if let Some(col) = geology.column_mut() {
        for (&(i, lava), &g) in young.rock.iter().zip(&ground) {
            // The `min`: a crater may have cut into the older volcano, and rock cannot begin over the ground.
            (col.rock_sub[i], col.rock_top[i], col.contact[i], col.regolith[i]) = (col.rock_top[i], lava, g.min(field[i]), 0.0);
        }
    }
}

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
        cartalith_terrain::edifice_pits::fill_edifice_pits(gw, gh, p.world && p.seam_fit, field, volcanic_field);
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S21 edifice pit fill", "ran" => p.volc.fill_edifice_pits && p.volc.edifice_model, "field" => field);
}

/// Whether [`open_sea`] follows OG-11c's rule on this map: on a planet with the date line's switch, on a regional map with its own.
fn largest_is_open(p: &WorldParams) -> bool {
    if p.world { p.seam_fit } else { p.largest_sea_open }
}

/// **The open sea** (OG-11c), once for the two stages that ask: which cells under the sea are sea, and which the floor of a hollow. DERIVES.
///
/// Reads `field` before S22 fills any hollow. `None` where neither reader runs. A below-sea cell that is not in it (a carved gorge
/// floor dropping under sea level inland: measured on 24601's archipelago, where those were most of the remaining 1-3-cell
/// lakes) is a closed hollow too, and S22 drains it like one; the open sea never is.
///
/// Without either switch: the below-sea cells joined to any of the map's four sides, on a planet too, where two of them are no sides.
pub(crate) fn open_sea(p: &WorldParams, sea_level: f64, field: &[f32]) -> Option<Vec<bool>> {
    (p.tect.orogen_relief || p.volc.dry_active_craters)
        .then(|| cartalith_terrain::open_sea::open_sea(field, sea_level, p.gw, p.gh, p.world && p.seam_fit, largest_is_open(p)))
}

/// **S22, the late breach of the orogen belt** (Ruling CU item 1; CB-0, CB-4): drains the closed hollows the relief and the
/// stages after it left there. DERIVES.
///
/// - Reads: `orogen_belt` (S6's cells, by value: this is their last reader; `None` without the relief stage, and nothing
///   runs), `volcanic_field`, `sea_level`, and `causal_sea` for whether a causal belt was drawn.
/// - Writes: `field` (notched sills, filled hollows below the sea). Must never touch the open sea.
///
/// In the reference's order it runs after the carve and can move a river cell; the causal order runs it before the trace, so it finds
/// no valley the rivers have opened: with `causal` it opens those that step over a corner itself (`orogen::breach_belt_valleys`, Ruling LC item 38). With `seam_fit` its flood goes
/// over a planet's date line; without, it reads the line as a map edge (F-05, Ruling LC item 18). `open_sea` is [`open_sea`]'s.
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn late_belt_breach(
    p: &WorldParams,
    sea_level: f64,
    causal_sea: Option<f64>,
    orogen_belt: Option<Vec<u8>>,
    volcanic_field: &[f32],
    open_sea: Option<&[bool]>,
    causal: Causal,
    field: &mut [f32],
) {
    let (gw, gh) = (p.gw, p.gh);
    // OG-11c: on a planet water passes over the date line.
    let wrap = p.world && p.seam_fit;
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
    if let (Some(belt), Some(open_sea)) = (orogen_belt, open_sea) {
        use cartalith_terrain::edifice_pits::{flank_mask_from_volcanic_field, FLANK_CALDERA, FLANK_FLANK, FLANK_NONE};
        let flank = flank_mask_from_volcanic_field(volcanic_field, gw, gh, wrap);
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
            cartalith_terrain::orogen::breach_belt_valleys(gw, gh, wrap, field, &mask, sea_level, max_depth);
        } else {
            cartalith_terrain::orogen::breach_belt_pits(gw, gh, wrap, field, &mask, sea_level, max_depth);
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
/// Reads `sea_level` and `volcanoes`; writes `field`, summit zones of active edifices only (with `volc.height_limit` their craters only, and those
/// whose floor lies under the sea too).
/// After every stage that can pool a crater again. Its flood knows the sea by the map's edge rows, and with OG-11c's rule by `open_sea` ([`largest_is_open`]).
pub(crate) fn dry_active_craters(
    p: &WorldParams,
    sea_level: f64,
    volcanoes: Option<&Arc<Vec<cartalith_terrain::PlacedEdifice>>>,
    open_sea: Option<&[bool]>,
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
        cartalith_terrain::edifice_pits::dry_active_craters(gw, gh, world, world && p.seam_fit, field, sea_level, open_sea.filter(|_| largest_is_open(p)), p.volc.height_limit, v);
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
        cartalith_terrain::lava_flows::lava_benches(v, field, gw, gh, sea_level, p.map_width_km / gw as f64, m_per_unit, p.volc.lava_course);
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
///
/// The hold is there against the passes that must not drown the coast, not against a caldera that rightly fell below the sea: S13 took
/// its floor, `caldera_floors`, out of `land_at_remap`, and it is settled at a real caldera's depth here (C-9). Here and not where
/// it fell, so that every stage between reads the ground it always read, and no other land moves but by the rivers.
pub(crate) fn coast_hold(p: &WorldParams, sea_level: f64, land_at_remap: Option<Vec<bool>>, caldera_floors: &[(usize, f32)], field: &mut [f32]) {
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
    cartalith_terrain::volcano_kinds::settle_calderas(field, caldera_floors, sea_level, p.peak_m / (1.0 - sea_level).max(1e-6));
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

/// What the switches hand the repairs: each stage against the function it calls, on ground where the answers differ. `seam_fit` is a
/// planet's, `largest_sea_open` a regional map's, and with neither every stage is what it was.
#[cfg(test)]
mod tests {
    use super::*;
    use cartalith_terrain::{EdificeKind, PlacedEdifice, VolcanicSetting};

    const GW: usize = 96;
    const GH: usize = 48;
    const SEA: f64 = 0.42;

    /// A cell of the inland sea.
    const INLAND: usize = 24 * GW + 38;

    /// Every map there is by the switches: `(planet, seam_fit, largest_sea_open)`.
    const MAPS: [(bool, bool, bool); 8] = [(true, true, false), (true, true, true), (true, false, false), (true, false, true), (false, true, false), (false, true, true), (false, false, false), (false, false, true)];

    fn params((world, fit, largest): (bool, bool, bool)) -> WorldParams {
        let mut p = WorldParams::defaults(GW, GH, 1);
        (p.world, p.seam_fit, p.largest_sea_open) = (world, fit, largest);
        (p.volc.edifice_model, p.volc.fill_edifice_pits, p.volc.dry_active_craters, p.tect.orogen_relief) = (true, true, true, true);
        p
    }

    /// An active cone over the date line, 14 cells wide each way, its marks on both sides, and rough land rising to both poles round one
    /// inland sea that touches no edge of the map, [`INLAND`] in its middle.
    fn ground() -> (Vec<f32>, Vec<f32>, Vec<PlacedEdifice>) {
        let e = PlacedEdifice { setting: VolcanicSetting::Arc, cx: 1.0, cy: 24.0, r: 14.0, h: 0.3, kind: Some(EdificeKind::Strato), age: 0.0, years: Some(10.0), crater: None, rift_bearing: None };
        // Knuth's multiplicative hash: a number from 0 to 1 that no two cells share.
        let rough = |i: usize| f64::from((i as u32).wrapping_mul(2_654_435_761)) / f64::from(u32::MAX);
        let (mut f, mut m) = (Vec::new(), Vec::new());
        for i in 0..GW * GH {
            let (x, y) = ((i % GW) as f64, (i / GW) as f64);
            let x = if x > 48.0 { x - 96.0 } else { x };
            let t = (x - e.cx).hypot(y - e.cy) / e.r;
            let pole = (y - 23.5).abs() / 23.5;
            // The inland sea, and a pond in the last two columns: at an edge of a region, inland on a planet.
            let sea = (30.0..46.0).contains(&x.abs()) && (12.0..36.0).contains(&y) || (-2.0..0.0).contains(&x) && (5.0..8.0).contains(&y);
            f.push(if sea { 0.3 } else { 0.5 + 0.3 * pole + 0.2 * (1.0 - t).max(0.0) * f64::from(t > 0.3) + 0.03 * rough(i) } as f32);
            m.push((1.0 - t).max(0.0) as f32);
        }
        (f, m, vec![e])
    }

    /// Protects: with the height limit S23d keeps to the crater, and without it to the summit zone, as a world made before the limit has it. A hollow five
    /// cells from the vent lies between the two (0.30 and 0.40 of 14 cells). MUTATION: `p.volc.height_limit, v` in `dry_active_craters` as `false, v`, or `true, v`.
    #[test]
    fn the_height_limit_keeps_the_dry_step_to_the_crater() {
        let (mut f, _, table) = ground();
        let hollow = 29 * GW + 1;
        f[hollow] = 0.45;
        for limit in [false, true] {
            let mut p = params((true, true, false));
            p.volc.height_limit = limit;
            let mut got = f.clone();
            dry_active_craters(&p, SEA, Some(&Arc::new(table.clone())), None, &mut got);
            assert!(got[24 * GW + 1] > f[24 * GW + 1], "limit {limit}: the crater is dried");
            assert_eq!(got[hollow] > f[hollow], !limit, "limit {limit}: the hollow on the slope");
        }
    }

    /// Protects: a planet's repairs go over the date line with `seam_fit` and only with it; the open sea follows OG-11c's rule on a planet with
    /// `seam_fit` and on a regional map with `largest_sea_open`; nothing else changes any of them. MUTATIONS: `p.world && p.seam_fit` as `p.world` or
    /// as `p.seam_fit` in any of the four stages; `largest_is_open` as either of its arms, `true` or `false`; `open_sea.filter(..)` left out.
    #[test]
    fn the_repairs_follow_their_switches() {
        use cartalith_terrain::{edifice_pits, open_sea::open_sea as rule, orogen};
        let (f, m, table) = ground();
        let mut seen = std::collections::BTreeSet::new();
        for map in MAPS {
            let p = params(map);
            let (world, fit, largest) = map;
            let wrap = world && fit;
            let largest = if world { fit } else { largest };

            let (mut got, mut want) = (f.clone(), f.clone());
            edifice_pit_fill(&p, &m, &mut got);
            edifice_pits::fill_edifice_pits(GW, GH, wrap, &mut want, &m);
            assert!(got == want, "{map:?}: the flanks");
            seen.insert(("flanks", bits(&got)));

            let open = open_sea(&p, SEA, &f).expect("both readers run");
            assert!(open == rule(&f, SEA, GW, GH, wrap, largest), "{map:?}: the open sea");
            assert_eq!((open[INLAND], open[6 * GW + GW - 1]), (largest, !wrap), "{map:?}: the inland sea and the pond at the edge");

            for causal in [false, true] {
                // The belt is every cell: only a volcano's summit and the open sea are left out.
                let (mut got, mut want) = (f.clone(), f.clone());
                late_belt_breach(&p, SEA, None, Some(vec![1; GW * GH]), &m, Some(&open), Causal(causal), &mut got);
                let mask: Vec<u8> = edifice_pits::flank_mask_from_volcanic_field(&m, GW, GH, wrap)
                    .iter()
                    .zip(&open)
                    .map(|(&k, &o)| if k == edifice_pits::FLANK_CALDERA { k } else if o { edifice_pits::FLANK_NONE } else { edifice_pits::FLANK_FLANK })
                    .collect();
                let depth = cartalith_terrain::geology::m_to_norm(orogen::OrogenTuning::default().breach_max_depth_m, SEA, p.peak_m);
                if causal {
                    orogen::breach_belt_valleys(GW, GH, wrap, &mut want, &mask, SEA, depth);
                } else {
                    orogen::breach_belt_pits(GW, GH, wrap, &mut want, &mask, SEA, depth);
                }
                assert!(got == want, "{map:?}: the breach");
                assert_eq!(f64::from(got[INLAND]) < SEA, largest, "{map:?}: a sea that is not open is filled");
                seen.insert((if causal { "valleys" } else { "pits" }, bits(&got)));
            }

            let (mut got, mut want) = (f.clone(), f.clone());
            dry_active_craters(&p, SEA, Some(&Arc::new(table.clone())), Some(&open), &mut got);
            edifice_pits::dry_active_craters(GW, GH, world, wrap, &mut want, SEA, largest.then_some(&open), false, &table);
            assert!(got == want, "{map:?}: the crater");
            seen.insert(("crater", bits(&got)));
        }
        // The fixture tells the maps apart, or it would hold nothing.
        for (what, n) in [("flanks", 2), ("pits", 3), ("valleys", 3), ("crater", 3)] {
            assert_eq!(seen.iter().filter(|s| s.0 == what).count(), n, "{what}");
        }
    }

    /// A field by its bits, to be counted among others.
    fn bits(f: &[f32]) -> Vec<u32> {
        f.iter().map(|v| v.to_bits()).collect()
    }

    /// Every volcano rule K7 and K8 read, on a planet of `GW` by `GH` cells whose stamps cross the date line; the switch as given.
    fn young_params(on: bool) -> WorldParams {
        let mut p = params((true, true, false));
        (p.volc.morphometry, p.volc.cinder_grid_law, p.volc.age_weathering, p.volc.young_after_ice) = (true, true, true, on);
        p
    }

    /// Protects K7 and K8 as stages (duty three, `CAUSAL_ORDER_DESIGN.md` §3.3), with a young cone over the date line and an old one beside it. Off the land, the ground under the
    /// young one is level and its older rock lies bare; on it again, over ground the ice has cut, the lava lies on the ground that is there then, exactly as thick as the land rose, without
    /// soil, on a ridge the ice left as in the hollows beside it. Where the ground stood higher than the planned land, K7 raises it. Land that S15 lowered since the ground was told apart is never taken under 0. The old cone, its rock and every cell outside the disc are never touched, and without K10's ground nothing is.
    /// MUTATIONS: `wrap` as `false` or `top` as 1 in `stamped`; the rock not taken off, or its contact left; the ground read after the cone; the soil left; `.max(0.0)` left out of K7, or no lift under nothing taken; red.
    #[test]
    fn a_young_cones_lava_lies_on_the_ground_the_ice_left() {
        use cartalith_terrain::geology::{Construction, GeologyColumn, Rock};
        const TOP: f32 = 1.3;
        let row = |cx: f64, r: f64, years: f64| PlacedEdifice { setting: VolcanicSetting::Hotspot, cx, cy: 24.0, r, h: 0.6, kind: Some(EdificeKind::Shield), age: 0.0, years: Some(years), crater: None, rift_bearing: None };
        let table = Arc::new(vec![row(2.0, 18.0, 300.0), row(60.0, 12.0, 90_000.0)]);
        let away = |e: &PlacedEdifice, i: usize| {
            let dx = ((i % GW) as f64 - e.cx).abs();
            dx.min(GW as f64 - dx).hypot((i / GW) as f64 - e.cy) / e.r
        };
        let marks: Vec<f32> = (0..GW * GH).map(|i| table.iter().map(|e| 1.0 - away(e, i)).fold(0.0, f64::max) as f32).collect();
        // The land with both cones, as S8 to S14 leave it: laid on level ground a cone is the planned cone (`young_cones`' own test).
        let p = young_params(true);
        let mut planned = vec![0.5f32; GW * GH];
        young_cones::lay_down(&mut planned, &table, &[0, 1], &young_cones::Stamped { wrap: true, top: f64::from(TOP), ..stamped(&p, p.sea_level, TOP) });
        assert!(planned.iter().any(|v| *v > 1.02), "premise: the world's top squeezes the summit");
        let lava: Vec<bool> = marks.iter().map(|m| *m > 0.2).collect();
        let pick = |a: u8, b: u8| lava.iter().map(|l| if *l { a } else { b }).collect::<Vec<u8>>();
        let column = GeologyColumn {
            rock_top: pick(Rock::PlateauBasalt as u8, Rock::Granite as u8),
            rock_sub: pick(Rock::Granite as u8, NO_LAYER),
            contact: lava.iter().map(|l| if *l { 0.5 } else { f32::NAN }).collect(),
            regolith: vec![0.01; GW * GH],
            volcanic_setting: vec![0; GW * GH],
            construction: Construction::Off,
            painted: None,
        };
        let old = |i: usize| away(&table[1], i) <= 1.0;
        let late = |i: usize| away(&table[0], i) <= 1.0;
        // K10's ground is level (its own test tells it from real land), and between the cones one cell of it stood higher than the planned land, as beside a cone that had dammed a hollow, which the levelling then moved.
        const HIGHER: usize = 24 * GW + 36;
        let lift = (0..GW * GH).filter(|&i| late(i)).map(|i| (i, f64::from(planned[i]) - 0.5)).chain([(HIGHER, -0.1)]);
        let ground = YoungGround { rows: vec![0], lift: lift.collect() };
        let run = |on: bool| {
            let p = young_params(on);
            let (mut f, mut geo) = (planned.clone(), Geology::Column(Box::new(column.clone())));
            let young = young_cones_off(&p, p.sea_level, TOP, on.then_some(&ground), &marks, Some(&table), &mut geo, &mut f);
            (p, f, geo, young)
        };

        for map in MAPS {
            assert_eq!(stamped(&params(map), 0.42, TOP).wrap, map.0 && map.1, "{map:?}: only a planet's stamps go round, and only with its switch");
        }
        let (_, f, geo, young) = run(false);
        assert!(young.is_none() && f == planned && geo.column().expect("rock").rock_top == column.rock_top, "the switch is off");

        let (p, mut f, mut geo, young) = run(true);
        let bare = geo.column().expect("rock").clone();
        for i in 0..GW * GH {
            assert!(if late(i) { (f[i] - 0.5).abs() < 1e-5 } else { f[i] == if i == HIGHER { 0.6 } else { planned[i] } }, "cell {i}: {} on the bare land", f[i]);
            let (top, sub, nan) = if lava[i] && !late(i) { (Rock::PlateauBasalt as u8, Rock::Granite as u8, false) } else { (Rock::Granite as u8, NO_LAYER, true) };
            assert_eq!((bare.rock_top[i], bare.rock_sub[i], bare.contact[i].is_nan()), (top, sub, nan), "cell {i}");
        }
        let mut low = vec![0.01f32; GW * GH];
        young_cones_off(&p, p.sea_level, TOP, Some(&ground), &marks, Some(&table), &mut Geology::Absent(crate::GeologyAbsent::ModelOff), &mut low);
        assert!(low.iter().all(|v| *v >= 0.0) && low.contains(&0.0));
        // The ice takes a tenth off, but leaves one column of the young cone's ground standing high above it.
        const RIDGE: usize = 6;
        f.iter_mut().enumerate().for_each(|(i, v)| if i % GW == RIDGE { *v = 1.25 } else { *v -= 0.1 });
        let ground = f.clone();
        young_cones_on(&p, p.sea_level, TOP, young, Some(&table), &mut geo, &mut f);
        let c = geo.column().expect("rock");
        let mut both_sides = [0; 2];
        for i in 0..GW * GH {
            if lava[i] && late(i) {
                assert!(f[i] > ground[i], "cell {i}: no lava");
                assert_eq!((c.rock_top[i], c.rock_sub[i], c.contact[i], c.regolith[i]), (Rock::PlateauBasalt as u8, Rock::Granite as u8, ground[i], 0.0), "cell {i}");
                both_sides[usize::from(i % GW > 48)] += 1;
            } else {
                assert!(late(i) || f[i] == ground[i], "cell {i} moved");
                assert_eq!((c.rock_top[i], c.regolith[i]), (bare.rock_top[i], bare.regolith[i]), "cell {i}");
            }
        }
        assert!(f[24 * GW + RIDGE] > 1.25, "the ridge stands in the lava");
        assert!(both_sides.iter().all(|n| *n > 100) && (0..GW * GH).any(old), "{both_sides:?}: the cone lies over the date line");
    }

    /// Protects K8 where a young crater cuts into an older cone (`VolcanismParams::height_limit`, `cartalith_terrain::volcano_piles`): the land goes down there, and the young rock begins no higher than the land. MUTATION: `g.min(field[i])` as `g`; red.
    #[test]
    fn rock_begins_under_a_crater_that_cuts_an_older_cone() {
        use cartalith_terrain::geology::{Construction, GeologyColumn, Rock};
        let mut p = young_params(true);
        (p.volc.height_limit, p.sea_level, p.peak_m) = (true, 0.5, 5000.0);
        // A unit is 10 000 m: two stratocones near their limit, the younger with a crater and on the older one's middle.
        let row = |years: f64, crater| PlacedEdifice { setting: VolcanicSetting::Arc, cx: 48.0, cy: 24.0, r: 20.0, h: 0.48, kind: Some(EdificeKind::Strato), age: 0.0, years: Some(years), crater, rift_bearing: None };
        let table = Arc::new(vec![row(12_000.0, Some((0.01, 0.02))), row(300.0, Some((0.15, 0.25)))]);
        let mut f = vec![0.5f32; GW * GH];
        young_cones::lay_down(&mut f, &table, &[0], &stamped(&p, p.sea_level, 1.3));
        let ground = f.clone();
        let (none, soil) = (vec![NO_LAYER; GW * GH], vec![0.0; GW * GH]);
        let column = GeologyColumn { rock_top: vec![Rock::Andesite as u8; GW * GH], rock_sub: none, contact: vec![f32::NAN; GW * GH], regolith: soil, volcanic_setting: vec![0; GW * GH], construction: Construction::Off, painted: None };
        let mut geo = Geology::Column(Box::new(column));
        let young = YoungCones { rows: vec![1], rock: (0..GW * GH).map(|i| (i, Rock::Andesite as u8)).collect() };
        young_cones_on(&p, p.sea_level, 1.3, Some(young), Some(&table), &mut geo, &mut f);
        assert!((0..GW * GH).filter(|&i| f[i] < ground[i] - 0.005).count() > 3, "premise: the crater cuts 50 m and more into the older cone");
        let c = geo.column().expect("rock");
        assert!((0..GW * GH).all(|i| c.contact[i] == ground[i].min(f[i])));
    }
}
