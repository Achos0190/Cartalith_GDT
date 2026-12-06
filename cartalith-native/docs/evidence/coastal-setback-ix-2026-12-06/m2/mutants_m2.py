"""Ruling IX point 3 (urban_coarse_terrace) and the coast's "no reading": the named literal mutants.
Run: python -I mutants.py mutants_m2.py"""
URB = ["--lib", "--", "setback"]
CIV = ["--lib", "--", "setback", "town_freeze"]
GL = ["--lib", "--", "the_setback_riders", "each_setback_parameter"]
U = "crates/cartalith-urban/src/setback.rs"
C = "crates/cartalith-civ/src/setback.rs"
MUTANTS = [
    ("walk_needs_fine", U, "if !(sc.fine || sc.coarse_walk) || mc.dist(f) < 1e-9 {", "if !sc.fine || mc.dist(f) < 1e-9 {", "cartalith-urban", URB),
    ("walk_always", U, "if !(sc.fine || sc.coarse_walk) || mc.dist(f) < 1e-9 {", "if mc.dist(f) < 1e-9 {", "cartalith-urban", URB),
    ("walk_needs_both", U, "if !(sc.fine || sc.coarse_walk) || mc.dist(f) < 1e-9 {", "if !(sc.fine && sc.coarse_walk) || mc.dist(f) < 1e-9 {", "cartalith-urban", URB),
    ("no_reading_on_fine", U, "    sc.coast && !sc.fine", "    sc.coast && sc.fine", "cartalith-urban", URB),
    ("no_reading_without_coast", U, "    sc.coast && !sc.fine", "    !sc.fine", "cartalith-urban", URB),
    ("ctx_reads_river", C, "coarse_walk: f.coarse_terrace,", "coarse_walk: f.river,", "cartalith-civ", CIV),
    ("build_reads_sheltered", C, "coarse_terrace: sw.coarse_terrace }", "coarse_terrace: sw.sheltered_surge }", "cartalith-civ", CIV),
    ("build_sheltered_reads_coarse", C, "sheltered_surge: sw.sheltered_surge, coarse_terrace", "sheltered_surge: sw.coarse_terrace, coarse_terrace", "cartalith-civ", CIV),
    ("record_reads_sheltered", "crates/cartalith-civ/src/town_freeze.rs", '("urban_coarse_terrace", setback.is_some_and(|f| f.coarse_terrace))', '("urban_coarse_terrace", setback.is_some_and(|f| f.sheltered_surge))', "cartalith-civ", CIV),
    ("offsets_need_fine", "crates/cartalith-civ/src/urban_adapter.rs", "if opts.setback.as_ref().is_some_and(|s| s.fine || s.coarse_walk) {", "if opts.setback.as_ref().is_some_and(|s| s.fine) {", "cartalith-civ", CIV),
    ("rules_version_14", "crates/cartalith-civ/src/town_freeze.rs", "pub const URBAN_RULES_VERSION: u32 = 15;", "pub const URBAN_RULES_VERSION: u32 = 14;", "cartalith-civ", CIV),
    ("reader_reads_sheltered", "crates/cartalith-godot/src/town_water.rs", "coarse_terrace: p.urban_coarse_terrace }", "coarse_terrace: p.urban_sheltered_surge }", "cartalith-godot", GL),
    ("in_effect_plain", "crates/cartalith-godot/src/town_layout_bridge.rs", '("urban_coarse_terrace", sb_on && sb.coarse_terrace)', '("urban_coarse_terrace", sb.coarse_terrace)', "cartalith-godot", GL),
    ("app_default_off", "crates/cartalith-godot/src/params.rs", "p.urban_coarse_terrace = true;", "p.urban_coarse_terrace = false;", "cartalith-godot", ["--test", "params_mapping"]),
    ("loads_on_when_absent", "crates/cartalith-godot/src/params.rs", '("urban_coarse_terrace", Value::Bool(false)),', '("urban_coarse_terrace", Value::Bool(true)),', "cartalith-godot", ["--test", "params_mapping", "--test", "param_catalogue"]),
    ("engine_default_on", "crates/cartalith-engine/src/lib.rs", "urban_coarse_terrace: false,", "urban_coarse_terrace: true,", "cartalith-godot", ["--test", "params_mapping"]),
]
