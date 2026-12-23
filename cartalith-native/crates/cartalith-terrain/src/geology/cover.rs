//! **The sedimentary cover of the continents** (R1.5 C-10; owner Ruling LC item 43): the beds that lie on the old basement
//! everywhere inside a continent but on its shields, and how deep into them the land has been worn.
//!
//! # What
//!
//! 1. [`lay`]: before any relief is built, each cell gets its cover: how thick it was laid ([`Cover::thick_m`]) and of what
//!    ([`Cover::beds`]). Three beds in one order, from the basement up: a **sandstone** at the base, the **middle** bed
//!    (limestone where the sea was warm and clear, else shale) and the **upper** bed (limestone, sandstone or shale). Thickness
//!    follows basins and arches some 1 000 km apart and thins to nothing at a shield.
//! 2. [`Cover::set_depth`]: how deep below the top of that cover the ground lies. The engine has no erosion for the hundreds of
//!    millions of years before its own, so the part of it that took the cover off is a rule here ([`Cover::worn_m`]). It asks
//!    how high the ground stands over the level the last sea reached, **and whether there was time**: young high ground near a
//!    plate margin keeps most of its beds (the Colorado Plateau), old high ground inside a continent has lost them, and a
//!    basement-cored arch is worn like the Black Hills. What the belt's own erosion cut is added by its caller.
//! 3. [`Cover::rock_at`]: the bed at a depth, the one below it, and how far down their boundary is. `build_geology` stores those
//!    two (the column has two beds), and the belt's erosion reads the same.
//!
//! # Why
//!
//! `build_geology` started every continental cell as granite and laid cover only in ground 30 m below a wide average, sea floor
//! included, with widths in cells: planets had 47 to 80 % granite where the Earth has 7 % plutonic rock
//! (`docs/evidence/refactor-r1.5-c8-verify-2026-12-23/README.md`, section 2). Here cover is the rule and bare basement the
//! exception, nothing is compared with an average, and every width is in kilometres of the planet.
//!
//! # Must never
//!
//! Read a grid index, a map's width or its resolution for a value (a region cut from a planet must show the planet's rock);
//! touch a drawn belt's own beds ([`super::beds`]) or its core; draw a random number (every noise is planet km and the seed); run
//! on the parity path (`WorldParams::geology_cover` is off there).
//!
//! # Sources
//!
//! `docs/evidence/refactor-r1.5-c10-2026-12-23/README.md`, section 1, says which were read in full, which only in a search's
//! summary, and which values are judgements. Each constant below repeats it.

use rayon::prelude::*;

use super::Rock;
use crate::belt::zone;
use crate::foreland::{planet_noise, warp_km};
use crate::planet_window::PlanetFrame;
use crate::Plate;
use cartalith_jsmath::{js_exp, js_log, smoothstep};

/// Spacing of the lattice the basins and arches are drawn on, km. Allen and Armitage, "Cratonic basins" (read): their centres
/// lie "about 10^3 km apart"; two highs of value noise are two lattice steps apart.
pub const BASIN_LATTICE_KM: f64 = 500.0;
/// A smaller swell on the basins, km, and its share: judgement, so that a map a few hundred km wide shows a dome or a trough
/// (the Ozark, Nashville and Cincinnati highs are some 200 to 400 km across).
pub const SWELL_LATTICE_KM: f64 = 170.0;
/// See [`SWELL_LATTICE_KM`].
pub const SWELL_SHARE: f64 = 0.25;
/// The cover on an arch and in the middle of a basin, km. Allen and Armitage (read): the Transcontinental Arch took "ca. 1 km",
/// basins "typically less than ca. 5 km".
pub const COVER_KM: (f64, f64) = (1.0, 5.0);
/// The basin noise's values taken as an arch's crest and a basin's middle: judgement, its 5th and 95th percentile
/// (`noise_percentiles` measures them).
pub const BASIN_NOISE: (f64, f64) = (0.23, 0.77);

/// Spacing of the lattice the shields are drawn on, km: judgement. The Canadian Shield is some 8 million km2 (search summary),
/// so 3 000 km across, the Guiana and Baltic ones under 1 500.
pub const SHIELD_LATTICE_KM: f64 = 2200.0;
/// The shield outlines' own bays and outliers, km, and their share: judgement.
pub const SHIELD_BAY_KM: f64 = 550.0;
/// See [`SHIELD_BAY_KM`].
pub const SHIELD_BAY_SHARE: f64 = 0.22;
/// The shield noise above which the basement is bare: **fitted** on six planets (2 048 cells, the new order, `geology_cover`
/// on) so that a third of the stable inside of the continents is bare basement, shields and worn arches together: 35 % of the
/// Precambrian platforms of the Atlantic continents (Goodwin 1986, table 1, read).
pub const SHIELD_AT: f64 = 0.66;
/// How the cover thickens away from a shield's edge, metres a kilometre: from a zero edge to 3 to 5 km over 600 to 1 200 km
/// (Geological Atlas of the Western Canada Sedimentary Basin, chapter 2, opened).
pub const FEATHER_M_PER_KM: f64 = 5.0;

/// Kilometres from a plate margin within which high ground counts as young, and beyond which as old: judgement. The engine has
/// no clock for uplift; the reference reads a crust's age off the same distance (`build_age_field`). Margins push the ground up
/// some hundred km inland (the Laramide arches lie 1 000 to 1 300 km from theirs, the Colorado Plateau 800 to 1 000).
pub const OLD_KM: (f64, f64) = (300.0, 1200.0);
/// How far the inside of a continent is likelier to be shield than the ground beside a margin, in units of the shield noise:
/// judgement, small, because shields do reach margins (Arabia, India).
pub const SHIELD_OLD_PULL: f64 = 0.08;

/// How high the last sea that laid beds on the continents stood over today's, metres: judgement between 170 (85 to 270; Müller
/// et al. 2008, opened at a news page that quotes it) and 240 to 250 (Haq 2014, search summary).
pub const FLOOD_M: f64 = 200.0;
/// Metres worn off for each metre the ground still stands over [`FLOOD_M`], where there was time: the Black Hills lost 2 463 m
/// in their middle (GSA 2013 paper 231796, opened), whose summit stands at some 2 200 m (search summary): 2 463 / 2 000 = 1.2.
/// Read off the middle of the uplift instead (1 640 m) it would be 1.7, which leaves the planets with 38 % crystalline land and not
/// 30 (the Earth: 22).
pub const WORN_PER_M: f64 = 1.2;
/// The share of [`WORN_PER_M`] that young high ground has lost: judgement. The Colorado Plateau had 3 to 4 km of beds (search
/// summary), stands at about 1.9 km and shows basement only at the bottom of its deepest canyon, so it lost well under 3 km;
/// 0.4 gives 0.8.
pub const WORN_YOUNG: f64 = 0.4;
/// What an arch between two basins has lost at its crest besides, metres: judgement. The arches rose while the basins sank (Allen
/// and Armitage, read) and show their old beds at the surface without standing high (Cincinnati, Ozark).
pub const ARCH_M: f64 = 900.0;
/// The basin noise under which an arch starts to have lost beds, and at which it has lost [`ARCH_M`]: judgement.
pub const ARCH_NOISE: (f64, f64) = (0.42, 0.22);
/// Radius of the smoothing the wear is read on, km: judgement. Beds are sheets, so what was worn off a district is one figure and
/// its valleys then cut into them. Wide enough to be more than a cell on a planet 1 024 cells across (39 km).
pub const WEAR_SMOOTH_KM: f64 = 100.0;

/// The three beds' shares of the cover, from the base: the sandstone the first sea spreads, the middle bed of its high stand, the
/// upper bed. Judgement: the first of North America's sequences runs sandstone, shale and carbonate (Allen and Armitage's Sauk
/// and Tippecanoe, read, name the order, not the shares).
pub const BED_SHARE: [f64; 3] = [0.2, 0.4, 0.4];
/// Spacing of the lattice the rock of the middle and upper bed changes on, km: judgement, facies belts are some hundred km wide.
pub const FACIES_LATTICE_KM: f64 = 700.0;
/// Latitude up to which a shelf sea lays limestone, and where it no longer does, degrees: the first is GF-1's
/// (`CARBONATE_LAT_DEG`); low-latitude basins are "commonly dominated by chemical sediments" (Allen and Armitage, read). The
/// second is a judgement: platforms drift poleward after they form (Kiessling 2003, search summary).
pub const CARBONATE_FADE_DEG: (f64, f64) = (super::CARBONATE_LAT_DEG, 62.0);
/// The cover thickness, metres, up to which a place counts as beside a shield, whose sand reaches it: judgement, 300 km at
/// [`FEATHER_M_PER_KM`].
pub const SAND_NEAR_M: f64 = 1500.0;
/// Where a bed is limestone: `warm - SAND_PULL * near + (noise - 0.5)` above this, for the middle and the upper bed. **Fitted**
/// on the six planets to a quarter of the land in limestone (GLiM: 24 % without water and ice).
pub const LIME_AT: (f64, f64) = (0.80, 0.90);
/// See [`LIME_AT`].
pub const SAND_PULL: f64 = 0.5;
/// Where the upper bed is sandstone and not shale: `near * SAND_PULL + noise` above this. **Fitted** so that shale outweighs
/// sandstone at the surface, 50 to 30 (Canadian Encyclopedia, search summary).
pub const SAND_AT: f64 = 0.60;

/// Spacing of the lattice of a shield's own rocks, km: judgement, the provinces of a shield and its great granite bodies are some
/// hundred km across.
pub const BASEMENT_LATTICE_KM: f64 = 300.0;
/// The basement noise above which it is granite, and below which greenstone (schist); gneiss between. **Fitted** to 35 % granite
/// and 15 % schist: plutonic to metamorphic as 7 to 13 on the Earth's land (GLiM, opened at its page).
pub const BASEMENT_AT: (f64, f64) = (0.64, 0.28);

/// How thick a sandstone lies over the granite between a trench and its arc, metres: judgement. No platform's beds lie there. Its low ground is basins and a
/// coast filled with sand from the arc; its high ground is the margin's old crystalline rock, which the belt's erosion was built on (`beds`' G-R14 names the
/// forearc among its fractured crystalline zones), and [`WORN_YOUNG`] lays that bare from about 1 000 m up. With 1 500 m of sandstone over schist the
/// planets' forearcs stood 30 % lower than the belt study drew them.
pub const FOREARC_SAND_M: f64 = 400.0;

/// The noises' salts: arbitrary constants, one per field, so none shares a pattern with another or with the belts'.
const SALT: [i32; 8] = [0x0c0e_0001, 0x0c0e_0002, 0x0c0e_0003, 0x0c0e_0004, 0x0c0e_0005, 0x0c0e_0006, 0x0c0e_0007, 0x0c0e_0008];

/// What [`lay`] reads.
pub struct CoverInputs<'a> {
    pub gw: usize,
    pub gh: usize,
    pub world: bool,
    pub seed: i32,
    /// Where the map lies on the planet.
    pub frame: PlanetFrame,
    /// Latitude per row, degrees: the climate's, so a map's limestone fits the climate it shows.
    pub row_lat_deg: &'a [f64],
    /// The plates in map cells, those beyond the map's edge included, so a region measures its margins as the planet does.
    pub plates: &'a [Plate],
}

/// A map's cover ([`lay`]) and, once [`Cover::set_depth`] ran, how deep the ground lies in it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cover {
    /// How thick the cover was laid, metres; 0 on a shield.
    pub thick_m: Vec<f32>,
    /// What an arch has lost at its crest, metres ([`ARCH_M`]).
    pub arch_m: Vec<f32>,
    /// How old the ground's height is, 0 (young, beside a margin) to 1 ([`OLD_KM`]).
    pub old: Vec<f32>,
    /// The rocks, two bits each: basement (0 gneiss, 1 granite, 2 schist), middle and upper bed (0 shale, 1 sandstone, 2 limestone).
    pub beds: Vec<u8>,
    /// How deep below the cover's top the ground lies, metres; negative on a hill that stands over it. Empty until
    /// [`Cover::set_depth`].
    pub depth_m: Vec<f32>,
}

/// The nearest plate margin's distance at map cell `(x, y)`, in cells: half the plates' tie, exactly, for straight margins. Reads
/// every plate, those off the map too. Infinite with one plate.
fn margin_cells(x: f64, y: f64, gw: usize, world: bool, plates: &[Plate]) -> f64 {
    let to = |p: &Plate| {
        let mut dx = p.x - x;
        if world {
            dx -= (dx / gw as f64).round() * gw as f64;
        }
        (dx, p.y - y)
    };
    let d2 = |v: (f64, f64)| v.0 * v.0 + v.1 * v.1;
    let Some(own) = plates.iter().map(to).min_by(|a, b| d2(*a).total_cmp(&d2(*b))) else { return f64::INFINITY };
    plates
        .iter()
        .map(to)
        .map(|v| (d2(v) - d2(own), d2((v.0 - own.0, v.1 - own.1)).sqrt()))
        .filter(|&(_, apart)| apart > 0.0)
        .map(|(diff, apart)| diff / (2.0 * apart))
        .fold(f64::INFINITY, f64::min)
}

/// **Lays the cover** (module doc, 1) on every cell, sea and ocean floor included (`build_geology` asks only on continental
/// crust). Before the relief, so nothing here knows a height. Pure in planet km, latitude, the plates and the seed.
#[must_use]
pub fn lay(inp: &CoverInputs) -> Cover {
    let n = inp.gw * inp.gh;
    let one = |i: usize| -> (f32, f32, f32, u8) {
        let (x, y) = (i % inp.gw, i / inp.gw);
        let (xk, yk) = inp.frame.km(x, y);
        // The belts' own warp, so that no contact runs straight along a lattice edge.
        let (wx, wy) = warp_km(xk, yk, inp.seed);
        let noise = |lattice: f64, k: usize| planet_noise(xk + wx, yk + wy, lattice, SALT[k], inp.seed);
        let old = smoothstep(OLD_KM.0, OLD_KM.1, margin_cells(x as f64, y as f64, inp.gw, inp.world, inp.plates) * inp.frame.cell_km);

        let basin = (1.0 - SWELL_SHARE) * noise(BASIN_LATTICE_KM, 0) + SWELL_SHARE * noise(SWELL_LATTICE_KM, 1);
        let t = ((basin - BASIN_NOISE.0) / (BASIN_NOISE.1 - BASIN_NOISE.0)).clamp(0.0, 1.0);
        // Evenly in the logarithm: most of a platform is thinly covered, few places deeply.
        let laid = 1000.0 * COVER_KM.0 * js_exp(t * js_log(COVER_KM.1 / COVER_KM.0));

        let shield = (1.0 - SHIELD_BAY_SHARE) * noise(SHIELD_LATTICE_KM, 2) + SHIELD_BAY_SHARE * noise(SHIELD_BAY_KM, 3) - SHIELD_OLD_PULL * (1.0 - old);
        // Two neighbouring lattice points differ by a third on average, so the noise falls by 1 over three lattice steps.
        let feather = FEATHER_M_PER_KM * 3.0 * SHIELD_LATTICE_KM * (SHIELD_AT - shield);
        let thick = laid.min(feather).max(0.0);
        let arch = ARCH_M * (1.0 - smoothstep(ARCH_NOISE.1, ARCH_NOISE.0, basin));

        let warm = 1.0 - smoothstep(CARBONATE_FADE_DEG.0, CARBONATE_FADE_DEG.1, inp.row_lat_deg.get(y).copied().unwrap_or(90.0).abs());
        let near = 1.0 - (feather / SAND_NEAR_M).clamp(0.0, 1.0);
        let clear = warm - SAND_PULL * near;
        let (n_mid, n_up) = (noise(FACIES_LATTICE_KM, 4), noise(FACIES_LATTICE_KM, 5));
        let middle = if clear + n_mid - 0.5 > LIME_AT.0 { 2 } else { 0 };
        let upper = if clear + n_up - 0.5 > LIME_AT.1 {
            2
        } else {
            u8::from(SAND_PULL * near + noise(FACIES_LATTICE_KM, 6) > SAND_AT)
        };
        let b = noise(BASEMENT_LATTICE_KM, 7);
        let basement = if b > BASEMENT_AT.0 { 1 } else { 2 * u8::from(b < BASEMENT_AT.1) };
        (thick as f32, arch as f32, old as f32, basement | middle << 2 | upper << 4)
    };
    let cells: Vec<(f32, f32, f32, u8)> = (0..n).into_par_iter().map(one).collect();
    Cover {
        thick_m: cells.iter().map(|c| c.0).collect(),
        arch_m: cells.iter().map(|c| c.1).collect(),
        old: cells.iter().map(|c| c.2).collect(),
        beds: cells.iter().map(|c| c.3).collect(),
        depth_m: Vec::new(),
    }
}

impl Cover {
    /// What was worn off cell `i` before the engine's own erosion, metres, where the district stands `high_m` over today's sea:
    /// [`WORN_PER_M`] of what stands over [`FLOOD_M`], all of it on old ground and on a basement-cored arch of a belt
    /// (`zone::BASEMENT_ARCHES`: the Black Hills are one), [`WORN_YOUNG`] of it on young ground and on a plateau behind a belt; and
    /// an arch's own loss. Height alone never decides: Ruling LC item 43's brief.
    fn worn_m(&self, i: usize, high_m: f64, z: u8) -> f64 {
        let age = match z {
            zone::BASEMENT_ARCHES => 1.0,
            zone::NONE => f64::from(self.old[i]),
            _ => 0.0,
        };
        WORN_PER_M * (WORN_YOUNG + (1.0 - WORN_YOUNG) * age) * (high_m - FLOOD_M).max(0.0) + f64::from(self.arch_m[i])
    }

    /// **How deep in the cover the ground lies** (module doc, 2), into [`Self::depth_m`]: what was worn off the district, plus how far
    /// this cell lies below the district's height, so that valleys cut into the beds and hills keep younger ones. `field` is the
    /// ground without its volcanoes, `m_per_unit` its metres a unit, `zone` the belt's zones where one was drawn. The sea counts at
    /// sea level: the sea floor lowers nobody's district, and is not cut into the beds itself (it sank).
    ///
    /// Between a trench and its arc (`zone::FOREARC`, `zone::TRENCH`) the margin's own sand replaces the platform's beds ([`FOREARC_SAND_M`]).
    ///
    /// Only the first call counts. A causal belt's stage 4 makes it, on the ground its erosion starts from; S14 asks again on the eroded ground
    /// and must be refused, or what that erosion cut would count twice (it is `CoverRock::cut_m`).
    pub fn set_depth(&mut self, field: &[f32], sea: f64, m_per_unit: f64, cell_km: f64, (gw, gh, world): (usize, usize, bool), zone: Option<&[u8]>) {
        if !self.depth_m.is_empty() {
            return;
        }
        for i in (0..field.len()).filter(|&i| zone.is_some_and(|z| matches!(z[i], zone::FOREARC | zone::TRENCH))) {
            (self.thick_m[i], self.arch_m[i], self.beds[i]) = (FOREARC_SAND_M as f32, 0.0, 1 | 1 << 2 | 1 << 4);
        }
        let dry: Vec<f32> = field.par_iter().map(|&z| ((f64::from(z) - sea).max(0.0) * m_per_unit) as f32).collect();
        let district = crate::gauss_blur(&dry, WEAR_SMOOTH_KM / cell_km, gw, gh, world);
        self.depth_m = (0..field.len())
            .into_par_iter()
            .map(|i| {
                let h = f64::from(district[i]);
                let own = f64::from(dry[i]);
                (self.worn_m(i, h, zone.map_or(zone::NONE, |z| z[i])) + h - own) as f32
            })
            .collect();
    }

    /// The bed at `depth_m` metres below the cover's top at cell `i`, and where there is another rock under it, that rock and how
    /// far below the ground it begins. Neighbouring beds of one rock are one bed; under the cover lies the basement, one rock. A hill
    /// that stands over the cover's top (a depth under 0) is draped by it, no thicker than it was laid; a shield's hills are bare.
    #[must_use]
    pub fn rock_at(&self, i: usize, depth_m: f64) -> (Rock, Option<(Rock, f64)>) {
        const BED: [Rock; 4] = [Rock::Shale, Rock::Sandstone, Rock::Limestone, Rock::Shale];
        let (code, t, depth_m) = (self.beds[i], f64::from(self.thick_m[i]), depth_m.max(0.0));
        let basement = [Rock::Gneiss, Rock::Granite, Rock::Schist, Rock::Gneiss][usize::from(code & 3)];
        // Top down: each bed and its base.
        let beds = [
            (BED[usize::from(code >> 4 & 3)], t * BED_SHARE[2]),
            (BED[usize::from(code >> 2 & 3)], t * (BED_SHARE[2] + BED_SHARE[1])),
            (Rock::Sandstone, t),
        ];
        let Some(k) = beds.iter().position(|b| depth_m < b.1) else { return (basement, None) };
        let rock = beds[k].0;
        match beds[k..].iter().position(|b| b.0 != rock) {
            Some(j) => (rock, Some((beds[k + j].0, beds[k + j - 1].1 - depth_m))),
            None => (rock, Some((basement, t - depth_m))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A map of `gw` x `gh` cells of `cell_km` at planet km `(x0, y0)`, its rows at `lat`, with two plates whose margin runs north-south
    /// at planet km `margin_x`.
    fn map(gw: usize, gh: usize, cell_km: f64, (x0, y0): (f64, f64), margin_x: f64, lat: f64) -> Cover {
        let plate = |km: f64| Plate { x: (km - x0) / cell_km - 0.5, y: gh as f64 / 2.0, vx: 0.0, vy: 0.0, base: 0.8 };
        lay(&CoverInputs {
            gw,
            gh,
            world: false,
            seed: 11,
            frame: PlanetFrame { x0_km: x0, y0_km: y0, cell_km },
            row_lat_deg: &vec![lat; gh],
            plates: &[plate(margin_x - 4000.0), plate(margin_x + 4000.0)],
        })
    }

    /// Protects bars 3 and 4: one planet point has one cover, whatever map shows it and however fine its cells are. The coarse map's cell
    /// centres are the middle cells of a map five times finer, and of a window that starts elsewhere. MUTATIONS: a noise read at `x` instead
    /// of `xk` moves with the window; the margin's distance left in cells (`* inp.frame.cell_km` dropped) changes `old`, and the
    /// shields with it.
    #[test]
    fn one_planet_point_has_one_cover_on_every_map() {
        let coarse = map(60, 40, 50.0, (9_000.0, 7_000.0), 9_700.0, 20.0);
        let fine = map(300, 200, 10.0, (9_000.0, 7_000.0), 9_700.0, 20.0);
        let window = map(100, 100, 10.0, (9_500.0, 7_500.0), 9_700.0, 20.0);
        let near = |a: f32, b: f32, tol: f32| (a - b).abs() <= tol;
        let mut shielded = 0;
        for i in 0..60 * 40 {
            let (x, y) = (i % 60, i / 60);
            let f = (y * 5 + 2) * 300 + x * 5 + 2;
            assert!(near(coarse.thick_m[i], fine.thick_m[f], 0.01) && near(coarse.old[i], fine.old[f], 1e-5) && coarse.beds[i] == fine.beds[f], "cell {x},{y}");
            shielded += usize::from(coarse.thick_m[i] == 0.0);
            if (10..30).contains(&x) && (10..30).contains(&y) {
                let w = ((y - 10) * 5 + 2) * 100 + (x - 10) * 5 + 2;
                assert!(near(coarse.thick_m[i], window.thick_m[w], 0.01) && coarse.beds[i] == window.beds[w], "window cell {x},{y}");
            }
        }
        // Vacuity: the ground differs from place to place.
        assert!(shielded < 60 * 40 && coarse.beds.iter().any(|&b| b != coarse.beds[0]), "{shielded}");
        assert!(coarse.old.iter().any(|&o| o == 0.0) && coarse.old.iter().any(|&o| o > 0.9), "young and old ground");
    }

    /// Protects the thickness: evenly from an arch's kilometre to a basin's five ([`COVER_KM`]), thinning to nothing at a shield, and
    /// the noise range it is read from ([`BASIN_NOISE`], the 5th and 95th percentile over six planets). MUTATIONS: `BASIN_NOISE` 0.23 as
    /// 0.33 fails the percentile; `laid.min(feather)` as `laid` leaves no bare shield; `FEATHER_M_PER_KM` 5 as 20 fails the slope.
    #[test]
    fn the_cover_thins_to_nothing_at_a_shield_and_reaches_its_basins() {
        let mut v = Vec::new();
        for seed in 0..6 {
            for k in 0..6000 {
                let (x, y) = (f64::from(k % 100) * 400.7, f64::from(k / 100) * 331.3);
                v.push((1.0 - SWELL_SHARE) * planet_noise(x, y, BASIN_LATTICE_KM, SALT[0], seed) + SWELL_SHARE * planet_noise(x, y, SWELL_LATTICE_KM, SALT[1], seed));
            }
        }
        v.sort_by(f64::total_cmp);
        let p = |q: f64| v[(q * v.len() as f64) as usize];
        assert!((p(0.05) - BASIN_NOISE.0).abs() < 0.02 && (p(0.95) - BASIN_NOISE.1).abs() < 0.02, "{} {}", p(0.05), p(0.95));

        let c = map(400, 300, 50.0, (0.0, 2_500.0), -9_000.0, 20.0);
        let (lo, hi) = c.thick_m.iter().fold((f32::MAX, 0f32), |a, &t| (a.0.min(t), a.1.max(t)));
        assert_eq!(lo, 0.0, "a shield is bare");
        assert!((4_900.0..=5_000.1).contains(&hi), "{hi}");
        let bare = c.thick_m.iter().filter(|&&t| t == 0.0).count() as f64 / 120_000.0;
        assert!((0.05..0.45).contains(&bare), "shields are the exception: {bare}");
        // Beside a shield it thickens by some metres a kilometre ([`FEATHER_M_PER_KM`]); 50 km between two cells.
        let mut slope: Vec<f32> = (0..120_000)
            .filter(|&i| i % 400 != 0 && (100.0..900.0).contains(&c.thick_m[i]) && c.thick_m[i - 1] > 0.0)
            .map(|i| (c.thick_m[i] - c.thick_m[i - 1]).abs() / 50.0)
            .collect();
        slope.sort_by(f32::total_cmp);
        let mid = slope[slope.len() / 2];
        assert!((2.5..10.0).contains(&mid), "{mid} m a km at the median of {}", slope.len());
    }

    /// Protects the order of the beds and the boundary under each (bar 5: never broken). A cover of 1 000 m: upper bed to 400 m, middle to
    /// 800, sandstone to 1 000, then the basement. Two neighbours of one rock are one bed. MUTATIONS: `BED_SHARE[2]` and `[0]` swapped; the
    /// contact measured from the cover's top instead of `depth_m`; the run of one rock ended at its first bed; the `.max(0.0)` dropped (every
    /// hill of a shield wore shale until this test found it).
    #[test]
    fn the_beds_come_in_one_order_with_the_basement_under_them() {
        // Basement granite; middle limestone, upper shale. Then upper and middle both shale. Then a shield.
        let c = Cover { thick_m: vec![1000.0, 1000.0, 0.0], arch_m: vec![0.0; 3], old: vec![1.0; 3], beds: vec![1 | 2 << 2, 0, 2], depth_m: vec![] };
        let at = |i, d| c.rock_at(i, d);
        assert_eq!(at(0, -50.0), (Rock::Shale, Some((Rock::Limestone, 400.0))), "a hill over the cover's top wears its upper bed, no thicker");
        assert_eq!(at(0, 100.0), (Rock::Shale, Some((Rock::Limestone, 300.0))));
        assert_eq!(at(0, 400.0), (Rock::Limestone, Some((Rock::Sandstone, 400.0))));
        assert_eq!(at(0, 900.0), (Rock::Sandstone, Some((Rock::Granite, 100.0))));
        assert_eq!(at(0, 1000.0), (Rock::Granite, None), "basement goes down for ever");
        assert_eq!(at(1, 100.0), (Rock::Shale, Some((Rock::Sandstone, 700.0))), "two shales are one bed");
        assert_eq!(at(2, 0.0), (Rock::Schist, None), "no cover on a shield");
        assert_eq!(at(2, -10.0), (Rock::Schist, None), "nor on a hill of one");
    }

    /// Protects the coordinator's rule for C-10: height alone never takes the cover off. The same 2 200 m high plain loses all that
    /// [`WORN_PER_M`] says on old ground (2 400 m, the Black Hills' figure) and on a basement-cored arch of a belt, [`WORN_YOUNG`] of it beside a margin
    /// and on a belt's plateau, and nothing under [`FLOOD_M`]. MUTATIONS: `age` 1 everywhere; the `BASEMENT_ARCHES` arm dropped; `FLOOD_M` 0.
    #[test]
    fn old_high_ground_loses_its_cover_and_young_high_ground_keeps_it() {
        let c = Cover { thick_m: vec![3000.0; 2], arch_m: vec![0.0; 2], old: vec![1.0, 0.0], beds: vec![0; 2], depth_m: vec![] };
        let worn = |i, h, z| c.worn_m(i, h, z);
        assert!((worn(0, 2200.0, zone::NONE) - 2400.0).abs() < 1e-9);
        assert!((worn(1, 2200.0, zone::NONE) - 960.0).abs() < 1e-9);
        assert!((worn(1, 2200.0, zone::BASEMENT_ARCHES) - 2400.0).abs() < 1e-9);
        assert!((worn(0, 2200.0, zone::PLATEAU) - 960.0).abs() < 1e-9);
        assert_eq!(worn(0, 200.0, zone::NONE), 0.0);
        let arch = Cover { arch_m: vec![900.0], old: vec![1.0], ..Cover::default() };
        assert_eq!(arch.worn_m(0, 0.0, zone::NONE), 900.0, "an arch has lost beds without standing high");
    }

    /// Protects the first of the two faults C-10 mends: the sea floor counted in the average the cover was found by. A plain 100 m high shows
    /// one depth, and so one bed, from its middle to its shore, however deep the sea beside it is; and a valley cuts into the beds by exactly
    /// its own depth below the district. MUTATIONS: `.max(0.0)` dropped from the dry height; `h - own` as `own - h`.
    #[test]
    fn the_sea_floor_does_not_reach_into_the_land() {
        let (gw, gh) = (80usize, 40usize);
        let at = |sea_m: f32| -> Vec<f32> {
            let mut c = Cover { thick_m: vec![1000.0; gw * gh], arch_m: vec![0.0; gw * gh], old: vec![1.0; gw * gh], beds: vec![0; gw * gh], depth_m: vec![] };
            let f: Vec<f32> = (0..gw * gh).map(|i| if i % gw < 30 { 0.5 + sea_m / 8000.0 } else { 0.5 + 100.0 / 8000.0 }).collect();
            c.set_depth(&f, 0.5, 8000.0, 10.0, (gw, gh, false), None);
            c.depth_m
        };
        let (deep, shallow) = (at(-4000.0), at(-10.0));
        let row = 20 * gw;
        for x in 30..gw {
            assert!((deep[row + x] - shallow[row + x]).abs() < 0.01, "x {x}: {} and {}", deep[row + x], shallow[row + x]);
        }
        assert!(deep[row + 70].abs() < 0.01, "low ground has lost nothing");

        // A gorge one cell wide and 300 m deep in a plain of 1 200 m on young ground.
        let mut c = Cover { thick_m: vec![3000.0; gw * gh], arch_m: vec![0.0; gw * gh], old: vec![0.0; gw * gh], beds: vec![0; gw * gh], depth_m: vec![] };
        let f: Vec<f32> = (0..gw * gh).map(|i| 0.5 + if i == row + 40 { 900.0 } else { 1200.0 } / 8000.0).collect();
        c.set_depth(&f, 0.5, 8000.0, 10.0, (gw, gh, false), None);
        assert!((c.depth_m[row + 40] - c.depth_m[row + 41] - 300.0).abs() < 1.0, "the gorge is 300 m deeper into the beds");
        // Between trench and arc: the margin's sandstone over its granite, whatever the platform laid (MUTATION: the loop dropped).
        let mut w = Cover { thick_m: vec![0.0; 4], arch_m: vec![900.0; 4], old: vec![0.0; 4], beds: vec![2 | 2 << 2; 4], depth_m: vec![] };
        w.set_depth(&[0.52; 4], 0.5, 8000.0, 1000.0, (4, 1, false), Some(&[zone::FOREARC, zone::TRENCH, zone::CORE, zone::NONE]));
        assert_eq!([0, 1, 2, 3].map(|i| w.rock_at(i, f64::from(w.depth_m[i])).0), [Rock::Sandstone, Rock::Sandstone, Rock::Schist, Rock::Schist]);
        assert_eq!(w.rock_at(0, 400.0).0, Rock::Granite);
        // The first reading stands (MUTATION: the early return dropped).
        let first = c.depth_m.clone();
        c.set_depth(&vec![0.9; gw * gh], 0.5, 8000.0, 10.0, (gw, gh, false), None);
        assert_eq!(c.depth_m, first, "the depths are set once");
    }
}
