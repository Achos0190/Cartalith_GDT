# Zoom fill speed: cheaper deep-zoom tile synthesis, no pixel moved (2026-12-19)

Row: `OUTSTANDING_WORK.md` "Zoom fill speed on glass". The fill is synthesis-bound (STATUS, 2026-12-15), so the
number that matters is one tile's synthesis time on one thread.

## Harness

`crates/cartalith-godot/src/lod_tile_bench.rs` (`#[ignore]`d). Two worlds generated as the app does
(`params::defaults()`, CPU, seed 810621): `world40k` (40 075 km, 2048x1024, wrapped) and `region800` (800 km,
2048x1311). An `LodSnapshot` with lithology and volcanoes, look Natural Vibrant at Quality (the session's boot look),
no rivers, no valley-shade field, no pack (those need `WorldGen`). A 4x3 block of tiles around the highest land cell at
the pyramid levels of x4, x16 and x64 on the 1600 px desktop fit (z5, z7, z9), plain (`conform 0`) and conformed on all
sides (`0xFF`): 144 tiles, each through `LodSnapshot::render_tile_conformed`. `RAYON_NUM_THREADS=1`, so a tile's time
is its whole CPU cost.

## Where the time went (`profile_split*.txt`; temporary timers, removed before the A/B)

Per tile, before the change (ms, one thread; the machine was shared with other lanes):

| Phase | world40k x64 | region800 x16 |
|---|---|---|
| colouriser main loop (`render_biome_tile_rgba_water`'s per-pixel loop) | 42.5 | 43.6 |
| kilometre zoom detail (`add_zoom_detail_km_padded`) | 14.9 | 9.7 |
| refine (`amplify_region_padded`, 6-octave fbm per texel) | 4.1 | 5.1 |
| volcano furrows (only near an edifice) | 1.2 | 11.0 |
| conform heights (conformed tiles only) | 7.5 | 5.3 |
| `tile_amplify_opts` (`field_top` over the whole grid) | 0.9 | 1.1 |
| everything else (prologue, crest, coast, conform colour) | < 2 | < 2 |

Inside the main loop `land_color` is about two thirds (`profile_split_landcolor.txt`, cycle counts): its
grain-and-weights block and its ramp/texture/stipple block lead, and both are value-noise lookups (`vnoise`; the
texture term alone is three 6-octave `fbm`s per pixel). The zoom-detail term recomputed per texel what is constant per
tile (each octave's `log2` fades, `sin_cos` rotation and `powf` weight).

## What changed (output-preserving only)

1. **`cartalith_terrain::amplify::KmOctavePlan`**: `km_zoom_detail_sum` split into a per-level plan (built once per
   tile in `add_zoom_detail_km_padded`) and a per-texel sum that runs the same operations in the same order.
   `km_zoom_detail_sum` is `new(..).sum(..)`, so the point query and the tile still share one body. Test
   `km_octave_plan_is_the_per_texel_sum_bit_for_bit` (against a verbatim copy of the old loop).
2. **`cartalith_noise::vnoise` corner memo**: the four corner hashes of a lattice cell kept in a 64-slot per-thread
   table keyed on `(xi, yi, s)`. A deep tile asks for the same cell many pixels running; a hit returns the very bits a
   miss computes. Test `vnoise_memo_returns_the_unmemoised_bits`; mutant "key on `(xi, yi)` only" turns it red
   (checked). This is shared code: every `vnoise`/`fbm`/`ridged` caller gets it, generation included, with no output
   change (the goldens and the full suite pass).

## Identity

`digests_before.txt` (HEAD `18c269b8`) and `digests_final.txt` (this change): FNV-1a of each of the 144 tiles' RGBA
bytes, md5 of both lists `cd84b22b7915ce6539cc8e83bdb31ea3`, identical. Every A/B run of both binaries printed the same
digest of digests `bb48a72cde97ceea` (7 + 6 runs). `frames/`: one plain tile per world and zoom from the final build,
opened (high snowy relief at the view centre, as expected).

## Speed (`pair_summary.txt`, `ab_summary.txt`)

The PC was shared with other lanes throughout (rustc, Godot and Python running), so single runs swing by 2x. The
fairer reading is `pair_summary.txt`: `before.exe` and `after.exe` started together each round so both saw the same
load, 3 rounds, 12 tiles x 5 reps each. **Per-tile time after/before, all 36 paired ratios: median 0.81 (min 0.42,
max 1.67)**; per configuration the medians are 0.44 to 0.97. So about a fifth less CPU per tile, with a wide spread
this machine could not narrow. The interleaved (not paired) runs, `ab_summary.txt`, give a median ratio of 0.96
(0.50..1.08) and are dominated by the load swings. Generation time showed no visible regression from the memo inside
the same noise (`generated in` lines).

## Not done

- **No glass number.** No device was connected; the 6T's 14.8 s fit is not re-measured. The aarch64 build of the
  changed crates passes (`cargo ndk -t arm64-v8a build --release -p cartalith-noise -p cartalith-terrain`).
- The rest of `land_color`'s per-pixel noise is the next cost; making it cheaper beyond the memo would mean computing
  noise per lattice cell rather than per pixel, which is a larger change to `render.rs`.
