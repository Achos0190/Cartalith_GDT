# Scratch-only (never committed): V4 = V1 + box_h wrap without division + cache-blocked box_v
# + branch-light MinHeap::pop in cartalith-erosion. Exact literal replaces, counts asserted.
def rep(path, old, new, count):
    s = open(path, encoding='utf-8').read()
    c = s.count(old)
    assert c == count, (path, old[:60], c, count)
    open(path, 'w', encoding='utf-8', newline='').write(s.replace(old, new))
    print('ok', path, c)
T = 'cartalith-terrain/src/lib.rs'
rep(T, "let idx = (((k % wi) + wi) % wi) as usize;", "let idx = { let mut v = k; while v < 0 { v += wi; } while v >= wi { v -= wi; } v } as usize;", 1)
rep(T, """                    let o = (((xi - r) % wi) + wi) % wi;
                    let i = (((xi + r + 1) % wi) + wi) % wi;""", """                    let o = { let mut v = xi - r; while v < 0 { v += wi; } while v >= wi { v -= wi; } v };
                    let i = { let mut v = xi + r + 1; while v < 0 { v += wi; } while v >= wi { v -= wi; } v };""", 1)
old_v = """    let mut cols = vec![0f32; w * h];
    cols.par_chunks_mut(h).enumerate().for_each(|(x, col)| {
        let mut acc = 0.0f64;
        for k in -r..=r {
            let idx = k.clamp(0, hi - 1) as usize;
            acc += src[idx * w + x] as f64;
        }
        #[allow(clippy::needless_range_loop)] // y also drives the running-sum update below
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
}"""
new_v = """    const B: usize = 16;
    let nb = w.div_ceil(B);
    let mut scratch = vec![0f32; nb * B * h];
    scratch.par_chunks_mut(B * h).enumerate().for_each(|(bi, blk)| {
        let x0 = bi * B;
        let bw = B.min(w - x0);
        let mut acc = [0f64; B];
        for k in -r..=r {
            let idx = k.clamp(0, hi - 1) as usize;
            let row = &src[idx * w + x0..idx * w + x0 + bw];
            for c in 0..bw {
                acc[c] += row[c] as f64;
            }
        }
        for y in 0..h {
            let out = &mut blk[y * B..y * B + bw];
            for c in 0..bw {
                out[c] = (acc[c] * norm) as f32;
            }
            let yi = y as i64;
            let o = (yi - r).clamp(0, hi - 1) as usize;
            let i = (yi + r + 1).clamp(0, hi - 1) as usize;
            let ri = &src[i * w + x0..i * w + x0 + bw];
            let ro = &src[o * w + x0..o * w + x0 + bw];
            for c in 0..bw {
                acc[c] += ri[c] as f64 - ro[c] as f64;
            }
        }
    });
    dst[..w * h].par_chunks_mut(w).enumerate().for_each(|(y, drow)| {
        for bi in 0..nb {
            let x0 = bi * B;
            let bw = B.min(w - x0);
            drow[x0..x0 + bw].copy_from_slice(&scratch[bi * B * h + y * B..bi * B * h + y * B + bw]);
        }
    });
}"""
rep(T, old_v, new_v, 1)
E = 'cartalith-erosion/src/lib.rs'
old_p = """            let x = self.e[last];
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
            self.e[i] = x;"""
new_p = """            let x = self.e[last];
            let e = &mut self.e[..last];
            let mut i = 0usize;
            loop {
                let l = 2 * i + 1;
                if l >= last {
                    break;
                }
                let r = l + 1;
                let c = if r < last { l + usize::from(e[r].0 < e[l].0) } else { l };
                if !(e[c].0 < x.0) {
                    break;
                }
                e[i] = e[c];
                i = c;
            }
            e[i] = x;"""
rep(E, old_p, new_p, 1)
