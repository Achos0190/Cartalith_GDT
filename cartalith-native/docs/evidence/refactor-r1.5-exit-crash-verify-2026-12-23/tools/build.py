"""Builds the merged tree twice: old = the pin's condition made false (an exact literal, once, restored), new = as it is. Copies both DLLs aside."""
import subprocess,shutil,os,pathlib,time
R=pathlib.Path("C:/cw/exitc/cartalith-native"); L=R/"crates/cartalith-godot/src/lib.rs"; T=pathlib.Path("C:/cw/exitc-target"); V=pathlib.Path("C:/cw/exitc_run/v")
a=b"if stage == InitStage::Scene && !godot::classes::Engine::singleton().is_editor_hint() {"; b=a.replace(b"if stage",b"if false && stage")
src=L.read_bytes(); assert src.count(a)==1
env=dict(os.environ,CARGO_TARGET_DIR=str(T))
def b_(n):
    t=time.time(); r=subprocess.run(["cargo","build","-j","3","-p","cartalith-godot"],cwd=R,env=env,stdout=open(V/f"build_{n}.log","wb"),stderr=subprocess.STDOUT); print(n,r.returncode,round(time.time()-t),flush=True)
    if r.returncode==0: shutil.copy2(T/"debug/cartalith_godot.dll",V/f"dll/{n}.dll")
try: L.write_bytes(src.replace(a,b)); b_("old")
finally: L.write_bytes(src)
b_("new")
