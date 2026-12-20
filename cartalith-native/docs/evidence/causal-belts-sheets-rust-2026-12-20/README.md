# CB-6's thrust sheets on wide bare flanks, in Rust (2026-12-20)

The engine now builds step 5b of `MOUNTAIN_BELT_REALISM_STUDY.md` section 11.10, "Thrust sheets on wide bare flanks: the
build specification" (S1-S9, "Where it goes", the bars, "Outside the belts", "Determinism"). Owner Ruling LA (e), (o) and
(p) apply: sheets on forearc ground are a subaerial accretionary prism. It runs behind a new hidden switch,
`tect.belt_sheets`, off at both boundaries, read only where `tect.belt_causal` and `tect.belt_folds` are both on.

**Result:**

- **The Rust sheet ground is the prototype's.** On the same stage-3 dump, the Rust mask agrees with `sheets.ground` on
  99.57-100 % of the union, on every one of the 12 worlds that has sheet ground (bar S1, at least 99 %). The other 3 worlds
  have none, in either.
- **Most bars are met on all 15 worlds.** No sheet stands on fold ground, at or under the 10 m toe, on the sea, or off its
  ground. CB-F1, CB-C2 (b) and CB-C3 read 0 everywhere. B13a moves at most 0.00005 and B13b at most 0.01 %. CB-F2 on the
  sheet crests is 0.955-1.000.
- **Two bars are not met as written, on worlds the specification's prototype figures did not cover:**
  - **Forelimb** is 0.951 and 0.991 on seed 12345 at 3 200 and 1 600 km. The prototype on the same dumps reads 0.98 and
    1.126. Every other world reads 1.349-1.519.
  - **CB-R4** is +1 on 1 600 km 31337: a lake basin of 257 km² on zone-NONE ground is split in two by a sheet. The
    basins' area falls.

  Both are in section 4. **The owner restated both bars the same day** (Ruling LA (t), (u), (ad)): read under them, every
  world but 12345 passes, and 12345 is judged by eye on the frames (section 4, first part).
- **Three guards added after the verifier** (2026-12-20, section 6): S8's reach of 1.3 half-widths, S9's higher-wins
  join of folds and sheets, and S1's wrap on a world map. Each was invisible to the tests before; each mutant is now red
  alone.
- **Nothing changes with the switch off.**
  - The 18 `coast_detail` digests are identical to the base commit's and to CB-6's committed file.
  - The folds-only `c0` arm's 105 dumps at 3 200 km are byte-identical to the base build's.
  - The folds' own field and axes are bit-identical with the sheets on (unit test).
- **The frames were opened and are described** in section 5. The sheets read as long, strike-parallel ridges on the
  formerly smooth flanks, with trunk rivers running along strike between them. Cut lenses at the clip are visible at x4.
- **Every mutant was run alone on a fresh build:**
  - unit mutants: 21 of 21 killed (section 6);
  - world mutants: each of the specification's 12 turns its bar red (section 7). For B13 it is the structural clause
    that turns red.

## 1. What was built

- **`crates/cartalith-terrain/src/belt/structure/flank.rs` (new): S1-S3**, `flank::sheet_ground`. In order:
  - the margins: 8-connected pieces of COLLISION and SUBDUCTION_OC, at least `MARGIN_MIN_CELLS`;
  - each piece's geodesic arc length (Dijkstra) and normals (the principal axis within max(6 cells, 75 km));
  - each belt cell's nearest margin cell, found with a 2-d tree and the east-west wrap on a world;
  - the divide per 50 km station: numpy's median over the cells at or above `DIVIDE_TOP` of the station's highest,
    `np.interp` between stations;
  - own ground, connected through the piece's cells;
  - the half-width per station and side: numpy's 98th percentile, interpolated at `s/50 - 0.5`;
  - the folded share per flank (`BARE_SHARE`);
  - the S3 mask.

  numpy's `median`, `percentile` (with `_lerp`'s branch) and `interp` are written out and tested against numpy's values.
- **`structure.rs`:**
  - step 5b is a second `whalebacks` call with a `Pass`: its own salt (`SHEET_CANDIDATE_SALT` 86), lengths times
    `SHEET_K`, and S8's forelimb drawn from `front_field`, the unit fall of `E` smoothed at `FRONT_KM`;
  - the field is clipped to the sheet ground (S9) and joined with the folds by the higher before step 7's fill;
  - the folds' pass (`FOLD_PASS`) is unchanged bit for bit: `len_k` 1 multiplies exactly, its reach is 1, and it keeps
    `hypot`;
  - `StructureInputs` gains `boundary_type` and `sheets`;
  - `Structure` gains `sheet_m`, `sheet_axes` and `sheet_ground`. All three are empty with the switch off. `sheet_ground`
    is S3's mask, the one a finer tile reads under "Determinism", and the specification's text now names it.
- **`cartalith-engine`:** `TectonicParams::belt_sheets` (`false` in `WorldParams::defaults`). The stage-5 call site passes
  `stress.boundary_type` and the switch.
- **`cartalith-godot`:**
  - `params::defaults()` sets it `false`, and it is listed in `NOT_OFFERED`;
  - it has a `ParamSpec` row, provenance, and an absent-on-load `false`;
  - `param_catalogue` excludes it;
  - the tests count 199 parameters and assert the switch is off at both boundaries.
- **The `mrb_belts` harness:**
  - a new arm suffix `+sh` (`c0+sh`);
  - under `MRB_STAGES` it writes `<stem>.sheet.f32`, `<stem>.sheetground.u8`, `<stem>.sheetlen.json` (each sheet's traced
    length, km) and `<stem>.s5u.f32` (stage 5 in field units, for bit-for-bit comparison between arms);
  - it prints the sheets' count, CB-F2, loops, CB-F1, CB-C2 (b), and sheet cells on fold ground or off their ground. It
    prints `none` for CB-F2 where there is no sheet.
- **Docs:**
  - `GENERATION_PARAMETERS.md` (the count and a row);
  - `DECISIONS.md` (a dated entry);
  - the study's "Where it goes" names the build's choices.

**What is not in it** (S1-S9 have nothing more):

- Nothing reads `sheet_ground` on a finer tile yet. `build_structure` has one caller, the substrate.
- CB-7 does not read `sheet_m` yet.
- CB-R2 on the finished world is CB-8's, as the specification defers it.

## 2. How it was measured

- **Dumps.** `mrb_belts` ran with `MRB_STAGES`, arms `c0+sh`, `c0` and `c0+nf`. It covered 800, 1 600 and 3 200 km, on
  section 11.5's seeds (31337, 12345, 4242) and the held-out 71077345 and 483920: 15 worlds and 45 arms.
- **The prototype on the same dump** (`tools/proto.py`) runs `sh=110+in=0.5+long=1+fl=0.35` exactly as
  `causal-belts-cb8-cells-2026-12-20/col4.py` runs it. It numbers sheets tip to tip, using `drv.fixed_place2`. It saves
  the prototype's mask, field and lengths.
- **Every bar** is read by `tools/bars.py` (`results/bars.jsonl`, one line per world). `tools/flanks.py` reads the sheet
  ground per flank.
- **Switch-off identity.** The base binaries (`67b3a58c`) were saved before any edit. Against them:
  - `coast_detail` (switch off, 18 lines) is diffed against the base and CB-6's file;
  - the `c0` dumps are compared with `cmp`.
- **Mutants:**
  - `tools/unit_mutants.py`: each literal applied alone, the named tests run on a fresh build, the source restored;
  - `tools/world_mutants.py`: each literal applied alone, `mrb_belts` rebuilt, the source restored at once, the mutant
    binary run on its worlds, then the bars read with `BARS_OFF_DIR` at the unmutated run.
- **Frames:** `tools/frames.py`.

## 3. The bars

| Bar | Number | Prototype | Rust | Mutant | Verdict |
|---|---|---|---|---|---|
| Switch-off identity | sheets off: stage 5 as before; `tect.belt_causal` off: every output as before | — | the 18 `coast_detail` digests identical to the base's and CB-6's file; 105 of 105 `c0` dumps at 3 200 km byte-identical to the base build's; folds' field and axes bit-identical with the sheets on (unit test) | switch ignored: `c0` stage 5 changes 24 885 cells (3 200 km 31337) and 50 494 (800 km 31337); unit test red | **met** |
| S1 oracle | at least 99 % of the union | — | 0.9957-1.000 on 12 worlds; 3 worlds empty in both | the divide over all of a station's cells (`DIVIDE_TOP` 0.9 to 0): unit test red (no world run: the oracle has no draw) | **met** |
| No sheet on fold ground | 0 sheet cells in `FOLDED`/`SHEETS`, at `E` <= 10 m, on the sea | 0 | 0 / 0 / 0 on 15 worlds; 0 off their ground | ridge exclusion dropped: 232 and 4 341 cells (3 200 km 31337, 12345); `E` > 10 dropped: 1-2 404 cells at the toe | **met** |
| CB-F1 | 0 sheet or fold cells where `E` <= 0 | 0 | 0 on 15 worlds | cap and clip dropped together: 234-782 cells | **met** |
| CB-C2 (b) | sheet and fold height at most 0.8 `E` | 0 | 0 on 15 worlds | 0.8 to 1.2: 1 111-5 870 cells | **met** |
| CB-R4 | closed basins over 25 km² touching sheet ground, on minus off, at most 0; belt-zone count at most 30 | 0 on 3 200 km 31337, 483920, 71077345; 34 vs 36 on 12345 | 0 on 14 worlds (3 200 km 12345: 36 vs 36); **+1 on 1 600 km 31337** (3 vs 2: a split, section 4); belt-zone count 0-5 | joined after step 7's fill: +3 to +33 | **not met on 1 world** |
| Forelimb | at least 1.25 per world | 1.41-1.55 | 1.349-1.519 on 10 worlds; **0.951 and 0.991 on 12345** at 3 200 and 1 600 km (prototype on the same dumps 0.98 and 1.126) | `FORELIMB_SHARE` 0.35 to 0.5: 0.78-0.94 on the worlds; unit test red (1.018) | **not met on 12345** |
| Sheet ground (W0) | 800 km 12345 `1+` (median half-width 91 km) has ground at W0 90, none at 110 | as stated | none at 110 (0 cells on the world) | W0 110 to 90: `1+` gains 14 632 cells and 2 sheets; unit test red | **met** |
| The sheets exist: ground | within 1 % of the prototype: 3 200 km 31337 44 603; 800 km 31337 73 800; 1 600 km 483920 109 390 | as stated | 44 551 (-0.12 %); **88 607** (the prototype on today's dump: 88 611, -0.005 %); 109 517 (+0.12 %). Every world within 0.31 % of the prototype on the same dump | `SHEET_K` 2 to 1: 181 / 24 / 118 sheets; the length scaling dropped: pooled p90 -36 % | **met** against the prototype on the same dump; the 800 km figure in the specification was read on an older stage 3 |
| The sheets exist: placed | within 25 %: 62 / 9 / 41-44 | as stated | 57 / 9 / 50 (prototype on today's dumps 62 / 12 / 39) | as above | **met** against the specification's figures; 1 600 km 483920 is +28 % against the prototype on today's dump (numpy's draws differ) |
| The sheets exist: length | p50 and p90 pooled within 25 % | per world 36.5-53.5 and 85-164 km | the three worlds pooled 47.8 / 140.8 km (prototype 50.5 / 161.5); all 12 pooled 46.5 / 176.8 (44.5 / 166.9) | length scaling dropped: unit test red | **met** |
| The sheets exist: CB-F2 | at least 95 % within 35° | — | 0.955-1.000 | — | **met** |
| Low ground | sheet cells over 20 m where `E` < 100 m, reported | 786 (3 200 km 12345); 16 (31337 at 3 200 km), 0 (31337 at 800 km) | 845; 27; 210. Others 0-816 | `E` > 10 dropped: moves it both ways (section 7) | reported |
| CB-C3 | stage 5 changes no cell outside sheet ground, fold ground and step 7's basins | 0 | 0 on 15 worlds | S9's clip dropped: 878-3 895 cells; unit test red | **met** |
| Clip edges | land pairs across the ground's edge with a sheet over 100 m, reported | 406-531 per world, p99 287-750 m | 0-842 per world, p99 135-748 m | — | reported; cut lenses at x4 (section 5) |
| B13a, B13b | within 0.005 and 15 % of the sheets-off arm | 0 and 0 | at most 0.00005 and 0.01 % | clip and sea guards removed: 268-3 211 sheet cells on the sea (the structural clause); B13a and B13b do not move past their bars (section 7) | **met** |
| CB-R2 | deferred to CB-8 | — | — | — | deferred |

Per world (`results/bars.jsonl`):

| World | S1 | ground (proto) | sheets (proto) | length p50/p90 km (proto) | forelimb (proto) | CB-R4 on/off | low ground | clip |
|---|---|---|---|---|---|---|---|---|
| 3 200 km 31337 | 0.9970 | 44 551 (44 603) | 57 (62) | 61.0/184.5 (53.5/153.4) | 1.380 (1.415) | 0/0 | 27 | 373, 623 m |
| 3 200 km 12345 | 0.9981 | 23 706 (23 704) | 61 (60) | 34.0/78.5 (36.5/84.7) | **0.951** (0.980) | 36/36 | 845 | 138, 301 m |
| 3 200 km 483920 | 0.9981 | 70 534 (70 535) | 112 (114) | 47.0/201.0 (44.0/184.6) | 1.395 (1.389) | 0/0 | 0 | 842, 748 m |
| 3 200 km 71077345 | 0.9957 | 68 285 (68 496) | 88 (93) | 59.0/202.4 (47.0/205.2) | 1.384 (1.434) | 0/0 | 41 | 317, 625 m |
| 1 600 km 31337 | 0.9978 | 101 633 (101 743) | 39 (40) | 40.0/140.9 (43.2/162.7) | 1.349 (1.377) | **3/2** | 43 | 323, 235 m |
| 1 600 km 12345 | 0.9998 | 19 323 (19 326) | 9 (8) | 53.5/70.7 (50.8/82.8) | **0.991** (1.126) | 18/19 | 676 | 0 |
| 1 600 km 483920 | 0.9996 | 109 517 (109 501) | 50 (39) | 43.2/125.8 (53.5/168.1) | 1.446 (1.408) | 0/0 | 346 | 382, 351 m |
| 1 600 km 71077345 | 0.9997 | 131 660 (131 632) | 44 (45) | 47.0/184.2 (48.5/153.9) | 1.505 (1.474) | 1/1 | 443 | 242, 459 m |
| 800 km 31337 | 1.0000 | 88 607 (88 611) | 9 (12) | 41.5/142.1 (41.8/95.4) | 1.444 (1.337) | 0/0 | 210 | 57, 135 m |
| 800 km 483920 | 0.9999 | 222 415 (222 405) | 27 (32) | 35.0/159.4 (38.5/112.5) | 1.486 (1.417) | 0/0 | 816 | 479, 323 m |
| 800 km 71077345 | 0.9995 | 130 502 (130 572) | 12 (12) | 59.2/111.9 (45.2/117.1) | 1.519 (1.367) | 1/1 | 139 | 8, 180 m |

Seed 4242 at all three sizes and 800 km 12345 have no sheet ground in either. Every bar reads 0 there, and S1 reads
"both empty". The counts of sheet cells on fold ground, at the toe, on the sea and off their ground, CB-F1, CB-C2 (b) and
CB-C3 are 0 on every row.

## 4. What the bars found

**The owner's rulings on the two bars (2026-12-20), and the readings under them.** The verifier re-read both bars as
restated, on its own dumps of this build (`tools/tu.py`, the verifier's, copied; `results/tu_2026-12-20.jsonl`):

- **Ruling LA (t): the forelimb bar is read only on sheets over 50 m.** Sheets that low are invisible on the map. On cells
  where `sheet_m` is over 50 m, every world with such sheets reads 1.348-1.524 against the bar's 1.25, except 3 200 km
  12345:
  - 3 200 km: 31337 1.361, 483920 1.348, 71077345 1.353, and 12345 1.089 (1.024-1.114 however the cells are chosen: by
    sheet body, or off the clip);
  - 1 600 km: 31337 1.352, 483920 1.416, 71077345 1.486; 12345 has no sheet over 50 m;
  - 800 km: 31337 1.447, 483920 1.468, 71077345 1.524; 12345 has no sheet ground;
  - 4242 has no sheet ground at any of the three sizes.

  So 12345's low reading is not the low sheets alone. The verifier read every height slice there at 1.13-1.29, and the
  prototype reads 1.108.
- **Ruling LA (u): CB-R4 counts closed-basin area on sheet ground, which must not grow** (sheets on minus off), not the
  basin count. A sheet that splits a basin passes, and a new hollow fails. Areas of the basins over 25 km² touching sheet
  ground, on against off:
  - 1 600 km 31337: 413.2 against 440.7 km² (the split below), passes;
  - 3 200 km 12345: 11 567 against 11 826 km², passes;
  - 1 600 km 12345: 7 754 against 7 684 km², **+70 km²**: two zone-NONE basins at rows 748-809, columns 1 195-1 251 merge;
  - 1 600 and 800 km 71077345: unchanged (5 840 and 8 138 km²);
  - every other world: no basin touches sheet ground.
- **Ruling LA (ad): seed 12345 is judged by eye for the sheets.** Its forelimb under (t) and its basin area under (u) are
  read on the frames: the sheets there stand on flat zone-NONE ground and beside enclosed seas. Both bars bind on the
  other worlds, and every other world passes them.

The first readings, before the rulings:

- **Forelimb on 12345: the design's own reading.**
  - The prototype reads 0.98 and 1.126 on the same dumps, so the Rust carries the design faithfully. The bar's prototype
    figures (1.41-1.55) came from worlds where the sheet ground is forearc on a steady fall.
  - On 12345 the sheet ground is mostly zone NONE (66 % at 3 200 km, the review's figure). The sheets there are low:
    the median sheet is 17 m and the 90th percentile 146 m at 3 200 km; at 1 600 km they are 4 m and 17 m.
  - Split by ground on 3 200 km 12345: 1.18 where `E` >= 100 m and 1.32 where `E` < 100 m. The mixture reads 0.951,
    because the two halves differ in scale. Cells where the smoothed `E` falls at 2 m/km or less read 0.913.
  - This is the bar's to decide, not a fault in the port. It could be read only where `E` falls by more than a stated
    slope, or 12345 could be judged on the frames under Ruling KR (b). The owner decided it: Ruling LA (t) and (ad),
    above.
- **CB-R4 on 1 600 km 31337: +1, a split, not a new hollow.**
  - The sheets-off arm has two lake basins touching sheet ground, both on zone-NONE ground at the map's north edge:
    184 and 257 km². These are not belt-owned, so step 7's fill leaves them as lakes.
  - With the sheets on, a sheet crosses the 257 km² basin and splits it into 173 and 76 km². The count goes from 2 to 3.
    The total area goes from 441 to 413 km².
  - The bar as written counts basins, so it is not met. Area or depth would not see this case. Ruling LA (u) now counts
    area, and the case passes (above).
- **The 800 km 31337 ground figure.** The specification's 73 800 cells were read on an older stage-3 dump. The prototype
  on today's dump reads 88 611 and the Rust 88 607. The 3 200 km and 1 600 km figures still match the specification's to
  0.12 %.
- **Sheets placed against the prototype.** The Rust is within 25 % of the specification's three figures. Against the
  prototype on today's dumps, 1 600 km 483920 is +28 % (50 against 39) and 800 km 31337 is -25 % (9 against 12). The
  draws are numpy's in the prototype and the engine's in the Rust ("not a cell-for-cell oracle", the specification), so
  the counts scatter. Pooled lengths agree.
- **S2's share is not rounded in the Rust.** `cb8.shares` rounds the folded share to two decimals before the `< 0.5` test.
  The specification says "under half", and the Rust compares the unrounded share. On these 15 worlds the only flank near
  0.5 is 3 200 km 12345 `2-` at 0.5022, which is not bare in either reading, so nothing differs.
- **CB-C3 is nearly structural.** Stage 5 never lowers a cell, so a changed cell off every ridge is a fill raise by
  construction. The bar's teeth are sheet cells off their ground, which is S9's clip.
  - The reader's first draft counted a fill raise only above 1 cm. That flagged 2 cells on 1 600 km 483920 and 71077345,
    where step 7 lifted a forearc cell by 6.9 mm and 2.6 mm.
  - The reader now tests the bits, and both read 0.
- **One strike field for both passes.** S6 says the folds' strike is unchanged, so the sheets read the strike the folds
  read. The prototype instead copied the world with the sheet ground as zone 3, which changes the strike only on plateau
  sheet cells. The S1 oracle and the counts do not see a difference.
- **Timings are not quoted.** The runs shared the machine with other lanes. S1 is a tree search and one Dijkstra per
  margin piece, and it did not stand out in the generate times.

## 5. Frames (opened and looked at)

`frames/sheets_<world>.jpg` has two columns, sheets off (`c0`) and sheets on (`c0+sh`). Its rows are x1, x1 with rivers,
x4, and x4 with rivers. The x4 window is the quarter-width window with the most sheet relief.

- **3 200 km 31337** (x4 at row 504, column 158), the south-western arc's bare forearc flank.
  - Off, the flank is a smooth slope drained by short parallel streams straight to the coast.
  - On, it carries a train of long, narrow ridges parallel to the arc. Trunk rivers run along strike between them,
    a trellis-like pattern, and the parallel comb is gone from the middle of the flank.
  - The sheets end where the ground's inner half ends. A few lenses are cut there, the known clip cost.
- **800 km 31337** (x4 at row 238, column 728).
  - At x1 the change is slight: a few broad, low sheets between the fold belt and the coast.
  - At x4 they are soft swells 100-200 m high. One trunk now runs along strike where the sheets-off arm sent it across.
  - One sheet ends in a sharp, cut edge: a thin bright line in the middle of the window, at the ground's inner limit.
  - The straight ruled river stroke on the flat (top right) is in both columns. It is the renderer's or the erosion's,
    not the sheets'.
- **1 600 km 483920** (x4 at row 780, column 341). Two long, narrow sheets stand in the formerly smooth plain between the
  fold belt and the coast. The parallel streams of the off column become a trunk running along strike between them. One
  sheet's flank shows a cut-lens line.
- **3 200 km 12345** (x4 at row 911, column 609). The sheets are low (median 17 m) and hardly show at x1. At x4 a few low
  ridges stand on the grey ground south of the bay, and the drainage is unchanged at this scale. The low-ground washboard
  that Ruling KR (b) warns of does not read here, because the sheets are too low to see.

## 6. Unit tests and their mutants

New tests in `belt::structure::tests`:

- `the_sheet_ground_is_the_outer_half_of_a_wide_bare_flank` works S1-S3 by hand on a synthetic flank: the divide at row
  20, the half-width 146.875 km, the ground rows 67-111. It also checks a 99 km flank under W0, a folded flank, and a
  bare flank with a core patch.
- `the_sheets_stand_on_their_ground_beside_the_folds` covers S6, S9 and the switch.
- `a_sheets_forelimb_is_the_steeper` covers S8.
- `a_sheet_is_a_fold_scaled_twice_in_plan` covers S5 and the salt.

New tests in `belt::structure::flank::tests`:

- `the_readers_are_numpys`;
- `the_tree_finds_the_nearest_margin_cell`;
- `a_margin_piece_reads_its_arc_and_normal`.

Together with CB-6's 26: 33 tests in `structure` pass, and the crate's lib has 417 passed and 0 failed.

**Three guards, added 2026-12-20 after the verifier** (`C:/cw/vsh_s/`; it found the three mutants below green against
every test). Each is in `belt::structure::tests`, and each mutant was run alone (`cb8-rust` README section 12, its
mutant table):

- `a_sheets_lens_is_drawn_out_to_its_edge` guards S8's reach. A sheet's lens runs 1.3 half-widths behind its axis, so the
  stamping window must reach that far. It reads the flank of `a_sheets_forelimb_is_the_steeper` on cells four times
  narrower (`fine_flank(4)`, an 800 km map's). At a 3 200 km map's cells the window's one spare cell already covers the
  missing 0.3 half-width, so the fault cannot be seen there. No backlimb cell beside a cell no lens reaches may stand over
  3 % of the tallest sheet. The 3 % is a judgement: the last cell inside a lens of 10 cells' half-width stands at most
  1.5 % of its crest. Correct: 3.16 m of 551 m. Mutant `reach1` (the reach as 1): 38.05 m, red.
- `where_a_fold_and_a_sheet_overlap_the_higher_stands` guards S9's join. It reads the bare flank of
  `the_sheet_ground_is_the_outer_half_of_a_wide_bare_flank`, where the folds' lenses reach over the sheets' first rows.
  On the 19 cells under both, the surface stands exactly the higher of the two over the folds-off surface, and never
  under it. Mutant `join_sum` (the sum): red.
- `a_world_maps_flank_reads_its_margin_across_the_seam` guards S1's world wrap. A 192 x 96 world map carries a slanted
  margin, so that a cell's nearest margin cell differs across the seam. The flank moved 120 columns east keeps its sheet
  ground cell for cell (1 859 cells, all across the seam once moved). Mutant `world_wrap` (the images across the seam
  dropped): red.

With them, `cargo test -p cartalith-terrain --lib belt::structure` lists 34 tests on this tree (31 in `tests`, 3 in
`flank::tests`), all passing.

`tools/unit_mutants.py` killed 21 of 21 named mutants, each applied alone on a fresh build (`results/unit_mutants.txt`):

- S1: the divide over all cells; the 95th in place of the 98th percentile; the normal not oriented; `MARGIN_MIN_CELLS`
  8 to 7.
- S2: `BARE_SHARE` 0.5 to 0.51 and to 0.48.
- S3: W0 110 to 90; `SHEET_INNER` 0.5 to 0.45; the ridge exclusion dropped; the toe test.
- The switch ignored; S9's clip dropped; the sheets drawn on the folds' ground.
- S8: `FORELIMB_SHARE` 0.35 to 0.5; the front read up the envelope.
- S5: the length scaling dropped; P90 left unscaled. S6: the sheets' salt made the folds'.
- numpy's median and `_lerp` branch; the tree's tie rule.

The `_lerp` mutant first survived. The test now pins `np.percentile([0.3, 1e9], 98)` and `np.percentile([0.1, 0.7], 70)`
to the bit, and kills it.

**Green.** `python -I cartalith-native/tools/par_test.py` on the tree rebased onto origin `902a194d`: 7 549 passed,
0 failed, 232 ignored, 81 binaries. `cargo ndk -t arm64-v8a build --release -p cartalith-terrain -p cartalith-engine`
finishes (its warnings are in other files).

The params mutant, `params::defaults()` setting `belt_sheets = true`, turns
`exactly_the_ruled_divergences_ship_at_the_app_boundary` red.

## 7. World mutants

`tools/world_mutants.py` applies each literal alone, rebuilds `mrb_belts` fresh and restores the source at once. It then
runs the mutant binary on 3 200 km 31337, 800 km 31337, 1 600 km 483920 and 3 200 km 12345. The exceptions: the switch
mutant runs the `c0` arm on two worlds, and `w0_90` runs 800 km 12345. `tools/mutant_bars.py` reads each run against the
unmutated sheets-off arms (`results/world_mutants.jsonl`).

| Mutant | Bar | Reading (the four worlds in that order) | Verdict |
|---|---|---|---|
| `if inp.sheets` as `if true` (switch ignored) | Switch-off identity | `c0` stage 5 changes on 24 885 and 50 494 cells (3 200 and 800 km 31337) | killed |
| ridge-zone exclusion dropped (`&& !ridge(inp.zone[i])` in S3) | No sheet on fold ground | sheet cells in a ridge zone 232 / 0 / 0 / 4 341 | killed |
| S3's `E > E_TOE_M` dropped | No sheet on fold ground (`E` <= 10 clause); Low ground | sheet cells at `E` <= 10 m 1 / 71 / 118 / 2 404. Low ground 27 / 210 / 460 / 800 against 27 / 210 / 346 / 845 | killed (the toe clause). Low ground is a report and moves both ways under it |
| the 0.8 `E` cap removed (`let cap = FOLD_RELIEF_PER_KM * cover;`) and S9's clip dropped | CB-F1 | sheet or fold cells where `E` <= 0: 234 / 400 / 782 / 266 | killed |
| `FOLD_HEIGHT_SHARE` 0.8 to 1.2 | CB-C2 (b) | cells over 0.8 `E`: 1 405 / 4 222 / 5 870 / 1 111 | killed |
| the sheets joined after step 7's fill | CB-R4 | on minus off: +33 / +3 / +27 / +8 (the specification's 27 / 93 / 67) | killed |
| `FORELIMB_SHARE` 0.35 to 0.5 | Forelimb | 0.934 / 0.935 / 0.935 / 0.782 | killed |
| `SHEET_W0_KM` 110 to 90 | Sheet ground | 800 km 12345 `1+` (folded 0.28, median half-width 91 km) gains 14 632 cells and 2 sheets. 0 at 110 | killed |
| `SHEET_K` 2 to 1 | The sheets exist | sheets 181 / 24 / 118 against 57 / 9 / 50; the three pooled 31.0 / 102.5 km against the prototype's 50.5 / 161.5 | killed |
| the length scaling dropped (`let (k, salt) = (1.0, pass.salt);`) | The sheets exist | the three pooled 52.0 / 103.5 km: p90 -36 % against the prototype's 161.5 | killed (p90; p50 +3 %) |
| S9's clip dropped | CB-C3 | cells changed outside the ground, the folds and the fills: 1 128 / 1 060 / 3 895 / 878 | killed |
| S9's clip and both sea guards removed (`sea[i]` in the amplitude and in S3) | B13a, B13b | sheet cells on stage 3's sea 268 / 3 211 / 636 / 385. B13a at most 0.00011 and B13b at most -0.24 % | killed by the bar's structural half ("the sheets stand on land only"). Its numbers cannot see it |

Every bar the specification gives a mutant has one that turns it red. Two bars cannot see their mutant through their
number, and in both the reason is a real property of the measurement:

- **B13a and B13b** cannot see the sea guard's removal: a few hundred cells of sheet on a 2.7 million-cell world move
  neither the land share nor the plains' median. Its structural clause, "on land only", does see it.
- **Low ground** under its mutant moves both ways: it is a report, not a bar.

## 8. Reproduce

```
# dumps (scratch): every world, three arms
MRB_WORLDS=region3200 MRB_SEEDS=31337,12345,483920,71077345,4242 MRB_ARMS="c0+sh;c0;c0+nf" MRB_FIELDS=<dir> MRB_STAGES=1 \
  cargo test --release -p cartalith-godot --test mrb_belts -- --ignored --nocapture measure_multi_ridge_belts
# the prototype on the same dump, then the bars
CB5_FIELDS=<dir> CB5_OUT=<scratch> py -3.11 -I tools/proto.py region3200_s31337_c0+sh ...
CB5_FIELDS=<dir> CB5_OUT=<scratch> py -3.11 -I tools/bars.py <dir> <scratch> region3200_s31337 ...
# mutants
py -3.11 -I tools/unit_mutants.py <repo> <target>
py -3.11 -I tools/world_mutants.py <repo> <target> <scratch>
# frames
CB5_FIELDS=<dir> CB5_OUT=<scratch> py -3.11 -I tools/frames.py region3200_s31337 ...
```
