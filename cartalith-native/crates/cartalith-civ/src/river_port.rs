//! Owner Ruling JZ (2026-12-12): a town on a river whose mouth is close by joins
//! the sea routes by way of that mouth.
//!
//! **What it does.** [`river_port_mouth`] answers, for one settlement, whether a
//! navigable river runs beside it and reaches the ocean within
//! [`RIVER_PORT_MOUTH_KM`] measured along the river, and if so which cell is the
//! mouth. The caller (`cartalith-godot`'s civilisation pass, behind
//! `civ.river_ports`) then hands [`crate::civ_sea_routes_lanes`] that town as a
//! port standing at its mouth, so its lane starts where the river meets the sea
//! and the map's own river stroke is the leg between the town and the lane.
//!
//! **Why this design.** The owner asked for the cheaper of (a) a drawn river leg
//! to the mouth plus the lane and (b) treating the town as a port, since both
//! read the same on the map. (b) adds one walk down the receiver tree per
//! inland town (at most a few hundred cells) and one more port to the sea-route
//! stage; (a) would add a second polyline per town that the map's river stroke
//! already draws. So (b), joined at the mouth.
//!
//! **What it must never do.** It must never call a town a river port for lack
//! of data: no channel network, a mis-sized raster, a river that ends in a lake
//! or a basin, or a walk that loops answers `None`, never a guessed mouth. It
//! must never count a river smaller than [`crate::river_class::NAVIGABLE_ORDER`]
//! (the reference's own "barge/raft-navigable" gate, the one the planner and the
//! portage landmark read): a stream a boat cannot use is no way to the sea.

// Our own maths, not the platform's: one seed gives one world on every device (Ruling LE, FX-10b/c).
use cartalith_jsmath::js_hypot;

/// How far up a river, in km measured along it, a town may sit and still be a
/// port by way of the mouth (Ruling JZ, 2026-12-12).
///
/// Source: the farthest *sourced* of the historical river ports the ruling
/// names. Sourced (Wikipedia, read 2026-12-12): Hamburg, "110 kilometres from
/// its mouth on the North Sea" (*Port of Hamburg*); Bordeaux, "the port area
/// stretches from the mouth of the Gironde to the city of Bordeaux, 100 km"
/// (*Port of Bordeaux*); the Scheldt "navigable by ships of more than 100,000
/// Gross Tons as far as 80 km inland" to Antwerp (*Port of Antwerp*). Recalled,
/// not checked: the Pool of London about 70-80 km above the Thames mouth;
/// Seville about 80 km up the Guadalquivir from Sanlucar; Rouen about 120 km up
/// the Seine from Le Havre. So sea-going ships reached 80-120 km up large tidal
/// rivers; 110 km takes every sourced case and leaves Rouen's recalled 120 km
/// just outside. A labelled judgement within that range, not a physical law: the
/// engine's rivers carry no tide, so the reach is not derived per river.
pub const RIVER_PORT_MOUTH_KM: f64 = 110.0;

/// The river mouth a settlement at `(x, y)` reaches the sea by, and the
/// distance to it along the river in km, or `None` (see the module doc).
///
/// * `order`, `recv`: the map's channel network (`WorldState::stream_order`
///   and `channels.recv`, the receivers the map traces its rivers along).
///   Strahler order never falls downstream, so a start at or above
///   [`crate::river_class::NAVIGABLE_ORDER`] stays navigable to the mouth.
/// * `water_bodies`: `build_water_bodies`' classification, `1` = ocean, the
///   only water the sea routes sail.
/// * `reach_cells`: the half-side of the square a town looks for its river in
///   (the caller passes `urban_adapter::um_site_kind_radius_cells`, the square
///   the town layout calls a town a river town from). The nearest navigable
///   cell wins; a tie goes to the higher order, then the lower index, so a town
///   at a confluence binds to the trunk (MISTAKES "bind to the nearest ... at a
///   junction").
/// * `max_km`: the reach limit, [`RIVER_PORT_MOUTH_KM`] in the app.
///
/// The mouth returned is the first ocean cell on the walk, or the last land
/// cell of a run whose receiver ends beside the ocean (the channel tree may end
/// one cell short of the water).
#[allow(clippy::too_many_arguments)]
pub fn river_port_mouth(
    x: usize,
    y: usize,
    order: &[i16],
    recv: &[i32],
    water_bodies: &[u8],
    gw: usize,
    gh: usize,
    world: bool,
    cell_km: f64,
    reach_cells: i64,
    max_km: f64,
) -> Option<(usize, f64)> {
    let n = gw * gh;
    if n == 0 || order.len() != n || recv.len() != n || water_bodies.len() != n || x >= gw || y >= gh {
        return None;
    }
    let ocean = |i: usize| water_bodies[i] == 1;
    // The town's river: the nearest navigable land cell in the square.
    let mut start: Option<(i64, i16, usize)> = None;
    for dy in -reach_cells..=reach_cells {
        for dx in -reach_cells..=reach_cells {
            let (nx, ny) = (x as i64 + dx, y as i64 + dy);
            if ny < 0 || ny >= gh as i64 {
                continue;
            }
            let nx = if world { nx.rem_euclid(gw as i64) } else if nx < 0 || nx >= gw as i64 { continue } else { nx };
            let i = ny as usize * gw + nx as usize;
            if order[i] < crate::river_class::NAVIGABLE_ORDER || ocean(i) {
                continue;
            }
            let key = (dx * dx + dy * dy, -order[i], i);
            if start.is_none_or(|s| key < s) {
                start = Some(key);
            }
        }
    }
    let mut c = start?.2;
    let mut km = 0.0;
    // A receiver tree has no cycles, but a corrupt one must not hang the pass.
    for _ in 0..n {
        if ocean(c) {
            return Some((c, km));
        }
        let r = recv[c];
        if r < 0 || r as usize >= n {
            // The run ends here: a mouth only if the ocean is beside it.
            let (cx, cy) = ((c % gw) as i64, (c / gw) as i64);
            let beside = (-1..=1i64).any(|dy| {
                (-1..=1i64).any(|dx| {
                    let (nx, ny) = (cx + dx, cy + dy);
                    let nx = if world { nx.rem_euclid(gw as i64) } else { nx };
                    nx >= 0 && ny >= 0 && nx < gw as i64 && ny < gh as i64 && ocean(ny as usize * gw + nx as usize)
                })
            });
            return beside.then_some((c, km));
        }
        let r = r as usize;
        let mut dx = (c % gw).abs_diff(r % gw) as f64;
        if world && dx > gw as f64 / 2.0 {
            dx = gw as f64 - dx;
        }
        let dy = (c / gw).abs_diff(r / gw) as f64;
        km += js_hypot(dx, dy) * cell_km;
        if km > max_km {
            return None;
        }
        c = r;
    }
    None
}

/// Ruling JZ's rule on a hand-built strip whose every answer is a literal: the
/// distance limit, the navigability gate and the refusals.
#[cfg(test)]
mod tests {
    use super::*;

    /// A 40 x 3 strip: ocean in column 0, a straight order-4 river along row 1
    /// flowing west into it, every receiver one cell west. 1 km cells.
    fn strip() -> (Vec<i16>, Vec<i32>, Vec<u8>, usize, usize) {
        let (gw, gh) = (40, 3);
        let mut order = vec![0i16; gw * gh];
        let mut recv = vec![-1i32; gw * gh];
        let mut wb = vec![0u8; gw * gh];
        for y in 0..gh {
            wb[y * gw] = 1;
        }
        for x in 1..gw {
            order[gw + x] = 4;
            recv[gw + x] = (gw + x - 1) as i32;
        }
        (order, recv, wb, gw, gh)
    }

    /// Protects: Ruling JZ's distance rule. A town 20 km up the river (the walk
    /// is 20 steps of 1 km) joins with a 20.5 km limit and is refused with a
    /// 19.5 km one; the mouth is the ocean cell. Mutant: drop the `km > max_km`
    /// test and the 19.5 km case answers `Some`, red.
    #[test]
    fn a_town_just_inside_the_reach_joins_and_just_outside_does_not() {
        let (order, recv, wb, gw, gh) = strip();
        let at = |max| river_port_mouth(20, 1, &order, &recv, &wb, gw, gh, false, 1.0, 1, max);
        assert_eq!(at(20.5), Some((gw, 20.0)));
        assert_eq!(at(19.5), None);
    }

    /// Protects: the navigability gate. The same river at order 2 (below
    /// `NAVIGABLE_ORDER`, 3) makes no port at any distance.
    #[test]
    fn a_stream_below_navigable_order_is_no_way_to_the_sea() {
        let (mut order, recv, wb, gw, gh) = strip();
        order.iter_mut().filter(|o| **o > 0).for_each(|o| *o = 2);
        assert_eq!(river_port_mouth(20, 1, &order, &recv, &wb, gw, gh, false, 1.0, 1, 1e9), None);
    }

    /// Protects: "never a guessed mouth". A river ending in a lake (no ocean at
    /// or beside its last cell) and a town with no river in its square both
    /// answer `None`.
    #[test]
    fn a_river_to_a_lake_or_no_river_answers_none() {
        let (order, recv, mut wb, gw, gh) = strip();
        assert_eq!(river_port_mouth(20, 1, &order, &recv, &wb, gw, gh, false, 1.0, 0, 1e9).map(|m| m.0), Some(gw));
        assert_eq!(river_port_mouth(20, 1, &vec![0; gw * gh], &recv, &wb, gw, gh, false, 1.0, 1, 1e9), None);
        for y in 0..gh {
            wb[y * gw] = 2; // the "ocean" column is now a lake
        }
        assert_eq!(river_port_mouth(20, 1, &order, &recv, &wb, gw, gh, false, 1.0, 1, 1e9), None);
    }
}
