# Memory optimization: real measurement first, then targeted fixes

> **Lean since 2026-11-29 (Ruling IG).** The original (1 255 lines of measurement narration) is frozen as `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md`. Kept: the scope, what is out of scope, the ranked and costed list of candidates (6), what is not a candidate (7), what is left for the owner and the phone projection. **Open:** lower the suitability plateau only if the handset peak says so (`OUTSTANDING_WORK.md`).

Prompted directly by the owner (2026-08-16): "when generating a new map it
consumes a ton of memory. Please find out where the memory usage comes
from and optimise it." Investigated with real, hands-on measurement before
writing this scope — the same discipline every other piece of work in
this project follows (`cartalith-porting-discipline`: verify, don't
assume).

> **This document defines the memory work — the measurements, the ranked
> R1-R8 candidate list and the reasoning behind each — and does not track
> which of them have landed.** Every figure below is a reading taken on the
> date of the section that carries it, on the hardware that section names.
> Which candidates are built is a status question and lives in
> `cartalith-native/docs/STATUS.md`, the single source of truth for this port.
>
> **Three numbering schemes meet here.** This document's own numbered
> subsections are §1-§8 of *The generation peak, measured field by field*
> (§6 is the ranked R1-R8 list, §8 the binding-constraint verdict — both
> cited from elsewhere). A bare §47, §50, §52 or §54 is a section of
> **`archive/GUI_GAP_REGISTER.md`**, and MEM-01…MEM-04 are that register's rows in
> its §52. `STATUS.md`'s MEM-1…MEM-15 are a third, unrelated set of IDs for
> this document's milestones.

## Real measurement already done (2026-08-16, this session)

Windows private bytes sampled every 3 s while a default 2048 squared world generated (windowed app), 2026-08-16: the starting point of the pass. Cut 2026-11-29 (Ruling IG); the tables, commands and method are in `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md` under the same heading.

## Working hypothesis for the peak (static code read, not yet confirmed by instrumentation)

A static read of `compute_civilisation()` found about 436 MB of simultaneously alive locally scoped arrays at the point `build_settlement_suitability` runs; confirmed by the first pass. Cut 2026-11-29 (Ruling IG); the tables, commands and method are in `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md` under the same heading.

## In scope

1. **Instrument and confirm** where peak memory actually comes from —
   real measurement, not another guess. Consider: coarse-grained (memory
   checkpoint before/after each major pipeline stage — substrate, height,
   climate, erosion, hydrology, then each `compute_civilisation()` stage)
   is likely sufficient to find the dominant contributor(s) without
   needing a full allocation profiler.
2. **Targeted fixes** for whatever the real dominant cost(s) turn out to
   be — likely candidates given the hypothesis above: dropping large
   intermediate fields explicitly (`drop(x)`) once genuinely no longer
   needed rather than relying on end-of-function scope exit, restructuring
   `ResourcePotentials`/`build_resource_potentials` if it's confirmed as
   a real, worthwhile saving, or something else the instrumentation
   reveals that this document hasn't anticipated.
3. **Re-measure after fixing** — the same real windowed-app technique
   used to find this, confirming the peak actually dropped by a real,
   reported amount, not just "the code looks like it should use less."

## Out of scope

- The transient double-peak seen between two consecutive generations (run
  2's peak was ~207 MB higher than run 1's) — plausibly just old/new
  `WorldState` briefly co-existing during the replace, not measured
  precisely enough to say more; note it, don't chase it unless it turns
  out to be a real separate issue once the main peak is understood.
- GPU integration's own memory profile (a separate concern — GPU buffers
  are a different memory pool/lifecycle than CPU heap allocations covered
  here).
- Resolution-range policy changes (e.g. capping the UI's max resolution
  lower) — a product decision, not this investigation's call to make
  unilaterally; report the real numbers at each size if reachable, let
  the owner decide if the range itself needs revisiting. (§8 below supplied
  the numbers, and the owner ruled on them: `LARGE_ITEM_RULINGS.md` Ruling
  AH.)

## Done means

Real before/after peak-memory numbers at the same real-app measurement
technique used here, at minimum at 2048² (the default when this was
written); a clear,
honest account of what the actual dominant cost turned out to be
(confirming or correcting the hypothesis above); no regression in
correctness (existing tests still pass) or the "no persistent leak"
finding (re-verify with two consecutive generations again after any fix).

## What the 2026-08-16 pass found and fixed

Hypothesis 1 confirmed: `ResourcePotentials`'s six unused fields (clay, buildstone, flint, obsidian, sulfur, alum; about 96 MB at 2048 squared, over half of the confirmed contributor) were freed; 6 of 15 fields released (`62b9b51`). Cut 2026-11-29 (Ruling IG); the tables, commands and method are in `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md` under the same heading.

## Tracked budget line item: the global undo stack (added 2026-08-23)

The global undo stack as a tracked memory line item (2026-08-23): its size per snapshot and the cap. Cut 2026-11-29 (Ruling IG); the tables, commands and method are in `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md` under the same heading.

## The Android budget, measured by category for the first time (2026-08-25)

Everything above this line is **Windows private bytes** and **CPU heap**. This
section is the handset, and it says something the CPU-side work could not have
found: on Android the largest single lever on this app's memory is neither the
generation pipeline's field buffers nor the undo stack, but the **map overlay's
canvas geometry**.

Prompted by the owner after `archive/GUI_GAP_REGISTER.md` §50 recorded 1 033 MB peak /
818 MB steady against 2026-08-20's 878 / 647 and explicitly did not diagnose it.
Full account, with the bisection and the harness, in **`archive/GUI_GAP_REGISTER.md`
§52**. Hardware: OnePlus 6T, Android 15, 1080 × 2340, `_phone_scale` 2.748,
Adreno 630. Metric `dumpsys meminfo` `TOTAL PSS` plus its per-category rows —
**no previous device pass recorded the categories, and recording them is what
made the question answerable.**

### The category split, which is the whole finding

| | no world | one 2048 × 1311 world | + 12 zoom-in notches |
|---|---:|---:|---:|
| `TOTAL PSS` | 422 MB | 869–1 029 MB | 1 279 MB |
| Native Heap | 247 MB | 503–553 MB | — |
| `Gfx dev` | 9.4 MB | 195–338 MB | 556 MB |
| `EGL mtrack` (framebuffers) | 59 MB | 59 MB | 59 MB |
| `.so mmap` | 67 MB | 75 MB | — |
| Godot's own **textures** | 26.98 MiB | 87.89 MiB | 88.02 MiB |
| Godot's own **buffers** | 14.33 MiB | **290.8 MiB** | **500.9 MiB** |
| canvas objects in frame | 799 | 311 237 | 560 569 |

**The GPU cost is vertex buffers, not textures.** Buffers track the drawn-object
count; textures move by 0.13 MiB across a zoom that adds 210 MiB of buffers.

`map_overlay.gd`'s `_draw_dashed_polyline` emits **one antialiased `draw_line`
per dash** over a way's whole length. `a13881d` (2026-08-24) gave every land way
the reference's two-stroke treatment, dashed for three of five tiers, and in the
same commit fixed the way-type filter that had been hiding two thirds of the
network; `f85c606` (the same day) turned town layouts on by default at one
`draw_colored_polygon` per lot. Neither is a defect — both are the reference's
own behaviour, and one answers an owner report directly — but together they are
the reason a generated world now costs 290–500 MiB of GPU buffers.

**Nothing bounds it in zoom.** 556 MB of `Gfx dev` and 1 279 MB of PSS is twelve
taps away from a fresh generate. §50's dirty-session figure of "544 MB in
`Gfx dev`" was this, reproduced here in under a minute, and not a property of its
clean run.

### The hi-DPI pass costs 1.4 MB, and that closes the question it was raised for

Android budget detail, 2026-08-25 (the hi-DPI pass costs 1.4 MB; the retired comparison baseline; four independent checks that the growth is not a leak; the kept instrumentation). Cut 2026-11-29 (Ruling IG); the tables, commands and method are in `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md` under the same heading.

### The baseline this document's Android numbers were being compared against is retired

Android budget detail, 2026-08-25 (the hi-DPI pass costs 1.4 MB; the retired comparison baseline; four independent checks that the growth is not a leak; the kept instrumentation). Cut 2026-11-29 (Ruling IG); the tables, commands and method are in `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md` under the same heading.

### Not a leak — four independent checks

Android budget detail, 2026-08-25 (the hi-DPI pass costs 1.4 MB; the retired comparison baseline; four independent checks that the growth is not a leak; the kept instrumentation). Cut 2026-11-29 (Ruling IG); the tables, commands and method are in `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md` under the same heading.

### The two levers, for whenever the owner wants the number moved

> **Both pulled and both measured the same day — see the section below.** The
> first buys nothing and is retired; the second is `_run_offscreen()` and took
> `Gfx dev` at twelve zoom notches from 825 MB to 103 MB.

Recorded here rather than acted on, because this pass's brief was diagnosis.

1. **Collapse the dash loop into one `draw_multiline`.** `urban_layout_draw.gd`
   already made exactly this change for roof ink and recorded the payoff in its
   own comment (a 6-town sheet went from 577 ms a redraw). Applied to
   `_draw_dashed_polyline` it turns thousands of primitives per way into one and
   changes no colour, width or dash period. `draw_dashed_line()` per vertex pair
   is *not* the answer and `_draw_sea_route_segment`'s comment already says why.
2. **Bound the overlay by zoom.** Town layouts already reveal inside a km band;
   dashed minor ways drop out at no zoom at all, which is why the object count is
   unbounded in the direction a user most likes to travel.

Neither is on this document's original CPU-heap subject, which is why they are
registered rather than folded into "In scope" above: this is a **GPU** budget
line, and the original "Out of scope" note that GPU buffers are "a different
memory pool/lifecycle" is now the most important sentence in that list rather
than a reason to look away.

### Instrumentation kept

Android budget detail, 2026-08-25 (the hi-DPI pass costs 1.4 MB; the retired comparison baseline; four independent checks that the growth is not a leak; the kept instrumentation). Cut 2026-11-29 (Ruling IG); the tables, commands and method are in `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md` under the same heading.

## The generation peak, measured field by field (2026-08-25, second pass)

Everything above this line measured the *app*: Windows private bytes, or
Android `TOTAL PSS`. This section measures the **pipeline**, inside the Rust
process, with a `#[global_allocator]` wrapper — because the question the owner
actually asked ("not keeping LOD tiles and most of the information in RAM —
use a folder on the harddrive") turned out to have only one live third, and it
is this one.

**The other two thirds were already answered.** LOD tiles are *already* on
disk: `cartalith-engine/src/bake.rs` writes a persistent store namespaced by
`world_key`, skips already-baked chunks, resumes partial bakes and has
export/import entries. And the steady-state Android memory this pass measured
is not stored data at all but per-frame canvas geometry — `archive/GUI_GAP_REGISTER.md`
§52, summarised above — and a separate pass took the `draw_multiline` collapse
up (it measured a no-op and was retired; see *The overlay's zoom cost* below).

### Method, and the one rule this pass inherited

Field-by-field measurement of the generation peak inside the Rust process with a `#[global_allocator]` wrapper (2048 x 1311: 243.39 MiB survives, 374.89 MiB is transient, peak 618.28 MiB, 241.5 B per cell; linear above 1024; the seed does not move it; a single f32 or u32 raster at 8192 squared is 256 MiB). The ranked list that came out of it is section 6. Cut 2026-11-29 (Ruling IG); the tables, commands and method are in `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md` under the same heading.

### 1 · What is actually resident at peak

Field-by-field measurement of the generation peak inside the Rust process with a `#[global_allocator]` wrapper (2048 x 1311: 243.39 MiB survives, 374.89 MiB is transient, peak 618.28 MiB, 241.5 B per cell; linear above 1024; the seed does not move it; a single f32 or u32 raster at 8192 squared is 256 MiB). The ranked list that came out of it is section 6. Cut 2026-11-29 (Ruling IG); the tables, commands and method are in `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md` under the same heading.

### 2 · Transient vs. surviving

Field-by-field measurement of the generation peak inside the Rust process with a `#[global_allocator]` wrapper (2048 x 1311: 243.39 MiB survives, 374.89 MiB is transient, peak 618.28 MiB, 241.5 B per cell; linear above 1024; the seed does not move it; a single f32 or u32 raster at 8192 squared is 256 MiB). The ranked list that came out of it is section 6. Cut 2026-11-29 (Ruling IG); the tables, commands and method are in `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md` under the same heading.

### 3 · Does it scale as predicted? — yes, exactly linearly above 1024

Field-by-field measurement of the generation peak inside the Rust process with a `#[global_allocator]` wrapper (2048 x 1311: 243.39 MiB survives, 374.89 MiB is transient, peak 618.28 MiB, 241.5 B per cell; linear above 1024; the seed does not move it; a single f32 or u32 raster at 8192 squared is 256 MiB). The ranked list that came out of it is section 6. Cut 2026-11-29 (Ruling IG); the tables, commands and method are in `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md` under the same heading.

### 4 · The seed does not move the pipeline — and that relocates §52's 160 MB

Field-by-field measurement of the generation peak inside the Rust process with a `#[global_allocator]` wrapper (2048 x 1311: 243.39 MiB survives, 374.89 MiB is transient, peak 618.28 MiB, 241.5 B per cell; linear above 1024; the seed does not move it; a single f32 or u32 raster at 8192 squared is 256 MiB). The ranked list that came out of it is section 6. Cut 2026-11-29 (Ruling IG); the tables, commands and method are in `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md` under the same heading.

### 5 · What the app's own peak is made of

Field-by-field measurement of the generation peak inside the Rust process with a `#[global_allocator]` wrapper (2048 x 1311: 243.39 MiB survives, 374.89 MiB is transient, peak 618.28 MiB, 241.5 B per cell; linear above 1024; the seed does not move it; a single f32 or u32 raster at 8192 squared is 256 MiB). The ranked list that came out of it is section 6. Cut 2026-11-29 (Ruling IG); the tables, commands and method are in `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md` under the same heading.

### 6 · Ranked, costed list

Ordered by megabytes bought per unit of risk. Every "MiB saved" is at
2048 × 1311 unless stated; every "ms" was measured on the handset.

**R1 · Free the previous world before generating the next.** — **269 MiB on
every generate but the first · 0 ms · `cartalith-godot`**

`generate_sized`/`generate` set `self.source = None`, `self.civ = None` and the
seven per-world editors to `None` (and `self.undo.clear()`, which `absorb`
already does) **before** the `generate_terrain` call rather than after it.
*What breaks:* a generate that fails leaves no world where today it leaves the
stale one. `generate_terrain` returns no `Result` and a panic across the gdext
boundary ends the process (`cartalith-rust-conventions`), so there is no
recoverable failure path being protected. `absorb` replaces every one of these
unconditionally, so nothing reads them in between. **The largest single number
in this document, and it is a reordering.**

**R2 · Delete four dead resident grids.** — **40.96 MiB off peak *and*
resident, permanently · 0 ms · `cartalith-engine`, `cartalith-hydrology`**

Each has at most one production reader, inside `generate_terrain`, and none
anywhere else in production code — grepped field by field across
`cartalith-godot`, `cartalith-civ`, `cartalith-io` and the `.gd` shell:

| field | its one production reader | also asserted by (missed by the audit) | MiB |
|---|---|---|---:|
| `WorldState::flexure_field` | `compute_height`, inside `generate_terrain` | `golden_parity_pipeline.rs` (gone with RR-5) | 10.24 |
| `WorldState::heterogeneity_field` | `compute_height`, inside `generate_terrain` | `golden_parity_pipeline.rs` (gone with RR-5) | 10.24 |
| `WorldState::flow_area` | `apply_climate_moisture_correctors`, inside `generate_terrain` | `golden_parity_pipeline.rs` (gone with RR-5) | 10.24 |
| `ChannelResult::slope` | **none in production** | `golden_parity_river.rs` | 10.24 |

> **The audit's grep covered production code only, and missed the goldens**
> (the third column). So `ChannelResult::slope` was **not** deleted — it is
> released instead — and the other three took six golden assertions with them.
> *Where the audit was wrong*, below, has the reasoning.

None is in `cartalith_render::sample::FieldRefs` (which names thirteen of the others).
None is written to a save. `import.rs`'s own comment and `staleness.rs`'s doc
both say `flow_area` feeds "the drainage-area debug view" — **it does not
exist**: the Drainage row in the right dock reads `flow_discharge`.
`impact_field` looks like a fifth candidate and is not: the save writer clones
it. *What breaks:* `center.rs` rotates three of them, `import.rs` constructs
them, three engine tests assert their length. All mechanical. **16.8 % of the
resident set and 6.6 % of the peak, for a deletion.**

**R3 · Block `build_resource_potentials`' `per_cell` buffer.** — **153.63 MiB
off the highest spike · +38–50 ms · `cartalith-civ`**

```rust
let per_cell: Vec<[f32; 15]> = (0..n).into_par_iter().map(|i| { … }).collect();
```

60 bytes per cell, allocated in full *on top of* the fifteen output `Vec`s that
were allocated just above it, purely because "rayon can't zip 15 output slices
as cleanly as one" — the function's own comment says so. Running the same
`par_iter` in fixed blocks into one reused buffer and scattering per block
turns 153.63 MiB into 3.75 MiB (a 65 536-cell block) or 15.0 MiB (262 144).
*Cost, measured:* `_peakaudit_block.rs` over the same 2 684 928 cells on the
handset — monolithic 292–303 ms, blocked **330–353 ms at a 256 K or 512 K
block** (65 K is worse: 485–556 ms, too many dispatches). **+38–50 ms**, which
is +6–8 % of that stage's real 470 ms and **+0.15 % of a 30 s generate**.
*Parity:* every cell is independent and the scatter is unchanged, so no float
operation is reordered and no golden can move; the probe asserts the two forms
produce identical output. **This is also the change that scales worst if not
made: 60 B/cell is 2 458 MiB of transient at 8192 × 5243.**

**R4 · `plate_id: Vec<usize>` → `Vec<u16>`.** — **15.36 MiB off peak and
resident · 0 ms**

`build_plates` clamps the plate count to `4..=40`. Eight bytes a cell to hold a
number below 41 is 20.48 MiB where 5.12 would do. `cartalith_render::sample` already casts
it to `i64` on read; `plates[pid]` needs an `as usize`.

**R5 · `jfa_dist`'s three scratch grids.** — **32.2 MiB off the
`build_coast_sdf` spike · 0 ms, probably faster**

`sx: Vec<i64>` + `sy: Vec<i64>` + `d2: Vec<f64>` = 24 B/cell for coordinates
that fit in `i32` at every grid this port offers and squared distances that are
**exact integers below 2³¹** even at 8192². `i32`/`i32`/`u32` is 12 B/cell and
**bit-identical**: the `dd < d2[i]` comparison is exact in both forms, and the
final `d2[i].sqrt() as f32` is unchanged. Halves the memory traffic of a
sequential pass that costs 2.77 s on the handset.

**R6 · The two `with_capacity(n)` heaps.** — **42.96 MiB off `assign_territory`,
32.2 MiB off `build_water_bodies` · 0 ms · low value on Android**

(Written before H1, 2026-12-28. Both are `cartalith_jsmath::JsMinHeap` now, one array of pairs:
16 B/cell for the roads' `f64` and `usize`, 8 B/cell for the lake flood's `f32` and `u32`.)
`DijkstraHeap::with_capacity(n)` reserves `Vec<f64>` + `Vec<usize>` = 16 B/cell
and `MinHeap::with_capacity(n)` reserves `Vec<f32>` + `Vec<usize>` = 12 B/cell
for heaps whose live size is bounded by the frontier, not by the grid. **Ranked
low deliberately**: on Linux/Android an untouched reservation is address space
rather than resident pages, which is exactly why the handset's `VmHWM` at
4096 × 2622 (2 319 MiB) sits *below* the allocator's requested peak
(2 470 MiB). This one is worth more on Windows than on the platform that
prompted the audit, and saying so is the honest ranking.

**R7 · `road_dijkstra`'s discarded `prev`.** — **10.24 MiB · 0 ms**

`territory_sweep` writes `let (dist, _prev) = road_dijkstra(…)`. The `Vec<i32>`
is built and thrown away, once per capital. A `want_prev` flag of the same
shape `territory_sweep`'s own `want_rival` already uses.

**R8 · Chunk `civ_hierarchical_network_topology`'s parallel Dijkstras.** —
**~45 MiB · grid-independent**

Every settlement's `road_dijkstra` over the routing grid is collected in
parallel and all forty results are held at once. Chunking to eight at a time
costs a little parallelism and saves most of it. Worth ~7 % at 2048 × 1311 and
**nothing at all at 8192**, because it does not scale with the grid — which is
also why it is last.

**What the eight of them buy, together.** R2 + R4 lower the whole plateau by
56.32 MiB; each spike fix then lowers one ceiling until the next one binds, and
the peak walks down as follows:

| after | binding stage | peak |
|---|---|---:|
| *as audited* | `build_resource_potentials` | **618.28 MiB** |
| R2 + R4 | `build_resource_potentials` | 561.96 |
| + R3 | `civ_hierarchical_network_topology` | 503.51 |
| + R8 | `build_coast_sdf` | 494.25 |
| + R5 | `assign_territory` | 486.78 |
| + R6 + R7 | `civ_world_mean_resources` | **469.56** |

**618.28 → 469.56 MiB, −24.1 %** — and R1 on top of that, which does not lower
generate #1 at all and removes 269 MiB from every generate after it.

### 7 · What is *not* a candidate, and why

This is the half of the answer the brief asked for explicitly, and it is the
larger half.

- **Nothing else qualifies for the `wildlife_regions` / `territory_influence`
  treatment.** That pattern — compute on demand, retain nothing — was applied
  twice, case by case, and this pass audited the rest. **There is no third
  case.** Every one of the nineteen `WorldState` fields that survives R2 has a
  real post-generation reader, and thirteen of them are named in
  `cartalith_render::sample::FieldRefs`, which is read *at an arbitrary cell on hover* —
  the exact case this document already rules out ("a field read on every
  repaint is not a candidate"). `CivData`'s three grids are each read by the
  map overlay on every redraw. `build_lithology` was measured at 0.78 ms and is
  already correctly left recomputed. The on-demand well is dry.

- **Quantising the fifteen resource grids to `u8` is not free and must not be
  done.** They are all `[0, 1]` potentials, so 1/255 looks like a costless
  −115.2 MiB. It is not: `build_settlement_suitability`'s mineral term reads
  nine of them and settlement placement is a **discrete argmax** over the
  result, so quantisation moves *where towns are* and takes every
  `cartalith-civ` golden with it. The same objection kills
  `best_effective: Vec<f64>` → `f32` in `territory_sweep` (`owner` is an argmin
  over it) and `road_dijkstra`'s `dist`.

- **Dropping the six unused resource fields earlier is a worse trade than it
  looks.** They cost 61.45 MiB held from `build_resource_potentials` to just
  after the trade balances, and the `archive/ECONOMY_SCOPE.md` wiring genuinely needs
  the full fifteen-key vocabulary there. Recomputing them at that point means a
  second `build_resource_potentials` — **470 ms on the handset** — to save
  61 MiB that R3 already reaches more cheaply.

- **Streaming a pipeline field from disk buys nothing here, and this is the
  direct answer to the owner's question.** `bake.rs`'s on-disk store is the
  right shape for *tiles*, which are read sparsely, at one zoom level, near the
  camera. Every field in the census above is read by a whole-grid stage that
  touches every cell exactly once: there is no locality to exploit, so a round
  trip costs the field's full size in I/O both ways — 10.24 MiB out and
  10.24 MiB back per field on this handset's storage — to save 10.24 MiB of RAM
  for the duration of one stage. **Where the input is still resident,
  recomputing is cheaper than either.** This codebase has now found that three
  times.

### 8 · Verified vs. supported: is the generation peak the binding constraint?

**At 2048 × 1311 it is the binding constraint on whether a generate completes,
and it is not the binding constraint on whether a session survives.**

- **Bounded and predictable.** The peak moves 0.6 % across seeds, 0.0 % across
  worlds at a fixed cell count, and exactly linearly with cell count. It has a
  closed-form budget: **241.5 bytes per cell**, falling to ~176 B/cell if
  R2–R8 are taken.
- **Unbounded and unpredictable.** §52 measured `Gfx dev` at 556 MB and
  `TOTAL PSS` at 1 279 MB **twelve zoom notches from a fresh generate**, with
  nothing in the overlay bounding it. That is the session risk, it is already
  registered above with its two levers, and it is not this section's subject.
- **Above 2048 × 1311 the pipeline is decisively binding.**
  `RESOLUTION_PRESETS` offers 4096 and 8192 on a handset where the first needs
  2.41 GiB of heap under a ~420 MB Godot process on 2.38 GB available, and the
  second needs 9.65 GiB on a 7.82 GB device. The 2026-08-16 pass deferred
  "resolution-range policy" to the owner as a product decision. **It now has
  numbers**: on Android, 2048 × 1311 is the last preset that fits, and 1024 is
  the last one that fits comfortably. (The owner ruled on them 2026-09-23:
  `LARGE_ITEM_RULINGS.md` Ruling AH keeps 2048 × 1311 as the Android ceiling,
  higher presets desktop-only. Ruling AS, 2026-09-24, refined it: the phone
  keeps 4K and 8K, and `new_world_dialog.gd::_on_create()` asks for
  confirmation above 2048 × 1311 cells. It quoted this section's 241.3 B/cell
  slope until 2026-09-27, and now quotes 190.0; see *The 2026-09-27 pass*
  below.)

**What "supported" would take, in order.** R1 and R2 are free and remove
269 MiB from the common case and 40.96 MiB from every case; R3 is +40 ms and is
the one change whose absence gets worse with every resolution step. Together
they put a first generate at ~465 MiB and a second at the same figure rather
than 887 — an app peak of roughly **890 MB rather than 1 040 (first generate)
or 1 310 (subsequent)**. Beyond that the honest finding is that **the plateau
is the algorithm**: at the `SuitabilityCtx` point 478.82 MiB of named, live,
individually-justified fields are all genuinely required by
`build_settlement_suitability` and what follows it, and after R2 + R4 that
census is 422.5 MiB. **The remaining peak is irreducible without changing what
the civilisation pass computes**, and no amount of moving it to a folder on the
hard drive changes that, because every byte of it is read.

**No `.rs` or `.gd` file outside the two probes was touched by this pass**, and
no `export_presets.cfg` or `Cargo.toml`.

## The overlay's zoom cost, bounded — and the batching lever retired (2026-08-25)

The section above registered two levers and pulled neither. Both were pulled
here, on the same handset, with **the seed fixed at 123456** — the discipline
`archive/GUI_GAP_REGISTER.md` §52's MEM-03 (summarised above) demanded, and the first
time this document's Android figures have had one. Two APKs from one frozen snapshot of `HEAD`, differing in
`map_overlay.gd` alone; both report `generated · 26.3 s` at 2048 × 1311. Full
account, including why the working tree could not be used as the baseline, in
**`archive/GUI_GAP_REGISTER.md` §54**.

### Lever 1, `draw_multiline` for the dash loop: **a measured no-op**

Overlay zoom cost: batching with `draw_multiline` is a measured no-op; bounding the overlay by zoom with `_run_offscreen()` removes nothing visible. Cut 2026-11-29 (Ruling IG); the tables, commands and method are in `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md` under the same heading.

### Lever 2, bounding the overlay by zoom: **`_run_offscreen()`, and nothing disappears**

Overlay zoom cost: batching with `draw_multiline` is a measured no-op; bounding the overlay by zoom with `_run_offscreen()` removes nothing visible. Cut 2026-11-29 (Ruling IG); the tables, commands and method are in `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md` under the same heading.

## R1, R2 and R3 landed: 618.81 → 518.92 MiB, −16.1 % (2026-08-25, same day)

The audit above deliberately wrote no production code. This section records
what shipped against what it predicted, and the two places where the audit was
wrong.

**Measured, Windows, 2048 × 1311, seed 483920, the same probe both ways:**

| | peak | resident after `compute_civilisation` | `WorldState` |
|---|---:|---:|---:|
| before | **618.81 MiB** | 243.45 MiB | 209.96 MiB (82.0 B/cell) |
| after | **518.92 MiB** | 202.48 MiB | 169.00 MiB (66.0 B/cell) |
| | **−99.89, −16.1 %** | −40.97 | −40.96 |

**On the OnePlus 6T (`9608b26b`), the same build cross-compiled and run out of
`/data/local/tmp`: 518.86 MiB**, against the audit's 618.28 — desktop and
handset now agree to **0.01 %**, tighter than the 0.15 % the audit found. The
handset's `VmHWM` is 480.69 MiB. The binding stage moved from
`build_resource_potentials` (618.81) to `civ_hierarchical_network_topology`
(518.92), exactly as §6's walk-down table said it would.

**Predicted vs. landed.** §6's table gives 469.56 MiB, and that figure is for
**all eight** changes. Three of them alone were always going to stop one rung
higher: R2 lowers the whole plateau by 40.96, R3 takes 138.63 off the
`build_resource_potentials` spike, and the next ceiling then binds. Working
that arithmetic through before measuring gave 518.87 MiB; the measurement is
518.92 on Windows and 518.86 on the handset. **The model is right to about
60 KiB.** R4–R8 were not attempted in this pass and would take it the rest of
the way; whether any has since been built is `STATUS.md`'s question.

### Where the audit was wrong

R1 to R3 (release_world, 2026-08-25) took the peak from 618.81 to 518.92 MiB (-16.1 %); the audit's two misses, R1's safety on a failed generate and R3's cost are in the original. Cut 2026-11-29 (Ruling IG); the tables, commands and method are in `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md` under the same heading.

### Is R1 safe on a failed generate?

R1 to R3 (release_world, 2026-08-25) took the peak from 618.81 to 518.92 MiB (-16.1 %); the audit's two misses, R1's safety on a failed generate and R3's cost are in the original. Cut 2026-11-29 (Ruling IG); the tables, commands and method are in `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md` under the same heading.

### R3's real cost

R1 to R3 (release_world, 2026-08-25) took the peak from 618.81 to 518.92 MiB (-16.1 %); the audit's two misses, R1's safety on a failed generate and R3's cost are in the original. Cut 2026-11-29 (Ruling IG); the tables, commands and method are in `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md` under the same heading.

### Verification

Verification of that pass: generated values bit-identical, the probe `_memlane_peak` re-run. Cut 2026-11-29 (Ruling IG); the tables, commands and method are in `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md` under the same heading.

## The 2026-09-27 pass: 519.42 → 486.50 MiB, bit-identical (Ruling AZ)

Owner Ruling AZ (`LARGE_ITEM_RULINGS.md`, 2026-09-28) said to build "phone
memory reduction (the 878 MB peak for a default world, R1)". **§6's R1 had
already landed** (`release_world`, 2026-08-25; `STATUS.md` MEM-7), and so had
R2-R5, R7 and R8. The brief's fallback applied: re-measure, then take the
largest contributor that can be reduced without changing a generated value.
Pending independent verification.

### Method

The 2026-09-27 pass (Ruling AZ): 519.42 to 486.50 MiB, bit-identical; method, the before and after tables and why each release cannot change a value. Cut 2026-11-29 (Ruling IG); the tables, commands and method are in `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md` under the same heading.

### Before: where the 519 MiB is

The 2026-09-27 pass (Ruling AZ): 519.42 to 486.50 MiB, bit-identical; method, the before and after tables and why each release cannot change a value. Cut 2026-11-29 (Ruling IG); the tables, commands and method are in `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md` under the same heading.

### What was released, and why it cannot change a value

The 2026-09-27 pass (Ruling AZ): 519.42 to 486.50 MiB, bit-identical; method, the before and after tables and why each release cannot change a value. Cut 2026-11-29 (Ruling IG); the tables, commands and method are in `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md` under the same heading.

### After

The 2026-09-27 pass (Ruling AZ): 519.42 to 486.50 MiB, bit-identical; method, the before and after tables and why each release cannot change a value. Cut 2026-11-29 (Ruling IG); the tables, commands and method are in `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md` under the same heading.

### What is left, for the owner

These have sizes at 2048 × 1311. None is taken here, because each either moves
a generated value or buys memory with compute.

- **Recompute the six non-suitability resource grids for the trade balances**
  instead of holding them from `build_resource_potentials` through placement.
  They are 61.45 MiB on the suitability plateau. They come out of one shared
  per-cell kernel, so recomputing them means running that kernel again. §7
  measured it at 470 ms on the handset, and on the desktop the whole stage
  measured about 160 ms in this pass. The values would be bit-identical and
  the cost is time. It would also lower the peak only as far as the next
  binding stage, `civ_iterative_network`'s own transient on the new plateau.
- **Quantise the fifteen resource grids to `u8`**: −115.2 MiB. This changes
  values. §7 already rules it out, because settlement placement is an argmax.
- **`landmass.comp`** (10.24 MiB) rides the whole plateau for the continents
  at the end. Splitting it from `landmass.quality` means a second flood fill.
- **R6** (MEM-12) is still not started. It only reaches `assign_territory`'s
  transient, which is now far below the peak.

### Phone, projected rather than measured

No handset was attached (`adb devices` listed none). On the 2026-08-25
finding that desktop and handset agree to 0.01-0.15 %, a default
2048 × 1311 generate's **pipeline heap is projected at ≈ 486.5 MiB on the
phone, down from ≈ 519.4**. That is the Rust side only. The app's peak adds
Godot's own ~420 MB no-world `TOTAL PSS` (§5's reconstruction), so a first
generate projects at roughly **930 MB against 965 MB**. That is still above the
878 MB the Ruling AZ row quotes, which is a retired 2026-08-20 figure with no
fixed seed (see *The baseline … is retired*). **A handset pass is needed to
turn any of this into a measurement.**

`new_world_dialog.gd`'s `PEAK_BYTES_PER_CELL` is now **190.0**, the 2048
figure, which is the larger of the two measured here. 4096 × 2621 now quotes
1.90 GiB, down from 2.41. `_nwmem_probe.gd`'s literals moved with it: it
reports `fail=0` in both modes, and restoring 241.3 turns three of its checks
red.

### Verification

Verification of that pass: generated values bit-identical, the probe `_memlane_peak` re-run. Cut 2026-11-29 (Ruling IG); the tables, commands and method are in `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md` under the same heading.

## Probes

`_memlane_peak.rs` (`cartalith-civ/examples/`, 2026-09-27) is the current
probe, and it is throwaway in the same way. It mirrors `compute_civilisation`
call for call, so it drifts whenever that function changes: re-check it
against the function before trusting a number from it.

```text
cargo run --release -p cartalith-civ --example _memlane_peak -- <gw> <gh> [seed] [km]
MEMLANE_REF=1 …   # WorldParams::defaults (the goldens' baseline) instead of the app's six flags
```

The three `_peakaudit_*` examples were throwaway by design — none called by
anything, none a test, all named for deletion when the audit closed — and were
deleted on 2026-09-03 (`0bba2f9`). They are in history:
`_peakaudit_peak.rs` and `_peakaudit_block.rs` were added in `d195ed6`,
`_peakaudit_hash.rs` in `dd2f386`, all under
`cartalith-native/crates/cartalith-civ/examples/`. To re-run one, restore it
from its adding commit; the invocations were:

```text
cargo run --release -p cartalith-civ --example _peakaudit_peak -- <gw> <gh> [seed]
cargo run --release -p cartalith-civ --example _peakaudit_peak -- trace <gw> <gh> [seed]
cargo run --release -p cartalith-civ --example _peakaudit_hash -- <gw> <gh> [seed]
PEAKAUDIT_REGEN=1 …          # §5's two-generation measurement / the identity check
cargo ndk -t arm64-v8a build --release -p cartalith-civ --example _peakaudit_peak
```
