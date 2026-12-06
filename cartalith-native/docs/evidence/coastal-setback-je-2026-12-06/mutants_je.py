"""Ruling JE: the named literal mutants (`cartalith_urban::water::drawn_edge` / `walk_edge` / `map_dry`, the band quay's
lane, `cleanup::sweep_wet_quays`' exemption, the strokes passed to every river port, the rules version).
Run from cartalith-native: python -I mutants.py mutants_je.py"""
U = ["--lib", "--", "generate::tests::", "water::tests::", "cleanup::tests::"]
CF = ["--lib", "--", "town_freeze"]
W = "crates/cartalith-urban/src/water.rs"
G = "crates/cartalith-urban/src/generate.rs"
C = "crates/cartalith-urban/src/cleanup.rs"
F = "crates/cartalith-civ/src/town_freeze.rs"
MUTANTS = [
    ("market_side_not_taken", W, "let nm = if (m - shore[i]).dot(nl) < 0.0 { nl * -1.0 } else { nl };", "let nm = nl;", "cartalith-urban", U),
    ("pier_reach_zero", W, "    let pier_reach = js_min(site.river_w * 0.55, 13.0) * js_min(1.7, hs.sqrt());", "    let pier_reach = 0.0;", "cartalith-urban", U),
    ("band_quay_judged_by_town_water", W, "        let laid = if in_band {", "        let laid = if false {", "cartalith-urban", U),
    ("band_lane_dropped", W, "    if in_band {\n        // Ruling JE (a): a quay inside", "    if false {\n        // Ruling JE (a): a quay inside", "cartalith-urban", U),
    ("band_lane_land_search_dropped", W, "        if let Some(p) = land {\n            way_pt = p;", "        if let Some(p) = land.filter(|_| false) {\n            way_pt = p;", "cartalith-urban", U),
    ("sweep_exemption_dropped", C, " && e.prov != crate::water::QUAY_BAND_PROV && e.prov != crate::water::QUAY_LANE_PROV)", ")", "cartalith-urban", U),
    ("strokes_only_for_moved_ports", G, "drawn_rivers: if opts.setback.as_ref().is_some_and(|s| s.port_near_market) {", "drawn_rivers: if port_moved {", "cartalith-urban", U),
    ("rules_version_23", F, "pub const URBAN_RULES_VERSION: u32 = 24;", "pub const URBAN_RULES_VERSION: u32 = 23;", "cartalith-civ", CF),
]
MUTANTS.append(("farthest_bank_taken", W, "        .min_by(|x, y| x.2.total_cmp(&y.2))", "        .max_by(|x, y| x.2.total_cmp(&y.2))", "cartalith-urban", U))

MUTANTS.append(("narrow_quay_not_past_edge", W, "        (e, e + 4.0)", "        (e, e)", "cartalith-urban", U))
MUTANTS.append(("market_bank_test_dropped", W, "    on_market_bank(strokes, c + d * q, market).then_some((e, q))", "    Some((e, q))", "cartalith-urban", U))
MUTANTS.append(("junction_fallback_dropped", W, "    if !moved || on_market_bank(strokes, c + n * (site.river_w / 2.0 + 4.0), market) {", "    if true {", "cartalith-urban", U))
MUTANTS.append(("fallback_for_unmoved_ports", W, "    if !moved || on_market_bank(strokes, c + n * (site.river_w / 2.0 + 4.0), market) {", "    if on_market_bank(strokes, c + n * (site.river_w / 2.0 + 4.0), market) {", "cartalith-urban", U))
MUTANTS.append(("fallback_where_reference_on_bank", W, "    if !moved || on_market_bank(strokes, c + n * (site.river_w / 2.0 + 4.0), market) {", "    if !moved {", "cartalith-urban", U))
MUTANTS.append(("market_bank_walk_skips_line", W, "        let x = p.lerp(market, k as f64 / steps as f64);", "        let x = p;", "cartalith-urban", U))
MUTANTS.append(("back_walk_dropped", W, "            while !covered(c + d * (e - 2.0)) {", "            return None;\n            while !covered(c + d * (e - 2.0)) {", "cartalith-urban", U))
MUTANTS.append(("back_walk_unbounded_width", W, "                if e < -site.river_w {", "                if e < -site.river_w * 4.0 {", "cartalith-urban", U))

MUTANTS.append(("narrower_case_dropped", W, "    } else {\n        let mut e = 0.0;\n        if !covered(c) {", "    } else {\n        if true { return None; }\n        let mut e = 0.0;\n        if !covered(c) {", "cartalith-urban", U))
MUTANTS.append(("pier_reach_test_dropped", W, "            e += 2.0;\n            // The reference's piers, `pier_reach` long from its water edge at half the line's width, already stand\n            // in the drawn water: its works are at the water, and nothing moves (the town's line is drawn a few\n            // metres wider than the map's river almost everywhere; seed 483920 at 2 048 x 1 311 had 103 of 246 towns\n            // move by a few metres without this test). Also what bounds the walk.\n            if e >= half - pier_reach {", "            e += 2.0;\n            if e >= half + 1.0e9 {", "cartalith-urban", U))
MUTANTS.append(("back_walk_pier_test_dropped", W, "            // just behind the centreline.\n            if e >= half - pier_reach {", "            // just behind the centreline.\n            if false {", "cartalith-urban", U))

MUTANTS.append(("edge_points_not_preferred", W, "    let keep = if enough(found) && found.contains(&false) {", "    let keep = if false && enough(found) && found.contains(&false) {", "cartalith-urban", U))
MUTANTS.append(("points_kept_with_one", W, "    let enough = |k: &[bool]| k.iter().filter(|&&x| x).count() >= 2;", "    let enough = |k: &[bool]| k.iter().filter(|&&x| x).count() >= 1;", "cartalith-urban", U))
MUTANTS.append(("far_bank_points_kept", W, "ref_ok.push(o.market_bank.is_none() || on_market_bank(&o.drawn_rivers, shore[i] + nm * inset, m));", "ref_ok.push(true);", "cartalith-urban", U))
MUTANTS.append(("filter_dropped", W, "    keep_quay_points(&found, &ref_ok, [&mut quay, &mut water_edge, &mut inland]);", "", "cartalith-urban", U))
MUTANTS.append(("guard_trigger_dropped", G, "    town.graph.edges.iter().any(|e| e.prov == crate::water::QUAY_LANE_PROV).then_some(1.0)", "    None", "cartalith-urban", U))
MUTANTS.append(("guard_share_setback", G, "    town.graph.edges.iter().any(|e| e.prov == crate::water::QUAY_LANE_PROV).then_some(1.0)", "    town.graph.edges.iter().any(|e| e.prov == crate::water::QUAY_LANE_PROV).then_some(crate::setback::housing_keep(sb))", "cartalith-urban", U))
