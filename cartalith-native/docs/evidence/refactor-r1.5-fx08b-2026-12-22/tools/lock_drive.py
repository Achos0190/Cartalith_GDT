"""tools/jr_lock_drive.gd on the lane's project copy: usage jr.py <desktop|tablet|phone_393>"""
import os, pathlib, shutil, sys
sys.path.insert(0, "C:/cw/fx08/cartalith-native/tools")
import fennara_drive as f, run_probe as r
form = sys.argv[1]; S = pathlib.Path("C:/cw/fx08_scr/jr_" + form); shutil.rmtree(S, ignore_errors=True); (S / "appdata").mkdir(parents=True)
a = str(S / "appdata")
env = dict(APPDATA=a, LOCALAPPDATA=a, TEMP=a, TMP=a, CARTALITH_CONFIG_PATH=a + "/cfg", JR_SHOTS=str(S / "shots"))
own = f"fx08-jr-{form}-{os.getpid()}"
r.take_lock(own)
try:
    print(f.drive(r.GODOT, "C:/cw/fx08_run/cartalith-native/godot-project", "res://tools/jr_lock_drive.gd", scene="res://shell/app.tscn", game_args=f.FORMS[form], timeout=900, env=env, out=str(S / "out")))
finally:
    r.release_lock(own)
