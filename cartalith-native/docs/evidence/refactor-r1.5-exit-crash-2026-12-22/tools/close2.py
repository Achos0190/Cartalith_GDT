"""close.py <copy> <n> <first> [trace]: starts the real app (main scene) in a window, waits until it is up, closes it by the window's own close message as the title bar x does, and prints the exit code. 'trace' = Preferences > Diagnostic trace is on."""
import ctypes as C, ctypes.wintypes as W, os, pathlib, shutil, subprocess, sys, time, re
S = pathlib.Path("C:/cw/exitc_run"); LOCK = pathlib.Path("C:/cw/.win_lock"); u = C.WinDLL("user32"); copy, n, a = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]); tr = "trace" in sys.argv[4:]
EXE = r"C:\Users\Vincent\Godot\4.8-stable\Godot_v4.8-stable_win64.exe"; CB = C.WINFUNCTYPE(W.BOOL, W.HWND, W.LPARAM)
def wins(pid):
    r = []
    def f(h, _):
        p = W.DWORD(); u.GetWindowThreadProcessId(h, C.byref(p))
        if p.value == pid and u.IsWindowVisible(h): r.append(h)
        return True
    u.EnumWindows(CB(f), 0); return r
for i in range(a, a + n):
    sc = S / "scr_close"; shutil.rmtree(sc, ignore_errors=True); (sc / "ap").mkdir(parents=True); (sc / "t").mkdir(); (S / "catch").mkdir(exist_ok=True); lg = S / "catch" / f"close_{copy}{'_trace' if tr else ''}_{i}.log"
    env = dict(os.environ, APPDATA=str(sc / "ap"), LOCALAPPDATA=str(sc / "ap"), TEMP=str(sc / "t"), TMP=str(sc / "t"), CARTALITH_CONFIG_PATH=str(sc / "ap/c.cfg"), EXITC_LOG=str(lg)); env.update({"CARTALITH_TRACE": "info"} if tr else {})
    me = f"exitc-close-{os.getpid()}"
    while True:
        try: LOCK.mkdir(); (LOCK / "owner").write_text(me); break
        except FileExistsError: time.sleep(0.2)
    try:
        with open(sc / "log.txt", "wb") as f:
            p = subprocess.Popen([EXE, "--path", str(S / copy / "godot-project"), "--resolution", "1600x900"], stdout=f, stderr=subprocess.STDOUT, env=env); t = time.time(); h = []
            while not h and time.time() - t < 60: time.sleep(0.5); h = wins(p.pid)
            time.sleep(float(os.environ.get('DELAY', '5')) + (i % 7) * 0.07); t = time.time()
            for x in h: u.PostMessageW(x, 0x10, 0, 0)
            try: rc = p.wait(25)
            except subprocess.TimeoutExpired:
              hung = [u.IsHungAppWindow(x) for x in wins(p.pid)]
              for x in wins(p.pid): u.PostMessageW(x, 0x10, 0, 0)
              try: rc = p.wait(25); print("  first close ignored, hung =", hung, "; a second close ended it", hex(rc & 0xffffffff), flush=True)
              except subprocess.TimeoutExpired: print("  two closes ignored, hung =", hung, flush=True); subprocess.run(["taskkill", "/PID", str(p.pid), "/T", "/F"], capture_output=True); rc = -1
    finally:
        if (LOCK / "owner").read_text() == me: (LOCK / "owner").unlink(); LOCK.rmdir()
    c = lg.read_text(errors="replace") if lg.exists() else ""; print("CLOSE", copy, "trace" if tr else "plain", i, hex(rc & 0xffffffff), f"{time.time()-t:.1f}s after the close", re.findall(r"with_library_code=\d+", c)[-1:], re.findall(r"CRASH.*name='.*?'", c)[:1], len(h), "windows", flush=True); shutil.copy(sc / "log.txt", S / "close_last.txt"); time.sleep(3)
