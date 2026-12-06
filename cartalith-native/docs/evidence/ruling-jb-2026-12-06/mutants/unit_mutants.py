"""Ruling JB unit mutants: each an exact literal edit (asserted to occur once), graded by the named test against a
green control, the file restored in `finally`. BUILD_ERROR is reported apart from SURVIVED.
    python -I unit_mutants.py"""
import subprocess, os
ROOT = "C:/cw/wt_jb/cartalith-native/crates"
TM = ROOT + "/cartalith-godot/src/town_measures.rs"
CL = ROOT + "/cartalith-urban/src/cleanup.rs"
WH = ROOT + "/cartalith-urban/src/wallhug.rs"
UA = ROOT + "/cartalith-civ/src/urban_adapter.rs"
T_Q1 = ("cartalith-godot", "a_street_under_a_metre_inside_the_drawn_edge_is_on_it")
T_Q2 = ("cartalith-urban", "a_ferry_whose_far_bank_is_off_the_box_lands_at_the_drawn_edge")
T_Q4 = ("cartalith-urban", "a_river_walls_sea_stretch_is_split_at_the_shore_and_routed")
T_Q3 = ("cartalith-civ", "a_hamlet_on_an_islet_lays_a_small_plan_there")
M = [
 ("Q1a street tolerance 1 -> 2 m", TM, "pub(crate) const STREET_ON_WATERLINE_M: f64 = 1.0;", "pub(crate) const STREET_ON_WATERLINE_M: f64 = 2.0;", T_Q1),
 ("Q1b street tolerance 1 -> 0 m", TM, "pub(crate) const STREET_ON_WATERLINE_M: f64 = 1.0;", "pub(crate) const STREET_ON_WATERLINE_M: f64 = 0.0;", T_Q1),
 ("Q1c tolerance applied over lake and sea too", TM, "} else { !exempt || d > STREET_ON_WATERLINE_M })", "} else { d > STREET_ON_WATERLINE_M })", T_Q1),
 ("Q2a far-edge arm unreachable", CL, "} else if let Some(strokes) = far_edge {", "} else if let Some(strokes) = far_edge.filter(|_| false) {", T_Q2),
 ("Q2b stroke read at its full width", CL, "strokes.iter().any(|&(a, b, w)| crate::geom::dist_pt_seg(p, a, b) < w / 2.0)", "strokes.iter().any(|&(a, b, w)| crate::geom::dist_pt_seg(p, a, b) < w)", T_Q2),
 ("Q2c no-stroke fallback at the centreline", CL, "Some(c + u * (site.river_w / 2.0))", "Some(c)", T_Q2),
 ("Q4a sea run never routed", WH, "let route = if gated { None } else { dry_route(from, to, &clear) };", "let route: Option<Vec<Vec2>> = if gated || true { None } else { dry_route(from, to, &clear) };", T_Q4),
 ("Q4b sea gate ignored", WH, "let gated = run.iter().any(|&p| sea_gates.iter().any(|&g| g.dist(p) <= WATER_GATE_KEEP_M));", "let gated = run.iter().any(|&p| sea_gates.iter().any(|&g| g.dist(p) <= -1.0));", T_Q4),
 ("Q4c route not kept clear of the sea", WH, "[(0.0, 0.0), (c, 0.0), (-c, 0.0), (0.0, c), (0.0, -c), (c, c), (-c, c), (c, -c), (-c, -c)].iter().all(|&(dx, dy)| !sea(Vec2::new(p.x + dx, p.y + dy)))", "!sea(p) || c < 0.0", T_Q4),
 ("Q4d split sample after the run not kept", WH, "            if k < m {\n                out.push(to);\n                k += 1;", "            if k < m {\n                k += 1;", T_Q4),
 ("Q3a centre_dry ignored", UA, "ctx.water.as_ref().is_some_and(|w| w.mostly_water && w.centre_dry)", "ctx.water.as_ref().is_some_and(|w| w.mostly_water)", T_Q3),
 ("Q3b switch ignored", UA, "ctx.water_edges && ctx.origin_m.is_some() && ctx.water.as_ref()", "ctx.origin_m.is_some() && ctx.water.as_ref()", T_Q3),
 ("Q3c centre read as water", UA, ".is_some_and(|&m| m == 0);", ".is_some_and(|&m| m == 1);", T_Q3),
]
env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/target_jb")
def run(crate, test):
    r = subprocess.run(["cargo", "test", "-j", "4", "-p", crate, "--lib", test], cwd=ROOT, env=env, capture_output=True, text=True, encoding="utf-8", errors="replace")
    out = r.stdout + r.stderr
    if "error[" in out or "could not compile" in out: return "BUILD_ERROR"
    if "1 passed" in out: return "PASSED"
    if "1 failed" in out: return "FAILED"
    return "NO_RUN"
for crate, test in {m[4] for m in M}:
    print("control", test, run(crate, test), flush=True)
for name, f, old, new, (crate, test) in M:
    raw = open(f, encoding="utf-8", newline="").read()
    s = raw.replace("\r\n", "\n")
    assert s.count(old) == 1, (name, s.count(old))
    try:
        m = s.replace(old, new)
        open(f, "w", encoding="utf-8", newline="").write(m.replace("\n", "\r\n") if "\r\n" in raw else m)
        g = run(crate, test)
        print(name, "KILLED" if g == "FAILED" else ("SURVIVED" if g == "PASSED" else g), flush=True)
    finally:
        open(f, "w", encoding="utf-8", newline="").write(raw)
