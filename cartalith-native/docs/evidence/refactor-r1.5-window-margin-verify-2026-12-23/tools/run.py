"""run.py <tree> <tag> <resolution> <touch 0|1> <leg> [extra...]: one leg of _window_margin_verify_probe under the window lock."""
import importlib.util, os, pathlib, sys, time
S=pathlib.Path("C:/cw/wmv_run"); sp=importlib.util.spec_from_file_location("rp","C:/cw/clb_run/run_probe.py"); rp=importlib.util.module_from_spec(sp); sp.loader.exec_module(rp)
tree,tag,res,touch,leg,extra=sys.argv[1],sys.argv[2],sys.argv[3],sys.argv[4]=="1",sys.argv[5],sys.argv[6:]
def take(owner):
    while True:
        try: rp.LOCK.mkdir(); (rp.LOCK/"owner").write_text(owner); return
        except (FileExistsError,PermissionError): time.sleep(0.3)
rp.take_lock=take
rp.NATIVE=pathlib.Path("C:/cw/fx08c/cartalith-native"); rp.PROJ=str(S/tree/"cartalith-native/godot-project"); rp.BASE=S/"out"; rp.BASE.mkdir(exist_ok=True); rp.SCRATCH=S/"scr"; os.environ["RAYON_NUM_THREADS"]="3"
rp.RES_FORMS["x"]=(["--resolution",res],["--force-touch"] if touch else [])
scene="_window_margin_verify_probe.tscn"; args=["--wleg",leg]
if leg.startswith("p:"): scene=leg[2:]+".tscn"; args=[]
k="wmv-"+leg.replace("p:_","")
rp.PROBES[k]=dict(scene=scene,kind="res",out=None,extra=args+extra,forms=["x"])
time.sleep(1.5); rp.run(k,"x",tag,900)
t=(rp.BASE/"logs"/f"{k}_x_{tag}.log").read_text("utf-8","replace").splitlines()
print("\n".join("  "+x[:700] for x in t if x.startswith(("MEAS","RESULT","SIZE")) or "FAIL" in x or "SCRIPT ERROR" in x or "Parse Error" in x),flush=True)
