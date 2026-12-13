"""A throw-away prototype of the proposed belt synthesiser (MOUNTAIN_BELT_REALISM_STUDY.md section 7), in km, on
the same arc as ablation A, so the proposal's bars can be shown reachable before any Rust is written. Not a port
and not the engine's noise: numpy value noise. Every number below names the measurement or source it is set from
(section 3 of the study). The front is the arc; +d runs into the belt (toward the arc's centre, north)."""
import sys, os, math, numpy as np
from scipy import ndimage as ndi
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dem
from PIL import Image

def noise(x, y, seed, oct=5, lac=2.0):
    rng = np.random.default_rng(seed); out = np.zeros_like(x); amp = 0.5; tot = 0
    for o in range(oct):
        g = rng.random((96, 96))
        out += amp * ndi.map_coordinates(g, [(y * lac ** o) % 96, (x * lac ** o) % 96], order=3, mode="grid-wrap"); tot += amp; amp *= 0.5
    return out / tot - 0.5

def belt(preset, seed=5):
    res = 800 / 2048; W, H = 2048, 1311
    yy, xx = np.mgrid[0:H, 0:W].astype(float)
    xk, yk = xx * res, yy * res
    R = 1700.0; cx, cy = 400.0, -R + 360.0          # arc centre (km); the front crosses the window ~360 km down
    rr = np.hypot(xk - cx, yk - cy)
    d = R - rr                                       # km into the belt (north), negative = foreland
    s = R * np.arctan2(xk - cx, yk - cy)             # km along strike
    P = preset
    # front wanders: salients and recesses of +-15 km over ~250 km (Zagros' Fars/Dezful, the Pennsylvania salient)
    d = d + 15 * noise(s / 250.0, 0 * s + 3.3, seed + 1, oct=2) * 2
    rng = np.random.default_rng(seed)
    h = 250 + 120 * noise(xk / 120, yk / 120, seed + 2)                                    # foreland plain
    h += -P["basin_m"] * np.exp(-((d + 35) / 30) ** 2)                                    # foreland basin
    ramp = np.clip(d / P["fold_km"], 0, 1); ramp = ramp * ramp * (3 - 2 * ramp)
    h += P["front_m"] * ramp                                                             # wedge taper
    core_c = P["fold_km"] + P["core_km"] / 2
    h += P["core_m"] * np.exp(-((d - core_c) / (P["core_km"] / 2)) ** 2)                 # core range
    if P["plateau_m"]:
        pl = np.clip((d - core_c) / 40, 0, 1); h += P["plateau_m"] * pl * pl * (3 - 2 * pl) # plateau behind
    # fold trains: d_i every lambda, each cut into doubly-plunging periclines, en-echelon
    lam = P["lambda_km"]; folds = np.zeros_like(h)
    n = int(P["fold_km"] / lam)
    for i in range(n):
        di = (i + 0.6) * lam
        wander = 0.35 * lam * 2 * noise(s / 45.0, 0 * s + i * 7.1, seed + 30 + i, oct=3)
        s0 = -1500.0 + rng.uniform(0, 30)
        while s0 < 1500.0:
            L = float(np.exp(rng.normal(math.log(P["seg_med_km"]), 0.7)))
            off = rng.uniform(-0.35, 0.35) * lam
            amp = P["fold_m"] * (0.45 + 0.55 * i / max(n - 1, 1)) * rng.uniform(0.55, 1.0)
            u = (s - s0) / L
            inside = (u > 0) & (u < 1)
            if inside.any():
                env = np.where(inside, np.sin(np.pi * np.clip(u, 0, 1)) ** 0.8, 0)      # doubly plunging
                dd = d - (di + off) - wander
                wdt = np.where(dd < 0, 0.30 * lam, 0.42 * lam)                             # steeper forelimb
                folds = np.maximum(folds, amp * env * np.exp(-np.abs(dd / wdt) ** 1.6))
            s0 += L * rng.uniform(0.75, 1.05)                                            # overlap = en-echelon relay
    zone = np.clip(1 - np.abs(d - P["fold_km"] / 2) / (P["fold_km"] / 2 + 10), 0, 1) ** 0.5
    h += folds * zone
    # core dissection: ridged noise, stretched 1.6x along strike (low coherence, as measured in the Alps/Himalaya)
    cz = np.exp(-((d - core_c) / (P["core_km"] * 0.7)) ** 2) + (0.35 * (d > core_c) if P["plateau_m"] else 0)
    rid = (1 - 2 * np.abs(noise(s / (P["dissect_km"] * 1.6) + 0.37, d / P["dissect_km"] + 0.11, seed + 4, oct=4))) \
        + 0.5 * (1 - 2 * np.abs(noise(s / (P["dissect_km"] * 4) + 0.7, d / (P["dissect_km"] * 3) + 0.3, seed + 8, oct=3)))
    h += P["dissect_m"] * cz * rid
    # transverse drainage: outlets at Hovius spacing (half-width / 2.1); every third crosses the core (antecedent)
    half = P["fold_km"] + P["core_km"] / 2
    S = half / 2.1; k0 = -1500.0; j = 0
    cut = np.zeros_like(h)
    while k0 < 1500.0:
        sk = k0 + rng.uniform(-0.25, 0.25) * S
        reach = core_c + P["core_km"] if j % 3 == 0 else P["fold_km"] * rng.uniform(0.6, 1.0)
        wig = 9.0 * 2 * noise(d / 25.0, 0 * d + j * 1.7, seed + 60 + j, oct=2)
        ds = np.abs(s - sk - wig)
        depth = np.clip((h - 250) * 0.75, 0, None) * np.clip((reach - d) / 30, 0, 1) * (d > -5)
        cut = np.maximum(cut, depth * np.clip(1 - ds / 3.0, 0, 1) ** 1.5)
        k0 += S; j += 1
    h -= cut
    return h.astype(np.float32), res

PRESETS = {
    # Zagros-type: fold zone 120 km (measured fold-belt width 160 km at half relief; Zagros 230-300 km wide),
    # lambda 12 km (Mouthereau et al. 2007: 15.8 +- 5.3; measured crest spacing 10 km), periclines median 25 km
    # (Ramsey et al. 2008: segments 20-40 km), plateau 1 600 m (the Iranian plateau behind the Fars arc).
    "zagros_type": dict(fold_km=120, core_km=50, lambda_km=12, seg_med_km=30, fold_m=1300, front_m=900, core_m=1400,
                        plateau_m=1100, basin_m=150, dissect_km=7, dissect_m=700),
    # Himalaya-type: narrow fold zone (Siwaliks 10-25 km) + wide dissected core, Tibet-like plateau 4 500 m.
    "himalaya_type": dict(fold_km=45, core_km=110, lambda_km=9, seg_med_km=30, fold_m=600, front_m=1200, core_m=3200,
                          plateau_m=3300, basin_m=150, dissect_km=6, dissect_m=1800),
}

if __name__ == "__main__":
    out = sys.argv[1]
    for name, P in PRESETS.items():
        h, res = belt(P)
        np.save(os.path.join(out, f"proto_{name}.npy"), h)
        Image.fromarray(dem.render(h, res)).save(os.path.join(out, f"proto_{name}.png"))
        print(name, float(h.min()), float(h.max()))
