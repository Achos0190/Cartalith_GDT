# R1.5, lane gui-small: small layout faults in the shell (2026-12-27)

GDScript only; no Rust, no world and no map drawing changed. Branch `r1.5-gui-small`, cut from `189c648bb`.

Forms: desktop `--vp 1600x900`; tablet `--vp 1280x800 --force-touch`; phone `--vp 1080x2340 --density 2.8125 --force-touch`
(`phone393` = `--vp 393x852 --force-touch`, scale about 1, where the doubled scale of row 3 does not show).
"Before" is the tree at `189c648bb` with the new probe checks, run from a scratch copy; "after" is this branch. World seed
24601 unless named. Figures are layout units.

| Row | Before | After | Check that holds it (red on before) |
|---|---|---|---|
| Generation rules' Close cut off | column 1 047 of 980 at 150 % text (desktop, tablet); at minimum size 767 / 787 of 760 at 100 % | 704 / 728 at 150 %, 612 at 100 % | `_fx12p_probe` e2 "the column is no wider than the window, Close inside it" |
| Stale readout widens the shell (tablet, UI scale) | bar 1 096 / 1 225 / 1 362 of 1 024 (125 %, text 115 / 130 / 150 %); 897 to 1 362 of 853 (150 %, every text size) | inside the window at every one; a cut sentence is in the tooltip | `_fx12p_probe` g1 "the shell and its status bar are inside the window" (`--ui-scale 1.25`, `1.5`) |
| Phone sheet headers | 301 px (115 dp), close buttons 301 px | 115 px (44 dp) | `_regenflow_probe` rest "the sheet's header is one tap high" (phone at density 2.8125) |
| Tilt dial overlaps | desktop and tablet: Reset at 100 %, pen rows at 130 and 150 %; phone: up to 3 rows | nothing under it on any form | `_fx12p_probe` e1 "no readout or button lies under the tilt dial" |
| Docks wider than themselves | desktop Layers 323 to 326, Labels to 325, Icons to 331; tablet Religion 313 to 354, Colours to 327, one Labels row 324 (its "placed" count cut off, the class name 1 unit wide) | none at 100 and 150 % on desktop and tablet (seeds 24601, 9137, 771) | `_guitext_probe` "nothing is wider than its dock", with `KNOWN_WIDE` removed |
| Unticked boxes hard to see | 1.83:1 (export dialog, travel library); 1.95:1 disabled | see "Tick boxes" | `_exportdialog_probe` "every unticked box in view stands 3:1 off its ground" |
| Waiting list drifts at the first change of form | tablet: entry 19.84 at the top, 17.55 after | within 1 entry | `_regenflow_probe` form "the same entry is at the list's top after the change" |

Row 8 (two pop-outs closed in one frame) is Rust and was left.

## Causes and changes

- **Close button**: the preset chips and the SETTLEMENT heading were `HBoxContainer`s, so their widths were the window's
  minimum. Both are `HFlowContainer` now. Seen on screen: both wrap; at the window's minimum size at 150 % text the panes
  are 212 units high where they were 277.
- **Status bar**: `dcc_shell.gd::_fit_status_row` shares what is left of the window between the stale and autosave sentences,
  only when they do not fit.
- **Phone headers**: `_build_left_dock` / `_build_right_dock` scaled the header and its buttons, then `phone_fit` did again.
  They now set the 44 and let `phone_fit` scale it. `right_dock.gd::_size_sheet_head`, which undid it for the waiting list
  only, is gone.
- **Dial**: desktop and tablet keep a 112-unit strip clear at the right (`BAR_STRIP`, was 64); on the phone the dial is a
  64-unit control beside the title and buttons.
- **Docks**: `DccWidgets.slider()` in a column lets the name shrink from 132 (floor 96, `ROW_LABEL_MIN`); a slider in a bar
  is unchanged. Religion's three chips take the desktop's side padding on the tablet.
- **Labels rows (tablet)**: the four fixed columns and the type recipe were 300 units in a 269-unit row. The recipe is under
  the name there now (`cartography_workspace.gd`).
- **Drift**: `right_dock.gd::_hold_waiting_top` reads the top entry at `size_changed`, before the old form is laid out in the
  new size.

## Tick boxes

`label_manager_window.gd`'s boxes were already painted (`_paint_box`, 3.9 to 4.1:1) and are unchanged. The export dialog's
and the travel library's were Godot's own (1.83:1 unticked) and are `DccWidgets.tick_box` now; the export dialog's stay
reachable by Tab. A disabled box was 2:1 and `tick_box` draws its own disabled pair (quiet ink).

After, unticked and ticked in the export dialog: 5.8 and 8.2:1 (`_gs_box`, a scratch measure of the framebuffer). Travel library:
8.1 to 10.9:1 enabled, 3.2 to 6.2:1 disabled. The export list keeps its padding and row height; the travel library's role and
mode ticks are a little smaller as rows (44 x 24 where Godot's were 62 x 28).

## Probes

Each new or tightened check was run on the tree without the change (red) and with it (green): that is the mutant of each
row. Window runs, scratch APPDATA, the shared lock.

Green after: `_fx12p_probe` (desktop, tablet, phone; tablet again at `--ui-scale` 1.25 and 1.5), `_guitext_probe` (desktop,
tablet, phone 393 x 852), `_regenflow_probe` form and rest (desktop, tablet, phone 393 x 852; rest again at density 2.8125),
`_exportdialog_probe` (desktop, phone), `_menuwire_probe` desktop, `_rulesinval_probe`, `_exitbuttons_probe`, `_wincap_probe`,
`_pc9menus_probe` (three forms), `_storymenus_probe`, `_sheetgrab_probe`, `_genrules_probe`, `_markettown_probe`,
`_pinmoves_probe`, `_tlcsv_probe`, `_closebutton_probe` (desktop world leg), `_phoneclose_probe`, `tools/stylus_landscape_drive.gd` (1600 x 960 and 1080 x 2340).

Red, and the same on the tree before:

| Probe | Red |
|---|---|
| `_menuwire_probe` tablet, phone | "disabled with no reason: PenLinkChoice", 1 each |
| `_exportoverlay_probe` | 6 pixel comparisons, same counts |
| `_popout_settings_probe` desktop | 4 on the pre-PW-1 fixture |
| `_popout_windows_probe` desktop | 78 of 457 |
| `_pw5_probe` desktop | "the roster opened as a native window (count 3)" |
| `_ms1swap_probe` carry | 2: "the left dock is scrolled to 50" |
| `_phonescroll_probe` phone 393 x 852 | MENU File: 3 strokes ignored (1 of 181) |
| `_ms3_probe` phone 1080 x 2340 at 2.8125 | "the scroller is at least 120 dp tall" (303 px) |

`_fx12p_probe` e2 now turns the wheel 60 ticks instead of 25: the column, no longer wider than the window, wraps its text and
is longer at the minimum size.

`_regenflow_probe`'s form leg on a phone needs 393 x 852: at 1080 x 2340 with a density its "other form" is still a phone.

## Left

- Row 8 (two pop-outs, `popout_close.rs`): Rust, not touched.
- **Found, not mended: a phone's plain tick boxes grow at every change of the phone unit.** `DccWidgets.phone_switch` rescales
  the icon the box holds now, which is the one it scaled before. The first regenflow run on the old tree at 1080 x 2340,
  density 2.8125, re-sizing to 1280 x 800 and back, ended in an out-of-memory crash inside it. Older than this lane
  (`OUTSTANDING_WORK.md`). The export dialog's and travel library's boxes are no longer of that kind.
- On the phone the Stylus tester's pressure bar lies over the readout column (by reading; older; `OUTSTANDING_WORK.md`).
- `label_manager_window.gd` unchanged.
