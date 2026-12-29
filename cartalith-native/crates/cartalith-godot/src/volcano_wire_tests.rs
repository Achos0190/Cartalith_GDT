//! **The screen and the direct export hand the world's volcanoes to the renderer** (the check of 2026-12-27 found that nothing in the suite says so). The tiles
//! and the export session build the same index from their own snapshot; what the renderer then draws is tested in `tests/render_it/lava_flows.rs`.
//!
//! The two callers need Godot to run, so the first test asks the function they call and the second reads their source.

use super::*;

/// Protects: a look that draws lava gets the world's own table with its flows traced; a look that draws none gets nothing, and so does an unpacked legacy save.
/// MUTATIONS, in `WorldSource::volcano_index`: `if appearance.reads_volcanoes()` left out; `Some(map_width_km)` as `None`; the first arm's answer as `None`.
#[test]
fn a_look_with_lava_gets_the_worlds_own_volcanoes() {
    let (gw, gh) = (96, reference_grid_h(96, false));
    let mut p = with_call_args(params::defaults(), 12345, 800.0, gw, gh);
    p.use_gpu = false;
    let mut ws = cartalith_engine::generate_terrain(&p);
    // The highest ground of the map, away from its edge, so that its flows have land to run over.
    let top = (0..gw * gh).filter(|i| (8..gw - 8).contains(&(i % gw)) && (8..gh - 8).contains(&(i / gw))).max_by(|a, b| ws.field[*a].total_cmp(&ws.field[*b])).unwrap();
    let cone = cartalith_terrain::PlacedEdifice {
        setting: cartalith_terrain::VolcanicSetting::Hotspot, cx: (top % gw) as f64, cy: (top / gw) as f64, r: 4.0, h: 0.1,
        kind: Some(cartalith_terrain::EdificeKind::Shield), age: 0.0, years: Some(20.0), crater: None, rift_bearing: None,
    };
    ws.volcanoes = Some(std::sync::Arc::new(vec![cone]));
    let (field, sea) = (ws.field.clone(), ws.sea_level);
    let world = WorldSource::Generated(Box::new(ws));
    let mut a = TerrainAppearance { lava_style: 1.0, ..TerrainAppearance::default() };
    a.npr.peak_m = p.peak_m;
    let ask = |a: &TerrainAppearance| world.volcano_index(a, &field, gw, gh, sea, p.map_width_km, false);
    let index = ask(&a).expect("no table for a look that draws lava");
    assert_eq!(index.winner_at((top % gw) as f64, (top / gw) as f64).map(|h| h.index), Some(0));
    assert!(index.lava_flows().is_some_and(|f| !f.is_empty()), "no flow is traced");
    assert!(ask(&TerrainAppearance { lava_style: 0.0, volcano_look: 0.0, ..a }).is_none(), "a look without lava reads the table");
}

/// Protects: the screen (`build_color_texture`) and the direct export (`export_render_with`) each ask for that index and attach it to what they draw.
/// MUTATION: either `ctx = ctx.with_volcanoes(vi);` left out.
#[test]
fn the_screen_and_the_direct_export_attach_it() {
    for (src, name) in [(include_str!("lib.rs"), "fn build_color_texture("), (include_str!("export_raster.rs"), "fn export_render_with<")] {
        let src = src.replace("\r\n", "\n");
        assert_eq!(src.matches(&format!("    {name}")).count() + src.matches(&format!("    pub(crate) {name}")).count(), 1, "{name} is not where it was");
        let body = &src[src.find(name).unwrap()..];
        let body = &body[..body.find("\n    }\n").expect("its closing brace")];
        let (ask, attach) = (body.find("let volcano_index = self.volcano_index("), body.find("if let Some(vi) = volcano_index.as_ref() {\n            ctx = ctx.with_volcanoes(vi);\n"));
        assert!(ask.is_some() && ask < attach, "{name} asks at {ask:?} and attaches at {attach:?}");
    }
}

/// Protects: the shell draws and reads the sea by the standing world's own record of its floor (`WorldState::sea_floor_settled`, C-13), never by the live table: with
/// `Npr::sea_floor` read from it an opened old project changed colour in 12 of 18 styles (the check of 2026-12-27). A `WorldGen` cannot be made without Godot, so this holds the two places on their source
/// text, and that no other line of the shell, nor of the civilisation pass that left it (`cartalith-civ`'s `pipeline.rs`, R2 T2-d), reads the switch; `on_v.gd readers` looks at the pictures.
/// MUTATIONS: either place reading `self.params.sea_floor_earth`; `coarse_ocean_wind_fields` reading `p.sea_floor_earth` for its argument; each red.
#[test]
fn the_shell_reads_the_worlds_own_record_of_its_sea_floor() {
    let src = include_str!("lib.rs").replace("\r\n", "\n");
    for line in ["        npr.sea_floor = self.sea_floor_settled();\n", "        p.sea_floor_earth = self.sea_floor_settled();\n"] {
        assert_eq!(src.matches(line).count(), 1, "{line}");
    }
    let readers = |src: &str| src.lines().filter(|l| !l.trim_start().starts_with("//") && l.contains("sea_floor_earth")).count();
    assert_eq!(readers(&src), 1, "another line of the shell reads the switch");
    let pass = include_str!("../../cartalith-civ/src/pipeline.rs");
    assert!(pass.contains("pub fn coarse_ocean_wind_fields("), "the currents and the wind are not where this test looks for them");
    assert_eq!(readers(pass), 0, "a line of the civilisation pass reads the switch");
}
