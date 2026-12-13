"""Fetch Terrain Tiles (terrarium PNG, registry.opendata.aws/terrain-tiles) covering a lat/lon box at a zoom.
Usage: python -I fetch.py <dl_dir> <zoom> <lat_min> <lat_max> <lon_min> <lon_max>"""
import math, os, sys, urllib.request
dl, z = sys.argv[1], int(sys.argv[2])
la0, la1, lo0, lo1 = map(float, sys.argv[3:7])
n = 2 ** z
def tx(lon): return int((lon + 180) / 360 * n)
def ty(lat):
    r = math.radians(lat)
    return int((1 - math.log(math.tan(r) + 1 / math.cos(r)) / math.pi) / 2 * n)
xs = range(tx(lo0), tx(lo1) + 1)
ys = range(ty(la1), ty(la0) + 1)
os.makedirs(os.path.join(dl, str(z)), exist_ok=True)
got = 0
for x in xs:
    for y in ys:
        p = os.path.join(dl, str(z), f"{x % n}_{y}.png")
        if os.path.exists(p):
            continue
        url = f"https://s3.amazonaws.com/elevation-tiles-prod/terrarium/{z}/{x % n}/{y}.png"
        urllib.request.urlretrieve(url, p)
        got += 1
print(f"z{z}: {len(xs)}x{len(ys)} tiles, fetched {got}")
