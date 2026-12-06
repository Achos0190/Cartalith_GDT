"""CS-3 (urban_landing): the named literal mutants. Run: python -I mutants.py mutants_m3.py"""
URB = ["--lib", "--", "setback"]
CIV = ["--lib", "--", "setback", "town_freeze"]
GL = ["--lib", "--", "the_setback_riders", "each_setback_parameter"]
U = "crates/cartalith-urban/src/setback.rs"
G = "crates/cartalith-urban/src/generate.rs"
C = "crates/cartalith-civ/src/setback.rs"
MUTANTS = [
    ("tobler_5", U, "    6.0 * (-3.5 * (slope + 0.05).abs()).exp()", "    5.0 * (-3.5 * (slope + 0.05).abs()).exp()", "cartalith-urban", URB),
    ("tobler_k3", U, "    6.0 * (-3.5 * (slope + 0.05).abs()).exp()", "    6.0 * (-3.0 * (slope + 0.05).abs()).exp()", "cartalith-urban", URB),
    ("tobler_no_offset", U, "    6.0 * (-3.5 * (slope + 0.05).abs()).exp()", "    6.0 * (-3.5 * (slope + 0.0).abs()).exp()", "cartalith-urban", URB),
    ("walk_sample_22", U, "pub const WALK_SAMPLE_M: f64 = 11.0;", "pub const WALK_SAMPLE_M: f64 = 22.0;", "cartalith-urban", URB),
    ("walk_nan_not_flat", U, "if step > 0.0 && rise.is_finite() { rise / step } else { 0.0 }", "if step > 0.0 { rise / step } else { 0.0 }", "cartalith-urban", URB),
    ("reach_45", U, "pub const HARD_REACH_M: f64 = 40.0;", "pub const HARD_REACH_M: f64 = 45.0;", "cartalith-urban", URB),
    ("reach_35", U, "pub const HARD_REACH_M: f64 = 40.0;", "pub const HARD_REACH_M: f64 = 35.0;", "cartalith-urban", URB),
    ("shed_pop_1600", U, "pub const HARD_SHED_POP: f64 = 1500.0;", "pub const HARD_SHED_POP: f64 = 1600.0;", "cartalith-urban", URB),
    ("shed_pop_1400", U, "pub const HARD_SHED_POP: f64 = 1500.0;", "pub const HARD_SHED_POP: f64 = 1400.0;", "cartalith-urban", URB),
    ("sheds_max_4", U, "pub const HARD_SHEDS_MAX: usize = 3;", "pub const HARD_SHEDS_MAX: usize = 4;", "cartalith-urban", URB),
    ("sheds_max_2", U, "pub const HARD_SHEDS_MAX: usize = 3;", "pub const HARD_SHEDS_MAX: usize = 2;", "cartalith-urban", URB),
    ("shed_wide_6", U, "pub const HARD_SHED_M: (f64, f64) = (5.0, 8.0);", "pub const HARD_SHED_M: (f64, f64) = (6.0, 8.0);", "cartalith-urban", URB),
    ("shed_deep_9", U, "pub const HARD_SHED_M: (f64, f64) = (5.0, 8.0);", "pub const HARD_SHED_M: (f64, f64) = (5.0, 9.0);", "cartalith-urban", URB),
    ("shed_back_7", U, "pub const HARD_SHED_BACK_M: f64 = 6.0;", "pub const HARD_SHED_BACK_M: f64 = 7.0;", "cartalith-urban", URB),
    ("shed_side_9.5", U, "pub const HARD_SHED_SIDE_M: f64 = 8.5;", "pub const HARD_SHED_SIDE_M: f64 = 9.5;", "cartalith-urban", URB),
    ("no_raster_fallback", U, "let at = shore.map_or(end + dir * inset, |(_, f)| f);", "let at = shore.map_or(end, |(_, f)| f);", "cartalith-urban", URB),
    ("sheds_in_water", U, "all(|&p| !site.is_water(p) && !site.off_box(p)", "all(|&p| !site.off_box(p)", "cartalith-urban", URB),
    ("sheds_on_houses", U, "&& !buildings.iter().any(|b| crate::geom::point_in_poly(p, b)))", "&& true)", "cartalith-urban", URB),
    ("sheds_over_small_buildings", U, "            && !buildings.iter().any(|b| b.iter().any(|&v| crate::geom::point_in_poly(v, &poly)));", "            ;", "cartalith-urban", URB),
    ("hard_where_a_quay_is", G, "            if harbour.is_none() {\r\n                let polys", "            if harbour.is_some() {\r\n                let polys", "cartalith-civ", CIV),
    ("landing_without_switch", G, "if opts.setback.as_ref().is_some_and(|s| s.landing) {", "if opts.setback.is_some() {", "cartalith-civ", CIV),
    ("ctx_reads_river", C, "        landing: f.landing,", "        landing: f.river,", "cartalith-civ", CIV),
    ("build_reads_coast", C, "landing: sw.landing }", "landing: sw.coast }", "cartalith-civ", CIV),
    ("record_reads_coarse", "crates/cartalith-civ/src/town_freeze.rs", '("urban_landing", setback.is_some_and(|f| f.landing))', '("urban_landing", setback.is_some_and(|f| f.coarse_terrace))', "cartalith-civ", CIV),
    ("rules_version_15", "crates/cartalith-civ/src/town_freeze.rs", "pub const URBAN_RULES_VERSION: u32 = 16;", "pub const URBAN_RULES_VERSION: u32 = 15;", "cartalith-civ", CIV),
    ("report_frozen", "crates/cartalith-civ/src/town_freeze.rs", "        landing: None,", "        landing: Some(cartalith_urban::setback::Landing { at: Vec2::new(0.0, 0.0), walk_m: 0.0, walk_min: 0.0, hard: false }),", "cartalith-civ", CIV),
    ("reader_reads_coarse", "crates/cartalith-godot/src/town_water.rs", "landing: p.urban_landing }", "landing: p.urban_coarse_terrace }", "cartalith-godot", GL),
    ("in_effect_plain", "crates/cartalith-godot/src/town_layout_bridge.rs", '("urban_landing", sb_on && sb.landing)', '("urban_landing", sb.landing)', "cartalith-godot", GL),
    ("app_default_off", "crates/cartalith-godot/src/params.rs", "p.urban_landing = true;", "p.urban_landing = false;", "cartalith-godot", ["--test", "params_mapping"]),
    ("loads_on_when_absent", "crates/cartalith-godot/src/params.rs", '("urban_landing", Value::Bool(false)),', '("urban_landing", Value::Bool(true)),', "cartalith-godot", ["--test", "params_mapping", "--test", "param_catalogue"]),
    ("engine_default_on", "crates/cartalith-engine/src/lib.rs", "urban_landing: false,", "urban_landing: true,", "cartalith-godot", ["--test", "params_mapping"]),
]
