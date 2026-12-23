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

**New: a row whose thing has a place is pressed as a whole.** The map brings that place into its free part (and nearer, only if it must) and rings it; the row
gets an outline. The name of such a row is in the accent colour, as every name in that panel that leads somewhere. Nothing is selected by it. It works for
waiting settlements, points of interest and icons under water, conflicts, and towns whose settlement moved. Not for a journey, a note or recorded years: they have
no one place.

**When something else wants the panel:**

- Desktop and tablet: a picked town or one just put down is named in the panel's head and the list stays in front. A reading (Measure, a river) comes to the front;
  WAITING stays in the row of tabs and comes back where it was scrolled to.
- Phone: a tap on the map does not take the sheet away, though the pick is selected. A reading, the menu or the back gesture does close the list; its button
  under WORLD ▸ Generate brings it back.
- A run while it is open: it then lists the world that is there. With nothing left waiting, or in another world, it closes.

New words: the tab "WAITING"; the tooltips "Waiting list: your work that has no place in this world. The map stays live beside it.", "Close the waiting list. It
stays under WORLD ▸ Generate." and "Show the place on the map." The card's button "Close" is now the ✕.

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
`_on_element_tapped`).

## Pictures

Taken by the app itself (`tools/_waitpics_probe.gd`): desktop 1600 x 900, tablet 1280 x 800, phone 1080 x 2340 at density 2.8125; a world of 800 km, 512 x 328 cells, with a
colder north, so that 79 settlements lose their place; 74 or 10 of them edited. Each sheet: 10 rows before and after, 74 rows before and after, a row pressed, a town put down
with the settlement tool while the list is open. The rivers are the app's own: along them the ink stands out at 92 of 100 points, 40 px beside them at 19 to 49 (coasts count).
Judged by script (`tools/sheets.py`, `logs/sheets.txt`): no text of the list overlaps another or leaves the dock, every text at least 5.9 : 1 as drawn (the old card's title was 3.7 : 1).
**Nobody has looked at them.**

## Checks

| Check | Result |
|---|---|
| `_regenflow_probe`, all legs, windowed, real input | desktop 457, tablet 529, phone (393 x 852) 530 checks, none failed |
| its new leg `beside` | with 74 rows open: zoom (wheel, pinch), pan, a town picked, a town put down, the first and last row shown, a measurement and back, the dock collapsed, the phone turned and turned back, two runs. On a phone on its side (852 x 393), without a window: 50 checks, none failed |
| GT-func | the four lines the base already had, nothing else; GT-has: the expected set |
| `_shellc` 42, `_shellf` 6 | pass on three forms |
| `cartalith-godot` | 2 528 passed, 0 failed, 199 ignored; `cartalith-engine --test layering` 13 passed |
| GT-frame, `factionhub` and `declutter`, desktop and phone, against the base's shell on the same library | **prints FAIL**: 65 frames, 63 the same; in two phone frames 3 pixels of one letter differ by 1 of 255. Below |

**The three pixels.** They are repeatable (three runs of three; the base never), so not noise. `dcc_shell.gd` alone brings them, though nothing added there runs in that probe. An unused variable and
a function nobody calls, added to the base's `dcc_shell.gd`, bring exactly the same three (`logs/frame_bisect.txt`, `tools/frame_bisect.sh`). So they follow the script file and not what it does.

**Mutants**, 16 of 16 killed, control green, without a window (`logs/mutants.txt`, `tools/mutants.py`). `list_over_the_map_again` puts the card back: 4 checks red. One survived at first
(the list not read again after a run); the probe now holds it.

**Not run:** the list over a change of form while it is open (`RightDock.import_state` opens it again; read, not run), the list in the 3D view (a row then only rings), Android's own touch, the full suite and GT-world (the verifier's; nothing generated changed), clippy, GT-save, a device, the GPU arm.

## How to run

`tools/sync.sh` copies the changed files into the project copy `C:/cw/f8c_run` and parse-checks them; `tools/flow.sh <form> <tag> <legs>` runs the flow probe through
`tools/win1.py` (`none:<form>`: without a window, for logic only); `tools/pics.sh old|run <form> <rows>`, then `tools/sheets.py`; `tools/gates.sh`. `win1.py` asks for the window lock three times a second: at `run_probe.py`'s five seconds it
never got in between another lane's runs. They call each other
as `C:/cw/f8c_scr/*`: copy them there first. `C:/cw/f8c_old` is the same copy with the shell from before the step.
