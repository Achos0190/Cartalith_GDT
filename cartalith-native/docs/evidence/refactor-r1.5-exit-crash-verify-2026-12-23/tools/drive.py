"""drive.py <lib> <work> <n> <delay ms> [real] [trace] [Save] [w=<px>] : n runs of _exitwork_probe with library old|new|rel_*; prints one line per run.
Every run starts from an empty output folder and APPDATA. `real`: a window, closed by the window's own close message sent when the probe says CLOSE."""
import ctypes as C, ctypes.wintypes as W, os, pathlib, re, shutil, subprocess, sys, threading, time, hashlib
S=pathlib.Path("C:/cw/exitc_run"); V=S/"v"; P=S/"merged"; LOCK=pathlib.Path("C:/cw/.win_lock"); u=C.WinDLL("user32"); CB=C.WINFUNCTYPE(W.BOOL,W.HWND,W.LPARAM)
G="C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64.exe"
lib,work,n,delay=sys.argv[1],sys.argv[2],int(sys.argv[3]),sys.argv[4]; o=sys.argv[5:]; real="real" in o
def use(l):
    t=P/"target/debug/cartalith_godot.dll"; t.unlink(missing_ok=True); os.link(V/f"dll/{l}.dll",t)
def pngok(f):
    """True when every PNG chunk's checksum holds, the last is IEND and nothing follows, and the pixels inflate to rows x (1 + 3 x width)."""
    import struct,zlib
    b=f.read_bytes(); i=8; z=zlib.decompressobj(); n=0; last=b""
    while i+12<=len(b):
        k,t=struct.unpack(">I4s",b[i:i+8]); d=b[i+8:i+8+k]
        if len(d)<k or zlib.crc32(t+d)!=struct.unpack(">I",b[i+8+k:i+12+k])[0]: return "BROKEN at %d"%i
        if t==b"IHDR": w,h=struct.unpack(">II",d[:8])
        if t==b"IDAT": n+=len(z.decompress(d))
        last=t; i+=12+k
    return last==b"IEND" and i==len(b) and n==h*(1+3*w)
def wins(pid):
    r=[]
    def f(h,_):
        p=W.DWORD(); u.GetWindowThreadProcessId(h,C.byref(p))
        if p.value==pid and u.IsWindowVisible(h): r.append(h)
        return True
    u.EnumWindows(CB(f),0); return r
def run(tag,args,real):
    sc=V/"scr"; ap=sc/"ap"; lg=V/"logs"/f"{tag}.catch"; lg.parent.mkdir(exist_ok=True); (sc/"t").mkdir(parents=True,exist_ok=True); ap.mkdir(exist_ok=True)
    env=dict(os.environ,APPDATA=str(ap),LOCALAPPDATA=str(ap),TEMP=str(sc/"t"),TMP=str(sc/"t"),CARTALITH_CONFIG_PATH=str(ap/"c.cfg"),EXITC_LOG=str(lg),RAYON_NUM_THREADS="3")
    if "trace" in o: env["CARTALITH_TRACE"]="info"
    me=f"exitcv-{os.getpid()}"
    if real:
        while True:
            try: LOCK.mkdir(); (LOCK/"owner").write_text(me); break
            except FileExistsError: time.sleep(0.3)
    try:
        p=subprocess.Popen([G]+([] if real else ["--headless"])+["--path",str(P/"godot-project"),"--resolution","1600x900","res://_exitwork_probe.tscn","--"]+args,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,env=env,text=True,encoding="utf-8",errors="replace")
        L=[]; tc=[None]
        def rd():
            for l in p.stdout:
                L.append(l.rstrip())
                if l.startswith("WORK") and " CLOSE " in l:
                    tc[0]=time.time()
                    if real:
                        for h in wins(p.pid): u.PostMessageW(h,0x10,0,0)
        th=threading.Thread(target=rd,daemon=True); th.start()
        try: rc=p.wait(420)
        except subprocess.TimeoutExpired: subprocess.run(["taskkill","/PID",str(p.pid),"/T","/F"],capture_output=True); rc=-1
        te=time.time(); th.join(5)
    finally:
        if real and (LOCK/"owner").read_text()==me: (LOCK/"owner").unlink(); LOCK.rmdir()
    return rc,L,(te-tc[0]) if tc[0] else None,lg.read_text(errors="replace") if lg.exists() else ""
if __name__=="__main__":
    use(lib)
    for i in range(n):
        tag=f"{lib}_{work}_{delay}{'_real' if real else ''}{'_trace' if 'trace' in o else ''}{'_Save' if 'Save' in o else ''}{'_gpu' if 'gpu' in o else ''}_{i}"
        shutil.rmtree(V/"scr",ignore_errors=True); out=V/"scr/out"; out.mkdir(parents=True)
        a=["--work",work,"--out",out.as_posix(),"--delay",delay]+(["--real"] if real else [])+(["--answer","Save"] if "Save" in o else [])+(["--gpu"] if "gpu" in o else [])+[x for y in o if y.startswith("w=") for x in ("--width",y[2:])]
        rc,L,t,c=run(tag,a,real); (V/"logs"/f"{tag}.txt").write_text("\n".join(L),encoding="utf-8")
        files={f.name:(f.stat().st_size,hashlib.md5(f.read_bytes()).hexdigest()[:6]) for f in sorted(out.iterdir())}
        png=out/"map.png"
        if png.exists(): files["map.png complete"]=pngok(png)
        inl=re.findall(r"UNLOAD \S+ \S+ .*cartalith_godot\.dll\n(?:.*\n)*?.*with_library_code=(\d+)",c); live=re.findall(r"LIVE thread \d+ '([^']*)'",c)
        T=lambda p:[int(x) for x in re.findall(r"^(\d+) t\d+ "+p,c,re.M)]
        dl=T("DEINIT level 2"); pe=T("PROCESS EXIT"); saved=[l for l in L if "world saved" in l]
        err=[l[:160] for l in L if re.search(r"ERROR|panic|bind\(\)|SCRIPT",l)]
        print("RUN",tag,hex(rc&0xffffffff),"exit after close",None if t is None else round(t,1),"s | deinit->process end",(pe[-1]-dl[-1]) if pe and dl else None,"ms | unmapped with",inl or "never unmapped",sorted(set(live)),"| crash",re.findall(r"CRASH code=\w+.*name='.*?'",c)[:1],"|",[l.split(" ",2)[2] for l in L if l.startswith("WORK")],"|",files,"| errors",len(err),err[:3],flush=True)
        if work in("savenow","save","autosave","regenerate","export") or "Save" in o:
            rc,L,t,c=run(tag+"_chk",["--work","check","--out",out.as_posix()],False); print("   reopened:",hex(rc&0xffffffff),[l.split(" ",2)[2] for l in L if " check " in l],flush=True)
