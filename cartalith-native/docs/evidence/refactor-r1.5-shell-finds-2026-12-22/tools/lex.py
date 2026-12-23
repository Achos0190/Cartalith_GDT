"""FX-17b: the two processes of _libexit_probe on one fresh scratch APPDATA, headless (no window, no lock). usage: lex.py <copy>"""
import os,pathlib,shutil,subprocess,sys
S=pathlib.Path("C:/cw/shf_run"); W=sys.argv[1]; G=r"C:\Users\Vincent\Godot\4.8-stable\Godot_v4.8-stable_win64_console.exe"
sc=S/"sc"/f"lex_{W}"; shutil.rmtree(sc,ignore_errors=True); (sc/"ad").mkdir(parents=True); (S/"logs").mkdir(exist_ok=True)
env=dict(os.environ,APPDATA=str(sc/"ad"),LOCALAPPDATA=str(sc/"ad"),TEMP=str(sc/"ad"),TMP=str(sc/"ad"),CARTALITH_CONFIG_PATH=str(sc/"ad"/"c.cfg"),RAYON_NUM_THREADS="3")
for ph in("write","read"):
    r=subprocess.run([G,"--headless","--path",str(S/W/"godot-project"),"res://_libexit_probe.tscn","--","--phase",ph],env=env,capture_output=True,text=True,errors="replace",timeout=400)
    t=r.stdout+r.stderr; (S/"logs"/f"lex_{W}_{ph}.log").write_text(t)
    print(f"-- {W} {ph}: exit {r.returncode}"); print("\n".join(l for l in t.splitlines() if l.startswith("LEX") or "SCRIPT ERROR" in l))
