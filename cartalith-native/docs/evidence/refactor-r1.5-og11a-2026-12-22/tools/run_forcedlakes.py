# Runs _forcedlakes_probe through run_probe.run() with this step's copy: fl.py <before|after|dir> <tag> [--maar ...]
import sys,shutil,pathlib
sys.path.insert(0,"C:/cw/lakes/cartalith-native/tools"); sys.dont_write_bytecode=True
import run_probe as r
dll,tag=sys.argv[1],sys.argv[2]
shutil.copy2(f"C:/cw/lakes_run/{dll}/cartalith_godot.dll","C:/cw/lakes_run/copy/target/debug/cartalith_godot.dll")
r.PROJ="C:/cw/lakes_run/copy/godot-project"; r.BASE=pathlib.Path("C:/cw/lakes_run/out"); r.BASE.mkdir(exist_ok=True); r.SCRATCH=pathlib.Path("C:/cw/lakes_run/scr")
r.PROBES["forcedlakes"]=dict(scene="_forcedlakes_probe.tscn",kind="plain",out="--out",extra=sys.argv[3:],forms=["desktop"])
def lock(owner):  # as run_probe's, polling faster: other lanes hold it back to back
    import time
    while True:
        try:
            r.LOCK.mkdir(); (r.LOCK/"owner").write_text(owner); return
        except (FileExistsError, PermissionError): time.sleep(0.2)
r.take_lock=lock
r.run("forcedlakes","desktop",tag,900)
