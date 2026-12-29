"""RR-4 part 4: the same mutants against the old tests and the new ones, side by side.

Usage: python -I mutants.py <tree>/cartalith-native <out.json> [id ...]
<tree> is a scratch copy (never the worktree) that holds the product of f391e1789, the new tests, and the old test programs of
f391e1789 beside them under the name old_<program> (`both.py` made it). One product line is changed, the crate and its two
test programs are built once, both run. Only the goldens and the records count: the unit tests beside the code are left out
on both sides, so the table says what the records themselves catch. The tests of class (c) count as old and never as new,
because RR-5 takes them out."""
import json, os, re, subprocess, sys, time

def quiet():
    """Before each build: wait while another lane measures times (C:/cw/.quiet_wanted), at most 30 minutes."""
    end = time.time() + 1800
    while os.path.exists("C:/cw/.quiet_wanted") and time.time() < end:
        time.sleep(10)

OLD_ENGINE = [("cartalith-engine", "engine_it", ["golden_parity_pipeline", "golden_parity_carve"]),
              ("cartalith-engine", "old_stage_reference", ["stage_reference_worlds"])]
APP = [("cartalith-engine", "stage_reference", ["worlds_at_the_apps_settings_are_as_recorded"])]
FLOOR = [("cartalith-civ", "--lib", ["a_place_becomes_a_metropolis_at_150_000_people"])]
CIV_APP = [("cartalith-godot", "--lib", ["the_civ_layer_at_the_apps_settings_is_as_recorded"])]
def pair(crate, prog, flt=("golden_parity",)):
    return [(crate, "old_" + prog, list(flt))], [(crate, prog, list(flt))]
def same(crate, prog, flt):
    return [(crate, prog, flt)], [(crate, prog, flt)]
A, IO, SP = pair("cartalith-assets", "assets_it"), pair("cartalith-io", "io_it"), pair("cartalith-spatial", "spatial_it")
CL, ER, HY, TE = (pair("cartalith-" + c, c + "_it") for c in ("climate", "erosion", "hydrology", "terrain"))
CI, RE = pair("cartalith-civ", "civ_it"), pair("cartalith-godot", "render_it")
def world(p): return p[0] + OLD_ENGINE, p[1] + APP
ORO = pair("cartalith-terrain", "golden_parity_orogeny", [])
LOOK = [("cartalith-godot", "--lib", ["empty_stacks_render_every_consumer_byte_identical_to_head"])]

# id, what it breaks, file under crates/, the literal (once in the file), its replacement, (old programs, new programs)
M = [
 ("rng", "the step of the random numbers", "cartalith-rng/src/lib.rs", "wrapping_add(0x6D2B79F5)", "wrapping_add(0x6D2B79F7)", same("cartalith-rng", "rng_it", ["golden_parity"])),
 ("noise", "the hash of a cell", "cartalith-noise/src/lib.rs", "(x as f64) * 374761393.0 + (y as f64) * 668265263.0 + (s as f64) * 362437.0", "(x as f64) * 374761391.0 + (y as f64) * 668265263.0 + (s as f64) * 362437.0", same("cartalith-noise", "noise_it", ["golden_parity"])),
 ("jsmath", "the sine's first coefficient, last digits", "cartalith-jsmath/src/libm.rs", "const S1: f64 = -1.66666666666666324348e-01;", "const S1: f64 = -1.66666666666669324348e-01;", same("cartalith-jsmath", "--lib", ["golden"])),
 ("assets-place", "where in its cell a map icon stands", "cartalith-assets/src/placement.rs", "opts.seed + 1) * g as f64) as usize))", "opts.seed + 2) * g as f64) as usize))", A),
 ("assets-warn", "the warning on an empty custom slot", "cartalith-assets/src/library.rs", 'warn.push(format!("Empty custom slot (no variants): {}", slot.name));', 'let _ = &slot.name;', A),
 ("io-height", "the scale of a packed height", "cartalith-io/src/tiles.rs", "(v * 65535.0 + 0.5).floor()", "(v * 65534.0 + 0.5).floor()", IO),
 ("spatial-disc", "the rim of a painted disc", "cartalith-spatial/src/paint.rs", "if dist > self.radius {", "if dist >= self.radius {", SP),
 ("climate-rain", "rain from converging wind", "cartalith-climate/src/lib.rs", "let conv = w2[i] as f64 * 0.05;", "let conv = w2[i] as f64 * 0.06;", world(CL)),
 ("erosion-coast", "how much a wave cuts", "cartalith-erosion/src/passes.rs", "let cut = wave_str * exposure * 0.002;", "let cut = wave_str * exposure * 0.0021;", world(ER)),
 ("erosion-ice", "how much a glacier cuts", "cartalith-erosion/src/passes.rs", "js_pow(flow[i] as f64, p.mg) * slope * 0.001;", "js_pow(flow[i] as f64, p.mg) * slope * 0.0011;", world(ER)),
 ("erosion-velocity", "the damping of running water", "cartalith-erosion/src/passes.rs", "const PIPE_DAMP: f64 = 0.92;", "const PIPE_DAMP: f64 = 0.93;", ER),
 ("hydro-rain", "how much water the rain adds up to", "cartalith-hydrology/src/lib.rs", "        let k = n as f64 / sm.max(1e-6);\n        // Per-cell rescale, independent -- safe.\n        acc.par_iter_mut()", "        let k = (n as f64 - 1.0) / sm.max(1e-6);\n        // Per-cell rescale, independent -- safe.\n        acc.par_iter_mut()", world(HY)),
 ("hydro-slope", "how a slope eases a channel's threshold", "cartalith-hydrology/src/lib.rs", "const RIVER_SLOPE_K: f64 = 8.0;", "const RIVER_SLOPE_K: f64 = 9.0;", world(HY)),
 ("hydro-thresh", "the threshold of a channel", "cartalith-hydrology/src/lib.rs", "    (base_thresh / density) * js_pow(", "    (base_thresh * 1.1 / density) * js_pow(", world(HY)),
 ("terrain-age", "the diagonal step of the crust's age", "cartalith-terrain/src/lib.rs", "infer::chamfer(boundary_mask, gw, gh, wrap, 1.4142)", "infer::chamfer(boundary_mask, gw, gh, wrap, 1.4)", world(TE)),
 ("terrain-volcano", "how an old volcano is worn", "cartalith-terrain/src/lib.rs", "worn.map_or(1.0 - age * 0.5, |w| w.height)", "worn.map_or(1.0 - age * 0.4, |w| w.height)", world(TE)),
 ("terrain-crater", "the central peak of a crater", "cartalith-terrain/src/lib.rs", "depth * 0.5 * peak_keep * (1.0 - t / 0.18)", "depth * 0.6 * peak_keep * (1.0 - t / 0.18)", world(TE)),
 ("terrain-mountain", "the inner width of a mountain field", "cartalith-terrain/src/lib.rs", "let s1 = blur_r * 0.42;", "let s1 = blur_r * 0.44;", (ORO[0] + OLD_ENGINE, ORO[1] + APP)),
 ("engine-channel", "how deep the channels are cut in the HTML's order", "cartalith-engine/src/stages/carve.rs", "lakes, sea_level, 0.0006)", "lakes, sea_level, 0.0007)", (OLD_ENGINE, APP)),
 ("engine-grade", "how steep the app's rivers are cut", "cartalith-engine/src/stages/carve.rs", "cell_km: p.map_width_km / gw as f64, unit_m: p.peak_m / (1.0 - sea_level) };", "cell_km: p.map_width_km / gw as f64, unit_m: p.peak_m / (1.1 - sea_level) };", (OLD_ENGINE, APP)),
 ("engine-rock", "how fast erosion bares hard rock after the carve", "cartalith-engine/src/stages/carve.rs", "recompute_resistance_after_erosion(resistance_field, &uncut, field, 6.0);", "recompute_resistance_after_erosion(resistance_field, &uncut, field, 7.0);", (OLD_ENGINE, APP)),
 ("engine-knobs", "how deep an archetype's trenches are", "cartalith-engine/src/lib.rs", "js_to_fixed(0.7 + ws.ocean_depth * 0.8, 3)", "js_to_fixed(0.7 + ws.ocean_depth * 0.9, 3)", (OLD_ENGINE + [("cartalith-engine", "engine_it", ["world_structure_orogeny"])], APP)),
 ("civ-pop", "the spread of a town's people", "cartalith-civ/src/lib.rs", "(0.8 + rng.next_f64() * 0.4)).round() as u32;", "(0.8 + rng.next_f64() * 0.5)).round() as u32;", (CI[0], CI[1] + CIV_APP)),
 ("civ-village", "how far a road draws a village", "cartalith-civ/src/lib.rs", "let road_falloff = spacing;", "let road_falloff = 2.0 * spacing;", (CI[0], CI[1] + CIV_APP)),
 ("civ-village-space", "how far apart villages stand", "cartalith-civ/src/lib.rs", "pub const VILLAGE_SPACING_KM: f64 = 10.0;", "pub const VILLAGE_SPACING_KM: f64 = 12.0;", (CI[0], CI[1] + CIV_APP)),
 ("civ-village-river", "a village stands by the map's own river", "cartalith-godot/src/lib.rs", "            faction_cultures,\n            river_constraint,\n        );\n        // Reference `_civSeedVillages`", "            faction_cultures,\n            None,\n        );\n        // Reference `_civSeedVillages`", (CI[0], CI[1] + CIV_APP)),
 ("civ-sea", "the diagonal of the sea's time grid", "cartalith-civ/src/lib.rs", "    /// Length of a diagonal step relative to an orthogonal one.\n    const SQ2: f64 = std::f64::consts::SQRT_2;\n    // Made-good speed", "    /// Length of a diagonal step relative to an orthogonal one.\n    const SQ2: f64 = 1.5;\n    // Made-good speed", (CI[0], CI[1] + CIV_APP)),
 ("civ-tier", "how busy a place must be to rise a tier", "cartalith-civ/src/lib.rs", "if norm_b > 0.65 && tier > 0 {", "if norm_b > 0.70 && tier > 0 {", CI),
 ("civ-floor-up", "the metropolis floor, one soul up", "cartalith-civ/src/timeline.rs", "SettlementKind::Metropolis => 150_000.0,", "SettlementKind::Metropolis => 150_001.0,", (CI[0], CI[1] + FLOOR)),
 ("civ-floor-down", "the metropolis floor, one soul down", "cartalith-civ/src/timeline.rs", "SettlementKind::Metropolis => 150_000.0,", "SettlementKind::Metropolis => 149_999.0,", (CI[0], CI[1] + FLOOR)),
 ("civ-recovery", "the smallest place after a collapse", "cartalith-civ/src/timeline.rs", "p.pop = js_max(8.0, pop);", "p.pop = js_max(9.0, pop);", CI),
 ("render-tint", "the spread of a biome's tint", "cartalith-godot/src/render.rs", "clamp01(0.5 + (n_low - 0.5) * 1.1 + (n_hi - 0.5) * 0.5)", "clamp01(0.5 + (n_low - 0.5) * 1.2 + (n_hi - 0.5) * 0.5)", (RE[0], RE[1] + LOOK)),
 ("urban-site", "the slope of a town's ground", "cartalith-urban/src/site.rs", "let mut h = 0.4 + 0.00008 * (self.hm - p.y);", "let mut h = 0.4 + 0.00009 * (self.hm - p.y);", same("cartalith-urban", "--lib", ["golden"])),
]

# Reads the frozen HTML, which the scratch tree does not have: red there with and without a mutant, on both sides.
NOT_HERE = {"golden_parity_tile_biome::the_reference_line_range_is_where_the_scope_says_it_is"}

def run(root, progs):
    """The failed tests of `progs`, or None when it does not build. Each crate is one cargo call."""
    red, count = [], 0
    for crate in dict.fromkeys(p[0] for p in progs):
        mine = [p for p in progs if p[0] == crate]
        tgt = sum((["--lib"] if p == "--lib" else ["--test", p] for p in dict.fromkeys(p[1] for p in mine)), [])
        flt = sorted({f for p in mine for f in p[2]})
        env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/rr4s/target", RAYON_NUM_THREADS="4")
        quiet()
        r = subprocess.run(["cargo", "test", "-j", "3", "-p", crate, *tgt, "--no-fail-fast", "--", "--test-threads", "4", *flt],
                           cwd=root, env=env, capture_output=True, text=True, encoding="utf8", errors="replace")
        out = r.stdout + r.stderr
        if "could not compile" in out or "error: no test target" in out:
            print(out[-3000:])
            return None, 0
        # A program that printed no result did not run: that is a fault of this script or of the build, never a green mutant.
        if len(re.findall(r"^test result: ", out, re.M)) != len(dict.fromkeys(p[1] for p in mine)):
            print(crate, "a program did not run:", re.findall(r"^error.*", out, re.M)[:5], out[-1500:])
            return None, 0
        red += re.findall(r"^test (\S+)(?: - should panic)? \.\.\. FAILED", out, re.M)
        count += sum(int(a) + int(b) for a, b in re.findall(r"(\d+) passed; (\d+) failed", out))
    return [r for r in red if r not in NOT_HERE], count

def main(root, out, ids):
    done = json.load(open(out)) if os.path.exists(out) else {}
    todo = [("none", "nothing: every program green", None, None, None, tuple(sum(([*m[5][k]] for m in M), []) for k in (0, 1)))] + M
    for i, what, file, a, b, (old, new) in todo:
        if (ids and i not in ids) or (not ids and i in done):
            continue
        dedup = lambda ps: [(c, p, list(f)) for c, p, f in dict.fromkeys((c, p, tuple(f)) for c, p, f in ps)]
        path = file and f"{root}/crates/{file}"
        raw = path and open(path, "rb").read()
        try:
            if path:
                nl = "\r\n" if b"\r\n" in raw else "\n"
                a_, b_ = (s.replace("\n", nl).encode() for s in (a, b))
                assert raw.count(a_) == 1, (i, raw.count(a_))
                open(path, "wb").write(raw.replace(a_, b_))
            res = [run(root, dedup(p)) for p in (old, new)]
        finally:
            if path:
                open(path, "wb").write(raw)
        done[i] = dict(what=what, file=file, a=a, b=b, old=res[0][0], old_n=res[0][1], new=res[1][0], new_n=res[1][1])
        say = lambda r: "BUILD_ERROR" if r[0] is None else f"{len(r[0])} red of {r[1]}"
        print(i, "| old", say(res[0]), "| new", say(res[1]), flush=True)
        json.dump(done, open(out, "w"), indent=1)

if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3:])
