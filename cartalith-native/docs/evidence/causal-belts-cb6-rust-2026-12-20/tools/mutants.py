"""Named literal mutants for CB-6's stage 5 (`belt::structure`, its engine wiring and `Belt::normal`). Exact replace
(asserted to occur once, CRLF read as LF), run the test that guards it, expect red (a build error is reported apart,
never as KILLED), restore the file's original bytes in `finally`. After the arc cores' `mutants.py`.

    python -I mutants.py [--check] <name>...     # no names: all; --check only asserts every literal occurs once

CARGO_TARGET_DIR under C:/cw. Run alone, never beside another cargo build of this tree.
"""
import os
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", ".."))  # cartalith-native/
S = "crates/cartalith-terrain/src/belt/structure.rs"
B = "crates/cartalith-terrain/src/belt.rs"
E = "crates/cartalith-engine/src/lib.rs"
T = lambda name: ["-p", "cartalith-terrain", "--lib", name]  # noqa: E731
G = lambda name: ["-p", "cartalith-engine", "--lib", name]  # noqa: E731
TIP = T("a_folds_axis_is_numbered_from_one_tip_to_the_other")
DRAW = T("the_draws_are_the_normal_and_the_uniform")
OFF = T("with_the_folds_off_stage_5_is_stage_3_filled")
FILL = T("the_fill_takes_the_belts_own_basins_and_leaves_lakes_outside")
WANDER = T("the_wander_noise_is_smooth_and_varied")
GROUND = T("folds_stand_only_on_ground_that_folds")
SHEET = T("thrust_sheets_stand_twice_as_far_apart")
SPACE = T("crests_stand_a_real_spacing_apart")
AMP = T("the_amplitude_stays_under_its_cap_and_off_the_sea")
SAMPLE = T("no_fold_under_two_cells_a_spacing")
STRIKE = T("the_strike_lies_across_the_fall_of_e")
TURN = T("the_turn_is_bounded_and_real")
CHAIN = T("a_chain_dips_only_at_its_links")
SHORT = T("a_short_whaleback_is_lower")
AXES = T("axes_are_ordered_lines_in_planet_km")
READ = T("the_bar_readers_read_lines_and_loops")
NORMAL = T("a_causal_belt_records_its_margins_normal")
ENG = G("belt_causal_stage_5_stands_whalebacks_on_the_joined_field")
# Added after the first run (2026-12-20), for its survivors.
MINKM = T("a_whaleback_shorter_than_six_km_is_dropped")
BEND = T("an_axis_turns_into_a_bend_over_forty_km")
SYNC = T("the_synclines_fill_to_a_graded_floor")
SALT = T("the_spacing_reads_the_salt")
WEIGH = T("the_strike_weighs_the_wedge_and_averages_over_forty_km")
CANDS = T("the_candidates_draw_round_4s_numbers")
NOSE_T = T("the_nose_is_the_sine_to_the_seven_tenths")
LOWLAND = T("a_plain_that_drains_already_is_not_raised_by_the_lowland_grade")
M = {
    # placing (row 5) and the prototype's fault
    "t_prototype_order": (S, "let pos = if e < left { total - left + e } else { total - 1 - e };", "let pos = total - 1 - e;", TIP),
    "axes_unsorted": (S, "        mine.sort_by(|a, b| a.2.total_cmp(&b.2));\n", "", TIP),
    "aspect_min_one": (S, "pub const ASPECT_MIN: f64 = 1.5;", "pub const ASPECT_MIN: f64 = 1.0;", TIP),
    "aspect_min_two": (S, "pub const ASPECT_MIN: f64 = 1.5;", "pub const ASPECT_MIN: f64 = 2.0;", TIP),
    "pack_tight": (S, "pub const PACK: f64 = 0.85;", "pub const PACK: f64 = 0.4;", SPACE),
    "pack_loose": (S, "pub const PACK: f64 = 0.85;", "pub const PACK: f64 = 1.7;", SPACE),
    "turn_deg_wide": (S, "pub const TURN_DEG: f64 = 6.0;", "pub const TURN_DEG: f64 = 60.0;", AXES),
    "relax_none": (S, "pub const RELAX_KM: f64 = 40.0;", "pub const RELAX_KM: f64 = 0.5;", BEND),
    "tip_gap_none": (S, "pub const TIP_GAP: f64 = 0.45;", "pub const TIP_GAP: f64 = 0.01;", SPACE),
    "min_km_long": (S, "pub const MIN_KM: f64 = 6.0;", "pub const MIN_KM: f64 = 60.0;", MINKM),
    # the draws
    "ndtri_tail_sign": (S, "        -tail((-2.0 * (1.0 - p).ln()).sqrt())", "        tail((-2.0 * (1.0 - p).ln()).sqrt())", DRAW),
    "draw_row_ignored": (S, "    h = mix(h ^ r);\n", "", DRAW),
    "draw_seed_ignored": (S, "    let mut h = mix(u64::from(seed as u32) ^ salt.rotate_left(32));", "    let mut h = mix(salt.rotate_left(32));", DRAW),
    # the switch and the fills (rows 2 and 7)
    "folds_off_ignored": (S, "    if !inp.folds {", "    if false {", OFF),
    # Equivalent, expected to survive: a cell no fill raised has `a == b` exactly, and `>=` then rewrites it through
    # f32 -> f64 metres -> f32, which gives the same bits for a field value at or above about 1e-8 and for 0; it would
    # not for a value near 1e-12 or 1e-30 (verifier 2026-12-20: those change bits). A stage-3 field holds the coast level
    # `c0` plus a height, so none lies there.
    "write_back_all": (S, "if a > b { (inp.c0 + a * per_m) as f32 } else { f }", "if a >= b { (inp.c0 + a * per_m) as f32 } else { f }", OFF),
    "own_share_all": (S, "pub const OWN_SHARE: f64 = 0.5;", "pub const OWN_SHARE: f64 = -1.0;", FILL),
    "own_share_none": (S, "pub const OWN_SHARE: f64 = 0.5;", "pub const OWN_SHARE: f64 = 1.0;", FILL),
    "own_zone_any": (S, "if l != u32::MAX && zones[i] != zone::NONE {", "if l != u32::MAX {", FILL),
    "fill_raises_sea": (S, "    let mut done: Vec<bool> = sea.to_vec();", "    let mut done: Vec<bool> = vec![false; s.len()];", FILL),
    "fill_axial_flat": (S, "pub const FILL_GRADE_AXIAL: f64 = 0.2;", "pub const FILL_GRADE_AXIAL: f64 = 0.0;", FILL),
    "fill_axial_steep": (S, "pub const FILL_GRADE_AXIAL: f64 = 0.2;", "pub const FILL_GRADE_AXIAL: f64 = 2.0;", FILL),
    "fill_fan_axial": (S, "pub const FILL_GRADE_FAN: f64 = 1.5;", "pub const FILL_GRADE_FAN: f64 = 0.2;", FILL),
    "fill_fan_far": (S, "pub const FILL_FAN_E_M: f64 = 200.0;", "pub const FILL_FAN_E_M: f64 = 2000.0;", FILL),
    "fill_noise_flat": (S, "pub const FILL_NOISE: (f64, f64) = (0.4, 1.6);", "pub const FILL_NOISE: (f64, f64) = (0.0, 0.0);", FILL),
    # Killed by LOWLAND (added after the verifier's note, 2026-12-20): FILL_GRADE_LOWLAND is also step 2's grade on
    # zone-NONE cells, so a sea, a NONE plain falling at 0.5 m/km and a larger zone pit show it (the first round's FILL
    # test builds no plain, so it survived there).
    "fill_lowland_steep": (S, "pub const FILL_GRADE_LOWLAND: f64 = 0.02;", "pub const FILL_GRADE_LOWLAND: f64 = 2.0;", LOWLAND),
    "syncline_grade_flat": (S, "pub const SYNCLINE_GRADE: f64 = 0.5;", "pub const SYNCLINE_GRADE: f64 = 0.0;", SYNC),
    "wander_km_tiny": (S, "pub const WANDER_KM: f64 = 25.0;", "pub const WANDER_KM: f64 = 0.5;", WANDER),
    "wander_km_huge": (S, "pub const WANDER_KM: f64 = 25.0;", "pub const WANDER_KM: f64 = 2500.0;", WANDER),
    "wander_map_km": (S, "            let (xk, yk) = inp.frame.km(i % inp.gw, i / inp.gw);\n            let s: f64",
                      "            let (xk, yk) = ((i % inp.gw) as f64, (i / inp.gw) as f64);\n            let s: f64", WANDER),
    # the ground (row 3)
    "toe_zero": (S, "pub const E_TOE_M: f64 = 10.0;", "pub const E_TOE_M: f64 = 0.0;", GROUND),
    "folds_on_forearc": (S, "pub const FOLDED: [u8; 3] = [zone::FOLD_BELT, zone::INTERNAL, zone::RETRO];",
                         "pub const FOLDED: [u8; 3] = [zone::FOLD_BELT, zone::INTERNAL, zone::FOREARC];", GROUND),
    "sheets_not_ground": (S, "(FOLDED.contains(&z) || SHEETS.contains(&z))", "FOLDED.contains(&z)", SHEET),
    "sheets_spacing_one": (S, "pub const SHEET_K: f64 = 2.0;", "pub const SHEET_K: f64 = 1.0;", SHEET),
    "sheets_zone_dropped": (S, "let sheet = base || SHEETS.contains(&z);", "let sheet = base;", SHEET),
    # the spacing (row 4)
    "wide_k_double": (S, "pub const WIDE_K: f64 = 1.3;", "pub const WIDE_K: f64 = 2.6;", SPACE),
    "wide_k_none": (S, "pub const WIDE_K: f64 = 1.3;", "pub const WIDE_K: f64 = 1.0;", SPACE),
    "salt_ignored": (S, "let salt = if col.detachment == Detachment::Salt { SALT_SPACING_K } else { 1.0 };", "let salt = 1.0;", SALT),
    "spacing_sd_wide": (S, "pub const SPACING_SD: f64 = 3.0 / 14.0;", "pub const SPACING_SD: f64 = 2.0;", SPACE),
    "min_cells_half": (S, "pub const MIN_CELLS: f64 = 2.0;", "pub const MIN_CELLS: f64 = 0.5;", SAMPLE),
    # the strike and the turn (row 4)
    "strike_along_fall": (S, "let s0 = th + std::f64::consts::FRAC_PI_2;", "let s0 = th;", STRIKE),
    "strike_core_from_e": (S, "let (ax, ay) = if z == zone::CORE || z == zone::PLATEAU {", "let (ax, ay) = if false {", STRIKE),
    "strike_e_km_huge": (S, "pub const STRIKE_E_KM: f64 = 8.0;", "pub const STRIKE_E_KM: f64 = 400.0;", WEIGH),
    "strike_e_km_tiny": (S, "pub const STRIKE_E_KM: f64 = 8.0;", "pub const STRIKE_E_KM: f64 = 0.5;", WEIGH),
    "strike_km_tiny": (S, "pub const STRIKE_KM: f64 = 40.0;", "pub const STRIKE_KM: f64 = 0.1;", WEIGH),
    "wedge_tiny": (S, "pub const WEDGE_M_KM: f64 = 20.0;", "pub const WEDGE_M_KM: f64 = 1e-6;", WEIGH),
    "wobble_none": (S, "pub const WOBBLE_DEG: f64 = 15.0;", "pub const WOBBLE_DEG: f64 = 0.0;", TURN),
    "wobble_clip_wide": (S, "pub const WOBBLE_CLIP: f64 = 2.0;", "pub const WOBBLE_CLIP: f64 = 3.0;", TURN),
    "wobble_sd_one": (S, "pub const WOBBLE_SD: f64 = 26.0 / 35.0;", "pub const WOBBLE_SD: f64 = 1.0;", TURN),
    "wobble_ease_linear": (S, "    let ease = |t: f64| t * t * (3.0 - 2.0 * t);", "    let ease = |t: f64| t;", TURN),
    "wobble_km_huge": (S, "pub const WOBBLE_KM: f64 = 30.0;", "pub const WOBBLE_KM: f64 = 3000.0;", TURN),
    # drawing (row 6)
    "saddle_wide": (S, "pub const SADDLE_KM: f64 = 3.0;", "pub const SADDLE_KM: f64 = 30.0;", CHAIN),
    "saddle_at_end": (S, "    for q in 0..cand.many.saturating_sub(1) {", "    for q in 0..cand.many {", CHAIN),
    "saddle_share_flipped": (S, "    v *= 1.0 - (1.0 - cand.low[q])", "    v *= 1.0 - cand.low[q]", CHAIN),
    "full_aspect_long": (S, "pub const FULL_ASPECT: f64 = 2.5;", "pub const FULL_ASPECT: f64 = 3.5;", SHORT),
    "full_aspect_short": (S, "pub const FULL_ASPECT: f64 = 2.5;", "pub const FULL_ASPECT: f64 = 1.0;", SHORT),
    "nose_blunt": (S, "pub const NOSE: f64 = 0.7;", "pub const NOSE: f64 = 0.1;", NOSE_T),
    "half_width_wide": (S, "pub const HALF_WIDTH: (f64, f64) = (0.30, 0.45);", "pub const HALF_WIDTH: (f64, f64) = (1.0, 1.5);", CANDS),
    "height_full": (S, "pub const HEIGHT: (f64, f64) = (0.5, 1.0);", "pub const HEIGHT: (f64, f64) = (0.05, 0.1);", AMP),
    "cap_e_dropped": (S, "        let cap = (FOLD_RELIEF_PER_KM * cover).min(FOLD_HEIGHT_SHARE * f64::from(inp.env_m[i]).max(0.0));",
                      "        let cap = FOLD_RELIEF_PER_KM * cover;", AMP),
    "cap_widened": (S, "        let cap = (FOLD_RELIEF_PER_KM * cover).min(", "        let cap = (FOLD_RELIEF_PER_KM * cover * WIDE_K).min(", AMP),
    "folds_on_sea": (S, "if share[i] <= 0.0 || sea[i] {", "if share[i] <= 0.0 {", AMP),
    "axes_map_km": (S, "let (xk, yk) = (x + inp.frame.x0_km, y + inp.frame.y0_km);", "let (xk, yk) = (x, y);", AXES),
    # candidates (row 5): lengths and chains
    "len_med_long": (S, "pub const LEN_MED_KM: f64 = 20.2;", "pub const LEN_MED_KM: f64 = 202.0;", CANDS),
    "link_always": (S, "pub const LINK: f64 = 0.7;", "pub const LINK: f64 = 0.999;", CANDS),
    "lattice_coarse": (S, "pub const LATTICE_KM: f64 = 2.0;", "pub const LATTICE_KM: f64 = 50.0;", SPACE),
    "place_km_coarse": (S, "pub const PLACE_KM: f64 = 3.125;", "pub const PLACE_KM: f64 = 25.0;", GROUND),
    # the bar readers (harness)
    "share_no_abs": (S, "ok += usize::from((dx * s.cos() + dy * s.sin()).abs() / d >= lim);", "ok += usize::from((dx * s.cos() + dy * s.sin()) / d >= lim);", READ),
    "loops_never": (S, "loops += usize::from(turn.abs() > 270f64.to_radians());", "loops += 0;", READ),
    # `Belt::normal` (belt.rs)
    "normal_not_stored": (B, "                    if causal {\n                        normal[i] = nrm;\n                    }\n", "", NORMAL),
    "normal_toward_margin": (B, "let nrm = if causal {\n                        let mut ddx = (i % gw) as f64 - (m % gw) as f64;",
                             "let nrm = if causal {\n                        let mut ddx = (m % gw) as f64 - (i % gw) as f64;", NORMAL),
    # the engine (step 1 and stage 5's call)
    "engine_br3_folds_in_e": (E, "folds: p.tect.belt_folds && !p.tect.belt_causal,", "folds: p.tect.belt_folds,", ENG),
    "engine_stage5_no_folds": (E, "                folds: p.tect.belt_folds,\n            });", "                folds: false,\n            });", ENG),
    "engine_stage5_dropped": (E, "            let field = std::mem::take(&mut structure.field);\n", "            let field = s3.clone();\n", ENG),
}


def main(args):
    check = "--check" in args
    names = [a for a in args if a != "--check"] or list(M)
    env = dict(os.environ, CARGO_TARGET_DIR=os.environ.get("CARGO_TARGET_DIR", "C:/cw/cb6f_t"))
    for n in names:
        f, a, b, targs = M[n]
        p = os.path.join(ROOT, f)
        raw = open(p, "rb").read()
        s = raw.decode("utf-8")
        crlf = "\r\n" in s
        lf = s.replace("\r\n", "\n")
        assert lf.count(a) == 1, (n, lf.count(a))
        if check:
            continue
        try:
            m = lf.replace(a, b)
            open(p, "wb").write((m.replace("\n", "\r\n") if crlf else m).encode("utf-8"))
            r = subprocess.run(["cargo", "test", "--release", *targs, "--", "--nocapture"], cwd=ROOT, env=env, capture_output=True, text=True)
            out = r.stdout + r.stderr
            red = r.returncode != 0 and ("FAILED" in out or "panicked" in out)
            build_error = r.returncode != 0 and not red
            line = [l for l in out.splitlines() if l.startswith("test result")]
            verdict = "KILLED" if red else ("BUILD_ERROR" if build_error else "SURVIVED")
            print(f"MUTANT {n}: {verdict} (exit {r.returncode}) {line[-1] if line else ''}", flush=True)
            ls = out.splitlines()
            for k, l in enumerate(ls):
                if "panicked at" in l:
                    print("   ", l.strip()[:200], "|", (ls[k + 1].strip()[:300] if k + 1 < len(ls) else ""), flush=True)
            if build_error:
                print(out[-1500:])
        finally:
            open(p, "wb").write(raw)
    if check:
        print(f"{len(names)} literals each occur once")


if __name__ == "__main__":
    main(sys.argv[1:])
