//! **No new town in or right beside the crater of a living volcano; a dead volcano's crater may hold one where its soil is good**
//! (R1.5 step C-12, owner Ruling LC item 62: "if a volcano has died and it's crater is fertile it can be inside the crater itself"; the lower
//! slopes stay open everywhere). Port-only, behind `CivParams::crater_keep_out`.
//!
//! One rule for every pass that puts a settlement down. Each of them already asks the water classes for dry land (`== 0`) and asks for the
//! ocean and the lakes by number, so the rule is a class of its own on a copy of that raster ([`SITE_BARRED`]): the first placement
//! and all its movers, the junction hamlets, the villages and the timeline's hamlets refuse those cells without knowing why. A town the user puts
//! down asks nobody, and a town that stands is not looked at again.

use cartalith_terrain::volcano_attr::{activity, zones, Activity};
use cartalith_terrain::{cinder_floor_culled, EdificeKind, PlacedEdifice};

/// The class [`bar_craters`] gives a cell no new settlement may stand on. Not a class of `build_water_bodies` (0 land, 1 ocean, 2 lake), and
/// only ever in the copy the siting passes read: in the world's own raster it would be water to whoever asks `!= 0`.
pub const SITE_BARRED: u8 = 3;

/// How far beyond a living volcano's crater rim no new town may stand, km: the Philippines' permanent danger zone, where nobody may live even when the
/// volcano is quiet, is 4 km round the craters of Kanlaon and Bulusan (PHIVOLCS; 6 km at Mayon). Most thrown blocks land within 5 km (UNDRR,
/// ballistics).
pub const CRATER_KEEP_OUT_KM: f64 = 4.0;

/// The most of a volcano's flank the keep-out may take, as a share of the way from the rim to the foot, so that a cone narrower than the zone keeps its
/// lower slopes open, as the owner asked. A judgement: the lower half is "the lower slopes".
pub const KEEP_OUT_FLANK_SHARE: f64 = 0.5;

/// Marks in `class`, a copy of the world's water classes, the dry cells the craters of `volcanoes` bar to a new settlement ([`SITE_BARRED`]).
///
/// - A **living** volcano, one the app calls active or dormant (it last erupted under 500 000 years ago,
///   `volcano_attr::DORMANT_LIMIT_YEARS`, after Davidson and De Silva 2000): its crater and [`CRATER_KEEP_OUT_KM`] round it, but
///   never the lower half of its slopes.
/// - A **dead** one: the cells of its crater whose soil is poorer than the world's middle land (`timeline::civ_soil_reference`, the measure the
///   food surplus already goes by). Where the soil is as good, the crater is open, and there is no zone round it.
///
/// Passed over: a flood basalt, which has no summit, and a scoria cone the grid is too coarse to stamp, which stands nowhere. `wrap`: the map
/// is a planet, and a zone goes on over its date line. Water keeps its class.
#[allow(clippy::too_many_arguments)] // one parameter per fact read, as its callers have them
pub fn bar_craters(class: &mut [u8], volcanoes: &[PlacedEdifice], soil: &[f32], field: &[f32], sea: f64, gw: usize, gh: usize, cell_km: f64, wrap: bool) {
    let mut good_soil = None;
    for e in volcanoes {
        if e.kind == Some(EdificeKind::FloodBasalt) || (e.kind == Some(EdificeKind::Cinder) && cinder_floor_culled(cell_km)) {
            continue;
        }
        let Some((_, rim)) = zones(e) else { continue };
        let rim = rim * e.r;
        let living = activity(e) != Activity::Extinct;
        let reach = if living { rim + (CRATER_KEEP_OUT_KM / cell_km).min((e.r - rim) * KEEP_OUT_FLANK_SHARE) } else { rim };
        for y in ((e.cy - reach).ceil().max(0.0) as usize)..=((e.cy + reach).floor().min(gh as f64 - 1.0) as usize) {
            for at in (e.cx - reach).ceil() as i64..=(e.cx + reach).floor() as i64 {
                let x = if wrap { at.rem_euclid(gw as i64) } else { at };
                if x < 0 || x >= gw as i64 || cartalith_jsmath::js_hypot(at as f64 - e.cx, y as f64 - e.cy) > reach {
                    continue;
                }
                let i = y * gw + x as usize;
                // Sorting every land cell for the middle one is asked for once, and only where a dead crater needs it.
                let mut poor = || f64::from(soil[i]) < *good_soil.get_or_insert_with(|| crate::timeline::civ_soil_reference(soil, field, sea));
                if class[i] == 0 && (living || poor()) {
                    class[i] = SITE_BARRED;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cartalith_terrain::VolcanicSetting;

    /// The fixtures' grid: 1 km a cell, all of it land at 1 over a sea at 0.
    const N: usize = 64;

    /// A volcano at the middle of the grid unless `cx` says otherwise: 20 km across, its crater's rim 3 km from the vent.
    fn volcano(cx: f64, years: f64) -> PlacedEdifice {
        PlacedEdifice {
            setting: VolcanicSetting::Arc,
            cx,
            cy: 32.0,
            r: 20.0,
            h: 0.1,
            kind: Some(EdificeKind::Strato),
            age: 0.0,
            years: Some(years),
            crater: Some((0.05, 0.15)),
            rift_bearing: None,
        }
    }

    /// The classes after the rule, on `cell_km` cells with `soil`.
    fn barred(v: &[PlacedEdifice], soil: &[f32], cell_km: f64, wrap: bool) -> Vec<u8> {
        let mut class = vec![0u8; N * N];
        class[32 * N + 33] = 2;
        bar_craters(&mut class, v, soil, &vec![1.0; N * N], 0.0, N, N, cell_km, wrap);
        class
    }

    /// Protects: a living volcano, dormant ones too, bars its crater and 4 km round the rim (7 km from this vent), whatever the soil; past that its
    /// slopes are open; and the crater lake is still a lake. MUTATIONS: `CRATER_KEEP_OUT_KM` 4.0 as 2.0; `!= Activity::Extinct` as `==
    /// Activity::Active`.
    #[test]
    fn a_living_crater_and_its_edge_are_barred_and_the_slopes_are_not() {
        for years in [10.0, 400_000.0] {
            let c = barred(&[volcano(32.0, years)], &vec![1.0; N * N], 1.0, false);
            assert_eq!([32, 35, 39].map(|x| c[32 * N + x]), [3, 3, 3], "{years} years: the vent, the rim and 4 km past it");
            assert_eq!([40, 45, 52].map(|x| c[32 * N + x]), [0; 3], "{years} years: the slopes");
            assert_eq!(c[32 * N + 33], 2, "the crater lake");
        }
    }

    /// Protects: on a cone narrower than the zone the lower half of the slopes stays open. At 0.1 km a cell this volcano is 2 km in radius, rim at
    /// 0.3 km, so the zone ends 1.15 km out. MUTATION: drop the `.min(...)`.
    #[test]
    fn a_small_cone_keeps_its_lower_slopes() {
        let c = barred(&[volcano(32.0, 10.0)], &vec![1.0; N * N], 0.1, false);
        assert_eq!([43, 44, 50].map(|x| c[32 * N + x]), [3, 0, 0]);
    }

    /// Protects: the owner's words, that a dead volcano's crater may hold a town where it is fertile. Half the land has soil 0.6 and half 0.2, so the middle
    /// one is 0.6: the crater's good half is open, its poor half is not, and nothing outside the rim is barred.
    /// MUTATIONS: `living ||` as `true ||`; as `false &&`.
    #[test]
    fn a_dead_crater_is_open_where_its_soil_is_good() {
        let soil: Vec<f32> = (0..N * N).map(|i| if i % N < 32 { 0.6 } else { 0.2 }).collect();
        let c = barred(&[volcano(32.0, 600_000.0)], &soil, 1.0, false);
        assert_eq!([30, 31].map(|x| c[32 * N + x]), [0, 0], "good soil inside the crater");
        assert_eq!([32, 34, 35].map(|x| c[32 * N + x]), [3; 3], "poor soil inside the crater");
        assert_eq!(c[32 * N + 36], 0, "poor soil past the rim");
    }

    /// Protects: on a planet the zone goes on over the date line, on a region it stops at the edge. MUTATION: `if wrap` as `if false`.
    #[test]
    fn a_zone_goes_on_over_the_date_line() {
        let soil = vec![1.0; N * N];
        let (planet, region) = (barred(&[volcano(1.0, 10.0)], &soil, 1.0, true), barred(&[volcano(1.0, 10.0)], &soil, 1.0, false));
        assert_eq!((planet[32 * N + 60], region[32 * N + 60]), (3, 0));
        assert_eq!((planet[32 * N + 3], region[32 * N + 3]), (3, 3));
    }

    /// Protects: what stands nowhere bars nothing: a scoria cone on cells over 2 km (Ruling IU item 4), and a flood basalt.
    /// MUTATION: drop the first `continue`.
    #[test]
    fn a_cone_that_was_never_stamped_bars_nothing() {
        for (kind, cell_km) in [(EdificeKind::Cinder, 2.5), (EdificeKind::FloodBasalt, 1.0)] {
            let v = PlacedEdifice { kind: Some(kind), crater: None, ..volcano(32.0, 10.0) };
            assert!(!barred(&[v], &vec![1.0; N * N], cell_km, false).contains(&SITE_BARRED), "{kind:?}");
        }
    }
}
