//! Tests of CB-8's erosion (`belt::dissect`): the study's section 11.10, "CB-8's build specification, rock-free".

use super::*;
use crate::belt::zone;

/// The Python fixture's flank (`cartalith-native/docs/evidence/causal-belts-cb8-rust-2026-12-20/tools/fixture.py`):
/// 48 x 32 cells, the last row the sea at -50 m, integer metres, so the rise `S - L` is exact in both languages.
/// Returns (surface, rise) in metres, which the test reads as the field's units (sea 0, floor 10 m).
fn python_flank() -> (Vec<f32>, Vec<f32>) {
    let (gw, gh) = (48i32, 32i32);
    let mut s = Vec::new();
    let mut r = Vec::new();
    for y in 0..gh {
        for x in 0..gw {
            if y == gh - 1 {
                s.push(-50.0);
                r.push(0.0);
            } else {
                s.push(((30 - y) * 24 + (x - 24).abs() * 6 + ((7 * x + 13 * y) % 11) * 2 + 12) as f32);
                r.push(((30 - y) * 10) as f32);
            }
        }
    }
    (s, r)
}

/// [`dissect`] with sea 0 and floor 10 m, every cell in a drawn zone (D12's fade 1 everywhere: the erosion as the
/// Python ran it, which had no fade).
fn run(field: &mut [f32], gw: usize, gh: usize, world: bool, cell_km: f64, env: &[f32], rise: &[f32]) {
    run_zoned(field, gw, gh, world, cell_km, env, rise, &vec![zone::FOLD_BELT; field.len()]);
}

/// [`erode`] as `fixture.py` ran the Python: 48 x 32 cells, every cell zoned, floor 10 m, and the sea level at the
/// fixture's sea row (-50 m), so the row stands at the sea and D2's base level (`max(h_r, sea)`, Ruling LA (ag) (1)) is
/// the row's own height, as the Python read it. Every other cell stands over 0 m, so the ground is the same as at sea 0.
/// The base level's own test is `a_share_scales_k_and_the_ocean_stands_at_the_sea`. The share is 1 inside and 0 on the
/// map's ring: the Python's crop held its ring at its input, and a ring cell with no share is held so (`edges` and the
/// creep's open rim read only rim cells with a share; their own test is `the_maps_edge_is_open`).
fn run_python(field: &mut [f32], cell_km: f64, env: &[f32], rise: &[f32]) {
    let zone = vec![zone::FOLD_BELT; field.len()];
    let w: Vec<f64> = (0..field.len()).map(|i| if i % 48 == 0 || i % 48 == 47 || i / 48 == 0 || i / 48 == 31 { 0.0 } else { 1.0 }).collect();
    erode(field, &DissectInputs { gw: 48, gh: 32, world: false, cell_km, env_m: env, zone: &zone, rise, sea: -50.0, floor: 10.0, m_per_unit: 1.0, rock: None }, &w);
}

/// [`dissect`] with sea 0 and floor 10 m over the drawn zones `zone`.
#[allow(clippy::too_many_arguments)]
fn run_zoned(field: &mut [f32], gw: usize, gh: usize, world: bool, cell_km: f64, env: &[f32], rise: &[f32], zone: &[u8]) {
    dissect(field, &DissectInputs { gw, gh, world, cell_km, env_m: env, zone, rise, sea: 0.0, floor: 10.0, m_per_unit: 1.0, rock: None });
}

/// Protects: the erosion as built is the design the owner chose (Ruling LA (l): `grow+K=2+D=0.5+keep=1` with
/// `net=1.5625+smooth=1`), checked against the Python that measured it rather than against its own constants: `cb8.py`'s
/// `run_erosion` on the same flank (`fixture.py`, run 2026-12-20) at the three cell sizes the app's 3 200, 1 600 and
/// 800 km maps use, so the plain area (block of one), blocks of 2 and blocks of 4 are each read, and at 0.1 km, where
/// every block is free (none drains) and the creep takes three sub-steps (`CREEP_MAX` binds). Every number below is the
/// Python's, printed to 10 decimals; the Rust, which writes f32, agrees to within 2e-5 m. MUTATIONS (each moves a
/// number here): `KT` 2.0 to 1.0; `DT_KM2` 0.5 to 0.0; `CREEP_MAX` 0.2 to 0.25; `STEPS` 120 to 60; `DIAG` to 1.0; the
/// block area `side * side` as `cell_km * cell_km` (the area counted on the map's cells); a block free at half its
/// cells (`2 * c > k * k` as `>=`); the bilinear weight `(1.0 - wx)` as `1.0`; the lift's share as 0 (no lift); the
/// floor dropped; the steepest descent taking a flat neighbour (`s > best` as `s >= best`); a block off the ground
/// keeping its own area, not its nearest free block's (`nearest_free` answering the block itself).
#[test]
fn the_erosion_matches_the_python_on_a_small_flank() {
    let (s, r) = python_flank();
    let env = vec![1000.0f32; s.len()];
    let probes = [(1usize, 1usize), (5, 24), (10, 7), (15, 30), (20, 40), (25, 12), (29, 24), (30, 46)];
    let python: [(f64, f64, [f64; 8]); 4] = [
        (1.5625, 477_480.364_365_318_6, [828.108_389_077_1, 386.622_498_378_8, 390.776_031_313_7, 284.298_996_933_1, 57.100_334_678_1, 28.030_239_052_5, 10.0, 10.0]),
        (0.78125, 431_889.649_316_371_2, [815.250_049_377_6, 389.065_523_041_9, 405.180_326_009_6, 222.100_658_115_9, 174.326_088_156_2, 18.838_154_834_6, 10.0, 10.0]),
        (0.390625, 473_004.941_605_812_9, [801.504_204_847_5, 481.064_072_281_6, 450.313_451_676_1, 263.186_049_279_4, 180.265_503_279_2, 45.889_316_397_0, 10.0, 10.0]),
        (0.1, 272_938.141_363_963_3, [799.260_761_755_9, 203.108_598_878_7, 162.678_374_949_3, 60.865_681_917_0, 56.434_956_856_6, 16.264_373_965_8, 10.0, 45.958_968_540_5]),
    ];
    for (c, sum, want) in python {
        let mut f = s.clone();
        run_python(&mut f, c, &env, &r);
        // The Python sums float64 heights; the Rust writes f32, so the sum is compared at f32's resolution per cell.
        let got: f64 = f.iter().map(|&v| f64::from(v)).sum();
        assert!((got - sum).abs() < 0.05, "cell {c} km: the surface sums to {got:.4} m, the Python's to {sum:.4} m");
        let worst = probes.iter().zip(want).map(|(&(y, x), w)| (f64::from(f[y * 48 + x]) - w).abs()).fold(0.0, f64::max);
        println!("CB-8 against the Python at {c} km: sum {got:.4} m against {sum:.4} m, probes within {worst:.2e} m");
        for (&(y, x), w) in probes.iter().zip(want) {
            let v = f64::from(f[y * 48 + x]);
            assert!((v - w).abs() < 1e-3, "cell {c} km: ({y},{x}) is {v:.6} m, the Python's {w:.6} m");
        }
    }
}

/// `python_flank` with `fixture.py`'s bench: rows 10-14, columns 10-29 a flat at 400 m and cell (20, 40) a pit at
/// 100 m, neither rising.
fn python_bench() -> (Vec<f32>, Vec<f32>) {
    let (mut s, mut r) = python_flank();
    for y in 10..=14 {
        for x in 10..=29 {
            (s[y * 48 + x], r[y * 48 + x]) = (400.0, 0.0);
        }
    }
    (s[20 * 48 + 40], r[20 * 48 + 40]) = (100.0, 0.0);
    (s, r)
}

/// Protects: D4's routing where heights tie: a flat bench and a closed pit that do not rise, so the flood's first in,
/// first out order decides how the flat and the filled pit drain, on the map's own cells (1.5625 km) and on blocks of 2
/// (0.78125 km). The numbers are the Python's (`fixture.py`, bench). MUTATIONS: the flood's ties by index alone
/// (`count << 32 |` dropped from the neighbours' push).
#[test]
fn the_erosion_matches_the_python_where_the_flood_ties() {
    let (s, r) = python_bench();
    let env = vec![1000.0f32; s.len()];
    let probes = [(10usize, 10usize), (12, 20), (14, 29), (12, 15), (20, 40), (19, 40), (15, 20), (9, 20)];
    let python: [(f64, f64, [f64; 8]); 2] = [
        (1.5625, 468_330.445_097_695, [261.938_371_513_9, 333.049_164_804_6, 116.481_852_761_0, 348.833_627_017_2, 39.614_447_918_4, 132.867_494_731_4, 300.407_021_173_5, 312.570_868_436_8]),
        (0.78125, 417_534.606_653_051_1, [233.109_421_947_5, 163.555_056_936_4, 96.874_299_848_4, 244.744_176_254_3, 92.128_153_246_1, 113.223_493_963_6, 171.895_706_241_7, 262.188_269_971_9]),
    ];
    for (c, sum, want) in python {
        let mut f = s.clone();
        run_python(&mut f, c, &env, &r);
        let got: f64 = f.iter().map(|&v| f64::from(v)).sum();
        assert!((got - sum).abs() < 0.05, "bench, cell {c} km: the surface sums to {got:.4} m, the Python's to {sum:.4} m");
        for (&(y, x), w) in probes.iter().zip(want) {
            let v = f64::from(f[y * 48 + x]);
            assert!((v - w).abs() < 1e-3, "bench, cell {c} km: ({y},{x}) is {v:.6} m, the Python's {w:.6} m");
        }
    }
}

/// The synthetic flank of the cell-size round (`causal-belts-cb8-cells-2026-12-20/cellsize.py`'s `syn`): 100 km from
/// the divide to the sea and 200 km along it at 40 m/km, plus value noise on a 3.125 km lattice (here an integer hash,
/// uniform with a 30 m standard deviation; the Python drew numpy normals), plus 10 m. Returns the 1.5625 km surface
/// and the belt-free ground under it (the noise plus 10 m), metres.
fn syn_flank() -> (Vec<f64>, Vec<f64>, usize, usize) {
    let c = 1.5625;
    let (gh, gw) = ((100.0 / c) as usize, (200.0 / c) as usize);
    let lat = 2usize;
    let node = |ly: usize, lx: usize| -> f64 {
        let mut z = (ly as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (lx as u64).wrapping_mul(0xc2b2_ae3d_27d4_eb4f) ^ 20_261_220;
        z = (z ^ (z >> 31)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z ^= z >> 29;
        // Uniform on [-1, 1) times 30 m times sqrt 3: a 30 m standard deviation.
        ((z >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0) * 30.0 * 3f64.sqrt()
    };
    let mut h = vec![0.0; gw * gh];
    let mut base = vec![0.0; gw * gh];
    for y in 0..gh {
        for x in 0..gw {
            let (u, v) = (y as f64 / lat as f64, x as f64 / lat as f64);
            let (ly, lx) = (u.floor() as usize, v.floor() as usize);
            let (fy, fx) = (u - ly as f64, v - lx as f64);
            let noise = (node(ly, lx) * (1.0 - fx) + node(ly, lx + 1) * fx) * (1.0 - fy) + (node(ly + 1, lx) * (1.0 - fx) + node(ly + 1, lx + 1) * fx) * fy;
            let yk = (y as f64 + 0.5) * c;
            h[y * gw + x] = 40.0 * (100.0 - yk) + noise + 10.0;
            base[y * gw + x] = noise + 10.0;
        }
    }
    (h, base, gw, gh)
}

/// `a` on cells `k` times narrower, cell centred and bilinear, the outer half cell held (`cellsize.up`: `ndi.zoom`,
/// order 1, `grid_mode`, `nearest`).
fn upsample(a: &[f64], gw: usize, gh: usize, k: usize) -> Vec<f64> {
    let at = |v: usize, n: usize| {
        let u = ((v as f64 + 0.5) / k as f64 - 0.5).clamp(0.0, (n - 1) as f64);
        let lo = u.floor() as usize;
        (lo, (lo + 1).min(n - 1), u - lo as f64)
    };
    let mut out = vec![0.0; gw * k * gh * k];
    for y in 0..gh * k {
        for x in 0..gw * k {
            let ((y0, y1, wy), (x0, x1, wx)) = (at(y, gh), at(x, gw));
            let row = |r: usize| a[r * gw + x0] * (1.0 - wx) + a[r * gw + x1] * wx;
            out[y * gw * k + x] = row(y0) * (1.0 - wy) + row(y1) * wy;
        }
    }
    out
}

/// The median cut of the synthetic flank eroded at `cell_km` (`k` cells to each 1.5625 km cell), the cut averaged over
/// each 1.5625 km cell, away from the pinned edges (`cellsize.syn`'s `[e:-1, e:-e]`, `e` 10 km).
fn syn_median_cut(k: usize) -> f64 {
    let (hc, bc, gw, gh) = syn_flank();
    let (h, base) = (upsample(&hc, gw, gh, k), upsample(&bc, gw, gh, k));
    let (fw, fh) = (gw * k, gh * k);
    // The bottom `k` rows (one 1.5625 km row) are the sea.
    let sea = |i: usize| i / fw >= fh - k;
    let field: Vec<f32> = (0..fw * fh).map(|i| if sea(i) { -50.0 } else { h[i] as f32 }).collect();
    let rise: Vec<f32> = (0..fw * fh).map(|i| if sea(i) { 0.0 } else { (h[i] - base[i]).max(0.0) as f32 }).collect();
    let mut after = field.clone();
    run(&mut after, fw, fh, false, 1.5625 / k as f64, &vec![1000.0; fw * fh], &rise);
    let e = (10.0 / 1.5625) as usize;
    let mut cuts = Vec::new();
    for y in e..gh - 1 {
        for x in e..gw - e {
            let mut s = 0.0;
            for yy in y * k..(y + 1) * k {
                for xx in x * k..(x + 1) * k {
                    s += f64::from(field[yy * fw + xx]) - f64::from(after[yy * fw + xx]);
                }
            }
            cuts.push(s / (k * k) as f64);
        }
    }
    cuts.sort_by(f64::total_cmp);
    cuts[cuts.len() / 2]
}

/// Protects: D7 and D8, the erosion cuts as deep at every scale (Ruling LA (e), (l); the study's depth bar, 0.9-1.1 at
/// half the cell size). The synthetic flank at 1.5625 km (the network grid is the identity) and at 0.78125 km (blocks of
/// 2): the median cut ratio. The Python read 1.037 for `net+smooth` on this flank and 0.556 for the candidate on the
/// map's own cells (the cell-size README, section 3). MUTATIONS: the block area `side * side` as `cell_km * cell_km`
/// (area counted in the fine cells: the Python read 0.38-0.47); `NET_KM` 1.5625 to 0.78125 (no network grid at 0.78 km:
/// the candidate's 0.55).
#[test]
fn it_cuts_as_deep_at_half_the_cell() {
    let (coarse, fine) = (syn_median_cut(1), syn_median_cut(2));
    let ratio = fine / coarse;
    println!("CB-8 depth: median cut {coarse:.1} m at 1.5625 km, {fine:.1} m at 0.78125 km, ratio {ratio:.3}");
    assert!(coarse > 50.0, "the flank is cut at all: {coarse:.1} m");
    assert!((0.9..=1.1).contains(&ratio), "half the cell cuts {ratio:.3} as deep (bar 0.9-1.1)");
}

/// Protects: D1, the ground. A cell 20 km or more from every cell where `E` stands over 10 m (`E_TOE_M`, round 4's
/// toe: here every column from 20 on, the belt's ground being columns 0-7; on a world map columns 20-35, as the seam
/// brings column 0 near), or under the sea (an inlet inside the map), keeps its value bit for bit, and the ground
/// moves; on a world map the side columns are ground (the router wraps). The edge cells are `edges`' and have their
/// own test. MUTATIONS: the toe's fall dropped (`> E_TOE_M` as `>= 0.0` in `fade`: every cell is the belt's ground and
/// column 20 on moves); `>= inp.sea` as `> -1e9` (the sea moves); `!inp.world &&` dropped (a world's side columns
/// pinned).
#[test]
fn it_moves_only_its_ground() {
    let (s, r) = python_flank();
    let (gw, gh) = (48, 32);
    // The belt's ground (`E` 1 000 m) on columns 0-7, a low envelope (5 m) east of it, and a 3 x 3 inlet of the sea
    // (-5 m) inside the ground: fixed cells inside the map.
    let env: Vec<f32> = (0..s.len()).map(|i| if i % gw < 8 { 1000.0 } else { 5.0 }).collect();
    let mut s = s;
    for y in 10..13 {
        for x in 3..6 {
            s[y * gw + x] = -5.0;
        }
    }
    for world in [false, true] {
        let mut f = s.clone();
        run(&mut f, gw, gh, world, 1.5625, &env, &r);
        let mut moved = 0;
        for i in 0..s.len() {
            let (x, y) = (i % gw, i / gw);
            if y == 0 || y + 1 == gh || (!world && (x == 0 || x + 1 == gw)) {
                continue;
            }
            let far = x >= 20 && (!world || x <= 35);
            if far || s[i] < 0.0 {
                assert!(f[i].to_bits() == s[i].to_bits(), "world {world}: fixed cell ({y},{x}) moved from {} to {}", s[i], f[i]);
            } else if f[i] != s[i] {
                moved += 1;
            }
        }
        assert!(moved > 300, "world {world}: the ground moves ({moved} cells)");
        if world {
            let side = (1..gh - 1).filter(|&y| f[y * gw] != s[y * gw]).count();
            assert!(side > 0, "a world map's first column is ground ({side} cells moved)");
        }
    }
}

/// Protects: the toe (Opus check 2026-12-21, owner "Fix both now"; the CB-8 README's section 15): the carving fades out
/// past the envelope's toe inside a zone instead of stopping there. On the Python's flank with its rise, every cell
/// zoned and `E` 1 000 m on columns 0-15 and 0 m from 16 on (a foreland basin), the step that opens between columns 15
/// and 16 (`|cut 15 - cut 16|`, row by row) has a median under half column 15's median cut (a labelled judgement: with
/// `E` as D1's gate column 16 was not cut at all, so the step was the whole of column 15's cut; with the fall it
/// measured 2026-12-21 a median of 33.6 m against a cut of 135.0 m, as the ground's own column-to-column steps run,
/// 33-44 m over columns 8-15, the cut falling to 73.7 m at column 20 and 0.5 m at 27), and every cell 20 km or more
/// past the toe (column 28 on) keeps its value bit for bit, while every inner cell short of it (columns 16-27, shares
/// 0.98 down to 0.011) moves, so the fall reaches 0 smoothly and not at a cut-off inside it (verifier 2026-12-21).
/// MUTATIONS: `E` as D1's gate again (`&& f64::from(inp.env_m[i]) > E_TOE_M` added to
/// `ground`: the step is column 15's whole cut); the toe's fall dropped from the share (`a * b` as `a` in `fade`: the
/// far basin carves); D1's ground cut off at a share of 0.3 (`fade[i] > 0.0` as `fade[i] > 0.3` in `ground`: columns
/// 24-27 hold, a step inside the fall).
#[test]
fn the_carving_fades_out_past_the_toe() {
    let (s, r) = python_flank();
    let (gw, gh) = (48usize, 32usize);
    let env: Vec<f32> = (0..s.len()).map(|i| if i % gw < 16 { 1000.0 } else { 0.0 }).collect();
    let mut f = s.clone();
    run(&mut f, gw, gh, false, 1.5625, &env, &r);
    let cut = |x: usize, y: usize| f64::from(s[y * gw + x]) - f64::from(f[y * gw + x]);
    let median = |mut v: Vec<f64>| {
        v.sort_by(f64::total_cmp);
        v[v.len() / 2]
    };
    let rows = 1..gh - 1;
    let full = median(rows.clone().map(|y| cut(15, y)).collect());
    let step = median(rows.map(|y| (cut(15, y) - cut(16, y)).abs()).collect());
    println!("CB-8 toe: column 15 cut by a median {full:.1} m; the step to column 16 a median {step:.1} m");
    assert!(full > 20.0, "the belt's ground is eroded: median cut {full:.1} m");
    assert!(step < 0.5 * full, "the carving stops at the toe: a median step of {step:.1} m against a cut of {full:.1} m");
    // No moat (`slope_away`, section 17): out to column 22 (10.9 km past the toe, where the let-down cap, 30 m/km times
    // the 9.1 km left, is 271.9 m, over the largest cut on the belt's ground here, 252.1 m, checked below), no cell ends higher
    // than the cell inside it on its row where it stood lower in the input (to f32 rounding). Without the pass 55 such
    // pairs rose, by up to 25.2 m (measured 2026-12-21); beyond column 22 the let-down may rise, by design.
    let most = (1..gh - 1).flat_map(|y| (0..16).map(move |x| (x, y))).map(|(x, y)| cut(x, y)).fold(0.0, f64::max);
    println!("CB-8 toe: the largest cut on the belt's ground {most:.1} m");
    assert!(most < 271.0, "the moat check's reach assumes every cut under the cap at column 22: {most:.1} m");
    let moat: Vec<(usize, usize, f32)> = (1..gh - 1)
        .flat_map(|y| (15..22).map(move |x| (x, y)))
        .filter(|&(x, y)| s[y * gw + x] > s[y * gw + x + 1] && f[y * gw + x + 1] > f[y * gw + x] + 1e-3)
        .map(|(x, y)| (x, y, f[y * gw + x + 1] - f[y * gw + x]))
        .collect();
    assert!(moat.is_empty(), "the foreland rises toward the belt at {} pairs: {moat:?}", moat.len());
    for i in (0..s.len()).filter(|&i| i % gw >= 28) {
        assert!(f[i].to_bits() == s[i].to_bits(), "({}, {}) is 20 km or more past the toe and moved: {} to {}", i / gw, i % gw, s[i], f[i]);
    }
    for i in (gw..s.len() - gw).filter(|&i| (16..28).contains(&(i % gw))) {
        assert!(f[i] != s[i], "({}, {}) is under 20 km past the toe, has a share, and did not move", i / gw, i % gw);
    }
}

/// Protects: the foreland keeps sloping away from the belt (`slope_away`; the Opus check of 2026-12-21, owner "Fix it,
/// then build"; the CB-8 README's section 17), on a 16 x 1 strip of 1.5625 km cells worked by hand: the belt's ground on
/// column 0 (`E` 1 000 m), cut from 100 m to 0 m by the run, and a foreland falling 1 m a cell (`s` = 100 - x) the run left
/// uncut. Each column past the toe is cut to stand no higher than the one inside it, the carried cut `99, 98, ...` m,
/// until the let-down cap (30 m/km times the distance left to 20 km) binds: columns 1-10 end at 0 m; column 11 (17.19
/// km, cap 84.375 m) at 89 - 84.375 = 4.625 m; column 12 (18.75 km, cap 37.5 m) at 88 - 37.5 = 50.5 m; column 13 (20.31
/// km) and on keep their input; in units of 2 m (`m_per_unit` 2) the same strip ends at half those heights. With the
/// floor at 50 m, column 1 stops at 50 m. With column 1 standing over column 0 in the input (105 m, a real
/// counter-slope), it carries the whole 100 m cut and keeps its 5 m rise (ends at 5 m), and column 2 (98 m) ends at 5 m
/// too, its 7 m drop from column 1 spent against the cut. And on a flat 3 x 3 whose belt corner is cut 100 m and whose
/// corner's 4-neighbours are not ground, the centre carries the diagonal's cut to 0 m. MUTATIONS: the cap dropped (`.min(LET_DOWN_M_PER_KM
/// ...)` removed: columns 11-12 end at 0 m); the floor dropped (`.max(s[j].min(inp.floor))` removed: column 1 at 1 m);
/// the counter-slope's clamp dropped (`(s[k] - s[j]).max(0.0)` as `(s[k] - s[j])`: column 1 is cut to 0 m, its ridge
/// flattened); the pass not
/// called from `erode` (`the_carving_fades_out_past_the_toe`'s moat check); 4-neighbours only (`.filter(|&(_, diag)|
/// !diag)` added: the 3 x 3's centre, whose only cut inward neighbour is a diagonal, keeps 100 m); the cap read in field units, not metres
/// (`LET_DOWN_M_PER_KM / inp.m_per_unit *` as `LET_DOWN_M_PER_KM *`: the strip in units of 2 m lets down twice as far).
#[test]
fn the_foreland_keeps_sloping_away() {
    let (gw, gh) = (16usize, 1usize);
    let env: Vec<f32> = (0..gw).map(|x| if x == 0 { 1000.0 } else { 0.0 }).collect();
    let (zone, blank) = (vec![zone::FORELAND_BASIN; gw], vec![0f32; gw]);
    let free: Vec<bool> = (0..gw).map(|x| x > 0).collect();
    let go_in = |s: &[f64], floor: f64, m_per_unit: f64| {
        let mut h = s.to_vec();
        h[0] = 0.0;
        let inp = DissectInputs { gw, gh, world: false, cell_km: 1.5625, env_m: &env, zone: &zone, rise: &blank, sea: -1000.0, floor, m_per_unit, rock: None };
        slope_away(&mut h, s, &free, &inp);
        h
    };
    let go = |s: &[f64], floor: f64| go_in(s, floor, 1.0);
    let s: Vec<f64> = (0..gw).map(|x| 100.0 - x as f64).collect();
    let h = go(&s, -1000.0);
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    assert!((1..=10).all(|x| near(h[x], 0.0)), "columns 1-10 carried down to the belt's cut floor: {h:?}");
    assert!(near(h[11], 4.625) && near(h[12], 50.5), "the let-down: {} and {}", h[11], h[12]);
    assert!((13..gw).all(|x| h[x] == s[x]), "20 km past the toe and on: untouched: {h:?}");
    assert!(near(go(&s, 50.0)[1], 50.0), "the floor holds");
    // The same strip in units of 2 m: the cap is read in metres, so every height is the metre result halved.
    let half: Vec<f64> = s.iter().map(|v| v / 2.0).collect();
    let h2 = go_in(&half, -1000.0, 2.0);
    assert!(near(h2[11], 2.3125) && near(h2[12], 25.25), "in units of 2 m: {} and {}", h2[11], h2[12]);
    let mut up = s.clone();
    up[1] = 105.0;
    let h = go(&up, -1000.0);
    assert!(near(h[1], 5.0) && near(h[2], 5.0), "a real counter-slope keeps its rise: {h:?}");
    // A diagonal: on a flat 3 x 3 the belt's ground is the corner (0, 0), cut 100 m; its 4-neighbours are not ground
    // (uncut), so the centre's only cut inward neighbour is the diagonal, and it carries that cut.
    let (env3, zone3, blank3) = (vec![1000f32, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], vec![zone::FORELAND_BASIN; 9], vec![0f32; 9]);
    let free3 = vec![false, false, true, false, true, true, true, true, true];
    let (s3, mut h3) = (vec![100f64; 9], vec![0f64, 100.0, 100.0, 100.0, 100.0, 100.0, 100.0, 100.0, 100.0]);
    let inp3 = DissectInputs { gw: 3, gh: 3, world: false, cell_km: 1.5625, env_m: &env3, zone: &zone3, rise: &blank3, sea: -1000.0, floor: -1000.0, m_per_unit: 1.0, rock: None };
    slope_away(&mut h3, &s3, &free3, &inp3);
    assert!(near(h3[4], 0.0), "the centre carries its diagonal's cut: {h3:?}");
}

/// Protects: `slope_away` carries the cut outward only, away from the belt, through ground cells only (verifier
/// 2026-12-21, the CB-8 README's section 18). Three hand-worked cases, 1.5625 km cells, flat or falling 1 m a cell:
/// - the strip of `the_foreland_keeps_sloping_away` mirrored (the belt on the last column, the foreland toward column
///   0): the same heights, so the pass reads its cells innermost first whatever the toe faces, not in index order;
/// - a 2 x 5 toe along a column (the belt on column 0, only its top cell cut, 100 m; every foreland cell 1.5625 km
///   out): rows 0 and 1 take the cut (directly and diagonally inward), rows 2-4 keep their input, so the cut is never
///   carried sideways between cells at the same distance;
/// - the strip with column 5 not ground, under the sea or over it at its input (a cell the run held fixed, as the
///   map's rim): columns 1-4 carried down to 0 m, column 6 and on keep their input, so the cut is carried through the
///   ground only.
/// MUTATIONS (verifier's, each red here and surviving every other test): the sort dropped (index order); the inward
/// filter as `d[k] <= d[j]`; `free[i] &&` dropped from the pass's cells.
#[test]
fn the_carried_cut_runs_outward_only() {
    let c = 1.5625;
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    let pass = |gw: usize, gh: usize, s: &[f64], h: &mut [f64], belt: &[bool], free: &[bool]| {
        let env: Vec<f32> = belt.iter().map(|&b| if b { 1000.0 } else { 0.0 }).collect();
        let (zone, blank) = (vec![zone::FORELAND_BASIN; gw * gh], vec![0f32; gw * gh]);
        let inp = DissectInputs { gw, gh, world: false, cell_km: c, env_m: &env, zone: &zone, rise: &blank, sea: -1000.0, floor: -1000.0, m_per_unit: 1.0, rock: None };
        slope_away(h, s, free, &inp);
    };
    // Mirrored strip: column 15 the belt, cut from 100 m to 0 m; column x stands at 100 - (15 - x).
    let gw = 16;
    let s: Vec<f64> = (0..gw).map(|x| 100.0 - (15 - x) as f64).collect();
    let mut h = s.clone();
    h[15] = 0.0;
    let belt: Vec<bool> = (0..gw).map(|x| x == 15).collect();
    let free: Vec<bool> = (0..gw).map(|x| x < 15).collect();
    pass(gw, 1, &s, &mut h, &belt, &free);
    assert!((5..=14).all(|x| near(h[x], 0.0)), "mirrored: columns 5-14 carried down to the belt's cut floor: {h:?}");
    assert!(near(h[4], 4.625) && near(h[3], 50.5), "mirrored: the let-down: {} and {}", h[4], h[3]);
    assert!((0..=2).all(|x| h[x] == s[x]), "mirrored: 20 km past the toe and on: untouched: {h:?}");
    // A toe along a column: 2 columns x 5 rows, flat at 100 m, the belt's top cell cut to 0 m.
    let (gw, gh) = (2usize, 5usize);
    let s = vec![100f64; gw * gh];
    let mut h = s.clone();
    h[0] = 0.0;
    let belt: Vec<bool> = (0..gw * gh).map(|i| i % gw == 0).collect();
    let free: Vec<bool> = belt.iter().map(|&b| !b).collect();
    pass(gw, gh, &s, &mut h, &belt, &free);
    let col1: Vec<f64> = (0..gh).map(|y| h[y * gw + 1]).collect();
    assert!(near(col1[0], 0.0) && near(col1[1], 0.0), "rows 0 and 1 carry the cut: {col1:?}");
    assert!(col1[2..].iter().all(|&v| v == 100.0), "rows 2-4 are not carried sideways along the toe: {col1:?}");
    // The strip with column 5 not ground (never processed, its cut 0): under the sea, or over it at its input (a cell
    // the run held fixed, as the map's rim is). The second is what tells the pass's own `free` test apart.
    for col5 in [-1100.0, 95.0] {
        let gw = 16;
        let mut s: Vec<f64> = (0..gw).map(|x| 100.0 - x as f64).collect();
        s[5] = col5;
        let mut h = s.clone();
        h[0] = 0.0;
        let belt: Vec<bool> = (0..gw).map(|x| x == 0).collect();
        let free: Vec<bool> = (0..gw).map(|x| x > 0 && x != 5).collect();
        pass(gw, 1, &s, &mut h, &belt, &free);
        assert!((1..=4).all(|x| near(h[x], 0.0)), "column 5 at {col5}: columns 1-4 carried: {h:?}");
        assert!(h[5] == s[5] && (6..gw).all(|x| h[x] == s[x]), "column 5 at {col5}: nothing carried past it: {h:?}");
    }
}

/// Protects: the map's edge (Opus check 2026-12-21, owner "Fix both now"; the CB-8 README's section 15). On the
/// Python's flank with its rise, every cell zoned, each edge cell over the sea (the first row and the first and last
/// columns; the last row is the sea) ends at its input less its inward neighbour's cut (diagonally in at a corner), to
/// f32 rounding, and many move by over 1 m; the sea row keeps its value bit for bit; on a world map the side columns are
/// not edges, and the first row still takes the second's cut. Then `edges` alone on a 3 x 3 map, worked by hand: the
/// centre's cut of 500 against an edge at 100 with the floor at 10 leaves the edge at 10 (the floor), not -400; an edge
/// with no share, or under the sea, keeps its value; and an edge at 5, over the sea but under the floor, stays at 5
/// (`min(input, floor)` is its own height), never raised to the floor (verifier 2026-12-21). MUTATIONS: the call to `edges` dropped (the rim stands uncut); the
/// inward column as the cell's own (`inward(x, gw)` as `x`: the side columns stand uncut); the floor dropped
/// (`.max(s[i].min(inp.floor))` removed: -400).
#[test]
fn the_maps_edge_takes_its_inward_neighbours_cut() {
    let (s, r) = python_flank();
    let (gw, gh) = (48usize, 32usize);
    let env = vec![1000f32; s.len()];
    for world in [false, true] {
        let mut f = s.clone();
        run(&mut f, gw, gh, world, 1.5625, &env, &r);
        let mut over = 0;
        for i in 0..s.len() {
            let (x, y) = (i % gw, i / gw);
            if y + 1 == gh {
                assert!(f[i].to_bits() == s[i].to_bits(), "world {world}: the sea row moved at column {x}");
                continue;
            }
            let side = !world && (x == 0 || x + 1 == gw);
            if !(y == 0 || side) {
                continue;
            }
            let ix = if side { if x == 0 { 1 } else { gw - 2 } } else { x };
            let iy = if y == 0 { 1 } else { y };
            let j = iy * gw + ix;
            let want = (f64::from(s[i]) - (f64::from(s[j]) - f64::from(f[j]))).max(f64::from(s[i]).min(10.0));
            assert!((f64::from(f[i]) - want).abs() < 1e-3, "world {world}: edge ({y},{x}) is {} against {want}", f[i]);
            over += usize::from((f[i] - s[i]).abs() > 1.0);
        }
        assert!(over > if world { 30 } else { 60 }, "world {world}: {over} edge cells moved by over 1 m");
    }

    let mut f = vec![100f32; 9];
    let mut out = vec![0f32; 9];
    out[4] = 500.0;
    f[2] = -3.0;
    f[5] = 5.0;
    let s: Vec<f64> = f.iter().map(|&v| f64::from(v)).collect();
    let free: Vec<bool> = (0..9).map(|i| i == 4).collect();
    let mut w = vec![1.0; 9];
    w[6] = 0.0;
    let (blank, zone) = (vec![0f32; 9], vec![zone::FOLD_BELT; 9]);
    let inp = DissectInputs { gw: 3, gh: 3, world: false, cell_km: 1.5625, env_m: &blank, zone: &zone, rise: &blank, sea: 0.0, floor: 10.0, m_per_unit: 1.0, rock: None };
    edges(&mut f, &mut out, &s, &free, &w, &inp);
    assert_eq!((f[0], f[1], f[3], f[8]), (10.0, 10.0, 10.0, 10.0), "an edge cut to the floor: {f:?}");
    assert_eq!((out[0], f[2], f[6], f[4]), (90.0, -3.0, 100.0, 100.0), "its cut; the sea, no share and the centre kept: {f:?} {out:?}");
    assert_eq!((f[5], out[5]), (5.0, 0.0), "an edge under the floor is held, not raised to it: {f:?} {out:?}");
}

/// Protects: the map's edge is open to the run (owner "Fix both now", 2026-12-21; the CB-8 README's section 15). A
/// 16 x 12 ramp that does not vary east-west (each row one height, falling 50 m a row to the sea row at -50 m, each row
/// rising by the same amount), every cell zoned: each column drains straight down (a diagonal's drop is under the
/// straight one's), so on an open map every column erodes alike and the result does not vary east-west either, the
/// side columns and the first row included (`edges` copies the cut the column beside them took). With the rim read at
/// its uncut height the creep held column 1 above column 7 (and the rim itself stood uncut). And a rim cell under the
/// sea is still the ocean, read at the sea as one inside the map is: the same ramp with a second sea row under it (so
/// the first sea row is no longer the rim) ends the same, bit for bit. MUTATIONS: the creep's open rim dropped
/// (`else if open(j) { h[i] }` removed: column 1 stands over the others); `edges` not called; a rim under the sea opened
/// (`&& h[j] >= inp.sea` dropped from `open`: the last land row is no longer pulled toward the sea). The same ramp turned
/// a quarter (12 x 16, each column one height, the sea column the last) does not vary north-south, the first and last
/// rows included, so the open rim's row clause is held too (verifier 2026-12-21: `j / gw == 0 ||` dropped from `open`
/// survived the east-west ramp, whose side columns alone are tested there).
#[test]
fn the_maps_edge_is_open() {
    let gw = 16usize;
    let ramp = |gh: usize| -> (Vec<f32>, Vec<f32>) {
        let s = (0..gw * gh).map(|i| if i / gw >= 11 { -50.0 } else { (10 - i / gw) as f32 * 50.0 + 10.0 }).collect();
        let r = (0..gw * gh).map(|i| if i / gw >= 11 { 0.0 } else { (10 - i / gw) as f32 * 20.0 }).collect();
        (s, r)
    };
    let (s, r) = ramp(12);
    let gh = 12;
    let env = vec![1000f32; gw * 13];
    let mut f = s.clone();
    run(&mut f, gw, gh, false, 1.5625, &env[..gw * gh], &r);
    // The ocean rim, with the floor out of the way (under the sea), so the last land row is free to be pulled toward it.
    let zone = vec![zone::FOLD_BELT; gw * 13];
    let deep = |gh: usize| {
        let (mut f, r) = ramp(gh);
        dissect(&mut f, &DissectInputs { gw, gh, world: false, cell_km: 1.5625, env_m: &env[..gw * gh], zone: &zone[..gw * gh], rise: &r, sea: 0.0, floor: -1000.0, m_per_unit: 1.0, rock: None });
        f
    };
    let (a, b) = (deep(12), deep(13));
    assert!(a.iter().zip(&b).all(|(a, b)| a.to_bits() == b.to_bits()), "a rim row of ocean reads otherwise than one inside the map");
    let mut cut = 0.0f64;
    for y in 0..gh {
        let mid = f64::from(f[y * gw + 7]);
        cut = cut.max(f64::from(s[y * gw + 7]) - mid);
        for x in 0..gw {
            let v = f64::from(f[y * gw + x]);
            assert!((v - mid).abs() < 1e-3, "row {y}: column {x} ends at {v:.4} m, column 7 at {mid:.4} m");
        }
    }
    assert!(cut > 5.0, "the ramp erodes: largest cut {cut:.2} m");

    // The ramp turned a quarter: cell (y, x) of the 12 x 16 map is cell (x, y) of the 16 x 12 ramp.
    let (tw, th) = (gh, gw);
    let tr = |v: &[f32]| -> Vec<f32> { (0..tw * th).map(|i| v[(i % tw) * gw + i / tw]).collect() };
    let (st, rt) = (tr(&s), tr(&r));
    let mut ft = st.clone();
    run(&mut ft, tw, th, false, 1.5625, &env[..tw * th], &rt);
    for x in 0..tw {
        let mid = f64::from(ft[7 * tw + x]);
        for y in 0..th {
            let v = f64::from(ft[y * tw + x]);
            assert!((v - mid).abs() < 1e-3, "turned: column {x}: row {y} ends at {v:.4} m, row 7 at {mid:.4} m");
        }
    }
}

/// Protects: a world map erodes across its seam as anywhere else (`DissectInputs::world`: the router, the creep and D1
/// read across it). A 64 x 32 world map of 1.5625 km cells (no network grid, so nothing is anchored to column 0), its
/// surface periodic east-west with distinct heights (no flat, so the flood's ties decide nothing), eroded as drawn and
/// rolled by 21 columns: each result is the other rolled, to rounding (the areas are summed in another order).
/// MUTATIONS: the creep's west neighbour across the seam as none (`inp.world.then(|| i + gw - 1)` as `None`); the
/// router not wrapping (`if wrap {` as `if false {` in `neighbours`).
#[test]
fn a_world_map_erodes_the_same_across_its_seam() {
    let (gw, gh) = (64usize, 32usize);
    let surface = |shift: usize| -> (Vec<f32>, Vec<f32>) {
        let mut f = Vec::new();
        let mut r = Vec::new();
        for y in 0..gh {
            for x0 in 0..gw {
                let x = (x0 + shift) % gw;
                let a = std::f64::consts::TAU * x as f64 / gw as f64;
                let hash = ((x * 7919 + y * 104_729) % 1009) as f64 / 1009.0;
                let v = if y + 1 == gh { -50.0 } else { (31 - y) as f64 * 30.0 + 120.0 * a.sin() + 80.0 * (3.0 * a).cos() + 15.0 * hash + 200.0 };
                f.push(v as f32);
                r.push(if y + 1 == gh { 0.0 } else { (31 - y) as f32 * 12.0 });
            }
        }
        (f, r)
    };
    let env = vec![1000.0f32; gw * gh];
    let (mut a, ra) = surface(0);
    let (mut b, rb) = surface(21);
    run(&mut a, gw, gh, true, 1.5625, &env, &ra);
    run(&mut b, gw, gh, true, 1.5625, &env, &rb);
    let worst = (0..gw * gh)
        .map(|i| {
            let (x, y) = (i % gw, i / gw);
            (f64::from(a[y * gw + (x + 21) % gw]) - f64::from(b[i])).abs()
        })
        .fold(0.0, f64::max);
    assert!(worst < 1e-3, "the rolled map erodes differently by up to {worst} m");
    assert!((0..gw * gh).any(|i| a[i] != surface(0).0[i]), "the map erodes");
}

/// Protects: D8's nearest free block is the Python's (`scipy.ndimage.distance_transform_edt(~free, return_indices=True)`),
/// ties included: a 7 x 9 block grid with six free blocks placed so 9 blocks lie equally far from two or more, against
/// scipy's indices (printed 2026-12-20, scipy 1.x under Python 3.11); and on a 40 x 57 grid with 15 % of its blocks free
/// (a fixed hash), every block takes a free block at the least squared distance (brute force). MUTATIONS: either pass's
/// ties to the later (`d1 <= d2` as `d1 < d2`, in pass 1 and in pass 2, each alone); Maurer's removal test dropped (`<= 0`
/// as `<= i64::MAX`); each block answering itself.
#[test]
fn a_block_off_the_ground_takes_its_nearest_free_block_as_scipy_does() {
    let mut fb = vec![false; 7 * 9];
    for (y, x) in [(1, 1), (1, 5), (5, 1), (5, 5), (3, 8), (0, 3)] {
        fb[y * 9 + x] = true;
    }
    let scipy: [u32; 63] = [
        10, 10, 3, 3, 3, 14, 14, 14, 35, 10, 10, 10, 3, 14, 14, 14, 14, 35, 10, 10, 10, 3, 14, 14, 14, 35, 35, 10, 10, 10, 10, 14,
        14, 35, 35, 35, 46, 46, 46, 46, 50, 50, 50, 35, 35, 46, 46, 46, 46, 50, 50, 50, 50, 35, 46, 46, 46, 46, 50, 50, 50, 50, 35,
    ];
    assert_eq!(nearest_free(&fb, 9, 7), scipy.to_vec());

    let (bw, bh) = (57usize, 40usize);
    let fb: Vec<bool> = (0..bw * bh).map(|i| (i * 2_654_435_761 % 1_000_003) % 100 < 15).collect();
    let near = nearest_free(&fb, bw, bh);
    let d = |a: usize, b: usize| {
        let (dy, dx) = ((a / bw) as i64 - (b / bw) as i64, (a % bw) as i64 - (b % bw) as i64);
        dy * dy + dx * dx
    };
    for b in 0..bw * bh {
        let best = (0..bw * bh).filter(|&f| fb[f]).map(|f| d(b, f)).min().expect("a free block");
        assert!(fb[near[b] as usize] && d(b, near[b] as usize) == best, "block {b} takes {} at {}, the nearest is at {best}", near[b], d(b, near[b] as usize));
    }
    assert!(nearest_free(&[false; 6], 3, 2).iter().all(|&n| n == NONE), "no free block: none");
}

/// Protects: D10, the floor. No ground cell ends under the lower of its input height and the floor (10 m over the sea
/// here), however deep the run cuts: the land mask does not move. The flank's lowest land row stands 12-32 m over the
/// sea, so the floor binds there; a cell that starts under the floor stays under it. MUTATIONS: `fl` as
/// `inp.floor - 1e9` (the floor dropped); `fl` as `inp.floor` alone (a low cell lifted to it).
#[test]
fn no_cell_ends_under_the_floor() {
    let (s, r) = python_flank();
    let mut f = s.clone();
    run(&mut f, 48, 32, false, 0.78125, &vec![1000.0; s.len()], &r);
    let under = (0..s.len()).filter(|&i| s[i] >= 0.0 && f64::from(f[i]) < f64::from(s[i]).min(10.0) - 1e-4).count();
    assert_eq!(under, 0, "cells under the floor");
    assert!((0..s.len()).any(|i| s[i] > 10.0 && f[i] == 10.0), "the floor binds somewhere");

    // The floor is the lower of the two: a cell that starts under it (the last land row at 5 m) is held at its own
    // height, not lifted to the floor (the creep may add a little).
    let mut low = s.clone();
    for x in 0..48 {
        low[30 * 48 + x] = 5.0;
    }
    let mut f = low.clone();
    run(&mut f, 48, 32, false, 0.78125, &vec![1000.0; s.len()], &r);
    let top = (1..47).map(|x| f[30 * 48 + x]).fold(f32::MIN, f32::max);
    assert!(top < 9.0, "a cell under the floor ends at {top} m, lifted toward the floor");
}

/// Protects: D5's rise (`rise`). On a cell the join stands on its ground (land in `S0`, or the core whose ground with the
/// stamps off stands over the coast) the rise is `bare` less the join's ground at no envelope, `max(g, c0 + 0.25 (g -
/// c0))`; off its ground, and wherever `bare` is under that, 0. `S0` here is ten cells 0.0-0.9 with the sea share 0.3, so
/// the coast is 0.3 and `c0` 1/3 (the join's `coast_level`). MUTATIONS: `return 0.0` for off-ground as `bare` (an emerging
/// core rises); `COAST_FLOOR_SHARE`'s floor dropped (`g.max(..)` as `g`); `.max(0.0)` dropped (a negative rise).
#[test]
fn the_rise_stands_on_the_joins_ground() {
    let raw0: Vec<f32> = (0..10).map(|i| i as f32 / 10.0).collect();
    let under = vec![0.0f32, 0.5, 0.0, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9];
    let mut z = vec![zone::FOLD_BELT; 10];
    z[1] = zone::CORE; // under the sea in `S0`, its ground over the coast: on ground
    let ground = vec![0.1f32, 0.6, 0.1, 0.2, 0.5, 0.5, 0.6, 0.7, 0.8, 0.9];
    let bare = vec![0.9f32, 0.9, 0.9, 0.9, 0.8, 0.4, 0.6, 0.7, 0.8, 0.9];
    let r = rise(&raw0, &under, &ground, &z, 0.3, &bare);
    let c0 = 0.3 / 0.9;
    let close = |a: f32, b: f64| (f64::from(a) - b).abs() < 1e-6;
    assert!(close(r[0], 0.0) && close(r[2], 0.0), "off the ground (sea in S0, not the core): no rise, {r:?}");
    assert!(close(r[1], 0.9 - 0.6), "the core over the coast stands on its ground: {}", r[1]);
    // Cell 3: ground 0.2 under c0, so the join's ground is c0 + 0.25 (0.2 - c0).
    assert!(close(r[3], 0.9 - (c0 + 0.25 * (0.2 - c0))), "the coast floor: {}", r[3]);
    assert!(close(r[4], 0.3) && close(r[5], 0.0), "bare 0.8 on 0.5 rises 0.3; bare 0.4 on 0.5 rises nothing: {r:?}");
}

/// [`fade`] on a `gw` x `gh` map of 1.5625 km cells drawn in `zone`, `E` 1 000 m everywhere (the toe's fall 1, so the
/// zone's alone is read; the other inputs are not read).
fn fade_of(zone: &[u8], gw: usize, gh: usize, world: bool) -> Vec<f64> {
    fade_env(zone, &vec![1000f32; gw * gh], gw, gh, world)
}

/// [`fade`] on a `gw` x `gh` map of 1.5625 km cells drawn in `zone` with the envelope `env` (metres).
fn fade_env(zone: &[u8], env: &[f32], gw: usize, gh: usize, world: bool) -> Vec<f64> {
    let blank = vec![0f32; gw * gh];
    fade(&DissectInputs { gw, gh, world, cell_km: 1.5625, env_m: env, zone, rise: &blank, sea: 0.0, floor: 0.0, m_per_unit: 1.0, rock: None })
}

/// Protects: D12's fade (Ruling LA (ac)) as the specification states it, `1 - smoothstep(0, FADE_KM, d)` with `d` the
/// Euclidean distance in km from a cell's centre to the nearest zone cell's centre, `FADE_KM` 20. The numbers are worked
/// by hand from that formula at 1.5625 km cells, not read from the code: 1 on the zone; 0.982 643 127 one cell out
/// (1.5625 km); 0.546 813 965 six cells (9.375 km); 0.011 230 469 twelve (18.75 km); 0 thirteen (20.3125 km); 0.661 445
/// 618 at an offset of (3, 4) cells (7.8125 km: Euclidean, not the larger offset); 0 everywhere with no zone. On a world
/// map a zone on the first four columns fades into the last ones across the seam: 0.982 643 127 one cell west of column
/// 0, 0.768 066 406 four cells (6.25 km). MUTATIONS: `FADE_KM` 20.0 to 10.0; the smoothstep as a straight fall
/// (`1.0 - smoothstep(0.0, FADE_KM, ..)` as `(1.0 - .. / FADE_KM).max(0.0)`); the seam's padding dropped (`pad` 0 on a
/// world map).
#[test]
fn the_fade_falls_from_the_zones_edge_to_nothing_at_twenty_km() {
    let near = |a: f64, b: f64| (a - b).abs() < 1e-8;
    let (gw, gh) = (48usize, 8usize);
    let west: Vec<u8> = (0..gw * gh).map(|i| if i % gw < 16 { zone::FOLD_BELT } else { zone::NONE }).collect();
    let w = fade_of(&west, gw, gh, false);
    let row = |x: usize| w[4 * gw + x];
    assert!((0..16).all(|x| row(x) == 1.0), "a zone cell's share is 1");
    for (x, want) in [(16, 0.982_643_127_441_406_2), (21, 0.546_813_964_843_75), (27, 0.011_230_468_75), (28, 0.0), (47, 0.0)] {
        assert!(near(row(x), want), "column {x}: {} against {want}", row(x));
    }
    let mut one = vec![zone::NONE; 16 * 16];
    one[16 + 1] = zone::CORE;
    let w = fade_of(&one, 16, 16, false);
    assert!(near(w[4 * 16 + 5], 0.661_445_617_675_781_2), "a (3, 4) offset reads {}", w[4 * 16 + 5]);
    assert!(fade_of(&vec![zone::NONE; 16 * 16], 16, 16, false).iter().all(|&v| v == 0.0), "no zone, no share");

    let (gw, gh) = (64usize, 8usize);
    let first: Vec<u8> = (0..gw * gh).map(|i| if i % gw < 4 { zone::FOREARC } else { zone::NONE }).collect();
    let w = fade_of(&first, gw, gh, true);
    assert!(near(w[2 * gw + 63], 0.982_643_127_441_406_2) && near(w[2 * gw + 60], 0.768_066_406_25), "across the seam: {} and {}", w[2 * gw + 63], w[2 * gw + 60]);
    assert!(near(w[2 * gw + 4], 0.982_643_127_441_406_2), "and on its own side");

    // The toe's fall (owner "Fix both now", 2026-12-21): every cell zoned, the belt's ground (`E` over 10 m) on the
    // first 16 columns; it falls as the zone's edge does. Then the zone on the first 16 columns and the ground on the
    // first 8: the share is the product, column 8 0.982 643 127 (one cell past the toe, on the zone), column 16
    // 0.212 074 280 x 0.982 643 127 = 0.208 393 334 (nine cells past the toe, one past the zone's edge), 0 from column
    // 21 (13 cells past the toe), though the zone's own share there is still 0.546 813 965.
    let (gw, gh) = (48usize, 8usize);
    let all = vec![zone::FOREARC; gw * gh];
    let env: Vec<f32> = (0..gw * gh).map(|i| if i % gw < 16 { 1000.0 } else { 0.0 }).collect();
    let w = fade_env(&all, &env, gw, gh, false);
    assert!((0..16).all(|x| w[4 * gw + x] == 1.0), "the belt's ground in a zone keeps a share of 1");
    for (x, want) in [(16, 0.982_643_127_441_406_2), (21, 0.546_813_964_843_75), (27, 0.011_230_468_75), (28, 0.0)] {
        assert!(near(w[4 * gw + x], want), "toe, column {x}: {} against {want}", w[4 * gw + x]);
    }
    let env: Vec<f32> = (0..gw * gh).map(|i| if i % gw < 8 { 1000.0 } else { 0.0 }).collect();
    let w = fade_env(&west, &env, gw, gh, false);
    for (x, want) in [(7, 1.0), (8, 0.982_643_127_441_406_2), (16, 0.208_393_333_537_969_74), (21, 0.0)] {
        assert!(near(w[4 * gw + x], want), "product, column {x}: {} against {want}", w[4 * gw + x]);
    }
}

/// Protects: D1 and D12 in [`dissect`] (Ruling LA (ac)), on the Python's flank with no rise (every cut is the erosion's
/// own) and a zone on its west third (columns 0-15). Every cell 20 km or more from the zone (column 28 on) keeps its value
/// bit for bit, though `E` stands over the toe there; the zone is cut by tens of metres; and in the fade `K` and `D` are
/// scaled by the cell's share, so column 27 (a share of 0.011, beside the flank's trough at column 24, where the area is
/// largest) moves by under 2.5 % of the zone's median cut (a judgement: about twice its share, as it drains toward
/// cells the zone's cut lowered; measured 2026-12-20: 2.3 m against a median of 159 m, and 1.49 m against 158 m since
/// the sea's base level reads the flank's sea row at the sea, so the bound went from 5 % to 2.5 % to keep `D` unscaled
/// red). And a cell 20 km or more from
/// every zone is fixed whatever its envelope, so it drains nothing into the run: with the zone on the flank's lower rows
/// (24-31) and the rise on, the upland 20 km or more above it (rows 1-11) drains toward the zone, and the run is the same
/// bit for bit when `E` there is dropped under the toe. MUTATIONS: the fade dropped from D1's ground (`&& fade[i] > 0.0`
/// removed: the upland's area reaches the zone; with no rise and no share, the far cells themselves stay put); `K`
/// unscaled (`kdt * w[i] * am[i]` as `kdt * am[i]`: 188 m); `D` unscaled (`a_creep * w[i] *` as `a_creep *`: 16 m
/// before the sea's base level, 7.2 m since).
#[test]
fn it_carves_only_inside_the_zones_and_fades_out_beyond() {
    let (s, _) = python_flank();
    let (gw, gh) = (48usize, 32usize);
    let (rise, env) = (vec![0f32; s.len()], vec![1000f32; s.len()]);
    let west: Vec<u8> = (0..gw * gh).map(|i| if i % gw < 16 { zone::FOLD_BELT } else { zone::NONE }).collect();
    let mut f = s.clone();
    run_zoned(&mut f, gw, gh, false, 1.5625, &env, &rise, &west);
    for i in (0..s.len()).filter(|&i| i % gw >= 28) {
        assert!(f[i].to_bits() == s[i].to_bits(), "({}, {}) is 20 km or more from the zone and moved: {} to {}", i / gw, i % gw, s[i], f[i]);
    }
    let cut = |x: usize, y: usize| f64::from(s[y * gw + x]) - f64::from(f[y * gw + x]);
    let mut zone_cut: Vec<f64> = (1..gh - 1).flat_map(|y| (1..16).map(move |x| (x, y))).map(|(x, y)| cut(x, y)).collect();
    zone_cut.sort_by(f64::total_cmp);
    let median = zone_cut[zone_cut.len() / 2];
    let edge = (1..gh - 1).map(|y| cut(27, y).abs()).fold(0.0, f64::max);
    println!("CB-8 fade: the zone cut by a median of {median:.1} m; column 27 (share 0.011) moves by at most {edge:.4} m");
    assert!(median > 20.0, "the zone is eroded: median cut {median:.1} m");
    assert!(edge < 0.025 * median, "column 27 carries 0.011 of the erosion and moved by {edge:.3} m (zone median {median:.1} m)");

    let (s, r) = python_flank();
    let south: Vec<u8> = (0..gw * gh).map(|i| if i / gw >= 24 { zone::FOLD_BELT } else { zone::NONE }).collect();
    let low: Vec<f32> = (0..gw * gh).map(|i| if i / gw <= 11 { 5.0 } else { 1000.0 }).collect();
    let (mut a, mut b) = (s.clone(), s.clone());
    run_zoned(&mut a, gw, gh, false, 1.5625, &env, &r, &south);
    run_zoned(&mut b, gw, gh, false, 1.5625, &low, &r, &south);
    assert!(a.iter().zip(&s).any(|(x, y)| x != y), "the zone erodes");
    let differ = a.iter().zip(&b).filter(|(x, y)| x.to_bits() != y.to_bits()).count();
    assert_eq!(differ, 0, "the far upland's envelope reached the run: {differ} cells differ");
}

/// Protects: the must-never "read anything but its inputs": the same inputs erode to the same bits on one thread and on
/// many (the router is sequential; the creep, the network grid's means and its interpolation run in parallel per cell).
#[test]
fn it_erodes_the_same_on_one_thread_and_many() {
    let (s, r) = python_flank();
    let env = vec![1000.0f32; s.len()];
    let go = || {
        let mut f = s.clone();
        run(&mut f, 48, 32, false, 0.390625, &env, &r);
        f
    };
    let one = rayon::ThreadPoolBuilder::new().num_threads(1).build().expect("a one-thread pool").install(go);
    let many = go();
    assert!(one.iter().zip(&many).all(|(a, b)| a.to_bits() == b.to_bits()), "the thread count changed a cell");
}

/// Protects: D1's "at or over the sea" (the verifier's V1, 2026-12-20): a cell standing exactly at the sea level is the
/// belt's ground, as the specification states; a cell under it is not, nor one on the map's edge. MUTATION: `>= inp.sea`
/// as `> inp.sea`.
#[test]
fn a_cell_at_the_sea_level_is_ground() {
    let mut f = vec![100f32; 25];
    (f[12], f[13]) = (0.0, -1.0);
    let (env, zone, rise) = (vec![1000f32; 25], vec![zone::FOLD_BELT; 25], vec![0f32; 25]);
    let inp = DissectInputs { gw: 5, gh: 5, world: false, cell_km: 1.5625, env_m: &env, zone: &zone, rise: &rise, sea: 0.0, floor: 0.0, m_per_unit: 1.0, rock: None };
    let g = ground(&f, &inp, &[1.0; 25]);
    assert!(g[12], "a cell at the sea level is ground");
    assert!(!g[13] && !g[0] && g[6], "under the sea, on the edge: not ground; over the sea inside: ground");
}

/// Protects: D2 with D12's share and the sea's base level (Ruling LA (ag) (1)), on one cell where the step can be worked
/// by hand: a 3 x 3 map of 100 km cells (no network grid; creep `0.5 / 120 / 100²` a step, about 0.1 m in all here), the
/// centre at 100 m with a share of 0.5 draining to its south-west corner, the other neighbours at 1 000 m, no rise, the
/// floor at 0 m. Each step is `h' = h / (1 + f)` with `f = (2 / 120) * 0.5 * 100 / (100 * sqrt 2)` = 0.005 893, so after
/// 120 steps `h` = 100 / 1.005 893^120 = 49.41 m (worked by hand, plus the creep's tenth of a metre). The corner is
/// first at 0 m (land at the sea), then at -2 000 m (the ocean): a receiver in the sea stands at the sea, so both read
/// the same. Then the ocean is the centre's west neighbour (its receiver, and a neighbour its creep reads) at -1 m and at
/// -2 000 m: both read the sea, so the centre ends bit for bit the same. MUTATIONS: the share squared (`kdt * w[i] * am[i]`
/// as `kdt * w[i] * w[i] * am[i]`: 70.25 m, the verifier's surviving mutant); the ocean read at its floor (`h[r].max(inp.sea)`
/// as `h[r]`: the centre is pulled to the floor, 0 m); the creep reading the ocean at its floor (`h[j].max(inp.sea)` as
/// `h[j]` in the creep: the two west cases differ).
#[test]
fn a_share_scales_k_and_the_ocean_stands_at_the_sea() {
    for corner in [0f32, -2000.0] {
        let mut f = vec![1000f32; 9];
        (f[0], f[4]) = (corner, 100.0);
        let (env, zone, rise) = (vec![1000f32; 9], vec![zone::FOLD_BELT; 9], vec![0f32; 9]);
        let inp = DissectInputs { gw: 3, gh: 3, world: false, cell_km: 100.0, env_m: &env, zone: &zone, rise: &rise, sea: 0.0, floor: 0.0, m_per_unit: 1.0, rock: None };
        let mut w = vec![0.0; 9];
        w[4] = 0.5;
        erode(&mut f, &inp, &w);
        println!("CB-8 one cell, share 0.5, corner at {corner} m: {:.3} m (by hand 49.41 m plus the creep)", f[4]);
        assert!((f64::from(f[4]) - 49.41).abs() < 0.3, "corner at {corner} m: the centre ends at {} m, by hand 49.41 m", f[4]);
        assert!(f[0].to_bits() == corner.to_bits(), "the corner is fixed");
    }
    let west = [-1f32, -2000.0].map(|sea_floor| {
        let mut f = vec![1000f32; 9];
        (f[3], f[4]) = (sea_floor, 100.0);
        let (env, zone, rise) = (vec![1000f32; 9], vec![zone::FOLD_BELT; 9], vec![0f32; 9]);
        let inp = DissectInputs { gw: 3, gh: 3, world: false, cell_km: 100.0, env_m: &env, zone: &zone, rise: &rise, sea: 0.0, floor: 0.0, m_per_unit: 1.0, rock: None };
        let mut w = vec![0.0; 9];
        w[4] = 0.5;
        erode(&mut f, &inp, &w);
        f[4]
    });
    println!("CB-8 one cell, the ocean to the west at -1 m and -2000 m: {:.4} m and {:.4} m", west[0], west[1]);
    assert!(west[0].to_bits() == west[1].to_bits() && west[0] > 1.0, "the ocean's depth reaches the centre: {west:?}");
}

/// The 4-neighbour priority flood of the finished world's lake rule (`cartalith_civ::build_water_bodies`), from the map's
/// edge: each cell's fill, the level water stands to there. Test-only.
fn flood_from_edge(h: &[f32], gw: usize, gh: usize) -> Vec<f64> {
    let mut fill: Vec<f64> = h.iter().map(|&v| f64::from(v)).collect();
    let mut done = vec![false; h.len()];
    let mut heap = BinaryHeap::new();
    for i in (0..h.len()).filter(|&i| i % gw == 0 || i % gw + 1 == gw || i / gw == 0 || i / gw + 1 == gh) {
        done[i] = true;
        heap.push(Reverse((key(fill[i]), i)));
    }
    while let Some(Reverse((_, i))) = heap.pop() {
        for (j, _) in neighbours(i, gw, gh, false).filter(|&(_, d)| !d) {
            if !done[j] {
                done[j] = true;
                fill[j] = fill[j].max(fill[i]);
                heap.push(Reverse((key(fill[j]), j)));
            }
        }
    }
    fill
}

/// Protects: D13 (Ruling LA (ae)): an inland hollow under the sea is crossed at its spill, not used as a destination. A
/// 40 x 40 map of 1.5625 km cells, all zoned, sea 0, floor 10 m, no rise: the ocean along the last row (-50 m), a 3 x 3
/// hollow at -100 m in the middle of a bowl rising 25 m a cell from it, and a notch south from the hollow to the ocean
/// whose top (60 m) is the hollow's spill. Read with the lake rule's flood from the edge: the land pooled with the hollow
/// (filled over 0.5 m and connected to it) after the run is no more than before it (none), so the carving left no
/// valley under the spill to pool, where the 1 600 km 483920 build's router carved its network toward
/// three such hollows and left a 3 703 km² dendritic lake; and the hollow keeps its cells bit for bit. MUTATIONS: no
/// hollow routed (`let lake = inland(..)` as `vec![false; n]`: the hollow is a destination again); the lake read at its
/// floor (`h[i as usize] = router.fill[i as usize]` as `= s[i as usize]`).
#[test]
fn an_inland_hollow_is_crossed_at_its_spill() {
    let (gw, gh) = (40usize, 40usize);
    let jitter = |x: usize, y: usize| ((7 * x + 13 * y) % 11) as f64 * 0.5;
    let s: Vec<f32> = (0..gw * gh)
        .map(|i| {
            let (x, y) = (i % gw, i / gw);
            let r = ((x as f64 - 19.0).powi(2) + (y as f64 - 19.0).powi(2)).sqrt();
            (if y + 1 == gh {
                -50.0
            } else if (18..=20).contains(&x) && (18..=20).contains(&y) {
                -100.0
            } else if x == 19 && y > 20 {
                60.0 - 2.0 * (y - 21) as f64 + jitter(x, y) * 0.1
            } else {
                20.0 + 25.0 * r + jitter(x, y)
            }) as f32
        })
        .collect();
    let (env, zone, rise) = (vec![1000f32; s.len()], vec![zone::FOLD_BELT; s.len()], vec![0f32; s.len()]);
    // The land the lake rule pools with the hollow: the 4-connected region of cells under the sea or filled over 0.5 m
    // that holds the hollow's centre, less the cells under the sea. (The run's other closed pits, which the engine's
    // late breach takes, are not the hollow's and are not read.)
    let pooled = |h: &[f32]| {
        let fill = flood_from_edge(h, gw, gh);
        let wet = |i: usize| h[i] < 0.0 || fill[i] - f64::from(h[i]) > 0.5;
        let (mut seen, mut stack, mut land) = (vec![false; h.len()], vec![19 * gw + 19], 0);
        seen[19 * gw + 19] = true;
        while let Some(i) = stack.pop() {
            land += usize::from(h[i] >= 0.0);
            for (j, _) in neighbours(i, gw, gh, false).filter(|&(_, d)| !d) {
                if !seen[j] && wet(j) {
                    seen[j] = true;
                    stack.push(j);
                }
            }
        }
        land
    };
    let mut f = s.clone();
    dissect(&mut f, &DissectInputs { gw, gh, world: false, cell_km: 1.5625, env_m: &env, zone: &zone, rise: &rise, sea: 0.0, floor: 10.0, m_per_unit: 1.0, rock: None });
    let (before, after) = (pooled(&s), pooled(&f));
    println!("CB-8 inland hollow: land pooled with the hollow {before} cells before the run, {after} after");
    assert!((0..s.len()).filter(|&i| s[i] == -100.0).all(|i| f[i].to_bits() == s[i].to_bits()), "the hollow keeps its cells");
    assert!(f.iter().zip(&s).any(|(a, b)| a != b), "the bowl erodes");
    assert!(after <= before, "the run left {after} land cells in a closed depression, {before} before it");
}

/// Protects: D13's ocean is the finished world's (`cartalith_civ::build_water_bodies`): on a region every 4-connected
/// component under the sea that touches the map's edge, or the largest where none does; on a world map the largest
/// alone, whatever it touches. MUTATIONS: 8-connected (`.filter(|&(_, diag)| !diag)` dropped: the diagonal cell joins
/// the edge's ocean); the region's fallback dropped (`if !world && edge.contains(&true) { edge }` as `if !world { edge }`:
/// no ocean, every pool inland); a world map read as a region (`!world &&` dropped from that choice: its edge-touching
/// pool is the ocean).
#[test]
fn the_ocean_is_the_water_bodies_ocean() {
    let map = |wet: &[(usize, usize)]| -> Vec<f32> {
        let mut f = vec![10f32; 64];
        for &(y, x) in wet {
            f[y * 8 + x] = -5.0;
        }
        f
    };
    let at = |v: &[bool], y: usize, x: usize| v[y * 8 + x];
    let region = inland(&map(&[(0, 0), (1, 1), (4, 4)]), 8, 8, 0.0, false);
    assert!(!at(&region, 0, 0) && at(&region, 1, 1) && at(&region, 4, 4), "the edge's pool is the ocean, a diagonal cell is not part of it");
    let shut = inland(&map(&[(2, 2), (2, 3), (2, 4), (5, 5)]), 8, 8, 0.0, false);
    assert!(!at(&shut, 2, 3) && at(&shut, 5, 5), "none at the edge: the largest is the ocean");
    let world = inland(&map(&[(3, 0), (3, 1), (5, 5)]), 8, 8, 0.0, true);
    assert!(!at(&world, 3, 0) && !at(&world, 3, 1) && at(&world, 5, 5), "a world map: the largest");
    let world = inland(&map(&[(0, 3), (3, 0), (5, 4), (5, 5), (6, 5)]), 8, 8, 0.0, true);
    assert!(at(&world, 0, 3) && at(&world, 3, 0) && !at(&world, 5, 5), "a world map: neither the first row nor the side column makes an ocean");
    assert!(inland(&map(&[]), 8, 8, 0.0, false).iter().all(|&v| !v), "no sea, no hollow");
}

/// Protects: D13 on a world map through [`dissect`] itself, not only [`inland`]: a hollow straddling the seam is an
/// inland hollow (the largest pool, the ocean along the last row, is the only ocean), so the map erodes the same rolled
/// by 21 columns, the hollow then in the middle. A 64 x 32 world map of 1.5625 km cells (no network grid), its surface
/// periodic and distinct as `a_world_map_erodes_the_same_across_its_seam`'s, with a 3 x 3 hollow at -100 m (cells a
/// tenth of a metre apart, so the flood's ties decide nothing) on columns 63, 0 and 1. Read as a region, the hollow
/// touches the map's edge and is ocean: the run carves down to it as a base level of 0 m and not across its spill.
/// MUTATION: the call site's world read as a region (`inland(field, gw, gh, inp.sea, inp.world)` as `.., false)`), which
/// survived CB-8's verifier (2026-12-20).
#[test]
fn a_world_maps_hollow_on_the_seam_is_inland() {
    let (gw, gh) = (64usize, 32usize);
    let surface = |shift: usize| -> (Vec<f32>, Vec<f32>) {
        let (mut f, mut r) = (Vec::new(), Vec::new());
        for y in 0..gh {
            for x0 in 0..gw {
                let x = (x0 + shift) % gw;
                let a = std::f64::consts::TAU * x as f64 / gw as f64;
                let hash = ((x * 7919 + y * 104_729) % 1009) as f64 / 1009.0;
                let seam = (x + 1) % gw;
                let v = if y + 1 == gh {
                    -50.0
                } else if seam <= 2 && (10..=12).contains(&y) {
                    -100.0 - 0.1 * (seam * 3 + y - 10) as f64
                } else {
                    (31 - y) as f64 * 30.0 + 120.0 * a.sin() + 80.0 * (3.0 * a).cos() + 15.0 * hash + 200.0
                };
                f.push(v as f32);
                r.push(if v < 0.0 { 0.0 } else { (31 - y) as f32 * 12.0 });
            }
        }
        (f, r)
    };
    let env = vec![1000.0f32; gw * gh];
    let (mut a, ra) = surface(0);
    let (mut b, rb) = surface(21);
    run(&mut a, gw, gh, true, 1.5625, &env, &ra);
    run(&mut b, gw, gh, true, 1.5625, &env, &rb);
    let worst = (0..gw * gh)
        .map(|i| {
            let (x, y) = (i % gw, i / gw);
            (f64::from(a[y * gw + (x + 21) % gw]) - f64::from(b[i])).abs()
        })
        .fold(0.0, f64::max);
    assert!(worst < 1e-3, "the map with its hollow on the seam erodes differently rolled, by up to {worst} m");
    assert!((0..gw * gh).filter(|&i| surface(0).0[i] == -100.0).all(|i| a[i] == -100.0), "the hollow keeps its cells");
}

/// Protects: D13's lake level is found again each step as its outlet is cut (the per-step reset of every lake cell to
/// its own floor before the routing). `an_inland_hollow_is_crossed_at_its_spill`'s bowl and notch, the notch's top
/// (the spill) at 60 m, with the land south of the bowl a 2 000 m wall either side of the notch, so the bowl drains only
/// through the hollow and the notch: the notch is cut down from the ocean toward the floor (10 m), so the lake's level
/// falls with it and the bowl beside the hollow, graded to that level, is cut under the first spill. Held at the first
/// level instead (the reset dropped: the routing then starts each step from the last step's level, and a level never
/// falls), no cell beside the hollow goes under it. MUTATION: the reset dropped (`h[i as usize] = s[i as usize];` before
/// `router.route(&h)` deleted), which survived CB-8's verifier (2026-12-20).
#[test]
fn a_lakes_spill_falls_as_its_outlet_is_cut() {
    let (gw, gh) = (40usize, 40usize);
    let jitter = |x: usize, y: usize| ((7 * x + 13 * y) % 11) as f64 * 0.5;
    let s: Vec<f32> = (0..gw * gh)
        .map(|i| {
            let (x, y) = (i % gw, i / gw);
            let r = ((x as f64 - 19.0).powi(2) + (y as f64 - 19.0).powi(2)).sqrt();
            (if y + 1 == gh {
                -50.0
            } else if (18..=20).contains(&x) && (18..=20).contains(&y) {
                -100.0
            } else if x == 19 && y > 20 {
                60.0 - 2.0 * (y - 21) as f64 + jitter(x, y) * 0.1
            } else if y > 20 {
                2000.0 + jitter(x, y)
            } else {
                20.0 + 25.0 * r + jitter(x, y)
            }) as f32
        })
        .collect();
    let (env, zone, rise) = (vec![1000f32; s.len()], vec![zone::FOLD_BELT; s.len()], vec![0f32; s.len()]);
    let mut f = s.clone();
    dissect(&mut f, &DissectInputs { gw, gh, world: false, cell_km: 1.5625, env_m: &env, zone: &zone, rise: &rise, sea: 0.0, floor: 10.0, m_per_unit: 1.0, rock: None });
    // The bowl's cells beside the hollow (4-neighbours of it, off the notch's column).
    let beside: Vec<usize> = (0..s.len())
        .filter(|&i| {
            let (x, y) = (i % gw, i / gw);
            s[i] > 0.0 && x != 19 && neighbours(i, gw, gh, false).any(|(j, d)| !d && s[j] == -100.0) && y < 21
        })
        .collect();
    let low = beside.iter().map(|&i| f64::from(f[i])).fold(f64::INFINITY, f64::min);
    let notch = f64::from(f[21 * gw + 19]);
    println!("CB-8 lake spill: notch top {notch:.1} m after the run; lowest cell beside the hollow {low:.1} m (first spill 60 m)");
    assert!(notch < 50.0, "the notch is cut: its top stands at {notch} m");
    assert!(low < 55.0, "the bowl beside the hollow is graded to the falling lake: lowest {low} m, first spill 60 m");
}

/// Protects: CB-7's G-R15 block read ([`RockNet`], Ruling LA (af) (3)) on a 16 x 8 map of 4-cell blocks: `ln f` of ln 4
/// on the left half and 0 on the right reads 4 and 1 (within 1e-12) a block and more from the contact and steps across
/// it over a block's width, never more than a quarter of ln 4 between two cells (no one-cell line along a contact); a
/// one-cell speck of ln 4 among 16 moves its own cell's factor by at most `exp(ln 4 / 16)`; with ground on the left half
/// alone, the right blocks take their nearest ground block's mean, so every ground cell reads 4. MUTATIONS: the block
/// mean's divisor dropped (`/ f64::from(self.count[j as usize])`); the nearest block ignored (`sum[j]` read at the
/// block's own index); the bilinear read dropped (`wx` and `wy` read as 0).
#[test]
fn the_rock_factor_is_read_at_the_networks_blocks() {
    let (gw, gh, k) = (16usize, 8usize, 4usize);
    let all: Vec<u32> = (0..(gw * gh) as u32).collect();
    let l4 = 4f64.ln();
    let net = RockNet::new(&all, gw, gh, k);
    let half: Vec<f64> = (0..gw * gh).map(|i| if i % gw < 8 { l4 } else { 0.0 }).collect();
    let mut f = vec![0.0; gw * gh];
    net.factor(&half, &all, gw, &mut f);
    for y in 0..gh {
        for x in 0..gw {
            let v = f[y * gw + x];
            if x <= 5 {
                assert!((v - 4.0).abs() < 1e-12, "({x}, {y}) reads {v}");
            } else if x >= 10 {
                assert!((v - 1.0).abs() < 1e-12, "({x}, {y}) reads {v}");
            }
            if x > 0 {
                let d = (v.ln() - f[y * gw + x - 1].ln()).abs();
                assert!(d <= 0.25 * l4 + 1e-12, "a step of {d} at ({x}, {y})");
            }
        }
    }
    let mut speck = vec![0.0; gw * gh];
    speck[5 * gw + 13] = l4;
    net.factor(&speck, &all, gw, &mut f);
    assert!(f[5 * gw + 13] <= (l4 / 16.0).exp() + 1e-12, "the speck's own cell reads {}", f[5 * gw + 13]);
    let left: Vec<u32> = all.iter().copied().filter(|&i| (i as usize) % gw < 8).collect();
    let net = RockNet::new(&left, gw, gh, k);
    let mut f = vec![0.0; gw * gh];
    net.factor(&half, &left, gw, &mut f);
    assert!(left.iter().all(|&i| (f[i as usize] - 4.0).abs() < 1e-12), "every ground cell reads 4: {:?}", &f[..gw]);
}
