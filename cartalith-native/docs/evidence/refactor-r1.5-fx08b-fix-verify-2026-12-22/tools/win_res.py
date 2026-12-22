"""Windowed run of one scene/script of my project copy. usage: win.py <tag> <scene|script.gd> <form> <secs> [args...]; form: desktop tablet phone phone_small none"""
import os, pathlib, shutil, subprocess, sys, time
sys.path.insert(0, "C:/cw/fx08/cartalith-native/tools"); import run_probe as r
tag, name, form, secs, *extra = sys.argv[1:]
P = "C:/cw/s3v_run/cartalith-native/godot-project"
F = {"desktop": ["--vp","1600x900"], "tablet": ["--vp","1280x800","--force-touch"], "phone": ["--vp","1080x2340","--density","2.8125","--force-touch"], "phone_small": ["--vp","393x852","--force-touch"], "none": []}[form]
S = pathlib.Path("C:/cw/s3v_scr")/("w_"+tag); shutil.rmtree(S, ignore_errors=True); (S/"appdata").mkdir(parents=True); (S/"out"/"vault").mkdir(parents=True)
a = str(S/"appdata"); env = dict(os.environ, RAYON_NUM_THREADS="3", APPDATA=a, LOCALAPPDATA=a, TEMP=a, TMP=a, CARTALITH_CONFIG_PATH=a+"/cfg")
own = f"s3v-{tag}-{os.getpid()}"; r.take_lock(own); t = time.time()
try:
    with open(S/"run.log","wb") as f:
        what = ["--script", name] if name.endswith(".gd") else ["res://"+name+".tscn"]
        p = subprocess.Popen([r.GODOT,"--path",P,"--resolution",os.environ.get("S3V_RES","1600x900"),*what,"--",*F,*[x.replace("@S",S.as_posix()) for x in extra]],stdout=f,stderr=subprocess.STDOUT,env=env)
        try: rc = p.wait(timeout=int(secs))
        except subprocess.TimeoutExpired: subprocess.run(["taskkill","/PID",str(p.pid),"/T","/F"],capture_output=True); rc = "TIMEOUT"
finally: r.release_lock(own)
L = (S/"run.log").read_text(errors="replace").splitlines()
print(tag, "exit", rc, f"{time.time()-t:.0f}s script_errors", sum("SCRIPT ERROR" in l for l in L), "lines", len(L))
