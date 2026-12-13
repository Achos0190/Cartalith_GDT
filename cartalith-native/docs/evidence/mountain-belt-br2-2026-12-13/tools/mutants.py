"""Named literal mutants for BR-2 and LB-2 (`cartalith_terrain::belt`, the engine's switch, the app's params row): exact
replace (asserted to occur once, matched with CRLF read as LF), run the test that guards it, expect red, restore the
file's original bytes in `finally`. Usage: python -I mutants.py <name>... (no names: all). CARGO_TARGET_DIR under
C:/cw. Run alone, after the measurements, never beside another cargo build of this tree."""
import subprocess, sys, os
ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", ".."))  # cartalith-native/
B = "crates/cartalith-terrain/src/belt.rs"
E = "crates/cartalith-engine/src/lib.rs"
P = "crates/cartalith-godot/src/params.rs"
T = ["-p", "cartalith-terrain", "--lib"]
M = {
 # C4: the side comes from the plates.
 "upper_arms_swapped": (B, "            if push_a > push_b { b } else { a }\n", "            if push_a > push_b { a } else { b }\n",
                        T + ["the_upper_plate_carries_the_hinterland"]),
 "oc_vote_swapped": (B, "            if vote_a >= vote_b { a } else { b }\n", "            if vote_a >= vote_b { b } else { a }\n",
                     T + ["the_continent_overrides_an_ocean"]),
 # LB-2: the column read into the section.
 "retro_ignores_salt": (B, "retro_slope: taper * (RETRO_K - (RETRO_K - 1.0) * f.salt),", "retro_slope: taper * RETRO_K,",
                        T + ["the_column_and_the_convergence_shape_the_section"]),
 "reach_ignored": (B, "fore_slope: taper / reach,", "fore_slope: taper,",
                   T + ["the_column_and_the_convergence_shape_the_section"]),
 "salt_taper_flat": (B, "pub const WEDGE_SLOPE_SALT: f64 = 17.5;", "pub const WEDGE_SLOPE_SALT: f64 = 34.9;",
                     T + ["the_column_and_the_convergence_shape_the_section"]),
 "arches_flat": (B, "(ARCH_SHARE * top * bump * arch, zone::BASEMENT_ARCHES)", "(0.0, zone::BASEMENT_ARCHES)",
                 T + ["salt_and_basement_change_the_section"]),
 # D2: the type from the convergence.
 "plateau_slow": (B, "pub const PLATEAU_CM: (f64, f64) = (3.0, 6.5);", "pub const PLATEAU_CM: (f64, f64) = (1.5, 4.0);",
                  T + ["the_column_and_the_convergence_shape_the_section"]),
 # The section's shape.
 "wedge_cliff": (B, "(top - s.fore_slope * u, if u >= toe", "(top, if u >= toe",
                 T + ["the_collision_section_runs_basin_wedge_core_retro"]),
 "arc_on_coast": (B, "pub const ARC_TRENCH_KM: f64 = 160.0;", "pub const ARC_TRENCH_KM: f64 = 0.0;",
                  T + ["the_subduction_section_has_trench_forearc_arc"]),
 # The switch (section 7p).
 "switch_ignored": (E, ".filter(|_| p.world_structure.enabled && p.tect.belt_zones);", ".filter(|_| p.world_structure.enabled);",
                    ["-p", "cartalith-engine", "--lib", "belt_zones_move_only_maps_with_a_planet_frame"]),
 "absent_loads_on": (P, '("tect.belt_zones", Value::Bool(false)),', '("tect.belt_zones", Value::Bool(true)),',
                     ["-p", "cartalith-godot", "--test", "params_mapping", "a_state_this_port_does_not_recognise_is_survivable"]),
 "default_on": (P, "    p.tect.belt_zones = false;", "    p.tect.belt_zones = true;",
                ["-p", "cartalith-godot", "--test", "params_mapping", "exactly_the_ruled_divergences_ship_at_the_app_boundary"]),
 # The coast (keep_coast) and the spread sections (spread_field).
 "coast_open": (B, "let shaped = |h0: f32, z: u8| f64::from(h0) >= coast || z == zone::CORE;",
                "let shaped = |_h0: f32, _z: u8| true;", T + ["the_belt_does_not_move_the_coast"]),
 "core_stays_sea": (B, "let shaped = |h0: f32, z: u8| f64::from(h0) >= coast || z == zone::CORE;",
                    "let shaped = |h0: f32, _z: u8| f64::from(h0) >= coast;", T + ["the_belt_does_not_move_the_coast"]),
 "basin_drowns": (B, "f64::from(h).max(coast + f64::from(COAST_FLOOR_SHARE) * (f64::from(h0) - coast))", "f64::from(h)",
                  T + ["the_belt_does_not_move_the_coast"]),
 "spread_off": (B, "    let b = crate::gauss_blur(values, r, w, h, wrap);", "    let b = values.to_vec();",
                T + ["a_section_parameter_spreads_without_a_step"]),
}
names = sys.argv[1:] or list(M)
env = dict(os.environ, CARGO_TARGET_DIR=os.environ.get("CARGO_TARGET_DIR", "C:/cw/mb_target"))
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
        line = [l for l in out.splitlines() if l.startswith("test result")]
        print(f"MUTANT {n}: {'KILLED' if red else 'SURVIVED'} (exit {r.returncode}) {line[-1] if line else ''}", flush=True)
        if r.returncode != 0 and not red:
            print(out[-1500:])
    finally:
        open(p, "wb").write(raw)
