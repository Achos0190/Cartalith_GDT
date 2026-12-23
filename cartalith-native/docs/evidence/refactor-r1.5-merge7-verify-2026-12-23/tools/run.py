"""One probe scene in a project copy. usage: run.py <new|old|mut> <probe> <form> [--headless] [extra args]"""
import os,pathlib,shutil,subprocess,sys,time
which,name,form=sys.argv[1:4]; extra=sys.argv[4:]
S=pathlib.Path("C:/cw/gtv"); L=pathlib.Path("C:/cw/.win_lock"); G=r"C:\Users\Vincent\Godot\4.8-stable\Godot_v4.8-stable_win64_console.exe"
A={"desktop":["--vp","1600x900"],"tablet":["--vp","1280x800","--force-touch"],"tabletbig":["--vp","2560x1600","--force-touch"],"phone393":["--vp","393x852","--force-touch"],"phone":["--vp","1080x2340","--density","2.8125","--force-touch"],
 "phoneeh":["--vp","1080x2340","--density","2.625","--force-touch"],"none":[],"rdesk":[],"rtab":["--force-touch"],"rphone":["--force-touch"],"pdesk":["--form","desktop"],"ptab":["--form","tablet","--force-touch"],"pphone":["--form","phone","--force-touch"]}[form]
R={"rdesk":"1600x900","rtab":"1280x800","rphone":"393x852","pdesk":"1400x900","ptab":"1280x800","pphone":"393x852","phoneeh":"1600x1000","phone":"1600x1000"}.get(form,"1600x900")
hl="--headless" in extra; tag=f"{which}_{name}_{form}"+os.environ.get("TAG",""); sc=S/"sc"/tag; shutil.rmtree(sc,ignore_errors=True) if not os.environ.get("KEEP") else None
for d in("ad","tmp","out"): (sc/d).mkdir(parents=True,exist_ok=True)
extra=[x.replace("@OUT",str(sc/"out").replace("\\","/")) for x in extra if x!="--headless"]
env=dict(os.environ,APPDATA=str(sc/"ad"),LOCALAPPDATA=str(sc/"ad"),TEMP=str(sc/"tmp"),TMP=str(sc/"tmp"),CARTALITH_CONFIG_PATH=str(sc/"ad"/"c.cfg"),RAYON_NUM_THREADS="3")
own=f"gtv-{tag}-{os.getpid()}"
if not hl:
    while True:
        try: L.mkdir(); (L/"owner").write_text(own); break
        except FileExistsError: time.sleep(0.4)
(S/"logs").mkdir(exist_ok=True); log=S/"logs"/(tag+".log"); t=time.time()
try:
    with open(log,"wb") as f:
        p=subprocess.Popen([G]+(["--headless"] if hl else [])+["--path",str(S/which/"godot-project")]+([] if hl else ["--resolution",R])+["res://"+name+".tscn","--"]+A+extra,stdout=f,stderr=subprocess.STDOUT,env=env)
        try: rc=p.wait(15)
        except subprocess.TimeoutExpired:
            if b"Parse Error" in log.read_bytes(): subprocess.run(["taskkill","/PID",str(p.pid),"/T","/F"],capture_output=True); print("PARSE ERROR")
        try: rc=p.wait(int(os.environ.get("MAXS","900")))
        except subprocess.TimeoutExpired: subprocess.run(["taskkill","/PID",str(p.pid),"/T","/F"],capture_output=True); rc="TIMEOUT"
finally:
    if not hl and (L/"owner").exists() and (L/"owner").read_text()==own: (L/"owner").unlink(); L.rmdir()
tx=log.read_text(encoding="utf-8",errors="replace"); print(tag,"exit",rc,f"{time.time()-t:.0f}s","script_errors",tx.count("SCRIPT ERROR"),"FAIL lines",sum("FAIL" in l and "0 FAIL" not in l for l in tx.splitlines()),flush=True)
