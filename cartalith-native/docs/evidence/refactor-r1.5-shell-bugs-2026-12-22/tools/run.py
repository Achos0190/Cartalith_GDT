"""Run one shell probe scene in a project copy: scratch APPDATA, the shared window lock, a bound, own process tree only."""
import os,pathlib,shutil,subprocess,sys,time
which,name,form,secs=sys.argv[1:5]; extra=sys.argv[5:]
S=pathlib.Path("C:/cw/bugs2_run"); L=pathlib.Path("C:/cw/.win_lock"); G=r"C:\Users\Vincent\Godot\4.8-stable\Godot_v4.8-stable_win64_console.exe"
F={"desktop":["--vp","1600x900"],"tablet":["--vp","1280x800","--force-touch"],"phone":["--vp","1080x2340","--density","2.8125","--force-touch"],"phonend":["--vp","1080x2340","--force-touch"],"none":[],
   "rdesk":[],"rtab":["--force-touch"],"rphone":["--force-touch"]}[form]
R={"rdesk":["--resolution","1600x1000"],"rtab":["--resolution","1280x800"],"rphone":["--resolution","393x852"]}.get(form,["--resolution","1600x900"])
tag=f"{which}_{name.rstrip(chr(33))}_{form}"; sc=S/"sc"/tag; shutil.rmtree(sc,ignore_errors=True)
for d in("ad","tmp"): (sc/d).mkdir(parents=True)
env=dict(os.environ,APPDATA=str(sc/"ad"),LOCALAPPDATA=str(sc/"ad"),TEMP=str(sc/"tmp"),TMP=str(sc/"tmp"),CARTALITH_CONFIG_PATH=str(sc/"ad"/"c.cfg"))
headless="--headless" in extra; extra=[x for x in extra if x!="--headless"]
own=f"bugs2-{tag}-{os.getpid()}"
if not headless:
    while True:
        try: L.mkdir(); (L/"owner").write_text(own); break
        except FileExistsError: time.sleep(0.5)
(S/"logs").mkdir(exist_ok=True); log=S/"logs"/(tag+".log"); t=time.time()
try:
    scene=["--script","res://"+name[:-1]+".gd"] if name.endswith("!") else ["res://"+name+".tscn"]
    with open(log,"wb") as f:
        p=subprocess.Popen([G]+(["--headless"] if headless else [])+["--path",str(S/which/"godot-project")]+([] if headless else R)+scene+(["--"]+F+extra if F+extra else []),stdout=f,stderr=subprocess.STDOUT,env=env)
        try: rc=p.wait(int(secs))
        except subprocess.TimeoutExpired:
            subprocess.run(["taskkill","/PID",str(p.pid),"/T","/F"],capture_output=True); rc="TIMEOUT"
finally:
    if not headless and (L/"owner").exists() and (L/"owner").read_text()==own: (L/"owner").unlink(); L.rmdir()
tx=log.read_text(errors="replace"); print(tag,"exit",rc,f"{time.time()-t:.0f}s","script_errors",tx.count("SCRIPT ERROR"))
