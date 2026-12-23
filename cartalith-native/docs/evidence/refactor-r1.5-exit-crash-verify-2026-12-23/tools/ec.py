"""ec.py <lib> ...: exit_check.py on the copy `final` with each library; the builder's older catcher is taken out of the copy's list first, so only the one exit_check places is there."""
import subprocess,pathlib,sys,os
S=pathlib.Path("C:/cw/exitc_run"); P=S/"final"; l=P/"godot-project/.godot/extension_list.cfg"
l.write_text("\n".join(x for x in l.read_text().splitlines() if "exitc/" not in x)+"\n"); (P/"godot-project/exitc/catcher.gdextension").unlink(missing_ok=True)
t=P/"target/debug/cartalith_godot.dll"
def go(tag,env={}):
    p=subprocess.run([sys.executable,"-I","C:/cw/exitc/cartalith-native/tools/exit_check.py","--proj",str(P/"godot-project"),"--scratch",str(S/"v/ec")],capture_output=True,text=True,env=dict(os.environ,RAYON_NUM_THREADS="3",**env)); print(tag,"rc",p.returncode,p.stdout.strip()[-200:],p.stderr.strip()[-200:],flush=True)
for x in sys.argv[1:]:
    t.unlink(missing_ok=True)
    if x!="nolib": os.link(S/f"v/dll/{x}.dll",t)
    go(x)
# the run never starts its probe: a probe file that quits at once with 0
if "nolib" in sys.argv:
    f=P/"godot-project/_terrmissing_probe.gd"; o=f.read_bytes(); t.unlink(missing_ok=True); os.link(S/"v/dll/new.dll",t)
    try:
        f.write_text("extends SceneTree\nfunc _initialize() -> void:\n\tquit(0)\n"); go("probe that quits at once")
        f.write_text("extends SceneTree\nfunc _initialize() -> void:\n\tprint('RESULT PASS')\n\tquit(0)\n"); t.unlink(); go("no library, output says PASS")
    finally: f.write_bytes(o)
