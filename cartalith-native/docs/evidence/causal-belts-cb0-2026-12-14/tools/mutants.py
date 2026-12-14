"""Named literal mutants for CB-0 (`cartalith_terrain::orogen`'s zone weights, the engine's wiring and late breach
mask, the app's switch) and CB-1 (`cartalith_terrain::foreland::beds_at`): exact replace (asserted to occur once, CRLF
read as LF), run the test that guards it, expect red (a build error is reported apart, never as KILLED), restore the
file's original bytes in `finally`. BR-3's `mutants.py`, re-pointed. Usage: python -I mutants.py <name>... (no names:
all). CARGO_TARGET_DIR under C:/cw. Run alone, never beside another cargo build of this tree."""
import subprocess, sys, os
ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", ".."))  # cartalith-native/
O = "crates/cartalith-terrain/src/orogen.rs"
F = "crates/cartalith-terrain/src/foreland.rs"
E = "crates/cartalith-engine/src/lib.rs"
P = "crates/cartalith-godot/src/params.rs"
T = lambda name: ["-p", "cartalith-terrain", "--lib", name]
ZONES = T("zones_hold_the_gullies_and_the_lift_off_the_fold_belt")
SHAPE = T("the_bed_stack_has_the_designs_shape")
PATCH = T("the_bed_stack_is_one_per_patch_and_a_function_of_planet_km")
ENG = ["-p", "cartalith-engine", "--lib", "belt_causal_moves_only_belts_drawn_in_zones"]
APP = ["-p", "cartalith-godot", "--test", "params_mapping", "exactly_the_ruled_divergences_ship_at_the_app_boundary"]
LOAD = ["-p", "cartalith-godot", "--test", "params_mapping", "a_state_this_port_does_not_recognise_is_survivable"]
HIDE = ["-p", "cartalith-godot", "--test", "params_it", "internal_switches_keep_their_rows_and_are_offered_nowhere"]
M = {
 # CB-0, the relief stage.
 "gully_fold_kept": (O, "!matches!(z, FOLD_BELT | INTERNAL | RETRO | FORELAND_BASIN | BASEMENT_ARCHES)",
                     "!matches!(z, INTERNAL | RETRO | FORELAND_BASIN | BASEMENT_ARCHES)", ZONES),
 "lift_unweighted": (O, "(lift * wl + (r[i] as f64 - mean) * wg)", "(lift + (r[i] as f64 - mean) * wg)", ZONES),
 "ramp_zero": (O, "pub const ZONE_RAMP_KM: f64 = 10.0;", "pub const ZONE_RAMP_KM: f64 = 0.0;", ZONES),
 # CB-0, the engine.
 "causal_unfiltered": (E, "belt_rock.as_ref().filter(|_| p.tect.belt_causal).map(", "belt_rock.as_ref().map(", ENG),
 "zone_not_passed": (E, "                zone: causal_zone,\n", "                zone: None,\n", ENG),
 "breach_zone_dropped": (E, "u8::from(b >= pin || zone.is_some_and(|z| z[i] != cartalith_terrain::belt::zone::NONE))",
                         "u8::from(b >= pin || zone.is_some_and(|z| z[i] == 255))", ENG),
 # CB-0, the app's switch.
 "app_default_on": (P, "    p.tect.belt_causal = false;\n", "    p.tect.belt_causal = true;\n", APP),
 "absent_key_on": (P, "    (\"tect.belt_causal\", Value::Bool(false)),", "    (\"tect.belt_causal\", Value::Bool(true)),", LOAD),
 "offered": (P, "\"tect.belt_folds\", \"tect.belt_causal\", \"volc.gully_by_kind\",", "\"tect.belt_folds\", \"volc.gully_by_kind\",", HIDE),
 # CB-1, the bed stack.
 "detachment_half": (F, "pub const DETACHMENT_SHARE: f64 = 0.1;", "pub const DETACHMENT_SHARE: f64 = 0.5;", SHAPE),
 "weak_ratio_4": (F, "pub const WEAK_RATIO_MAX: f64 = 2.0;", "pub const WEAK_RATIO_MAX: f64 = 4.0;", SHAPE),
 "member_copied": (F, "(COMPETENT_KM.1 - COMPETENT_KM.0) * draw(11));", "(COMPETENT_KM.1 - COMPETENT_KM.0) * draw(4));", SHAPE),
 "weak_sandstone": (F, "beds.push(Bed { rock: Rock::Shale, thickness_km: weak_km * w / wsum });",
                    "beds.push(Bed { rock: Rock::Sandstone, thickness_km: weak_km * w / wsum });", SHAPE),
 "cell_from_point": (F, "let (i, j) = ((c.segment % nx) as i32, (c.segment / nx) as i32);",
                     "let (i, j) = (((x_km / 500.0) as u32 % nx) as i32, (c.segment / nx) as i32);", PATCH),
}
names = sys.argv[1:] or list(M)
env = dict(os.environ, CARGO_TARGET_DIR=os.environ.get("CARGO_TARGET_DIR", "C:/cw/cb0_target"))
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
