"""One library with three mutants for the probes' own proof: built in the scratch copy, put into a third project copy `mutp`."""
import os, pathlib, shutil, subprocess, sys, time
sys.path.insert(0, "C:/cw/t8_f"); import mutants
M, F = mutants.M, pathlib.Path("C:/cw/t8_f")
mutants.sync()
def put(f, old, new):
    p = M / f; t = p.read_bytes().decode("utf-8").replace("\r\n", "\n"); assert t.count(old) == 1, (f, t.count(old), old)
    p.write_text(t.replace(old, new), encoding="utf-8", newline="\n")
put("crates/cartalith-godot/src/lib.rs", "            if a.ice_strength > 0.0 { self.params.passes.glacial_snowline.to_bits() } else { 0 },\n", "            0u64,\n")
put("crates/cartalith-godot/src/lib.rs", "            u8::from(a.ice_strength > 0.0 && self.params.glacier_ela_draw),\n", "            0u8,\n")
put("crates/cartalith-render/src/info_tile.rs", "sb::bil_c(a, tb.x + px as f64 * cx, tb.y + py as f64 * cy, gw, gh, false);", "sb::bil_c(a, (tb.x + px as f64 * cx).round(), (tb.y + py as f64 * cy).round(), gw, gh, false);")
mutants.quiet()
r = subprocess.run(["cargo", "build", "-p", "cartalith-godot"], cwd=M, env=mutants.ENV, capture_output=True, text=True, encoding="utf-8", errors="replace")
print("build", r.returncode, "" if r.returncode == 0 else r.stderr[-1500:])
if r.returncode: sys.exit(2)
subprocess.run(["robocopy", str(F / "step/godot-project"), str(F / "mutp/godot-project"), "/MIR", "/NFL", "/NDL", "/NJH", "/NJS", "/NP"], stdout=subprocess.DEVNULL)
(F / "mutp/target/debug").mkdir(parents=True, exist_ok=True); shutil.copy2("C:/cw/t8_f/mut_target/debug/cartalith_godot.dll", F / "mutp/target/debug")
