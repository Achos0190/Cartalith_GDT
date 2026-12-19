# Arc cores on the front tier (CB-4b, Ruling KR): islands without the sea level moving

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

Dropping the `ARC_OO` polyline stamps from `S0` at the front tier is **kept**. With the stamps kept, the stamped ridge
(land in `S0`) stays ground in `join_envelope`, floored at a quarter of its stamped height, and the arc's 1.1 km
envelope stands on top of it: a continuous mountain ridge, the opposite of a chain with straits, and a second source for
one feature. With them dropped the arc is the only source, as the collision stamps already are under the switch. The cost
is that `S0` changes on seeds 3 and 4 (above) and that `engine_oo_stamp_kept` survives every unit test (below): the
sheets and B13b guard it.

## 4. Sheets (opened and looked at)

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

## 5. Island census (`harness/island_census.txt`, `tools/isl2.py`)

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
  duplicated anchor, fixed in `mutants.py`). **Two survive, as expected:** `engine_oo_stamp_kept` (no unit test reads the stamps left
  in `S0`; the sheets and B13b guard it) and `engine_islands_counted` (the engine's test window is 128 x 128 cells with about
  90 island cells, too few to tell a solve that counts them: land over the share reads +65 with the exclusion and +42 without;
  B13b on the harness worlds is its guard; `harness/mutants_final3.log`).

## 7. Reproducing

As CB-4's README section 11: `cargo test --release -p cartalith-godot --test mrb_belts --no-run`, then `tools/run_v5.sh <exe>
<tag>` (arms f1;w1;c0), `tools/run_fin.sh` (the final c0 runs with frames), `cb3b_split.py --f bs_f:f1 --pair fin_f:c0,bs_f:w1
<stems>` against the CB-4-tree dumps `bs_f` (f1, w1), `tools/emerg.py`, `isl2.py`, `sheets2.py`. Switch-off identity:
`harness/id_new_coast_digests_final.txt` (18 lines, `coast_detail` k1 and f1 on region800, region3200 and world40k, seeds
12345, 4242, 71077345) is equal line for line to CB-4's `id_new_coast.txt` (diff, 2026-12-19).

## 8. Left

Rounded, uneven islands on a straight arc (section 4); B13a on seeds with a wide core (section 2); the arc-centred x4/x16
renderer frames; a 3 200 km view of the same arcs is the full tier's and unchanged.
