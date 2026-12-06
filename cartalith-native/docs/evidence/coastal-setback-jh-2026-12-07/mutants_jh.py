"""mutants_jh.py: Ruling JH. Named literal mutants, each an exact replace of a literal that occurs once, graded by the
test that protects it (the control run, unmutated, must be green first). BUILD_ERROR is reported apart from SURVIVED;
every file is restored in a `finally`."""
import pathlib, subprocess, sys, os
R = pathlib.Path("C:/cw/wt_jh/cartalith-native")
ENV = dict(os.environ, CARGO_TARGET_DIR="C:/cw/target_jh")
U, C = "cartalith-urban", "cartalith-civ"
M = [
    ("guard never compares", "crates/cartalith-urban/src/generate.rs", "if !town.harbour.as_ref().is_some_and(|h| h.drawn_edge) {", "if true {", U, "a_drawn_edge_quay_that_loses_quay_streets_is_not_kept"),
    ("guard always keeps the move", "crates/cartalith-urban/src/generate.rs", "if quay_streets(&town) >= quay_streets(&reference) { town }", "if true { town }", U, "a_drawn_edge_quay_that_loses_quay_streets_is_not_kept"),
    ("guard compares the wrong way", "crates/cartalith-urban/src/generate.rs", "if quay_streets(&town) >= quay_streets(&reference) { town }", "if quay_streets(&town) <= quay_streets(&reference) { town }", U, "a_drawn_edge_quay_that_loses_quay_streets_is_not_kept"),
    ("count takes the lane", "crates/cartalith-urban/src/generate.rs", "e.cls == \"quay\" && e.prov != crate::water::QUAY_LANE_PROV).count()", "e.cls == \"quay\").count()", U, "a_drawn_edge_quay_that_loses_quay_streets_is_not_kept"),
    ("flag never set", "crates/cartalith-urban/src/water.rs", "let drawn_edge = found.contains(&true);", "let drawn_edge = false;", U, "a_drawn_edge_quay_that_loses_quay_streets_is_not_kept"),
    ("reference keeps the strokes", "crates/cartalith-urban/src/generate.rs", "s.port_near_market && !s.quay_at_reference", "s.port_near_market", U, "a_drawn_edge_quay_that_loses_quay_streets_is_not_kept"),
    ("freeze drops the widths", "crates/cartalith-civ/src/town_freeze.rs", "g.insert(\"drawn_river_w\".into()", "g.insert(\"drawn_river_x\".into()", C, "a_drawn_river_survives_the_freeze"),
    ("decode accepts a half row", "crates/cartalith-civ/src/town_freeze.rs", "_ => return Err(\"drawn_river: ends and widths not both present\".into()),", "_ => Vec::new(),", C, "a_drawn_river_survives_the_freeze"),
    ("decode reads width from the end", "crates/cartalith-civ/src/town_freeze.rs", "Ok((c[0], c[1], m(int(w, \"drawn_river_w\")?)))", "Ok((c[0], c[1], c[1].x))", C, "a_drawn_river_survives_the_freeze"),
]
def run(crate, test):
    p = subprocess.run(["cargo", "test", "-p", crate, "-j", "4", "--lib", "--", test], cwd=R, env=ENV, capture_output=True, text=True)
    out = p.stdout + p.stderr
    if "error[" in out or "could not compile" in out: return "BUILD_ERROR"
    if "test result: ok. 0 passed" in out: return "NO_TEST"
    return "GREEN" if p.returncode == 0 else "RED"
only = sys.argv[1:]
for crate, test in sorted({(m[4], m[5]) for m in M}):
    c = run(crate, test)
    print("control", crate, test, c, flush=True)
    assert c == "GREEN", "a control is not green"
for name, f, old, new, crate, test in M:
    if only and name not in only: continue
    path = R / f
    src = path.read_text(encoding="utf-8")
    assert src.count(old) == 1, (name, src.count(old))
    try:
        path.write_text(src.replace(old, new), encoding="utf-8", newline="")
        r = run(crate, test)
    finally:
        path.write_text(src, encoding="utf-8", newline="")
    print(f"{'KILLED' if r == 'RED' else r if r != 'GREEN' else 'SURVIVED'}  {name}", flush=True)
