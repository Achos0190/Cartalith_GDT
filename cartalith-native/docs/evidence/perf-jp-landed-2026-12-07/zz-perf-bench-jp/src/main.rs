//! Scratch micro-benchmarks for PERFORMANCE_TECHNIQUES_RESEARCH.md (2026-12-07).
//! NOT committed. Each benchmark holds a verbatim copy of a shipped hot loop
//! ("orig") beside one or more variants, checks that every variant's output is
//! bit-identical to orig's, then times them interleaved (orig, v1, v2, orig, ...)
//! and prints median (min..max) per variant.
//!
//! Usage: zz-perf-bench <flood|routing|jfa|dijkstra|all> [reps] [gw] [gh] [world 0|1]

use rayon::prelude::*;
use std::time::Instant;


/// Verbatim copy of `cartalith_jsmath::wrap_index` as landed by Ruling JP (the "new" wrap of every COND variant).
#[inline(always)]
fn wrap_index(v: i64, w: i64) -> i64 {
    let u = if v < 0 {
        v + w
    } else if v >= w {
        v - w
    } else {
        return v;
    };
    if (0..w).contains(&u) { u } else { v.rem_euclid(w) }
}

// ------------------------------------------------------------------ input

/// Synthetic terrain: 6-octave value-noise fBm (cartalith-noise), periodic in x when
/// `world`, so the floods see real pits, flats and a coastline. A proxy for the
/// tectonic field, not the field itself.
fn field(w: usize, h: usize, world: bool, seed: i32) -> Vec<f32> {
    let mut f = vec![0f32; w * h];
    f.par_chunks_mut(w).enumerate().for_each(|(y, row)| {
        for (x, v) in row.iter_mut().enumerate() {
            let fx = x as f64 / w as f64 * 16.0;
            let fy = y as f64 / h as f64 * 8.0;
            let n = if world {
                cartalith_noise::pfbm(fx, fy, seed, 16)
            } else {
                cartalith_noise::fbm(fx, fy, seed)
            };
            *v = n as f32;
        }
    });
    f
}

fn stats(mut v: Vec<f64>) -> String {
    v.sort_by(|a, b| a.total_cmp(b));
    let med = v[v.len() / 2];
    format!("{:8.2} ms ({:.2}..{:.2})", med, v[0], v[v.len() - 1])
}

fn bits_f32(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

/// Runs each closure `reps` times, interleaved, returns per-variant ms samples.
fn interleave(reps: usize, fs: &mut [&mut dyn FnMut()]) -> Vec<Vec<f64>> {
    let mut out = vec![Vec::new(); fs.len()];
    for f in fs.iter_mut() {
        f(); // warm
    }
    for _ in 0..reps {
        for (k, f) in fs.iter_mut().enumerate() {
            let t = Instant::now();
            f();
            out[k].push(t.elapsed().as_secs_f64() * 1e3);
        }
    }
    out
}

// ------------------------------------------- 1. stream-power priority flood

/// Verbatim copy of cartalith_erosion::MinHeap (lib.rs, 2026-12-07 HEAD 7d88be13).
struct MinHeap {
    e: Vec<(f32, i32)>,
    len: usize,
}
impl MinHeap {
    fn new(cap: usize) -> Self {
        Self { e: vec![(0.0, 0); cap], len: 0 }
    }
    fn size(&self) -> usize {
        self.len
    }
    fn push(&mut self, prio: f32, val: i32) {
        let mut i = self.len;
        self.len += 1;
        while i > 0 {
            let par = (i - 1) / 2;
            if self.e[par].0 <= prio {
                break;
            }
            self.e[i] = self.e[par];
            i = par;
        }
        self.e[i] = (prio, val);
    }
    fn pop(&mut self) -> i32 {
        let rv = self.e[0].1;
        self.len -= 1;
        let last = self.len;
        if last > 0 {
            let x = self.e[last];
            let mut i = 0usize;
            loop {
                let l = 2 * i + 1;
                let r = 2 * i + 2;
                let mut s = i;
                let mut sp = x.0;
                if l < last && self.e[l].0 < sp {
                    s = l;
                    sp = self.e[l].0;
                }
                if r < last && self.e[r].0 < sp {
                    s = r;
                }
                if s == i {
                    break;
                }
                self.e[i] = self.e[s];
                i = s;
            }
            self.e[i] = x;
        }
        rv
    }
}

impl MinHeap {
    /// Same result as `pop` for non-NaN priorities: the smaller child is picked
    /// first (ties keep the left child, as `pop`'s strict `<` does), then moved
    /// up only if strictly below the sifted entry. Proof in the research doc.
    fn pop_bl(&mut self) -> i32 {
        let rv = self.e[0].1;
        self.len -= 1;
        let last = self.len;
        if last > 0 {
            let x = self.e[last];
            let e = &mut self.e[..last];
            let mut i = 0usize;
            loop {
                let l = 2 * i + 1;
                if l >= last {
                    break;
                }
                let r = l + 1;
                let c = if r < last { l + usize::from(e[r].0 < e[l].0) } else { l };
                if e[c].0 >= x.0 {
                    break;
                }
                e[i] = e[c];
                i = c;
            }
            e[i] = x;
        }
        rv
    }
}

fn d8_table() -> [f64; 9] {
    let mut d8 = [0f64; 9];
    for dy in -1i32..=1 {
        for dx in -1i32..=1 {
            d8[((dy + 1) * 3 + (dx + 1)) as usize] = (dx as f64).hypot(dy as f64);
        }
    }
    d8
}

/// The flood + receiver passes of `stream_power_routing`, verbatim; `COND`
/// switches only the wrap arithmetic (`((nx % w) + w) % w` -> one compare-and-add).
fn sp_flood<const COND: bool, const BL: bool>(fld: &[f32], w: usize, h: usize, wrap: bool) -> (Vec<i32>, Vec<f32>, Vec<i32>, Vec<f32>) {
    let n = w * h;
    let d8 = d8_table();
    let mut order = vec![0i32; n];
    let mut rdist = vec![0f32; n];
    let mut done = vec![false; n];
    let mut filled: Vec<f32> = fld.to_vec();
    let mut heap = MinHeap::new(n);
    let seed_cell = |x: usize, y: usize, done: &mut Vec<bool>, filled: &[f32], heap: &mut MinHeap| {
        let i = y * w + x;
        if !done[i] {
            done[i] = true;
            heap.push(filled[i], i as i32);
        }
    };
    for x in 0..w {
        seed_cell(x, 0, &mut done, &filled, &mut heap);
        seed_cell(x, h - 1, &mut done, &filled, &mut heap);
    }
    if !wrap {
        for y in 0..h {
            seed_cell(0, y, &mut done, &filled, &mut heap);
            seed_cell(w - 1, y, &mut done, &filled, &mut heap);
        }
    }
    let mut cnt = 0usize;
    const EPS: f64 = 1e-5;
    let wi = w as i64;
    while heap.size() > 0 {
        let i = if BL { heap.pop_bl() } else { heap.pop() } as usize;
        order[cnt] = i as i32;
        cnt += 1;
        let x = (i % w) as i64;
        let y = (i / w) as i64;
        for dy in -1i64..=1 {
            for dx in -1i64..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let mut nx = x + dx;
                let ny = y + dy;
                if wrap {
                    if COND {
                        nx = wrap_index(nx, wi);
                    } else {
                        nx = ((nx % w as i64) + w as i64) % w as i64;
                    }
                } else if nx < 0 || nx >= w as i64 {
                    continue;
                }
                if ny < 0 || ny >= h as i64 {
                    continue;
                }
                let j = (ny * w as i64 + nx) as usize;
                if done[j] {
                    continue;
                }
                done[j] = true;
                if filled[j] <= filled[i] {
                    filled[j] = (filled[i] as f64 + EPS) as f32;
                }
                rdist[j] = d8[((dy + 1) * 3 + (dx + 1)) as usize] as f32;
                heap.push(filled[j], j as i32);
            }
        }
    }
    let mut rcv = vec![-1i32; n];
    let mut rd2 = rdist.clone();
    rcv.par_iter_mut().zip(rd2.par_iter_mut()).enumerate().for_each(|(i, (rcv_i, rdist_i))| {
        let x = (i % w) as i64;
        let y = (i / w) as i64;
        let hh = filled[i] as f64;
        let mut best = -1i32;
        let mut best_s = 0.0f64;
        let mut brd = 1.0f32;
        for dy in -1i64..=1 {
            for dx in -1i64..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let mut nx = x + dx;
                let ny = y + dy;
                if wrap {
                    if COND {
                        nx = wrap_index(nx, wi);
                    } else {
                        nx = ((nx % w as i64) + w as i64) % w as i64;
                    }
                } else if nx < 0 || nx >= w as i64 {
                    continue;
                }
                if ny < 0 || ny >= h as i64 {
                    continue;
                }
                let j = (ny * w as i64 + nx) as usize;
                let d = d8[((dy + 1) * 3 + (dx + 1)) as usize];
                let sl = (hh - filled[j] as f64) / d;
                if sl > best_s {
                    best_s = sl;
                    best = j as i32;
                    brd = d as f32;
                }
            }
        }
        *rcv_i = best;
        *rdist_i = brd;
    });
    (order, filled, rcv, rd2)
}

fn bench_flood(reps: usize, w: usize, h: usize, world: bool) {
    let f = field(w, h, world, 12345);
    let a = sp_flood::<false, false>(&f, w, h, world);
    let b = sp_flood::<true, false>(&f, w, h, world);
    let c = sp_flood::<true, true>(&f, w, h, world);
    let same = a.0 == b.0 && bits_f32(&a.1, &b.1) && a.2 == b.2 && bits_f32(&a.3, &b.3);
    let same_c = a.0 == c.0 && bits_f32(&a.1, &c.1) && a.2 == c.2 && bits_f32(&a.3, &c.3);
    println!("flood {w}x{h} world={world}: cond bit-identical={same} cond+branch-light-pop bit-identical={same_c}");
    let mut r0 = || {
        std::hint::black_box(sp_flood::<false, false>(&f, w, h, world));
    };
    let mut r1 = || {
        std::hint::black_box(sp_flood::<true, false>(&f, w, h, world));
    };
    let mut r2 = || {
        std::hint::black_box(sp_flood::<true, true>(&f, w, h, world));
    };
    let s = interleave(reps, &mut [&mut r0, &mut r1, &mut r2]);
    println!("  orig (two i64 % per neighbour)   {}", stats(s[0].clone()));
    println!("  cond (compare-and-add wrap)      {}", stats(s[1].clone()));
    println!("  cond + branch-light heap pop     {}", stats(s[2].clone()));
}

// --------------------------------- 2. hydrology build_routing_surface (Breadth)

fn key(v: f32) -> u32 {
    let mut b = v.to_bits();
    if b == 0x8000_0000 {
        b = 0;
    }
    if b & 0x8000_0000 != 0 { !b } else { b | 0x8000_0000 }
}

/// Verbatim `build_routing_surface_with(.., FillTilt::Breadth)` body when
/// `PACKED == false && COND == false`. PACKED: the open heap holds one `u64`
/// `(key << 32) | index` instead of a `(u32, u32)` tuple -- the same total
/// order, so the same pops. COND: the wrap uses compare-and-add, not `rem_euclid`.
fn routing<const PACKED: bool, const COND: bool>(field: &[f32], gw: usize, gh: usize, sea: f64, world: bool) -> Vec<f32> {
    use std::cmp::Reverse;
    use std::collections::{BinaryHeap, VecDeque};
    let n = gw * gh;
    let mut surf = field[..n].to_vec();
    let gwi = gw as i64;
    let neighbours = |i: usize, out: &mut [usize; 8]| -> usize {
        let (x, y) = ((i % gw) as i64, (i / gw) as i64);
        let mut k = 0;
        for dy in -1i64..=1 {
            let ny = y + dy;
            if ny < 0 || ny >= gh as i64 {
                continue;
            }
            for dx in -1i64..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let mut nx = x + dx;
                if world {
                    if COND {
                        nx = wrap_index(nx, gwi);
                    } else {
                        nx = nx.rem_euclid(gw as i64);
                    }
                } else if nx < 0 || nx >= gw as i64 {
                    continue;
                }
                let j = (ny * gw as i64 + nx) as usize;
                if j != i {
                    out[k] = j;
                    k += 1;
                }
            }
        }
        k
    };
    let mut closed = vec![false; n];
    for (i, c) in closed.iter_mut().enumerate() {
        let (x, y) = (i % gw, i / gw);
        *c = (field[i] as f64) < sea || y == 0 || y + 1 == gh || (!world && (x == 0 || x + 1 == gw));
    }
    let mut nb = [0usize; 8];
    let pack = |k: u32, i: u32| ((k as u64) << 32) | i as u64;
    let mut open_t: BinaryHeap<Reverse<(u32, u32)>> = BinaryHeap::new();
    let mut open_p: BinaryHeap<Reverse<u64>> = BinaryHeap::new();
    for i in 0..n {
        if closed[i] {
            let k = neighbours(i, &mut nb);
            if nb[..k].iter().any(|&j| !closed[j]) {
                if PACKED {
                    open_p.push(Reverse(pack(key(surf[i]), i as u32)));
                } else {
                    open_t.push(Reverse((key(surf[i]), i as u32)));
                }
            }
        }
    }
    let mut pit: VecDeque<u32> = VecDeque::new();
    loop {
        let front = pit.front().copied();
        let top: Option<(u32, u32)> = if PACKED {
            open_p.peek().map(|&Reverse(v)| ((v >> 32) as u32, v as u32))
        } else {
            open_t.peek().map(|&Reverse(t)| t)
        };
        let c = match (front, top) {
            (Some(p), Some((k, o))) if k == key(surf[p as usize]) => {
                if PACKED {
                    open_p.pop();
                } else {
                    open_t.pop();
                }
                o
            }
            (Some(p), _) => {
                pit.pop_front();
                p
            }
            (None, Some((_, o))) => {
                if PACKED {
                    open_p.pop();
                } else {
                    open_t.pop();
                }
                o
            }
            (None, None) => break,
        } as usize;
        let k = neighbours(c, &mut nb);
        let up = surf[c].next_up();
        for &j in &nb[..k] {
            if closed[j] {
                continue;
            }
            closed[j] = true;
            if surf[j] <= up {
                surf[j] = up;
                pit.push_back(j as u32);
            } else if PACKED {
                open_p.push(Reverse(pack(key(surf[j]), j as u32)));
            } else {
                open_t.push(Reverse((key(surf[j]), j as u32)));
            }
        }
    }
    surf
}

fn bench_routing(reps: usize, w: usize, h: usize, world: bool) {
    let f = field(w, h, world, 777);
    let sea = 0.45;
    let a = routing::<false, false>(&f, w, h, sea, world);
    let b = routing::<true, false>(&f, w, h, sea, world);
    let c = routing::<true, true>(&f, w, h, sea, world);
    let raised = a.iter().zip(&f).filter(|(x, y)| x.to_bits() != y.to_bits()).count();
    println!(
        "routing {w}x{h} world={world}: raised cells {raised}; packed bit-identical={} packed+cond bit-identical={}",
        bits_f32(&a, &b),
        bits_f32(&a, &c)
    );
    let mut r0 = || {
        std::hint::black_box(routing::<false, false>(&f, w, h, sea, world));
    };
    let mut r1 = || {
        std::hint::black_box(routing::<true, false>(&f, w, h, sea, world));
    };
    let mut r2 = || {
        std::hint::black_box(routing::<true, true>(&f, w, h, sea, world));
    };
    let s = interleave(reps, &mut [&mut r0, &mut r1, &mut r2]);
    println!("  orig (tuple key, rem_euclid)     {}", stats(s[0].clone()));
    println!("  packed u64 key                   {}", stats(s[1].clone()));
    println!("  packed u64 key + cond wrap       {}", stats(s[2].clone()));
}

// ------------------------------------------------------ 3. civ jfa_dist

/// Verbatim `cartalith_civ::jfa_dist` (SoA: `sx`, `sy`, `d2`).
fn jfa_orig(seed_mask: &[u8], gw: usize, gh: usize) -> Vec<f32> {
    let n = gw * gh;
    const INF: u32 = u32::MAX;
    let mut sx = vec![-1i32; n];
    let mut sy = vec![-1i32; n];
    let mut d2 = vec![0u32; n];
    for i in 0..n {
        if seed_mask[i] != 0 {
            sx[i] = (i % gw) as i32;
            sy[i] = (i / gw) as i32;
            d2[i] = 0;
        } else {
            d2[i] = INF;
        }
    }
    let max_dim = gw.max(gh).max(2) as f64;
    let mut max_step: i64 = 1;
    while (max_step as f64) < max_dim {
        max_step <<= 1;
    }
    let mut step = max_step >> 1;
    while step >= 1 {
        for y in 0..gh {
            for x in 0..gw {
                let i = y * gw + x;
                let mut dy = -step;
                while dy <= step {
                    let mut dx = -step;
                    while dx <= step {
                        if dx != 0 || dy != 0 {
                            let nx = x as i64 + dx;
                            let ny = y as i64 + dy;
                            if nx >= 0 && nx < gw as i64 && ny >= 0 && ny < gh as i64 {
                                let j = ny as usize * gw + nx as usize;
                                if sx[j] >= 0 {
                                    let ex = x as i64 - sx[j] as i64;
                                    let ey = y as i64 - sy[j] as i64;
                                    let dd = (ex * ex + ey * ey) as u32;
                                    if dd < d2[i] {
                                        d2[i] = dd;
                                        sx[i] = sx[j];
                                        sy[i] = sy[j];
                                    }
                                }
                            }
                        }
                        dx += step;
                    }
                    dy += step;
                }
            }
        }
        step >>= 1;
    }
    let mut out = vec![0f32; n];
    for i in 0..n {
        out[i] = if sx[i] < 0 { 1e9 } else { (d2[i] as f64).sqrt() as f32 };
    }
    out
}

/// Same algorithm, same scan order, same comparisons; the seed coordinate pair
/// stored together (AoS, one 8-byte load per neighbour instead of two arrays).
fn jfa_aos(seed_mask: &[u8], gw: usize, gh: usize) -> Vec<f32> {
    let n = gw * gh;
    const INF: u32 = u32::MAX;
    let mut s = vec![[-1i32, -1i32]; n];
    let mut d2 = vec![0u32; n];
    for i in 0..n {
        if seed_mask[i] != 0 {
            s[i] = [(i % gw) as i32, (i / gw) as i32];
            d2[i] = 0;
        } else {
            d2[i] = INF;
        }
    }
    let max_dim = gw.max(gh).max(2) as f64;
    let mut max_step: i64 = 1;
    while (max_step as f64) < max_dim {
        max_step <<= 1;
    }
    let mut step = max_step >> 1;
    while step >= 1 {
        for y in 0..gh {
            for x in 0..gw {
                let i = y * gw + x;
                let mut dy = -step;
                while dy <= step {
                    let mut dx = -step;
                    while dx <= step {
                        if dx != 0 || dy != 0 {
                            let nx = x as i64 + dx;
                            let ny = y as i64 + dy;
                            if nx >= 0 && nx < gw as i64 && ny >= 0 && ny < gh as i64 {
                                let j = ny as usize * gw + nx as usize;
                                let sj = s[j];
                                if sj[0] >= 0 {
                                    let ex = x as i64 - sj[0] as i64;
                                    let ey = y as i64 - sj[1] as i64;
                                    let dd = (ex * ex + ey * ey) as u32;
                                    if dd < d2[i] {
                                        d2[i] = dd;
                                        s[i] = sj;
                                    }
                                }
                            }
                        }
                        dx += step;
                    }
                    dy += step;
                }
            }
        }
        step >>= 1;
    }
    let mut out = vec![0f32; n];
    for i in 0..n {
        out[i] = if s[i][0] < 0 { 1e9 } else { (d2[i] as f64).sqrt() as f32 };
    }
    out
}

fn bench_jfa(reps: usize, w: usize, h: usize) {
    let f = field(w, h, false, 4242);
    let mask: Vec<u8> = f.iter().map(|&v| u8::from((v as f64) < 0.45)).collect();
    let seeds = mask.iter().filter(|&&m| m != 0).count();
    let a = jfa_orig(&mask, w, h);
    let b = jfa_aos(&mask, w, h);
    println!("jfa {w}x{h}: seeds {seeds}; aos bit-identical={}", bits_f32(&a, &b));
    let mut r0 = || {
        std::hint::black_box(jfa_orig(&mask, w, h));
    };
    let mut r1 = || {
        std::hint::black_box(jfa_aos(&mask, w, h));
    };
    let s = interleave(reps, &mut [&mut r0, &mut r1]);
    println!("  orig (SoA sx, sy)                {}", stats(s[0].clone()));
    println!("  aos  ([i32; 2] per cell)         {}", stats(s[1].clone()));
}

// ------------------------------------------------- 4. civ road_dijkstra

/// Verbatim `cartalith_civ::DijkstraHeap`: two parallel Vecs, pairwise swaps.
struct HeapSoa {
    p: Vec<f64>,
    v: Vec<usize>,
}
impl HeapSoa {
    fn with_capacity(cap: usize) -> Self {
        HeapSoa { p: Vec::with_capacity(cap), v: Vec::with_capacity(cap) }
    }
    fn size(&self) -> usize {
        self.p.len()
    }
    fn push(&mut self, pr: f64, va: usize) {
        self.p.push(pr);
        self.v.push(va);
        let mut i = self.p.len() - 1;
        while i > 0 {
            let pa = (i - 1) / 2;
            if self.p[pa] <= self.p[i] {
                break;
            }
            self.p.swap(pa, i);
            self.v.swap(pa, i);
            i = pa;
        }
    }
    fn pop(&mut self) -> usize {
        let rv = self.v[0];
        let last = self.p.len() - 1;
        if last > 0 {
            self.p[0] = self.p[last];
            self.v[0] = self.v[last];
        }
        self.p.pop();
        self.v.pop();
        let m = self.p.len();
        let mut i = 0usize;
        loop {
            let l = 2 * i + 1;
            let r = 2 * i + 2;
            let mut s = i;
            if l < m && self.p[l] < self.p[s] {
                s = l;
            }
            if r < m && self.p[r] < self.p[s] {
                s = r;
            }
            if s == i {
                break;
            }
            self.p.swap(s, i);
            self.v.swap(s, i);
            i = s;
        }
        rv
    }
}

/// The erosion MinHeap's form applied to the same heap: one array of pairs and
/// a moving hole. Same comparisons against the same values, so the same pops.
struct HeapPair {
    e: Vec<(f64, usize)>,
}
impl HeapPair {
    fn with_capacity(cap: usize) -> Self {
        HeapPair { e: Vec::with_capacity(cap) }
    }
    fn size(&self) -> usize {
        self.e.len()
    }
    fn push(&mut self, pr: f64, va: usize) {
        self.e.push((pr, va));
        let mut i = self.e.len() - 1;
        while i > 0 {
            let pa = (i - 1) / 2;
            if self.e[pa].0 <= pr {
                break;
            }
            self.e[i] = self.e[pa];
            i = pa;
        }
        self.e[i] = (pr, va);
    }
    fn pop(&mut self) -> usize {
        let rv = self.e[0].1;
        let x = self.e.pop().unwrap();
        let m = self.e.len();
        if m > 0 {
            let mut i = 0usize;
            loop {
                let l = 2 * i + 1;
                let r = 2 * i + 2;
                let mut s = i;
                let mut sp = x.0;
                if l < m && self.e[l].0 < sp {
                    s = l;
                    sp = self.e[l].0;
                }
                if r < m && self.e[r].0 < sp {
                    s = r;
                }
                if s == i {
                    break;
                }
                self.e[i] = self.e[s];
                i = s;
            }
            self.e[i] = x;
        }
        rv
    }
}

trait Q {
    fn wc(cap: usize) -> Self;
    fn sz(&self) -> usize;
    fn pu(&mut self, p: f64, v: usize);
    fn po(&mut self) -> usize;
}
impl Q for HeapSoa {
    fn wc(c: usize) -> Self {
        Self::with_capacity(c)
    }
    fn sz(&self) -> usize {
        self.size()
    }
    fn pu(&mut self, p: f64, v: usize) {
        self.push(p, v)
    }
    fn po(&mut self) -> usize {
        self.pop()
    }
}
impl Q for HeapPair {
    fn wc(c: usize) -> Self {
        Self::with_capacity(c)
    }
    fn sz(&self) -> usize {
        self.size()
    }
    fn pu(&mut self, p: f64, v: usize) {
        self.push(p, v)
    }
    fn po(&mut self) -> usize {
        self.pop()
    }
}

/// `road_dijkstra_multi` with `edge_cost: None`, `want_prev: true`, no stop: verbatim
/// except the heap type and (COND) the wrap arithmetic.
fn dijkstra<H: Q, const COND: bool>(cost: &[f32], gw: usize, gh: usize, src: usize, world: bool) -> (Vec<f32>, Vec<i32>) {
    const SQ2: f64 = std::f64::consts::SQRT_2;
    let n = gw * gh;
    let mut dist = vec![f32::INFINITY; n];
    let mut prev = vec![-1i32; n];
    let mut heap = H::wc(n);
    dist[src] = 0.0;
    heap.pu(0.0, src);
    let mut visited = vec![false; n];
    let gwi = gw as isize;
    while heap.sz() > 0 {
        let i = heap.po();
        if visited[i] {
            continue;
        }
        visited[i] = true;
        let d = dist[i] as f64;
        if d.is_infinite() {
            break;
        }
        let x = (i % gw) as isize;
        let y = (i / gw) as isize;
        for dy in -1isize..=1 {
            for dx in -1isize..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let nx = if world {
                    if COND {
                        let v = x + dx;
                        if v < 0 { v + gwi } else if v >= gwi { v - gwi } else { v }
                    } else {
                        (((x + dx) % gw as isize) + gw as isize) % gw as isize
                    }
                } else {
                    let v = x + dx;
                    if v < 0 || v >= gw as isize {
                        continue;
                    }
                    v
                };
                let ny = y + dy;
                if ny < 0 || ny >= gh as isize {
                    continue;
                }
                let j = ny as usize * gw + nx as usize;
                let step = (if dx != 0 && dy != 0 { SQ2 } else { 1.0 }) * 0.5 * (cost[i] as f64 + cost[j] as f64);
                let nd = d + step;
                if nd < dist[j] as f64 {
                    dist[j] = nd as f32;
                    prev[j] = i as i32;
                    heap.pu(nd, j);
                }
            }
        }
    }
    (dist, prev)
}

fn travel_cost(field: &[f32], gw: usize, gh: usize, sea: f64) -> Vec<f32> {
    let n = gw * gh;
    let mut cost = vec![0.0f32; n];
    for i in 0..n {
        let (x, y) = (i % gw, i / gw);
        if (field[i] as f64) < sea {
            cost[i] = f32::INFINITY;
            continue;
        }
        let xl = if x > 0 { field[i - 1] } else { field[i] } as f64;
        let xr = if x < gw - 1 { field[i + 1] } else { field[i] } as f64;
        let yt = if y > 0 { field[i - gw] } else { field[i] } as f64;
        let yb = if y < gh - 1 { field[i + gw] } else { field[i] } as f64;
        let slope = ((xr - xl) * 0.5 * 300.0).hypot((yb - yt) * 0.5 * 300.0);
        cost[i] = (1.0 + 50.0 * slope * slope) as f32;
    }
    cost
}

fn bench_dijkstra(reps: usize, w: usize, h: usize, world: bool) {
    let f = field(w, h, world, 99);
    let sea = 0.40;
    let cost = travel_cost(&f, w, h, sea);
    // Source: the first land cell from the centre.
    let mut src = (h / 2) * w + w / 2;
    while cost[src].is_infinite() {
        src += 1;
    }
    let a = dijkstra::<HeapSoa, false>(&cost, w, h, src, world);
    let b = dijkstra::<HeapPair, false>(&cost, w, h, src, world);
    let c = dijkstra::<HeapPair, true>(&cost, w, h, src, world);
    let reached = a.0.iter().filter(|d| d.is_finite()).count();
    println!(
        "dijkstra {w}x{h} world={world}: reached {reached}; pair bit-identical={} pair+cond bit-identical={}",
        bits_f32(&a.0, &b.0) && a.1 == b.1,
        bits_f32(&a.0, &c.0) && a.1 == c.1
    );
    let mut r0 = || {
        std::hint::black_box(dijkstra::<HeapSoa, false>(&cost, w, h, src, world));
    };
    let mut r1 = || {
        std::hint::black_box(dijkstra::<HeapPair, false>(&cost, w, h, src, world));
    };
    let mut r2 = || {
        std::hint::black_box(dijkstra::<HeapPair, true>(&cost, w, h, src, world));
    };
    let s = interleave(reps, &mut [&mut r0, &mut r1, &mut r2]);
    println!("  orig (SoA heap, swaps, % wrap)   {}", stats(s[0].clone()));
    println!("  pair heap, moving hole           {}", stats(s[1].clone()));
    println!("  pair heap + cond wrap            {}", stats(s[2].clone()));
}

// ------------------------------------------------- 5. terrain gauss_blur

/// Verbatim `cartalith_terrain::box_h` when `COND == false`; COND: the wrapped
/// window ends use one compare-and-add loop instead of `((v % w) + w) % w`
/// (two i64 divisions each, four per pixel). Exact for any radius.
fn box_h<const COND: bool>(src: &[f32], dst: &mut [f32], w: usize, _h: usize, r: i64, wrap: bool) {
    let norm = 1.0 / (2.0 * r as f64 + 1.0);
    let wi = w as i64;
    let wrapi = |v: i64| wrap_index(v, wi);
    dst.par_chunks_mut(w).zip(src.par_chunks(w)).for_each(|(dst_row, src_row)| {
        let mut acc = 0.0f64;
        if wrap {
            for k in -r..=r {
                let idx = if COND { wrapi(k) } else { ((k % wi) + wi) % wi } as usize;
                acc += src_row[idx] as f64;
            }
        } else {
            for k in -r..=r {
                let idx = k.clamp(0, wi - 1) as usize;
                acc += src_row[idx] as f64;
            }
        }
        for x in 0..w {
            dst_row[x] = (acc * norm) as f32;
            let xi = x as i64;
            if wrap {
                let (o, i) = if COND {
                    (wrapi(xi - r), wrapi(xi + r + 1))
                } else {
                    ((((xi - r) % wi) + wi) % wi, (((xi + r + 1) % wi) + wi) % wi)
                };
                acc += src_row[i as usize] as f64 - src_row[o as usize] as f64;
            } else {
                let o = (xi - r).clamp(0, wi - 1) as usize;
                let i = (xi + r + 1).clamp(0, wi - 1) as usize;
                acc += src_row[i] as f64 - src_row[o] as f64;
            }
        }
    });
}

/// Verbatim `cartalith_terrain::box_v`: one column per task into a column-major
/// scratch, then a serial strided scatter.
fn box_v_orig(src: &[f32], dst: &mut [f32], w: usize, h: usize, r: i64) {
    let norm = 1.0 / (2.0 * r as f64 + 1.0);
    let hi = h as i64;
    let mut cols = vec![0f32; w * h];
    cols.par_chunks_mut(h).enumerate().for_each(|(x, col)| {
        let mut acc = 0.0f64;
        for k in -r..=r {
            let idx = k.clamp(0, hi - 1) as usize;
            acc += src[idx * w + x] as f64;
        }
        for y in 0..h {
            col[y] = (acc * norm) as f32;
            let yi = y as i64;
            let o = (yi - r).clamp(0, hi - 1) as usize;
            let i = (yi + r + 1).clamp(0, hi - 1) as usize;
            acc += src[i * w + x] as f64 - src[o * w + x] as f64;
        }
    });
    for x in 0..w {
        let col = &cols[x * h..x * h + h];
        for y in 0..h {
            dst[y * w + x] = col[y];
        }
    }
}

/// Cache-blocked form: 16 adjacent columns per task, so every source read is a
/// contiguous 64-byte run of one row, and each column keeps its own running sum
/// with exactly the original sequence of additions (exact). The block-major
/// scratch is copied back row by row in parallel (no strided serial scatter).
fn box_v_blocked(src: &[f32], dst: &mut [f32], w: usize, h: usize, r: i64) {
    // Verbatim copy of the landed cartalith_terrain::box_v (Ruling JP), BOX_V_BLOCK = 16.
    const BOX_V_BLOCK: usize = 16;
    let norm = 1.0 / (2.0 * r as f64 + 1.0);
    let hi = h as i64;
    let nb = w.div_ceil(BOX_V_BLOCK);
    let mut scratch = vec![0f32; nb * BOX_V_BLOCK * h];
    scratch.par_chunks_mut(BOX_V_BLOCK * h).enumerate().for_each(|(bi, blk)| {
        let x0 = bi * BOX_V_BLOCK;
        let bw = BOX_V_BLOCK.min(w - x0);
        let mut acc = [0f64; BOX_V_BLOCK];
        for k in -r..=r {
            let idx = k.clamp(0, hi - 1) as usize;
            let row = &src[idx * w + x0..idx * w + x0 + bw];
            for (a, &v) in acc.iter_mut().zip(row) {
                *a += v as f64;
            }
        }
        for y in 0..h {
            let out = &mut blk[y * BOX_V_BLOCK..y * BOX_V_BLOCK + bw];
            for (o, &a) in out.iter_mut().zip(&acc) {
                *o = (a * norm) as f32;
            }
            let yi = y as i64;
            let o = (yi - r).clamp(0, hi - 1) as usize;
            let i = (yi + r + 1).clamp(0, hi - 1) as usize;
            let row_in = &src[i * w + x0..i * w + x0 + bw];
            let row_out = &src[o * w + x0..o * w + x0 + bw];
            for ((a, &vi), &vo) in acc.iter_mut().zip(row_in).zip(row_out) {
                *a += vi as f64 - vo as f64;
            }
        }
    });
    dst[..w * h].par_chunks_mut(w).enumerate().for_each(|(y, drow)| {
        for bi in 0..nb {
            let x0 = bi * BOX_V_BLOCK;
            let bw = BOX_V_BLOCK.min(w - x0);
            let from = bi * BOX_V_BLOCK * h + y * BOX_V_BLOCK;
            drow[x0..x0 + bw].copy_from_slice(&scratch[from..from + bw]);
        }
    });
}

/// `gauss_blur` with the radius already rounded (`pr`), three H+V passes.
fn gblur<const HC: bool, const VB: bool>(src: &[f32], pr: i64, w: usize, h: usize, wrap: bool) -> Vec<f32> {
    let mut a = src.to_vec();
    let mut b = vec![0f32; src.len()];
    for _ in 0..3 {
        box_h::<HC>(&a, &mut b, w, h, pr, wrap);
        if VB {
            box_v_blocked(&b, &mut a, w, h, pr);
        } else {
            box_v_orig(&b, &mut a, w, h, pr);
        }
    }
    a
}

fn bench_blur(reps: usize, w: usize, h: usize, world: bool, pr: i64) {
    let f = field(w, h, world, 31337);
    let a = gblur::<false, false>(&f, pr, w, h, world);
    let b = gblur::<true, false>(&f, pr, w, h, world);
    let c = gblur::<true, true>(&f, pr, w, h, world);
    println!(
        "blur {w}x{h} world={world} pr={pr}: hcond bit-identical={} hcond+vblocked bit-identical={}",
        bits_f32(&a, &b),
        bits_f32(&a, &c)
    );
    let mut r0 = || {
        std::hint::black_box(gblur::<false, false>(&f, pr, w, h, world));
    };
    let mut r1 = || {
        std::hint::black_box(gblur::<true, false>(&f, pr, w, h, world));
    };
    let mut r2 = || {
        std::hint::black_box(gblur::<true, true>(&f, pr, w, h, world));
    };
    let s = interleave(reps, &mut [&mut r0, &mut r1, &mut r2]);
    println!("  orig (box_h % wrap, box_v per column + serial scatter) {}", stats(s[0].clone()));
    println!("  box_h compare-and-add wrap                            {}", stats(s[1].clone()));
    println!("  + box_v 16-column blocks, parallel copy-back          {}", stats(s[2].clone()));
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let which = a.get(1).map(String::as_str).unwrap_or("all");
    let reps: usize = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(9);
    let gw: usize = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(2048);
    let gh: usize = a.get(4).and_then(|s| s.parse().ok()).unwrap_or(1024);
    let world = a.get(5).map(|s| s == "1").unwrap_or(true);
    println!("threads={} reps={reps}", rayon::current_num_threads());
    if which == "flood" || which == "all" {
        bench_flood(reps, gw, gh, world);
    }
    if which == "routing" || which == "all" {
        bench_routing(reps, gw, gh, world);
    }
    if which == "jfa" || which == "all" {
        bench_jfa(reps, gw, gh);
    }
    if which == "blur" || which == "all" {
        let pr: i64 = a.get(6).and_then(|s| s.parse().ok()).unwrap_or(6);
        bench_blur(reps, gw, gh, world, pr);
    }
    if which == "dijkstra" || which == "all" {
        bench_dijkstra(reps, gw, gh, world);
    }
}
