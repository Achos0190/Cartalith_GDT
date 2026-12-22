"""Compare two .ctl archives member by member (decompressed). usage: cmp.py a b [ignore-json-key,...]"""
import sys, zipfile, json, hashlib
def rd(p):
    z = zipfile.ZipFile(p); o = {}
    for i in z.infolist():
        try: o[i.filename] = z.read(i)
        except NotImplementedError: # Zstd without a codec: raw bytes (same writer, same level)
            z.fp.seek(i.header_offset); h = z.fp.read(30); n = int.from_bytes(h[26:28],'little') + int.from_bytes(h[28:30],'little')
            z.fp.seek(i.header_offset + 30 + n); o[i.filename] = z.fp.read(i.compress_size)
    return o
def walk(a, b, path=""):
    if type(a) != type(b): yield path, a, b; return
    if isinstance(a, dict):
        for k in sorted(set(a) | set(b)): yield from walk(a.get(k), b.get(k), path + "." + k)
    elif isinstance(a, list):
        if len(a) != len(b): yield path + "[len]", len(a), len(b); return
        for i, (x, y) in enumerate(zip(a, b)): yield from walk(x, y, f"{path}[{i}]")
    elif a != b: yield path, a, b
a, b = rd(sys.argv[1]), rd(sys.argv[2])
d = [n for n in sorted(set(a) | set(b)) if a.get(n) != b.get(n)]
print(sys.argv[1].split('/')[-1], "vs", sys.argv[2].split('/')[-1], ":", len(a), "members,", len(d), "differ", d)
for n in d:
    if n.endswith(".json") and n in a and n in b:
        for i, (p, x, y) in enumerate(walk(json.loads(a[n]), json.loads(b[n]))):
            if i > 7: print("     ..."); break
            print("    ", n, p, str(x)[:90], "->", str(y)[:90])
