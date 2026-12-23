//! **CB-7, rock types: the bed stack intersected with stage 5's surface (stage 6), and the rock CB-8 erodes**
//! (`MOUNTAIN_BELT_REALISM_STUDY.md` section 11.11, rows G-R3 to G-R8 and G-R11 to G-R15; owner Ruling LA (r), (v),
//! (w), (y), (z), (aa), (ab), (af) and (ai)). The Python study
//! (`cartalith-native/docs/evidence/causal-belts-cb7-study-2026-12-20/cb7.py`, `cb7r.py`) is the source of the numbers,
//! not of the arithmetic (Ruling LA (ah): tuned in Rust on `mrb_belts`).
//!
//! **What.** On the *intersect ground* (fold ground: zones 2, 9 and 6 over the toe on land; the sheets' ground; the
//! forearc's prism ground, G-R6) each cell reads the bed stack of its patch ([`stack_at`], the foreland column at the
//! cell's planet km moved by G-R10's warp, the competent member [`crate::foreland::MEMBER_K`] times its draw) and sits at
//! a stratigraphic depth `d` (G-R4) set by the structure: a whaleback's crest at the member's top, its syncline fill
//! above the top bed, and a structural level ([`LEVEL_LATTICE_KM`]) that brings the member up on some synclines and
//! down under some crests. The bed at `d` is the rock the map shows (G-R5), the competent member taking any cell whose
//! depth span crosses it (G-R12); the cut CB-8 makes is added to `d` at every routing step (G-R8), and each rock's
//! erodibility scales CB-8's coefficient (G-R7, G-R14) on the network's blocks (G-R15). A collision core grades into
//! its cover through a schist band ([`band`], G-R11).
//!
//! **Why.** Ruling LA (r): the rock drives the structure's relief, so the folds' carapace (the member) holds the ridges
//! and the weak beds the valleys, as in the Zagros and the Valley and Ridge (study section 10); CB-8 alone erodes every
//! rock alike (the study's rock-blind column). The faults the review found (the strike valley at the core's edge, the
//! member's speckle, ruler-straight contacts, the forearc scarp) each have a row here.
//!
//! **Must never:** change anything with CB-7's switch off (nothing here runs then); read a river; displace a structure's
//! point (the warp moves only rock lookups, [`crate::foreland::warp_km`]); put a contact where the structure does not
//! change; smooth the rock the map shows (G-R15 smooths only the erosion's coefficient, in `belt::dissect`); floor kappa
//! or normalise it by a per-map mean; draw a random number (every noise is planet km and the seed); run on the parity
//! path (the engine reaches it only under `tect.belt_causal`, `tect.belt_folds` and `tect.belt_rock`).

use rayon::prelude::*;

use crate::belt::zone;
use crate::foreland::{beds_at, column_at, planet_noise, warp_km, MEMBER_K};
use crate::geology::{GeologyColumn, Rock, NO_LAYER, ROCK_COUNT};
use crate::planet_window::PlanetFrame;
use cartalith_jsmath::{js_exp, js_hypot, js_log};

/// G-R4: the share of its lens's own peak at which a whaleback's flank reaches the member's top (`d = t0 x min(1, share
/// / RIDGE_SHARE)`): judgement, a lens's foot (the study's pick on its frames; mutant 1.0 reads G4 0.11-0.30).
pub const RIDGE_SHARE: f64 = 0.25;
/// G-R4: step 7's syncline fill counts as fill above this depth, metres (the study's `FILL_MIN_M`): under it the fill is
/// rounding, and a crest is not buried.
pub const FILL_MIN_M: f64 = 1.0;
/// G-R13: the structural level's lattice, planet km (`LEVEL_LATTICE_KM`): judgement, culminations and depressions a
/// few fold lengths apart (60-120 km lenses).
pub const LEVEL_LATTICE_KM: f64 = 250.0;
/// G-R13's noise salt (the study's `LEVEL_SALT`).
pub const LEVEL_SALT: i32 = 0x1E7E_1001;
/// G-R6: the trench fill's lattice, planet km: judgement, real margins change between accretion and erosion over a few
/// hundred km (Clift and Vannucchi 2004, Table 1's segments).
pub const TRENCH_LATTICE_KM: f64 = 500.0;
/// G-R6's noise salt (the study's `TRENCH_SALT`).
pub const TRENCH_SALT: i32 = 0x7E5C_1D07;
/// G-R6: the noise value above which a margin accretes: the noise's 57th percentile measured over 400 000 planet points
/// on 40 seeds (the study), so 43 % of margins carry over 1 km of fill (Clift and Vannucchi 2004: 57 % of margins are
/// erosive). Bar G9 reads the share.
pub const ACCRETE_AT: f64 = 0.5433;
/// G-R6: the trench fill at the noise's ends and at `ACCRETE_AT`, km: North Chile 0.3 km; accretion over about 1 km;
/// Makran's 6-7.5 km rounded to 8 (Clift and Vannucchi 2004, paragraphs 34 and 53, Table 1).
pub const T_MIN_KM: f64 = 0.3;
/// See [`T_MIN_KM`].
pub const T_ACC_KM: f64 = 1.0;
/// See [`T_MIN_KM`].
pub const T_MAX_KM: f64 = 8.0;
/// G-R6: the trench fill at which the prism takes its full share of the flank, km: judgement (the wedges' 45-200 km
/// widths on 1.2-8 km of sediment, Clift and Vannucchi 2004 Table 2).
pub const T_FULL_KM: f64 = 3.0;
/// G-R6: the outer share of a forearc flank the prism takes at full fill (the sheets' own inner share, 0.5).
pub const PRISM_SHARE: f64 = 0.5;
/// G-R11 (b): the schist band's mean width, km (so 0-30 km): judgement, Barrovian zones grade over tens of km
/// (measured: the strike valley at 71077345's core edge 339 to 56 m).
pub const ISO_KM: f64 = 15.0;
/// G-R11: the isograds' lattice, planet km: judgement, isograds bow over a few tens of km (domes, culminations); the
/// band's second octave is a quarter of it.
pub const ISO_LATTICE_KM: f64 = 80.0;
/// G-R11 (b)'s first octave salt; the second octave takes the next salt, which is (a)'s ([`GNEISS_SALT`]) on another
/// lattice (the study's, kept).
pub const ISO_SALT: i32 = 0x150C_0A01;
/// G-R11 (a): the salt of the noise that moves a collision core's gneiss edge.
pub const GNEISS_SALT: i32 = 0x150C_0A02;
/// G-R7: the erodibility CB-8's coefficient already stands for: the belt's measured geometric mean kappa, 0.67-0.84
/// (the study's `KAPPA_REF`).
pub const KAPPA_REF: f64 = 0.8;
/// G-R7: the exponent on `kappa / KAPPA_REF` (Ruling LA (w): 1, the literature's landscape range). At 0 the engine
/// passes no rock to CB-8 (rock-blind by control flow).
pub const ROCK_C: f64 = 1.0;
/// G-R14: how far fractured crystalline rock's erodibility moves toward `KAPPA_REF` in the active belt, in log (Ruling
/// LA (af) (2): 0.5; Zondervan et al.: fractures narrow the landscape's K range by up to half).
pub const FRACTURE_F: f64 = 0.5;

/// No stack: a cell off the intersect ground.
pub const NONE: u32 = u32::MAX;

/// **G-R6: the trench fill at a subduction margin's planet km, km**: value noise ([`TRENCH_LATTICE_KM`]) against
/// [`ACCRETE_AT`], log-linear from [`T_MIN_KM`] to [`T_ACC_KM`] below it and from [`T_ACC_KM`] to [`T_MAX_KM`] above.
/// Must never read anything but planet km and the seed.
#[must_use]
pub fn trench_km(x_km: f64, y_km: f64, seed: i32) -> f64 {
    let n = planet_noise(x_km, y_km, TRENCH_LATTICE_KM, TRENCH_SALT, seed);
    let ll = |a: f64, b: f64, t: f64| js_exp(js_log(a) + (js_log(b) - js_log(a)) * t.clamp(0.0, 1.0));
    if n < ACCRETE_AT {
        ll(T_MIN_KM, T_ACC_KM, n / ACCRETE_AT)
    } else {
        ll(T_ACC_KM, T_MAX_KM, (n - ACCRETE_AT) / (1.0 - ACCRETE_AT))
    }
}

/// **G-R6: the share `r` of the prism a trench fill gives**: 0 at [`T_ACC_KM`] or less, 1 at [`T_FULL_KM`], linear
/// between.
#[must_use]
pub fn prism_share_of(t_km: f64) -> f64 {
    ((t_km - T_ACC_KM) / (T_FULL_KM - T_ACC_KM)).clamp(0.0, 1.0)
}

/// **G-R13: the structural level at planet km**, 0..1 ([`LEVEL_LATTICE_KM`], [`LEVEL_SALT`]).
#[must_use]
pub fn level_at(x_km: f64, y_km: f64, seed: i32) -> f64 {
    planet_noise(x_km, y_km, LEVEL_LATTICE_KM, LEVEL_SALT, seed)
}

/// **G-R11 (a): how far from its margin a collision core is gneiss, km**: [`crate::geology::GNEISS_HALF_KM`] moved
/// outward by `GNEISS_HALF_KM x (n - 0.5)` (`n` on [`ISO_LATTICE_KM`], [`GNEISS_SALT`], at the cell's planet km), so
/// 10-30 km, an isograd that bows instead of running parallel to the margin.
#[must_use]
pub fn gneiss_reach_km(x_km: f64, y_km: f64, seed: i32) -> f64 {
    let n = planet_noise(x_km, y_km, ISO_LATTICE_KM, GNEISS_SALT, seed);
    crate::geology::GNEISS_HALF_KM + crate::geology::GNEISS_HALF_KM * (n - 0.5)
}

/// One patch's beds as stage 6 reads them (G-R3).
#[derive(Clone, Debug, PartialEq)]
pub struct Stack {
    /// Top down: each slot's rock and its bottom, km below the stack's top. The last is the basement, its bottom
    /// infinite; a slot may be 0 km thick (a craton's cover thinner than its cap), and then no depth reads it.
    pub slots: Vec<(Rock, f64)>,
    /// G-R4's `t0`: the first bed's thickness when it is weak, 0 when the stack starts with the member (a craton's
    /// cover, whose cap is on top).
    pub t0_km: f64,
}

/// **G-R3: the stack at planet km** (CB-1's [`beds_at`] with the member [`MEMBER_K`] times its draw): its beds, then
/// the detachment (shale; salt reads as shale's kappa, there being no evaporite `Rock`), then the basement. A craton's
/// cover (`beds_at` empty) takes LB-4's cap (the patch's facies, its member thick) over shale to the cover's base, then
/// the basement: the engine's rule, not a new stack. With `band` (G-R11 (b)) every bed over the basement is schist.
/// The caller moves the point by the warp first (G-R10). Must never read a grid.
#[must_use]
pub fn stack_at(x_km: f64, y_km: f64, seed: i32, band: bool) -> Stack {
    let b = beds_at(x_km, y_km, seed, MEMBER_K);
    let mut slots: Vec<(Rock, f64)> = Vec::with_capacity(b.beds.len() + 2);
    let mut z = 0.0;
    let mut push = |r: Rock, t: f64| {
        z += t;
        slots.push((r, z));
    };
    if b.beds.is_empty() {
        let c = column_at(x_km, y_km, seed);
        let cap = c.competent_km * MEMBER_K;
        push(if c.carbonate { Rock::Limestone } else { Rock::Sandstone }, cap);
        push(Rock::Shale, (c.cover_km - cap).max(0.0));
    } else {
        for bed in &b.beds {
            push(bed.rock, bed.thickness_km);
        }
        push(Rock::Shale, b.detachment_km);
    }
    slots.push((b.basement, f64::INFINITY));
    if band {
        for s in &mut slots {
            if s.0 != b.basement {
                s.0 = Rock::Schist;
            }
        }
    }
    let t0_km = b.beds.first().filter(|f| f.rock == Rock::Shale).map_or(0.0, |f| f.thickness_km);
    Stack { slots, t0_km }
}

/// Whether a rock is a competent member (G-R12 reads its outcrop): limestone or sandstone.
fn member(r: Rock) -> bool {
    matches!(r, Rock::Limestone | Rock::Sandstone)
}

/// What [`BeltBeds::new`] reads, all per cell of a `gw` x `gh` map and stage 5's (`belt::structure::Structure`).
pub struct BedsInputs<'a> {
    pub gw: usize,
    pub gh: usize,
    /// The map wraps east-west (a world map): the 3 x 3 span (G-R12) and the band's distance read across the seam.
    pub world: bool,
    pub frame: PlanetFrame,
    pub seed: i32,
    /// The belt's zones (`belt::Belt::zone`, warped under CB-7, Ruling LA (ai)).
    pub zone: &'a [u8],
    /// The envelope `E`, metres.
    pub env_m: &'a [f32],
    /// Stage 3's land: its surface at or over the coast the structure reads (`StructureInputs::c0`).
    pub land: &'a [bool],
    /// [`crate::belt::structure::Structure::lens_share`], `fill_m`, `sheet_ground` (empty with the sheets off) and
    /// `prism`.
    pub lens_share: &'a [f32],
    pub fill_m: &'a [f32],
    pub sheet_ground: &'a [bool],
    pub prism: &'a [bool],
}

/// **Stage 6 on the intersect ground** ([`BeltBeds::new`]) and the stage-6 column off it ([`BeltBeds::set_stage6`]),
/// which the erosion reads ([`Erosion`]) and the finished geology intersects again at `d` plus CB-8's cut
/// (`geology::build_geology`).
#[derive(Clone, Debug, Default)]
pub struct BeltBeds {
    /// The map's width in cells; every per-cell field below is `gw * gh` long (indexed `y * gw + x`).
    pub gw: usize,
    /// The map's height in cells.
    pub gh: usize,
    pub world: bool,
    /// Per cell, its stack in [`Self::stacks`]; [`NONE`] off the intersect ground.
    pub stack: Vec<u32>,
    /// The distinct stacks, one per patch and band.
    pub stacks: Vec<Stack>,
    /// G-R4's `d` per cell, km below the stack's top (negative: fill); NaN off the intersect ground.
    pub depth_km: Vec<f64>,
    /// G-R13's part of `d` (`t0 x level`), km; 0 off the ground. Bar G4 reads `d` without it.
    pub level_km: Vec<f32>,
    /// G-R11 (b): cover land (zones 2, 9, 6) within the band of a collision core, schist at every depth.
    pub band: Vec<bool>,
    /// The stage-6 column off the intersect ground: rock on top, under it (`NO_LAYER`: none) and the depth of their
    /// contact, km (NaN: none). Empty until [`Self::set_stage6`].
    off: Option<(Vec<u8>, Vec<u8>, Vec<f32>)>,
}

impl BeltBeds {
    /// **Stage 6's depth rule** (G-R3, G-R4, G-R11 (b), G-R13). The intersect ground is the fold ground (zones 2, 9
    /// and 6, `E` over the toe, land), the sheet ground and the prism ground; each of its cells reads the stack at its
    /// planet km moved by the warp ([`warp_km`]) and sits at `d = t0 min(1, share / RIDGE_SHARE) + t0 level - fill`,
    /// `share` the lens's (G-R2), `fill` step 7's in km where over [`FILL_MIN_M`].
    ///
    /// # Panics
    /// If a per-cell input's length is not `gw * gh` (the sheet ground may be empty).
    #[must_use]
    pub fn new(inp: &BedsInputs) -> Self {
        let (gw, gh) = (inp.gw, inp.gh);
        let n = gw * gh;
        assert!(
            inp.zone.len() == n && inp.env_m.len() == n && inp.land.len() == n && inp.lens_share.len() == n && inp.fill_m.len() == n && inp.prism.len() == n,
            "beds: {gw} x {gh} map with mismatched fields"
        );
        let band = band(inp);
        let on: Vec<bool> = (0..n)
            .map(|i| {
                let fold = [zone::FOLD_BELT, zone::INTERNAL, zone::RETRO].contains(&inp.zone[i])
                    && f64::from(inp.env_m[i]) > crate::belt::structure::E_TOE_M
                    && inp.land[i];
                fold || inp.sheet_ground.get(i).copied().unwrap_or(false) || inp.prism[i]
            })
            .collect();
        // Each ground cell's patch at its moved point (G-R10), and the patch's stack.
        let at: Vec<Option<(u32, f64, f64)>> = (0..n)
            .into_par_iter()
            .map(|i| {
                on[i].then(|| {
                    let (xk, yk) = inp.frame.km(i % gw, i / gw);
                    let (wx, wy) = warp_km(xk, yk, inp.seed);
                    (column_at(xk + wx, yk + wy, inp.seed).segment, xk + wx, yk + wy)
                })
            })
            .collect();
        let mut ids = std::collections::HashMap::new();
        let mut stacks = Vec::new();
        let mut stack = vec![NONE; n];
        for i in 0..n {
            if let Some((seg, x, y)) = at[i] {
                stack[i] = *ids.entry((seg, band[i])).or_insert_with(|| {
                    stacks.push(stack_at(x, y, inp.seed, band[i]));
                    (stacks.len() - 1) as u32
                });
            }
        }
        let (depth_km, level_km): (Vec<f64>, Vec<f32>) = (0..n)
            .into_par_iter()
            .map(|i| {
                if stack[i] == NONE {
                    return (f64::NAN, 0.0);
                }
                let t0 = stacks[stack[i] as usize].t0_km;
                let (xk, yk) = inp.frame.km(i % gw, i / gw);
                let lv = t0 * level_at(xk, yk, inp.seed);
                let fill = f64::from(inp.fill_m[i]);
                let fill_km = if fill > FILL_MIN_M { fill / 1000.0 } else { 0.0 };
                (t0 * (f64::from(inp.lens_share[i]) / RIDGE_SHARE).min(1.0) + lv - fill_km, lv as f32)
            })
            .unzip();
        Self { gw, gh, world: inp.world, stack, stacks, depth_km, level_km, band, off: None }
    }

    /// Whether a cell is on the intersect ground.
    #[must_use]
    pub fn on(&self, i: usize) -> bool {
        self.stack.get(i).is_some_and(|&s| s != NONE)
    }

    /// **G-R5 and G-R12: the rock a ground cell shows at the depths `dep`** (km per cell, read on the intersect ground
    /// only): the competent member where a member slot `[top, bottom)` of its stack overlaps the cell's depth span
    /// `[(d + d_min) / 2, (d + d_max) / 2]` (`d_min`, `d_max` over its 3 x 3 on the ground; the first such slot wins),
    /// else fill (shale) where `d < 0`, else the bed at `d`; with the slot under it and the contact's depth below the
    /// surface, km (`None` on the basement; 0 where the member was taken by its span above `d`).
    #[must_use]
    pub fn pair_at(&self, i: usize, dep: &[f64]) -> (Rock, Option<(Rock, f64)>) {
        let st = &self.stacks[self.stack[i] as usize];
        let d = dep[i];
        let (gw, gh) = (self.gw, self.gh);
        let (x, y) = ((i % gw) as i64, (i / gw) as i64);
        let (mut lo, mut hi) = (d, d);
        for dy in -1..=1i64 {
            for dx in -1..=1i64 {
                let (mut xx, yy) = (x + dx, y + dy);
                if yy < 0 || yy >= gh as i64 {
                    continue;
                }
                if self.world {
                    xx = xx.rem_euclid(gw as i64);
                } else if xx < 0 || xx >= gw as i64 {
                    continue;
                }
                let j = yy as usize * gw + xx as usize;
                if self.stack[j] != NONE {
                    lo = lo.min(dep[j]);
                    hi = hi.max(dep[j]);
                }
            }
        }
        let (lo, hi) = (0.5 * (d + lo), 0.5 * (d + hi));
        let mut top = 0.0;
        for (k, &(r, bot)) in st.slots.iter().enumerate() {
            if member(r) && lo < bot && hi > top {
                return (r, st.slots.get(k + 1).map(|&(s, _)| (s, (bot - d).max(0.0))));
            }
            top = bot;
        }
        if d < 0.0 {
            return (Rock::Shale, Some((st.slots[0].0, -d)));
        }
        let k = st.slots.iter().position(|&(_, bot)| d < bot).unwrap_or(st.slots.len() - 1);
        (st.slots[k].0, st.slots.get(k + 1).map(|&(s, _)| (s, st.slots[k].1 - d)))
    }

    /// The depths stage 7 leaves: [`Self::depth_km`] plus a cut in metres per cell (CB-8's, G-R8; empty: none).
    #[must_use]
    pub fn depth_after(&self, cut_m: &[f32]) -> Vec<f64> {
        self.depth_km.iter().enumerate().map(|(i, &d)| d + cut_m.get(i).map_or(0.0, |&c| f64::from(c) / 1000.0)).collect()
    }

    /// **Keeps the stage-6 column off the intersect ground** for the erosion ([`Erosion`]): `col` as
    /// `geology::build_geology` drew it on stage 5 (`field`, metres per unit `m_per_unit`), its contact turned into a
    /// depth below that surface, km.
    pub fn set_stage6(&mut self, col: &GeologyColumn, field: &[f32], m_per_unit: f64) {
        let depth = (0..col.rock_top.len())
            .map(|i| if col.rock_sub[i] == NO_LAYER { f32::NAN } else { ((f64::from(field[i]) - f64::from(col.contact[i])) * m_per_unit / 1000.0) as f32 })
            .collect();
        self.off = Some((col.rock_top.clone(), col.rock_sub.clone(), depth));
    }

    /// The stage-6 column off the intersect ground as [`Self::set_stage6`] kept it: rock on top, under it and their
    /// contact's depth in km (NaN: none). `None` until then. For a harness resampling stage 6.
    #[must_use]
    pub fn stage6_off(&self) -> Option<(&[u8], &[u8], &[f32])> {
        self.off.as_ref().map(|(t, s, d)| (t.as_slice(), s.as_slice(), d.as_slice()))
    }

    /// **CB-8's rock read** ([`Erosion`]) on a run in field units of `m_per_unit` metres, with the belt's zones (G-R14
    /// reads them). `None` until [`Self::set_stage6`] ran.
    #[must_use]
    pub fn erosion<'a>(&'a self, zone: &'a [u8], m_per_unit: f64) -> Option<Erosion<'a>> {
        let off = self.off.as_ref()?;
        let mut table = [[(1.0, 0.0); 2]; ROCK_COUNT];
        for r in Rock::ALL {
            for (fr, t) in table[r as usize].iter_mut().enumerate() {
                // G-R7 with G-R14: `ln f = c (1 - F) ln(kappa / KAPPA_REF)` for fractured crystalline rock, `c ln(...)`
                // otherwise; never floored.
                let k = if fr == 1 { 1.0 - FRACTURE_F } else { 1.0 };
                let l = ROCK_C * k * js_log(f64::from(r.props().kappa) / KAPPA_REF);
                *t = (js_exp(l), l);
            }
        }
        Some(Erosion { beds: self, off, zone, m_per_unit, table })
    }
}

/// **G-R11 (b): the schist band**: cover land (zones 2, 9 and 6, over the toe, land) within `ISO_KM x 2 x (0.7 n1 +
/// 0.3 n2)` km of a collision core (zone 4; Euclidean from the cell's centre to the nearest core cell's), `n1` on
/// [`ISO_LATTICE_KM`], `n2` on a quarter of it, at the cell's planet km. None where the map has no core.
fn band(inp: &BedsInputs) -> Vec<bool> {
    let (gw, gh, c) = (inp.gw, inp.gh, inp.frame.cell_km);
    let n = gw * gh;
    let core: Vec<bool> = inp.zone.iter().map(|&z| z == zone::CORE).collect();
    if !core.iter().any(|&b| b) {
        return vec![false; n];
    }
    let near = crate::belt::dissect::nearest_free(&core, gw, gh);
    (0..n)
        .into_par_iter()
        .map(|i| {
            let cover = [zone::FOLD_BELT, zone::INTERNAL, zone::RETRO].contains(&inp.zone[i])
                && f64::from(inp.env_m[i]) > crate::belt::structure::E_TOE_M
                && inp.land[i];
            if !cover || near[i] == NONE {
                return false;
            }
            let j = near[i] as usize;
            let mut dx = (i % gw) as f64 - (j % gw) as f64;
            if inp.world {
                dx -= (dx / gw as f64).round() * gw as f64;
            }
            let dz = js_hypot(dx, (i / gw) as f64 - (j / gw) as f64) * c;
            let (xk, yk) = inp.frame.km(i % gw, i / gw);
            let n1 = planet_noise(xk, yk, ISO_LATTICE_KM, ISO_SALT, inp.seed);
            let n2 = planet_noise(xk, yk, ISO_LATTICE_KM / 4.0, ISO_SALT + 1, inp.seed);
            dz < ISO_KM * 2.0 * (0.7 * n1 + 0.3 * n2)
        })
        .collect()
}

/// **CB-8's rock read** (G-R7, G-R8, G-R14): each cell's rock under a cut and its factor on CB-8's coefficient.
pub struct Erosion<'a> {
    beds: &'a BeltBeds,
    off: &'a (Vec<u8>, Vec<u8>, Vec<f32>),
    zone: &'a [u8],
    m_per_unit: f64,
    /// `(f, ln f)` per rock, unfractured and fractured (G-R14).
    table: [[(f64, f64); 2]; ROCK_COUNT],
}

impl Erosion<'_> {
    /// **The rock per cell under a cut** (field units per cell, `cut`; 0 where nothing was cut): on the intersect
    /// ground the pair at `d` plus the cut (G-R8, G-R12); off it the stage-6 column's top, or its second layer once the
    /// cut passes their contact. `cells` limits the read (empty: every cell; the rest keep [`NO_LAYER`]).
    #[must_use]
    pub fn rock(&self, cut: &[f64], cells: &[u32]) -> Vec<u8> {
        let b = self.beds;
        let dep: Vec<f64> = (0..b.depth_km.len())
            .into_par_iter()
            .map(|i| if b.stack[i] == NONE { f64::NAN } else { b.depth_km[i] + cut[i] * self.m_per_unit / 1000.0 })
            .collect();
        let one = |i: usize| -> u8 {
            if b.stack[i] != NONE {
                return b.pair_at(i, &dep).0 as u8;
            }
            let (top, sub, d0) = self.off;
            if sub[i] != NO_LAYER && cut[i] * self.m_per_unit / 1000.0 > f64::from(d0[i]) { sub[i] } else { top[i] }
        };
        let mut out = vec![NO_LAYER; dep.len()];
        if cells.is_empty() {
            out.par_iter_mut().enumerate().for_each(|(i, o)| *o = one(i));
        } else {
            let got: Vec<u8> = cells.par_iter().map(|&i| one(i as usize)).collect();
            for (&i, r) in cells.iter().zip(got) {
                out[i as usize] = r;
            }
        }
        out
    }

    /// **`(f, ln f)` per cell of `cells`** under a cut (G-R7 with G-R14: granite and gneiss in zones 3, 4, 7 and 9 as
    /// fractured rock), into `f` and `lnf` (map-sized).
    pub fn factors(&self, cut: &[f64], cells: &[u32], f: &mut [f64], lnf: &mut [f64]) {
        let rock = self.rock(cut, cells);
        for &i in cells {
            let i = i as usize;
            let r = Rock::from_u8(rock[i]).expect("every read cell has a rock on top");
            let fr = matches!(self.zone[i], zone::BASEMENT_ARCHES | zone::CORE | zone::FOREARC | zone::INTERNAL) && matches!(r, Rock::Granite | Rock::Gneiss);
            (f[i], lnf[i]) = self.table[r as usize][usize::from(fr)];
        }
    }
}

#[cfg(test)]
mod tests;
