"""Earth's zonal-mean annual 2 m air temperature per 10-degree band, from NCEP/NCAR Reanalysis 1 (Kalnay et al. 1996),
long-term mean 1991-2020 (PSL derived product), on the T62 Gaussian grid (192 x 94). Output is earth_reference_bands.txt (R1) and earth_reference_bands_r2.txt (--r2).

Usage: python earth_reference.py <dir with the four .nc files> [rows_planet2k.txt]
Files (all https://downloads.psl.noaa.gov/Datasets/): ncep.reanalysis.derived/surface_gauss/air.2m.mon.ltm.nc,
ncep.reanalysis/surface_gauss/land.sfc.gauss.nc, ncep.reanalysis/surface_gauss/topo.sfc.gauss.nc.
Needs numpy and h5py (the files are netCDF4/HDF5). Band key = the band's edge nearer the equator, as bands.py: N10 = 10..20 N.
Every number comes from the files; nothing is typed in.
"""
import sys, re, collections
import numpy as np, h5py
d = sys.argv[1]
R2 = "--r2" in sys.argv                                  # second reading: NCEP-DOE Reanalysis 2, monthly means averaged over 1991-2020
args = [x for x in sys.argv[1:] if not x.startswith("--")]
a = h5py.File(f"{d}/g_air.2m.mon.ltm.nc"); lat = a['lat'][:].astype(float)
days = np.array([31, 28.25, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31])                   # month weights for the annual mean
if not R2:
    air = a['air'][:].astype(float); air[air < -1e30] = np.nan; air -= 273.15           # degK -> degC
    ann = np.nansum(air * days[:, None, None], 0) / days.sum()
    land = h5py.File(f"{d}/g_land.sfc.gauss.nc")['land'][0] > 0.5
else:
    import datetime
    m = h5py.File(f"{d}/r2/mon.nc"); t0 = datetime.datetime(1800, 1, 1)
    ym = [(t0 + datetime.timedelta(hours=float(x))) for x in m['time'][:]]
    idx = [i for i, t in enumerate(ym) if 1991 <= t.year <= 2020]; assert len(idx) == 360
    air = m['air'][idx, 0].astype(float); air[air < -1e30] = np.nan; air -= 273.15
    mon = np.array([ym[i].month for i in idx])
    ann = np.nansum(air * days[mon - 1][:, None, None], 0) / days[mon - 1].sum()
    from scipy.io import netcdf_file                       # the R2 land mask is classic netCDF3
    land = netcdf_file(f"{d}/r2/g_land.sfc.gauss.nc", mmap=False).variables['land'][0] > 0.5
topo = h5py.File(f"{d}/g_topo.sfc.gauss.nc")['hgt'][0].astype(float)   # R1's T62 orography in both readings (R2's topo file was not found)
# cell edges in latitude: midpoints between Gaussian centres, poles at +-90; weight = sin difference (area)
e = np.concatenate([[90.0], (lat[:-1] + lat[1:]) / 2, [-90.0]])
lo, hi = e[1:], e[:-1]
def band_mean(mask, a0, a1):
    """area-weighted mean over cells in mask, rows clipped to the latitude interval [a0, a1]; returns (mean, n_cells_equiv)"""
    num = den = n = 0.0
    for j in range(len(lat)):
        l0, l1 = max(lo[j], a0), min(hi[j], a1)
        if l1 <= l0: continue
        w = np.sin(np.radians(l1)) - np.sin(np.radians(l0))
        m = mask[j] & np.isfinite(ann[j])
        num += w * ann[j][m].sum(); den += w * m.sum(); n += m.sum() * (l1 - l0) / (hi[j] - lo[j])
    return (num / den if den else None), n
sets = {'all': np.ones_like(land), 'land': land, 'low': land & (topo < 500), 'sea': ~land}
out = [("# Earth zonal means from NCEP-DOE Reanalysis 2 (monthly means averaged 1991-2020; R1 orography)" if R2 else "# Earth zonal means from NCEP/NCAR Reanalysis 1, long-term mean 1991-2020") + ", 2 m air temperature, T62 Gaussian grid",
       "# columns: band, all-surface, all land, land below 500 m (NCEP model orography), sea; (n) = grid cells of 192x94 in the band",
       f"{'band':5} {'all':>8} {'land':>8} {'land<500m':>12} {'sea':>8}"]
E = {}
for h in "NS":
    for l in range(0, 90, 10):
        a0, a1 = (l, l + 10) if h == "N" else (-l - 10, -l)
        r = {k: band_mean(m, a0, a1) for k, m in sets.items()}
        E[f"{h}{l}"] = {k: v[0] for k, v in r.items()}; E[f"{h}{l}"]['n'] = r['low'][1]
        f = lambda t: "     -" if t[0] is None else f"{t[0]:6.1f}"
        out.append(f"{h}{l:<4} {f(r['all']):>8} {f(r['land']):>8} {f(r['low']):>8}({r['low'][1]:3.0f}) {f(r['sea']):>8}")
g = {k: band_mean(m, -90, 90)[0] for k, m in sets.items()}
out.append(f"global: all {g['all']:.2f}  land {g['land']:.2f}  land<500m {g['low']:.2f}  sea {g['sea']:.2f}")
if len(args) > 1:                                   # re-score the planet's bands (bands.py parsing, same band keys)
    rows = collections.defaultdict(dict); glob = collections.defaultdict(dict)
    for line in open(args[1], encoding='utf-8', errors='replace'):
        m = re.search(r"BAND seed (\d+) arm (\S+): global (-?[\d.]+) land (-?[\d.]+) sea (-?[\d.]+) \| (.*)", line)
        if not m: continue
        s, ar = int(m[1]), m[2]; glob[ar][s] = tuple(float(x) for x in m.groups()[2:5])
        for b in m[6].split(", "):
            p = b.split(" "); rows[ar].setdefault(p[0], {})[s] = float(p[1]) if p[1] != '-' else None
    for ref in ('low', 'land', 'all'):
        out += ["", f"## planet (five-seed mean of land below 500 m) minus Earth '{ref}' column; * = beyond +-3 C; arms il, ii, off"]
        out.append(f"{'band':5} {'Earth':>6} " + " ".join(f"{x:>14}" for x in ('off', 'ii', 'il')))
        miss = collections.Counter()
        for k in E:
            ev = E[k][ref]
            cells = []
            for ar in ('off', 'ii', 'il'):
                v = [x for x in rows[ar].get(k, {}).values() if x is not None]
                if not v or ev is None: cells.append(f"{'-':>14}"); continue
                t = sum(v) / len(v); dd = t - ev
                cells.append(f"{t:6.1f}({dd:+5.1f}){'*' if abs(dd) > 3 else ' '}")
            out.append(f"{k:5} {'-' if ev is None else format(ev, '6.1f'):>6} " + " ".join(cells))
    out.append("")
    for ar in ('off', 'ii', 'il'):
        v = list(glob[ar].values()); n = len(v)
        out.append(f"planet {ar:3}: global {sum(x[0] for x in v)/n:5.2f} land {sum(x[1] for x in v)/n:5.2f} sea {sum(x[2] for x in v)/n:5.2f}")
print("\n".join(out))
