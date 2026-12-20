"""CB-8's named mutants (`cartalith_terrain::belt::dissect` and its hook in `cartalith_engine`), each alone: one exact
literal replaced (it must occur once), the targeted tests run, the file written back byte for byte in `finally`.

    py -3.11 -I mutants.py <worktree>/cartalith-native [<name>...]     # CARGO_TARGET_DIR from the environment

2026-12-20, D12 (Ruling LA (ac)): the engine's three call-site mutants follow the relief stage into
`orogen_relief_stage`, and are read by its own test; the fade's mutants and the sheets' three guards (`belt::structure`,
section 12 of the README) are added at the end. 2026-12-20, Ruling LA (ae), (ag) (1): D13, the sea's base level, V1
and `K x w^2` after them (README section 13).

Prints one line a mutant: KILLED (a test failed), SURVIVED, or BUILD (it did not compile, which is not a kill). Never run it
on a tree another cargo run is using. Nothing here is engine code.
"""
import os
import subprocess
import sys

DISSECT = "crates/cartalith-terrain/src/belt/dissect.rs"
ENGINE = "crates/cartalith-engine/src/lib.rs"
T_TERRAIN = ["-p", "cartalith-terrain", "--lib", "belt::dissect"]
T_ENGINE = ["-p", "cartalith-engine", "--lib", "belt_causal_dissects_its_ground_by_cb8"]
T_STAGE = ["-p", "cartalith-engine", "--lib", "the_relief_stage_wires_cb8_as_specified"]
STRUCTURE = "crates/cartalith-terrain/src/belt/structure.rs"
FLANK = "crates/cartalith-terrain/src/belt/structure/flank.rs"
T_STRUCTURE = ["-p", "cartalith-terrain", "--lib", "belt::structure"]

MUTANTS = [
    ("KT", DISSECT, "pub const KT: f64 = 2.0;", "pub const KT: f64 = 1.0;", T_TERRAIN),
    ("DT_KM2", DISSECT, "pub const DT_KM2: f64 = 0.5;", "pub const DT_KM2: f64 = 0.0;", T_TERRAIN),
    ("STEPS", DISSECT, "pub const STEPS: usize = 120;", "pub const STEPS: usize = 60;", T_TERRAIN),
    ("NET_KM", DISSECT, "pub const NET_KM: f64 = 1.5625;", "pub const NET_KM: f64 = 0.78125;", T_TERRAIN),
    ("CREEP_MAX", DISSECT, "pub const CREEP_MAX: f64 = 0.2;", "pub const CREEP_MAX: f64 = 0.25;", T_TERRAIN),
    ("DIAG", DISSECT, "const DIAG: f64 = std::f64::consts::SQRT_2;", "const DIAG: f64 = 1.0;", T_TERRAIN),
    ("block area", DISSECT, "self.router.area(side * side, &mut self.ab);", "self.router.area(cell_km * cell_km, &mut self.ab);", T_TERRAIN),
    ("block free at half", DISSECT, "2 * c > k * k", "2 * c >= k * k", T_TERRAIN),
    ("bilinear weight", DISSECT, "block[y * bw + x0] * (1.0 - wx)", "block[y * bw + x0] * 1.0", T_TERRAIN),
    ("no lift", DISSECT, "let share = (t + dt) - t;", "let share = 0.0 * ((t + dt) - t);", T_TERRAIN),
    ("floor", DISSECT, "let fl = s[i].min(inp.floor);", "let fl = inp.floor - 1e9;", T_TERRAIN),
    ("floor at the floor alone", DISSECT, "let fl = s[i].min(inp.floor);", "let fl = inp.floor;", T_TERRAIN),
    ("flood ties by index", DISSECT, "self.heap.push(Reverse((key(self.fill[j]), count << 32 | j as u64)));",
     "self.heap.push(Reverse((key(self.fill[j]), j as u64)));", T_TERRAIN),
    ("steepest takes a flat", DISSECT, "                    if s > best {", "                    if s >= best {", T_TERRAIN),
    ("nearest free block", DISSECT, "near[y * bw + x as usize] = (cand(g[l]) as usize * bw + g[l] as usize) as u32;",
     "near[y * bw + x as usize] = (y * bw + x as usize) as u32;", T_TERRAIN),
    ("nearest: column ties to the lower", DISSECT, "let d2 = (rows[l + 1] - y) * (rows[l + 1] - y);\n                if d1 <= d2 {",
     "let d2 = (rows[l + 1] - y) * (rows[l + 1] - y);\n                if d1 < d2 {", T_TERRAIN),
    ("nearest: row ties to the right", DISSECT, "let d2 = dist(g[l + 1], x);\n                if d1 <= d2 {",
     "let d2 = dist(g[l + 1], x);\n                if d1 < d2 {", T_TERRAIN),
    ("nearest: no Voronoi removal", DISSECT, "if c * v_r - b * u_r - a * w_r - a * b * c <= 0 {", "if c * v_r - b * u_r - a * w_r - a * b * c <= i64::MAX {", T_TERRAIN),
    ("D1 toe", DISSECT, "f64::from(inp.env_m[i]) > E_TOE_M", "f64::from(inp.env_m[i]) >= 0.0", T_TERRAIN),
    ("D1 sea", DISSECT, "f64::from(field[i]) >= inp.sea", "f64::from(field[i]) > -1e9", T_TERRAIN),
    ("D1 world columns", DISSECT, "(!inp.world && (x == 0 || x + 1 == gw))", "(x == 0 || x + 1 == gw)", T_TERRAIN),
    ("creep seam", DISSECT, "let west = if x > 0 { Some(i - 1) } else { inp.world.then(|| i + gw - 1) };",
     "let west = if x > 0 { Some(i - 1) } else { None };", T_TERRAIN),
    ("router seam", DISSECT, "        if wrap {\n            xx = xx.rem_euclid", "        if false {\n            xx = xx.rem_euclid", T_TERRAIN),
    ("rise off ground", DISSECT, "                return 0.0;\n            }\n            // `join_envelope`",
     "                return bare[i];\n            }\n            // `join_envelope`", T_TERRAIN),
    ("rise coast floor", DISSECT, "let base = f64::from(g.max(c0 + floor * (g - c0)) as f32);", "let base = f64::from(g as f32);", T_TERRAIN),
    ("rise never negative", DISSECT, "(f64::from(bare[i]) - base).max(0.0) as f32", "(f64::from(bare[i]) - base) as f32", T_TERRAIN),
    ("engine: CB-8 not called", ENGINE, "    if let Some(c) = cb8 {\n        let floor", "    if let Some(c) = cb8.filter(|_| false) {\n        let floor", T_ENGINE),
    ("engine: stand-in not pinned", ENGINE, "causal.is_some_and(|z| z[i] != cartalith_terrain::belt::zone::NONE)",
     "causal.is_some_and(|z| z[i] == 255)", T_ENGINE),
    ("engine: relief zones as the core", ENGINE, "zone.iter().map(|&z| if z == NONE { NONE } else { FOLD_BELT }).collect()",
     "zone.iter().map(|&z| if z == NONE { NONE } else { 4 }).collect()", T_ENGINE),
    ("engine: bare with the folds", ENGINE, "build_structure(&inputs(false)).field", "build_structure(&inputs(true)).field", T_ENGINE),
    ("engine: gullies on CB-0's zones", ENGINE, "zone: relief_zone.as_deref().or(inp.zone), ..*inp", "zone: inp.zone, ..*inp", T_STAGE),
    ("engine: stand-in on the causal belt", ENGINE, "tune, cb8.map(|c| c.zone));", "tune, None);", T_STAGE),
    ("engine: CB-8's floor at the sea itself", ENGINE,
     "let floor = inp.sea + cartalith_terrain::geology::m_to_norm(tune.floor_m, inp.sea, inp.peak_m);", "let floor = inp.sea;", T_STAGE),
    ("D12: the fade off D1's ground", DISSECT, "f64::from(field[i]) >= inp.sea && fade[i] > 0.0", "f64::from(field[i]) >= inp.sea", T_TERRAIN),
    ("D12: K unweighted", DISSECT, "let f = kdt * w[i] * am[i] / step;", "let f = kdt * am[i] / step;", T_TERRAIN),
    ("D12: D unweighted", DISSECT, "h[i] + a_creep * w[i] * (at(north)", "h[i] + a_creep * (at(north)", T_TERRAIN),
    ("D12: FADE_KM 10", DISSECT, "pub const FADE_KM: f64 = 20.0;", "pub const FADE_KM: f64 = 10.0;", T_TERRAIN),
    ("D12: a straight fall", DISSECT, "1.0 - smoothstep(0.0, FADE_KM, (dx * dx + dy * dy).sqrt() * c)",
     "(1.0 - (dx * dx + dy * dy).sqrt() * c / FADE_KM).max(0.0)", T_TERRAIN),
    ("D12: the seam not padded", DISSECT, "let pad = if inp.world { ((FADE_KM / c).ceil() as usize).min(gw) } else { 0 };",
     "let pad = 0;", T_TERRAIN),
    ("sheets: S8's reach as 1 (reach1)", STRUCTURE, "let reach = if pass.front.is_some() { kf.max(kb) } else { 1.0 };", "let reach = 1.0;",
     T_STRUCTURE),
    ("sheets: the join a sum (join_sum)", STRUCTURE, "fold_m[i].max(sheet_m[i])", "fold_m[i] + sheet_m[i]", T_STRUCTURE),
    ("sheets: no wrap in S1 (world_wrap)", FLANK, "let images = if inp.world { &images[..] } else { &images[1..2] };",
     "let images = &images[1..2];", T_STRUCTURE),
    # 2026-12-20, Ruling LA (ae), (ag) (1) and the verifier's notes: D13's lakes, the sea's base level, V1 and the
    # verifier's surviving `K x w^2` (README section 13).
    ("V1: D1's ground over the sea, not at it", DISSECT, "f64::from(field[i]) >= inp.sea && fade[i] > 0.0",
     "f64::from(field[i]) > inp.sea && fade[i] > 0.0", T_TERRAIN),
    ("D12: K x w^2", DISSECT, "let f = kdt * w[i] * am[i] / step;", "let f = kdt * w[i] * w[i] * am[i] / step;", T_TERRAIN),
    ("ag1: the creep reads the ocean at its floor", DISSECT,
     "j.map_or(h[i], |j| if router.free[j] { h[j] } else { h[j].max(inp.sea) })", "j.map_or(h[i], |j| h[j])", T_TERRAIN),
    ("ag1: the ocean read at its floor", DISSECT, "let base = if router.free[r] { h[r] } else { h[r].max(inp.sea) };",
     "let base = h[r];", T_TERRAIN),
    ("D13: no hollow routed", DISSECT, "let lake = inland(field, gw, gh, inp.sea, inp.world);", "let lake = vec![false; n];", T_TERRAIN),
    ("D13: the lake read at its floor", DISSECT, "h[i as usize] = router.fill[i as usize];", "h[i as usize] = s[i as usize];", T_TERRAIN),
    ("D13: the ocean 8-connected", DISSECT, ".filter(|&(_, diag)| !diag)", ".filter(|&(_, _diag)| true)", T_TERRAIN),
    ("D13: no largest-pool fallback", DISSECT, "if !world && edge.contains(&true) { edge }", "if !world { edge }", T_TERRAIN),
    ("D13: a world map read as a region", DISSECT, "if !world && edge.contains(&true) { edge }", "if edge.contains(&true) { edge }",
     T_TERRAIN),
]


def run(root, name, path, old, new, tests):
    p = os.path.join(root, path)
    with open(p, "rb") as f:
        raw = f.read()
    text = raw.decode("utf-8")
    crlf = "\r\n" in text
    body = text.replace("\r\n", "\n")
    assert body.count(old) == 1, f"{name}: the literal occurs {body.count(old)} times"
    mutated = body.replace(old, new)
    try:
        with open(p, "wb") as f:
            f.write((mutated.replace("\n", "\r\n") if crlf else mutated).encode("utf-8"))
        r = subprocess.run(["cargo", "test", "-q", *tests, "--", "--nocapture"], cwd=root, capture_output=True, text=True, encoding="utf-8", errors="replace")
        out = r.stdout + r.stderr
        if "error[" in out or "could not compile" in out:
            verdict = "BUILD"
        elif r.returncode != 0 or "FAILED" in out or "panicked" in out:
            verdict = "KILLED"
        else:
            verdict = "SURVIVED"
        failed = [ln.strip() for ln in out.splitlines() if ln.strip().startswith("---- ")]
        said = [ln.strip() for ln in out.splitlines() if ln.startswith("CB-8") or "panicked" in ln]
        print(f"{verdict:8} {name}: {' '.join(failed)}", flush=True)
        for ln in said:
            print(f"         | {ln[:220]}", flush=True)
    finally:
        with open(p, "wb") as f:
            f.write(raw)
        with open(p, "rb") as f:
            assert f.read() == raw, f"{name}: {path} not restored"


def main():
    root, names = sys.argv[1], set(sys.argv[2:])
    for m in MUTANTS:
        if not names or m[0] in names:
            run(root, *m)


if __name__ == "__main__":
    main()
