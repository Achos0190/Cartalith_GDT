# Ruling JX: river names find room beside towns; generated names take the phone's size (2026-12-09)

Tree: `origin/main` b18067e8 plus this change (`map_overlay.gd`, `tools/river_names_jw_drive.gd`; no Rust). Release DLL
built from that tree (`C:/cw/target_jx`). World: seed 51203, 2048 x 1311, 800 km, the New World defaults. Probe:
`tools/river_names_jw_drive.gd` through `tools/fennara_drive.py --shell <form>` (real pinches and pans), the same three
views Ruling JW used, at camera zoom 4 and 6. Base = the same scratch shell with `map_overlay.gd` from b18067e8 and the
new drive (`tools/run.sh`, `logs/log_<form>_<arm>.txt`).

## Why a river name gave up beside a town (read at the symbols, measured)

`_place_river_label` from the view zoom tried one side of the line (`RIVER_LABEL_OFFSET_EM` above it) and at most
`LINE_OTHER_PLACES` (12) places per stretch and generalisation. `JX_DIAG` counted what `line_label_layouts` offers on
the phone (`logs/` and `tools/why.py`, a Python transcription of its refusals run on the dumped stretches):

- The count cap was not the binding limit at x4 on the 393-wide phone (a curled 81 px stretch offered 0-4 places at any
  level); the side was. Laid above the line, the inside of a bend closes the letters up (`LINE_LABEL_MIN_SPREAD`) and
  most places are refused; laid below, the same stretch passes: e.g. River Revavenwick at x6, drawn run: above 0 of 5
  places pass ("spread" 4, "turn" 1), below 3 of 5. The cap of 12 was raised too (a long run in the view offers more
  places than that at the quarter-name step); its share alone was not separated: mutant M1 reverts both together.
- The collision box was not the cause: in the phone 393 x4 views every place left (both sides, every generalisation,
  64 a stretch) lands on a town's name AND its pin, because those towns stand on that stretch of the river. There the
  name rightly waits until the view leaves room (Ruling IT item 2 stands).

## What changed (`map_overlay.gd`)

- From `RIVER_LABEL_VIEW_ZOOM` a river name tries both banks (`RIVER_LABEL_SIDES`, above first, so a name with room
  there stays put) and up to `RIVER_LABEL_VIEW_PLACES` (64) places per stretch and generalisation. Below x4 unchanged.
- The boxes a river name gives way to are bucketed (`tgrid`, `_grid_add`, `_box_hits_grid`) so the wider search costs
  no more per frame (see the zoom bar below). Same answer as the linear scan (`Rect2.intersects` either way).
- Ruling JX item 2: `_label_font_px` multiplies a `generated` row's size and both clamp bounds by `_label_form_unit`
  (`_pin_unit()` on the live map, 1 on desktop, tablet, in an export and for a hand-placed label). Every footprint, cull
  box and pick goes through `_label_font_px`, so what is hit is what is drawn.

## Results

Names drawn wholly on screen in the three views at x4 + x6 (`placed` in the RIVERS lines), base -> new; and the rivers
named of those with a free place in the view (the probe's oracle `_why`: both banks, 64 places, its own literals):

| form | names on screen | named / with room | rivers with a run >= 2 names in view |
|---|---|---|---|
| desktop 1600x900 | 8 -> 16 | 4/10 -> 10/10 | 16 |
| tablet 1700x1000 | 13 -> 18 | 8/11 -> 10/10 | 17 |
| phone 450x975 (density 1.094) | 5 -> 7 | 3/5 -> 5/5 | 8 |
| phone 393x852 (density 1.0) | 3 -> 5 | 1/3 -> 3/3 | 6 |

At x4 on the 450 phone the name now shows in two of the three views beside the towns (v0, v2; none before). On the
393 phone at x4 no view has room (above): the names come from x6 there, or as the view is panned on (the sweep below).
No placed name covers a settlement name (`on_town=0` every view, every form) and none has a glyph off screen.

Generated names (`GEN` lines, em on the glass): desktop and tablet identical base/new for every class. Phone 450
(unit 1.092): region 18 -> 19 px; continental and water names at x4 are held by the 8 px floor (8 x 1.092 truncates to
8), so 32 px on screen either way at x4. Phone 393 (unit 1.0): unchanged, as the law says. On the 6T (unit
`phone_scale` = min(2.8125, 1080 / 412) = 2.62, computed, the window does not fit this PC's screen) a region name goes
from 18 px (6.4 dp) to 47 px (16.8 dp), and the floor from 8 to 20 px.

Pan-past (`JX_SWEEP=1`, `_sweep`: x4 about the largest river's middle, six real pans south a sixth of the view each;
`logs/log_phone_393_new_sweep.txt`, `logs/log_phone_new_sweep.txt`): every river with a free place in the view was named
at every step (393 phone 1 of 1, 450 phone 5 of 5), none on a town's name, none off screen. On the 450 phone The
Tibarcica stays named at every step as the towns move (`frames/phone_new_sweep0.png`, `phone_new_sweep3.png`). On the
393 phone it has no room at steps 0-3 (every place on a town's name and pin) and takes a place at step 4, once the towns
have left its stretch; but that stretch is where the river meets the map's south edge, and the frame
(`frames/phone_393_new_sweep4.png`; step 3, `phone_393_new_sweep3.png`) shows the name laid under the shell's top card,
not readable. The view clip is the whole map viewport, chrome included: routed as an `OUTSTANDING_WORK.md` row (river
names under the phone's chrome). The 450 phone's view v0 at x4 shows the same: The Tibarcica is counted on screen and is
not visible in `frames/phone_new_v0_x4.png`.

## Zoom bar (`_zoomcost_probe`, desktop 1600 x 900, release DLL, vsync off, seed 24601, interleaved base/new, alone)

Frames over 16.7 ms a run: base 45, 40, 34, 42, 41, 42 (median 41.5, 34..45); new 37, 41, 42, 36, 37, 35 (median 37,
35..42). Not worse; the two overlap, so no gain is claimed. `logs/zc_summary.txt`, `logs/zc_<arm>_run<i>.txt`.

## Mutants (`tools/mut.py`, scratch copy only, restored in a finally; control: the new tree on the phone, 0 FAIL)

- M1 the search back to JW's (`RIVER_LABEL_SIDES` [1.0], `RIVER_LABEL_VIEW_PLACES` 12): KILLED, "at least 2 of 3
  eligible rivers named ... 3 of 5" (`logs/mut_M1_old_search_phone.txt`).
- M2 `_label_form_unit` returns 1.0: KILLED, "phone generated names at nominal x form unit on screen ... 8 below" at x4
  (`logs/mut_M2_no_form_unit_phone.txt`).
- The base arm itself fails both checks (desktop 4 of 11, phone 3 of 7, phone generated names 8 below).

`line_labels_drive.gd` on the final tree: desktop, tablet 1700x1000, phone 0 FAIL (`logs/log_<form>_new_ll.txt`).
`river_names_jw_drive.gd`: desktop, tablet, phone, phone 393 0 FAIL.

## Frames for the owner (`frames/`)

After: `phone_new_v2_x4.png` (The Tibarcica beside the towns at x4; before `phone_base_v2_x4.png` had none),
`phone_new_v0_x4.png` / `phone_base_v0_x4.png` (the province name a size larger on the phone), `phone_new_v0_x6.png`,
`phone_393_new_v0_x6.png` (before `phone_393_base_v0_x6.png`), `phone_393_new_v2_x6.png`, `desktop_new_v0_x4.png`,
`desktop_new_v1_x4.png` (before `desktop_base_v0_x4.png`, `desktop_base_v1_x4.png`), `tablet_new_v0_x4.png`,
`tablet_new_v1_x4.png` (before `tablet_base_v0_x4.png`).
