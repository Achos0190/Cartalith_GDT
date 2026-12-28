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

Red on the tree before and on this branch at the first round; every one is accounted for in "Round 2" below.

`_fx12p_probe` e2 now turns the wheel 60 ticks instead of 25: the column, no longer wider than the window, wraps its text and
is longer at the minimum size.

`_regenflow_probe`'s form leg on a phone needs 393 x 852: at 1080 x 2340 with a density its "other form" is still a phone.

## Round 2 (2026-12-28)

### The phone's tick boxes (mended)

`phone_switch` now keeps, per box, the icon it was given (`SWITCH_SOURCE_META`) and scales from that, so a new phone unit
never scales a scaled icon. `_ms1swap_probe --leg glyphs` (new): phone, phone turned, phone, tablet, ten rounds with the
shell's own switches and one of the probe's. Before: glyphs 76, 148, 388 px in the first round, stopped by the probe's limit
(the out-of-memory crash of round 1 is the same growth left to run). After: ten rounds, tallest 76 px; phone 76, phone turned
56, tablet 16, each equal to round 1; texture memory +0.0 MB from round 2 to round 10 in all four forms (75.5, 48.8, 75.5,
114.4 MB). No sibling needed the change: the painted switch, tick and spin arrows draw at a set size, sliders draw new dots,
`dcc_icons` rasterises from the SVG and `pin_marker` resizes from the source file.

A persisting box keeps its phone-sized glyph if it is carried to the tablet (`phone_switch` returns at unit 1). Only the
probe's own box does that here: every shell switch on the tablet is rebuilt and reads 16 px. Not changed.

### The pressure bar (measured, true, mended)

On the phone the bar at `x = 356..380` of 393 lay under readout text reaching 389 and 379 (`_fx12p_probe` e1 "no readout
lies under the pressure bar", red before). It is 8 wide inside the column's 16 margin now (`StylusTester.bar_rect`). Desktop
and tablet are unchanged.

### The probes that were red before and after

| Probe | Reds | Cause | Done |
|---|---|---|---|
| `_popout_windows_probe` desktop | about 74 of 78 | this machine and engine: Godot 4.8 on Windows lists `INVALID_WINDOW_ID` beside the main window from boot (an empty project does too), so every count was one high. `6cc958959` mended the same in two sibling probes | `_nwin` counts real ids; 457 of 457 |
| the same | 3, "place editor native: the scripted edit changed the state" | stale: Generate keeps a rename on the same seed (`3ff649fec`), so the second mode's edit changed nothing | the name is put back after each mode |
| the same | 1, "feature off: Send is disabled with its reason" | stale: `beee4808a` made Send read "Turn on Assistant enabled" | the check asks for that button and its reason |
| `_pw5_probe` desktop | 1 | the listed `INVALID_WINDOW_ID` | filtered; 37 of 37 |
| `_popout_settings_probe` desktop | 4 | this run: the scratch copy lacked the probe's fixture file | nothing in the tree; 4 pass with the file |
| `_exportoverlay_probe` desktop | 3 composite comparisons | stale: an export carries the plate frame margin (`b211ff46f`) | the map is cut out of the file before comparing |
| the same | 1 pin registration (the other capital passed on a solid fill, so held nothing) | stale: teardrop pins (`92a63f486`) and river-bank offsets (`4e273cb24`) | Circles style for this section, the bank offset added, a solid centre refused |
| the same | 1 "every border pixel is its cell's texel" | stale: the copy draws the vector border and province lines (`fcea02b18`) | the wash is compared alone; the line is asked for separately |
| the same | 1 "the copy differs from the live overlay" | stale: the live map is clipped to its plate (`35308b4c2`), and its bank offsets arrive late after a resize (`a24f9a799`), so the copy was taken too early | the live overlay settles first, the copy is given the plate |
| `_ms1swap_probe` carry | 2, "the left dock is scrolled to 50" | stale fixture: at 880 x 1564 the whole dock fits, and Godot clamps the scroll before the swap reads it (no single commit identified) | swaps through 880 x 880, and checks the resize alone keeps the scroll; 69 of 69 |
| `_phonescroll_probe` phone 393 | 1, three strokes ignored | real: a `DccTheme.rule` hairline is a `ColorRect` that stopped the pointer | `MOUSE_FILTER_IGNORE`; 181 of 181 |
| `_ms3_probe` phone 1080 x 2340 | 1, "at least 120 dp tall" (108 dp) | real: the tool palette (`f7f99c948`) and the Journeys door sit above the scroller | left, needs a layout choice; `OUTSTANDING_WORK.md` |
| `_menuwire_probe` tablet, phone | 1 each, PenLinkChoice | real, minor: the disabled "Status" item has no tooltip (`0399c3684`) | left, `menus.gd` was another lane's; `OUTSTANDING_WORK.md` |

Mutants, each run on the scratch copy and each turning its check red: a stray native window in `app.gd` (`_pw5_probe`, 1;
`_popout_windows_probe --only stay`, 6); the off-gate Send reading "Send" (10e, 1); the place editor's name box writing
nothing (`--only hashes`, the control, docked and native on three seeds); the export camera 3 px off (both capitals, 2.5 px),
no border line (0 px), a copy without the labels (20 898 px differ); the left dock's scroll not restored (carry, 2); the old
880 x 1564 size (carry, 3). The hairline, the glyph growth and the bar are red on the tree before.

The Assistant section of `_popout_windows_probe` uses the local LM Studio model named in its title.

## Left

- Row 8 (two pop-outs, `popout_close.rs`): Rust, not touched.
- `_ms3_probe` phone and `_menuwire_probe` PenLinkChoice stay red, with rows in `OUTSTANDING_WORK.md`.
- Four other probes still count `get_window_list()` raw (`OUTSTANDING_WORK.md`); not run.
- `label_manager_window.gd` unchanged.
