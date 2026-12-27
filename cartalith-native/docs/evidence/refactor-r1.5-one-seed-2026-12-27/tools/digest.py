"""digest.py A.ctl ...: per archive the settlement count, the seed and grid it was made with, and one digest a stage (CRC-32 of the
decompressed members, so no field has to be decoded). Ids and timings are left out of the settlement and landmark digests and
given apart, because a second placement deals new ids on purpose."""
import json, sys, zipfile, zlib
ST = [("height", ["rasters/heightmap"]), ("climate", ["rasters/temperature", "rasters/rainfall"]),
      ("rivers", ["rasters/flow_discharge", "rasters/river_", "rasters/channel_", "rasters/strahler", "rasters/water_bodies"]),
      ("rock", ["rasters/rock_", "rasters/resistance", "rasters/age_field"]), ("borders", ["rasters/territory"])]
def crc(*parts):
    c = 0
    for p in parts: c = zlib.crc32(p if isinstance(p, bytes) else p.encode(), c)
    return "%08x" % c
def strip(v, drop):
    if isinstance(v, dict): return {k: strip(x, drop) for k, x in v.items() if k not in drop}
    return [strip(x, drop) for x in v] if isinstance(v, list) else v
for path in sys.argv[1:]:
    z = zipfile.ZipFile(path); inf = {i.filename: i.CRC for i in z.infolist()}
    j = lambda n: json.loads(z.read(n)) if n in inf else {}
    s = j("entities/settlements.json"); w = j("entities/ways.json"); m = j("entities/landmarks.json"); p = j("params.json")
    out = ["n=%d" % len(s.get("settlements", []))]
    for name, pre in ST:
        out.append(name + "=" + crc(*["%s%08x" % (n, c) for n, c in sorted(inf.items()) if any(n.startswith(q) for q in pre)]))
    out.append("towns=" + crc(json.dumps(strip(s.get("settlements", []), {"id"}), sort_keys=True)))
    out.append("ways=" + crc(json.dumps(strip(w, {"id", "from", "to", "next_id"}), sort_keys=True)))
    out.append("landmarks=" + crc(json.dumps(strip(m, {"seconds"}), sort_keys=True)))
    out.append("ids=" + crc(json.dumps([x["id"] for x in s.get("settlements", [])])))
    out.append("params=%08x" % inf.get("params.json", 0))
    print(path.replace("\\", "/").split("dumps/")[-1].ljust(24), " ".join(out))
