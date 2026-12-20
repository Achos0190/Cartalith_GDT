"""CB-7's unit-test mutants: each an exact literal (asserted to occur once) applied to one source file, the named tests
run in release (`cargo test -p cartalith-terrain --lib -- <filter>`), the file restored in `finally` (its line endings
kept). Prints RED or GREEN per mutant; a GREEN is a test that cannot see its fault.

    py -3.11 -I unit_mutants.py <cartalith-native> <target dir>

Must never: leave a mutant in the tree (restored in `finally`), run more than one mutant at a time, or assert.
"""
import os
import subprocess
import sys

T = "crates/cartalith-terrain/src/"
BEDS, FOR, ST, FL, DI = T + "geology/beds.rs", T + "foreland.rs", T + "belt/structure.rs", T + "belt/structure/flank.rs", T + "belt/dissect.rs"
B_T, S_T, D_T = "geology::beds", "belt::structure", "belt::dissect"
M = [
    ("G11 span collapsed", BEDS, "let (lo, hi) = (0.5 * (d + lo), 0.5 * (d + hi));", "let (lo, hi) = (d, d);", B_T),
    ("member slot closed", BEDS, "member(r) && lo < bot && hi > top", "member(r) && lo <= bot && hi >= top", B_T),
    ("fill not the first bed", BEDS, "        if d < 0.0 {\n            return (Rock::Shale, Some((st.slots[0].0, -d)));\n        }\n", "", B_T),
    ("member not scaled (stack)", BEDS, "let b = beds_at(x_km, y_km, seed, MEMBER_K);", "let b = beds_at(x_km, y_km, seed, 1.0);", B_T),
    ("craton cap unscaled", BEDS, "let cap = c.competent_km * MEMBER_K;", "let cap = c.competent_km;", B_T),
    ("G4 RIDGE_SHARE 1.0", BEDS, "pub const RIDGE_SHARE: f64 = 0.25;", "pub const RIDGE_SHARE: f64 = 1.0;", B_T),
    ("G4 t0 dropped", BEDS, "(t0 * (f64::from(inp.lens_share[i]) / RIDGE_SHARE).min(1.0) + lv - fill_km", "((f64::from(inp.lens_share[i]) / RIDGE_SHARE).min(1.0) + lv - fill_km", B_T),
    ("G12 level 0", BEDS, "let lv = t0 * level_at(xk, yk, inp.seed);", "let lv = 0.0 * level_at(xk, yk, inp.seed);", B_T),
    ("fill threshold as km", BEDS, "if fill > FILL_MIN_M {", "if fill > FILL_MIN_M * 1000.0 {", B_T),
    ("G9 ACCRETE_AT 0", BEDS, "pub const ACCRETE_AT: f64 = 0.5433;", "pub const ACCRETE_AT: f64 = 0.0;", B_T),
    ("G8 WARP_KM 0", FOR, "pub const WARP_KM: f64 = 40.0;", "pub const WARP_KM: f64 = 0.0;", B_T),
    ("G8 (c) WARP_KM 0 (zone 3)", FOR, "pub const WARP_KM: f64 = 40.0;", "pub const WARP_KM: f64 = 0.0;", "belt::tests::a_cell_reads"),
    ("G13 FRACTURE_F 0", BEDS, "pub const FRACTURE_F: f64 = 0.5;", "pub const FRACTURE_F: f64 = 0.0;", B_T),
    ("G6 ROCK_C 0", BEDS, "pub const ROCK_C: f64 = 1.0;", "pub const ROCK_C: f64 = 0.0;", B_T),
    ("contact in metres", BEDS, "cut[i] * self.m_per_unit / 1000.0 > f64::from(d0[i])", "cut[i] * self.m_per_unit > f64::from(d0[i])", B_T),
    ("gneiss reach flat", BEDS, "GNEISS_HALF_KM * (n - 0.5)", "GNEISS_HALF_KM * 0.0", B_T),
    ("G3 salt share 0.35", ST, "if d == Detachment::Salt { 0.5 } else { FORELIMB_SHARE }", "if d == Detachment::Salt { 0.35 } else { FORELIMB_SHARE }", S_T),
    ("member not scaled (folds)", ST, "if inp.rock { crate::foreland::MEMBER_K } else { 1.0 }", "if inp.rock { 1.0 } else { 1.0 }", S_T),
    ("lens share off own peak", ST, "(share[i] / peak[win[i] as usize])", "(share[i] / peak[0])", S_T),
    ("PRISM_SHARE 1.0", BEDS, "pub const PRISM_SHARE: f64 = 0.5;", "pub const PRISM_SHARE: f64 = 1.0;", S_T),
    ("forearc sheets not cut", FL, "                out[i] &= outer;\n", "", S_T),
    ("no margin as full sediment", FL, "let rr = if r[i].is_nan() { 0.0 } else { r[i] };", "let rr = if r[i].is_nan() { 1.0 } else { r[i] };", S_T),
    ("own trench read", ST, "near.iter().map(|j| t.get(j).copied().unwrap_or(f64::NAN)).collect()",
     "(0..near.len()).map(|i| if near[i] == u32::MAX { f64::NAN } else { let (xk, yk) = inp.frame.km(i % inp.gw, i / inp.gw); crate::geology::beds::prism_share_of(crate::geology::beds::trench_km(xk, yk, inp.seed)) }).collect()", S_T),
    ("G-R15 divisor dropped", DI, "sum[j as usize] / f64::from(self.count[j as usize])", "sum[j as usize]", D_T),
    ("G-R15 nearest ignored", DI, "self.near.iter().map(|&j| if j == NONE { 0.0 } else { sum[j as usize] / f64::from(self.count[j as usize]) }).collect()",
     "(0..self.near.len()).map(|j| sum[j] / f64::from(self.count[j])).collect()", D_T),
    ("G-R15 bilinear dropped", DI, "cartalith_jsmath::js_exp(row(y0) * (1.0 - wy) + row(y1) * wy)", "cartalith_jsmath::js_exp(block[y0 * bw + x0])", D_T),
]


def main(root, target):
    only = os.environ.get("ONLY")
    for name, rel, old, new, filt in M:
        if only and only not in name:
            continue
        path = os.path.join(root, rel)
        raw = open(path, encoding="utf-8", newline="").read()
        s = raw.replace("\r\n", "\n")
        n = s.count(old)
        if n != 1:
            print(f"SKIP {name}: literal occurs {n} times", flush=True)
            continue
        m = s.replace(old, new)
        try:
            open(path, "w", encoding="utf-8", newline="").write(m.replace("\n", "\r\n") if "\r\n" in raw else m)
            env = dict(os.environ, CARGO_TARGET_DIR=target)
            r = subprocess.run(["cargo", "test", "-q", "--release", "-p", "cartalith-terrain", "--lib", "--", filt],
                               cwd=root, env=env, capture_output=True, text=True)
            out = (r.stdout + r.stderr).splitlines()
            res = [ln for ln in out if "test result" in ln or "panicked" in ln or ln.startswith("error")]
            print(("RED  " if r.returncode != 0 else "GREEN"), name, "|", " || ".join(res[:3])[:300], flush=True)
        finally:
            open(path, "w", encoding="utf-8", newline="").write(raw)


if __name__ == "__main__":
    main(*sys.argv[1:3])
