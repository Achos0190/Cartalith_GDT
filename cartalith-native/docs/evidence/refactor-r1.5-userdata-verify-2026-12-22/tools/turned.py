"""Compares two archives over a turn: every position in `a` moved by `off` columns must be the one in `b`; nothing else may differ.
usage: turned.py a.ctl b.ctl off"""
import zipfile, json, sys, zstandard
W, H = 256, 128
def rd(p):
    z = zipfile.ZipFile(p); o = {}
    for i in z.infolist():
        z.fp.seek(i.header_offset); h = z.fp.read(30); n = int.from_bytes(h[26:28], 'little') + int.from_bytes(h[28:30], 'little')
        if i.compress_type == 93:
            z.fp.seek(i.header_offset + 30 + n); o[i.filename] = zstandard.ZstdDecompressor().decompress(z.fp.read(i.compress_size), max_output_size=i.file_size)
        else: o[i.filename] = z.read(i)
    return o
A, B, off = rd(sys.argv[1]), rd(sys.argv[2]), int(sys.argv[3])
j = lambda m, n: json.loads(m[n]) if n in m else None
x = lambda v: (v - off) % W
bad = 0
def say(what, want, got):
    global bad
    ok = json.dumps(want, sort_keys=True) == json.dumps(got, sort_keys=True)
    bad += not ok
    print("  OK " if ok else "  DIFFERS", what, "" if ok else f"\n     want {json.dumps(want)[:300]}\n     got  {json.dumps(got)[:300]}")
r = lambda v: round(v, 6)
def pts(l): return [[r(x(p[0])), r(p[1])] for p in l]
raw = lambda l: [[r(p[0]), r(p[1])] for p in l]
def grid(b): return bytes(b[y * W + (c + off) % W] for y in range(H) for c in range(W))
for n in ("rasters/rock_top.u8", "rasters/boundary_mask.u8", "rasters/forced_lakes.u8"):
    if n in A: say(n + " (ground)", 0, sum(p != q for p, q in zip(grid(A[n]), B.get(n, b""))) if len(B.get(n, b"")) == W * H else "missing")
L, M = j(A, "annotations/labels.json"), j(B, "annotations/labels.json")
say("labels", [[r(x(l["x"])), l["y"], l["name"]] for l in L["labels"]], [[r(l["x"]), l["y"], l["name"]] for l in M["labels"]])
say("label edits", [[r(x(l["label"]["x"])), l["label"]["y"]] for l in L["auto_overrides"]], [[r(l["label"]["x"]), l["label"]["y"]] for l in M["auto_overrides"]])
print("     keys", [l["key"] for l in L["auto_overrides"]], [l["key"] for l in M["auto_overrides"]])
for n, k in (("annotations/icons.json", "icons"), ("annotations/pois.json", "pois")):
    say(k, [dict(i, x=r(x(i["x"]))) for i in j(A, n)[k]], [dict(i, x=r(i["x"])) for i in j(B, n)[k]])
say("region", j(A, "annotations/regions.json"), j(B, "annotations/regions.json")) if off == 0 else print("     region", j(A, "annotations/regions.json"), j(B, "annotations/regions.json"))
wa, wb = j(A, "entities/ways.json"), j(B, "entities/ways.json")
for k in ("manual", "routes"):
    say(k, [pts(w["points"]) for w in wa[k]], [raw(w["points"]) for w in (wb or {}).get(k, [])])
    print("     breaks", [w["breaks"] for w in wa[k]], [w["breaks"] for w in (wb or {}).get(k, [])])
say("journeys", [pts(q["route"]["points"]) for q in j(A, "entities/journeys.json")["journeys"]], [raw(q["route"]["points"]) for q in j(B, "entities/journeys.json")["journeys"]])
say("conflicts", [[pts(c["points"]), pts([c["anchor"]["at"]])] for c in j(A, "entities/conflicts.json")["conflicts"]], [[raw(c["points"]), raw([c["anchor"]["at"]])] for c in (j(B, "entities/conflicts.json") or {"conflicts": []})["conflicts"]])
ta, tb = j(A, "entities/town_layouts.json"), j(B, "entities/town_layouts.json")
say("frozen town cell", [[x(t["recipe"]["cell"][0]), t["recipe"]["cell"][1]] for t in ta["towns"]], [t["recipe"]["cell"] for t in tb["towns"]])
say("frozen town, the rest", [dict(t, recipe=0, anchors=0) for t in ta["towns"]], [dict(t, recipe=0, anchors=0) for t in tb["towns"]])
pa, pb = j(A, "drafts/paint.json"), j(B, "drafts/paint.json")
cells = lambda l: list(zip(l[::2], l[1::2]))
for k in ("biome", "terrain", "splat"):
    say("paint " + k, sorted([c // W * W + x(c % W), v] for c, v in cells(pa[k])), sorted([c, v] for c, v in cells(pb[k])))
sa, sb = j(A, "drafts/sculpt.json"), j(B, "drafts/sculpt.json")
say("sculpt draft", [pts(s["points"]) for s in sa["stamps"]], [raw(s["points"]) for s in sb["stamps"]])
print("     recorded commits", len(sa.get("baked", [])), [(o["op"], o.get("offset")) for o in sb.get("baked", [])])
ka, kb = j(A, "appearance_paint.json"), j(B, "appearance_paint.json")
print("     colour marks", [m["shape"]["points_km"] for m in ka["marks"]], [m["shape"]["points_km"] for m in kb["marks"]])
va, vb = j(A, "vault.json"), j(B, "vault.json")
say("vault links but labels, icons", [[l["entity_kind"], l["entity_id"]] for l in va["links"] if l["entity_kind"] not in ("label", "icon")], [[l["entity_kind"], l["entity_id"]] for l in vb["links"] if l["entity_kind"] not in ("label", "icon")])
say("map pictures, decisions, range", [va["snapshots"], va["timelines"], va["tl_start"], va["tl_end"]], [vb["snapshots"], vb["timelines"], vb["tl_start"], vb["tl_end"]])
la, lb = j(A, "entities/landmarks.json"), j(B, "entities/landmarks.json")
print("     landmark names", la.get("user_names"), lb.get("user_names"))
held = (sb.get("layer") or {}).get("documents")
S = held or {n: json.loads(B[n]) for n in B if n.endswith(".json")}
print("     settlement layer", "held" if held else "on the map")
ea, eb = j(A, "entities/settlements.json"), S.get("entities/settlements.json")
key = lambda l, f: sorted([s["id"], s["name"], f(s["x"]), s["y"], s["faction"], s["population"], s["kind"], json.dumps(s.get("extras"), sort_keys=True)] for s in l)
say("settlements", key(ea["settlements"], x), key(eb["settlements"], lambda v: v))
say("as generated", key(ea["generated"]["places"], x), key(eb["generated"]["places"], lambda v: v))
for n in ("entities/factions.json", "entities/religions.json", "entities/belief.json", "history/events.json"):
    say(n, j(A, n), S.get(n) if n in S else j(B, n))
runs = lambda l: sum(c for c in l[1::3])
print("     painted border cells", runs(ea.get("claim_paint", [])), runs(eb.get("claim_paint", [])), "next id", ea["next_id"], eb["next_id"])
ya, yb = j(A, "history/timeline.json"), S.get("history/timeline.json")
say("recorded years' towns", [key(y["settlements"], x) if "kind" in (y["settlements"] or [{}])[0] else [[s["id"], x(s["x"]), s["y"]] for s in y["settlements"]] for y in ya["years"]], [key(y["settlements"], lambda v: v) if "kind" in (y["settlements"] or [{}])[0] else [[s["id"], s["x"], s["y"]] for s in y["settlements"]] for y in yb["years"]])
say("recorded years' roads", [[w["id"], pts(w["points"])] for y in ya["years"] for w in y["ways"]], [[w["id"], raw(w["points"])] for y in yb["years"] for w in y["ways"]])
for n in A:
    if n.startswith("history/territory/") and n in B:
        a4 = [A[n][i:i + 4] for i in range(0, len(A[n]), 4)]; b4 = [B[n][i:i + 4] for i in range(0, len(B[n]), 4)]
        say(n, 0, sum(a4[y * W + (c + off) % W] != b4[y * W + c] for y in range(H) for c in range(W)))
print("DIFFERENCES", bad)
