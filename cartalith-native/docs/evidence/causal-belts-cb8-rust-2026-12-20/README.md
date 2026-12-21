# CB-8 in Rust: a causal belt's erosion, rock-free (2026-12-20)

Rulings LA (e), (f), (h), (i) and (l)-(n) apply. The engine now erodes a causal belt's ground with CB-8
(`cartalith_terrain::belt::dissect`), the Python round's `net+smooth` erosion over `grow+K=2+D=0.5+keep=1`. It runs behind
`tect.belt_causal`, which is off by default, wherever the relief stage runs (`tect.orogen_relief`). The build
specification was written first, in this lane: `MOUNTAIN_BELT_REALISM_STUDY.md` section 11.10, "CB-8's build
specification, rock-free" (rows D1-D11, Must-never, the bars). CB-7's rock and the thrust sheets are not part of it.

**Result:**

- **The Rust erodes as the Python does.** On the same stage-5 surfaces the coherence and the median cut are the same in
  both on all 28 world-arms read, and every flank's CB-R2 reading is the same on 27 (section 3):
  - 4 worlds at 3 200 km (the network grid is the map's cell): cell difference p99 at most 0.46 m;
  - 5 at 1 600 km: p99 at most 0.05 m;
  - 5 at 800 km: p99 up to 49 m.
- **The 800 and 1 600 km differences are the prototype's crop, not the port.** The Python erodes a window around the
  belt and pads its blocks with copies of the window's edge. The specification and the Rust average a block's cells on
  the map (D7). The same Python run on the whole map (`tools/nocrop.py`) matches the Rust to a max of:
  - 0.014 m on 1 600 km 12345;
  - 0.001 m on 800 km 12345;
  - 0.036 m on 800 km 4242 folds off. That is also where the one differing reading lies, 800 km 4242 `0+` folds off: the Python finds no
  reading and the Rust 2.28 on 7.
- **One binding CB-R2 failure on the design arm** (folds on, `c0`), the same in the Python: 800 km 71077345 `0-`, a bare
  flank 141 km wide, reads 2.15 on 7 outlets. This is O11's class of flank, which the thrust sheets are for. Every other
  flank passes or is judged by eye:
  - 3 200 km 12345 `2+`, 2.09 on 9 (Ruling LA (h));
  - 1 600 km 483920 `0+`, 3.23 on 4;
  - 800 km 12345 `1-`, 1.93 on 3.

  Their frames are in section 6. With the folds off (`c0+nf`, an ablation), more flanks fail, as in the Python (section
  4).
- **Depth at half the cell: 0.923-1.044** on four real worlds (bar 0.9-1.1), and 1.034 on the synthetic flank.
- **Coherence 0.28-0.47 on the design arm** (span 0.18-0.60), down from stage 5's 0.50-0.89.
- **B13a stays within 0.0042** on the eight B13 worlds. **B13b** moves no line over 15 % that was under it, and brings
  800 km seed 1 under (-15.1 % to -11.3 %). 800 km 123456's +66 % is CB-4's own (+65.6 % without CB-8).
- **Nothing changes with the switch off.** The 18 `coast_detail` digests are identical, line for line, to CB-6's
  switch-off file (section 7).
- **One fault in the first build was found and fixed.** Its nearest free block was a Dijkstra search, not the exact
  Euclidean transform the Python reads. At 1 600 km it moved river mouths, and cells in the valleys above them differed
  from the Python by up to 1 470 m (section 2).
- **Outside the belts, this build's erosion reached far past the zones** (section 5). The land share there moves by at
  most 0.0021. **Corrected 2026-12-20:** the far cells were moved by CB-8 itself, because D1's ground (`E` over 10 m)
  reached up to 212 km beyond every zone. This line first named the late erosion; that cause was never ablated, and it
  was wrong. Ruling LA (ac) bounded the ground to the zones with a 20 km fade (D12, section 12).
- **Cost is not shown to meet CB-T (at most 1.5 times) on this machine's load** (section 8). At 3 200 km the two least
  loaded repeats read 1.34 and 1.46 times the switch-off arm. The repeats under full load read 2.8-8.3 times, and the
  median of the five per-repeat ratios is 1.50. The planet's median is 1.19. The verifier should re-measure on a quiet machine.
- **Mutants:** 30 of 32 named mutants are killed, one at a time. The two that survive are call-site wirings, and their
  effect is measured. The bar mutant `K t` 0.5 turns CB-R2 and coherence red at 3 200 km (section 9).

## 1. What was built

- **`crates/cartalith-terrain/src/belt/dissect.rs`** (new; tests in `dissect/tests.rs`):
  - `dissect(field, &DissectInputs)` is the run: stream power with creep, 120 steps, `K t` 2 and `D t` 0.5 km². The
    drainage area is found on the 1.5625 km network grid and interpolated between its blocks. The surface is lifted
    back by `rise / 120` before each step and floored at `min(input, sea + 10 m)`. These are D1-D11, each a named
    constant or function with its source in its doc comment.
  - `rise(raw0, under, ground, zone, sea_share, bare)` is D5: how far each cell rose with the belt. It is the stage-5
    surface with the folds left out, less the belt-free ground, never negative.
  - Each step routes the cells with a priority flood (Barnes et al. 2014). Ties go first in, first out, keyed
    `(height, insertion count)`. Each cell drains to its steepest strictly lower neighbour on the filled surface, or
    else to the cell it was flooded from. The run is the Python's `cb8._route` order.
  - On a world map the router, the creep and D1's edge read across the seam. This is the build's choice, since the Python
    never ran a world map. The test `a_world_map_erodes_the_same_across_its_seam` pins it.
  - The network grid's blocks are routed unwrapped, as in the Python.
- **`crates/cartalith-engine/src/lib.rs`:**
  - `BeltEnvelope::rise` is computed in `tectonic_substrate` under the switch. Where `tect.belt_folds` is on, a second
    `build_structure` call with the folds off gives `bare`. The thrust sheets (`tect.belt_sheets`, which landed the same
    day) come only with the folds, so they are left out of `bare` and stand from the start, as D5 says.
  - In the relief stage (`generate_terrain_inner`), where a causal belt is drawn:
    - the gully term is held off every drawn zone (`cb8_relief_zones`);
    - the stand-in `orogen_dissect` is pinned on every zone cell (its new `causal` argument);
    - `belt::dissect::dissect` erodes the ground at the relief stage's sea level and floor.
  - The late breach runs as before.
  - The test `belt_causal_dissects_its_ground_by_cb8` covers (a) the zone codes, (b) the pins, (c) a 3 200 km window, which
    the relief lowers by a median of 874 m with CB-8 and 0.2 m without it, and (d) CB-6's 800 km fold window: the folds
    stand, and the rise is the same with the folds on and off.
- **`crates/cartalith-godot/tests/mrb_belts.rs`:** under `MRB_STAGES`, CB-8 alone on stage 5 (`cb8_run`), dumped as
  `<stem>.s7.f32`, `.rise.f32` and `.cb8.json`. Under `MRB_TWOX`, the same run on cells half as wide (`upsample2`), with
  the median cut ratio printed. This is measurement only.

## 2. The nearest free block: the first build's one fault

The first build passed every unit test against the Python's numbers (the fixtures are all at `k` of 1 or 2 with few ties).
At 3 200 km, where `k` = 1 and no off-ground block feeds a ground cell, it matched the Python to a p99 of 0.46 m. At
1 600 km (`k` = 2) it did not match:

- on 12345 `c0` the cell difference was p99 25 m and max 1 470 m;
- small flanks read different CB-R2 (`0-` 3 outlets against none).

The checks run, in order:

- **Rounding chaos is ruled out.** The Python against itself, with 5e-5 m of noise on every cell, reads a max of 0.014 m
  (`tools/chaos.py`).
- **The Python's crop is ruled out at 1 600 km.** `tools/nocrop.py` erodes the whole map, not the free box. It reads the
  same 24.2 m and 1 470 m against the Rust. At 800 km the crop is the remaining cause (section 3).
- **The cause is the nearest free block (D8).** The Python takes `scipy.ndimage.distance_transform_edt(~free,
  return_indices=True)`. The first Rust ran a Dijkstra that carried each block's source. On 1 600 km 12345, of 614 624
  off-ground blocks (`tools/edtcmp.py`):
  - 5 159 took another source;
  - 44 took a farther one;
  - of those beside the ground, which feed the interpolation, 366 took another source in a tie.

  A tie resolved the other way moves a mouth's area, and with it the trunk valley above that mouth.

**The fix:** `nearest_free` is now Maurer, Qi and Raghavan's (2003) separable Voronoi transform, written as scipy's
`_VoronoiFT`, so that ties resolve as scipy's do. It is exact in `i64`. It is pinned by
`a_block_off_the_ground_takes_its_nearest_free_block_as_scipy_does`: a 7 x 9 grid with 9 tied blocks against scipy's
printed indices, and a 40 x 57 grid against brute force. Four mutants (section 9) kill it. After the fix, 1 600 km 12345
reads p99 0.037 m and max 134 m (`c0`).

## 3. Python against Rust

The method is `tools/cmp8.py run`. The Python (`cb8.run_erosion`, `grow+K=2+D=0.5+keep=1+net=1.5625+smooth=1`) erodes the
engine's own stage 5 in the relief stage's metres, with the Rust's rise and envelope. Both surfaces are drained
(`cb8.drain`) and read by the same readers (`read.world`, `hk.world_flanks`, Hovius's 1.86) on the folds-off arm's world.
Cell difference is over CB-8's ground. Every table is in `results/tables.md`; the lines are in `results/cmp_*.jsonl`.

| World | Arm | Cells | Difference p50 / p99 / max, m | Same CB-R2 on every flank | Coherence Py / Rs | Cut p50 Py / Rs, m |
|---|---|---|---|---|---|---|
| 3200 km 12345 | `c0` | 136055 | 0.0 / 0.001 / 0.061 | yes | 0.36 / 0.36 | 394 / 394 |
| 3200 km 12345 | `c0+nf` | 136037 | 0.0 / 0.455 / 296.359 | yes | 0.51 / 0.51 | 379 / 379 |
| 3200 km 31337 | `c0` | 212547 | 0.0 / 0.004 / 66.582 | yes | 0.37 / 0.37 | 225 / 225 |
| 3200 km 31337 | `c0+nf` | 212530 | 0.0 / 0.051 / 700.449 | yes | 0.26 / 0.27 | 194 / 194 |
| 3200 km 4242 | `c0` | 225505 | 0.0 / 0.001 / 0.809 | yes | 0.28 / 0.28 | 347 / 347 |
| 3200 km 4242 | `c0+nf` | 225506 | 0.0 / 0.013 / 561.015 | yes | 0.39 / 0.39 | 337 / 337 |
| 3200 km 71077345 | `c0` | 357218 | 0.0 / 0.005 / 252.795 | yes | 0.38 / 0.38 | 252 / 252 |
| 3200 km 71077345 | `c0+nf` | 357216 | 0.0 / 0.105 / 130.75 | yes | 0.36 / 0.36 | 210 / 210 |
| 1600 km 12345 | `c0` | 229889 | 0.0 / 0.037 / 133.565 | yes | 0.47 / 0.47 | 416 / 416 |
| 1600 km 12345 | `c0+nf` | 229974 | 0.0 / 0.049 / 45.35 | yes | 0.42 / 0.42 | 386 / 386 |
| 1600 km 31337 | `c0` | 342796 | 0.0 / 0.001 / 0.129 | yes | 0.41 / 0.41 | 213 / 213 |
| 1600 km 31337 | `c0+nf` | 342678 | 0.0 / 0.001 / 0.129 | yes | 0.63 / 0.63 | 203 / 203 |
| 1600 km 4242 | `c0` | 232488 | 0.0 / 0.001 / 0.001 | yes | 0.37 / 0.37 | 436 / 436 |
| 1600 km 4242 | `c0+nf` | 232298 | 0.0 / 0.001 / 0.002 | yes | 0.54 / 0.54 | 426 / 426 |
| 1600 km 71077345 | `c0` | 470259 | 0.0 / 0.001 / 0.161 | yes | 0.32 / 0.32 | 215 / 215 |
| 1600 km 71077345 | `c0+nf` | 470259 | 0.0 / 0.001 / 0.331 | yes | 0.64 / 0.64 | 202 / 202 |
| 1600 km 483920 | `c0` | 297735 | 0.0 / 0.001 / 0.002 | yes | 0.4 / 0.4 | 200 / 200 |
| 1600 km 483920 | `c0+nf` | 297735 | 0.0 / 0.001 / 0.002 | yes | 0.27 / 0.27 | 169 / 169 |
| 800 km 12345 | `c0` | 272744 | 0.0 / 32.958 / 127.934 | yes | 0.28 / 0.28 | 476 / 476 |
| 800 km 12345 | `c0+nf` | 272744 | 0.0 / 35.23 / 197.178 | yes | 0.33 / 0.33 | 462 / 462 |
| 800 km 31337 | `c0` | 435797 | 0.0 / 0.001 / 1.133 | yes | 0.45 / 0.45 | 217 / 217 |
| 800 km 31337 | `c0+nf` | 435028 | 0.0 / 0.005 / 0.667 | yes | 0.34 / 0.34 | 191 / 191 |
| 800 km 4242 | `c0` | 456844 | 0.0 / 0.658 / 38.321 | yes | 0.28 / 0.28 | 331 / 331 |
| 800 km 4242 | `c0+nf` | 456944 | 0.0 / 0.724 / 38.418 | no: `0+` None / (7, 2.28) | 0.39 / 0.39 | 323 / 323 |
| 800 km 71077345 | `c0` | 633126 | 0.0 / 0.137 / 709.757 | yes | 0.37 / 0.37 | 238 / 238 |
| 800 km 71077345 | `c0+nf` | 633219 | 0.0 / 0.127 / 709.757 | yes | 0.32 / 0.32 | 213 / 213 |
| 800 km 483920 | `c0` | 614727 | 0.001 / 48.108 / 158.386 | yes | 0.46 / 0.46 | 261 / 262 |
| 800 km 483920 | `c0+nf` | 614704 | 0.001 / 49.164 / 179.825 | yes | 0.32 / 0.32 | 245 / 245 |

- **At 3 200 km** the largest differences are isolated captures: a divide one cell apart sends a valley the other way.
  At 31337 `c0+nf` this is 593 cells over 1 m, in 11 patches. None of them changes a flank's outlets or its ratio.
- **At 1 600 and 800 km** (`k` = 2 and 4) the differences are the prototype's window, as above (`results/nocrop.txt`):

| World, arm | Python on its window (`cb8.run_erosion`) against Rust, p50 / p99 / max, m | Python on the whole map against Rust |
|---|---|---|
| 1 600 km 12345 `c0` | 0.0 / 0.037 / 133.6 | 0.0 / 0.001 / 0.014 |
| 800 km 12345 `c0` | 0.0 / 33.0 / 127.9 | 0.0 / 0.001 / 0.001 |
| 800 km 4242 `c0+nf` | 0.0 / 0.724 / 38.4 | 0.0 / 0.001 / 0.036 |

  The specification's D7 reads a block as the mean of its cells on the map. The Rust follows it. The prototype's
  edge-copied blocks are an artefact of its window, so its 800 and 1 600 km readings carry that artefact. One flank's verdict
  turns on it: 4242 `0+` folds off, which is an ablation.

## 4. The bars

**CB-R2 (Ruling LA (f): 1.86 binds on 6 or more outlets, 3-5 by eye; LA (h), (n): 3 200 km 12345 `2+` and 1 600 km
71077345 `1+` by eye).** Readings are the Rust's; the Python's are the same (section 3). `f` marks a folded flank
(`cb8.shares` over 0.5).

| World | Arm | CB-R2 per flank, Rust (ratio (outlets, half-width); `f` folded) | Fail / by eye / pass | Coherence (stage 5 / CB-8) | Cut p10 / p50 / p90, m |
|---|---|---|---|---|---|
| 3200 km 12345 | `c0` | `0-` f 0.6 (4, 117 km); `2+` 2.09 (9, 239 km) eye | 0 / 1 / 1 | 0.85 / 0.36 | 120 / 394 / 1213 |
| 3200 km 31337 | `c0` | `0+` 1.33 (4, 118 km); `0-` f 0.44 (4, 117 km); `1+` f 0.43 (10, 6 km); `2+` f 0.13 (6, 13 km) | 0 / 0 / 4 | 0.87 / 0.37 | 49 / 225 / 1106 |
| 3200 km 4242 | `c0` | `0+` f 1.06 (13, 147 km); `0-` f 1.11 (15, 143 km) | 0 / 0 / 2 | 0.85 / 0.28 | 99 / 347 / 986 |
| 3200 km 71077345 | `c0` | `0+` f 0.47 (3, 241 km); `0-` 0.54 (5, 138 km); `1+` 0.59 (5, 91 km); `1-` f 0.05 (5, 6 km); `2+` f 0.82 (3, 9 km); `2-` f 0.66 (3, 123 km) | 0 / 0 / 6 | 0.89 / 0.38 | 67 / 252 / 989 |
| 1600 km 12345 | `c0` | `0+` f 0.42 (3, 57 km); `0-` f 0.35 (3, 39 km); `2+` f 0.36 (4, 21 km) | 0 / 0 / 3 | 0.78 / 0.47 | 90 / 416 / 1384 |
| 1600 km 31337 | `c0` | `0+` 0.99 (11, 50 km); `0-` f 0.51 (8, 40 km); `1+` 0.98 (3, 108 km); `1-` f 0.1 (9, 9 km); `2-` 0.24 (3, 7 km) | 0 / 0 / 5 | 0.72 / 0.41 | 38 / 213 / 676 |
| 1600 km 4242 | `c0` | `0+` f 0.76 (15, 47 km); `0-` f 1.06 (10, 81 km) | 0 / 0 / 2 | 0.54 / 0.37 | 97 / 436 / 1114 |
| 1600 km 71077345 | `c0` | `0+` f 0.47 (9, 10 km); `0-` 0.41 (6, 96 km); `1+` 1.53 (4, 101 km); `1-` f 0.08 (4, 7 km) | 0 / 0 / 4 | 0.81 / 0.32 | 42 / 215 / 758 |
| 1600 km 483920 | `c0` | `0+` 3.23 (4, 106 km) eye; `0-` f 0.37 (14, 11 km) | 0 / 1 / 1 | 0.82 / 0.4 | 29 / 200 / 625 |
| 800 km 12345 | `c0` | `0-` f 1.48 (5, 48 km); `1-` f 1.93 (3, 36 km) eye | 0 / 1 / 1 | 0.5 / 0.28 | 151 / 476 / 1497 |
| 800 km 31337 | `c0` | `0+` 0.36 (3, 47 km) | 0 / 0 / 1 | 0.76 / 0.45 | 61 / 217 / 642 |
| 800 km 4242 | `c0` | `0+` f 0.71 (7, 44 km) | 0 / 0 / 1 | 0.76 / 0.28 | 102 / 331 / 1034 |
| 800 km 71077345 | `c0` | `0+` f 0.28 (3, 12 km); `0-` 2.15 (7, 141 km) **fail** | 1 / 0 / 1 | 0.83 / 0.37 | 61 / 238 / 722 |
| 800 km 483920 | `c0` | `0+` 0.5 (3, 123 km) | 0 / 0 / 1 | 0.73 / 0.46 | 71 / 262 / 681 |

The folds-off arm's rows are in `results/tables.md`.

- **Design arm (`c0`): one binding failure, 800 km 71077345 `0-`** (2.15 on 7), which the Python reads the same. It is
  a bare flank 141 km wide, the class O11 is about and the thrust sheets are built for (Ruling LA (o), (p)). Nothing fails
  at 3 200 or 1 600 km.
- **1 600 km 71077345 `1+`** (Ruling LA (n)) reads 1.53 on 4 outlets, under 1.86.
- **1 600 km 483920 `0+`** (held out) reads 3.23 on 4, so it is judged by eye. Its sheet is
  `frames/cb8r_heldout_region1600_s483920_0plus.jpg`:
  - inland, the 106 km flank drains through dendritic networks to a few trunks;
  - the steep coastal strip, 10-20 km wide, is cut by short parallel gullies straight to the sea, which the reader counts;
  - the Python and the Rust are the same.

  By eye it reads as a coastal escarpment over a dendritic interior. The owner decides.
- **800 km 12345 `1-`** (folded) reads 1.93 on 3, by eye.
- **3 200 km 12345 `2+`** reads 2.09 on 9, judged by eye. Its sheet is `frames/cb8r_12345_2plus.jpg`:
  - stage 5's comb of straight strips becomes a dendritic network on both flanks;
  - the Python and the Rust are indistinguishable.
- **Folds off (`c0+nf`, an ablation):**
  - 3 200 km: 12345 `0-` 1.87 (10), 4242 `0+` 2.12 (26) and 71077345 `2-` 2.02 (8) fail;
  - 1 600 km: 12345 `0-` 2.9 (5) and `2-` 2.72 (3) are by eye;
  - 800 km: 12345 `0-` 2.65 (7), 4242 `0+` 2.28 (7) and 71077345 `0-` 2.18 (8) fail (the Python finds no reading on
    4242 `0+`, section 3);
  - this is the Python's verdict on the same surfaces: without the folds, wide bare flanks still comb (O11).
- **The bar's mutant, `K t` 2 to 0.5** (built in a separate target, `C:/cw/cb8r_tm`, on the 3 200 km worlds;
  `results/mutant_kt05_3200.jsonl`):
  - CB-R2 goes red: 31337 `0+` reads 2.3 on 6;
  - coherence leaves its span: 31337 0.74, 71077345 0.77;
  - the median cut falls from 225-394 m to 34-61 m.

**Depth at half the cell (bar 0.9-1.1).** The method is `MRB_TWOX`: stage 5, `E` and the rise are upsampled bilinearly, the
run is made at half the cell, and the cut is averaged back. The bar's mutant, the block area as `cell²`, is killed by
`it_cuts_as_deep_at_half_the_cell`.

| World | Median cut, own / half, m | Ratio | Python (cell-size round) |
|---|---|---|---|
| 3 200 km 12345 | 395.8 / 370.7 | 0.936 | 0.94 |
| 3 200 km 31337 | 227.4 / 209.8 | 0.923 | 0.922 |
| 1 600 km 71077345 | 216.2 / 225.7 | 1.044 | 1.039 |
| 1 600 km 483920 | 201.0 / 197.8 | 0.984 | 1.032 |
| synthetic flank (unit test) | 212.4 / 219.7 | 1.034 | 0.98-1.07 |

**Coherence (span 0.18-0.60, on the eroded fold ground).**

- **Design arm:** 0.28-0.38 at 3 200 km, 0.32-0.47 at 1 600 km and 0.28-0.46 at 800 km. Stage 5 reads 0.50-0.89.
- **Folds-off arm:** 1 600 km 31337 and 71077345 `c0+nf` read 0.63-0.64, out of span. This is the ablation, and the
  Python reads the same.

**B13a and B13b** (`causal-belts-cb4-2026-12-15/tools/cb3b_split.py`, `results/b13.jsonl`; "before" is the base
`b68d6f6a`'s switch-on arm, both against the base's `w1`):

| World | B13a before / CB-8 | B13b before / CB-8 | Land p50, m, before / CB-8 | Belt p50, m, before / CB-8 |
|---|---|---|---|---|
| 800 km 123456 | -0.0030 / -0.0042 | +65.6 / +66.0 % (CB-4's) | 825 / 716 | 1 938 / 1 347 |
| 800 km 1 | +0.0026 / +0.0025 | -15.1 / -11.3 % | 1 013 / 698 | 1 100 / 843 |
| 800 km 2 | +0.0004 / +0.0002 | -5.9 / -0.7 % | 904 / 604 | 1 210 / 834 |
| 800 km 3 | -0.0038 / -0.0040 | +3.7 / +4.8 % | 595 / 491 | 1 265 / 814 |
| 800 km 4 | +0.0023 / +0.0022 | +2.4 / +2.9 % | 645 / 471 | 875 / 572 |
| 1 600 km 31337 | +0.0007 / +0.0005 | +6.7 / +7.1 % | 805 / 726 | 974 / 809 |
| 1 600 km 4242 | -0.0000 / -0.0001 | -2.7 / -0.9 % | 625 / 550 | 1 261 / 922 |
| 1 600 km 71077345 | +0.0010 / +0.0008 | -3.2 / -2.4 % | 911 / 748 | 1 314 / 1 149 |

The erosion takes 160-590 m off the belts' median and 75-315 m off the land's.

**Ground (D1).** `it_moves_only_its_ground` covers four cases: a low-`E` band, an interior sea inlet, the edge rows and
columns, and both map kinds. The engine test's (b) and (c) check the same at the call site. Mutants: D1 toe, D1 sea, D1
world columns.

**Determinism.**

- In a unit test, one thread against many is bit for bit (`it_erodes_the_same_on_one_thread_and_many`).
- On real worlds, two separate harness processes are bit for bit: CB-8's `.s7.f32` and the finished `.height.f32` of
  1 600 km 71077345 and 483920 (`fields/` against `twox/`, `cmp`).

## 5. What changes outside the belts

The method is `tools/outside.py`: the switch-on arm's finished height with CB-8 against the same arm on the base build
(`results/outside.jsonl`). Cells are split by distance from the drawn zones.

| Class | Cells moved over 1 m | p99 of the change | Land share |
|---|---|---|---|
| in a zone | 25-81 % | 880-2 370 m | within 0.0012 |
| within 20 km | 0.2-77 % (p50 18 %) | 0.3-782 m | within 0.0012 |
| farther than 20 km | 0.2-3.4 % on 12 of 14 worlds; 18 % on 800 km 4242, 63 % on 1 600 km 4242 | 0.3-405 m | within 0.0021 |

Two causes, each traced on its worst world (`results/outside_far.txt`):

- ~~**1 600 km 4242: the sea solve.** The world's sea level moves from 0.693246 to 0.693216, because the belts' heights
  enter the order statistic. Far land therefore reads 0.4-0.85 m higher and far sea 0.9-2.6 m higher, in metres over the
  sea. Every cell's metres move, but no shape changes.~~ **Struck 2026-12-20 (section 13):** the sea level does move so,
  but it is not why 63 % of the far cells moved. This build moved 29 705 cells more than 20 km from every zone on that
  world, up to 130 km out, read on stage 5 against CB-8's surface (`fade.py far`): CB-8's own ground, as on 800 km
  below. The fade (section 12) takes them all out (far land over 1 m: 9.9 % with this build, 2.1 % with the fade).
- **800 km 4242 (and 800 km 71077345, far p99 283 m): CB-8 itself. Corrected 2026-12-20; the first text is struck
  below.** D1's ground was every cell with `E` over 10 m, and the envelope's 10 m toe lies far outside the drawn zones.
  Read directly on stage 5 against CB-8's surface (`tools/fade.py ground`, before any later stage runs), this build moved:
  - on 800 km 4242, 108 444 cells more than 20 km from every zone, up to 175 km out;
  - on 800 km 71077345, 85 260 cells, up to 110 km out;
  - on 1 600 km 71077345, 23 457 cells, up to 125 km out;
  - at 3 200 km, 5 343-20 749 cells per world, up to 212 km out.

  The edge of that ground is the envelope's toe, so it runs in straight lines. Across it the height step went from a
  median of 9 to 58 m on 800 km 4242 and from 3 to 34 m on 800 km 71077345. Those are the "patch edges [that] follow
  straight lines" below, and the verifier's seams. Section 12 has the fix (Ruling LA (ac)) and the numbers after it.

  ~~The late erosion. The world's sea is unchanged. 115 407 far cells move over 20 m, 95 % of them on land and 29-127 km
  from a zone, lowered with their relief kept (p10 -282 m, the standard deviation unchanged). The late flow field is
  25-40 % higher in the moved patches. The likely path is that the climate and discharge read the eroded belts, and the
  reference's erosion passes cut those regions deeper. Patch edges follow straight lines: rock or climate units, not the
  zones. This is ordinary coupling through the later stages, not CB-8 touching cells off its ground; D1 is tested.~~ The
  cells did lie on D1's ground: the ground was too wide, not leaked. The text guessed a path without ablating it
  (`MISTAKES.md`, attributing a cause).

## 6. Frames, opened and looked at

Python sheets (`tools/cmp8.py sheet`; columns: stage 5 `rs5`, Python `py7`, Rust `rs7`, and Rust folds-off `rs7nf` where
present; rows: x1, x1 with rivers, x4, x4 with rivers; drained surfaces, plain hillshade):

- `frames/cb8r_31337_west.jpg` (3 200 km 31337, west).
- `frames/cb8r_12345_2plus.jpg` (3 200 km 12345 `2+`, Ruling LA (h)).
- `frames/cb8r_heldout_region3200_s71077345.jpg` (held out).
- `frames/cb8r_heldout_region1600_s483920_0plus.jpg` (held out, read by eye in section 4).

In all four the Python and Rust columns cannot be told apart. Stage 5's straight comb, and its whalebacks seen as
isolated lenses, become dendritic networks with along-strike (trellis) valleys between subdued fold ridges.

- **One shared trait.** On the held-out sheet's smooth upper surface by the northwest coast, both cut short parallel
  gullies straight down a planar slope at x4. These are parallel drainage on a plane, in the Python too, not a port
  difference.

App frames (`mrb_belts` `MRB_OUT`, the renderer; base `b68d6f6a` against CB-8):

- **3 200 km 31337** (`MRB_FRAME_AT` 0.525,0.240), files `frames/app_region3200_s31337_{base,cb8}_{x4,x16}.jpg`:
  - x4: the base's parallel comb gullies become dendritic networks and along-strike valleys;
  - x16: broad, smooth interfluves with winding valleys, and the fold ridges subdued.
- **1 600 km 71077345 `1+`** (0.125,0.785), `frames/app_region1600_s71077345_{base,cb8}_x4.jpg`. The base's short
  parallel coastal rivers on the east flank give way to fewer, longer rivers, and one broad trunk valley in the north.
- **800 km 12345**, `frames/app_region800_s12345_{base,cb8}_{x1,x4}.jpg`:
  - x4: the base's wide rock ridge combed on both flanks becomes a narrow crest with an axial valley, wide transverse
    valleys gathering to trunks, and smooth interfluves;
  - the valleys are broad and rounded, because at 800 km the erosion draws the 3 200 km network (Ruling LA (m)). Detail
    under 1.5625 km is BR-6's, after the refactor (Ruling LA (s)).
- **Not CB-8's.** The vertical streaks along the bottom edge of the x1 frames are the map border's own artefact, present
  on the base too.

## 7. Switch-off identity, `par_test`, the Android build

- **`coast_detail`** (18 worlds, switch off; `COAST_WORLDS=region800,region3200,world40k COAST_SEEDS=12345,4242,71077345
  COAST_ARMS="k1;f1"`, the final build): identical to `causal-belts-cb6-rust-2026-12-20/harness/coast_digests_switch_off.txt`
  once the harness's ` | generate N ms` suffix is stripped (`harness/coast_digests_switch_off.txt`). No golden moved.
- **The rebase onto origin `368c6256`** brought in the thrust sheets (`3ffd3475`, off by default). On the rebased build,
  1 600 km 12345 `c0`'s stage 5, rise, CB-8 surface and finished height are byte-identical to the pre-rebase dumps the
  tables above read. The digests above were re-run on the rebased tree.
- **`python -I cartalith-native/tools/par_test.py`** on the final tree, rebased onto origin `aa0fe587`: 7 559 passed, 0 failed, 232 ignored, 81 binaries (doctests 1 passed).
- **`cargo ndk -t arm64-v8a build --profile android-dev -p cartalith-godot`:** finishes (`Finished android-dev`, 9 min,
  warnings only).

## 8. Cost (CB-T: at most 1.5 times the switch-off arm)

Method: `tools/cost.sh`. Five repeats on 3 200 km 12345 and the planet (`world40k`) 12345. Each repeat runs, in turn,
this build's switch-off arm (`f1`), its switch-on arm (`c0`, CB-8) and the base build's switch-on arm (`b68d6f6a`, no
CB-8), so a change of load hits all three. The time is `mrb_belts`' `generate N ms`, wall clock. Load is the Windows
processor load sampled before each run (`harness/cost.log`). Other lanes were compiling and running Godot throughout,
and the load read 100 % on 21 of the 30 samples.

| World | This build, switch off (`f1`), s | CB-8 (`c0`), s | Base, switch on (`c0`), s | CB-8 over `f1`, per repeat | Median |
|---|---|---|---|---|---|
| 3 200 km 12345 | 8.0 (7.3..50.8) | 59.9 (10.3..144.5) | 10.8 (6.7..13.9) | 2.84, 1.34, 1.50, 8.32, 1.46 | 1.50 |
| planet 12345 | 10.8 (6.5..12.7) | 12.0 (7.4..17.2) | 10.8 (7.1..58.6) | 1.31, 1.19, 1.58, 0.94, 1.07 | 1.19 |

Each time is the median of five, with min..max.

- **CB-8's own run** (`mrb_belts`' `CB-8 erosion N ms`, on stage 5 alone, under the same load):
  - 1.9-8.5 s at 3 200 km;
  - 3.6-9.9 s at 1 600 km;
  - 3.4-15.6 s at 800 km.

  It is 120 sequential steps: a priority flood, the network grid's flood and the creep, per step.
- **The bar is at its edge.** On the two repeats with the least load, CB-8 adds 34-46 % at 3 200 km. Under full load the
  erosion stretches far more than the rest of generation does.
- **Not done here:** a speed-up such as routing every few steps, or a cheaper flood. Either would change the erosion, so
  it would need the Python comparison again. That is the owner's choice if the quiet re-measure fails.

## 9. Mutants

`tools/mutants.py` runs each mutant alone: an exact literal is replaced (it must occur once), the targeted tests are run,
and the file is written back byte for byte in `finally`. The log is `harness/mutants.log`.

- **30 of 32 killed:**
  - the constants `KT`, `DT_KM2`, `STEPS`, `NET_KM`, `CREEP_MAX` and `DIAG`;
  - the block area, block freedom at half, the bilinear weight, the lift, the floor and the floor alone;
  - flood ties by index, and a flat taken as steepest;
  - the nearest free block, and its column ties, row ties and Voronoi removal;
  - D1 toe, sea and world columns;
  - creep and router seams;
  - the rise off the ground, at the coast floor, and allowed negative;
  - in the engine: CB-8 not called, the stand-in not pinned, the relief zones read as the core, and `bare` built with the
    folds.
- **Survive (call-site wirings, effect measured by the engine test's (c)):**
  - `zone: causal_zone` (the gully term only off CB-0's zones): the median lowering goes from 874 to 889 m;
  - `orogen_dissect(..., None)` (the stand-in also runs on the causal belt, before CB-8): 874 to 1 107 m.

  Pinning either would mean asserting (c)'s own measured number against itself. Both are one-line wirings the build's
  doc comments name. **Both are killed since 2026-12-20** by a test of the relief stage that reads them directly
  (`the_relief_stage_wires_cb8_as_specified`, section 12), with the floor's wiring.
- **Bar mutants:**
  - switch-off identity: CB-8 is reachable only through `BeltEnvelope`, which exists only under `tect.belt_causal`, so
    "CB-8 reached with the switch off" is not a literal mutant of this code. The 18 digests are the check.
  - `K t` 2 to 0.5: section 4.
  - the block area: killed by the depth test.

## 10. Reproducing

Release harness, CB-8 build and base build (`b68d6f6a`) in their own worktrees and target directories:

```
MRB_ARMS="c0;c0+nf" MRB_WORLDS=region3200 MRB_SEEDS=12345,31337,4242,71077345 MRB_FIELDS=<dir> MRB_STAGES=1 \
  <target>/release/deps/mrb_belts-<hash>.exe measure_multi_ridge_belts --ignored --nocapture
# region1600 and region800 with 12345,31337,4242,71077345,483920; MRB_TWOX=1 for the depth bar
cd cartalith-native/docs/evidence/causal-belts-cb8-rust-2026-12-20/tools
CB5_FIELDS=<dir> CB5_OUT=<out> py -3.11 cmp8.py run region1600_s12345 c0 c0+nf > cmp.jsonl
py -3.11 cmp8.py shares region3200_s12345 ... >> cmp.jsonl; py -3.11 -I tab8.py cmp.jsonl
py -3.11 -I outside.py <cb8 fields> <base fields> region800_s4242 ...
py -3.11 -I fixture.py            # the unit tests' Python numbers
CARGO_TARGET_DIR=<target> py -3.11 -I mutants.py <worktree>/cartalith-native [<name>...]
cargo test -p cartalith-terrain --lib belt::dissect; cargo test -p cartalith-engine --lib belt_causal_dissects_its_ground_by_cb8
```

Python 3.11 with numpy, scipy and numba. The CB-8 Python is `../causal-belts-cb8-erosion-2026-12-20/cb8.py`.

## 11. Left, and the owner's

- **O11 stays open for wide bare flanks without folds.** On the folds-off ablation three flanks fail. On the design arm,
  folds on, none fails. The thrust sheets (Ruling LA (o), (p)) are the next lane and land on top of this.
- ~~**The far reach through the later stages** (section 5) is for the owner to judge.~~ It was CB-8's own ground. The
  owner ruled it (Ruling LA (ac)): CB-8 carves only inside the zones, with a fade (section 12).
- **O5:** the gullies are gone from the crystalline core under CB-8 (step 1). Keeping them is one line, the zone code the
  relief reads.
- **Detail under 1.5625 km at 800 and 1 600 km is BR-6's,** after the refactor (Ruling LA (m), (s)).
- **Column 4 is not measured here.** CB-8 over the thrust sheets (`tect.belt_sheets` on, built in a parallel lane the
  same day) is the target of Ruling LA (e). Every flank should be read with both on, held-out seeds last, with
  `mrb_belts`' `c0+sh` arm and `tools/cmp8.py`. Every reading here has the sheets off.
- **CB-T** is to be re-measured on a quiet machine (section 8).
- **Not in it:** CB-7's rock (Ruling LA (r) puts a study first; its draft is study §11.11).

## 12. D12: CB-8 carves only inside the zones, with a fade (Ruling LA (ac), 2026-12-20)

The verifier found that this build's CB-8 moved land up to about 200 km from every drawn zone. Its frame of 800 km 4242
(`far_shade_base_vs_cb8.png`) showed the carving end in straight seams across the lowland. The owner ruled (Ruling LA
(ac)): CB-8 carves only inside the belts' drawn zones, with a soft fade at their edge, and far lowlands keep their look.
The specification came first: study section 11.10, row D12, D1's new clause, the Must-never, and four bars (Ground, the
fade, Far field, No seams).

**What changed** (`cartalith_terrain::belt::dissect`, `cartalith_engine::orogen_relief_stage`):

- **D12, the fade (`fade`, `FADE_KM` = 20 km).** Each cell gets a weight `w = 1 - smoothstep(0, 20 km, d)`, where `d` is the
  Euclidean distance from the cell's centre to the nearest drawn zone cell. It is found with the same exact feature
  transform D8 already uses (`nearest_free`). On a world map the zone mask is padded across the seam by
  `ceil(20 km / cell)` columns.
  - `w` scales `K` in the implicit step and `D` in the creep, cell by cell. On a zone `w` is 1, so ~~the zones erode bit
    for bit as before~~ a zone cell's own step is unscaled. **Corrected 2026-12-20 (section 13):** the zones do not erode
    bit for bit as before. The ground shrank, so the routing and the drainage areas into the zones changed with it (the
    median zone cut 287 against 295 m on 800 km 71077345, below).
  - D1's ground also needs `w > 0`, so a cell 20 km or more from every zone is fixed and drains nothing into the run.
  - The 20 km is a judgement: twice `orogen::ZONE_RAMP_KM`, so the relief stage's own zone ramps are back to about 98 %
    where CB-8 stops.
  - Why the coefficients and not a blend afterwards: the implicit step always moves a cell toward its receiver, while
    blending the carved and uncarved surfaces could raise a valley floor above the cell it drains to.
- **`DissectInputs` gains `zone`.** The engine passes the causal zone map, and `mrb_belts`' `cb8_run` passes it too,
  upsampled nearest for `MRB_TWOX`.
- **The relief stage's CB-8 block is a function now: `orogen_relief_stage(field, inputs, cb8, tune)`.** It runs:
  1. the relief, with the gully held off every drawn zone;
  2. the stand-in, pinned on the zones;
  3. CB-8, floored at the relief stage's sea plus `tune.floor_m`.

  The engine calls it with the shipped tuning. A test can then build a small map and read each of the three wirings
  directly.

**Tests** (`belt::dissect::tests`, `cartalith_engine` tests):

- `the_fade_falls_from_the_zones_edge_to_nothing_at_twenty_km` checks the weight, worked by hand from the formula:
  - 0.982 643 127 at 1.5625 km, 0.546 813 965 at 9.375 km, 0.011 230 469 at 18.75 km and 0 at 20.3125 km;
  - 0.661 445 618 at a (3, 4) offset, which shows the distance is Euclidean;
  - 0 everywhere with no zone;
  - 0.982 643 127 and 0.768 066 406 across a world map's seam.
- `it_carves_only_inside_the_zones_and_fades_out_beyond` runs on the Python's flank with the zone on its west third:
  - every column 20 km or more out is bit-identical;
  - the zone's median cut is 159 m;
  - the last column under 20 km moves 2.3 m, under the 5 % bar;
  - with the zone on the lower rows and the rise on, a far upland's envelope dropped under the toe leaves the run
    bit-identical.
- `the_relief_stage_wires_cb8_as_specified` runs on a 64 x 48 map of 5 km cells with a core block and a fold-belt block:
  - with no envelope, the zone interiors move 0.0000 m (the gully held off, the stand-in pinned), while NONE ground
    moves up to 482 m;
  - with the envelope on, CB-8 lowers 2 343 cells, 231 of them to the floor and none under it.
- `belt_causal_dissects_its_ground_by_cb8`'s part (c) now reads the drawn zones, not D1's old ground: a median of 903 m.

**Mutants, each alone, on a fresh build of the rebased tree** (`tools/mutants.py`; log `harness/mutants_fade.log`). All 42
of the runner's mutants are killed: the first build's 29 that still apply as written, and the 13 below (three of the
first build's engine mutants, whose code moved into `orogen_relief_stage`, and ten new). The numbers are from the scratch runs that calibrated the tests.

| Mutant (the literal change) | Red test, and what it read |
|---|---|
| The gully on CB-0's zones only (`relief_zone.as_deref().or(inp.zone)` as `inp.zone`), a survivor of the first build | `the_relief_stage_wires_cb8_as_specified`: the core's interior moved 202 m |
| The stand-in unpinned (`cb8.map(\|c\| c.zone)` as `None`), a survivor of the first build | the same test: the zone interiors moved (the fold belt's 182 m) |
| CB-8's floor at the sea itself (the verifier's V4) | the same test: 1 240 cells under the 400 m floor |
| CB-8 not called (`if let Some(c) = cb8` never taken) | `belt_causal_dissects_its_ground_by_cb8`: a median of 0.3 m |
| D12's weight dropped from D1's ground (`&& fade[i] > 0.0`) | `it_carves_only_inside_the_zones_and_fades_out_beyond`: the far upland's envelope reached the run |
| `K` unweighted (`kdt * w[i] * am[i]` as `kdt * am[i]`) | the same test: column 27 moved 188 m |
| `D` unweighted | the same test: column 27 moved 16 m (7.2 m since section 13's base level, under a bound tightened to 2.5 %) |
| `FADE_KM` 20 to 10 | `the_fade_falls_from_the_zones_edge_to_nothing_at_twenty_km`: the literals |
| The fade a straight fall | the same test, and the flank test |
| A world map's seam not padded | the same test, across the seam |
| S8's reach as 1 (`reach1`) | `a_sheets_lens_is_drawn_out_to_its_edge`: 38.05 m at a backlimb's cut edge, against 3.16 m (bar 3 % of 551 m) |
| S9's join a sum (`join_sum`) | `where_a_fold_and_a_sheet_overlap_the_higher_stands`: no overlap cell stands the higher |
| S1 without the wrap (`world_wrap`) | `a_world_maps_flank_reads_its_margin_across_the_seam`: the moved ground differs |

The verifier's V1 (D1's ground `>=` the sea as `>`) is not in this round; it stays untested at the boundary.

**Measured** (`tools/fade.py`; dumps of three release builds of `mrb_belts`: base `b68d6f6a` with no CB-8, the first CB-8
`ac2d980b`, and this build; `c0`, the design arm):

- **CB-8 moves nothing 20 km or more from every zone** (`fade.py ground`, stage 5 against CB-8's surface;
  `results/fade_far.jsonl`, `results/fade_ground_3200.jsonl`):

  | World | Cells moved over 20 km out, first build | Farthest, km | This build | Farthest, km |
  |---|---|---|---|---|
  | 800 km 4242 | 108 444 | 175.4 | 0 | 20.0 |
  | 800 km 71077345 | 85 260 | 109.6 | 0 | 20.0 |
  | 1 600 km 483920 | 0 | 0 | 0 | 0 |
  | 1 600 km 71077345 | 23 457 | 125.4 | 0 | 19.9 |
  | 1 600 km 4242 (added 2026-12-20, section 13) | 29 705 | 130.3 | 0 | 20.0 |
  | 3 200 km 12345 | 20 749 | 179.3 | 0 | 19.9 |
  | 3 200 km 31337 | 16 886 | 211.7 | 0 | 19.9 |
  | 3 200 km 4242 | 13 792 | 195.6 | 0 | 19.9 |
  | 3 200 km 71077345 | 5 343 | 152.3 | 0 | 19.9 |

  Inside the zones the cut is nearly the same (this build against the first): the median on zone cells is 510 against
  510 m on 800 km 4242, and 287 against 295 m on 800 km 71077345. In the fade it falls off. On 800 km 4242 the median is 177 m within 5 km of a zone, 129 m at
  5-10 km, 51 m at 10-15 km, 12 m at 15-18 km and 0.9 m at 18-20 km.
- **No seams.** Across the 20 km line, the change in cut between neighbouring land cells is a p99 of 0.12-0.48 m and a
  max of 0.43-1.28 m on the 800 and 1 600 km worlds. The first build read a p99 of 20-43 m and a max of 63-121 m there.
  The edge of the first build's ground drew a step of median 58 m on 800 km 4242 (9 m before CB-8) and 34 m on 800 km
  71077345 (3 m before). That edge no longer exists outside the fade.
  - At 3 200 km the fade spans only 12.8 cells. On 12345 the change across the line reaches a p99 of 9.2 m and a max of
    24.5 m, where a trunk river leaves the zone. The other three design worlds read a p99 of 0-1.4 m.
- **The far field against the switch-off arm** (`fade.py far` and `yardstick`; `results/fade_far.jsonl`,
  `results/fade_yardstick.jsonl`). The table gives the share of land cells over 20 km from every zone that move over 1 m
  and over 20 m against the base build's `c0`. The yardstick column flips the folds' switch on the base build (`c0+nf`
  against `c0`), with no CB-8 anywhere:

  | World | First build >1 m / >20 m | This build | Yardstick (folds off, base) |
  |---|---|---|---|
  | 800 km 4242 | 46.8 % / 40.5 % | 2.6 % / 0.77 % | 3.0 % / 0.19 % (93 % over 1 m when read over each world's own sea: the sea solve shifts every cell) |
  | 800 km 71077345 | 53.1 % / 49.3 % | 13.9 % / 3.9 % | 11.6 % / 2.1 % |
  | 1 600 km 483920 | 0.55 % / 0.30 % | 0.55 % / 0.30 % | 0.60 % / 0.32 % |
  | 1 600 km 71077345 | 10.2 % / 8.3 % | 3.2 % / 0.87 % | 2.0 % / 0.41 % |
  | 1 600 km 4242 (added 2026-12-20, section 13) | 9.9 % / 6.3 % | 2.1 % / 0.27 % | 1.5 % / 0.14 % |

  So the far field now moves about as much as flipping another belt switch moves it, and CB-8 moves none of it itself. On
  800 km 71077345 it moves somewhat more than the yardstick. Two ablations on that world did not remove the remainder:
  - with no stream-power erosion (`c0+ns` on both builds), 12.1 % / 3.9 %;
  - with no hypsometry remap (`c0+nh`), 14.1 % / 7.3 %.

  The largest far patch there is 1 690 cells, 42-82 km out, raised by a mean of 176 m where the late flow fell from
  1.08 to 0.80. In the frame (`frames/fade_shade_800_71077345_base_old_new.jpg`) the incised river valleys there follow
  different courses. The remainder is downstream of the relief stage, by some stage those two arms leave on. It is not
  attributed further: no arm of the harness turns the river carving off.
  - **Attributed 2026-12-21 (the Opus verifier, on the CB-9 tree `4ec4cd04`; scratch arms, not committed):** the whole
    remainder is the river carve (`carve_rivers`) answering a changed climate. Measured on 800 km 71077345 `c0`, CB-8 on
    against CB-8 skipped in the same build (a local `VCB8_OFF` hook in `orogen_relief_stage`), land over 20 km from
    every zone: 11.6 % / 3.62 % moved over 1 m / 20 m; with `carve_rivers` off on both, 0.0 % / 0.00 % (also with the
    light pass and the hypsometry remap off); with only the light pass off (`streak.skip_light_pass`), 3.1 % / 1.90 %.
    CB-8's own surface moves no cell 20 km or more out (engine dump before and after `dissect`). Lowering the belt
    changes the weather pass's rain far afield (22.9 % of far land by over 5 %, 13.5 % by over 25 %), hence the
    discharge, the light stream-power pass and the river network (2 583 far river cells differ; 91 % of the far cells
    moved over 20 m with the light pass off lie within 3 cells of a changed river). The `+ns` ablation above did not
    remove it because `stream.iters` 0 still runs the light pass at its floor of 4 iterations
    (`geo_clock::STREAM_POWER_FLOOR`) and the channel carve. The yardstick moves the far field by the same chain.
- **Frames, opened** (`fade.py shade`, the verifier's hillshade; columns base, first build, this build):
  - `frames/fade_shade_800_4242_base_old_new.jpg` is the verifier's crop. In the first build's column the southern
    lowland and the northern coast are carved smooth to straight edges, with a diagonal seam running down from the round
    crater lake and a ruled east edge. In this build's column both lowlands carry the base's fine texture and rivers,
    with no seam.
  - `frames/fade_shade_800_4242_edge_base_old_new.jpg` (rows 760-1060, columns 900-1250) is the zone's edge. The carving
    thins out over a curved band that follows the zone's outline, with no straight line. The first build's diagonal seam
    below the crater lake is gone.
  - `frames/fade_shade_800_71077345_base_old_new.jpg` is the far patch above.
- **CB-R2, coherence and depth on the four design worlds at 3 200 km** (`fade.py read`, drained as `cmp8.py run` reads
  its `rs7`; `results/fade_read_3200_old.jsonl`, `_new.jsonl`; depth lines in `harness/fade_depth_3200.log`):
  - CB-R2 is unchanged on every flank that read before.
    - The only flank over 1.86 is 12345 `2+`, 2.09 on 9 in both builds (by eye, Ruling LA (h)).
    - Two flanks gain a reading as their far ground drops out: 12345 `0+` (from too few outlets to read, to 1.53 on 6)
      and 31337 `0-` (0.44 on 4 to 0.70 on 5). Both pass.
  - Coherence: 0.36, 0.38, 0.28, 0.38 against 0.36, 0.37, 0.28, 0.38.
  - Depth at half the cell, design arm: 0.935, 0.921, 0.951, 0.923 against 0.936, 0.923, 0.951, 0.922.
    - Folds off: 0.891-0.925 against 0.890-0.924. 71077345 (0.891 against 0.890) and 31337 (0.896 against 0.900) sit
      at or under the 0.9 bar in both builds. The bar was read on the design arm.
  - The median cut over the old ground, the same cells in both builds: 382 against 394 m on 12345 and 252 against 252 m
    on 71077345. The cells CB-8 moves fall from 136 008 to 115 257 on 12345.
- **At 800 km, where the fade removes the most far ground** (`results/fade_read_800_new.jsonl`, against `results/tables.md`):
  - CB-R2 is the same on every flank. 71077345 `0-` is still 2.15 on 7 outlets (a bare flank 141 km wide, the design
    arm's one binding failure, O11's class), and `0+` is 0.28 on 3. On 4242, `0+` is 0.71 on 7.
  - Coherence is 0.37 and 0.28, as before.
- **Switch-off identity.** The 18 `coast_detail` digests (`region800,region3200,world40k` x `12345,4242,71077345` x
  `k1;f1`) are identical, line for line, to `harness/coast_digests_switch_off.txt` (`harness/coast_digests_fade_switch_off.txt`).
- **The 1 600 km 483920 dendritic lake is still there, unchanged, and is not the fade's to change.** On that world CB-8's
  ground lay inside the zones in the first build already: no cell 20 km out moved, and CB-8's surface and the finished
  height are byte-identical between the two builds. Lake cells: base 11 097, first build 15 611, this build 15 611. The lake is 6 067 cells (3 703 km²) at rows
  721-951, columns 558-712, standing to a spill at 672 m. Why (`fade.py trace`, `results/fade_lake_trace.jsonl`):
  - It is the finished world's own lake rule. Replaying `cartalith_civ::build_water_bodies` on the dumped height
    reproduces the classification: 7 789 of 7 791 lake cells above the sea. That rule is a 4-neighbour flood from the
    ocean and the map edge, with a lake where it stands over 0.004 field units.
  - Its cells drain, at stage 5 and after CB-8, into three small hollows under the sea that are not the ocean (1, 100
    and 15 cells, down to -178 m). The finished world classes all three as lakes, in the base build too.
  - CB-8's router (D4) floods from every fixed cell beside its ground, and a cell under the relief stage's sea is fixed.
    So it drains its network into those hollows as though they were the sea, and carves the valleys toward them: 857 m
    at stage 5 to 377 m after CB-8, the medians over the lake. The finished world drains only to the ocean, so the
    carved network becomes one closed basin. The lake fills it, and its outline is the valleys', hence dendritic.
  - Ablations: with no stream-power erosion (`c0+ns`) the lake is 4 511 cells (spill 677 m), and with no hypsometry remap
    (`c0+nh`) 6 569 (spill 735 m). Neither stage makes it.
  - The fix is a design choice for the owner, not made here. D4 could route only to the ocean-connected sea and the map
    edge, or such hollows could be filled or breached before CB-8. Either changes CB-8 on every world with an inland
    hollow under the sea.

**Green on the final tree** (rebased onto origin `8171ef3f`):

- `python -I cartalith-native/tools/par_test.py`: 7 565 passed, 0 failed, 232 ignored, 81 binaries; doctests 1 passed;
- `cargo ndk -t arm64-v8a build --profile android-dev -p cartalith-godot` finishes (the warnings are in other files).

**Reproducing:**

```
MRB_ARMS="c0" MRB_WORLDS=region800 MRB_SEEDS=4242,71077345 MRB_FIELDS=<dir> MRB_STAGES=1 <mrb_belts exe> measure_multi_ridge_belts --ignored --nocapture
# the same for region1600 (483920,71077345); region3200 (12345,31337,4242,71077345) with MRB_ARMS="c0;c0+nf" MRB_TWOX=1;
# base (b68d6f6a) with c0 and c0+nf for the yardstick; c0+ns and c0+nh for the ablations
cd cartalith-native/docs/evidence/causal-belts-cb8-rust-2026-12-20/tools
py -3.11 -I fade.py far <base> <first> <this> region800_s4242_c0 ...
py -3.11 -I fade.py ground <this> region3200_s12345_c0 ...
py -3.11 -I fade.py yardstick <base> <base c0+nf> region800_s4242 ...
py -3.11 -I fade.py lake <base> <first> <this> region1600_s483920_c0 ...
py -3.11 -I fade.py trace <this> region1600_s483920_c0
py -3.11 -I fade.py shade <base> <first> <this> region800_s4242_c0 820 1311 250 1150 ../frames/fade_shade_800_4242_base_old_new.jpg
CB5_OUT=<out> py -3.11 -I fade.py read <this> region3200_s12345 ...
COAST_WORLDS=region800,region3200,world40k COAST_SEEDS=12345,4242,71077345 COAST_ARMS="k1;f1" cargo test --release -p cartalith-godot --test coast_detail -- --ignored --nocapture measure_coast_detail
CARGO_TARGET_DIR=<target> py -3.11 -I mutants.py <worktree>/cartalith-native "D12: K unweighted" ...
```

## 13. D13 and the sea's base level: the lake gone, the coast at the sea (Ruling LA (ae), (ag), 2026-12-20)

Built in `cartalith_terrain::belt::dissect`, under `tect.belt_causal`; study §11.10 rows D2, D9, D12 and the new D13, its
must-never and two new bar rows. Measured on the `mrb_belts` harness against the fade build (section 12, `08f08a23`'s
crates) and base `b68d6f6a` (no CB-8), on the design worlds.

**What was built:**

- **D13, the inland hollows (`dissect::inland`, Ruling LA (ae)).** A cell under the relief stage's sea that is not the
  ocean is a lake. The ocean is `cartalith_civ::build_water_bodies`'s: the 4-connected components under the sea; on a
  region every one touching the map's edge, or the largest where none does; on a world map the largest alone. It reads
  `sea0` on the relief stage's surface, before volcanism, the late erosion, the hypsometry remap and the final sea solve,
  so a hollow here may stand over the finished sea, or join the ocean there, and the reverse.
  - The lakes are routed with the ground: D4's flood fills each to its spill and drains it on to the cell it was flooded
    from, so none is a destination. Each step a lake is routed from its own floor and then held at the level the flood
    filled it to, so the ground draining into it is graded to its spill, found again each step as the outlet is cut.
  - A lake is never stepped, crept, floored or written: the fill steers the routing only.
  - **Why not fill for good, and why not to `sea0`** (the brief's choice, a judgement on these measurements): on 1 600 km
    483920 there are 85 hollows (8 659 cells), and 32 of them (2 749 cells) touch CB-8's ground, among them one of 1 721
    cells down to -792 m that the base world already classes as a lake. A persisted fill would raise real lakes into land
    and move the land share. Filled only to `sea0`, the ground around a hollow would still be graded to `sea0`, under its
    spill, and the finished world's lake rule would pool it as before. So V1 (D1's ground `>=` the sea) is not load-bearing
    here; it is tested at the boundary (`a_cell_at_the_sea_level_is_ground`).
- **The sea's base level (Ruling LA (ag) (1)).** D2's receiver is read at `max(h_r, sea)` when it is fixed (off the
  ground and not a lake), so the ocean stands at the sea; D9's creep reads an ocean neighbour the same way. A free
  receiver (ground or lake) is read at its height.
- **`erode`** is split from `dissect` so a test sets the fade's share by hand (the verifier's surviving `K x w²`).
- **The creep's form is named** (study D9, D12): the cell-weight form `h_i += D dt w_i lap h_i`, not a flux form.
- **Not landed: Ruling LA (ag) (2), the warped outline.** It was built as briefed, a seeded noise warp of the point where
  D12's distance lookup reads the zones (`pvnoise`, 10 km on each axis, wavelength 50 km, both judgements, periodic
  across a world's span, with its own tests and mutants), and then with the rise read through the same warp. Neither
  moved the straight stop of the carved texture. The cut follows the rise: on 1 600 km 4242 the rise has a median of
  1 035 m 20-30 km inside a zone, 207 m in its last 5 km, 85 m in the first 5 km out and 28 m at 5-10 km, and the
  envelope's fall runs parallel to the drawn outline. No read of CB-8's carves 100 m lowland as deep as a 1 000 m front.
  Bending the stop means warping the zones and `E` where the belt draws them, as CB-7's G-R10 (b) does for zone 3's edge
  (Ruling LA (af) (4)). That moves stage 5, so it is the owner's to schedule. The experiment is kept as a diff
  (`harness/d14_warp_not_landed.diff`, against this build's `dissect.rs`; it predates the creep's base level), and its
  frame is `frames/d14_warp_800_4242_s5_fade_warped.jpg` (stage 5, the fade build, the warped build: the stop is where it
  was).
- **README corrections the verifier asked for:** section 5's "1 600 km 4242: the sea solve" is struck (the far cells
  were CB-8's own ground), section 12's "the zones erode bit for bit" is corrected, and 1 600 km 4242 is in section 12's
  tables.

**Measured:**

- **The lake** (`tools/coast_lake.py lake`, the finished world's `water.u8` class 2; `results/lakes_d13.jsonl`). Lake
  cells:

  | World | Base (no CB-8) | Fade build | This build |
  |---|---|---|---|
  | 1 600 km 483920 | 11 097 (largest 4 069, rows 327-407) | 15 611 (largest 6 067, 3 703 km², rows 721-951: the dendritic lake) | 8 335 (largest 4 072, rows 327-407) |
  | 1 600 km 71077345 | 2 432 | 2 476 | 2 011 |
  | 1 600 km 4242 | 22 682 | 24 323 | 23 592 |
  | 800 km 4242 | 35 455 | 42 088 | 32 788 |
  | 800 km 71077345 | 4 228 | 7 162 (largest 4 732, rows 791-887, another carved valley pooled) | 680 |

  - The dendritic lake is gone (frame `frames/lakes_1600_483920_base_fade_this.jpg`, opened: the middle column's
    branching lake is in neither the base's nor this build's; the round lake at the top right is in all three).
  - At 3 200 km (fade build against this): 12345 44 173 to 42 210, 31337 7 345 to 5 832, 4242 59 395 to 59 304.
  - **The land share does not move:** land and lakes together are within 0.0004 of the fade build and of base on all five
    worlds.
  - **This build has fewer lake cells than base on four of the five.** The stage-5 hollows stay lakes (on 483920, 7 731
    of 8 663 hollow cells against base's 7 901 of 8 659). The difference is closed depressions over the sea, which base's
    stand-in left and CB-8's routing grades through. On 800 km 71077345 base's 1 407 lake cells 0-20 km from the zones
    were already gone in the first CB-8 build; inside the zones this build keeps 522 against base's 2 189. Whether a
    dissected belt should hold more lakes is the lake and basin work's (Ruling LA (h)).
- **The coast** (`tools/coast_lake.py coast`, `results/coast_ag1.jsonl`):

  | World | Land 15-20 km out cut over 50 m (fade, this) | Moved land beside sea deeper than 200 m: cut p50 / p99 (fade, this) |
  |---|---|---|
  | 800 km 4242 | 235, 185 | 743 / 1 384 m, 702 / 1 282 m |
  | 1 600 km 4242 | 238, 227 | 370 / 1 106 m, 320 / 967 m (350 / 1 005 m with the step's base level alone) |
  | 3 200 km 12345 | 22, 21 | 845 / 3 208 m, 718 / 2 790 m |

  - **The step at 1 600 km 4242, rows 719-720, column 819** (19.6 km from the zone): CB-8's surface read 65.0 m against
    237.4 m, a 172.5 m step where the cut changed by 182 m. It now reads 211.7 m against 237.2 m, a 25.5 m step (stage
    5's own is 9.6 m). The largest change in cut across the 20 km line on that world falls from 182.1 m to 35.1 m, this
    cell (p99 1.39 to 1.30 m).
  - **The land 15-20 km out falls less than the verifier expected,** because most of it is not coastal. Of 1 600 km
    4242's 227 cells, 8 lie within 1 km of the ocean (15 before); their median cut, 74 m, equals their median rise, 74 m:
    rivers carrying the zone's drainage out through the rise (D5), which the sea's base level does not touch. On 800 km
    4242, 24 of 185 (45 of 235 before).
- **No seam** (frames opened; columns stage 5, the fade build, this build):
  `frames/seam_800_4242_s5_fade_this.jpg` (rows 760-1060, columns 900-1250) and `frames/seam_1600_4242_s5_fade_this.jpg`
  (rows 560-880, columns 620-1060) read the same in both builds at the zone's edge, with the carving thinning out as
  before. Across the 20 km line the change in cut between neighbours is at most a p99 of 0.48 m and a max of 1.28 m on
  800 km 4242 and 71077345 and 1 600 km 483920 and 71077345, as in the fade build; 1 600 km 4242's is above. CB-8 still moves no cell 20 km or
  more from every zone on the five worlds (`fade.py far`, `results/far_d13.jsonl`).
- **CB-R2, coherence and depth on the four design worlds at 3 200 km** (`fade.py read`, read in the fade build's
  folds-off frame, whose `c0+nf` dumps are reused; `results/fade_read_3200_d13.jsonl`; depth in
  `harness/d13_depth_3200.log`):
  - Coherence: 0.36, 0.37, 0.28, 0.38 (12345, 31337, 4242, 71077345) against 0.36, 0.38, 0.28, 0.38.
  - Depth at half the cell: 0.952, 0.938, 0.959, 0.933 against 0.935, 0.921, 0.951, 0.923. Every world rises, and the
    median cut falls by 6-19 m (460.9 to 441.9 m on 12345). D13 and the base level both lower cuts at both cell sizes;
    the rise is not attributed between them.
  - The drained surface's stuck share falls on every world (0.487 to 0.361 on 12345, 0.27 to 0.131 on 4242).
  - CB-R2 is unchanged within 0.1 on every flank that read before, except **12345 `2+`: 2.09 on 9 outlets to 2.75 on 11**,
    over 1.86. **Corrected 2026-12-20 (the CB-8 verifier, on `34d30bde`):** the largest change on 12345 is not a
    lowland cut a mean 532 m less, as this line first read. It is the removal of the fade build's canyons, cut toward
    deep below-sea pits *inside the mountains*, up to about 4 km in a cell: at row 1219, column 923 stage 5 stands at
    4 395 m, the fade build cut it to 147 m and this build leaves 4 137 m; 1 043 cells are cut over 1 km less. Those pits
    are inland hollows (D13), which the fade build used as destinations. The verifier's frame (hollows, 12345):
    `C:/Users/Vincent/AppData/Local/Temp/claude/7b78a520cee6aac3/00ffe296-8aa1-4e76-b7ec-e81351b1a7b7/scratchpad/v8d_12345_hollows.png`
    (outside the tree). Frame `frames/basin_3200_12345_s5_fade_this.jpg` (rows 900-1311, columns 650-1150; stage 5, the
    fade build, this build) shows the same area. Which of these the `2+` flank's outlets cross is not traced. That flank is judged by eye (Ruling LA (h)), which waits on exactly this lake
    and basin question. 12345 `2-` gains a reading (0.75 on 3) and 31337 `1-` one outlet; both pass.
- **Mutants** (`tools/mutants.py`, each alone, on this tree): 16 of 16 red. They are V1, `K x w²`, the ocean read at its
  floor by the step and by the creep, no hollow routed, the lake read at its floor, the ocean 8-connected, no
  largest-pool fallback, a world map read as a region, plus re-runs of section 12's D1 toe, D1 sea, floor, flood ties,
  K and D unweighted and the fade off D1's ground. Two survived a first run and were fixed in the tests:
  - "a world map read as a region": the world case in `the_ocean_is_the_water_bodies_ocean` had only a side column, so a
    first-row pool was added;
  - section 12's "D unweighted", once the creep read the ocean at the sea: `it_carves_only_inside_the_zones_and_fades_out_beyond`
    killed it through the flank's sea row at -50 m. Column 27 now moves 1.49 m against the mutant's 7.2 m (median cut
    158 m), so the bound went from 5 % of the median to 2.5 % (a judgement, about twice the column's share).

**Tests added:** `a_cell_at_the_sea_level_is_ground` (V1), `a_share_scales_k_and_the_ocean_stands_at_the_sea` (one cell,
worked by hand: 49.41 m, measured 49.476 m with the creep; and the ocean at -1 m and -2 000 m as a neighbour ends the cell
bit for bit the same), `an_inland_hollow_is_crossed_at_its_spill` (a bowl draining into a hollow under the sea: no land
pooled with the hollow after the run, the hollow's cells unchanged) and `the_ocean_is_the_water_bodies_ocean` (the rule
on 8 x 8 maps: a region, the no-edge fallback, a world map, no sea). The two Python-oracle tests now run with the
fixture's sea at its sea row (-50 m, `run_python`), so D2's base level is the identity there, as the Python read it.

**Green on the final tree** (rebased onto origin `2d40d7f6`):

- the 18 `coast_detail` digests identical to `harness/coast_digests_fade_switch_off.txt` (switch off);
- `python -I cartalith-native/tools/par_test.py`: 7 569 passed, 0 failed, 232 ignored, 81 binaries; doctests 1 passed;
- `cargo ndk -t arm64-v8a build --profile android-dev -p cartalith-godot` finishes (the warnings are in other files).

**Reproducing** (as section 12, with this build; the D13 tool):

```
cd cartalith-native/docs/evidence/causal-belts-cb8-rust-2026-12-20/tools
py -3.11 -I coast_lake.py lake <dir> region1600_s483920_c0
py -3.11 -I coast_lake.py coast <dir> region1600_s4242_c0 719 819
CB5_OUT=<out> py -3.11 -I fade.py read <dir with the fade build's c0+nf dumps> region3200_s12345 ...
CARGO_TARGET_DIR=<target> py -3.11 -I mutants.py <worktree>/cartalith-native "D13: no hollow routed" ...
```

## 14. Opus check of D12, D13 and the sea's base level on the CB-9 tree (2026-12-21)

Independent verification of `08f08a23` (D12, the fade), `34d30bde` (D13 and Ruling LA (ag) (1)) and the ruling text
(`a2bda7fb`, `daac40a8`), read on `4ec4cd04`, where CB-9 ships the causal belts with the sheets and the rock on. The
world reads used two local hooks that are not landed (`harness/verifier_hooks_not_landed.diff`): `VCB8_DUMP` writes the
engine's own field before and after `dissect` in `orogen_relief_stage`, and `VCB8_OFF` skips the call; the harness
gained `+nc` (`carve_rivers` off), `+nl` (`streak.skip_light_pass`) and a `.rain.f32` dump. Tools: `tools/vread.py`,
`tools/vshade.py`, `tools/vmut.py`.

- **The code does what the rulings say.** D12 (`fade`: `1 - smoothstep(0, 20 km, d)`, exact feature transform, seam
  padding on a world map) scales `K` and `D` per cell and bounds D1's ground; D13 (`inland`) is `build_water_bodies`'
  ocean rule (4-connected, every edge-touching pool on a region, else the largest; the largest alone on a world map,
  first index on ties), the hollows routed at their spill and never written; D2 and D9 read a fixed receiver or
  neighbour at `max(h, sea)`. Ruling LA (ae) is met by filling for the routing only (a documented judgement).
- **The far field is untouched by CB-8.** In the engine, 0 cells 20 km or more from every zone move on 800 km
  71077345 (`c0` and the shipping `c0+sh+rk`) and 3 200 km 12345 (`c0+sh+rk`); farthest moved 19.89-19.98 km; no cell
  under the sea moves.
- **No seam at the 20 km line, at 3 200 km too** (12.8 cells): the change in cut across it is a p99 of 0.46-0.49 m at
  800 km and 2.27 m at 3 200 km 12345, max 30.5 m at one pair (rows 664-665, column 1065, a trunk leaving the zone;
  3 of 1 398 pairs over 10 m). Frame `frames/verify_seam_3200_12345_shipping_pre_post_cut.jpg` (relief stage before,
  after, cut; blue the 20 km line, red the toe outline), opened: the cut fades out well inside the line, no seam.
- **V1** (`>=` the sea): tested (`a_cell_at_the_sea_level_is_ground`), and its mutant is red.
- **The 13.9 against 11.6 % remainder is the river carve answering the climate**, not CB-8's carving: section 12's
  added bullet has the numbers (with `carve_rivers` off the far field moves 0.0 % / 0.00 %).
- **The 483920 dendritic lake is gone**: lake cells in its box (rows 721-951, columns 558-712) 246 with CB-8 skipped,
  13 under `c0`, 0 under `c0+sh+rk`. A branching lake class along carved channels outside the zones remains at rows
  964-1224, columns 392-591 (3 030 cells with CB-8 skipped, 1 452 with it); it is not CB-8's (frame
  `frames/verify_lake_1600_483920_shipping_cb8off_on.jpg`) and belongs to the lake decisions parked for after the refactor.
- **Mutants, each alone** (`tools/vmut.py`; tests `cartalith-terrain --lib belt` and `cartalith-engine --lib` belt,
  relief, cb8, rock): fade as a hard stop, the far field carved (share 1 wherever a zone exists), the fade dropped from
  D1, the sea-level cut removed in the step and in the creep, D13 off, V1 strict, the creep unweighted (one expression
  for both branches), and the three sheet guards of `08f08a23` (`reach1`, `join_sum`, `world_wrap`): all red. **`K` unweighted in the rock branch survived** (the branch CB-9 ships): fixed by one `K` expression
  for both branches (`rk` is 1 without the rock, and `x * 1.0` is exact), whose mutant is red; the relief-stage field and
  the finished height are byte-identical before and after the fix on 800 km 71077345 `c0` and `c0+sh+rk`.
- **Two seams D1 leaves, listed for the owner** (`OUTSTANDING_WORK.md`; both fixed 2026-12-21, section 15): carving stops at the envelope's toe inside the
  drawn zones (the foreland basin and trench have `E` 0), where the uncut cell stands over its cut neighbour by a median
  66 m (p99 757 m) on 800 km 71077345 and 53 m (p99 1 560 m) on 3 200 km 12345 in the finished shipping world, over
  50 m on 52-57 % of pairs, against 5-71 m lower before CB-8 (frame `frames/verify_toe_800_71077345_shipping_pre_post_cut.jpg`:
  the cut panel ends hard at the red toe line); and the region's edge rows and columns are never cut.
- **Noted, not a defect by the specification:** CB-8 raises a few cells by up to 104-148 m (pits the implicit step and
  the creep fill toward a higher flood receiver).
- **Prose corrected:** the router's docs (its free set holds the hollows), `mrb_belts`' `+ns` (the light pass keeps 4
  iterations) and section 12's remainder.

## 15. The toe and the map's edge fixed (owner "Fix both now", 2026-12-21)

The two seams section 14 listed, fixed in `cartalith_terrain::belt::dissect` as default behaviour, with no switch (Ruling
LA (ar)). CB-8 runs only under `tect.belt_causal` (off in `WorldParams::defaults`), so no JS golden can move.

- **The toe.** D1's gate was `E` over 10 m, so inside the zones the carving stopped dead at the envelope's toe (the
  foreland basin and the trench have `E` 0). Now `E` is read through the share instead. [`fade`] is the product of two
  falls, `1 - smoothstep(0, 20 km, d)`: one from the drawn zones (D12, unchanged) and one from the belt's ground (`E`
  over 10 m). The ground is every cell with a share over 0, at or over the sea. A cell on the belt's ground keeps the
  share it had, since its toe fall is exactly 1. The carving fades over 20 km past the toe as it does past the zone's
  edge. A cell 20 km or more from every zone still has a share of 0. The span reuses `FADE_KM`, a labelled judgement.
- **The edge.** The edge rows and columns stay fixed during the run, because they are the outlets the water leaves the
  map by. Two changes:
  - **The creep.** It reads a rim cell over the sea that has a share as the cell itself, so no flux crosses it (as off
    the map). Read at its uncut height, the rim had held the two or three cells inside it up.
  - **After the run** (`edges`). Each such rim cell takes its inward neighbour's cut: one row or column in, or
    diagonally in at a corner. It ends at its input less that cut, floored at `min(input, floor)`. So the step between
    the rim and its neighbour is the one that stood before CB-8.

  A world map's side columns are not edges. A rim cell with no share is held, during the run and after it. So the
  Python's crops, which held their ring, are still matched bit for bit: the Python-pin tests now run `erode` with a
  share of 0 on the ring.

**Measured** (tool `tools/vtoe.py`; `results/toe_edge_2026-12-21.txt`). The arm is the shipping `c0+sh+rk`. "Before" is
`8e83e7e7`, "after" is this change, and "off" is CB-8 skipped (the verifier's local `VCB8_OFF` hook). The engine's
relief-stage field before and after CB-8 came from the verifier's `VCB8_DUMP` hook (`harness/verifier_hooks_not_landed.diff`,
applied locally and removed again). Toe pairs are 4-neighbour land pairs inside the zones, one cell with `E` over 10 m
and one with `E` at most 10 m. "Step" is the toe side less the `E` side, read in the finished world.

| | 800 km 71077345 before | after | off | 3 200 km 12345 before | after | off |
|---|---|---|---|---|---|---|
| toe step, median | 65.7 m | -0.2 m | -8.5 m | 53.2 m | -1.4 m | -58.7 m |
| toe step, p99 | 757 m | 245 m | 374 m | 1 559 m | 739 m | 41 m |
| toe pairs over 50 m | 56.4 % | 6.3 % | 4.7 % | 51.3 % | 18.2 % | 0.8 % |
| toe side 0-2 km past the toe, moved | 0 % | 99 % | - | 0 % | 99 % | - |
| edge rim over its neighbour, relief stage, p99 (max) | 1 441 m (1 545) | 30.1 m (402) | - | 1 352 m (1 866) | 63.7 m (69) | - |
| the same, finished world, p99 (max) | 1 292 m (1 384) | 33.5 m (727) | - | 1 174 m (1 576) | 182 m (379) | - |
| edge row 1 over row 2, relief stage, p50 / p99 | 70 / 426 m | 12 / 105 m | - | 74 / 761 m | 3 / 668 m | - |
| cells moved 20 km or more from every zone | 0 | 0 | 0 | 0 | 0 | 0 |
| sea cells moved | 0 | 0 | 0 | 0 | 0 | 0 |
| lake cells, finished world | 1 170 | 1 334 | 9 600 | 39 870 | 41 283 | 38 864 |

- **The toe step is now the ground's own relief.** At the relief stage on 800 km, the step across the toe reads |p50|
  3.7 m and p99 103 m. Neighbours on the `E` side within 5 km of the toe read 11.5 m and 142 m. Before the fix, the
  step across the toe read 79.9 m and 846 m. At 3 200 km, where a cell is 1.5625 km, the step across the toe reads 50.5
  m and 924 m, and the `E` side's own neighbours read 103.8 m and 984 m. The 3 200 km finished p99 of 739 m is
  therefore within the carved ground's own step, not a line. The toe side's cut falls with distance on 800 km: medians
  of 107, 62, 44, 15 and 0.7 m at 0-2, 2-5, 5-10, 10-15 and 15-20 km past the toe. At 3 200 km the medians are 203,
  143, 67, 21 and 1.2 m.
- **The rim is gone.** At the relief stage, the edge's step to its neighbour is now its pre-CB-8 step: p99 30.1 m
  against 30.1 m at 800 km, and 63.7 m against 63.7 m at 3 200 km. The finished world's remaining 727 m maximum on
  800 km is one pair, and that world's rim before CB-8 already reached 402 m. The open creep took out the second-row
  ledge: at 800 km, row 1 over row 2 had a median of 58 m with the rim copied alone, and 12 m with the rim open.
- **Lakes (the owner's decision is parked until after the refactor; not optimised here).** Lake cells rise 14 % on 800 km
  (1 170 to 1 334) and 3.5 % on 3 200 km (39 870 to 41 283), both against 9 600 and 38 864 with CB-8 skipped.
- **Cost** (`harness/cost_toe_edge.txt`; harness `generate` alone, three paired runs, quiet machine). On 800 km: median
  13 390 ms (12 985..13 781) before, 13 827 ms (13 726..14 010) after, per-pair ratios 1.00, 1.05 and 1.06. On 3 200 km:
  7 913 ms (7 338..7 936) before, 7 753 ms (7 715..8 565) after, ratios 0.97, 0.98 and 1.17. Within about 5 %. CB-T,
  already over its bar, is not made materially worse. The ground grows by the toe side: 504 925 to 559 589 cells moved on
  800 km.
- **`coast_detail` digests** (arms `k1;f1;c9`, region800, region3200 and world40k, seeds 12345, 4242 and 71077345;
  `harness/coast_digests_toe_edge.txt` against `../volcano-bar-4242-2026-12-21/harness/coast_digests_fixed.txt`, the
  last landed set). **9 of 27 move**: every `c9` line, which is the arm with CB-8 on. The 18 `k1` and `f1` lines hold, and
  every land share holds to four places.
- **`par_test.py`: 7 608 passed, 0 failed, 232 ignored, 81 binaries** (doctests 1 passed).
- **Frames, opened.** Each frame has six panels, before on the left and after on the right. The top row is the relief
  stage hillshade, the middle row is CB-8's cut (white 0, black 500 m or more), and the bottom row is the finished
  world. Red marks the toe inside the zones and blue the 20 km line.
  - `frames/toe_800_71077345_before_after.png`: before, a dark line runs along the red toe and an uncut white strip sits
    beside it. After, the cut runs on across the line and fades out.
  - `frames/toe_3200_12345_before_after.png`: the white uncut lobe past the toe is now graded, darkest at the toe.
  - `frames/edge_800_71077345_corner_x6.png`: the black rim band along the top row is gone in both the relief stage and
    the finished world.
  - `frames/edge_3200_12345_bottom_x6.png`: the white uncut bottom row is gone.
- **Tests** (`belt::dissect`). Four are new or re-cut:
  - `the_carving_fades_out_past_the_toe`: the step at the toe is under half the cut (33.6 m against 135.0 m), and the
    cells 20 km past the toe hold.
  - `the_maps_edge_takes_its_inward_neighbours_cut`: the copy, plus a 3 x 3 worked by hand for the floor, the sea and
    no share.
  - `the_maps_edge_is_open`: a ramp that does not vary east-west erodes the same in every column, rim included. An ocean
    rim reads as ocean inside the map, bit for bit.
  - `it_moves_only_its_ground`: now about the toe's fall.

  The fade test also pins the toe's fall and the product, worked by hand. The four Python pins are unchanged and exact.
  **11 named mutants, each alone, all red** (`harness/mutants_toe_edge.log`, `tools/vtoe_mut.py`). The ocean-rim mutant
  survived until the test gained its check.

## 16. Opus check of the toe and the map's edge (`81b2c2c3`, 2026-12-21)

Independent verification of section 15, read on `d6bcc1c4` (`81b2c2c3` plus a GUI-only commit). Two release harnesses
built from the same tree with the verifier hooks (`harness/verifier_hooks_not_landed.diff`, applied locally and removed),
one with `81b2c2c3^`'s `dissect.rs`; shipping arm `c0+sh+rk`. Tools: `tools/vtoe.py` (the author's), and the verifier's own
`tools/vcheck.py`, `tools/vledge.py`, `tools/vcounter.py`, `tools/vmut2.py`.

**Verdict: verified, land with notes; three test gaps closed (tests only, no behaviour change); one shape finding listed
for the owner.**

- **The code does what section 15 says.** `fade` is the zone fall times the toe fall; on the belt's ground the toe fall is
  `1 - smoothstep(0, 20, 0)`, exactly 1, so the share there is the old one bit for bit (`x * 1.0`). `ground` drops the `E`
  gate only. `edges` runs after the run, copies the inward neighbour's cut (diagonal at a corner, the row only on a world
  map), floors at `min(input, floor)`, skips the sea, a rim with no share and a non-ground neighbour. The creep's `open`
  reads a rim with a share over the sea as the cell itself. The Ruling BK prose matches the code.
- **Section 15's table re-derived, identical.** 800 km 71077345: toe step p50 65.7 -> -0.2 m, p99 757.1 -> 244.7 m, over
  50 m 56.4 -> 6.3 %; relief-stage rim p99 1 441.2 -> 30.1 m (pre-CB-8 30.1); lakes 1 170 -> 1 334. 3 200 km 12345: 53.2 ->
  -1.4 m, 1 558.7 -> 738.7 m; rim 1 352.4 -> 63.7 m (pre 63.7); lakes 39 870 -> 41 283. The pre-CB-8 fields of the two
  builds are byte-identical.
- **Far field and sea: 0 cells moved** (both worlds, both builds; also 0 cells 20 km or more from every `E` over 10 m cell).
- **No step at either 20 km line.** The change in cut across the toe fall's outer line: p99 0.22 m (max 3.0) on 800 km,
  2.72 m (max 15.8) on 3 200 km, against p99 13.1 m and 48.6 m between neighbours 15-20 km out. Across the zones' line:
  0.46 m and 2.27 m (unchanged from section 14).
- **The edge.** The rim's step to its neighbour is its pre-CB-8 step exactly; the share of rim cells lower than their
  neighbour (the water leaves the map) is 62.6 % against 62.9 % before CB-8 (800 km) and 49.1 % against 49.1 % (3 200 km),
  against 2.1 % and 26.7 % before the fix. River cells on the map's edge in the finished world 99 -> 120 and 22 -> 31; the
  discharge leaving over land edges rises 15 % and 47 %. No outlet stops draining. **No two-row ledge:** row 1 over row 2
  reads p50 11.9 m, p99 110 m on 800 km, as rows 2-3 (10.4 m, 171 m) and 3-4 (7.5 m, 146 m) do; on 3 200 km 3.5 m and 672 m
  against 491-1 544 m further in. **Noted, not a defect:** the strip that now drains off the map is cut less than before the
  fix (top-right corner of 800 km, rows 2-12 and the last 40 columns: about 100-170 m less, e.g. row 3 588 -> 486 m), because
  the rim is the run's fixed outlet at its uncut height. That is the boundary condition the fix chose (section 15), and
  what `edge_800_71077345_corner_x6.png`'s grey cut panel shows.
- **A world map** (world40k 31337, 17 seam rows moved; 12345 has no belt at the seam): the side columns are carved as any
  column (the cut's change across the seam, p50, 0.015 field units against 0.018 between columns 0 and 1 after the fix; 0.016 against 0.022 before it); the
  polar rim's step is its pre-CB-8 one (p99 1 164 m against 1 164 m); far field and sea 0.
- **Raised cells** (the noted D5/D10 lift, section 14): 6 172 -> 6 524 cells raised over 1 m on 800 km, 363 -> 393 on 3 200
  km; the new ones are toe-side cells (399 and 85, max 94 m and 38 m); the largest raise is unchanged (103.5 m, 107.9 m).
- **Finding for the owner: a counter-slope at the mountain foot.** The toe side's cut falls from a median 107 m at 0-2 km
  to 0.7 m at 15-20 km past the toe, faster than the foreland falls away from the belt, so a band past the toe now tilts
  back toward the mountains. Slope along the distance from the toe (`tools/vcounter.py`), share of toe-side cells that
  rise away from the belt:

  | band past the toe | 800 km pre-CB-8 | 800 km after | 3 200 km pre-CB-8 | 3 200 km after |
  |---|---|---|---|---|
  | 0-2 km | 11.1 % (3.7 % over 10 m/km) | 53.6 % (40.1 %) | 2.9 % (1.5 %) | 32.1 % (22.7 %) |
  | 2-5 km | 13.5 % | 27.7 % | 7.1 % | 21.7 % |
  | 5-10 km | 31.0 % | 39.8 % | 21.7 % | 38.2 % |

  The frame shows it as a light band beside the toe in the hillshade. On 3 200 km the lakes within 20 km past the toe rise
  from 2 293 to 3 004 cells, half that world's lake increase; on 800 km they do not (27 -> 28). Real forelands slope away
  from the range at the front (fans), with an axial river further out, so this reads as a moat at the foot. Not a small
  fix: it is the shape of the toe fall (a falling `K` over a flat basin), the owner's to weigh with the parked lake
  decisions.
- **Mutants.** Section 15's 11 were not re-run (their log is `harness/mutants_toe_edge.log`). Nine of the verifier's own,
  each alone (`tools/vmut2.py`, `harness/verifier_mutants_toe_edge.log`): the product as a `min`, the sea rim carved, the
  rows' inward step dropped, the rim's cut not returned, and the fall's span doubled were red. **Three survived**, and
  each is now covered:
  - the open rim's row clause dropped (`j / gw == 0 ||`). The east-west ramp tests the side columns only; the test now also
    runs the ramp turned a quarter.
  - D1's ground cut off at a share of 0.3 (a step inside the fall). The toe test now asserts that every inner cell of
    columns 16-27 moves.
  - an edge floored at the floor and not at `min(input, floor)`, which raises a rim between the sea and the floor. The 3 x 3
    case now has an edge at 5 that must stay at 5.

  All three are red against the new tests. A fourth (`open` reading `max(sea, min(h_j, h_i))`) is near-equivalent on these
  fixtures.
- **Frames, opened:** the four of section 15, and `frames/verify_toe_edge_800_71077345_east.png` (rows 790-960, columns
  1848-2047, the map's east edge) with `frames/verify_toe_800_east_x5.png` (its toe, closer). Before, the toe is a sharp
  bright escarpment line and the cut ends dead at it; after, the cut grades out over about 10 km and the escarpment is
  gone, with the light counter-slope band described above. The east edge looks no different from the interior.
- **JS goldens:** `81b2c2c3` touches no golden and CB-8 runs only under `tect.belt_causal`. **`par_test.py`** on the final
  tree with the test additions: 7 608 passed, 0 failed, 232 ignored, 81 binaries (doctests 1 passed).

## 17. The foreland keeps sloping away: the moat at the mountain foot fixed (owner "Fix it, then build", 2026-12-21)

The finding of section 16: past the toe the cut fell outward faster than the foreland falls away from the range, so the
ground 0-2 km out tilted back toward the mountains. Fixed as default behaviour, no switch (Ruling LA (ar)); CB-8 runs only
under `tect.belt_causal`, so no JS golden moves.

- **The change** (`belt::dissect::slope_away`, called in `erode` after D10's floor and before `edges`). After the run each
  ground cell past the toe (`d` its distance from the belt's ground, `E` over 10 m, over 0 and under 20 km), innermost
  first, is cut at least `cut_k - max(0, s_k - s)` for each inward 8-neighbour `k`: the inward neighbour's cut, less any
  drop the ground already had from it. Where the foreland falls away as fast as the cut does, nothing changes; where it
  does not, the carving is carried on outward. A cell ends no higher than the neighbour inside it unless it stood higher
  before, and then it keeps exactly the rise it had. The carried part is capped at `LET_DOWN_M_PER_KM` (30 m/km) times the
  distance left to 20 km, so it reaches 0 at the line with no step; never under `min(input, floor)`. `DissectInputs` takes
  `m_per_unit` (the engine's `mpu`) for the cap's metres. `fall` now reads its distance from `km_to`.
- **Measured** on the shipping `c0+sh+rk` arm, base `e871ba69` against the fix, the same harness and hooks as section 16
  (`results/moat_2026-12-21.txt`; `tools/vslope.py`, `tools/vtoe.py`, `tools/vnstep.py`). Share of toe-side cells rising away
  from the belt:

  | band past the toe | 800 km pre-CB-8 | 800 km base | 800 km fix | 3 200 km pre-CB-8 | 3 200 km base | 3 200 km fix |
  |---|---|---|---|---|---|---|
  | 0-2 km | 11.1 % | 53.6 % | **8.8 %** | 2.9 % | 32.1 % | **8.9 %** |
  | 2-5 km | 13.5 % | 27.7 % | **14.9 %** | 7.1 % | 21.7 % | **10.2 %** |
  | 5-10 km | 31.0 % | 39.8 % | **34.0 %** | 21.7 % | 38.2 % | **23.9 %** |
  | 10-20 km | 45.0 % | 52.8 % | **64.9 %** | 37.3 % | 50.8 % | **51.6 %** |

  The 10-20 km band rises more on 800 km: that is the let-down, the carried cut returning to 0 by the 20 km line at up to
  30 m/km (cells rising over 10 m/km there 13.5 % to 32.3 %). The moat is gone at the foot; the rise sits at the far edge
  of the fall, away from the range.
- **Toe step** (finished world, pairs with the `E` side moved): 800 km p50 -0.2 to -9.2 m, over 50 m 6.3 to 3.6 %; 3 200 km
  -1.4 to -19.1 m, 18.2 to 8.4 %. The escarpment stays fixed and the share over 50 m falls on both. The median is now
  negative: the toe side stands lower than the belt's foot, as before CB-8 (relief stage -4.5 m and -61.3 m).
- **0 far-field and 0 sea cells moved** on both worlds. **The edge** is unchanged: the relief-stage rim p99 30.1 m and 63.7 m
  (pre-CB-8 30.1 m and 63.7 m).
- **The 20 km line:** the change in cut across it is p99 10.2 m (max 11.1) on 800 km and 37.5 m (max 37.5) on 3 200 km,
  against 0.22 m and 2.72 m before. That is the cap's last step, which is at most 30 m/km times a cell (11.7 m and 46.9 m).
  It is about the p90 of the ground's own neighbour steps 15-20 km past the toe (10.7 m and 46.4 m; p99 64.3 m and 169.8 m).
- **Lakes** (finished world, cells): 800 km 1 334 to 1 596 (toe band 28 to 28; the belt side 1 143 to 1 405); 3 200 km 41 283
  to 38 933 (toe band 3 004 to 2 502, against 2 293 with CB-8 skipped; the belt side 8 086 to 7 642; beyond 20 km 30 193 to
  28 789, the late stages answering). The 800 km belt-side rise is the late stages' response, not a cell `slope_away` moves
  (it touches no cell with `E` over 10 m). The lake decisions stay parked until after the refactor.
- **Tried and dropped** (2026-12-21, same harness):
  - Raising each toe cell to its outward neighbours left the moat's inner wall (the belt's carved foot) and brought the
    toe's step back (over 50 m 32.5 % on 800 km).
  - Lowering outward scaled by the toe's fall left 43-57 % rising on 800 km.
  - Carrying the cut with no cap left a step of up to 1 450 m at the 20 km line on 3 200 km.
  - A linear let-down left 50 % rising 0-2 km on 800 km.
  - 4-neighbours alone left 25 % rising.
  - Carrying only where the input fell inward-to-outward left blocky terraces where that test flipped (frames).
  - 10 and 15 m/km cleared less of the moat (15 m/km: 22.1 % and 19.3 % at 0-2 km).
- **Cost** (`harness/cost_moat.txt`; harness `generate`, three paired runs): 800 km median 13 329 ms before and 13 348 ms
  after; 3 200 km 7 356 ms and 7 400 ms (+0.2 % and +0.6 %).
- **`coast_detail` digests** (`harness/coast_digests_moat.txt` against `harness/coast_digests_toe_edge.txt`): **9 of 27
  move**, every `c9` line (CB-8 on); the 18 `k1` and `f1` lines hold. Every land share holds to four places except
  region800 4242 `c9`, 0.3012 to 0.3011.
- **Tests** (`dissect/tests.rs`):
  - `the_foreland_keeps_sloping_away` is new. It is a hand-worked strip with the let-down, the floor and a real
    counter-slope, the same strip in units of 2 m, and a 3 x 3 whose only cut inward neighbour is a diagonal.
  - `the_carving_fades_out_past_the_toe` adds a moat check out to column 22. Without the pass, 55 pairs rose by up to
    25.2 m.
  - **Six named mutants**, every one red, with section 15's 11 re-run and red (`harness/mutants_moat.log`, 17 of 17):
    - `slope_away` not called;
    - the cap dropped;
    - the floor dropped;
    - the counter-slope's clamp dropped;
    - 4-neighbours only;
    - the cap in field units.
- **Frames, opened.** Six panels each, as section 15's: the relief stage, the cut and the finished world, before | after.
  Red is the toe.
  - `frames/moat_region800_s71077345.png` (rows 503-663, columns 1247-1447). Before, the cut stops in white just past the
    red toe, and in the finished world a channel runs along the foot beside it. After, the cut grades outward in grey and fades to
    white toward the coast. The channels in the finished world now run out across the foreland. Where two carried cuts
    meet, a faint straight seam shows in the relief hillshade (top right, a diagonal). The variant that carried the cut
    only where the input fell drew blocky terraces there instead, and was dropped.
  - `frames/moat_region3200_s12345.png` (rows 1198-1258, columns 867-947). The foreland beside the toe takes a grey
    gradient instead of a white cut-off. The finished world looks almost the same at this scale.
- **`par_test.py`** (after the rebase onto `680d50f6`): 7 609 passed, 0 failed, 232 ignored, 81 binaries (doctests 1 passed).

## 18. Opus check of the moat fix (`ae0bfd11`, `952bcade`, 2026-12-21)

Independent verification of section 17, read on `952bcade`. One release harness built from that tree with section 16's
hooks (`harness/verifier_hooks_not_landed.diff`) and a local toggle that skips `slope_away` when `VMOAT_OFF` is set (not
landed), so base and fix are the same binary; shipping arm `c0+sh+rk`. Tools: `tools/vmoat18.py`, `tools/vcliff18.py`,
`tools/vframe18.py`, `tools/vwhole18.py`, `tools/vmut18.py`; output `results/verify_moat_2026-12-21.txt`.

**Verdict: the code does what section 17 says, its numbers reproduce, the pass is deterministic; three test gaps closed
(tests only). Not ready for a release build as it stands: where two carried cuts meet, the pass draws straight,
grid-aligned escarpments (up to 347 m between two neighbours on 800 km), and the finished world keeps them. This is not
a small fix.** The owner's call is one of three: build with it, revert `ae0bfd11` (the moat at the foot comes back), or a
design round first.

- **The counter-slope, re-read by another method.** `vslope.py` projects `np.gradient` onto the gradient of the distance
  from the toe. `vmoat18.py` takes each cell's direction from its nearest belt cell (the EDT's own index) and samples the
  height bilinearly one cell ahead and one cell behind along it. Share of toe-side cells rising away from the belt (over
  10 m/km in brackets):

  | band past the toe | 800 km pre-CB-8 | 800 km base | 800 km fix | 3 200 km pre-CB-8 | 3 200 km base | 3 200 km fix |
  |---|---|---|---|---|---|---|
  | 0-2 km | 13.8 % (4.4) | 54.1 % (39.3) | **11.3 % (2.6)** | 4.7 % (1.7) | 34.8 % (25.2) | **13.8 % (9.6)** |
  | 2-5 km | 13.5 % (3.2) | 28.0 % (15.3) | **16.8 % (3.6)** | 6.7 % (1.7) | 23.0 % (9.8) | **9.4 % (2.9)** |
  | 5-10 km | 30.9 % (5.2) | 40.1 % (11.5) | **35.2 % (7.1)** | 21.6 % (3.7) | 38.4 % (12.0) | **23.4 % (5.2)** |
  | 10-15 km | 42.5 % (7.7) | 53.5 % (13.7) | **55.1 % (17.5)** | 31.5 % (8.2) | 49.2 % (19.7) | **41.0 % (16.1)** |
  | 15-20 km | 47.2 % (11.5) | 52.2 % (13.4) | **76.7 % (47.4)** | 44.2 % (19.4) | 54.0 % (25.1) | **67.1 % (41.9)** |

  Section 17's claim holds by this read too: the moat at the foot is gone (0-2 km back near pre-CB-8).
- **Section 17's other numbers re-derived, identical:** toe step (finished, E side moved) p50 -0.2 to -9.2 m and over 50 m
  6.3 to 3.6 % on 800 km, -1.4 to -19.1 m and 18.2 to 8.4 % on 3 200 km; the change in cut across the 20 km line p99 10.21 m
  (max 11.14) and 37.50 m (max 37.50); the toe-side cut by band (800 km 10-15 km p50 14.9 to 97.4 m, 15-20 km 0.7 to 35.6
  m); lakes 1 334 to 1 596 (toe band 28 to 28) and 41 283 to 38 933 (3 004 to 2 502).
- **Where the fix moves cells:** 48 219 cells on 800 km, 9 218 on 3 200 km; 0 with `E` over 10 m, 0 under the sea, 0 at
  20 km or more past the toe, 0 20 km or more from every zone; the farthest at 20.00 and 19.89 km. **No cell is raised**
  (fix over base: 0). The extra cut is p50 67 m, p99 351 m, max 444 m on 800 km (p50 55 m, max 382 m on 3 200 km). The rim's
  step to its inward neighbour is unchanged (p99 30.1 m and 63.7 m); 121 and 7 rim cells change because `edges` copies
  their neighbour's new cut.
- **Determinism:** the fix run with `RAYON_NUM_THREADS=1` against the default pool: all 24 dumped files per world
  byte-identical (the relief stage before and after CB-8, the finished height, flow, water, rivers, rock). By
  construction too: cells sorted by distance, then index; each reads only strictly nearer cells, which are already final.
- **Cost** (`harness/cost_verify_moat.txt`, three paired runs, harness `generate`): 800 km 13 528 ms (13 500..13 559)
  base, 13 596 ms (13 562..13 627) fix, +0.5 %; 3 200 km 7 536 ms (7 501..7 557) and 7 552 ms (7 552..7 556), +0.2 %.
- **Side effect 1, the rise moved outward: confirmed. It is a shape question and not visible as a line.** It sits at
  15-20 km: there 47.4 % of 800 km's toe-side cells rise away from the belt at over 10 m/km (13.4 % base, 11.5 % before
  CB-8), and 41.9 % on 3 200 km (25.1 %, 19.4 %). The foreland is cut about 100 m deeper out to 15 km and climbs back at up
  to 30 m/km to meet the uncut ground, so the moat's outer wall now stands 15-20 km out, facing the range. The step at
  the line itself (p99 10.2 m and 37.5 m) is inside the ground's own neighbour steps there (p90 9.5 m and 54.9 m), and the
  crops show no line at 20 km (`frames/v18_800_line_crop.png`, `frames/v18_3200_a.png`). A smoother taper would only
  soften that already invisible kink, so it was not built.
- **Side effect 2, the seam, is a visible artifact and not faint.** The pass takes the max over the inward 8-neighbours,
  so a deep cut at the toe (a gorge mouth) spreads sideways in a 45-degree cone. Where the cone meets cells it cannot
  reach (the deeply cut neighbour is no nearer the belt than they are), the carried cut stops at a straight,
  grid-aligned step as deep as the difference. Toe-side neighbour pairs whose extra cut changes by over 100 m: 471 on 800
  km (181 over 200 m, max 347 m) and 855 on 3 200 km (90 over 200 m, max 291 m). Relief-stage pairs stepping over 100 m go
  from 851 to 1 224 on 800 km, and finished-world pairs from 5 083 to 5 457. On 3 200 km the count falls (2 060 to 1 856),
  because the pass also removes the moat's wall, and 1.56 km cells have larger steps of their own. Frames, opened:
  - `frames/v18_800_ne_block.png` (rows 200-300, columns 1840-2000, a toe-side lobe between two arms of the belt). A block
    is cut 300 m or more, with a straight horizontal wall about 27 km long and a straight diagonal one about 40 km long.
    The finished world keeps both as bright and dark lines, and its rivers run differently there.
  - `frames/v18_800_seam_x5.png` (section 17's seam, closer). The relief stage shows a straight 45-degree line and a
    vertical one. In the finished world the main river and its tributaries now run straight and parallel at 45 degrees
    across the whole crop, about 50 km, where before they wandered (`frames/v18_800_seam_rivers.png`: the finished river
    mask, base left, fix right, the same rows 560-660 and columns 1320-1440).
  - `frames/v18_800_seam_crop.png` and `frames/v18_800_line_crop.png` show more of these seams, among them a horizontal
    one. `frames/v18_800_whole_extra_cut.png` is the whole map's extra cut.
  - On 3 200 km (`frames/v18_3200_a.png`) the band is about 13 cells wide and no seam reads at this scale.
- **Tried, not landed:** a weighted mean over the inward neighbours (weights `d_j - d_k`) in place of the max. The cones
  go, but the moat comes back: 0-2 km rising 43.8 % on 800 km and 29.4 % on 3 200 km (results file). The max is what
  clears the moat, so the seam is the price of this design. Ways out, each to be measured with this section's reads:
  - a lateral limit on how fast the carried cut may change between toe-side neighbours. This gives part of the moat back
    where it binds.
  - carrying the cut down the drainage instead of along the distance from the toe.
- **Tests and mutants** (`harness/verifier_mutants_moat.log`). Nine of the verifier's own mutants, each run alone. Five
  were red. Four survived:
  - the inward filter as `d[k] <= d[j]` (sideways carry along the toe);
  - the sort dropped (index order);
  - `free[i] &&` dropped (carry through cells that are not ground);
  - the floor as `.max(inp.floor)`.

  The new test `the_carried_cut_runs_outward_only` covers the first three, and each is now red. It mirrors the strip (the
  toe facing the other way), uses a 2 x 5 toe along a column, and puts a cell that is not ground in the strip, under the
  sea and over it. The fourth mutant is equivalent: after D10 every ground cell stands at or over `min(s, floor)`, and a
  neighbour that is not ground has a cut of 0 or less, so the need is 0 wherever `s` is under the floor.
- **Prose:** `slope_away`'s doc comment called the seam "a faint straight seam". It now states the measured defect.
  `ae0bfd11` had dropped the heading of section 15's `STATUS.md` entry ("CB-8's toe and the map's edge"), which the done
  log cites; the heading is restored.
- **JS goldens:** neither commit touches a golden. `slope_away` is called only from `erode` (CB-8, under
  `tect.belt_causal`).
- **`par_test.py`** on the final tree: 7 610 passed, 0 failed, 232 ignored, 81 binaries (doctests 1 passed).

## 19. Reverted (2026-12-21)

Owner, after section 18: *"Revert it, build"* (Ruling LA (at)). `slope_away` and its tests are removed; `dissect.rs`, `dissect/tests.rs`, the engine call and `mrb_belts.rs` are byte-identical to `680d50f6` (the verified toe and edge fix, sections 15-16). Sections 17-18 stay as the record of what was tried. The redesign is `POST_REFACTOR_DECISIONS.md` item 5.
