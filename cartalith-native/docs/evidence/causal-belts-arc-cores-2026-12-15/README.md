# Arc cores on the front tier (CB-4b, Ruling KR): islands without the sea level moving

**Follow-up, built and measured 2026-12-19 (section 9): the islands are smaller (4-9 km^2 of land per km of arc on the harness
worlds, against 3-17), the shores are ragged, B13a is within 0.005 on every harness world, and the two mutants that survived the
first build have guards.** Sections 1 to 8 are the first build as it landed in `2a5b56b0`; where section 9 changes a number or a
reading it says so.

**Second follow-up, built and measured 2026-12-20 (section 10), on the independent verifier's findings on `0f5bb3fb`: ragged island
ends and a chain where the arc is long, B13a within 0.005 on the app's own world, three tests that did not catch their mutants or
passed on one seed, and prose corrected.** Where section 10 changes a section 9 reading it says so; sections 9.1-9.3 give the constants and
tables of the first follow-up, which section 10 replaces for `ARC_ISLE_KM`, `ARC_ISLE_BAND` and the censuses.

Everything here is behind `tect.belt_causal` (hidden by default; offered in the app since Ruling KV, still off by
default), at the front tier only (windows under 3 200 km whose Ruling-KF gate is shut). Built 2026-12-19 on `origin/main`
18c269b8, continuing the WIP of 2026-12-15 (`RESUME.md`, kept: it is the record of the first build and its cause).
Ablation numbers and counts below are read from this folder's files; every number carries its source.

## 1. What changed since `RESUME.md`

RESUME's open problem: the first build lifted about 45 000 old-sea cells over the coast, the exact sea-level solve put the
coast 100 m higher, and B13b fell to -32..-45 % on 800 km seeds 1, 2 and 4. Three changes, in the order they were found:

1. **Only the arc crest grows an edifice.** `arc_field` takes the core mask (zone `CORE`), blurs it with a Gaussian of
   `ARC_EDGE_KM` (10 km) and lets the island noise take over from the drowned ridge over `ARC_CORE_BAND` (0.65-0.88 of the
   blurred share). Two cruder tries failed and are why: a zone test drew straight-edged rectangles; an envelope test
   (`E` over 900-1 200 m) raised 14 000-39 000 forearc cells, since a forearc ramps up to the crest over 120+ km.
2. **CB-4's "core emerges where its crest is over the coast" rule no longer runs on an arc cell** (`join_envelope`,
   `on_arc`): on the arc it drew slabs of fold stripes (RESUME item 3); the arc's islands are the arc's own.
3. **The islands are left out of the sea-level pool** (`belt::arc_islands`, `world_sea_level_without` in the engine).
   The exact solve is run over every cell that is not an island (an S0-sea arc cell with weight over the coast in the
   joined field), so the plains' coast is the one the map would have without the islands. This is the change that
   cures B13b. Its cost is section 3.

Also retuned: `ARC_ISLE_BAND` (0.35, 0.60) to (0.45, 0.65) so the islands' area stays near the land-share budget.

## 2. Bars (fields in `C:/cw/arc_out/fin_f`, split by `causal-belts-cb4-2026-12-15/tools/cb3b_split.py`; `bars/b13_split_final.jsonl`)

| World | B13a CB-4 | B13a here | B13b CB-4 | B13b here | plains median c / w, CB-4 (m) | here (m) |
|---|---|---|---|---|---|---|
| 800 km 123456 (full tier) | -0.0029 | -0.0029 | +65.7 % | +65.7 % | 328 / 198 | 328 / 198 |
| 800 km seed 1 | +0.0004 | +0.0034 | -17.0 % | -16.1 % | 172 / 207 | 170 / 202 |
| 800 km seed 2 | -0.0032 | -0.0006 | -1.9 % | -4.6 % | 275 / 281 | 238 / 249 |
| 800 km seed 3 | -0.0035 | -0.0028 | +7.5 % | +4.4 % | 402 / 374 | 366 / 350 |
| 800 km seed 4 | -0.0011 | **+0.0104** | +7.5 % | +2.5 % | 379 / 352 | 400 / 390 |
| 1 600 km 31337 | -0.0011 | **+0.0058** | +5.9 % | +6.2 % | 660 / 623 | 667 / 629 |
| 1 600 km 4242 | +0.0003 | +0.0023 | +0.1 % | -4.2 % | 392 / 391 | 385 / 402 |
| 1 600 km 71077345 | +0.0001 | +0.0019 | -7.2 % | -2.7 % | 367 / 396 | 361 / 371 |

(CB-4 columns are `causal-belts-cb4-2026-12-15/bars/split_{800,1600}_cb4.jsonl`.) The first build's B13b was -45.4 %,
-34.4 %, -32.2 % (seeds 1, 2, 4) and -19.5 % (71077345): `bars/b13_split.jsonl`.

- **B13b: no worse than CB-4's on any world** except where it is inside the 15 % bar (seed 2 -4.6 against -1.9 %,
  4242 -4.2 against +0.1 %, 3 at -2.7..-4.6 %). Seed 1's -16.1 % (CB-4 -17.0 %) is CB-4's open failure, the plains
  median of 170 m over the few cells its front belt leaves; unchanged in kind and not caused here.
- **B13a is the cost, and it is not within the 0.005 bar on two worlds** (800 km seed 4 +0.0104, 1 600 km 31337 +0.0058):
  the islands are land in addition to the archetype's share, by design (section 1, change 3). The share over the sea
  level is the archetype's 0.30 plus the islands' cells (`emerg.py`: 8 400-45 400 cells at 800 km). Counting the islands in
  the solve instead is the first build's regression (a rise of 100 m of the sea level on seed 4, B13b -32 %). The two
  bars cannot both hold with islands of this area; the islands' area is the knob (`ARC_ISLE_BAND`, `ARC_CORE_BAND`) and
  the bar the owner can relax. Seed 4's arc is a long straight arc with a wide core and is the largest.
- **3 200 km and the planet: every height is bit-identical to the wall-fix-only build** (`wf_f`, the CB-4 tree plus the
  wall fix only; 5 + 5 worlds, `np.array_equal`), so they differ from CB-4 only by the documented wall fix
  (RESUME: 3 200 km 12345 median step 736 m to -24 m).
- The sea level in the field's units moves on seeds 3 and 4 and 1 600 km 4242 (0.568 to 0.618, 0.585 to 0.681, 0.628 to
  0.694): dropping `ARC_OO` stamps from `S0` changes `S0`'s range. Metres are what B13b reads and they hold.

## 3. The stamp-drop question (Ruling KR (c)), decided by realism

Dropping the `ARC_OO` polyline stamps from `S0` at the front tier is **kept** (the rule is `belt_replaces_stamp` in the
engine). The first build's rationale, "a continuous mountain ridge", is replaced by what the render shows (section 9.5,
`sheets/stamp_kept_vs_dropped_s4.jpg`, 800 km seed 4, the same tree and constants with only the stamps' retention changed): see
there. In short, with the stamps kept the stamped ridge is land in `S0` and stays ground in `join_envelope`; the arc's envelope
then stands on it, so the arc is one source stacked on another, and the result is not a continuous mountain range (the first
build's wording) but a hairline wall of land, 295 km long and 3.8 km wide on seed 4, peaking at 9.4 km. With them dropped the arc is the only source, as the collision stamps already are under the switch. The cost is that
`S0` changes on seeds 3 and 4 (above): the field's sea level in its own units moves, the metres B13b reads hold. The rule is
now guarded by `a_belt_takes_the_island_arc_stamp_off_at_the_front_tier_only` (the truth table of `belt_replaces_stamp`).

## 4. Sheets (opened and looked at; the first build's, the follow-up's are in section 9.4)

`sheets/<world>_s<seed>_f1_cb4_arc_x1.jpg`: the renderer's x1 frame, panels f1 | CB-4 | here, 800 km seeds 1-4 and 1 600 km
71077345. `sheets/np_<world>_s<seed>_{full,arc_crop}.jpg`: the same three arms shaded by `tools/rend.py` (numpy, crude
light), the whole map and an arc-centred crop; the renderer's x4/x16 frames (`C:/cw/arc_out/fin_fr`, 800 MB, not
copied) are centred on the map, not the arc. What they show:

- **Seed 2 (west arc):** the old one-cell ridge is gone; in its place a broad, flat shelf and, at the map's south edge, one
  crescent island (peak 2.7 km); the rest of that arc lies off the map. Two or three islands in view: a chain only just.
- **Seed 1:** the f1 ridge along the south coast is now a shelf with one small island at the upper right of the crop and
  the strait structure behind the coast; no bridge.
- **Seed 4 (west):** two islands 130 km and 155 km long separated by a 35 km strait, the second joined to the mainland. They
  are straight-edged bands about 25-50 km wide: the arc runs straight and its crest width is constant, so the shape is
  the arc's, not noise's. **Not realistic enough**: a chain of rounded islands of unequal width would read better; the
  next step is a second, finer noise on the crest gate's edge.
- **1 600 km 71077345:** the clearest chain: five or six small islands strung NE-SW along a shelf across the bay mouth where CB-4
  had open sea. **Seed 3:** the arc is off the crop; the land and coast are CB-4's (the stripes on the land at the top right
  are the folds, CB-6's washboard, not this lane's). No fold stripes ride any island (change 2).

## 5. Island census, first build (`harness/island_census.txt`, `tools/isl2.py`; the follow-up's census is in section 9.3)

Connected components of the cells that are land in the finished world and sea in `S0` (all of them: arc islands, islets,
and CB-4's own emerged core cells off the arcs), 8-neighbour, 8 km^2 and over; length is 4 sigma of the principal axis.

| World | cells (km^2) | islands | area median (max) km^2 | length median (max) km | peak median (max) m | nearest-neighbour spacing median km |
|---|---|---|---|---|---|---|
| 800 km seed 1 | 12 922 (1 972) | 3 | 460 (1 396) | 29 (89) | 674 (1 858) | 144 |
| 800 km seed 2 | 8 395 (1 281) | 3 | 16 (1 027) | 13 (56) | 84 (2 674) | 69 |
| 800 km seed 3 | 6 775 (1 034) | 4 | 168 (379) | 15 (26) | 658 (1 713) | 174 |
| 800 km seed 4 | 45 376 (6 924) | 10 | 14 (3 832) | 7 (155) | 1 381 (2 754) | 16 |
| 1 600 km 71077345 | 8 694 (5 306) | 18 | 44 (1 995) | 15 (108) | 432 (5 151) | 71 |

Against the real arcs: the Aleutians hold about 17 700 km^2 of land along some 1 800 km of arc, about 10 km^2 per km
(Wikipedia, Aleutian Islands; Britannica gives 1 800 km); Unimak is 4 070 km^2 and Unalaska 2 720 km^2 (Wikipedia). Seed 4's
largest island (3 832 km^2) is Unimak-sized, its total 6 755 km^2 on an arc of some 300-500 km (my reading of the sheet) is
13-22 km^2 per km, up to twice the Aleutians'; seeds 1-3 are well under. Spacing: volcanoes down the Alaska Peninsula
about 50 km apart (the Geophysical Institute's Alaska Science Forum, "Volcano spacing"; ten Brink 1991, Geology 19:397-400 says
arc spacing is fairly uniform but its abstract gives no figure); the census's nearest-neighbour spacing is 16-174 km, with
few islands per map, so it neither confirms nor contradicts 50 km. Amchitka Pass is 80 km wide and 76 to 1 800 m deep
(Wikipedia, Amchitka Pass); the strait here is 35 km on seed 4.

**Citations re-checked 2026-12-19, and what was dropped.** Re-checked by search: the Alaska Peninsula's 50 km (it is the
Forum's figure, not ten Brink's abstract's: the doc comment is corrected), the Aleutians' area and length, Unimak and
Unalaska areas, Amchitka Pass's width and depth range (Wikipedia, not NOAA's pass study as RESUME had it: the NOAA study gives
areas, +23 % for Amchitka). **Dropped, not re-checked:** "Honshu 2.8 volcanoes per 100 km" (arXiv 2310.19326), "passes under
20 km in the east" and "about 14 large islands" (the study's and `belt.rs`'s old comments), and the Aleutian cone heights
(1-2.9 km), which stay in a doc comment marked recalled.

## 6. Tests and mutants

- `cargo test --release -p cartalith-terrain --lib belt::` and `-p cartalith-engine --lib belt_causal` green after the final
  code; `python -I cartalith-native/tools/par_test.py` on the final tree rebased onto origin/main 20c54fec: 7 474 passed, 0 failed, 230 ignored, 81 binaries, doctests 1 passed.
- New tests: `only_the_arc_crest_grows_an_edifice`, `the_core_rule_does_not_run_on_an_arc`,
  `the_islands_are_the_arc_cells_raised_over_the_coast` (terrain), `island_cells_are_left_out_of_the_sea_level_solve` and
  the land-over-the-share assertion in `belt_causal_stands_an_island_chain_on_the_front_tier_arc` (engine).
- Named mutants (`tools/mutants.py`, log `harness/mutants_final.log`): 22 named mutants, 22 killed (`harness/mutants_final.log`: the 15
  first-build mutants re-run on the final code, the log stops at a duplicated anchor; `mutants_final2.log`: the 7 new ones; the first log stops at a
  duplicated anchor, fixed in `mutants.py`). **Two survived the first build** (`engine_oo_stamp_kept`, `engine_islands_counted`;
  `harness/mutants_final3.log`): both have a guard since the follow-up, section 9.6.

## 7. Reproducing

As CB-4's README section 11: `cargo test --release -p cartalith-godot --test mrb_belts --no-run`, then `tools/run_v5.sh <exe>
<tag>` (arms f1;w1;c0), `tools/run_fin.sh` (the final c0 runs with frames), `cb3b_split.py --f bs_f:f1 --pair fin_f:c0,bs_f:w1
<stems>` against the CB-4-tree dumps `bs_f` (f1, w1), `tools/emerg.py`, `isl2.py`, `sheets2.py`. Switch-off identity:
`harness/id_new_coast_digests_final.txt` (18 lines, `coast_detail` k1 and f1 on region800, region3200 and world40k, seeds
12345, 4242, 71077345) is equal line for line to CB-4's `id_new_coast.txt` (diff, 2026-12-19).

The follow-up: build the harness (`cargo test --release -p cartalith-godot --test mrb_belts --no-run`), run arm `c0` (and `f1;w1` for the
held-out seeds) with `MRB_FIELDS`, then `python -I tools/arc_score.py <c0 dir> <CB-4's bs_f dir>` (B13a, emerged area, islands, km^2
per km), `cb3b_split.py` (B13a/B13b), `tools/isl2.py` (census), `tools/sheets3.py` (sheets); the stamp render is the same run with the
`ARC_OO` arm of `belt_replaces_stamp` removed from the engine. The `coast_detail` digests: `COAST_WORLDS=region800,region3200,world40k
COAST_SEEDS=12345,4242,71077345 COAST_ARMS="k1;f1" cargo test --release -p cartalith-godot --test coast_detail -- --ignored --nocapture`.
Section 4's sheets were overwritten by the follow-up's (four panels, f1 | CB-4 | first cores | follow-up; git has the first build's).

## 8. Left

First build's list, as it stood: rounded, uneven islands on a straight arc and B13a on seeds with a wide core (both done in
section 9); the arc-centred x4/x16 renderer frames (still open); a 3 200 km view of the same arcs is the full tier's and
unchanged. Section 9.7 has what is left now.

## 9. The follow-up (2026-12-19): smaller islands, ragged shores, guards (Ruling KR (c))

Fitted on the harness worlds with a scratch environment hook in `arc_field` (a comma list of the constants, removed before the
commit), judged on the sheets; the final constants are in `belt.rs` with their reasoning. Harness binary built from the final
tree; all numbers below are read from this folder's files.

### 9.1 What changed

| Constant | First build | Follow-up | Why |
|---|---|---|---|
| `ARC_ISLE_KM` (along-arc island noise, km) | 45 | 30 | islands were 130-155 km bars on seed 4; a finer noise averages over more islands, so land per km of arc is within 4-9 on the harness worlds (2-17 before) |
| `ARC_ISLE_BAND` | (0.45, 0.65) | (0.52, 0.72) | the share of the arc that stands |
| `ARC_ISLE_GAIN` | (0.25, 2.2) | (0.25, 2.0) | a lower cone has a narrower footprint; the highest islands read 2.2-2.3 km |
| `ARC_CORE_BAND` | (0.65, 0.88) | (0.72, 0.92) | islands over the crest's inner part only |
| `ARC_SHELF_M` | 600 | 650 | inside Amchitka Pass's 76-1 800 m |
| `ARC_EDGE_NOISE_KM`, `ARC_EDGE_JITTER` | none | 20 km, 0.35 | the crest gate's edge moved by a value noise (`arc_edge_noise`), so shores are ragged |

The edge noise is read in planet km (one place, one value in every window, bar CB-C4). Fitting on seed 4's sheet: jitter 0.15
changed nothing visible; 0.5 at 12 km gave hooks and lagoons; 0.3-0.4 at 20 km gave bays and capes; 28 km gave smooth ovals.
The finer noise alone (jitter 0.15, 0.5, 0.35) does not change the islands' area; the area came from the four constants above.

### 9.2 Bars, first build against follow-up (`bars/b13_split_final.jsonl`, `bars/b13_split_arc2.jsonl`; `harness/arc_per_km_before_after.txt`)

Arc length is the area of the S0-sea crest mask over four times the mean distance of its cells to its edge (`tools/arc_score.py`;
no skeleton, so no scikit-image); the Aleutians read about 10 km^2 per km (section 5). `emerged` is every cell that stands over
the sea and was under S0's coast: the arc's islands and CB-4's own emerged collision cores, so the 1 600 km worlds'
km^2 per km is an upper bound for the arcs.

| World | B13a before | B13a now | B13b before | B13b now | emerged km^2 before | now | km^2 per km before | now | islands >= 8 km^2 before | now |
|---|---|---|---|---|---|---|---|---|---|---|
| 800 km 123456 (full tier) | -0.0029 | -0.0029 | +65.7 % | +65.7 % | - | - | - | - | - | - |
| 800 km seed 1 | +0.0034 | +0.0022 | -16.1 % | -15.7 % | 1 972 | 1 340 | 6.2 | 4.2 | 3 | 2 |
| 800 km seed 2 | -0.0006 | +0.0040 | -4.6 % | -4.1 % | 1 281 | 3 608 | 2.8 | 7.9 | 3 | 7 |
| 800 km seed 3 | -0.0028 | -0.0027 | +4.4 % | +4.4 % | 1 034 | 1 047 | 6.0 | 6.1 | 4 | 5 |
| 800 km seed 4 | **+0.0104** | +0.0038 | +2.5 % | +4.0 % | 6 924 | 3 223 | 16.8 | 7.8 | 10 | 5 |
| 1 600 km 31337 | **+0.0058** | +0.0015 | +6.2 % | +6.2 % | 17 126 | 7 617 | 14.3 | 6.3 | 18 | 32 |
| 1 600 km 4242 | +0.0023 | +0.0016 | -4.2 % | -4.1 % | 7 206 | 5 812 | 8.5 | 6.8 | 20 | 26 |
| 1 600 km 71077345 | +0.0019 | +0.0023 | -2.7 % | -2.8 % | 5 306 | 6 216 | 5.8 | 6.8 | 18 | 19 |

- **B13a is within 0.005 on every harness world** (largest +0.0040, seed 2). **B13b is within 15 % wherever it was**; seed 1's
  -15.7 % is CB-4's own (-17.0 %), a hair better than the first build's -16.1 %. 123 456 is the full tier and untouched.
- **Seed 3 barely moves** (emerged 1 034 -> 1 047 km^2): its emerged cells are mostly CB-4's own emerged cores, which the follow-up
  does not touch (I did not separate the two kinds here).
- Seed 2 and 71077345 got more land per km than before, because the finer noise puts more islands where the first build's
  coarse noise had left a gap; the worlds' spread is the point: 4-9 against 3-17. The Aleutians' 10 sits above all of them; B13a
  is what keeps the islands here under it (the Kurils and the Lesser Antilles, which look denser than the Aleutians, are not
  sourced in this lane).
- **Held-out worlds, not used to fit** (800 km seeds 5-10, `bars/b13_split_heldout_arc2.jsonl` against the first build's
  `bars/b13_split_heldout_firstcores.jsonl`; f1 and w1 from `ho_f`): B13a first build -> now: seed 5 -0.0006 -> -0.0025, 6 +0.0031 ->
  -0.0005, 7 **+0.0162** -> +0.0041, 8 -0.0058 -> **-0.0095**, 9 -0.0020 -> -0.0030, 10 +0.0056 -> +0.0015. The first build was
  over the bar on seeds 7 and 10 and fell; seed 8 is under the bar on the other side, and it is CB-4's: with no islands at all
  (arc gain set to its low end, same tree) seed 8's B13a is -0.0107, so the front belt's land share is the cause, and the
  first build's larger islands hid it. B13b (first build -> now): seed 5 +6.6 -> +8.9 %, 6 -11.4 -> -11.4 %, 7 +2.1 -> +7.7 %, 8
  +15.5 -> +15.9 %, 9 +50.9 -> +51.3 %, 10 +22.1 -> +22.3 %: seeds 8-10 are over 15 % in both builds, by CB-4's plains and not by
  the arcs (moved by 0.4 points). Land per km on 5-10: 3.9, 2.7, 6.6, 3.8, 9.4, 5.9.
- **3 200 km and the planet are bit-identical to the first build** (`np.array_equal` on the finished height, 5 + 5 worlds), and
  800 km 123 456 too; the switch-off `coast_detail` digests are 18 of 18 equal line for line to `harness/id_new_coast_digests_final.txt`
  (`harness/id_new_coast_digests_arc2.txt`). The islands on the front tier change the whole map's heights through the
  field's normalisation (the highest peak), so 800 and 1 600 km differ almost everywhere by small amounts.

### 9.3 Census (`harness/island_census_arc2.txt`, `tools/isl2.py`)

| World | cells (km^2) | islands | area median (max) km^2 | length median (max) km | peak median (max) m | nearest-neighbour median km |
|---|---|---|---|---|---|---|
| 800 km seed 1 | 8 779 (1 340) | 2 | 603 (1 154) | 38 (64) | 1 723 (2 085) | 102 |
| 800 km seed 2 | 23 644 (3 608) | 7 | 177 (1 533) | 27 (111) | 1 897 (2 177) | 69 |
| 800 km seed 3 | 6 862 (1 047) | 5 | 39 (379) | 16 (26) | 641 (1 713) | 171 |
| 800 km seed 4 | 21 124 (3 223) | 5 | 375 (1 756) | 26 (92) | 1 637 (2 216) | 169 |
| 1 600 km 71077345 | 10 184 (6 216) | 19 | 40 (2 617) | 14 (153) | 498 (5 151) | 39 |
| 1 600 km 31337 | 12 480 (7 617) | 32 | 34 (1 169) | 14 (57) | 255 (6 092) | 44 |
| 1 600 km 4242 | 9 523 (5 812) | 26 | 16 (1 733) | 10 (119) | 125 (2 547) | 51 |

Seed 4's largest island fell from 3 832 to 1 756 km^2 (Unalaska is 2 720, Unimak 4 070); lengths top out at 92 km (the first
build's 155). The peaks of 5-6 km on the 1 600 km worlds are collision cores, not arcs.

### 9.4 Sheets (opened and looked at)

`sheets/np_<world>_s<seed>_{full,arc_crop}.jpg`, four panels each: f1 (the old stamps) | CB-4 | first arc cores | follow-up
(`tools/sheets3.py`, numpy relief); `sheets/<world>_s<seed>_f1_cb4_arc_x1.jpg`, the renderer's x1 frames, f1 | CB-4 | follow-up;
`sheets/np_heldout_region800_s{7,10}_arc_crop.jpg`, first build | follow-up on held-out worlds.

- **Seed 4:** the two straight bars (130 and 155 km) are gone. In their place: a 25 km islet at the arc's west end (**not rounded**: the
  verifier found it a straight-sided quadrilateral with near-vertical ends, grid-aligned; section 10 fixes that), a 90 km
  island with bays and capes (peak 2.2 km), the mainland-joined stretch ragged, and two islets south of the map's cape. Unequal
  sizes, straits of several tens of km. Not an Aleutian chain (five islands), but the shores and the sizes read as an arc.
- **Seed 2:** the clearest: a chain of four or five elongated islands strung SW-NE along the shelf, 20-100 km each, ragged shores, straits
  between (the first build had three).
- **1 600 km 71077345:** sparser than the first build: a few thin islets on the shelf across the bay mouth; the big bar is gone.
  **31337:** the arc's islands are small and many, the folds on the mainland (CB-6's washboard) are not this lane's.
- **Held-out seed 7:** the first build's bar in the bay is replaced by open sea and a few islets; a couple of the smallest read as
  round pimples (a single noise peak), the one remaining blemish.
- The renderer's x1 frames show the islands at the same positions as the numpy sheets; the x4 and x16 frames are not copied (800
  MB; centred on the map, not the arc).

### 9.5 The stamp-drop render (the README section 3 rationale, backed)

`sheets/stamp_kept_vs_dropped_s4.jpg` (left: the stamps kept, the engine's `belt_replaces_stamp` arm for `ARC_OO` removed; right:
the follow-up, same constants, seed 4 at 800 km; `harness/stampkept_census.txt`). On the left a hairline of land runs across the sea
at the top left and again at the bottom right, one or two cells wide; as a census component it is **295 km long, 3.8 km wide on
average, 1 110 km^2, peak 9 352 m** (six components over 8 km^2; the follow-up has five, none over 98 km of extent or 2.2 km high). Right: no such wall, the islands only. This is the old stamp's own ridge (a cell-sized
polyline stamp, the f1 build's "one-cell ridge" of section 4) standing on top of the arc's envelope: two sources for one feature,
and the first one is the wrong shape and 7 km too high. The 800 km seed 2 window has a continental arc and no `ARC_OO` stamp, so
it is identical both ways (checked: same emerged area), and the change shows where an ocean-ocean margin crosses the window.
Kept, B13a reads +0.0037 against +0.0038 (the hairline's cells are few); the bars do not see it, the render does.

### 9.6 Tests and mutants (`harness/mutants_arc2*.log`)

- New: `the_crest_gates_edge_is_rough_where_the_island_stands` (a straight strip, the island standing: the shore's width takes at
  least four values), `the_edge_noise_is_in_planet_km_and_varies` (planet-km purity, range, second lattice, 8-60 km stretches);
  engine: `a_belt_takes_the_island_arc_stamp_off_at_the_front_tier_only` (the truth table of `belt_replaces_stamp`, extracted from
  `tectonic_substrate`'s inline `retain`) and `the_island_cells_stand_over_the_land_share_in_the_generated_world` (800 km seed 2:
  over the share by at least three quarters of the island cells; counted in the pool it reads 26 over the share against 100).
  `belt_causal_leaves_an_enclosed_sea_out_of_the_late_breach` now reads the land share over the cells that are not island arcs'
  (**why it changed**: B13a on that 1 024 x 656 world read +0.0064 with the islands, over its 0.005 bar; **the claim that the
  test "still turns it red" without the rule was wrong**: the breach moves the land share over non-island cells by only about 0.005,
  not the 0.035 once cited, and the named mutant survived (verifier, 2026-12-20). Section 10.4 replaces the read).
  `only_the_arc_crest_grows_an_edifice` expects 100 m (3 000 x 0.25 - 650).
- Named mutants, each killed in isolation (`tools/mutants.py`; `harness/mutants_arc2.log` the first two, `mutants_arc2b.log` the
  rest, `mutants_arc2c.log` the first build's 22 re-run on the final code): `edge_jitter_dropped`, `edge_jitter_const_zero`,
  `edge_noise_one_lattice`, `edge_noise_constant`, `edge_noise_wavelength_tiny` (survived until the 8-60 km check was added,
  then killed; also `_long`), `edge_jitter_huge`, `isle_km_long`, `engine_oo_stamp_kept`, `engine_oo_stamp_dropped_full_tier`,
  `engine_stamp_collision_kept`, `engine_islands_counted`. The two survivors of the first build are the last two groups' guards.
  Not guarded by any unit test: the fitted values themselves (`ARC_ISLE_BAND`, `ARC_CORE_BAND`, `ARC_ISLE_GAIN`, `ARC_SHELF_M`,
  the edge constants' exact values): they are labelled judgement, guarded by the bars and the census here.

`python -I cartalith-native/tools/par_test.py` on the final tree rebased onto origin 41441f32: 7 480 passed, 0 failed, 231 ignored,
81 binaries, doctests 1 passed (the same run before the rebase: 7 478).

### 9.7 Whole-land median, the wall fix (`harness/land_median_wall_fix.txt`)

Median height of the land above the sea, metres, by build (the CB-4 tree, the wall fix alone, the first arc cores, the follow-up):

| World | CB-4 | wall fix | first cores | follow-up |
|---|---|---|---|---|
| 800 km 123456 | 811 | 811 | 811 | 811 |
| 800 km seed 1 | 797 | 895 | 930 | 934 |
| 800 km seed 2 | 778 | 803 | 870 | 858 |
| 800 km seed 3 | 514 | 589 | 588 | 588 |
| 800 km seed 4 | 512 | 629 | 659 | 638 |
| 1 600 km 31337 | 728 | 735 | 759 | 755 |
| 1 600 km 4242 | 621 | 684 | 618 | 617 |
| 1 600 km 71077345 | 848 | 851 | 841 | 841 |

The wall fix (`belt::on_ground`: a core cell that a stamp alone sank is ground like the land beside it) raised the front tier's
whole-land median by 25-117 m on seeds 1-4 and 1 600 km 4242 (seed 3 514 -> 589 m, seed 4 512 -> 629 m) because the core stood
on a wall of un-levelled ground before; the full tier (123 456) and 71077345 hardly move. This is the intended consequence of the
fix and not a regression: the wall was the bug (RESUME item 3). The 1 600 km 4242 median then falls back by 66 m with the first
arcs (684 -> 618); the cause is not isolated here. 3 200 km and the planet have no front-tier cores, so no shift.

### 9.8 Left

The arc-centred x4 and x16 renderer frames; seed 8's B13a (-0.0095, CB-4's, section 9.2) and B13b on held-out seeds 8-10 (over
15 %, CB-4's); a few round single-peak islets on the smallest islands (held-out seed 7); Kurils and Lesser Antilles checks
against real arc land per km, which are recalled here, not sourced. CB-6's Rust follows in `belt.rs`.

## 10. The second follow-up (2026-12-20): ragged island ends, a chain, the app's world, three tests (verifier's findings on `0f5bb3fb`)

The independent verifier's verdict on `0f5bb3fb` was "land with notes, fix first". Its scripts and renders are in `C:/cw/vka_out/`
(not copied). Six findings, all fixed here; the island-end defect (4) is a realism fix and not a question (Ruling KR (c)).
The harness binary was rebuilt from this tree (`cargo test --release -p cartalith-godot --test mrb_belts --no-run`) and its heights
checked equal to a build with only the test-instrumentation field added (`BeltEnvelope::arc_stamps`; 800 km seeds 4 and 7,
`np.array_equal`). All numbers below are read from this folder's files.

### 10.1 What changed in the generator (finding 4)

Seed 4's west islet was a straight-sided quadrilateral (about 200 m of height over 2 km at its ends, about 70 rows of straight edge on
the 2 048-cell frame, aligned to the grid). **Cause, found by dumping the zones, the envelope and the finished height
(`tools/` of this tree's scratch, not kept): the sides were ragged since the first follow-up (the crest gate's edge noise) but the ends came
from the island noise alone, a 30 km value noise crossing its narrow smoothstep band: on a strip about one lattice wide an isoline
of a value noise runs along the lattice.** Seed 7 was one round cone and a dot because the 30 km noise left a long arc one or two
peaks.

| Constant | First follow-up | Now | Why |
|---|---|---|---|
| `ARC_WARP_KM` (new) | none | 25 km | the island noise is read at the cell's position moved by up to this much on each axis (`arc_warped`, two independent `arc_rough` fields of wavelength `ARC_EDGE_NOISE_KM`): isolines are no longer lattice lines |
| `ARC_ISLE_JITTER` (new) | none | 0.10 | a fine noise added to the island noise's value (`arc_isle_jitter`): ends and flanks stand over a ragged iso-line |
| `ARC_ISLE_KM` | 30 | 24 | islands about 24 km long with about 24 km of strait: 50 km centre to centre, the Alaska Peninsula's spacing; seed 7 and others read as chains |
| `ARC_ISLE_BAND` | (0.52, 0.72) | (0.56, 0.76) | the share that stands: with the warp (at 30 km) the app's own world read +0.0058 at the old band, over the bar (10.2) |

`arc_rough` is the old `arc_edge_noise` body with the salted seed as a parameter; `arc_edge_noise` calls it with the same salt, so
the crest gate is unchanged. Fitted with a scratch environment hook in `arc_field` and the arc constants (removed before the commit), judged on the
sheets and the app-flag world: a warp of 12 km (wavelength 25) left straight ends; 25 km (18) gave teardrops and hooks; 30 km (40)
smooth blobs; 20 km with a jitter of 0.12 broke seed 4's west bar into an archipelago; 24 km with the band (0.56, 0.76) put a chain of six or seven islets on seed 4
and on seed 7 and kept the app's world under the bar (+0.0031; the first follow-up's band with the warp, at 30 km, read +0.0058 there; (0.54, 0.74) with gain 1.8 and a 700 m shelf at 24 km +0.0042, not kept).

### 10.2 Bars, before (`0f5bb3fb`) and now (`bars/b13_split_arc3.jsonl`; `harness/score_arc3.txt`, `harness/island_census_arc3.txt`)

Same definitions as section 9.2. "per 100 km" is islands of 8 km^2 or more over the arc length of `tools/arc_score.py`, in hundreds of km.

| World | B13a before | now | B13b before | now | km^2/km before | now | islands >= 8 km^2 before | now | per 100 km before | now |
|---|---|---|---|---|---|---|---|---|---|---|
| 800 km 1 | +0.0022 | +0.0027 | -15.7 % | -16.0 % | 4.2 | 4.9 | 2 | 8 | 0.6 | 2.5 |
| 800 km 2 | +0.0039 | +0.0004 | -4.1 % | -4.6 % | 7.9 | 3.9 | 7 | 8 | 1.5 | 1.7 |
| 800 km 3 | -0.0028 | -0.0028 | +4.4 % | +4.4 % | 6.1 | 6.0 | 5 | 4 | 2.9 | 2.3 |
| 800 km 4 | +0.0038 | +0.0024 | +4.0 % | +4.1 % | 7.8 | 6.0 | 5 | 13 | 1.2 | 3.1 |
| 1 600 km 31337 | +0.0015 | +0.0007 | +6.2 % | +6.3 % | 6.3 | 5.0 | 32 | 47 | 2.7 | 3.9 |
| 1 600 km 4242 | +0.0016 | -0.0000 | -4.1 % | -2.8 % | 6.8 | 3.7 | 26 | 28 | 3.1 | 3.3 |
| 1 600 km 71077345 | +0.0023 | +0.0010 | -2.8 % | -2.4 % | 6.8 | 3.7 | 19 | 32 | 2.1 | 3.5 |
| *held out, not used to fit* | | | | | | | | | | |
| 800 km 5 | -0.0025 | -0.0014 | +8.9 % | +8.0 % | 3.9 | 6.0 | 14 | 21 | 5.4 | 8.0 |
| 800 km 6 | -0.0005 | +0.0022 | -11.4 % | -11.2 % | 2.7 | 8.9 | 7 | 12 | 3.0 | 5.2 |
| 800 km 7 | +0.0041 | +0.0033 | +7.7 % | +7.9 % | 6.6 | 5.8 | 16 | 21 | 2.4 | 3.1 |
| 800 km 8 | -0.0095 | -0.0075 | +15.9 % | +15.6 % | 3.8 | 7.3 | 8 | 10 | 2.4 | 3.1 |
| 800 km 9 | -0.0030 | -0.0034 | +51.3 % | +51.5 % | 9.4 | 7.9 | 7 | 10 | 3.9 | 5.6 |
| 800 km 10 | +0.0015 | +0.0006 | +22.3 % | +22.3 % | 5.9 | 4.4 | 8 | 11 | 2.8 | 3.9 |

- **B13a is within 0.005 on every world but 800 km seed 8** (-0.0075, was -0.0095), and seed 8 is not the arcs': its switch-off arm stands at a land share of
  0.3118 against the archetype's 0.30 (the reference's coast bin), and the switch-on arm at 0.3043, 0.0043 over the archetype. B13b moves by
  1.3 points at most (4242 -4.1 to -2.8 %); seeds 1, 8, 9, 10 stay where they were (CB-4's plains: seed 1 -16.0 % against CB-4's -17.0 %).
- Islands per 100 km of arc: mean 2.6 before, 3.8 now (down on seed 3, whose arc is 172 km). Land per km of arc 3.7-8.9 over the 13 worlds.
  **Seed 2 lost the chain of four or five elongated islands it had on the SW-NE shelf** (section 9.4): it now has one island on the shelf, a hook and islets
  (`sheets/np3_closeup_region800_s2_before_now.jpg`); the 24 km noise is another realisation and that stretch happens to fall low. The count
  of islands on it is 8 against 7; the look is poorer on that world and better on seeds 1, 4, 5, 6, 7.
- 3 200 km and the planet (5 + 5 worlds, `region3200` and `world40k` seeds 12345, 31337, 4242, 810621, 71077345): finished heights
  bit-identical to `0f5bb3fb`'s (`np.array_equal`).

**The app's own world** (800 km, 1 024 x 656, the app's height flags; the verifier's finding 5: +0.0064 there against the 0.005 bar;
`bars/app_flag_world_b13.txt`, read by a scratch test in the previous tree and in this one):

| Seed | B13a before | now | B13b before | now |
|---|---|---|---|---|
| 2 | **+0.0064** | +0.0031 | -15.0 % | -15.0 % |
| 4 | +0.0025 | +0.0013 | -11.0 % | -10.7 % |
| 7 | +0.0042 | +0.0030 | -23.0 % | -23.0 % |

B13a is within the bar on all three. **B13b on this world is at or over its 15 % bar before and after** (seeds 2 and 7): it is the front tier's plains, CB-4's open item, and the islands
do not move it (0.3 points). The engine test `belt_causal_leaves_an_enclosed_sea_out_of_the_late_breach` now asserts B13a on seed 2 here (all cells, islands included).

### 10.3 Switch-off identity and the goldens

The 18 `coast_detail` digests (`region800`, `region3200`, `world40k` x seeds 12345, 4242, 71077345 x arms `k1` and `f1`, `harness/id_new_coast_digests_arc3.txt`) are
identical, line for line, to `harness/id_new_coast_digests_final.txt`: with `tect.belt_causal` off nothing moves. The 3 200 km and planet
finished heights with it on are bit-identical to `0f5bb3fb`'s (10.2). Defaults and the `js_reference` goldens are covered by `par_test.py` (10.5a).

### 10.4 The three tests (findings 1 to 3)

1. **The late-breach test caught nothing** (finding 1). `belt_causal_leaves_an_enclosed_sea_out_of_the_late_breach` read the land share over the
   cells that are not island arcs'; its mutant (drop `&& !deep_sea(i)` from the late breach's mask) moved that share by only about 0.005
   (0.3024 against 0.2975 non-island, 0.3009 off), inside the bound. Now it reads the sea itself: the enclosed sea cells (no path of under-sea
   cells to the border) deeper than the 50 m notch cap number over 2 000, **4 079 as built, 530 with the mutant**; and, second, bar B13a on the app's
   world (all cells, within 0.005; 10.2). The stale numbers (0.3012, 0.3357) and section 9.6's claim are corrected above and in the test's doc.
2. **The stamp guard covered the helper, not its call** (finding 2): `belt_replaces_stamp(pl.kind, false)` at the call survived all 16 belt tests.
   `BeltEnvelope::arc_stamps` now counts the ocean-ocean polylines left in the stamped field; the test
   `the_island_arc_stamp_is_taken_off_in_the_front_tier_world_only` reads it on the 800 km 160 x 102 windows of seeds 1, 2, 3, 5, 6
   (front tier: 0 left; with the call's `front` as `false`: 18, 47, 22, 18, 35) and 4, 26 (full tier, gate open: 2 and 60 stay). Both
   mutants (`front` as `false`, as `true`) are red.
3. **`only_the_arc_crest_grows_an_edifice` passed on its one seed** (finding 3). **The test was wrong, not the code.** A `CORE` strip two cells
   (20 km) wide blurs (sigma 1.6 cells) to 0.47 at its middle, `ARC_EDGE_JITTER` 0.35 lifts that to 0.82 where the noise is high, over
   `ARC_CORE_BAND`'s 0.72, so a crest that narrow may sprout; that is the jitter acting as a second gate, by design (it was
   undocumented: `ARC_EDGE_JITTER`'s doc now says so). The front tier's narrowest core is 40 km. The test now uses a strip one cell wide (peak 0.25 + 0.35 = 0.60, under
   the band on every seed) and runs 40 seeds, for the strip, the forearc and the all-core window. Before: 14 of 59 seeds failed the old
   two-cell form (verifier), one edifice 708 m.
4. New tests for this follow-up's code: `an_islands_ends_are_ragged_not_cliffs` (eight seeds on a straight strip: a cliff is a row where half the strip stands or falls
   at once; 6 of 1 100 ends as built, 26 of 843 with the warp off, 46 of 821 with the warp and jitter off), and
   `the_island_warp_and_jitter_are_bounded_pure_and_read`. `the_island_cells_stand_over_the_land_share_in_the_generated_world` now
   reads the app's world (the 160 x 102 window it read has only 23 island cells since the ragged islands, too few to tell the mutant apart: 2 652 cells over the share as built,
   1 223 with the islands counted in the pool).

### 10.5 Mutants (`harness/mutants_arc3.log`, run in isolation by `tools/mutants.py`, one literal each, restored in `finally`)

All 45 mutants in `tools/mutants.py` run, one at a time, each **KILLED** (`harness/mutants_arc3.log`; none survived). New: `warp_dropped` (`ARC_WARP_KM` 0, caught by
`an_islands_ends_are_ragged_not_cliffs`), `jitter_dropped`, `warp_y_is_x`, `warp_not_read`, `jitter_not_read`, `warp_doubled`, `warp_noise_constant` (all
`the_island_warp_and_jitter_are_bounded_pure_and_read`), `engine_stamp_call_front_false` and `..._true` (the call itself, `the_island_arc_stamp_is_taken_off_in_the_front_tier_world_only`),
`engine_late_breach_deep_sea_dropped` (finding 1's named mutant, `belt_causal_leaves_an_enclosed_sea_out_of_the_late_breach`), `isle_band_first_build` (a band of (0.35, 0.60) on the same test's B13a).
`isle_km_long`'s literal was updated (30.0 to 24.0). Correction (2026-12-20 verifier): `engine_late_breach_deep_sea_dropped` reds the enclosed-sea read alone too (530 cells against the 2 000 bound, with the B13a leg disabled in a scratch copy); a wide `ARC_ISLE_BAND` is caught by the B13a leg.
The ragged-end test does not catch the jitter alone (9 of 1 080 cliffs against 6 of 1 100); `the_island_warp_and_jitter_are_bounded_pure_and_read` does.

### 10.5a `par_test.py`

`python -I cartalith-native/tools/par_test.py` on this tree: passed 7 486 after the rebase onto origin 66cc390b (7 483 before it), failed 0, ignored 231, doctests 1 passed / 0 failed (the previous run read 7 480).

### 10.6 Sheets (opened and looked at)

`sheets/np3_*`, four panels each, f1 (the old stamps) | CB-4 | `0f5bb3fb` | now (`tools/sheets3.py`, numpy relief): `np3_region800_s{4,7,2,10,9,1}`,
`np3_region1600_s71077345`, each as `_full` and `_arc_crop`; `np3_closeup_*_before_now.jpg`, two panels, before above and now below.

- **Seed 4:** the straight-sided quadrilateral at the west end is gone: a chain of six or seven small islets across the shelf, ragged shores, hooks and
  teardrops, unequal in size (the largest 431 km^2, was 1 756 km^2: the single 90 km island is now smaller); the long 90 km island with bays is replaced by two or three
  smaller ones. Not an Aleutian chain but it reads as one.
- **Seed 7 (held out):** the bay's single cone and dot are now a chain of five or six islands, shores ragged.
- **Seed 2:** see 10.2: the SW chain is lost, one island, a hook and islets remain; the north coast's fragments are as before.
- **1 600 km 71077345:** a string of small ragged islets down the shelf (32 of 8 km^2 or more against 19).
- **Held out, seed 10:** the two big islands of the previous build are a scatter of small ones and fewer.
- Taper: the islands' flanks are cones with ragged iso-lines; I did not measure a flank slope.

### 10.7 Prose (finding 6)

`ARC_EDGE_JITTER` (moves the shore about 10 km, not "a few", and is a second gate: now said), `ARC_EDGE_NOISE_KM` ("12 km gave hooks" was at jitter 0.5), `ARC_ISLE_KM`
(land per km 3.7-8.9 over all 13 worlds, "4-9" was the harness worlds only and held-out read 2.7-9.4 before), section 9.4's "rounded" (above), `ARC_EDGE_KM`'s
"a few km" (about 10).

### 10.8 Left

Seed 2's SW chain; the arc-centred x4/x16 renderer frames; seed 8's B13a (-0.0075, a baseline 0.0118 over the archetype) and seeds 8-10's B13b (CB-4's plains); the
app-flag world's B13b (-15.0 % seed 2, -23.0 % seed 7: CB-4's, plus up to about 20 points from the earlier arc commits on some seeds; verifier 2026-12-20). No flank slope was measured. The sources of the arc land per km (Kurils, Lesser Antilles) are
still recalled, not cited.
