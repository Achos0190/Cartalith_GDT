# CB-6's Rust: stage 5, the folded flanks (2026-12-20)

The engine now builds stage 5 of the causal pipeline from `MOUNTAIN_BELT_REALISM_STUDY.md` section 11.10, round 4.
It covers the folded part only: stage 3's fill, the whalebacks and their synclines filled. It runs behind
`tect.belt_causal`, which is off by default. Rulings KK, KS (a), (b) and (e), KX and KZ apply. The thrust sheets on wide
bare flanks (O11, Ruling LA (c)), CB-7's rock and CB-8's erosion are not part of it.

**Result:**

- **Rust and Python agree.** No folded flank is over Hovius's 1.86 on any of the 9 worlds, in Python or in Rust:
  - tuning worlds: 0 of 13 (round 4 as committed), 0 of 12 (round 4 with its numbering fixed), 0 of 12 (Rust);
  - held-out worlds: 0 of 6 in each of the three.
- **Coherence, ridge width, spacing, length and height** agree to within the run-to-run spread (section 3).
- **Nothing changes with the switch off.** The 18 `coast_detail` digests are identical, line for line, to the arc cores'
  final file, and B13a and B13b are unchanged with the switch on (section 4).
- **The frames match the Python.** They were opened and looked at, and the forearc carries no fold train (section 5).
- **The prototype had a fault, and the Rust does not copy it** (section 2). Round 4's `_place` and `_place2` numbered
  every fold's forward half backwards.

## 1. What was built

`crates/cartalith-terrain/src/belt/structure.rs` adds `build_structure`, `StructureInputs`, `Structure` and `AxisPoint`,
plus two bar readers, `strike_share` and `crest_loops`. Its tests are in `structure/tests.rs`. It implements section
11.10's steps in order:

- **Step 1.** The engine no longer joins BR-3's fold field into the envelope under the switch:
  `BeltInputs::folds` is `p.tect.belt_folds && !p.tect.belt_causal` in `tectonic_substrate`. Under the switch,
  `tect.belt_folds` now turns these whalebacks on instead. This fixes the washboard: `fold_relief` no longer rides the
  forearc.
- **Step 2.** Stage 3's own basins are filled: a graded priority flood in m/km (`fill_own`, `graded_fill`), keeping only
  basins that lie mostly in the belt's zones (`OWN_SHARE`).
- **Step 3.** Fold ground is where `E` is above 10 m, on land, in the fold belt, internal zone or retro wedge
  (`FOLDED`). Thrust sheets of the basement go on the arches, the core and any basement column (`SHEETS`, `SHEET_K`).
- **Step 4.** Spacing is 1.3 times BR-3's wavelength. The strike runs across the fall of `E`, or across the margin's
  normal on the core and the plateau (`belt::Belt::normal`, new in `belt.rs`). It is averaged as a direction over 40 km and
  turned by 15 degrees of smooth noise on a 30 km lattice.
- **Step 5.** Candidates are drawn on a 2 km lattice in planet km. Whalebacks are placed once, longest first, on a
  3.125 km grid. Each is traced along the strike, stiffened over 40 km, and stops where it meets a neighbour.
- **Step 6.** Each whaleback is drawn as a lens with a nose and saddles at its chain links, under BR-3's amplitude cap and
  0.8 of `E`.
- **Step 7.** The synclines are filled at 0.5 m/km.

Every constant cites round 4's sheet, a source, or says "judgement".

**Where it is wired.** `tectonic_substrate`'s causal arm calls `build_structure` after `join_envelope`, in metres on the
join's own scale. `BeltEnvelope::structure` carries the whalebacks and their axes, and `belt_envelope()` fills its field.

**The harness** (`mrb_belts`) gains arm suffix `nf` (`tect.belt_folds` off) and `MRB_STAGES`. That flag dumps
`<stem>.s5.f32` and `<stem>.fold.f32` and prints CB-F1, CB-F2 and CB-C2 (b).

**Three departures from the prototype, all for windows.** One place must read the same in every window:

- The fills' wander noise is three plane waves read in planet km, mapped from their bounds. The prototype stretched each
  map's own minimum and maximum.
- The turn's noise is divided by its analytic spread, 26/35. The prototype divided by each map's own spread,
  0.727-0.743.
- The draws are SplitMix64 hashes of (seed, lattice square), with Acklam's normal quantile. The prototype used numpy's
  generator.

The surfaces are therefore not the prototype's cell for cell. They agree in their bars (section 3).

**(f4), decided: no change.** The levelling under the switch acts on the belt-free ground before the envelope joins.
Stage 5 adds the fill and the folds afterwards, in metres, and nothing levels them again. `level_land` with `protect`
`None` (its second call site) therefore has nothing of stage 5's to protect.

## 2. The prototype's fault

Round 4's `k6._place2` and round 3's `folds._place` number a fold's axis points
`T = (total - 0.5 - e) / total` in storage order. Storage runs middle, then the forward half outward, then the backward
half outward, so the forward half runs backwards. `tools/tfault.py` shows it on one straight 60 km fold
(`results/tfault.txt`):

| | `T` at x = 70, 85, 100 (the middle), 115, 130 km | Crest every 4 km |
|---|---|---|
| as committed | 0.00, 0.25, **1.00**, 0.75, 0.50 | rises to 0.95, **drops to 0.34** just past the middle, rises to 0.96, **ends at 0.29** |
| numbered tip to tip | 0.00, 0.25, 0.50, 0.75, 1.00 | rises to 0.96 at the middle and falls to 0 at both tips |

So every prototype whaleback had a saddle just past its middle and a blunt, full-height end at one tip. The
specification's text is "height times the nose `sin(pi t)^0.7` along the axis", which is the design.
`belt::structure::place` numbers the points from tip to tip, and a test guards it
(`a_folds_axis_is_numbered_from_one_tip_to_the_other`; mutant `t_prototype_order`).

**What the fault moved.** `tools/drv.py make ... fix` runs round 4 with only that line changed. On drained surfaces of
today's dumps, ridge length moves:

| Worlds | p50 km, as committed | p50 km, fixed | p90 km, as committed | p90 km, fixed |
|---|---|---|---|---|
| tuning | 18.4 | 20.4 | 69.4 | 72.3 |
| held-out | 16.4 | 19.7 | 78.9 | 79.9 |

The study's B3 reading in round 4's README (18.9 / 58.3 km) came from the faulty prototype on undrained surfaces of
older dumps. The table above replaces it. The Zagros reads 20.2 / 61 km. The folded verdict does not move (section 3).

## 3. Python against Rust

All five surfaces of a world are read on the same world's geometry, drained first (`cb8.py run <stem> <surface> none`,
the epsilon fill; MISTAKES' "drain it first"). That geometry is `hk.geometry` on Python's drained stage 3. The inputs are
today's engine dumps: arm `c0+nf` for `S3`, `E`, the zones and the column; arm `c0` for the engine's stage 5. The
surfaces are:

- the engine's stage 5 with the folds off (stage 3 filled);
- Python's stage 3, filled;
- round 4 as committed;
- round 4 numbered tip to tip;
- the engine's stage 5.

Read with `tools/cmp.py` (`results/tables.md`, every flank of every world):

**Tuning worlds: 3 200 km 12345, 31337, 4242; 1 600 km 12345, 31337**

| Surface | Folded flanks over 1.86 / read | Hovius p50 / max (folded) | Bare flanks over / read | Coherence p50 (min-max) | Width p50 km | Spacing p50 km | Length p50 / p90 km | Height p50 m | CB-R4 max |
|---|---|---|---|---|---|---|---|---|---|
| stage 3 filled (Python) | 6 / 13 | 1.01 / 5.94 | 5 / 9 | 0.29 (0.25-0.48) | 9.5 | 20.35 | 16.6 / 110.1 | 221 | 4 |
| stage 5, folds off (engine) | 6 / 13 | 1.06 / 5.94 | 5 / 9 | 0.29 (0.25-0.48) | 9.5 | 20.35 | 16.6 / 110.1 | 221 | 4 |
| round 4, as committed | 0 / 13 | 0.66 / 1.36 | 3 / 8 | 0.82 (0.74-0.85) | 5.4 | 12.5 | 18.4 / 69.4 | 448 | 4 |
| round 4, numbered tip to tip | 0 / 12 | 0.59 / 1.22 | 3 / 8 | 0.84 (0.76-0.86) | 5.0 | 12.5 | 20.4 / 72.3 | 460 | 4 |
| **CB-6 (engine)** | **0 / 12** | 0.76 / 1.65 | 3 / 8 | 0.85 (0.72-0.87) | 4.9 | 12.5 | 19.2 / 69.6 | 478 | 4 |

**Held-out worlds: 71077345 and 483920 at 3 200 and 1 600 km**

| Surface | Folded flanks over 1.86 / read | Hovius p50 / max (folded) | Bare flanks over / read | Coherence p50 (min-max) | Width p50 km | Spacing p50 km | Length p50 / p90 km | Height p50 m | CB-R4 max |
|---|---|---|---|---|---|---|---|---|---|
| stage 3 filled (Python) | 2 / 7 | 1.06 / 4.14 | 1 / 6 | 0.51 (0.45-0.59) | 11.4 | 21.9 | 26.1 / 122.2 | 227 | 4 |
| stage 5, folds off (engine) | 3 / 7 | 1.06 / 4.14 | 1 / 6 | 0.51 (0.45-0.57) | 11.5 | 21.9 | 26.1 / 122.2 | 227 | 5 |
| round 4, as committed | 0 / 6 | 0.56 / 1.01 | 1 / 6 | 0.84 (0.80-0.89) | 4.75 | 13.3 | 16.4 / 78.9 | 412 | 4 |
| round 4, numbered tip to tip | 0 / 6 | 0.69 / 0.96 | 1 / 6 | 0.86 (0.80-0.90) | 4.7 | 13.3 | 19.7 / 79.9 | 426 | 4 |
| **CB-6 (engine)** | **0 / 6** | 0.55 / 0.79 | 1 / 6 | 0.85 (0.81-0.91) | 4.7 | 14.1 | 21.1 / 80.1 | 406.5 | 5 |

**CB-R2 on folded flanks passes in Rust as in Python.** The highest folded reading is 1.65, on 1 600 km 12345 `2+`.
Ruling KZ's flank, 1 600 km 12345 `0+` (a front across the strike), reads 0.41 drained in Rust and 0.66 in Python.

**Bare flanks over the bar are the same flanks in round 4 and in Rust** (3 of 8 on the tuning worlds, 1 of 6 held out;
Rust reads 3 200 km 12345's `2+` at 3.15 where Python reads 2.37). They are CB-8's and O11's (Ruling KX (c), Ruling LA (c)).

**Stage 3's fill** (the first two rows) reads the same on most flanks. The noise is in planet km, not stretched to each
map's range, so one flank on 3 200 km 71077345 (`0+`, folded ground read without its folds) reads 1.98 in Rust against
1.83 in Python.

**CB-R4** (closed basins) reads at most 5 on the engine's held-out surfaces, folds on or off: one more than Python, from
the same difference.

**Coherence** reads 0.72-0.91 on stage 5 in every version; real belts read 0.18-0.60. Section 11.5 reads it on finished
worlds, so it is CB-8's, as round 4 found.

**CB-F1, CB-F2 and CB-C2 (b), from the harness's own print** (`MRB_STAGES`, the axes as built, 2026-12-20):

- CB-F2 (axis steps within 35 degrees of the strike before the turn) reads 0.996 on 3 200 km 12345 and 1.000 on 800 km
  seed 1, with 0 closed crest loops. The tests read 0.97 or more on their synthetic maps.
- CB-F1: 0 fold cells where `E` is 0.
- CB-C2 (b): 0 cells over 0.8 of `E`.
- On 3 200 km 12345, 51 of 28 385 axis points lie on map cells at or under the toe. The placing grid samples every
  second cell, as the prototype's does.

## 4. Switch-off identity and B13

- **`coast_detail`, switch off:** the 18 digests are identical, line for line, to
  `../causal-belts-arc-cores-2026-12-15/harness/id_new_coast_digests_final.txt` (`harness/coast_digests_switch_off.txt`;
  `COAST_WORLDS=region800,region3200,world40k COAST_SEEDS=12345,4242,71077345 COAST_ARMS="k1;f1"`). The 3 200 km and
  planet arms are among them. No golden moved: the parity path never reaches stage 5.
- **B13a and B13b with the switch on**, on the arc cores' eight B13 worlds (`bars/b13_before_after.md`,
  `bars/b13_split_cb6.jsonl`; `cb3b_split.py --f <dir>:f1 --pair <dir>:c0,<dir>:w1`). "Before" is the arc follow-up's
  `b13_split_arc3.jsonl` (123 456 from `b13_split_final.jsonl`).

| World | B13a before | B13a CB-6 | B13b before | B13b CB-6 |
|---|---|---|---|---|
| 800 km 123 456 (full tier) | -0.0029 | -0.0030 | +65.7 % | +65.6 % |
| 800 km seed 1 | +0.0027 | +0.0026 | -16.0 % | -15.1 % |
| 800 km seed 2 | +0.0004 | +0.0004 | -4.6 % | -5.9 % |
| 800 km seed 3 | -0.0028 | -0.0038 | +4.4 % | +3.7 % |
| 800 km seed 4 | +0.0024 | +0.0023 | +4.1 % | +2.4 % |
| 1 600 km 31337 | +0.0007 | +0.0007 | +6.3 % | +6.7 % |
| 1 600 km 4242 | -0.0000 | -0.0000 | -2.8 % | -2.7 % |
| 1 600 km 71077345 | +0.0010 | +0.0010 | -2.4 % | -3.2 % |

B13a stays within 0.005 everywhere. B13b moves by 1.7 points at most. 123 456's +65.6 % and seed 1's -15.1 % are CB-4's
own failures, as before.

## 5. The frames, opened and looked at

Each sheet (`frames/`; `drv.py sheet`, the committed renderer `frames.py`) has rows x1, x1 with rivers, x4, and x4 with
rivers. Its columns are the engine with the folds off, round 4 as committed, round 4 numbered tip to tip, and the engine's
CB-6.

| Sheet | Judgement |
|---|---|
| `cb6r_31337_west.jpg` (3 200 km, x4 at 150, 820) | The engine's column reads like Python's: varied oblique whalebacks, en echelon. The fan at the arc's north end is reduced. Rivers run along strike between the folds and leave through gaps (trellis). The bare column's radial comb is gone on the folded ground |
| `cb6r_12345.jpg` (3 200 km, x4 at 672, 832) | As Python's. Oblique sets break the bulge's in-step bend. Some short crests are narrow and dark, as in both Python columns. The x4 window cuts the belt's western edge |
| `cb6r_heldout_region3200_s71077345.jpg` (held out, x4 at 416, 1408) | No swirl. Lens-shaped whalebacks taper at both ends in the two tip-to-tip columns. The committed column shows some folds pinched near their middle, which is section 2's fault |
| `cb6r_washboard_region800_s1.jpg` (800 km seed 1, the front tier, x4 at 768, 32) | No fold train on the forearc. The few long whalebacks at the window's right lie on the fold belt: of its 38 266 land forearc cells, 40 carry any fold (lens edges), 13 of them over 20 m; the fold belt's 22 415 cells carry 7 436 over 20 m. The old washboard was BR-3's trains on the forearc, which the switch no longer draws |

## 6. Mutants

`tools/mutants.py` holds 73 named literal mutants: every new constant and branch of `belt::structure`, `Belt::normal`
and the engine's wiring. Each was run alone against the test that guards it (`CARGO_TARGET_DIR` under `C:/cw`; the
file's bytes restored after each).

- **First run** (`harness/mutants.log`, 72 mutants): 57 killed, 15 survived.
- **Seven tests added for the survivors** (`structure/tests.rs`), and the toe test fixed. It had compared `E_TOE_M`
  with itself; it now states round 4's 10 m and tries 12 m beside it.
  - `a_whaleback_shorter_than_six_km_is_dropped` (`MIN_KM`)
  - `an_axis_turns_into_a_bend_over_forty_km` (`RELAX_KM`: turned 0.119 of the way 5 km past a 45-degree bend and 0.517
    30 km past, computed apart)
  - `the_synclines_fill_to_a_graded_floor` (`SYNCLINE_GRADE`)
  - `the_spacing_reads_the_salt` (the salt branch)
  - `the_strike_weighs_the_wedge_and_averages_over_forty_km` (`WEDGE_M_KM`, `STRIKE_KM`, `STRIKE_E_KM` against a ripple)
  - `the_candidates_draw_round_4s_numbers` (`LATTICE_KM`, `LEN_MED_KM`, `LINK`, `HALF_WIDTH`, `HEIGHT`, `SADDLE` as row 5
    states them)
  - `the_nose_is_the_sine_to_the_seven_tenths` (`NOSE`)
  - The ground test's forearc now starts at column 109, off a 25 km grid's lattice, so it also guards `PLACE_KM`.
- **Second run** (`harness/mutants_round2.log`): the 15 survivors re-targeted at the new tests, `folds_on_forearc`
  again, and one new mutant (`strike_e_km_tiny`). 14 killed, 3 survive.
- **In all, 70 of 73 killed.** The three survivors:
  - `write_back_all` (`a > b` to `a >= b`) is equivalent. A cell no fill raised has `a == b` exactly, and `>=` then
    rewrites it through f32, f64 metres and f32 again, which gives the same bits for a field value equivalent at or
    above about 1e-8 and at 0 (not for 1e-12 or 1e-30, which change bits; a stage-3 field sits at `c0` plus a height,
    so none does).
  - `fill_lowland_steep` (`FILL_GRADE_LOWLAND` 0.02 to 2.0) survived both rounds: its tests built no zone-NONE plain.
    **Killed afterwards (2026-12-20)** by `a_plain_that_drains_already_is_not_raised_by_the_lowland_grade` (a sea, a
    NONE plain at 0.5 m/km, a larger zone pit), because step 2 also uses that grade on zone-NONE cells; run alone,
    `python -I tools/mutants.py fill_lowland_steep` reports KILLED. So 71 of 73 are killed now.
  - `strike_e_km_huge` (`STRIKE_E_KM` 8 to 400 km): blurring a uniform ramp keeps its fall's direction. The scale's
    small side is guarded (`strike_e_km_tiny` killed); its large side shows only on a belt whose `E` bends within
    tens of km, so the frames judge it.

## 7. What this lane did not do

- **The thrust sheets on wide bare flanks** (study section 11.10, "Thrust sheets on wide bare flanks";
  `../causal-belts-cb6-sheets-2026-12-20/`) wait on O11 and Ruling LA (c).
- **CB-7's rock.** Under the switch the rock column no longer reads BR-3's fold field (`Substrate::belt_rock`'s fold is
  empty), so LB-3's shale in the synclines is gone there. CB-7 reads rock from the structure that stage 5 now records
  (`BeltEnvelope::structure`: the whalebacks in metres and their axes in km).
- **CB-8's erosion.** It carves the rivers and brings coherence into the real span.
- **What the tests do not see.** The look constants are tested as the numbers round 4 states (section 6), not as the
  look they make. That is judged on the frames and on section 3's width, length and height bars.

## 8. Reproducing

1. Build the harness: `cargo test --release -p cartalith-godot --test mrb_belts --no-run`.
2. Dump the worlds:
   `MRB_WORLDS=region1600,region3200 MRB_SEEDS=12345,31337,4242,71077345,483920 MRB_ARMS="c0;c0+nf" MRB_FIELDS=<dir> MRB_STAGES=1 cargo test --release -p cartalith-godot --test mrb_belts -- --ignored --nocapture measure_multi_ridge_belts`.
   Do the same with `MRB_WORLDS=region800 MRB_SEEDS=1` for the 800 km frame.
3. With `CB5_FIELDS=<dir>` and `CB5_OUT=<out>`, run per world (`<s>` = `<world>_s<seed>_c0+nf`):
   - `py -3.11 tools/drv.py make <s> none none`
   - `py -3.11 tools/drv.py make <s> r4 new+wide+wob=15+stiff=40`
   - `py -3.11 tools/drv.py make <s> r4fix new+wide+wob=15+stiff=40 fix`
   - `py -3.11 tools/drv.py rust <s> <world>_s<seed>_c0 rust`
   - `py -3.11 tools/drv.py rust <s> <s> rustnone`
   - then `cb8.py run <s> <surface> none` for each of the five (`../causal-belts-cb8-erosion-2026-12-20/`);
   - then `tools/cmp.py results/read_*.jsonl`.
4. Frames: `tools/drv.py sheet <name> <s> <y,x> rustnone r4 r4fix rust`.
5. B13: dump arms `c0;f1;w1` on the eight B13 worlds, then
   `../causal-belts-cb3b-2026-12-15/tools/cb3b_split.py --f <dir>:f1 --pair <dir>:c0,<dir>:w1 <stems>`.
6. `tools/tfault.py` for section 2; `tools/mutants.py` for section 6.

Python 3.11 with numpy, scipy, numba and Pillow (`py -3.11`). The earlier rounds' scripts are imported as committed.

## Verifier, 2026-12-20 (`425ee97a`, `d9a753d9`): land with notes

Switch-off identity confirmed (18 `coast_detail` digests, own build); the prototype's axis-numbering bug is real and the Rust follows the spec's tip-to-tip nose; the Python-vs-Rust rows reproduced exactly on 3 200 km 12345, 1 600 km 12345 and held-out 3 200 km 71077345; frames show en-echelon tapered whalebacks with along-strike drainage, no seams or x4 steps, no forearc fold train; par_test 7 537/0. Notes:

- **With the switch on, cells far from the belts change too** (not a defect; B13 still holds): more than ~47 km from any belt cell, land is rescaled near-affinely (0.9994·old + 0.00038 on 12345; residual p99 29 m, single cells to ~390 m where a one-cell channel shifted), sea level moves 0.4-0.8 m, 414-568 far cells flip land/sea within ~1 m of sea level, river-mask cells differ (430-1 398), far lake cells 27 917 → 27 435 on 12345. These cascade through the sea-level solve, the levelling and the rivers. "B13 unchanged" does not mean "nothing outside the belts moves".
- **`fill_lowland_steep` is a missing test, not unreachable:** `FILL_GRADE_LOWLAND` is also step 2's grade on zone-NONE cells; a sea, a NONE plain at ~0.5 m/km and a zone pit would kill it.
- **`write_back_all`'s claim** ("rounds to the same f32") holds at or above about 1e-8 and at 0, not for every value (1e-12 and 1e-30 change bits); invisible.
- **`strike_e_km_huge`** needs a bent `E` to test; left to the frames.
- Axes are placed per window (as in the prototype); cross-window axis identity is not tested.
- Closest folded reading to the bar: Rust 1.65 on 1 600 km 12345 `2+` (Python 0.49 there).
- Nits: `AxisPoint::y_km` and `StructureInputs`' `gw`/`gh`/`seed` lack doc comments.
