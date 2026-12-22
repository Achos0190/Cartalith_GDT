# `r1.5-userdata` verified: FIX FIRST, three small ones (2026-12-22)

Merged tree: `r1.5-userdata` `3763a77c` + `claude/codebase-refactor` `3d8e79ba`, no conflict. World: seed 24601, whole world, 256 x 128,
13 settlements, unless said. Cases: `tools/_v08_probe.gd`, output `logs/probe_facts.txt`. One world: a case shows that a fault exists.

**A, B, C and the smaller faults of the second round are fixed** by the same steps as then. **OG-11a and NQ-5 hold.** What follows is about
the button and the held settlement layer.

## Fix first

| # | Fault | Steps and result (case) | Fix |
|---|---|---|---|
| 1 | **A note on a label or a map icon loses it.** Such a note is filed by a number made from the mark's place, and the turn moves the mark without the note. `label_move` and the icon tool do move it | a note on a label, an icon, a pin; press the button: 0, 0 and 1 found again. Not in `not_turned`, not in `regenerate_unfitted` (`all`) | re-file these links in `turn_marks`, as `label_move` does (`LinkStore::reassign_entity`); a report row is not enough, since nothing is unclear about where they belong |
| 2 | **The world's own name styles are not saved while the layer is held.** `project_save_with_documents` writes `entities/name_styles.json` only when there is a settlement layer on the map | own style as world default and on faction 2; press, save, reopen, regenerate: no default, no copy of the style, and the names no longer count as recorded, so "Rename all" leaves all 13 alone (`styles`) | write it for a held layer too (`civ` or `turned_civ`), its used styles included |
| 3 | **After the button the map is drawn from old water and shading.** No cache key changes, unless the world has a forced lake | map picture against the same world reopened: 25 354 of 32 768 pixels differ (`stale`, picture 1); 6 957 cells below the sea read as land (`lakes`); tiles baked before keep their key (`baked`). **Older than this branch:** the R0 library gives the same count | give the turned world a new `world_epoch`, and drop its baked tiles |

![top: after the button; bottom: the same world reopened](1_map_after_the_button_live_then_reopened.png)

**One condition for merging before FX-08b:** `app.gd::_center_landmasses` now tells the user the opposite of what happens ("discarded",
"stay where they are"). Change that text in the same merge.

## The button, one of everything

Positions compared in the saved files, each moved by the turn's 110 columns; the ground's own grids moved by the same (`tools/turned.py`).
Right: labels, edits of generated labels, icons, pins, a drawn way, a route and a journey (with a break at the new edge), the selection, biome
paint, colour marks, painted borders, forced lakes, a conflict with its anchor, a frozen town, landmark names, map pictures, notes on
settlements, provinces, landmasses, factions and pins, the recorded sculpting, the sculpt draft (twice across the edge, by design),
uncommitted paint and borders (equal to committing first), settlements, factions, religions, recorded years with towns and roads, the faith
simulation. Pressing again on a centred map changes no member and keeps undo; on a region it refuses. Press, save, reopen, regenerate, and
regenerate again: nothing turns twice. Two real turns (110, then 255 columns): 13 of 13 towns and all labels right.

## The layer while it is held

Populate (both), recompute, roads, drop, edit, delete, add or remove a faction, rename all, put on the map, a border stroke: refused, nothing
changed. Saved and reopened twice, a missing file opened, a missing image imported, another seed refused: it comes back whole. A new world and
another project take nothing of it along. Clear ways clears the drawn ways and routes only. "Clear places" pressed then does nothing, and the settlements come back
with the regenerate. The refusal says "Center landmasses discarded it": it should say that a regenerate brings it back.

## OG-11a, afresh

- `_forcedlakes_probe`, windowed: 15 of 15 here; on the R0 library red in exactly A3, P5, Q2, Q4.
- Over the whole map instead of the forced cells: atlas lakes and the paint gate agree with the drawn water in every cell of a project without a
  settlement layer, also after a second forced lake, and on a turned, reopened and regenerated world. With a layer on the map 1 or 2 cells of 196 608
  differ, 66 of 32 768 right after a lake stamp until the next recompute: the layer's own copy of the water, not this change.
- Moving the sea live without a settlement layer leaves the paint gate behind (10 193 cells): the lane's own open point 2.
- **The three sheets, rendered again from this build, are pixel for pixel the approved ones** (sheet 3: seed 810621, 1024 x 655, 1 200 km).
- H-02: heights that are not numbers can only come from a file; the image import reads whole numbers.

## NQ-5 in the app

Debug and release library: 13 of 13 checks. In the real shell (`tools/_v08_shell.gd`) the user reads "opened maps.ctl — 1 damaged cell in the
height map, 64 in the temperature map and 96 in the rainfall map were filled in from the cells around them; your file is unchanged until you save".
Hash and date of every file unchanged after opening, editing and regenerating. Tiles baked from a damaged world are cleared. An all-damaged save is refused by both readers;
the shell says only "the engine refused the save".

## Mutants

Control green (`logs/mutants.txt`). Own, killed: `year_changes_not_turned`, `lake_change_not_told`, `held_borders_not_saved`, `rain_not_repaired`.
**Own, survived:** `conflict_anchor_stays`, `border_draft_stays`, `measurement_stays`: the product does the first two right (`all`, `drafts`) and the
third by reading (`measuring` shows only lengths), but no test holds them; add one check each. The builder's two that had not been run against their new tests, `empty_grid_not_skipped` and `landmasses_not_followed`: both killed.

## Gates on the merged tree

| Gate | Result |
|---|---|
| GT-par | passed 7714, failed 0, ignored 249; 123 names added against R0, 0 gone |
| GT-world | 420 lines, `cfc29afb...`: the C-2 preparation's record |
| GT-bench CPU, GT-coast `b1;c9` | both digests equal; 30 of 30 |
| GT-switch | the C-2 preparation's four hashes |
| GT-save, GT-func, GT-has, GT-layer | io 4 and app 1 passed; the 4 known lines added; the expected set; 13 passed |
| Keep gate, cases, damaged saves, forced lakes | 6 passed; 351 checks; 13; 15; none failed |
| clippy | 911 against 913; 6 new, all known, none in this branch's files |

Not run: GT-frame, the GPU arm, a device.
