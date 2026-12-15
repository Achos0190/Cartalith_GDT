# CB-3b of the causal belt pipeline: the ground read at the stamped field's scale (2026-12-15)

Owner Ruling KP (2026-12-15, `LARGE_ITEM_RULINGS.md`): (a) keep the planet unit anchor; (b) normalise the belt-free
ground `S0` over the stamped field's range, the range the map had with its old mountains, so the plains keep today's
heights, then re-measure B13b, B7, B10, B11 and Ruling KI's guide. Everything stays behind `tect.belt_causal`, off in
the app and in the parity defaults; the switch-off arm is bit-identical (section 3).

Arms, as in CB-3's README: **f1** the switch off (the app: BR-2 and BR-3's belts through Ruling KF's gate); **c0** the
switch on; **w1** BR-2's zones off, the belt-free world with the old collision and ocean-continent stamps that bar
B13b compares with. CB-3 is `99a25cd1` (CB-3's code; the commit after it changed only the rulings), CB-3b this tree.

Contents: 1 what was built; 2 the ablation, run first; 3 the switch-off arm; 4 bars; 5 the north edge; 6 section
11.6's table and section 11.8's early kills; 7 frames; 8 tests and mutants; 9 B13a on 31337, diagnosed; 10 what is
left; 11 reproduce.

## 1. What was built

- `belt::ground_field(raw0, under, sea_share, top)` takes `top`, the highest value of the stamped field, and reads
  each cell on land in `S0` as `c0 + (1 - c0) (u - coast) / (top - coast)`: its height above the coast over the
  stamped field's height above the coast, with `c0` the coast's level in `normalize_field(raw0)`'s units. Sea cells
  keep `normalize_field(raw0)`, so the coast and the sea level the ground is levelled against do not move. The floor
  (a stamp taken off never sinks land under `COAST_FLOOR_SHARE` of its `S0` height) is read at the same scale. A `top`
  under `S0`'s own top counts as `S0`'s, so the ground is never stretched past its own range; at `S0`'s own top the
  map is CB-3's exactly.
- `tectonic_substrate` computes `stamped_top` before the collision and ocean-continent polylines are dropped:
  `compute_height` over `build_orogeny_field` with every polyline, smoothed as the stamped world smooths it, its
  maximum. It is computed only where the switch is on and the gate open (the causal branch's condition), so the switch
  off computes nothing more. The stamped field is the w1 world's own raw height (a debug print checked its top
  against w1's raw maximum, 1.4752 on 123456 and 1.5075 on 4242 at 160 x 102, before it was removed).
- The levelling, the envelope, the anchor (kept, Ruling KP (a)) and the sea level are CB-3's, unchanged.

Ponytail: one argument, one maximum, one linear map; no new switch.

## 2. The ablation, run first (Ruling KP's brief: "confirm the cause before building")

CB-3 inferred the cause of B13b's failure from the code: `S0` normalised on its own range, whose top is no longer a
stamped crest, carried into metres by Ruling IL's keep share. Two ablations: (a) on CB-3's own binaries, run before
CB-3b's were built; (b) on one build that could read the ground at either scale (a temporary switch, removed):

**(a) The finished worlds, CB-3's code** (`mrb_belts` at 2 048 cells, `tools/cb3b_split.py`; each switch-on arm
against w1 with the same levelling switches, so a difference is the ground's, not the levelling's). B13b, the median
of land with no belt (`E` under 1 m) against the same cells of w1, within 15 %:

| CB-3's levelling | 12345 | 31337 | 4242 | 71077345 | 810621 | 800 km 123456 |
|---|---|---|---|---|---|---|
| the app's (Rulings IH, II, IL, KI) | +6 % | +33 % | +53 % | +19 % | +71 % | +139 % |
| Ruling IL's keep share off (`+nil`) | -3 % | +10 % | -12 % | -13 % | +23 % | +46 % |
| no levelling (`+nh`) | +26 % | +62 % | +223 % | +78 % | +231 % | +420 % |
| the map's own anchor (`+ma`) | | | | | | +87 % |
| the map's own anchor, IL off (`+ma+nil`) | | | | | | +57 % |
| the map's own anchor, no levelling (`+ma+nh`) | | | | | | +179 % |

Read: with no levelling the plains stand 26-231 % above the belt-free world's at 3 200 km. That is the stretch, and
it is there before the levelling. Rulings IH and II's remap takes most of it back (it only lowers land above its
target median), and Ruling IL's keep share, a quarter of each cell's own height, carries the rest into metres: with
that share off, B13b is -13 to +23 %. **CB-3's inference is confirmed**. At 800 km the planet anchor carries part of
the gap (+139 % -> +87 % with the map's own anchor) and the stretch carries the rest.

**(b) The ground itself, before the levelling** (a probe at 1 024 x 656 cells, 3 200 km, no levelling, removed before
commit): the median height above the coast, as a share of the land range, of the causal ground against the w1
world's substrate field on the same cells (land with no zone and no envelope):

| | 123456 | 4242 | 810621 | 31337 | 12345 | 71077345 |
|---|---|---|---|---|---|---|
| CB-3 (`S0`'s own range) | +116 % | +146 % | +119 % | +106 % | +85 % | +73 % |
| CB-3b (the stamped field's range) | +1 % | -2 % | -8 % | -0 % | +1 % | -5 % |

So `S0`'s own range doubled the plains' scale before anything else ran, and reading it at the stamped field's scale
removes it. This became the engine test `belt_causal_reads_the_ground_at_the_stamped_scale` (section 8), on 320 x 205
cells (seed 4242: +6.4 % as built, +218 % at CB-3's scale). At 512 and 320 cells the stamps (sized in cells) cover
more of the window and the spread widens (-17 to +25 %); the 160 x 102 grids CB-3's engine tests use are too coarse
to read B13b at all.

**(c) CB-3b's own ablation** (the same arms on this tree; B13b against w1 with the same levelling):

| CB-3b, levelling | 12345 | 31337 | 4242 | 71077345 | 810621 | 800 km 123456 |
|---|---|---|---|---|---|---|
| the app's | -3 % | -7 % | +1 % | -7 % | **+25 %** | **+67 %** |
| Ruling IL's keep share off (`+nil`) | -4 % | +6 % | -1 % | -7 % | +25 % | +62 % |
| no levelling (`+nh`) | -3 % | -20 % | +4 % | -7 % | +25 % | +82 % |
| the map's own anchor (`+ma`) | | +1 % | | | **0 %** | **-3 %** |
| the map's own anchor, IL off or no levelling | | | | | | -3 %, -3 % |

The levelling no longer moves the plains against the belt-free world (the three rows agree within a few points on
four seeds), and what is left on 810621 and at 800 km is the planet anchor and nothing else: 810621's anchor is 8 459
m against the map's own 6 832 m (+24 %), and with the map's own anchor B13b reads 0 % there and -3 % at 800 km. That
anchor is the one Ruling KP (a) keeps, so those two failures are the owner's accepted cost, not CB-3b's (section 10).

## 3. The switch-off arm is bit-identical

By control flow: `stamped_top` is `Some` only where `tect.belt_causal` is on and Ruling KF's gate open, and only the
causal branch reads it; `ground_field` runs only there. Measured on the final build: `coast_detail`'s height digests,
arms `k1` and `f1` at 800 km, 3 200 km and the planet on seeds 12345, 4242 and 71077345, **18 of 18 equal to CB-3's**
(`harness/id_new_coast.txt` against `../causal-belts-cb3-2026-12-14/harness/id_new_coast.txt`); `mrb_belts`' `f1`
height and zone dumps on 3 200 km 31337 and 800 km 123456 byte-equal to CB-3's (`cmp`, 4 of 4).

## 4. Bars (f1 / CB-2 / CB-3 / CB-3b)

3 200 km seeds in the order 12345, 31337, 4242, 71077345, 810621; the planet the same five; 800 km 123456; `mrb_belts`
at 2 048 cells (1 024 on the planet). f1, CB-2 and CB-3 are CB-3's own measurements (`../causal-belts-cb3-2026-12-14/bars/`),
CB-3b this tree's final build (`bars/new_*`). Full table: `bars/table.md` (`tools/cb3b_bars.py`); B13 from
`tools/cb3b_split.py` (`bars/split_*.jsonl`). Bold where CB-3b moves a pass count.

| Bar (band) | f1 | CB-3 | **CB-3b** |
|---|---|---|---|
| **B13a** land share against f1 (within 0.005) | - | +0.0019 +0.0040 -0.0007 +0.0000 -0.0033 (5/5); 800 -0.0020; planet within 0.0002 | +0.0006 **+0.0081** -0.0007 +0.0036 -0.0028 (**4/5**); 800 -0.0019; planet within 0.0009 (5/5). 31337: section 9 |
| **B13b** land with no belt against w1 (within 15 %) | - | +6 +33 +53 +19 +71 % (1/5); 800 +139 %; planet +49 +20 +30 +52 +10 % (1/5) | -3 -7 +1 -7 **+25** % (**4/5**); 800 **+67 %**; planet -1 +1 +1 +1 -0 % (**5/5**). Both failures are the planet anchor (section 2 (c)) |
| **B13c** land median where `E` is 20 % of land or more (224-1 006 m; 800 km 314-3 073 m) | - | n/a, **1 021** 785 883 588 m (3/4); 800: 1 260 m | n/a, 722 503 657 410 m (**4/4**); 800: 814 m (in) |
| **CB-S1** section (150-300 km) | 502 567 645 441 448 (0/5); 800: 241; planet 411 333 333 411 411 (0/5) | 248 52 302 328 259 (2/5); 800: 191; planet 274 254 274 294 274 (5/5) | the same: CB-3b does not touch the sections |
| **CB-S2** crest over summits, finished (0.5-0.7) | 0.88 0.49 0.73 0.87 0.89 (0/5); 800: 0.72; planet 0.59 0.91 0.43 0.54 0.77 (2/5) | 0.74 0.31 0.78 0.84 0.78 (0/5); 800: 0.71; planet 0.58 0.76 0.40 0.62 0.68 (3/5) | **0.69** 0.25 0.50 0.82 0.73 (1/5; 4242 0.497, just under); 800: **0.51 (in)**; planet **0.46** 0.76 0.41 0.58 0.74 (**1/5**) |
| **B6** width at half relief (90-220 km), pooled collision | 180; 800: 288; planet 176 | 148; 288; 117 | 153; 293; 117 |
| **B7** slope (at most 55 m/km), pooled collision | 64; 800: 73; planet 34 | 105; 131; 50 | **77; 113**; 51 |
| **B10** planet land above 2 km (4-8 %) | 7.4 6.4 3.9 6.9 5.5 (4/5) | 18.5 6.7 4.3 18.2 9.8 (2/5) | 6.9 5.4 **2.7** 6.3 8.0 (**4/5**) |
| **B10** above 4 km (at most 3 %) | 3.0 4.5 1.6 3.3 3.9 (2/5) | 5.1 2.7 1.2 5.1 3.5 (2/5) | 1.3 1.2 0.9 0.8 2.3 (**5/5**) |
| **B11** largest body above 2 km (at most 6 M km^2 and 8 000 km) | 7.8/16 040, 3.0/7 236, 3.9/12 825, 9.7/15 487, 8.7/20 280 (1/5) | 30.5/27 195, 4.5/4 430, 2.0/7 273, 24.2/16 264, 15.6/16 580 (2/5) | 6.4/15 572, 3.4/3 383, 1.3/6 315, 8.6/14 383, 12.4/16 163 (2/5) |
| B11 bodies of 0.25 M km^2 or more (at least 3) | 4 3 3 2 1 (3/5) | 4 3 4 2 1 (3/5) | 4 3 4 2 2 (3/5) |
| land median, all land (m) | 435 726 563 603 414; 800: 508; planet 528 956 445 515 810 | 504 1 021 785 883 588; 1 260; 769 1 143 590 789 975 | 462 722 503 657 410; 814; 510 960 459 525 891 |
| belt land less `E` where `E` over 1 km, median (m) | - | 1 364 245 2 832 882 2 905; 800: 588; planet 1 547 661 746 1 771 1 564 | 1 123 113 1 159 593 1 272; 800: 364; planet 584 429 254 741 1 217 |
| CB-S2 on `E` alone | - | 0.53 0.22 0.60 0.77 0.62 (3/5) | the same (CB-3b does not touch `E`) |
| B1 fold coherence (0.10-0.45) | 0.33 0.35 0.39 0.56 0.44 (4/5) | 0.59 0.39 0.60 0.68 0.59 (1/5) | 0.61 0.37 0.70 0.70 0.65 (1/5) |
| B2 crests per 50 km (3-6) | 3 3 3 3 3 | 4 5 4 3 4 (5/5) | 4 5 4 3 4 (5/5) |
| B3 ridge p90 (35-70 km) | 58 38 94 95 74 (2/5) | 79 38 72 66 53 (3/5) | 76 41 88 70 54 (3/5) |
| B4 ridge ends per 100 km (6-12) | 8.8 11.1 5.6 5.5 7.5 (3/5) | 6.3 11.9 6.9 7.2 9.8 (5/5) | 6.4 11.5 **5.7** 6.8 9.0 (**4/5**) |
| B5 crest spacing (5-12 km) | 9.4 9.4 10.9 12.5 9.4 (4/5) | 9.4 7.8 9.4 9.4 9.4 (5/5) | 9.4 7.8 7.8 9.4 9.4 (5/5) |
| Closed basins over 25 km^2 in the belt | 24 61 41 54 13 (193) | 2 5 6 5 6 (24); 800: 3 | 3 7 8 2 0 (20); 800: 2 |
| Coast D (Earth 1.01-1.27) | 1.172 1.135 1.209 1.114 1.233; 800: 1.134 | 1.183 1.209 1.233 1.141 1.244 (5/5); 800: 1.137 | 1.186 1.198 1.234 1.145 1.237 (5/5); 800: 1.138 |
| **CB-T** time (at most 1.5 times f1) | - | 0.96-1.03 | **1.00-1.12** (median of 5, f1 and CB-3b interleaved, nothing else running: 3 200 km 12345 1.01, 4242 1.00; 800 km 1.05; planet 1.12, the stamped field's extra orogeny pass; `harness/time_*.txt`) |

**What CB-3b fixes.** The plains: B13b 1 -> 4 of 5 at 3 200 km and 1 -> 5 of 5 on the planet (within 1.3 %), the
only failures the planet anchor's. The planet's heights: B10 above 2 km 2 -> 4 of 5 and above 4 km 2 -> 5 of 5, B11's
largest bodies 30.5 and 24.2 -> 6.4 and 8.6 M km^2 (12345 and 71077345). B13c 3 -> 4 of 4. B7 at 3 200 km 105 -> 77
m/km and at 800 km 131 -> 113. The belt land less `E` falls on every map (planet 0.7-1.8 -> 0.25-1.2 km). CB-S2 at
800 km comes into the band (0.51).

**What still fails, with numbers, not bent:**

1. **B13a on 31337: +0.0081** (CB-3 +0.0040; band 0.005). Diagnosed in section 9: the sea level's 2 000-bin
   histogram, not the ground; section 11.8's kill row for B13a trips there.
2. **B13b on 810621 (+25 %) and at 800 km (+67 %)**: the planet anchor (section 2 (c)), kept by Ruling KP (a).
3. **CB-S2 1 of 5 at 3 200 km and 1 of 5 on the planet** (CB-3: 0 and 3). CB-S2 is the crest's mean over the
   summits' 99.9th percentile. On 3 200 km 4242 (0.497) and planets 12345 (0.46) and 4242 (0.41) the crest's mean
   now falls under half the summits': the ground under the crest is lower and the summits are `E`'s, the reverse of
   CB-3's problem. 0.82 and 0.73 on 71077345 and 810621 stay over the band; `E` alone reads 0.77 and 0.62 there.
   CB-S2 belongs to the envelope's shape (CB-2) and the tiers (CB-4).
4. **B7 at 3 200 km (77 m/km) and 800 km (113 m/km)** against 55 (f1: 64 and 73): lower than CB-3's 105 and 131, still
   steeper than f1's. The envelope is narrower than BR-2's section (B6 153 against f1's 180 km) and the flank is the
   envelope's (CB-2), not the ground's.
5. **B10 on planet 4242 (2.7 % above 2 km, under 4 %)** and **B11 on 12345, 71077345 and 810621** (6.4, 8.6 and
   12.4 M km^2, all over 8 000 km long; f1 7.8, 9.7 and 8.7): 4242 is now lower than f1 (3.9 %), and B11 fails on
   the same three seeds on f1 (f1 1 of 5 by length).
6. **B1 1 of 5 and B4 4 of 5**: B1 is CB-0's failure (the gullies' removal, Ruling KN, judged at CB-8); 4242's B4
   moves 6.9 -> 5.7 ridge ends per 100 km.

## 5. The north edge (seed 31337)

Land median in rows 0-100, and rows 100-240, at 3 200 km: f1 813 / 564 m; w1 (the belt-free world) 1 221 / 909 m;
CB-2 1 495 / 1 144 m; CB-3 1 908 / 1 389 m; **CB-3b 1 256 / 953 m**. It falls by 650 m, two thirds of the way from
CB-3 to f1, and stops at the belt-free world's own level (+3 % of w1's), which is where Ruling KP (b) puts it: the
plains keep the heights they had with the old mountains. f1 stands lower because BR-2 and BR-3's belts are in the
field its levelling reads, not because the edge is a belt artefact. With the map's own anchor (`+ma`) the edge reads
1 405 m (that anchor is 8 423 m against the planet's 7 056 on this seed). At x1 the north band is still pale, a cold
upland at about 1.2 km, narrower than CB-3's white strip (section 7).

## 6. Section 11.6's table on the `ki` arm, and section 11.8's early kills

`peak_refit_harness::measure_frozen_ki`, the switch-on arms of the final build (`harness/ki_cb3b.log`) against CB-3's
switch-off arms (`../causal-belts-cb3-2026-12-14/harness/ki_116.log`, unchanged by section 3's identity); table
`bars/table_11_6.md` (CB-3's `cb3_ki_table.py`). Paired moves, switch off -> on, seed by seed, median (min..max) over
the five seeds, on the app's arm (`ki`), CB-3 in brackets:

| Width | land median | frozen land | desert | savanna | lake cells | Ruling KI's guide (ki over ii, frozen) off / on |
|---|---|---|---|---|---|---|
| 800 km | +127 m (+98..+198) [+127] | +7.4 points (+4.4..+8.8) [+8.0] | -0.3 | -0.2 | -23 | +0 % / +1 % [+1 %] |
| 1 200 km | +118 m (+48..+178) [+118] | +5.2 points [+5.2] | -1.5 | -0.1 | -6 | +2 % / +2 % [+2 %] |
| 2 400 km | +56 m (-687..+143) [+56] | +0.3 points (-18.7..+3.1) [+1.9] | +0.0 | -0.1 | -6 | +0 % / +7 % (+0..+22) [+7 %] |
| 3 200 km | +113 m (-452..+219) [+274] | -9.9 points (-19.3..+5.3) [-8.0] | +3.8 | +0.0 | +16 [+150] | +0 % / **+9 %** (+5..+85) [+29 %] |
| planet | +59 m (+14..+78) [+146] | +1.3 points (-1.6..+5.2) [+1.9] | -0.6 | -0.3 | +6 | +7 % / +7 % |

- **Ruling KI's guide on belt maps** (frozen land on `ki` about 15 % above `ii`'s): 3 200 km +9 % (median; +5 to +85
  %, one seed far out), against CB-3's +29 %; the planet +7 %. The median meets the guide.
- **Ruling IH** (`ii` arm, land median 420.5 m): 459 m at 3 200 km and 448 m on the planet with the switch on (CB-3
  472 and 449); the belt's land is `L + E` and never levelled (Ruling KJ's belt-map target is B13c, section 4).
- **Ruling KJ and the land median**: the `ki` arm's median of all land with the switch on rises 56-127 m at 800-2 400
  km (the gate is shut on most of those windows, so the anchor is the move) and 113 m at 3 200 km (CB-3: 274 m).
- **Lakes** (Ruling II): at 3 200 km +16 cells against CB-3's +150.

Section 11.8's early kills, re-read:

| Kill row | CB-3 | CB-3b |
|---|---|---|
| The levelling move (the anchor): frozen land or the land median leaves the accepted bands | tripped (800 km frozen land 12.7 -> 20.2 %) | the same at 800 km (12.7 -> 20.2 %, the gate shut, the anchor scaling the stamps); **kept by Ruling KP (a)** |
| The sea level: B13a over 0.005 (fallback, the level after the volcanoes, already taken in CB-3) | held | **trips on 31337** (+0.0081): section 9 |
| Tapers move coasts: coast D | in BR-1's range | in range (5 of 5 at 3 200 km; the planet as f1) |
| Cost: CB-T over 1.5 | 0.96-1.03 | 1.00-1.12 |

## 7. Frames, opened and judged

`sheets/`: f1, CB-3, CB-3b side by side at x1, x4 and x16 (`tools/cb3b_sheets.py`), one sheet per framed world and
the five 3 200 km seeds at x1 together. Looked at, each one:

- **Planet 12345 (`sheet_planet_s12345.jpg`)**: the fix is plainest here. CB-3's broad pale highland either side of
  a thin crest is gone: at x4 the ridge stands on the orange plains as f1's does, and at x16 it is a narrow snowy
  crest on the plains, thinner than f1's. The interior lake is back to f1's size.
- **Planet 4242**: no visible change from CB-3 or f1 at any zoom.
- **3 200 km, five seeds at x1 (`sheet_3200km_x1_all_seeds.jpg`)**: the plains read as f1's in colour on every seed.
  On 31337 the north band is narrower and greyer than CB-3's white strip but still pale (section 5), and the low
  islands at the east edge are larger than CB-3's (the extra land of section 9).
- **810621**: at x4 the belt is narrower than f1's and its north-west tip is green lowland; at x16 the core is
  smoother than f1's and its flanks less gullied (Ruling KN's, judged at CB-8).
- **800 km 123456 (`sheet_800km_s123456.jpg`)**: at x1 the eastern lowland is green as f1's, where CB-3's was olive.
  At x4 and x16 the belt is lower and smoother than CB-3's: fewer deep valleys, scattered ice patches on an
  undulating upland. Worse than f1 at x16, and a little softer than CB-3; the gullies' absence is Ruling KN's, and the
  lower relief is the ground falling to the plains' scale, which is what Ruling KP (b) asked for.

## 8. Tests and mutants

New: `belt::tests::the_ground_reads_at_the_stamped_scale` (terrain: the stamped scale on a ten-cell field, the clamp
at `S0`'s own top, the floor at the same scale) and `tests::belt_causal_reads_the_ground_at_the_stamped_scale`
(engine: on 3 200 km 4242 at 320 x 205 cells, no levelling, the plains' median share of the land range within 15 % of
the belt-free world's substrate on the same cells; +6.4 % as built). Changed, with the reasons in their doc comments:

- `belt_causal_levels_the_ground_before_the_envelope`: B13a's bound 0.002 -> 0.0015 (as built +0.0002 and -0.0010,
  with `S0`'s level kept -0.0020 and -0.0023: CB-3b's lower ground moved both closer, and 0.002 left `sea_kept` dead
  on its bound); (d)'s bound 80 -> 30 m (as built 432 m levelled, 429 m finished; the old site run again, 356 m:
  under 80 m, so `old_site_again` survived the first run and the bound was set between the two).
- `belt_causal_moves_only_belts_drawn_in_zones` (CB-0's): it read the mean change the relief stage makes on the drawn
  zones (at least 40 m less with the switch). At CB-3b's scale the two means cancel (-554.9 m without the switch,
  -553.1 m with it; -618.8 m at CB-3's scale), because the dissection cuts deeper where the ground stands higher and
  the mean mixes it with the lift. It now reads the share of zone land the relief stage raises by over 100 m, which
  only the lift and the gullies make: 0.028 with the switch against 0.059 without (bound: under 0.7 times).
- `the_envelope_joins_in_metres_and_keeps_the_sea` and `the_envelope_stands_on_the_levelled_ground` pass `top` (the
  field's own top: CB-3's scale, which they pin) and name the re-pointed literals.

**27 named mutants, 27 red** (`tools/mutants.py`, `harness/mutants.log`), each an exact literal replaced in the
source, its guard test run, the file's bytes restored after each and the two files hash-checked after each batch:

- CB-3b's six: `top_own_range` (the span on `S0`'s own top: terrain test, cell 9 reads 1 against 7/9) and
  `top_own_range_eng` (the engine test, +218 %); `top_unclamped` (the span on `top` alone: cell 9 1.44 against 1);
  `floor_own_scale` (the floor on `S0`'s scale: cell 6 0.583 against 0.569); `top_not_passed` (`f32::NEG_INFINITY`
  for `top` in `tectonic_substrate`: +218 %); `stamped_without_stamps` (the stamped field built from no polylines:
  +218 %).
- CB-3's 21, re-run because CB-3b rewrote `ground_field` and touched their tests: all red, `ground_floor_dropped` and
  `ground_on_raw0` with re-pointed literals; `old_site_again` survived the first run under the 80 m bound and is red
  under 30 m (above); CB-0's `causal_unfiltered` (0.028 against 0.019: 1.47 times) and `zone_not_passed` (0.057
  against 0.059: 0.97 times) are red under the raised-share reading.

`par_test.py`: 7 454 passed, 0 failed, 230 ignored, 81 binaries (CB-3: 7 452; the two new tests).

## 9. B13a on 31337, diagnosed

A probe (removed before commit) printed the land share at the sea solve and on the finished world, at 2 048 cells:

| 3 200 km | f1 at the solve / finished | CB-3b at the solve / finished |
|---|---|---|
| 31337 | 0.3004 / 0.3016 | **0.3073** / 0.3097 |
| 71077345 | 0.3015 / 0.3034 | 0.3039 / 0.3070 |
| 12345 | 0.3007 / 0.3045 | 0.3013 / 0.3051 |

The archetype promises 0.3000. On 31337 the solve itself lands 0.0073 over it, and the later stages add 0.0024 (f1:
0.0012). The solve is the reference's `apply_world_structure_sea_level` (Ruling DB's early level, on the field after
the volcanoes): a 2 000-bin histogram over the field's range, returning the lower edge of the bin where the sea's
count is reached, so the whole bin holding the coast goes to land. A bin is about 11-14 m at these maps' `peak_m`, and
CB-3b's plains, read lower, put more of the map just above the coast (land within one bin of the sea, finished:
1.6 % of the map on 31337 against f1's 1.2 %). So **B13a's failure is the solve's resolution, exposed by lower plains,
not the ground's scale**. Not changed here: the solve is golden-pinned for the switch-off path, and a causal-path solve
on an exact order statistic (as `belt::coast_level` already takes `S0`'s) is a behaviour change outside Ruling KP. It
is the obvious candidate if the owner wants B13a held on this seed (section 10).

## 10. What is left, and what is the owner's

- **The planet anchor's cost**, accepted by Ruling KP (a): B13b +25 % on 810621 and +67 % at 800 km, and section 11.8's
  frozen-land kill at 800 km. Measured, not changed.
- **B13a on 31337** (+0.0081): the sea solve's bin (section 9). Either an exact order statistic for the level under
  the switch (small; CB-4 or a row of its own), or accept it as a resolution effect. The owner's.
- **CB-S2, B7 and B6** are the envelope's and the tiers' (CB-2, CB-4); **B1** and the x16 smoothness are Ruling KN's
  (CB-8). CB-3b does not move `E`.
- Next in the pipeline: CB-4.

## 11. Reproduce

As CB-3's README section 11, with this lane's tools. Worktree and targets under `C:/cw`, scratch APPDATA and
`CARTALITH_CONFIG_PATH` set, the release harnesses copied out before measuring:

```
cargo test --release -p cartalith-godot --test mrb_belts --test coast_detail --lib --no-run
MRB_ARMS="c0" MRB_WORLDS=region3200 MRB_SEEDS=12345,31337,4242,810621,71077345 MRB_FRAME_SEEDS=<same> \
  MRB_FIELDS=<fields> MRB_OUT=<frames> <mrb_belts.exe> measure_multi_ridge_belts --ignored --nocapture
  (and region800 / 123456; world40k, frames 12345,4242; f1 and w1 from CB-3's binaries, byte-equal here)
  ablation arms: c0+nil, c0+nh, c0+ma, c0+ma+nil, c0+ma+nh (and w1+nil, w1+nh for their references)
KI_ARMS="off/earth/causal;ii/earth/causal;ki/earth/causal" KI_WIDTHS=800,1200,2400,3200,40075 \
  <cartalith_godot lib tests.exe> measure_frozen_ki --ignored --nocapture --test-threads=1
COAST_ARMS="k1;f1" COAST_WORLDS=region800,region3200,world40k COAST_SEEDS=12345,4242,71077345 <coast_detail.exe> \
  measure_coast_detail --ignored --nocapture      (timing: COAST_ARMS="f1;c0;f1;c0;f1;c0;f1;c0;f1;c0", alone)
python -I ../causal-belts-cb2-2026-12-14/tools/cb2_measure.py <fields> <bars>/new_cb2.json "*_c0"
python -I ../mountain-belt-br2-2026-12-13/tools/br2_measure.py <fields> <bars>/new_br2.json "*_c0"
python -I ../mountain-belt-br3-2026-12-14/tools/br3_measure.py <fields> <bars>/new_br3.json "*_c0"
python -I ../causal-belts-cb0-2026-12-14/tools/br4_measure.py <fields> <bars>/new_br4.json region
python -I ../br1-coast-detail-2026-12-13/tools/coast_metrics.py port <fields> <bars>/new_coast.json
python -I tools/cb3b_bars.py ../causal-belts-cb3-2026-12-14/bars <bars>
python -I tools/cb3b_split.py --f <CB-3 fields>:f1 --pair <fields>:c0,<CB-3 fields>:w1 <stem>...
python -I ../causal-belts-cb3-2026-12-14/tools/cb3_ki_table.py ../causal-belts-cb3-2026-12-14/harness/ki_116.log harness/ki_cb3b.log
python -I tools/cb3b_sheets.py <CB-3 frames> <CB-3b frames> sheets
python -I tools/mutants.py [name ...]               # alone, after the measurements
```
