"""A minimal Windows debugger: run a command, let it run at full speed, and when it dies of an access violation print the faulting thread's stack
with symbols. The process gets every exception itself (NOT_HANDLED), so its exit code is what it would have been. Usage: from dbg import run."""
import ctypes as C, ctypes.wintypes as W, subprocess, struct, time, os
k = C.WinDLL("kernel32", use_last_error=True); d = C.WinDLL("dbghelp", use_last_error=True); psapi = C.WinDLL("psapi")
k.OpenThread.restype = W.HANDLE; k.ReadProcessMemory.argtypes = [W.HANDLE, C.c_void_p, C.c_void_p, C.c_size_t, C.c_void_p]
k.GetFinalPathNameByHandleW.argtypes = [W.HANDLE, W.LPWSTR, W.DWORD, W.DWORD]; k.CloseHandle.argtypes = [W.HANDLE]
k.GetThreadContext.argtypes = [W.HANDLE, C.c_void_p]; k.ContinueDebugEvent.argtypes = [W.DWORD, W.DWORD, W.DWORD]
d.SymInitializeW.argtypes = [W.HANDLE, W.LPCWSTR, W.BOOL]; d.SymLoadModuleExW.argtypes = [W.HANDLE, W.HANDLE, W.LPCWSTR, W.LPCWSTR, C.c_uint64, W.DWORD, C.c_void_p, W.DWORD]; d.SymLoadModuleExW.restype = C.c_uint64
d.SymFromAddr.argtypes = [W.HANDLE, C.c_uint64, C.POINTER(C.c_uint64), C.c_void_p]; d.SymFunctionTableAccess64.restype = C.c_void_p; d.SymGetModuleBase64.restype = C.c_uint64
d.StackWalk64.argtypes = [W.DWORD, W.HANDLE, W.HANDLE, C.c_void_p, C.c_void_p, C.c_void_p, C.c_void_p, C.c_void_p, C.c_void_p]
def run(cmd, env, cwd, log, timeout):
    mods = {}; starts = {}; info = []; hp = None
    p = subprocess.Popen(cmd, stdout=log, stderr=subprocess.STDOUT, env=dict(env, _NO_DEBUG_HEAP="1"), cwd=cwd, creationflags=2)
    ev = C.create_string_buffer(256); end = time.time() + timeout; ini = False
    def name(h):
        b = C.create_unicode_buffer(600); k.GetFinalPathNameByHandleW(h, b, 600, 0); return b.value.replace("\\\\?\\", "")
    def sym(a):
        m = max((b for b in mods if b <= a), default=0); nm = os.path.basename(mods.get(m, "?"))
        buf = C.create_string_buffer(88 + 1200); struct.pack_into("<I", buf, 0, 88); struct.pack_into("<I", buf, 80, 1000); off = C.c_uint64()
        if d.SymFromAddr(hp, a, C.byref(off), buf): n = struct.unpack_from("<I", buf, 76)[0]; return f"{nm}!{buf.raw[84:84 + n].decode('utf-8', 'replace')}+0x{off.value:x}"
        return f"{nm}+0x{a - m:x}"
    while True:
        if not k.WaitForDebugEvent(ev, 500):
            if time.time() > end: subprocess.run(["taskkill", "/PID", str(p.pid), "/T", "/F"], capture_output=True); end = time.time() + 30
            continue
        code, pid, tid = struct.unpack_from("<III", ev, 0); st = 0x00010002
        if code == 3: f, hp, ht, base = struct.unpack_from("<QQQQ", ev, 16); mods[base] = name(f); starts[tid] = struct.unpack_from("<Q", ev, 16 + 48)[0]; k.CloseHandle(f)
        elif code == 2: starts[tid] = struct.unpack_from("<Q", ev, 16 + 16)[0]
        elif code == 6: f, base = struct.unpack_from("<QQ", ev, 16); mods[base] = name(f); k.CloseHandle(f)
        elif code == 1:
            ec = struct.unpack_from("<I", ev, 16)[0]; first = struct.unpack_from("<I", ev, 16 + 152)[0]; st = 0x80010001
            if ec == 0x80000003: st = 0x00010002
            elif ec in (0xC0000005, 0xC0000374, 0xC0000409, 0xC000001D) and len(info) < 3:
                addr = struct.unpack_from("<Q", ev, 32)[0]; av = struct.unpack_from("<QQ", ev, 48)
                if not ini: d.SymSetOptions(0x2 | 0x4 | 0x10); d.SymInitializeW(hp, None, False); ini = True
                for b, m in mods.items(): d.SymLoadModuleExW(hp, None, m, None, b, 0, None, 0)
                L = [f"exception 0x{ec:08x} first_chance={first} at {sym(addr)} {'read' if av[0] == 0 else 'write' if av[0] == 1 else 'exec'} of 0x{av[1]:x}; thread {tid} started at {sym(starts.get(tid, 0))}"]
                ht = k.OpenThread(0x1FFFFF, False, tid); raw = C.create_string_buffer(1232 + 16); al = (C.addressof(raw) + 15) & ~15; cx = (C.c_char * 1232).from_address(al)
                struct.pack_into("<I", cx, 0x30, 0x10000B); k.GetThreadContext(ht, al)
                rip, rsp, rbp = struct.unpack_from("<Q", cx, 0xF8)[0], struct.unpack_from("<Q", cx, 0x98)[0], struct.unpack_from("<Q", cx, 0xA0)[0]
                sf = C.create_string_buffer(264)
                for o, v in ((0, rip), (32, rbp), (48, rsp)): struct.pack_into("<QHxxI", sf, o, v, 0, 3)
                for _ in range(40):
                    if not d.StackWalk64(0x8664, hp, ht, sf, al, None, d.SymFunctionTableAccess64, d.SymGetModuleBase64, None): break
                    a = struct.unpack_from("<Q", sf, 0)[0]
                    if a == 0: break
                    L.append("    " + sym(a))
                mem = C.create_string_buffer(65536); got = C.c_size_t(); L.append("  return addresses found on the stack:")
                for size in (65536, 32768, 16384, 8192, 4096, 1024):
                    if k.ReadProcessMemory(hp, rsp, mem, size, C.byref(got)): break
                last = ""
                for i in range(0, got.value & ~7, 8):
                    q = struct.unpack_from("<Q", mem, i)[0]; m = max((b for b in mods if b <= q), default=0)
                    if m and 0x1000 < q - m < 0x10000000 and len(L) < 110:
                        five = C.create_string_buffer(8)
                        if k.ReadProcessMemory(hp, q - 7, five, 7, None) and (five.raw[2] == 0xE8 or 0xFF in five.raw[0:6]):
                            t = sym(q)
                            if t.split("+")[0] != last: L.append("      " + t); last = t.split("+")[0]
                k.CloseHandle(ht); info.append("\n".join(L))
        elif code == 5: rc = struct.unpack_from("<I", ev, 16)[0]; k.ContinueDebugEvent(pid, tid, 0x00010002); break
        k.ContinueDebugEvent(pid, tid, st)
    p.wait(); return rc, info
if __name__ == "__main__":
    import tempfile
    with open(os.path.join(tempfile.gettempdir(), "dbgself.txt"), "wb") as f:
        print(run(["python", "-c", "import ctypes; ctypes.string_at(8)"], os.environ, None, f, 30))
