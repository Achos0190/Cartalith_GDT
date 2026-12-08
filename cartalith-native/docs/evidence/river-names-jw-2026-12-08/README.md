# Ruling JW: river names readable on mobile and named in the view from x4 (2026-12-08)

Tree: `origin/main` 8efa2c5d plus this change (`map_overlay.gd`; one Rust comment). Release DLL built from that tree
(`C:/cw/target_jw`). World: seed 51203, 2048 x 1311, 800 km, the New World defaults (`labels_follow_lines` on).
Probe: `godot-project/tools/river_names_jw_drive.gd` through `tools/fennara_drive.py --shell <form>`, real pinches and
pans; three views (the middles of three far-apart large named rivers), each at camera zoom 4 and 6 (the readout's
400 % and 600 %), plus zoom 2 on the first. Base = the same scratch shell with `map_overlay.gd` from 8efa2c5d.

## Why names vanished on zooming in (two causes, both read at the symbols)

1. `_place_river_labels` laid a name at `line_label_layout`'s one best place along the river's whole drawn run. Once the
   view holds a small part of a long river, that place is almost always off screen.
2. A name shrinks in local px as the zoom grows (`_label_unit` = 1/zoom) while the drawn run keeps its meanders, so at
   x4 a river's bends are tighter than its letters and the 25 degree turn limit refused every place: on desktop view 0,
   "The Lucnovvalica" had a 111 px stretch of 893 points whose chord is 58 px, and no place at x4 or x6.

## What changed (`map_overlay.gd`)

- `RIVER_LABEL_VIEW_ZOOM` 4.0 (one constant; 6 is a one-character change): from it, `_river_view_clip` is the view inside
  the top layer's guard, `_river_stretches` keeps only the run's parts in it (plus the step crossing each edge), each
  stretch is tried as drawn and then generalised (`_generalise_run`, `RIVER_LABEL_GENERALISE_EM` 0/1/2/4/8 ems either
  side), and the places along each (`line_label_layouts`, up to 12) are tried until one lies wholly in the view and clear
  of every kept label, mark and placed river name. Below 4 the old rule stands (checked at x2 on every form).
- Size: a river name's size times `_pin_unit()` (the phone's density scale, 1 on desktop and tablet), the unit the
  settlement pins and their names follow (`_pin_head_r`). Not in an export (`_sym_gain` there).
- Frame budget: the pass is a plan (`_river_plan_begin`) advanced one river at a time (`_place_river_label`); each of the
  top layer's 12 chunks places and draws its share (`_draw_river_labels(rect, idx, count)`). Every other caller finishes
  the plan (`_ensure_river_labels(rect)`), so the result is the same however it is split.

## Results

Names on screen at x4 + x6 over the three views (every glyph inside the view), base -> new:
desktop 0 -> 8, tablet 1 -> 13, phone (450 x 975, density 1.094) 0 -> 5, phone_393 (393 x 852, density 1) 0 -> 3.
No placed name had a glyph off screen on any form. The probe's own bar (names found for the rivers with room for them:
a place in the view clear of every other label, mark and river name as finally drawn): desktop 4 of 4, tablet 8 of 8,
phone 3 of 3, phone_393 1 of 1; base 0 of 16, 1 of 17, 0 of 8, 0 of 6 (base's eligibility counts every river in view,
since base has no generalisation to ask). Logs: `logs/log_<form>_<arm>.txt`.

On the phone at x4 no view had room: every place each river offered landed on a settlement name (diagnostic lines
"in view ... on a kept box"), so the phone's names appear from x6 in these views. River names still give way to every
other label (Ruling IT item 2); letting them win over town names would be an owner call.

Size (em of the drawn name on screen; cap = em x the font's H height, 0.71): desktop and tablet 15.0 px (cap 10.6),
unchanged; phone 450 x 975 15.0 -> 16.0 px (cap 11.3; unit 1.092); phone_393 unit 1.0, so 15.0, unchanged. On the 6T
(1080 x 2340, density 2.8125) `phone_scale` = min(2.8125, 1080 / 412) = 2.62, so the name goes from 15 px (5.3 dp) to
39 px (14 dp); that window does not fit this PC's 1680 x 1050 screen, so it is computed, not measured. The tablet at
density 1.0 has content scale 1; on the Pad its content scale already makes the 15 px name 15 dp.

## Frame budget (`_zoomcost_probe`, desktop 1600 x 900, release DLL, vsync off, seed 24601, 24 notches, interleaved)

Frames over 16.7 ms a run: base 43, 41, 47, 43, 45, 46 (median 44); new 38, 42, 35, 35, 36, 41 (median 37.5).
Two more traced runs each with a scratch print around the river-name call (`RLT`, not in the tree; the print itself
costs time): base 90 calls, median 5.70 ms, max 14.79, 48 over 5 ms; new 1 080 calls (12 a build), median 0.27 ms,
max 4.96, none over 5 ms; total time spent about the same (531 vs 614 ms over two runs). Frames over in those runs:
base 39, 47; new 34, 38. Logs: `logs/zc_summary.txt`, `logs/zc_<arm>_run<i>.txt`.

## Mutants (scratch copy only, `logs/mut.py`; each restored in a finally)

- M1 `_river_view_clip` always empty (the old whole-run rule): killed ("found eligible rivers in view: 0").
- M2 no generalisation (only the drawn run): killed (0 of 4 named).
- M3 no form unit on the size: killed on the phone (15.0 vs 16.4 px).

`line_labels_drive.gd` on the final tree: desktop 0 FAIL, phone 0 FAIL (`logs/log_ll_*.txt`).

## Frames for the owner (`frames/`)

After: `desktop_new_v1_x4.png`, `desktop_new_v1_x6.png`, `desktop_new_v2_x6.png`, `tablet_new_v0_x4.png`,
`tablet_new_v1_x4.png`, `tablet_new_v1_x6.png`, `phone_new_v2_x4.png`, `phone_new_v2_x6.png`, `phone_new_v0_x6.png`,
`phone_393_new_v1_x4.png`, `phone_393_new_v1_x6.png`. Before, same views: `desktop_base_v1_x4.png`,
`desktop_base_v1_x6.png`, `tablet_base_v1_x4.png`, `tablet_base_v1_x6.png`, `phone_base_v2_x4.png`, `phone_base_v2_x6.png`.
