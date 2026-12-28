# R1.5, gui-small2: three small rows left by the window lane (2026-12-28)

GDScript only. Branch `r1.5-gui-small2`, cut from `cc049c270`. The library was rebuilt at `cc049c270` first: the softer
relief changed Rust after the worktree's last build. Windowed runs under the shared lock with a scratch `APPDATA`, on a
scratch copy of `godot-project`; "before" is `cc049c270`'s shell with the new probe checks. Forms as in
`refactor-r1.5-gui-small-2026-12-27/`.

## 1. The pen link's Status row

It is a readout now (`menus.gd::_readout`, so the command search does not list it as an unavailable command), with the
tooltip "What the pen link is doing now. A reading, not a setting: there is nothing to press." The phone menu draws that as
the row's second line (scratch check on 393 x 852: both labels inside the screen).

`_menuwire_probe`: before, tablet and phone 2 red (the sweep's "disabled with no reason" and the new row check); after,
desktop, tablet and phone green. The new check exists because the sweep exempts readouts, so it alone would not see the
tooltip go. Mutant: the tooltip empty.

## 2. A dock's scroll over a resize

`dcc_shell.gd::_hold_dock_scrolls` (on the shell's `resized`, which comes before the new size is laid out) takes each
dock's scroll and writes it back two frames later; `_capture_shell_state` and `_restore_view_state` read and write the same
kept value over a change of form. A scroll of the user's replaces it; another domain, a sheet opening at its top and a new
composition drop it.

`_ms1swap_probe --leg carry`: new leg "the scroll over a resize" (through a 3200-high window where the whole dock fits and
back, a real wheel notch, and again), and the tablet chain swaps through 880 x 1564 again.

| Form | Before | After |
|---|---|---|
| tablet, `--vp 1800x1000 --density 1 --force-touch` | 4 red of 73 (the dock reads 0) | 73 of 73 |
| desktop, `--vp 1600x700 --density 1` | 2 red of 50 (the dock reads 0) | 50 of 50 |

The desktop half was run at 1600 x 700 and remounts at the booted size: at 1600 x 1000 the dock does not scroll and the leg
could not set up. Mutant: the kept value wins over a user's scroll.

The phone's sheet is not held over a resize (its tool scroller and sheet reset on open); the row was about the docks.

## 3. The four probes with the extra window

`_probe_kit.gd::native_windows()` drops `INVALID_WINDOW_ID`; the four preload it.

| Probe | Before | After | Other reds, and what they were |
|---|---|---|---|
| `_popout_probe` | 1 red | green | none |
| `_pc8planner_probe` (desktop, 1600 x 1000) | 8 red | 111 of 111 | six route baselines, stale: the request hash moved because the default plan gained `river_current_im` (`972c73eb1`), `hull_table_io` (`6ebbfb335`), `hull_pax_io` (`350765cd6`), `river_reading_ki` (`0afcc39da`): with those four erased each request hashed the old 416343692. Results moved with the generation since 2026-11-15; each still equals a direct `jp_compute`. Re-baselined |
| `_popcard_probe` | 7 red of 44 | 46 of 46 | K0, stale fixture: both test POI pins lay under the card with today's town layout, so K2 (a click on another pin) was not run. The second POI stands 750 m east now, and every POI pin is tried |
| `_popout_roster_probe` (desktop form) | 19 red of 146 | 147 of 147 | scroll set-up, stale: the Economy tab no longer scrolls since its "Not built" block went (`027616e90`); the Identity tab is used, and the probe now fails if it finds no text field. Colour popup 8 px off, stale: the shell lifts it off the window's bottom (`52bad8cb6`). Six hash reds, stale: a generate on the same seed keeps the first mode's edits (`3ff649fec`); each mode closes the project first |

No real fault was found behind any of them.

## Mutants

Each on a scratch copy, each turning its check red: the Status tooltip emptied (`_menuwire` tablet, 1); the kept scroll
winning over the user's (`carry` tablet, the wheel case reads 50 for 132, 1); the dock-scroll and window-count changes
absent ("before" above). For the four probes: a stray native window in `app.gd` (the count checks of all four); one more
key in the planner's request (the six baselines); a click on the shop pin ignored once a pin was clicked (`_popcard` K2);
another faction name written from the native roster (the hash checks on three seeds); `POPUP_EDGE_MARGIN` 0 (both colour
popup checks).

## Also run

`_regenflow_probe` form and rest on the tablet (1280 x 800): 37 of 37.

## The four last run before the softer relief, on the merged tree

| Probe | Desktop | Phone |
|---|---|---|
| `_guitext_probe` | 35 of 35 | 35 of 35 (393 x 852) |
| `_regenflow_probe` form, rest | 27 of 27 | 27 of 27 (393 x 852) |
| `_fx12p_probe` | 139 of 139 | 8 of 8 (1080 x 2340) |
| `_phonescroll_probe` | phone only, not run | 181 of 181 (393 x 852) |

No Rust changed. The tests of the two crates that read the shell's scripts (`cartalith-godot`, `cartalith-llm`) ran on the
final tree: 2967 passed, 0 failed. The rest of the workspace was not run.

## Left, for the owner: the phone's CIVIL sheet (`_ms3_probe`, not changed)

Measured at 1080 x 2340, density 2.8125 (832 dp high): sheet 325 dp, tool palette 104, Journeys door 52, category scroller
108; CARTO's one-row palette is 55 and its scroller 230. The three options are in `OUTSTANDING_WORK.md`. Their heights are
arithmetic on these figures, not built.
