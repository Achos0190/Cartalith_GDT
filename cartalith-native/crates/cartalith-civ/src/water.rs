//! The one water classification that every map path draws and the civilisation layer reads: the flood
//! ([`crate::build_water_bodies`]), then the lake water balance, the lake floor, the maar lakes and the forced lakes, in that order.

/// **Whether the rain test decided a world's lakes**, for the renderer's
/// `shore_field_forced_with` and its siblings: `true` unless Ruling ET's
/// water balance classified them, which it does exactly when the classification
/// was built with [`LakeBalanceInputs`] (`balance` here is that same value,
/// [`LakeBalanceInputs::when`] of the world's `lake_balance` and flow field). One
/// definition, so the shore can never be contoured by a rule the classification
/// beside it did not use.
pub fn lakes_rain_gated(balance: Option<LakeBalanceInputs>) -> bool {
    balance.is_none()
}

/// Ruling BO's post-pass on a drawn classification: every cell `forced`
/// marks becomes a lake (`2`) -- [`crate::apply_force_lake`], the
/// reference's `forceLake`, which is its whole body.
///
/// A plain function so the drawn map, the sculpt preview, the PNG export, the
/// LOD tiles and the civ layer apply one rule, and so it is testable without a `Gd<WorldGen>`. A mask
/// whose length is not the classification's is **ignored rather than
/// applied**: it was drawn over another grid (`forced_lakes` is reset with the
/// world, so this is defence, not a live path), and `apply_force_lake`'s own
/// short-mask tolerance would otherwise force the wrong cells. `None` is a
/// no-op, which is what keeps every world without a forced lake -- and every
/// golden -- byte-identical.
pub fn apply_forced_lakes(classification: &mut [u8], forced: Option<&[u8]>) {
    if let Some(m) = forced
        && m.len() == classification.len()
    {
        crate::apply_force_lake(classification, m);
    }
}

/// **The one classification every map path draws and the civ layer reads**:
/// `build_water_bodies`, then Ruling CC's lake basin-area floor
/// ([`crate::apply_lake_area_floor`] at
/// [`crate::lake_area_floor_cells`] for this grid), then Ruling BO's
/// forced lakes ([`apply_forced_lakes`]). Floor before force, so a painted
/// lake is never removed (this crate's test
/// `lake_area_floor_then_force_keeps_every_forced_cell`).
///
/// Production classifications run [`water_bodies_floored_balanced`], the body
/// this function and [`water_bodies_at`] both reach, so the base
/// map, the LOD tiles, the biome band, exports, the atlas, route inputs and
/// the civ layer cannot disagree about which ponds the floor removed. One
/// production flood is outside it: `cartalith_render`'s
/// `TileFields::with_maar_lakes` calls `build_water_bodies` itself, for the
/// flood before the balance and the floor, and only puts maar lakes back from it. A
/// caller that applies its mask later (`TileFields::with_forced_lakes`)
/// passes `None` and gets the identical floor, because the floor does not
/// read the mask. Always on: the classification has no parameter plumbing
/// (Ruling Q's change to it shipped the same way), so there is no switch.
///
/// The floor is 1 cell, so a no-op, on every grid under 1 006 848 cells
/// (`lake_area_floor_cells`' doc): every small test world here is
/// byte-identical to the bare `build_water_bodies` + forced-lakes pair it
/// replaced. Must never be given a `rainfall` other than the one the world
/// was classified with, or a `field` other than its water height.
///
/// Owner Ruling DJ item 2 (2026-10-25): a maar's lake stands under the
/// floor. `keep` is the world's volcano table (`WorldState::volcanoes`);
/// every cell inside a maar row's crater that the classifier pooled as lake
/// is a lake again after the floor ([`keep_maar_lakes`]). `None`, or a table
/// with no maar, is exactly the floor as before. A caller with the world's
/// table passes it, so every drawn path keeps the same maar lakes.
#[allow(clippy::too_many_arguments)]
pub fn water_bodies_floored(field: &[f32], rainfall: &[f32], gw: usize, gh: usize, sea: f64, world: bool, forced: Option<&[u8]>) -> crate::WaterBodies {
    water_bodies_floored_keep(field, rainfall, gw, gh, sea, world, forced, None)
}

/// [`water_bodies_floored`] with the maar exemption's table (`keep`).
#[allow(clippy::too_many_arguments)]
pub fn water_bodies_floored_keep(field: &[f32], rainfall: &[f32], gw: usize, gh: usize, sea: f64, world: bool, forced: Option<&[u8]>, keep: Option<&[cartalith_terrain::PlacedEdifice]>) -> crate::WaterBodies {
    water_bodies_floored_balanced(field, rainfall, gw, gh, sea, world, forced, keep, None)
}

/// **Ruling ET: the fields the lake water balance reads**
/// ([`crate::lake_balance`]): the world's routed discharge and its temperature, both
/// `gw * gh` long, and which rule fills a pool the inflow cannot fill (Ruling
/// JN). Carried only when the world's `lake_balance` is on and the world has a
/// flow field -- a loaded `.zip` save has none, and then the lakes stay as the
/// rain test made them (no value is not a plausible value).
#[derive(Clone, Copy)]
pub struct LakeBalanceInputs<'a> {
    pub flow: &'a [f32],
    pub temperature: &'a [f32],
    /// `WorldParams::lake_inflow_fill` (Ruling JN): every paid cell of a pool that does not spill is lake, at
    /// `RUNOFF_SHARE_FILL`; `false` the margin rule at `RUNOFF_SHARE`.
    pub inflow_fill: bool,
}

impl<'a> LakeBalanceInputs<'a> {
    /// `Some` only when `on` and a flow field exists. `inflow_fill` is the world's `lake_inflow_fill`, taken at
    /// every call so no classification can run one lake rule while the map beside it draws the other.
    pub fn when(on: bool, inflow_fill: bool, flow: Option<&'a [f32]>, temperature: &'a [f32]) -> Option<Self> {
        if on { flow.map(|flow| LakeBalanceInputs { flow, temperature, inflow_fill }) } else { None }
    }
}

/// [`water_bodies_floored_keep`] with Ruling ET's water balance: the one body
/// every production classification runs. The balance
/// ([`crate::lake_balance::apply_lake_balance`]) runs straight after the flood and **before** Ruling
/// CC's floor, the maar exemption and the forced lakes, so those see the
/// balanced water. The maar exemption's `before` is the flood's own
/// classification, so a crater lake the balance would dry still stands (a
/// maar is groundwater-fed, Ruling DJ item 2). `balance: None` is exactly
/// [`water_bodies_floored_keep`] as before.
#[allow(clippy::too_many_arguments)]
pub fn water_bodies_floored_balanced(field: &[f32], rainfall: &[f32], gw: usize, gh: usize, sea: f64, world: bool, forced: Option<&[u8]>, keep: Option<&[cartalith_terrain::PlacedEdifice]>, balance: Option<LakeBalanceInputs>) -> crate::WaterBodies {
    let mut wb = crate::build_water_bodies(field, gw, gh, sea, world, Some(rainfall));
    // Only a table holding a maar pays for the clone below; `keep_maar_lakes`
    // filters by kind itself, so dropping this filter changes no output (an
    // equivalent mutant, 2026-10-25) -- it is a cost guard, not a rule.
    let maars = keep.filter(|v| v.iter().any(|e| e.kind == Some(cartalith_terrain::EdificeKind::Maar)));
    let before = maars.map(|_| wb.classification.clone());
    let floor = crate::lake_area_floor_cells(gw, gh);
    // The old rule's lakes, for the playa mask below: the flood with the same
    // floor, before the balance. Only a balanced world pays for it; a floor of
    // one cell (every grid under 1 006 848 cells) removes nothing, so the
    // clone of the classification alone is the old answer there.
    let old = balance.map(|_| {
        if floor <= 1 {
            wb.classification.clone()
        } else {
            let mut o = wb.clone();
            crate::apply_lake_area_floor(&mut o, field, gw, gh, sea, world, floor);
            o.classification
        }
    });
    if let Some(b) = balance {
        // Each rule reads the share calibrated for it (Ruling JN: `RUNOFF_SHARE_FILL` with the inflow fill).
        let share = if b.inflow_fill { crate::lake_balance::RUNOFF_SHARE_FILL } else { crate::lake_balance::RUNOFF_SHARE };
        crate::lake_balance::apply_lake_balance(&mut wb, field, b.flow, b.temperature, gw, gh, sea, world, share, b.inflow_fill);
    }
    crate::apply_lake_area_floor(&mut wb, field, gw, gh, sea, world, floor);
    if let (Some(v), Some(b)) = (maars, before.as_deref()) {
        keep_maar_lakes(&mut wb.classification, b, v, gw, gh);
    }
    apply_forced_lakes(&mut wb.classification, forced);
    if let Some(old) = old {
        wb.playa = playa_mask(&old, &wb.classification, field, sea);
    }
    wb
}

/// **The playa mask** (Ruling ET follow-up): `1` where the pre-balance rule
/// `old` has a lake and the final classification `now` has none, on an
/// above-sea cell -- the floor of a basin the balance dried. A cell a maar or a
/// forced lake restored is lake in `now`, so it is never a playa. Both slices
/// must be one grid; a length mismatch returns an empty mask (no information,
/// not "no playa").
pub fn playa_mask(old: &[u8], now: &[u8], field: &[f32], sea: f64) -> Vec<u8> {
    let n = now.len();
    if old.len() != n || field.len() < n {
        return Vec::new();
    }
    (0..n).map(|i| u8::from(old[i] == 2 && now[i] != 2 && f64::from(field[i]) > sea)).collect()
}

/// **Owner Ruling DJ item 2: a small maar lake stands.** Restores to lake
/// (`2`) every cell inside a maar row's crater (its rim, `volcano_attr::
/// zones`, times its radius) that was lake in `before` (the classification
/// before Ruling CC's floor) and is not lake now. Only cells the classifier
/// itself pooled: it never makes water where none pools. Returns the cells
/// restored. Must never touch a cell outside a maar crater.
pub fn keep_maar_lakes(class: &mut [u8], before: &[u8], edifices: &[cartalith_terrain::PlacedEdifice], gw: usize, gh: usize) -> usize {
    let n = gw * gh;
    if class.len() != n || before.len() != n {
        return 0;
    }
    let mut k = 0;
    for e in edifices.iter().filter(|e| e.kind == Some(cartalith_terrain::EdificeKind::Maar)) {
        let Some((_, rim)) = cartalith_terrain::volcano_attr::zones(e) else { continue };
        let rr = e.r * rim;
        if !(rr.is_finite() && rr > 0.0) {
            continue;
        }
        let (x0, x1) = ((e.cx - rr).floor().max(0.0) as usize, ((e.cx + rr).ceil().max(0.0) as usize).min(gw - 1));
        let (y0, y1) = ((e.cy - rr).floor().max(0.0) as usize, ((e.cy + rr).ceil().max(0.0) as usize).min(gh - 1));
        for y in y0..=y1 {
            for x in x0..=x1 {
                let i = y * gw + x;
                if cartalith_jsmath::js_hypot(x as f64 - e.cx, y as f64 - e.cy) <= rr && before[i] == 2 && class[i] != 2 {
                    class[i] = 2;
                    k += 1;
                }
            }
        }
    }
    k
}

/// `buildWaterBodies` at `sea` over `field`/`rainfall`, then Ruling CC's lake
/// basin-area floor, with Ruling BO's forced lakes applied last (the
/// reference's own order) -- [`water_bodies_floored`], the
/// body every map path shares.
///
/// The **one** body behind both the drawn map
/// (`WorldGen::drawn_water_bodies`) and the civ layer
/// (`compute_civilisation`), so a live sea move that copies the drawn
/// classification into `CivData::water_bodies` holds exactly what a civ
/// recompute at that level would build. A mask of the wrong length forces
/// nothing ([`apply_forced_lakes`]). Pure; never mutates its inputs.
///
/// `keep` is the world's volcano table (owner Ruling DJ item 2): a maar's
/// lake stands under the floor ([`water_bodies_floored_keep`]).
#[allow(clippy::too_many_arguments)]
pub fn water_bodies_at(
    field: &[f32],
    rainfall: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    world: bool,
    forced: Option<&[u8]>,
    keep: Option<&[cartalith_terrain::PlacedEdifice]>,
    balance: Option<LakeBalanceInputs>,
) -> crate::WaterBodies {
    water_bodies_floored_balanced(field, rainfall, gw, gh, sea, world, forced, keep, balance)
}
