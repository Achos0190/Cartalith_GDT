# `land_color`'s noise: a larger corner memo, no pixel moved (2026-12-20)

Row: `OUTSTANDING_WORK.md` "Zoom fill speed on glass", the next cost named in
`../zoom-fill-speed-2026-12-19/README.md`: `land_color`'s per-pixel value noise in
`render_biome_tile_rgba_water` (`render.rs`). Harness: `crates/cartalith-godot/src/lod_tile_bench.rs` (the same 144
tiles, two worlds, x4/x16/x64, plain and conformed, `RAYON_NUM_THREADS=1`). Base: `76208600`.

## Profile (`memo_hit_rates.txt`, `memo_hit_rates_per_seed.txt`)

Temporary counters in `cartalith_noise::corners` (removed before the A/B; `tools/instr.py` and `tools/instr2.py` are
the patches, the counter later moved from a thread-local to a global mutex because the tiles run on a rayon worker,
not the test thread) counted every lookup per seed (one seed is one lookup site: a noise call and octave) and
simulated other memo sizes alongside the shipped one:

- A tile asks for about 1.2-3.2 M lookups (about 27 per tile pixel) at some 50 distinct sites. In the vibrant look
  `land_color` alone has six grain lookups (seeds 11, 23, 31, 33, 45, 47), the texture term's three 6-octave fbm
  (71/73/77 + 131k), the ridged relief's five octaves (53 + 131k), the stipple's four and the canopy's two per octave
  (301..); the terrain's own fbm (seeds 810621 + 131k and 818016 + 131k) is the rest.
- **The 64-slot memo from `908d93cd` hit 43-59 % of lookups** (per configuration). Simulated: 256 slots 62-90 %,
  1 024 slots 69-97 %, 2 048 not counted. A per-site one-entry cache ("same cell as this site's last lookup") would
  hit 68-96 %, so the lookups' own reuse is the ceiling and 1 024 slots is at it. With 50 sites in 64 slots most
  sites shared a slot with another and evicted each other every pixel; the misses were collisions, not new cells.

## Candidates looked at and not taken

- **Sharing an octave between the texture term's three fbm**: none can be shared. Their seeds are 71, 73 and 77 plus
  131 per octave, so no two octaves have the same seed (they differ by 2, 4 or 6 modulo 131).
- **Noise per lattice cell instead of per pixel**: the bilinear blend and its smoothstep weights depend on each
  pixel's own fraction, so only the corner hashes are per cell, and those are what the memo already reuses. Anything
  more moves bytes.
- **Per-tile constants in `land_color`**: what is constant per tile there (`grain_lattice_km`'s smoothstep, the warp
  period) is a few flops per pixel against about 27 noise lookups; not worth a signature change. The kilometre zoom
  detail's per-tile constants were hoisted on 2026-12-19.
- **A cheaper `floor`** (the x86-64 baseline has no `roundsd`): measured in a scratch microbench, no difference
  inside `vnoise`; not taken. The phone (aarch64) has a single-instruction floor anyway.

## The change (`crates/cartalith-noise/src/lib.rs`)

`CORNER_BITS = 10`: the memo has 1 024 slots (48 KiB) instead of 64, indexed by the top 10 bits of the same mix. The
table is now built on the heap on a thread's first lookup, so the many Godot threads that never draw noise carry
none of it (the 64-slot table was a const thread-local, on every thread). A hit still returns the very bits a miss
computes, so no noise value changes anywhere: every `vnoise`/`fbm`/`ridged` caller, generation included, gets it.

Slot count chosen by a sweep (`slot_sweep_summary.txt`, `slot_sweep_runs.txt`): one build with the bit count read
from an environment variable (a temporary `RefCell<Vec>` memo), four processes (64, 256, 1 024, 2 048 slots) started
together each round, 3 rounds: per-configuration time over 64 slots, median of 36 ratios, **256: 0.935
(0.788..1.226), 1 024: 0.905 (0.747..1.192), 2 048: 0.885 (0.531..1.185)**. 2 048 buys about 2 % more for twice the
memory per thread; 1 024 was kept.

Test `memo_holds_a_deep_tile_working_set` (fifty interleaved sites walking slowly, as a deep tile's pixels do): the
hit rate is deterministic, 0.885 at 1 024 slots, pinned at `>= 0.85`. Mutants, each applied by
`mutant.py`-style exact-literal replacement and run in isolation: `CORNER_BITS = 6` -> 0.507, red;
`CORNER_BITS = 8` -> 0.750, red. The memo's `live` guard is pinned by
`vnoise_memo_empty_slot_is_not_cell_zero_at_seed_zero` (another lane, `4337aeb4`), which still holds at 10 bits
(`corner_slot(0, 0, 0)` is still 0).

## Identity

- **Tiles:** `digests_before.txt` (`76208600`) and `digests_after.txt` (this change), 144 FNV-1a tile digests each:
  md5 `cd84b22b7915ce6539cc8e83bdb31ea3` both, equal to the committed 2026-12-19 list with CRs stripped. Every run
  of every build in this folder (the sweep's 12, the A/B's 10) printed digest of digests `bb48a72cde97ceea`.
- **Whole world:** `device_stage_bench` (`SNAP_REPS=1`, CPU) on seeds 12345, 483920 and 810621, before and after:
  terrain and civilisation digests identical on all three (`device_stage_digests.txt`).
- `frames/`: one plain tile per world and zoom from the after build, opened (snowy high relief at the view centre,
  as on 2026-12-19).

- **Suite:** `python -I cartalith-native/tools/par_test.py` on the rebased tree (onto `35f71885`): OK, 7 487 passed,
  0 failed, 231 ignored, 81 binaries, doctests 1 passed.

## Speed (`ab_summary.txt`, `ab_runs.txt`)

**The PC was shared with other lanes throughout** (rustc, Godot, Python, other test binaries), so single runs swing
by up to 2x and only paired runs are read. `before.exe` (`76208600`) and `after.exe` started together each round,
5 rounds, 12 tiles x 5 reps per configuration: **per-configuration time after/before, all 60 paired ratios: median
0.881 (min 0.596, max 1.275)**; per configuration the medians are 0.755 to 0.929, every one under 1. So about an
eighth less CPU per deep-zoom tile on top of 2026-12-19's fifth. Whole-world generation in `device_stage_bench`:
terrain 7.1-7.8 s after against 7.1-8.8 s before, single unpaired runs, no visible change inside the noise.

## Not done

- **No glass number.** The 6T and the Pad were not used (this lane's limit). The aarch64 build of the changed crate
  passes (`cargo ndk -t arm64-v8a build --release -p cartalith-noise`); the phone's L1 is 64 KiB on its big cores, so
  the 48 KiB table should sit in L1-L2 there too, unmeasured.
- What is left in `land_color` is the per-pixel blend itself (about 27 bilinear lookups per pixel); making that
  cheaper would change bytes.
