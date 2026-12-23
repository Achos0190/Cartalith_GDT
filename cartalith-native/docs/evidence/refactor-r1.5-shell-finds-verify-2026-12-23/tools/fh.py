"""One faction hub run on the phone form in either copy, frames kept. usage: fh.py <base|fix> <tag> [warm text]"""
import os, pathlib, shutil, subprocess, sys, time
sys.path.insert(0, "C:/cw/shellc/cartalith-native/tools"); import run_probe as r
which, tag = sys.argv[1:3]; warm = sys.argv[3] if len(sys.argv) > 3 else ""
P = os.environ.get("S3V_PROJ") or {"base": "C:/cw/s3v_run/cartalith-native/godot-project", "fix": "C:/cw/shf_run/fix/godot-project"}[which]
S = pathlib.Path("C:/cw/s3v_scr/fh")/f"{which}_{tag}"; shutil.rmtree(S, ignore_errors=True); (S/"a").mkdir(parents=True); (S/"shots").mkdir()
a = str(S/"a"); env = dict(os.environ, RAYON_NUM_THREADS="3", APPDATA=a, LOCALAPPDATA=a, TEMP=a, TMP=a, CARTALITH_CONFIG_PATH=a+"/cfg", FACTIONHUB_SHOT_DIR=str(S/"shots"), S3V_WARM=warm, S3V_AGAIN=os.environ.get("S3V_AGAIN",""), PYTHONIOENCODING="utf-8")
own = f"s3v-fh-{which}-{tag}-{os.getpid()}"
while True:
    try: r.LOCK.mkdir(); (r.LOCK/"owner").write_text(own); break
    except FileExistsError: time.sleep(0.4)
try:
    with open(S/"run.log", "wb") as f:
        p = subprocess.Popen([r.GODOT, "--path", P, "--resolution", "1600x900", "res://_s3v_fh.tscn", "--", "--force-touch", "--vp", "1080x2340"], stdout=f, stderr=subprocess.STDOUT, env=env)
        try: rc = p.wait(timeout=400)
        except subprocess.TimeoutExpired: subprocess.run(["taskkill", "/PID", str(p.pid), "/T", "/F"], capture_output=True); rc = "TIMEOUT"
finally: r.release_lock(own)
import numpy as np; from PIL import Image
im = np.asarray(Image.open(S/"shots"/"factionhub_phone_relations.png").convert("RGB"))
print(which, tag, "exit", rc, "px", [tuple(int(v) for v in im[y, 930]) for y in (1234, 1235, 1236)])
