"""Ruling IZ item 2 (`urban_harbour_reach`, `cartalith_urban::setback::HARBOUR_WALK_M`,
`cartalith_urban::water::INVALID_OUT_OF_REACH`): the named literal mutants.
Run from cartalith-native: python -I mutants.py mutants_iz2.py"""
UH = ["--lib", "--", "harbour"]
CS = ["--lib", "--", "setback"]
CF = ["--lib", "--", "town_freeze"]
GW = ["--lib", "--", "town_water"]
GB = ["--lib", "--", "town_layout_bridge"]
PM = ["--test", "params_mapping"]
PC = ["--test", "param_catalogue"]
W = "crates/cartalith-urban/src/water.rs"
US = "crates/cartalith-urban/src/setback.rs"
G = "crates/cartalith-urban/src/generate.rs"
S = "crates/cartalith-civ/src/setback.rs"
F = "crates/cartalith-civ/src/town_freeze.rs"
P = "crates/cartalith-godot/src/params.rs"
GATE = "if !rk && opts.and_then(|o| o.reach_m).is_some_and(|reach| !crate::setback::harbour_in_reach(anchors.market, h_pt, reach)) {"
MUTANTS = [
    ("reach_590", US, "pub const HARBOUR_WALK_M: f64 = 600.0;", "pub const HARBOUR_WALK_M: f64 = 590.0;", "cartalith-urban", UH),
    ("reach_614", US, "pub const HARBOUR_WALK_M: f64 = 600.0;", "pub const HARBOUR_WALK_M: f64 = 614.0;", "cartalith-urban", UH),
    ("reach_exclusive", US, "    market.dist(harbour) <= reach", "    market.dist(harbour) < reach", "cartalith-urban", UH),
    ("reach_inverted", US, "    market.dist(harbour) <= reach", "    market.dist(harbour) > reach", "cartalith-urban", UH),
    ("gate_dropped", W, GATE, "if false {", "cartalith-urban", UH),
    ("gate_asks_river_ports", W, GATE, GATE.replace("!rk && ", ""), "cartalith-urban", UH),
    ("gate_only_river_ports", W, GATE, GATE.replace("!rk && ", "rk && "), "cartalith-urban", UH),
    ("gate_keeps_far_works", W, GATE, GATE.replace("|reach| !crate", "|reach| crate"), "cartalith-urban", UH),
    ("reason_is_the_cliff", W, "            return HarbourOutcome::Invalid(INVALID_OUT_OF_REACH);", "            return HarbourOutcome::Invalid(INVALID_CLIFF);", "cartalith-urban", UH),
    ("switch_not_read", G, "opts.setback.as_ref().filter(|s| s.harbour_reach).map(|_| crate::setback::HARBOUR_WALK_M)", "opts.setback.as_ref().map(|_| crate::setback::HARBOUR_WALK_M)", "cartalith-urban", UH),
    ("switch_never_on", G, "opts.setback.as_ref().filter(|s| s.harbour_reach).map(|_| crate::setback::HARBOUR_WALK_M)", "opts.setback.as_ref().filter(|s| s.harbour_reach && false).map(|_| crate::setback::HARBOUR_WALK_M)", "cartalith-urban", UH),
    ("ctx_drops_the_switch", S, "        harbour_reach: f.harbour_reach,", "        harbour_reach: false,", "cartalith-civ", CS),
    ("ctx_reads_another_switch", S, "        harbour_reach: f.harbour_reach,", "        harbour_reach: f.landing,", "cartalith-civ", CS),
    ("build_drops_the_switch", S, "any_sea: sw.any_sea, harbour_reach: sw.harbour_reach }", "any_sea: sw.any_sea, harbour_reach: false }", "cartalith-civ", CS),
    ("record_reads_another_switch", F, '("urban_harbour_reach", setback.is_some_and(|f| f.harbour_reach)),', '("urban_harbour_reach", setback.is_some_and(|f| f.any_sea)),', "cartalith-civ", CF),
    ("rules_version_18", F, "pub const URBAN_RULES_VERSION: u32 = 19;", "pub const URBAN_RULES_VERSION: u32 = 18;", "cartalith-civ", CF),
    ("fixture_gate_dropped", W, GATE, "if false {", "cartalith-civ", CF),
    ("host_switch_not_mapped", "crates/cartalith-godot/src/town_water.rs", "harbour_reach: p.urban_harbour_reach }", "harbour_reach: false }", "cartalith-godot", GW),
    ("bridge_reads_another_switch", "crates/cartalith-godot/src/town_layout_bridge.rs", '("urban_harbour_reach", sb_on && sb.harbour_reach),', '("urban_harbour_reach", sb_on && sb.any_sea),', "cartalith-godot", GB),
    ("bridge_ignores_fields", "crates/cartalith-godot/src/town_layout_bridge.rs", '("urban_harbour_reach", sb_on && sb.harbour_reach),', '("urban_harbour_reach", sb.harbour_reach),', "cartalith-godot", GB),
    ("app_default_off", P, "    p.urban_harbour_reach = true;", "    p.urban_harbour_reach = false;", "cartalith-godot", PM),
    ("parity_default_on", "crates/cartalith-engine/src/lib.rs", "            urban_harbour_reach: false,", "            urban_harbour_reach: true,", "cartalith-godot", PM),
    ("load_default_on", P, '("urban_harbour_reach", Value::Bool(false)),', '("urban_harbour_reach", Value::Bool(true)),', "cartalith-godot", PM),
    ("offered", P, '"urban_coast_any_sea", "urban_harbour_reach"];', '"urban_coast_any_sea"];', "cartalith-godot", PC),
]
