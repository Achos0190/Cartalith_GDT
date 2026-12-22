# R1.5 block C: FX-12p, the three approved GUI defects (Ruling LC item 17)

Base `3a11eca0`, branch `r1.5-fx12p`, one commit per fix; `claude/codebase-refactor` (`90370cd1`) merged in afterwards. The runs below are on the shell files
as committed, which that merge did not touch; the merge's `.rs` changes (zip 9, save files) were **not** built here. Files: `shell/stylus_tester.gd` (e1), `shell/generation_rules_window.gd` (e2),
`shell/dcc_shell.gd` and `shell/app.gd` (g1), new probe `_fx12p_probe.gd/.tscn`. Debug DLL built from the base (no `.rs` changed). "Before" and
"after" are two project copies that differ only in those four shell files; both ran the same probe.

## Cause and fix

**e1, Stylus tester.** Two causes. (1) The column sat in a bare `Control`, which neither grows a window nor scrolls. FX-12's rows (Reset ending
at y 748 of 600) are the **150 % text size**: `_fgui2_walk_probe.gd` presses every menu row, Text size among them, before it opens this window. At the
default size the column fits (Reset ends at y 548). (2) Found on the way: `_ready` set the anchors without the offsets, so on desktop and tablet the tester
itself was **0 x 0**. The pressure bar, tilt dial and pointer ring were never drawn there, and a stroke outside the text column was not
read. A scroller that fills the tester needs that repaired, so it is, and the window now draws them.
Fix: the column is in a `ScrollContainer`; the window stays 560 x 600. Wheel, finger drag, Page Up/Down, Home/End, and Tab to Reset (follow focus) all
reach everything. Pen and mouse strokes are read whole and do not move the list; a finger is read while it scrolls; a pan gesture is counted, not
scrolled away. Long values wrap in the column, which stops short of the pressure bar.

**e2, Generation rules.** The 1 004 px, isolated: `AcceptDialog` sizes its child once per window size and never below the child's minimum at that
moment. At the first open the wrapping notes have no width yet, so they are measured at their 190-unit floor (the top one is
270 px tall there against 60 px once laid out), and the column's minimum is exactly **1 004** (`logs/e2_cause_trace_tablet.txt`, default text size).
The dialog wrote that height into the column's offsets, and with `wrap_controls` off nothing asks again until the window is resized.
Under that sat a second cause: the left pane had no scroller, so the settled minimum (692) was still more than the 606 the window gives.
Fix: the column is anchored in a plain `Control`, which has no minimum, so the column follows its own minimum back down; and the left pane scrolls like
the right one. On the desktop at the default size **no control moved**: the dump gains the two wrappers and nothing else.

**g1, status bar.** The "Recompute" button beside the stale readout is taller than the bar's token height, so showing it grew the bar: 26 to 27 on the
desktop, and **36 to 45 on the tablet**, where the button has a 44-unit touch height; up to 7 px on the desktop at 150 % text.
Fix: `DccShell._fit_status_height()` reserves the button's own minimum plus the bar's border, shown or not, and follows it when the text size changes.
Cost: the bar is always 27 on the desktop and always 45 on the tablet, so the tablet's map is 9 units shorter than it was with nothing stale.

The first version of g1 followed the font with a deferred **lambda**. `fgui2_walk` then died at exit (0xC0000005, after its PASS verdict) in 2 of 5 runs,
against none in 19 recorded runs before. It is now a plain method (`DccApp._refit_status_height`), and 9 of 9 walks ended cleanly. That is evidence, not
proof: a rare exit crash of the same code also exists without this change (`refactor-r1.5-fx12-probes-2026-12-21/README.md`, 3 of 247 headless runs).

## Gates

| Gate | Result |
|---|---|
| `fgui2_walk` | before: desktop 5 issues, tablet 6, phone 0. After: **0 issues** on all three; same rows and windows (597/66, 624 or 619/65 or 63). `logs/walk/` |
| `_fx12p_probe` (real wheel, finger, pen, pan, key and click events; text sizes 100 % and 150 %) | after: desktop, tablet, phone all pass; before: red on desktop and tablet. `logs/probe_*.txt` |
| status bar at UI scale 125 % and 150 %, desktop and tablet, each at five text sizes | pass. `logs/probe_after_ui_scales.txt` |
| geometry | phone: 0 rects differ. Desktop Generation rules at the default size: 0 rects differ, two wrappers new. Shell: the bar, and everything above it by 1 px (desktop) or 9 (tablet). `logs/geometry_before_after.txt` |
| `frame_gate`, before against after | **fails, as it must**: a map area 1 or 9 px shorter is a different map fit, so all map pixels and the pin counts move (`declutter` desktop: 151 pins in view before, 150 after) |
| `frame_gate`, **control** against after | the control is the old code with only the bar's height hard-set to 27 / 45. All 6 cells: every check line equal, 68 of 76 frames pass, the other 8 explained below. `logs/frame_gate_control_vs_after.txt` |
| map size of a new world, stale slot shown or hidden (FX-12 g2) | equal on both forms, see "g2" below |
| `--check-only` on the four shell files and the probe | 0 errors on stderr |
| GT-has | the expected 12 |

**What the control shows.** `declutter` and `factionhub` pass on both forms, the byte-compared exports included, so the bar's height is the whole difference
there. `exportdialog` fails by 105 px (desktop) and 54 px (tablet) in four frames each. The tablet's are status-bar digits whose mask still sits at the old
row: with the mask moved up 2 px, 0 remain. The desktop's lie at x 115..295, y 610..827, the left-dock numbers FX-12 recorded as varying from run to run.
The masks of tablet shell frames need re-recording for the new bar (RR-1).

## Mutants

Eight, each putting an old line back; all killed (`tools/mutants.py`, `logs/mutants.txt`). A ninth line, holding the list still under a pen, survived:
Godot 4.8's scroller ignores mouse and pen drags by itself. The line was removed and the probe's check kept.

## g2

FX-12 found that a new world is fitted once to the map area of that moment, which was lower while the old world's stale slot was still showing. Same
experiment on this tree with the merged, repaired probe (`tools/g2_check.py`, slot forced shown, then hidden, across the generate; `logs/g2_check.txt`):

| Form | Bar, slot shown / hidden | `after_generate` `map=`, shown | hidden |
|---|---|---|---|
| desktop | 27 / 27 | (402.434, 150.5755) 885.1321 x 663.8491 | the same |
| tablet | 45 / 45 | (334.3396, 189.7547) 659.3208 x 494.4905 | the same |

The race is gone, and `factionhub` passes 575 and 576 checks with 0 fails in all four runs. The size that remains is the **smaller** of the two FX-12 saw
(670.19 on the tablet without the slot, before), because the bar now always keeps the button's height: the map fills its area, and the area is 9 units shorter.

## Seen, not changed

- **Generation rules is wider than its window** at 150 % text (1 047 units of 980, so Close is cut off, on desktop and tablet) and at its minimum size
  (767 of 760 on the desktop, 779 on the tablet). It was so before.
- At UI scale 125 or 150 % on the tablet with larger text, the stale readout's **width** widens the whole shell (1 024 to 1 124 units at 125 % UI, 150 % text).
- `_factionhub_probe.gd::_shot`'s comments still say the stale slot changes the bar's height; that is no longer so.

## Images for the owner (`images/`), not opened by the author

`e1_*`: before, after as opened, after scrolled. `e2_*`: before left, after right. `g1_*`, top to bottom: before clean, before stale, after clean, after stale.
