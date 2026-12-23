"""ed.py <first dll> <dll;dll> <tag>: a headless EDITOR on the copy `final` whose plugin swaps the library's file and asks Godot to reload the extension."""
import os,subprocess,pathlib,re,shutil,sys
S=pathlib.Path("C:/cw/exitc_run"); V=S/"v"; P=S/"final"; first,seq,tag=sys.argv[1:4]
t=P/"target/debug/cartalith_godot.dll"; t.unlink(missing_ok=True); shutil.copy2(V/f"dll/{first}.dll",t)
for x in (P/"target/debug").glob("~*"): x.unlink()
pg=P/"godot-project/project.godot"; o=pg.read_bytes()
s=o.decode("utf-8")
if "res://addons/fxv/plugin.cfg" not in s:
    if "[editor_plugins]" in s: s=re.sub(r"\[editor_plugins\][^\[]*",'[editor_plugins]\n\nenabled=PackedStringArray("res://addons/fxv/plugin.cfg")\n\n',s)
    else: s+='\n[editor_plugins]\n\nenabled=PackedStringArray("res://addons/fxv/plugin.cfg")\n'
ap=V/"scr_ed"; shutil.rmtree(ap,ignore_errors=True); ap.mkdir(); lg=V/"logs"/f"ed_{tag}.catch"; lg.unlink(missing_ok=True)
env=dict(os.environ,APPDATA=str(ap),LOCALAPPDATA=str(ap),TEMP=str(ap),TMP=str(ap),CARTALITH_CONFIG_PATH=str(ap/"c.cfg"),EXITC_LOG=str(lg),FXV_DLLS=";".join((V/f"dll/{x}.dll").as_posix() for x in seq.split(";")),RAYON_NUM_THREADS="3")
try:
    pg.write_bytes(s.encode())
    p=subprocess.Popen(["C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64.exe","--headless","--editor","--path",str(P/"godot-project")],env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    try: out,_=p.communicate(timeout=300); rc=p.returncode
    except subprocess.TimeoutExpired: subprocess.run(["taskkill","/PID",str(p.pid),"/T","/F"],capture_output=True); out,_=p.communicate(); rc=-1
finally: pg.write_bytes(o)
out=out.decode("utf-8","replace"); (V/"logs"/f"ed_{tag}.txt").write_text(out,encoding="utf-8")
print("EDITOR",tag,hex(rc&0xffffffff)); print("\n".join(l[:260] for l in out.splitlines() if "FXV" in l or "reload" in l.lower() or "still in use" in l.lower()))
for l in lg.read_text(errors="replace").splitlines():
    m=re.match(r"(\d+) t\d+ (LOAD|UNLOAD) (\w+) (\w+) .*(cartalith_godot\.dll)",l)
    if m: print(" ",m[1],m[2],"base",m[3],"size",int(m[4],16)-int(m[3],16),l.split("\\")[-1])
    elif " DEINIT level 0" in l or "PROCESS EXIT" in l or "THREADS" in l or "CRASH" in l: print("  ",l[:120])
