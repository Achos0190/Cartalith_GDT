# Ruling KF: BR-2's belts switched on (2026-12-13)

Owner Ruling KF with both amendments (`LARGE_ITEM_RULINGS.md`): `tect.belt_zones` is on for World Structure windows of
3 200 km and wider and for the planet; below 3 200 km only where the window shows a long enough stretch of collision
margin for a belt of its width to read as a belt, decided by the window's own geometry, never by chance. Otherwise the
old stamps until BR-3. The design and the bars are `MOUNTAIN_BELT_REALISM_STUDY.md` sections 7 and 10; BR-2's own
evidence is `../mountain-belt-br2-2026-12-13/README.md`.

The measurements ran on `330f0929` plus this change. Rebasing onto `0827740c` brought in the volcano leftovers
(`volc.super_scalloped_rim`, `volc.maar_water_sites`, on in the app), which move only volcanic features; the gate
reads none of them. So an app world's height digest today differs from the ones quoted here by those features alone.

## 1. What was built

- **The gate**, `cartalith_terrain::belt::belts_on` (a pure function of the map's own geometry and the seed):
  - on for the planet and for windows of `KF_ALWAYS_KM` (3 200 km, the ruling's number) and wider;
  - below that, `window_reading` measures two things:
    - the collision margin inside the map: the traced margin lines' steps that end on a collision cell, in km;
    - the median full width of the belt those collision cells would draw (`full_width_km`: core, pro-wedge to its toe,
      plateau, retro slope; the foreland basin and the arches are not counted);
  - it opens when the margin is at least `KF_MARGIN_KM` (400 km) and the width is at most `KF_WIDTH_SHARE` (a third)
    of the window.
  - It reads the very sections `build_belt` draws: `margins()` is the first half of `build_belt`, shared.
- **The engine.** `tectonic_substrate` filters the belt inputs through `belts_on`. A shut gate runs the stamps exactly
  as the switch-off arm does, so those worlds are byte-identical to before (below).
- **The app.** `params::defaults` turns `tect.belt_zones` on. `WorldParams::defaults` keeps it off, and so does a save
  without the key. It is hidden (`NOT_OFFERED`).
- **The harness.** `mrb_belts.rs` prints one `KF` line per world: `kf_reading` rebuilds the belt inputs from the
  `WorldState` and calls the same two functions.

## 2. Calibration: which windows flip (15 seeds at 800 and 1 600 km)

The coordinator's starting thresholds, 400 km and a third, were kept. Sheets: `sheet_800km_flip_and_not.jpg` and
`sheet_1600km_flips.jpg`.

To see what each threshold excludes, a temporary hook (never shipped, removed before the commit) forced the gate open
on the closest misses:

| Window | Why the gate stays shut | Forced on: land median | What the frame shows |
|---|---|---|---|
| 800 km, 99 | 374 km of margin; width 0.34 | 259 -> 1 651 m | the belt fills the peninsula |
| 1 600 km, 1 | 387 km of margin | 539 -> 2 910 m | a high snowfield fills the north-east |
| 1 600 km, 31337 | width 0.44 | 601 -> 2 062 m | a high snowfield fills the north-east |
| 800 km, 810621 | 368 km of margin, 32 km short | 240 -> 469 m | a belt crossing the land: the one near miss that reads as a belt |

So the two thresholds keep out exactly the windows the BR-2 evidence's section 4 warned about. Lowering
`KF_MARGIN_KM` to about 360 km would let 810621 in: the owner's choice, not taken here.

### 800 km (1 of 15 flips)

| seed | collision km | belt width km (share) | gate | land w1 -> k1 | p50 w1 -> k1 | p90 w1 -> k1 | k1 RMS vs w1 |
|---|---|---|---|---|---|---|---|
| 12345 | 287 | 334 (0.42) | off | 0.301 -> 0.301 | 480 -> 480 | 1434 -> 1434 | 0.0 m |
| 31337 | 103 | 406 (0.51) | off | 0.302 -> 0.302 | 478 -> 478 | 1071 -> 1071 | 0.0 m |
| 4242 | 513 | 823 (1.03) | off | 0.302 -> 0.302 | 351 -> 351 | 2333 -> 2333 | 0.0 m |
| 810621 | 368 | 219 (0.27) | off | 0.304 -> 0.304 | 240 -> 240 | 1030 -> 1030 | 0.0 m |
| 71077345 | 241 | 664 (0.83) | off | 0.301 -> 0.301 | 559 -> 559 | 1814 -> 1814 | 0.0 m |
| 1 | 312 | 431 (0.54) | off | 0.300 -> 0.300 | 495 -> 495 | 1822 -> 1822 | 0.0 m |
| 2 | 47 | 468 (0.58) | off | 0.303 -> 0.303 | 431 -> 431 | 1379 -> 1379 | 0.0 m |
| 3 | 392 | 668 (0.84) | off | 0.305 -> 0.305 | 449 -> 449 | 1549 -> 1549 | 0.0 m |
| 7 | 0 | none | off | 0.303 -> 0.303 | 273 -> 273 | 1418 -> 1418 | 0.0 m |
| 42 | 0 | none | off | 0.301 -> 0.301 | 494 -> 494 | 1348 -> 1348 | 0.0 m |
| 99 | 374 | 271 (0.34) | off | 0.305 -> 0.305 | 259 -> 259 | 1196 -> 1196 | 0.0 m |
| 2024 | 0 | none | off | 0.302 -> 0.302 | 490 -> 490 | 1302 -> 1302 | 0.0 m |
| 65537 | 0 | none | off | 0.301 -> 0.301 | 466 -> 466 | 1673 -> 1673 | 0.0 m |
| 123456 | 532 | 240 (0.30) | **on** | 0.304 -> 0.304 | 268 -> 524 | 993 -> 3710 | 2293.6 m |
| 999 | 577 | 379 (0.47) | off | 0.303 -> 0.303 | 421 -> 421 | 1612 -> 1612 | 0.0 m |

### 1 600 km (5 of 15 flip)

| seed | collision km | belt width km (share) | gate | land w1 -> k1 | p50 w1 -> k1 | p90 w1 -> k1 | k1 RMS vs w1 |
|---|---|---|---|---|---|---|---|
| 12345 | 651 | 400 (0.25) | **on** | 0.304 -> 0.312 | 427 -> 492 | 1031 -> 5378 | 3582.5 m |
| 31337 | 475 | 705 (0.44) | off | 0.302 -> 0.302 | 601 -> 601 | 1821 -> 1821 | 0.0 m |
| 4242 | 949 | 666 (0.42) | off | 0.301 -> 0.301 | 548 -> 548 | 1968 -> 1968 | 0.0 m |
| 810621 | 1094 | 322 (0.20) | **on** | 0.303 -> 0.305 | 290 -> 479 | 1298 -> 4793 | 3097.8 m |
| 71077345 | 391 | 982 (0.61) | off | 0.301 -> 0.301 | 512 -> 512 | 2010 -> 2010 | 0.0 m |
| 1 | 387 | 407 (0.25) | off | 0.301 -> 0.301 | 539 -> 539 | 1922 -> 1922 | 0.0 m |
| 2 | 306 | 482 (0.30) | off | 0.302 -> 0.302 | 450 -> 450 | 2298 -> 2298 | 0.0 m |
| 3 | 565 | 690 (0.43) | off | 0.302 -> 0.302 | 556 -> 556 | 1568 -> 1568 | 0.0 m |
| 7 | 0 | none | off | 0.301 -> 0.301 | 421 -> 421 | 1570 -> 1570 | 0.0 m |
| 42 | 0 | none | off | 0.301 -> 0.301 | 489 -> 489 | 1399 -> 1399 | 0.0 m |
| 99 | 869 | 447 (0.28) | **on** | 0.301 -> 0.303 | 518 -> 538 | 1791 -> 5370 | 2270.6 m |
| 2024 | 0 | none | off | 0.302 -> 0.302 | 577 -> 577 | 1601 -> 1601 | 0.0 m |
| 65537 | 0 | none | off | 0.302 -> 0.302 | 494 -> 494 | 1485 -> 1485 | 0.0 m |
| 123456 | 1059 | 283 (0.18) | **on** | 0.303 -> 0.308 | 248 -> 425 | 1064 -> 4350 | 2739.5 m |
| 999 | 1143 | 447 (0.28) | **on** | 0.304 -> 0.307 | 412 -> 587 | 1478 -> 6226 | 4435.2 m |

Every window whose gate stays shut is byte-identical to the switch-off arm: RMS 0.0 m, 0 cells moved. At 3 200 km and
on the planet the gate is always open.

## 3. BR-2's bars with the switch on (five seeds 12345, 31337, 4242, 810621, 71077345)

Measured with BR-2's tools (`br2_measure.py`, BR-1's `coast_metrics.py`) on this build's dumps. k1 is BR-2 on through
the gate, w1 is the switch-off arm. At 3 200 km and on the planet every number equals BR-2's evidence: the build there
is unchanged, and the height digests match (below).

| Bar | 800 km (123456, the one flip) | 1 600 km (12345, 810621) | 3 200 km | Planet | Verdict |
|---|---|---|---|---|---|
| B6 width, 90-220 km | 288 km (w1 69) | 148 pooled (169, 133); w1 38 | 183 pooled (189, 272, 171); w1 62 | 176 pooled; w1 157 | pass at 1 600, 3 200 km and the planet; **fail** (too wide) on 800 km's one flip |
| B7 slope, at most 55 m/km | 73 (w1 124) | 105 (w1 225) | 66 (w1 178) | 34 (w1 30) | **fail** off the planet (the 200 km ruler; BR-2 README section 3) |
| LB-B2 salt / shale slope, 0.35-0.65 | too few stations | 0.90 | 0.98 | 0.58 | pass on the planet only |
| LB-B3 thick / thin width, at least 1.3 | 0.23 | 0.65 | 1.05 | 1.00 | **fail**, as in BR-2 |
| B13 land share, within 0.005 | 0.304 -> 0.304 | five flips: +0.002 to +0.008 | 5 of 5 | 5 of 5 | **fail** on 1 600 km 12345 (+0.008: the core closes a strait); 123456 at +0.005 to three places, on the line |
| B13 land p50, within 15 % | 268 -> 524 m | five flips: +4 % to +71 % (1 of 5 within 15 %: 99) | 1 of 5: 422-768 m against 311-592 | 5 of 5 (-13.7 % to +4.1 %) | **fail** off the planet; see section 4 |
| Coasts, D (Earth 1.01-1.27) | 1.133 (w1 1.143) | 1.201, 1.137 (w1 1.213, 1.164) | 1.106-1.232 (w1 1.171-1.235) | 0.982-1.072 (w1 0.999-1.077) | in Earth's range; 71077345's planet was 0.999 before |
| Switch-off arm and shut gates byte-identical | 14 of 15 windows | 10 of 15 | - | - | pass |

Generation time: every height digest matches BR-2's (`harness_lines.txt` at `../mountain-belt-br2-2026-12-13/`):
3 200 km and the planet with the belts on are BR-2's k1 bit for bit, and all five 800 km windows with the gate shut are
BR-2's w1 bit for bit. So the generation does the same work as BR-2's, which measured +10 % (4.1-5.4 s against
3.8-4.9 s). The gate adds one walk of the margin polylines and, below 3 200 km, the belt's section pass (`margins`)
before it decides. This session's own timings (`coast_detail`, 1 024 x 655: median 20.9 s k1 against 16.7 s w1 at
3 200 km, 19.3 s against 15.6 s on the planet, 19.1 s against 21.6 s at 800 km with the gate shut) were taken while
another process held about twelve cores, and their spread (5-83 s) is the machine's, not the code's. They are not a
clean measure, and nothing here rests on them.

The coast's D falls by 0.07 on two seeds at 3 200 km (31337 1.200 -> 1.134, 71077345 1.171 -> 1.106). Where the belt
meets the sea, the land beside the coast stands higher, so fewer small inlets reach in: 31337's one-cell to four-cell
inlets go 207 -> 114. Both stay inside Earth's range, so BR-1's fix holds.

## 4. B13 at 3 200 km: why it fails, what was tried, what needs the owner

**Why.** The land median is set by the hypsometry remap. The remap fits its curve to Earth's 420.5 m median, then
Ruling IL keeps a quarter of each unprotected cell's own height. So the final median is close to:

> 0.75 x 420.5 m + 0.25 x the median before the remap

Without the remap (`+nh`), the land median rises with BR-2 on:

| Seed | median before the remap, w1 -> k1 | after the remap, w1 -> k1 |
|---|---|---|
| 12345 | 507 -> 521 m | 438 -> 441 m |
| 31337 | 1 153 -> 1 720 m | 592 -> 768 m |
| 4242 | 483 -> 1 027 m | 430 -> 569 m |
| 810621 | 312 -> 449 m | 311 -> 422 m |
| 71077345 | 673 -> 1 163 m | 477 -> 624 m |

The formula predicts the final medians within 25 m. The median before the remap rises because a real-width belt covers
a large share of the land in a window centred on its margin.

Splitting the land (`tools/kf_split.py`; a cell counts as the belt's if BR-2 raised it by more than 200 m):

- The belt lifts 26-41 % of the land at 3 200 km.
- The rest sits lower, not higher. Its median goes:
  - 417 -> 291 m on 12345;
  - 817 -> 390 m on 31337;
  - 395 -> 230 m on 4242;
  - 238 -> 235 m on 810621;
  - 363 -> 157 m on 71077345.
- That is because the remap's curve steepens to hold the median.

So the shift lives in the belt, not in the plains.

**What was tried.** Two changes that would need no owner decision, measured at 3 200 km with temporary hooks that were
removed before the commit. Land p50 per seed, k1 (12345 / 31337 / 4242 / 810621 / 71077345):

| Arm | Land p50, m | p90, m |
|---|---|---|
| as built | 441 / 768 / 569 / 422 / 624 | 4 440-7 072 |
| remap protects only the core and the plateau (not the whole orogen weight) | 440 / 747 / 561 / 421 / 620 | 4 319-6 905 |
| crests at 0.6 of `peak_m` (the study's 5 km-smoothed Earth ratio) | 464 / 793 / 564 / 429 / 598 | 3 153-6 629 |
| both | 464 / 776 / 558 / 429 / 596 | 2 924-6 438 |

Neither moves the median. The crest change lowers p90 by 0.2-1.3 km, but it is the BR-2 README's option 4 and is an
owner decision anyway. So no fix was shipped.

**Measured against Earth.** The real land medians of 3 200 x 2 048 km windows centred on the study's six belts
(`tools/kf_real_medians.py`, Terrain Tiles at z6) span 224-1 006 m:

| Belt | Land median |
|---|---|
| Alps | 224 m |
| Valley and Ridge | 255 m |
| Andes | 362 m |
| Rockies | 674 m |
| Zagros | 740 m |
| Himalaya | 1 006 m |

The port's 3 200 km windows with BR-2 on, 422-768 m, lie inside that span. B13's "within 15 % of the switch-off arm"
compares against the stamped world, which has no real-width belt.

**For the owner.** B13 at 3 200 km can pass only through one of these:

1. Restate B13 for windows centred on a belt: the land median inside the real belt windows' span. This is a bar change.
2. Narrower or lower belts. That changes BR-2's design: its widths are the study's section 7.2, under Rulings KC and KE.
3. Give belt flanks no Ruling IL keep share, so unprotected belt cells follow the curve fully. This changes Ruling IL.

The switch ships on, as Ruling KF ruled, because the frames do not look worse (section 5). Turning it off again is a
one-line change in `params::defaults`.

## 5. Looked at

Every frame was opened. Sheets are real | before | after unless named otherwise:

- `sheet_3200km_s12345.jpg`, `sheet_3200km_s4242.jpg`: x1, x4 and x16.
- `sheet_planet_s12345.jpg`, `sheet_planet_s4242.jpg`: x1, x4 and x16.
- `sheet_3200km_x1_all_seeds.jpg`: before | after on all five seeds.
- `sheet_800km_flip_and_not.jpg`.
- `sheet_1600km_flips.jpg`.

The real frames are Terrain Tiles drawn by the study's renderer at the same scale: the Himalaya and Tibet at 3 200,
800 and 200 km, and Earth at 40 075, 10 019 and 2 505 km (`tools/kf_real.py`).

- **x1 and x4, 3 200 km.** Each belt reads as a belt: a dissected front rising to a snowy crest or plateau, like the
  real Himalayan front at x4. Before, a narrow double ridge was stamped along the margin. Away from the belt, the coasts
  and plains look as before.
- **31337 and 71077345, 3 200 km.** An ocean-continent margin carries a broad snowy plateau, Altiplano-like. On 31337
  its back slope meets the lowland in a steep edge parallel to the margin. That edge is not a cut at a margin's end.
- **x16, 3 200 km.** Inside the crest the belt is a smooth snowfield with little relief. The real x16 is rugged
  everywhere. This is the remaining gap: BR-3's fold field and BR-6's x16 detail. The flanks keep their gullies.
- **The planet.** The double ridge with its dark trough becomes one snowy range at x4 and x16. The rest of the planet
  does not change visibly.
- **800 km, 123456 (the one flip).** A belt with dissected flanks replaces a straight ridge with a trench. The plain to
  the east is unchanged. The belt takes half the land, and the land median doubles (268 -> 524 m).
- **1 600 km, 12345 and 810621.** Belts that cross their continents. 12345's core closes a strait in the south.

## 6. Identity, tests and mutants

- **Height digests** (`coast_detail`, FNV-1a of the finished field; `harness_lines.txt`):
  - w1 equals BR-2's at 800 km, 3 200 km and the planet on five seeds;
  - k1 equals BR-2's k1 at 3 200 km and the planet: refactoring `build_belt` into `margins()` moved nothing;
  - k1 equals w1 at 800 km, where all five gates are shut.
- **Classic worlds:** the engine test `belt_zones_move_only_maps_with_a_planet_frame`. It also checks that a 3 200 km
  window moves and that a shut 800 km window does not.
- **Unit tests:** `belt::tests::the_kf_gate_reads_margin_length_and_belt_width` and
  `a_sections_full_width_runs_toe_to_foot`.
- **Named mutants:** `tools/mutants.py`, 9 of 9 red (`mutants.log`): the three thresholds, the planet's exemption,
  the AND of the two tests, collision steps only, the retro slope in the width, the engine reading the gate, and the
  app default. `default_off` first survived, because `params_mapping`'s neutral comparison sets the switch off on both
  sides; a direct assert (app on, parity off) now kills it.

## 7. Files

| File | What it holds |
|---|---|
| `harness_lines.txt` | the harness's `KF` and land lines, and the digests |
| `belt_metrics.json` | `br2_measure.py`'s output per scale |
| `coast_metrics.json` | `coast_metrics.py`'s output |
| `land_split.txt` | `kf_split.py`'s output |
| `real_medians.txt` | `kf_real_medians.py`'s output |
| `mutants.log` | the mutant results |
| `tools/` | `kf_real.py`, `kf_real_medians.py`, `kf_split.py`, `kf_sheets.py`, `mutants.py` |

The experiments' temporary hooks are not in the tree. They were three environment reads:

- `KFX_PROTECT` in the engine's remap block;
- `KFX_CREST` in `margins()`;
- `KFX_GATE_ALL` in `belts_on`.

The terrain tiles are not committed. The New World preview reads the gate on its own coarser grid, so near a threshold
it may decide otherwise than the full world. The coast is kept either way (`keep_coast`), so its land mask barely
differs.
