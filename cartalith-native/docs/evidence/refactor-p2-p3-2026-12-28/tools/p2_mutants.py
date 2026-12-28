"""P-2's mutants: each changes one literal thing in the gate files, runs GT-export in the debug profile (its digests
equal release's: b3f946c6e31d7eb8 / 7ce07033861fa30c), prints the digests or the panic, and restores the file.
Run from `cartalith-native/` with CARGO_TARGET_DIR set: `python -I <this> [name ...]`."""
import pathlib, re, subprocess, sys

ED = "crates/cartalith-godot/src/export_digest.rs"
GW = "crates/cartalith-godot/src/gate_world.rs"
FN = "fn of_world(mut a: TerrainAppearance, w: &GateWorld) -> TerrainAppearance {"
CALL = "    render::water_bodies_floored_balanced(&ws.field, &ws.rainfall, GATE_GW, GATE_GH, ws.sea_level, false, None, ws.volcanoes.as_deref().map(|v| v.as_slice()), balance(w))"
NO_VOLC = [(ED, "ctx = ctx.with_volcanoes(vi);", "let _ = vi;")]
NO_FACTS = [(ED, FN, FN + "\n    let _ = w; if true { return a; }")]
BARE = [(ED, CALL, "    cartalith_civ::build_water_bodies(&ws.field, GATE_GW, GATE_GH, ws.sea_level, false, Some(&ws.rainfall))")]
MUTANTS = {
    "no_volcanoes": NO_VOLC,                 # the volcano colours and lava not attached
    "no_facts": NO_FACTS,                    # the appearance without the world's facts
    "bare_lakes": BARE,                      # L-08 put back: the bare flood
    # RR.md's P-2 mutant: one lake forced by hand, a 6 x 6 block of cells in the middle of the grid
    "forced_lake": [(ED, CALL, "    let mut forced = vec![0u8; GATE_GW * GATE_GH];\n    for y in 100..106 { for x in 150..156 { forced[y * GATE_GW + x] = 1; } }\n" + CALL.replace("false, None,", "false, Some(&forced),"))],
    # every P-2 change to what is drawn taken out again: world 1 must give the old 82f074e56500130f
    "all_old": NO_VOLC + NO_FACTS + BARE + [(ED, "    of_world(TerrainAppearance::for_tier(QualityTier::Quality).with_look(render::LOOK_VIBRANT), w)",
        "    let mut a = TerrainAppearance::for_tier(QualityTier::Quality).with_look(render::LOOK_VIBRANT);\n    a.npr.peak_m = w.p.peak_m;\n    a"),
        # (the old vibrant look did set the summit scale)
        (ED, "ctx = ctx.with_map_scale_forced(GATE_KM, None, volcanoes);", "ctx = ctx.with_map_scale(GATE_KM);"),
        (ED, "render::shore_field_forced_with(&ws.field, lakes, &wb.fill_level, &ws.rainfall, render::lakes_rain_gated(balance(w)), None, GATE_GW, GATE_GH, sea, false)", "render::shore_field_forced(&ws.field, lakes, &wb.fill_level, &ws.rainfall, None, GATE_GW, GATE_GH, sea, false)")],
    "premise_seed": [(GW, "pub(crate) const GATE_VOLCANO_SEED: u32 = 71_077_345;", "pub(crate) const GATE_VOLCANO_SEED: u32 = 810_621;")],
}

for name in sys.argv[1:] or MUTANTS:
    saved = {p: pathlib.Path(p).read_bytes() for p in (ED, GW)}
    try:
        for path, old, new in MUTANTS[name]:
            b = pathlib.Path(path).read_bytes()
            nl = b"\r\n" if b"\r\n" in b else b"\n"
            o, n = (s.encode().replace(b"\n", nl) for s in (old, new))
            assert b.count(o) == 1, (name, old, b.count(o))
            pathlib.Path(path).write_bytes(b.replace(o, n))
        r = subprocess.run("cargo test -j 3 -p cartalith-godot --lib export_digest -q -- --ignored --nocapture --test-threads 1",
                           shell=True, capture_output=True, text=True, encoding="utf-8", errors="replace")
        out = r.stdout + r.stderr
        lines = [l for l in out.splitlines() if re.search(r"digest-of-digests|test result|panicked|^error|no lava|no lake|no young", l)]
        print(f"== {name} (exit {r.returncode})", *lines, sep="\n  ", flush=True)
    finally:
        for p, b in saved.items():
            pathlib.Path(p).write_bytes(b)
print("restored:", subprocess.run(["git", "diff", "--stat", "--", ED, GW], capture_output=True, text=True).stdout.strip().splitlines()[-1])
