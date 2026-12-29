//! **Per-field world digest by four routes** -- refactor gate GT-world (`REFACTOR_PLAN.md` §2, step G0-b of R2-0,
//! owner approval Ruling LC item 12). An ignored harness that prints one FNV-1a digest per field of the generated
//! [`cartalith_engine::WorldState`] and per field of [`CivData`], for the same world reached four ways, so a refactor
//! step that moves, splits or re-orders code can be checked to move no field on any route.
//!
//! **Why here, in `src/`, and not `tests/world_digest.rs` as the plan's command names it.** `cartalith-godot` is a
//! `cdylib` only, so an integration test cannot link it, and `CivData`, `KeptCiv`, `compute_civilisation`, `civ_merge`
//! and `civ_from_project` are private to this crate. The harness is therefore a `#[cfg(test)]` module of the library,
//! exactly as `device_stage_bench` (GT-bench) is, and the gate's command is
//! `cargo test --release -p cartalith-godot --lib world_digest::world_digest -- --exact --ignored --nocapture
//! --test-threads 1` (without `--exact` the filter also runs `world_digest_flip_isolation`, the harness's own check).
//!
//! **The world** (every choice is GT-bench's, so the fresh route is the R0-gated world): `params::defaults()` (the
//! app's table, every ruled divergence on) through `with_call_args` at seed 12345, 800 km, 2048 x 1311 (the New World
//! dialog's default width, `RESOLUTION_DEFAULT_INDEX`, and region frame, `reference_grid_h`), `use_gpu` off so the
//! digest does not depend on this PC's GPU. `resolve_peak` is **not** applied, as GT-bench does not apply it (the New
//! World dialog's `generate_sized` does); `world_structure` is off in `params::defaults()`, so the belt and orogeny
//! branch is not on this route (GT-coast covers it). `WD_GW`/`WD_SEED` override the grid width and seed for a quicker
//! look; the gate uses neither. The route also prints `BENCHCHECK`, GT-bench's own combined digest recomputed from this
//! world, so a run shows on its face that the fresh route is the gated world.
//!
//! **The four routes**, each printed as `WDIG|<route>|<field>|<digest>`:
//! 1. `fresh`: `generate_terrain` then `compute_civilisation` as `WorldGen::absorb` runs them (no default name style,
//!    so `absorb`'s culture and continent-name tail is a no-op, as in the app by default).
//! 2. `keep`: SG-02's keep path -- `KeptCiv` from the fresh layer, `compute_civilisation` with it, then `civ_merge`
//!    in `CivRebuild::Downstream`, as `WorldGen::civ_rebuild` drives "Recompute civilisation". Before it, the old
//!    layer gets user-made state in the six fields that arm carries across (`seed_carried_state`), so a dropped
//!    carry-over line moves `keep|civ.<field>`; a freshly built layer would hold values the rebuild makes again.
//! 3. `open`: a save and reopen through the real archive writer and reader
//!    (`project_bridge::save_and_reopen_for_tests`, which names what it does not reach).
//! 4. `ops.*`: the post-generation operations in a session's order, over the keep route's layer: `ops.erode` (the real
//!    Erode op with its recompute, `erode_bridge`), `ops.sculpt` (one Mountains stroke committed through
//!    `SculptEditor::commit`, the river locks written back as `sculpt_commit` writes them, then `recompute_stale`),
//!    `ops.sea` (the live sea level moved by 0.005: `mark_sea_move` and the drawn classification copied into
//!    `CivData::water_bodies`, as `set_sea_level_live` does, with no recompute), `ops.recompute` (`recompute_stale`, as
//!    "Recompute now" runs it).
//!
//! **Not reached** (they live in `#[func]` bodies on `WorldGen`, which need a Godot runtime): the undo/ledger pushes,
//! the paint clear under a sculpt, the bake lock checks, `load_save`'s resets, `install_reopened_world`,
//! `civ_tools_for_reopen`, and every non-civ document of a save (including the name-styles document). Also not
//! exercised: the `Routes`, `Villages` and `Replace` merge modes; a civ rebuild after an op (the `ops.*` routes leave
//! civ stale); `world_structure` on (belts) and `use_gpu` on. Routes are **not** compared with each other: a save
//! carries fewer fields than a generated world holds, and those differ by design.
//!
//! **Digest encoding** (`MISTAKES.md`, "Write a digest that answers"): floats by their exact bits, every sequence
//! length-prefixed, every `Option` and absence tagged so `None` never hashes like an empty value, hash containers
//! sorted by key first (their iteration order is per process), structured records by their `Debug` text (Rust prints a
//! float's shortest round-trip form, so distinct values give distinct text). `WorldState`, `CivData`, the geology
//! column and the channel record are destructured with no `..`, so a field added to any of them stops this file
//! compiling until it is digested.
//!
//! **The gate must never** assert a digest value: it is the comparison of two runs' output (GT-world against G0-k's
//! record). It asserts only that each route produced every line and that the world is not empty.
//!
//! **[`the_civ_layer_at_the_apps_settings_is_as_recorded`] does compare values**, and runs in the ordinary suite (RR-4,
//! 2026-12-28; `LARGE_ITEM_RULINGS.md` Ruling LE): the same civ lines, for three small worlds at the app's own settings,
//! against `tests/fixtures/civ_record_app.txt`. The golden tests of `cartalith-civ` call its functions one by one, some with
//! arguments the app no longer passes; this one runs them as the app does, all together.

use crate::{civ_merge, coarse_ocean_wind_fields, compute_civilisation, CivData, CivRebuild, KeptCiv};
use cartalith_engine::staleness::{pipeline_stage_graph, recompute_stale, PipelineStage};
use cartalith_engine::{Geology, WorldParams, WorldState};
use std::fmt::Debug;
use std::sync::Arc;

/// FNV-1a 64 (Fowler-Noll-Vo; the published offset basis and prime), the hash `device_stage_bench` and
/// `coast_detail.rs` already use for their digests.
struct Fnv(u64);

impl Fnv {
    /// A fresh hash at FNV-1a's published 64-bit offset basis.
    fn new() -> Self {
        Fnv(0xcbf2_9ce4_8422_2325)
    }
    /// Folds `b` in, byte by byte (FNV-1a: xor, then multiply by the published prime).
    fn bytes(&mut self, b: &[u8]) {
        for &x in b {
            self.0 ^= u64::from(x);
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    /// Folds a sequence length in as eight little-endian bytes, so `[]` and `[0]` never collide.
    fn len(&mut self, n: usize) {
        self.bytes(&(n as u64).to_le_bytes());
    }
}

/// A value folded into a digest. Numbers by their exact little-endian bytes (floats by bits), sequences
/// length-prefixed, `Option` tagged.
trait Dig {
    /// Folds this value into `h`. A present value always folds something, so absence stays distinct.
    fn dig(&self, h: &mut Fnv);
}

/// Implements [`Dig`] for each listed integer type by its exact little-endian bytes, so every bit reaches the
/// digest; floats are not listed here (their impls fold `to_bits`).
macro_rules! dig_num {
    ($($t:ty),*) => {$(
        impl Dig for $t {
            fn dig(&self, h: &mut Fnv) {
                h.bytes(&self.to_le_bytes());
            }
        }
    )*};
}
dig_num!(u8, u16, i16, i32, u32, i64, u64);

impl Dig for f32 {
    fn dig(&self, h: &mut Fnv) {
        h.bytes(&self.to_bits().to_le_bytes());
    }
}
impl Dig for f64 {
    fn dig(&self, h: &mut Fnv) {
        h.bytes(&self.to_bits().to_le_bytes());
    }
}
impl Dig for bool {
    fn dig(&self, h: &mut Fnv) {
        h.bytes(&[u8::from(*self)]);
    }
}
impl Dig for str {
    fn dig(&self, h: &mut Fnv) {
        h.len(self.len());
        h.bytes(self.as_bytes());
    }
}
impl Dig for String {
    fn dig(&self, h: &mut Fnv) {
        self.as_str().dig(h);
    }
}
impl<T: Dig> Dig for [T] {
    fn dig(&self, h: &mut Fnv) {
        h.len(self.len());
        for v in self {
            v.dig(h);
        }
    }
}
impl<T: Dig> Dig for Vec<T> {
    fn dig(&self, h: &mut Fnv) {
        self.as_slice().dig(h);
    }
}
impl<T: Dig + ?Sized> Dig for &T {
    fn dig(&self, h: &mut Fnv) {
        (**self).dig(h);
    }
}
impl<T: Dig + ?Sized> Dig for Arc<T> {
    fn dig(&self, h: &mut Fnv) {
        (**self).dig(h);
    }
}
impl<T: Dig> Dig for Option<T> {
    fn dig(&self, h: &mut Fnv) {
        match self {
            None => h.bytes(&[0]),
            Some(v) => {
                h.bytes(&[1]);
                v.dig(h);
            }
        }
    }
}

/// A structured record folded in by its `Debug` text.
struct Dbg<'a, T: ?Sized>(&'a T);
impl<T: Debug + ?Sized> Dig for Dbg<'_, T> {
    fn dig(&self, h: &mut Fnv) {
        format!("{:?}", self.0).dig(h);
    }
}

/// One digest line: the field's name and its digest.
type Lines = Vec<(String, u64)>;

/// Appends `name`'s digest line: `v` folded into a fresh [`Fnv`]. Never folds two fields into one line.
fn put(out: &mut Lines, name: &str, v: &(impl Dig + ?Sized)) {
    let mut h = Fnv::new();
    v.dig(&mut h);
    out.push((name.to_string(), h.0));
}

/// One digest per field of `ws`, the geology column and the channel record by their own fields. Exhaustive by
/// destructuring: a new `WorldState` field fails to compile here.
fn world_lines(ws: &WorldState) -> Lines {
    let WorldState {
        sea_level,
        field,
        plate_id,
        boundary_mask,
        stress_field,
        age_field,
        resistance_field,
        crust_field,
        boundary_type,
        shear_field,
        volcanic_field,
        impact_field,
        temperature,
        rainfall,
        flow_discharge,
        integrated_drainage,
        routing_roughness,
        basin_routing,
        channels,
        stream_order,
        river_mask,
        river_floor,
        gpu_stages_used,
        geology,
        volcanoes,
        volcanoes_aged,
        sea_floor_settled,
    } = ws;
    let mut d = Lines::new();
    put(&mut d, "ws.sea_level", sea_level);
    put(&mut d, "ws.field", field);
    put(&mut d, "ws.plate_id", plate_id);
    put(&mut d, "ws.boundary_mask", boundary_mask);
    put(&mut d, "ws.stress_field", stress_field);
    put(&mut d, "ws.age_field", age_field);
    put(&mut d, "ws.resistance_field", resistance_field);
    put(&mut d, "ws.crust_field", crust_field);
    put(&mut d, "ws.boundary_type", boundary_type);
    put(&mut d, "ws.shear_field", shear_field);
    put(&mut d, "ws.volcanic_field", volcanic_field);
    put(&mut d, "ws.impact_field", impact_field);
    put(&mut d, "ws.temperature", temperature);
    put(&mut d, "ws.rainfall", rainfall);
    put(&mut d, "ws.flow_discharge", flow_discharge);
    put(&mut d, "ws.integrated_drainage", integrated_drainage);
    put(&mut d, "ws.routing_roughness", routing_roughness);
    put(&mut d, "ws.basin_routing", basin_routing);
    // The channel record by its own fields; `None` (no carve) tags every one of them absent.
    let ch = channels.as_ref().map(|c| {
        let cartalith_hydrology::ChannelResult { recv, chan, slope, intensity } = c;
        (recv, chan, slope, intensity)
    });
    put(&mut d, "ws.channels.recv", &ch.map(|c| c.0));
    put(&mut d, "ws.channels.chan", &ch.map(|c| c.1));
    put(&mut d, "ws.channels.slope", &ch.map(|c| c.2));
    put(&mut d, "ws.channels.intensity", &ch.map(|c| c.3));
    put(&mut d, "ws.stream_order", stream_order);
    put(&mut d, "ws.river_mask", river_mask);
    put(&mut d, "ws.river_floor", river_floor);
    put(&mut d, "ws.gpu_stages_used", gpu_stages_used);
    // The geology column by its own fields; an absent column digests its reason under `ws.geology` and tags every
    // sub-field absent, so "no column" never reads like an empty one.
    match geology {
        Geology::Column(c) => {
            let cartalith_terrain::geology::GeologyColumn { rock_top, rock_sub, contact, regolith, volcanic_setting, construction, painted } = &**c;
            put(&mut d, "ws.geology", "column");
            put(&mut d, "ws.geology.rock_top", &Some(rock_top));
            put(&mut d, "ws.geology.rock_sub", &Some(rock_sub));
            put(&mut d, "ws.geology.contact", &Some(contact));
            put(&mut d, "ws.geology.regolith", &Some(regolith));
            put(&mut d, "ws.geology.volcanic_setting", &Some(volcanic_setting));
            put(&mut d, "ws.geology.construction", &Some(Dbg(construction)));
            put(&mut d, "ws.geology.painted", &Some(painted));
        }
        Geology::Absent(a) => {
            put(&mut d, "ws.geology", &format!("absent {a:?}"));
            for k in ["rock_top", "rock_sub", "contact", "regolith", "volcanic_setting", "construction", "painted"] {
                put(&mut d, &format!("ws.geology.{k}"), &None::<u8>);
            }
        }
    }
    put(&mut d, "ws.volcanoes", &volcanoes.as_ref().map(|v| Dbg(v.as_slice())));
    put(&mut d, "ws.volcanoes_aged", volcanoes_aged);
    put(&mut d, "ws.sea_floor_settled", sea_floor_settled);
    d
}

/// One digest per field of `civ`. Exhaustive by destructuring, like [`world_lines`]. `village_tids` and
/// `place_extras` are hash containers, so they are sorted by key before they are folded in.
fn civ_lines(civ: &CivData) -> Lines {
    let CivData {
        rock_column,
        settlements,
        ways,
        sea_routes,
        road_edges,
        territory,
        provinces,
        province_list,
        provinces_follow_terrain,
        continents,
        trade_balances,
        explanations,
        water_bodies,
        next_tid,
        timeline,
        year,
        territory_year,
        names_tracked,
        dens,
        faction_roster,
        religions,
        place_extras,
        village_tids,
        belief,
        belief_seed_key,
        // Not digested: it is a copy of `settlements` and of the roster as generated, both digested above, and a line for
        // it would move this gate's recorded output for no generated value. FX-08a's own tests cover it.
        places: _,
    } = civ;
    let mut d = Lines::new();
    put(&mut d, "civ.rock_column", rock_column);
    put(&mut d, "civ.settlements", &Dbg(settlements));
    put(&mut d, "civ.ways", &Dbg(ways));
    put(&mut d, "civ.sea_routes", &Dbg(sea_routes));
    put(&mut d, "civ.road_edges", &Dbg(road_edges));
    put(&mut d, "civ.territory", territory);
    put(&mut d, "civ.provinces", provinces);
    put(&mut d, "civ.province_list", &Dbg(province_list));
    put(&mut d, "civ.provinces_follow_terrain", provinces_follow_terrain);
    put(&mut d, "civ.continents", &Dbg(continents));
    put(&mut d, "civ.trade_balances", &Dbg(trade_balances));
    // `SettlementExplanation` derives nothing, so its fields are read by destructuring (exhaustive, like the rest).
    let ex: Vec<String> = explanations
        .iter()
        .map(|e| {
            let crate::SettlementExplanation { suit, elevation, coast_dist_cells, coast_reach, river_order, river_reach, flow, travel_cost, biome } = e;
            let b = |v: f32| v.to_bits();
            format!(
                "{suit:?}|{:x}|{:x}|{:x}|{river_order}|{:x}|{:x}|{:x}|{biome}",
                b(*elevation),
                b(*coast_dist_cells),
                b(*coast_reach),
                b(*river_reach),
                b(*flow),
                b(*travel_cost)
            )
        })
        .collect();
    put(&mut d, "civ.explanations", &ex);
    put(&mut d, "civ.water_bodies", water_bodies);
    put(&mut d, "civ.next_tid", next_tid);
    put(&mut d, "civ.timeline", &Dbg(timeline));
    put(&mut d, "civ.year", year);
    put(&mut d, "civ.territory_year", territory_year);
    put(&mut d, "civ.names_tracked", names_tracked);
    put(&mut d, "civ.dens", dens);
    put(&mut d, "civ.faction_roster", &Dbg(faction_roster));
    put(&mut d, "civ.religions", &Dbg(religions));
    let mut extras: Vec<(&u64, &crate::civ_roster_bridge::PlaceExtras)> = place_extras.0.iter().collect();
    extras.sort_by_key(|(k, _)| **k);
    put(&mut d, "civ.place_extras", &Dbg(&extras));
    let mut tids: Vec<u64> = village_tids.iter().copied().collect();
    tids.sort_unstable();
    put(&mut d, "civ.village_tids", &tids);
    put(&mut d, "civ.belief", &Dbg(belief));
    put(&mut d, "civ.belief_seed_key", belief_seed_key);
    d
}

/// One digest line per parameter, `params.<path of the field>`, off the struct's pretty `Debug` text, so a new switch adds its own
/// line and moves no other. The unnamed parts of a value (an array's elements, an enum's payload) share their field's line, in
/// order. Must cover every field: it takes whatever `Debug` prints and names none.
fn param_lines(p: &WorldParams) -> Lines {
    let mut text: Vec<(String, String)> = Vec::new();
    // The struct's own opening line is the first of the stack, and not part of a name.
    let mut stack: Vec<String> = Vec::new();
    for l in format!("{p:#?}").lines().map(str::trim) {
        let (name, value) = l.split_once(": ").unwrap_or(("", l));
        if matches!(l.trim_end_matches(','), "}" | "]" | ")") {
            stack.pop();
            continue;
        }
        let path: Vec<&str> = stack.iter().skip(1).map(String::as_str).chain([name]).filter(|s| !s.is_empty()).collect();
        let key = format!("params.{}", path.join("."));
        let opens = l.ends_with(['{', '[', '(']);
        if opens {
            stack.push(name.to_string());
        }
        // A struct's opening line says nothing of its own; any other line is a value or part of one.
        if opens && l.ends_with('{') {
            continue;
        }
        match text.iter_mut().find(|(k, _)| *k == key) {
            Some((_, v)) => *v += value,
            None => text.push((key, value.to_string())),
        }
    }
    text.iter().map(|(k, v)| { let mut d = Lines::new(); put(&mut d, k, v.as_str()); d.remove(0) }).collect()
}

/// Every line of one route: the parameters it ran under, the world, and the civ layer (`civ` absent is one
/// tagged line, never an empty set).
fn route_lines(p: &WorldParams, ws: &WorldState, civ: Option<&CivData>) -> Lines {
    let mut d = Lines::new();
    d.extend(param_lines(p));
    d.extend(world_lines(ws));
    match civ {
        Some(c) => d.extend(civ_lines(c)),
        None => put(&mut d, "civ", "absent"),
    }
    d
}

/// Prints a route's lines as `WDIG|<route>|<field>|<digest>` and their count; the gate compares this output.
fn print_route(route: &str, lines: &Lines) {
    for (k, v) in lines {
        println!("WDIG|{route}|{k}|{v:016x}");
    }
    println!("WDIG_COUNT|{route}|{}", lines.len());
}

/// The app's world at `gw` (GT-bench's recipe; see the module doc).
fn app_params(gw: usize, seed: i32) -> WorldParams {
    let gh = crate::reference_grid_h(gw, false);
    let mut p = crate::with_call_args(crate::params::defaults(), seed, 800.0, gw, gh);
    p.use_gpu = false;
    p
}

/// `compute_civilisation` as `WorldGen::absorb` calls it for a new world: the default roster cultures, auto-populate,
/// no forced lakes.
fn fresh_civ(p: &WorldParams, ws: &WorldState) -> CivData {
    let (o, w) = coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, p.world, ws.sea_level, ws.sea_floor_settled, p);
    compute_civilisation(ws, p.gw, p.gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], None, (&o, &w), None, p.lake_balance, p.lake_inflow_fill)
}

/// Gives `civ` non-default values in the six fields `civ_merge(Downstream)` moves from the old layer to the
/// rebuilt one, so that GT-world's `keep` route fails if one of those carry-over lines is dropped. Each value
/// differs from what `compute_civilisation` builds for the same world: faction 1 is renamed, one timeline
/// snapshot is recorded at year 1 (the layer's own settlements and ways, no territory), `year` is set to 1,
/// one custom religion is created, the first settlement gets a place-editor history, and `names_tracked`
/// is cleared (fresh layers set it). Returns a one-line summary for the log. It must only be called on
/// the old layer before the merge, never on a route's digested layer, or it would hide the fresh values.
fn seed_carried_state(civ: &mut CivData) -> String {
    let row = civ.faction_roster.0.get_mut(1).expect("a seeded roster has faction 1");
    row.name = "Digest Renamed Faction".to_string();
    civ.timeline.push(cartalith_civ::timeline::TimelineSnapshot {
        year: 1,
        territory: cartalith_civ::timeline::TerritoryFrame::empty(),
        settlements: civ.settlements.clone(),
        ways: civ.ways.clone(),
        collapse_flags: std::collections::BTreeMap::new(),
        record: Default::default(),
    });
    civ.year = 1;
    let rid = civ
        .religions
        .create("Digest Faith", cartalith_civ::roster::CIV_RELIGIONS[1].0, (10, 20, 30), "GT-world carry-over seed")
        .expect("a valid custom religion on an empty library");
    let tid = civ.settlements.first().expect("the app world has settlements").tid;
    civ.place_extras.0.entry(tid).or_default().history = "GT-world carry-over seed".to_string();
    assert!(civ.names_tracked, "a freshly built layer tracks its names, so clearing it is a change");
    civ.names_tracked = false;
    format!("roster[1]=renamed timeline={} year={} religion={rid} place_extras[{tid}] names_tracked=false", civ.timeline.len(), civ.year)
}

/// An integer environment override (`WD_GW`, `WD_SEED`), or `default` when unset or unparsable; the gate sets none.
fn env_or(key: &str, default: usize) -> usize {
    std::env::var(key).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

/// GT-world: the four routes' digest lines. Protects every generated field and every civ field against an unintended
/// change by a refactor step (the gate compares this output with G0-k's record). Asserts only completeness: each
/// route prints the fresh route's full set of lines, the world is non-empty and each operation did something.
#[test]
#[ignore = "refactor gate GT-world: prints per-field digests over four routes; asserts no digest value"]
fn world_digest() {
    cartalith_engine::ensure_thread_pool();
    let p = app_params(env_or("WD_GW", 2048), env_or("WD_SEED", 12345) as i32);
    let n = p.gw * p.gh;
    println!("CONFIG gw={} gh={} seed={} km={} use_gpu={}", p.gw, p.gh, p.tect.seed, p.map_width_km, p.use_gpu);

    // Route 1: fresh generate.
    let mut ws = cartalith_engine::generate_terrain(&p);
    let fresh = fresh_civ(&p, &ws);
    assert_eq!(ws.field.len(), n, "the world has a field");
    assert!(!fresh.settlements.is_empty(), "premise: the default world places settlements");
    let fresh_lines = route_lines(&p, &ws, Some(&fresh));
    print_route("fresh", &fresh_lines);
    // GT-bench's own combined digest (`device_stage_bench`), from this world, printed so a run shows it is the gated one.
    {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        let fold = |mut h: u64, b: &[u8]| {
            for &x in b {
                h ^= u64::from(x);
                h = h.wrapping_mul(0x0000_0100_0000_01b3);
            }
            h
        };
        for f in [&*ws.field, &*ws.temperature, &*ws.rainfall, &*ws.flow_discharge] {
            for x in f {
                h = fold(h, &x.to_bits().to_le_bytes());
            }
        }
        if let Some(rm) = ws.river_mask.as_ref() {
            h = fold(h, rm);
        }
        let mut hc = 0xcbf2_9ce4_8422_2325u64;
        for s in &fresh.settlements {
            hc = fold(hc, format!("{s:?}").as_bytes());
        }
        for wy in &fresh.ways {
            hc = fold(hc, format!("{wy:?}").as_bytes());
        }
        println!("BENCHCHECK terrain={h:016x} civ={hc:016x} settlements={} ways={}", fresh.settlements.len(), fresh.ways.len());
    }
    let expect = fresh_lines.len();

    // Route 3 (before the keep path consumes the fresh layer): save and reopen.
    let open = crate::project_bridge::save_and_reopen_for_tests(&p, &ws, Some(&fresh));
    println!("OPEN geology={} warnings={:?}", open.geology, open.warnings);
    let open_ws = open.ws.as_ref().expect("a generated world's archive carries the substrate");
    let open_lines = route_lines(&open.params, open_ws, open.civ.as_ref());
    assert_eq!(open_lines.len(), expect, "the open route printed every line");
    print_route("open", &open_lines);
    drop(open);

    // Route 2: the keep path, as `civ_rebuild(CivRebuild::Downstream)` drives it.
    //
    // First the old layer is given the user-made state `civ_merge`'s Downstream arm carries across
    // (timeline, year, roster, religions, place extras, names_tracked). A freshly built layer holds each
    // at a value `compute_civilisation` would build again, so without this a dropped carry-over line
    // survives the gate (the R2-0 lane A verifier's roster mutant did). Each value is one a session can
    // make: a renamed faction, a recorded year, a custom religion, a place-editor entry, and a layer
    // whose hand-given names are not tracked. It runs after the fresh and open digests, so those two
    // routes still digest the plain generated layer.
    let mut fresh = fresh;
    println!("KEEP_SEEDED {}", seed_carried_state(&mut fresh));
    let (o, w) = coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, p.world, ws.sea_level, ws.sea_floor_settled, &p);
    let keep = KeptCiv {
        rock_column: fresh.rock_column,
        seed_villages: false,
        settlements: fresh.settlements.clone(),
        next_tid: fresh.next_tid,
        village_tids: fresh.village_tids.clone(),
        way_tids: cartalith_civ::timeline::civ_way_tid_index(&fresh.ways, &fresh.settlements),
    };
    let cultures = fresh.faction_roster.cultures();
    let computed = compute_civilisation(
        &ws, p.gw, p.gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &cultures, Some(keep), (&o, &w), None, p.lake_balance, p.lake_inflow_fill,
    );
    drop(cultures);
    let (mut civ, rederived) = civ_merge(CivRebuild::Downstream, computed, fresh);
    assert!(rederived, "Downstream re-derives the whole layer from the kept settlements");
    let keep_lines = route_lines(&p, &ws, Some(&civ));
    assert_eq!(keep_lines.len(), expect);
    print_route("keep", &keep_lines);

    // Route 4: post-generation operations, in a session's order, over the keep route's layer.
    let t = crate::sculpt_bridge::SCULPT_TILE_SIZE;
    let mut stages = pipeline_stage_graph(p.gw.div_ceil(t) * p.gh.div_ceil(t));
    let eo = cartalith_engine::erode_op::ErodeOpts::default();
    let (s, report) = crate::erode_bridge::erode_with_recompute_for_tests(&mut stages, &p, &mut ws, &eo);
    println!("OPS erode cells_changed={} ran={:?} still_stale={:?}", s.cells_changed, report.ran, report.still_stale);
    assert!(s.cells_changed > 0, "the Erode op changed the field");
    let lines = route_lines(&p, &ws, Some(&civ));
    assert_eq!(lines.len(), expect);
    print_route("ops.erode", &lines);

    // One Mountains stroke across the map's middle row (16 points from 35 % to 65 % of the width), committed as
    // `WorldGen::sculpt_commit` commits it.
    let mut ed = crate::sculpt_bridge::SculptEditor::new(p.gw, p.gh, ws.river_mask.clone(), ws.river_floor.clone(), p.tect.seed as u32);
    ed.begin_stroke(Default::default()).expect("a plain stroke");
    for k in 0..16 {
        let x = p.gw as f64 * (0.35 + 0.30 * k as f64 / 15.0);
        ed.add_point(cartalith_terrain::sculpt::Point { x, y: p.gh as f64 * 0.5 }, None);
    }
    ed.end_stroke(ws.sea_level).expect("the stroke has points");
    let sea = ws.sea_level;
    let summary = ed.commit(Arc::make_mut(&mut ws.field).as_mut_slice(), sea, "sculpt");
    ws.river_mask = Some(crate::valley_shade::mark_sculpt_locks(ws.river_mask.as_deref(), ws.river_floor.as_deref(), &ed.water.river_mask, &ed.water.river_floor));
    ws.river_floor = Some(ed.water.river_floor.clone());
    let nt = stages.tile_count();
    stages.mark_changed_tiles(PipelineStage::Height.id(), summary.pass.tiles_marked.iter().copied().filter(|&t| t < nt), "sculpt");
    let report = recompute_stale(&mut stages, &p, &mut ws);
    println!("OPS sculpt stamps_applied={} tiles={} ran={:?}", summary.pass.stamps_applied, summary.pass.tiles_marked.len(), report.ran);
    assert!(summary.pass.stamps_applied > 0, "the stroke was applied");
    let lines = route_lines(&p, &ws, Some(&civ));
    assert_eq!(lines.len(), expect);
    print_route("ops.sculpt", &lines);

    // The live sea level, as `set_sea_level_live` moves it: the level, the stage marks and the civ water copy.
    let level = (ws.sea_level + 0.005).clamp(0.0, 1.0);
    ws.sea_level = level;
    crate::sea_live_bridge::mark_sea_move(&mut stages);
    let balance = crate::render::LakeBalanceInputs::when(p.lake_balance, p.lake_inflow_fill, Some(&ws.flow_discharge), &ws.temperature);
    let class = crate::sea_live_bridge::water_bodies_at(&ws.field, &ws.rainfall, p.gw, p.gh, level, p.world, None, ws.volcanoes.as_deref().map(|v| v.as_slice()), balance).classification;
    assert_eq!(class.len(), civ.water_bodies.len(), "the civ water copy is refreshed as the app refreshes it");
    civ.water_bodies.copy_from_slice(&class);
    let mut p_sea = p.clone();
    p_sea.sea_level = level;
    let lines = route_lines(&p_sea, &ws, Some(&civ));
    assert_eq!(lines.len(), expect);
    print_route("ops.sea", &lines);

    // "Recompute now" after the move: the stale climate re-runs at the new level.
    let report = recompute_stale(&mut stages, &p_sea, &mut ws);
    println!("OPS recompute ran={:?} still_stale={:?}", report.ran, report.still_stale);
    assert!(report.ran.contains(&"climate"), "the sea move left climate stale and the recompute ran it");
    let lines = route_lines(&p_sea, &ws, Some(&civ));
    assert_eq!(lines.len(), expect);
    print_route("ops.recompute", &lines);
}

/// Protects the whole civilisation layer as the app makes it: places, names, people, roads, sea lanes, borders, provinces,
/// trade, belief and the rest, one digest a field, for a region, a wrapped planet of islands, and a world without World
/// Structure. The red line names the world and the fields that moved. A step that is meant to move one writes the record
/// again (`CIV_RECORD_WRITE=1`) and says so; any other finds its mistake here. A new field of a listed record moves its line
/// too, because records are digested by their `Debug` text. MUTATION: 0.5 for the 0.4 in the spread of a town's people
/// (`name_and_populate_settlements_with_rng`), or 1.5 for the diagonal of the sea's time grid; both red. **What it cannot see:** two
/// rules of the villages, how far a road draws them (`road_falloff`) and the step onto the map's river (`river_constraint`),
/// move no village on any of 64 worlds of this size; `cartalith-civ`'s unit tests hold their formulas.
#[test]
fn the_civ_layer_at_the_apps_settings_is_as_recorded() {
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/civ_record_app.txt");
    let (region, planet) = ((256, crate::reference_grid_h(256, false)), (256, 128));
    let mut got = String::new();
    for (name, archetype, seed, km, (gw, gh)) in [
        ("region", Some("earth"), 2026, 500.0, region),
        ("planet", Some("archipelago"), 4242, 40_075.0, planet),
        ("classic", None, 12345, 500.0, region),
    ] {
        let mut p = crate::with_call_args(crate::params::defaults(), seed, km, gw, gh);
        p.use_gpu = false;
        p.world = name == "planet";
        if p.world {
            (p.climate.lat_n, p.climate.lat_s) = (90.0, -90.0);
        }
        if let Some(a) = archetype {
            p.world_structure = crate::archetype_knobs_str(a).expect("a known archetype");
        }
        cartalith_engine::resolve_peak(&mut p);
        let civ = fresh_civ(&p, &cartalith_engine::generate_terrain(&p));
        // A layer with nothing in it would hash to a steady value too. The two regions were picked for their villages (at 800 km
        // most have three or fewer); a planet's cells are too wide for any.
        let count = [civ.settlements.len(), civ.ways.len(), civ.sea_routes.len(), civ.village_tids.len()];
        println!("{name}: {count:?} places, ways, sea lanes, villages");
        assert!(count[0] >= 10 && count[1] > 0 && count[2] > 0 && (count[3] > 5 || p.world), "{name}: an empty layer: {count:?}");
        got += &format!("== {name}\n");
        for (k, v) in civ_lines(&civ) {
            got += &format!("{k}|{v:016x}\n");
        }
    }
    if std::env::var_os("CIV_RECORD_WRITE").is_some() {
        std::fs::write(file, &got).expect("write the record");
    }
    let want = std::fs::read_to_string(file).expect("the committed record").replace('\r', "");
    let mut world = "";
    let mut moved = Vec::new();
    for (g, w) in got.lines().zip(want.lines()) {
        world = g.strip_prefix("== ").unwrap_or(world);
        if g != w {
            moved.push(format!("{world}: {g}, recorded {w}"));
        }
    }
    assert!(moved.is_empty() && got.lines().count() == want.lines().count(), "the civ layer moved:\n{}", moved.join("\n"));
}

/// Protects the parameter lines: one per field with its own name, a changed switch moves its own line only, and every top-level
/// field of `WorldParams` has one. MUTATION: fold the nested structs under their first field (drop `chain([name])`); red.
#[test]
fn a_changed_parameter_moves_its_own_line_only() {
    let p = app_params(64, 12345);
    let base = param_lines(&p);
    let names: std::collections::BTreeSet<&str> = base.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(names.len(), base.len(), "a name twice");
    let mut nested = p.clone();
    nested.tect.orogen_relief = !nested.tect.orogen_relief;
    for (q, want) in [(WorldParams { geology_karst: !p.geology_karst, ..p.clone() }, "params.geology_karst"), (nested, "params.tect.orogen_relief")] {
        let moved: Vec<String> = base.iter().zip(param_lines(&q)).filter(|(a, b)| **a != *b).map(|(a, _)| a.0.clone()).collect();
        assert_eq!(moved, [want]);
    }
    // The pretty text indents a top-level field by four spaces.
    for l in format!("{p:#?}").lines().filter(|l| l.starts_with("    ") && !l.starts_with("     ") && l.contains(": ")) {
        let key = format!("params.{}", l.trim().split(": ").next().unwrap_or(""));
        assert!(names.iter().any(|n| *n == key || n.starts_with(&format!("{key}."))), "{key} has no line");
    }
}

/// Protects the GT-world harness itself (`MISTAKES.md`, "Write a digest that answers"; the G0-b mutant): flipping one
/// element of one field changes **exactly** that field's digest line and no other, and undoing the flip restores every
/// line. Every digest line has a flip, except the `params.` ones (not world fields) and the `ws.geology` variant tag (switching
/// column and absence moves its sub-lines by design). Run on a small app world (384 wide, seed 12345) because the
/// property is the harness's, not the world's; a field that is empty on that world is reported as not flipped, and at
/// least 80 % must flip. Ignored with the harness it guards.
#[test]
#[ignore = "refactor gate GT-world's own isolation check (G0-b mutant); seconds in release"]
fn world_digest_flip_isolation() {
    // One flip: `undo` false applies it, true reverses it. `false` back means the field is empty here (not flipped).
    type F = fn(&mut WorldState, &mut CivData, bool) -> bool;
    /// The lowest bit of element 0 of a float grid (its own inverse).
    fn xf(v: &mut [f32]) -> bool {
        v.first_mut().map(|x| *x = f32::from_bits(x.to_bits() ^ 1)).is_some()
    }
    /// The lowest bit of element 0 of an integer grid (its own inverse).
    fn xb<T: std::ops::BitXorAssign + From<u8>>(v: &mut [T]) -> bool {
        v.first_mut().map(|x| *x ^= T::from(1u8)).is_some()
    }
    /// A record list: push a copy of the first record, or pop it again.
    fn dup<T: Clone>(v: &mut Vec<T>, undo: bool) -> bool {
        if v.is_empty() {
            return false;
        }
        if undo {
            v.pop();
        } else {
            v.push(v[0].clone());
        }
        true
    }
    /// A string list: push a marker, or pop it again.
    fn mark(v: &mut Vec<String>, undo: bool) -> bool {
        if undo {
            v.pop();
        } else {
            v.push("flip".into());
        }
        true
    }
    let flips: Vec<(&str, F)> = vec![
        ("ws.sea_level", |w, _, _| {
            w.sea_level = f64::from_bits(w.sea_level.to_bits() ^ 1);
            true
        }),
        ("ws.field", |w, _, _| xf(Arc::make_mut(&mut w.field).as_mut_slice())),
        ("ws.plate_id", |w, _, _| xb(&mut w.plate_id)),
        ("ws.boundary_mask", |w, _, _| xb(&mut w.boundary_mask)),
        ("ws.stress_field", |w, _, _| xf(&mut w.stress_field)),
        ("ws.age_field", |w, _, _| xf(Arc::make_mut(&mut w.age_field).as_mut_slice())),
        ("ws.resistance_field", |w, _, _| xf(Arc::make_mut(&mut w.resistance_field).as_mut_slice())),
        ("ws.crust_field", |w, _, _| xf(Arc::make_mut(&mut w.crust_field).as_mut_slice())),
        ("ws.boundary_type", |w, _, _| xb(&mut w.boundary_type)),
        ("ws.shear_field", |w, _, _| xf(&mut w.shear_field)),
        ("ws.volcanic_field", |w, _, _| xf(Arc::make_mut(&mut w.volcanic_field).as_mut_slice())),
        ("ws.impact_field", |w, _, _| xf(&mut w.impact_field)),
        ("ws.temperature", |w, _, _| xf(Arc::make_mut(&mut w.temperature).as_mut_slice())),
        ("ws.rainfall", |w, _, _| xf(Arc::make_mut(&mut w.rainfall).as_mut_slice())),
        ("ws.flow_discharge", |w, _, _| xf(Arc::make_mut(&mut w.flow_discharge).as_mut_slice())),
        ("ws.integrated_drainage", |w, _, _| {
            w.integrated_drainage = !w.integrated_drainage;
            true
        }),
        ("ws.routing_roughness", |w, _, _| w.routing_roughness.as_mut().map(|r| *r ^= 1).is_some()),
        ("ws.basin_routing", |w, _, _| {
            w.basin_routing = !w.basin_routing;
            true
        }),
        ("ws.channels.recv", |w, _, _| w.channels.as_mut().is_some_and(|c| xb(&mut c.recv))),
        ("ws.channels.chan", |w, _, _| w.channels.as_mut().is_some_and(|c| xb(&mut c.chan))),
        ("ws.channels.slope", |w, _, _| w.channels.as_mut().is_some_and(|c| xf(&mut c.slope))),
        ("ws.channels.intensity", |w, _, _| w.channels.as_mut().is_some_and(|c| xf(&mut c.intensity))),
        ("ws.stream_order", |w, _, _| w.stream_order.as_mut().is_some_and(|v| xb(v))),
        ("ws.river_mask", |w, _, _| w.river_mask.as_mut().is_some_and(|v| xb(v))),
        ("ws.river_floor", |w, _, _| w.river_floor.as_mut().is_some_and(|v| xf(v))),
        ("ws.gpu_stages_used", |w, _, u| mark(&mut w.gpu_stages_used, u)),
        ("ws.geology.rock_top", |w, _, _| w.geology.column_mut().is_some_and(|c| xb(&mut c.rock_top))),
        ("ws.geology.rock_sub", |w, _, _| w.geology.column_mut().is_some_and(|c| xb(&mut c.rock_sub))),
        ("ws.geology.contact", |w, _, _| w.geology.column_mut().is_some_and(|c| xf(&mut c.contact))),
        ("ws.geology.regolith", |w, _, _| w.geology.column_mut().is_some_and(|c| xf(&mut c.regolith))),
        ("ws.geology.volcanic_setting", |w, _, _| w.geology.column_mut().is_some_and(|c| xb(&mut c.volcanic_setting))),
        ("ws.geology.construction", |w, _, _| {
            use cartalith_terrain::geology::{Construction, ConstructionSkip};
            w.geology.column_mut().is_some_and(|c| {
                c.construction = match c.construction {
                    Construction::Off => Construction::Skipped(ConstructionSkip::WorldStructureOn),
                    Construction::Skipped(ConstructionSkip::WorldStructureOn) => Construction::Off,
                    _ => return false,
                };
                true
            })
        }),
        ("ws.geology.painted", |w, _, u| {
            // Absent (as generated) becomes an empty mask and back; a painted mask flips a cell.
            w.geology.column_mut().is_some_and(|c| match (&mut c.painted, u) {
                (p @ None, false) => {
                    *p = Some(Vec::new());
                    true
                }
                (p @ Some(_), true) if p.as_ref().is_some_and(|v| v.is_empty()) => {
                    *p = None;
                    true
                }
                (Some(v), _) => xb(v),
                (None, true) => false,
            })
        }),
        ("ws.volcanoes", |w, _, _| {
            w.volcanoes.as_mut().is_some_and(|v| Arc::make_mut(v).first_mut().map(|e| e.cx = f64::from_bits(e.cx.to_bits() ^ 1)).is_some())
        }),
        ("ws.volcanoes_aged", |w, _, _| {
            w.volcanoes_aged = !w.volcanoes_aged;
            true
        }),
        ("ws.sea_floor_settled", |w, _, _| {
            w.sea_floor_settled = !w.sea_floor_settled;
            true
        }),
        ("civ.settlements", |_, c, _| c.settlements.first_mut().map(|s| s.pop ^= 1).is_some()),
        ("civ.ways", |_, c, u| dup(&mut c.ways, u)),
        ("civ.sea_routes", |_, c, u| dup(&mut c.sea_routes, u)),
        ("civ.road_edges", |_, c, u| dup(&mut c.road_edges, u)),
        ("civ.territory", |_, c, _| xb(&mut c.territory)),
        ("civ.provinces", |_, c, _| xb(&mut c.provinces)),
        ("civ.province_list", |_, c, u| dup(&mut c.province_list, u)),
        ("civ.provinces_follow_terrain", |_, c, _| {
            c.provinces_follow_terrain = !c.provinces_follow_terrain;
            true
        }),
        ("civ.continents", |_, c, u| dup(&mut c.continents, u)),
        ("civ.trade_balances", |_, c, u| dup(&mut c.trade_balances, u)),
        ("civ.explanations", |_, c, _| c.explanations.first_mut().map(|e| e.elevation = f32::from_bits(e.elevation.to_bits() ^ 1)).is_some()),
        ("civ.water_bodies", |_, c, _| xb(&mut c.water_bodies)),
        ("civ.next_tid", |_, c, _| {
            c.next_tid ^= 1;
            true
        }),
        ("civ.timeline", |_, c, u| dup(&mut c.timeline, u)),
        ("civ.year", |_, c, _| {
            c.year ^= 1;
            true
        }),
        ("civ.territory_year", |_, c, u| {
            c.territory_year = match (c.territory_year, u) {
                (Some(y), _) if y != i64::MIN => Some(y ^ 1),
                (None, false) => Some(i64::MIN),
                (_, true) | (Some(_), false) => None,
            };
            true
        }),
        ("civ.names_tracked", |_, c, _| {
            c.names_tracked = !c.names_tracked;
            true
        }),
        ("civ.dens", |_, c, _| xf(&mut c.dens)),
        ("civ.faction_roster", |_, c, u| dup(&mut c.faction_roster.0, u)),
        ("civ.religions", |_, c, u| {
            // The library's own constructor with its id counter moved up one, and back (`from_saved` floors the
            // counter at one past the largest id, so only an increase is guaranteed to move it).
            let rows = c.religions.defs().to_vec();
            let next = if u { c.religions.next_id() - 1 } else { c.religions.next_id() + 1 };
            c.religions = cartalith_civ::religion_library::ReligionLibrary::from_saved(next, rows).0;
            true
        }),
        ("civ.place_extras", |_, c, u| {
            if u {
                c.place_extras.0.remove(&u64::MAX);
            } else {
                c.place_extras.0.insert(u64::MAX, Default::default());
            }
            true
        }),
        ("civ.village_tids", |_, c, u| {
            if u {
                c.village_tids.remove(&u64::MAX);
            } else {
                c.village_tids.insert(u64::MAX);
            }
            true
        }),
        ("civ.belief", |_, c, u| dup(&mut c.belief, u)),
        ("civ.belief_seed_key", |_, c, u| mark(&mut c.belief_seed_key, u)),
    ];

    let p = app_params(384, 12345);
    let mut ws = cartalith_engine::generate_terrain(&p);
    let mut civ = fresh_civ(&p, &ws);
    let reference = route_lines(&p, &ws, Some(&civ));
    let expected: Vec<&str> = reference.iter().map(|(k, _)| k.as_str()).filter(|k| !k.starts_with("params.") && *k != "ws.geology").collect();
    assert_eq!(flips.iter().map(|(k, _)| *k).collect::<Vec<_>>(), expected, "one flip per digest line, in line order");
    let (mut flipped, mut skipped) = (0usize, Vec::new());
    for (label, f) in &flips {
        if !f(&mut ws, &mut civ, false) {
            skipped.push(*label);
            continue;
        }
        let after = route_lines(&p, &ws, Some(&civ));
        let changed: Vec<&str> = reference.iter().zip(&after).filter(|(a, b)| a.1 != b.1).map(|(a, _)| a.0.as_str()).collect();
        assert_eq!(changed, vec![*label], "flipping {label} must change exactly its own line");
        assert!(f(&mut ws, &mut civ, true), "{label}: the undo applies");
        assert_eq!(route_lines(&p, &ws, Some(&civ)), reference, "undoing {label} restores every line");
        println!("FLIP|{label}|changed exactly its own line");
        flipped += 1;
    }
    println!("FLIP flipped={flipped} of {} not flipped (empty on this world): {skipped:?}", flips.len());
    assert!(flipped * 10 >= flips.len() * 8, "at least 80 % of the fields were flippable on this world");
}
