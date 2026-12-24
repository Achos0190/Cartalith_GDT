//! NQ-5 (`REFACTOR_PLAN.md`): writes the damaged project files `godot-project/_damagedsave_probe.gd` opens in the real
//! library. A file and not a fixture in the repository: each is a whole project, and only one map in it differs.
//!
//!   DAMAGED_OUT=<dir> cargo test -p cartalith-godot --test damaged_saves -- --ignored

use cartalith_io::project::{read_project, write_project, ProjectData, ProjectWrite, Raster};
use std::sync::Arc;

/// `d` written again as it is, through the writer the app saves with. It checks nothing, like the programs such files come
/// from.
fn write(d: &ProjectData, path: std::path::PathBuf) {
    let mut w = ProjectWrite::new(&d.save.params, &d.save.fields);
    (w.rasters, w.documents, w.history_territory) = (d.rasters.clone(), d.document_text.clone(), d.history_territory.clone());
    (w.substrate, w.geology) = (d.substrate.clone(), d.geology.clone());
    w.reference_params = d.save.state.clone();
    if let Some(c) = d.save.state.get("cartalith") {
        w.cartalith_params = c.clone();
    }
    write_project(std::fs::File::create(path).unwrap(), &w).unwrap();
}

/// Protects nothing by itself: it makes the probe's files, and fails when one is not damaged as named.
#[test]
#[ignore = "writes files for _damagedsave_probe.gd into DAMAGED_OUT"]
fn write_the_damaged_projects() {
    let out = std::path::PathBuf::from(std::env::var_os("DAMAGED_OUT").expect("DAMAGED_OUT names a directory"));
    let src = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/resave_gate/populated_2026-12-21.ctl");
    let mut d = read_project(std::fs::File::open(src).unwrap()).unwrap();
    // The fixture is a historical record of 2026-12-21 and holds one frozen town drawn by town rules 30. Every bump of
    // `URBAN_RULES_VERSION` turns that town into "drawn by older rules" in the open report, so a "sound" project made from it
    // stops being sound the day the version moves (FX-10c did, and the probe went red on a true warning). The frozen towns
    // are therefore left out of the projects made here: what the probe needs is sound maps, and the build under test lays
    // every town live. The fixture file itself is not touched. The assert says when the fixture stops carrying the town.
    assert!(d.document_text.remove("entities/town_layouts.json").is_some(), "the fixture no longer holds frozen towns: this removal is dead");
    let (gw, gh) = (d.save.params.gw, d.save.params.gh);
    let block = |at: usize| (0..64).map(move |k| at + (k / 8) * gw + k % 8);
    let middle = gh / 2 * gw + gw / 2;
    write(&d, out.join("sound.ctl"));

    let mut c = d.clone();
    Arc::make_mut(&mut c.save.fields.heightmap)[middle] = f32::NAN;
    block(middle).for_each(|i| Arc::make_mut(&mut c.save.fields.temperature)[i] = f32::INFINITY);
    (0..gw).for_each(|x| Arc::make_mut(&mut c.save.fields.rainfall)[gh / 2 * gw + x] = f32::NAN);
    write(&c, out.join("maps.ctl"));

    let mut c = d.clone();
    Arc::make_mut(&mut c.save.fields.heightmap).fill(f32::NAN);
    write(&c, out.join("no_height.ctl"));

    let mut c = d.clone();
    let Some(Raster::F32(flow)) = c.rasters.get_mut("rasters/flow_discharge.f32") else { panic!("the fixture has a flow map") };
    block(middle).for_each(|i| flow[i] = f32::NAN);
    write(&c, out.join("flow.ctl"));
}
