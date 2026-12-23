# Check apart: the margin inside every dialog

2026-12-23, branch `r1.5-window-margin-verify`: `r1.5-window-margin` f0addba9b with eeb67a4a6 merged in, no conflict. Not built by the one who checked it.
Nothing in the shell was changed. "Old" = the shell of 59212d4c5 with the same probe and library.

**Verdict: MERGE.** No window grows off the screen, none grows again at a later opening, and nothing the old tree did right is broken at a usual size.
The faults below are small; numbers 1 and 2 are new.

How: `_window_margin_verify_probe.gd` (new) opens every window of the census several times and writes down its rectangle in every frame, windowed, real events.
Pictures are read by script.

## Faults

| # | Fault | New or older |
|---|---|---|
| 1 | **Where the main window is low, the margin takes room two windows do not have.** 1600 x 900 at UI scale 150 % (600 units high): the Credits' body lies 37 px over its Close row (old 25), the Quick bar's 4 px (old 0). A 1024 x 640 tablet: Credits 18 px (old 0), Quick bar 85 (old 67). Both windows have a body without a scroller | **new**, 12 to 18 px |
| 2 | **A size smaller than the content is not kept.** Pull Factions to its smallest, 620 px, shut it, open it: 824 px. The same for Label manager, Quick bar, New world. Old: it stayed at 620 with its content cut off | **new**, follows from the growing |
| 3 | **Pulled that small, a window still paints over its own right frame** until it is opened again: Factions, Name styles, Label manager, Quick bar, New world, Generation rules (leg `grip`). The grip stops at `min_size`, not at what the content needs. The same limit in the grip would cure 2 and 3 (not tried) | older |
| 4 | **Four windows can be pulled down to 1 x 1 px**: Export map image, Keyboard shortcuts, Credits, Generation info. They have no `min_size`. Old: they came back 1 x 1. Now they come back at their content's minimum, but Export map image is then 399 x 68: only its button row | older, better now |
| 5 | **UI scale 125 %: pop a window out and dock it, and it is a quarter larger** (Factions 880 x 620 becomes 1100 x 684, and is remembered). Once, not at every turn. `PopoutHost.toggle` hands the size in screen pixels back as units | older, same numbers |
| 6 | New world: with Tab the focus goes out of sight in the **right** column; neither scroller follows the focus | older |

## Answers

1. **Growing.**

   | Main window | New | Old |
   |---|---|---|
   | 1600 x 900, 1280 x 720, 3840 x 2160 at 150 % | nothing cut, covered or off the screen | 1600 x 900: New world too narrow; the others not run to the end |
   | 1600 x 900 at 150 % | fault 1; the rest as old | New world's body 181 px over the buttons: cured |
   | tablet 1024 x 640 | fault 1; the rest as old | the same 181 px: cured |
   | phone 360 x 640 | the same 20 lines | 20 lines |

   "As old" means windows whose content is wider than such a screen (Asset library, Stylus tester, planner). *Jump:* New world grows by 20 to 28 px in the first
   frame of its first opening, the prompt shrinks 7 px in its first frame each time, on the 1024 px tablet Factions and the Place editor grow 17 px; the question
   cards shrink from a tall first frame, as before. *Again and again:* 2 to 4 openings of each window and 6 moves out and in keep the size. Sizes left behind by the old
   tree open right. Far too large ones (6000 x 5000) are cut to the screen. 1280 x 720 with touch is a phone lying down to the shell, not a tablet.
2. **Grip, pop out, palette.** Grip: faults 2 to 4. Pop out and dock: 8 windows, light and dark by the builder's probe. Palette changed while open (9 kinds): every frame takes
   the new tone but a **question card's**, which keeps the old palette's line. A user cannot get there: a card blocks the menus and the shell asks the system's palette only
   once. By reading, the slicer is the same.
3. **New world on a low tablet** (1280 x 800 and 1024 x 640): every field can be scrolled into view, by finger and wheel, in both columns; Generate world is always whole. By
   keyboard not: on touch 34 of its 35 fields take the focus from a tap only, as every field of the shell does there. On the desktop at 1280 x 720 all fields of the left column stay in sight.
4. **The line round the cards.** Line against card 1.6 to 1 in both palettes (old 2.0 to 4.0 dark, 10 to 16 light: nearly black). It is soft, but the card itself stands 3.2 to 5.6 to 1
   against the map beside it, so its edge is clear in both. No text changed.
5. **"The worker is joined"** is not this change. Three runs each: old 0 red, new 1 red. The check waits at most 120 s for the model's answer and then expects it to be over. The model
   wrote about 33 letters a second (2149 in 65 s, measured); the red run's answer had 4377 letters, the builder's red run 3768, the green ones 1948 to 2868. So the answer was still
   running. Inferred from the lengths: the red run itself was not timed.
6. **Context card and layers list:** nothing covers their frame. No control lies on the outer line but the panel's own. The line is translucent over the map, so it shows the map's
   colours; margin 1 px, the frame's width.
7. **Close button probes**, once a form: green. `_closebutton_probe` 271, 264 and 232 checks (desktop, tablet, phone), my leg `reopen` 52 each.

`layering` 13 passed, `gui_text_words` 3 passed, on the merged tree.

## Mutants (desktop)

| Mutant | Builder's probe, 1600 x 900 | This probe |
|---|---|---|
| `grows_each_time`: 4 px at every opening | killed, but only because two windows already fill the screen | killed: "884, 888, 892, 896" |
| `no_limit`: grows past the main window | **survives** | survives at 1280 x 720, killed at UI scale 150 % |
| `title_forgotten`: the title bar is not counted | **survives** | survives at 1280 x 720, killed at UI scale 150 % |
| `left_does_not_scroll`: New world's left column | **survives** on the desktop (his tablet run was not tried) | killed at 1280 x 720 |

The builder's probe on the merged tree without a mutant: 360 checks, none red. It needs one run on a low window to guard the limit it was written for.

## Not run

A real 4K screen (a window without a frame of 3840 x 2160 on a smaller one), a real tablet or phone, a second monitor of another scale. The grip on the tablet and of a popped-out window. The old tree
at 1280 x 720 and 4K. The full suite.

Files: `tools/run.py` (one leg), `mut.py`, `sync.py`; lines in `logs/`.
