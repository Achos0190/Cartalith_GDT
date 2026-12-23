# R1.5, four shell finds and the picked journey stops (FX-16c, FX-16d, FX-16e, FX-17b, G1)

2026-12-22. Branch `r1.5-shell-finds`, from 4277df83a. One commit a step. Windows 11, Godot 4.8-stable, debug DLL. "Before" is a copy of the
branch point with its own DLL, "after" the branch. All runs under a scratch APPDATA. Every fault was made to happen before it was fixed.

## 1. FX-16c: a right click offered Delete for a way that is not drawn

**Cause.** The pick asked the engine for the nearest way. The engine does not know what the map leaves out.

**Fix.** `WorldGen::way_pick_all` (in place of `way_pick`) answers every way in reach, nearest first. `ContextBroker.engine_picks`, its only caller in
the app, takes the first one `map_overlay.gd::way_drawn` answers true for. The road drawing asks the same rule (`_road_left_out`), so the two cannot
drift apart. Asking for the nearest alone and dropping it would lose the drawn road beside a hidden one.

| Not drawn because of | Before (desktop): presses that offered an undrawn way | After, all three forms |
|---|---|---|
| a way type switched off (five types) | 7 of 9 up to 47 of 50 | 0 |
| *Exist only* | 18 of 24 | 0 |
| *Ghost removed* (drawn as a ghost; ghosts of places cannot be picked either) | 18 of 24 | 0 |
| Ways & routes off; Sea lanes off | 50 of 50; offered | 0 |
| the zoom: a village's path before its village shows | 40 of 50 | 0 |

The last three rows go past the brief's two reasons. It is one rule, and leaving them out would have taken extra code.

## 2. FX-16d: province lines stale after Recompute

**Reproduced:** 3 lines on the map, 0 in the engine, and stale through every later step until a full refresh.

**Cause.** `ViewportHost.refresh_territory` left them out, on the ground that a claim edit does not move provinces. That is wrong: the lines are the seams
inside one faction's land (`province_polylines` reads the claims too), and a sphere made a faction, a place moved with its land and Clear territory cut the
provinces anew.

**Fix.** `refresh_territory` reads them too, by the function `refresh()` uses. This covers its eight callers, not only Recompute. Cost: 12.5 ms
more for each claim edit at 2 048 x 1 536 (busy PC, debug DLL). Nothing on a colour drag.

## 3. FX-16e: the colour drag

**The split of one tick**, 2 048 x 1 536, median of 30 rounds, arms measured in turn (`logs/drag_*.txt`):

| Part | ms |
|---|---|
| Tick, before | 75 to 77 |
| the map drawing all its layers again | 52 (roads 30, pins 6, sea lanes 5, labels 3, rivers 1; the rest between them) |
| the claim wash (engine builds it, texture uploaded) | 21 |
| the faction list | 5 |
| the right dock, with no faction open | 1 |
| **Tick, after** | **29** |

**Fix.** Only the pins are drawn in a faction's colour (`_faction_color` has one reader), so a new colour rebuilds their layer alone, and unchanged colours
rebuild nothing. **After / before in one run: 0.38** (three runs, the same each time; the first two still held the dropped try below). The frame after a tick is byte for byte the frame after a full redraw.

**Tried and dropped:** holding the last colour while the wash is built. 21 to 19 ms, not worth the code.

**Left, needs a redesign:** of the 29 ms the wash is about 20. Proposal: upload the claim grid once as an index texture and let a small shader look the colour up
in a palette of one pixel per faction. A tick then writes one pixel. It touches the city-states' spheres, the layer's opacity, the export and
the overlay colour adjustments, so it is its own step. With it a tick would be near 10 ms.

**A real drag in the open picker**, same world, one run each, one after the other: median frame **78.6 ms before, 34.6 ms after** (slowest 86.8 and 44.7; idle
16.7, the screen's own rate). The earlier report's 122 ms was not seen again; the old tree gave 79 here. **A quiet run is owed.**

## 4. FX-17b: a picture imported just before a generation

**Reproduced:** import, generate in the same frame, close: gone after the restart. Pictures imported earlier are there.

**Cause.** `EngineBridge._exit_tree` waits for the generation, but left `generating` true. The app's write at exit comes right after it and refuses while that is true.

**Fix.** One line: `generating = false` after the wait. It adds no wait; the close already waited for the generation. It covers all six kinds of run
(generate, import, open, resample, landmarks, view refinement). The exit crash's code is not touched.

**Not covered:** a process killed during the run (Task Manager, Android ending the app in the background). The write at pause is refused while the engine is
busy. That would need a write before the run starts, which can hold up Generate after a big import. Not built.

## 5. Picked journey stops (G1 of `r1.5-fx08b-fix-verify`, added by the coordinator)

**Cause, confirmed.** `JourneyPlannerView.setup` cleared the stops on every `world_loaded`; a failed run and "Center landmasses" both send it.

**Fix.** They are kept while the work waits after a failed run, and after a turn, which moves them with the map (`turn_stops`, called from
`_on_world_turned`). Another world still clears them. The undo steps of the picks go in both cases, as after a kept run. The settlements leave the map
at a turn; after the regenerate each stop names its town again.

## Checks

| Check | Before | After |
|---|---|---|
| `_waydrawn_probe` (new), three forms | 17 of 25 red (desktop) | 25 of 25 on each |
| `_factioncolour_probe`, three forms; now also the province lines and Recompute | 7 of 117 red (desktop) | 117 of 117 on each |
| `_dragcost_probe` (new), desktop; fails on a count and a frame, never on a time | red: 5 layers rebuilt | 1 layer |
| `_libexit_probe` (new), two processes, headless | red | pass |
| `_regenflow_probe`, legs `fail` and `begun`, three forms, headless | 4 of 84 red (desktop) | all pass |
| `_existonly_probe`, three forms | - | 17 of 17 on each |
| `_ctxpicks` 145, `_etf1` 53, `_oadjlook` 26, `_tlpins` desktop 50; `_borders`, `_polity`, `_ctxcard` | pass | the same |
| GT-func, before against after | - | 538 lines, 0 differ |
| GT-has; `--check-only` on the touched files and `shell/app.gd` | - | clean |
| `layering`; `cartalith-godot --lib`; clippy on `context_pick_bridge.rs` | - | 13; 1 605 (73 ignored); no message |
| `frame_gate.py`, before against after: `declutter` on three forms, `factionhub` desktop | - | pass |
| the same, `factionhub` phone | - | **FAIL: 3 px, by 1 of 255** |

**The three pixels** are the edge of one letter on the hub's Relations page, in two frames that hold the same page. They come from FX-16e: with that step
taken out alone the frame is the old one exactly. All three old and all three new runs agree among themselves. R0's committed frame has the **new** values, so the old tree
moved them once too. Likely, not proven: with fewer redraws the letter lands elsewhere in the glyph store and rounds differently. Nothing on the map differs.

## Mutants

`tools/mut.py`, literal, in a project copy. All 12 killed.

| Mutant | Red checks |
|---|---|
| `undrawn_way_offered`, `only_the_nearest_asked`, `exist_only_forgotten`, `ghosts_offered`, `layer_switch_forgotten` | 17, 6, 2, 2, 1 in `_waydrawn_probe` |
| `provinces_not_with_claims` | 7 in `_factioncolour_probe` |
| `whole_map_per_tick`, `pins_not_redrawn` | 1, 2 in `_dragcost_probe` |
| `flag_stays_up` | 1 in `_libexit_probe` |
| `failed_run_clears_stops`, `turn_clears_stops`, `stops_kept_but_not_turned` | 1, 3, 3 in `_regenflow_probe` |

## Not run

- The full test suite, a release build, a device, Android.
- Any timing on a quiet PC. It was shared by about five lanes.
- `_regenflow_probe` was run headless and only its legs `fail` and `begun`.
- The raster province line (a world with straight borders): compared by `_factioncolour_probe` only as "none on both sides".
- The Delete row was read off the card on every form, not pressed; `_ctxpicks_probe` presses it on the desktop.

## For the documents (not edited here)

- `REFACTOR_PLAN.md` FX-16c names `way_pick`, now `way_pick_all`; `_func_shape_list.txt` has the new name.
- `FX-17b`'s remainder (a killed process) and the palette shader for the wash are new rows, if wanted.
