"""Where CB-8's changes far from the belts come from (README section 5): the switch-on arm with CB-8 against the base
build's, on cells more than 20 km from a drawn zone. Prints both sea levels, the signed change on far land and far sea,
how many far cells moved over 20 m and how many of them lie on a river, the late flow there against all far land, and
their distance from a zone.

    py -3.11 -I far.py <cb8 fields> <base fields> <world>_s<seed>

Reads `mrb_belts` dumps (`<stem>_c0.height.f32`, `.json`, `.zone.u8`, `.river.u8`, `.flow.f32`). Nothing here is
engine code.
"""
import json, os, sys
import numpy as np
from scipy import ndimage as ndi
on, off, w = sys.argv[1], sys.argv[2], sys.argv[3]
gw, gh, c = 2048, 1311, float(w.split("region")[1].split("_")[0]) / 2048
def m(d):
    j = json.load(open(f"{d}/{w}_c0.json")); h = np.fromfile(f"{d}/{w}_c0.height.f32", "<f4").astype(float)
    return ((h - j["sea"]) * j["mpu"]).reshape(gh, gw), j
a, ja = m(on); b, jb = m(off)
z = np.fromfile(f"{on}/{w}_c0.zone.u8", np.uint8).reshape(gh, gw)
far = ndi.distance_transform_edt(z == 0) * c > 20
d = (a - b)[far]; land = (b[far] > 0)
print(w, "sea", ja["sea"], jb["sea"], "mpu", round(ja["mpu"], 1), round(jb["mpu"], 1))
print(" far land: signed p10/p50/p90", [round(float(v), 2) for v in np.percentile(d[land], (10, 50, 90))], "| far sea:", [round(float(v), 2) for v in np.percentile(d[~land], (10, 50, 90))])
riv_on = os.path.exists(f"{on}/{w}_c0.river.u8")
if riv_on:
    r1 = np.fromfile(f"{on}/{w}_c0.river.u8", np.uint8).reshape(gh, gw) > 0; r0 = np.fromfile(f"{off}/{w}_c0.river.u8", np.uint8).reshape(gh, gw) > 0
    big = far & (np.abs(a - b) > 20)
    print(" far cells moved >20 m:", int(big.sum()), "of which on a river (either build):", int((big & (r1 | r0)).sum()))
fl = np.fromfile(f"{off}/{w}_c0.flow.f32", "<f4").reshape(gh, gw)
big = far & (np.abs(a - b) > 20)
landfar = far & (b > 0)
print(" far moved >20 m: on land", round(float((big & (b > 0)).sum() / max(big.sum(), 1)), 3), "| flow p50 there", float(np.median(fl[big])), "vs far land p50", float(np.median(fl[landfar])), "p90", float(np.percentile(fl[landfar], 90)))
dist = ndi.distance_transform_edt(z == 0) * c
print(" their distance from a zone, km p10/p50/p90", [round(float(v)) for v in np.percentile(dist[big], (10, 50, 90))])
