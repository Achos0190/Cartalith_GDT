# The softer relief, mended after its independent check (2026-12-27)

Branch `r1.5-soft-relief`, after `b6d3f2e4d` (the check) and joined with `189c648bb`. "D" is the relief the owner chose, "before D" the relief until then.
Drawing only: no world, no height and no saved file moves. Pictures were judged by script.
**Sheets for the owner:** `sheets/steep_snow_nat.jpg`, `steep_snow_sat.jpg`, `steepest_ground_nat.jpg`, `steepest_ground_sat.jpg` (before D, D, mended; 4, 16 and 64 times).

## 1. Steep snow keeps its form in 2D and in exports (mended)

Snow is so bright that the light drives it past white on every slope that faces the sun. D's weaker shade left fewer slopes dark, so steep snow became one white.
Now sunlit snow on ground of 30 degrees and more (all of it from 45) is rolled off below white: `TerrainAppearance::snow_form`, `render.rs::snow_shoulder`, the 3D view's own curve.

| Seed 90017, 300 km, Natural Vibrant, steepest snow | before D | D | mended |
|---|---|---|---|
| near white, 4 / 16 / 64 times | 3.4 / 18.1 / 35.5 % | 3.4 / 20.2 / 58.7 % | 1.0 / 5.1 / 11.0 % |
| detail (median 8 px spread of lightness), 64 times | 4.98 | 0.19 | 0.92 |

- **The 14 sheets the owner chose from:** 12 are byte-equal. *Coast mountain, Natural Vibrant:* 21.6 % of the pixels move, 2.7 % by more than 3 of 255, 2.4 in the mean where
  they move, 32 at most; its detail stays (2.40, 2.39). *Mountain close up, Natural Vibrant:* 53.0 % move, 19.7 % by more than 3, 4.6 in the mean, 38 at most.
  **Its detail falls from 0.90 to 0.82**: its snow is bright but was hardly burnt out, so there the curve only costs.
- **Styles** (18, whole map, 16 and 64 times, export): Natural Vibrant, Ink, Watercolor, Print, Atlas and Cel / Toon change; the other 12 are byte-equal, Satellite relief too (it sheds steep snow).
- **The gain in detail is this seed's.** The second check measured two more worlds at 64 times: seed 424242 near white 17.1 / 16.3 / 0.0 % (before D, D, mended), detail 8.66 / 2.00 / 1.29; seed 58213 18.8 / 26.8 / 13.0 % and 7.90 / 2.70 / 2.20. The white goes everywhere, the detail falls slightly there.
- The curve leaves land without snow, gentle snow and a map without a scale alone, by control flow. **The drawn picture does not keep every byte there** (corrected after the second check): the local contrast carries the snow's change to its neighbours, up to 28 % of the other pixels of a snowy frame, by 7 of 255 at most.
- Beaten: from 15 degrees (4.7 % white, but 31 % of the coast mountain moves by more than 3), from 45 to 60 (21 % white), a later start of the curve, 0.84 or 0.90 (detail 0.68 or 0.43).
- In 3D such snow passes both curves. The second costs 2 % of its range of tones and at most 0.04 of brightness (worked out from the two formulas; the test worlds of the 3D view hold no such slope, and their frames are equal).
- Named faults: `SNOW_FORM_DEG` (60, 80) and a gate that ignores the slope each turn `steep_snow_keeps_its_form_and_nothing_else_moves` red.

## 2. 16 times against 4 times: what a viewer sees (not mended, a choice for the owner)

15 worlds, five classes of steepness, both looks; places with too little land in the 4 times frame are left out. The fitting measure is contrast as the eye weighs it (rms of lightness after
the eye's own band pass, Mannos and Sakrison 1974, a 96 dpi screen at 60 cm). The check's 8 px spread sees only the finest part. "16 still adds detail against the magnified 4" is
true too, and is not what somebody sees who zooms.

- **How much of a map:** 16 times looks calmer than 4 on about 84 % of the land in both looks (before D 82 % and 78 %). It is a general and mostly old property, of gentle ground as well.
- **D deepened it on the steepest 2.5 %** (medians of 13 worlds at the steepest place):

| Contrast to the eye | 4 times | 16 times, before D | B | C | D | 64 times, before D and D |
|---|---|---|---|---|---|---|
| Natural Vibrant | 5.0 | 4.14 | 3.84 | 3.77 | **3.62** (-13 %) | 7.41 and 4.45 |
| Satellite relief | 6.2 | 5.54 | 5.36 | 4.53 | **4.11** (-26 %) | 9.28 and 4.80 |

  In 8 px spread: 2.88 to 1.82 and 4.64 to 2.96. By that measure 16 is under 4 at 12 of 13 places (9 before) and 11 of 13 (6 before).

**Why it is not brought back.** Each of the three steps the owner chose takes a part: the right light (B), the round bumps (C), the weaker light (D). The right light alone, with the old bumps
and their maze, is already under the old level. Eight worlds, no setting reaches it (goal 4.31 / 5.63; D 3.58 / 4.28 there):

| hold off (the maze) | hold 4 or 8 | middle band as before | light 3.4 | light 5 |
|---|---|---|---|---|
| 3.85 / 4.75 | 3.70 / 4.34 | 3.76 / 4.44 | 3.72 / 4.39 | 3.94 / 4.65 |

And the owner's sheet 1 **is** such ground (the steepest of its map, 15 times zoom). There the 8 px roughness is 1.81 before D, 1.36 B, 0.99 C, 0.90 D, in Satellite relief 1.98, 1.55, 1.08, 1.00, and he chose the
lowest after calling the first too hard. The old level at the steepest places and the look he chose exclude each other. Giving the round bumps more height octave by octave was not tried: it would have to raise that sheet too.

## 3. The 3D camera no longer drops (mended, the old jump too)

The camera turned about the highest vertex near its aim, over three tile levels of the ground **as drawn in 3D**, added bumps included. So a drawing setting that changes the bumps moved it, and it fell when
the coarsest level left. Now it turns about the drawn ground under the aim (`View3DCamera.clamp_to_ground`, `View3D._drawn_ground`), which blends from level to level.
Same move as in the check: no pop, the worst frame 1.01 times its neighbours (1.60 with D, 1.31 before D), the aim moves by 2 m a step at most (455 m, 268 m).
New check in `_view3d_quadtree_probe.gd` leg D, a flight to the steepest low slope: 5.6 m desktop, 1.7 m tablet, 5.5 m phone, bar 40; with the old call 1 070 m, red.

## 4. Phone leg S (the check mended)

D's right middle band alone causes the fall from 0.979 to 0.964 (alone 0.968; weaker light 0.977, bumps 0.979). It is no seam: the leg compared the ground beside a tile edge with **other** ground further in, and the same
ground drawn without that edge reads 0.957, with it 0.953. It now divides by that reading, over three places. Desktop 1.017, tablet 1.019, phone 1.004, bar 0.98; without the shader's edge rule 0.933 (desktop) and 0.907 (phone), red.

## 5. F20

Owner finding of 2026-11-21, his words: "3D view: turn off the embossing at deeper zooms (spiky, unnatural)." Built the next day for 3D only (`4b90dad85`): the added bumps and the volcano furrows faded out from level 4 to level 7. It is not in
`LARGE_ITEM_RULINGS.md`. Since `b86d91941` a deep 3D tile keeps **half** of the (now round) bumps; the furrows still go out in full. Without that half the summit at 64 times has 0.31 of detail, with it 0.82 (bar 0.63); the ground is 5.6 m rough, for 4.7 m without and 7.7 m with all.
**Answered the same day: "No, turn them off"** (Ruling LC item 66). The half is gone again: `../refactor-r1.5-soft-relief-bumps-off-2026-12-27/`.

## 6. Runs (`logs/`)

- 3D, final library: quadtree probe desktop 52 of 52, tablet 51 of 52 (leg H, old, 759 pixels), phone 51 of 52 (leg K, old). Light probe `--full` desktop 115, tablet 116, phone 108, all green. Basic tier's `_view3d_terrain_probe`
  49 of 51: two checks of leg D, the same two with the camera as it was before this change (row in `OUTSTANDING_WORK.md`).
- GT-lod `26ba9baab98ad9c5` to **`10126c6758f89c33`**: 8 of 144 tiles, steep snow; with `snow_form` 0 it is the old value, so the join with `189c648bb` moved nothing. Three processes.
  GT-export `82f074e56500130f` and GT-info `6a1dcb2133c099f2` stay (no steep snow in that world), GT-bench `14dcc0aee843d283/45f30fd714504dc8` and planet `0365cfb0ff33d1c1/bc358b9650623306` too.
- Workspace suite on the final commit: `logs/suite.txt`.

A trap for the next measurement: call `build_color_texture()` after changing a setting and before asking for tiles, as the app does. The tiles read their local contrast off the last map drawn, and without it they come out about one grey level brighter.

**Not run:** a device.
