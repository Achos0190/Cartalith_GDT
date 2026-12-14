# CB-3 of the causal belt pipeline: the levelling before the envelope, the planet unit anchor (2026-12-14)

Owner Rulings KJ, KK (item 2), KM and KN; `MOUNTAIN_BELT_REALISM_STUDY.md` section 11 (stage 3 in section 11.1, the
unit anchor in section 11.2 row 1, the bars in section 11.5, the re-baseline in section 11.6, CB-3's row in section
11.7, the early kills in section 11.8). Arms: **f1** = BR-3's belts through Ruling KF's gate (the app today);
**CB-2** = f1 with `tect.belt_causal` at `807c4717`; **CB-3** = the same switch on this tree; **w1** = BR-2's zones off
(the belt-free world B13b compares with). The switch stays **off at both boundaries** (Ruling KM O4), so no world the
app makes moves.

**In short.** Built as the study's stage 3 asks, with section 11.8's sea-level fallback taken and Ruling KF's gate kept
on the map's own anchor. B13a holds on every map, B13c at 800 km and on 3 of 4 belt-centred 3 200 km windows, and the
switch-off arm is bit-identical. The height bars CB-2 left still fail (CB-S2 0 of 5 at 3 200 km, B7 105 m/km, B10 and
B11 2 of 5), B13b fails on 4 of 5 (the plains stand above the belt-free world's), and 31337's high north edge is
higher: the ground under a causal belt is not the plains' ground the study assumed (section 5), and the levelling's
fixed top is now the highest land with no belt (section 4). Section 11.8's anchor kill trips. Two owner choices
follow (section 10).

## 1. What was built

All of it runs only with `tect.belt_causal` on.

- **The ground is levelled before the envelope joins** (study section 11.1, stage 3, steps 1-3). The substrate
  (`cartalith_engine::tectonic_substrate`) now builds the ground as its own field (`cartalith_terrain::belt::ground_field`:
  `S0` normalised, each land cell taking `S0` with the stamps under the drawn zones taken off, floored at a quarter of
  its `S0` height above the coast), levels it with the world's own switches (the engine's `level_land`: Ruling IH's
  `hypsometry::remap_land_heights` with Ruling II's basins, Ruling IL's keep share and Ruling KI's bound as the world
  turns them on, and no belt protection, the study's "with today's arguments ... and no belt protection"), and only
  then adds the envelope in metres (`belt::join_envelope`, which now takes that levelled ground). The old remap site in
  `generate_terrain_inner` is skipped where this branch ran; its coast hold (`land_at_remap`) still runs. `level_land`
  is the one body both sites call, so they cannot drift apart.
- **The ground is levelled against `S0`'s sea level** (step 1): the coast's level that `ground_field` returns, the
  `sea_share` order statistic of `S0`. **The world does not keep it** (section 11.8's fallback for bar B13a, taken
  here): the first build did, and it left a rim of land a few metres high round the coasts (B13a +0.0101 of the map
  on 3 200 km 31337 and +0.0065 on 71077345, against 0.005; the land it added over CB-2's had a median height of
  2-7 m and `E` under it on 6-17 % of its cells). The ground stays fitted to `S0`'s level (the fallback's "re-fit `L`
  only" would mean levelling after the volcanoes, which is the old site; the two levels differ by 0.0014 of the
  field on the engine test's window, about 17 m at its 4 000 m peak). The world's own level is solved after the
  volcanoes, as before CB-3, at both places it is set (the final `sea_level` and Ruling DB's early level); the
  preview is unchanged.
- **The planet unit anchor** (section 11.2, row 1: "The world's unit anchor `peak_m` is taken at the planet's width,
  so one seed has one anchor"). `derived_peak_m` reads the peak law at the planet's collision energy
  (`planet_collision_energy_cm_yr`: the same 90th percentile of closing speed `collision_energy_cm_yr` takes, on the
  planet's 512 x 256 plate map, `planet_window::planet_plate_map`, now public) and the planet's 40 075 km, wherever
  `causal_anchor` holds (the switch on, World Structure, BR-2's zones, and a planet frame). It does not depend on Ruling
  KF's gate, which is decided inside generation: a window whose gate shuts keeps its stamps, and they now scale with
  the planet's anchor (section 6). Nor does the gate depend on the anchor: it reads BR-2's sections at the map's own
  anchor (`map_peak_m`, the law at the map's own energy and width), as it did before CB-3.
- **The instrument.** `belt_envelope` now returns a `BeltEnvelope` (`env_m`, `lines`, `raw0`, `under`, `ground`, `sea`),
  so a test reads each input of the join. The substrate keeps it only for that; generation reads only whether it
  exists (to skip the old remap site).
- **Harness.** `peak_refit_harness::ki_arm` gains a `causal` change, and `measure_frozen_ki` prints a `SPLIT` row per
  arm (the peak, the highest land, the median of land with no belt and of belt land, split on the causal arm's `E`).

**Found while measuring, fixed here.** The first build let the gate read the planet's anchor. BR-2's section width,
which the gate compares with the window, grows with the crest, so on 800 km 123456 (2 048 cells) the width read
240 -> 408 km (0.51 of the window, over Ruling KF's half) and the gate shut: no causal belt, the stamps kept and
scaled to 9.8 km, and at x1 a one-cell dark wall ran along the margin and out over the sea. The same happened on 160 x
102 cells to 123456 and 810621 (the engine test `belt_causal_anchor_leaves_ruling_kf_gate_alone`). Which maps draw a
causal belt is Ruling KF's rule until CB-4 replaces it, so the gate now reads the map's own anchor (`gate_peak_m`,
one function the engine and `mrb_belts`' `kf_reading` both call); the belt itself reads `p.peak_m`. The `KF ... gate`
line the harness printed for c0 in this lane's runs came from a binary built before `kf_reading` called it, so it
still reads "gate off" at 800 km; the engine drew the belt there (its `.env.f32` dump and `MRB ... margin` lines).

No constant is new. The tests' thresholds are measured (section 8).

## 2. B13c's real spans

`tools/cb3_real_medians.py` (the KF evidence's `kf_real_medians.py` with the window and the zoom as arguments; the six
belts of the study's `belts.REAL`, Terrain Tiles fetched with the study's `fetch.py`, not committed), output
`bars/real_medians_800_3200.txt`:

- 3 200 x 2 048 km at zoom 6: land medians 224-1 006 m (Alps-Jura 224 to the Himalaya 1 006), Ruling KF's span
  reproduced.
- **800 x 512 km at zoom 8: 314-3 073 m** (Valley and Ridge 314, Alps-Jura 538, Rockies 1 109, Zagros 1 409,
  Himalaya 1 447, Andes 3 073): the number `STATUS.md` quoted, re-derived, so B13c at 800 km is a bar from here.

## 3. The switch-off arm is bit-identical

- `mrb_belts` f1 height dumps, `807c4717` (CB-2) against this tree: **11 of 11 byte-equal** (3 200 km five seeds,
  800 km 123456, the planet five seeds; sha256 of each `.height.f32`), made by this lane's first build: the two fixes
  after it (the gate's peak, the sea level) sit inside `causal_anchor` and `causal_sea`, which the switch off never
  reaches, and the digests below are the final build's.
- `coast_detail` height digests for k1 and f1 at 800 km, 3 200 km and the planet on 12345, 4242 and 71077345:
  **18 of 18 equal**, the `807c4717` binary against this tree's (`harness/id_base_coast.txt`, `harness/id_new_coast.txt`).
- The w1 arm (BR-2's zones off) does not read the switch's new code either: `causal_anchor` needs `tect.belt_zones`.
- Engine: CB-0's `belt_causal_moves_only_belts_drawn_in_zones` and CB-2's `belt_causal_draws_each_margins_own_crest`
  hold Classic worlds and the switch off unmoved; `python -I cartalith-native/tools/par_test.py` (section 8).

## 4. Bars (f1 / CB-2 / CB-3)

3 200 km seeds in the order 12345, 31337, 4242, 71077345, 810621; the planet the same five; 800 km 123456. f1 is the
switch off (the app); CB-2 the switch on at `807c4717` (its evidence README's numbers, re-measured here on its dumps);
CB-3 this tree, final build. Scripts: `tools/cb3_bars.py` over the earlier lanes' bar scripts (section 11), and
`tools/cb3_split.py` for B13; outputs in `bars/`.

| Bar (band) | f1 | CB-2 | CB-3 |
|---|---|---|---|
| **CB-S1** section, toe to back foot (150-300 km median, 4 of 5) | 502 567 645 441 448 (0/5); 800: 241; planet 411 333 333 411 411 | 248 52 302 328 259 (2/5); 800: 191; planet 274 254 274 294 274 (5/5) | **the same (2/5)**: CB-3 does not touch the sections |
| **CB-S2** crest over summits, finished height (0.5-0.7) | 0.88 0.49 0.73 0.87 0.89 (0/5); 800: 0.72; planet 0.59 0.91 0.43 0.54 0.77 (2/5) | 0.74 0.25 0.83 0.88 0.86 (0/5); 800: 0.84; planet 0.64 0.93 0.43 0.69 0.86 (2/5) | **0.74 0.31 0.78 0.84 0.78 (0/5)**; 800: 0.71; planet 0.58 0.76 0.40 0.62 0.68 (3/5) |
| CB-S2 on `E` alone | - | 0.53 0.22 0.60 0.77 0.62 (3/5) | the same |
| **B6** width at half relief (90-220 km), pooled collision | 180; 800: 288; planet 176 | 156; 262; 157 | 148; **288**; 117 |
| **B7** slope (at most 55 m/km) | 64; 800: 73; planet 34 | 93; 85; 55 | **105; 131**; 50 |
| **B10** planet land within 60 deg above 2 km (4-8 %) | 7.4 6.4 3.9 6.9 5.5 (4/5) | 17.2 7.1 4.6 17.0 7.8 (3/5) | **18.5 6.7 4.3 18.2 9.8 (2/5)** |
| **B10** above 4 km (at most 3 %) | 3.0 4.5 1.6 3.3 3.9 (2/5) | 5.0 4.4 1.7 6.3 3.8 (1/5) | **5.1 2.7 1.2 5.1 3.5 (2/5)** |
| **B11** largest body above 2 km (at most 6 M km^2 and 8 000 km) | 7.8/16 040, 3.0/7 236, 3.9/12 825, 9.7/15 487, 8.7/20 280 (1/5) | 28.6/27 071, 3.4/6 047, 3.9/13 675, 26.3/21 406, 11.9/16 782 (1/5) | **30.5/27 195, 4.5/4 430, 2.0/7 273, 24.2/16 264, 15.6/16 580 (2/5)** |
| B11 bodies of 0.25 M km^2 or more (at least 3) | 4 3 3 2 1 (3/5) | 4 3 3 2 2 (3/5) | 4 3 4 2 1 (3/5) |
| **B13a** land share against f1 (within 0.005) | - | +0.0002 +0.0007 -0.0008 -0.0003 -0.0025; 800 -0.0015; planet within 0.0008 | **+0.0019 +0.0040 -0.0007 +0.0000 -0.0033 (5/5); 800 -0.0020; planet within 0.0002** (first build, `S0`'s level kept: +0.0028 **+0.0101** -0.0020 **+0.0065** -0.0033) |
| **B13b** median of land with no belt (`E` under 1 m) against the same cells of w1 (within 15 %) | - | -0 % +19 % +40 % -3 % +55 % (2/5); 800 -6 %; planet +43 +2 +29 +51 +9 % (2/5) | **+6 % +33 % +53 % +19 % +71 % (1/5); 800 +139 %; planet +49 +20 +30 +52 +10 % (1/5)** |
| **B13c** land median where `E` covers 20 % of land or more (224-1 006 m at 3 200 km; 314-3 073 m at 800 km) | - | 12345 n/a (`E` 18 % of land), 880 713 707 527 m (4/4); 800: 622 m | 12345 n/a, **1 021** 785 883 588 m (3/4); 800: **1 260 m (in)** |
| land median, all land (m) | 435 726 563 603 414; 800: 508; planet 528 956 445 515 810 | 479 880 713 707 527; 622; 741 974 582 787 966 | 504 1 021 785 883 588; 1 260; 769 1 143 590 789 975 |
| belt land less `E` where `E` over 1 km, median (m) | - | 1 601 1 247 4 018 1 688 2 911; 800: 579; planet 3 005 4 131 1 514 3 491 4 735 | 1 364 245 2 832 882 2 905; 800: 588; planet 1 547 661 746 1 771 1 564 |
| **CB-C2 (a)** planet, rho of convergence against mean crest (at least 0.7) | - | 0.37 0.80 0.52 0.14 0.80 (2/5) | the same (CB-3 does not touch the crests) |
| B1 fold coherence (0.10-0.45) | 0.33 0.35 0.39 0.56 0.44 (4/5) | 0.58 0.35 0.53 0.66 0.60 (1/5) | 0.59 0.39 0.60 0.68 0.59 (1/5) |
| B2 crests per 50 km (3-6) | 3 3 3 3 3 | 4 4 3 3 4 (5/5) | 4 5 4 3 4 (5/5) |
| B3 ridge p90 (35-70 km) | 58 38 94 95 74 (2/5) | 80 38 56 70 59 (4/5) | 79 38 72 66 53 (3/5) |
| B4 ridge ends per 100 km (6-12) | 8.8 11.1 5.6 5.5 7.5 (3/5) | 6.0 12.3 7.9 6.9 8.7 (4/5) | 6.3 11.9 6.9 7.2 9.8 (5/5) |
| B5 crest spacing (5-12 km) | 9.4 9.4 10.9 12.5 9.4 (4/5) | 9.4 7.8 9.4 9.4 9.4 (5/5) | 9.4 7.8 9.4 9.4 9.4 (5/5) |
| Closed basins over 25 km^2 in the belt | 24 61 41 54 13 (193) | 2 6 9 6 5 (28); 800: 3, 2, 2 | 2 5 6 5 6 (24); 800: 3 |
| Coast D (Earth 1.01-1.27) | 1.172 1.135 1.209 1.114 1.233; 800: 1.134 | 1.189 1.225 1.232 1.141 1.243 (5/5); 800: 1.135 | 1.183 1.209 1.233 1.141 1.244 (5/5); 800: 1.137 |
| **CB-T** time (at most 1.5 times f1) | - | 0.92-1.05 | **0.96-1.03** (median of 5, f1 and CB-3 interleaved: 3 200 km 12345 1.00, 4242 0.96; 800 km 1.03; planet 0.98; another agent and a bar script ran beside it; `harness/time_*.txt`) |

**What passes.** B13a on every map, after section 11.8's fallback (the first build failed it on two seeds). B13c at
800 km (1 260 m inside the real 314-3 073 m) and on 3 of 4 belt-centred 3 200 km windows; the planet's CB-S2 rises
from 2 to 3 of 5, its B7 from 55 to 50 m/km. The belt land less `E` halves on the planet (median 3.0-4.7 km -> 0.7-1.8
km) and falls on 4 of 5 3 200 km seeds (31337: 1 247 -> 245 m). B4 5 of 5.

**What fails, with numbers, not bent:**

1. **CB-S2 0 of 5 at 3 200 km** (0.74-0.84 on four seeds; 31337 0.31, its plunge, item 4 below) and **B7 at 3 200 km
   (105 m/km) and 800 km (131 m/km)**: the belt still stands on ground well above the plains (section 5); the same
   ground under its crest and its summits pushes their ratio toward 1, and its flanks are steeper than CB-2's.
2. **B10 and B11 on planets 12345 and 71077345** (land above 2 km 18 %, against 4-8 %; largest body 30.5 and 24.2
   M km^2): CB-2's failure, not moved. The belt land less `E` there is 1.5-1.8 km (section 5's cause), and the
   planet's x4 frame shows it as a broad pale highland either side of a thin crest (section 7).
3. **B13b 1 of 5 at 3 200 km, 1 of 5 on the planet, and 800 km at +139 %** (CB-2: 2, 2 and -6 %): the plains stand
   higher than the belt-free world's. At 800 km most of it is the planet anchor (8 039 m against the window's own
   4 320 m, through Ruling IL's keep share, a share of each cell's own height). At 3 200 km the anchor moves 2 %
   (8 530 against 8 344 m on 4242), so the anchor is not it there. The likely cause (inferred from the code, not
   isolated by an ablation run): the ground is `S0` normalised on `S0`'s own range, whose top is no longer a stamped
   crest, so land with no belt stands higher in the field's units than in the stamped world, and Ruling IL's share
   carries that stretch into metres. Section 11.6 names two terms that move land with no belt (the anchor and the sea
   level); this is a third.
4. **B13c on 31337 at 3 200 km** (1 021 m, over 1 006): the same stretch, and the north edge (item 5).
5. **31337's high bare north edge is still there, and higher**: land median in rows 0-100 813 m on f1, 1 495 m on
   CB-2, **1 908 m on CB-3** (rows 100-240: 564, 1 144, 1 389 m). The remap fixes the field's highest point (its `U`);
   under CB-2 that was a belt crest, under CB-3 the ground has no belt and its highest land is this edge (4.1 km), so
   the edge is held at the top while the median is fitted below it. Not small: either the ground's normalisation
   (item 3) or the remap's top for belt maps has to change, a design choice for the owner or CB-4 (section 10).
6. **Section 11.8's early kill for the anchor trips** (section 6).

## 5. What the belts stand on: the ground under them is not low in `S0`

CB-2's cause was the unlevelled ground; CB-3 levels it, and the belt's land less `E` falls (section 4), but not to
the plains' height. A probe (`probe/cb3_he_probe.rs`, pasted into the engine's tests, run once and removed; output
`probe/cb3_he_probe.txt`; 3 200 km, `peak_m` 4 000 m, 160-320 cells) splits it, median metres:

| seed | `S0` under the belt | the plains in `S0` | `L` under the belt (IL, KI on) | the plains' `L` | finished, less `E` |
|---|---|---|---|---|---|
| 123456 | 1 126 | 1 036 | 718 | 546 | 684 |
| 4242 | 2 618 | 1 064 | 1 896 | 432 | 1 045 |
| 810621 | 1 789 | 880 | 1 237 | 449 | 1 098 |
| 31337 | 915 | 925 | 860 | 511 | 444 |

The levelling is a monotone map of height, so it keeps each cell's rank. `S0` (`compute_height` without the
collision and O-C stamps) already stands high where the belts are drawn, 1.7-2.5 times the plains' height on 4242 and
810621, so the levelled ground under the belt stays at 1.2-1.9 km (at a 4 km peak; twice that at the app's 8.5 km),
and `E` stands on it. The study's stage 3 assumes the ground under a belt is the plain's ("the belt-free land"); on
these seeds it is not. Which term of `compute_height` holds it up was not traced here; it is not the stamps (taking
them off raises it a little: `under` over `S0`). Not changed here: the fix belongs to the stage that builds `S0` (the
study's stage 2) or to `E`'s base, and either is a design choice for the next milestone (section 10).

## 6. Section 11.6's table, first pass: Rulings IE to KI's height bars on a World Structure arm

`peak_refit_harness::measure_frozen_ki` (the app's worlds through `fh_r2_baseline::generate_world_tuned`, 384 cells
wide, six factions), the Earth-like archetype (`earth`), five seeds (483920, 912345, 246371, 83744, 51203), at 800,
1 200, 2 400 and 3 200 km and the planet; arms `off`, `ii` and `ki` (no levelling; Rulings IH and II; the app's,
Rulings IL and KI on top), each with the switch off and on (`causal`). The switch-off arms come from the first run
(`harness/ki_116.log`, which they do not read the fixes in), the switch-on arms from the final build
(`harness/ki_116_fix.log`); table `bars/table_11_6.md` (`tools/cb3_ki_table.py`, the later log's rows replacing the
earlier's). **Ruling KF's gate decides what the switch can do on these grids:** a causal belt is drawn on 5 of 5
worlds at 3 200 km and on the planet, 2 of 5 at 2 400 km (51203, 83744), 1 of 5 at 1 200 and 800 km (83744); where it
is not drawn the switch moves only the anchor, and the stamps stay and scale with it.

Paired moves, switch off -> on, seed by seed, median (min..max) over the five seeds, on the app's arm (`ki`):

| Width | peak (the anchor) | land median | frozen land | desert | savanna | lake cells | Ruling KI's guide (ki over ii, frozen) off / on |
|---|---|---|---|---|---|---|---|
| 800 km | +3 557 m (+2 495..+4 780) | +127 m (+98..+401) | **+8.0 points** (+5.9..+10.0) | -0.3 | -0.2 | -23 (-416..-2) | +0 % / +1 % |
| 1 200 km | +2 780 m (+1 478..+4 597) | +118 m (+48..+322) | **+5.2 points** (+3.1..+13.2) | -1.5 | -0.1 | -6 | +2 % / +2 % |
| 2 400 km | +1 779 m (+169..+4 361) | +56 m (-446..+396) | +1.9 points (-11.8..+14.4) | +0.0 | -0.1 | -5 | +0 % / +7 % |
| 3 200 km | +1 576 m (-97..+4 313) | +274 m (-226..+322) | -8.0 points (-12.7..+9.5) | +1.8 | -0.2 | +150 | +0 % / **+29 %** (+13..+93) |
| planet | +0 m (-261..+155) | +146 m (+88..+164) | +1.9 points (-0.0..+8.1) | -0.6 | -0.3 | +20 | +7 % / +7 % |

Which of the owner's acceptances move, and why:

- **Ruling IE (summits and cold land by width): moves.** The anchor no longer falls with the width: every window of a
  seed takes the planet's 7.5-8.8 km where its own law gave 2.7-6.1 km at 800 km (83744: 2 745 -> 7 525 m). Where the
  gate is shut the stamps' crests scale with it, and frozen land rises by 5-8 points at 800 and 1 200 km (12.7 -> 20.2
  % of land at 800 km, median over seeds). Where the causal belt is drawn (3 200 km) frozen land falls by 8 points:
  the belts stand on levelled ground at their own heights (belt land median 3.6 km on the switch-on `ki` arm against
  4.6 km off).
- **Ruling IH (land median on 420.5 m, the `ii` arm): holds where no belt is drawn** (412-416 m at 800-2 400 km);
  with a causal belt the median of all land rises (472 m at 3 200 km, 449 m on the planet: the belt's land is `L +
  E`, never levelled), while the levelled ground's median is on the target (the engine test
  `belt_causal_levels_the_ground_before_the_envelope`: 420 m). Belt maps have their own target by Ruling KJ (B13c,
  section 4).
- **Ruling II (lake area; 83744 and 51203 watched): moves.** 83744 at 800 km, where the belt is now drawn: lake cells
  414 -> 185, frozen land 16.5 -> 26.5 %, land median 252 -> 653 m; at 1 200 km 160 -> 71. 51203 at 2 400 km 1 -> 27
  lake cells (its switch-off world's land median is 1 429 m, its own oddity). At 3 200 km the median over seeds is
  +150 cells, 13 -> 28 lakes.
- **Ruling IJ: printed only** (the logs' `L_T` and `sea_T`).
- **Ruling IL (desert, savanna, frozen at a quarter keep share): desert and savanna hold** (within 2 points, median);
  frozen land moves as under IE.
- **Ruling KI (frozen land about 15 % above Ruling II's): holds where no belt is drawn and fails where one is**: on
  the switch-on arms `ki`'s frozen land stands 29 % (13-93 %) above `ii`'s at 3 200 km. The levelling runs on the
  ground with no belt protection (study section 11.1, stage 3), so Ruling IL's lift, bounded by Ruling KI's 575 m,
  now raises the ground under the belts too, and `E` stands on top; at the old site the belt was protected from the
  lift.
- **Ruling KJ (median land 0.82-0.91 km under KI's fix, Classic worlds; a separate target for belt maps)**: Classic
  worlds do not move. On this World Structure arm the `ki` median rises 56-274 m (653, 655, 722, 827 and 917 m at
  800 km to the planet). Belt maps: B13c, section 4.

**Section 11.8's early kill for the anchor trips on frozen land.** Its row: "frozen land or the land median leaves
the owner's accepted bands. Fallback: keep the map's own anchor and take O3 to the owner." Frozen land on the `ki` arm
at 800 km rises from 12.7 to 20.2 % of land (the two seeds section 11.8 asks for: 483920 and 912345, both with the
gate shut, rise by 7-8 points), and at 2 400 km from 16.8 to 18.7 %. The cause is the gate shut on those windows: the
land above the median, the stamps' crests first, scales with the anchor; CB-4 replaces the stamps with the front tier
in metres. **Not bent here and not reverted:** the switch is off in the app, the anchor is one function
(`causal_anchor`), and the choice between keeping it until CB-4 re-measures and the study's fallback is the owner's
(O3; the `OUTSTANDING_WORK.md` mountain-belt row).

## 7. Frames, opened and judged

Sheets in `sheets/` (`tools/cb3_sheets.py`; columns f1, CB-2, CB-3; rows x1, x4, x16), one per framed world, and
`sheet_3200km_x1_all_seeds.jpg`. Read at full size from the harness's frames, not the sheets:

- **800 km 123456, now drawn.** x1: the causal belt is drawn (with the gate reading the planet's anchor it was not,
  and the stamps scaled to 9.8 km drew a one-cell dark wall out over the sea; section 1). Against CB-2, the wide
  snowfield along the crest is gone: a grey crest with snow streaks, fold trains on the south-west flank, an ochre
  foreland. x4: one sharp crest and radial valleys on smooth flanks; the belt's toe against the foreland reads as a
  step (a dark-edged scarp) on the south-east side. **x16: worse than f1 and CB-2**: the crest is a smooth surface
  under the renderer's texture, with soft broad valleys, where f1 and CB-2 had snowfields, folds and sharper ribs.
  The smooth flanks are Ruling KN's kind (until CB-8's dissection); the zoom requirement is not met here.
- **31337, 3 200 km.** x1: **the high bare north edge is still there, and higher** (section 4, item 5): a pale
  frosted band along the window's top-left. x4: CB-2's drowned fold strips at the eastern tip are gone; in their place
  a pale flat lowland ringed by fold ridges. Better, though the ring reads as a basin.
- **12345, 3 200 km.** x1 and x4 as CB-2: the same concentric fold rings in the core (CB-F2's ring concern, CB-6).
- **4242, 3 200 km.** x1: a little less snow along the crest than CB-2; x16 the crest snowfield as CB-2 (BR-6's).
- **810621 and 71077345, 3 200 km.** x1 as CB-2 (all-seeds sheet).
- **Planet 12345.** x4: the ridge is a thin snow line on a broad pale highland either side (the 18 % of land above
  2 km, B10), and a larger lake to the north than CB-2's. Worse than f1, which has a wider ridge on lower flanks.
- **Planet 4242.** x1 and x4 as CB-2, one new lake on the eastern island; x16 a thin pale thread along the coastal
  ridge's crest.
- **The edge streaks** (the frame's top and bottom rows smeared) are in every arm and unchanged by CB-3.

## 8. Tests and mutants

New engine tests (`cartalith-engine`, `mod tests`), each on a 160 x 102-cell window and documented with what it
protects and its mutants:

- `belt_causal_levels_the_ground_before_the_envelope` (seed 123456, 3 200 km): the levelled ground's land median is
  Earth's 420.5 m within 15 m (420 m; 1 116 m unlevelled); the world's land share is the switch-off arm's within
  0.002, with Ruling DB's early level off and on (+0.0010 and +0.0006 as built; -0.0029 and -0.0032 with `S0`'s level
  kept); belt land less `E` has a median in -400..900 m (513 m; 1 200 m unlevelled); with Ruling IL and KI on, land
  with no belt is levelled once (546 m levelled, 532 m finished; 358 m with the old site run again).
- `belt_causal_ground_loses_the_stamps_under_its_zones`: the ground differs from `S0` on 783 cells, all within the
  zone blur's reach of a drawn zone. This is the engine-level guard CB-2's survivor `ground_unused` lacked.
- `belt_causal_takes_the_planets_unit_anchor` (seed 4242): with the switch on, 800 km, 3 200 km and the world map get
  one anchor, 8 530 m, the law at the planet's energy and width; off, each its own (5 902 m at 800 km).
- `belt_causal_anchor_leaves_ruling_kf_gate_alone` (seed 123456, 800 km): the gate opens with the switch off and the
  causal belt is drawn with it on, though the anchor rises from 4 320 to 8 039 m.
- `cartalith-terrain`: `the_envelope_stands_on_the_levelled_ground` (new) and
  `the_envelope_joins_in_metres_and_keeps_the_sea` (updated for the split into `ground_field` and `join_envelope`).

**Mutants** (`tools/mutants.py`, Python, binary mode, each literal asserted to occur once, the file's bytes restored
in `finally` and checked by md5 after the run, run alone after every measurement; log `harness/mutants.log`):
**21 named, 21 red.** CB-3's own: `no_level`, `old_site_again`, `sea_kept`, `early_sea_kept`, `anchor_map_width`,
`anchor_window_energy`, `gate_reads_anchor`, `anchor_ungated`, `env_on_unlevelled`, `floor_unlevelled`,
`ground_floor_dropped`, `sea_not_coast`; CB-2's join mutants re-pointed at the split functions: `metre_unscaled`,
`core_always`, `ground_on_raw0`; **CB-2's survivor `ground_unused`, now red** (the ground test above: the ground lost a
stamp on 0 cells); and the earlier engine mutants whose tests CB-3 touched: `causal_not_passed`,
`summit_fit_swapped`, `world_own_grid`, `causal_unfiltered`, `zone_not_passed`. Two had to be re-run after their
literal matched the doc comment that names it as well (`sea_kept` before the run; `ground_unused` in a second pass).

Green: `python -I cartalith-native/tools/par_test.py` on this tree over `origin/main` at `8fa70252`: **OK, 7 452 passed, 0 failed, 230 ignored, 81 binaries**, doctests 1 passed and 2 ignored, wall 1 845 s (the machine shared with another agent's Godot run).
## 9. Item 4: the type-end plunge (seed 31337)

CB-2 measured 31337's belt at a 120 m mean crest against a 3 516 m aim and CB-S1 52 km. Of its margins, plates 3-8
carry a mean crest of 3 103 m; plates 8-13 carry 119.7 m against an aim of 3 516.5 m over 562 cells (the harness's
`MRB ... margin` lines). That margin is 51 % arc and 9 % collision along its length, and `causal_sections` plunges the
crest over the section's width wherever the boundary type stops being a collision, so almost all of it is plunge. Smoothing the type along the margin does not help:
`mean_within` already averages the type over the section, and the margin is mostly arc. The fix is to type the
margin on the planet (one type per planet margin, as its length already is), which is CB-4's tier work or a row of its
own, not small. Recorded, not fixed; CB-S1 stays 52 km on 31337.

## 10. What is left, and what is the owner's

- **The ground's scale under a causal belt** (sections 4 and 5): the remap's fixed top is now the highest land with no
  belt (31337's north edge), the plains stand above the belt-free world's (B13b), and the ground under the belts
  stays high (CB-S2, B7, B10, B11). Two candidate changes, neither built nor measured here: normalise `S0` on the
  stamped field's range (the scale f1 reads it at), or give the remap a top that is not the ground's own highest cell
  on a belt map. Either changes what CB-3's levelling means, so it is a design choice for the owner or CB-4's lane.
- **The anchor (section 11.8, O3)**: its early kill trips where Ruling KF's gate is shut (frozen land at 800 km 12.7
  -> 20.2 %). Keep it until CB-4 replaces the stamps, or take the fallback (the map's own anchor).
- **Ruling KI's guide on belt maps** (29 % at 3 200 km, against about 15 %): the levelling lifts the ground under the
  belts under Ruling IL's share now that it is unprotected.
- **Item 4**: type each margin on the planet (CB-4 or a row of its own).
- **x16 at 800 km** is smoother than f1's: Ruling KN's smooth flanks until CB-8.

## 11. Reproduce

Worktree and target outside the repository (`C:/cw`), scratch APPDATA and `CARTALITH_CONFIG_PATH` set, release
harnesses copied out before measuring:

```
cargo test --release -p cartalith-godot --test mrb_belts --test coast_detail --lib --no-run
MRB_ARMS="f1;c0" MRB_WORLDS=region3200 MRB_SEEDS=12345,31337,4242,810621,71077345 MRB_FRAME_SEEDS=<same> \
  MRB_FIELDS=<fields> MRB_OUT=<frames> <mrb_belts.exe> measure_multi_ridge_belts --ignored --nocapture
  (and region800 / 123456; world40k with frames 12345,4242; MRB_ARMS=w1 for the belt-free world)
KI_ARMS="off/earth;ii/earth;ki/earth;off/earth/causal;ii/earth/causal;ki/earth/causal" KI_WIDTHS=800,1200,2400,3200,40075 \
  <cartalith_godot lib tests.exe> measure_frozen_ki --ignored --nocapture --test-threads=1
COAST_ARMS="k1;f1" COAST_WORLDS=region800,region3200,world40k COAST_SEEDS=12345,4242,71077345 <coast_detail.exe> \
  measure_coast_detail --ignored --nocapture      (each binary; timing: COAST_ARMS="f1;c0;f1;c0;...")
python -I ../causal-belts-cb2-2026-12-14/tools/cb2_measure.py <fields> <out.json>      # CB-S1, CB-S2, B10, B11
python -I ../causal-belts-cb2-2026-12-14/tools/cb2_lines.py <harness logs>             # CB-C2 (a), CB-C4 (b)
python -I ../mountain-belt-br2-2026-12-13/tools/br2_measure.py <fields> <out.json>     # B6, B7
python -I ../mountain-belt-br3-2026-12-14/tools/br3_measure.py <fields> <out.json>     # B1-B5
python -I ../causal-belts-cb0-2026-12-14/tools/br4_measure.py <fields> <out.json> region   # basins
python -I ../br1-coast-detail-2026-12-13/tools/coast_metrics.py port <fields> <out.json>  # coast D
python -I tools/cb3_bars.py <bars dir>              # the table, from base_*.json (CB-2) and new_*.json (CB-3)
python -I tools/cb3_split.py <fields> <stem>...     # B13a-c (w1 dumps in the same folder)
python -I tools/cb3_real_medians.py <dl dir> 800 512 8   # B13c's 800 km span (3200 2048 6 for 3 200 km)
python -I tools/cb3_ki_table.py harness/ki_116.log harness/ki_116_fix.log
python -I tools/cb3_sheets.py <CB-2 frames> <CB-3 frames> sheets
python -I tools/mutants.py [name ...]               # alone, after the measurements
```
