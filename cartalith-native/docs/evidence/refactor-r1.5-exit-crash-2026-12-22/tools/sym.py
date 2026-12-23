"""Names the addresses of a catcher log. sym.py <log> : prints the CRASH block and, per LIVE thread, its stack addresses as symbols (DLL's own PDB; exports for system DLLs)."""
import ctypes as C, sys, re, struct, os, collections
d = C.WinDLL("dbghelp", use_last_error=True); H = C.c_void_p(0x1234)
d.SymLoadModuleExW.argtypes = [C.c_void_p, C.c_void_p, C.c_wchar_p, C.c_wchar_p, C.c_uint64, C.c_uint32, C.c_void_p, C.c_uint32]; d.SymLoadModuleExW.restype = C.c_uint64
d.SymFromAddr.argtypes = [C.c_void_p, C.c_uint64, C.POINTER(C.c_uint64), C.c_void_p]; d.SymInitializeW.argtypes = [C.c_void_p, C.c_wchar_p, C.c_int]
d.SymSetOptions(0x2 | 0x10); d.SymInitializeW(H, None, 0)
L = open(sys.argv[1], encoding="utf-8", errors="replace").read().splitlines(); mods = []; cache = {}
def sym(a):
    if a in cache: return cache[a]
    m = [x for x in mods if x[0] <= a < x[1]]
    if not m: return cache.setdefault(a, f"?{a:x}")
    b, e, p = m[-1]
    if not d.SymLoadModuleExW(H, None, p, None, b, e - b, None, 0) and C.get_last_error(): pass
    buf = C.create_string_buffer(88 + 1200); struct.pack_into("<I", buf, 0, 88); struct.pack_into("<I", buf, 80, 1000); off = C.c_uint64()
    s = f"{os.path.basename(p)}+0x{a - b:x}"
    if d.SymFromAddr(H, a, C.byref(off), buf): n = struct.unpack_from("<I", buf, 76)[0]; s = f"{os.path.basename(p)}!{buf.raw[84:84 + n].decode('utf-8', 'replace')}+0x{off.value:x}"
    return cache.setdefault(a, s)
for l in L:
    m = re.match(r"\d+ t\d+ LOAD ([0-9a-f]+) ([0-9a-f]+) (.*)", l)
    if m: mods.append((int(m[1], 16), int(m[2], 16), m[3]))
g = collections.OrderedDict()
for l in L:
    m = re.search(r"LIVE thread (\d+) '(.*?)' start=(\w+) ip=(\w+) addrs:(.*)", l)
    if m: g.setdefault((m[2], sym(int(m[3], 16)), sym(int(m[4], 16)), tuple(sym(int(x, 16)) for x in m[5].split()[:9])), []).append(m[1])
    elif re.search(r"CRASH|FRAME", l): print(re.sub(r"(?<==)([0-9a-f]{9,})|(?<= )([0-9a-f]{9,})", lambda q: sym(int(q[0], 16)), l))
    elif "RAWSTACK" in l: print("  on the stack:"); print("\n".join("    " + sym(int(x, 16)) for x in l.split("RAWSTACK")[1].split()[:30]))
    elif re.search(r"DEINIT|THREADS|PROCESS EXIT|UNLOAD.*(cartalith_godot|fennara)", l): print(l)
for (n, s, ip, st), t in g.items(): print(f"\n{len(t)} x thread '{n}' {t[:4]}\n  start {s}\n  ip    {ip}\n   " + "\n   ".join(st))
