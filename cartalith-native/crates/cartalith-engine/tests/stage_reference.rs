//! **Nine worlds at the app's own settings, recorded** (RR-4, 2026-12-28; `LARGE_ITEM_RULINGS.md` Ruling LE): for each, every stage's
//! trace line and every `WorldState` field's digest, in `fixtures/stage_reference_app.txt`, every value from `params::defaults`
//! ([`app_worlds`]). The records of the HTML's order and of the app's settings of 2026-12-21 stood beside it until RR-5.
//!
//! The finished worlds are compared in the ordinary suite: at these settings the generation calls no maths of the platform
//! (`cartalith-civ/tests/no_platform_maths.rs`), so the record holds on every device. The traces need the `stage-trace`
//! feature. Run from `cartalith-native/`:
//!
//! ```text
//! cargo test --release -p cartalith-engine --features stage-trace --test stage_reference -- --ignored --nocapture
//! ```
//!
//! **The invariants on a generated world** (the last section, `CAUSAL_ORDER_DESIGN.md` §4.4) run in the ordinary suite too: they
//! compare a world with itself or with another of the same process, so no record is in them.
//!
//! `STAGE_REFERENCE_WRITE=1` with `--exact traced::stage_reference_traces_app` rewrites the record. That is a re-baseline: only a
//! step that is allowed to move a generated value may do it. A step that only moves a stage
//! may too, once each world's lines compare equal sorted (`refactor-r1.5-c1-2026-12-22/order_only.py`).
//!
//! The invariants' own worlds need the app's code paths, not its exact values. [`app`] therefore names the terrain switches
//! `params::defaults` turns on, as of 2026-12-21, and must not follow later changes to it.

use cartalith_engine::{generate_terrain, resolve_peak, WorldParams, WorldState, WorldStructureParams};

/// The committed record: `== <world>`, then that world's `STAGE_TRACE|` lines, then one `WORLD|<field>|<digest>` line
/// per `WorldState` field.
const RECORD_APP: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/stage_reference_app.txt");

/// The region grid: the app's 2 048 x 1 311 at an eighth, so a world takes well under a second in release.
const REGION: (usize, usize) = (256, 164);
/// The wrapped planet's grid (GT-coast's 2 048 x 1 024 at an eighth).
const PLANET: (usize, usize) = (256, 128);

/// The Earth-like World Structure archetype, the values `cartalith-godot/tests/coast_detail.rs` measures on.
fn earth_like() -> WorldStructureParams {
    WorldStructureParams { enabled: true, continentality: 0.30, fragmentation: 0.50, tectonic_energy: 0.60, ocean_depth: 0.60, hotspot_density: 0.20 }
}

/// The golden switches: the reference's own order and every port switch off.
fn golden(seed: i32) -> WorldParams {
    WorldParams::defaults(REGION.0, REGION.1, seed)
}

/// The app's terrain switches over the golden parameters (see the module doc), on a map `km` wide.
fn app(seed: i32, km: f64) -> WorldParams {
    let mut p = golden(seed);
    p.map_width_km = km;
    p.crater.physical_model = true;
    (p.integrate_drainage, p.rough_routing, p.basin_routing) = (true, true, true);
    (p.peak_auto, p.peak_earth, p.ws_tect_editable) = (true, true, false);
    (p.hypsometry_earth, p.hypsometry_ii, p.hypsometry_il, p.hypsometry_ki, p.hypsometry_kq) = (true, true, true, true, true);
    (p.passes.glacial, p.passes.glacial_ela) = (true, true);
    (p.geology_model, p.geology_karst, p.geology_carve) = (true, true, true);
    p.climate.rain_bspline = true;
    let t = &mut p.tect;
    (t.narrow_plate_base_blur, t.orogen_relief, t.orogen_gully_irregular, t.boundary_crossing_number, t.high_ceiling) = (true, true, true, true, true);
    (t.planet_window, t.belt_zones, t.belt_folds, t.belt_causal, t.belt_sheets, t.belt_rock) = (true, true, true, true, true, true);
    let v = &mut p.volc;
    (v.exclude_transform, v.edifice_model, v.morphometry, v.cinder_grid_law, v.cinder_floor_cull, v.fill_edifice_pits) = (true, true, true, true, true, true);
    (v.dry_active_craters, v.lava_bench, v.super_scalloped_rim, v.maar_water_sites) = (true, true, true, true);
    (v.kind_dome, v.kind_caldera, v.kind_maar, v.kind_supervolcano, v.kind_flood_basalt) = (true, true, true, true, true);
    p
}

/// [`app`] with World Structure on: the worlds the New World dialog makes.
fn app_ws(seed: i32, km: f64) -> WorldParams {
    WorldParams { world_structure: earth_like(), ..app(seed, km) }
}

/// Every manual erosion op on, as generation-time passes, with the resistance update they feed.
fn all_passes(mut p: WorldParams) -> WorldParams {
    let q = &mut p.passes;
    (q.velocity, q.glacial, q.coastal, q.hillslope, q.sediment_fill, q.tidal_flats) = (true, true, true, true, true, true);
    q.evolve_cycles = 2;
    p.tect.dynamic_lithology = true;
    p
}

/// Worlds at the app's own settings: `params::defaults`, sized and with the peak resolved as the New World dialog does it, each
/// with the one thing changed that its name says. They reach both belt tiers, the planet, ice, the rock passes, a world without a
/// carve and many volcanoes, and every pass a user can turn on.
///
/// Must never name a switch of `params::defaults` to set it to the value it has there: a record of the app follows the app.
fn app_worlds() -> Vec<(&'static str, WorldParams)> {
    let own = |seed: i32, km: f64, change: &dyn Fn(&mut WorldParams)| {
        let mut p = cartalith_engine::params::defaults();
        (p.gw, p.gh, p.tect.seed, p.map_width_km, p.use_gpu) = (REGION.0, REGION.1, seed, km, false);
        change(&mut p);
        resolve_peak(&mut p);
        p
    };
    let ws = |p: &mut WorldParams| p.world_structure = earth_like();
    vec![
        // The New World dialog's worlds: a narrow window, a wide one, the wrapped planet.
        ("own_800", own(12345, 800.0, &ws)),
        ("own_3200", own(12345, 3200.0, &ws)),
        ("own_planet", own(4242, 40_075.0, &|p| {
            ws(p);
            (p.gw, p.gh, p.world) = (PLANET.0, PLANET.1, true);
            (p.climate.lat_n, p.climate.lat_s) = (90.0, -90.0);
        })),
        // World Structure off: `params::defaults` as it stands.
        ("own_classic", own(12345, 800.0, &|_| ())),
        // The rock processes with construction, and every pass a user can add.
        ("own_rock", own(31337, 800.0, &|p| {
            *p = all_passes(p.clone());
            (p.geology_processes, p.relief_model, p.geo_age) = (true, true, 2.0);
        })),
        // No carve, every pass.
        ("own_no_carve", own(12345, 800.0, &|p| {
            ws(p);
            *p = WorldParams { carve_rivers: false, ..all_passes(p.clone()) };
        })),
        // Ice over the land.
        ("own_ice", own(810_621, 800.0, &|p| {
            ws(p);
            (p.climate.lat_n, p.climate.lat_s) = (85.0, 65.0);
        })),
        // Many volcanoes, every kind among them.
        ("own_volcanoes", own(4242, 400.0, &|p| (p.volc.count, p.volc.kinds_force_rare) = (40, true))),
        // A close map of old ground: lava benches on its shores, and craters, which the young ground of the others has none of.
        ("own_close", own(4242, 150.0, &|p| (p.volc.count, p.volc.kinds_force_rare, p.crater.surface_age_myr) = (40, true, 4000.0))),
    ]
}

/// One `WORLD|<field>|<digest>` line per `WorldState` field: FNV-1a 64 over the field's `Debug` text, which prints a
/// float in its shortest round-trip form, so any changed bit but a NaN's payload shows. Destructured with no `..`, so a
/// new field stops this file compiling. Must never leave a field out.
fn world_lines(ws: &WorldState) -> Vec<String> {
    /// FNV-1a 64 (the published offset basis and prime) of a value's `Debug` text.
    fn dig(v: &dyn std::fmt::Debug) -> String {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for b in format!("{v:?}").bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        format!("{h:016x}")
    }
    let WorldState {
        sea_level, field, plate_id, boundary_mask, stress_field, age_field, resistance_field, crust_field, boundary_type, shear_field,
        volcanic_field, impact_field, temperature, rainfall, flow_discharge, integrated_drainage, routing_roughness, basin_routing, channels,
        stream_order, river_mask, river_floor, gpu_stages_used, geology, volcanoes,
        // A copy of the switch `volc.age_weathering`, not a thing a stage makes: `volcanoes` and `field` show what it did.
        volcanoes_aged: _,
        // Likewise a copy of `sea_floor_earth`: `field` shows what it did.
        sea_floor_settled: _,
    } = ws;
    // `ChannelResult` has no `Debug`; its own fields, again with no `..`.
    let channels = channels.as_ref().map(|c| {
        let cartalith_hydrology::ChannelResult { recv, chan, slope, intensity } = c;
        (recv, chan, slope, intensity)
    });
    macro_rules! lines {
        ($($f:ident),* $(,)?) => { vec![$(format!("WORLD|{}|{}", stringify!($f), dig(&$f))),*] };
    }
    lines!(
        sea_level, field, plate_id, boundary_mask, stress_field, age_field, resistance_field, crust_field, boundary_type, shear_field,
        volcanic_field, impact_field, temperature, rainfall, flow_discharge, integrated_drainage, routing_roughness, basin_routing, channels,
        stream_order, river_mask, river_floor, gpu_stages_used, geology, volcanoes,
    )
}

/// The lines of the record `file` for `world` that start with `prefix`. Panics if there are none, so a missing world is
/// never read as an empty, equal one.
fn recorded(file: &str, world: &str, prefix: &str) -> Vec<String> {
    let text = std::fs::read_to_string(file).expect("the committed record");
    let head = format!("== {world}");
    let v: Vec<String> = text
        .lines()
        .skip_while(|l| *l != head)
        .skip(1)
        .take_while(|l| !l.starts_with("== "))
        .filter(|l| l.starts_with(prefix))
        .map(str::to_string)
        .collect();
    assert!(!v.is_empty(), "no {prefix} lines recorded for {world}");
    v
}

/// The first line where `got` and `want` differ, by its stage or field name, or `None`.
fn first_difference(got: &[String], want: &[String]) -> Option<String> {
    if let Some((g, w)) = got.iter().zip(want).find(|(g, w)| g != w) {
        return Some(format!("got  {g}\nwant {w}"));
    }
    (got.len() != want.len()).then(|| format!("{} lines, recorded {}", got.len(), want.len()))
}

/// `p`'s world, its trace lines (if the feature is on) kept out of the test's output.
fn generate(p: &WorldParams) -> WorldState {
    #[cfg(feature = "stage-trace")]
    return cartalith_terrain::stage_trace::capture(|| generate_terrain(p)).0;
    #[cfg(not(feature = "stage-trace"))]
    generate_terrain(p)
}

/// Protects every field of a finished world at the app's own settings: the heights, plates, climate, water, ice, rock and
/// volcanoes of nine small worlds, bit for bit. In the ordinary suite (see the module doc). A step that is meant to move a
/// generated value writes the record again and says so; any other finds its mistake here. MUTATION: drop
/// `passes::tidal_flats` from `tails::tail`; red.
#[test]
fn worlds_at_the_apps_settings_are_as_recorded() {
    compare_worlds("STAGE_REFERENCE_APP", RECORD_APP, app_worlds());
}

/// Fails unless every one of `worlds` equals its lines in the record `file`; prints `<tag> <world> ok` for each that does.
fn compare_worlds(tag: &str, file: &str, worlds: Vec<(&'static str, WorldParams)>) {
    let mut red = Vec::new();
    for (name, p) in worlds {
        match first_difference(&world_lines(&generate(&p)), &recorded(file, name, "WORLD|")) {
            Some(d) => red.push(format!("{name}: {d}")),
            None => println!("{tag} {name} ok"),
        }
    }
    assert!(red.is_empty(), "worlds moved:\n{}", red.join("\n"));
}

/// The half of the gate that needs the `stage-trace` feature.
#[cfg(feature = "stage-trace")]
mod traced {
    use super::*;
    use cartalith_terrain::stage_trace::capture;

    /// `p`'s trace lines and world lines.
    fn run(p: &WorldParams) -> (Vec<String>, Vec<String>) {
        let (ws, trace) = capture(|| generate_terrain(p));
        (trace, world_lines(&ws))
    }

    /// The stage a trace line names, `<function> <stage>`.
    fn stage(line: &str) -> String {
        line.split('|').skip(1).take(2).collect::<Vec<_>>().join(" ")
    }

    /// Protects the order and the output of every stage of a world at the app's own settings, against the record
    /// (GT-trace). With `STAGE_REFERENCE_WRITE` set it writes the record instead.
    #[test]
    #[ignore = "a refactor gate (needs the stage-trace feature); run with --ignored"]
    fn stage_reference_traces_app() {
        compare_traces("STAGE_REFERENCE_APP_TRACE", RECORD_APP, app_worlds());
    }

    /// Fails unless every trace of `worlds` equals the record `file`'s; prints `<tag> <world> ok` for each that does. With
    /// `STAGE_REFERENCE_WRITE` set it writes that record instead.
    fn compare_traces(tag: &str, file: &str, worlds: Vec<(&'static str, WorldParams)>) {
        if std::env::var_os("STAGE_REFERENCE_WRITE").is_some() {
            let mut out = String::new();
            for (name, p) in worlds {
                let (trace, world) = run(&p);
                out += &format!("== {name}\n{}\n{}\n", trace.join("\n"), world.join("\n"));
            }
            std::fs::write(file, out).expect("write the record");
            println!("wrote {file}");
            return;
        }
        let mut red = Vec::new();
        for (name, p) in worlds {
            let (trace, _) = run(&p);
            match first_difference(&trace, &recorded(file, name, "STAGE_TRACE|")) {
                Some(d) => red.push(format!("{name}: {d}")),
                None => println!("{tag} {name} ok ({} lines)", trace.len()),
            }
        }
        assert!(red.is_empty(), "stages moved:\n{}", red.join("\n"));
    }

    /// One row of a reach table: what it is about, the world, and the one change.
    type Flip = (&'static str, &'static str, fn(&mut WorldParams));

    /// Makes each row's change to its world, prints the first stage that moves, and gives back the rows whose finished world
    /// is still the one in the record `file`.
    fn unreached(file: &str, worlds: Vec<(&'static str, WorldParams)>, rows: Vec<Flip>) -> Vec<&'static str> {
        let base: std::collections::HashMap<&str, WorldParams> = worlds.into_iter().collect();
        let mut dead = Vec::new();
        for (what, world, flip) in rows {
            let mut p = base[world].clone();
            flip(&mut p);
            let (trace, lines) = run(&p);
            let moved: Vec<String> =
                trace.iter().zip(recorded(file, world, "STAGE_TRACE|")).filter(|(g, w)| *g != w).map(|(g, _)| stage(g)).collect();
            let fields = lines.iter().zip(recorded(file, world, "WORLD|")).filter(|(g, w)| *g != w).count();
            println!("REACH|{what}|{world}|first={}|stages={}|fields={fields}", moved.first().map_or("none", String::as_str), moved.len());
            if fields == 0 {
                dead.push(what);
            }
        }
        dead
    }

    /// Protects the record's worlds themselves: a branch no world reaches is a branch the gate cannot see. Every switch and pass that
    /// a saved project or a user can set moves a world of [`app_worlds`]: each row changes one, and the finished world must move, not
    /// only the parameter echo of a stage (`ran=`).
    #[test]
    #[ignore = "a measurement of the record's reach; run with --ignored"]
    fn every_switch_reaches_a_world_at_the_apps_settings() {
        let rows: Vec<Flip> = vec![
            ("World Structure", "own_800", |p| p.world_structure.enabled = false),
            ("rough routing", "own_800", |p| p.rough_routing = false),
            ("basin routing", "own_800", |p| p.basin_routing = false),
            ("integrated drainage", "own_800", |p| p.integrate_drainage = false),
            ("warp", "own_classic", |p| p.tect.warp = 0.0),
            ("narrow base blur", "own_classic", |p| p.tect.narrow_plate_base_blur = false),
            ("orogen relief", "own_classic", |p| p.tect.orogen_relief = false),
            ("high ceiling", "own_classic", |p| p.tect.high_ceiling = false),
            ("land remap", "own_classic", |p| p.hypsometry_earth = false),
            ("dynamic lithology", "own_rock", |p| p.tect.dynamic_lithology = false),
            ("volcanoes", "own_classic", |p| p.volc.count = 0),
            ("volcano provinces", "own_classic", |p| p.volc.provinces = false),
            ("transform exclusion", "own_classic", |p| p.volc.exclude_transform = false),
            ("edifice model", "own_classic", |p| p.volc.edifice_model = false),
            ("morphometry", "own_classic", |p| p.volc.morphometry = false),
            ("cinder grid law", "own_800", |p| p.volc.cinder_grid_law = false),
            ("edifice pit fill", "own_classic", |p| p.volc.fill_edifice_pits = false),
            ("supervolcano", "own_volcanoes", |p| p.volc.kind_supervolcano = false),
            ("calderas", "own_volcanoes", |p| p.volc.kind_caldera = false),
            ("domes", "own_volcanoes", |p| p.volc.kind_dome = false),
            ("maars", "own_volcanoes", |p| p.volc.kind_maar = false),
            ("flood basalt", "own_volcanoes", |p| p.volc.kind_flood_basalt = false),
            ("dry craters", "own_volcanoes", |p| p.volc.dry_active_craters = false),
            ("lava benches", "own_close", |p| p.volc.lava_bench = false),
            ("craters", "own_close", |p| p.crater.surface_age_myr = 100.0),
            ("physical craters", "own_classic", |p| p.crater.physical_model = false),
            ("rock processes", "own_rock", |p| p.geology_processes = false),
            ("construction", "own_rock", |p| p.relief_model = false),
            ("geological clock", "own_rock", |p| p.geo_age = 1.0),
            ("karst", "own_800", |p| p.geology_karst = false),
            ("currents", "own_classic", |p| p.climate.currents = false),
            ("rain upsample", "own_classic", |p| p.climate.rain_bspline = false),
            ("carve", "own_classic", |p| p.carve_rivers = false),
            ("light pass", "own_classic", |p| p.streak.skip_light_pass = true),
            ("channel carve", "own_classic", |p| p.streak.skip_channel_carve = true),
            ("uplift", "own_rock", |p| p.stream.uplift = 0.002),
            ("velocity", "own_no_carve", |p| p.passes.velocity = false),
            ("glacial", "own_ice", |p| p.passes.glacial = false),
            ("glacial, ELA against share", "own_ice", |p| p.passes.glacial_ela = false),
            ("coastal", "own_rock", |p| p.passes.coastal = false),
            ("coastal without a carve", "own_no_carve", |p| p.passes.coastal = false),
            ("hillslope", "own_no_carve", |p| p.passes.hillslope = false),
            ("evolve cycles", "own_rock", |p| p.passes.evolve_cycles = 0),
            ("sediment fill", "own_rock", |p| p.passes.sediment_fill = false),
            ("tidal flats", "own_no_carve", |p| p.passes.tidal_flats = false),
        ];
        let dead = unreached(RECORD_APP, app_worlds(), rows);
        assert!(dead.is_empty(), "no world at the app's settings reaches: {dead:?}");
    }
}

/// **The invariants, checked on a world that was run.** The graph cannot see whether a stage did what it declares; these read the
/// finished world.
mod invariants {
    use super::*;
    use cartalith_engine::{climate_params_for, refresh_climate, weather_params_for};

    /// The app's 1 600 km world: belts, ice, rivers, volcanoes and a held coast on one small map.
    fn small() -> WorldParams {
        let mut p = app_ws(31337, 1600.0);
        resolve_peak(&mut p);
        p
    }

    /// Protects I-2: on every river cell the recorded floor is the height of the returned land, so the water is drawn in the bed.
    /// MUTATION: run S22 behind the carve; red.
    #[test]
    fn i2_the_river_floor_is_the_land() {
        let ws = generate(&small());
        let (mask, floor) = (ws.river_mask.expect("rivers"), ws.river_floor.expect("rivers"));
        let rivers: Vec<usize> = (0..mask.len()).filter(|&i| mask[i] != 0).collect();
        assert!(rivers.len() > 500, "only {} river cells: nothing was checked", rivers.len());
        let off = rivers.iter().filter(|&&i| floor[i].to_bits() != ws.field[i].to_bits()).count();
        assert_eq!(off, 0, "I-2: {off} of {} river cells left their recorded floor", rivers.len());
    }

    /// Protects I-3: the stored climate and discharge are the returned land's own, with the ice on and with every pass off. The
    /// second world is the one a refresh under a condition would miss.
    /// MUTATION: put K6 under `if p.passes.any()`; red.
    #[test]
    fn i3_the_stored_climate_is_the_lands_own() {
        let mut no_ice = small();
        no_ice.passes.glacial = false;
        for (name, p) in [("ice", small()), ("no pass", no_ice)] {
            let ws = generate(&p);
            let (mut t, mut r, mut q) = (Vec::new(), Vec::new(), Vec::new());
            let sea = ws.sea_level;
            refresh_climate(&p, sea, &ws.field, &climate_params_for(&p, sea), &weather_params_for(&p, sea), &mut t, &mut r, &mut q);
            for (what, new, kept) in [("temperature", &t, &ws.temperature), ("rainfall", &r, &ws.rainfall), ("discharge", &q, &ws.flow_discharge)] {
                assert!(*new == **kept, "I-3: {name}: the stored {what} is not the returned land's");
            }
        }
    }

    /// How deep each cell of a returned world lies under the level water leaves it at, m, over four neighbours: a flood from the sea and
    /// the map's edge (the water map's own rule of what is a hollow).
    fn hollow_m(p: &WorldParams, ws: &WorldState) -> Vec<f64> {
        use std::cmp::Reverse;
        let (w, h, f) = (p.gw, p.gh, &ws.field);
        let key = |v: f32| (f64::from(v) * 1e9) as i64;
        let mut level = vec![f32::NAN; w * h];
        let mut heap = std::collections::BinaryHeap::new();
        for i in 0..w * h {
            let edge = i / w == 0 || i / w == h - 1 || (!p.world && (i % w == 0 || i % w == w - 1));
            if edge || f64::from(f[i]) < ws.sea_level {
                level[i] = f[i];
                heap.push(Reverse((key(f[i]), i)));
            }
        }
        while let Some(Reverse((_, i))) = heap.pop() {
            let (x, y) = (i % w, i / w);
            for (nx, ny) in [((x + w - 1) % w, y), ((x + 1) % w, y), (x, y.wrapping_sub(1)), (x, y + 1)] {
                let j = ny.wrapping_mul(w).wrapping_add(nx);
                if ny < h && level[j].is_nan() {
                    level[j] = f[j].max(level[i]);
                    heap.push(Reverse((key(level[j]), j)));
                }
            }
        }
        (0..w * h).map(|i| f64::from(level[i] - f[i]) * p.peak_m / (1.0 - ws.sea_level)).collect()
    }

    /// Protects Ruling LC items 31 and 38 on worlds that were run: no bed the carve cut is itself a closed hollow. A hollow whose
    /// lowest ground the carve did not cut is a lake or a dry basin the river crosses, and may be. A region, a close map, an ice
    /// world's neighbour in size and a wrapped planet. Reported in metres, and 3 m are let pass: a held coast lies one metre above
    /// the sea and a carved mouth up to two and a half. MUTATION: `carve_channel_network` for the carve in `river_carve`; red.
    #[test]
    fn no_river_bed_is_a_closed_hollow() {
        let mut shut = Vec::new();
        let mut beds = 0;
        for (seed, km) in [(31337, 1600.0), (555, 3200.0), (4242, 150.0), (1999, 400.0), (2718, 40_075.0)] {
            let mut p = if km < 800.0 { app(seed, km) } else { app_ws(seed, km) };
            resolve_peak(&mut p);
            let ws = generate(&p);
            let mask = ws.river_mask.as_ref().expect("rivers");
            beds += mask.iter().filter(|m| **m != 0).count();
            let deep = hollow_m(&p, &ws);
            // The lowest cell of a hollow: closed, and no neighbour lies lower.
            let w = p.gw;
            for i in (0..w * p.gh).filter(|&i| mask[i] != 0 && deep[i] > 3.0) {
                let (x, y) = (i % w, i / w);
                let near = [y * w + (x + w - 1) % w, y * w + (x + 1) % w, y.saturating_sub(1) * w + x, (y + 1).min(p.gh - 1) * w + x];
                if near.iter().all(|&j| ws.field[j] >= ws.field[i]) {
                    shut.push((seed, x, y, deep[i].round()));
                }
            }
        }
        assert!(beds > 5000, "only {beds} carved cells: nothing was checked");
        assert!(shut.is_empty(), "{} closed beds: {:?}", shut.len(), &shut[..shut.len().min(12)]);
    }

    /// Protects the promise that one function serves generation and a recompute after an edit (`FR1.md` §5.4): on a world
    /// with no pass on, an edit, its undo and the recompute give back the generated temperature, rain and discharge bit for bit.
    /// MUTATION: K6 left out of the tail; red.
    #[test]
    fn a_recompute_after_an_undone_edit_gives_the_generated_climate() {
        use cartalith_engine::staleness::{pipeline_stage_graph, recompute_stale, PipelineStage};
        let mut p = small();
        p.passes.glacial = false;
        let made = generate(&p);
        let mut ws = generate(&p);
        let edit = |ws: &mut WorldState, land: Vec<f32>| {
            ws.field = land.into();
            let mut g = pipeline_stage_graph(1);
            g.mark_changed(PipelineStage::Height.id(), 0, "edit");
            recompute_stale(&mut g, &p, ws);
        };
        // A tenth of the height range cut off everywhere: every cell's climate moves.
        edit(&mut ws, made.field.iter().map(|h| h * 0.9).collect());
        assert!(ws.temperature != made.temperature && ws.flow_discharge != made.flow_discharge, "the edit moved nothing");
        edit(&mut ws, made.field.to_vec());
        assert!(ws.temperature == made.temperature && ws.rainfall == made.rainfall && ws.flow_discharge == made.flow_discharge, "the recompute gives another climate");
    }

    /// Protects Ruling DJ item 2, where a maar is dug before the rivers are traced: no river cell lies in a
    /// maar's crater. The worlds are close maps of 512 cells on which rivers did turn into maars before K4 took the vents off the
    /// traced land. Each is made with lava domes and without: both are switches the user is offered, and the water a maar is sited by
    /// must be known either way (C-2b). MUTATIONS: trace on `&st.field` instead of K4's land; `water_sites` reading the water only where `kind_dome` is
    /// on; red.
    #[test]
    fn no_river_runs_through_a_maar() {
        use cartalith_terrain::{volcano_kinds::MAAR_OUTER, EdificeKind::Maar};
        let (mut maars, mut wet) = (0, Vec::new());
        for (seed, km, dome) in [(1, 100.0), (4, 100.0), (12, 100.0), (11, 250.0), (17, 250.0)].into_iter().flat_map(|(s, k)| [(s, k, true), (s, k, false)]) {
            let mut p = app(seed, km);
            (p.gw, p.gh, p.volc.count, p.volc.kind_dome) = (512, 328, 80, dome);
            resolve_peak(&mut p);
            let ws = generate(&p);
            let chan = &ws.channels.as_ref().expect("rivers").chan;
            for e in ws.volcanoes.as_ref().expect("a table").iter().filter(|e| e.kind == Some(Maar)) {
                maars += 1;
                // The crater as `late_kinds` tests it: whole cells about the site's own cell.
                let inside = |i: usize| (((i % p.gw) as f64 - e.cx.trunc()).powi(2) + ((i / p.gw) as f64 - e.cy.trunc()).powi(2)).sqrt() <= e.r / MAAR_OUTER;
                wet.extend((0..chan.len()).filter(|&i| chan[i] != 0 && inside(i)).map(|i| (seed, dome, i)));
            }
        }
        assert!(maars >= 16, "only {maars} maars: nothing was checked");
        assert!(wet.is_empty(), "river cells in {maars} maars: {wet:?}");
    }

    /// Protects I-10 as Ruling IH means it: no cell that was land when the heights were settled (S12) is water in the
    /// returned world. The land of S12 is read off the same world with nothing after it: no carve, no pass, and a map without
    /// volcanoes or belt relief, whose late stages have nothing to move. MUTATION: drop S24's lift; red.
    #[test]
    fn i10_no_settled_land_ends_under_the_sea() {
        let mut p = app(12345, 800.0);
        (p.volc.count, p.tect.orogen_relief) = (0, false);
        resolve_peak(&mut p);
        let mut settled = WorldParams { carve_rivers: false, ..p.clone() };
        settled.passes.glacial = false;
        let settled = generate(&settled);
        let ws = generate(&p);
        assert_eq!(ws.sea_level, settled.sea_level, "one sea level");
        let dry = |w: &WorldState, i: usize| f64::from(w.field[i]) > w.sea_level;
        let land: Vec<usize> = (0..ws.field.len()).filter(|&i| dry(&settled, i)).collect();
        assert_eq!(land.iter().filter(|&&i| !dry(&ws, i)).count(), 0, "I-10: settled land under the sea");
        // The hold sets a cell one metre above the sea; with none there it did nothing and this checked nothing.
        let metre = (ws.sea_level + cartalith_terrain::geology::m_to_norm(1.0, ws.sea_level, p.peak_m)) as f32;
        let held = land.iter().filter(|&&i| ws.field[i] == metre).count();
        assert!(held > 0, "the hold lifted no cell of {}", land.len());
    }

    /// Protects I-8: the volcano table's order, because saves and the volcano index name a row by its place.
    /// The stamped volcanoes come first, the late kinds follow, and the flood basalt, if any, is last. MUTATION: append the flood basalt ahead
    /// of the late kinds; red.
    #[test]
    fn i8_the_volcano_table_keeps_its_order() {
        use cartalith_terrain::EdificeKind::{Dome, FloodBasalt, Maar};
        // A classic world with a dome and a flood basalt beside its cones.
        let mut p = app(31337, 800.0);
        resolve_peak(&mut p);
        let rank = |e: &cartalith_terrain::PlacedEdifice| match e.kind {
            Some(Dome | Maar) => 1,
            Some(FloodBasalt) => 2,
            _ => 0,
        };
        let t = generate(&p).volcanoes.expect("a table");
        assert!(t.iter().map(rank).is_sorted(), "a late row stands before a stamped one");
        assert!((0..3).all(|r| t.iter().any(|e| rank(e) == r)), "the world has all three sorts of row");
    }

    /// Protects every shape of world against S18's empty discharge ("not computed yet") being the one it keeps: with
    /// and without a carve, with and without a pass. MUTATION: K6 under `if p.carve_rivers`; red.
    #[test]
    fn no_world_keeps_an_uncomputed_climate() {
        for (carve, ice) in [(true, true), (true, false), (false, true), (false, false)] {
            let mut p = WorldParams { carve_rivers: carve, ..WorldParams::defaults(96, 64, 12345) };
            p.passes.glacial = ice;
            let ws = generate(&p);
            for f in [&ws.temperature, &ws.rainfall, &ws.flow_discharge] {
                assert_eq!(f.len(), 96 * 64, "carve {carve}, ice {ice}");
            }
        }
    }
}
