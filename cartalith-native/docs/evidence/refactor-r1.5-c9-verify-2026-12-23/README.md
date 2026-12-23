# C-9 verification (verifier, 2026-12-23)

Branch `r1.5-c9-verify` on `r1.5-c9` (head `7364cca84`, base `212c0a06c`). Worktree `C:/cw/shellc`, build folder `C:/cw/shellc-target`, quick profile, `-j 3`.
Nothing of the lane's code was changed; every patch below was put in and taken out in `finally` (`git status` clean after each). No full suite, no push.
Logs in `logs/`, tools in `tools/`. The measuring modules (`c9v*.rs`) are throw-away test modules wired into `cartalith-godot` by `wire_*.py`.

**Verdict: MERGE as a switch that stays off.** One test gap (mutant 1), nothing wrong in the code.

## 1. Switch off: nothing moves
`tools/c9v_dig.rs` builds the whole app world (heights, sea level, water map, towns, roads, sea lanes, channels, receivers) and prints an FNV digest. The same file was
built on the base (`212c0a06c`) and on the head (switch untouched = off). 21 worlds at 1024 wide (the 18 of item 2 plus three without a caldera) and the 150 km map at 2048:
**22 of 22 digests equal** (`logs/digest_*`).

## 2. Switch on, own worlds (36 candidates scanned, 18 run; seeds 1301 to 38123, none of the builder's)
`logs/scan_36_candidates.txt`, `logs/check_1024_18_worlds.txt`, `logs/check_150km.txt`. 15 worlds with floors on 1024-wide maps (isl, volcanic, archipelago; 150 to 2400 km), three planets, the 150 km map (builder's seed 4242) and a second 150 km map (6151).
- Sea level equal in all. Floors that were land: deepest 300.0000 m, none over 300.001 m (one 1e-6 m scrap in an early run was f32 rounding, rerun in `check_n1_rerun.txt`).
- Bay or lake: a floor is sea exactly when its water reaches the map's edge; I counted it by my own flood fill, 4- and 8-connected: 0 wrong in all 18 worlds (open floors called lake 0, closed called sea 0). 150 km maps: all floors are lakes (515, 589).
- Towns in water: 0 on and off. Road points on water: equal to off (one pre-existing cell in c13, both arms). Roads or towns on a floor cell: 0. Sea lanes on dry land: never more than off.
- Rivers: ends by kind [sea, lake, edge, dry, hollow]: dry and hollow 0 everywhere, on and off. Channel cells on a floor: 0. River ends into a floor: 0 to 8 per world, all end in sea or lake.
- Land that was sea floor inside a rim and already deeper than 300 m before the collapse keeps its old depth (`.min(before)`), so "at most 300 m" holds for the floors that were land. Sea cells inside rims move a lot (up to 33 km: the old collapse had put them 8 to 33 km below the sea; `logs/diff_1024_three_worlds.txt`).
- Synthetic (`tools/c9v.rs`, `logs/synthetic_and_property.txt`): a caldera over the date line (both sides found, 72 and 38 cells), the same from the far side, two overlapping (149 cells, no duplicate), one at the corner (41): deepest 300.0 m, no cell outside the list moved, none lowered, none brought above the sea. Property test of `settle_calderas`, 200 random sets: order of depths kept, never deeper than allowed, never lowered, cells outside the list untouched, 0 breaches. My two supervolcano cases made no floor (my stamp, not a finding): the supervolcano's ellipse is covered only by the builder's unit test, see mutant 1.

## 3. The land outside the calderas: river-cut confirmed
150 km, seed 4242 (`logs/diff_150km_m150.txt`): outside the floors 18,820 land cells differ, **2,086 by more than 1 m** (builder: 2,085), 2,069 of them within 6 cells of a channel; the remaining 17 move at most 43.8 m; largest 505 m on a flank. With `carve_rivers` off: **0 cells differ**. Same on the 1024 worlds c02, c13, c22 (land in both: 475, 545, 144 with rivers, 0 without). Edifice tables identical on and off. The same world twice, switch off: 0 differ. Cause: the new bay or lake changes where water drains, and the river carve follows it.

## 4. Old project (app route, `tools/_c9v_probe.gd`, library built with the switch following `C9V_ON`)
An old project made with the switch off (seed 2417, isl, 1024, key a7288b14) and the populated fixture (seed 24601): opened with the switch on, key equal to the off run; saved and reopened: same key; regenerate with switch off: same key (a7288b14); with switch on: 666dc1ee, the key of a world made fresh with the switch on. Fixture: regenerate key equal on and off (no caldera there), 15 user items kept, 7 unfitted, same in both. `logs/old_project_switch_*.txt` differ in exactly that one line.

## 5. "The original row names the wrong cause for fjords": YES
The original (`OUTSTANDING_WORK.md` row "Ice opening a fjord", Ruling LC item 22, the old `land_at_remap` line of `stage_graph.txt`) says the coast hold lifts back land the ice cut below the sea. I patched `glacial_pass` to count what the ice itself takes from above the sea to the sea or lower (`logs/ice_pass.txt`): 10 own worlds, six at 66 to 74 degrees and two at 62 to 80: at most **5 land cells per world, deepest 1.8 m** (builder: 8 cells, 1 m; same order). A hold that lifts at most five cells cannot be what stops a fjord. The plan row's "same cause as ice" (REFACTOR_PLAN C-9) is therefore not true; one fix does not serve both.

## 6. Mutants (not the builder's 16) and clippy
`logs/mutants.txt`, controls green. 1 SURVIVED: `super_site.as_ref()` replaced by `None` in `old_volcano_kinds`' call of `calderas_below_the_sea` (the supervolcano's floor never looked for): lane tests `caldera_sea` and `stages::relief` stay green, so the stage-level hand-over of the supervolcano is untested. 3 KILLED: deepest floor read from `before`; depth law without the range factor (`m_per_unit`); ellipse search cut at `cy + b`.
Clippy (`cartalith-terrain`, `cartalith-engine`, all targets): 7 warnings in the touched files, **0 on a line the branch added** (`logs/clippy_touched.txt`).

Not run: the full suite, GT-frame, windows with pictures, devices, timing.
