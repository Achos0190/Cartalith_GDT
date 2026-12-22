"""Named mutant `no_pin`: the call in on_stage_init taken out; build, exit_check must go red; source restored in finally."""
import subprocess, os, shutil
p = "C:/cw/exitc/cartalith-native/crates/cartalith-godot/src/lib.rs"; o = open(p, "rb").read(); a = b"if stage == InitStage::Scene && !godot::classes::Engine::singleton().is_editor_hint() {"; assert o.count(a) == 1
try:
    open(p, "wb").write(o.replace(a, a.replace(b"stage == InitStage::Scene", b"false && stage == InitStage::Scene")))
    r = subprocess.run(["cargo", "build", "-p", "cartalith-godot", "--lib", "-q", "-j", "3"], cwd="C:/cw/exitc/cartalith-native", env=dict(os.environ, CARGO_TARGET_DIR="C:/cw/exitc-target"), capture_output=True); print("build", r.returncode)
    shutil.copy("C:/cw/exitc-target/debug/cartalith_godot.dll", "C:/cw/exitc_run/chk/target/debug/cartalith_godot.dll")
    r = subprocess.run(["python", "-I", "C:/cw/exitc/cartalith-native/tools/exit_check.py", "--proj", "C:/cw/exitc_run/chk/godot-project", "--scratch", "C:/cw/exitc_run/chk_s_mut"], capture_output=True, text=True); print("no_pin:", r.returncode, r.stdout.strip())
finally: open(p, "wb").write(o)
