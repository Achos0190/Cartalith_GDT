//! **The raised kinds**: Temple, Tomb, Monument and Pilgrimage site (`CULTURAL_LANDMARKS_DESIGN.md`,
//! approved by Ruling IW, 2026-12-05).
//!
//! Unlike `cultural_kinds`, which reads a faith *into* a physical feature, these four are things a
//! people **raises**: a faction's faith raises an extra-urban sanctuary for a patron city, a city's
//! heirs raise its founder's tomb beside a road leaving it, the side that held a battlefield raises a
//! monument on it, and a faith's towns make one sacred place the one they travel to. Every candidate's
//! causal chain starts with that cause and names the symbol-backed facts behind it.
//!
//! ## Binding rules
//!
//! * `LANDMARK_GENERATION_SCOPE.md` section 2's **Category A/B/C rule**: every weight and distance
//!   here is **Category C** (an engineering weighting, a labelled judgement), a named constant
//!   whose comment says so; the gravity form of the pilgrim term is research section 13's
//!   (Category B). The religion tables read are owner-approved content (Rulings CJ, CY).
//! * Research section 26: no kind here has a terrain detector of its own choosing a cultural
//!   meaning for geography; terrain only ranks cells a cause already put in the domain.
//! * `MISTAKES.md`, *never encode no value as a plausible value*: an absent input is `None`
//!   (`NoTerrain`), never a guessed placement; an unknown founding year is omitted, not zero.
//!
//! ## The section 7p switch
//!
//! None of the four runs unless [`LandmarkInputs::cultural_kinds`] is on (`WorldParams::
//! landmark_cultural_kinds`: on in the app's `params::defaults`, off in `WorldParams::defaults`
//! and off on load for a save without the key). With it off they are `NotBuildable`, which is
//! exactly what every world before Ruling IW reported.

// Our own maths, not the platform's: one seed gives one world on every device (Ruling LE, FX-10b/c).
use cartalith_jsmath::js_pow;
use super::*;

/// The four kinds this module builds, gated together on [`LandmarkInputs::cultural_kinds`].
/// Must never hold a key of a kind that predates Ruling IW: that kind would vanish from every
/// world loaded with the switch off.
pub const CULTURAL_RAISED_KINDS: [&str; 4] = ["temple", "pilgrimage_site", "tomb", "monument"];

/// One settlement with the facts the raised kinds read (`CULTURAL_LANDMARKS_DESIGN.md` N1),
/// built by `cartalith_godot::landmark_bridge::civ_site` from `NamedSettlement` and the
/// place-extras table.
#[derive(Clone, Debug, PartialEq)]
pub struct CivSite {
    pub x: usize,
    pub y: usize,
    /// People, `NamedSettlement::pop`. The pilgrim and patron gravity terms read it.
    pub population: f64,
    /// The holding faction id (`SettlementPlacement::faction`), index into
    /// [`LandmarkInputs::faiths`].
    pub faction: i32,
    /// The tier (`SettlementPlacement::kind`): Temple's patrons are City and above, Tomb's
    /// founders City and above (Towns too under a faith that holds its dead sacred).
    pub kind: crate::SettlementKind,
    /// The stable id (`NamedSettlement::tid`). A Tomb's founder name is a pure function of it,
    /// so it survives a regenerate for any kept settlement.
    pub tid: u64,
    pub name: String,
    /// `PlaceExtras::founded` (Ruling FO item 1). `None` = not recorded (an old save, or
    /// `civ.founding_year` off), which a chain says in words and never replaces with a year.
    pub founded: Option<i64>,
    /// The engine religion key holding the plurality of this settlement's people in the belief
    /// layer (`SettlementReligionState::plurality`, `"none"` for a mostly unaffiliated town),
    /// which Pilgrimage site reads with `landmark_pilgrim_belief` on (Ruling IW Q7). `None` = no
    /// current belief layer (diffusion never run this session, or run before a settlement or
    /// faith edit), and the town then counts by its faction's faith as before. Never filled
    /// from the faction's faith: that would hide "no layer" behind a plausible value.
    pub belief_faith: Option<&'static str>,
}

/// What the dock says about a raised kind in a world whose switch is off (a save from before
/// Ruling IW). User-visible, so in the user's words (Ruling AQ).
pub const RAISED_KINDS_OFF_REASON: &str = "This world was made before temples, tombs, monuments and pilgrimage sites were generated, so they stay off here. A new world places them.";

// ===========================================================================
// Shared machinery
// ===========================================================================

/// **Category C, a compute budget.** A raised kind scores its whole domain, then keeps this many
/// best candidates per group (per patron, per founder city) for the walk, so a candidate the
/// spacing ring turns away still leaves alternates while facts are written for a few cells, not
/// for every cell of a 30 km disc. The rest are counted as constraint rejects (the one-per-group
/// rule). Changing it changes only which alternates survive behind a group's best candidate.
/// Measured on an app world (seed 483920, 512 x 328 at 800 km, 2026-12-06): at 8 every kept temple
/// cell of every patron lay inside a 6 km ring already taken and none placed; at 256 one did.
pub(super) const KEEP_PER_GROUP: usize = 256;

/// A two-pass 8-neighbour chamfer distance transform from `seeds` (cell index, label): for every
/// cell, the distance in cells to the nearest seed (weights 1 and sqrt 2) and that seed's label.
/// `f32::INFINITY` and `u32::MAX` where no seed reaches (no seeds at all).
///
/// ponytail: chamfer, not exact Euclidean (error under 8 %, Borgefors 1986 [recalled]), and it does
/// not wrap x on a world map, so a band across the date line reads farther than it is; both are far
/// inside the km judgements it feeds. Ties keep the label found first in the scan, deterministically.
pub(super) fn chamfer(gw: usize, gh: usize, seeds: impl Iterator<Item = (usize, u32)>) -> (Vec<f32>, Vec<u32>) {
    let n = gw * gh;
    let mut d = vec![f32::INFINITY; n];
    let mut l = vec![u32::MAX; n];
    for (i, lab) in seeds {
        if i < n && d[i] > 0.0 {
            d[i] = 0.0;
            l[i] = lab;
        }
    }
    /// The diagonal step of the chamfer (a neighbour across a corner is the square root of 2 cells away).
    const D: f32 = std::f32::consts::SQRT_2;
    /// One chamfer step: cell `i` takes `j`'s distance plus `w` when that is nearer.
    fn relax(d: &mut [f32], l: &mut [u32], i: usize, j: usize, w: f32) {
        let v = d[j] + w;
        if v < d[i] {
            d[i] = v;
            l[i] = l[j];
        }
    }
    for y in 0..gh {
        for x in 0..gw {
            let i = y * gw + x;
            if x > 0 { relax(&mut d, &mut l, i, i - 1, 1.0); }
            if y > 0 {
                relax(&mut d, &mut l, i, i - gw, 1.0);
                if x > 0 { relax(&mut d, &mut l, i, i - gw - 1, D); }
                if x + 1 < gw { relax(&mut d, &mut l, i, i - gw + 1, D); }
            }
        }
    }
    for y in (0..gh).rev() {
        for x in (0..gw).rev() {
            let i = y * gw + x;
            if x + 1 < gw { relax(&mut d, &mut l, i, i + 1, 1.0); }
            if y + 1 < gh {
                relax(&mut d, &mut l, i, i + gw, 1.0);
                if x + 1 < gw { relax(&mut d, &mut l, i, i + gw + 1, D); }
                if x > 0 { relax(&mut d, &mut l, i, i + gw - 1, D); }
            }
        }
    }
    (d, l)
}

/// The faith of faction `faction`, `None` for a faction outside the list or without a faith.
fn faith_of<'a>(c: &Ctx<'a>, faction: i32) -> Option<&'a FactionFaith> {
    usize::try_from(faction).ok().filter(|&f| f > 0).and_then(|f| c.inp.faiths.get(f))
}

/// Keeps the [`KEEP_PER_GROUP`] best of each group by `scores` (ties by cell index), returning the
/// kept positions in candidate order. The rest are the one-per-group rule's constraint rejects.
fn keep_best_per_group(cells: &[usize], groups: &[u64], scores: &[f64]) -> Vec<usize> {
    let mut ord: Vec<usize> = (0..cells.len()).collect();
    ord.sort_by(|&a, &b| {
        groups[a].cmp(&groups[b]).then(scores[b].total_cmp(&scores[a])).then(cells[a].cmp(&cells[b]))
    });
    let mut kept = Vec::new();
    let mut run = 0usize;
    for (k, &a) in ord.iter().enumerate() {
        run = if k > 0 && groups[ord[k - 1]] == groups[a] { run + 1 } else { 0 };
        if run < KEEP_PER_GROUP {
            kept.push(a);
        }
    }
    kept.sort_unstable();
    kept
}

/// Is the settlement tier City or above (Metropolis, Capital, City)?
fn city_or_above(k: crate::SettlementKind) -> bool {
    use crate::SettlementKind as K;
    matches!(k, K::Metropolis | K::Capital | K::City)
}

/// A tier in the chain's words.
fn tier_word(k: crate::SettlementKind) -> &'static str {
    use crate::SettlementKind as K;
    match k {
        K::Metropolis => "metropolis",
        K::Capital => "capital",
        K::City => "city",
        K::Town => "town",
        K::Village => "village",
        K::Hamlet => "hamlet",
    }
}

// ===========================================================================
// Temple (design section 3)
// ===========================================================================

/// **Category C [judgement].** No temple within this of any settlement of any faction: the in-town
/// building is the faith's own (Ruling CY item 1), so a landmark there would record it twice. The
/// same 5 km clear ring `ABANDONED_CLEAR_KM` uses.
pub(super) const TEMPLE_CLEAR_KM: f64 = 5.0;
/// **Category C [judgement].** At most a day's walk from its patron city: 25-30 km a day on foot is
/// the recalled medieval figure (`CULTURAL_LANDMARKS_DESIGN.md` section 3, [recalled]).
pub(super) const TEMPLE_PATRON_KM: f64 = 30.0;
/// **Category C [judgement].** "A way within" for Precinct and Abbey.
pub(super) const TEMPLE_WAY_KM: f64 = 3.0;
/// **Category C [judgement].** "Water within": a channel cell this near.
pub(super) const TEMPLE_WATER_KM: f64 = 2.0;
/// **Category C [judgement].** A monastery stands clear of towns beyond this.
pub(super) const MONASTERY_REMOTE_KM: f64 = 8.0;
/// **Category C [judgement].** A monastery is near a route (within this) but not on it.
pub(super) const MONASTERY_WAY_KM: f64 = 6.0;
/// Precinct (a hill sanctuary) weights, Category C (design section 3's table).
pub(super) const PRECINCT_TERMS: [(&str, f64); 5] =
    [("above its surroundings", 0.30), ("seen from towns and roads", 0.25), ("patron demand", 0.20), ("a way near", 0.15), ("water near", 0.10)];
/// Abbey (a watered valley) weights, Category C.
pub(super) const ABBEY_TERMS: [(&str, f64); 5] =
    [("water near", 0.30), ("sheltered low ground", 0.25), ("patron demand", 0.20), ("a way near", 0.15), ("gentle ground", 0.10)];
/// Monastery (remote, on a route) weights, Category C.
pub(super) const MONASTERY_TERMS: [(&str, f64); 5] =
    [("clear of towns", 0.30), ("water near", 0.20), ("near a route, not on it", 0.20), ("commanding shoulder", 0.15), ("patron demand", 0.15)];

/// The faiths Temple never reads, whatever a custom religion overrides (Ruling IW Q6): `revealed_law`
/// (a congregational town building, not an extra-urban one) and `flame_creed` (no building form until
/// `FH_R2_PLAN.md` S4). Keyed on the **engine** key, so a custom religion based on either is excluded.
pub(super) const TEMPLE_EXCLUDED: [&str; 2] = ["revealed_law", "flame_creed"];

/// How a faith raises its extra-urban sanctuary, from its structure (design section 3). Each mode is its
/// own label (Ruling IW Q11): Temple, Abbey, Monastery.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TempleMode {
    /// Rite `temple` or a temple priesthood: a hill sanctuary.
    Precinct,
    /// Rite `church` or a hierarchical clergy: a watered valley.
    Abbey,
    /// A monastic institution: remote, near a route.
    Monastery,
}

impl TempleMode {
    /// The mode `faith` raises, or `None` when it raises none. Reads the faith's **effective**
    /// institution (a custom religion's own override when set, else its base's profile; the first
    /// reader of that axis, Ruling IW Q6) and its base's rite (Ruling CY). Monastic wins over the
    /// rite, then a clergy or a church, then a temple rite or priesthood.
    pub(super) fn of(faith: &FactionFaith) -> Option<TempleMode> {
        use crate::religion_profile::{religion_profile, religion_rite, Institution as I};
        let key = faith.religion.as_str();
        if key.is_empty() || key == "none" || TEMPLE_EXCLUDED.contains(&key) {
            return None;
        }
        let rite = religion_rite(key);
        let inst = faith.axes.institution.or_else(|| religion_profile(key).and_then(|p| p.institution));
        if inst == Some(I::Monastic) {
            Some(TempleMode::Monastery)
        } else if inst == Some(I::HierarchicalClergy) || rite == Some("church") {
            Some(TempleMode::Abbey)
        } else if rite == Some("temple") || inst == Some(I::TemplePriesthood) {
            Some(TempleMode::Precinct)
        } else {
            None
        }
    }

    /// The label a placement of this mode is shown under; `None` = the kind's own, "Temple".
    pub(super) fn label(self) -> Option<&'static str> {
        match self {
            TempleMode::Precinct => None,
            TempleMode::Abbey => Some("Abbey"),
            TempleMode::Monastery => Some("Monastery"),
        }
    }
}

/// §29's **Temple** (`CULTURAL_LANDMARKS_DESIGN.md` section 3): the extra-urban sanctuary a faction
/// whose faith builds monumentally raises **for a patron**, a settlement of its own at rank City or
/// above, within a day's walk of it and clear of every settlement.
///
/// Domain: land in the raising faction's own territory, at least [`TEMPLE_CLEAR_KM`] from any
/// settlement, at most [`TEMPLE_PATRON_KM`] from the nearest patron city, which must be that
/// faction's. Each cell belongs to its nearest patron, and **a patron raises one** (`Pool::group`).
/// The siting mode ([`TempleMode`]) picks one weight set; a term whose input is absent is dropped and
/// the sum renormalises. `None` (`NoTerrain`) without territory, faiths or settlements.
///
/// Must never place inside the clear ring (the town's own building), nor for a faction whose faith
/// raises none (silence, not a default).
pub(super) fn pool_temple(c: &Ctx<'_>) -> Option<Pool> {
    let territory = c.territory?;
    let sites = c.inp.civ_sites;
    if c.inp.faiths.is_empty() || sites.is_empty() {
        return None;
    }
    let (gw, gh, n) = (c.inp.gw, c.inp.gh, c.n);
    let cell = if c.cell_km > 0.0 { c.cell_km } else { 1.0 };
    let in_grid = |s: &CivSite| s.x < gw && s.y < gh;
    let patrons: Vec<(&CivSite, TempleMode, &FactionFaith)> = sites
        .iter()
        .filter(|s| in_grid(s) && city_or_above(s.kind))
        .filter_map(|s| faith_of(c, s.faction).and_then(|f| TempleMode::of(f).map(|m| (s, m, f))))
        .collect();
    let mut p = Pool::new();
    if patrons.is_empty() {
        return Some(p);
    }
    let (pd, pl) = chamfer(gw, gh, patrons.iter().enumerate().map(|(k, (s, _, _))| (s.y * gw + s.x, k as u32)));
    let (sd, _) = chamfer(gw, gh, sites.iter().filter(|s| in_grid(s)).map(|s| (s.y * gw + s.x, 0)));
    let way_d = c.ways.as_ref().map(|g| chamfer(gw, gh, (0..n).filter(|&i| g.ways_here[i] > 0).map(|i| (i, 0))).0);
    let water_d = c.chan.map(|ch| chamfer(gw, gh, (0..n).filter(|&i| ch[i] > 0).map(|i| (i, 0))).0);

    let mut cells: Vec<usize> = Vec::new();
    for i in 0..n {
        let k = pl[i];
        if k == u32::MAX || !c.is_land(i) {
            continue;
        }
        let (s, _, _) = patrons[k as usize];
        // Beyond a day's walk of every patron is outside the domain, not a reject: counting it
        // would report every land cell of the map as a candidate.
        if (pd[i] as f64) * cell > TEMPLE_PATRON_KM {
            continue;
        }
        // A Precinct is a hill sanctuary: ground that does not stand above its surroundings is not one
        // (found on an app world, 2026-12-06: the patron-demand term alone put one 239 m below them).
        let low = patrons[k as usize].1 == TempleMode::Precinct && c.d.tpi_broad(i) <= 0.0;
        if territory[i] != s.faction || (sd[i] as f64) * cell < TEMPLE_CLEAR_KM || low {
            p.rejected_constraint += 1;
            continue;
        }
        cells.push(i);
    }
    let near = |d: &Option<Vec<f32>>, i: usize, km: f64| d.as_ref().map(|d| ((d[i] as f64) * cell <= km) as u8 as f32);
    let demand = |i: usize| {
        let s = patrons[pl[i] as usize].0;
        let pop = if s.population.is_finite() && s.population > 0.0 { s.population } else { 0.0 };
        (pop / js_pow(((pd[i] as f64) * cell).max(cell), GRAVITY_BETA)) as f32
    };
    let mut scores = vec![0f64; cells.len()];
    for mode in [TempleMode::Precinct, TempleMode::Abbey, TempleMode::Monastery] {
        let idx: Vec<usize> = (0..cells.len()).filter(|&k| patrons[pl[cells[k]] as usize].1 == mode).collect();
        if idx.is_empty() {
            continue;
        }
        let col = |f: &dyn Fn(usize) -> Option<f32>| -> Vec<f32> {
            let v: Vec<Option<f32>> = idx.iter().map(|&k| f(cells[k])).collect();
            if v.iter().all(Option::is_some) { v.into_iter().flatten().collect() } else { Vec::new() }
        };
        let has_vis = !c.d.vis.is_empty();
        let table: [(&'static str, f64); 5] = match mode {
            TempleMode::Precinct => PRECINCT_TERMS,
            TempleMode::Abbey => ABBEY_TERMS,
            TempleMode::Monastery => MONASTERY_TERMS,
        };
        let raw: [Vec<f32>; 5] = match mode {
            TempleMode::Precinct => [
                col(&|i| Some(c.d.tpi_broad(i))),
                col(&|i| has_vis.then(|| c.d.vis(i) as f32)),
                col(&|i| Some(demand(i))),
                col(&|i| near(&way_d, i, TEMPLE_WAY_KM)),
                col(&|i| near(&water_d, i, TEMPLE_WATER_KM)),
            ],
            TempleMode::Abbey => [
                col(&|i| near(&water_d, i, TEMPLE_WATER_KM)),
                col(&|i| Some(-c.d.tpi_fine(i))),
                col(&|i| Some(demand(i))),
                col(&|i| near(&way_d, i, TEMPLE_WAY_KM)),
                col(&|i| Some(-(c.gradient(i) as f32))),
            ],
            TempleMode::Monastery => [
                col(&|i| Some((((sd[i] as f64) * cell) > MONASTERY_REMOTE_KM) as u8 as f32)),
                col(&|i| near(&water_d, i, TEMPLE_WATER_KM)),
                col(&|i| {
                    let g = c.ways.as_ref()?;
                    near(&way_d, i, MONASTERY_WAY_KM).map(|v| if g.ways_here[i] > 0 { 0.0 } else { v })
                }),
                col(&|i| c.d.tpi_hi.get(i).copied()),
                col(&|i| Some(demand(i))),
            ],
        };
        let terms: Vec<(&'static str, f64, Vec<f32>)> =
            table.iter().zip(raw).map(|(&(l, w), v)| (l, w, v)).collect();
        for (k, s) in idx.iter().zip(weighted_sum(&terms, idx.len())) {
            scores[*k] = s;
        }
    }
    let groups: Vec<u64> = cells.iter().map(|&i| patrons[pl[i] as usize].0.tid).collect();
    let kept = keep_best_per_group(&cells, &groups, &scores);
    p.rejected_constraint += cells.len() - kept.len();
    let mut kept_scores = Vec::with_capacity(kept.len());
    for &k in &kept {
        let i = cells[k];
        let (s, mode, faith) = patrons[pl[i] as usize];
        let (x, y) = (i % gw, i / gw);
        let mut facts = vec![
            format!("raised by {} ({}) for {}, {} away", faith.faction_name, faith.religion_label, s.name, fmt_km((pd[i] as f64) * cell)),
            format!("{} is a {} of {} people", s.name, tier_word(s.kind), thousands(s.population)),
            match mode {
                TempleMode::Precinct => format!("a hill sanctuary, {} above its surroundings", fmt_m(c.inp.dh_m(c.d.tpi_broad(i) as f64))),
                TempleMode::Abbey => "an abbey on sheltered, watered ground".to_string(),
                TempleMode::Monastery => "a monastery apart from the towns, near a route".to_string(),
            },
            format!("{} from the nearest settlement", fmt_km((sd[i] as f64) * cell)),
        ];
        if let Some(w) = &way_d {
            facts.push(format!("nearest way {}", fmt_km((w[i] as f64) * cell)));
        }
        if let Some(w) = &water_d {
            facts.push(format!("running water {}", fmt_km((w[i] as f64) * cell)));
        }
        p.cands.push(Cand { i, x, y, facts });
        p.group.push(groups[k]);
        p.label.push(mode.label());
        p.figure.push(None);
        kept_scores.push(scores[k]);
    }
    p.scores = Some(kept_scores);
    Some(p)
}

// ===========================================================================
// Tomb (design section 4)
// ===========================================================================

/// **Category C [judgement].** A tomb stands at least this far from its city: beyond the town, outside
/// the walls (the Twelve Tables' *hominem mortuum in urbe ne sepelito*, Cicero *De Legibus* II.58,
/// [recalled]).
pub(super) const TOMB_NEAR_KM: f64 = 2.0;
/// **Category C [judgement].** And at most this far: within sight of the road leaving it.
pub(super) const TOMB_FAR_KM: f64 = 8.0;
/// **Category C [judgement].** Beside a way: a road cell this near (tombs lined the roads leaving a
/// city, the Appian Way [recalled]).
pub(super) const TOMB_ROAD_KM: f64 = 1.0;
/// Tomb weights, Category C (design section 4).
pub(super) const TOMB_TERMS: [(&str, f64); 5] = [
    ("beside the road", 0.30),
    ("above its surroundings", 0.25),
    ("seen from the city and its roads", 0.25),
    ("clear of a floodable channel", 0.10),
    ("a faith that holds its dead sacred", 0.10),
];
/// Salt for the founder-name stream, so a Tomb's name stream is not any other stream seeded by a
/// `tid`. An arbitrary constant (FNV-1a of `"tomb founder"`, computed once); changing it renames
/// every generated founder and nothing else.
pub(super) const TOMB_NAME_SALT: u64 = 0x5f0b_7c3d_9e21_4a86;

/// Whether `faith` holds its dead sacred (Ruling IW Q3): its **effective** object of worship (a custom
/// religion's override, else its base's) is ancestor veneration or a ruler cult (`ancestor_rites`,
/// `god_king`). Then its Towns get tombs too, and every tomb of it gains the term.
pub(super) fn holds_dead_sacred(faith: &FactionFaith) -> bool {
    use crate::religion_profile::{religion_profile, WorshipObject as W};
    let obj = faith.axes.object.or_else(|| religion_profile(&faith.religion).and_then(|p| p.object));
    matches!(obj, Some(W::AncestorVeneration | W::RulerCult))
}

/// The generated founder of the city with stable id `tid`, named from `faction`'s culture
/// (`name_style::settle_name_for_key`, the same namer a settlement of that faction takes). **A pure
/// function of `tid` and the culture**, not of the tomb's cell, so a kept city keeps its founder
/// across a regenerate (Ruling IW Q2). The world records no persons; the chain says so.
pub fn founder_name(tid: u64, cultures: &[&str], faction: i32) -> String {
    let h = (tid ^ TOMB_NAME_SALT).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ GENERATOR_VERSION;
    let mut rng = cartalith_rng::Mulberry32::new((h >> 32) as u32 ^ h as u32);
    crate::name_style::settle_name_for_key(&mut rng, cultures, faction)
}

/// §29's **Tomb** (`CULTURAL_LANDMARKS_DESIGN.md` section 4): the burial of **the founder of a city**,
/// raised by its heirs (the faction holding it now) outside the city, beside a road leaving it, on a
/// rise where it can be seen.
///
/// Which cities: every Metropolis, Capital and City, and a Town when its faction's faith holds its
/// dead sacred ([`holds_dead_sacred`]); **one tomb per city** (`Pool::group`). Domain: land in the
/// city's own faction's territory, [`TOMB_NEAR_KM`] to [`TOMB_FAR_KM`] from the city, with a way
/// within [`TOMB_ROAD_KM`]. `None` (`NoTerrain`) without territory, faiths, settlements or ways.
///
/// The founder's name is generated ([`founder_name`]) and **flagged as generated in the chain**; the
/// founding year is the world's (`CivSite::founded`) or the chain says it is not recorded. No death
/// year is invented. Must never place inside the city's own cell ring or with no road beside it.
pub(super) fn pool_tomb(c: &Ctx<'_>) -> Option<Pool> {
    let territory = c.territory?;
    let ways = c.ways.as_ref()?;
    let sites = c.inp.civ_sites;
    if c.inp.faiths.is_empty() || sites.is_empty() {
        return None;
    }
    let (gw, gh, n) = (c.inp.gw, c.inp.gh, c.n);
    let cell = if c.cell_km > 0.0 { c.cell_km } else { 1.0 };
    let cultures: Vec<&str> = c.inp.faiths.iter().map(|f| f.culture.as_str()).collect();
    let (way_d, _) = chamfer(gw, gh, (0..n).filter(|&i| ways.ways_here[i] > 0).map(|i| (i, 0)));
    let chan_d = c.chan.map(|ch| chamfer(gw, gh, (0..n).filter(|&i| ch[i] > 0).map(|i| (i, 0))).0);
    let has_vis = !c.d.vis.is_empty();
    // In cells, floored at one: at a coarse grid the 2-8 km band is the ring of neighbours
    // (design risk 1), which the funnel then reflects honestly.
    let near_c = c.cells(TOMB_NEAR_KM, i64::MAX);
    let far_c = c.cells(TOMB_FAR_KM, i64::MAX).max(near_c);
    let mut p = Pool::new();
    let (mut cells, mut groups, mut owners, mut dists): (Vec<usize>, Vec<u64>, Vec<usize>, Vec<f64>) = Default::default();
    let (mut t_road, mut t_rise, mut t_vis, mut t_dry, mut t_regard) = (vec![], vec![], vec![], vec![], vec![]);
    for (k, s) in sites.iter().enumerate() {
        if s.x >= gw || s.y >= gh {
            continue;
        }
        let Some(faith) = faith_of(c, s.faction) else { continue };
        let sacred = holds_dead_sacred(faith);
        if !(city_or_above(s.kind) || (s.kind == crate::SettlementKind::Town && sacred)) {
            continue;
        }
        for dy in -far_c..=far_c {
            for dx in -far_c..=far_c {
                let d2 = dx * dx + dy * dy;
                if d2 < near_c * near_c || d2 > far_c * far_c {
                    continue;
                }
                let Some(i) = c.nb(s.x, s.y, dx, dy) else { continue };
                if !c.is_land(i) || territory[i] != s.faction || (way_d[i] as f64) * cell > TOMB_ROAD_KM.max(cell) {
                    p.rejected_constraint += 1;
                    continue;
                }
                cells.push(i);
                groups.push(s.tid);
                owners.push(k);
                dists.push((d2 as f64).sqrt() * cell);
                t_road.push(-way_d[i]);
                t_rise.push(c.d.tpi_fine(i));
                t_vis.push(c.d.vis(i) as f32);
                t_dry.push(chan_d.as_ref().map_or(0.0, |d| ((d[i] as f64) * cell > TOMB_ROAD_KM) as u8 as f32));
                t_regard.push(sacred as u8 as f32);
            }
        }
    }
    let mut terms = vec![(TOMB_TERMS[0].0, TOMB_TERMS[0].1, t_road), (TOMB_TERMS[1].0, TOMB_TERMS[1].1, t_rise)];
    if has_vis {
        terms.push((TOMB_TERMS[2].0, TOMB_TERMS[2].1, t_vis));
    }
    if chan_d.is_some() {
        terms.push((TOMB_TERMS[3].0, TOMB_TERMS[3].1, t_dry));
    }
    terms.push((TOMB_TERMS[4].0, TOMB_TERMS[4].1, t_regard));
    let scores = weighted_sum(&terms, cells.len());
    // A cell two cities share stays one candidate per city: the group, not the cell, is the unit
    // here, and `generate`'s spacing ring keeps two tombs apart.
    let kept = keep_best_per_group(&cells, &groups, &scores);
    p.rejected_constraint += cells.len() - kept.len();
    let mut kept_scores = Vec::with_capacity(kept.len());
    let mut seen_cell = std::collections::BTreeSet::new();
    for &k in &kept {
        let i = cells[k];
        // Two cities' rings may offer one cell; the first kept wins it (deterministic: `kept` is
        // in candidate order), so a cell never carries two tombs.
        if !seen_cell.insert(i) {
            p.rejected_constraint += 1;
            continue;
        }
        let s = &sites[owners[k]];
        let Some(faith) = faith_of(c, s.faction) else { continue };
        let figure = founder_name(s.tid, &cultures, s.faction);
        let mut facts = vec![
            format!(
                "{} founded {} (a generated name, drawn from {}'s names; the world records no persons)",
                figure, s.name, faith.faction_name
            ),
            match s.founded {
                Some(y) => format!("{} was founded in year {}", s.name, y),
                None => format!("{}'s founding year is not recorded", s.name),
            },
            format!("raised by {}, which holds {} ({} of {} people)", faith.faction_name, s.name, tier_word(s.kind), thousands(s.population)),
            format!("{} from {}, {} from a way leaving it", fmt_km(dists[k]), s.name, fmt_km((way_d[i] as f64) * cell)),
        ];
        if holds_dead_sacred(faith) {
            facts.push(format!("{} holds its dead sacred", faith.religion_label));
        }
        p.cands.push(Cand { i, x: i % gw, y: i / gw, facts });
        p.group.push(groups[k]);
        p.label.push(None);
        p.figure.push(Some(figure));
        kept_scores.push(scores[k]);
    }
    p.scores = Some(kept_scores);
    Some(p)
}

// ===========================================================================
// Monument (design section 5)
// ===========================================================================

/// Monument's one term, Category C: the **holder's** settled weight near the field (research section
/// 13's gravity, Category B form), the same "remembered by the people near it" reading Battlefield's
/// `BATTLEFIELD_TERMS` makes, restricted to the faction that held the field.
pub(super) const MONUMENT_TERMS: [(&str, f64); 1] = [("the holder's settled weight", 1.0)];

/// §29's **Monument** (`CULTURAL_LANDMARKS_DESIGN.md` section 5): the memorial of the faction that
/// **held the field** of a drawn battle (`BattleMark::held_by`, Ruling IW Q4), on the battle's own cell
/// (Q5), once the battle has ended before the present year.
///
/// An **overlay** (it shares the Historic battlefield's cell, research section 26) and **authored**
/// (the battle is the owner's, Ruling CF item 7), so no spacing ring moves it. `authored` alone already
/// places it; `overlay` keeps it out of the shared field, so it can never crowd a non-overlay kind
/// placed after it. No such kind follows it in the table today, so dropping `overlay` changes no
/// placement now (a mutant of it survives, 2026-12-06); it is kept for the design's reading. At most one per battle;
/// two battles on one cell are one candidate naming both. A battle with no recorded holder, still
/// being fought, off the grid or on water is a constraint reject. `None` (`NoTerrain`) with no battle
/// or no present year. **Never reads `Conflict::outcome`**, and the chain says *held the field*, never
/// *won*.
pub(super) fn pool_monument(c: &Ctx<'_>) -> Option<Pool> {
    if c.inp.battles.is_empty() {
        return None;
    }
    let now = c.inp.history?.now_year;
    let (gw, gh) = (c.inp.gw as f64, c.inp.gh as f64);
    let cell = if c.cell_km > 0.0 { c.cell_km } else { 1.0 };
    let mut p = Pool::new();
    p.overlay = true;
    p.authored = true;
    let mut t: Vec<f32> = Vec::new();
    let name_of = |f: i32| -> String {
        faith_of(c, f).map_or_else(|| format!("faction {f}"), |x| x.faction_name.clone())
    };
    for b in c.inp.battles {
        let (Some(holder), Some(end)) = (b.held_by, b.end_year) else {
            p.rejected_constraint += 1;
            continue;
        };
        if temporal_kinds::era_of(b, Some(now)) != temporal_kinds::BattleEra::Past {
            p.rejected_constraint += 1;
            continue;
        }
        let mut fx = b.x.round();
        let fy = b.y.round();
        if c.inp.world && fx.is_finite() {
            fx = fx.rem_euclid(gw);
        }
        if !(fx >= 0.0 && fx < gw && fy >= 0.0 && fy < gh) {
            p.rejected_constraint += 1;
            continue;
        }
        let (x, y) = (fx as usize, fy as usize);
        let i = y * c.inp.gw + x;
        if !c.is_land(i) {
            p.rejected_constraint += 1;
            continue;
        }
        let battle = if b.name.trim().is_empty() { "an unnamed battle".to_string() } else { b.name.trim().to_string() };
        let fact = format!("raised by {}, which held the field of {} in year {}", name_of(holder), battle, end);
        if let Some(k) = p.cands.iter().position(|q| q.i == i) {
            p.cands[k].facts.insert(0, fact);
            continue;
        }
        let others: Vec<String> = b.sides.iter().filter(|&&s| s != holder).map(|&s| name_of(s)).collect();
        let mut facts = vec![fact];
        if !others.is_empty() {
            facts.push(format!("against {}", others.join(", ")));
        }
        facts.push(format!("the territory recorded in force at the battle's end, year {}, places the field in its land", end));
        let mut weight = 0f64;
        for s in c.inp.civ_sites.iter().filter(|s| s.faction == holder) {
            let (dx, dy) = (s.x as f64 - x as f64, s.y as f64 - y as f64);
            let d = ((dx * dx + dy * dy).sqrt() * cell).max(cell);
            if s.population.is_finite() && s.population > 0.0 {
                weight += s.population / js_pow(d, GRAVITY_BETA);
            }
        }
        if !c.inp.settlements.is_empty() {
            facts.push(format!("nearest settlement {}", fmt_km(c.nearest_settlement_km(x, y))));
        }
        p.cands.push(Cand { i, x, y, facts });
        p.group.push(i as u64);
        p.label.push(None);
        p.figure.push((!b.name.trim().is_empty()).then(|| b.name.trim().to_string()));
        t.push(weight as f32);
    }
    p.terms.push((MONUMENT_TERMS[0].0, MONUMENT_TERMS[0].1, t));
    Some(p)
}

// ===========================================================================
// Pilgrimage site (design section 6)
// ===========================================================================

/// **Category C [judgement].** A faith draws pilgrims to a place only if at least this many of its
/// towns lie within reach.
pub(super) const PILGRIM_MIN_TOWNS: usize = 3;
/// **Category C [judgement].** Ten days' walk at a pilgrim's 20-30 km a day (the Camino de Santiago's
/// stages, [recalled]).
pub(super) const PILGRIM_REACH_KM: f64 = 250.0;
/// **Category C [judgement].** At least one adherent town farther than a day's walk: a journey, not an
/// errand.
pub(super) const PILGRIM_JOURNEY_KM: f64 = 25.0;
/// **Category C [judgement].** Pilgrims need a road: a way cell within this.
pub(super) const PILGRIM_ROAD_KM: f64 = 5.0;
/// Pilgrimage's one term: research section 13's gravity over the faith's own towns (Category B form,
/// `GRAVITY_BETA`).
pub(super) const PILGRIM_TERMS: [(&str, f64); 1] = [("pilgrim gravity", 1.0)];
/// The sacred kinds a pilgrimage may promote: every kind that is a faith's sacred place. All are
/// placed before Pilgrimage site in `generate`'s order (Cultural class, table order; the row sits
/// after Ceremonial site), which `the_kind_table_matches_the_research_and_the_design` relies on.
pub(super) const PILGRIM_BASES: [&str; 5] = ["shrine", "sacred_mountain", "sacred_grove", "ceremonial_site", "temple"];

/// Whether town `s`, whose faction holds `own` (`None` = no real faith), is an adherent of `faith`
/// for Pilgrimage site.
///
/// With `by_belief` off, or no belief layer for the town (`belief_faith` `None`), it is the
/// territory rule CL-4 shipped: the faction's faith carries `faith`'s label. With it on and a
/// layer present (Ruling IW Q7, `CULTURAL_LANDMARKS_DESIGN.md` Q7), it is the faith most of the
/// town's people hold: the plurality key must be `faith`'s engine key. The belief layer counts a
/// custom religion as its base (Ruling EA item 1, Q8: until S7 two custom variants of one base are
/// one faith in the spread), so a town whose own faction holds that same key keeps its faction's
/// label to tell two such variants apart; a town that converted away from its faction's faith
/// counts for every faith with the key it converted to.
///
/// Must never count a town whose plurality is `"none"` (no real faith reads `none`) nor fall back
/// to the faction when a layer is present: a converted town would then be counted twice or never.
pub(super) fn adheres(s: &CivSite, own: Option<&FactionFaith>, faith: &FactionFaith, by_belief: bool) -> bool {
    match s.belief_faith.filter(|_| by_belief) {
        Some(key) => {
            key == faith.religion && own.is_none_or(|o| o.religion != key || o.religion_label == faith.religion_label)
        }
        None => own.is_some_and(|o| o.religion_label == faith.religion_label),
    }
}

/// §29's **Pilgrimage site** (`CULTURAL_LANDMARKS_DESIGN.md` section 6): not a new place but a role a
/// sacred place takes on. Of the sacred landmarks already placed this run (`placed`, N4), each faith
/// promotes the one its towns travel to, as an **overlay** on that cell.
///
/// A placed sacred landmark S in faction F's land (faith R, by `religion_label`) is eligible when R
/// has at least [`PILGRIM_MIN_TOWNS`] towns (rank Town or above) within [`PILGRIM_REACH_KM`], one of
/// them farther than [`PILGRIM_JOURNEY_KM`], and a way passes within [`PILGRIM_ROAD_KM`]. The choice
/// is by pilgrim gravity, **one per faith** (`Pool::group`). Which towns are R's adherents is
/// [`adheres`]'s answer: by the town's faction's faith, or, with `landmark_pilgrim_belief` on and a
/// belief layer present, by the faith most of its people hold (Ruling IW Q7). `None` without
/// territory, faiths or settlements. Never places off a placed base's cell.
pub(super) fn pool_pilgrimage(c: &Ctx<'_>, placed: &[Landmark]) -> Option<Pool> {
    let territory = c.territory?;
    let sites = c.inp.civ_sites;
    if c.inp.faiths.is_empty() || sites.is_empty() {
        return None;
    }
    let (gw, gh, n) = (c.inp.gw, c.inp.gh, c.n);
    let cell = if c.cell_km > 0.0 { c.cell_km } else { 1.0 };
    let way_d = c.ways.as_ref().map(|g| chamfer(gw, gh, (0..n).filter(|&i| g.ways_here[i] > 0).map(|i| (i, 0))).0);
    let by_belief = c.inp.pilgrim_belief;
    let towns: Vec<(&CivSite, Option<&FactionFaith>)> = sites
        .iter()
        .filter(|s| s.x < gw && s.y < gh && (city_or_above(s.kind) || s.kind == crate::SettlementKind::Town))
        .map(|s| (s, faith_of(c, s.faction).filter(|f| !matches!(f.religion.as_str(), "" | "none"))))
        .collect();
    let mut p = Pool::new();
    p.overlay = true;
    let mut t: Vec<f32> = Vec::new();
    for lm in placed.iter().filter(|l| PILGRIM_BASES.contains(&l.kind.as_str())) {
        let i = lm.y * gw + lm.x;
        if i >= n {
            continue;
        }
        let Some(faith) = faith_of(c, territory[i]).filter(|f| !matches!(f.religion.as_str(), "" | "none")) else {
            p.rejected_constraint += 1;
            continue;
        };
        let mut reach: Vec<(f64, &CivSite)> = towns
            .iter()
            .filter(|(s, own)| adheres(s, *own, faith, by_belief))
            .map(|(s, _)| {
                let (dx, dy) = (s.x as f64 - lm.x as f64, s.y as f64 - lm.y as f64);
                ((dx * dx + dy * dy).sqrt() * cell, *s)
            })
            .filter(|(d, _)| *d <= PILGRIM_REACH_KM)
            .collect();
        reach.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.tid.cmp(&b.1.tid)));
        let road = way_d.as_ref().map(|w| (w[i] as f64) * cell);
        let far = reach.last().copied();
        let ok = reach.len() >= PILGRIM_MIN_TOWNS
            && far.is_some_and(|(d, _)| d > PILGRIM_JOURNEY_KM)
            && road.is_some_and(|d| d <= PILGRIM_ROAD_KM.max(cell));
        let Some((far_d, far_s)) = far.filter(|_| ok) else {
            p.rejected_constraint += 1;
            continue;
        };
        let gravity: f64 = reach
            .iter()
            .map(|(d, s)| if s.population.is_finite() && s.population > 0.0 { s.population / js_pow(d.max(cell), GRAVITY_BETA) } else { 0.0 })
            .sum();
        let base = lm.label.as_deref().or_else(|| kind_spec(&lm.kind).map(|k| k.label)).unwrap_or(lm.kind.as_str());
        let facts = vec![
            format!("the place {} towns of {} travel to", reach.len(), faith.religion_label),
            format!("a {} in the land of {}", base, faith.faction_name),
            format!("the farthest, {}, is {} away", far_s.name, fmt_km(far_d)),
            format!("a way {} away", fmt_km(road.unwrap_or(0.0))),
        ];
        p.cands.push(Cand { i, x: lm.x, y: lm.y, facts });
        // One per faith: the group is the faith's label, hashed (FNV-1a) to the walk's u64.
        p.group.push(faith.religion_label.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3)));
        p.label.push(None);
        p.figure.push(None);
        t.push(gravity as f32);
    }
    p.terms.push((PILGRIM_TERMS[0].0, PILGRIM_TERMS[0].1, t));
    Some(p)
}
