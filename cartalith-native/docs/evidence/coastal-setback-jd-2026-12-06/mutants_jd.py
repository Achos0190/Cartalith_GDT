"""Ruling JD: the named literal mutants (`cartalith_urban::water::drawn_edge`, `HarbourOpts::drawn_rivers`, the rules
version, and the census's `cs0_sea_across_river`). Run from cartalith-native: python -I mutants.py mutants_jd.py"""
UJ = ["--lib", "--", "generate::tests::"]
CF = ["--lib", "--", "town_freeze"]
CN = ["--lib", "--", "the_census_reads_a_sea"]
W = "crates/cartalith-urban/src/water.rs"
G = "crates/cartalith-urban/src/generate.rs"
F = "crates/cartalith-civ/src/town_freeze.rs"
C = "crates/cartalith-godot/src/town_river_census.rs"
WALK = "    (0..=n).any(|t| {\n        let f = t as f64 / n as f64;\n        let (x, y) = (market.0"
MUTANTS = [
    ("no_cover_not_refused", W, "    let Some(widest) = cover.iter().map(|s| s.2).max_by(f64::total_cmp) else {", "    let Some(widest) = cover.iter().map(|s| s.2).max_by(f64::total_cmp).or(Some(0.0)) else {", "cartalith-urban", UJ),
    ("edge_walk_ignores_strokes", W, "    while cover.iter().any(|s| covers(s, c + n * e)) {", "    while false && cover.iter().any(|s| covers(s, c + n * e)) {", "cartalith-urban", UJ),
    ("quay_not_past_edge", W, "    let mut q = e + 4.0;", "    let mut q = e;", "cartalith-urban", UJ),
    ("quay_ignores_town_water", W, "    while site.is_water(c + n * q) {", "    while false && site.is_water(c + n * q) {", "cartalith-urban", UJ),
    ("edge_not_used", W, "let (e, q) = drawn_edge(site, &o.drawn_rivers, shore[i], nl, m);", "let (e, q) = (site.river_w / 2.0, site.river_w / 2.0 + 4.0); let _ = drawn_edge(site, &o.drawn_rivers, shore[i], nl, m);", "cartalith-urban", UJ),
    ("strokes_not_passed", G, "drawn_rivers: if port_moved { opts.drawn_rivers.clone() } else { Vec::new() },", "drawn_rivers: Vec::new(),", "cartalith-urban", UJ),
    ("rules_version_22", F, "pub const URBAN_RULES_VERSION: u32 = 23;", "pub const URBAN_RULES_VERSION: u32 = 22;", "cartalith-civ", CF),
    ("census_river_test_dropped", C, "&& grid[j as usize * w + i as usize] == b'3'", "&& grid[j as usize * w + i as usize] == b'9'", "cartalith-godot", CN),
    ("census_walk_short", C, WALK, WALK.replace("(0..=n)", "(0..=n / 4)"), "cartalith-godot", CN),
    ("width_cap_dropped", W, "        if e > start + widest {", "        if e > start + widest + 1.0e9 {", "cartalith-urban", UJ),
    ("market_bank_test_dropped", W, "    if joined { (e, q) } else { reference }", "    if joined || true { (e, q) } else { reference }", "cartalith-urban", UJ),
    ("raster_reach_tiny", W, "pub const QUAY_RASTER_REACH_M: f64 = 62.0;", "pub const QUAY_RASTER_REACH_M: f64 = 4.0;", "cartalith-urban", UJ),
]
