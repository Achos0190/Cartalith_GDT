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
pub(super) const KEEP_PER_GROUP: usize = 8;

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
        if territory[i] != s.faction || (sd[i] as f64) * cell < TEMPLE_CLEAR_KM {
            p.rejected_constraint += 1;
            continue;
        }
        cells.push(i);
    }
    let near = |d: &Option<Vec<f32>>, i: usize, km: f64| d.as_ref().map(|d| ((d[i] as f64) * cell <= km) as u8 as f32);
    let demand = |i: usize| {
        let s = patrons[pl[i] as usize].0;
        let pop = if s.population.is_finite() && s.population > 0.0 { s.population } else { 0.0 };
        (pop / ((pd[i] as f64) * cell).max(cell).powf(GRAVITY_BETA)) as f32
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
