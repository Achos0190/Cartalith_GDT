"""closer.py <label> <n> <seconds after the window is up> [esc] [nowelcome] : starts the real app with trace on (project copy with dll/<label>.dll, or the exported exe when label starts with 'exp'),
sends the window's close message; not ended after 15 s = DROPPED, then Escape (it closes the welcome screen) and a new close. `esc`: Escape is sent first. Prints one line per run."""
import sys; sys.argv,A=[sys.argv[0],"none","x","0","0"],sys.argv[1:]
import re,shutil,time,os,subprocess
exec(open("C:/cw/exitc_run/v/drive.py",encoding="utf-8").read().split('if __name__')[0].replace('open(','open('))
label,n,wait=A[0],int(A[1]),float(A[2]); esc="esc" in A; exp=label.startswith("exp"); cp="ctl" if "ctl" in A else "merged"
if not exp and cp!='ctl': use(label)
u.PostMessageW.argtypes=[W.HWND,W.UINT,C.c_size_t,C.c_ssize_t]
def key(h):
    for x in h: u.PostMessageW(x,0x100,0x1B,0x00010001); u.PostMessageW(x,0x101,0x1B,0xC0010001-(1<<32))
for i in range(n):
    shutil.rmtree(V/"scr",ignore_errors=True); ap=V/"scr/ap"; (V/"scr/t").mkdir(parents=True); ap.mkdir(); tag=f"close_{label}_{'esc' if esc else 'x'}_{wait}_{i}"; lg=V/"logs"/f"{tag}.catch"; lg.unlink(missing_ok=True)
    env=dict(os.environ,APPDATA=str(ap),LOCALAPPDATA=str(ap),TEMP=str(V/"scr/t"),TMP=str(V/"scr/t"),CARTALITH_CONFIG_PATH=str(ap/"c.cfg"),EXITC_LOG=str(lg),CARTALITH_TRACE="info",RAYON_NUM_THREADS="3")
    me=f"exitcv-{os.getpid()}"
    while True:
        try: LOCK.mkdir(); (LOCK/"owner").write_text(me); break
        except FileExistsError: time.sleep(0.3)
    try:
        cmd=[str(V/"exp"/label/"Cartalith.exe")] if exp else [G,"--path",str(S/cp/"godot-project")]
        f=open(V/"logs"/f"{tag}.txt","wb"); p=subprocess.Popen(cmd+["--resolution","1600x900"],stdout=f,stderr=subprocess.STDOUT,env=env); t=time.time(); h=[]
        while not h and time.time()-t<90 and p.poll() is None: time.sleep(0.2); h=wins(p.pid)
        time.sleep(wait+i*0.083)
        if esc: key(h); time.sleep(1)
        t=time.time(); note="ended"
        for x in h: u.PostMessageW(x,0x10,0,0)
        try: rc=p.wait(15)
        except subprocess.TimeoutExpired:
            note="DROPPED, then Escape and a close"; key(h); time.sleep(1.5)
            for x in h: u.PostMessageW(x,0x10,0,0)
            try: rc=p.wait(60)
            except subprocess.TimeoutExpired: note="NEVER ENDED"; subprocess.run(["taskkill","/PID",str(p.pid),"/T","/F"],capture_output=True); rc=-1
        el=time.time()-t; f.close()
    finally:
        if (LOCK/"owner").read_text()==me: (LOCK/"owner").unlink(); LOCK.rmdir()
    c=lg.read_text(errors="replace") if lg.exists() else ""; txt=(V/"logs"/f"{tag}.txt").read_text(errors="replace")
    print("CLOSE",tag,hex(rc&0xffffffff),f"{el:.1f}s",note,"| unmapped with",re.findall(r"UNLOAD \S+ \S+ .*cartalith_godot\.dll\n(?:.*\n)*?.*with_library_code=(\d+)",c) or "never unmapped","| crash",re.findall(r"CRASH code=\w+.*name='.*?'",c)[:1],"| library loaded",bool(re.search(r" LOAD .*cartalith_godot\.dll",c)),"| process end",'PROCESS EXIT' in c,flush=True); time.sleep(0.5)
