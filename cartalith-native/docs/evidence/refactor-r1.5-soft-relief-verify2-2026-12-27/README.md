# Second check of the softer-relief mends (branch `r1.5-soft-relief`, head `85b6344cc`, 2026-12-27)

**Verdict: PASS with notes.** No product code changed by this check. After it the owner decided that the added bumps go off
again at deep 3D zoom, so the amount of 3D summit detail was not judged here.

Windows desktop, windowed, scratch APPDATA. Scripts in `tools/` (they read `C:/cw/e2v`; a `*_probe.gd` extends the
quadtree probe inside a copy of the project), figures in `logs/`.

## 1. Steep snow in 2D and exports
- Seed 90017 reproduced exactly (near white 58.7 to 11.0 % at 64x, detail 0.19 to 0.92).
- Two other worlds, share near white before D / D / mended at 64x: seed 424242 17.1 / 16.3 / 0.0 %, seed 58213 (600 km)
  18.8 / 26.8 / 13.0 %. **Note:** the detail figure does not rise there (2.00 to 1.29, and 2.70 to 2.20; before D 8.66 and
  7.90). The mend removes near white everywhere; the detail gain seen on 90017 is not general.
- No visible edge: at the 30 degree gate (change field p99.9 6 to 12 levels per px, below the picture's own gradient), at tile
  borders, or between a tile and the map under it.
- Satellite relief: 0 px moved on all three worlds.
- **Fault in the prose:** "Ground without snow keeps every byte" (`DECISIONS.md` 2026-12-27, and the mend's README) is true in
  `land_color` but not of the drawn picture. The local-contrast pass carries the snow's change into its neighbours: up to 28 %
  of the other pixels of a snowy frame move, by up to 7 of 255. With local contrast 0 none do.
- Saving: a saved look holds `snow_form` (1.0 Natural Vibrant and Satellite, 0 Antique and Quality tier; 0 is omitted). A look
  file without the key loads 0. A project stores the look's name and the user's overrides, so one saved before gets the
  look's 1.0. No test names `snow_form` for that path.

## 2. The owner's 14 sheets
Only `7103_nat_sheet1` (21.6 % of pixels, max 32) and `9701_nat_sheet1` (53.0 %, max 38) move. The snow curve itself moves 5.8
and 33.9 %; the rest (15.9 and 20.3 %, at most 4 levels) is local contrast. So things besides snow move, very little.

## 3. 3D camera
Head, the same build with the old camera call, and head with the deep bumps off (`VIEW3D_DETAIL_LEAST = 0`, restored after).
63 dollies, fast jumps, orbits, edge pans, wheel zooms, jumps to a place, entry from 2D.

- **No frame below the drawn ground in any run**, also on the steepest summit at 5 and 8 degrees.
- The pops are gone: largest aim step in a dolly 42 m (old camera 1,247 m), in a fast jump 156 m (old 6,897 m).
- Wheel zoom and "show on map" keep pitch and distance (one case +2.5 degrees).
- **Note, worth mending: entering 3D from 2D zoom 512 over the deepest valley ends at 8,154 m instead of the asked 5,361 m**, and
  stays there. The old camera ends at 5,361 m. 1 of 12 places; zoom 16 and 64 are alike in both. A one-step jump of the
  distance there (not a user input) also leaves the camera looking straight down. Cause as read: the aim now stands on the
  drawn valley floor while the ground test under the camera still uses the coarse-level highest vertex, and the clamp's raise
  and back-off are never undone. The entry figures are the same with the deep bumps off.
- At 5 to 25 degrees on steep ground the clamp raises the pitch more than before (up to +27.5 degrees, old +20), and a nearer
  slope hides the aim in more dolly frames (steepest 57 against 0, second spot 117 against 51). It is in sight at the end.
- Sea and map edge: no fall; past the last node the aim falls back to the bound, as written.

## 4. Leg S
It still turns red on a seam made in the shader (slope at tile edges flattened by 10 %: 0.973 and 0.975, bar 0.98, desktop and
phone). It passes a 5 % flattening (0.995, 0.989) and, being a lower bound only, a 10 % steepening (1.059, 1.033).

## 5. Merge `18dbc9213`
Against `git merge-tree` of its parents only the three conflict files differ, and only by removing markers and keeping both
sides. Line pins right.

## 6. Gates and tests
GT-lod, GT-export, GT-info and GT-bench match. `cartalith-godot`, `-terrain`, `-engine`: 3,738 passed, 0 failed. `logs/suite.txt`
names `d34ef9d88` and every one of my 47 per-binary counts is in it.

## 7. Documents
STATUS, OUTSTANDING_WORK, the ruling correction and REFACTOR_PLAN say what the code does (except the sentence in point 1).
"16x calmer than 4x on about 84 % of land": plausible (83 to 84 % with weights of my own from the five windows' class widths),
but it is a weighted share of sampled windows, the weights are not recorded, no tool computes it, and before D it was already
77 to 81 %.

## To run again after the bumps go off
`_view3d_quadtree_probe` (**B6 at 64x will be red as it stands**: 3D 0.358 against 2D 1.578, bar 0.4 of 2D; the other 51 checks
passed, desktop), `_view3d_light_probe --full` (115/0 here), the camera checks above (camera results with bumps off matched),
the other forms, the `lod_bridge` view3d detail tests and the four gates.

## Not run
The full suite, any device, the planet benchmark, GT-lod in more than one process, tablet and phone camera runs, the quadtree
probe at head with the bumps on.
