"""Ruling IY item 2 (`urban_coast_any_sea`, `cartalith_civ::setback::sliver_coastal`): the named literal mutants.
Run from cartalith-native: python -I mutants.py mutants_iy2.py"""
CS = ["--lib", "--", "setback"]
CF = ["--lib", "--", "town_freeze"]
GW = ["--lib", "--", "town_water"]
GB = ["--lib", "--", "town_layout_bridge"]
PM = ["--test", "params_mapping"]
PC = ["--test", "param_catalogue"]
S = "crates/cartalith-civ/src/setback.rs"
A = "crates/cartalith-civ/src/urban_adapter.rs"
F = "crates/cartalith-civ/src/town_freeze.rs"
P = "crates/cartalith-godot/src/params.rs"
MUTANTS = [
    ("cap_test_inverted", S, "centre_sea_m <= cartalith_urban::setback::COAST_CAP_M", "centre_sea_m > cartalith_urban::setback::COAST_CAP_M", "cartalith-civ", CS),
    ("cap_doubled", S, "centre_sea_m <= cartalith_urban::setback::COAST_CAP_M", "centre_sea_m <= 2.0 * cartalith_urban::setback::COAST_CAP_M", "cartalith-civ", CS),
    ("cap_exclusive", S, "centre_sea_m <= cartalith_urban::setback::COAST_CAP_M", "centre_sea_m < cartalith_urban::setback::COAST_CAP_M", "cartalith-civ", CS),
    ("no_distance_test", S, "&& sea_mask.contains(&1) && sliver_coastal(f64::from(sea_m[(mh / 2) * mw + mw / 2]));", "&& sea_mask.contains(&1);", "cartalith-civ", CS),
    ("switch_not_read", S, "let sliver = f.any_sea && sea_box", "let sliver = sea_box", "cartalith-civ", CS),
    ("box_count_not_read", S, "let sliver = f.any_sea && sea_box", "let sliver = f.any_sea", "cartalith-civ", CS),
    ("sliver_dropped", S, "coast: f.coast && (coast_box || sliver),", "coast: f.coast && coast_box,", "cartalith-civ", CS),
    ("coast_switch_bypassed", S, "coast: f.coast && (coast_box || sliver),", "coast: f.coast && coast_box || sliver,", "cartalith-civ", CS),
    ("centre_cell_is_the_corner", S, "sea_m[(mh / 2) * mw + mw / 2]", "sea_m[0]", "cartalith-civ", CS),
    ("build_drops_the_switch", S, "landing: sw.landing, any_sea: sw.any_sea }", "landing: sw.landing, any_sea: false }", "cartalith-civ", CS),
    ("adapter_keeps_2_percent", A, "u.sea_frac > BOX_SEA_FRAC, u.sea_frac > 0.0));", "u.sea_frac > BOX_SEA_FRAC, u.sea_frac > BOX_SEA_FRAC));", "cartalith-civ", CF),
    ("record_reads_another_switch", F, '("urban_coast_any_sea", setback.is_some_and(|f| f.any_sea)),', '("urban_coast_any_sea", setback.is_some_and(|f| f.landing)),', "cartalith-civ", CF),
    ("rules_version_17", F, "pub const URBAN_RULES_VERSION: u32 = 18;", "pub const URBAN_RULES_VERSION: u32 = 17;", "cartalith-civ", CF),
    ("host_switch_not_mapped", "crates/cartalith-godot/src/town_water.rs", "any_sea: p.urban_coast_any_sea }", "any_sea: false }", "cartalith-godot", GW),
    ("bridge_reads_another_switch", "crates/cartalith-godot/src/town_layout_bridge.rs", '("urban_coast_any_sea", sb_on && sb.any_sea),', '("urban_coast_any_sea", sb_on && sb.landing),', "cartalith-godot", GB),
    ("bridge_ignores_fields", "crates/cartalith-godot/src/town_layout_bridge.rs", '("urban_coast_any_sea", sb_on && sb.any_sea),', '("urban_coast_any_sea", sb.any_sea),', "cartalith-godot", GB),
    ("app_default_off", P, "    p.urban_coast_any_sea = true;", "    p.urban_coast_any_sea = false;", "cartalith-godot", PM),
    ("parity_default_on", "crates/cartalith-engine/src/lib.rs", "            urban_coast_any_sea: false,", "            urban_coast_any_sea: true,", "cartalith-godot", PM),
    ("load_default_on", P, '("urban_coast_any_sea", Value::Bool(false)),', '("urban_coast_any_sea", Value::Bool(true)),', "cartalith-godot", PM),
    ("offered", P, '"urban_landing", "urban_coast_any_sea"];', '"urban_landing"];', "cartalith-godot", PC),
]
