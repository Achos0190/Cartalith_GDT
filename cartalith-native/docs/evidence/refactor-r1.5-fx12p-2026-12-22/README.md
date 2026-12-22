# R1.5 block C: FX-12p, the three approved GUI defects (Ruling LC item 17)

Base `3a11eca0`, branch `r1.5-fx12p`, one commit per fix. Files: `shell/stylus_tester.gd` (e1), `shell/generation_rules_window.gd` (e2),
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

