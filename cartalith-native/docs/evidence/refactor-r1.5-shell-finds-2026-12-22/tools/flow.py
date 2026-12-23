"""The stop checks of _regenflow_probe (legs fail and begun), headless, on a scratch APPDATA. usage: flow.py <copy> <WxH> [probe args]"""
import os,pathlib,shutil,subprocess,sys
S=pathlib.Path("C:/cw/shf_run"); W,vp=sys.argv[1:3]; G=r"C:\Users\Vincent\Godot\4.8-stable\Godot_v4.8-stable_win64_console.exe"
sc=S/"sc"/f"flow_{W}_{vp}"; shutil.rmtree(sc,ignore_errors=True); (sc/"ad").mkdir(parents=True)
env=dict(os.environ,APPDATA=str(sc/"ad"),LOCALAPPDATA=str(sc/"ad"),TEMP=str(sc/"ad"),TMP=str(sc/"ad"),CARTALITH_CONFIG_PATH=str(sc/"ad"/"c.cfg"),RAYON_NUM_THREADS="3")
r=subprocess.run([G,"--headless","--path",str(S/W/"godot-project"),"res://_regenflow_probe.tscn","--","--vp",vp,"--out",str(sc/"out"),"--fixtures","C:/cw/shellc/cartalith-native/crates","--legs","fail,begun"]+sys.argv[3:],env=env,capture_output=True,text=True,errors="replace",timeout=600)
t=r.stdout+r.stderr; (S/"logs"/f"flow_{W}_{vp}.log").write_text(t,encoding="utf8")
L=[l for l in t.splitlines() if l.startswith("FLOW")]; print(f"-- {W} {vp}: exit {r.returncode}, {len(L)} lines, SCRIPT ERROR {t.count('SCRIPT ERROR')}")
print("\n".join(l[:300] for l in L if not l.startswith("FLOW ok") or "stop" in l).encode("ascii","replace").decode())
