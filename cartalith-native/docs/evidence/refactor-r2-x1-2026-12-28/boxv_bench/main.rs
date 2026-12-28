// Throwaway: three forms of the vertical box blur, same bits, time and peak memory. args: form w h reps
use rayon::prelude::*;
use std::time::Instant;
#[repr(C)] #[derive(Default)]
struct Pmc { cb: u32, faults: u32, peak_ws: usize, ws: usize, qpp: usize, qp: usize, qpnp: usize, qnp: usize, pagefile: usize, peak_pagefile: usize }
extern "system" { fn GetCurrentProcess() -> isize; fn K32GetProcessMemoryInfo(h: isize, p: *mut Pmc, cb: u32) -> i32; }
fn peak() -> (f64, f64) { let mut p = Pmc::default(); unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut p, std::mem::size_of::<Pmc>() as u32); } (p.peak_ws as f64 / 1048576.0, p.peak_pagefile as f64 / 1048576.0) }
const B: usize = 16;
fn serial(src: &[f32], dst: &mut [f32], w: usize, h: usize, r: i64) {
    let norm = 1.0 / (2 * r + 1) as f64;
    let c = |k: i64| -> usize { k.clamp(0, h as i64 - 1) as usize };
    for x in 0..w { let mut acc = 0.0f64; for k in -r..=r { acc += src[c(k) * w + x] as f64; }
        for y in 0..h { dst[y * w + x] = (acc * norm) as f32; let o = c(y as i64 - r); let i = c(y as i64 + r + 1); acc += src[i * w + x] as f64 - src[o * w + x] as f64; } }
}
fn full(src: &[f32], dst: &mut [f32], w: usize, h: usize, r: i64) {
    let norm = 1.0 / (2.0 * r as f64 + 1.0); let hi = h as i64; let nb = w.div_ceil(B);
    let mut scratch = vec![0f32; nb * B * h];
    scratch.par_chunks_mut(B * h).enumerate().for_each(|(bi, blk)| {
        let x0 = bi * B; let bw = B.min(w - x0); let mut acc = [0f64; B];
        for k in -r..=r { let idx = k.clamp(0, hi - 1) as usize; for (a, &v) in acc.iter_mut().zip(&src[idx * w + x0..idx * w + x0 + bw]) { *a += v as f64; } }
        for y in 0..h {
            let out = &mut blk[y * B..y * B + bw]; for (o, &a) in out.iter_mut().zip(&acc) { *o = (a * norm) as f32; }
            let yi = y as i64; let o = (yi - r).clamp(0, hi - 1) as usize; let i = (yi + r + 1).clamp(0, hi - 1) as usize;
            let row_in = &src[i * w + x0..i * w + x0 + bw]; let row_out = &src[o * w + x0..o * w + x0 + bw];
            for ((a, &vi), &vo) in acc.iter_mut().zip(row_in).zip(row_out) { *a += vi as f64 - vo as f64; }
        }
    });
    dst[..w * h].par_chunks_mut(w).enumerate().for_each(|(y, d)| for bi in 0..nb { let x0 = bi * B; let bw = B.min(w - x0); let f = bi * B * h + y * B; d[x0..x0 + bw].copy_from_slice(&scratch[f..f + bw]); });
}
fn band(src: &[f32], dst: &mut [f32], w: usize, h: usize, r: i64, rows: usize) {
    let norm = 1.0 / (2.0 * r as f64 + 1.0); let hi = h as i64; let nb = w.div_ceil(B);
    let mut sums = vec![[0f64; B]; nb];
    let mut scratch = vec![0f32; nb * B * rows.min(h)];
    for (band, drows) in dst[..w * h].chunks_mut(w * rows).enumerate() {
        let y0 = band * rows; let bh = drows.len() / w;
        scratch.par_chunks_mut(B * rows.min(h)).zip(sums.par_iter_mut()).enumerate().for_each(|(bi, (blk, acc))| {
            let x0 = bi * B; let bw = B.min(w - x0);
            if y0 == 0 { for k in -r..=r { let idx = k.clamp(0, hi - 1) as usize; for (a, &v) in acc.iter_mut().zip(&src[idx * w + x0..idx * w + x0 + bw]) { *a += v as f64; } } }
            for y in 0..bh {
                let out = &mut blk[y * B..y * B + bw]; for (o, &a) in out.iter_mut().zip(acc.iter()) { *o = (a * norm) as f32; }
                let yi = (y0 + y) as i64; let o = (yi - r).clamp(0, hi - 1) as usize; let i = (yi + r + 1).clamp(0, hi - 1) as usize;
                let row_in = &src[i * w + x0..i * w + x0 + bw]; let row_out = &src[o * w + x0..o * w + x0 + bw];
                for ((a, &vi), &vo) in acc.iter_mut().zip(row_in).zip(row_out) { *a += vi as f64 - vo as f64; }
            }
        });
        let bk = B * rows.min(h);
        drows.par_chunks_mut(w).enumerate().for_each(|(y, d)| for bi in 0..nb { let x0 = bi * B; let bw = B.min(w - x0); let f = bi * bk + y * B; d[x0..x0 + bw].copy_from_slice(&scratch[f..f + bw]); });
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (form, w, h, reps): (&str, usize, usize, usize) = (&a[1], a[2].parse().unwrap(), a[3].parse().unwrap(), a[4].parse().unwrap());
    let mut s = 0x9E3779B97F4A7C15u64;
    let src: Vec<f32> = (0..w * h).map(|_| { s ^= s << 13; s ^= s >> 7; s ^= s << 17; ((s >> 40) % 4096) as f32 / 4096.0 }).collect();
    let mut dst = vec![1f32; w * h];
    let before = peak();
    for r in [2i64, 24] {
        let mut t: Vec<f64> = (0..reps).map(|_| { let t = Instant::now(); match form { "serial" => serial(&src, &mut dst, w, h, r), "full" => full(&src, &mut dst, w, h, r), f => band(&src, &mut dst, w, h, r, f.parse().unwrap()) }; t.elapsed().as_secs_f64() * 1e3 }).collect();
        t.sort_by(f64::total_cmp);
        let d = dst.iter().fold(0xcbf29ce484222325u64, |h, v| (h ^ v.to_bits() as u64).wrapping_mul(0x100000001b3));
        println!("{form:>7} {w}x{h} r{r}: median {:.2} ms, min {:.2}, digest {d:016x}", t[t.len() / 2], t[0]);
    }
    let p = peak();
    println!("{form:>7} {w}x{h}: peak working set +{:.1} MiB, peak commit +{:.1} MiB over src and dst", p.0 - before.0, p.1 - before.1);
}
