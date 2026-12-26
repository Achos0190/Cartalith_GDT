//! **The country outside the belts wears by its rock** (`WorldParams::relief_reads_rock`; `REFACTOR_PLAN.md` C-4, Q-9; owner Ruling LC item 7).
//!
//! # What
//!
//! [`wear`] takes the hills of all land outside a drawn belt's zones down towards the low ground beside them, each cell at the rate of
//! the rock it shows, and lets the land rise again under what its district lost. Beside a belt and the sea both fade out, so no wall stands along the edge.
//!
//! # Why
//!
//! The noise that shapes this land reads no rock, so granite and shale had the same hills, and on regional maps the hard ground was the
//! gentler (`docs/evidence/refactor-r1.5-c4-2026-12-23/README.md`, section 2). The Earth wears a country in proportion to its relief (Ahnert 1970,
//! a search's summary: mean denudation of a river basin is directly proportional to its mean relief), and soft rock faster. So hills fade at a rate
//! set by the rock: shale becomes low ground, hard rock keeps the hills it has, and where the two meet the hard side is left standing.
//! Nothing is drawn: hard rock with no relief gets none, so an old shield stays as flat as it was.
//!
//! Stream power in this place was built first and failed: in the time the engine gives it, rivers deepen in soft rock faster than the
//! slopes beside them fall, so shale came out the steeper (the same README, section 3).
//!
//! # Must never
//!
//! Move a sea cell or a zone's cell, or turn land into sea; add relief by the rock's name; read a random number, or a map's
//! width in cells but where a kilometre is finer than the grid ([`NEAR_CELLS`]); run on the parity path (the switch is off there, and it needs
//! a drawn causal belt's rock).

use rayon::prelude::*;

use crate::belt::dissect::{fall, FADE_KM};
use crate::geology::{beds::Erosion, m_to_norm};
use cartalith_jsmath::js_exp;

/// How far the country has worn: the exponent of a hill of rock with the belts' mean erodibility (`beds::KAPPA_REF`, a sandstone). A hill keeps `e^(-WEAR f)`
/// of its height over the low ground beside it, `f` the rock's erodibility over that mean. **Fitted**, see the README's section 4: with the
/// switches of `params::defaults`, the strongest that keeps the land's middle height within 2 % at 2 048 cells.
pub const WEAR: f64 = 0.2;
/// How far the low ground a hill wears down to may lie, km: Ahnert's relief is measured over squares of 20 km (from memory, not looked up), so 10 to each side.
pub const NEAR_KM: f64 = 10.0;
/// The same in cells at least, where the grid is coarser than that (a planet's cells are 20 km): judgement, the least there is. With 3 a
/// planet's hills wore towards ground 120 km off, whole uplands by hundreds of metres.
pub const NEAR_CELLS: f64 = 1.0;
/// How far from a belt or the sea the wear and the rise reach their full measure, in cells at least: [`FADE_KM`] is under one cell of a planet. Judgement,
/// the fewest that make a slope and not a step.
pub const FADE_CELLS: f64 = 3.0;
/// The share of its district's loss the land rises again by: the crust's density over the mantle's, 2.7 / 3.3 = 0.82 (textbook densities, not looked up); the reference's
/// `isostatic_rebound` takes 0.8 as well.
pub const REBOUND: f64 = 0.8;
/// How wide that district is, km: judgement. The plate is stiff: it answers a load some hundred km wide and carries a narrower one, so the rise is a swell, never a
/// district's own shape. (The first form spread it over 100 km, which on a planet's 20 to 40 km cells is two to five of them: low ground between hills rose by up to 340 m.)
pub const REBOUND_KM: f64 = 200.0;
/// Steps in which the wear is taken, so that a hill worn through one bed goes on at the rate of the next: judgement.
const ROUNDS: usize = 4;

/// The map and its scale, for [`wear`].
pub struct Country<'a> {
    pub gw: usize,
    pub gh: usize,
    pub world: bool,
    pub cell_km: f64,
    /// The sea level, field units, and the height of the field's 1, metres.
    pub sea: f64,
    pub peak_m: f64,
    /// The belt's zones; only `zone::NONE` wears here.
    pub zone: &'a [u8],
    /// Metres over the sea under which no land is worn (`OrogenTuning::floor_m`).
    pub floor_m: f64,
}

/// The lowest of `src` within `r` cells along each row, by van Herk's two running minima. Past the edge there is nothing, or the row's other end with `wrap`.
fn low_rows(src: &[f32], w: usize, r: usize, wrap: bool) -> Vec<f32> {
    let (k, m) = (2 * r + 1, w + 2 * r);
    let mut out = vec![0f32; src.len()];
    out.par_chunks_mut(w).zip(src.par_chunks(w)).for_each(|(o, row)| {
        let at = |i: usize| match i.checked_sub(r) {
            Some(x) if x < w => row[x],
            _ if wrap => row[(i + (r / w + 1) * w - r) % w],
            _ => f32::INFINITY,
        };
        let mut fore: Vec<f32> = (0..m).map(at).collect();
        let mut back = fore.clone();
        for i in 1..m {
            if i % k != 0 {
                fore[i] = fore[i].min(fore[i - 1]);
            }
            let j = m - 1 - i;
            if (j + 1) % k != 0 {
                back[j] = back[j].min(back[j + 1]);
            }
        }
        for (x, v) in o.iter_mut().enumerate() {
            *v = back[x].min(fore[x + 2 * r]);
        }
    });
    out
}

/// `src`, `w` wide, with its rows as columns.
fn turned(src: &[f32], w: usize) -> Vec<f32> {
    let h = src.len() / w;
    let mut out = vec![0f32; src.len()];
    out.par_chunks_mut(h).enumerate().for_each(|(x, col)| col.iter_mut().enumerate().for_each(|(y, v)| *v = src[y * w + x]));
    out
}

/// The low ground beside each cell: the lowest land within [`NEAR_KM`], the sea at sea level, smoothed over as far.
fn low_ground(field: &[f32], c: &Country) -> Vec<f32> {
    let near = (NEAR_KM / c.cell_km).max(NEAR_CELLS);
    let dry: Vec<f32> = field.par_iter().map(|&v| v.max(c.sea as f32)).collect();
    let r = near.round() as usize;
    let low = turned(&low_rows(&turned(&low_rows(&dry, c.gw, r, c.world), c.gw), c.gh, r, false), c.gh);
    crate::gauss_blur(&low, near, c.gw, c.gh, c.world)
}

/// **Wears the country** (module doc). `cut` is what the belt's own erosion cut so far, field units; the wear is added to it, so the bed the map shows
/// is the one it reached. The rise is not: the beds rise with the land, by [`REBOUND`] of what their district lost, a smooth swell [`REBOUND_KM`] wide shared by the country alone.
///
/// **Towards a belt and the sea both fade to nothing over one distance**, so the belt and the coast stand as they did and the country meets them (the first form faded the rise alone
/// and left a wall of 33 to 44 m along the belts: `refactor-r1.5-c4-verify-2026-12-24`, fault 1).
pub fn wear(field: &mut [f32], cut: &mut [f32], rock: &Erosion, c: &Country) {
    let open: Vec<u32> = (0..field.len()).filter(|&i| f64::from(field[i]) >= c.sea && c.zone[i] == crate::belt::zone::NONE).map(|i| i as u32).collect();
    if open.is_empty() {
        return;
    }
    let low = low_ground(field, c);
    let floor = c.sea + m_to_norm(c.floor_m, c.sea, c.peak_m);
    let reach = FADE_KM.max(FADE_CELLS * c.cell_km);
    let edge = fall(c.gw, c.gh, c.world, c.cell_km, reach, |i| c.zone[i] != crate::belt::zone::NONE || f64::from(field[i]) < c.sea);
    let mut gone: Vec<f64> = cut.iter().map(|&v| f64::from(v)).collect();
    let mut lost = vec![0f32; field.len()];
    let (mut f, mut ln_f) = (vec![0.0; field.len()], vec![0.0; field.len()]);
    for _ in 0..ROUNDS {
        rock.factors(&gone, &open, &mut f, &mut ln_f);
        for &i in &open {
            let i = i as usize;
            let h = f64::from(field[i]);
            let base = f64::from(low[i]).max(floor);
            let d = (h - base).max(0.0) * (1.0 - js_exp(-WEAR * (1.0 - edge[i]) * f[i] / ROUNDS as f64));
            field[i] = (h - d) as f32;
            lost[i] += d as f32;
            gone[i] += d;
        }
    }
    // The blur repeats a map's outermost cells past its edge, a hundred times over on a small map: they stay empty here, so nothing lies beyond.
    let rim = |i: usize| (i % c.gw).is_multiple_of(c.gw - 1) && !c.world || (i / c.gw).is_multiple_of(c.gh - 1);
    let (mut country, mut load) = (vec![0f32; field.len()], vec![0f32; field.len()]);
    open.iter().map(|&i| i as usize).filter(|&i| !rim(i)).for_each(|i| (country[i], load[i]) = (1.0, lost[i]));
    let spread = |v: &[f32]| crate::gauss_blur(v, REBOUND_KM / c.cell_km, c.gw, c.gh, c.world);
    let (loss, share) = (spread(&load), spread(&country));
    let swell = |i: usize| f64::from(loss[i]) / f64::from(share[i]).max(1e-6) * (1.0 - edge[i]);
    // The fade takes some of the swell away; what it takes rises further inland, so that the whole country gets its share and no more.
    let (worn, risen) = open.iter().fold((0.0, 0.0), |(w, r), &i| (w + f64::from(lost[i as usize]), r + swell(i as usize)));
    if risen > 0.0 {
        for &i in &open {
            field[i as usize] += (REBOUND * worn / risen * swell(i as usize)) as f32;
        }
    }
    cut.iter_mut().zip(&lost).for_each(|(c, &l)| *c += l);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::belt::zone;
    use crate::geology::beds::{BedsInputs, BeltBeds};
    use crate::geology::{Construction, GeologyColumn, Rock, NO_LAYER};
    use crate::planet_window::PlanetFrame;

    const SEA: f64 = 0.4;
    /// Metres a field unit, for a peak of 6 000 m.
    const MPU: f64 = 10_000.0;

    /// The worn field (and its cut) of a map whose cells show `rock(i)`: the top rock, and the rock under it with the metres down to it.
    fn worn((gw, gh): (usize, usize), cell_km: f64, world: bool, field: &[f32], zones: &[u8], rock: &dyn Fn(usize) -> (Rock, Option<(Rock, f64)>)) -> (Vec<f32>, Vec<f32>) {
        let n = gw * gh;
        let (none, quiet) = (vec![zone::NONE; n], vec![0f32; n]);
        let mut beds = BeltBeds::new(&BedsInputs {
            gw,
            gh,
            world,
            frame: PlanetFrame { x0_km: 0.0, y0_km: 0.0, cell_km },
            seed: 1,
            zone: &none,
            env_m: &quiet,
            land: &vec![true; n],
            lens_share: &quiet,
            fill_m: &quiet,
            sheet_ground: &vec![false; n],
            prism: &vec![false; n],
        });
        let r: Vec<_> = (0..n).map(rock).collect();
        beds.set_stage6(
            &GeologyColumn {
                rock_top: r.iter().map(|r| r.0 as u8).collect(),
                rock_sub: r.iter().map(|r| r.1.map_or(NO_LAYER, |s| s.0 as u8)).collect(),
                contact: r.iter().zip(field).map(|(r, &h)| r.1.map_or(f32::NAN, |s| (f64::from(h) - s.1 / MPU) as f32)).collect(),
                regolith: quiet.clone(),
                volcanic_setting: vec![0; n],
                construction: Construction::Off,
                painted: None,
            },
            field,
            MPU,
        );
        let (mut f, mut cut) = (field.to_vec(), quiet);
        wear(&mut f, &mut cut, &beds.erosion(zones, MPU).unwrap(), &Country { gw, gh, world, cell_km, sea: SEA, peak_m: 6000.0, zone: zones, floor_m: 10.0 });
        (f, cut)
    }

    /// Hills 200 m high and `period` cells apart on ground of 500 m.
    fn hills(gw: usize, gh: usize, period: usize) -> Vec<f32> {
        (0..gw * gh).map(|i| (SEA + (500.0 + if (i % gw / (period / 2) + i / gw / (period / 2)).is_multiple_of(2) { 200.0 } else { 0.0 }) / MPU) as f32).collect()
    }
    /// Highest less lowest over the columns `x`, rows 20 to 40, metres.
    fn relief(f: &[f32], gw: usize, x: std::ops::Range<usize>) -> f64 {
        let v = (20..40).flat_map(|y| x.clone().map(move |x| y * gw + x)).map(|i| f64::from(f[i])).fold((9.0, 0.0), |a: (f64, f64), h| (a.0.min(h), a.1.max(h)));
        (v.1 - v.0) * MPU
    }

    /// Protects: what the step is for. The same hills over granite and over shale: a hill keeps `e^(-0.2 f)` of its height, `f` the rock's erodibility over 0.8
    /// (granite 0.30, shale 2.5), so 186 of 200 m on granite and 107 on shale, whose ground ends the lower (within 8 m: the rise leans a little across the
    /// map). A bed is worn at its own rate only as far as it goes: 20 m
    /// of shale over granite keep more than shale alone and less than granite. The district gets back four fifths of what it lost.
    #[test]
    fn hills_fade_by_their_rock() {
        let (gw, gh) = (120, 60);
        let before = hills(gw, gh, 8);
        let zones = vec![zone::NONE; gw * gh];
        let (f, cut) = worn((gw, gh), 2.0, false, &before, &zones, &|i| if i % gw < 60 { (Rock::Granite, None) } else { (Rock::Shale, None) });
        let (hard, soft) = (relief(&f, gw, 20..40), relief(&f, gw, 80..100));
        assert!((hard - 186.0).abs() < 8.0 && (soft - 107.0).abs() < 8.0, "granite kept {hard:.0} m, shale {soft:.0}");
        let mean = |x: std::ops::Range<usize>| (20..40).flat_map(|y| x.clone().map(move |x| y * gw + x)).map(|i| f64::from(f[i]) * MPU).sum::<f64>() / 400.0;
        assert!(mean(36..56) - mean(64..84) > 25.0, "the hard side stands over the soft one: {:.0} m", mean(36..56) - mean(64..84));
        let sum = |v: &[f32]| v.iter().map(|&h| f64::from(h) * MPU).sum::<f64>() / v.len() as f64;
        assert!(cut.iter().all(|&c| c >= 0.0) && sum(&cut) > 25.0, "the wear is told: {:.0} m", sum(&cut));
        let back = 1.0 - (sum(&before) - sum(&f)) / sum(&cut);
        assert!((back - 0.8).abs() < 0.01, "{back:.2} of the loss comes back");
        let (thin, _) = worn((gw, gh), 2.0, false, &before, &zones, &|_| (Rock::Shale, Some((Rock::Granite, 20.0))));
        let thin = relief(&thin, gw, 20..40);
        assert!(soft + 40.0 < thin && thin < hard - 5.0, "20 m of shale on granite: {thin:.0} m");
    }

    /// Protects: what must never move. Flat ground of any rock (an old shield gets no relief from its name), the sea, a belt's cells; and land stays land, though it is low.
    #[test]
    fn flat_ground_the_sea_and_the_belts_stand() {
        let (gw, gh) = (120, 60);
        let flat = vec![(SEA + 0.03) as f32; gw * gh];
        let (f, _) = worn((gw, gh), 2.0, false, &flat, &vec![zone::NONE; gw * gh], &|i| if i % 7 < 3 { (Rock::Gneiss, None) } else { (Rock::Shale, None) });
        assert!(f.iter().zip(&flat).all(|(a, b)| (a - b).abs() < 1e-6), "flat ground moved");
        // Nor does a plateau wear towards low ground 30 km off: only what lies within 10 km counts.
        let step: Vec<f32> = (0..gw * gh).map(|i| (SEA + if i % gw < 60 { 0.03 } else { 0.05 }) as f32).collect();
        let (_, cut) = worn((gw, gh), 2.0, false, &step, &vec![zone::NONE; gw * gh], &|_| (Rock::Shale, None));
        assert!(cut[30 * gw + 60] * MPU as f32 > 20.0 && (75..gw).all(|x| cut[30 * gw + x] == 0.0), "the plateau's edge wears, its middle stands");
        // The sea west, a belt east, low hills between.
        let before: Vec<f32> = hills(gw, gh, 8).iter().enumerate().map(|(i, &h)| if i % gw < 30 { (SEA - 0.02) as f32 } else { h - 0.049 }).collect();
        let zones: Vec<u8> = (0..gw * gh).map(|i| if i % gw >= 90 { zone::FOLD_BELT } else { zone::NONE }).collect();
        let (f, cut) = worn((gw, gh), 2.0, false, &before, &zones, &|_| (Rock::Shale, None));
        for i in 0..gw * gh {
            if !(30..90).contains(&(i % gw)) {
                assert!(f[i].to_bits() == before[i].to_bits() && cut[i] == 0.0, "cell {i} of the sea or the belt moved");
            } else {
                assert!(f64::from(f[i]) >= SEA + 9.9 / MPU, "land at {i} sank to {:.1} m", (f64::from(f[i]) - SEA) * MPU);
            }
        }
        assert!((30..90).any(|x| f[30 * gw + x] != before[30 * gw + x]), "premise: the country wore");
        // The district's loss comes back to the country alone, and none of it beside the sea or the belt, or either would end at a wall.
        let kept = |x: std::ops::Range<usize>| (16..44).flat_map(|y| x.clone().map(move |x| y * gw + x)).map(|i| f64::from(f[i] - before[i]) * MPU).sum::<f64>() / (28 * x.len()) as f64;
        assert!((-25.0..-5.0).contains(&kept(52..68)), "the middle of the country ends {:.0} m off", kept(52..68));
        let most = |x: usize, sign: f32| (0..gh).map(|y| f64::from(sign * (f[y * gw + x] - before[y * gw + x])) * MPU).fold(f64::MIN, f64::max);
        assert!(most(30, 1.0) < 5.0, "a coast lifted by {:.0} m", most(30, 1.0));
        // The check's fault 1: beside the belt neither hills worn off nor ground lifted, further off both.
        assert!(most(89, 1.0) < 5.0 && most(89, -1.0) < 8.0 && most(75, -1.0) > 40.0, "beside the belt {:.0} up and {:.0} down, 30 km off {:.0} down", most(89, 1.0), most(89, -1.0), most(75, -1.0));
        let (was, is, cut) = [&before, &f, &cut].map(|v| v.iter().map(|&h| f64::from(h)).sum::<f64>()).into();
        assert!(((was - is) / cut - 0.2).abs() < 0.01, "{:.2} of the loss stays away, though the rise fades at both edges", (was - is) / cut);
        // A deep sea is no lower ground than a shallow one, for hills on a high coast.
        let coast = |sea: f64| -> Vec<f32> { hills(gw, gh, 8).iter().enumerate().map(|(i, &h)| if i % gw < 30 { sea as f32 } else { h }).collect() };
        let [f, g] = [SEA - 0.02, 0.05].map(|sea| worn((gw, gh), 2.0, false, &coast(sea), &zones, &|_| (Rock::Shale, None)).0);
        assert!((0..gw * gh).filter(|i| i % gw >= 30).all(|i| f[i].to_bits() == g[i].to_bits()), "the sea floor's depth reached the land");
        // A map far narrower than the swell rises as one block, wherever on it the hills stood.
        let small: Vec<f32> = (0..gw * gh).map(|i| (SEA + if i % gw < 8 && i / gw % 8 < 4 { 0.07 } else { 0.05 }) as f32).collect();
        let (f, _) = worn((gw, gh), 0.2, false, &small, &vec![zone::NONE; gw * gh], &|i| if i % gw < 60 { (Rock::Shale, None) } else { (Rock::Granite, None) });
        let up = |x: usize| f64::from(f[30 * gw + x] - small[30 * gw + x]) * MPU;
        assert!(up(75) > 0.5 && up(75) < 1.3 * up(115), "the rise leans over the map: {:.1} and {:.1} m", up(75), up(115));
    }

    /// Protects: no grid marks and no date line. A map turned on its side wears as the map turned after; a planet rolled by a third wears as the planet rolled after
    /// (to 5 cm: the running sums start elsewhere).
    #[test]
    fn neither_the_grid_nor_the_date_line_shows() {
        let (gw, gh) = (90, 60);
        let noise = |x: usize, y: usize| (SEA + 0.03 + 0.03 * crate::foreland::planet_noise(x as f64, y as f64, 9.0, 5, 3)) as f32;
        let kind = |x: usize, y: usize| (if crate::foreland::planet_noise(x as f64, y as f64, 25.0, 6, 3) > 0.5 { Rock::Shale } else { Rock::Granite }, None);
        let zones = vec![zone::NONE; gw * gh];
        let same = |a: &[f32], b: &[f32], what: &str| {
            let worst = a.iter().zip(b).map(|(a, b)| f64::from((a - b).abs()) * MPU).fold(0.0, f64::max);
            assert!(worst < 0.05, "{what}: {worst} m apart");
        };
        let map: Vec<f32> = (0..gw * gh).map(|i| noise(i % gw, i / gw)).collect();
        let (f, _) = worn((gw, gh), 4.0, false, &map, &zones, &|i| kind(i % gw, i / gw));
        let (g, _) = worn((gh, gw), 4.0, false, &turned(&map, gw), &zones, &|i| kind(i / gh, i % gh));
        same(&turned(&f, gw), &g, "the turned map");
        let roll = |v: &[f32]| -> Vec<f32> { (0..gw * gh).map(|i| v[i / gw * gw + (i % gw + 30) % gw]).collect() };
        let (f, _) = worn((gw, gh), 4.0, true, &map, &zones, &|i| kind(i % gw, i / gw));
        let (g, _) = worn((gw, gh), 4.0, true, &roll(&map), &zones, &|i| kind((i % gw + 30) % gw, i / gw));
        same(&roll(&f), &g, "the rolled planet");
    }

    /// Protects: on a planet's coarse cells the low ground beside a hill is the next cell's, not ground further off ([`NEAR_CELLS`]; the second check of 2026-12-26 found no test
    /// for it, and 3 cells there moved whole planets by up to 716 m). A plateau of shale on 40 km cells wears at its edge; four cells in, 160 km off the low ground, nothing does
    /// (one cell for the search and three for its smoothing). It calls the rule itself, so the switch plays no part.
    #[test]
    fn a_planets_low_ground_is_the_next_cell() {
        let (gw, gh) = (120, 60);
        let step: Vec<f32> = (0..gw * gh).map(|i| (SEA + if i % gw < 60 { 0.03 } else { 0.05 }) as f32).collect();
        let (_, cut) = worn((gw, gh), 40.0, false, &step, &vec![zone::NONE; gw * gh], &|_| (Rock::Shale, None));
        let at = |x: usize| f64::from(cut[30 * gw + x]) * MPU;
        assert!(at(60) > 20.0, "the edge wears by {:.1} m", at(60));
        let inner = (64..gw).map(at).fold(0.0, f64::max);
        assert!(inner < 0.1, "160 km inside the plateau {inner:.1} m went");
    }

    /// Protects: on a planet's coarse cells the wear still fades towards a belt and the sea over some cells ([`FADE_CELLS`]; [`FADE_KM`] alone is under one cell there, and without the
    /// cells planets moved by up to 260 m, a wall along the edge). The same hills of shale on 40 km cells lose beside a belt or the sea under half of what they lose eight cells off,
    /// but do lose something. It calls the rule itself, so the switch plays no part.
    #[test]
    fn a_planets_wear_fades_over_cells() {
        let (gw, gh) = (120, 60);
        // On ground of 20 m, so that the sea is hardly lower ground than the valleys.
        let before: Vec<f32> = hills(gw, gh, 4).iter().enumerate().map(|(i, &h)| if i % gw < 30 { (SEA - 0.02) as f32 } else { h - 0.048 }).collect();
        let zones: Vec<u8> = (0..gw * gh).map(|i| if i % gw >= 90 { zone::FOLD_BELT } else { zone::NONE }).collect();
        let (_, cut) = worn((gw, gh), 40.0, false, &before, &zones, &|_| (Rock::Shale, None));
        let most = |x: usize| (20..40).map(|y| f64::from(cut[y * gw + x]) * MPU).fold(0.0, f64::max);
        for (edge, inland, what) in [(89, 81, "the belt"), (30, 38, "the sea")] {
            let share = most(edge) / most(inland);
            assert!((0.1..0.5).contains(&share), "beside {what} the hills lose {share:.2} times what they lose inland ({:.0} m)", most(inland));
        }
    }

    /// The rise of the land, metres, in the mean over the rows 20 to 40 of column `x`: the ground after, less the ground before, less what was cut.
    fn risen(before: &[f32], f: &[f32], cut: &[f32], gw: usize, x: usize) -> f64 {
        (20..40).map(|y| y * gw + x).map(|i| (f64::from(f[i]) - f64::from(before[i]) + f64::from(cut[i])) * MPU).sum::<f64>() / 20.0
    }

    /// Protects: how wide the rise is ([`REBOUND_KM`]; 100 km moved planets by up to 147 m and no test saw it). Hills of shale over the first 1 000 km of a flat map: the land rises half as
    /// much at their edge as in their middle, and 130 km past it still a sixth, the share of a bell curve past its standard deviation. That is the curve `gauss_blur` makes of 200 km (three
    /// boxes of 27 cells: 135 km); of 100 km there would be a fiftieth. It calls the rule itself, so the switch plays no part.
    #[test]
    fn the_rise_is_a_wide_swell() {
        let (gw, gh) = (240, 60);
        let before: Vec<f32> = hills(gw, gh, 4).iter().enumerate().map(|(i, &h)| if i % gw < 100 { h } else { (SEA + 0.05) as f32 }).collect();
        let (f, cut) = worn((gw, gh), 10.0, false, &before, &vec![zone::NONE; gw * gh], &|_| (Rock::Shale, None));
        let up = |x: usize| risen(&before, &f, &cut, gw, x) / risen(&before, &f, &cut, gw, 50);
        assert!((up(100) - 0.5).abs() < 0.05 && (0.12..0.20).contains(&up(113)), "at the hills' edge {:.2} of the rise, 130 km past it {:.2}", up(100), up(113));
    }

    /// Protects: the rise belongs to the country alone. Cells of a belt or the sea neither wear nor rise (the fade is nothing there, so no other test sees them counted in), but counted as
    /// country they would take a share of the rise from the land beside them: up to 58 m on whole worlds for belts, 42 for the sea. Even hills of shale 100 km from a wide belt or a wide
    /// sea rise as those in the middle of the country do. It calls the rule itself, so the switch plays no part.
    #[test]
    fn a_belt_or_the_sea_takes_no_share_of_the_rise() {
        let (gw, gh) = (240, 60);
        for sea in [false, true] {
            let before: Vec<f32> = hills(gw, gh, 4).iter().enumerate().map(|(i, &h)| if sea && i % gw >= 120 { (SEA - 0.02) as f32 } else { h }).collect();
            let zones: Vec<u8> = (0..gw * gh).map(|i| if !sea && i % gw >= 120 { zone::FOLD_BELT } else { zone::NONE }).collect();
            let (f, cut) = worn((gw, gh), 10.0, false, &before, &zones, &|_| (Rock::Shale, None));
            let share = risen(&before, &f, &cut, gw, 110) / risen(&before, &f, &cut, gw, 60);
            assert!((share - 1.0).abs() < 0.15, "100 km from {} the land rises {share:.2} times as much as inland", if sea { "the sea" } else { "the belt" });
        }
    }

    /// Protects: the sliding minimum against the plain one, at windows wider than the row too, with and without the other end of the row.
    #[test]
    fn the_running_minimum_is_the_plain_one() {
        let (w, src): (usize, Vec<f32>) = (11, (0..33).map(|i| ((i * 37 + 11) % 29) as f32).collect());
        for r in [0usize, 1, 3, 10, 25] {
            for wrap in [false, true] {
                let got = low_rows(&src, w, r, wrap);
                for (i, g) in got.iter().enumerate() {
                    let near = (0..=2 * r).filter_map(|k| {
                        let x = (i % w) as i64 + k as i64 - r as i64;
                        if wrap { Some(x.rem_euclid(w as i64)) } else { (0..w as i64).contains(&x).then_some(x) }
                    });
                    let want = near.map(|x| src[i / w * w + x as usize]).fold(f32::INFINITY, f32::min);
                    assert_eq!(*g, want, "cell {i}, {r} cells, wrap {wrap}");
                }
            }
        }
    }
}
