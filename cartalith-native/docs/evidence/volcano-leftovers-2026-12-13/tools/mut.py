"""Mutation run for the "Volcano leftovers" row: each mutant is an exact,
occurs-once replacement, applied, tested, and restored in `finally`
(hash-checked). Run from anywhere; paths are absolute.

usage: python mut.py [name ...]   (no names: all)
"""
import hashlib
import io
import os
import subprocess
import sys

ROOT = "C:/cw/wt_vl/cartalith-native"
VK = ROOT + "/crates/cartalith-terrain/src/volcano_kinds.rs"
ENG = ROOT + "/crates/cartalith-engine/src/lib.rs"
PAR = ROOT + "/crates/cartalith-godot/src/params.rs"
ENV = dict(os.environ, CARGO_TARGET_DIR="C:/cw/vl_target_dbg")
T_TERR = ["cargo", "test", "-p", "cartalith-terrain", "--lib", "volcano_kinds"]
T_ENG = ["cargo", "test", "-p", "cartalith-engine", "--lib", "volcano_leftovers"]
T_CAT = ["cargo", "test", "-p", "cartalith-godot", "--test", "param_catalogue"]

MUTANTS = [
    ("no_bites", VK, "    bite + RIM_ROUGH * 2.0 * (cartalith_noise::fbm(", "    0.0 * bite + RIM_ROUGH * 2.0 * (cartalith_noise::fbm(", T_TERR),
    ("no_rough", VK, "    bite + RIM_ROUGH * 2.0 * (cartalith_noise::fbm(", "    bite + 0.0 * RIM_ROUGH * 2.0 * (cartalith_noise::fbm(", T_TERR),
    ("no_fade", VK, "q / (1.0 + rim_push(s, u, v, x as f64, y as f64) * fade)", "q / (1.0 + rim_push(s, u, v, x as f64, y as f64))", T_TERR),
    ("rim_never", VK, "            let q = if scalloped {", "            let q = if false && scalloped {", T_TERR),
    ("depth_small", VK, "pub const SCALLOP_DEPTH: (f64, f64) = (0.05, 0.15);", "pub const SCALLOP_DEPTH: (f64, f64) = (0.005, 0.015);", T_TERR),
    ("water_never", VK, "let by_water = want_maar && which.maar_water;", "let by_water = want_maar && false;", T_TERR),
    ("water_not_wet", VK, "if !(wet || coast || water.is_some()) {", "if !(wet || coast) {", T_TERR),
    ("rank_farthest", VK, "if best.is_none_or(|b| key.0 < b.0 || (key.0 == b.0 && key.1 < b.1)) {", "if best.is_none_or(|b| key.0 > b.0 || (key.0 == b.0 && key.1 < b.1)) {", T_TERR),
    ("water_sea_only", VK, "if (field[i] as f64) < sea || chan.is_some_and(|c| c.get(i).is_some_and(|&v| v != 0)) {\n                best = Some(d);", "if (field[i] as f64) < sea {\n                best = Some(d);", T_TERR),
    ("water_km_tiny", VK, "pub const MAAR_WATER_KM: f64 = 3.0;", "pub const MAAR_WATER_KM: f64 = 0.5;", T_TERR),
    ("eng_rim_false", ENG, "world_top, p.volc.super_scalloped_rim);", "world_top, false);", T_ENG),
    ("eng_water_false", ENG, "maar_water: p.volc.maar_water_sites }", "maar_water: false }", T_ENG),
    ("eng_default_on", ENG, "                super_scalloped_rim: false,\n                maar_water_sites: false,", "                super_scalloped_rim: true,\n                maar_water_sites: false,", T_ENG),
    ("app_rim_off", PAR, "    p.volc.super_scalloped_rim = true;", "    p.volc.super_scalloped_rim = false;", T_CAT),
    ("app_water_off", PAR, "    p.volc.maar_water_sites = true;", "    p.volc.maar_water_sites = false;", T_CAT),
]


def read(p):
    return io.open(p, encoding="utf-8", newline="").read()


def write(p, s):
    io.open(p, "w", encoding="utf-8", newline="").write(s)


def run(name, path, a, b, cmd):
    orig = read(path)
    h0 = hashlib.sha256(orig.encode()).hexdigest()
    crlf = "\r\n" in orig
    s = orig.replace("\r\n", "\n")
    assert s.count(a) == 1, (name, s.count(a))
    m = s.replace(a, b)
    if crlf:
        m = m.replace("\n", "\r\n")
    try:
        write(path, m)
        r = subprocess.run(cmd, cwd=ROOT, env=ENV, capture_output=True, text=True, errors="replace")
        out = r.stdout + r.stderr
        killed = r.returncode != 0
        why = "compile error" if "error[" in out or "error:" in out and "test result" not in out else ""
        print(f"{name}: {'KILLED' if killed else 'SURVIVED'} {why}", flush=True)
        if not killed:
            print(out[-1500:])
    finally:
        write(path, orig)
        assert hashlib.sha256(read(path).encode()).hexdigest() == h0, f"{name}: restore failed"


if __name__ == "__main__":
    want = set(sys.argv[1:])
    for m in MUTANTS:
        if not want or m[0] in want:
            run(*m)
