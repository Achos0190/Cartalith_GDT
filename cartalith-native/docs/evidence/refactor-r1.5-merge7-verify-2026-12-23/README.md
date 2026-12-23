# `r1.5-merge7`: the check before the go-live (2026-12-23)

Branch `r1.5-merge7` (`59212d4c5`), checked on `r1.5-merge7-verify`, not pushed.

**Verdict: MERGE.** The unchecked lane holds in all four parts, the mends hold, the reference values are equal and the full suite is green. One pin was broken by the join and is mended here. One thing is for the owner: the first Generate of an older project remakes the land and nothing on the screen says so (section 4).

## 1. The build, and what the join broke

It builds without a change. **One pin was broken**, in a probe: `_regenflow_probe.gd`, leg `marks`, raised the sea to 0.62 to drown four towns; on the new order's land only one of the four drowns, so the leg stopped at its first check on every form
and its other 13 were never asked. The sea is 0.85 now; 14, 15 and 15 checks pass. No line of the app or of Rust was touched.

## 2. The lane nobody had checked, `r1.5-shell-small`

### a. The pop-out's x (`popout_close.rs`): MERGE

| Attack | Result |
|---|---|
| Two pop-outs, a question in each, x on one, then on the other | each answers its own |
| x on both between two frames | one is answered, **the other press is lost** (one place for the asked window, `ASKED`); that question stays and the next x answers it |
| The question closes itself in the very frame of the x | nothing is answered; the x is then an ordinary one and closes the pop-out |
| It makes way for another question in that frame | the x cancels the new one. Never a yes |
| 40 closes at once | one Cancel, the window stays |
| The window hidden while held, docked while held, its question freed, held and let go 80 times | the x works every time afterwards |
| The app ends while two pop-outs are held: by quit, with both windows freed, in a storm of closes, by the main window's x | exit code 0 each time, no crash |
| The main window's x with a pop-out's question open | its own question; the pop-out's stays (the lane's probe, 34 of 34 here) |

By reading: **the window dies**: `WM_NCDESTROY` takes the property away and is passed on. **The library unloads**: it cannot in the app, it is pinned (`on_stage_init`); `exit_check.py` passes 5 of 5 on this tree. In the editor the library is not pinned, but the shell does not run
there. **A panic**: nothing in the hook can panic (one atomic store and window calls). **Another program's hook on top of ours** (an overlay tool that subclasses the window while a question is open): letting go is then skipped, and that pop-out's x stays dead until it is opened anew. Rare; not tried.
**Android compiles** (`cargo ndk check`, arm64). **Linux was not compiled**: its toolchain is not installed here; it takes the same `not(windows)` lines as Android.

### b. ROUNDING: MERGE

The self test passes, 62 of 62, the owner's two controls among them (a whole letter 2 of 255 off, a wash of 40 by 40 one step off): both fail as they must. The rule cannot hide a byte frame, a dropped check line, two pixels side by side or corner to corner.

### c. Search: MERGE

The lane's probe holds on the three forms. By my own search none of the 36 names is set by any script of the shell; the three that appear are only read, or stand in the update offer. The WORLD dock, the New world form and CIVIL's garrison dial keep theirs.

### d. The icons: MERGE

The lane's probe in a window: 163 of 163. In every window that can pop out: no words on the button, the words as tooltip and as the screen reader's name, Close in the middle, the ink right in both palettes at rest, hovered, pressed and disabled.

## 3. The mends since the last check

| Mend | Result |
|---|---|
| Undo of an icon's move | holds: row and ring go back, Redo too, on three forms (the checker's leg `twins`, 21 checks; its sea raised to 0.85 for the same reason as above) |
| The ring in the project's picture | gone: with and without the ring the picture is the same, 0 pixels differ |
| The list's drift | **much better, not gone**: on the tablet the first change of form still moves the list by about two entries (19.8 to 17.6), after that it stays put over any number of changes. The marked row, its ring and its place on the free map are kept. The same without the new order |
| Esc after a click beside a question | holds: Esc closes it and Tab moves on, after a click beside as without one |
| A place at the edge in 3D | holds: desktop 70 of 70, tablet 86 of 86 (region and planet) |
| The five texts | right at the code: Plateau, the three reasons that lacked a sentence, processor threads, town walls, the industrial farming levels |

## 4. The new order in the app

With real presses, desktop, tablet and phone (`_m7w_probe`, 22, 26 and 26 checks):

- **A new world** by the form's own button: the three switches are on. Wheel and drag, saved, opened again: land and towns bit for bit the same. Generate again: the same, nothing asked, nothing waiting.
- **An old project** (made with the library from before the switch-on): opens bit for bit as it was made, no question. **Generate then remakes 97 % of the land, by up to 412 m, and of 234 towns one keeps its name and place.** That is the ruling ("then the land differs"). **But no question, card or offer says so**, neither before nor after:
  the same seed and size used to mean the same land, the button's tip still reads "Makes the world from the current settings and seed", and no offer shows. One sentence before that first Generate would spare a user a shock. It needs the owner's word, so it is not a fault of this branch.
- **Waiting list, failed runs, older files, Center landmasses** and the rest: `_regenflow_probe`, all 21 legs, without a window: desktop 513 checks, tablet 600, phone 611; the only red line was the pin of section 1. The legs `picture` and `beside` in a window: 55 of 55.
- **Closing**: `_closebutton_probe` in the real window, leg `world`: desktop 271, phone 232 checks, none failed; the tablet's x during a run, "Discard and exit": ends with 0.

## 5. Reference values

| Gate | Result |
|---|---|
| GT-bench CPU | `terrain=0ea1661af214cc3c civ=6d83c248aadf3130`, 45 towns, 65 ways: equal |
| GT-bench planet | `terrain=05b8618c45fe2276 civ=7060ab11ee846eaa`, 56 towns, 90 ways: equal |
| GT-world | 1 890 of 1 890 lines equal, none new |
| GT-save | the io route 4 passed, the app route passed (populated, before the substrate, legacy) |
| GT-func | the four lines of FX-08 and no other |
| GT-has | the 8 known names |

The bench and the world digest ran in the development profile, which is optimised here too; the reference was taken in release and is equal.

## 6. Clippy and the full suite

Clippy, capped: 1 001 by my count against 1 006 for R0's file counted the same way, no error. New are the known extras (`collapsible_if`, three `unnecessary_cast`) and one function that went from 8 to 9 arguments (`bake_bridge.rs::world_key_signature`).

Full suite, once, after the last change of code: **7 823 passed, 0 failed**, 258 ignored, 90 binaries, doctests 1 passed. It ran before the last window runs, which waited for the shared lock; nothing was changed after it.

## 7. A new reference set for GT-frame

Measured from R0's own runs: 26 cells that gate (without `newworld_sync`, which gates nothing) take **about 15 minutes** for one pass, waiting for the window lock not counted.

- **At least two passes, about 30 minutes:** one as the reference, one as its control with the masks of today. Since ROUNDING, single pixels no longer need a mask.
- **For each cell that leaks in that control: four to five runs** and the leave-one-out test, as when the masks were first made. If all leak, five passes: about 75 minutes.
- Not made, as asked: the new palette for Natural Vibrant changes the frames again.

## Not run

A device; Linux; GPU arm of GT-bench; GT-coast, GT-lod, GT-export, GT-info, GT-frame; the lane's own mutants again. Nobody looked at a picture.

## How to run

`tools/run.py m7 <probe> <form> [--headless]` on a project copy; `_m7x_probe` (the hook; `M7_END=quit|free|storm|xmain` ends the app held), `_m7w_probe` (the walk, the old project), `_m7q_probe` (the list's drift).
