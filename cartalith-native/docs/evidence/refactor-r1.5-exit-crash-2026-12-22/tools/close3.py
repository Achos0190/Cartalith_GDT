"""close3.py <copy> <n> <tag> <when> [nowelcome]: starts the real app (main scene, trace on), closes its window with the window's own close message and says how it ended.
<when> = seconds after the window is up, or 'welcome' = 2 s after the welcome screen is up (seen by the error line its first folder listing prints under an empty APPDATA).
A close that has not ended the process after 60 s is 'NOT ENDED': then, before anything is stopped, it notes whether the window still answers messages, takes every thread's stack
and tries a second close. It stops only the process it started, by its id."""
import ctypes as C, ctypes.wintypes as W, os, pathlib, shutil, struct, subprocess, sys, time, re
S = pathlib.Path("C:/cw/exitc_run"); LOCK = pathlib.Path("C:/cw/.win_lock"); u = C.WinDLL("user32"); k = C.WinDLL("kernel32"); d = C.WinDLL("dbghelp")
copy, n, tag, when = sys.argv[1], int(sys.argv[2]), sys.argv[3], sys.argv[4]; nowel = "nowelcome" in sys.argv[5:]
EXE = r"C:\Users\Vincent\Godot\4.8-stable\Godot_v4.8-stable_win64.exe"; CB = C.WINFUNCTYPE(W.BOOL, W.HWND, W.LPARAM); u.SendMessageTimeoutW.argtypes = [W.HWND, W.UINT, C.c_size_t, C.c_size_t, W.UINT, W.UINT, C.c_void_p]
def wins(pid):
    r = []
    def f(h, _):
        p = W.DWORD(); t = u.GetWindowThreadProcessId(h, C.byref(p))
        if p.value == pid and u.IsWindowVisible(h): b = C.create_unicode_buffer(200); u.GetWindowTextW(h, b, 200); r.append((h, b.value, t))
        return True
    u.EnumWindows(CB(f), 0); return r
k.OpenProcess.restype = k.OpenThread.restype = k.CreateToolhelp32Snapshot.restype = W.HANDLE
for f in (k.CloseHandle, k.SuspendThread, k.ResumeThread): f.argtypes = [W.HANDLE]
k.GetThreadContext.argtypes = [W.HANDLE, C.c_void_p]; k.Thread32First.argtypes = k.Thread32Next.argtypes = [W.HANDLE, C.c_void_p]
d.SymInitializeW.argtypes = [W.HANDLE, W.LPCWSTR, W.BOOL]; d.SymFromAddr.argtypes = [W.HANDLE, C.c_uint64, C.POINTER(C.c_uint64), C.c_void_p]; d.SymGetModuleBase64.argtypes = [W.HANDLE, C.c_uint64]; d.SymGetModuleBase64.restype = C.c_uint64
d.SymFunctionTableAccess64.restype = C.c_void_p; d.StackWalk64.argtypes = [W.DWORD, W.HANDLE, W.HANDLE] + [C.c_void_p] * 6
k.K32GetModuleBaseNameW.argtypes = [W.HANDLE, C.c_void_p, W.LPWSTR, W.DWORD]
def stacks(pid, main):
    hp = k.OpenProcess(0x1FFFFF, False, pid); d.SymSetOptions(0x2 | 0x4 | 0x10); d.SymInitializeW(hp, None, True); out = []
    def sym(a):
        buf = C.create_string_buffer(1288); struct.pack_into("<I", buf, 0, 88); struct.pack_into("<I", buf, 80, 1000); off = C.c_uint64(); b = d.SymGetModuleBase64(hp, a); m = C.create_unicode_buffer(200); k.K32GetModuleBaseNameW(hp, b, m, 200)
        if d.SymFromAddr(hp, a, C.byref(off), buf): return f"{m.value}!{buf.raw[84:84 + struct.unpack_from('<I', buf, 76)[0]].decode('utf-8', 'replace')}+0x{off.value:x}"
        return f"{m.value}+0x{a - b:x}"
    sn = k.CreateToolhelp32Snapshot(4, 0); te = C.create_string_buffer(28); struct.pack_into("<I", te, 0, 28); ok = k.Thread32First(sn, te)
    while ok:
        tid, p = struct.unpack_from("<II", te, 8)
        if p == pid:
            ht = k.OpenThread(0x1FFFFF, False, tid); raw = C.create_string_buffer(1248); al = (C.addressof(raw) + 15) & ~15; cx = (C.c_char * 1232).from_address(al); struct.pack_into("<I", cx, 0x30, 0x10000B)
            k.SuspendThread(ht); L = []
            if k.GetThreadContext(ht, al):
                sf = C.create_string_buffer(264)
                for o, v in ((0, 0xF8), (32, 0xA0), (48, 0x98)): struct.pack_into("<QHxxI", sf, o, struct.unpack_from("<Q", cx, v)[0], 0, 3)
                for _ in range(40):
                    if not d.StackWalk64(0x8664, hp, ht, sf, al, None, d.SymFunctionTableAccess64, d.SymGetModuleBase64, None): break
                    a = struct.unpack_from("<Q", sf, 0)[0]
                    if a == 0: break
                    L.append("    " + sym(a))
            k.ResumeThread(ht); k.CloseHandle(ht); out.append((tid != main, f"thread {tid}{' MAIN (owns the window)' if tid == main else ''}\n" + "\n".join(L)))
        ok = k.Thread32Next(sn, te)
    d.SymCleanup(hp); k.CloseHandle(sn); k.CloseHandle(hp); return "\n\n".join(x for _, x in sorted(out, key=lambda q: q[0]))
def cpu(tid):
    a = [C.c_uint64() for _ in range(4)]; h = k.OpenThread(0x1FFFFF, False, tid); k.GetThreadTimes(C.c_void_p(h), *[C.byref(x) for x in a]); k.CloseHandle(h); return (a[2].value + a[3].value) / 1e7
def answers(ws): r = C.c_size_t(); return [bool(u.SendMessageTimeoutW(h, 0, 0, 0, 2, 3000, C.byref(r))) for h, _, _ in ws]
for i in range(n):
    name = f"{copy}_{tag}_{i}"; sc = S / "scr_close"; shutil.rmtree(sc, ignore_errors=True); (sc / "ap").mkdir(parents=True); (sc / "t").mkdir(); lg = S / "catch" / f"close3_{name}.log"; cfg = sc / "ap/c.cfg"
    env = dict(os.environ, APPDATA=str(sc / "ap"), LOCALAPPDATA=str(sc / "ap"), TEMP=str(sc / "t"), TMP=str(sc / "t"), CARTALITH_CONFIG_PATH=str(cfg), EXITC_LOG=str(lg), CARTALITH_TRACE="info", RAYON_NUM_THREADS="3")
    if nowel: cfg.write_text(os.environ["NOWELCOME_CFG"].replace("|", "\n"))
    me = f"exitc-close-{os.getpid()}"
    while True:
        try: LOCK.mkdir(); (LOCK / "owner").write_text(me); break
        except FileExistsError: time.sleep(0.2)
    note = ""
    try:
        with open(sc / "log.txt", "wb") as f:
            p = subprocess.Popen([EXE, "--path", str(S / copy / "godot-project"), "--resolution", "1600x900"], stdout=f, stderr=subprocess.STDOUT, env=env); t = time.time(); w = []
            up = lambda: "/Worlds\"" in (sc / "log.txt").read_text("utf-8", "replace")
            while not w and time.time() - t < 120: time.sleep(0.25); w = wins(p.pid)
            if when == "welcome":
                while not up() and time.time() - t < 120: time.sleep(0.25)
                time.sleep(2)
            else: time.sleep(float(when) + i * 0.13)
            w = wins(p.pid); pre = f"before the close: hung={[bool(u.IsHungAppWindow(h)) for h, *_ in w]}"; wel = up(); posted = [bool(u.PostMessageW(h, 0x10, 0, 0)) for h, _, _ in w]; t = time.time()
            try: rc = hex(p.wait(60) & 0xffffffff); note = f"ended after {time.time() - t:.1f}s"
            except subprocess.TimeoutExpired:
                w2 = wins(p.pid); note = f"NOT ENDED after 60 s; same window={[h for h, *_ in w] == [h for h, *_ in w2]} answers messages={answers(w2)} hung={[bool(u.IsHungAppWindow(h)) for h, *_ in w2]} welcome now={up()}"
                (S / "catch" / f"stacks_{name}.txt").write_text(stacks(p.pid, w2[0][2] if w2 else 0), encoding="utf-8")
                c0 = cpu(w2[0][2]); time.sleep(10); note += f"; main thread used {cpu(w2[0][2]) - c0:.2f} s CPU in the next 10 s"
                for h, *_ in w2: u.PostMessageW(h, 0x10, 0, 0)
                try: rc = hex(p.wait(15) & 0xffffffff); note += "; a second close ended it"
                except subprocess.TimeoutExpired:
                  note += "; a second close did nothing"
                  for h, *_ in w2: u.PostMessageW(h, 0x100, 0x1B, 0x00010001); time.sleep(0.2); u.PostMessageW(h, 0x101, 0x1B, 0xC0010001 - (1 << 32)); time.sleep(3); u.PostMessageW(h, 0x10, 0, 0)
                  try: rc = hex(p.wait(30) & 0xffffffff); note += "; Escape (closes the welcome screen) and a third close ended it"
                  except subprocess.TimeoutExpired: note += "; Escape and a third close did nothing"; subprocess.run(["taskkill", "/PID", str(p.pid), "/T", "/F"], capture_output=True); p.wait(); rc = "stopped"
    finally:
        if (LOCK / "owner").read_text() == me: (LOCK / "owner").unlink(); LOCK.rmdir()
    c = lg.read_text(errors="replace") if lg.exists() else ""; print("CLOSE3", name, "when=" + when, "welcome off" if nowel else f"welcome up at close={wel}", f"windows={len(w)} posted={posted}", pre, rc, note, re.findall(r"name='.*?'", c)[:1], flush=True); shutil.copy(sc / "log.txt", S / "close_last.txt"); time.sleep(2)
