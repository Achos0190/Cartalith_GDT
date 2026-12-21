"""Verifier app-route mutant: project_bridge.rs stops writing appearance_paint.json. Exact literal, occurs-once,
restore in finally; builds the DLL, copies it into the run copy, runs the headless app probe and the ignored test."""
import subprocess, os, hashlib, pathlib, shutil
ROOT = pathlib.Path("C:/cw/v0c/cartalith-native")
F = ROOT / "crates/cartalith-godot/src/project_bridge.rs"
A = "            insert_doc(&mut documents, SLOT_COLOUR_PAINT, &doc);"
B = "            let _ = (&documents, &doc); // MUTANT v4: colour paint never written"
env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/v0c-target")
G = "C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe"
C = "C:/cw/v0c/cartalith-native/crates"
scr = "C:/cw/v0c_scr/app_mut"
genv = dict(os.environ, APPDATA=scr + "_ad", LOCALAPPDATA=scr + "_ad", TEMP=scr + "_ad", TMP=scr + "_ad")
os.makedirs(scr + "_ad", exist_ok=True)
orig = F.read_bytes(); h0 = hashlib.sha256(orig).hexdigest(); s = orig.decode("utf-8")
assert s.count(A) == 1, s.count(A)
try:
    F.write_bytes(s.replace(A, B).encode("utf-8"))
    b = subprocess.run(["cargo", "build", "-j", "4", "-q", "-p", "cartalith-godot"], cwd=ROOT, env=env, capture_output=True, text=True)
    if b.returncode != 0:
        print("BUILD_ERROR", b.stderr[-2000:])
    else:
        shutil.copy("C:/cw/v0c-target/debug/cartalith_godot.dll", "C:/cw/v0c_run/target/debug/cartalith_godot.dll")
        p = subprocess.run([G, "--headless", "--path", "C:/cw/v0c_run/godot-project", "--script", "_resavefix_probe.gd", "--", "--out", scr,
                            "--resave", C + "/cartalith-godot/tests/fixtures/resave_gate/populated_2026-12-21.ctl", "populated",
                            "--resave", C + "/cartalith-godot/tests/fixtures/project_pre_substrate_2026-09-24.zip", "presub",
                            "--resave", C + "/cartalith-io/tests/fixtures/legacy_records_seed24601.zip", "legacy"], env=genv, capture_output=True, text=True)
        print("probe exit", p.returncode, [l for l in p.stdout.splitlines() if "probe:" in l])
        t = subprocess.run(["cargo", "test", "-j", "4", "-q", "-p", "cartalith-godot", "--test", "resave_gate", "--", "--ignored"],
                           cwd=ROOT, env=dict(env, RESAVE_APP_OUT=scr), capture_output=True, text=True)
        out = t.stdout + t.stderr
        print("MUTANT v4_app_drop_colour_paint:", "KILLED" if "test result: FAILED" in out else "SURVIVED")
        for l in out.splitlines():
            if "(app" in l or "test result" in l:
                print("   ", l[:300])
finally:
    F.write_bytes(orig)
assert hashlib.sha256(F.read_bytes()).hexdigest() == h0
print("restored", F.name, h0[:16])
