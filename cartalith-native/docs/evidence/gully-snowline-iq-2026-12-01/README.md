# Ruling IQ items 1 and 2 (2026-12-01): the glacial snowline in metres, and irregular gullies

Evidence only. This file claims no status: `cartalith-native/docs/STATUS.md` holds progress.

**What was built.** Two §7p generation switches, hidden (`params::NOT_OFFERED`), on in `params::defaults`, off in
`WorldParams::defaults` and off when a save lacks the key. JS goldens do not move.

1. **`passes.glacial_ela`** (Ruling IQ item 1). The glacial pass forms ice above the real-world glacier
   equilibrium-line altitude (ELA) for each grid row's latitude, in metres, taken into field units at the world's
   own `peak_m` (`cartalith_engine::glacial_ela_rows`, through `cartalith_erosion::glacial_kernel_rows`). Before, it
   used `passes.glacial_snowline` 0.65 of the above-sea range, which rose with the peak: 5 413 m on the owner's
   8 327 m world. The kernel's `T < 0` gate is unchanged. The curve is `cartalith_erosion::ELA_BY_LATITUDE`:

   | abs. latitude | ELA | evidence |
   |---|---|---|
   | 0° | 4 500 m | cited, secondary: Wikipedia, *Snow line* ("at or near the equator ... approximately 4 500 metres") |
   | 20° | 5 000 m | trend cited (Ohmura, Kasser & Funk 1992, *J. Glaciology* 38(130): the ELA rises from the equator toward 25°, as quoted in a 2026-12-01 search; the paper was not opened); value a labelled judgement |
   | 30° | 4 500 m | labelled judgement: the start of the steep fall the same source reports at 30-40° |
   | 46° | 2 900 m | cited, secondary: Wikipedia, *Snow line* ("just below 3 000 m in the Alps") |
   | 60° | 1 500 m | recalled, labelled (Norway's and Alaska's coastal ELAs, about 1-2 km) |
   | 72° and poleward | 0 m | the snowline reaches the sea at the ice caps (Wikipedia, cited); the latitude is recalled |

   Linear between points. It is a global mean: a real ELA also depends on precipitation (a wet coast's is far below
   a dry interior's at the same latitude).

2. **`tect.orogen_gully_irregular`** (Ruling IQ item 2). Only where `MIN_LATTICE_CELLS` (6) clamps the first gully
   lattice (on 2 048 cells: any world wider than about 6 800 km, so the 40 075 km planet; never an 800 km world from
   256 cells up). Each gully point is jittered over its whole lattice cell, turned up to 0.15 turns off the slope,
   given a strength of `1 - 0.8 .. 1` and a stripe spacing of `1 ± 0.4` (`GULLY_IRREGULAR`), and each 3 x 3 block of
   points (about 350 km, a belt's width) one more spacing factor of `1 ± 0.45` (`GULLY_PATCH`). All from the seed.
   Off, and wherever the clamp does not bind, every statement is the old one (asserted byte for byte).

## How it was measured

`crates/cartalith-godot/tests/render_it/iq_snowline_gully.rs`, an ignored test that asserts nothing. It generates the owner's
world (seed 810621, 2 048 x 1 024, 40 075 km, 36 plates as New World's Classic count writes) and an 800 km region at
the same seed (2 048 x 1 311, 14 plates) with `params::defaults()` on the CPU path, in four arms: `app` (both on),
`ela_off`, `gully_off` and `both_off` (the app before the ruling). Run:

`IQ_OUT=<dir> cargo test --release -p cartalith-godot --test render_it iq_snowline_gully:: -- --ignored --nocapture`

- **Glaciated share**: the glacial kernel's own gate (`h >= snowline` and `T < 0`) on the final field, with the
  arm's own snowline; on land, by cells and weighted by cos(latitude); and on orogen-belt cells
  (`orogen_belt_weight` >= 0.5) by absolute-latitude band.
- **Gully regularity**: crest spacing along rows and columns inside the belt on a band-pass of the final field (a
  2-cell box mean less an 8-cell one, so the first lattice's 6-cell ribs pass); mean and coefficient of variation.
- **Frames**: fit, x3.3 and x7.4 of fit about the highest belt cell, through the shipped tile path
  (`pyramid_tile_padded`, `render_biome_tile_rgba_water`; Quality under Satellite at the world's `peak_m`). Not the
  shell: no overlays or labels. The fit frames smear the top and bottom map rows into the empty screen above and
  below the map, an artefact of the harness's clamp, not of the product.

Output: `logs/harness_final.txt`. Frames: `frames/before_after_<world>.jpg` (left `both_off`, right `app`) and
`frames/single_<arm>_<world>.jpg` (one switch off against the app, x3.3 and x7.4).

## Results

### Item 1: the snowline

| world | arm | snowline at the middle row | land gated, cells / area | belt 0-20° | belt 20-45° | belt 45-90° |
|---|---|---|---|---|---|---|
| 40 075 km | before (share) | 5 413 m | 2.38 % / 2.35 % | 23.0 % | 24.0 % | 35.3 % |
| 40 075 km | after (metres) | 4 502 m (equator) | 32.75 % / 14.94 % | 39.0 % | 48.6 % | 71.1 % |
| 800 km (55-5° N) | before | 3 843 m | 2.32 % / 2.46 % | 9.7 % | 14.9 % | - |
| 800 km (55-5° N) | after | 4 500 m (30°) | 1.48 % / 1.53 % | 6.6 % | 8.3 % | - |

**What this shows, honestly.** The ruling's point holds: the line no longer follows `peak_m`. Its effect runs the
opposite way to the owner's "whole belts glaciated" on the planet. The old share put the line at 5.4 km everywhere,
above Earth's real ELA at every latitude, because the peak is 8.3 km. In metres it sits at 4.5-5 km in the tropics
and reaches the sea at 72°, so more of the planet's belts and its cold high-latitude land are inside the glacial
domain: 15 % of the land by area against 2.4 %. That is about Earth's glacial-maximum share; today's is about 10 %
(recalled, labelled). The cause is the heights: with no valleys resolved at 19.6 km per cell, a planet belt is 5-8 km
high across its whole width (`planet-look-2026-11-30/README.md` C3). On the 800 km region, whose peak is 5.9 km, the
metres line is higher than the share's 3.8 km, so fewer cells glaciate.

**The drawn picture barely moves.** The map's snow is drawn by temperature (`material_weights`), not by this gate,
and the drawn glacier layer (`render::build_glacier_potential`) still reads the share. What moves is where the
glacial pass carves. `frames/single_ela_off_world40k.jpg` shows the belts nearly unchanged at x3.3 and x7.4. Two
leftovers are routed in `OUTSTANDING_WORK.md`: the glacier layer and the glacial-feature landmark still gate on the
share.

### Item 2: the gullies

| world | arm | crests | mean spacing | CV |
|---|---|---|---|---|
| 40 075 km | gully off | 23 274 | 7.00 cells (137 km) | 0.508 |
| 40 075 km | gully on | 21 863 | 7.34 cells (144 km) | 0.529 |
| 800 km | both | 71 308 | 9.70 cells (3.8 km) | 0.514 (no byte moved) |

On the final field the regularity metric moves a little (CV +0.021). The gully term is followed by 24 passes of
in-belt stream power (`orogen_dissect`), the glacial pass and the breach, and those set much of the final rib
spacing. On the term alone (the unit test `irregular_gullies_break_the_comb_only_where_the_lattice_is_clamped`, a
1 200 km grid of 128 cells), CV is 0.313 regular, 0.371 with the per-point spread alone, and 0.411 with the block
factor too. In the frames (`frames/single_gully_off_world40k.jpg`, x3.3), the even, parallel combs along the
south-western belts break into ribs of unequal length and spacing. At x7.4 the change is smaller. A fully
irregular look needs the belt itself to resolve (the multi-ridge belt, or C1(d)'s finer grid).

## Re-baselines and attribution

With both switches forced off in `params::defaults()` on the build tree (restored), every pin held: all 12 ignored
tests of `fh_r2_baseline` and `g1_baseline`, and the knowledge fixture provenance test (`logs/attribution_both_off.txt`).
With both on:
- `fh_r2_baseline::AT_CURRENT` moved on 17 of 20 rows (roster on none);
- `G1_0` manpower moved on 20 of 20 (governments on none);
- the EA-0 diagnostic's standing triple moved (139/12/139 to 135/15/140), as did E > 1 (119 to 115), the six sweep
  hashes and the industrial standing triple (250/1/39 to 246/1/43);
- the three knowledge fixtures were regenerated (`regenerate_knowledge_fixtures`).

Each re-recorded row says what it was. No manpower formula moved. `logs/pins_rerun_on.txt` is the re-run on the new
pins.

The GF-0 replica (`gf0_geology_harness.rs`, `glacial_replay`) now takes the engine's own branch.
`the_glacial_default_carves_a_default_world` moved its probe to 75-45° N. At 55-5° its 4 000 m region forms no ice
under the metres line, which is the ruling's intent.

## Mutants

Run with `C:/cw/iq_mut.py` (not committed); each turned its test red:
- `ELA_BY_LATITUDE`'s 46° point 2 900 to 3 900;
- the kernel ignoring `snow_rows`;
- `glacial_ela_rows` built from the share;
- `GULLY_IRREGULAR` at today's values;
- `GULLY_PATCH` spread 0;
- the clamp guard dropped.

## Files

| Path | What it is |
|---|---|
| `logs/harness_final.txt` | the harness output, all arms |
| `logs/attribution_both_off.txt`, `logs/pins_rerun_on.txt` | the attribution and the re-recorded pins' re-run |
| `frames/` | the stitched frames |
| `tools/stitch.py` | builds the sheets from the harness PNGs |
