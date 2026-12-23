//! The project archive, end to end over a **real** generated world
//! (`SAVEFILE_COMPAT.md`, `DECISIONS.md` §7h).
//!
//! `cartalith-io`'s own tests prove the container, the slot registry and
//! the number handling; `project_bridge.rs`'s own tests prove the document
//! schemas round-trip. Neither exercises the seam between them — the
//! parameter block being *split* into `params.json`'s two views on the way
//! out and *rejoined* on the way in, over parameters a live generator
//! actually produced.
//!
//! That seam is where a save quietly stops regenerating the world it
//! describes, so this asserts the strongest available statement: the
//! restored parameters regenerate the same world bit-for-bit.
//!
//! `params.rs` comes in by `#[path]` — this crate is a `cdylib`, so there
//! is no rlib to link — the same pattern `save_round_trip.rs`,
//! `params_mapping.rs` and `golden_parity_render.rs` already use. The split
//! itself is written out again here rather than called, because
//! `project_bridge.rs` is `godot`-dependent throughout; `project_save`'s
//! own body is the one place it has to match.
#![allow(dead_code)]

// Ruling KH (test trim): `params` is compiled once, in this binary's main.rs, from `params.rs`.
use crate::params;

// The world substrate (`SAVEFILE_COMPAT.md` §8.3) -- free of `godot`, so it
// comes in the same way, and the harness below saves what a real save saves.
/// The world-substrate writer (`SAVEFILE_COMPAT.md` §8.3), included by path because this crate is a cdylib; used only by the measurement harness below.
// Ruling KH (test trim): `substrate` is compiled once, in this binary's main.rs, from `substrate.rs`.
use crate::substrate;
/// The geology-column writer (`SAVEFILE_COMPAT.md` §8.4), included by path for the same reason; used only by the measurement harness below.
// Ruling KH (test trim): `geology_save` is compiled once, in this binary's main.rs, from `geology_save.rs`.
use crate::geology_save;

use cartalith_engine::{generate_terrain, WorldParams, WorldState};
use cartalith_io::project::{ProjectWrite, Raster};

/// Builds the raster set a save writes from a generated world; the strahler order is clamped into `u8` and zero-filled if the world has none, mirroring the live save path. Must not invent data the world lacks.
fn fields_of(ws: &WorldState, n: usize) -> cartalith_io::SaveFields {
    cartalith_io::SaveFields {
        heightmap: ws.field.clone(),
        temperature: ws.temperature.clone(),
        rainfall: ws.rainfall.clone(),
        volcanic_field: ws.volcanic_field.as_ref().clone(),
        impact_field: ws.impact_field.clone(),
        strahler_order: match ws.stream_order.as_ref() {
            Some(order) => order.iter().map(|&o| o.clamp(0, 255) as u8).collect(),
            None => vec![0u8; n],
        },
    }
}

/// A non-square world with every stage really run — the shape a real export
/// has, and the one a row-major bug would survive on a square grid.
fn a_real_world() -> (WorldParams, WorldState) {
    let mut p = WorldParams::defaults(24, 15, 24601);
    p.map_width_km = 640.0;
    p.climate.lat_n = 62.0;
    p.climate.equator_temp = 27.0;
    p.tect.plates = 11;
    p.tect.blur_r = 21.0;
    p.volc.count = 24;
    p.peak_m = 5200.0;
    // R1.5's fixes are on in every world the app makes, whatever its save says (`params::R15_FIXES`).
    params::settle_fixes(&mut p, params::R15_FIXES);
    let ws = generate_terrain(&p);
    (p, ws)
}

/// `project_save`'s own split of `params::save_state` into the two views
/// `SAVEFILE_COMPAT.md` §13.1 defines.
fn split_params(p: &WorldParams) -> (serde_json::Value, serde_json::Value) {
    let mut state = params::save_state(p);
    let cartalith = state
        .as_object_mut()
        .and_then(|o| o.remove("cartalith"))
        .unwrap_or(serde_json::Value::Null);
    (cartalith, state)
}

/// Protects: a real generated non-square world survives write_project and read_project bit-exact (every raster, the extra raster, version 2, no warnings), and the restored parameters equal the originals and regenerate the same heightmap, so a save cannot quietly stop describing its own world. Also guards against all-zero output and checks the two `params.json` views are separate.
#[test]
fn a_real_world_survives_the_tree_and_regenerates_bit_for_bit() {
    let (p, ws) = a_real_world();
    let n = p.gw * p.gh;
    let fields = fields_of(&ws, n);
    let sp = cartalith_io::SaveParams {
        gw: p.gw,
        gh: p.gh,
        seed: p.tect.seed,
        map_width_km: p.map_width_km,
        sea_level: ws.sea_level,
        world: p.world,
        // Pre-provenance fixture: the archive shape a user's existing
        // save has, so the assertions below cover the absent case.
        origin: None,
        name: None,
    };

    let mut write = ProjectWrite::new(&sp, &fields);
    let (cartalith, reference) = split_params(&p);
    write.cartalith_params = cartalith;
    write.reference_params = reference;
    write.readme = Some(cartalith_io::DEFAULT_README.to_string());
    // A civ raster, so the extra-raster path is exercised over a real grid
    // rather than only over the synthetic ones in the unit tests.
    write.raster("rasters/territory.i32", Raster::I32((0..n).map(|i| (i % 7) as i32).collect()));
    write.document("entities/settlements.json", r#"{"next_id":1,"settlements":[]}"#);

    let mut buf = Vec::new();
    cartalith_io::write_project(std::io::Cursor::new(&mut buf), &write).expect("a real world should save");

    let back = cartalith_io::read_project(std::io::Cursor::new(&buf)).expect("a saved project should reopen");
    assert_eq!(back.layout, cartalith_io::Layout::Tree);
    assert_eq!(back.format_version, 3, "SAVEFILE_COMPAT.md §7: this build writes version 3");
    assert!(back.warnings.is_empty(), "{:?}", back.warnings);
    assert!(back.foreign.is_empty(), "{:?}", back.foreign.keys().collect::<Vec<_>>());

    // -- the world the renderer reads -------------------------------------
    assert_eq!(back.save.params, sp);
    // Bit-exact: a raster entry is a byte reinterpretation, not a second
    // computation, so anything short of equality is a format-handling bug
    // rather than floating-point drift.
    assert_eq!(*back.save.fields.heightmap, *ws.field, "heightmap");
    assert_eq!(*back.save.fields.temperature, *ws.temperature, "temperature");
    assert_eq!(*back.save.fields.rainfall, *ws.rainfall, "rainfall");
    assert_eq!(back.save.fields.volcanic_field, *ws.volcanic_field, "volcanic_field");
    assert_eq!(back.save.fields.impact_field, ws.impact_field, "impact_field");
    assert_eq!(back.save.fields.strahler_order, fields.strahler_order, "strahler_order");
    assert_eq!(
        back.raster("rasters/territory.i32"),
        Some(&Raster::I32((0..n).map(|i| (i % 7) as i32).collect()))
    );

    // "Watch for silently-empty golden output" (`CLAUDE.md`): a writer that
    // emitted `gw*gh` zeros would satisfy every equality above if the
    // generator had also produced zeros. It did not.
    assert!(back.save.fields.heightmap.iter().any(|&v| v > 0.0), "the heightmap should have real relief");
    assert!(back.save.fields.temperature.iter().any(|&v| v != 0.0), "temperature should be real");
    assert!(back.save.fields.rainfall.iter().any(|&v| v > 0.0), "rainfall should be real");
    assert!(back.save.fields.strahler_order.iter().any(|&v| v > 0), "strahler_order should have real channels");
    assert!(back.save.fields.heightmap.iter().all(|v| v.is_finite()), "no NaN may reach the file");

    // -- the settings, split into two views and rejoined -------------------
    let mut restored = params::defaults();
    let applied = params::apply_saved_state(&mut restored, &back.save.state);
    assert_eq!(applied, params::PARAMS.len(), "every parameter must survive the split and the rejoin");
    restored.gw = back.save.params.gw;
    restored.gh = back.save.params.gh;
    restored.tect.seed = back.save.params.seed;
    restored.map_width_km = back.save.params.map_width_km;
    assert_eq!(restored, p, "the restored parameters must equal the ones the world was generated from");
    assert_eq!(generate_terrain(&restored).field, ws.field, "the saved parameters must regenerate the same world");

    // Both views really are present and really are separate (§13.1).
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&buf)).unwrap();
    let params_json: serde_json::Value = {
        use std::io::Read;
        let mut e = archive.by_name("params.json").expect("params.json must be written");
        let mut s = String::new();
        e.read_to_string(&mut s).unwrap();
        serde_json::from_str(&s).unwrap()
    };
    assert!(params_json["cartalith"].is_object(), "the port's own dotted keys");
    assert!(params_json["reference"].is_object(), "the reference-named block");
    // ...and the grid is not repeated there. It lives in project.json alone.
    assert!(params_json.get("GW").is_none());
    assert!(params_json["reference"].get("cartalith").is_none(), "the two views must not nest");
}

/// Protects: the archive's entry names, the `.shuffled.` raster naming, the exact raw byte size of each raster (no header) and `project.json` being first are what `SAVEFILE_COMPAT.md` publishes, since a second implementation is written against them.
#[test]
fn the_tree_is_the_tree_the_specification_publishes() {
    // The entry names are the contract a second implementation is written
    // against, so they are asserted rather than assumed.
    let (p, ws) = a_real_world();
    let n = p.gw * p.gh;
    let fields = fields_of(&ws, n);
    let sp = cartalith_io::SaveParams {
        gw: p.gw,
        gh: p.gh,
        seed: p.tect.seed,
        map_width_km: p.map_width_km,
        sea_level: ws.sea_level,
        world: p.world,
        // Pre-provenance fixture: the archive shape a user's existing
        // save has, so the assertions below cover the absent case.
        origin: None,
        name: None,
    };
    let mut write = ProjectWrite::new(&sp, &fields);
    write.readme = Some(cartalith_io::DEFAULT_README.to_string());
    let mut buf = Vec::new();
    cartalith_io::write_project(std::io::Cursor::new(&mut buf), &write).unwrap();

    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&buf)).unwrap();
    let mut names: Vec<String> = (0..archive.len()).map(|i| archive.by_index(i).unwrap().name().unwrap().into_owned()).collect();
    names.sort();
    assert_eq!(
        names,
        vec![
            "README.md",
            "project.json",
            // `SAVEFILE_COMPAT.md` §8.2 (format_version 2): every 4-byte
            // raster under its `.shuffled.` name; the `u8` keeps its own.
            "rasters/heightmap.delta-shuffled.f32",
            "rasters/impact_field.delta-shuffled.f32",
            "rasters/rainfall.delta-shuffled.f32",
            "rasters/strahler_order.u8",
            "rasters/temperature.delta-shuffled.f32",
            "rasters/volcanic_field.delta-shuffled.f32",
        ]
    );
    // Every raster entry is exactly gw*gh*element bytes -- no header, no
    // length prefix (§8); the §8.2 shuffle reorders bytes, never adds any.
    assert_eq!(archive.by_name("rasters/heightmap.delta-shuffled.f32").unwrap().size(), (n * 4) as u64);
    assert_eq!(archive.by_name("rasters/strahler_order.u8").unwrap().size(), n as u64);
    // `project.json` is first, so a truncated transfer is diagnosable (§3.1).
    assert_eq!(archive.by_index(0).unwrap().name().unwrap(), "project.json");
}

/// Protects: a flat (v2.10-style) archive still opens through the project reader as `Layout::Flat`, with its parameters, heightmap and a restored parameter set intact, and reports no project layer.
#[test]
fn a_flat_legacy_export_still_opens_through_the_project_reader() {
    // The owner's ruling: read both layouts, write only the tree. This is
    // the half that must never regress -- every `Cartalith Gen1` export
    // that exists is flat.
    let (p, ws) = a_real_world();
    let n = p.gw * p.gh;
    let fields = fields_of(&ws, n);
    let sp = cartalith_io::SaveParams {
        gw: p.gw,
        gh: p.gh,
        seed: p.tect.seed,
        map_width_km: p.map_width_km,
        sea_level: ws.sea_level,
        world: p.world,
        // Pre-provenance fixture: the archive shape a user's existing
        // save has, so the assertions below cover the absent case.
        origin: None,
        name: None,
    };
    let mut buf = Vec::new();
    cartalith_io::write_save(
        std::io::Cursor::new(&mut buf),
        &cartalith_io::SaveWrite { params: &sp, state: params::save_state(&p), fields: &fields },
    )
    .unwrap();

    let back = cartalith_io::read_project(std::io::Cursor::new(&buf)).expect("a flat archive must still open");
    assert_eq!(back.layout, cartalith_io::Layout::Flat);
    assert_eq!(back.save.params, sp);
    assert_eq!(*back.save.fields.heightmap, *ws.field);
    assert!(back.documents.is_empty(), "a flat archive carries no project layer, and says so by being empty");

    // The parameters survive the flat path too -- unchanged behaviour, held
    // here because `load_save` now dispatches through the project reader.
    let mut restored = params::defaults();
    assert_eq!(params::apply_saved_state(&mut restored, &back.save.state), params::PARAMS.len());
    restored.gw = back.save.params.gw;
    restored.gh = back.save.params.gh;
    restored.tect.seed = back.save.params.seed;
    restored.map_width_km = back.save.params.map_width_km;
    assert_eq!(restored, p);
}

/// The real fixture, not a synthetic one: `cartalith-io`'s own golden
/// fixture is a genuine HTML-app export, and the project reader must open
/// it exactly as `load_save` always has.
/// Protects: the real HTML-app export fixture (seed 24601) still opens as a flat project with a heightmap of gw*gh cells that has real relief, so reader changes cannot regress against a genuine legacy file.
#[test]
fn the_real_html_app_export_opens_as_a_flat_project() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../cartalith-io/tests/fixtures/real_export_seed24601.zip");
    let file = std::fs::File::open(path).expect("the golden fixture must be there");
    let back = cartalith_io::read_project(std::io::BufReader::new(file)).expect("a real export must open");
    assert_eq!(back.layout, cartalith_io::Layout::Flat);
    assert!(back.save.params.gw > 0 && back.save.params.gh > 0);
    assert_eq!(back.save.fields.heightmap.len(), back.save.params.gw * back.save.params.gh);
    assert!(back.save.fields.heightmap.iter().any(|&v| v > 0.0), "a real export has real relief");
}

/// What a real save weighs, and how long `write_project` takes to produce it
/// -- the harness behind `SAVEFILE_COMPAT.md` §18.6 (the byte-plane shuffle,
/// owner Ruling AJ). Not a test: it asserts only that the archive reopens to
/// the same heightmap, then prints.
///
/// The worlds are the shell's own defaults (`params::defaults()`, the
/// generator a user's Generate press runs) at seed 24601 with no civilisation
/// layer -- the shape §18.1 measured -- written twice: terrain only, and with
/// the world substrate every save has carried since owner Ruling AR
/// (§8.3), so the substrate's cost is printed as a difference; then with the
/// geology column too (§8.4, GF-8), whose cost is the second difference. `CARTALITH_SAVE_SIZES` overrides the
/// grid list as `WxH,WxH`; the default leaves out 4096² because generating it
/// dominates the run.
///
/// `cargo test -p cartalith-godot --release --test params_it -- --ignored --nocapture project_round_trip::measure_a_real_save`
/// Run it alone: a timing taken under a parallel suite is not a measurement.
/// Protects: only that the measured archive reopens to a bit-identical heightmap; it is an `#[ignore]`d measurement harness, not a regression test, and its printed sizes and timings are not asserted.
#[test]
#[ignore]
fn measure_a_real_save() {
    let sizes = std::env::var("CARTALITH_SAVE_SIZES").unwrap_or_else(|_| "512x512,2048x1311".into());
    for size in sizes.split(',') {
        let (w, h) = size.split_once('x').expect("WxH");
        let mut p = params::defaults();
        p.gw = w.trim().parse().unwrap();
        p.gh = h.trim().parse().unwrap();
        p.tect.seed = 24601;
        let ws = generate_terrain(&p);
        let n = p.gw * p.gh;
        let fields = fields_of(&ws, n);
        let sp = cartalith_io::SaveParams {
            gw: p.gw,
            gh: p.gh,
            seed: p.tect.seed,
            map_width_km: p.map_width_km,
            sea_level: ws.sea_level,
            world: p.world,
            origin: Some("gen".into()),
            name: None,
        };
        let bare = ProjectWrite::new(&sp, &fields);
        let mut bare_buf = Vec::new();
        cartalith_io::write_project(std::io::Cursor::new(&mut bare_buf), &bare).unwrap();
        let mut write = ProjectWrite::new(&sp, &fields);
        substrate::write_substrate(&ws, n, &mut write).expect("a generated world's substrate is writable");
        // The same archive before the geology set (§8.4) existed: terrain and
        // substrate only, so the set's cost prints as a difference.
        let mut pre_geology_buf = Vec::new();
        cartalith_io::write_project(std::io::Cursor::new(&mut pre_geology_buf), &write).unwrap();
        let geology = geology_save::write_geology(&ws, p.gw, p.gh, p.geo_age, &mut write).expect("a generated world's column is writable");
        let mut times = Vec::new();
        let mut buf = Vec::new();
        for _ in 0..5 {
            buf.clear();
            let t = std::time::Instant::now();
            cartalith_io::write_project(std::io::Cursor::new(&mut buf), &write).unwrap();
            times.push(t.elapsed().as_secs_f64());
        }
        times.sort_by(|a, b| a.total_cmp(b));
        let back = cartalith_io::read_project(std::io::Cursor::new(&buf)).unwrap();
        assert!(
            back.save.fields.heightmap.iter().zip(ws.field.iter()).all(|(a, b)| a.to_bits() == b.to_bits()),
            "the measured archive must reopen to the same heightmap"
        );
        let mib = |b: u64| b as f64 / (1024.0 * 1024.0);
        println!(
            "{}x{}: archive {:.2} MiB, write median {:.3} s ({:.3}..{:.3}, 5 runs), format_version {}",
            p.gw, p.gh, mib(buf.len() as u64), times[2], times[0], times[4], back.format_version
        );
        println!(
            "    terrain only {:.2} MiB; the substrate adds {:.2} MiB ({:+.0}%)",
            mib(bare_buf.len() as u64),
            mib((pre_geology_buf.len() - bare_buf.len()) as u64),
            100.0 * (pre_geology_buf.len() as f64 / bare_buf.len() as f64 - 1.0)
        );
        println!(
            "    terrain + substrate {:.2} MiB; the geology column (written: {geology}) adds {:.2} MiB ({:+.1}%)",
            mib(pre_geology_buf.len() as u64),
            mib((buf.len() - pre_geology_buf.len()) as u64),
            100.0 * (buf.len() as f64 / pre_geology_buf.len() as f64 - 1.0)
        );
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&buf)).unwrap();
        for i in 0..archive.len() {
            let e = archive.by_index_raw(i).unwrap();
            println!("    {:<36} {:>10.3} MiB  (raw {:.2} MiB)", e.name().unwrap(), mib(e.compressed_size()), mib(e.size()));
        }
    }
}
