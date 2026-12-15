"""Named literal mutants for CB-3b (the causal ground read at the stamped field's scale, Ruling KP (b)), with CB-3's
mutants re-run because CB-3b rewrote `belt::ground_field` (their literals re-pointed) and the tests that guard them,
and CB-0's two, whose test CB-3b re-read (the raised share). Exact replace (asserted to occur once, CRLF read as LF),
run the test that guards it, expect red (a build error is reported apart, never as KILLED), restore the file's
original bytes in `finally`. CB-3's `mutants.py`, extended; it prints the guards' own `CB-0:`, `CB-3:` and `CB-3b:`
lines, so a threshold's distance from each mutant can be read. Usage: python -I mutants.py <name>... (no names: all).
CARGO_TARGET_DIR under C:/cw. Run alone, never beside another cargo build of this tree."""
import subprocess, sys, os
ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", ".."))  # cartalith-native/
B = "crates/cartalith-terrain/src/belt.rs"
E = "crates/cartalith-engine/src/lib.rs"
T = lambda name: ["-p", "cartalith-terrain", "--lib", name]
G = lambda name: ["-p", "cartalith-engine", "--lib", name]
JOIN = T("the_envelope_joins_in_metres_and_keeps_the_sea")
LEVEL = T("the_envelope_stands_on_the_levelled_ground")
ENG3 = G("belt_causal_levels_the_ground_before_the_envelope")
ENGG = G("belt_causal_ground_loses_the_stamps_under_its_zones")
ENGA = G("belt_causal_takes_the_planets_unit_anchor")
ENGK = G("belt_causal_anchor_leaves_ruling_kf_gate_alone")
ENG2 = G("belt_causal_draws_each_margins_own_crest")
ENG0 = G("belt_causal_moves_only_belts_drawn_in_zones")
STAMP = T("the_ground_reads_at_the_stamped_scale")
ENG3B = G("belt_causal_reads_the_ground_at_the_stamped_scale")
ANCHOR = "(planet_collision_energy_cm_yr(p), cartalith_terrain::planet_window::PLANET_KM)"
M = {
 # CB-3b (Ruling KP (b)): the ground read at the stamped field's scale.
 "top_own_range": (B, "    let span = f64::from(top.max(own_top)) - coast;\n", "    let span = f64::from(own_top) - coast;\n", STAMP),
 "top_own_range_eng": (B, "    let span = f64::from(top.max(own_top)) - coast;\n", "    let span = f64::from(own_top) - coast;\n", ENG3B),
 "top_unclamped": (B, "    let span = f64::from(top.max(own_top)) - coast;\n", "    let span = f64::from(top) - coast;\n", STAMP),
 "floor_own_scale": (B, "(at_scale(h0) - c0)) as f32;", "(f64::from(*g) - c0)) as f32;", STAMP),
 "top_not_passed": (E, "ground_field(&raw0, &under, share, top)", "ground_field(&raw0, &under, share, f32::NEG_INFINITY)", ENG3B),
 "stamped_without_stamps": (E, "let old = smooth_orogeny(&build_orogeny_field(&graph.polylines,", "let old = smooth_orogeny(&build_orogeny_field(&[],", ENG3B),
 # CB-3: the levelling runs on the ground before the envelope, once.
 "no_level": (E, "            level_land(p, &mut ground, sea, None, gw, gh, world);\n", "", ENG3),
 "old_site_again": (E, "    if p.hypsometry_earth && causal_sea.is_none() {", "    if p.hypsometry_earth {", ENG3),
 # CB-3: the world solves its sea level again (section 11.8's fallback for B13a), at both places it is set; the
 # mutants keep S0's level, as CB-3's first build did.
 "sea_kept": (E, "    let sea_level = if let Some(s) = early_sea {\n", "    let sea_level = if let Some(s) = early_sea.or(causal_sea) {\n", ENG3),
 "early_sea_kept": (E, "        Some(if p.world_structure.enabled {", "        Some(if let Some(s) = causal_sea { s } else if p.world_structure.enabled {", ENG3),
 # CB-3: the planet unit anchor.
 "anchor_map_width": (E, ANCHOR, "(planet_collision_energy_cm_yr(p), p.map_width_km)", ENGA),
 "anchor_window_energy": (E, ANCHOR, "(collision_energy_cm_yr(p), cartalith_terrain::planet_window::PLANET_KM)", ENGA),
 "gate_reads_anchor": (E, "    if p.peak_auto && causal_anchor(p) { map_peak_m(p) } else { p.peak_m }\n", "    p.peak_m\n", ENGK),
 "anchor_ungated": (E, "    p.tect.belt_causal && p.world_structure.enabled && p.tect.belt_zones", "    p.world_structure.enabled && p.tect.belt_zones", ENGA),
 # CB-3: the join on the levelled ground, and the ground and sea `ground_field` gives.
 "env_on_unlevelled": (B, "            let g = f64::from(g);\n", "            let g = f64::from(*f);\n", LEVEL),
 "floor_unlevelled": (B, "*f = (g + e).max(c0 + f64::from(COAST_FLOOR_SHARE) * (g - c0)) as f32;",
                      "*f = (g + e).max(c0 + f64::from(COAST_FLOOR_SHARE) * (f64::from(*f) - c0)) as f32;", LEVEL),
 "ground_floor_dropped": (B, "*g = at_scale(u).max(c0 + f64::from(COAST_FLOOR_SHARE) * (at_scale(h0) - c0)) as f32;",
                          "*g = (at_scale(u) + 0.0 * at_scale(h0)) as f32;", LEVEL),
 "sea_not_coast": (B, "    (ground, c0)\n}", "    (ground, coast)\n}", LEVEL),
 # CB-2's join mutants, re-pointed at the split functions.
 "metre_unscaled": (B, "    let per_m = (1.0 - c0) / peak_m.max(1.0);\n", "    let per_m = 1.0 / peak_m.max(1.0);\n", JOIN),
 "core_always": (B, "            if z == zone::CORE && v > c0 {", "            if z == zone::CORE {", JOIN),
 "ground_on_raw0": (B, "            *g = at_scale(u).max(", "            *g = at_scale(h0).max(", JOIN),
 # CB-2's survivor, now guarded by CB-3's ground test.
 "ground_unused": (E, "                envelope = Some((raw0, height(Some(&under)), env_m,",
                   "                envelope = Some((raw0, height(Some(&oro)), env_m,", ENGG),
 # CB-2's and CB-0's engine mutants, whose tests CB-3 edited (the instrument's type) or whose worlds it moved.
 "causal_not_passed": (E, "BeltInputs { causal: Some(causal), ..*inp }", "BeltInputs { causal: None, ..*inp }", ENG2),
 "summit_fit_swapped": (E, "let summit = if p.peak_earth { peak_from_energy_earth } else { peak_from_energy };",
                        "let summit = if p.peak_earth { peak_from_energy } else { peak_from_energy_earth };", ENG2),
 "world_own_grid": (E, "let pairs = cartalith_terrain::planet_window::planet_margins(&planet, p.tect.seed, p.tect.warp);",
                    "let pairs = if world { cartalith_terrain::planet_window::pair_margins(&plate_id, gw, gh, inp.frame.cell_km) } "
                    "else { cartalith_terrain::planet_window::planet_margins(&planet, p.tect.seed, p.tect.warp) };", ENG2),
 "causal_unfiltered": (E, "belt_rock.as_ref().filter(|_| p.tect.belt_causal).map(", "belt_rock.as_ref().map(", ENG0),
 "zone_not_passed": (E, "                zone: causal_zone,\n", "                zone: None,\n", ENG0),
}
names = sys.argv[1:] or list(M)
env = dict(os.environ, CARGO_TARGET_DIR=os.environ.get("CARGO_TARGET_DIR", "C:/cw/cb3b_dbg"))
for n in names:
    f, a, b, args = M[n]
    p = os.path.join(ROOT, f)
    raw = open(p, "rb").read()
    s = raw.decode("utf-8")
    crlf = "\r\n" in s
    lf = s.replace("\r\n", "\n")
    assert lf.count(a) == 1, (n, lf.count(a))
    try:
        m = lf.replace(a, b)
        open(p, "wb").write((m.replace("\n", "\r\n") if crlf else m).encode("utf-8"))
        r = subprocess.run(["cargo", "test", *args, "--", "--nocapture"], cwd=ROOT, env=env, capture_output=True, text=True)
        out = r.stdout + r.stderr
        red = r.returncode != 0 and ("FAILED" in out or "panicked" in out)
        build_error = r.returncode != 0 and not red
        line = [l for l in out.splitlines() if l.startswith("test result")]
        verdict = "KILLED" if red else ("BUILD_ERROR" if build_error else "SURVIVED")
        print(f"MUTANT {n}: {verdict} (exit {r.returncode}) {line[-1] if line else ''}", flush=True)
        ls = out.splitlines()
        for k, l in enumerate(ls):
            if l.startswith(("CB-0:", "CB-3:", "CB-3b:")):
                print("   ", l.strip()[:300], flush=True)
            if "panicked at" in l:
                print("   ", l.strip()[:200], "|", (ls[k + 1].strip()[:300] if k + 1 < len(ls) else ""), flush=True)
        if build_error:
            print(out[-1500:])
    finally:
        open(p, "wb").write(raw)
