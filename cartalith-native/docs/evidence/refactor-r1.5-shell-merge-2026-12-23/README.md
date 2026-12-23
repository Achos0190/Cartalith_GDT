# R1.5: the waiting list and the close button on one tree (2026-12-23)

Branch `r1.5-shell-merge` in `C:/cw/fx08c`, from `c5bb7b95e`: `r1.5-close-button` (`5d4e022e5`), then `r1.5-fx08c` (`dcaf6dc2b`). Library built from it (`C:/cw/fx08c-target`). The checker did not build
either lane and repaired nothing.

**Verdict: MERGE, after the owner's yes to the pictures and the new words.** What is left below is small, and none of it loses anything.

## The merge

No conflicts. Files both lanes changed, joined by git and read: `app.gd`, `dcc_shell.gd`, `engine_bridge.gd`, `viewport_host.gd`, `_regenflow_probe.gd`, `layering.rs`. In `engine_bridge.gd` the new
icon notes (`_unfitted_icons`) and the new `close_world` do not meet: a closed world has no rows, and the notes are made anew at the end of every run.

## The nine faults: all mended

First checker's probe (`_waitverify_probe`), without a window, three forms: 589 checks. One line is red on each form and is the probe's: it asks a row it read before the deletion. One script line ends the tablet's
`users` leg early, because behind the planner no row is pressable now, which is the fix of fault 8. Fault 5 was tried in windows (`ring3d`).

## Left over (new with the fixes, all small)

| # | What | How to see it |
|---|---|---|
| A | **Undo of an icon's move makes its row flat**: the icon is back under water, its row shows nothing and the ring goes. The README of the lane says a row goes along with an Undo; that holds for a deletion, not for a move | leg `twins`: an icon under water moved 6 cells, Ctrl+Z |
| B | **3D view, tablet, from far above: a place near the map's upper edge stays under the 3D view's own card.** Eight steps nearer are not enough; a second press of the row shows it. With the camera tilted to 18 degrees by hand none of four rows came into view | legs `ring3d`, `ringlook`: cell (6, 3) of 256 x 164. Desktop: 70 of 70 |
| C | The list drifts by three to eight entries over eight to thirty-two changes of form in a row; the marked row, its ring and its place on the free map are kept at every speed | leg `quick` |
| D | Two equal icons on exactly the same point count as one: the row of the deleted one lives again when an equal one is put on its very point, and two that lay on one point move together from then on. A hand does not hit the same point | leg `twins`. One cell apart is right |
| E | The ring of a chosen row is in the project's picture, 61 to 131 of about 50 000 pixels | leg `ringpic` |

Older, seen on the way: a click beside any question takes the keyboard from it, so Esc no longer closes it (the same on `c5bb7b95e`, leg `escafter`); a tablet turned while a world is being made raises
one script error (`world_workspace.gd::_refresh_geo_age_row` asks the engine during the run).

## What holds

- **Icons**: two equal ones a cell apart, the first deleted, its row flat, the second's right; Undo of the deletion and of "Clear all": every row at its own icon. Dragging with 22 rows of icons open costs no more than with the list shut (6.9 ms a frame).
- **Tablet, phone, turned, tablet** eight times over at 2.5 s, 0.45 s, 0.12 s and one frame a step: the list open, one frame of it, the same row and ring. Closed in the middle of a change it stays closed. A change during a run: it lists the new world.
- **3D ring** at all four edges of a region and of a planet. Behind a mountain: no place on this world is hidden, not at 8 degrees either (0 of 74), so this was not seen; by reading, the ring is drawn over whatever is in front.
- **Typed text**: a town's name in the dock and in the place editor, Ctrl+S and Share project, then Delete and Enter: 8 of 8, the cursor stays, no town is gone. "Save and close": the typed name is in the file.
- **Library**: Close project with one of 80 pictures written and the rest pending: 80 of 80. A new name just before the close is kept; three closes in a row; pictures over a closed app, a new project, an older project; a restart reads all. Close project takes 0.1 to 0.2 s.
- **Together**, three forms: x over the open list, then Cancel and Back: the list, its scroll, row and ring as they were, no click reaches a row beside the question. x during a run, "Keep waiting": the list then lists the new world and hears. The question left open until the run
  ends: the ordinary one over the list, Cancel leads back. "Discard and exit" ends the app. Close project ends the list and its ring. Back on the phone closes the question first, then the list, never the app.

## Checks on this tree

| Check | Result |
|---|---|
| `_regenflow_probe`, all 19 legs, windowed | desktop 532, tablet 617, phone (393 x 852) 606 checks, none failed |
| `_closebutton_probe`: world, welcome, busy, busy_exit, first_run, save, export, library on three forms; typing on desktop and tablet; its checkers' typedel, closelib, words, popout; welcome_alt | 32 runs, none failed |
| Full suite, last, once | **7 771 passed, 0 failed, 257 ignored**, 89 programs, 635 s; doctests 1 passed |
| GT-func, GT-has | the four lines the base already had; the expected set |

The console's "Attempting to make child window exclusive" lines in the leg `world` are in the lane's own logs too.

## Not run

A device; Android's own Back and touch (the notification was sent); GT-frame (the three phone pixels wait for the owner), GT-world, GT-save; clippy (the Rust lines are the lanes' own, checked there); Linux; a full disk at Close project; a pop-out over the list. Nobody has looked at a picture.

Runs: `logs/`. `tools/v.sh` (SubViewport probes), `tools/x.py` (the real main window). Project copy `C:/cw/vm_run`, scripts `C:/cw/vm_scr`.
