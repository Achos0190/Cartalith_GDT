"""G0-e2 mutants. M1: drop one row from the run copy's classification list -> the ClassDB check must FAIL.
M2: rename one returned key in bank_points_stats (Rust), rebuild the DLL -> the shape line must differ. Exact literal,
occurs once, restore in finally; the clean DLL is rebuilt and copied back afterwards."""
import subprocess, os, hashlib, pathlib, shutil
RUN = pathlib.Path("C:/cw/g0c_run/godot-project/_func_shape_list.txt")
E2 = pathlib.Path("C:/cw/g0c_scr/e2")
ROOT = pathlib.Path("C:/cw/g0c/cartalith-native")
env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/g0c-target")
def run(tag):
    subprocess.run(["sh", str(E2 / "run_shape.sh"), tag], check=False)
    return (E2 / f"run_{tag}/run.log").read_text(errors="replace"), (E2 / f"run_{tag}/shapes.tsv")
# M1
orig = RUN.read_bytes(); s = orig.decode("utf-8")
nl = "\r\n" if "\r\n" in s else "\n"
row = next(l for l in s.splitlines() if l.startswith("WorldGen\tget_seed\t"))
assert s.count(row + nl) == 1
try:
    RUN.write_bytes(s.replace(row + nl, "").encode("utf-8"))
    log, _ = run("m1")
finally:
    RUN.write_bytes(orig)
print("M1 drop_list_row:", "KILLED" if "FAIL: unclassified #[func]: WorldGen.get_seed" in log else "SURVIVED")
# M2
F = ROOT / "crates/cartalith-godot/src/bank_site.rs"
A = '"cached" =>'; B = '"cached_mutant" =>'
o2 = F.read_bytes(); t = o2.decode("utf-8"); assert t.count(A) == 1, t.count(A)
try:
    F.write_bytes(t.replace(A, B).encode("utf-8"))
    b = subprocess.run(["cargo", "build", "-j", "4", "-p", "cartalith-godot"], cwd=ROOT, env=env, capture_output=True, text=True)
    assert b.returncode == 0, b.stderr[-1500:]
    shutil.copy("C:/cw/g0c-target/debug/cartalith_godot.dll", "C:/cw/g0c_run/target/debug/cartalith_godot.dll")
finally:
    F.write_bytes(o2)
_, shapes = run("m2")
ref = (E2 / "run_c/shapes.tsv").read_bytes().decode().replace("\r", "").splitlines(); got = shapes.read_bytes().decode().replace("\r", "").splitlines()
d = [(a, b) for a, b in zip(ref, got) if a != b]
print("M2 rename_key:", "KILLED" if d else "SURVIVED"); [print("   -", a, "\n   +", b) for a, b in d]
b = subprocess.run(["cargo", "build", "-j", "4", "-p", "cartalith-godot"], cwd=ROOT, env=env, capture_output=True, text=True)
assert b.returncode == 0
shutil.copy("C:/cw/g0c-target/debug/cartalith_godot.dll", "C:/cw/g0c_run/target/debug/cartalith_godot.dll")
print("clean DLL rebuilt", hashlib.sha256(open("C:/cw/g0c-target/debug/cartalith_godot.dll", "rb").read()).hexdigest()[:16])
