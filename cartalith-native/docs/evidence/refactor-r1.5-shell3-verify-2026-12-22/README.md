# Three finished shell branches on one tree: independent check (2026-12-22)

Merged tree `r1.5-shell3-verify`: `r1.5-fx08b` (`60b96eb6e`) + `r1.5-shell-bugs` (`d6c0381b7`) + `r1.5-drawn-river` (`386ccf2b7`) +
`claude/codebase-refactor` (`8772302c7`). **No conflict in any of the three merges.** `app.gd` and `civilization_workspace.gd` were merged
by git from two sides; both halves were read and are run below. No Rust differs from `r1.5-fx08b`, so its library is this tree's library.
Not pushed. Nothing of the lanes was changed.

| Branch | Verdict |
|---|---|
| `r1.5-fx08b` | **FIX FIRST**: six faults, F1 to F6. The three faults it was sent back for are fixed |
| `r1.5-shell-bugs` | **MERGE** |
| `r1.5-drawn-river` | **MERGE** |

## `r1.5-fx08b`: fix first

| # | Fault | Steps and result | Cause and smallest fix |
|---|---|---|---|
| F1 | **The full suite is red.** | `cartalith-engine --test layering`: 2 of 13 fail. `regen_turn.rs: 329 -> 368 (+39)` Godot-free lines, total 138 536 against 138 527 | the lane ran the suites of three crates; this ratchet lives in a fourth. Pin 368 with its reason, as the FX-08a commits before it did |
| F2 | **An opened project is not the world Generate makes.** | a whole world is open; open a region project of 256 x 100 (or 256 x 256): Generate asks for 256 x 164. With sculpting it is locked; with other work the user reads "The grid size is different ... This is lost if you go on: 1 label"; with nothing listed it runs without a question and the project on the screen is a 256 x 164 world. Seen first with the committed `populated_2026-12-21.ctl` | new in this lane (by its diff; the base was not run): `adopt_opened_world` writes the grid and **then** calls `_sync_from_engine()`, which turns the extent and works the rows out again from the default shape. With that call moved to the top the same checks are green (tried in a copy). Only projects of the default shape escape, which is what the lane's probe opens |
| F3 | **Work is lost without a word when Generate means another world.** | another seed set, then Generate. Nothing is asked when the world holds only: a biome stroke not committed, a border stroke not committed, a road begun, a saved measurement, a bookmark; all were set at once, Generate was pressed, no card came and all were gone. When it does ask, "This is lost if you go on" leaves these out | `regen_inventory` counts the sculpt draft and no other draft, and the shell adds nothing of its own to the plan. For the uncommitted paint it is a **step back**: the removed `_authored_inventory` counted `paint_draft_count()` and asked. The other four were never asked about |
| F4 | **Three texts of the assistant are no longer true.** | its card, before Apply: "If you have hand edits, you are asked first" (they are kept and nothing is asked). After Undo and regenerate: "Hand edits dropped by the earlier rebuild are not restored" (none are dropped). Its setting: "asking first if you have hand edits" | `llm_assistant_window.gd::_apply_effect_text` and `_undo_regen_card`, `llm_settings_window.gd` (`regen_on_apply`) |
| F5 | **A note on a landmass or province comes off for good, and the list says something untrue.** | 256 x 164, seed 24601, a note on each: peak 2 % lower, regenerate: "The Skalholvtorvfjorport Reach" has 8 138 cells instead of 8 137. The list: "the note is kept, but this world has no such continent". Peak put back, regenerate: the same landmass to the cell, same name, and still that sentence; the note opens nothing. Whole world, same dial: 2 of 6 province notes. Sea level 1 % up and back: 2 of 2 and 4 of 8 | from FX-08a, seen by no check. A landmass is recognised by its exact cell count and box, a province by its seat, and the old number is remembered nowhere once it is off the map, so it cannot come back as a settlement's edits do. Least: remember what the number stood for, and say "changed" instead of "no such". FX-08a's README names half of it ("a landmass whose coast moved has no key") |
| F6 | **An unfinished road or route does not turn on the map.** | Road tool, two points, not committed, "Center landmasses": the engine's draft turned (100 to 246), the drawn one stayed at 100. Committing puts the road where the engine has it | `app.gd::_on_world_turned` asks `_workspaces` for `turn_drafts`; the one that has it, `InfrastructureWorkspace`, is a child of CIVIL's (`_infra`) and not in that list, so **it is never called**. The README says these lines turn |

F1, F2, F3, F4 and F6 are a few lines each. F5 is the only one that needs a thought about the save (a member for the remembered numbers); it is
not silent, so the owner or the coordinator may put it in a step of its own if the sentence is made true now.

**The three old faults** (the earlier verifier's own cases, windowed): a note on a label, an icon and a pin: 1, 1, 1 found before, after
the button, and after save, reopen and regenerate. Name styles: default, copies, `names_tracked` and the faction's own the same with and
without a save between; "Rename all" changes 13 of 13. The map after the turn against the same world reopened: 0 of 32 768 pixels differ, also with a
forced lake; no sea cell read as land; baked tiles 1, then 0.

### Tried to lose work, and could not

One of everything (27 kinds, with a bookmark and a measurement), the saved project compared member by member:

| Route | Result |
|---|---|
| the dock's button, File ▸ Generate world, a dial let go, a switch, `_run_pipeline` (desktop, tablet, phone), Ctrl+R (desktop, tablet) | nothing asked, one run, the project the same |
| Cancel on the question; a second release while it is up | one question; the project the same |
| four failures in a row (`settle`, `replay`, `second_pass`, `settle`), then a good run (three forms) | held each time; in between Save, autosave, Close and Revert change nothing on disk; Back and another seed ask; after it the project is the same |
| after a failure a file that is refused, a missing file and a broken picture, "Lose it and open / import" each time | still held; the next Generate brings everything back |
| after a failure another project from the recent list | asks; then it is that project, also made again, with nothing of the other's |
| "Center landmasses", Later, saved twice, pressed again, regenerated live and from the second save | the saves are the same, the two results are the same; notes, styles, bookmark there |
| the assistant's "Apply and regenerate", "Undo and regenerate", and with an erosion pass (its card pressed by signal) | kept both times; after Undo the project differs from before only in way ids, F5's numbers, the journey (below) and the faith run, which the list names; the question comes only for the erosion pass, and Cancel runs nothing |
| three older saves (`populated`, before the substrate, legacy .zip) | labels, icons, pins, notes, journeys, drawn roads stay; what cannot be known is said before the run |
| a waiting list of 74 rows, its last button, on three forms | reached, pressed, answered; Close on the screen |

After a dial is moved and put back a **journey through a middle stop** stays a straight one between its ends (598 to 401 km). The list says "laid again";
this is the approved behaviour (Ruling LC item 22), named here because it does not come back.

Small, older than the lane: the City Viewer (and on touch forms the Place editor) left open during a regenerate that leaves places waiting shows
the town that now has that place in the list ("Town 108" became "Town 121"); its title says so. After Cancel on the question the
assistant's card still says "Rebuilding now".

**Texts.** Every card was read on the three forms by the probe: inside its card, card on the screen, buttons at least 44 high and pressed near their
corner. Apart from F2 to F6 they say what happens.

## `r1.5-shell-bugs`

- `_existonly` 17 of 17 and `_factioncolour` 86 of 86 on desktop, tablet and phone.
- With FX-08b: *Exist only* on, places waiting, one put back, one deleted, the layer held, turned, regenerated, a new world: the map's
  numbers are the engine's each time, one colour per faction, and the place put back is drawn. A new world with the filter on hides nothing.
- Colours equal the engine's after a pick and an add, regenerate, turn, failure and recovery, remove, a new world, an open.
- **`_existonly` on the phone is red now and then** (merged tree 8 of 13 runs; the branch alone 2 of 5): "Wahabedqirfarwell opened Wynoraglen". Not a wrong town: Wynoraglen
  is the pin pressed just before, and the mark under the finger is the right one. The probe taps the same spot of the screen twice within 300 ms, which is the
  phone's double tap (`DOUBLE_TAP_MS`). The map zoomed from 14.4 to about 20 in those runs. With 0.45 s between the taps: 0 of 8 runs red. The probe should wait.

## `r1.5-drawn-river`

Raw bytes of every town's frame, the base shell against the merged one, same library: seed 483920 227 of 238 equal, seed 1200 226 of 237; **22
changed, the 22 it names.** In each of them the drawn river is on the picture and the frame of before showed under 10 % water in one of the two
pictures (0 to 7.3 %). No town that stayed is under 10 % while a refit would move it. Houses 58 to 83 %. Towns put back from the waiting list
(74) hold the rule too, four of them refitted.
The 22nd, 150 Tazushtazdune, moves by 1.3 % and shows a little less water than before (5.2 to 4.9 % in the dock); the lane's list of 21 leaves it out.

## The script error in `map_overlay.gd::_attach_route_ends`

**The probe makes it; the user notices nothing.** `_legacyimport_probe.gd` empties the overlay's `_settlements` for its picture without marks and leaves
`_settle_by_cell`, the lookup into that list, so the next draw asks for row 4 of an empty list. It happens on the probe's *generated* control world, not on
the legacy .zip. The app writes both in one place only, `set_civ_data`. With the lookup emptied too: no script error (`tools/_s3v_legacy.gd`). The probe's one
red line ("39 of 41 quiet") is the same on the base.

## Mutants

Own ones, literal, none from the builders' lists. "Holds" means the **builder's** probe went red.

| Mutant | Branch | Builder's probe |
|---|---|---|
| `import_unasked`: an import after a failure asks nothing | FX-08b | holds, `fail` |
| `create_keeps_too`: Create keeps the old world's work | FX-08b | holds, 2 red |
| `waiting_not_said_on_open` | FX-08b | holds, `waiting` |
| `recents_unasked`: `open_recent_project` asks nothing after a failure | FX-08b | **survives**; the checker's `leave` is red. The shell uses this route only when the other is missing |
| `open_draft_forgotten`: a kept run drops a road begun | FX-08b | **survives**; right in the product (`unheld`) |
| `list_opens_each_time` | FX-08b | **survives**; right in the product (`unheld`) |
| `drafts_do_not_turn` | FX-08b | **survives, because the line is dead: fault F6** |
| `map_pictures_not_refiled`: a map picture of a label keeps the old number after the turn | FX-08b, engine | **survives** (`turnnotes`); right by reading |
| `live_tiles_stay`: the tile worker is not told of the turn | FX-08b, engine | **survives** (`turndrawn`); the new `world_epoch` may already do it |
| `style_of_a_held_faction_not_copied` | FX-08b, engine | **survives** (`turnstyles`: its style is the world's default as well); right in the product (`heldsave` uses a faction's alone) |
| `roads_ignore_the_filter`: *Exist only* draws every road | shell-bugs | `_existonly` survives, `_tlpins` holds |
| `drag_leaves_the_pins` | shell-bugs | holds, 2 red |
| `cancel_in_a_rebuild_untold`: the picker closed by a rebuild tells nobody | shell-bugs | **survives** |
| `river_and_sea_added` instead of the larger of the two | drawn-river | **survives** |
| `judged_without_the_edge`: the frame without its 8 % | drawn-river | **survives** |
| `three_sides_only`: the town's west side is not measured | drawn-river | **survives** |

Control and restored library green (`logs/`). The three of the drawn river are rule details no literal check holds; each deserves one. They do not touch the 22 frames' correctness, which was measured above.

## Gates, on the final merged tree

| Gate | Result |
|---|---|
| Full suite (`par_test.py`) | **RED: 7713 passed, 2 failed**, 249 ignored, 88 programs: F1. Red on `r1.5-fx08b` by itself (the same Rust); its base `de5957575` had 7714 and 0 |
| clippy against R0 | 5 new, 9 gone, all from before; nothing in the lanes' files |
| GT-save, both routes | io 4 and app 1 passed |
| GT-has, GT-func | the expected set; the 4 known lines |
| GT-world | 420 lines, `cfc29afb...` |
| GT-bench CPU | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235` |
| GT-coast `b1;c9` | 30 of 30 equal to R0 |
| GT-layer | **2 of 13 fail** (F1) |
| Keep gate; cases | 6 passed; 410 checks, none failed |
| Forced lakes; damaged saves | 15 of 15; passed |
| `_regenflow` (the lane's own flow) | desktop 183, tablet 212, phone 212, none failed |
| `newworld_sync` | desktop, phone, tablet: passed |
| `_shellc`, `_shellf` | 42 and 6, pass |
| `_drawnriver`, both seeds | pass |
| `_existonly`, `_factioncolour` | above |
| `frame_gate.py`, `factionhub` and `declutter`, desktop and phone, base shell against merged | PASS: 65 frames, 1 337 lines; 229 px of note in `factionhub_desktop_military`, the one the shell-bugs README explains |
| Parse check, 37 files and `shell/app.gd` | clean |
| `_legacyimport` | red on both with the same line |

## `SAVEFILE_COMPAT.md`

The lane's text was held against the writers (`project_bridge.rs`, `regen_keep.rs`) and against files saved here. **Confirmed as written:** §8.3, §16.6,
`annotations/bookmarks.json`, `entities/name_styles.json`, "nothing for §9.10, the slots table, §18 and `format_version`". **Corrected, two places:**

- **§9.1**, the sentence on `network` is wrong about its rows. Replace it by: "`network` `{roads, lanes, gone_roads?, gone_lanes?}`: the ways as the router laid
  them. A row of `roads` is `[[end, end, ordinal], way id]`; a row of `lanes` is `[[end, end, ordinal], [x, y, x, y, points]]`, the cells of its two ends and
  its number of points; `gone_roads` and `gone_lanes` hold `[end, end, ordinal]` alone, for ways the user removed that this world would not have anyway. An
  end is a settlement id, or for a river mouth `2^52 + row * 2^20 + column`. A way in `roads` or `lanes` that is not on the map was removed by the user."
- **§9.1**, add after `parked`: "`reason` is `no_place`, `water`, `taken` or `unrecorded`; an unknown word reads as `no_place`." And to
  `named_provinces`, `named_landmasses`: "rows `[seat's settlement id, name]` and `[[cells, min x, min y, max x, max y], name]`."
- **§12**, `unlogged`: replace "`true` when strokes were committed before the app recorded them" by "`true` when strokes were committed before the app
  recorded them **and** `baked` holds a sculpt commit; without one `committed` alone says it".

If F5 is fixed with a member, it belongs in §9.1 as well.

## Not run

A device; the GPU arm; GT-switch (no switch changed). The Place editor's faction picker is set by call in `_existonly`, as its builder says. Images were judged by script only.

## How to run

`tools/`: `hl.sh`, `legs.sh` (without a window), `win.py`, `winlegs.sh` (window lock), `chainA.sh` to `chainE.sh` as they were run, on the copy
`C:/cw/s3v_run`; `_s3v_probe.gd` needs the scene file `_s3v_probe.tscn` and `_s3v_build.gd` beside it. Load kept low: `-j 3`, three test threads, three
Rayon threads.
