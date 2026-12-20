"""Column 4 (Ruling LA (c): stage 5 + the thrust sheets `sh=110+in=0.5+long=1` + CB-8's erosion) re-read with the
cell-size-aware erosion, every flank, at 800, 1 600 and 3 200 km.

    python col4.py run <stem> <surface> <arm>...     # `sheets.py run`, with every sheet numbered tip to tip
    python col4.py tab <jsonl>...                    # every flank: the committed column 4, the candidate, each arm;
                                                     # * over 1.86 on 6+ outlets (fails), ^ over on 3-5 (by eye)
    python col4.py outlets <stem> <surface> <saved>...   # `pre.py outlets` (counts and spread) on saved surfaces
    python col4.py zoom <name> <stem> <y,x,n> <arm>...   # frames/<name>.png: an n-cell crop at full resolution, shaded

**The sheets are numbered tip to tip here.** Round 4's `k6._place2`, which `sheets.sheet_field` places the sheets with,
numbers each axis's forward half backwards (the CB-6 Rust lane's finding, `../causal-belts-cb6-rust-2026-12-20/tools/
tfault.py`; README section 2 there). `run` swaps in `drv.fixed_place2` (that lane's one-line fix, asserted to match the
line it replaces) before any sheet is placed, so every sheet in this folder is drawn tip to tip. Round 4's own folds are
the saved surfaces (`f6_<stem>_<surface>.npz`) and keep the committed numbering; the Rust lane found the folded verdict
does not move with it.

An arm is `sheets.py`'s (`<sheets>[@<extra erosion constants>]`), eroded by CB-8's candidate plus the extras: the
cell-size-aware erosions are `sh=110+in=0.5+long=1@net=1.5625` and `...@net=1.5625+smooth=1` (README section 1). Must
never: move CB-R2's reader or limit (1.86, Ruling KX); choose a constant per flank; be read as engine code.
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
EV = os.path.join(HERE, "..")
sys.path.insert(0, os.path.join(EV, "causal-belts-cb8-pre-2026-12-20"))
sys.path.insert(0, os.path.join(EV, "causal-belts-cb6-rust-2026-12-20", "tools"))
import pre  # noqa: E402  (puts sheets, cb8 and every earlier folder on the path)

sheets, cb8 = pre.sheets, pre.cb8
LIMIT = 1.86
BIND = 6   # Ruling LA (f), 2026-12-20: CB-R2's 1.86 binds only on a flank with 6 or more transverse outlets; 3-5 by eye
SHEETS = "sh=110+in=0.5+long=1"


def tip_to_tip():
    """`k6._place2` replaced by the CB-6 Rust lane's fixed copy (`drv.fixed_place2`)."""
    import drv
    sheets.k6._place2 = drv.fixed_place2()


def run(stem, surface, *arms):
    """`sheets.run` (one JSON line per arm on stdout, each surface saved as `+<arm>`), the sheets numbered tip to tip."""
    tip_to_tip()
    sheets.run(stem, surface, *arms)


def outlets(stem, surface, *saved):
    """`pre.outlets` (each flank's kept outlets along the divide and their spread) on saved surfaces, each named by its
    suffix after `<surface>` (e.g. `+sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1`). Reads only."""
    tip_to_tip()
    pre.outlets(stem, surface, *saved)


def tab(*files):
    """Per line (world, surface): every flank with a reading on any arm, kind (b bare, f folded, by the reader's 0.5
    rule), and its reading (ratio, transverse outlets) on the committed column 4 (`../causal-belts-cb6-sheets-2026-12-20/
    results/main.jsonl`, sheets numbered as committed), then each arm in the files. Then per arm: flanks over 1.86 / read,
    bare and folded, split by Ruling LA (f): `fail` over 1.86 on `BIND` (6) or more outlets, `eye` over on 3-5 (judged
    by eye, not by the bar); fixes and regressions against this folder's candidate arm (`SHEETS` with no extra
    constants), counted on binding failures only; coherence on the fold ground and on the sheets in span; B13a, B13b.
    An arm is named by its erosion's extra constants, with its sheet constants first where they are not `SHEETS`."""
    sh = os.path.join(EV, "causal-belts-cb6-sheets-2026-12-20", "results", "main.jsonl")
    old = {(r["world"], r["surface"]): r for r in map(json.loads, open(sh)) if r["sheets"] == SHEETS}
    rows = [json.loads(l) for f in files for l in open(f) if l.startswith("{")]
    def ext(r):
        sh_, _, ero = r["erosion"].partition("@")
        e = ero.replace("grow+K=2+D=0.5+keep=1", "").lstrip("+")
        x = sh_.replace(SHEETS, "").lstrip("+")
        return (f"{x} @ {e}" if x else e) if (x or e) else "candidate"
    by = {}
    for r in rows:
        by.setdefault((r["world"], r["surface"]), {})[ext(r)] = r
    arms = sorted({a for v in by.values() for a in v}, key=lambda a: (a != "candidate", a))
    mark = lambda v: ("*" if v[0] >= BIND else "^") if v[1] > LIMIT else ""  # noqa: E731  (* fails; ^ over, by eye)
    fmt = lambda v: "-" if v is None or v[1] is None else f"{v[1]}{mark(v)} ({v[0]})"  # noqa: E731
    print("| world | surface | flank | committed column 4 | " + " | ".join(arms) + " |")
    print("|---|---|---|---|" + "---|" * len(arms))
    st = {a: dict(b=[0, 0, 0], f=[0, 0, 0], fix=[], reg=[], coh=[0, 0], cohs=[0, 0], b13=[]) for a in arms}
    fails = lambda v: v is not None and v[1] is not None and v[1] > LIMIT and v[0] >= BIND  # noqa: E731
    span = lambda x: isinstance(x, float) and 0.18 <= x <= 0.60  # noqa: E731
    for (wd, sf), v in sorted(by.items(), key=lambda kv: (kv[0][0].split("_")[0], kv[0][0], kv[0][1])):
        o = old.get((wd, sf))
        any_r = next(iter(v.values()))
        keys = sorted({k for r in v.values() for k in r["hk"]} | (set(o["hk"]) if o else set()))
        for k in keys:
            kind = "b" if any_r["folded"].get(k, 0) < 0.5 else "f"
            cells = [fmt(v[a]["hk"].get(k)) if a in v else "" for a in arms]
            if all(c in ("-", "") for c in cells) and not (o and fmt(o["hk"].get(k)) != "-"):
                continue
            print(f"| {wd} | {sf.replace('new+wide+wob=15+stiff=40', 'folds')} | {k}{kind} | {fmt(o['hk'].get(k)) if o else ''} | " + " | ".join(cells) + " |")
            r0 = v.get("candidate", {}).get("hk", {}).get(k)
            for a in arms:
                if a not in v:
                    continue
                r1 = v[a]["hk"].get(k)
                if r1 is not None and r1[1] is not None:
                    st[a][kind][0] += fails(r1)
                    st[a][kind][1] += r1[1] > LIMIT and r1[0] < BIND
                    st[a][kind][2] += 1
                tag = f"{wd} {sf.replace('new+wide+wob=15+stiff=40', 'folds')} {k}{kind}"
                if r0 is not None and r0[1] is not None and r1 is not None and r1[1] is not None:
                    if fails(r1) and not fails(r0):
                        st[a]["reg"].append(f"{tag} {fmt(r0)}->{fmt(r1)}")
                    if fails(r0) and not fails(r1):
                        st[a]["fix"].append(f"{tag} {fmt(r0)}->{fmt(r1)}")
        for a in arms:
            if a in v:
                st[a]["coh"][0] += span(v[a].get("coh"))
                st[a]["coh"][1] += isinstance(v[a].get("coh"), float)
                cs = v[a].get("coh_sheets")
                st[a]["cohs"][0] += span(cs)
                st[a]["cohs"][1] += isinstance(cs, float)
                st[a]["b13"].append((v[a].get("b13a"), v[a].get("b13b")))
    print()
    print("| arm | bare: fail / eye / read | folded: fail / eye / read | coherence in span: fold ground; sheets | fixed against the candidate | regressed | B13a, B13b largest magnitude |")
    print("|---|---|---|---|---|---|---|")
    for a in arms:
        s_ = st[a]
        b13 = [x for x in s_["b13"]]
        ba = max((abs(x[0]) for x in b13 if isinstance(x[0], float)), default=None)
        bb = max((abs(x[1]) for x in b13 if isinstance(x[1], float)), default=None)
        print(f"| {a} | {s_['b'][0]} / {s_['b'][1]} / {s_['b'][2]} | {s_['f'][0]} / {s_['f'][1]} / {s_['f'][2]} | {s_['coh'][0]} / {s_['coh'][1]}; {s_['cohs'][0]} / {s_['cohs'][1]} | "
              f"{'; '.join(s_['fix']) or '-'} | {'; '.join(s_['reg']) or '-'} | {ba}, {bb} |")
    print()
    print("| world | surface | " + " | ".join(f"{a}: coh / coh_sheets / cut p50 / stuck" for a in arms) + " |")
    print("|---|---|" + "---|" * len(arms))
    for (wd, sf), v in sorted(by.items(), key=lambda kv: (kv[0][0].split("_")[0], kv[0][0], kv[0][1])):
        cell = lambda r: f"{r.get('coh')} / {r.get('coh_sheets')} / {r['cut'][1]} / {r.get('stuck')}"  # noqa: E731
        print(f"| {wd} | {sf.replace('new+wide+wob=15+stiff=40', 'folds')} | " + " | ".join(cell(v[a]) if a in v else "" for a in arms) + " |")


def zoom(name, stem, at, *arms):
    """Each saved surface's `n` by `n` cells from corner `y,x`, shaded from the north-west at the map's own cell size and
    drawn two pixels a cell, side by side with its arm as a caption: to see what the erosion draws at full resolution
    (detail, steps at the network grid's blocks, straight D8 lines). Reads only."""
    import numpy as np
    from PIL import Image, ImageDraw
    y, x, n = (int(v) for v in at.split(","))
    c = float(stem.split("_")[0][6:]) / 2048
    tiles = []
    for a in arms:
        h = np.load(f"{cb8.sd.OUT}/f6_{stem}_{a}.npz")["S"].astype(float)[y:y + n, x:x + n]
        gy, gx = np.gradient(h, c * 1000.0)
        im = Image.fromarray(np.clip(128 + 2000 * (gx - gy), 0, 255).astype(np.uint8)).resize((2 * n, 2 * n), Image.NEAREST).convert("RGB")
        d = ImageDraw.Draw(im)
        t = a.replace("new+wide+wob=15+stiff=40", "folds").replace("grow+K=2+D=0.5+keep=1", "cand")
        d.rectangle((0, 0, 6 * len(t) + 8, 14), fill=(0, 0, 0))
        d.text((4, 1), t, fill=(255, 255, 255))
        tiles.append(im)
    out = Image.new("RGB", (sum(t.width + 6 for t in tiles), 2 * n), "white")
    for k, t in enumerate(tiles):
        out.paste(t, (k * (2 * n + 6), 0))
    os.makedirs(f"{HERE}/frames", exist_ok=True)
    out.save(f"{HERE}/frames/{name}.png", optimize=True)


if __name__ == "__main__":
    {"run": run, "tab": tab, "outlets": outlets, "zoom": zoom}[sys.argv[1]](*sys.argv[2:])
