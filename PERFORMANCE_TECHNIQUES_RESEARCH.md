# Low-level performance techniques: which ones apply to this codebase (research, 2026-12-07)

**Research, not a scope; no status column.** From the owner's request of 2026-12-07, after a note on false sharing and
`#[repr(align(64))]` cache padding (assessed then: Cartalith's atomics are cold and rayon writes disjoint blocks, so
padding gains nothing measurable today): *"more of these kind of nifty coding things to save performance"*, but only
ones that apply here. Whether anything below is built is `cartalith-native/docs/STATUS.md`'s answer; what is left is
`OUTSTANDING_WORK.md`'s ("Performance, GPU and memory" routes here). Nothing in this document changed code: every
variant measured below lived in scratch worktrees and was thrown away.

**How to read it.** Every claim carries a tag.

- **[measured]** produced by this pass, on this machine, with the command in §7; median (min..max) over the runs named.
- **[cited]** a figure or claim from the source named, read this session (the Rust Performance Book's build
  configuration and hashing chapters; the rustc book's PGO chapter; Barnes et al.'s abstract) or a figure this
  repository already measured (`PERFORMANCE_BENCHMARKS.md`, `SAVEFILE_COMPAT.md`), named by section.
- **[recalled]** from the source named but not re-read this session; check it before relying on it.
- **[read]** what the code does, read at the symbol named in the tree at `7d88be13` (2026-12-07).
- **[estimate]** my reasoning, not measured.

**Exact** means the output is bit-identical to today's for every input (same operands, same operations, same order of
every float operation, same tie-break), so no golden and no world digest can move; each exact change built in §7 was also
checked bit for bit in the micro-benchmarks and, for the stage builds, by the world digest. **§7p** means the change
makes a different world (or different JS-golden output) and needs a `DECISIONS.md` §7p switch, an owner ruling and a
re-baseline before it may ship (`MISTAKES.md`, "Change generated output"). GPU paths are held to principled
equivalence, not bits (`DECISIONS.md` §7c); nothing here touches them.

**Before or inside the refactor.** `CODEBASE_REFACTOR_PROPOSAL.md` unifies families (floods, distance transforms,
blurs, Dijkstra) in R2 and optimises each unified core once in R3. A change to a function that R2 will replace is
cheaper done once in R3 ("inside"); a change to a build setting or to code no family touches can go "before". The
ranked table (§3) says which.

---

## 1. Summary

- **Three exact changes measured well on this PC, and together they are worth having.**
  - The cache-blocked vertical blur (`cartalith_terrain::box_v`) runs about 8× faster.
  - The branch-light heap pop with the division-free wrap (`cartalith_erosion::MinHeap::pop`) cuts the stream-power
    fill by 17-28 %.
  - The packed heap key (`cartalith_hydrology::build_routing_surface_with`) cuts the routing surface by 16-21 %.

  Built together with the division-free wrap at the hot sites, they cut the app's terrain stages by **13 % (region) and
  21 % (world)** and the whole generation by 8 % and 16 %, by pooled median over six runs (§7.3). The world digest was
  identical in all 30 runs. The machine was shared with other sessions' builds, so the pooled ranges overlap; four of
  the six same-round comparisons are clear of base. The region gain also holds against a quieter lone `base` run; the
  world figure is partly load and needs the idle rerun (§8). Each change is under a day's work and needs no ruling.
- **Three things did not pay on this PC.**
  - A newer ISA level (x86-64-v3): no gain, slower if anything.
  - mimalloc: no established difference. That also bounds what hand-written buffer reuse can buy here.
  - Layout changes to the civ heaps and the jump-flood seeds: no difference, plausibly because a 96 MB L3 holds a
    2048-wide grid whole.
  The 6T, with 2 MB of L3 and slower division, is where the integer and layout changes should gain more **[estimate]**.
  Nothing ran on a handset this session (§8).
- **Unmeasured, worth a slot.**
  - A `profiling` Cargo profile and a sampling profiler. Refactor R3 needs them, and Tectonics, the largest stage, was only
    read here.
  - PGO.
  - The exact radix heap for the routing surface.
  - Parallel and skip-if-unchanged raster compression on save, which matter at 16k and 32k.
- **Everything that would move a float stays out**: f32, `sqrt` for `powf(0.5)`, FMA, fast-math, a different queue for the
  heap-tie floods, and parallel floods (§5). Each needs a `DECISIONS.md` §7p ruling, and the floods are already routed to
  the refactor by Ruling FL.
- **The owner's ChatGPT note is checked point by point in §9.**
  - Most of it is already done here.
  - It is wrong that Cartalith avoids rayon.
  - It adds four exact items: a profiling profile with a profiler, an `opt-level = 2` trial, symbol stripping for APK
    size, and not re-encoding unchanged rasters on save.

## 2. Already in place (do not redo)

Read at the symbols or in the measurement that shipped them. Each is a technique from the catalogue below that this
codebase already uses.

| Technique | Where | Evidence |
|---|---|---|
| Fat LTO, one codegen unit | `cartalith-native/Cargo.toml` `[profile.release]` | **[cited]** `PERFORMANCE_BENCHMARKS.md` §12.2: −2.6 % on the 6T, no difference established on the Pad 3 or the PC; digest unchanged |
| An aarch64 ISA baseline (`+v8.2a,+dotprod,+fp16,+rcpc`) | tried, not kept | **[cited]** §12.2: no difference established on either handset |
| Radix sort instead of a comparison sort (D8 order) | `cartalith_hydrology::flow_sort_desc` | the reference's own v0.148 change, ported (its doc comment: 1 005 → 120 ms per call in JS) |
| Order-preserving integer keys for floats | `cartalith_hydrology::build_routing_surface_with` (`key`), `flow_sort_desc` | **[read]** the sign-flip transform, `-0.0` canonicalised |
| Heap as one array of pairs, sifted with a moving hole | `cartalith_erosion::MinHeap` (2026-11-15) | **[cited]** §12.6: "about 5 % of the flood, inside the noise" |
| Parallel staging of the order-independent half of a serial pass | `mfd_area_scatter_blocked`, `basin_groups` / `incise_by_basin`, D8 receivers | **[cited]** §12.6: −26 % (6T) and −32 % (PC) end to end, bit-identical |
| Thread pool sized from the cpuset on big.LITTLE | `cartalith_engine::auto_thread_count` | **[cited]** §12.6: 8 workers 4 % faster than 6 on the 6T |
| Fixed-size arrays instead of a `Vec` per cell | `compute_stress`; every flood's `[usize; 8]` neighbour buffer | **[cited]** §12.6 (`compute_stress`: a heap allocation per cell, removed) |
| Narrow storage where the values are exact integers | `cartalith_civ::jfa_dist` (`i32`/`u32`, `MEMORY_OPTIMIZATION_SCOPE.md` R5) | its own doc comment: 24 → 12 B per cell, bit-identical |
| Skip work no reader sees | `road_dijkstra_multi`'s `want_prev` and `stop_at` | **[read]** both doc comments carry the exactness proof |
| Disjoint parallel writes, no shared accumulators | 200 rayon sites; one `Mutex` outside them (`town_freeze` `OnceLock`) | **[read]** `grep -rn 'Mutex<\|Atomic'` over the engine crates; the reason cache padding buys nothing |
| Zstandard level 3 + row delta + byte shuffle for rasters | `cartalith_io::project::raster_opts`, `RASTER_ZSTD_LEVEL` | **[cited]** `SAVEFILE_COMPAT.md` §18.7: 2.7× faster writes than format 2 at 2048×1311 |
| zlib-rs as flate2's backend | `zip`'s `deflate` feature enables `deflate-flate2-zlib-rs`; Cargo feature unification gives every `flate2` user in the build the same backend | **[read]** `cargo tree -e features -i flate2` |
| `fdeflate` fast PNG | `cartalith_godot::export_stream` (`png::Compression::Fast`) | **[read]** |

## 3. Ranked: the sites where a technique applies

> **Landed 2026-12-07 (Ruling JP):** ranks 1 to 3 and the wrap of rank 4 at the `v1` sites are in the tree, bit-identical; the before/after figures on `b5e8574d` are in `cartalith-native/docs/evidence/perf-jp-landed-2026-12-07/README.md` and `PERFORMANCE_BENCHMARKS.md` section 14. The digests of section 7.4 below predate Ruling JN and are stale; that README has the current ones. Status is `STATUS.md`'s.

Ranked by measured (or, failing that, estimated) gain per unit of effort and risk. Effort: **S** under a day with its
bit-identity test, **M** a few days, **L** a week or more. "Exact" rows can land without a ruling; their proof is
named in §6.

Ranks 1-3 are the three changes that measured clearly. Together with the division-free wrap (rank 4) at the hot sites
they are build `v4` in §7.3. On this PC, `v4` cut the app's terrain stages by **−13 % (region) and −21 % (world)**, and
the whole generation by −8 % and −16 %, by pooled median (the world figure is partly load, §7.3). The world digest was
unchanged in all 30 runs.

| # | Technique | Site | Gain | Exact or §7p | Effort | When |
|---|---|---|---|---|---|---|
| 1 | Cache-blocked vertical blur (A5) | `cartalith_terrain::box_v`, the vertical half of `gauss_blur` (about 20 callers outside the GPU crate) | The three-pass blur about **8×** faster, 40-48 ms → 5-6 ms at 2048 wide **[measured]** §7.2. With rank 2, the bulk of `v4`'s stage gain; the split between them is unmeasured §7.3 | **Exact** (§6.5) | S | **Before.** One private function behind a stable signature; R2's blur family inherits it as its vertical pass |
| 2 | Branch-light heap pop (A3), with the wrap (A1) | `cartalith_erosion::MinHeap::pop`, used by `stream_power_routing`'s fill | **−28 %** (world) and **−17 to −19 %** (region) of the fill **[measured]** §7.2. Erosion −18 to −20 % in `v4` **[measured]**; Tectonics runs the same kernel in `orogen_dissect` | **Exact for NaN-free priorities** (§6.4): ship with a `debug_assert!` at `push`, or the select form | S | Before, or R3 of the flood family |
| 3 | Packed `u64` heap key (Q2) | `cartalith_hydrology::build_routing_surface_with`, its `open` heap | **−16 to −18 %** of the routing surface, **−21 %** with the wrap in the world frame **[measured]** §7.2 | **Exact** (§6.2) | S | Before, or R3 of the flood family |
| 4 | Wrap without division (A1) at the remaining sites | 74 lines in 33 files, `((x % w) + w) % w` and `rem_euclid` **[read]** | Small on the PC: `v1` alone −2 % (region) and −3.5 % (world) terrain, not established **[measured]** §7.3. Expected larger on the 6T **[estimate]** §8 | **Exact** (§6.1) | S per family | **Inside R3**, family by family; the hot ones ride with 1-3 |
| 5 | A `profiling` Cargo profile and a sampling profiler (§9: 1f, 11b) | `cartalith-native/Cargo.toml`; `samply` or ETW on the PC | An enabler, not a gain. R3 says "profile its core" and nothing here can yet. Tectonics, the largest stage (3.3-3.5 s in `base`), was read, not profiled | Exact (a profile is a separate build) | S | **Before**: R3 needs it |
| 6 | Profile-guided optimisation (B3) | the release build | "10 % or more" in general **[cited]** Perf Book; not measured here (`llvm-tools-preview` not installed) | Exact (§6.6) | M (toolchain, training run, Android `.profraw` path) | Before |
| 7 | Radix heap (Q3) | `build_routing_surface_with`'s `open` heap only | Part of what remains of rank 3's heap cost after the packed key; unmeasured **[estimate]** | **Exact, argued** (§6.3); needs the pop-for-pop test | M | Inside R3 |
| 8 | Buffer reuse (D5) | `cartalith_erosion::stream_power_core_with` (`old_h`, `sed`, 15 iterations); `stream_power_routing` (~8 grids per call) **[read]** | Small on this PC: the recycling allocator bought no established time **[measured]** §7.3; the phone is untested | Exact | S | Inside R3 |
| 9 | Pairs plus moving hole (D1, Q1) and `u32` values (D4) in civ's heaps | `cartalith_civ::MinHeap`, `DijkstraHeap` | **No difference established** on the PC **[measured]** §7.2; the phone's smaller caches are where it could show **[estimate]** | Exact | S | Inside R3 (Dijkstra and flood families) |
| 10 | Static dispatch of the per-edge cost (Q6) | `cartalith_civ::road_dijkstra_multi`'s `edge_cost: Option<&dyn Fn>` | Unmeasured; one indirect call per edge when set **[estimate]** | Exact | S | Inside R3 (Dijkstra family) |
| 11 | Compress a save's rasters side by side (P4) | `cartalith_io::project::write_project` | At most part of 137 ms at 2048×1311 **[cited]** `SAVEFILE_COMPAT.md` §18.7; it matters at 16k and 32k | Exact (same bytes) | S | Before |
| 12 | Copy unchanged rasters on save (§9: 4c) | `write_project` (re-encodes every raster each save) | Unmeasured; matters at 16k and 32k and for autosave | Exact (same bytes) | M | Before; measure a 16k save first |
| 13 | Bit-packed masks (D3) | 60 `vec![false; n]`-shaped masks | Memory: 134 MB per mask at 16 384×8 192, where civilisation already pages (`PERFORMANCE_BENCHMARKS.md` §13.4); speed unmeasured | Exact | M | Inside R3 |
| 14 | `with_min_len` on per-pixel parallel loops (P1) | `render::finish_rgb` (`par_chunks_mut(3)`), the tile builder's RGB→RGBA copy | Unmeasured, small **[estimate]** | Exact | S | Before |
| 15 | FxHash or foldhash (H1) | civ and urban maps (`HashSet<usize>` ×32) | Not on a measured hot path; only if a profile shows hashing | Exact for lookups (§4.6) | S | Before, if a profile asks |
| 16 | `opt-level = 2` (§9: 1a) | `[profile.release]` | Unmeasured | Exact | S (one build, one §7.3 run) | Before |
| — | x86-64-v3 (B2) | build | **No gain; slower in 4 of 6 same-round pairs** **[measured]** §7.3 | Exact | — | **Do not adopt** |
| — | mimalloc (B4) | build | **No difference established**; two unexplained outliers **[measured]** §7.3 | Exact | — | **Do not adopt** on this evidence |
| — | AoS seed pair in the jump flood (D1) | `cartalith_civ::jfa_dist` | **No difference** **[measured]** §7.2 | Exact | — | Not worth it on the PC |

## 4. The catalogue

Each technique: what it is in two lines, a source, and what reading this codebase found. "Applies" means a concrete
site exists; the site and its number are in §3 when it ranks.

### 4.1 Build and toolchain

| # | Technique | What it is | Source | Here |
|---|---|---|---|---|
| B1 | LTO + `codegen-units = 1` | Lets LLVM inline across crates and units; costs link time. | Rust Performance Book, *Build Configuration* ("LTO can improve runtime speed by 10-20 % or more") **[cited]** | **Already in place** (§2) |
| B2 | `target-cpu` / ISA level | Lets LLVM use newer instructions (x86-64-v3: AVX2, BMI1/2, FMA, LZCNT, MOVBE); a binary built for it does not run on older CPUs. | Perf Book, *Build Configuration* **[cited]**; the x86-64 psABI microarchitecture levels **[recalled]** | aarch64 tried, no difference (§2). **x86-64-v3 measured here: no gain, slower if anything (higher in 4 of 6 same-round pairs); not recommended, and shipping it would also need runtime dispatch or a stated CPU floor** (§7.3). Rust never fuses `a*b+c` into an FMA on its own and no fast-math flag exists, so the level cannot move a float; the digest confirms it |
| B3 | Profile-guided optimisation | Build instrumented, run a representative workload, rebuild with the profile: better inlining, block layout and branch weights. | rustc book, *Profile-guided Optimization* (workflow; `llvm-tools-preview` for `llvm-profdata`; all flags must match) **[cited]**; Perf Book ("10 % or more") **[cited]** | **Applies, not measured**: `llvm-tools-preview` is not installed here. Exact (codegen only). Branchy serial code (heaps, floods, urban graph) is where PGO usually helps; the float-heavy per-cell passes much less **[estimate]** |
| B4 | Alternative global allocator | mimalloc / jemalloc / snmalloc replace the system heap; they keep freed blocks for reuse and shard free lists per thread. | Perf Book, *Build Configuration* **[cited]**; Leijen, Zorn, de Moura, *Mimalloc: Free List Sharding in Action*, APLAS 2019 **[recalled]** | **Measured here: no difference established (world −4 %, region +4 % by pooled median, two unexplained outliers)** (§7.3). Exact (allocation addresses never reach a value) |
| B5 | `panic = "abort"` | Drops unwinding tables. | Perf Book **[cited]** | **Does not apply** (§5) |
| B6 | Release `opt-level = 3`, no overflow checks | Cargo's release defaults. | Cargo reference **[recalled]** | In place by default; `opt-level = 2` unmeasured (§9, 1a) |

### 4.2 Data layout and memory

| # | Technique | What it is | Source | Here |
|---|---|---|---|---|
| D1 | Array of structures vs structure of arrays | Group the fields one access reads together (AoS) so a random access touches one cache line; split fields a streaming pass reads alone (SoA) so it touches none it does not need. | Intel 64 and IA-32 Architectures Optimization Reference Manual, data-layout guidance **[recalled]**; Algorithmica / HPC, *RAM & CPU Caches* **[recalled]** | **Applies.** `cartalith_civ::jfa_dist` reads `sx[j]` and `sy[j]` for every neighbour from two arrays: paired measured no difference (311 ms vs 327 and 305 ms in the two passes) (§7.2). `cartalith_civ::MinHeap` and `DijkstraHeap` keep priority and value in two `Vec`s and swap both (the form `cartalith_erosion::MinHeap` left on 2026-11-15): paired measured no difference established on this PC (§7.2) |
| D2 | Field order and padding | Order fields to avoid padding; pad to a cache line only against false sharing. | Mara Bos, *Rust Atomics and Locks*, ch. 7 **[recalled]** | **Does not apply** (§5): `repr(Rust)` reorders fields itself; the `repr(C)` structs are GPU-layout bound; padding was the prior note |
| D3 | Bit-packed masks | A `Vec<bool>` spends a byte per cell; a bitset spends a bit, 8× less memory and cache, at a shift and mask per access. | Knuth, TAOCP vol. 4A, bitwise tricks **[recalled]**; Lemire et al., Roaring bitmaps **[recalled]** | **Applies, not measured.** 60 `vec![false; n]`-shaped masks in `src/` (`done`, `closed`, `visited` in every flood). 2.7 MB each at 2048×1311, 134 MB at 16 384×8 192 where civilisation already pages (`PERFORMANCE_BENCHMARKS.md` §13.4) **[read]**. Exact |
| D4 | Narrower indices | `u32` instead of `usize` halves index arrays and heap entries. | Perf Book, *Type Sizes* **[recalled]** | **Applies.** `cartalith_civ::MinHeap` holds `(f32, usize)` in two `Vec`s (12 B/entry) and `DijkstraHeap` `(f64, usize)` (16 B); `u32` values cap the grid at 4 G cells, far above 32k² **[read]**. Exact |
| D5 | Buffer reuse instead of allocation in a loop | Allocate a scratch buffer once and clear or overwrite it per iteration; fresh large blocks also pay a page fault per 4 KiB on first touch. | Perf Book, *Heap Allocations* **[recalled]** | **Applies.** `cartalith_erosion::stream_power_core_with` takes `fld.to_vec()` and allocates `sed` every iteration when deposition is on; each `stream_power_routing` (7 per world at 2048×1311, §12.6) allocates eight whole-grid vectors (`order`, `rdist`, `done`, `filled`, the heap, `rcv`, `area`, `cc`, about 110 MB at 2048×1311) **[read]**. The allocator run (B4) bounds what reuse could buy: the recycling allocator bought no established time on this PC (§7.3), so reuse is expected to be small here; the phone is untested. Exact |
| D6 | Small-size optimisation (`SmallVec`, fixed arrays) | Keep short lists on the stack. | `smallvec` crate docs **[recalled]** | **Already in place** where it matters (`[usize; 8]` neighbour buffers). No other hot site found |
| D7 | Arenas | Bump-allocate many short-lived objects, free them at once. | `bumpalo` docs **[recalled]** | **Not evidenced.** The urban layout builds graphs per town; nothing measured says allocation is its cost. Measure (B4 on a town census) before considering |
| D8 | f32 instead of f64 | Half the memory and twice the SIMD lanes. | — | **§7p only** (§5): the precision follows the reference (`cartalith-rust-conventions`) |

### 4.3 Arithmetic and loops

| # | Technique | What it is | Source | Here |
|---|---|---|---|---|
| A1 | Strength-reduce `%` and `/` by a runtime value | Integer division is the slowest integer instruction (tens of cycles on many cores); a wrap of `x ± 1` needs one compare and an add, not two remainders. A compiler can only do this itself for constant divisors. | Agner Fog, *Instruction tables* (DIV/IDIV latencies) **[recalled]**; Granlund & Montgomery, *Division by invariant integers using multiplication*, PLDI 1994 **[recalled]**; Lemire, Kaser, Kurz, *Faster remainder by direct computation*, SPE 2019 **[recalled]** | **Applies, measured, exact.** `((nx % w) + w) % w` (two `i64` divisions) per neighbour per cell under world wrap, and `rem_euclid` (one), at **74 lines in 33 files** **[read]**, among them every hot flood and stencil: `stream_power_routing`, `mfd_area_scatter_*`, `glacial_core`, `route_sediment`, `build_routing_surface_with`, `d8_receiver`, `build_channels_core`, `wb_visit`, `cc_visit`, `road_dijkstra_multi`, `assign_plates`, `box_h` (four divisions per pixel per pass). Measured (§7.2): −9 to −15 % of the stream-power fill on its own (ranges overlap), a further −5 to −6 % on the world-frame routing surface after the packed key, −4 to −8 % on the world-frame Dijkstra (not established); the region-frame controls moved nothing. At stage level `v1` gave −2 % and −3.5 % terrain, not established (§7.3). Its case is the phone (§8) and that it rides along with A3 and Q2 |
| A2 | Bounds-check elimination | Slice once to the length the loop needs, iterate, or use `chunks_exact`, so LLVM proves the index in range; `get_unchecked` only with a profile and a SAFETY proof. | Perf Book, *Bounds Checks* **[recalled]** | **Applies, small.** Neighbour indices computed per cell (`filled[j]`) keep their checks; the checks are well-predicted branches. Gains here come as a side effect of A1/A5, not on their own **[estimate]** |
| A3 | Branch-light selection | Replace an unpredictable branch with a select (`cmov`/`csel`), or restructure so the data-dependent comparison feeds an index. | Algorithmica / HPC, *Branchless Programming* **[recalled]** | **Applies, measured.** The heap sift-down in `cartalith_erosion::MinHeap::pop` compares each child with the sifted entry; picking the smaller child first and comparing once picks the same child for any NaN-free priority: with the wrap, −28 % (world) and −17 to −19 % (region) of the fill, ranges apart (§7.2) |
| A4 | Lookup tables | Precompute a small function of a small domain. | — | **Already in place** (`d8_table`). `powf(1.1)` and `powf(0.5)` act on continuous values: no exact table exists |
| A5 | Cache blocking (tiling) | Walk a 2D grid in blocks so every cache line fetched is used whole. | Intel Optimization Manual, loop blocking **[recalled]**; Lam, Rothberg, Wolf, *The cache performance and optimizations of blocked algorithms*, ASPLOS 1991 **[recalled]** | **Applies, measured, exact.** `cartalith_terrain::box_v` (the vertical half of `gauss_blur`, about 20 callers) walks one column per task, using 4 bytes of every 64-byte line, then scatters the columns back serially. Sixteen columns per task: about 8× on the whole three-pass blur (40-48 ms → 5-6 ms), bit-identical (§7.2); with A3, the bulk of `v4`'s −13 % and −21 % terrain gain (§7.3) |
| A6 | Morton (Z-order) layout | Store a 2D grid so 2D-near cells are memory-near. | Morton 1966; Algorithmica **[recalled]** | **Does not apply** (§5) |
| A7 | Auto-vectorisation | Contiguous, check-free loops over independent cells let LLVM use SIMD; float reductions are not vectorised without reassociation, which is what parity needs. | Perf Book; LLVM vectoriser docs **[recalled]** | **Applies through A5 and B2.** The blocked `box_v` keeps 16 independent running sums per row, which LLVM can put in SIMD lanes, each lane's arithmetic unchanged |
| A8 | Explicit SIMD (`std::simd`, `wide`, `pulp`) | Write the lanes by hand. | `std::simd`: unstable on rustc 1.99.1 (E0658, `portable_simd`) **[measured]** | **Not now.** Exact only for lane-wise `+ - * / sqrt`; `powf`/`exp`/`js_*` have no exact lane form. Try A5/B2 first |
| A9 | Loop fusion | Merge per-cell passes over the same arrays to cut memory traffic. | Intel Optimization Manual **[recalled]** | **Applies, small.** E.g. `stream_power_routing`'s receiver pass and `cc` pass read the same arrays; exact when each value's arithmetic is unchanged. Not measured |
| A10 | Exact replacements that are not exact | `powf(x, 0.5)` → `sqrt`, `x / d` → `x * (1/d)`, `a*b+c` → `mul_add`. | `JS_SEMANTICS_AUDIT.md` §1.1 (Rust `pow` ≠ V8 on 0.04 %; `sqrt` correctly rounded) **[cited]** | **§7p only** (§5) |

### 4.4 Queues, sorting and graph search

| # | Technique | What it is | Source | Here |
|---|---|---|---|---|
| Q1 | Moving-hole sift | Carry the sifted entry in a register and write each displaced entry once, instead of swapping pairwise. | Knuth, TAOCP vol. 3, §5.2.3 **[recalled]** | Erosion's heap has it; **`cartalith_civ::MinHeap` and `DijkstraHeap` do not** **[read]**. Measured on the Dijkstra: no difference established on this PC (§7.2) |
| Q2 | Packed integer keys | A `(u32, u32)` tuple key compares field by field; one `u64` `(key << 32) | index` compares once and holds the same total order. | **[estimate]**, standard practice | **Applies, measured, exact**: `build_routing_surface_with`'s open heap. −16 to −18 % of the routing surface, ranges apart (§7.2) |
| Q3 | Radix heap / bucket queue | A priority queue for monotone integer keys: O(1) amortised per operation instead of O(log n). | Ahuja, Mehlhorn, Orlin, Tarjan, *Faster algorithms for the shortest path problem*, JACM 1990 **[recalled]** | **Applies exactly to one queue**: the routing surface's open heap (integer keys, a total order with the index, and every push above the last pop, §6.3). Not measured. Every other flood's heap breaks ties by heap shape, so a different queue there is §7p |
| Q4 | Priority-Flood with a plain FIFO for raised cells | Cells raised to the spill level need no heap. | Barnes, Lehman, Mulla, *Priority-Flood*, Computers & Geosciences 62 (2014): "up to 37 % faster" **[cited]** | **Already in** `build_routing_surface_with` (`pit`). **Not in** `stream_power_routing`'s fill or civ's water-body fill, where adding it changes the pop order: §7p (routed to the refactor by Ruling FL item 3) |
| Q5 | Dial's algorithm / A* / bidirectional search | Faster shortest paths with integer costs, a heuristic, or two fronts. | Dial 1969; Hart, Nilsson, Raphael 1968 **[recalled]** | **§7p**: costs are `f32`, and a different expansion order changes `prev` on equal-cost ties. The exact early stop is already in (`road_dijkstra_until`) |
| Q6 | Static dispatch in inner loops | A `&dyn Fn` called per edge blocks inlining; a generic parameter monomorphises it. | Perf Book, *Inlining* **[recalled]** | **Applies, small, exact.** `road_dijkstra_multi`'s `edge_cost: Option<&dyn Fn(..)>`, called 8 times per pop when set (`territory_sweep`, the guided way joins) **[read]**. Not measured |
| Q7 | `sort_unstable` and radix sorts | Unstable sorts skip the merge buffer; identical output when the comparator is a total order (no two elements equal). LSD radix is stable and exact for a total key. | Rust std docs **[recalled]** | **Applies, small.** 294 `sort_by`-family sites vs 71 unstable **[read]**; only those whose comparator ends in an index tie-break qualify (e.g. `cartalith_hydrology` `order.sort_by(.. .then(a.cmp(&b)))`). The two channel-cell sorts by `flow` (`strahler_from_receivers`, `channel_cell_drainage`) are stable and could be radix: channel cells only, small |

### 4.5 Parallelism

| # | Technique | What it is | Source | Here |
|---|---|---|---|---|
| P1 | Rayon granularity (`with_min_len`) | Stop rayon splitting below a useful chunk, so per-item overhead does not dominate tiny items. | rayon docs, `IndexedParallelIterator::with_min_len` **[recalled]** | **Applies, small.** One `with_min_len` in 200 parallel sites; per-pixel items in `render::finish_rgb` (`par_chunks_mut(3)`) and the RGB→RGBA copy in the tile builder (`par_chunks_mut(4)`) **[read]**. Not measured |
| P2 | `fold`/`reduce` instead of shared accumulators | Per-thread partials merged at the end; no locks or atomics in the loop. | rayon docs **[recalled]**; Bos ch. 7 **[recalled]** | **Already in place**: no `Mutex` or atomic inside a parallel loop (§2) |
| P3 | False sharing / cache-line padding | Pad data written by different threads onto different lines. | Bos, *Rust Atomics and Locks*, ch. 7 **[recalled]** | **Does not apply** (the prior note; §5) |
| P4 | Parallelise independent items | Whole independent jobs side by side. | — | **Applies, small**: the six rasters of a save are compressed one after another (`write_project`); compressed side by side they give the same bytes (zstd at a fixed level is deterministic) **[estimate]**. 137 ms at 2048×1311 today **[cited]** `SAVEFILE_COMPAT.md` §18.7 |
| P5 | Parallel serial floors | Priority floods, in-place jump floods, the D8 accumulation. | `TERRAIN_COMPUTE_METHODS_RESEARCH.md` §2 | **§7p, routed to the refactor** (Ruling FL item 3). The exact changes here shorten the same serial floors without touching their order |

### 4.6 Hashing

| # | Technique | What it is | Source | Here |
|---|---|---|---|---|
| H1 | A fast non-cryptographic hasher | `std`'s SipHash 1-3 is HashDoS-resistant and "relatively slow, particularly for short keys such as integers"; FxHash (`rustc-hash`) or foldhash is much faster for integer keys. | Perf Book, *Hashing*: in rustc, going back from fxhash to the default hasher cost "4-84 %" **[cited]** | **Applies, not on a measured hot path.** Every map in the workspace uses SipHash (no `rustc-hash`/`ahash`/`foldhash` dependency of our own) **[read]**. None in erosion, climate, noise or the floods; 190 mentions in civ, 43 in urban, mostly per-settlement or per-road sets (`HashSet<usize>` 32×) **[read]**. Exact for lookups; a site that *iterates* a map changes order (today's `RandomState` order is already random per process, so any such site is already nondeterministic and would show as a digest that differs between runs, which none does) **[estimate]** |
| H2 | `with_capacity` / `entry` | Pre-size; hash once. | Perf Book **[recalled]** | Minor: `build_routing_surface_with`'s two `BinaryHeap::new()` grow by doubling **[read]** |

### 4.7 I/O and codecs

| # | Technique | What it is | Source | Here |
|---|---|---|---|---|
| I1 | Codec and level choice; byte shuffle and delta | Pre-filter floats so a fast codec compresses well. | `SAVEFILE_COMPAT.md` §18 **[cited]** | **Already in place** (§2) |
| I2 | Faster deflate backend | zlib-rs / zlib-ng over miniz_oxide. | flate2 docs **[recalled]** | **Already in place** (§2) |
| I3 | Memory-mapped I/O | Map a file instead of reading it. | `memmap2` docs **[recalled]** | **Does not apply** (§5) |

## 5. Techniques that do not apply here, and why

| Technique | Why not here |
|---|---|
| `panic = "abort"` (B5) | A panic in a `#[func]` must reach gdext's catch and become a Godot error, not kill the editor or the app (`cartalith-rust-conventions`; 13 `catch_unwind` sites of our own besides gdext's) **[read]**. Abort would turn every recoverable engine panic into a crash |
| Cache-line padding, `#[repr(align(64))]` (P3, D2) | No atomics or locks are written from parallel loops; rayon writes disjoint blocks of at least a row. Nothing to separate (the owner's prior note) |
| Field reordering for padding (D2) | `repr(Rust)` already reorders fields; the `repr(C)` structs exist for `bytemuck` GPU uploads and must match WGSL |
| Morton / Z-order or tiled storage (A6) | Every tie-break in the reference is defined on the row-major index (ties by ascending index in the radix sort and the routing heap; scan order in the in-place jump floods), and every save, texture and GDScript reader assumes row-major. A Z-order grid is a rewrite of every consumer for a gain no measurement here points to; block-wise *traversal* (A5) gets the cache benefit without changing the layout |
| Memory-mapped I/O (I3) | Nothing reads a large raw file: saves are Zstandard/deflate zip entries that must be decoded anyway, exports stream out (`export_stream`), and the tile pyramid is compressed |
| f64 → f32, `powf(x, 0.5)` → `sqrt`, reciprocal multiplication, `mul_add` / FMA (D8, A10) | Each changes a rounding, so each moves generated output: §7p, ruling and re-baseline. The CPU pipeline's value is reproducing the reference's numbers (`cartalith-rust-conventions`); `pow` already disagrees with V8 on 0.04 % of arguments and `sqrt` on none (`JS_SEMANTICS_AUDIT.md` §1.1), so `powf(0.5)` → `sqrt` is not even an identity here |
| Fast-math, `-ffast-math`-style reassociation, vectorised float reductions | Reorders float additions. Not available in stable Rust anyway, and must stay so (`Cargo.toml`'s own comment) |
| A different queue for the heap-tie floods (Q3 elsewhere, Q4) | `cartalith_erosion::MinHeap` and civ's heaps break equal priorities by heap shape (the reference's sift order); the fill order then decides receivers and the order of `f32` additions downstream. Any other queue is a different world: §7p, already routed to the refactor |
| Ping-pong (parallel) jump floods, parallel D8 accumulation | Same: the in-place scan order is the answer (`PERFORMANCE_BENCHMARKS.md` §12.6, "Left serial, and why") |
| Dial's buckets, A*, bidirectional Dijkstra (Q5) | `f32` costs; different expansion order changes `prev` on ties |
| Huge pages / large pages | Windows needs `SeLockMemoryPrivilege`; Android gives an app no control |
| Software prefetch | The floods' neighbours are within a row of the popped cell (already near); the heap's own access pattern is the cost, which A3 attacks directly **[estimate]** |
| Arenas (D7) | No measurement points at allocation in the urban layout; the allocator run (B4) is the cheap test that would |

## 6. Why each "exact" change is exact

### 6.1 The wrap without division (A1)

At every site in the ranked table the column offset is `dx ∈ {-1, 0, 1}` and `0 ≤ x < w`, so `nx = x + dx ∈ [-1, w]`.
For that range `((nx % w) + w) % w`, `nx.rem_euclid(w)` and `if nx < 0 { nx + w } else if nx >= w { nx - w } else { nx }`
are the same integer for every `w ≥ 1` (checked by hand for `w = 1`: `-1 → 0`, `1 → 0` in all three). Only the index
changes how it is computed; every float operation, its operands and its order are untouched. Where the offset can exceed
`w` (`box_h`'s window ends, `xi ± r` with a radius that may exceed a small test grid; `assign_plates`' jump steps), use
the `while v < 0 { v += w } while v >= w { v -= w }` form, which is exact for any offset, or `rem_euclid` (one division
instead of two). Bit-identity was checked on every output in §7.2 and by the world digests in §7.3.

### 6.2 The packed key (Q2)

`Reverse<(u32, u32)>` orders by the first field, then the second. `(k as u64) << 32 | i as u64` is order-isomorphic to
that pair for every `k, i < 2^32`, so `BinaryHeap` makes the same comparisons with the same outcomes and pops the same
sequence. Indices stay below `2^32` at any grid this port offers (32 768² is 2^30 cells).

### 6.3 Why a radix heap would be exact for the routing surface only (Q3)

A radix heap requires every pushed key to be at least the last popped key. In `build_routing_surface_with` a cell goes to
`open` only if `surf[j] > up = next_up(surf[c])`, so its key is strictly above `key(surf[c])`; and `surf[c]` is never below
the last key popped from `open` (cells come off `open` in key order, and the `pit` cells are raised to at least
`next_up` of the cell that reached them). With the index in the low 32 bits the packed key is a total order, so the
radix heap pops exactly the `BinaryHeap`'s sequence. **[estimate]** — argued, not built; a build needs the
`pop for pop` test the erosion heap already has (`minheap_matches_the_swap_form_pop_for_pop`).

### 6.4 The branch-light sift-down (A3)

Today's `MinHeap::pop` sets `s = l` if `e[l] < x`, then `s = r` if `e[r] < min(x, e[l])`, and stops when `s = i`. The
variant picks `c = r` if `e[r] < e[l]` else `l`, and moves down only if `e[c] < x`. For NaN-free priorities the two pick
the same slot in every case: `e[l] < x` (then both take `r` exactly when `e[r] < e[l]`), and `e[l] ≥ x` (then both move to
`r` exactly when `e[r] < x`, which forces `e[r] < e[l]`, and both stop otherwise). Ties keep the left child in both
(strict `<`). **With a NaN priority they can differ**, so the change needs either a stated precondition (the fill reads
heights the engine never lets go NaN, with a `debug_assert!` at `push`) or the select form that evaluates the
original's own comparisons without branching. Checked bit for bit in §7.2 on the synthetic fields and by the digests in
§7.3.

### 6.5 The cache-blocked vertical blur (A5)

Each column keeps its own `f64` running sum, initialised over the same `k` sequence and updated with the same expression
`acc += src[i] as f64 - src[o] as f64` in the same `y` order; only *which thread computes which column, and in what
memory order* changes. Lanes never mix. The copy-back moves `f32` values without arithmetic.

### 6.6 Allocator, ISA level, PGO (B2-B4)

None of them changes a float operation in safe Rust: the allocator changes addresses, which no computation reads; the
ISA level lets LLVM pick other instructions for the same IEEE operations (Rust does not contract to FMA and has no
fast-math), and `powf`/`exp` are calls into the platform libm whatever the level; PGO changes inlining and layout. The
digests in §7.3 confirm the first two on both frames.

## 7. Measurements

### 7.1 Machine and method

AMD Ryzen 7 9800X3D (Zen 5, 8 cores / 16 threads, 96 MB L3), 31 GB RAM, Windows 11; rustc 1.99.1; the workspace's own
release profile (`lto = "fat"`, `codegen-units = 1`). **The machine was shared**: other sessions were building and
testing (`cargo build -p cartalith-godot`, `cargo test -p cartalith-civ --lib lake_balance`, later a workspace-wide
`cargo test`; total CPU read 12 % early in the session, 67 % during the builds before the micro runs and 65-67 % just
after the stage runs), so every comparison is interleaved inside one process
(micro) or across processes (stage), and every spread below includes that load. Per `MISTAKES.md`, a difference counts as
**established** only where the min..max ranges do not overlap; otherwise it is reported as *no difference established*
whatever the medians say.

- **Micro-benchmarks** (`evidence/perf-techniques-2026-12-07/zz-perf-bench/`): each holds a **verbatim copy** of the
  shipped loop ("orig", copied from `7d88be13`) beside the variant, checks every output **bit for bit** against orig
  (the `bit-identical=` lines below are its own output), then times them interleaved (orig, v1, v2, orig, ...) after one
  warm-up. 9 timed repetitions (5 for the jump flood); the whole set was run twice, in separate processes (passes A and
  B). The input is a synthetic 6-octave value-noise fBm from `cartalith-noise` (periodic in x for the world frame), at
  2048×1024 (world, wrapped) and 2048×1311 (region, the New World default), sea at 0.40-0.45: a proxy with real pits,
  flats and coasts, **not** the tectonic field.
- **Stage benchmarks**: `cartalith_godot::device_stage_bench` (the world the app makes, `params::defaults()`, seed 12345,
  CPU path, 16 rayon threads) built in scratch worktrees as five variants (§7.3), each run in its own process, rounds
  interleaved, 5 s apart, `SNAP_REPS=2 SNAP_WARM=1`, both frames: region (2048×1311, 800 km) and world (`SNAP_WORLD=1`,
  2048×1024, 40 075 km).

### 7.2 Micro-benchmarks (ms, median (min..max); pass A / pass B)

| Loop (symbol of the shipped original) | Frame | Original | Variant 1 | Variant 2 | Bit-identical |
|---|---|---|---|---|---|
| Stream-power fill + receivers (`cartalith_erosion::stream_power_routing`, `MinHeap`) | world | 233.9 (198.9..250.6) / 234.9 (192.5..248.8) | wrap without division: 213.5 (178.0..219.5) / 199.3 (170.6..217.8) | + branch-light `pop`: **169.5 (142.1..179.8) / 166.6 (138.0..177.9)** | yes, all outputs |
| same | region | 279.7 (227.6..290.8) / 220.1 (218.4..229.5) | 269.7 (223.8..284.6) / 218.0 (214.6..222.0) (control: no wrap in a region) | + branch-light `pop`: **232.8 (186.5..240.4) / 178.6 (176.7..188.2)** | yes |
| Routing surface (`cartalith_hydrology::build_routing_surface_with`, `FillTilt::Breadth`; the app's `basin_routing` runs `Floor`, the same open heap plus a tilt heap the variant leaves alone) | world | 89.8 (89.0..91.2) / 86.6 (86.0..87.1) | packed `u64` key: **75.0 (74.2..76.5) / 72.7 (71.6..79.4)** | + wrap without division: **71.0 (69.8..72.8) / 68.2 (67.1..68.8)** | yes |
| same | region | 111.1 (107.9..118.7) / 107.4 (106.3..108.0) | packed: **90.7 (90.1..114.8) / 89.2 (88.0..93.7)** | + wrap (control): 92.8 (91.7..115.9) / 90.7 (89.5..93.3) | yes |
| Gaussian blur, 3 × (H + V), radius 12 (`cartalith_terrain::gauss_blur`, `box_h`, `box_v`) | world | 40.2 (39.5..41.1) / 39.3 (38.7..41.8) | `box_h` wrap without division: 37.9 (36.3..45.5) / 36.4 (36.2..37.3) | + `box_v` in 16-column blocks: **5.0 (4.5..5.5) / 5.0 (4.7..5.2)** | yes |
| same | region | 48.2 (47.7..49.2) / 48.5 (48.0..65.2) | 48.3 (47.7..49.9) / 50.3 (48.1..62.4) (control: no wrap) | + blocked `box_v`: **6.0 (5.7..6.6) / 6.3 (5.6..7.4)** | yes |
| Road Dijkstra (`cartalith_civ::road_dijkstra_multi`, `DijkstraHeap`) | world | 287.4 (236.0..315.3) / 300.6 (236.7..316.8) | heap as pairs + moving hole: 301.8 (238.3..310.8) / 301.4 (238.7..310.8) | + wrap without division: 275.6 (221.3..284.4) / 276.1 (226.6..287.0) | yes |
| same | region | 371.2 (290.4..390.6) / 345.7 (288.7..396.6) | 371.1 (297.8..378.4) / 339.3 (290.7..378.2) | 354.8 (290.9..369.6) / 338.9 (293.6..373.4) | yes |
| Coast distance jump flood (`cartalith_civ::jfa_dist`) | region | 311.1 (309.3..466.7) / 312.2 (308.1..474.9) | seed pair as `[i32; 2]` (AoS): 327.3 (300.7..465.7) / 305.3 (300.2..476.6) | — | yes |

**Reading it.**

- **Established** (ranges apart in at least one pass, medians lower in both): the branch-light heap `pop` with the
  division-free wrap (**−28 %** world, **−17 to −19 %** region, against the original); the packed routing key (**−16 to
  −18 %**) and, in the world frame, packed plus wrap (**−21 %**); and the cache-blocked vertical blur, **about 8× on the
  whole three-pass blur** (40-48 ms to 5-6 ms), in both frames.
- **Not established on its own**: the division-free wrap in the fill (medians −9 % and −15 %, ranges overlap). It rides
  along with the branch-light `pop` above, and it is the variant that should matter more on a phone (§8).
- **No difference established** on this machine: the Dijkstra heap as pairs, the Dijkstra wrap, and the jump flood's
  AoS pair. The 96 MB L3 holds every array of a 2048-wide grid here, which is the case where layout matters least; these
  three stay candidates for the handset measurement only.
- The controls behaved: the wrap variants changed nothing measurable in the region frame, where no wrap runs.

### 7.3 Stage benchmarks: five builds of the app's world generation

Five release builds of `cartalith-godot`'s test binary, each run as `device_stage_bench` (§7.1):

| Build | What changed against `base` | Commit |
|---|---|---|
| `base` | nothing: the tree as it was | `7d88be13` |
| `v1` | the wrap without division (A1) at the hot sites: `stream_power_routing`, both `mfd_area_scatter_*`, `glacial_core`, `lowest_neighbour`, `route_sediment`, `build_routing_surface_with`, `d8_receiver`, `build_channels_core`, `wb_visit`, `cc_visit`, `road_dijkstra_multi`; plus the packed key (Q2) in `build_routing_surface_with` (`apply_v1.py`) | `7d88be13` |
| `v4` | `v1` plus `box_h`'s wraps in the while form, the 16-column blocked `box_v` (A5), and the branch-light `cartalith_erosion::MinHeap::pop` (A3) (`apply_v4.py`) | `7d88be13` |
| `x86v3` | `base`'s code built with `RUSTFLAGS=-C target-cpu=x86-64-v3` (B2) | `d56baf76` |
| `mi` | `base`'s code with `mimalloc` 0.1.52 (default features off) as the global allocator in `cartalith-godot` (B4) | `d56baf76` |

`x86v3` and `mi` were built from a worktree two commits later than the others. Those two commits touch only the town
layout's river binding and add its switch (`WorldParams::urban_junction_nearest`, "read fresh each time a layout is
asked for"), which this benchmark never runs. The digests below are identical. The difference in code layout is a
confound for those two builds and is disclosed here rather than ruled out.

**Load.** Rounds 2 and 3 overlapped other sessions' `cargo test` runs; the machine read 65-67 % total CPU just after.
Samples of 11-22 s against a normal 6-7 s, in several builds, are those collisions. Pooled over the six samples, **every
range overlaps base's**, so by the `MISTAKES.md` rule no pooled difference is established. Each round ran the five builds
back to back, within about four minutes, so a same-round comparison shares most of the load. The last column counts the
same-round pairs whose two samples lie entirely below base's (or above, marked).

Terrain stages total ("terrain total") and the whole generation ("TOTAL", terrain plus civilisation), seconds, median
(min..max) over 2 reps × 3 rounds:

| Frame | Build | Terrain total | vs base | TOTAL | vs base | Same-round pairs apart from base |
|---|---|---|---|---|---|---|
| region 2048×1311 | base | 6.779 (6.441..7.380) | — | 10.035 (9.511..10.660) | — | — |
| | v1 | 6.634 (6.469..7.641) | −2.1 % | 9.893 (9.559..11.251) | −1.4 % | 0 of 3 |
| | **v4** | **5.867 (5.555..8.463)** | **−13.4 %** | **9.202 (8.724..12.145)** | **−8.3 %** | **2 of 3 below** (r1, r2); r3 overlaps |
| | x86v3 | 6.889 (6.460..8.872) | +1.6 % | 10.265 (9.648..13.087) | +2.3 % | 1 below (r1), 2 above (r2, r3) |
| | mi | 7.061 (6.192..22.460) | +4.2 % | 10.673 (9.194..25.790) | +6.4 % | 1 above (r2, its 16 s sample) |
| world 2048×1024 | base | 6.188 (5.485..6.623) | — | 9.489 (8.602..9.950) | — | — |
| | v1 | 5.972 (5.498..7.292) | −3.5 % | 9.445 (8.676..11.160) | −0.5 % | 2 below (r1, r3), 1 above (r2) |
| | **v4** | **4.894 (4.761..6.931)** | **−20.9 %** | **7.978 (7.893..11.738)** | **−15.9 %** | **2 of 3 below** (r1, r3); r2 overlaps |
| | x86v3 | 6.777 (6.149..11.225) | +9.5 % | 10.641 (9.777..16.393) | +12.1 % | 0 below, 2 above (r2, r3) |
| | mi | 5.928 (5.734..6.678) | −4.2 % | 9.219 (9.102..10.163) | −2.8 % | 1 below (r1) |

`v4` by stage, median against base's (region / world): Tectonics 2.896 vs 3.476 s (−16.7 %) / 2.559 vs 3.282 s
(−22.0 %); Volcanism & impacts −7.1 % / −16.7 %; Erosion 0.522 vs 0.638 s (−18.2 %) / 0.428 vs 0.533 s (−19.7 %);
Hydrology −3.0 % / −13.4 %; Climate −7.3 % / −12.5 %; civilisation +4.0 % / −4.6 % (v4 does not touch civilisation
beyond `v1`'s wraps). Full per-stage tables: `logs/stage_combined.txt`.

**Against a quieter baseline.** Earlier in the session, with the machine near 12 % load, `base` ran alone for five reps
per frame (`logs/base_region.log`, `logs/base_world.log`, same digests). Terrain total was 6.526 s (6.357..6.746) in
the region frame and 5.520 s (4.676..5.834) in the world frame. `v4`'s region median, 5.867 s, is below that quieter
run's minimum, so the region gain survives the load question. `v4`'s world median, 4.894 s, falls inside the quieter
world range, so the world figure (−21 %) is partly the load on `base` in the interleaved rounds. The idle-machine rerun
in §8 settles it.

**Reading it.**

- **v4 is the result.** In four of the six same-round pairs both of its samples lie below both of base's. The other two
  are the rounds the load hit hardest (v4 samples of 8.46 s and 6.93 s). The digest is unchanged in both frames. Its gain is largest where blur and
  wrap both run (world: −21 % terrain), and it is still −13 % in the region frame, where no wrap runs at all.
- **Most of it is what `v4` adds to `v1`: the blocked blur and the branch-light heap pop.** The split between the two
  was not measured. `v1` alone, with every hot wrap and the packed key, moved terrain by −2 % in the region frame (no
  pair apart) and −3.5 % in the world frame (two pairs below, one above): likely real in the world frame, not
  established. Both of `v4`'s additions run inside Tectonics and inside Erosion. In Tectonics, `orogen_dissect` runs the
  stream-power kernel for 24 iterations over the belt (`OrogenTuning::dissect_iters`, with `orogen_relief` on in the
  app), and `apply_orogen_relief` blurs **[read]**. The micro-benchmarks put the blur's saving at 35-42 ms per
  three-pass call and the heap's at 40-65 ms per fill, so both are plausible contributors at this size
  **[estimate]**. A profile (§8) would split them.
- **x86-64-v3 gave nothing, and was if anything slower** (higher in four same-round pairs, lower in one). No gain, and
  a binary that refuses to start on pre-AVX2 CPUs: not recommended.
- **mimalloc: no difference established.** World −4 % and region +4 % by pooled median. Its two region rep-0 samples
  (16.0 s and 22.5 s terrain) are the largest outliers in the run. They are not explained: they could be the load, or
  the allocator returning pages under memory pressure **[estimate]**. Either way, nothing here justifies a new
  dependency, and it bounds D5: on this machine an allocator that recycles freed blocks bought no established time, so
  hand-written buffer reuse is not expected to buy much either.

### 7.4 Digests and binaries

Every build produced base's digest in every run (`DIGEST` lines in `logs/stage_*.log`; each also printed `1 passed`):

| Frame | Digest (all five builds, all 30 runs) |
|---|---|
| region | `terrain=9b2a4a8a45c5dba0 civ=b9af87aad3fc9260 settlements=47 ways=65` |
| world | `terrain=8291e2d4492fe203 civ=2830ecd09b9121b9 settlements=47 ways=70` |

The terrain digest hashes `field`, `temperature`, `rainfall`, `flow_discharge` and `river_mask`, bit for bit. The civ
digest hashes every settlement and way (`cartalith_godot::device_stage_bench`). It does not hash every retained field,
but each hashed field is downstream of the changed code. Binaries (MD5, from `release/deps/cartalith_godot-*.exe`):
`base` 34d2eb9d368871f3832303a73060df66, `v1` 070d94b6b4efbef6713e23e841c8a0ef, `v4` 204b80983a01150cedd8cf70d4e52335,
`x86v3` f4e9b4e599a475c204002dbdb4f90e49, `mi` 1a08495414488cadce8b25faf5654593. Build times from cold, one each, `-j 4`:
base 10 m 37 s, v1 9 m 20 s, x86v3 11 m 05 s, mi 10 m 54 s, v4 9 m 30 s (incremental over v1's target).

### 7.5 Reproduce

All under a scratch root, never the main checkout, and with the machine otherwise idle:

1. `git worktree add --detach C:/cw/<scratch> 7d88be13`. For a variant, run `python apply_v1.py`, then `apply_v4.py`,
   from that worktree's `cartalith-native/crates`. They edit by exact literal match and assert each occurrence count.
2. `CARGO_TARGET_DIR=C:/cw/<target> cargo test --release -p cartalith-godot --lib --no-run -j 4`, then copy the newest
   `release/deps/cartalith_godot-*.exe`.
3. `run_stage.sh`, which runs each binary as `SNAP_WORLD=0|1 SNAP_REPS=2 SNAP_WARM=1 <exe> device_stage_bench --ignored
   --nocapture --test-threads 1`, then `python -I stagecombine.py <dir>`.
4. Micro: copy `zz-perf-bench/` into the scratch workspace's `crates/`, build it with `cargo build --release -p
   zz-perf-bench`, and run `run_micro.sh`.

Only `APPDATA`, `LOCALAPPDATA` and `CARTALITH_CONFIG_PATH` may be pointed at scratch. Overriding `USERPROFILE` breaks
rustup.

## 8. Not verified, and what to measure next

- **The handsets.** Nothing here ran on the 6T or the Pad 3 (no device was attached this session). The division
  (A1), the heap (A3) and the blocked blur (A5) are the three where the phone should gain *more* than the PC: integer
  division is slower relative to the rest on the Cortex-A75 than on Zen 5, and the 6T's 2 MB L3 does not hold a
  2048×1311 grid where the 9800X3D's 96 MB does (`PERFORMANCE_BENCHMARKS.md` §12.6 found the same split for the
  dissection's incision loop) **[estimate]**. To measure: build the micro-benchmark for `aarch64-linux-android`
  (`cargo ndk -t arm64-v8a build --release -p zz-perf-bench` from a scratch copy of `evidence/.../zz-perf-bench/`),
  push it to `/data/local/tmp`, and run it as §12.5 runs `snap_bench`, one cooldown per run.
- **PGO (B3).** Needs `rustup component add llvm-tools-preview` (or `cargo-pgo`) on this machine first; then an
  instrumented build, `device_stage_bench` on both frames as the training run, the merge, the optimised build, and the
  §7.3 comparison. For Android the instrumented `.so` must write its `.profraw` somewhere the app can (`LLVM_PROFILE_FILE`
  under the app's files directory): not tried.
- **The radix heap (Q3)**, the bitset masks (D3), buffer reuse in `stream_power_core_with` (D5), static dispatch of
  `edge_cost` (Q6), parallel raster compression (P4) and FxHash (H1): argued or estimated only.
- **The synthetic field is not the tectonic field.** §7.2's floods ran on value-noise fBm; the heap's frontier size and
  the number of raised cells depend on the terrain. §7.3's stage runs are the real worlds and carry the digest.
- **The urban layout and the render tile builders** were read, not measured: no technique here showed a site there that
  beats the generation floors on evidence. A town census (`way_census`-style) under the allocator (B4) is the cheap first
  measurement if town layout time matters.
- **The stage runs were on a shared machine.** Rounds 2 and 3 collided with other sessions' `cargo test` runs (§7.3). A
  rerun of `base` against `v4` on an idle machine, five rounds, would turn "four of six same-round pairs" into a pooled
  result. Re-run `x86v3` and `mi` only if someone wants them reopened.
- **`opt-level = 2` (§9, 1a)**: one build and one §7.3 run.
- **A profile of Tectonics.** It is the largest stage, and it fell 17-22 % in `v4`. A `samply record` of
  `device_stage_bench` under a `profiling` profile (§9, 1f) would split that between the blur and the heap, and say
  what is left in it.

## 9. Owner-supplied ChatGPT note, checked

The owner passed on a ChatGPT research note on Rust performance for Cartalith (2026-12-07). It is an AI-written source.
It is treated here as a list of claims, not evidence. Each point was checked against the code at the symbol named, and
sources are cited only where a primary one was read or recalled; the note itself is cited for nothing. Verdicts:
**applies** (a site exists and nothing does it yet), **already done** (the symbol does it), **does not apply** (no site
on evidence), **wrong** (the claim is false for this project).

| # | The note's point | Verdict | What the code shows, and what is new |
|---|---|---|---|
| 1a | Benchmark `opt-level` 2 against 3 | **Applies, not measured** | Release uses Cargo's default `opt-level = 3` **[read]** `cartalith-native/Cargo.toml`. No measurement of 2 exists in the tree. It is exact (codegen only, as §6.6 argues for the ISA level) and costs one build plus one §7.3 run: a cheap item for the next measurement pass. New |
| 1b | `lto = "thin"`, `codegen-units = 1` | **Already done** | Fat LTO and one codegen unit, measured before being kept (§2; `PERFORMANCE_BENCHMARKS.md` §12.2). Thin LTO would only shorten the link (10 m 57 s for the Android test binary, `Cargo.toml`'s comment); a speed gain over fat is not expected **[estimate]** |
| 1c | Strip symbols | **Applies, size only** | No `strip` key in `[profile.release]` **[read]**. Cargo strips debuginfo by default when a profile has none **[recalled: Cargo reference, `strip`]**; `strip = "symbols"` would shrink the `.so` in the APK further. It does not change speed. `profile.android-dev` already strips debuginfo |
| 1d | Keep `panic = "unwind"` | **Already done** | The default; §5 explains why abort must stay out (13 `catch_unwind` sites of our own besides gdext's) |
| 1e | `overflow-checks` | **Already done** | Off in release (Cargo's default) **[recalled]**; turning them on costs speed and gains nothing the tests do not already catch in `dev` |
| 1f | A separate `profiling` profile with debug symbols | **Applies, new, S** | None exists **[read]**. `[profile.profiling]` with `inherits = "release"` and `debug = "line-tables-only"` keeps release codegen and lets a sampling profiler name lines. It is what point 11's profilers need; this pass had no profiler and could only time stages (§8) |
| 2a | `with_capacity`, avoid `clone` | **Applies, minor** | H2 (§4.6): the two `BinaryHeap::new()` in `build_routing_surface_with` grow by doubling. The one clone on a hot path is `stream_power_core_with`'s `old_h = fld.to_vec()`, which is needed as a value; reuse is the fix (2b) |
| 2b | Reuse buffers via `clear()`; keep persistent data apart from scratch | **Applies (D5)** | `cartalith_erosion::stream_power_core_with` allocates `old_h` and `sed`, two whole-grid `f32` vectors, on each of the app's 15 iterations (`WorldParams::defaults`: `StreamParams { iters: 15, deposit: 0.3 }`) **[read]**; `stream_power_routing` allocates about eight per call, seven calls per world. Exact. The mimalloc run (§7.3) is the bound on what reuse can buy. Persistent and scratch are already apart: `WorldState` holds the persistent fields, and stage scratch is local (`MEMORY_OPTIMIZATION_SCOPE.md` R2 removed the retained `flow_area`) |
| 2c | Compact structs, arenas (`bumpalo`), inline small collections | **D4 applies; D7 not evidenced; D6 already done** | §4.2 |
| 2d | IDs, enums and interned strings instead of `String` | **Does not apply on evidence** | Settlements, roads and cells are already addressed by index. The `String`s found per item are off the generation path, e.g. `cartalith_civ::JpPointInfo`'s `biome` and `terrain` per journey-planner route point (that code is being edited by another lane; read only) |
| 3 | SoA for the elevation, climate, hydrology and biome grids | **Already done** | `cartalith_engine::WorldState` holds one `Vec` (or `Arc<Vec>`) per field (`field`, `plate_id`, `boundary_mask`, `stress_field`, `age_field`, ...) **[read]**. The one AoS candidate found, the jump flood's seed pair, measured no difference (§7.2). A struct per cell would make every single-field pass read every field |
| 4a | No terrain recompute on a style change | **Already done** | `set_look` stores the look name and nothing else; the next paint rebuilds the render, not the world **[read]**. The render caches (`warm_render_caches`, keyed by `drawn_water_key`, `river_network_key_str`, `river_paint_key`) recompute their key from live state and miss on any change, so they are never stale **[read]** |
| 4b | No repeated containment tests or coordinate conversions | **Already done where measured** | Colour-paint marks use `cartalith_spatial::colour_paint::BucketIndex`; no measurement points at another repeated test |
| 4c | Do not re-serialise unchanged data | **Applies, new, M, not measured** | `cartalith_io::project::write_project` re-encodes every raster on every save; `raw_copy_file` (copying a compressed entry from the previous archive) appears only in tests **[read]**. At 2048×1311 the whole write is 137 ms (**[cited]** `SAVEFILE_COMPAT.md` §18.7), so it matters only at 16k and 32k and for autosave. Copying an unchanged entry gives the same bytes, so it is exact; it needs a per-raster change flag. Measure a 16k save before building |
| 5 | Spatial indexes (`rstar`, quadtree, k-d tree, uniform grid) | **Already done** | Uniform-grid indexes exist wherever the item count is large: `cartalith_civ` `RoadProximityIndex`, `landmark::Buckets`, `way_audit::SegIndex`; `cartalith_godot::bank_site::StrokeIndex`; `cartalith_spatial::colour_paint::BucketIndex`; `cartalith_terrain::volcano_attr::VolcanoIndex` **[read]**. A generic `QuadTree<T>` was built and **retired on 2026-09-22 for want of a caller** (`cartalith_spatial`'s module doc). Settlement picking (`cartalith_civ::tools::civ_pick_place_at`) scans tens to hundreds of places, where an R-tree would not pay **[estimate]**. No new site found |
| 6 | Incremental recompute through a stage graph with dirty regions; downstream rivers kept correct | **Already done at stage level; tile level is not this document's** | `cartalith_engine::staleness::pipeline_stage_graph` and `recompute_stale` re-run only the stale stages after `sculpt_commit` and `carve_fjords`; `cartalith_spatial::DirtyTracker` exists **[read]**. Tile-level dirtying meets the note's own caveat head on: discharge is global, so an upstream edit moves every cell downstream. That design is `WORLD_SCALE_TERRAIN_PLAN.md`'s cut-out regeneration and is not redesigned here |
| 7 | Large batches, no contended state, platform-aware worker limits, and "your preference to avoid Rayon" | **Wrong premise; the rest already done** | **Cartalith uses rayon throughout** (200 parallel sites **[read]**), and no ruling says to avoid it. Do not adopt that part of the note. Worker limits are platform-aware: `cartalith_engine::ensure_thread_pool` sizes the pool with `auto_thread_count` from the cpuset (§2). No contended state inside parallel loops (§2). Batch size is P1 (`with_min_len`), small |
| 8 | Auto-vectorise first; `std::simd` is nightly-only, so use runtime detection with a scalar fallback; never ship `target-cpu=native` | **Agrees; partly applies** | Auto-vectorisation comes through A5 (the blocked `box_v` gives LLVM 16 independent lanes). `std::simd` is still unstable: rustc 1.99.1 on stable rejects `use std::simd::f32x4` with E0658, "unstable library feature `portable_simd`" **[measured]**. Runtime detection (`is_x86_feature_detected!`, which compiles and runs on stable here **[measured]**, with `#[target_feature(enable = "avx2")]` **[recalled]**) is how an ISA-level gain would reach PCs without dropping older ones, if one is ever measured; B2 measured none (§7.3). On Android NEON is baseline, and the dot-product baseline was tried with no difference (§2). Never `native`: agreed; §7.3 builds for the fixed level x86-64-v3 only |
| 9 | Batch geometry; no Godot node per feature; `RenderingServer`; instancing | **Already done** | `map_overlay.gd` draws everything in `_draw` (about 100 draw calls; 6 `add_child`/`.new()` in 11 685 lines) and drives its front and back sets as `RenderingServer` canvas items (`canvas_item_clear`, `canvas_item_set_clip`) **[read]**. The 3D view instances patches with a `MultiMesh` (`view3d_gate.gd`, `view3d_quadtree.gd`). LOD tiles are one `TextureRect` per tile (`lod_bridge`'s doc). No node-per-feature site found |
| 10 | Tiled, memory-mapped world data (`memmap2`), lazy loading, bounded LRU caches, dirty tiles | **mmap does not apply (§5); caches already bounded; tiling is another plan's** | The tile cache is bounded by `cartalith_render::lod_worker::LodBudget::cache_tiles` (32 tiles, about 8.4 MB), and `menus.gd::_enforce_atlas_cap` evicts baked chunks **[read]**. Tiled world storage is `WORLD_SCALE_TERRAIN_PLAN.md`'s design (parked behind the refactor); not redesigned here |
| 11a | Criterion or Divan benches; `dhat`; `cargo-bloat` | **Applies, optional** | None is a dependency **[read]**. The stage harness (`cartalith_godot::device_stage_bench`) and this pass's interleaved micro-benchmark already report median (min..max) under the `MISTAKES.md` rule. Divan or Criterion would standardise the micro side. `dhat` would confirm D5 before building it. `cargo-bloat` measures size, not speed |
| 11b | `samply` or `cargo-flamegraph` | **Applies, new, the most useful item here** | No sampling profiler is installed on the PC **[read, this session]**. This pass could only time stages and read code. Tectonics (3.3-3.5 s in `base`, the largest stage, §7.3) was read but not profiled. A `samply record` of `device_stage_bench` built with the 1f profile would attribute it |
| 11c | Perfetto on Android | **Applies; already identified** | `simpleperf` is not usable from the `adb shell` user on either handset (`PERFORMANCE_BENCHMARKS.md`). `ANDROID_BUILD_SCOPE.md` records that a real input-latency figure needs Perfetto, "which was not set up" |
| 11d | Godot profiler with CPU and GPU timed separately; p50/p95/p99 for interactive operations | **Already done in part** | Percentile bars exist where frames matter: LOD-D6's "p99 frame ≤ 33 ms" (`view3d_gate.gd`), and `ANDROID_BUILD_SCOPE.md`'s scroll measurement (median, p95, max) **[read]** |
| 11e | Sustained (thermal) runs on the Pad 3 and the OnePlus 12 | **Already done on the Pad 3** | `PERFORMANCE_BENCHMARKS.md` §12.4 point 3: the Pad loses about a third of its speed after about two minutes, and the 6T does not throttle. The method already puts a cooldown between runs. The OnePlus 12 appears once, for a redraw measurement (`ANDROID_BUILD_SCOPE.md`) |
| 12 | No LLM refactor that changes several geographic subsystems at once | **Already the rule** | `CODEBASE_REFACTOR_PROPOSAL.md` R2: "One family per step ... No step mixes two families", each behind a proof gate. This document's exact changes follow it (§3's "inside R3" column) |

**What the note adds that this document did not already have:** 1a (measure `opt-level = 2`), 1c (`strip = "symbols"`
for APK size), 1f with 11b (a `profiling` profile and a sampling profiler, so the next pass can attribute Tectonics
instead of reading it), and 4c (copy unchanged rasters on save, worth measuring at 16k). Each is exact: none moves a
generated value.
