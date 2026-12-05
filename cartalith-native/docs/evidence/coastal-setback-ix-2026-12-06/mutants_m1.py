"""Ruling IX point 2 (urban_sheltered_surge): the named literal mutants. Run: python -I mutants.py mutants_m1.py"""
CIV = ["--lib", "--", "setback", "town_freeze"]
GL = ["--lib", "--", "the_setback_riders", "each_setback_parameter"]
MUTANTS = [
    ("share_0.6", "crates/cartalith-civ/src/setback.rs", "pub const SHELTERED_SURGE_SHARE: f64 = 0.5;", "pub const SHELTERED_SURGE_SHARE: f64 = 0.6;", "cartalith-civ", CIV),
    ("share_0.4", "crates/cartalith-civ/src/setback.rs", "pub const SHELTERED_SURGE_SHARE: f64 = 0.5;", "pub const SHELTERED_SURGE_SHARE: f64 = 0.4;", "cartalith-civ", CIV),
    ("band_swapped", "crates/cartalith-civ/src/setback.rs", "let band = if l.exposed { Some(l.h_surge_m) } else { l.sheltered_surge_m };", "let band = if !l.exposed { Some(l.h_surge_m) } else { l.sheltered_surge_m };", "cartalith-civ", CIV),
    ("band_always_full", "crates/cartalith-civ/src/setback.rs", "let band = if l.exposed { Some(l.h_surge_m) } else { l.sheltered_surge_m };", "let band = Some(l.h_surge_m);", "cartalith-civ", CIV),
    ("band_inclusive", "crates/cartalith-civ/src/setback.rs", "l.sea_m <= D_SURGE_M && l.ground_m < h)", "l.sea_m <= D_SURGE_M && l.ground_m <= h)", "cartalith-civ", CIV),
    ("switch_ignored_on", "crates/cartalith-civ/src/setback.rs", "sheltered_surge_m: f.sheltered_surge.then(|| f.h_surge_m * SHELTERED_SURGE_SHARE)", "sheltered_surge_m: Some(f.h_surge_m * SHELTERED_SURGE_SHARE)", "cartalith-civ", CIV),
    ("switch_ignored_off", "crates/cartalith-civ/src/setback.rs", "sheltered_surge_m: f.sheltered_surge.then(|| f.h_surge_m * SHELTERED_SURGE_SHARE)", "sheltered_surge_m: None", "cartalith-civ", CIV),
    ("record_reads_coast", "crates/cartalith-civ/src/town_freeze.rs", '("urban_sheltered_surge", setback.is_some_and(|f| f.sheltered_surge))', '("urban_sheltered_surge", setback.is_some_and(|f| f.coast))', "cartalith-civ", CIV),
    ("rules_version_13", "crates/cartalith-civ/src/town_freeze.rs", "pub const URBAN_RULES_VERSION: u32 = 14;", "pub const URBAN_RULES_VERSION: u32 = 13;", "cartalith-civ", CIV),
    ("reader_reads_coast", "crates/cartalith-godot/src/town_water.rs", "sheltered_surge: p.urban_sheltered_surge }", "sheltered_surge: p.urban_coastal_setback }", "cartalith-godot", GL),
    ("in_effect_plain", "crates/cartalith-godot/src/town_layout_bridge.rs", '("urban_sheltered_surge", sb_on && sb.sheltered_surge)', '("urban_sheltered_surge", sb.sheltered_surge)', "cartalith-godot", GL),
    ("app_default_off", "crates/cartalith-godot/src/params.rs", "p.urban_sheltered_surge = true;", "p.urban_sheltered_surge = false;", "cartalith-godot", ["--test", "params_mapping"]),
    ("loads_on_when_absent", "crates/cartalith-godot/src/params.rs", '("urban_sheltered_surge", Value::Bool(false)),', '("urban_sheltered_surge", Value::Bool(true)),', "cartalith-godot", ["--test", "params_mapping", "--test", "param_catalogue"]),
    ("engine_default_on", "crates/cartalith-engine/src/lib.rs", "urban_sheltered_surge: false,", "urban_sheltered_surge: true,", "cartalith-godot", ["--test", "params_mapping"]),
]
