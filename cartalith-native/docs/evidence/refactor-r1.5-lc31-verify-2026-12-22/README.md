# R1.5 LC-31, the check (river depth in the causal order, `causal_tail`, off by default)

Branch `r1.5-lc31-verify`, from `r1.5-lc31` (`a8ac2100b`, code change `cc2a3abd0`), with `claude/codebase-refactor` (`338a5d17b`: C-5, C-6b, the 300 m dome cap) merged in
(`36b40831e`). Worktree `C:/cw/t8`, target `C:/cw/t8-target`. Every number below is from a binary built from the tree at hand, one job at a time, `-j 3`, 3 test threads.
Nothing in the lane's code was changed. No picture was opened; the rivers of every measurement are the ones the generator keeps (`ws.channels`, `river_mask`), not a re-drawing.
My measuring harness is `tools/lv.rs` (a throw-away test module, wired in and out again by `tools/wire_v.py`, which restores the sources byte for byte; `git status` was clean after each build).

## 1. Verdict: MERGE, with the items of section 8 told to the owner

No fault that changes anything with the switch off, no river in the sea, no river that ends dry, no town on water, no wrap-seam error found. What I found is a missed bar the lane
already told (3b), four river mouths left behind a sill of at most one metre, two places where my mutants are not caught by any test (`mutants.txt`), a finding about the
planner's discharge that is older than this step, and some cuts through real ridges. None of them is a reason to hold the merge; the owner should know all of them.

## 2. The merged tree (step 1)

Conflicts: `volcano_cx_bars.rs` (both arms kept, `causal_tail` and `aged`) and `stage_graph.txt` (the refactor side taken, then regenerated with `STAGE_GRAPH_WRITE=1`). Red without a git
conflict: `stage_graph.rs` (`RULES = [("reference", 44), ("causal", 69)]`, `OPEN_STEPS = ["C-4", "C-7", "C-8"]`), and the causal record, as the C-5/C-6b check said.

| Stage record on the merged tree, all switches off | Result |
|---|---|
| `stage_reference.txt` (reference order), worlds and 19 traces (`--features stage-trace`) | unchanged, ok |
| `every_switch_reaches_a_reference_world` | ok |
| `stage_reference_causal.txt` | red on `app_800`, `no_carve`, `ice`, `volcanoes_near`, first at **S23b**; recorded again |
| What moved in it | only those four worlds, only S23b (late kinds), S23c, S23d, S23e, S24, S19g channels and carve (not on `no_carve`), K6, S25 and the world fields field, temperature, rainfall, flow_discharge, volcanoes. **Nothing at or before S22.** `app_3200`, `app_planet`, `rock_ws`, `golden_passes` did not move. The same stages and the same four kinds of world move in the reference record from the dome cap, so the cause is the dome cap, not LC-31 |
| `stage_graph` | 14 passed after the regeneration |

## 3. Switch off: nothing changes (gates, `gates/`)

Binary of the merged tree, quick profile (`lc31g`: release, no LTO, 16 codegen units; the digests do not depend on it). Source of the references: the task, `REFACTOR_PLAN.md` §2, and the coordinator's
independent figures on the refactor head (`refactor-r1.5-seammaths-verify-2026-12-22/`).

| Gate | Got | Wanted | |
|---|---|---|---|
| GT-bench CPU | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235` (43 settlements, 60 ways) | the same | equal |
| GT-bench GPU | `terrain=1cc4d6f53d934736 civ=8e0465ff7dce3852` | the same | equal |
| GT-world | 1 855 lines (C-2 made it one line per parameter). The 413 lines that are not `params` are **equal** to the C-2 preparation's `world_lines.txt`, by name and value; only the `params` lines differ (7 old lines against 206 per route) | only `params` | equal |
| GT-coast | 90 digests, **90 of 90 equal** to the coordinator's `coast_digest_table.md` (33 of them differ from R0, by the dome cap only) | the same | equal |
| GT-export | `ed579ee2496165c2` over 12 artifacts | `ed579ee2496165c2` | equal |
| GT-lod | `24554e6069c08462` | the same | equal |
| GT-info | `2c69715e08a2c163` over 96 tiles | G0-k's | equal |
| GT-switch | dumps `K` and `N` hash as R0's (`99df3498…`, `6e52791f…`); `A` and `E` differ from R0's by three added lines each: `causal_tail`, `volc.age_weathering`, `crater.own_age`, all `false`. LC-31 touches no `params` file | R0 + the step's keys | equal |
| GT-save (io route) | `resave_gate` 4 passed, 1 ignored | pass | pass |
| GT-layer | `layering` 13 passed | pass | pass |
| GT-par | `par_test.py --workers 1 --threads 3 --heavy-threads 3`: **passed 7690, failed 0, ignored 250, binaries 86**, doctests 1 passed. By name, **0 of R0's 7 535 test names are gone**, 100 are new | 0 failed, no name gone | pass |
| GT-lint | 988 against R0's 991; 5 extra, 8 gone (`gates/lint.txt`): the extras are the four known gate-file warnings (`export_digest.rs` x2, `info_tile_digest.rs`, `tests/layering.rs`) and one `collapsible_if` in `stages/surface.rs` that is the moved copy of one that is gone from `lib.rs`; no new error | no new unique diagnostic | pass |

Also read, not only run: the shared bodies. `carve_channel_network` and `carve_graded_network` both call `carve_network(.., grade)`, with `None` for the first; `breach_belt_pits` and `breach_belt_valleys`
both call `breach(.., corners)`; `stages::Causal(false)` is what `tail_reference` passes. The 19 reference traces being equal stage by stage agrees with that.

## 4. The bars with `causal_tail` on, on my own worlds

Worlds none of which the lane or the C-2 check used (`tools/lv.rs`, `WORLDS`): `z60` (seed 161803, 60 km), `z150` (8675309), `z400` (271828), `z800` (600613, World Structure on), `z1600`
(123454321), `z3200` (90210), `z40k` (161803, the wrapped planet), `zice1200` (8675309, latitudes 78 and 55), `z2400` (65537), `z800b` (1000003), `z400b` (35711, World Structure on); two more planets
(seeds 16 and 38, picked because 16 puts three times the even share of land on the seam) for section 6. Three arms: today (switch off), C-2 (causal order with the reference carve and breach: `V_RULE=c2`),
new. 2 048 columns unless said. The whole table is `bars_table.txt`; the raw lines `run1_gw2048.txt`.

| Bar (new against today / C-2) | Result |
|---|---|
| Every river reaches the sea or a lake | dry ends: today 12 to 394 per world, C-2 0, new **0** on all 11 worlds |
| No river cell in the sea; bed not above the land | 0 and 0 on every world and arm (C-2 and new) |
| Mouths shut by a diagonal step | today 0 to 12, C-2 0 to 16, new **0 to 2**; four in all, section 8 item 3 |
| Steps up of over 0.5 m / over 5 m | new lower than C-2 on every world (z3200 1 700 / 1 343 against 1 775 / 1 423; z60 8 633 / 3 555 against 17 788 / 5 558) |
| Cells cut over 500 m (carve, on the river and beside it) | today / new: z60 326 569 / 245 094, z150 56 088 / 33 081, z400 9 587 / 2 435, wide maps 1 387 to 7 774 / **0 to 51** |
| Cells cut over 1 000 m | z60 103 357 / 87 020, z150 812 / 248, z400 784 / 585, wide maps 13 to 361 / **0 to 11**. (z60 is 29 m a cell: its valleys are cut as a share of the height scale per cell, as today) |
| **Closed hollows over 20 m, dry (the bar the lane missed)** | seven wide maps together: today 2 397, C-2 2 380, **new 2 445** (+65, +2.7 % over C-2): z3200 1 499 / 1 498 / 1 559, z800 187 / 182 / 190, z1600 359 / 353 / 355, z2400 110 / 110 / 106, z40k 76 / 71 / 64, zice1200 95 / 97 / 99, z800b 71 / 69 / 72. **Confirmed missed**, the size and sign the lane gives |
| Why (README says pockets beside the channel) | `hollow_diff`: hollows of new with no cell in a hollow of C-2: z3200 84 of 1 861 (82 touch a channel; median 1 cell, 90th 4 cells, deepest 147 m), z800 8 of 205, z1600 8 of 379, z150 17 of 69, z60 20 of 34, z400 5 of 114. **None touches ground the breach raised.** The other way (in C-2, not in new): z3200 18, z40k 11, z2400 3. So: one- to four-cell pockets beside a channel, from the valley's side cells, **explanation correct**. Nobody would see a single cell 24 m deep at 1.5 km a cell |
| Flat valley floors (cells whose eight neighbours are within 0.5 m, not lake) | wide maps: new 34 706 against today 40 745 and C-2 46 579 (lower). **Close maps: z60 482 024 against 395 706 (1.22 times today), z150 267 362 against 240 704 (1.11), z400 18 136 against 18 984 (0.96).** My cut is 1.1 to 1.2 times, not the lane's 1.5 to 1.6; the definition differs, the direction is the same |
| Where the extra flat land is | z60: near a river (within 3 cells) 265 035, breach-filled 81 919, other 135 070 (today 210 344 / 64 751 / 120 611). So mostly valley floor along the rivers, as the README says. The fall on level ground is the Lacey slope (median 0.43 m a km at z60, 0.40 at z150, 0.10 to 0.29 on 400 km and up), a plain falling a few tenths of a metre a kilometre, which is what a flood plain does. **I did not look at the pictures** (the owner has, and approved them in Ruling LC item 41); by numbers a user would not see it as wrong |
| Lakes | z800 lake cells 8 330 / 8 297 / **3 522**, z800b 3 773 / 3 778 / 3 031, z1600 and z3200 −5 %. `lake_diff`: in z800 the four bodies that vanish (2 968, 1 016, 293 and 161 cells) stood **2 m above the sea** in C-2 (its carve had cut the ground from 132 to 361 m, 98 to 302, 487 to 904, 390 to 744 m down to the floor) and stand at the old height in new, which equals the height before the breach in both arms. They were pools in a trench C-2's own carve had made; same for z1600 (1 069, 189, 129, 112 cells), z400b, z800b, zice1200 and 3 of the 4 bodies of z3200 (at 2 m in C-2). A few real basin lakes also change, both ways: z60 295 cells at 2.8 km vanish and 392 appear elsewhere, z150 33 against 179; they are small |
| Towns | counts today / C-2 / new: z60 40/40/40, z150 40/40/40, z400 46/44/42, z800 49/49/48, z1600 52/52/52, z3200 48/54/51, z40k 50/44/50, zice1200 42/41/45, z2400 47/47/49. **None on water** on any world and arm. In a closed hollow of over 20 m: z40k 4 / 2 / 2, z2400 5 / 5 / 4 (not worse than today). New against C-2: towns more than 12 cells from any C-2 town with no ground or water change within 12 cells: z60 4, z150 0, z400 4, which is the lane's "7 of 60 follow the towns around them" |

### Flat floors where the bed meets the land floor

At 512 columns on 150 km (cell 290 m) the median fall of a level step is 0.000 m a km and 18 % of the steps (471 of 2 666) fall exactly nothing. Eight dumps (`run6_z150_gw512.txt`, `run4_zero.txt`): the
ground is already level before the carve, 0.1 to 2.5 m above the sea, and the bed sits on the land floor (0.49 m above the sea) for four cells and more; at 2 048 on z40k it is the same, 1.65 m, 3 441 of 31 268
steps. **A river on a coastal shelf cannot go below the floor the carve keeps over the sea**, so it is flat there; the Lacey fall is not applied on purpose below it. At 1 024, 2 048 and 4 096 columns the median ratio of
bed fall to Lacey's is 1.00 on z150 and z3200 (512 columns of z3200 too).

## 5. The rule itself

- **Lacey's constant.** I opened a text (slideshare "11 silt theories Lacey's theory", and NPTEL's note): the slope is `S = f^(5/3) / (3340 Q^(1/6))` with `Q` in cumecs and the silt factor `f` about 1; `P = 4.75 √Q`. The
  lane's `3340` with `Q` in m³/s is that metric form, **not a units mistake** (I had first suspected a cusec/SI mix). A mutant that puts the imperial 1 830 there is killed.
- **Bed depth.** `0.27 Q^0.4`: the exponent is Leopold and Maddock's downstream depth exponent `f = 0.40` (USGS Professional Paper 252, 1953; width 0.5, depth 0.4, velocity 0.1); the coefficient is the planner's own, a
  judgement: 0.27 m at 1 m³/s, 4.3 m at 1 000, 10.7 m at 10 000.
- **Units and cell size.** The ratio of the bed fall on level steps to Lacey's (`lacey` lines), median: z150 1.00, z400 1.00, z800 1.00, z3200 1.00, z40k 1.00, **z60 0.79** (the lowest: the valleys of a 60 km map are steep, so
  fewer steps are level); C-2's was 60 to 85. Cell sizes: 29 m, 73 m, 195 m, 391 m, 781 m, 1.56 km, 19.6 km; resolution sweep of z3200 at 512, 1 024, 2 048, 4 096 columns: 1.00 at each (`run2*.txt`). Q medians 0.009 m³/s (z60) to 1 160 (planet).
  Very small discharge: floored at one cell of rain; very large (planet maximum 932 129 m³/s, depth 0.27 · Q^0.4 about 66 m) raises no panic in any world; the fall of a step is positive by construction (`prev - fall`).
- **One runoff figure for the planner and the carve.** The constants are one (the lane's test asserts them equal: `DEPTH_COEFF_C 0.27`, `DEPTH_EXPONENT_F 0.4`, `RUNOFF_M3S_PER_KM2 0.01`). **The discharge field they multiply is not one**:
  the carve reads the trace's `flow_for_network` (before the carve), the planner reads `ws.flow_discharge` (computed on the finished land). Along the rivers, final / trace: median **0.84 to 0.93 from 400 km up, 0.012 at 150 km, 0.016 at 60 km**, the 10th percentile near 0 and the 90th 1.1 to 1.3 everywhere (`lacey` lines). It is the same in C-2's arm, so it is older than LC-31; I did not measure today's. Meaning: on close maps the planner sizes a river
  from about a hundredth of the discharge the carve cut for, so its hull and depth class are smaller than the bed that was cut. I did not find why (a re-route on the finished land is my guess; the flat shelves are the other end of the same thing). Not
  a fault of this step; **the owner and whoever works on the planner should know**.
- **No rivers, held coast, ice, resolution.** A world without rivers: the causal record's `no_carve` world, unmoved by LC-31 (section 2). Ice: `zice1200`, all bars as above. Held coast (the 1 m sill): it is the
  place of the four shut mouths (section 8 item 3). Resolution: section above. A held-coast world on its own, and a `river_density = 0` world, I did **not** generate separately.

## 6. The breach and the wrap seam

- Cuts: lowered cells (new): z60 64 650, z150 51 762, z400 18 594, z3200 13 165, z40k 1 970. Of the cuts over 100 m, those **between two different steepest-descent sinks** (a ridge between two separate valleys): z60 15 of 3 416,
  z150 9 of 2 496, z400 6 of 1 098, z3200 9 of 4 874, z40k 28 of 739, z2400 2 of 535, none on the other worlds; median depth 150 to 220 m, the deepest 621 m (z60) and 1 361 m (z400). The reference breach cuts none of them. Under 4 % of the cuts on any world
  (the planet, with 5 km cells, the most); the rest are the same-valley walls the lane describes (needed for water classified over four neighbours).
- Breach cuts over 100 m / 300 m / 1 000 m: z60 3 416 / 951 / 1, z150 2 496 / 422 / 0, z400 1 098 / 370 / 66, z3200 4 874 / 1 951 / 191, z40k 739 / 285 / 24. Carve and breach together over 1 000 m (today / new): z400 784 / 651, z3200 225 / 192, z40k 361 / 35, z150 812 / 248, z2400 87 / 5; zice1200 1 / 1; never above today's.
- **Basins** (a 4-connected hollow of over 100 cells that the breach got): z1600 39, z3200 83, z40k 36; drained to within 5 m: 4, 10, 0; most are kept. The largest drained: z1600 5 744 cells, 225 m (in C-2's arm too).
- **Wrap seam.** The breach treats the seam as an edge, corners included (the lane's OG-11c): confirmed in the code (`if nx >= gw || ny >= gh { continue; }`). Effect measured on two planets that put land on the seam (seed 16: 1 536 land cells in
  the three columns on each side, 333 % of an even share; seed 38 none) with C-2 and new: hollows touching the seam 2 116 cells in both arms (no new one), dry ends 0, shut mouths 4 → 0 (seed 16) and 3 → 1 (seed 38), no river cell in the sea
  (`run5_seam.txt`). **No error found at the seam.** The carve's own seam rule (`world && dx == w - 1`) is not seen by any test: my mutant that removes it survives, and on those two planets it changed none of my counters either (`run8_seammut.txt`), so I could not show what it does; it is untested, not shown wrong.

## 7. Regenerate, edits, undo, save, reopen (`run4_edits.txt`)

The C-2 check's `c2v_edits`, run on this tree with the switch off and on, region, planet and a world without ice (gw 640): **with the switch on, every line holds as designed on all three worlds**: erode then undo, sea up and down,
recompute: field, temperature, rainfall and flow equal after; towns equal; a sculpt stroke moves nothing outside its tiles (0 cells); save then reopen: world equal and towns equal; save, reopen, recompute: equal; a forced lake: all six cells water, 0 others changed. The one line that reads `false` is `regenerated equal`: a reopened project says `causal_tail = false` (this tree has no default and no save key yet), so regenerating it makes the old order's world. That is what `R15_FIXES` in the switch-on commit is for; test it there. With
the switch off the same test shows the old behaviour (erode+undo and the rest not equal, 11 023 cells moved outside a sculpt's tiles on the planet): that is **today's**, the very thing C-2 cured. The drawn line of the app against its bed
(`fit.rs`, which needs the app's `river_geometry`) I did not run: it needs a Godot process.

## 8. What I found, for the owner

1. **Missed bar 3b**, closed hollows over 20 m: +2.7 % over C-2 on the seven wide maps; real, small, pockets of one to four cells beside a channel. Told by the lane; confirmed.
2. **Planner against carve: the discharge field differs on close maps** (section 5). Older than this step.
3. **Four river mouths stay behind a sill**: z1600 (1070, 359) bed 6.2 m, sides 6.8 and 11.9 m; z40k (538, 39) bed 0.3 m, sides 1.2 and 1.6 m; z40k (440, 173) bed 0.5 m, sides 1.0 m; seed 38 (2 024, 43) bed 0.4 m, sides 1.0 m (`run7_shut.txt`). Not on the seam. Each is a sill of 0.5 to 0.9 m over the bed; three are on the held coast's one-metre level, the fourth is 6 m above the sea. The lane's "four left" is right.
4. **Cuts across a ridge between two valleys**, under 4 % of the breach's cuts, deepest 621 m at 29 m a cell and 1 361 m at 195 m a cell; the owner's sheets showed these (he counted 7 569 over 500 m with the belts).
5. **Mutants of mine that no ordinary test catches**: the carve's seam diagonal and the valley's 4-unit cap (`mutants.txt`). Five more are caught only by the ignored causal record (`stage_reference_worlds_causal`), which a plain `cargo test` does not run. A row for the lane's "tests": a canyon that
   runs north-east to south-west, a river across the seam, an order-8 river.
6. Flat valley floors on close maps: 1.1 to 1.2 times today by my cut, as approved.

## 9. Mutants of my own (`tools/mutants_v.py`, `mutants.txt`)

14, none of the lane's 17. Tier 1 is every ordinary test of hydrology, terrain, engine (lib, `stage_graph`, `stage_reference`) and the `carve`, `river` and `volcano_cx` tests of `civ_it`; tier 2, for what tier 1 does not kill, the ignored record
`stage_reference_worlds_causal` with `--features stage-trace`. Control on the clean tree: no failure, before and after. **7 killed by ordinary tests, 5 by the record only, 2 survive.**
Survivors: *a diagonal step across the seam is not seen by the carve*; *a valley may be wider than four units*. Killed by the record only: discharge floor `max(1.0)` to `max(0.0)`; a wall cut outside the flank mask; the breach's corners reduced to the north-west to south-east line (so no
test but the record has a canyon that runs the other way); the breach opening an already closed cell; the taper above one. (A first run of mine used `cargo test -q`, whose output my parser did not read, so every mutant "survived"; those two runs are discarded, the file is the third.)

## 10. The switch-on list (the C-5/C-6b check's §11 and C-2's §9), with LC-31

What LC-31 does to it: **no new file, no new key, no new parameter.** It adds no row to the list. The files named there stay as they are, with these changes in the values:

- `stage_graph.rs`: `RULES [("reference", 44), ("causal", 69)]` and `OPEN_STEPS ["C-4", "C-7", "C-8"]` (both are in my merge commit); `stage_graph.txt` regenerated. `stage_reference_causal.txt` is recorded on this tree (switch off; the causal record does not depend on the default).
- **Values to record anew on the final tree with the switch on, which are of the old rule in C-2's list:** `knowledge_eval_{24601,71077345,9137}.json`; `fh_r2_baseline` `AT_CURRENT` (relations, belief, urban; the roster must not move); `g1_baseline` manpower, the `ea0` lines and `G1_0`; the
  `resave_gate/*.app.tsv` (the keys only); the two old-save digests of `params_mapping.rs` for a regenerated world (earth `0x481c1b2e1f464325`, classic `0x5cdc02ad074faba3` are of the switch-on regenerate: they move; **I did not take their new values, the switch is off in this tree**);
  the seed of `port_candidates_move_onto_the_shore` (314159, chosen for C-2 alone: look again, as the C-5/C-6b check says); GT-world, GT-coast, GT-export, GT-lod, GT-info on the switched-on tree.
- **Do not move:** `stage_reference.txt`, the JS goldens, `0x1cb0_c51d_202c_0989` and `0x208c_1e74_0e96_eaa0` (the switch-off digests of `params_mapping.rs`).
- **GT-bench with the switch on** (`params::defaults()` plus `p.causal_tail = true`, this tree, C-5 and C-6b still off; `gates/on_bench*.txt`):

| Arm | Digest |
|---|---|
| CPU, 800 km, seed 12345 | `terrain=94e0b54e024d1cca civ=3012d1737416a3a1 settlements=42 ways=59` |
| GPU (`SNAP_GPU=1`) | `terrain=be1ff710af2db404 civ=73e04e47e15626c9 settlements=41 ways=55` |
| world40k (`SNAP_WORLD=1`), CPU | `terrain=f326a3e8783ed23d civ=dbae91e9f89d8e11 settlements=50 ways=72` |

  (The tree switched off gives `c88c4ad7cf4a64f9` / `23d3e0d8aa93d235` and the GPU pair of section 3.) These three are what the switch-on commit should see with the switch on and the other two off; with C-5 and C-6b on as well, record them again.

## 11. The timing, prepared and not run

`quiet_time.py` of the C-2 check times three binaries in `C:/cw/c2v`: `r0.exe` (R0's own, there), `old.exe`, `new.exe`; their old and new are of C-2 **without** LC-31. For C-2 with LC-31 against today:

1. `bash tools/timing_build.sh C:/cw/t8/cartalith-native C:/cw/c2v --release` (about 12 minutes each, two builds): `old.exe` is this tree as it is (switch off, today) with the one bench line `SNAP_NOICE`; `new.exe` is the same
   with `p.causal_tail = true;` in `params::defaults()` (what the bench builds its world from). It restores both sources by a trap and ends with `git status`. **Keep the C-2-only binaries** under other names first (`new.exe` and `old.exe` are overwritten).
2. On a quiet machine, nothing building and no Godot (the script refuses otherwise): `python -I docs/evidence/refactor-r1.5-c2-verify-2026-12-22/tools/quiet_time.py`. About 25 minutes. It judges OG-7: the new total median against 1.10 times the greatest R0 total, and against old.
3. The lane's own note: the carve touches 7 % fewer cells on the wide maps and 27 % fewer on 150 and 400 km; the breach's flood gains four looks a cell.

## 12. Not run

- Timing (section 11), GT-frame, GT-func, GT-has, GT-deny, the app route of GT-save, and any window of the app: no Godot process was opened. No picture was looked at.
- The drawn line against the bed (`fit.rs`, section 7), a world with `river_density = 0` of its own, a held-coast world of its own.
- Today's order's final flow against its trace flow (section 5).
- The planner's use of the river (hull classes, boats) on the new beds: only the constants were compared.
- A world at 100 m a cell on a 60 km map was taken as the 29 m one; 5 km a cell is the planet at 2 048 and z3200 at 512.

## Files

`bars_table.txt`; `run1_gw2048.txt` (11 worlds, three arms); `run2*.txt` (Lacey ratio, resolution sweep); `run3*.txt` (lake and hollow differences, zero-fall steps); `run4_edits.txt`, `run4_seam.txt` (which seeds put land on the seam), `run4_zero.txt`;
`run5_seam.txt`; `run6_z150_gw512.txt`; `run7_shut.txt`; `run8_seammut.txt`; `mutants.txt`; `gates/`; `tools/` (`lv.rs`, `wire_v.py`, `gates_v.sh`, `mutants_v.py`, `timing_build.sh`, `table_v.py`, `sum_v.py`).
