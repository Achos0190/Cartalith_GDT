"""Ruling JA (`urban_sea_quay`, `urban_port_near_market`; `cartalith_urban::setback::sea_quay`, `port_near_market`,
`PORT_MOVE_MAX_POP`; `cartalith_urban::water::HarbourOpts::market_bank`): the named literal mutants.
Run from cartalith-native: python -I mutants.py mutants_ja.py"""
UJ = ["--lib", "--", "generate::tests::"]
UW = ["--lib", "--", "water::tests"]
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
FLT = ".filter(|(_, q)| !site.is_water(**q) && harbour_in_reach(anchors.market, **q, reach) && site.slope(**q) <= 0.5 && joined(**q))"
MUTANTS = [
    # Item 2: the port move.
    ("pop_line_601", US, "pub const PORT_MOVE_MAX_POP: f64 = 600.0;", "pub const PORT_MOVE_MAX_POP: f64 = 601.0;", "cartalith-urban", UJ),
    ("pop_line_599", US, "pub const PORT_MOVE_MAX_POP: f64 = 600.0;", "pub const PORT_MOVE_MAX_POP: f64 = 599.0;", "cartalith-urban", UJ),
    ("pop_gate_inclusive", G, "&& pop_target < crate::setback::PORT_MOVE_MAX_POP", "&& pop_target <= crate::setback::PORT_MOVE_MAX_POP", "cartalith-urban", UJ),
    ("port_reach_ignored", US, "    if site.river.len() < 2 || harbour_in_reach(market, pt, HARBOUR_WALK_M) {", "    if site.river.len() < 2 {", "cartalith-urban", UJ),
    ("port_nearest_is_farthest", US, ".min_by(|a, b| a.1.dist(market).total_cmp(&b.1.dist(market)))?;", ".max_by(|a, b| a.1.dist(market).total_cmp(&b.1.dist(market)))?;", "cartalith-urban", UJ),
    ("port_switch_not_read", G, "let port_moved = opts.setback.as_ref().is_some_and(|s| s.port_near_market)", "let port_moved = opts.setback.as_ref().is_some()", "cartalith-urban", UJ),
    ("port_bank_flip_dropped", W, "            if (m - shore[i]).dot(nl) < 0.0 {", "            if false {", "cartalith-urban", UJ),
    ("port_bank_flip_inverted", W, "            if (m - shore[i]).dot(nl) < 0.0 {", "            if (m - shore[i]).dot(nl) > 0.0 {", "cartalith-urban", UJ),
    ("port_market_bank_not_set", G, "market_bank: port_moved.then_some(anchors.market),", "market_bank: None,", "cartalith-urban", UJ),
    ("reference_harbour_moved", W, "    let at = HarbourAt { line: &site.river, idx: site.harbour.idx, pt: h_pt, rk, coast: site.kind == \"coast\" };", "    let at = HarbourAt { line: &site.river, idx: site.harbour.idx, pt: h_pt, rk, coast: site.kind == \"bay\" };", "cartalith-urban", UW),
    # Item 1: the sea quay.
    ("sea_kind_gate_any_river", US, '    if site.kind != "riverthrough" || !site.uses_real_water', '    if (site.kind != "riverthrough" && site.kind != "river") || !site.uses_real_water', "cartalith-urban", UJ),
    ("sea_reach_filter_dropped", US, FLT, FLT.replace(" && harbour_in_reach(anchors.market, **q, reach)", ""), "cartalith-urban", UJ),
    ("sea_reach_from_radius_only", US, "    let reach = HARBOUR_WALK_M.max(max_rf);", "    let reach = f64::INFINITY.max(max_rf);", "cartalith-urban", UJ),
    ("sea_joined_dropped", US, FLT, FLT.replace(" && joined(**q)", ""), "cartalith-urban", UJ),
    ("sea_strokes_ignored", US, "            || strokes.iter().any(|&(a, b, w)| dist_pt_seg(c, a, b) <= w / 2.0 + sb.cell_m / 2.0)", "            || false", "cartalith-urban", UJ),
    ("sea_switch_not_read", G, "let sea_quay_ctx = opts.setback.as_ref().filter(|s| s.sea_quay);", "let sea_quay_ctx = opts.setback.as_ref();", "cartalith-urban", UJ),
    ("sea_switch_never_on", G, "let sea_quay_ctx = opts.setback.as_ref().filter(|s| s.sea_quay);", "let sea_quay_ctx = opts.setback.as_ref().filter(|s| s.sea_quay && false);", "cartalith-urban", UJ),
    ("sea_quay_not_kept", G, "        sea_harbour,\r\n        port_moved,", "        sea_harbour: None,\r\n        port_moved,", "cartalith-urban", UJ),
    ("guard_flipped", G, "    housed >= share * reference.0.min(reference.1)", "    housed < share * reference.0.min(reference.1)", "cartalith-urban", UJ),
    ("guard_no_min", G, "    housed >= share * reference.0.min(reference.1)", "    housed >= share * reference.0", "cartalith-urban", UJ),
    ("guard_strict", G, "    housed >= share * reference.0.min(reference.1)", "    housed > share * reference.0.min(reference.1)", "cartalith-urban", UJ),
    # Host plumbing.
    ("ctx_drops_sea_quay", S, "        sea_quay: f.sea_quay,", "        sea_quay: false,", "cartalith-civ", CS),
    ("ctx_swaps_port", S, "        port_near_market: f.port_near_market,", "        port_near_market: f.sea_quay,", "cartalith-civ", CS),
    ("build_drops_port", S, "port_near_market: sw.port_near_market }", "port_near_market: false }", "cartalith-civ", CS),
    ("record_sea_quay_other", F, '("urban_sea_quay", setback.is_some_and(|f| f.sea_quay)),', '("urban_sea_quay", setback.is_some_and(|f| f.port_near_market)),', "cartalith-civ", CF),
    ("rules_version_21", F, "pub const URBAN_RULES_VERSION: u32 = 22;", "pub const URBAN_RULES_VERSION: u32 = 21;", "cartalith-civ", CF),
    ("freeze_drops_sea_quay", F, 'for (key, works) in [("harbour", harbour), ("sea_harbour", sea_harbour)] {', 'for (key, works) in [("harbour", harbour)] {', "cartalith-civ", CF),
    ("thaw_drops_sea_quay", F, '    let sea_harbour = works("sea_harbour")?;', '    let sea_harbour = None;', "cartalith-civ", CF),
    ("host_sea_quay_not_mapped", "crates/cartalith-godot/src/town_water.rs", "sea_quay: p.urban_sea_quay, ", "sea_quay: false, ", "cartalith-godot", GW),
    ("host_port_not_mapped", "crates/cartalith-godot/src/town_water.rs", "port_near_market: p.urban_port_near_market }", "port_near_market: false }", "cartalith-godot", GW),
    ("app_sea_quay_off", P, "    p.urban_sea_quay = true;", "    p.urban_sea_quay = false;", "cartalith-godot", PM),
    ("app_port_off", P, "    p.urban_port_near_market = true;", "    p.urban_port_near_market = false;", "cartalith-godot", PM),
    ("parity_sea_quay_on", "crates/cartalith-engine/src/lib.rs", "            urban_sea_quay: false,", "            urban_sea_quay: true,", "cartalith-godot", PM),
    ("load_port_on", P, '("urban_port_near_market", Value::Bool(false)),', '("urban_port_near_market", Value::Bool(true)),', "cartalith-godot", PM),
    ("offered", P, '"urban_water_edges", "urban_sea_quay", "urban_port_near_market"];', '"urban_water_edges", "urban_sea_quay"];', "cartalith-godot", PC),
]
