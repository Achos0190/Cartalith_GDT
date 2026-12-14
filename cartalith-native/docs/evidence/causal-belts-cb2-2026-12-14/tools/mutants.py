"""Named literal mutants for CB-2 (`cartalith_terrain::belt`'s envelope, `planet_window::pair_margins`, the engine's
wiring) and CB-0's engine test as CB-2 rewrote it: exact replace (asserted to occur once, CRLF read as LF), run the test
that guards it, expect red (a build error is reported apart, never as KILLED), restore the file's original bytes in
`finally`. CB-0's `mutants.py`, re-pointed. Usage: python -I mutants.py <name>... (no names: all). CARGO_TARGET_DIR
under C:/cw. Run alone, never beside another cargo build of this tree."""
import subprocess, sys, os
ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", ".."))  # cartalith-native/
B = "crates/cartalith-terrain/src/belt.rs"
W = "crates/cartalith-terrain/src/planet_window.rs"
E = "crates/cartalith-engine/src/lib.rs"
T = lambda name: ["-p", "cartalith-terrain", "--lib", name]
OWN = T("a_margin_reads_its_own_summit_not_the_maps")
WIDE = T("a_section_is_no_wider_than_300_km_or_a_third_of_its_margin")
ENDS = T("a_crest_plunges_at_a_junction_and_where_the_margin_ends")
COAST = T("a_collision_plunges_out_to_sea_and_an_arc_does_not")
CUL = T("the_culmination_has_mean_one_and_no_seam")
JOIN = T("the_envelope_joins_in_metres_and_keeps_the_sea")
GROUND = T("the_ground_under_a_belt_loses_its_stamps_and_nothing_else")
PAIRS = T("a_pair_is_measured_by_its_edges_and_ends_at_its_junctions")
ENG2 = ["-p", "cartalith-engine", "--lib", "belt_causal_draws_each_margins_own_crest"]
ENG0 = ["-p", "cartalith-engine", "--lib", "belt_causal_moves_only_belts_drawn_in_zones"]
M = {
 # The crest: the margin's own summit and the measured share.
 "no_share": (B, "    let target = SUMMIT_CREST_SHARE * summit;\n", "    let target = summit;\n", OWN),
 "no_length": (B, "let summit = (cz.summit)(v_cm, on.length_km);", "let summit = (cz.summit)(v_cm, 0.0);", OWN),
 # The bounds.
 "max_400": (B, "pub const SECTION_MAX_KM: f64 = 300.0;", "pub const SECTION_MAX_KM: f64 = 400.0;", WIDE),
 "length_half": (B, "pub const SECTION_LENGTH_SHARE: f64 = 1.0 / 3.0;", "pub const SECTION_LENGTH_SHARE: f64 = 1.0 / 2.0;", WIDE),
 # The ends and the coast.
 "junction_whole": (B, "let end = smoothstep(0.0, width, to_junction).min(", "let end = 1.0f64.min(", ENDS),
 "type_end_whole": (B, ".min(smoothstep(0.5, 1.0, typed[k]))", "", ENDS),
 "coast_ignored": (B, "let coast = if cz.sea[i] {", "let coast = if false {", COAST),
 # The culmination.
 "culmination_biased": (B, "1.0 + CULMINATION_DEPTH * (0.5 - n)", "1.0 + CULMINATION_DEPTH * (1.0 - n)", CUL),
 "culmination_seam": (B, "(i as i64).rem_euclid(w) as i32", "i as i32", CUL),
 # The join.
 "metre_unscaled": (B, "    let per_m = (1.0 - c0) / peak_m.max(1.0);\n", "    let per_m = 1.0 / peak_m.max(1.0);\n", JOIN),
 "core_always": (B, "} else if z == zone::CORE && v > c0 {", "} else if z == zone::CORE {", JOIN),
 "stands_on_raw0": (B, "let v = (f64::from(u) - mn) / range + f64::from(e) * per_m;", "let v = n0 + f64::from(e) * per_m;", JOIN),
 # The ground under the envelope: the stamps a drawn belt replaces taken off.
 "ground_kept": (B, "oro.iter().zip(&drawn).map(|(&s, &w)| s * (1.0 - w.clamp(0.0, 1.0))).collect()",
                 "oro.iter().zip(&drawn).map(|(&s, &_w)| s).collect()", GROUND),
 # The pair lengths and junctions.
 "no_crofton": (W, "v.length_km *= ckm * std::f64::consts::FRAC_PI_4;", "v.length_km *= ckm;", PAIRS),
 "no_junction": (W, "if distinct >= 3 {", "if distinct >= 4 {", PAIRS),
 # The engine's wiring.
 "causal_not_passed": (E, "BeltInputs { causal: Some(causal), ..*inp }", "BeltInputs { causal: None, ..*inp }", ENG2),
 "world_own_grid": (E, "let pairs = cartalith_terrain::planet_window::planet_margins(&planet, p.tect.seed, p.tect.warp);",
                    "let pairs = if world { cartalith_terrain::planet_window::pair_margins(&plate_id, gw, gh, inp.frame.cell_km) } "
                    "else { cartalith_terrain::planet_window::planet_margins(&planet, p.tect.seed, p.tect.warp) };", ENG2),
 "ground_unused": (E, "envelope = Some((raw0, height(Some(&under)), env_m,", "envelope = Some((raw0, height(Some(&oro)), env_m,", ENG2),
 "summit_fit_swapped": (E, "let summit = if p.peak_earth { peak_from_energy_earth } else { peak_from_energy };",
                        "let summit = if p.peak_earth { peak_from_energy } else { peak_from_energy_earth };", ENG2),
 # CB-0's engine test, as CB-2 rewrote it.
 "causal_unfiltered": (E, "belt_rock.as_ref().filter(|_| p.tect.belt_causal).map(", "belt_rock.as_ref().map(", ENG0),
 "zone_not_passed": (E, "                zone: causal_zone,\n", "                zone: None,\n", ENG0),
}
names = sys.argv[1:] or list(M)
env = dict(os.environ, CARGO_TARGET_DIR=os.environ.get("CARGO_TARGET_DIR", "C:/cw/cb2_t"))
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
        r = subprocess.run(["cargo", "test", *args], cwd=ROOT, env=env, capture_output=True, text=True)
        out = r.stdout + r.stderr
        red = r.returncode != 0 and ("FAILED" in out or "panicked" in out)
        build_error = r.returncode != 0 and not red
        line = [l for l in out.splitlines() if l.startswith("test result")]
        verdict = "KILLED" if red else ("BUILD_ERROR" if build_error else "SURVIVED")
        print(f"MUTANT {n}: {verdict} (exit {r.returncode}) {line[-1] if line else ''}", flush=True)
        if build_error:
            print(out[-1500:])
    finally:
        open(p, "wb").write(raw)
