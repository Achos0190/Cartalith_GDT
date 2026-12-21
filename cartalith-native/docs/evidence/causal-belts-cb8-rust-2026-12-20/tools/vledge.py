"""Verifier 2026-12-21: steps row k to row k+1 counted in from every map edge (relief stage, CB-8 before/after the toe-and-edge fix), where row 2 moved. Run dirs hard-coded (C:/cw/v81_an/runs/{before,after}_<world>, mrb_belts with MRB_FIELDS + VCB8_DUMP)."""
import glob, json, sys
import numpy as np
R = "C:/cw/v81_an/runs"
for w, stem in (("region800_71077345", "region800_s71077345_c0+sh+rk"), ("region3200_12345", "region3200_s12345_c0+sh+rk")):
    out = {}
    for v in ("before", "after"):
        d = f"{R}/{v}_{w}"
        j = json.load(open(f"{d}/{stem}.json")); gw, gh = j["gw"], j["gh"]
        tag = glob.glob(f"{d}/pre_*.f32")[0].split("pre_")[1][:-4]
        a = np.fromfile(f"{d}/pre_{tag}.f32", "<f4").astype(float).reshape(gh, gw)
        b = np.fromfile(f"{d}/post_{tag}.f32", "<f4").astype(float).reshape(gh, gw)
        sea0, peak = map(float, open(f"{d}/sea_{tag}.txt").read().split()); m = peak / (1 - sea0)
        # strips: rows/cols counted from each edge, k = 0 rim
        def strip(F, k):
            return np.concatenate([F[k, 1:-1], F[gh - 1 - k, 1:-1], F[1:-1, k], F[1:-1, gw - 1 - k]])
        mv = a != b
        sel = np.concatenate([mv[2, 1:-1], mv[gh - 3, 1:-1], mv[1:-1, 2], mv[1:-1, gw - 3]]) & (strip(a, 0) >= sea0)
        print(f"{w} {v}: pairs {sel.sum()}")
        for k in range(0, 5):
            st = (strip(b, k) - strip(b, k + 1))[sel] * m
            st0 = (strip(a, k) - strip(a, k + 1))[sel] * m
            print(f"   row{k}-row{k+1}: p50 {np.median(st):7.1f} p90 {np.percentile(st,90):7.1f} p99 {np.percentile(st,99):7.1f} >100m {(st>100).sum():4d} >300m {(st>300).sum():4d} | pre p50 {np.median(st0):6.1f} p99 {np.percentile(st0,99):6.1f} >100m {(st0>100).sum()}")
