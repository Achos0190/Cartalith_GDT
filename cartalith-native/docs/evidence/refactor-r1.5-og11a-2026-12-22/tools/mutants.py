"""OG-11a mutants. Each is one exact literal, occurring once, restored in `finally` and checked by hash.

python -I mutants.py <cartalith-native dir> unit         -- each mutant against its own cargo test; the control runs first
python -I mutants.py <cartalith-native dir> dll <out dir> -- the four that only the probe can see, in one DLL (each has its own check line)
"""
import hashlib, os, pathlib, shutil, subprocess, sys
R = pathlib.Path(sys.argv[1]); G = "crates/cartalith-godot/src/"
UNIT = [
    ("L-07 band drops the table", G + "render.rs", "world, forced, keep, balance).classification;", "world, forced, None, balance).classification;", "cartalith-godot", "kept_maar_lake"),
    ("L-07 screen caller drops it", G + "render.rs", "self.world, forced_lakes, keep, LakeBalanceInputs", "self.world, forced_lakes, None, LakeBalanceInputs", "cartalith-godot", "kept_maar_lake"),
    ("L-07 cached caller drops it", G + "render.rs", " sea_level, world, forced_lakes, keep, LakeBalanceInputs", " sea_level, world, forced_lakes, None, LakeBalanceInputs", "cartalith-godot", "kept_maar_lake"),
    ("H-02 NaN only, infinity passes", "crates/cartalith-civ/src/lib.rs", "debug_assert!(field.iter().all(|h| h.is_finite())", "debug_assert!(field.iter().all(|h| !h.is_nan())", "cartalith-civ", "asserts_finite"),
    ("H-02 no assert", "crates/cartalith-civ/src/lib.rs", "debug_assert!(field.iter().all(|h| h.is_finite())", "debug_assert!(field.iter().all(|_| true)", "cartalith-civ", "asserts_finite"),
]
DLL = [  # check line that must turn red
    ("A3: L-05, the atlas drops the mask", G + "export_raster.rs", "world, wg.forced_lake_mask(), ws.volcanoes", "world, None, ws.volcanoes"),
    ("P5: L-06, the open's gate drops the forced lakes", G + "project_bridge.rs", "        match self.drawn_water_bodies() {\n            Some(wb) if wb", "        match self.drawn_water_bodies().filter(|_| self.forced_lakes.is_none()) {\n            Some(wb) if wb"),
    ("Q2: item 5, forcing without a civ layer leaves the gate", G + "erode_bridge.rs", "std::sync::Arc::from(after)\n", "before.clone()\n"),
    ("Q4: item 5, the notice reads no drawn water", G + "colour_paint_bridge.rs", ".or(drawn.as_deref())", ""),
]
ENV = dict(os.environ, CARGO_TARGET_DIR="C:/cw/merge-target")
def put(f, a, b):
    p = R / f; raw = p.read_bytes()
    if b"\r\n" in raw: a, b = a.replace("\n", "\r\n"), b.replace("\n", "\r\n")
    assert raw.count(a.encode()) == 1, (f, a, raw.count(a.encode()))
    p.write_bytes(raw.replace(a.encode(), b.encode())); return p, raw
def test(crate, name):
    r = subprocess.run(["cargo", "test", "-p", crate, *(["--test", "render_it"] if crate == "cartalith-godot" else ["--lib"]), "-j", "4", "--", name], cwd=R, env=ENV, capture_output=True, text=True, errors="replace")
    o = r.stdout + r.stderr
    if "test result:" not in o: return "BUILD_ERROR"
    if " 0 passed; 0 failed" in o: return "NO_TEST"
    return "red" if "test result: FAILED" in o else "green"
if sys.argv[2] == "unit":
    for c, n in sorted({(m[4], m[5]) for m in UNIT}): print("control", n, test(c, n), flush=True)
    for w, f, a, b, c, n in UNIT:
        p, raw = put(f, a, b)
        try: s = test(c, n)
        finally: p.write_bytes(raw)
        print({"red": "KILLED", "green": "SURVIVED"}.get(s, s), w, flush=True)
else:
    done = []
    try:
        for w, f, a, b in DLL: done.append(put(f, a, b))
        r = subprocess.run(["cargo", "build", "-p", "cartalith-godot", "-j", "4"], cwd=R, env=ENV, capture_output=True, text=True, errors="replace")
        print("build", r.returncode)
        if r.returncode: print(r.stderr[-1500:])
        else: shutil.copy2("C:/cw/merge-target/debug/cartalith_godot.dll", sys.argv[3])
    finally:
        for p, raw in reversed(done): p.write_bytes(raw)
