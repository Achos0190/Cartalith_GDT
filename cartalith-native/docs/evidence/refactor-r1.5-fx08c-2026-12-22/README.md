# R1.5 FX-08c: the waiting list lies beside the map (2026-12-22)

Branch `r1.5-fx08c` from `r1.5-fx08b-fix` (`4277df83a`). Worktree `C:/cw/fx08c`, `CARGO_TARGET_DIR=C:/cw/fx08c-target`. Not pushed. Ruling LC item 40;
the list itself is described in `../refactor-r1.5-fx08b-2026-12-22/README.md`. **The pictures wait for the owner (OG-10): `desktop.png`, `tablet.png`,
`phone.png`, each before and after.**

## What the user sees

| Form | The list |
|---|---|
| Desktop | a tab WAITING with its own ✕ in the panel on the right, as the timeline's EVENTS tab is. The map keeps its whole width. The tabs stay in view, the rows scroll |
| Tablet | the same. Where the screen is too narrow for a fixed panel (1 000 px wide), the panel floats over the map's edge; opening the list presses its pin, or the first press on the map would close it |
| Phone, upright | the sheet of what is selected, 300 dp high, above the bottom bar; the map above it stays in use. A tap on the sheet's header raises it to read; a row pressed lowers it again |
| Phone, on its side | the same sheet in the column of the docked tool sheet: it takes no map at all. It moves along when the phone is turned |

Rows, reasons, headings, "Put it on the map", "Not possible: …", "Nothing is waiting …", the button with the number and the status line are as approved. The
list still opens by itself only for something new.

**New: a row whose thing has a place is pressed as a whole.** The map brings that place into its free part, at the zoom the user has, and rings it; the row
gets an outline. In the 3D view the camera moves there and the ring lies on the ground; back in 2D the map shows the same place. On a phone the 3D view's own card leaves no
map beside the list, so no row is pressable there; nor on a tablet while the planner takes the map's place. The name of such a row is in the accent colour, as every name in that panel that leads somewhere. Nothing is selected by it. It works for
waiting settlements, points of interest and icons under water, conflicts, and towns whose settlement moved. Not for a journey, a note or recorded years: they have
no one place.

**When something else wants the panel:**

- Desktop and tablet: a picked town or one just put down is named in the panel's head and the list stays in front. A reading (Measure, a river) comes to the front;
  WAITING stays in the row of tabs and comes back where it was scrolled to.
- Phone: a tap on the map does not take the sheet away, though the pick is selected. A reading, the menu or the back gesture does close the list; its button
  under WORLD ▸ Generate brings it back.
- A run while it is open: it then lists the world that is there. It closes when nothing waits there; a project opened with waiting settlements of its own keeps it open, with that project's rows.
- The phone turned, or the shell changed between tablet and phone (a foldable, a divided screen): the list stays open at the same entry, with its marked row, ring and reasons.

## New words for the user, all of them

| Where | Words |
|---|---|
| the tab | WAITING, and its ✕ (the card's button "Close" is gone) |
| the tab's tooltip | Waiting list: your work that has no place in this world. The map stays live beside it. |
| the ✕'s tooltip | Close the waiting list. It stays under WORLD ▸ Generate. |
| a row's tooltip | Show the place on the map. |
| a row, read aloud | Show *Town 5* on the map |

The fixes of 2026-12-23 added none.

## For the owner and the coordinator

- **One small change in the engine, against "GDScript only".** The engine did not say where a waiting settlement stood, and for a project that has been saved and opened
  nothing in the shell knows it. `regenerate_unfitted` now adds `x` and `y` to a `place` row (`regen_keep.rs::Flag::at`): no new call, nothing saved, nothing
  generated differently. It is a commit of its own; without it the shell works and a settlement's row is not pressable. The size pins of `layering.rs` go up by
  2 lines (`regen_keep.rs`) and 1 (its tests).
- **The brief also names delete, hold and undo as functions of the list. The list on this base has none of them** (`4277df83a`), so there was nothing to keep.
- **The phone's sheet header is 115 dp high on every other reading** (`_sheet_close_button` scales its button, then `phone_fit` scales it again). With the list open it is its 44 dp,
  or it would take a third of the list; afterwards it is as it was. Mending it for all readings is a small step of its own.
- A click on a town with the pointer opens its information card over the map on the desktop, as it always did.
- On a phone turned on its side the readings of Measure still use the upright strip's place, in the middle of the map. Not touched.

## Where it is

`right_dock.gd` (the tab and what the dock does with it), `regenerate_cards.gd` (`fill_waiting`, `place_of`, `_item`), `dcc_shell.gd`
(`phone_show_list_sheet`, `phone_lower_right_sheet`, one line in `_toggle_dock`), `tool_overlay.gd` (`place_ring`), `app.gd` (`open_waiting_list`, `_after_run`,
`_on_element_tapped`). Since the fixes also `engine_bridge.gd` (`_own_icon`), `viewport_host.gd` (`move_view_to`, `_measure_marks_3d`), `view3d.gd` (`move_view_to`, `card_rect`).

## The faults of its check, mended (2026-12-23)

`../refactor-r1.5-fx08c-verify-2026-12-23/README.md`. Each leg of `_regenflow_probe` was run on the shell from before first.

| # | Cause, and what it is now | Red before |
|---|---|---|
| 1 | The report names an icon by its place in the list, which every deletion deals anew. `EngineBridge` notes these icons at the end of the run and keeps each one's place in the list up to date: a move and its Undo leave it, a deletion moves the later ones up, and an Undo of a deletion or a turned map finds it again by its art and its point. Gone, its row is flat. (Until the check of the merged shell the Undo of a **move** was not followed, though this line said so.) No change to the engine or the save. Marks were also ringed half a cell beside their point | leg `marks`: 7 of 12 |
| 9 | the list hears that marks were edited and reads its places again | the same leg |
| 2 | the list has a state of its own beside the panel's, on every form (`export_waiting`, `import_waiting`), and its ring is set again from it. The panel's own state no longer names the list's tab, which mends "closed from behind EVENTS" | leg `form`: desktop 5 of 12, tablet 5 of 15, phone 2 of 11 |
| 3 | what was seen is kept without the cell (`RegenerateCards.seen_key`) | leg `turned`: the list opened |
| 4 | showing the sheet afresh hides it first, and a hidden sheet ended the list; told apart now. The scroll is kept by entry, not by px, since the other width gives other heights | leg `beside`, phone: 2 |
| 5 | the 3D view's marks draw the ring as well, and the camera moves there | leg `threed`, windowed: 2 of 12 |
| 6, 7 | the map had to cover the sheet's part of the view too, so a place stayed under it and the row zoomed in to free it. It has to cover only the free part now (`ViewportHost.move_view_to`, `within`), and the zoom is never touched. A left dock over the map counts as covered. How much map a small phone leaves is as it was: 45 px high at 320 x 568 with CIVIL open | leg `small`: desktop 1, tablet 3, phone 5 |
| 8 | no row is pressable while the map is not shown | leg `planner`, tablet: 1 |
| the five mutants | leg `rest` | the mutants themselves |

### After the check of the merged shell (2026-12-23)

`../refactor-r1.5-shell-merge-2026-12-23/README.md`, its letters. Each was red on the shell from before first.

| | Cause, and what it is now | Red before | Mutant |
|---|---|---|---|
| A | the Undo of a move, see 1 above | leg `marks`: 2 | `move_taken_back_unheard` |
| B | the camera was moved by a rough reckoning, held over the map, and brought nearer when that did not do. Now by the sight line through the free part, at once and at the camera's own height; for a place at the map's edge it looks past the edge | leg `threed`: tablet 8 (four from above, four at 18 degrees), desktop 4 | `camera_held_to_the_map` |
| C | the entry at the top was measured anew at every change of form, half laid out at times. While the list stands as the last change left it, it is not measured | leg `form`, tablet: after 21 changes at entry 15 instead of 17 | `list_drifts` |
| E | the ring is a layer of its own, in 2D and 3D, that is off while the project's picture is taken | leg `picture`: 29 and 15 pixels | `ring_in_the_picture` |
| older, found on the way | after a few quick changes of form **the map was ten times too large, or gone**. The node that zooms and pans had full-rect anchors, and writing its position while it is out of the tree works its size out from a parent of 0 x 0. Its size is set by hand now (`ViewportHost._fit_camera`) | leg `form` with `small` after it: tablet 4, phone 4; the overlay 5 789 x 4 515, then 0 x 0, in a view of 592 x 546; also with the list shut | `camera_anchored` |
| older | a press beside a dialog took its keyboard: `modal_gate.gd` gives it back, so Esc, Tab and Enter work again | the checker's `m:xlist`: 1 | its new line taken out |
| older | `_refresh_geo_age_row` asked the engine during a run | leg `making`, tablet: a script error | `asked_during_the_run` |

D stays: two equal icons that a deletion or a turned map finds on exactly one point are told apart by order only.

**Proposed, not done:** more map on very small phones (the domain sheet and the bars take it, not the list).

## Pictures

Taken by the app itself (`tools/_waitpics_probe.gd`): desktop 1600 x 900, tablet 1280 x 800, phone 1080 x 2340 at density 2.8125; a world of 800 km, 512 x 328 cells, with a
colder north, so that 79 settlements lose their place; 74 or 10 of them edited. Each sheet: 10 rows before and after, 74 rows before and after, a row pressed, a town put down
with the settlement tool while the list is open. The rivers are the app's own: along them the ink stands out at 86 to 93 of 100 points, 40 px beside them at 20 to 47 (coasts count).
Taken again after the fixes: only the last two pictures of each sheet changed, because the map now moves there without a change of zoom.
Judged by script (`tools/sheets.py`, `logs/sheets.txt`): no text of the list overlaps another or leaves the dock, every text at least 5.9 : 1 as drawn (the old card's title was 3.7 : 1).
**Nobody has looked at them.**

## Checks

| Check | Result |
|---|---|
| `_regenflow_probe`, all legs, windowed, real input | after the fixes desktop 527, tablet 611, phone (393 x 852) 601 checks, none failed; before them 457, 529, 530 |
| its new leg `beside` | with 74 rows open: zoom (wheel, pinch), pan, a town picked, a town put down, the first and last row shown, a measurement and back, the dock collapsed, the phone turned and turned back, two runs. On a phone on its side (852 x 393), without a window: 50 checks, none failed |
| `tools/view3d_pick_drive.gd` (the 3D view's marks and picks), after the fixes | desktop: pass. Phone: 12 checks pass, then the drive stops half way with exit 1; the shell from before the fixes stops at the same place |
| GT-func | the four lines the base already had, nothing else; GT-has: the expected set |
| `_shellc` 42, `_shellf` 6 | pass on three forms, before and after the fixes |
| `cartalith-godot` | 2 528 passed, 0 failed, 199 ignored; `cartalith-engine --test layering` 13 passed |
| GT-frame, `factionhub` and `declutter`, desktop and phone, against the base's shell on the same library | **prints FAIL**: 65 frames, 63 the same; in two phone frames 3 pixels of one letter differ by 1 of 255. Below |

**The three pixels.** They are repeatable (three runs of three; the base never), so not noise. `dcc_shell.gd` alone brings them, though nothing added there runs in that probe. An unused variable and
a function nobody calls, added to the base's `dcc_shell.gd`, bring exactly the same three (`logs/frame_bisect.txt`, `tools/frame_bisect.sh`). So they follow the script file and not what it does.

**Mutants**, 40 of 40 killed, control green, without a window (`logs/mutants.txt`, `tools/mutants.py`): the first 16, the check's five survivors, 12 for the fixes, 7 for the leftovers (three of them in a window).
`list_over_the_map_again` puts the card back: 4 checks red. Three new ones survived at first; two showed lines that did nothing, which are gone, one a missing check.
The check's own probe without a window, legs `swap turn icons pinned small users narrow edge again putback`: two lines are still red, both by their premise. `icons` asks a row read
before the deletion, which the list no longer holds; `users` on the tablet presses a row behind the planner, where none is pressable now.

**Not run:** Android's own touch, the full suite and GT-world (the verifier's; nothing generated changed), clippy, GT-save, a device, the GPU arm.

## How to run

`tools/sync.sh` copies the changed files into the project copy `C:/cw/f8c_run` and parse-checks them; `tools/flow.sh <form> <tag> <legs>` runs the flow probe through
`tools/win1.py` (`none:<form>`: without a window, for logic only); `tools/pics.sh old|run <form> <rows>`, then `tools/sheets.py`; `tools/gates.sh`. `win1.py` asks for the window lock three times a second: at `run_probe.py`'s five seconds it
never got in between another lane's runs. They call each other
as `C:/cw/f8c_scr/*`: copy them there first. `C:/cw/f8c_old` is the same copy with the shell from before the step.
