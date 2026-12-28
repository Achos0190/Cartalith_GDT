//! [`JsMinHeap`], the reference's array-based binary min-heap: the order in which it hands back entries of equal
//! priority is part of the result wherever it is used.

/// The reference's binary min-heap (`MinHeap` in `streamPowerKernel` and `buildWaterBodies`, the local heap of
/// `roadDijkstra`, `push`/`pop` in the town generator's `astar`), one copy for every port of them.
///
/// **Not `std::collections::BinaryHeap`, and must never be replaced by it.** `PROVENANCE.md` on the priority-flood
/// fill: "equal-priority pop order decides the fill tie-break and therefore lake shape". That order comes from this
/// exact sift: up while the parent is strictly larger, down to a strictly smaller child, the left one on a tie.
///
/// `P` is the priority, and which float it is belongs to the caller's port: the floods compare `f32` (the reference's
/// `Float32Array`), the road and town searches `f64` (a plain JS array). A road search on `f32` priorities is
/// another search. `V` is what travels with it, a cell index.
///
/// **A priority must never be NaN**; see [`JsMinHeap::push`].
pub struct JsMinHeap<P, V> {
    /// `(priority, value)` pairs in heap layout. One array of pairs rather than the reference's two parallel arrays
    /// (2026-11-15): a sift reads and moves both halves of an entry together, so they should share a cache line. The
    /// layout of the entries is the reference's.
    e: Vec<(P, V)>,
}

impl<P: Copy + PartialOrd, V: Copy> JsMinHeap<P, V> {
    /// An empty heap with room for `cap` entries. A flood holds at most one entry a cell and passes the cell count, so
    /// no push of it reallocates; a search pushes a cell again when it finds a shorter way, and may grow past `cap`.
    pub fn with_capacity(cap: usize) -> Self {
        Self { e: Vec::with_capacity(cap) }
    }

    /// Current entry count: callers loop `while size() > 0` to drain the heap.
    pub fn size(&self) -> usize {
        self.e.len()
    }

    /// Appends `(prio, val)` and sifts it up toward the root while its parent is strictly larger, so an entry that
    /// ties its parent stays below it (the reference: `if(p[pa]<=p[i])break;`). Written with a moving hole instead of
    /// the reference's pairwise swaps (2026-11-15): every comparison is the reference's, against the same value, so
    /// every entry ends in the slot the swap form leaves it in, with fewer writes.
    ///
    /// **A priority must never be NaN** (Ruling JP): [`JsMinHeap::pop`]'s branch-light sift is the reference's choice
    /// only without one, so a debug build refuses it here, at the place it enters, rather than letting a release build
    /// pick another slot silently. The floods push heights (`cartalith_civ::build_water_bodies` asserts that they are
    /// numbers); the searches push only what compared as smaller, which a NaN never does.
    pub fn push(&mut self, prio: P, val: V) {
        debug_assert!(prio.partial_cmp(&prio).is_some(), "JsMinHeap::push of a NaN priority");
        let mut i = self.e.len();
        self.e.push((prio, val));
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

    /// Removes the entry of the smallest priority and returns its value: takes the last entry as the one to sift and
    /// moves the smaller child up while it is strictly below that entry. Ties keep the left child (strict `<` on the
    /// right), the reference's `if(l<m&&p[l]<p[s])s=l; if(r<m&&p[r]<p[s])s=r;`. A moving hole, as in
    /// [`JsMinHeap::push`].
    ///
    /// **Branch-light (Ruling JP, `PERFORMANCE_TECHNIQUES_RESEARCH.md` sections 6.4 and 7.2).** The reference's form
    /// makes two data-dependent branches a level (is the left child below the sifted entry, then is the right below
    /// the smaller so far), and a sift of random priorities mispredicts about half of them. This form picks the
    /// smaller child with a compare that compiles to a select, then makes one branch a level. For priorities that are
    /// not NaN the two choose the same slot in every case: when `e[l] < x` both take the right child exactly when
    /// `e[r] < e[l]`; when `e[l] >= x` both move to the right exactly when `e[r] < x`, which forces `e[r] < e[l]`, and
    /// both stop otherwise. **With a NaN they can differ.** The tests below hold it, pop for pop, to the reference's
    /// form and to each of the heaps it replaced (REFACTOR_PLAN.md, H1).
    ///
    /// Must never be called on an empty heap (it panics); callers guard with [`JsMinHeap::size`].
    pub fn pop(&mut self) -> V {
        let x = self.e.pop().expect("JsMinHeap::pop of an empty heap");
        let e = &mut self.e[..];
        let last = e.len();
        if last == 0 {
            return x.1;
        }
        let rv = e[0].1;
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
        rv
    }
}

#[cfg(test)]
mod minheap_tests;
