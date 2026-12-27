//! **One step of a world-scale zoom tile, timed on a phone and on the PC** (measurement only, 2026-12-27; it tests the
//! scaled estimates of `docs/evidence/world-scale-preanalysis-2026-12-27/README.md` sections 6.1 and 6.2).
//!
//! `make <dir>` (PC) generates one real world with the app's defaults and cuts parent windows out of it. `run ...` (PC and
//! phone) reads a window, upsamples it to a tile and times a stand-in tile chain built only from **existing public
//! kernels**: upsample and noise, the pinned refreshed stream-power solve, the ice kernel, the parent-mean correction, the
//! breach, the river trace and the graded carve. A digest of the tile's bits is printed after every stage, so two devices can
//! be compared.
//!
//! **What it must never do:** be called by product code, or be read as the tile generator (WS-1). The upsample is a
//! restatement of `tests/render_it/zr0_refine.rs`'s non-overshooting cubic; the noise band and the mean correction are
//! stand-ins with labelled judgement constants; no trunk is pinned, no inflow area is seeded (no public refreshed kernel
//! takes `pinned` and `area_seed` together), no volcano or crater is re-stamped and nothing is encoded.
//!
//! Protects: nothing (a measurement harness, not a test).
//!
//! ```text
//! cargo run --release -p cartalith-godot --example ws_tile_timing -- make <dir>
//! ws_tile_timing run <window file> <routings> <jobs> <threads> <reps> [sustain seconds]
//! ```

/// The app's parameter table, included by path (the crate is a `cdylib`, so an example cannot link it).
#[allow(dead_code)]
#[path = "../src/params.rs"]
mod params;

use cartalith_erosion::{
    glacial_kernel_rows, stream_power_kernel_pinned_refreshed, GlacialParams, StreamPowerParams,
};
use cartalith_hydrology as hy;
use std::num::NonZeroUsize;
use std::time::Instant;

/// The one world seed measured (the pre-analysis's section 5 seed).
const SEED: i32 = 24601;
/// The parent world: the New World dialog's 2K region grid at 800 km, so one parent cell is 391 m and a 4x tile cell is
/// 98 m (the pre-analysis's ladder row "800 km", level 1).
const GW: usize = 2048;
/// Rows of the parent world (2K region frame, as `device_stage_bench` uses).
const GH: usize = 1311;
/// Width of the parent world, km.
const WIDTH_KM: f64 = 800.0;
/// Tile cells per parent cell ("4x a step").
const REFINE: usize = 4;
/// The plan's margin in tile cells (pre-analysis section 5.2, arms A3 and A3s).
const MARGIN: usize = 32;
/// Parent cells kept outside the tile window so the cubic has its outer taps.
const PAD: usize = 3;
/// The owner's bar: a tile must hold the detail of a native map this wide on the New World grid (`GW` x `GH`), 98 m a
/// cell. The river threshold and the drawn width are that map's, not the small tile's own, which would give a 512 tile
/// eight times the channels and a valley three and a half times wider.
const NATIVE_KM: f64 = 200.0;
/// File tag of a window file.
const MAGIC: f64 = 0x5753_5431 as f64;
/// Noise amplitude of each upsampling octave as a share of the parent's local height range (judgement: enough to give the
/// routing ground that is not a smooth cubic; not the FG amplitude law).
const BAND_SHARE: f64 = 0.25;

/// FNV-1a over `f32` bit patterns: the digest that says two devices computed the same tile.
fn fnv(v: impl IntoIterator<Item = u32>) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for x in v {
        for b in x.to_le_bytes() {
            h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
        }
    }
    h
}
/// The digest of a float field.
fn dg(f: &[f32]) -> u64 {
    fnv(f.iter().map(|v| v.to_bits()))
}

/// The parent window of one tile and the world figures a tile inherits. Everything a tile chain reads.
#[derive(Clone, Default)]
struct Window {
    /// Tile side without margin.
    tile: usize,
    /// Parent window side, `(tile + 2*MARGIN)/REFINE + 2*PAD`.
    q: usize,
    /// Scalars, in the order [`Window::write`] lists them.
    s: Vec<f64>,
    /// Height, stress, resistance, rain, temperature over the parent window.
    f: [Vec<f32>; 5],
    /// Latitude of each parent row, degrees.
    lat: Vec<f64>,
}

impl Window {
    /// Writes the window as little-endian `f64`/`f32` blocks.
    fn write(&self, path: &std::path::Path) {
        let mut b = Vec::new();
        for v in [MAGIC, self.tile as f64, self.q as f64, self.s.len() as f64]
            .into_iter()
            .chain(self.s.iter().copied())
            .chain(self.lat.iter().copied())
        {
            b.extend_from_slice(&v.to_le_bytes());
        }
        for f in &self.f {
            for v in f {
                b.extend_from_slice(&v.to_le_bytes());
            }
        }
        std::fs::write(path, b).expect("write window");
    }
    /// Reads [`Window::write`]'s format; fails loudly on a foreign file.
    fn read(path: &str) -> Window {
        let b = std::fs::read(path).expect("read window");
        let mut at = 0usize;
        let mut d = || {
            let v = f64::from_le_bytes(b[at..at + 8].try_into().unwrap());
            at += 8;
            v
        };
        assert_eq!(d(), MAGIC, "not a window file");
        let (tile, q, ns) = (d() as usize, d() as usize, d() as usize);
        let s = (0..ns).map(|_| d()).collect();
        let lat = (0..q).map(|_| d()).collect();
        let mut floats = b[at..]
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes(c.try_into().unwrap()));
        let f = [(); 5].map(|_| floats.by_ref().take(q * q).collect::<Vec<f32>>());
        assert!(f.iter().all(|v| v.len() == q * q), "short window file");
        Window { tile, q, s, f, lat }
    }
}

/// Generates the parent world and writes a mountain and a plain window for tiles of 512 and 1,024 cells. PC only.
fn make(dir: &str) {
    let mut p = params::defaults();
    p.gw = GW;
    p.gh = GH;
    p.tect.seed = SEED;
    p.map_width_km = WIDTH_KM;
    cartalith_engine::resolve_peak(&mut p); // as `WorldGen::generate_sized`
    let t = Instant::now();
    let ws = cartalith_engine::generate_terrain(&p);
    println!("world {GW}x{GH} {WIDTH_KM} km seed {SEED}: generated in {:.1} s, sea {} peak {} m field digest {:016x}", t.elapsed().as_secs_f64(), ws.sea_level, p.peak_m, dg(&ws.field));

    // Both places are chosen on the large (1,024-tile) window; the 512 window is centred on the same point.
    let big = (1024 + 2 * MARGIN) / REFINE;
    let sea = ws.sea_level as f32;
    let (mut mountain, mut plain) = ((f64::MIN, 0, 0), (f64::MAX, 0, 0));
    for y0 in (PAD..GH - big - PAD).step_by(16) {
        for x0 in (PAD..GW - big - PAD).step_by(16) {
            let (mut land, mut slope) = (0usize, 0.0f64);
            for y in y0..y0 + big {
                for x in x0..x0 + big {
                    let i = y * GW + x;
                    land += (ws.field[i] >= sea) as usize;
                    slope += (ws.field[i + 1] - ws.field[i]).abs() as f64
                        + (ws.field[i + GW] - ws.field[i]).abs() as f64;
                }
            }
            if land * 100 < big * big * 95 {
                continue;
            }
            let c = (x0 + big / 2, y0 + big / 2);
            if slope > mountain.0 {
                mountain = (slope, c.0, c.1);
            }
            if slope < plain.0 {
                plain = (slope, c.0, c.1);
            }
        }
    }
    assert!(
        mountain.0 > f64::MIN && plain.0 < f64::MAX,
        "no window is 95 % land"
    );

    let mpu = p.peak_m / (1.0 - ws.sea_level);
    for (kind, (_, cx, cy)) in [("mountain", mountain), ("plain", plain)] {
        for tile in [512usize, 1024] {
            let q = (tile + 2 * MARGIN) / REFINE + 2 * PAD;
            let (x0, y0) = (cx - q / 2, cy - q / 2);
            let cut = |f: &[f32]| -> Vec<f32> {
                (0..q * q)
                    .map(|i| f[(y0 + i / q) * GW + x0 + i % q])
                    .collect()
            };
            let w = Window {
                tile,
                q,
                // Order fixed: see `chain`'s destructuring.
                s: vec![
                    ws.sea_level,
                    p.peak_m,
                    p.stream.k,
                    p.stream.deposit,
                    p.stream.climate_k,
                    p.tect.resist,
                    p.planet.g,
                    p.passes.glacial_kg,
                    p.passes.glacial_mg,
                    p.passes.glacial_u_factor,
                    p.passes.glacial_passes as f64,
                    p.climate.lapse_rate,
                    WIDTH_KM / GW as f64,
                    p.river_density,
                ],
                f: [
                    cut(&ws.field),
                    cut(&ws.stress_field),
                    cut(&ws.resistance_field),
                    cut(&ws.rainfall),
                    cut(&ws.temperature),
                ],
                lat: (0..q)
                    .map(|y| {
                        cartalith_climate::lat_at(
                            y0 + y,
                            GH,
                            false,
                            p.climate.lat_n,
                            p.climate.lat_s,
                        )
                    })
                    .collect(),
            };
            let inner = |i: usize| {
                let (x, y) = (i % q, i / q);
                x >= PAD && y >= PAD && x < q - PAD && y < q - PAD
            };
            let h: Vec<f32> = (0..q * q)
                .filter(|&i| inner(i))
                .map(|i| w.f[0][i])
                .collect();
            let (lo, hi) = h
                .iter()
                .fold((f32::MAX, f32::MIN), |(a, b), &v| (a.min(v), b.max(v)));
            println!(
                "{kind} {tile}: centre cell ({cx},{cy}) lat {:.1}, parent side {q}, land {:.1} %, height {:.0}..{:.0} m above sea",
                w.lat[q / 2],
                h.iter().filter(|&&v| v >= sea).count() as f64 * 100.0 / h.len() as f64,
                (lo - sea) as f64 * mpu,
                (hi - sea) as f64 * mpu,
            );
            w.write(&std::path::Path::new(dir).join(format!("{kind}_{tile}.win")));
        }
    }
}

/// Catmull-Rom at child offsets 3/4 and 1/4 of a parent step, clamped to the two bracketing taps (`zr0_refine.rs`'s
/// `CR75`, `CR25`, `cubic`), so it makes no new pit or spur.
fn cubic(p: [f32; 4], odd: bool) -> f64 {
    let w: [f64; 4] = if odd {
        [-0.0703125, 0.8671875, 0.2265625, -0.0234375]
    } else {
        [-0.0234375, 0.2265625, 0.8671875, -0.0703125]
    };
    let v: f64 = (0..4).map(|k| p[k] as f64 * w[k]).sum();
    v.clamp(p[1].min(p[2]) as f64, p[1].max(p[2]) as f64)
}

/// One x2 step of a square field of side `n`, edge-clamped.
fn up2(src: &[f32], n: usize) -> Vec<f32> {
    let m = 2 * n;
    let at = |i: isize| i.clamp(0, n as isize - 1) as usize;
    // First tap of child `c`: even children sit left of their parent centre.
    let first = |c: usize| (c / 2) as isize - if c % 2 == 0 { 2 } else { 1 };
    let mut mid = vec![0f32; m * n];
    for y in 0..n {
        for x in 0..m {
            let b = first(x);
            mid[y * m + x] = cubic([0, 1, 2, 3].map(|k| src[y * n + at(b + k)]), x % 2 == 1) as f32;
        }
    }
    let mut out = vec![0f32; m * m];
    for y in 0..m {
        let b = first(y);
        for x in 0..m {
            out[y * m + x] = cubic([0, 1, 2, 3].map(|k| mid[at(b + k) * m + x]), y % 2 == 1) as f32;
        }
    }
    out
}

/// Integer-hash value noise in `[-0.5, 0.5)` (`zr0_refine.rs`'s `hash01`), bit-identical on every machine.
fn noise(x: f64, y: f64, salt: u64) -> f64 {
    let hash = |ix: i64, iy: i64| {
        let mut z = (ix as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ (iy as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
            ^ salt;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64
    };
    let (ix, iy) = (x.floor() as i64, y.floor() as i64);
    let s = |t: f64| t * t * (3.0 - 2.0 * t);
    let (tx, ty) = (s(x - x.floor()), s(y - y.floor()));
    let a = hash(ix, iy) + (hash(ix + 1, iy) - hash(ix, iy)) * tx;
    let b = hash(ix, iy + 1) + (hash(ix + 1, iy + 1) - hash(ix, iy + 1)) * tx;
    a + (b - a) * ty - 0.5
}

/// One stage's record: name, wall time, the thread's processor time, the core it ended on, that core's clock, and the digest of its output.
struct Stage {
    name: &'static str,
    ms: f64,
    cpu: f64,
    core: i32,
    khz: i64,
    digest: u64,
}

/// The core the calling thread is on and that core's current clock in kHz; `-1` where the OS does not say (Windows).
fn where_am_i() -> (i32, i64) {
    let core = std::fs::read_to_string("/proc/thread-self/stat")
        .ok()
        .and_then(|s| {
            s.rsplit_once(')')
                .and_then(|(_, r)| r.split_whitespace().nth(36).and_then(|v| v.parse().ok()))
        })
        .unwrap_or(-1);
    let khz = std::fs::read_to_string(format!(
        "/sys/devices/system/cpu/cpu{core}/cpufreq/scaling_cur_freq"
    ))
    .ok()
    .and_then(|s| s.trim().parse().ok())
    .unwrap_or(-1);
    (core, khz)
}

/// Processor time used by the calling thread so far, ms; the figure that stays comparable on a busy machine.
#[cfg(not(windows))]
fn thread_cpu_ms() -> f64 {
    std::fs::read_to_string("/proc/thread-self/schedstat")
        .ok()
        .and_then(|s| {
            s.split_whitespace()
                .next()
                .and_then(|v| v.parse::<f64>().ok())
        })
        .map_or(-1.0, |ns| ns / 1e6)
}
/// Processor time used by the calling thread so far, ms (`GetThreadTimes`, 100 ns units, 15.6 ms resolution).
#[cfg(windows)]
fn thread_cpu_ms() -> f64 {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThread() -> isize;
        fn GetThreadTimes(
            t: isize,
            created: *mut u64,
            exited: *mut u64,
            kernel: *mut u64,
            user: *mut u64,
        ) -> i32;
    }
    let (mut c, mut e, mut k, mut u) = (0u64, 0u64, 0u64, 0u64);
    // SAFETY: four valid out-pointers to 8-byte FILETIMEs and the calling thread's pseudo-handle.
    let ok = unsafe { GetThreadTimes(GetCurrentThread(), &mut c, &mut e, &mut k, &mut u) };
    if ok == 0 {
        -1.0
    } else {
        (k + u) as f64 / 1e4
    }
}

/// Runs one tile from its parent window and returns the per-stage records and a note (cells the ice could touch, river
/// runs). `ice_worst` also times the ice kernel with every land cell freezing, on a copy, as an upper bound.
fn chain(w: &Window, routings: i32, ice_worst: bool) -> (Vec<Stage>, String) {
    let &[sea, peak, k, deposit, climate_k, resist_k, g, kg, mg, u_factor, passes, lapse, parent_km, river_density] =
        &w.s[..]
    else {
        panic!("window scalars")
    };
    let mut out: Vec<Stage> = Vec::new();
    let mut t = (Instant::now(), thread_cpu_ms());
    let done = |name: &'static str, digest: u64, out: &mut Vec<Stage>, t: &mut (Instant, f64)| {
        let (ms, cpu) = (t.0.elapsed().as_secs_f64() * 1e3, thread_cpu_ms() - t.1);
        let (core, khz) = where_am_i();
        out.push(Stage {
            name,
            ms,
            cpu,
            core,
            khz,
            digest,
        });
        *t = (Instant::now(), thread_cpu_ms());
    };
    let n = w.tile + 2 * MARGIN;
    let nn = n * n;
    let mpu = peak / (1.0 - sea);

    // 1. base: x4 by two cubic steps, crop to the tile with its margin, then the noise band and the lapse.
    let crop = PAD * REFINE;
    let up = |f: &[f32]| -> Vec<f32> {
        let a = up2(&up2(f, w.q), 2 * w.q);
        (0..nn)
            .map(|i| a[(crop + i / n) * (REFINE * w.q) + crop + i % n])
            .collect()
    };
    let [ph, ps, pres, prain, ptemp] = &w.f;
    let mut h = up(ph);
    let (stress, resist, rain, mut temp) = (up(ps), up(pres), up(prain), up(ptemp));
    let q = w.q;
    // Parent local height range (3x3) at each parent cell: the band's amplitude.
    let range: Vec<f32> = (0..q * q)
        .map(|i| {
            let (x, y) = ((i % q) as isize, (i / q) as isize);
            let (mut lo, mut hi) = (f32::MAX, f32::MIN);
            for (dx, dy) in (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy))) {
                let v = ph[(y + dy).clamp(0, q as isize - 1) as usize * q
                    + (x + dx).clamp(0, q as isize - 1) as usize];
                (lo, hi) = (lo.min(v), hi.max(v));
            }
            hi - lo
        })
        .collect();
    for i in 0..nn {
        let (x, y) = (i % n, i / n);
        let base = h[i] as f64;
        if base < sea {
            continue;
        }
        let r = range[(PAD + y / REFINE) * q + PAD + x / REFINE] as f64;
        let band = noise(x as f64 / 4.0, y as f64 / 4.0, 1)
            + 0.5 * noise(x as f64 / 2.0, y as f64 / 2.0, 2);
        let new = (base + band * BAND_SHARE * r).max(sea + 1e-4).min(1.0);
        h[i] = new as f32;
        temp[i] = (temp[i] as f64 - lapse * (h[i] as f64 - base) * mpu / 1000.0) as f32;
    }
    let base_h = h.clone();
    done(
        "base",
        fnv(h.iter().chain(&temp).map(|v| v.to_bits())),
        &mut out,
        &mut t,
    );

    // 2. the pinned, refreshed stream-power solve: `routings` iterations, routed again before each.
    let pinned = cartalith_erosion::tile::ring_mask(n, n);
    let sp = StreamPowerParams {
        k,
        uplift: 0.0,
        deposit,
        climate_k,
        iters: routings,
        resist: resist_k,
        g,
        world: false,
        sea,
    };
    stream_power_kernel_pinned_refreshed(
        &mut h,
        &stress,
        &resist,
        &rain,
        n,
        n,
        &sp,
        &pinned,
        NonZeroUsize::MIN,
    );
    done("solve", dg(&h), &mut out, &mut t);

    // 3. ice, snowline by row from the parent's latitude (`glacial_ela_rows`' own formula).
    let rows: Vec<f64> = (0..n)
        .map(|y| {
            let lat = w.lat[PAD + y / REFINE];
            sea + cartalith_terrain::geology::m_to_norm(
                cartalith_erosion::ela_m_at_latitude(lat),
                sea,
                peak,
            )
        })
        .collect();
    let gp = GlacialParams {
        kg,
        mg,
        snowline: 0.65,
        u_factor,
        passes: passes as i32,
        g,
        sea,
        world: false,
    };
    let icy = (0..nn)
        .filter(|&i| h[i] as f64 >= rows[i / n] && temp[i] < 0.0)
        .count();
    let worst = ice_worst.then(|| {
        let mut c = h.clone();
        let cold = vec![-10f32; nn];
        let low = vec![sea; n];
        let (t0, c0) = (Instant::now(), thread_cpu_ms());
        glacial_kernel_rows(&mut c, &cold, n, n, &gp, None, 1.0, &low);
        (
            t0.elapsed().as_secs_f64() * 1e3,
            thread_cpu_ms() - c0,
            dg(&c),
        )
    });
    t = (Instant::now(), thread_cpu_ms());
    glacial_kernel_rows(&mut h, &temp, n, n, &gp, None, 1.0, &rows);
    done("ice", dg(&h), &mut out, &mut t);
    if let Some((ms, cpu, digest)) = worst {
        out.push(Stage {
            name: "ice_worst",
            ms,
            cpu,
            core: -1,
            khz: -1,
            digest,
        });
    }

    // 4. parent means: the difference per 4x4 block, interpolated back.
    let blocks = n / REFINE;
    let mut diff = vec![0f32; blocks * blocks];
    for i in 0..nn {
        let (x, y) = (i % n, i / n);
        diff[(y / REFINE) * blocks + x / REFINE] += (base_h[i] - h[i]) / (REFINE * REFINE) as f32;
    }
    for i in 0..nn {
        if (h[i] as f64) < sea {
            continue;
        }
        let at =
            |v: usize| ((v as f64 + 0.5) / REFINE as f64 - 0.5).clamp(0.0, blocks as f64 - 1.0);
        let (fx, fy) = (at(i % n), at(i / n));
        let (x0, y0) = (fx as usize, fy as usize);
        let (x1, y1) = ((x0 + 1).min(blocks - 1), (y0 + 1).min(blocks - 1));
        let (tx, ty) = ((fx - x0 as f64) as f32, (fy - y0 as f64) as f32);
        let a = diff[y0 * blocks + x0] * (1.0 - tx) + diff[y0 * blocks + x1] * tx;
        let b = diff[y1 * blocks + x0] * (1.0 - tx) + diff[y1 * blocks + x1] * tx;
        h[i] = (h[i] + a * (1.0 - ty) + b * ty).clamp(0.0, 1.0);
    }
    done("mean", dg(&h), &mut out, &mut t);

    // 5. breach every pit (the late breach's causal kernel and notch cap).
    let cap = cartalith_terrain::orogen::OrogenTuning::default().breach_max_depth_m;
    let mask = vec![cartalith_terrain::edifice_pits::FLANK_FLANK; nn];
    cartalith_terrain::orogen::breach_belt_valleys(
        n,
        n,
        false,
        &mut h,
        &mask,
        sea,
        cartalith_terrain::geology::m_to_norm(cap, sea, peak),
    );
    done("breach", dg(&h), &mut out, &mut t);

    // 6. trace, as `stages/carve.rs::network` and `river_trace` do it.
    let cell_km = parent_km / REFINE as f64;
    let rough = hy::Roughness::new(n, n, SEED as u64, false);
    let route = hy::routing_view_with(&h, n, n, sea, false, true, hy::FillTilt::Floor).into_owned();
    let flow = hy::compute_flow_with(n, n, &route, Some(&rain), true, false, Some(&rough));
    // As `build_channels_routed_with` does, but with the native map's threshold: at river density 1 the slope term of the
    // threshold is 1, so building the mask over `route` and then taking the rough tree's receivers is the same network.
    assert!(
        river_density == 1.0,
        "the threshold shortcut needs river density 1"
    );
    let thresh = hy::river_flow_thresh(GW, GH, GW, NATIVE_KM);
    let mut ch = hy::build_channels_with_threshold(
        &route,
        &flow,
        n,
        n,
        sea,
        false,
        river_density,
        n,
        thresh,
    );
    let tree = hy::flow_receivers_with(&route, n, n, false, Some(&rough));
    for (i, rv) in ch.recv.iter_mut().enumerate() {
        if ch.chan[i] != 0 {
            *rv = tree[i];
        }
    }
    let order = hy::strahler_from_receivers(&ch.recv, &flow, &ch.chan);
    let polys = hy::trace_river_polylines(&order, &ch.recv, n, n, 1);
    let width_k = hy::river_width_scale_k(NATIVE_KM);
    let intensity = hy::stamp_river_intensity(
        &h,
        &flow,
        &ch.chan,
        &ch.recv,
        &order,
        n,
        n,
        false,
        thresh,
        width_k,
        hy::river_render_area_bar(NATIVE_KM),
    );
    let half_ws: Vec<f64> = polys
        .iter()
        .map(|poly| {
            let &(lx, ly) = poly.last().expect("a run has two points");
            hy::valley_half_width(order[(ly as usize * n + lx as usize).min(nn - 1)]) * width_k
        })
        .collect();
    let trace_digest = fnv(flow
        .iter()
        .chain(&intensity)
        .map(|v| v.to_bits())
        .chain(ch.recv.iter().map(|&v| v as u32))
        .chain(order.iter().map(|&v| v as u32)));
    done("trace", trace_digest, &mut out, &mut t);

    // 7. the graded carve, last.
    let grade = hy::RiverGrade {
        order: &order,
        flow: &flow,
        cell_km,
        unit_m: mpu,
    };
    hy::carve_graded_network(
        &mut h,
        n,
        n,
        false,
        false,
        &polys,
        &half_ws,
        &ch.recv,
        Some(&route),
        sea,
        &grade,
    );
    done("carve", dg(&h), &mut out, &mut t);

    let note = format!(
        "cells={nn} icy={icy} runs={} chan={}",
        polys.len(),
        ch.chan.iter().filter(|&&c| c != 0).count()
    );
    (out, note)
}

/// Seconds since the Unix epoch, so a log line can be matched with the temperature samples taken beside it.
fn now() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

/// `jobs` tiles side by side, each in its own rayon pool of `threads` threads; returns the batch's wall ms.
fn batch(w: &Window, routings: i32, jobs: usize, threads: usize, rep: &str) -> f64 {
    let barrier = std::sync::Barrier::new(jobs + 1);
    let ice_worst = jobs == 1 && threads == 1;
    let mut lines = Vec::new();
    let wall = std::thread::scope(|s| {
        let hs: Vec<_> = (0..jobs)
            .map(|_| {
                s.spawn(|| {
                    let pool = rayon::ThreadPoolBuilder::new()
                        .num_threads(threads)
                        .build()
                        .expect("pool");
                    barrier.wait();
                    pool.install(|| {
                        let (c0, t0) = (thread_cpu_ms(), Instant::now());
                        let (stages, note) = chain(w, routings, ice_worst);
                        (
                            stages,
                            note,
                            t0.elapsed().as_secs_f64() * 1e3,
                            thread_cpu_ms() - c0,
                        )
                    })
                })
            })
            .collect();
        barrier.wait();
        let t = Instant::now();
        for (j, h) in hs.into_iter().enumerate() {
            let (stages, note, ms, cpu) = h.join().expect("job");
            for st in &stages {
                lines.push(format!(
                    "S rep={rep} job={j} stage={} ms={:.1} cpu={:.1} core={} khz={} digest={:016x}",
                    st.name, st.ms, st.cpu, st.core, st.khz, st.digest
                ));
            }
            // The chain's own time leaves out the optional upper-bound ice run.
            let (extra, extra_cpu) = stages
                .iter()
                .filter(|s| s.name == "ice_worst")
                .fold((0.0, 0.0), |a, s| (a.0 + s.ms, a.1 + s.cpu));
            lines.push(format!(
                "J rep={rep} job={j} total_ms={:.1} cpu_ms={:.1} {note} at={:.0}",
                ms - extra,
                cpu - extra_cpu,
                now()
            ));
        }
        t.elapsed().as_secs_f64() * 1e3
    });
    for l in lines {
        println!("{l}");
    }
    println!("B rep={rep} jobs={jobs} wall_ms={wall:.1} at={:.0}", now());
    wall
}

/// The `make` and `run` commands of the module doc.
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let num = |i: usize| a[i].parse::<usize>().expect("number");
    match a.get(1).map(String::as_str) {
        Some("make") => make(&a[2]),
        Some("run") => {
            let w = Window::read(&a[2]);
            let (routings, jobs, threads, reps) = (num(3) as i32, num(4), num(5), num(6));
            let sustain = a.get(7).map_or(0.0, |v| v.parse::<f64>().expect("seconds"));
            println!("H window={} tile={} routings={routings} jobs={jobs} threads={threads} reps={reps} sustain={sustain} at={:.0}", a[2], w.tile, now());
            if sustain > 0.0 {
                let t = Instant::now();
                let mut i = 0;
                while t.elapsed().as_secs_f64() < sustain {
                    batch(&w, routings, jobs, threads, &format!("s{i}"));
                    i += 1;
                }
            } else {
                // `warm` is the one warm-up repeat, left out of every median.
                batch(&w, routings, jobs, threads, "warm");
                for r in 0..reps {
                    batch(&w, routings, jobs, threads, &r.to_string());
                }
            }
        }
        _ => panic!("make <dir> | run <window> <routings> <jobs> <threads> <reps> [sustain s]"),
    }
}
