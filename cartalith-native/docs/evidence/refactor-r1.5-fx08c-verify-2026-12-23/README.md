# R1.5 FX-08c, checked apart: the waiting list beside the map (2026-12-23)

Checked: `r1.5-fx08c` at `7d6f77725` (`196ecbb88` engine side, `7d6f77725` shell), base `4277df83a`. Not built by the checker, nothing repaired.
The builder's account: `../refactor-r1.5-fx08c-2026-12-22/README.md`. Own probe: `tools/_waitverify_probe.gd`; all runs: `logs/runs.txt`.

**Verdict: MERGE AFTER fixes 1 to 4 (all small, all in the shell), and after the owner's yes to the pictures.** No user data is lost and the engine side is sound.

## Faults

| # | What | How to see it | New or older | Leg, form |
|---|---|---|---|---|
| 1 | **An icon's row shows the wrong icon.** The report names an icon by its place in the list, and deleting one moves the others up. The row of the deleted icon rings the next one | Four icons on land, sea level up, Generate: four rows "Map icon". Delete the first icon. Press the second row: the ring is at (235, 115), its icon at (222, 159). Press the first row, whose icon is gone: it rings the second's place | New: before, no row had a place. That the report names icons by position is older | `icons`, all forms |
| 2 | **Tablet to phone and phone to tablet (a foldable, a divided screen) closes the list; from tablet to phone the ring stays on the map** with no row and no list. It goes only when the list is opened again or the world changes | List open on 1280 x 800, press a row, make the window 393 x 852. The pixel on the ring still has its colour. `export_state` is empty on a phone, `import_state` does nothing there, and nobody clears `tool_overlay.place_ring`, which outlives the dock. The README's "`RightDock.import_state` opens it again" does not hold here; a list open behind another tab is not kept either | New | `swap`, tablet and phone |
| 3 | **After "Center landmasses" and Generate the list opens by itself with nothing new in it.** 176 rows before, 176 after, none new | `app.gd::_waiting_seen` compares the whole row as text, and the row now has `x` and `y`, which turn with the map. Compared without them the list stays shut (tried: `tools/seen_without_cell.sh`, 108 checks, none failed) | New, from the engine commit | `edge`, desktop |
| 4 | **A turned phone forgets where you were in the list**: scrolled to 2 616 it is back at 0, the outlined row and its ring are gone, and so by the same path are the "Not possible: ..." reasons (read, not run) | `phone_show_list_sheet` first closes all sheets, which hides the dock, which closes the list (`visibility_changed`); then it is opened as new | New | `turn`, phone |
| 5 | In the 3D view a row press shows nothing: 0 of the sampled pixels of the map changed on desktop and tablet. Back in 2D the row is outlined, but its place can lie outside the view (tablet, phone) | 3D on, press a row, 3D off | New. Named by the builder as "a row then only rings"; the ring is not to be seen in 3D either | `three` |
| 6 | Narrow tablet (920 x 640) with the left dock pinned over the map: 64 of 74 shown places lie under it. Only the right dock is taken off the free part | `pinned` | New, rare | `pinned`, tablet |
| 7 | Small phones leave little map: at 360 x 640 with CIVIL open 60 dp, at 320 x 568 17 dp. There a press zooms from 2.5 to 90 times and still does not show the place (12 blind steps) | `small`, run after the planner was opened | New, rare. 393 x 852 is fine | `small`, `narrow`, phone |
| 8 | On the tablet the open planner covers the map; the list stays open and a row press shows nothing until the planner is closed | `users` | New, small | tablet |
| 9 | The row of a deleted point of interest stays pressable, and the press does nothing, until the list is read again | `icons` | New, small | all |

Not a fault today: closing the list from behind the EVENTS tab leaves `_tab` at "waiting", so a rebuilt dock would open the closed list. EVENTS is only on the desktop,
which is never rebuilt. Worth a line when 2 is mended.

One sentence of the builder's README is wrong: "in another world, it closes". It closes when nothing waits there. A project opened with waiting settlements of its own
keeps the list open, and it lists that project's rows rightly.

## What holds

- **Each row points at the right place**: far (whole map) and near (x160), left, right, top and bottom edge, the four corners, a region and a whole world, after the map was turned over its edge
  (176 of 176 cells moved with the land), after save and open (74 of 74 the same). Another resolution or map width is another world for the engine: nothing is kept, the list closes, the ring goes.
- **Without values nothing is pressable.** A `place` row without `x` and `y` gives no button (`place_of`, never 0,0). A file with waiting settlements always has their cell, so there is no
  old project with rows and without places.
- **Putting back**: 74 waited, 74 presses, rows and towns in step each time, the ring goes with its row. The empty list says so and can be closed. Undo offers nothing for it.
- **The panel's other users** (desktop, tablet): selection keeps list and scroll; EVENTS, Ask and Inspect come back as they were; a collapsed dock opens again; a module window and the planner's window lie beside it.
  Phone: Back and the menu close the list and the ring, the sheet is a selection's again, the domain sheet has its height back.
- **A failed run** closes the list and takes the ring; a new run forgets old refusals; the tablet's pin is let go.
- **Engine**: a project with 74 waiting settlements, and the same after another run, saved by the base's library and by this one: 41 members twice, all bytes the same (`logs/saves_same_on_both_engines.txt`,
  `tools/two_engines.sh`; control: the two saves differ in 6 members). The rows are the same but for `x` and `y`. GT-func: the base's four known lines, no other (its world has no waiting row, so it cannot see `x` and `y`).
  GT-has: the expected set. Clippy on the four touched Rust files: one warning, the same one on the base.
- **Brief's delete, hold and undo in the list**: confirmed, the base has none. `regenerate_cards.gd` at `4277df83a` gives a row one button, "Put it on the map", and the card "Close".

## The phone's sheet header, 115 dp

Confirmed at 1080 x 2340, density 2.8125: header, ☆ and ✕ are 115 dp on a selection and a measurement, and **the left sheet's header too**. With the list open 44 dp, after it 115 again. At 393 x 852 the scale is 1,
so probes at that size cannot see it. Older.

Cause: `_build_left_dock` and `_build_right_dock` give the header `_ptap(44)`, and `_sheet_close_button` its button, already in device px; `phone_fit` multiplies both again.
A fix touches those two headers and their buttons, not the button's maker, which the search bar and the tool strip also use. `RightDock._size_sheet_head` then goes, with the check on it in `_waitpics_probe.gd`.
To run again: `tools/g15_measure_drive.gd` (the 180 dp strip of a reading was judged for a 44 dp header) and the phone frames of GT-frame that show a sheet.

## Mutants

Own ones against the builder's probe, headless (`logs/mutants.txt`, `tools/mutants_v.py`). Killed: x and y swapped (shell, and in Rust), key without id, no pan, never nearer (phone), pin not taken, a row that selects.
**Survived, so nothing in `_regenflow_probe` holds it:** the pin not let go, old refusals kept, the list open in another world, the list open after a failed run, the phone's header not given back
(only the pictures' probe checks that). The code does each of them right (legs `rest`, `again`, `head`). `row_selects` survived only because it chose the town already chosen; `never_nearer` on the desktop needs no zoom there.

## The full suite

`par_test.py`, workers 3, once, last, on this tree: **7 715 passed, 0 failed, 249 ignored**, 88 programs, 500 s; doctests 1 passed, 0 failed.

## Not run

Device and Android's own touch; the GPU arm; GT-world and GT-save (the byte comparison above stands in); GT-frame's three pixels (another agent's); the builder's own gates a second time; the pictures were not looked at.
A desktop window moved to a screen with another scale: the dock is not rebuilt there (read). `tools/v.sh <form> <tag> <legs>` runs the probe through the builder's `win1.py`.
