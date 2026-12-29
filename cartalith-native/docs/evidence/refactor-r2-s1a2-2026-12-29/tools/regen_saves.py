"""S1-a2: the saves of the `regenflow` cells against the reference's: may they differ in anything but RR-5's 34 gone settings?

python regen_saves.py <ref root> <run root>     (needs the `zstandard` package; not `-I`: it is a user package)
Every `.ctl` both roots hold: the same members in the same order with the same method; every member but `params.json` the same
stored bytes; `params.json` the same document in the same key order once the 34 names are taken out of the reference's, and none
of the 34 in the run's. Exit 1 on anything else, or when no save was compared."""
import json, pathlib, struct, sys, zipfile
import zstandard
# RR-5 took these out of the app: the names are read from the pair itself, and must be the same 34 in every save.
def members(p):
    z = zipfile.ZipFile(p); f = open(p, "rb"); out = []
    for i in z.infolist():
        f.seek(i.header_offset); n, e = struct.unpack("<HH", f.read(30)[26:30]); f.seek(n + e, 1)
        out.append((i.filename, i.compress_type, i.file_size, i.CRC, f.read(i.compress_size)))
    return out
def text(m): return (zstandard.ZstdDecompressor().decompressobj().decompress(m[4]) if m[1] == 93 else __import__("zlib").decompress(m[4], -15) if m[1] == 8 else m[4]).decode("utf-8")
def flat(d, pre=""):
    for k, v in d.items():
        if isinstance(v, dict) and v: yield from flat(v, pre + k + "/")
        else: yield pre + k, json.dumps(v)
ref, run = map(pathlib.Path, sys.argv[1:3]); n = bad = 0; gone = {}
for q in sorted(run.glob("frames/regenflow*/*/**/*.ctl")):
    p = ref / q.relative_to(run); a, b = members(p), members(q); n += 1; why = []
    if [m[:2] for m in a] != [m[:2] for m in b]: why.append("members, order or method")
    else:
        for x, y in zip(a, b):
            if x[2:] == y[2:]: continue
            if not x[0].endswith("params.json"): why.append(x[0]); continue
            fa, fb = list(flat(json.loads(text(x)))), list(flat(json.loads(text(y)))); kb = {k for k, _ in fb}
            g = tuple(k for k, _ in fa if k not in kb); gone[g] = gone.get(g, 0) + 1
            if [kv for kv in fa if kv[0] in kb] != fb: why.append("params.json beyond the gone keys")
    if why: bad += 1; print("DIFFERS", q.relative_to(run).as_posix(), why[:6])
for g, c in gone.items(): print("%d saves lack %d settings of the reference's: %s" % (c, len(g), ", ".join(k.split("/")[-1] for k in g)))
ok = n > 0 and not bad and len(gone) == 1 and all(len(g) == 34 for g in gone)
print("RESULT %d saves, %d differ in anything else, %s" % (n, bad, "PASS" if ok else "FAIL")); sys.exit(0 if ok else 1)
