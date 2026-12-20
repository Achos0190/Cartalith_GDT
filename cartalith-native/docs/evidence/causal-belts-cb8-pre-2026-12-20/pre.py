"""Early uplift (`pre`) on column 4 (Ruling LA (c), 2026-12-20): CB-6's thrust sheets (`sh=110+in=0.5+long=1`) and
CB-8's candidate erosion (`grow+K=2+D=0.5+keep=1`), with a share of the rise standing from the start, on every flank.
The runs themselves are `../causal-belts-cb6-sheets-2026-12-20/sheets.py run` (arm `<sheets>@pre=<share>`); this file
holds the checks and tables around them.

    python pre.py ident <stem>                     # `_draw_asym` at fl 0.5 against `folds._draw`; slopes at fl 0.35
    python pre.py tab <jsonl>...                   # every flank per pre value against column 4 (pre 0)
    python pre.py outlets <stem> <surface> <@erosion>...         # every read flank's kept outlets, count and spread
    python pre.py strokes <stem> <y0,y1,x0,x1> <arm>...           # the frames' ruled river strokes: plot or surface?
    python pre.py sheet <name> <stem> <y,x> <arm>...              # frames/<name>.jpg (cb8.py's sheet)
    python pre.py minout <jsonl>...                # flanks read and over 1.86 at a minimum outlet count of 3 to 8
    python pre.py spreadtab <outlets jsonl>...     # the same at a minimum spread of the outlets along the front

Must never: move CB-R2's reader or its limit (1.86, Ruling KX); choose `pre` per flank; be read as engine code.
"""
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "causal-belts-cb6-sheets-2026-12-20"))
import sheets  # noqa: E402  (puts every earlier folder on the path)

cb8, hk, folds = sheets.cb8, sheets.hk, sheets.folds
SHEETS = "sh=110+in=0.5+long=1"          # column 4's sheets (the sheets round's main design)
LIMIT = 1.86                             # CB-R2 (Ruling KX)
CHANNEL_M = 0.5   # `strokes`: a river cell sits in a channel when both neighbours across its step stand this much higher
                  # (judgement: well over the drain's 1 cm steps and the frame's fill grade, well under any valley read)


def ident(stem, surface="new+wide+wob=15+stiff=40"):
    """The switch-off identity of `fl` and what it does. At fl 0.5 `_draw_asym` must equal `folds._draw` to rounding (max
    |difference| printed, asserted under 1 mm); absent, `folds._draw` itself runs. At fl 0.35 each crest keeps its height
    (the field's maximum is printed: it moves by under a metre where lenses overlap) and the forelimb is the steeper: the
    median slope falling toward the front over the median slope rising toward it on the sheet ground (about
    0.65 / 0.35 = 1.86 for a pure lens; 1 when symmetric), printed, not asserted."""
    w, _, _ = cb8.load(stem, surface)
    g = hk.geometry(w, w.S3)
    share = cb8.shares(w, g)
    on = sheets.ground(w, g, share, sheets.parse(SHEETS))
    roll = int(surface.partition("_")[2] or 0)
    ux, uy = sheets.front_dir(w)
    res = {}
    for fl in (None, 0.5, 0.35, 0.25):
        sh, n, _ = sheets.sheet_field(w, g, on, folds.SHEET_K, roll, True, fl)
        gy, gx = np.gradient(sh, w.c)
        d = (gx * ux + gy * uy)[on & (sh > 1.0)]          # m/km along the front direction
        res[fl] = (sh, n, float(np.median(-d[d < 0])) if (d < 0).any() else None, float(np.median(d[d > 0])) if (d > 0).any() else None)
    base = res[None][0]
    out = dict(world=stem.replace("_c0+nf", ""), surface=surface, sheet_cells=int(on.sum()), sheets=res[None][1],
               fl05_max_abs_m=float(np.abs(res[0.5][0] - base).max()), max_m={str(k): round(float(v[0].max()), 2) for k, v in res.items()},
               fore_over_back={str(k): (round(v[2] / v[3], 2) if v[2] and v[3] else None) for k, v in res.items()})
    assert out["fl05_max_abs_m"] < 1e-3, out
    print(json.dumps(out), flush=True)


def tab(*files):
    """Every flank of every line, column 4 (pre 0, the sheets round's `results/main.jsonl`) against each pre value, and per
    pre value: bare and folded flanks over 1.86 / read, flanks that pass at pre 0 and fail (regressions), fail and pass
    (fixes), and readings lost or gained (under 3 transverse outlets); coherence on the fold ground and on the sheet
    ground; B13a; B13b; `stuck`. Only the lines the files given hold are tabled (with their column 4), so a file of the
    tuning worlds alone gives the tuning table."""
    sh = os.path.join(HERE, "..", "causal-belts-cb6-sheets-2026-12-20", "results", "main.jsonl")
    rows = [json.loads(l) for f in (sh,) + files for l in open(f) if l.startswith("{")]
    rows = [r for r in rows if r["sheets"].startswith(SHEETS)]
    pre = lambda r: float(dict(p.partition("=")[::2] for p in r["erosion"].split("@")[1].split("+")[1:]).get("pre", 0))  # noqa: E731
    fl = lambda r: r["sheets"].replace(SHEETS, "").lstrip("+") or "-"  # noqa: E731
    by = {}
    for r in rows:
        by.setdefault((r["world"], r["surface"]), {})[(fl(r), pre(r))] = r
    arms = sorted({k for v in by.values() for k in v})
    fmt = lambda v: "-" if v is None or v[1] is None else f"{v[1]}{'*' if v[1] > LIMIT else ''} ({v[0]})"  # noqa: E731
    print("| world | surface | flank | " + " | ".join(f"fl {a} pre {p}" for a, p in arms) + " |")
    print("|---|---|---|" + "---|" * len(arms))
    stats = {a: dict(bare=[0, 0], folded=[0, 0], fix=[], reg=[], lost=[], gained=[]) for a in arms}
    by = {k: v for k, v in by.items() if ("-", 0.0) in v and len(v) > 1}   # only lines run here, each with its column 4
    for (wd, sf), v in sorted(by.items()):
        base = v[("-", 0.0)]
        keys = sorted({k for r in v.values() for k in r["hk"]})
        for k in keys:
            kind = "b" if base["folded"].get(k, 0) < 0.5 else "f"
            cells = [fmt(v[a]["hk"].get(k)) if a in v else "" for a in arms]
            if all(c in ("-", "") for c in cells):
                continue
            print(f"| {wd} | {sf} | {k}{kind} | " + " | ".join(cells) + " |")
            b0 = base["hk"].get(k, [0, None])[1]
            for a in arms:
                if a not in v:
                    continue
                x = v[a]["hk"].get(k, [0, None])[1]
                tag = f"{wd} {sf.replace('new+wide+wob=15+stiff=40', 'folds')} {k}{kind}"
                if x is not None:
                    stats[a]["bare" if kind == "b" else "folded"][0] += x > LIMIT
                    stats[a]["bare" if kind == "b" else "folded"][1] += 1
                if b0 is not None and x is not None and b0 <= LIMIT < x:
                    stats[a]["reg"].append(f"{tag} {b0}->{x}")
                if b0 is not None and x is not None and x <= LIMIT < b0:
                    stats[a]["fix"].append(f"{tag} {b0}->{x}")
                if b0 is not None and x is None:
                    stats[a]["lost"].append(f"{tag} {b0}")
                if b0 is None and x is not None:
                    stats[a]["gained"].append(f"{tag} {x}")
    print()
    span = lambda x: isinstance(x, float) and 0.18 <= x <= 0.60  # noqa: E731  (B1's real span, study section 11.5)
    print("| arm | lines | bare over / read | folded over / read | coherence in 0.18-0.60 (fold ground; on the sheets) | fixed | regressed | reading lost | reading gained |")
    print("|---|---|---|---|---|---|---|---|---|")
    for a in arms:
        s_ = stats[a]
        n = sum(a in v for v in by.values())
        co = [v[a].get("coh") for v in by.values() if a in v]
        cs = [v[a].get("coh_sheets") for v in by.values() if a in v and isinstance(v[a].get("coh_sheets"), float)]
        coh = f"{sum(map(span, co))} / {sum(isinstance(x, float) for x in co)}; {sum(map(span, cs))} / {len(cs)}"
        print(f"| fl {a[0]} pre {a[1]} | {n} | {s_['bare'][0]} / {s_['bare'][1]} | {s_['folded'][0]} / {s_['folded'][1]} | {coh} | "
              f"{'; '.join(s_['fix']) or '-'} | {'; '.join(s_['reg']) or '-'} | {'; '.join(s_['lost']) or '-'} | {'; '.join(s_['gained']) or '-'} |")
    print()
    print("| world | surface | " + " | ".join(f"fl {a} pre {p}: coh / coh_sheets / B13a / B13b / stuck" for a, p in arms) + " |")
    print("|---|---|" + "---|" * len(arms))
    for (wd, sf), v in sorted(by.items()):
        cell = lambda r: f"{r.get('coh')} / {r.get('coh_sheets')} / {r.get('b13a')} / {r.get('b13b')} / {r.get('stuck')}"  # noqa: E731
        print(f"| {wd} | {sf} | " + " | ".join(cell(v[a]) if a in v else "" for a in arms) + " |")


def outlets(stem, surface, *erosions):
    """`hk.world_flanks` for every flank with a reading, on saved surfaces `f6_<stem>_<surface>@<erosion>` (`<erosion>` may
    name the sheets too, `+sh=...@...`), with what the owner's open point on a minimum outlet count or spread would need:
    the merged transverse outlets (as `hov.hovius` keeps them), their places along the divide (km), the flank's own length
    along it at the front, and the spread (the outlets' span over that length). One JSON line per flank. Reads only; the
    ratio is `hk`'s, unchanged (each line carries both, and they must agree)."""
    w, _, _ = cb8.load(stem, surface)
    g = hk.geometry(w, w.S3)
    for erosion in erosions:
        _outlets(w, g, stem, surface, erosion)


def _outlets(w, g, stem, surface, erosion):
    """`outlets` on one saved surface."""
    from fast import p2
    from scipy import ndimage as ndi
    h = np.load(f"{cb8.sd.OUT}/f6_{stem}_{surface}{erosion}.npz")["S"].astype(float)
    ref = hk.world_flanks(w, g, h)
    hov = hk.hov
    belt = (w.E > hk.flank.p1.E_TOE_M) & (w.S3 >= 0)
    rec, _ = p2.d8(h, h < 0, w.wrap, w.c ** 2)
    gw = h.shape[1]
    out_cell, ex = hov.exits(belt, rec)
    at = np.full(h.size, -1)
    at[g["cy"] * gw + g["cx"]] = np.arange(len(g["cy"]))
    on = (ex >= 0) & (at >= 0)
    j = at[on]
    reach_rel = ndi.minimum(np.abs(g["rel"][j]), ex[on], out_cell)
    area = ndi.sum(np.ones(on.sum()), ex[on], out_cell) * w.c ** 2
    jo = at[out_cell]
    ok = jo >= 0
    ok[ok] = ~np.isnan(g["wfd"][jo[ok]])
    ok[ok] &= np.abs(g["rel"][jo[ok]]) >= hk.AT_FRONT * g["wfd"][jo[ok]]
    key = np.array([f"{g['m'][q]}{'+' if g['rel'][q] > 0 else '-'}" if q >= 0 else "" for q in jo])
    gkey = np.array([f"{m}{'+' if r > 0 else '-'}" for m, r in zip(g["m"], g["rel"])])
    for k in sorted(k for k, v in ref.items() if v[1] is not None):
        i = np.flatnonzero(ok & (key == k))
        i = i[np.argsort(-area[i])]
        wfd = g["wfd"][jo[i]]
        xy = np.stack([(out_cell[i] % gw) * w.c, (out_cell[i] // gw) * w.c], 1)
        reach = reach_rel[i] <= hov.REACH * wfd
        keep = []
        for q in np.flatnonzero(reach):
            if not keep or np.hypot(*(xy[keep] - xy[q]).T).min() > hk.flank.GAP_KM:
                keep.append(q)
        hv, n = hov.hovius(xy, wfd, g["s"][jo[i]], reach)
        assert [n, hv] == ref[k][:2], (k, n, hv, ref[k])
        along = sorted(round(float(g["s"][jo[i]][q])) for q in keep)
        own = (gkey == k) & ~np.isnan(g["wfd"]) & (np.abs(g["rel"]) >= hk.AT_FRONT * np.nan_to_num(g["wfd"]))
        lo, hi = (float(g["s"][own].min()), float(g["s"][own].max())) if own.any() else (None, None)
        print(json.dumps(dict(world=stem.replace("_c0+nf", ""), surface=surface, erosion=erosion, flank=k, ratio=hv, n=n,
                              folded=round(float(np.isin(w.zone[g["cy"], g["cx"]], cb8.read.BUILT)[(gkey == k) & ~np.isnan(g["wfd"])].mean()), 2),
                              along_km=along, front_km=[round(lo), round(hi)] if lo is not None else None,
                              spread=round((along[-1] - along[0]) / (hi - lo), 2) if lo is not None and len(along) > 1 and hi > lo else None,
                              half_km=round(float(np.median(wfd[keep]))) if keep else None,
                              transverse=int(reach.sum()), at_front=len(i))), flush=True)


def strokes(stem, win, *arms):
    """Are the straight ruled river strokes of the frames in the surface or in the plot? On the frame's own window, the
    frame's own rivers (`panel`: `graded_fill` at 0.02 m/km with no noise, then D8, 60 km2 and up): a river cell is ruled
    where it and its next 7 receivers step the same way (8 cells, 12.5 km at 3 200 km). Each ruled cell is then put down
    to the plot (the frame's fill raised it), to flat ground in the surface (its own drop to that receiver under 5 cm:
    the drain's 1 cm steps or a fill), or to relief. Then, across the flow, whether the surface holds the stroke: a ruled
    cell is in a channel where both its neighbours across the step stand at least `CHANNEL_M` above it, and on a plane
    where they do not (D8's answer to ground with no valley there: the stroke is the router's, not the surface's). Also
    whether it lies on the belt (`E` over 10 m). One line per arm."""
    import frames
    y0, y1, x0, x1 = (int(v) for v in win.split(","))
    _m = frames._m
    for arm in arms:
        S, _ = frames.surface(stem, arm)
        sea = S < 0
        c = float(stem.split("_")[0][6:]) / 2048
        F = _m.graded_fill(S, sea, False, c, np.full(S.shape, 0.02), np.zeros(S.shape))
        rec, acc = _m.p2.d8(F, sea, False, c * c)
        rec = rec.ravel()
        gh, gw = S.shape
        riv = (acc.ravel() >= 60) & ~sea.ravel()
        box = np.zeros((gh, gw), bool)
        box[y0:y1, x0:x1] = True
        idx = np.flatnonzero(riv & box.ravel())
        off = np.where(rec[idx] >= 0, rec[idx] - idx, 0)
        ruled = np.ones(len(idx), bool)
        cur, d0 = idx.copy(), off
        for _ in range(7):
            nxt = rec[cur]
            good = nxt >= 0
            nn = np.where(good, nxt, cur)
            d1 = np.where(good & (rec[nn] >= 0), rec[nn] - nn, 0)
            ruled &= good & (d1 == d0) & (d0 != 0)
            cur = nn
        Sr, Fr = S.ravel(), F.ravel()
        raised = Fr[idx] > Sr[idx] + 1e-6
        r_ok = rec[idx] >= 0
        drop = np.where(r_ok, Sr[idx] - Sr[np.where(r_ok, rec[idx], idx)], 0.0)
        flat = ~raised & (drop < 0.05)
        w = cb8.folds.stage3(stem)
        onbelt = (w.E.ravel() > cb8.E_TOE_M)[idx]
        dy, dx = off // gw, off - (off // gw) * gw
        dx = np.where(dx > 1, dx - gw, np.where(dx < -1, dx + gw, dx))
        dy = (off - dx) // gw
        yy, xx = idx // gw, idx % gw
        lat = []
        for sgn in (1, -1):
            ly, lx = np.clip(yy + sgn * dx, 0, gh - 1), np.clip(xx - sgn * dy, 0, gw - 1)
            lat.append(Sr[ly * gw + lx])
        cross = np.minimum(*lat) - Sr[idx]
        chan = cross >= CHANNEL_M
        n = int(ruled.sum())
        sh = lambda m: round(float((m & ruled).sum() / max(n, 1)), 2)  # noqa: E731
        print(json.dumps(dict(world=stem.replace("_c0+nf", ""), arm=arm, window=win, river_cells=len(idx), ruled=n,
                              ruled_share=round(n / max(len(idx), 1), 2),
                              ruled_by=dict(plot_fill=sh(raised), surface_flat=sh(flat), relief=sh(~raised & ~flat)),
                              ruled_on_belt=sh(onbelt), river_on_belt=round(float(onbelt.mean()), 2),
                              ruled_on_belt_by=dict(plot_fill=sh(raised & onbelt), surface_flat=sh(flat & onbelt), relief=sh(~raised & ~flat & onbelt)),
                              ruled_across=dict(channel=sh(chan), plane=sh(~chan)), ruled_on_belt_across=dict(channel=sh(chan & onbelt), plane=sh(~chan & onbelt)),
                              unruled_channel_share=round(float((chan & ~ruled).sum() / max((~ruled).sum(), 1)), 2))), flush=True)


def sheet(name, stem, at, *arms):
    """`cb8.sheet` (x1 and an x4 window, with and without rivers, one column an arm), written to this folder's `frames`."""
    cb8.HERE = HERE
    cb8.sheet(name, stem, at, *arms)


def minout(*files):
    """The numbers the owner's open point needs (a minimum outlet count before a flank is read): per arm (column 4 and
    each `pre`) and per minimum N from 3 (today's, `hov.hovius`) to 8, the flanks read and those over 1.86, bare and folded
    together, Ruling KZ's 1 600 km 12345 `0+` left out; and which flanks over 1.86 stop being read. The real flanks'
    counts are in the README (round 4's `real_fixed.jsonl`): the Himalaya reads on 3, the southern Alps on 5."""
    sh = os.path.join(HERE, "..", "causal-belts-cb6-sheets-2026-12-20", "results", "main.jsonl")
    rows = [json.loads(l) for f in (sh,) + files for l in open(f) if l.startswith("{")]
    rows = [r for r in rows if r["sheets"].startswith(SHEETS)]
    # One row per line and arm: the reproduction re-run of column 4 is the sheets round's own row again, and must not count twice.
    rows = list({(r["world"], r["surface"], r["sheets"], r["erosion"]): r for r in rows}.values())
    lines = {(r["world"], r["surface"]) for r in rows if r["erosion"].split("@")[1] != sheets.CANDIDATE}
    arm = lambda r: (r["sheets"].replace(SHEETS, "").lstrip("+") or "-", r["erosion"].split("@")[1].replace(sheets.CANDIDATE, "").lstrip("+") or "pre=0")  # noqa: E731
    print("| arm | N | read | over 1.86 | over, still read | over, no longer read |")
    print("|---|---|---|---|---|---|")
    for a in sorted({arm(r) for r in rows}):
        rs = [r for r in rows if arm(r) == a and (r["world"], r["surface"]) in lines]
        for n_min in range(3, 9):
            read, over, gone = 0, [], []
            for r in rs:
                for k, (n, v, *_rest) in sorted(r["hk"].items()):
                    if v is None or (r["world"] == "region1600_s12345" and k == "0+"):
                        continue
                    tag = f"{r['world'][6:]} {r['surface'].replace('new+wide+wob=15+stiff=40', 'f')} {k} {v} ({n})"
                    if n >= n_min:
                        read += 1
                        over += [tag] if v > LIMIT else []
                    elif v > LIMIT:
                        gone.append(tag)
            print(f"| {a[0]} {a[1]} | {n_min} | {read} | {len(over)} | {'; '.join(over) or '-'} | {'; '.join(gone) or '-'} |")


def spreadtab(*files):
    """The numbers a minimum spread would need: from `outlets` lines, per arm and per minimum spread (the kept outlets' span
    along the divide over the flank's length at its front), the flanks read and those over 1.86, Ruling KZ's 1 600 km
    12345 `0+` left out; then every flank over 1.86 with its count, spread and places."""
    rows = [json.loads(l) for f in files for l in open(f) if l.startswith("{")]
    rows = [r for r in rows if r["ratio"] is not None and not (r["world"] == "region1600_s12345" and r["flank"] == "0+")]
    rows = list({(r["world"], r["surface"], r["erosion"], r["flank"]): r for r in rows}.values())
    arm = lambda r: r["erosion"].split("@")[1].replace(sheets.CANDIDATE, "").lstrip("+") or "pre=0"  # noqa: E731
    print("| arm | min spread | read | over 1.86 | over, no longer read |")
    print("|---|---|---|---|---|")
    for a in sorted({arm(r) for r in rows}):
        rs = [r for r in rows if arm(r) == a]
        for m in (0.0, 0.2, 0.3, 0.4, 0.5):
            ok = [r for r in rs if (r["spread"] or 0) >= m]
            gone = [r for r in rs if (r["spread"] or 0) < m and r["ratio"] > LIMIT]
            tag = lambda r: f"{r['world'][6:]} {r['surface'].replace('new+wide+wob=15+stiff=40', 'f')} {r['flank']} {r['ratio']} ({r['n']}, {r['spread']})"  # noqa: E731
            print(f"| {a} | {m} | {len(ok)} | {sum(r['ratio'] > LIMIT for r in ok)} | {'; '.join(map(tag, gone)) or '-'} |")
    print()
    print("| arm | flank | ratio (outlets) | spread | outlets along the divide, km | front, km |")
    print("|---|---|---|---|---|---|")
    for r in sorted(rows, key=lambda r: (arm(r), r["world"], r["surface"], r["flank"])):
        if r["ratio"] > LIMIT:
            print(f"| {arm(r)} | {r['world'][6:]} {r['surface'].replace('new+wide+wob=15+stiff=40', 'f')} {r['flank']} | {r['ratio']} ({r['n']}) | {r['spread']} | {r['along_km']} | {r['front_km']} |")


if __name__ == "__main__":
    {"ident": ident, "tab": tab, "outlets": outlets, "strokes": strokes, "sheet": sheet, "minout": minout, "spreadtab": spreadtab}[sys.argv[1]](*sys.argv[2:])
