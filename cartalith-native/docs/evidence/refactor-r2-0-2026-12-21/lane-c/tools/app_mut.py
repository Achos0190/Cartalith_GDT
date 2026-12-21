"""Lane C G0-d app-route mutant: drop the POI document in project_save_with_documents (a builder only the app route sees).
Exact literal, occurs once, restore in finally; rebuilds the debug DLL, runs the gate-mode probe, runs the ignored app test."""
import subprocess, os, hashlib, pathlib, shutil
ROOT = pathlib.Path("C:/cw/g0c/cartalith-native")
F = ROOT / "crates/cartalith-godot/src/project_bridge.rs"
A = "if let Some(doc) = poi_bridge::pois_to_doc(&self.pois, self.poi_next_id, &self.custom_pins) {"
B = "if let Some(doc) = poi_bridge::pois_to_doc(&self.pois, self.poi_next_id, &self.custom_pins).filter(|_| false) {"
G = r"C:\Users\Vincent\Godot\4.8-stable\Godot_v4.8-stable_win64_console.exe"
env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/g0c-target")
N = "C:/cw/g0c/cartalith-native/crates"
S = pathlib.Path("C:/cw/g0c_scr/mut/app_run")
orig = F.read_bytes(); h0 = hashlib.sha256(orig).hexdigest()
s = orig.decode("utf-8"); assert s.count(A) == 1
try:
    F.write_bytes(s.replace(A, B).encode("utf-8"))
    b = subprocess.run(["cargo", "build", "-j", "4", "-p", "cartalith-godot"], cwd=ROOT, env=env, capture_output=True, text=True)
    assert b.returncode == 0, b.stderr[-2000:]
    shutil.copy("C:/cw/g0c-target/debug/cartalith_godot.dll", "C:/cw/g0c_run/target/debug/cartalith_godot.dll")
    shutil.rmtree(S, ignore_errors=True); (S / "appdata").mkdir(parents=True)
    ad = str(S / "appdata")
    penv = dict(os.environ, APPDATA=ad, LOCALAPPDATA=ad, TEMP=ad, TMP=ad)
    p = subprocess.run([G, "--headless", "--path", "C:/cw/g0c_run/godot-project", "--script", "_resavefix_probe.gd", "--",
        "--out", str(S / "out"),
        "--resave", f"{N}/cartalith-godot/tests/fixtures/resave_gate/populated_2026-12-21.ctl", "populated",
        "--resave", f"{N}/cartalith-godot/tests/fixtures/project_pre_substrate_2026-09-24.zip", "presub",
        "--resave", f"{N}/cartalith-io/tests/fixtures/legacy_records_seed24601.zip", "legacy"], env=penv, capture_output=True, text=True)
    print("probe exit", p.returncode)
finally:
    F.write_bytes(orig)
assert hashlib.sha256(F.read_bytes()).hexdigest() == h0
print("source restored", h0[:16])
t = subprocess.run(["cargo", "test", "-j", "4", "-q", "-p", "cartalith-godot", "--test", "resave_gate", "app_", "--", "--ignored"],
    cwd=ROOT, env=dict(env, RESAVE_APP_OUT=str(S / "out")), capture_output=True, text=True)
out = t.stdout + t.stderr
print("MUTANT drop_pois_doc:", "KILLED" if "test result: FAILED" in out else "SURVIVED")
for l in out.splitlines():
    if "(app" in l: print("   ", l)
