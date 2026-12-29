//! Tests of [`JsMinHeap`] against the reference's two-array pairwise-swap heap (`SwapHeap`, kept as the oracle) and against
//! every heap it replaced (`old`): every pop must match.
use super::*;

/// The heaps of three crates as they stood before H1, their code unchanged but for names and visibility.
mod old {
    /// `cartalith-erosion`'s `MinHeap`: a fixed array written by index, the sift the shared heap took over.
    pub struct Erosion {
        pub e: Vec<(f32, i32)>,
        pub len: usize,
    }

    impl Erosion {
        pub fn new(cap: usize) -> Self {
            Self { e: vec![(0.0, 0); cap], len: 0 }
        }

        pub fn size(&self) -> usize {
            self.len
        }

        pub fn push(&mut self, prio: f32, val: i32) {
            debug_assert!(!prio.is_nan(), "MinHeap::push of a NaN priority (value {val})");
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

        pub fn pop(&mut self) -> i32 {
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

    /// `cartalith-civ`'s `MinHeap` (`f32`, the lake flood) and `DijkstraHeap` (`f64`, the road search), whose text differed in the
    /// float alone: the reference's two arrays and pairwise swaps.
    macro_rules! civ {
        ($name:ident, $p:ty) => {
            pub struct $name {
                p: Vec<$p>,
                v: Vec<usize>,
            }

            impl $name {
                pub fn with_capacity(cap: usize) -> Self {
                    $name {
                        p: Vec::with_capacity(cap),
                        v: Vec::with_capacity(cap),
                    }
                }

                pub fn size(&self) -> usize {
                    self.p.len()
                }

                pub fn push(&mut self, pr: $p, va: usize) {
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

                pub fn pop(&mut self) -> usize {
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
        };
    }
    civ!(CivFlood, f32);
    civ!(CivRoads, f64);

    /// `cartalith-urban`'s `push` and `pop` over the open list of `astar`: pairs and pairwise swaps.
    pub fn push(open: &mut Vec<(usize, f64)>, i: usize, f: f64) {
        open.push((i, f));
        let mut c = open.len() - 1;
        while c > 0 {
            let p = (c - 1) >> 1;
            if open[p].1 <= open[c].1 {
                break;
            }
            open.swap(p, c);
            c = p;
        }
    }

    pub fn pop(open: &mut Vec<(usize, f64)>) -> (usize, f64) {
        let t = open[0];
        let l = open.pop().expect("pop is only called on a non-empty open list");
        if !open.is_empty() {
            open[0] = l;
            let mut c = 0usize;
            loop {
                let mut m = c;
                let (a, b) = (2 * c + 1, 2 * c + 2);
                if a < open.len() && open[a].1 < open[m].1 {
                    m = a;
                }
                if b < open.len() && open[b].1 < open[m].1 {
                    m = b;
                }
                if m == c {
                    break;
                }
                open.swap(m, c);
                c = m;
            }
        }
        t
    }
}

/// The reference's `mulberry32`, inlined so that this crate keeps no dependency (see the crate docs).
struct Mulberry32(u32);
impl Mulberry32 {
    fn new(seed: u32) -> Self {
        Self(seed)
    }
    /// The next number in `[0, 1)`.
    fn next_f64(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6D2B79F5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61)) ^ t;
        ((t ^ (t >> 14)) as f64) / 4294967296.0
    }
}

/// Protects: H1, the merge itself. In each of 50 sequences of pushes and pops the shared heap hands back the same value at
/// every pop as each of the four heaps it replaced, in the types their callers use, and is empty with them. Most priorities
/// tie (the draws have 1, 2, 3 or 8 levels, or are free); `-0.0`, `+0.0` and both infinities occur; every other
/// sequence never pushes below the last pop, as a flood does; the shared heaps start too small, so they grow on the way.
/// A mutant that takes the right child on a tie, or sifts up past an equal parent, fails.
#[test]
fn the_shared_heap_pops_as_each_heap_it_replaced() {
    const STEPS: usize = 400;
    let (mut pops, mut ties) = (0usize, 0usize);
    for case in 0..50u32 {
        let levels = [1.0f64, 2.0, 3.0, 8.0, 1e6][case as usize % 5];
        let mut r = Mulberry32::new(case + 1);
        let mut erosion = old::Erosion::new(STEPS);
        let mut flood = old::CivFlood::with_capacity(STEPS);
        let mut roads = old::CivRoads::with_capacity(STEPS);
        let mut town: Vec<(usize, f64)> = Vec::new();
        let mut a = JsMinHeap::<f32, i32>::with_capacity(4);
        let mut b = JsMinHeap::<f32, u32>::with_capacity(4);
        let mut c = JsMinHeap::<f64, usize>::with_capacity(4);
        // The priority of each value pushed so far, and of the last one popped.
        let mut prios: Vec<f32> = Vec::new();
        let mut last = f32::NEG_INFINITY;
        for step in 0..2 * STEPS {
            let push = step < STEPS && (a.size() == 0 || r.next_f64() < 0.6);
            if push {
                let mut p = match step % 41 {
                    0 => f32::INFINITY,
                    1 => -0.0,
                    2 => 0.0,
                    3 => f32::NEG_INFINITY,
                    _ => ((r.next_f64() * levels).floor() / levels) as f32,
                };
                if case % 2 == 1 && p < last {
                    p = last;
                }
                let v = prios.len();
                prios.push(p);
                erosion.push(p, v as i32);
                flood.push(p, v);
                roads.push(f64::from(p), v);
                old::push(&mut town, v, f64::from(p));
                a.push(p, v as i32);
                b.push(p, v as u32);
                c.push(f64::from(p), v);
            } else if a.size() > 0 {
                let want = flood.pop();
                assert_eq!(erosion.pop() as usize, want, "the old heaps disagree: case {case} step {step}");
                assert_eq!(roads.pop(), want, "the old heaps disagree: case {case} step {step}");
                assert_eq!(old::pop(&mut town).0, want, "the old heaps disagree: case {case} step {step}");
                assert_eq!((a.pop() as usize, b.pop() as usize, c.pop()), (want, want, want), "case {case} step {step}");
                ties += usize::from(prios[want] == last);
                last = prios[want];
                pops += 1;
            }
            assert_eq!([a.size(), b.size(), c.size(), town.len(), roads.size(), erosion.size()], [flood.size(); 6], "case {case} step {step}");
        }
        assert_eq!(a.size(), 0, "case {case} is not drained");
    }
    assert!(pops > 10_000 && ties > pops / 2, "{pops} pops, {ties} of them at the priority of the pop before");
}

/// The reference's two-array, pairwise-swap heap exactly as `cartalith-erosion`
/// carried it before 2026-11-15, kept as the oracle.
struct SwapHeap {
    p: Vec<f32>,
    v: Vec<i32>,
    len: usize,
}
impl SwapHeap {
    /// Pushes `val` with priority `prio`, sifting up exactly as the reference does.
    fn push(&mut self, prio: f32, val: i32) {
        let mut i = self.len;
        self.len += 1;
        self.p[i] = prio;
        self.v[i] = val;
        while i > 0 {
            let par = (i - 1) / 2;
            if self.p[par] <= self.p[i] {
                break;
            }
            self.p.swap(par, i);
            self.v.swap(par, i);
            i = par;
        }
    }
    /// Pops the value with the lowest priority, sifting down exactly as the reference does.
    fn pop(&mut self) -> i32 {
        let rv = self.v[0];
        self.len -= 1;
        let last = self.len;
        if last > 0 {
            self.p[0] = self.p[last];
            self.v[0] = self.v[last];
            let mut i = 0usize;
            loop {
                let l = 2 * i + 1;
                let r = 2 * i + 2;
                let mut s = i;
                if l < last && self.p[l] < self.p[s] {
                    s = l;
                }
                if r < last && self.p[r] < self.p[s] {
                    s = r;
                }
                if s == i {
                    break;
                }
                self.p.swap(s, i);
                self.v.swap(s, i);
                i = s;
            }
        }
        rv
    }
}

/// `cartalith-erosion`'s hole-sift `pop` as it stood before Ruling JP (two branches a
/// level), kept test-only as the old implementation for
/// `minheap_matches_the_previous_pop_for_pop`.
fn pop_previous(h: &mut old::Erosion) -> i32 {
    let rv = h.e[0].1;
    h.len -= 1;
    let last = h.len;
    if last > 0 {
        let x = h.e[last];
        let mut i = 0usize;
        loop {
            let l = 2 * i + 1;
            let r = 2 * i + 2;
            let mut s = i;
            let mut sp = x.0;
            if l < last && h.e[l].0 < sp {
                s = l;
                sp = h.e[l].0;
            }
            if r < last && h.e[r].0 < sp {
                s = r;
            }
            if s == i {
                break;
            }
            h.e[i] = h.e[s];
            i = s;
        }
        h.e[i] = x;
    }
    rv
}

/// Protects: the branch-light `pop` removes the same value as the
/// previous two-branch `pop` and leaves the **whole heap array** the
/// same (entries compared slot for slot, not just the popped values), on
/// random priorities with heavy ties (eight levels), with `-0.0` and
/// `+0.0` both present (equal under `<`, distinct in bits), infinities,
/// and heaps whose last parent has one child. A mutant that takes the
/// right child on a tie (`<=`) or stops on `>` instead of `>=` fails.
#[test]
fn minheap_matches_the_previous_pop_for_pop() {
    let mut r = Mulberry32::new(11);
    for levels in [3.0f64, 8.0, 1000.0] {
        let cap = 600;
        let mut a = JsMinHeap::<f32, i32>::with_capacity(cap);
        let mut b = old::Erosion::new(cap);
        let mut next = 0i32;
        for step in 0..6_000 {
            if a.size() < cap && (a.size() == 0 || r.next_f64() < 0.55) {
                let q = (r.next_f64() * levels).floor() / levels;
                let prio = match step % 97 {
                    0 => f32::INFINITY,
                    1 => -0.0,
                    2 => 0.0,
                    _ => q as f32,
                };
                a.push(prio, next);
                b.push(prio, next);
                next += 1;
            } else {
                assert_eq!(a.pop(), pop_previous(&mut b), "step {step} levels {levels}");
            }
            assert_eq!(a.size(), b.len);
            assert!(
                a.e.iter().zip(&b.e[..b.len]).all(|(x, y)| x.0.to_bits() == y.0.to_bits() && x.1 == y.1),
                "heap arrays differ at step {step} levels {levels}"
            );
        }
    }
}

/// Protects: a NaN priority is refused at `push` in a debug build, the
/// guard `pop`'s branch-light sift depends on. A mutant that drops the
/// `debug_assert!` fails here.
#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "NaN priority")]
fn minheap_push_refuses_a_nan_priority() {
    JsMinHeap::with_capacity(2).push(f32::NAN, 0);
}

/// Protects: the hole-sift, paired-array heap pops values in exactly the
/// swap form's order under heavy ties (priorities drawn from eight
/// levels), interleaved pushes and pops, and full drains -- the
/// tie order is what decides fill order and lake shape downstream.
#[test]
fn minheap_matches_the_swap_form_pop_for_pop() {
    let mut r = Mulberry32::new(7);
    let cap = 4000;
    let mut a = JsMinHeap::with_capacity(cap);
    let mut b = SwapHeap { p: vec![0.0; cap], v: vec![0; cap], len: 0 };
    let mut next = 0i32;
    let mut pops = 0usize;
    for _ in 0..20_000 {
        if a.size() < cap && (a.size() == 0 || r.next_f64() < 0.55) {
            let prio = ((r.next_f64() * 8.0).floor() / 8.0) as f32;
            a.push(prio, next);
            b.push(prio, next);
            next += 1;
        } else {
            assert_eq!(a.pop(), b.pop(), "pop {pops} differs");
            pops += 1;
        }
        assert_eq!(a.size(), b.len);
    }
    while a.size() > 0 {
        assert_eq!(a.pop(), b.pop(), "drain pop {pops} differs");
        pops += 1;
    }
    assert!(pops > 5_000, "the sequence must exercise many pops ({pops})");
}
