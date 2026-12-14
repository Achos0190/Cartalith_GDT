"""Named literal mutants for BR-3 and LB-3 (`cartalith_terrain::belt`'s fold field, `geology::build_geology`'s fold
reading, the engine's wiring and the app's switch): exact replace (asserted to occur once, CRLF read as LF), run the
test that guards it, expect red, restore the file's original bytes in `finally`. Usage:
python -I mutants.py <name>... (no names: all). CARGO_TARGET_DIR under C:/cw. Run alone, never beside another cargo
build of this tree's debug target."""
import subprocess, sys, os
ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", ".."))  # cartalith-native/
B = "crates/cartalith-terrain/src/belt.rs"
G = "crates/cartalith-terrain/src/geology.rs"
E = "crates/cartalith-engine/src/lib.rs"
P = "crates/cartalith-godot/src/params.rs"
T = lambda name: ["-p", "cartalith-terrain", "--lib", name]
WAVE = T("the_fold_wavelength_is_27_times_the_member")
STYLE = T("a_shale_fold_verges_and_a_salt_fold_is_a_box")
MEAN = T("the_fold_field_has_no_mean_and_fades_below_the_grid")
HEAD = T("a_head_on_belt_draws_parallel_plunging_folds_at_the_columns_wavelength")
OBL = T("oblique_convergence_turns_the_fold_axes_en_echelon")
ROCK = T("folds_put_the_member_on_the_crests_and_shale_in_the_valleys")
ENG = ["-p", "cartalith-engine", "--lib", "belt_folds_move_only_drawn_belts_on_a_fine_grid"]
APP = ["-p", "cartalith-godot", "--test", "params_mapping", "exactly_the_ruled_divergences_ship_at_the_app_boundary"]
LOAD = ["-p", "cartalith-godot", "--test", "params_mapping", "a_state_this_port_does_not_recognise_is_survivable"]
M = {
 "per_competent_20": (B, "pub const FOLD_PER_COMPETENT: f64 = 27.0;", "pub const FOLD_PER_COMPETENT: f64 = 20.0;", WAVE),
 "phase_stretched": (B, "a.side * a.s_km * a.theta.sin()) / lam;", "a.side * a.s_km * a.theta.sin()) / (1.5 * lam);", HEAD),
 "forelimb_symmetric": (B, "pub const FORELIMB_SHARE: f64 = 0.35;", "pub const FORELIMB_SHARE: f64 = 0.5;", STYLE),
 "no_box_fold": (B, "let boxed = sharp * smoothstep(0.2, 0.8, sym) + (1.0 - sharp) * sym;", "let boxed = sym;", STYLE),
 "box_on_any_grid": (B, "pub const BOX_MIN_CELLS: (f64, f64) = (8.0, 16.0);", "pub const BOX_MIN_CELLS: (f64, f64) = (0.0, 0.1);", STYLE),
 "mean_not_removed": (B, "pub const FOLD_MEAN: f64 = 0.35;", "pub const FOLD_MEAN: f64 = 0.0;", MEAN),
 "short_pieces_folded": (B, "pub const FOLD_PIECE_KM: (f64, f64) = (60.0, 200.0);", "pub const FOLD_PIECE_KM: (f64, f64) = (0.0, 1.0);", MEAN),
 "piece_no_wrap": (B, "                        nx = nx.rem_euclid(w as i64);", "                        continue;", T("a_margin_piece_is_measured_by_its_own_cells")),
 "no_fade": (B, "pub const FOLD_MIN_CELLS: (f64, f64) = (2.5, 4.0);", "pub const FOLD_MIN_CELLS: (f64, f64) = (0.0, 0.1);", MEAN),
 "never_plunges": (B, "pub const PLUNGE: (f64, f64) = (0.25, 0.5);", "pub const PLUNGE: (f64, f64) = (-1.0, -0.5);", HEAD),
 "shear_flipped": (B, "let shear_dir = if sh > 0.0 { (ny, -nx) } else { (-ny, nx) };",
                   "let shear_dir = if sh > 0.0 { (-ny, nx) } else { (ny, -nx) };", OBL),
 "theta_doubled": (B, "let theta = (0.5 * sh.abs().atan2(c))", "let theta = (sh.abs().atan2(c))", OBL),
 "side_constant": (B, "side: if up == (upper == b) { 1.0 } else { -1.0 },", "side: 1.0,", OBL),
 "merge_drops_folds": (B, "                    if inp.folds {\n                        folds[i] = f;\n                    }\n", "", HEAD),
 "folds_not_added": (B, "            *u += (f64::from(f) * t_scale) as f32;", "            *u += 0.0;", HEAD),
 "rock_crest_valley_swapped": (G, "b.fold.get(i).is_some_and(|&f| f < 0.0)", "b.fold.get(i).is_some_and(|&f| f > 0.0)", ROCK),
 "rock_basin_folded": (G, "if bz != zone::FORELAND_BASIN && b.fold.get(i)", "if b.fold.get(i)", ROCK),
 "engine_unwired": (E, "            folds: p.tect.belt_folds,\n        });", "            folds: false,\n        });", ENG),
 "rock_unwired": (E, "BeltRock { zone, frame: *frame, fold })", "BeltRock { zone, frame: *frame, fold: &[] })", ENG),
 "app_default_off": (P, "    p.tect.belt_folds = true;\n", "    p.tect.belt_folds = false;\n", APP),
 "absent_key_on": (P, "    (\"tect.belt_folds\", Value::Bool(false)),", "    (\"tect.belt_folds\", Value::Bool(true)),", LOAD),
}
names = sys.argv[1:] or list(M)
env = dict(os.environ, CARGO_TARGET_DIR=os.environ.get("CARGO_TARGET_DIR", "C:/cw/br3_target"))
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
