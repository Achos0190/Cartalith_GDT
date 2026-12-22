"""Rust mutant for c1: the export's plate frame loses its margin.  Builds the mutated DLL to C:/cw/fx12b_s/mut_margin.dll and restores the source in `finally`."""
import pathlib, subprocess, os, shutil
p = pathlib.Path("C:/cw/fx12b/cartalith-native/crates/cartalith-godot/src/render.rs"); raw = p.read_bytes()
old = b"        let margin = plate_margin_px(a, gw, gh, step);\r\n        (margin > 0)"; new = b"        let margin = 0;\r\n        (margin > 0)"
assert raw.count(old) == 1
try:
    p.write_bytes(raw.replace(old, new))
    r = subprocess.run(["cargo", "build", "-p", "cartalith-godot", "-j", "4"], cwd="C:/cw/fx12b/cartalith-native", env=dict(os.environ, CARGO_TARGET_DIR="C:/cw/fx12b-target"), capture_output=True, text=True)
    print("build", r.returncode, r.stderr[-300:])
    if r.returncode == 0: shutil.copy2("C:/cw/fx12b-target/debug/cartalith_godot.dll", "C:/cw/fx12b_s/mut_margin.dll")
finally:
    p.write_bytes(raw)
