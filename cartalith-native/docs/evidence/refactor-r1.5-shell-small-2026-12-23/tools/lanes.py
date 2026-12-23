"""lanes.py <copy> <what>...: neighbouring probes of the pop-outs at the size and with the arguments their headers name; scratch profile and window lock per run."""
import os, pathlib, shutil, subprocess, sys, time
S = pathlib.Path("C:/cw/ssm_run"); L = pathlib.Path("C:/cw/.win_lock"); G = "C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe"
T = {"popicon": ("1400x900", "--form desktop --only state --shots @"), "roster": ("1400x900", "--form desktop"), "roster_t": ("1280x800", "--form tablet --force-touch"), "roster_p": ("393x852", "--form phone --force-touch"),
     "windows": ("1400x900", "--form desktop"), "windows_t": ("1280x800", "--form tablet --force-touch"), "windows_p": ("393x852", "--form phone --force-touch"), "pc8": ("1600x1000", ""), "pc8_t": ("1600x1000", "--force-touch"),
     "pclpop": ("1600x1000", ""), "pc7": ("1600x1000", ""), "pc7nav": ("1600x1000", ""), "popdlg": ("1600x1000", "--form desktop"), "fgui3": ("1600x900", ""), "pw5": ("1400x900", "--form desktop"), "pw5_t": ("1280x800", "--form tablet --force-touch"), "pw5_p": ("393x852", "--form phone --force-touch")}
N = {"popicon": "_popicon_probe", "roster": "_popout_roster_probe", "windows": "_popout_windows_probe", "pc8": "_pc8planner_probe", "pclpop": "_pcl_pop_probe", "pc7": "_pc7windows_probe", "pc7nav": "_pc7nav_probe", "popdlg": "_popdlg_probe", "fgui3": "_fgui3_probe", "pw5": "_pw5_probe"}
c = sys.argv[1]
for w in sys.argv[2:]:
    res, extra = T[w]; tag = f"{c}_{w}"; X = S / "ap" / tag; shutil.rmtree(X, ignore_errors=True); X.mkdir(parents=True); shots = S / "shots" / tag; shots.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ, APPDATA=str(X), LOCALAPPDATA=str(X), CARTALITH_CONFIG_PATH=str(X / "c.cfg"), RAYON_NUM_THREADS="3")
    while True:
        try: L.mkdir(); break
        except FileExistsError: time.sleep(0.2)
    (L / "owner").write_text(f"ssm-{tag}-{os.getpid()}"); t0 = time.time()
    try:
        with open(S / f"lane_{tag}.log", "w", encoding="utf-8") as f:
            p = subprocess.Popen([G, "--path", str(S / c / "godot-project"), "--resolution", res, f"res://{N[w.split('_')[0]]}.tscn", "--"] + extra.replace("@", shots.as_posix()).split(), env=env, stdout=f, stderr=subprocess.STDOUT)
            try: rc = p.wait(900)
            except subprocess.TimeoutExpired: p.kill(); rc = "TOO LONG"
    finally: shutil.rmtree(L)
    x = (S / f"lane_{tag}.log").read_text("utf-8", "replace").splitlines()
    print(tag, "exit", rc, f"{time.time()-t0:.0f}s", next((l for l in reversed(x) if "RESULT" in l or "PASS" in l), "")[:160]); print("\n".join("   " + l[:260] for l in x if ("FAIL" in l and "RESULT" not in l and " 0 FAIL" not in l) or "SCRIPT ERROR" in l or "ABORT" in l or "WATCHDOG" in l)[:5000], flush=True)
